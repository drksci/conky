//! What the wall needs to go on from a socket: where cells are, and how long to wait.

use core::{fmt, future::Future, pin::Pin};
use std::sync::Arc;

use conky_plug::Settings;

type Deadline = Arc<dyn Fn() -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync>;

/// How the wall goes on from a wall port: the plug layer's settings, which give the addresses for
/// an identity and the time a dial may take, and a source of deadlines for its opens and its
/// finishes on. The wall has no clock of its own, so by default a deadline never comes, and an
/// open or a finish waits as long as the link allows.
#[derive(Clone)]
pub struct Onward {
    pub(crate) settings: Settings,
    pub(crate) deadline: Deadline,
}

impl Onward {
    /// The settings given, and no deadline of the wall's own.
    pub fn new(settings: Settings) -> Self {
        Self {
            settings,
            deadline: Arc::new(|| Box::pin(core::future::pending())),
        }
    }

    /// Sets the source of deadlines: it is called once for each open and each finish on, and the
    /// future it gives ends the wait.
    #[must_use]
    pub fn within<F>(mut self, deadline: impl Fn() -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = ()> + Send + 'static,
    {
        self.deadline = Arc::new(move || Box::pin(deadline()));
        self
    }
}

impl Onward {
    /// The plug layer's settings the wall goes on with.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// A new deadline from the source set with [`within`](Self::within): a future that never
    /// ends when none was set. Used by a layer that goes on from a socket as the wall does.
    pub fn deadline(&self) -> Pin<Box<dyn Future<Output = ()> + Send>> {
        (self.deadline)()
    }
}

impl Default for Onward {
    fn default() -> Self {
        Self::new(Settings::default())
    }
}

impl fmt::Debug for Onward {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Onward({:?})", self.settings)
    }
}
