//! The wall: a cell holds cells. Layer 5 of the Rust core.
//!
//! A holder names the cells it holds in the field `holds` of its own description, one entry for
//! each, holding the key `identity`; [`Wall::of`] reads it, and [`hold`] and [`let_go`] rewrite
//! it through the cell, every other byte kept. The sockets in its wall are its ports of the kind
//! `wall`, each with a `plug` that says where a crossing goes on and an `admit` that says who may
//! cross there; the plug layer and the port layer read those.
//!
//! A cell is started through the wall with [`start`]. A cell started with the description of its
//! holder is a held cell: at the link it admits exactly its holder, the cells beside it and the
//! cells it holds, and it dials only those, whatever its own `admit` lists name, so a cell
//! outside reaches it only through a socket on the holder's board. Every cell started so admits
//! the cells it holds. At each wall port the wall answers: for each stream the port layer let
//! through, it opens a wire on the same wall port to where its plug names, takes the stream as a
//! wire and sends on every message in order, with one hop added from the wall port. A crossing
//! that cannot go on is refused at the socket with the wire's reason `wall` or `hops`, and every
//! refusal at a wall port, by its list or because it cannot go on, is handed to the report the
//! caller gave, as a [`Refusal`], and goes no further.
//!
//! Nothing here starts a thread, a runtime or a program, and nothing needs a file, a clock or
//! randomness, so the crate builds for the host, the browser and a component, and brings in no
//! network library. The wall waits as long as the deadlines of its [`Onward`] and the link allow,
//! which by default is as long as the other end takes. Rooms, meters, rules and records are other
//! layers: a held cell's code is not confined, nothing is counted, a held cell's narrowing is read
//! when it starts, and refusals are kept nowhere. The opener is told `done` at a wall port only
//! when the wire on has been finished and answered `done`, so what an opener's finish says holds
//! for every wall the crossing passed.

mod error;
mod hold;
mod onward;
mod refusal;
mod socket;
mod start;
mod wall;

pub use error::{Error, Result};
pub use hold::{hold, let_go};
pub use onward::Onward;
pub use refusal::{Refusal, Report, Why};
pub use start::start;
pub use wall::Wall;
