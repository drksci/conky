//! The wire: an output wired to another cell's input. Layer 4 of the Rust core.
//!
//! An output is wired by the same line that plugs a slot: the key `plug` on its entry in the
//! `ports` field of the cell's own description, written by the plug layer. A wire is what two
//! descriptions say, that line and the input on the board of the cell it names. This layer reads
//! them and writes neither.
//!
//! A running cell opens a wire with [`open`], on one of its outputs or wall ports and with no destination in
//! the call: one stream on `conky/port/1`, with the port layer's first line, goes where the
//! output's plug names. An output with no plug, or a plug that cannot be opened, gives the
//! output's default with the reason and is never an error ([`Wired`]). An answerer at an input
//! takes the stream it is handed as the receiving end of a wire with [`Receiver::new`]; a stream
//! not taken so stays bytes. An answerer may refuse the stream it took, before any message or
//! after a whole one, with [`Receiver::refuse_with`], and may hold `done` back at the end with
//! [`Receiver::holding_done`] to write it with [`Receiver::done`] once it has decided.
//!
//! What flows along a wire is [`Message`]s, a body and the list of [`Hop`]s it took, framed on
//! the one stream as a text head line `message <hops> <length>`, one line per hop and the body.
//! [`Sender::send`] adds one hop for each crossing, and [`Receiver::receive`] checks the last
//! against the identity the link proved for the opener and its own input. A message crosses at
//! most [`MAX_HOPS`] hops, so a loop of wires stops, and a body is at most [`MAX_BODY`] bytes. A
//! frame that is not one is refused with a [`Reason`], and [`Sender::finish`] waits for the
//! receiving end's `done`, so a finish that succeeds says every message was read. A cut wire is
//! said at both ends, as the link's error.
//!
//! Nothing here starts a thread, a runtime or a program, and nothing needs a file, a clock or
//! randomness, so the crate builds for the host, the browser and a component, and brings in no
//! network library. Walls, rooms and meters are other layers: a hop never crosses a wall, earlier
//! hops are the sender's claim and are not checked, an output is wired to one input, messages
//! flow one way, none is acknowledged on its own, a wire does not open again by itself after a
//! cut, and nothing is counted against a budget.

mod error;
mod frame;
mod message;
mod receive;
mod send;

pub use error::{Error, Reason, Result};
pub use message::{Hop, MAX_BODY, MAX_HOPS, Message};
pub use receive::Receiver;
pub use send::{Sender, Wired, open};
