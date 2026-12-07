//! The room: a cell's program half, and what it may reach. Layer 6 of the Rust core. This part
//! holds the two documents, the rewrite that names a program, and a start that needs no engine.
//!
//! A cell names its program half in its description, in two fields: `program`, the digest of a
//! component's bytes written `sha256:` and 64 lowercase hexadecimal characters, and `answers`,
//! the interface the component answers, `conky:room/cell@0.1.0`. [`Program::of`] reads them,
//! [`Program::digest_of`] gives the digest of bytes, and [`name`] rewrites them through the cell.
//! A machine says which rooms it offers in the field `rooms` of its local document, read by
//! [`Rooms::of`]: one entry for each kind, in the order to try, each with a `kind`.
//!
//! [`start`] starts a cell through the wall ([`conky_wall::start`]) and says the room used: a
//! cell with no program runs the starter's code and is `unconfined`; a cell whose program cannot
//! run here (its bytes were not handed in, this build has no engine, or the machine offers no
//! component room) is still started, with no answerers, so its inputs are refused `unanswered`,
//! and the room is `none` with the reason. The room is handed to the starter's [`Report`].
//!
//! The interface is `wit/room.wit`. The component room runs a program half in WebAssembly behind
//! the feature `wasmtime`: the engine is made, the component checked against the interface and
//! instantiated against a linker that defines the board and makes every other import a trap, and
//! each input of the cell answers by calling the component's `take`, one call at a time. A trap
//! stops the cell, and an error refuses the stream with the reason `room`.
//!
//! Nothing here starts a thread, a runtime or a program, and nothing needs a file, a clock or
//! randomness, so the crate builds for the host, the browser and a component, and brings in no
//! engine and no network library by default.

mod component;
mod error;
mod program;
mod room;
mod rooms;
mod start;

pub use error::{Error, Result};
pub use program::{Program, name};
pub use room::{Kind, Report, Room, Said};
pub use rooms::Rooms;
pub use start::start;

/// The one interface a program half answers at this layer.
pub const ANSWERS: &str = "conky:room/cell@0.1.0";
