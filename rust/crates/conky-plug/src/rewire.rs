//! Plug, unplug and replug: each a rewrite of the cell's description that changes one line.

use conky_cell::{Cell, Description, frontmatter};
use conky_link::Endpoint;
use conky_port::{Board, Kind};

use crate::{Plug, Result, plugs::not_a_slot};

/// The key of a slot's entry that holds what fills it.
const KEY: &str = "plug";
const FIELD: &str = "ports";

/// Plugs `slot` of `cell` to `plug`, or re-points it if it was plugged. Only the slot's `plug`
/// line changes. The new description is kept in the cell's home before this returns, and a
/// running cell takes it at its next open of the slot. The cell may be stopped or running.
pub fn plug<E: Endpoint>(cell: &Cell<E>, slot: &str, plug: &Plug) -> Result<()> {
    rewire(cell, slot, Some(plug))
}

/// Empties `slot` of `cell`: its `plug` line is removed. A slot that holds no plug is left as it
/// is and nothing is rewritten.
pub fn unplug<E: Endpoint>(cell: &Cell<E>, slot: &str) -> Result<()> {
    if !Entry::of(&cell.description(), slot)?.plugged {
        return Ok(());
    }
    rewire(cell, slot, None)
}

fn rewire<E: Endpoint>(cell: &Cell<E>, slot: &str, plug: Option<&Plug>) -> Result<()> {
    let mut refused = None;
    let kept = cell.rewrite(|now| {
        rewritten(now, slot, plug).map_err(|e| {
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

/// The text of `now` with the `plug` line of `slot` set, or removed for `None`.
fn rewritten(now: &Description, slot: &str, plug: Option<&Plug>) -> Result<String> {
    let entry = Entry::of(now, slot)?;
    let value = plug.map(Plug::to_text);
    let under = frontmatter::set_key(&entry.under, entry.index, KEY, value.as_deref())
        .map_err(conky_cell::Error::BadFurther)?;
    let new = now.with_field(FIELD, &format!("{FIELD}:\n{under}"))?;
    // An invariant, not a runtime check: a plug changes no port, because only
    // the `plug` key is ever rewritten, so the board after is the board before.
    debug_assert_eq!(Board::of(&new)?, entry.board);
    Ok(new.to_text())
}

/// A slot's entry in the `ports` field of a description.
struct Entry {
    board: Board,
    /// The lines under the `ports` field.
    under: String,
    /// Where the slot's entry is among them, counted from 0 in the order written.
    index: usize,
    plugged: bool,
}

impl Entry {
    /// The entry of `slot`, or the error that says it is not a slot of the board.
    fn of(description: &Description, slot: &str) -> Result<Self> {
        let board = Board::of(description)?;
        if !board.of_kind(Kind::Slot).any(|port| port.name() == slot) {
            return Err(not_a_slot(&board, slot));
        }
        // The board was read from these lines, so the field is there and has the form.
        let under = description
            .field(FIELD)
            .map(|f| f.under)
            .unwrap_or_default();
        let entries = frontmatter::read_entries(under).map_err(conky_cell::Error::BadFurther)?;
        let index = entries
            .iter()
            .position(|entry| entry.iter().any(|(k, v)| k == "name" && v == slot))
            .ok_or_else(|| not_a_slot(&board, slot))?;
        Ok(Self {
            plugged: entries[index].iter().any(|(k, _)| k == KEY),
            under: under.to_owned(),
            index,
            board,
        })
    }
}
