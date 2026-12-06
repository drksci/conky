//! Plug, unplug and replug: each a rewrite of the cell's description that changes one line.

use conky_cell::{Cell, Description, frontmatter};
use conky_link::Endpoint;
use conky_port::{Board, Kind};

use crate::{Plug, Result, plugs::not_facing_out};

/// The key of an entry that holds what fills a slot or where an output leads.
const KEY: &str = "plug";
const FIELD: &str = "ports";

/// Plugs `port`, an output, a slot or a wall port of `cell`, to `plug`, or re-points it if it was plugged.
/// Only the port's `plug` line changes. The new description is kept in the cell's home before
/// this returns, and a running cell takes it at its next open of the port. The cell may be
/// stopped or running.
pub fn plug<E: Endpoint>(cell: &Cell<E>, port: &str, plug: &Plug) -> Result<()> {
    rewire(cell, port, Some(plug))
}

/// Empties `port`, an output, a slot or a wall port of `cell`: its `plug` line is removed. A port that holds
/// no plug is left as it is and nothing is rewritten.
pub fn unplug<E: Endpoint>(cell: &Cell<E>, port: &str) -> Result<()> {
    if !Entry::of(&cell.description(), port)?.plugged {
        return Ok(());
    }
    rewire(cell, port, None)
}

fn rewire<E: Endpoint>(cell: &Cell<E>, port: &str, plug: Option<&Plug>) -> Result<()> {
    let mut refused = None;
    let kept = cell.rewrite(|now| {
        rewritten(now, port, plug).map_err(|e| {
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

/// The text of `now` with the `plug` line of `port` set, or removed for `None`.
fn rewritten(now: &Description, port: &str, plug: Option<&Plug>) -> Result<String> {
    let entry = Entry::of(now, port)?;
    let value = plug.map(Plug::to_text);
    let under = frontmatter::set_key(&entry.under, entry.index, KEY, value.as_deref())
        .map_err(conky_cell::Error::BadFurther)?;
    let new = now.with_field(FIELD, &format!("{FIELD}:\n{under}"))?;
    // An invariant, not a runtime check: a plug changes no port, because only
    // the `plug` key is ever rewritten, so the board after is the board before.
    debug_assert_eq!(Board::of(&new)?, entry.board);
    Ok(new.to_text())
}

/// The entry of an output, a slot or a wall port in the `ports` field of a description.
struct Entry {
    board: Board,
    /// The lines under the `ports` field.
    under: String,
    /// Where the port's entry is among them, counted from 0 in the order written.
    index: usize,
    plugged: bool,
}

impl Entry {
    /// The entry of `port`, or the error that says it is not an output, a slot or a wall port of the board.
    fn of(description: &Description, port: &str) -> Result<Self> {
        let board = Board::of(description)?;
        if !board
            .of_kind(Kind::Out)
            .chain(board.of_kind(Kind::Slot))
            .chain(board.of_kind(Kind::Wall))
            .any(|p| p.name() == port)
        {
            return Err(not_facing_out(&board, port));
        }
        // The board was read from these lines, so the field is there and has the form.
        let under = description
            .field(FIELD)
            .map(|f| f.under)
            .unwrap_or_default();
        let entries = frontmatter::read_entries(under).map_err(conky_cell::Error::BadFurther)?;
        let index = entries
            .iter()
            .position(|entry| entry.iter().any(|(k, v)| k == "name" && v == port))
            .ok_or_else(|| not_facing_out(&board, port))?;
        Ok(Self {
            plugged: entries[index].iter().any(|(k, _)| k == KEY),
            under: under.to_owned(),
            index,
            board,
        })
    }
}
