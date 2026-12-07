//! The wire layer's own errors. Each message says what was wrong and what to do next, in one
//! line. An error about a port names it and lists the outputs the board declares.

use core::fmt;

use crate::{MAX_HOPS, message::MAX_BODY};

/// Why a receiving end refused a frame, in the order checked: the first that holds.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Reason {
    /// A line is out of form or too long, or the stream ends inside a message.
    Malformed,
    /// More than 16 hops are declared.
    Hops,
    /// A body of more than 1,048,576 bytes is declared.
    Size,
    /// There is no hop, or the last hop does not run from the opener to this input.
    Route,
    /// A wall would not let the crossing through, or could not pass it on.
    Wall,
    /// The program half of the receiving cell refused a message or was stopped.
    Room,
}

impl Reason {
    /// The word on the wire, after `refused: `.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Malformed => "malformed",
            Self::Hops => "hops",
            Self::Size => "size",
            Self::Route => "route",
            Self::Wall => "wall",
            Self::Room => "room",
        }
    }

    pub(crate) fn from_text(text: &str) -> Option<Self> {
        [
            Self::Malformed,
            Self::Hops,
            Self::Size,
            Self::Route,
            Self::Wall,
            Self::Room,
        ]
        .into_iter()
        .find(|reason| reason.as_str() == text)
    }

    /// What the reason means, and what the sender is to do.
    fn next(self) -> &'static str {
        match self {
            Self::Malformed => {
                "send each message as the line `message <hops> <length>`, a line for each hop, then exactly the body"
            }
            Self::Hops => {
                "send a message that has crossed at most 16 hops, and check that the wires do not form a loop"
            }
            Self::Size => {
                "a body is at most 1,048,576 bytes, so send the body in parts or open a slot, whose stream is bytes"
            }
            Self::Route => {
                "send on a wire whose plug names this input, so that the last hop runs from the opener to it"
            }
            Self::Wall => {
                "ask the holder to admit the sender at that socket, or check what lies beyond it: the wall's plug, and that the cell it leads to is running"
            }
            Self::Room => {
                "the program half of the receiving cell refused the message or was stopped, so read the report of the cell that started it"
            }
        }
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What went wrong, in this layer's own words. The cell's, the port's, the plug's and the link's
/// errors keep their meaning.
#[derive(Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Error {
    /// The port given is not an output or a wall port the board declares.
    NotAnOutput {
        /// The port given.
        port: String,
        /// The outputs the board declares, each as its short name and its name.
        outputs: Vec<String>,
    },
    /// A body is over the limit.
    TooLong {
        /// The length of the body given.
        given: usize,
    },
    /// A message has crossed 16 hops already.
    TooManyHops {
        /// The output or wall port it was to be sent on.
        output: String,
    },
    /// A frame was refused: by this end, when it read one, or by the other, when a finish asked.
    Refused {
        /// The reason.
        reason: Reason,
        /// What was wrong, in one clause.
        detail: String,
    },
    /// The other end answered a finish with something that is neither `done` nor a refusal.
    NotAnAnswer,
    /// The plug layer failed, and keeps its meaning.
    Plug(conky_plug::Error),
    /// The port layer failed, and keeps its meaning.
    Port(conky_port::Error),
    /// The cell failed, and keeps its meaning.
    Cell(conky_cell::Error),
    /// The link failed, and keeps its meaning.
    Link(conky_link::Error),
}

/// The wire layer's result type.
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

impl From<conky_link::Error> for Error {
    fn from(e: conky_link::Error) -> Self {
        Self::Link(e)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAnOutput { port, outputs } => write!(
                f,
                "`{port}` is not an output or a wall port the board declares: open a wire on one of the outputs and wall ports ({}), or declare the port as an `out` or a `wall` port",
                if outputs.is_empty() {
                    "none".to_owned()
                } else {
                    outputs.join("; ")
                }
            ),
            Self::TooLong { given } => write!(
                f,
                "a body of {given} bytes is over the limit of {} bytes: send the body in parts, or open a slot, whose stream is bytes",
                group(MAX_BODY)
            ),
            Self::TooManyHops { output } => write!(
                f,
                "the message has crossed {MAX_HOPS} hops and was not sent on `{output}`: the wires may form a loop, so check the plugs of the cells it passed"
            ),
            Self::Refused { reason, detail } => write!(
                f,
                "a frame was refused with the reason `{reason}` ({detail}): {}",
                reason.next()
            ),
            Self::NotAnAnswer => write!(
                f,
                "the other end answered the finish with neither `done` nor a refusal: it may not take its stream as a wire, so check what answers at that input"
            ),
            Self::Plug(e) => write!(f, "{e}"),
            Self::Port(e) => write!(f, "{e}"),
            Self::Cell(e) => write!(f, "{e}"),
            Self::Link(e) => write!(f, "{e}"),
        }
    }
}

/// A number in decimal with a comma between thousands.
fn group(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

impl core::error::Error for Error {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Plug(e) => Some(e),
            Self::Port(e) => Some(e),
            Self::Cell(e) => Some(e),
            Self::Link(e) => Some(e),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_is_grouped() {
        assert_eq!(group(1_048_576), "1,048,576");
        assert_eq!(group(999), "999");
        assert_eq!(group(1000), "1,000");
    }

    #[test]
    fn a_refusal_said_in_one_line_by_reason() {
        for reason in [
            Reason::Malformed,
            Reason::Hops,
            Reason::Size,
            Reason::Route,
            Reason::Wall,
            Reason::Room,
        ] {
            let line = Error::Refused {
                reason,
                detail: "x".into(),
            }
            .to_string();
            assert!(
                !line.contains('\n') && line.contains(reason.as_str()),
                "{line}"
            );
            assert_eq!(Reason::from_text(reason.as_str()), Some(reason));
        }
    }
}
