//! Every output, slot and wall port of a description, known as plugged or empty.

use core::fmt;

use conky_cell::{Description, frontmatter};
use conky_port::{Board, Kind, Port, PortsFault};

use crate::{Error, Misplaced, Plug, Result};

/// The field of a description that declares the board, and holds each slot's plug.
const FIELD: &str = "ports";

/// What an output, a slot or a wall port gives when nothing answers it. At this layer there is one: nothing
/// answers.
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

/// One port that faces out, an output, a slot or a wall port: its port and short name, what it is plugged to,
/// and what it gives when nothing answers.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Slot {
    port: Port,
    short_name: String,
    plug: Option<Plug>,
    default: SlotDefault,
}

impl Slot {
    /// The port.
    pub fn port(&self) -> &Port {
        &self.port
    }

    /// The short name on the board, such as `out0` or `slot0`.
    pub fn short_name(&self) -> &str {
        &self.short_name
    }

    /// What the port is plugged to, or `None` when it is empty.
    pub fn plug(&self) -> Option<&Plug> {
        self.plug.as_ref()
    }

    /// What the port gives when nothing answers it.
    pub fn default(&self) -> SlotDefault {
        self.default
    }
}

/// The outputs, slots and wall ports of one description, outputs first, then slots, then wall
/// ports, each kind in the standard order. Reading needs nothing but the description, so whoever
/// holds a cell, or is given its description over a link, knows where each output leads, what
/// fills each slot and where a crossing at each wall port goes on.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Plugs {
    /// The outputs, then the slots, then the wall ports.
    list: Vec<Slot>,
    /// How many of `list` are outputs.
    outputs: usize,
    /// How many of `list` are outputs or slots.
    slotted: usize,
}

impl Plugs {
    /// Reads the plugs of a description. A `plug` or `default` key on an entry that is not an
    /// output's, a slot's or a wall port's, a `plug` whose value is not a plug, and a `default` that is not
    /// `none`, are refused. A cell with no outputs and no slots has none.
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
            if let (Kind::In, Some(given)) = (kind, get("default")) {
                return Err(Error::BadDefault {
                    port: name.to_owned(),
                    given: given.to_owned(),
                });
            }
            let plug = match get("plug") {
                None => None,
                Some(_) if kind == Kind::In => {
                    return Err(misplaced(Misplaced::NotFacingOut(kind)));
                }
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
        let mut list = Vec::new();
        let (mut outputs, mut slotted) = (0, 0);
        for kind in [Kind::Out, Kind::Slot, Kind::Wall] {
            for port in board.of_kind(kind) {
                let Some((_, plug, default)) =
                    written.iter().find(|(name, ..)| *name == port.name())
                else {
                    continue;
                };
                let Some(short_name) = board.short_name(port) else {
                    continue;
                };
                list.push(Slot {
                    short_name,
                    port: port.clone(),
                    plug: plug.clone(),
                    default: *default,
                });
            }
            match kind {
                Kind::Out => outputs = list.len(),
                Kind::Slot => slotted = list.len(),
                _ => {}
            }
        }
        Ok(Self {
            list,
            outputs,
            slotted,
        })
    }

    /// Every output, then every slot, then every wall port, in the standard order.
    pub fn ports(&self) -> &[Slot] {
        &self.list
    }

    /// The outputs in the standard order.
    pub fn outputs(&self) -> &[Slot] {
        &self.list[..self.outputs]
    }

    /// The slots in the standard order.
    pub fn slots(&self) -> &[Slot] {
        &self.list[self.outputs..self.slotted]
    }

    /// The wall ports in the standard order.
    pub fn wall_ports(&self) -> &[Slot] {
        &self.list[self.slotted..]
    }

    /// The output, slot or wall port of this name.
    pub fn get(&self, name: &str) -> Option<&Slot> {
        self.list.iter().find(|slot| slot.port.name() == name)
    }

    /// One line for each output, slot and wall port: `out0 news`, `slot0 clock` or `wall0 door`
    /// and what it is plugged to, or that it is empty.
    pub fn listing(&self) -> Vec<String> {
        self.list.iter().map(Slot::line).collect()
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

/// The error for a port that is not an output, a slot or a wall port of `board`: it names the
/// port and lists them.
pub(crate) fn not_facing_out(board: &Board, port: &str) -> Error {
    Error::NotFacingOut {
        port: port.to_owned(),
        ports: board
            .of_kind(Kind::Out)
            .chain(board.of_kind(Kind::Slot))
            .chain(board.of_kind(Kind::Wall))
            .filter_map(|p| Some(format!("{} {}", board.short_name(p)?, p.name())))
            .collect(),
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
