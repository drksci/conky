//! What a description says of its wall: the cells it holds and its wall ports.

use conky_cell::{Description, frontmatter};
use conky_link::Identity;
use conky_plug::{Plugs, Slot};

use crate::{Error, Result};

/// The field that names the cells a cell holds.
pub(crate) const FIELD: &str = "holds";
/// The key of an entry that holds a cell's identity.
pub(crate) const KEY: &str = "identity";

/// The wall of one description: the cells it holds, and each wall port with its short name, its
/// plug or none, and its default. Reading needs nothing but the description.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Wall {
    holds: Vec<Identity>,
    ports: Vec<Slot>,
}

impl Wall {
    /// Reads the wall of a description. A `holds` that is a single value, an entry with no
    /// `identity` or two, an `identity` that is not one, an identity held twice and the cell's
    /// own are refused. A key of an entry that is not known is skipped. A cell with no `holds`
    /// holds nothing.
    pub fn of(description: &Description) -> Result<Self> {
        let plugs = Plugs::of(description)?;
        Ok(Self {
            holds: holds_of(description)?,
            ports: plugs.wall_ports().to_vec(),
        })
    }

    /// The cells held, in the order written.
    pub fn holds(&self) -> &[Identity] {
        &self.holds
    }

    /// The wall ports, in the standard order, each with its plug and default.
    pub fn ports(&self) -> &[Slot] {
        &self.ports
    }
}

/// The identities the field `holds` lists, or nothing when there is no such field.
pub(crate) fn holds_of(description: &Description) -> Result<Vec<Identity>> {
    let bad = |why| Error::BadHolds { why };
    let Some(field) = description.field(FIELD) else {
        return Ok(Vec::new());
    };
    if !field.value.is_empty() {
        return Err(bad("it is a single value, not a list"));
    }
    let entries = frontmatter::read_entries(field.under)
        .map_err(|_| bad("it is not a block sequence of entries with text values"))?;
    let mut held: Vec<Identity> = Vec::new();
    for entry in &entries {
        let mut keys = entry.iter().filter(|(key, _)| key == KEY);
        let (Some((_, text)), None) = (keys.next(), keys.next()) else {
            return Err(bad("an entry has no `identity`, or has two"));
        };
        let identity =
            Identity::from_text(text).map_err(|_| bad("an `identity` is not an identity"))?;
        if identity == description.identity() {
            return Err(bad("the cell holds itself"));
        }
        if held.contains(&identity) {
            return Err(bad("an identity is held twice"));
        }
        held.push(identity);
    }
    Ok(held)
}
