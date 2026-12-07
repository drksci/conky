//! Opening a wire on an output or a wall port, and sending along it.

use core::{
    future::{Future, poll_fn},
    pin::pin,
    task::Poll,
};

use conky_cell::{Cell, Dial, Error as CellError};
use conky_link::{Connection, Endpoint, StreamReader, StreamWriter};
use conky_plug::{Defaulted, Plug, Plugs, Settings, Why};
use conky_port::{Opened, open_from};

use crate::{Error, Hop, MAX_BODY, MAX_HOPS, Message, Reason, Result, frame};

/// The most bytes the opener reads for the answer to its finish.
const MAX_ANSWER: usize = 32;

/// What opening a wire gave.
#[derive(Debug)]
pub enum Wired<C: Connection> {
    /// The stream reached the input the output's plug names.
    Open(Sender<C>, Plug),
    /// The output gave its default, and says why.
    Default(Defaulted),
}

/// The opening end of a wire: one stream on one connection, on which messages are sent one after
/// another. It is finished with [`finish`](Self::finish), which closes the connection.
#[derive(Debug)]
pub struct Sender<C: Connection> {
    opened: Opened<C>,
    /// The output the wire leaves by, as a plug of the sending cell.
    from: Plug,
    /// The input the wire reaches.
    to: Plug,
}

/// Opens a wire on `output`, an output or a wall port of the running `cell`, with no destination
/// in the call. The plug is
/// read from the cell's description as it is now, the addresses for its identity come from
/// `settings`, and the stream is opened from the output, so the type sent is the output's and the
/// dial is made from the cell's own endpoint. An output that holds no plug makes no dial. A plug
/// that cannot be opened (no address, nothing listening, not admitted, refused, or no answer
/// before `deadline`) gives the output's default with the plug and the error, and is not an
/// error. The order tried is the plug, then the default, which needs nothing.
///
/// A port that is not an output or a wall port of the board, and a cell that is not running, are
/// errors.
pub async fn open<E: Endpoint>(
    cell: &Cell<E>,
    output: &str,
    settings: &Settings,
    deadline: impl Future<Output = ()> + Send,
) -> Result<Wired<E::Connection>> {
    let plugs = Plugs::of(&cell.description())?;
    let facing = || plugs.outputs().iter().chain(plugs.wall_ports());
    let Some(entry) = facing().find(|e| e.port().name() == output) else {
        return Err(Error::NotAnOutput {
            port: output.to_owned(),
            outputs: facing()
                .map(|e| format!("{} {}", e.short_name(), e.port().name()))
                .collect(),
        });
    };
    if !cell.is_running() {
        return Err(Error::Cell(CellError::NotRunning));
    }
    let defaulted = |tried, why| {
        Ok(Wired::Default(Defaulted {
            port: output.to_owned(),
            kind: entry.port().kind(),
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
    match open_from(cell, output, dial, plug.port(), deadline).await {
        Ok(opened) => Ok(Wired::Open(
            Sender {
                opened,
                from: Plug::new(cell.identity(), output)?,
                to: plug.clone(),
            },
            plug.clone(),
        )),
        Err(e) => defaulted(Some(plug.clone()), Why::Failed(e)),
    }
}

impl<C: Connection> Sender<C> {
    /// Sends a message: one hop is added to the end of its hops, the sending cell's identity and
    /// output and then the wire's plug, and the frame is written. The limits are checked before
    /// any byte is written, and a message refused for one of them leaves the wire open.
    pub async fn send(&mut self, mut message: Message) -> Result<()> {
        if message.body().len() > MAX_BODY {
            return Err(Error::TooLong {
                given: message.body().len(),
            });
        }
        if message.hops().len() >= MAX_HOPS {
            return Err(Error::TooManyHops {
                output: self.from.port().to_owned(),
            });
        }
        message.push_hop(Hop {
            from: self.from.clone(),
            to: self.to.clone(),
        });
        self.opened.stream.write(&frame::encode(&message)).await?;
        Ok(())
    }

    /// Finishes the writing side and waits, until `deadline`, for the receiving end's answer:
    /// `done` is success and says every message was taken off the stream, `refused: <reason>` is
    /// an error with the reason, and a cut, a close or the deadline is the link's error. The
    /// connection is closed when this returns.
    pub async fn finish(mut self, deadline: impl Future<Output = ()>) -> Result<()> {
        let outcome = race(deadline, async {
            self.opened.stream.finish().await?;
            answer(&mut self.opened.stream).await
        })
        .await;
        self.opened.connection.close().await;
        outcome
    }

    /// Closes the wire's connection without finishing it. The receiving end gives an error, and
    /// not the end of the stream.
    pub async fn close(self) {
        self.opened.connection.close().await;
    }

    /// The connection the wire runs on.
    pub fn connection(&self) -> &C {
        &self.opened.connection
    }
}

/// Reads the answer: one line of at most 32 bytes.
async fn answer<R: StreamReader>(reader: &mut R) -> Result<()> {
    let mut line = Vec::new();
    let mut byte = [0u8; 1];
    while line.len() < MAX_ANSWER {
        match reader.read(&mut byte).await? {
            Some(_) if byte[0] == b'\n' => {
                let text = String::from_utf8(line).map_err(|_| Error::NotAnAnswer)?;
                if text == "done" {
                    return Ok(());
                }
                let reason = text
                    .strip_prefix("refused: ")
                    .and_then(Reason::from_text)
                    .ok_or(Error::NotAnAnswer)?;
                return Err(Error::Refused {
                    reason,
                    detail: "the receiving end refused a frame".to_owned(),
                });
            }
            Some(_) => line.push(byte[0]),
            None => break,
        }
    }
    Err(Error::NotAnAnswer)
}

/// Runs `work`; if `deadline` finishes first the work is dropped and the link's time-out is
/// returned.
async fn race<T>(
    deadline: impl Future<Output = ()>,
    work: impl Future<Output = Result<T>>,
) -> Result<T> {
    let mut work = pin!(work);
    let mut deadline = pin!(deadline);
    poll_fn(|cx| {
        if let Poll::Ready(done) = work.as_mut().poll(cx) {
            return Poll::Ready(done);
        }
        if deadline.as_mut().poll(cx).is_ready() {
            return Poll::Ready(Err(conky_link::Error::TimedOut.into()));
        }
        Poll::Pending
    })
    .await
}
