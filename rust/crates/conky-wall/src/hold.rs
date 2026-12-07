//! Holding and letting go: one entry of `holds`, added or removed through the cell.

use conky_cell::{Cell, Description, Fault, frontmatter};
use conky_link::{Endpoint, Identity};

use crate::{
    Error, Result,
    wall::{FIELD, KEY, holds_of},
};

/// Adds `identity` to the cells `cell` holds, as the last entry of `holds`, and adds the field as
/// the last field when there is none. Every other byte stays. The new description is kept in the
/// cell's home before this returns. The cell's own identity, and one it holds already, are
/// refused and nothing is rewritten. A held cell is admitted by the holder from its next
/// connection, and is started through the wall with the holder's description.
pub fn hold<E: Endpoint>(cell: &Cell<E>, identity: Identity) -> Result<()> {
    rewrite(cell, |now| {
        let held = holds_of(now)?;
        if identity == now.identity() {
            return Err(Error::HoldSelf { identity });
        }
        if held.contains(&identity) {
            return Err(Error::AlreadyHeld { identity });
        }
        let under = now.field(FIELD).map_or("", |field| field.under);
        let entry = frontmatter::write_entries(&[vec![(KEY, &identity.to_text())]]);
        Ok(now.with_field(FIELD, &format!("{FIELD}:\n{under}{entry}"))?)
    })
}

/// Removes `identity` from the cells `cell` holds: its entry is removed, and the field with its
/// last entry. Every other byte stays. An identity that is not held is refused.
pub fn let_go<E: Endpoint>(cell: &Cell<E>, identity: Identity) -> Result<()> {
    rewrite(cell, |now| {
        if !holds_of(now)?.contains(&identity) {
            return Err(Error::NotHeld { identity });
        }
        let under = now.field(FIELD).map_or("", |field| field.under);
        let entries = frontmatter::read_entries(under).map_err(bad)?;
        let index = entries
            .iter()
            .position(|entry| {
                entry
                    .iter()
                    .any(|(k, v)| k == KEY && *v == identity.to_text())
            })
            .ok_or(Error::NotHeld { identity })?;
        // Each entry is the lines from one `- ` to the next.
        let mut groups: Vec<String> = Vec::new();
        for line in under.split_inclusive('\n') {
            match groups.last_mut() {
                Some(last) if !line.starts_with("- ") => last.push_str(line),
                _ => groups.push(line.to_owned()),
            }
        }
        groups.remove(index);
        let lines = if groups.is_empty() {
            String::new()
        } else {
            format!("{FIELD}:\n{}", groups.concat())
        };
        Ok(now.with_field(FIELD, &lines)?)
    })
}

fn bad(fault: Fault) -> Error {
    Error::Cell(conky_cell::Error::BadFurther(fault))
}

/// Rewrites the description through the cell, keeping this layer's own error.
fn rewrite<E: Endpoint>(
    cell: &Cell<E>,
    change: impl FnOnce(&Description) -> Result<Description>,
) -> Result<()> {
    let mut refused = None;
    let kept = cell.rewrite(|now| {
        change(now).map(|new| new.to_text()).map_err(|e| {
            let why = e.to_string();
            refused = Some(e);
            conky_cell::Error::BadRewrite { why }
        })
    });
    match (kept, refused) {
        (_, Some(e)) => Err(e),
        (other, None) => Ok(other?),
    }
}
