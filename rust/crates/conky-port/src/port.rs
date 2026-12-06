//! A port: a name, a kind and a type.

use core::fmt;

use crate::{Error, Result};

/// The most characters in a port's name.
pub const MAX_NAME: usize = 32;
/// The most characters in a port's type.
pub const MAX_TYPE: usize = 64;

/// What a port is for.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    /// The cell takes something in there.
    In,
    /// The cell gives something out there.
    Out,
    /// Something else must fill it.
    Slot,
    /// A socket in the cell's wall, taking in on one face and giving out on the other.
    Wall,
}

impl Kind {
    /// The kind as written in a description, and the prefix of a short name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::In => "in",
            Self::Out => "out",
            Self::Slot => "slot",
            Self::Wall => "wall",
        }
    }

    /// Reads a kind: `in`, `out`, `slot` or `wall`.
    pub fn from_text(text: &str) -> Result<Self> {
        match text {
            "in" => Ok(Self::In),
            "out" => Ok(Self::Out),
            "slot" => Ok(Self::Slot),
            "wall" => Ok(Self::Wall),
            other => Err(Error::BadKind {
                given: other.to_owned(),
            }),
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One socket of a cell.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Port {
    name: String,
    kind: Kind,
    type_label: String,
}

impl Port {
    /// A port. The name is 1 to 32 characters of lowercase letters, digits and hyphens that
    /// starts with a letter; the type is 1 to 64 printable ASCII characters with no space.
    pub fn new(name: impl Into<String>, kind: Kind, type_label: impl Into<String>) -> Result<Self> {
        let (name, type_label) = (name.into(), type_label.into());
        check_name(&name)?;
        check_type(&type_label)?;
        Ok(Self {
            name,
            kind,
            type_label,
        })
    }

    /// The name, which a stream names and which does not move when another port is added.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The kind.
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// The type: a label, equal to another only when it is the same characters.
    pub fn type_label(&self) -> &str {
        &self.type_label
    }
}

pub(crate) fn check_name(name: &str) -> Result<()> {
    let why = if name.is_empty() {
        "it is empty"
    } else if name.chars().count() > MAX_NAME {
        "it is longer than 32 characters"
    } else if !name.starts_with(|c: char| c.is_ascii_lowercase()) {
        "it does not start with a lowercase letter"
    } else if !name
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        "it holds a character other than a lowercase letter, a digit or a hyphen"
    } else {
        return Ok(());
    };
    Err(Error::BadName { why })
}

pub(crate) fn check_type(type_label: &str) -> Result<()> {
    let why = if type_label.is_empty() {
        "it is empty"
    } else if type_label.len() > MAX_TYPE {
        "it is longer than 64 characters"
    } else if !type_label.bytes().all(|b| b.is_ascii_graphic()) {
        "it holds a space or a character that is not printable ASCII"
    } else {
        return Ok(());
    };
    Err(Error::BadType { why })
}
