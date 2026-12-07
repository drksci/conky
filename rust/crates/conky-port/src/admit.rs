//! Who may open an `in` or `wall` port: one `admit` line on its entry, rewritten through the cell.

use conky_cell::{Cell, Description, frontmatter, write_identities};
use conky_link::{Endpoint, Identity};

use crate::{Board, Error, Kind, Result};

const KEY: &str = "admit";
const FIELD: &str = "ports";

/// Sets who may open `port`, an `in` or `wall` port of `cell`: its `admit` line is replaced in
/// place, added as the entry's last line when there is none, and removed for an empty list.
/// Every other byte stays. The new description is kept in the cell's home before this returns,
/// and a running cell reads it at its next stream. The cell may be stopped or running.
pub fn admit<E: Endpoint>(cell: &Cell<E>, port: &str, identities: &[Identity]) -> Result<()> {
    let mut seen = Vec::new();
    for identity in identities {
        if seen.contains(identity) {
            return Err(Error::BadPorts(crate::PortsFault::Admit {
                port: port.to_owned(),
                why: "it is not identities separated by one space, none twice",
            }));
        }
        seen.push(*identity);
    }
    let mut refused = None;
    let kept = cell.rewrite(|now| {
        rewritten(now, port, identities).map_err(|e| {
            let said = e.to_string();
            refused = Some(e);
            conky_cell::Error::BadRewrite { why: said }
        })
    });
    match (kept, refused) {
        (_, Some(e)) => Err(e),
        (other, None) => Ok(other?),
    }
}

fn rewritten(now: &Description, port: &str, identities: &[Identity]) -> Result<String> {
    let board = Board::of(now)?;
    let not_taking_in = || Error::NotAdmitting {
        port: port.to_owned(),
        ports: board
            .ports()
            .iter()
            .filter(|p| matches!(p.kind(), Kind::In | Kind::Wall))
            .filter_map(|p| Some(format!("{} {}", board.short_name(p)?, p.name())))
            .collect(),
    };
    if !board
        .ports()
        .iter()
        .any(|p| p.name() == port && matches!(p.kind(), Kind::In | Kind::Wall))
    {
        return Err(not_taking_in());
    }
    // The board was read from these lines, so the field is there and has the form.
    let under = now.field(FIELD).map(|f| f.under).unwrap_or_default();
    let entries = frontmatter::read_entries(under).map_err(conky_cell::Error::BadFurther)?;
    let index = entries
        .iter()
        .position(|entry| entry.iter().any(|(k, v)| k == "name" && v == port))
        .ok_or_else(not_taking_in)?;
    let value = (!identities.is_empty()).then(|| write_identities(identities));
    let under = frontmatter::set_key(under, index, KEY, value.as_deref())
        .map_err(conky_cell::Error::BadFurther)?;
    let new = now.with_field(FIELD, &format!("{FIELD}:\n{under}"))?;
    debug_assert_eq!(Board::of(&new)?, board);
    Ok(new.to_text())
}
