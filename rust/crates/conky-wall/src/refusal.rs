//! A crossing refused at a wall port, as the holder's caller is told of it.

use core::fmt;
use std::sync::Arc;

use conky_link::Identity;
use conky_plug::Plug;

/// What is handed each refusal, as it is made.
pub type Report = Arc<dyn Fn(&Refusal) + Send + Sync>;

/// Why a crossing was refused at a wall port.
#[derive(Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Why {
    /// The wall port's `admit` does not list the opener. Nothing was dialled on.
    NotAdmitted,
    /// The wall port holds no plug.
    NoPlug,
    /// The wall port's plug could not be opened.
    NotOpened(conky_port::Error),
    /// The wire on could not be set going, or a message could not be sent on it.
    NotSent(conky_wire::Error),
    /// The wire on could not be finished: what lies beyond did not take every message.
    NotFinished(conky_wire::Error),
}

impl Why {
    /// The reason the opener is given: `admit` when the list refused it, `hops` when a message
    /// had crossed 16 hops, and `wall` otherwise.
    pub fn reason(&self) -> &'static str {
        match self {
            Self::NotAdmitted => "admit",
            Self::NotSent(conky_wire::Error::TooManyHops { .. }) => "hops",
            _ => "wall",
        }
    }
}

/// One crossing refused at a wall port: the port, who opened it, the plug tried if there was one,
/// and why. It goes no further than the wall that refused it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Refusal {
    /// The wall port.
    pub port: String,
    /// The identity the link proved for the opener.
    pub opener: Identity,
    /// The plug the wall tried to go on by, if the port held one.
    pub tried: Option<Plug>,
    /// Why the crossing was refused.
    pub why: Why,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            port, opener, why, ..
        } = self;
        let reason = why.reason();
        let plug = self
            .tried
            .as_ref()
            .map_or_else(String::new, |plug| format!(" to {plug}"));
        match why {
            Why::NotAdmitted => write!(
                f,
                "the wall port `{port}` refused {opener} with the reason `{reason}`: its `admit` does not list the opener, so add {opener} to the `admit` of `{port}` to let it cross"
            ),
            Why::NoPlug => write!(
                f,
                "the wall port `{port}` refused {opener} with the reason `{reason}`: it holds no plug, so plug `{port}` to where the crossing should go on"
            ),
            Why::NotOpened(e) => write!(
                f,
                "the wall port `{port}` refused {opener} with the reason `{reason}`: the wire on{plug} could not be opened ({e}), so check that what `{port}` is plugged to is running and admits the holder"
            ),
            Why::NotSent(e) => write!(
                f,
                "the wall port `{port}` refused {opener} with the reason `{reason}`: a message could not be sent on{plug} ({e}), so check what lies beyond the wall port"
            ),
            Why::NotFinished(e) => write!(
                f,
                "the wall port `{port}` could not finish the wire on{plug} for {opener}, reason `{reason}` ({e}): check that what lies beyond took every message"
            ),
        }
    }
}
