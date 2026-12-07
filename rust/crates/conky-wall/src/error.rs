//! The wall layer's own errors. Each message says what was wrong and what to do next, in one
//! line. An error about a wall port names it and lists the inputs and wall ports of the board;
//! an error about a held cell names its identity and the holder.

use core::fmt;

use conky_link::Identity;

/// What went wrong, in this layer's own words. The plug's, the port's, the cell's and the link's
/// errors keep their meaning.
#[derive(Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Error {
    /// The field `holds` is not a list of entries, each with the identity of another cell, once.
    BadHolds {
        /// Which of the ways it can be wrong this is.
        why: &'static str,
    },
    /// A cell was to hold itself.
    HoldSelf {
        /// The cell's own identity.
        identity: Identity,
    },
    /// A cell was to hold a cell it holds already.
    AlreadyHeld {
        /// The identity held.
        identity: Identity,
    },
    /// A cell was to let go of a cell it does not hold.
    NotHeld {
        /// The identity given.
        identity: Identity,
    },
    /// A cell was started through the wall with the description of a holder that does not hold it.
    NotHeldBy {
        /// The cell.
        cell: Identity,
        /// The holder.
        holder: Identity,
    },
    /// An answerer was given for a wall port.
    AnswererForWallPort {
        /// The port.
        port: String,
        /// The inputs and wall ports of the board, each as its short name and its name.
        ports: Vec<String>,
    },
    /// An answerer was given for a port that is not an input of the board.
    NotAnInput {
        /// The port.
        port: String,
        /// The inputs and wall ports of the board, each as its short name and its name.
        ports: Vec<String>,
    },
    /// The plug layer failed, and keeps its meaning.
    Plug(conky_plug::Error),
    /// The port layer failed, and keeps its meaning.
    Port(conky_port::Error),
    /// The cell failed, and keeps its meaning.
    Cell(conky_cell::Error),
}

/// The wall layer's result type.
pub type Result<T> = core::result::Result<T, Error>;

impl From<conky_plug::Error> for Error {
    fn from(e: conky_plug::Error) -> Self {
        Self::Plug(e)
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

fn names(list: &[String]) -> String {
    if list.is_empty() {
        "none".to_owned()
    } else {
        list.join("; ")
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadHolds { why } => write!(
                f,
                "the field `holds` is wrong, because {why}: `holds` is a list of entries, each with the identity of another cell, once, so correct it or remove the field"
            ),
            Self::HoldSelf { identity } => write!(
                f,
                "a cell cannot hold itself ({identity}): hold another cell, or none"
            ),
            Self::AlreadyHeld { identity } => write!(
                f,
                "the cell {identity} is held already: hold a cell that is not yet held, or let this one go first"
            ),
            Self::NotHeld { identity } => write!(
                f,
                "the cell {identity} is not held: let go of a cell the field `holds` lists"
            ),
            Self::NotHeldBy { cell, holder } => write!(
                f,
                "the cell {cell} is not held by {holder}: hold it there first, with the identity of the cell, and start it again"
            ),
            Self::AnswererForWallPort { port, ports } => write!(
                f,
                "`{port}` is a wall port, and a wall port is answered by the wall: give an answerer only for an input, not for one of the inputs and wall ports ({})",
                names(ports)
            ),
            Self::NotAnInput { port, ports } => write!(
                f,
                "`{port}` is not an input the board declares: the wall answers its wall ports, and an answerer is given only for an input, so name one of the inputs and wall ports ({}) or declare `{port}` as an `in` port",
                names(ports)
            ),
            Self::Plug(e) => write!(f, "{e}"),
            Self::Port(e) => write!(f, "{e}"),
            Self::Cell(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for Error {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Plug(e) => Some(e),
            Self::Port(e) => Some(e),
            Self::Cell(e) => Some(e),
            _ => None,
        }
    }
}
