//! The cell: one keyed, named thing with a life of its own. Layer 1 of the Rust core.
//!
//! A cell has two halves. What it is, its [`Description`] (a document in the form of a page that
//! holds its identity and name and what a layer above declares), travels and is given to whoever
//! is admitted and asks. Where it runs (its secret, its addresses, whether it is
//! running) stays on the machine. A [`Home`] keeps a cell between runs: [`MemoryHome`] needs
//! nothing and [`FolderHome`] is two small files. A cell is made once, opened after, and
//! started and stopped as the same one.
//!
//! The cell is generic over the link's `Endpoint`, so one cell runs on either body, and it starts
//! no thread, runtime or program: [`Cell::start`] hands the caller its [`Life`] to drive. It
//! answers one question over a link, on the label [`LABEL`]: describe yourself. See [`ask()`].
//!
//! A layer above adds protocol labels with [`Labels`], dials from the cell's endpoint with
//! [`Cell::dial`] (a [`Dial`] says whom), reads the description as it is now through a [`Current`]
//! handle, and rewrites it with [`Cell::rewrite`], which keeps it whole in the home. All frontmatter is read and written in [`frontmatter`]. Wires, walls, rooms
//! and meters are other layers. A cell is not found by its name.

mod ask;
mod cell;
mod description;
mod dial;
mod error;
pub mod frontmatter;
mod home;
mod labels;
mod life;
mod pool;

pub use ask::ask;
pub use cell::{Admitting, Cell, Current};
pub use description::{Description, LIMIT, read_identities, write_identities};
pub use dial::Dial;
pub use error::{Error, Fault, Result};
#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
pub use home::FolderHome;
pub use home::{Home, MemoryHome};
pub use labels::Labels;
pub use life::Life;
pub use pool::Pool;

/// The protocol label of the one question a cell answers.
pub const LABEL: &str = "conky/cell/1";

#[cfg(test)]
mod tests {
    /// The number of connections a cell holds at once is a constant of this layer.
    #[test]
    fn a_cell_holds_at_most_thirty_two_connections() {
        assert_eq!(crate::life::MAX_HELD, 32);
    }
}
