//! The plug layer's own errors. Each message says what was wrong and what to do next, in one
//! line. An error about a slot names it and lists the slots the board declares.

use core::fmt;

use conky_port::Kind;

/// Why a `plug` key is not where it belongs.
#[derive(Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Misplaced {
    /// The entry is not a slot's.
    NotASlot(Kind),
    /// The value is not a plug.
    NotAPlug(Box<Error>),
}

/// What went wrong, in this layer's own words. The cell's, the port's and the link's errors keep
/// their meaning.
#[derive(Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Error {
    /// Text is not a plug, or a part of a plug is not one.
    BadPlug {
        /// Which part is wrong and why.
        why: String,
    },
    /// A `plug` key is on an entry that is not a slot's, or its value is not a plug.
    Misplaced {
        /// The port of the entry.
        port: String,
        /// What is wrong.
        why: Misplaced,
    },
    /// A slot's `default` is not `none`.
    BadDefault {
        /// The slot.
        port: String,
        /// What was written.
        given: String,
    },
    /// The port given is not a slot the board declares.
    NotASlot {
        /// The port given.
        port: String,
        /// The slots the board declares, each as its short name and its name.
        slots: Vec<String>,
    },
    /// The description would be longer than the limit with the plug line.
    TooLong {
        /// The limit, in bytes.
        limit: usize,
    },
    /// A rewrite of the description would change the board.
    BoardChanged,
    /// The port layer failed, and keeps its meaning.
    Port(conky_port::Error),
    /// The cell failed, and keeps its meaning.
    Cell(conky_cell::Error),
}

/// The plug layer's result type.
pub type Result<T> = core::result::Result<T, Error>;

impl From<conky_port::Error> for Error {
    fn from(e: conky_port::Error) -> Self {
        Self::Port(e)
    }
}

impl From<conky_cell::Error> for Error {
    fn from(e: conky_cell::Error) -> Self {
        match e {
            conky_cell::Error::BadFurther(conky_cell::Fault::TooLong) => Self::TooLong {
                limit: conky_cell::LIMIT,
            },
            other => Self::Cell(other),
        }
    }
}

fn names(listing: &[String]) -> String {
    if listing.is_empty() {
        "none".into()
    } else {
        listing.join("; ")
    }
}

impl fmt::Display for Misplaced {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotASlot(kind) => write!(f, "the entry is an `{kind}` port, not a slot"),
            Self::NotAPlug(e) => write!(f, "the value is not a plug ({e})"),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadPlug { why } => write!(
                f,
                "that is not a plug ({why}): a plug is an identity of 64 lowercase hexadecimal characters, `/`, and a port's name, so write it that way"
            ),
            Self::Misplaced { port, why } => write!(
                f,
                "the `plug` of `{port}` is not where it belongs ({why}): only a slot's entry holds a plug, once, as an identity, `/` and a port's name, so correct the description"
            ),
            Self::BadDefault { port, given } => write!(
                f,
                "the default of `{port}` is `{given}` or is written twice: a slot's default is written once and is `none`, so correct the description"
            ),
            Self::NotASlot { port, slots } => write!(
                f,
                "`{port}` is not a slot the board declares: plug or open one of the slots ({}), or declare the port as a `slot`",
                names(slots)
            ),
            Self::TooLong { limit } => write!(
                f,
                "the description would be longer than {limit} bytes with that plug: shorten the body or declare fewer ports"
            ),
            Self::BoardChanged => write!(
                f,
                "the rewrite would change the board: nothing was kept, so rewrite only the `plug` line"
            ),
            Self::Port(e) => write!(f, "{e}"),
            Self::Cell(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for Error {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Port(e) => Some(e),
            Self::Cell(e) => Some(e),
            _ => None,
        }
    }
}
