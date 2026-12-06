//! Every slot of a description, known as plugged or empty.

use core::fmt;

use conky_cell::{Description, frontmatter};
use conky_port::{Board, Kind, Port, PortsFault};

use crate::{Error, Misplaced, Plug, Result};

/// The field of a description that declares the board, and holds each slot's plug.
const FIELD: &str = "ports";

/// What a slot gives when nothing answers it. At this layer there is one: nothing answers.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SlotDefault {
    /// Nothing answers, and the open says so.
    None,
}

impl SlotDefault {
    /// The default as written in a description.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
        }
    }

    fn from_text(text: &str) -> Option<Self> {
        (text == "none").then_some(Self::None)
    }
}

impl fmt::Display for SlotDefault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One slot: its port and short name, what fills it, and what it gives when nothing does.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Slot {
    port: Port,
    short_name: String,
    plug: Option<Plug>,
    default: SlotDefault,
}

impl Slot {
    /// The slot's port.
    pub fn port(&self) -> &Port {
        &self.port
    }

    /// The slot's short name on its board, such as `slot0`.
    pub fn short_name(&self) -> &str {
        &self.short_name
    }

    /// What fills the slot, or `None` when it is empty.
    pub fn plug(&self) -> Option<&Plug> {
        self.plug.as_ref()
    }

    /// What the slot gives when nothing answers it.
    pub fn default(&self) -> SlotDefault {
        self.default
    }
}

/// The slots of one description, in the standard order. Reading needs nothing but the
/// description, so whoever holds a cell, or is given its description over a link, knows what
/// fills each slot.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Plugs {
    slots: Vec<Slot>,
}

impl Plugs {
    /// Reads the plugs of a description. A `plug` key on an entry that is not a slot's, or whose
    /// value is not a plug, and a `default` that is not `none`, are refused. A cell with no slots
    /// has none.
    pub fn of(description: &Description) -> Result<Self> {
        let board = Board::of(description)?;
        let Some(field) = description.field(FIELD) else {
            return Ok(Self::default());
        };
        // The board was read from the same lines, so they have the form of a sequence.
        let entries = frontmatter::read_entries(field.under)
            .map_err(|fault| conky_port::Error::BadPorts(PortsFault::Form(fault)))?;
        // The plug and the default of each slot's entry, by the slot's name.
        let mut written = Vec::new();
        for entry in &entries {
            let get = |key: &str| {
                entry
                    .iter()
                    .find(|(k, _)| k == key)
                    .map(|(_, v)| v.as_str())
            };
            // The board was read from these entries, so each has a name and a kind.
            let (Some(name), Some(kind)) = (get("name"), get("kind").map(Kind::from_text)) else {
                continue;
            };
            let kind = kind?;
            let misplaced = |why| Error::Misplaced {
                port: name.to_owned(),
                why,
            };
            let plug = match get("plug") {
                None => None,
                Some(_) if kind != Kind::Slot => return Err(misplaced(Misplaced::NotASlot(kind))),
                Some(text) => Some(
                    Plug::from_text(text)
                        .map_err(|e| misplaced(Misplaced::NotAPlug(Box::new(e))))?,
                ),
            };
            let default = match get("default") {
                None => SlotDefault::None,
                Some(text) => SlotDefault::from_text(text).ok_or_else(|| Error::BadDefault {
                    port: name.to_owned(),
                    given: text.to_owned(),
                })?,
            };
            written.push((name, plug, default));
        }
        let slots = board
            .of_kind(Kind::Slot)
            .filter_map(|port| {
                let (_, plug, default) = written.iter().find(|(name, ..)| *name == port.name())?;
                Some(Slot {
                    short_name: board.short_name(port)?,
                    port: port.clone(),
                    plug: plug.clone(),
                    default: *default,
                })
            })
            .collect();
        Ok(Self { slots })
    }

    /// The slots in the standard order.
    pub fn slots(&self) -> &[Slot] {
        &self.slots
    }

    /// The slot of this name.
    pub fn get(&self, name: &str) -> Option<&Slot> {
        self.slots.iter().find(|slot| slot.port.name() == name)
    }

    /// One line for each slot: `slot0 clock` and what fills it, or that it is empty.
    pub fn listing(&self) -> Vec<String> {
        self.slots.iter().map(Slot::line).collect()
    }
}

impl Slot {
    fn line(&self) -> String {
        let filled = self
            .plug
            .as_ref()
            .map_or_else(|| "empty".to_owned(), |plug| format!("plugged to {plug}"));
        format!(
            "{} {} {filled}, default {}",
            self.short_name,
            self.port.name(),
            self.default
        )
    }
}

/// The error for a port that is not a slot of `board`: it names the port and lists the slots.
pub(crate) fn not_a_slot(board: &Board, port: &str) -> Error {
    Error::NotASlot {
        port: port.to_owned(),
        slots: board
            .of_kind(Kind::Slot)
            .filter_map(|slot| Some(format!("{} {}", board.short_name(slot)?, slot.name())))
            .collect(),
    }
}
