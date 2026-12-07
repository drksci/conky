//! The room used for a start, and what the starter's report is handed.

use core::fmt;
use std::sync::Arc;

use conky_link::Identity;

/// The kind of room a program half runs in.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    /// A WebAssembly component that reaches only its board.
    Component,
    /// The starter's own code, which nothing holds.
    Unconfined,
    /// No room: the program half does not run.
    None,
}

impl Kind {
    /// The word for the kind: `component`, `unconfined` or `none`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Component => "component",
            Self::Unconfined => "unconfined",
            Self::None => "none",
        }
    }

    /// The kind a machine's `rooms` may offer by this word: only `component` is built.
    pub(crate) fn offered(word: &str) -> Option<Self> {
        (word == Self::Component.as_str()).then_some(Self::Component)
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The room a cell was started in, and the one line that says it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Room {
    /// The kind of room.
    pub kind: Kind,
    /// One line that says it, and what to do where there is something to do.
    pub line: String,
}

/// What the starter's report is handed.
#[derive(Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Said {
    /// The room used for the start.
    Room(Room),
    /// A crossing refused at a wall port, as the wall reports it.
    Refused(conky_wall::Refusal),
    /// The program half refused a message, and its stream was refused with the reason `room`.
    Message {
        /// The input.
        port: String,
        /// The identity the link proved for the opener.
        opener: Identity,
        /// The error's text, as the program half gave it.
        text: String,
    },
    /// The program half was stopped with its cell.
    Stopped {
        /// Why: the import it called, or what else stopped it.
        reason: String,
    },
}

impl fmt::Display for Said {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Room(room) => f.write_str(&room.line),
            Self::Refused(refusal) => write!(f, "{refusal}"),
            Self::Message { port, opener, text } => write!(
                f,
                "the program half refused a message at `{port}` from {opener} with the error `{text}`: read the error, and send a message the program half takes"
            ),
            Self::Stopped { reason } => write!(
                f,
                "the program half was stopped: {reason}; the cell is stopped, so start it again to get a fresh instance"
            ),
        }
    }
}

/// What is handed each thing the room says, as it is made.
pub type Report = Arc<dyn Fn(&Said) + Send + Sync>;
