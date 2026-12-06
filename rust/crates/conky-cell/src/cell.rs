//! A cell: one keyed, named thing with a life of its own.

use core::{fmt, future::Future, time::Duration};
use std::sync::{Arc, Mutex};

use conky_link::{Address, Endpoint, Identity, Secret, Settings};
use tokio::sync::Notify;

use crate::{
    Description, Error, Home, LABEL, Labels, Life, Result, ask::ask, description::check_name,
    home::identity_of,
};

enum State<E> {
    Stopped,
    /// An endpoint is being opened; `stop_wanted` is set by a stop that arrives meanwhile.
    Starting {
        stop_wanted: bool,
    },
    Running {
        endpoint: Arc<E>,
        stop: Arc<Notify>,
    },
}

/// One keyed, named thing. Generic over the link's [`Endpoint`], so that one cell runs on either
/// body. A cell is stopped when it is made or opened.
pub struct Cell<E: Endpoint> {
    home: Box<dyn Home>,
    description: Description,
    state: Mutex<State<E>>,
}

impl<E: Endpoint> Cell<E> {
    /// Makes a cell with this name and secret and keeps it in `home`. A name that is not one,
    /// or a home that holds anything of a cell, is refused and nothing is written.
    pub fn make(home: impl Home, name: &str, secret: [u8; 32]) -> Result<Self> {
        Self::make_with(home, name, secret, "", "")
    }

    /// Makes a cell whose description also holds further fields, which a layer above declares,
    /// and a body. Each further field is a field line and the lines under it, every line ended by
    /// a line feed. A field named `cell`, `identity` or `name`, a field given twice, lines that
    /// are not fields, a body that does not end with a line feed and a description of more than
    /// 4096 bytes are refused, and nothing is written.
    pub fn make_with(
        home: impl Home,
        name: &str,
        secret: [u8; 32],
        fields: &str,
        body: &str,
    ) -> Result<Self> {
        check_name(name)?;
        let description = Description::with(identity_of(&secret), name, fields, body)?;
        if home.holds_any().unwrap_or(false) {
            return Err(Error::HomeHoldsCell {
                home: format!("{home:?}"),
            });
        }
        home.keep(&secret, &description)?;
        Ok(Self::stopped(Box::new(home), description))
    }

    /// Makes a cell with a fresh secret from the operating system's randomness. Native targets
    /// only: on WebAssembly the caller supplies the 32 bytes to [`make`](Self::make).
    #[cfg(not(target_family = "wasm"))]
    pub fn make_fresh(home: impl Home, name: &str) -> Result<Self> {
        let mut secret = [0u8; 32];
        getrandom::fill(&mut secret).map_err(|_| conky_link::Error::Unavailable {
            what: "the operating system gave no randomness".into(),
        })?;
        Self::make(home, name, secret)
    }

    /// Opens the stopped cell a home holds. A home that holds none, part of one, or a description
    /// that is not the secret's is refused.
    pub fn open(home: impl Home) -> Result<Self> {
        let (secret, description) = home.give()?;
        if identity_of(&secret) != description.identity() {
            return Err(Error::NotTheSecrets {
                home: format!("{home:?}"),
            });
        }
        Ok(Self::stopped(Box::new(home), description))
    }

    fn stopped(home: Box<dyn Home>, description: Description) -> Self {
        Self {
            home,
            description,
            state: Mutex::new(State::Stopped),
        }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State<E>> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Who the cell is.
    pub fn identity(&self) -> Identity {
        self.description.identity()
    }

    /// What the cell is called.
    pub fn name(&self) -> &str {
        self.description.name()
    }

    /// What the cell is: the same running or stopped.
    pub fn description(&self) -> &Description {
        &self.description
    }

    /// Where the cell can be dialled; empty while it is stopped.
    pub fn addresses(&self) -> Vec<Address> {
        match &*self.state() {
            State::Running { endpoint, .. } => endpoint.addresses(),
            _ => Vec::new(),
        }
    }

    /// Whether the cell is running.
    pub fn is_running(&self) -> bool {
        matches!(&*self.state(), State::Running { .. })
    }

    /// Starts the cell. `open` opens an endpoint of the body the caller chose from the secret,
    /// which it is given by reference and which is dropped after; `settings` are the link's, with
    /// the label `conky/cell/1` added and nothing else changed, so only the identities the caller
    /// admitted are answered. The cell is running when this returns, and answers once the
    /// returned life is driven.
    pub async fn start(
        &self,
        settings: Settings,
        open: impl AsyncFnOnce(&Secret, Settings) -> conky_link::Result<E>,
    ) -> Result<Life> {
        self.start_with(settings, open, Labels::new()).await
    }

    /// Starts the cell as [`start`](Self::start) does, and also answers each further label a
    /// layer above registers. A label that is the cell's own, or is given twice, is refused and
    /// the cell is left stopped. A stop that arrives while the endpoint is being opened is
    /// honoured: the endpoint is closed and the start is refused.
    pub async fn start_with(
        &self,
        settings: Settings,
        open: impl AsyncFnOnce(&Secret, Settings) -> conky_link::Result<E>,
        labels: Labels<E>,
    ) -> Result<Life> {
        let labels = labels.checked()?;
        let settings = labels.iter().fold(settings, |settings, (label, _)| {
            settings.accept_protocol(label)
        });
        {
            let mut state = self.state();
            if !matches!(*state, State::Stopped) {
                return Err(Error::Running);
            }
            *state = State::Starting { stop_wanted: false };
        }
        let opened = self.open_endpoint(settings, open).await;
        // What is to be closed after the lock is let go.
        let (outcome, to_close) = {
            let mut state = self.state();
            let stop_wanted = matches!(*state, State::Starting { stop_wanted: true });
            match opened {
                Ok(endpoint) if stop_wanted => {
                    *state = State::Stopped;
                    (Err(Error::StoppedWhileStarting), Some(endpoint))
                }
                Ok(endpoint) => {
                    let endpoint = Arc::new(endpoint);
                    let stop = Arc::new(Notify::new());
                    let text: Arc<[u8]> = self.description.to_text().into_bytes().into();
                    *state = State::Running {
                        endpoint: endpoint.clone(),
                        stop: stop.clone(),
                    };
                    (Ok(Life::new(endpoint, stop, text, labels)), None)
                }
                Err(e) => {
                    *state = State::Stopped;
                    (Err(e), None)
                }
            }
        };
        if let Some(endpoint) = to_close {
            endpoint.close().await;
        }
        outcome
    }

    async fn open_endpoint(
        &self,
        settings: Settings,
        open: impl AsyncFnOnce(&Secret, Settings) -> conky_link::Result<E>,
    ) -> Result<E> {
        let (bytes, _) = self.home.give()?;
        let secret = Secret::from_bytes(bytes);
        let endpoint = open(&secret, settings.accept_protocol(LABEL)).await?;
        if endpoint.identity() != self.identity() {
            let opened = endpoint.identity();
            endpoint.close().await;
            return Err(Error::OpenedOtherSecret {
                cell: self.identity(),
                endpoint: opened,
            });
        }
        Ok(endpoint)
    }

    fn endpoint(&self) -> Result<Arc<E>> {
        match &*self.state() {
            State::Running { endpoint, .. } => Ok(endpoint.clone()),
            _ => Err(Error::NotRunning),
        }
    }

    /// For a layer above: dials the endpoint that holds the secret of `identity`, at one of
    /// `addresses`, for `label`, from the cell's own endpoint, so that the other end is shown the
    /// cell's identity. `within` is the time a dial may take. A cell that is not running refuses.
    /// A refusal by the link keeps its meaning.
    pub async fn dial(
        &self,
        identity: Identity,
        addresses: &[Address],
        label: &str,
        within: Duration,
    ) -> Result<E::Connection> {
        let endpoint = self.endpoint()?;
        endpoint
            .dial(identity, addresses, label, within)
            .await
            .map_err(Error::Link)
    }

    /// From a running cell: the description of another. See [`ask`](crate::ask()).
    pub async fn ask(
        &self,
        identity: Identity,
        addresses: &[Address],
        within: Duration,
        deadline: impl Future<Output = ()> + Send,
    ) -> Result<Description> {
        let endpoint = self.endpoint()?;
        ask(&*endpoint, identity, addresses, within, deadline).await
    }

    /// Stops the cell: the endpoint is closed and the life ends. Stopping a stopped cell does
    /// nothing. A stop while the cell is starting is remembered, and the start is refused.
    pub async fn stop(&self) {
        let running = {
            let mut state = self.state();
            match core::mem::replace(&mut *state, State::Stopped) {
                State::Running { endpoint, stop } => Some((endpoint, stop)),
                State::Starting { .. } => {
                    *state = State::Starting { stop_wanted: true };
                    None
                }
                State::Stopped => None,
            }
        };
        if let Some((endpoint, stop)) = running {
            endpoint.close().await;
            stop.notify_one();
        }
    }
}

impl<E: Endpoint> fmt::Debug for Cell<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cell")
            .field("identity", &self.identity())
            .field("name", &self.name())
            .field("running", &self.is_running())
            .finish()
    }
}

impl<E: Endpoint> fmt::Display for Cell<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.description)
    }
}
