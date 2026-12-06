//! A board: a cell's complete list of ports, in the standard order.

use conky_cell::{Description, frontmatter, read_identities};
use conky_link::Identity;

use crate::{
    Error, Result,
    error::PortsFault,
    port::{Kind, Port},
};

/// The field of a description that declares the board.
const FIELD: &str = "ports";

/// A cell's ports: every `in`, then every `out`, then every `slot`, then every `wall`, each kind
/// in declared order.
/// No two ports share a name. A board may be empty.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Board {
    ports: Vec<Port>,
}

impl Board {
    /// A board from ports in any order, put into the standard order.
    pub fn new(ports: impl IntoIterator<Item = Port>) -> Result<Self> {
        let mut kept: Vec<Port> = Vec::new();
        for port in ports_in_order(ports) {
            if kept.iter().any(|other| other.name() == port.name()) {
                return Err(Error::NameTwice {
                    name: port.name().to_owned(),
                });
            }
            kept.push(port);
        }
        Ok(Self { ports: kept })
    }

    /// The board a description declares in its `ports` field: none when it has no such field.
    /// A key of an entry that is not `name`, `kind`, `type` or `admit` is skipped; `admit` is
    /// checked and refused where it does not belong.
    pub fn of(description: &Description) -> Result<Self> {
        Ok(read(description)?.0)
    }

    /// Who each `in` and `wall` port of a description admits, by the port's name, in the order
    /// the entries are written. An entry with no `admit` admits nobody. The key is checked as
    /// [`Board::of`] checks it.
    pub fn admitting(description: &Description) -> Result<Vec<(String, Vec<Identity>)>> {
        Ok(read(description)?.1)
    }

    /// The ports in the standard order.
    pub fn ports(&self) -> &[Port] {
        &self.ports
    }

    /// The port of this name.
    pub fn get(&self, name: &str) -> Option<&Port> {
        self.ports.iter().find(|port| port.name() == name)
    }

    /// The short name of a port of this board: the prefix of its kind and its index among the
    /// ports of that kind, from 0, such as `in0`, `out0` and `slot0`.
    pub fn short_name(&self, port: &Port) -> Option<String> {
        let index = self
            .ports
            .iter()
            .filter(|p| p.kind() == port.kind())
            .position(|p| p == port)?;
        Some(format!("{}{index}", port.kind()))
    }

    /// The ports of one kind, in order.
    pub fn of_kind(&self, kind: Kind) -> impl Iterator<Item = &Port> {
        self.ports.iter().filter(move |port| port.kind() == kind)
    }

    /// One line for each port: `in0 greet in text/plain`, the short name, name, kind and type.
    pub fn listing(&self) -> Vec<String> {
        self.ports
            .iter()
            .filter_map(|port| {
                Some(format!(
                    "{} {} {} {}",
                    self.short_name(port)?,
                    port.name(),
                    port.kind(),
                    port.type_label()
                ))
            })
            .collect()
    }

    /// The field of a description that declares this board, with the lines under it, or nothing
    /// for the empty board.
    pub(crate) fn field_text(&self) -> String {
        if self.ports.is_empty() {
            return String::new();
        }
        let entries: Vec<Vec<(&str, &str)>> = self
            .ports
            .iter()
            .map(|port| {
                vec![
                    ("name", port.name()),
                    ("kind", port.kind().as_str()),
                    ("type", port.type_label()),
                ]
            })
            .collect();
        format!("{FIELD}:\n{}", frontmatter::write_entries(&entries))
    }
}

/// Each `in` or `wall` port's name and the identities its entry admits.
type Lists = Vec<(String, Vec<Identity>)>;

/// The board of a description, and each `in` or `wall` entry's `admit`.
fn read(description: &Description) -> Result<(Board, Lists)> {
    let Some(field) = description.field(FIELD) else {
        return Ok((Board::default(), Vec::new()));
    };
    let bad = |fault| Error::BadPorts(PortsFault::Form(fault));
    if !field.value.is_empty() {
        return Err(bad(conky_cell::Fault::NotASequence));
    }
    let mut ports = Vec::new();
    let mut lists = Vec::new();
    for entry in frontmatter::read_entries(field.under).map_err(bad)? {
        let get = |key: &'static str| {
            entry
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.as_str())
                .ok_or(Error::BadPorts(PortsFault::Missing(key)))
        };
        let (name, kind, type_label) = (get("name")?, get("kind")?, get("type")?);
        let port = Kind::from_text(kind).and_then(|kind| Port::new(name, kind, type_label));
        let port = port.map_err(|e| Error::BadPorts(PortsFault::Port(Box::new(e))))?;
        let admit = |why| {
            Error::BadPorts(PortsFault::Admit {
                port: name.to_owned(),
                why,
            })
        };
        let mut keys = entry.iter().filter(|(k, _)| k == "admit");
        match (keys.next(), keys.next()) {
            (None, _) => {
                if matches!(port.kind(), Kind::In | Kind::Wall) {
                    lists.push((name.to_owned(), Vec::new()));
                }
            }
            (Some(_), Some(_)) => return Err(admit("it is written twice")),
            (Some((_, value)), None) => {
                if !matches!(port.kind(), Kind::In | Kind::Wall) {
                    return Err(admit("the port takes nothing in"));
                }
                let list = read_identities(value).ok_or_else(|| {
                    admit("it is not identities separated by one space, none twice")
                })?;
                lists.push((name.to_owned(), list));
            }
        }
        ports.push(port);
    }
    let board = Board::new(ports).map_err(|e| Error::BadPorts(PortsFault::Port(Box::new(e))))?;
    Ok((board, lists))
}

fn ports_in_order(ports: impl IntoIterator<Item = Port>) -> Vec<Port> {
    let ports: Vec<Port> = ports.into_iter().collect();
    [Kind::In, Kind::Out, Kind::Slot, Kind::Wall]
        .into_iter()
        .flat_map(|kind| ports.iter().filter(move |p| p.kind() == kind).cloned())
        .collect()
}
