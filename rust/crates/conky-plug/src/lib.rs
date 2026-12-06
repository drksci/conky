//! The plug: what fills a cell's slot, where its output leads, and where a crossing at its wall
//! port goes on. Layer 3 of the Rust core.
//!
//! A [`Plug`] is a cell's identity and one of its ports, written `<identity>/<port>`. It is kept
//! as the key `plug` on the entry of a slot, an output or a wall port, in the `ports` field of the cell's
//! own description, beside the key `default`, whose one value at this layer is `none`: nothing
//! answers. So a port that faces out is plugged, unplugged and re-plugged by rewriting one line of a
//! document, and whoever may write the document may rewire the cell. [`plug`] and [`unplug`] make
//! that rewrite through [`Cell::rewrite`](conky_cell::Cell::rewrite), and [`Plugs::of`] reads
//! every output, slot and wall port of a description as plugged or empty, outputs first.
//!
//! A running cell opens a slot with [`open_slot`], with no destination in the call: the stream
//! goes to the cell and port the plug names, at the addresses the caller's [`Settings`] give for
//! that identity, from the cell's own endpoint. A replug takes effect at the next open. An empty
//! slot, or a plug that cannot be opened, gives the slot's default with the reason, and is never
//! an error ([`Filled`]).
//!
//! An output's or a wall port's plug is opened by the wire layer, which builds on [`Plugs`] and [`Settings`]; this
//! crate opens slots only.
//!
//! Nothing here starts a thread, a runtime or a program, and nothing needs a file, a clock or
//! randomness, so the crate builds for the host, the browser and a component, and brings in no
//! network library. A plug names an identity and not a name a person chose, a rewrite keeps no
//! history and is judged by no rule: walls, rooms, meters, the record and the reach are other
//! layers.

mod error;
mod open;
mod plug;
mod plugs;
mod rewire;

pub use error::{Error, Misplaced, Result};
pub use open::{Defaulted, Filled, Settings, Why, open_slot};
pub use plug::Plug;
pub use plugs::{Plugs, Slot, SlotDefault};
pub use rewire::{plug, unplug};
