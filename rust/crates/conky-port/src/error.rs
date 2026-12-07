//! The port layer's own errors. Each message says what was wrong and what to do next, in one
//! line. An error that follows a refusal lists the ports the caller could have opened.

use core::fmt;

use conky_cell::{Fault, write_identities};
use conky_link::Identity;

use crate::{Board, LABEL};

/// Why a stream was refused, in the order the cell checks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reason {
    /// The first line is not a name, a space and a type within 98 bytes.
    Malformed,
    /// No port has that name.
    Unknown,
    /// The port is an `out` port or a slot.
    Kind,
    /// The port's entry does not list the opener in its `admit`.
    Admit,
    /// The type named is not the port's.
    Type,
    /// The port is an input with nothing to answer at it.
    Unanswered,
}

impl Reason {
    /// The word on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Malformed => "malformed",
            Self::Unknown => "unknown",
            Self::Kind => "kind",
            Self::Admit => "admit",
            Self::Type => "type",
            Self::Unanswered => "unanswered",
        }
    }

    pub(crate) fn from_text(text: &str) -> Option<Self> {
        [
            Self::Malformed,
            Self::Unknown,
            Self::Kind,
            Self::Admit,
            Self::Type,
            Self::Unanswered,
        ]
        .into_iter()
        .find(|reason| reason.as_str() == text)
    }
}

/// Who opened a port that refused, and whom its entry admits.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Listed {
    /// Who opened.
    pub opener: Identity,
    /// Whom the port's entry admits.
    pub admitted: Vec<Identity>,
}

/// What is wrong with a `ports` field.
#[derive(Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum PortsFault {
    /// The field is not a block sequence of mappings, or the frontmatter reader refused it.
    Form(Fault),
    /// An entry lacks a key.
    Missing(&'static str),
    /// An entry holds a port that is not one, or repeats a name.
    Port(Box<Error>),
    /// An entry holds an `admit` that is not one, or is not an input's or a wall port's.
    Admit {
        /// The port.
        port: String,
        /// What is wrong.
        why: &'static str,
    },
}

/// What went wrong, in this layer's own words. The cell's and the link's errors keep their
/// meaning.
#[derive(Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Error {
    /// A port's name is not one.
    BadName {
        /// What is wrong with it.
        why: &'static str,
    },
    /// A port's kind is not `in`, `out`, `slot` or `wall`.
    BadKind {
        /// What was given.
        given: String,
    },
    /// A port's type is not one.
    BadType {
        /// What is wrong with it.
        why: &'static str,
    },
    /// Two ports of a board have one name.
    NameTwice {
        /// The name.
        name: String,
    },
    /// The `ports` field of a description is not a board.
    BadPorts(PortsFault),
    /// The description would be longer than the limit.
    TooLong {
        /// The limit, in bytes.
        limit: usize,
    },
    /// An answerer was given for a port that is not a declared input.
    NotAnInput {
        /// The port given.
        port: String,
        /// The inputs the board declares.
        inputs: Vec<String>,
    },
    /// A port was opened from something that is not a declared output or slot.
    NotAnOpener {
        /// The port given.
        port: String,
        /// The outputs and slots the board declares.
        outputs: Vec<String>,
    },
    /// Who may open a port was set on something that is not an input or a wall port.
    NotAdmitting {
        /// The port given.
        port: String,
        /// The inputs and wall ports the board declares, with their short names.
        ports: Vec<String>,
    },
    /// The cell refused the stream.
    Refused {
        /// Why.
        reason: Reason,
        /// Who opened, and whom the port's entry admits.
        listed: Box<Listed>,
        /// The port that was named.
        port: String,
        /// The type that was named.
        sent: String,
        /// The board the cell gave, read from its description.
        board: Board,
    },
    /// The cell refused the stream and sent a description that is not its own.
    RefusedByAnother {
        /// The port that was named.
        port: String,
    },
    /// The link refused the opener: no `admit` of the cell lists its identity.
    NotAdmitted {
        /// The identity that refused.
        by: Identity,
    },
    /// What answered does not speak `conky/port/1`.
    NotSpeakingPorts,
    /// What answered has no ports: it speaks `conky/cell/1` only.
    NoPorts,
    /// The cell failed, and keeps its meaning.
    Cell(conky_cell::Error),
    /// The link failed, and keeps its meaning.
    Link(conky_link::Error),
}

/// The port layer's result type.
pub type Result<T> = core::result::Result<T, Error>;

impl From<conky_link::Error> for Error {
    fn from(e: conky_link::Error) -> Self {
        match e {
            conky_link::Error::ProtocolRefused { label } if label == LABEL => Self::NoPorts,
            conky_link::Error::Refused { by } => Self::NotAdmitted { by },
            other => Self::Link(other),
        }
    }
}

impl From<conky_cell::Error> for Error {
    fn from(e: conky_cell::Error) -> Self {
        match e {
            conky_cell::Error::Link(e) => e.into(),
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

impl fmt::Display for PortsFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Form(fault) => write!(f, "{fault}"),
            Self::Missing(key) => write!(f, "an entry has no `{key}`"),
            Self::Port(e) => write!(f, "{e}"),
            Self::Admit { port, why } => write!(
                f,
                "`{port}` has an `admit` that is not allowed ({why}): `admit` stands on an input or a wall port once, as identities separated by one space"
            ),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadName { why } => write!(
                f,
                "that is not a port name ({why}): a name is 1 to 32 characters of lowercase letters, digits and hyphens that starts with a letter, so choose another"
            ),
            Self::BadKind { given } => write!(
                f,
                "`{given}` is not a port kind: a kind is `in`, `out`, `slot` or `wall`, so use one of them"
            ),
            Self::BadType { why } => write!(
                f,
                "that is not a port type ({why}): a type is a label of 1 to 64 printable ASCII characters with no space, so choose another"
            ),
            Self::NameTwice { name } => write!(
                f,
                "two ports are named `{name}`: a port's name is used once on a board, so rename one"
            ),
            Self::BadPorts(fault) => write!(
                f,
                "the `ports` field is not a board ({fault}): it is a block sequence with one entry for each port, each with `name`, `kind` and `type`, so correct the description"
            ),
            Self::TooLong { limit } => write!(
                f,
                "the description would be longer than {limit} bytes: declare fewer ports, shorter names or a shorter body"
            ),
            Self::NotAnInput { port, inputs } => write!(
                f,
                "`{port}` is not an input or a wall port the board declares: answer one of the inputs and wall ports ({}), or declare the port as an `in` port",
                names(inputs)
            ),
            Self::NotAnOpener { port, outputs } => write!(
                f,
                "`{port}` is not an output, a slot or a wall port the board declares: open from one of the outputs, slots and wall ports ({}), or declare the port as an `out` port, a `slot` or a `wall` port",
                names(outputs)
            ),
            Self::NotAdmitting { port, ports } => write!(
                f,
                "`{port}` is not an input or a wall port the board declares, so it has no `admit`: set who may open one of the inputs and wall ports ({}), or declare the port as an `in` port or a `wall` port",
                names(ports)
            ),
            Self::Refused {
                reason,
                listed,
                port,
                sent,
                board,
            } => {
                let listing = names(&board.listing());
                let inputs: Vec<String> = board
                    .of_kind(crate::Kind::In)
                    .map(|p| format!("{} {}", p.name(), p.type_label()))
                    .collect();
                match reason {
                    Reason::Malformed => write!(
                        f,
                        "the cell refused `{port} {sent}` as malformed: a first line is a port name, a space and a type, so name one of the ports ({listing})"
                    ),
                    Reason::Unknown => write!(
                        f,
                        "the cell has no port `{port}`: open one of the inputs listed ({listing})"
                    ),
                    Reason::Kind => write!(
                        f,
                        "`{port}` takes nothing in: open one of the inputs ({})",
                        names(&inputs)
                    ),
                    Reason::Admit => {
                        let Listed { opener, admitted } = &**listed;
                        let only = if admitted.is_empty() {
                            "nobody".to_owned()
                        } else {
                            format!("only {}", write_identities(admitted).replace(' ', ", "))
                        };
                        write!(
                            f,
                            "`{port}` admits {only}: write {opener} in the `admit` of `{port}`, or open another input ({listing})"
                        )
                    }
                    Reason::Type => {
                        let takes = board.get(port).map_or("", |p| p.type_label());
                        write!(
                            f,
                            "`{port}` takes `{takes}`, not `{sent}`: send the type it takes, from the board ({listing})"
                        )
                    }
                    Reason::Unanswered => write!(
                        f,
                        "nothing answers at `{port}` yet: try again later or open another input ({listing})"
                    ),
                }
            }
            Self::RefusedByAnother { port } => write!(
                f,
                "`{port}` was refused, and the board given is not that of the cell reached: do not trust it, and check the identity and the address"
            ),
            Self::NotAdmitted { by } => write!(
                f,
                "{by} refused this endpoint: write its identity in the `admit` of the port it opens, or open a port of another cell"
            ),
            Self::NotSpeakingPorts => write!(
                f,
                "what answered does not speak `{LABEL}`: check the identity and the address, or open a port of a cell"
            ),
            Self::NoPorts => write!(
                f,
                "what answered has no ports and speaks `conky/cell/1` only: ask it to describe itself, or open a port of a cell that has a board"
            ),
            Self::Cell(e) => write!(f, "{e}"),
            Self::Link(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for Error {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Cell(e) => Some(e),
            Self::Link(e) => Some(e),
            _ => None,
        }
    }
}
