//! The receiving end of a wire.

use conky_link::{Identity, Stream, StreamWriter};
use conky_port::Incoming;

use crate::{
    Error, Message, Reason, Result,
    frame::{self, Fault},
};

/// What a receiving end has come to.
#[derive(Debug)]
enum State {
    /// Frames are being read.
    Reading,
    /// The opener finished after a whole message, and `done` was written.
    Ended,
    /// The opener finished after a whole message, and `done` is held back for the answerer.
    Finished,
    /// A frame was refused or the link failed, and the error is given again to each later call.
    Over(Error),
}

/// The receiving end of a wire: what an answerer at an input makes of the stream it is handed, to
/// receive messages from it. Taking the stream as a wire is the answerer's choice, made in code;
/// a stream not taken so stays bytes.
#[derive(Debug)]
pub struct Receiver<S: Stream> {
    reader: S::Reader,
    writer: S::Writer,
    /// The input the stream was opened to.
    port: String,
    /// The identity the link proved for the opener.
    opener: Identity,
    /// The identity of the cell this end belongs to.
    own: Identity,
    /// Whether `done` is held back at the end, for the answerer to write or to refuse.
    holding: bool,
    state: State,
}

impl<S: Stream> Receiver<S> {
    /// The receiving end of the wire `incoming` is the stream of, at the cell with identity
    /// `identity`.
    pub fn new(incoming: Incoming<S>, identity: Identity) -> Self {
        let (reader, writer) = incoming.stream.split();
        Self {
            reader,
            writer,
            port: incoming.port,
            opener: incoming.opener,
            own: identity,
            holding: false,
            state: State::Reading,
        }
    }

    /// Holds back `done` at the end of the stream: [`receive`](Self::receive) gives `None` when
    /// the opener finished, and writes nothing. The answerer then writes `done` with
    /// [`done`](Self::done), or refuses the stream with [`refuse_with`](Self::refuse_with), so
    /// that what the opener's finish says is what the answerer decided once it had passed every
    /// message on.
    #[must_use]
    pub fn holding_done(mut self) -> Self {
        self.holding = true;
        self
    }

    /// Writes `done` and finishes the writing side, after the end of a stream whose `done` was
    /// held back with [`holding_done`](Self::holding_done). Nothing is written at any other time.
    pub async fn done(&mut self) {
        if matches!(self.state, State::Finished) {
            // The opener may have gone as it was told `done`; nothing more is to be said.
            let _ = self.writer.write(b"done\n").await;
            let _ = self.writer.finish().await;
            self.state = State::Ended;
        }
    }

    /// The next message, with every hop it arrived with, or `None` for the end: the opener
    /// finished the stream after a whole message, and `done` has been written to it. A frame that
    /// is not one is refused: `refused: <reason>` is written, the writing side is finished, and
    /// nothing more is read; the error gives the reason, and so does each later call. A failed
    /// link is the link's error, never the end.
    ///
    /// The call is not to be dropped half way: bytes it has read are not given back.
    pub async fn receive(&mut self) -> Result<Option<Message>> {
        match &self.state {
            State::Ended | State::Finished => return Ok(None),
            State::Over(e) => return Err(e.clone()),
            State::Reading => {}
        }
        match frame::read(&mut self.reader).await {
            Ok(Some(message)) => match self.route(&message) {
                Ok(()) => Ok(Some(message)),
                Err(detail) => Err(self.refuse(Reason::Route, detail).await),
            },
            Ok(None) => {
                self.state = State::Finished;
                if !self.holding {
                    self.done().await;
                }
                Ok(None)
            }
            Err(Fault::Refuse(reason, detail)) => Err(self.refuse(reason, detail).await),
            Err(Fault::Link(e)) => {
                let error = Error::Link(e);
                self.state = State::Over(error.clone());
                Err(error)
            }
        }
    }

    /// Refuses the stream with a reason of the answerer's own, before any message or after a
    /// whole one: `refused: <reason>` is written, the writing side is finished, and nothing more
    /// is read. The error gives the reason and `detail`, and so does each later call of
    /// [`receive`](Self::receive). A stream already over, or already ended by `done`, is not
    /// written to again; one whose `done` is held back may still be refused.
    pub async fn refuse_with(&mut self, reason: Reason, detail: impl Into<String>) -> Error {
        match &self.state {
            State::Over(e) => e.clone(),
            State::Ended => Error::Refused {
                reason,
                detail: detail.into(),
            },
            State::Reading | State::Finished => self.refuse(reason, detail.into()).await,
        }
    }

    /// Whether the last hop runs from the opener to this input, or what is wrong with it.
    fn route(&self, message: &Message) -> core::result::Result<(), String> {
        let Some(hop) = message.hops().last() else {
            return Err("the message has no hop, so there is no last hop to check".to_owned());
        };
        if hop.from.identity() == self.opener
            && hop.to.identity() == self.own
            && hop.to.port() == self.port
        {
            Ok(())
        } else {
            Err(format!(
                "the last hop does not run from the opener to `{}`",
                self.port
            ))
        }
    }

    /// Writes the refusal, finishes the writing side and gives the error.
    async fn refuse(&mut self, reason: Reason, detail: String) -> Error {
        let line = format!("refused: {}\n", reason.as_str());
        if self.writer.write(line.as_bytes()).await.is_ok() {
            let _ = self.writer.finish().await;
        }
        let error = Error::Refused { reason, detail };
        self.state = State::Over(error.clone());
        error
    }
}
