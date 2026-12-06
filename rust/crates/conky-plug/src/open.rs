//! Opening a slot: the stream goes where the slot's plug names, and a slot that cannot be
//! filled gives its default.

use core::{fmt, future::Future, time::Duration};
use std::sync::Arc;

use conky_cell::{Cell, Dial, Error as CellError};
use conky_link::{Address, Connection, Endpoint, Identity};
use conky_port::{Board, Kind, Opened, Reason, open_from};

use crate::{Error, Plug, Plugs, Result, SlotDefault, plugs::not_a_slot};

/// How a plugged cell is reached. A plug names an identity and nothing of where the cell runs,
/// so the addresses for an identity come from here at each open, and the time a dial may take.
/// The default gives no address for any identity and allows 5 seconds.
#[derive(Clone)]
pub struct Settings {
    addresses: Arc<dyn Fn(Identity) -> Vec<Address> + Send + Sync>,
    within: Duration,
}

impl Settings {
    /// Settings that ask `addresses` for the addresses of an identity, and allow a dial `within`.
    pub fn new(
        within: Duration,
        addresses: impl Fn(Identity) -> Vec<Address> + Send + Sync + 'static,
    ) -> Self {
        Self {
            addresses: Arc::new(addresses),
            within,
        }
    }

    /// The time a dial may take.
    pub fn within(&self) -> Duration {
        self.within
    }

    /// The addresses to try for an identity.
    pub fn addresses(&self, identity: Identity) -> Vec<Address> {
        (self.addresses)(identity)
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self::new(Duration::from_secs(5), |_| Vec::new())
    }
}

impl fmt::Debug for Settings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Settings(within {:?})", self.within)
    }
}

/// Why a port gave its default.
#[derive(Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Why {
    /// The port holds no plug, so no dial was made.
    Empty,
    /// The plug was tried and could not be opened: the error it gave.
    Failed(conky_port::Error),
}

/// What an open of a slot, an output or a wall port gave in place of a stream: the default, and why.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Defaulted {
    /// The port that was opened.
    pub port: String,
    /// What kind of port it is: an output, a slot or a wall port.
    pub kind: Kind,
    /// What the port gives when nothing answers.
    pub default: SlotDefault,
    /// The plug that was tried, if the port held one.
    pub tried: Option<Plug>,
    /// Why the plug was not used.
    pub why: Why,
}

impl fmt::Display for Defaulted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let port = &self.port;
        let default = self.default;
        let what = match self.kind {
            Kind::Out => "output",
            Kind::Wall => "wall port",
            _ => "slot",
        };
        let (Some(plug), Why::Failed(error)) = (&self.tried, &self.why) else {
            return write!(
                f,
                "the {what} `{port}` is empty, so nothing answers it (default `{default}`): plug it if something should"
            );
        };
        let next = match error {
            conky_port::Error::Refused {
                reason: Reason::Unknown,
                board,
                ..
            } => format!(
                "re-plug the {what} to a port the other cell's board lists ({})",
                board.listing().join("; ")
            ),
            conky_port::Error::Refused {
                reason: Reason::Type,
                board,
                ..
            } => format!(
                "re-plug the {what} to an input of its type, from the other cell's board ({})",
                board.listing().join("; ")
            ),
            conky_port::Error::Refused { board, .. } => format!(
                "re-plug the {what} to an input the other cell's board lists ({})",
                board.listing().join("; ")
            ),
            _ => format!(
                "check that the settings give an address for that cell, that it is running and admits this cell, or re-plug the {what}"
            ),
        };
        let reason = match error {
            conky_port::Error::Refused { reason, .. } => {
                format!("it refused with the reason `{}`", reason.as_str())
            }
            other => format!("it could not be opened ({other})"),
        };
        write!(
            f,
            "the {what} `{port}` is plugged to {plug} and {reason}, so nothing answers (default `{default}`): {next}"
        )
    }
}

/// What opening a slot gave.
#[derive(Debug)]
pub enum Filled<C: Connection> {
    /// The stream reached the port the slot's plug names.
    Plugged {
        /// The stream and its connection. The opener closes the connection.
        opened: Opened<C>,
        /// The plug that answered.
        plug: Plug,
    },
    /// The slot gave its default, and says why.
    Default(Defaulted),
}

/// Opens `slot` of the running `cell` with no destination in the call. The plug is read from the
/// cell's description as it is now, the addresses for its identity come from `settings`, and the
/// stream is opened from the slot, so the type sent is the slot's and the dial is made from the
/// cell's own endpoint. An empty slot makes no dial. A plug that cannot be opened (no address,
/// nothing listening, not admitted, refused, or no answer before `deadline`) gives the slot's
/// default with the plug and the error, and is not an error. The order tried is the plug, then
/// the default, which needs nothing.
///
/// A port that is not a slot of the board, and a cell that is not running, are errors.
pub async fn open_slot<E: Endpoint>(
    cell: &Cell<E>,
    slot: &str,
    settings: &Settings,
    deadline: impl Future<Output = ()> + Send,
) -> Result<Filled<E::Connection>> {
    let plugs = Plugs::of(&cell.description())?;
    let Some(entry) = plugs.get(slot).filter(|e| e.port().kind() == Kind::Slot) else {
        return Err(not_a_slot(&Board::of(&cell.description())?, slot));
    };
    if !cell.is_running() {
        return Err(Error::Cell(CellError::NotRunning));
    }
    let defaulted = |tried, why| {
        Ok(Filled::Default(Defaulted {
            port: slot.to_owned(),
            kind: Kind::Slot,
            default: entry.default(),
            tried,
            why,
        }))
    };
    let Some(plug) = entry.plug() else {
        return defaulted(None, Why::Empty);
    };
    let addresses = settings.addresses(plug.identity());
    let dial = Dial {
        identity: plug.identity(),
        addresses: &addresses,
        within: settings.within(),
    };
    match open_from(cell, slot, dial, plug.port(), deadline).await {
        Ok(opened) => Ok(Filled::Plugged {
            opened,
            plug: plug.clone(),
        }),
        Err(e) => defaulted(Some(plug.clone()), Why::Failed(e)),
    }
}
