//! The cell's own errors. Each message says what was wrong and what to do next, in one line.

use core::fmt;

use conky_link::Identity;

/// What is wrong with text that was read as a description.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Fault {
    /// The text is not UTF-8.
    NotText,
    /// The first line is not `cell: 1`.
    FirstLine,
    /// A line is not `field: value` with a lowercase field name.
    BadLine,
    /// A field that must appear is missing.
    Missing(&'static str),
    /// A field that must appear once appears twice.
    Twice(&'static str),
    /// The identity is not one.
    Identity,
}

/// What went wrong, in the cell's own words. No dependency's error text is passed on by itself.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// A name is not one a cell may have.
    BadName {
        /// What is wrong with it.
        why: &'static str,
    },
    /// Text is not a description.
    BadDescription(Fault),
    /// A description is longer than the limit.
    TooLong {
        /// The limit, in bytes.
        limit: usize,
    },
    /// The home already holds something of a cell.
    HomeHoldsCell {
        /// The home, as text.
        home: String,
    },
    /// The home holds no cell.
    NoCell {
        /// The home, as text.
        home: String,
    },
    /// The home holds part of a cell.
    PartOfCell {
        /// The home, as text.
        home: String,
        /// The file that is missing.
        missing: &'static str,
    },
    /// The description in the home names another identity than the secret beside it.
    NotTheSecrets {
        /// The home, as text.
        home: String,
    },
    /// The file `secret` is not 64 lowercase hexadecimal characters and a line feed.
    BadSecretFile {
        /// The file.
        file: String,
    },
    /// A file or folder could not be written.
    CannotWrite {
        /// The file or folder.
        path: String,
    },
    /// A file could not be read.
    CannotRead {
        /// The file.
        path: String,
    },
    /// The cell is running already.
    Running,
    /// The cell is not running.
    NotRunning,
    /// The endpoint that was opened is not the one of the cell's secret.
    OpenedOtherSecret {
        /// The identity of the cell.
        cell: Identity,
        /// The identity of the endpoint that was opened.
        endpoint: Identity,
    },
    /// What answered does not speak the cell's protocol.
    NotACell {
        /// The label that was refused.
        label: String,
    },
    /// The description told is not that of the cell reached.
    NotThatCell {
        /// The identity the link proved.
        reached: Identity,
        /// The identity the description names.
        told: Identity,
    },
    /// The link failed, and keeps its meaning.
    Link(conky_link::Error),
}

/// The cell's result type.
pub type Result<T> = core::result::Result<T, Error>;

impl From<conky_link::Error> for Error {
    fn from(e: conky_link::Error) -> Self {
        match e {
            conky_link::Error::ProtocolRefused { label } => Self::NotACell { label },
            other => Self::Link(other),
        }
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotText => f.write_str("it is not UTF-8 text"),
            Self::FirstLine => f.write_str("its first line is not `cell: 1`"),
            Self::BadLine => {
                f.write_str("a line is not a lowercase field name, a colon, a space and a value")
            }
            Self::Missing(field) => write!(f, "the field `{field}` is missing"),
            Self::Twice(field) => write!(f, "the field `{field}` appears twice"),
            Self::Identity => f.write_str(
                "its identity is not 64 lowercase hexadecimal characters that spell a public key",
            ),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadName { why } => write!(
                f,
                "that is not a name ({why}): a name is 1 to 64 characters with no control character and no space at its start or end, so choose another"
            ),
            Self::BadDescription(fault) => write!(
                f,
                "that is not a description ({fault}): a description is lines of `field: value`, the first being `cell: 1`, then `identity` and `name`, so ask the cell again or read its home"
            ),
            Self::TooLong { limit } => write!(
                f,
                "the description is longer than {limit} bytes: a cell that sends more is not one to trust, so do not ask it again"
            ),
            Self::HomeHoldsCell { home } => write!(
                f,
                "the home {home} already holds a cell: open the cell that is there, or name another home"
            ),
            Self::NoCell { home } => write!(
                f,
                "the home {home} holds no cell: make one there first, or name the home that holds it"
            ),
            Self::PartOfCell { home, missing } => write!(
                f,
                "the home {home} holds only part of a cell and the file `{missing}` is missing: restore that file, or make a cell in another home"
            ),
            Self::NotTheSecrets { home } => write!(
                f,
                "the description in {home} names another identity than the secret beside it, so the two do not belong together: put back the files of one cell"
            ),
            Self::BadSecretFile { file } => write!(
                f,
                "the file {file} is not a secret (64 lowercase hexadecimal characters and a line feed): restore it from where it was kept"
            ),
            Self::CannotWrite { path } => write!(
                f,
                "{path} could not be written: name a folder that can be written, or use the memory home"
            ),
            Self::CannotRead { path } => write!(
                f,
                "{path} could not be read: check that it is there and that this process may read it"
            ),
            Self::Running => write!(f, "the cell is running: stop it before it is started again"),
            Self::NotRunning => write!(
                f,
                "the cell is not running: start it, or ask from an endpoint that is open"
            ),
            Self::OpenedOtherSecret { cell, endpoint } => write!(
                f,
                "the endpoint opened is {endpoint} and the cell is {cell}: open the endpoint from the secret the cell hands over"
            ),
            Self::NotACell { label } => write!(
                f,
                "what answered is not a cell that speaks `{label}`: check the identity and the address, or ask something that is a cell"
            ),
            Self::NotThatCell { reached, told } => write!(
                f,
                "the description is not that of the cell reached: {reached} was reached and the description names {told}, so do not trust this answer"
            ),
            Self::Link(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for Error {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Link(e) => Some(e),
            _ => None,
        }
    }
}
