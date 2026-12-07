//! The room layer's own errors. Each message says what was wrong and what to do next, in one
//! line. An error about a program names the digest; an error about a port names it and lists the
//! inputs of the board with their short names.

use core::fmt;

/// What went wrong, in this layer's own words. The wall's, the port's and the cell's errors keep
/// their meaning.
#[derive(Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Error {
    /// The fields `program` and `answers` are not a program.
    BadProgram {
        /// Which of the ways it can be wrong this is.
        why: &'static str,
    },
    /// The field `rooms` of a machine's local document is not a list of rooms.
    BadRooms {
        /// Which of the ways it can be wrong this is.
        why: &'static str,
    },
    /// Answerers were given for a cell that names a program.
    AnswererForProgram {
        /// The first port given an answerer.
        port: String,
        /// The inputs of the board, each as its short name and its name.
        ports: Vec<String>,
    },
    /// The bytes handed in are not the program the description names.
    WrongBytes {
        /// The digest the description names.
        named: String,
        /// The digest of the bytes handed in.
        given: String,
    },
    /// The bytes handed in, which have the digest the description names, are not a component
    /// that answers the interface.
    NotAProgram {
        /// The digest of the bytes.
        digest: String,
        /// What the component lacks, or why it was not made.
        why: String,
    },
    /// The wall failed, and keeps its meaning.
    Wall(conky_wall::Error),
    /// The port layer failed, and keeps its meaning.
    Port(conky_port::Error),
    /// The cell failed, and keeps its meaning.
    Cell(conky_cell::Error),
}

/// The room layer's result type.
pub type Result<T> = core::result::Result<T, Error>;

impl From<conky_wall::Error> for Error {
    fn from(e: conky_wall::Error) -> Self {
        Self::Wall(e)
    }
}

impl From<conky_port::Error> for Error {
    fn from(e: conky_port::Error) -> Self {
        Self::Port(e)
    }
}

impl From<conky_cell::Error> for Error {
    fn from(e: conky_cell::Error) -> Self {
        Self::Cell(e)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadProgram { why } => write!(
                f,
                "the fields `program` and `answers` are wrong, because {why}: write `program` as `sha256:` and 64 lowercase hexadecimal characters and `answers` as `{}`, both or neither",
                crate::ANSWERS
            ),
            Self::BadRooms { why } => write!(
                f,
                "the field `rooms` is wrong, because {why}: `rooms` is a list of entries, each with a `kind`, once, so correct it or remove the field"
            ),
            Self::AnswererForProgram { port, ports } => write!(
                f,
                "`{port}` was given an answerer, but the program half answers the inputs of a cell that names one: give no answerers, or remove `program` and `answers` from the description; the inputs are ({})",
                if ports.is_empty() {
                    "none".to_owned()
                } else {
                    ports.join("; ")
                }
            ),
            Self::WrongBytes { named, given } => write!(
                f,
                "the bytes handed in have the digest {given}, but the description names {named}: hand in the bytes the description names, or name the program again"
            ),
            Self::NotAProgram { digest, why } => write!(
                f,
                "the bytes of {digest} are not a program half, because {why}: build a component that answers `{}` and name it again",
                crate::ANSWERS
            ),
            Self::Wall(e) => write!(f, "{e}"),
            Self::Port(e) => write!(f, "{e}"),
            Self::Cell(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for Error {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Wall(e) => Some(e),
            Self::Port(e) => Some(e),
            Self::Cell(e) => Some(e),
            _ => None,
        }
    }
}
