//! The port: a cell's board of named, typed sockets. Layer 2 of the Rust core.
//!
//! A [`Port`] is a name, a [`Kind`] (`in`, `out` or `slot`) and a type, which is a label. A
//! [`Board`] is a cell's ports in the standard order, inputs then outputs then slots, each with
//! a short name such as `in0`. The board is declared in the cell's description, in its `ports`
//! field, and is read from there: [`make`] writes it and [`Board::of`] reads it. Whoever may ask
//! a cell to describe itself learns its board with [`ports_of`].
//!
//! A cell started with [`start`] accepts connections on `conky/cell/1` and [`LABEL`] only. On a
//! stream for [`LABEL`] the opener's first line names a port and a type. The cell answers `ok`
//! and hands the stream to what answers at that port, or refuses with a reason and its
//! description, so the opener is told which ports exist. A running cell opens a port of another
//! cell with [`open_from`], from one of its own outputs or slots; a bare endpoint of the link
//! uses [`open`]. A [`Dial`](conky_cell::Dial) says whom to dial.
//!
//! Nothing here starts a thread, a runtime or a program, and nothing needs a file, a clock or
//! randomness, so the crate builds for the host, the browser and a component. Slots hold
//! nothing of their own, a stream is bytes, and a type is not checked against the bytes: walls,
//! rooms and meters are other layers, the plug layer writes what fills a slot or where an output
//! leads, and the wire layer frames messages on a stream.

mod admit;
mod answer;
mod board;
mod error;
mod open;
mod port;

pub use admit::admit;
pub use answer::{Answerers, Incoming, Refusal, Report, start, start_with};
pub use board::Board;
pub use error::{Error, Listed, PortsFault, Reason, Result};
pub use open::{Opened, open, open_from, ports_of};
pub use port::{Kind, MAX_NAME, MAX_TYPE, Port};

use conky_cell::{Cell, Home};
use conky_link::Endpoint;

/// The protocol label on which a port is opened.
pub const LABEL: &str = "conky/port/1";

/// The most bytes in the first line of a stream: a name, a space, a type and a line feed.
pub const MAX_FIRST_LINE: usize = MAX_NAME + 1 + MAX_TYPE + 1;

/// The most streams of one connection that are answered at once.
pub const MAX_STREAMS: usize = 32;

/// The most bytes the opener reads for the line that answers its first.
pub(crate) const MAX_ANSWER_LINE: usize = 32;

/// Makes a stopped cell whose description declares `board` in its `ports` field, and has `body`
/// (empty, or Markdown ended by a line feed). A description that would be longer than the cell's
/// limit is refused and nothing is written to the home.
pub fn make<E: Endpoint>(
    home: impl Home,
    name: &str,
    secret: [u8; 32],
    board: &Board,
    body: &str,
) -> Result<Cell<E>> {
    Cell::make_with(home, name, secret, &board.field_text(), body).map_err(|e| match e {
        conky_cell::Error::BadFurther(conky_cell::Fault::TooLong) => Error::TooLong {
            limit: conky_cell::LIMIT,
        },
        other => other.into(),
    })
}

#[cfg(test)]
mod tests {
    /// The most streams of a connection and the longest first line are constants of this layer.
    #[test]
    fn the_limits_are_constants() {
        assert_eq!(crate::MAX_STREAMS, 32);
        assert_eq!(crate::MAX_FIRST_LINE, 98);
    }
}
