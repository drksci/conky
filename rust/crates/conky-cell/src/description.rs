//! What a cell is: its identity and its name, in one text form a person can read.

use core::fmt;

use conky_link::Identity;

use crate::{Error, Result, error::Fault};

/// The most bytes a description's text form may hold.
pub const LIMIT: usize = 4096;

/// The first line of every description.
const FIRST_LINE: &str = "cell: 1";

/// What a cell is: its identity and its name. It travels; where the cell runs does not appear in
/// it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Description {
    identity: Identity,
    name: String,
}

impl Description {
    /// A description of the cell with this identity and name. The name is checked.
    pub fn new(identity: Identity, name: impl Into<String>) -> Result<Self> {
        let name = name.into();
        check_name(&name)?;
        Ok(Self { identity, name })
    }

    /// Reads the text form. Lines of fields it does not know are skipped.
    pub fn from_text(text: &[u8]) -> Result<Self> {
        if text.len() > LIMIT {
            return Err(Error::TooLong { limit: LIMIT });
        }
        let text = core::str::from_utf8(text).map_err(|_| Error::BadDescription(Fault::NotText))?;
        let mut lines = text.split_inclusive('\n');
        if lines.next() != Some("cell: 1\n") {
            return Err(Error::BadDescription(Fault::FirstLine));
        }
        let (mut identity, mut name) = (None, None);
        for line in lines {
            let line = line
                .strip_suffix('\n')
                .ok_or(Error::BadDescription(Fault::BadLine))?;
            let (field, value) = line
                .split_once(": ")
                .filter(|(field, _)| is_field(field))
                .ok_or(Error::BadDescription(Fault::BadLine))?;
            match field {
                "identity" => once(&mut identity, "identity", value)?,
                "name" => once(&mut name, "name", value)?,
                _ => {}
            }
        }
        let identity = identity.ok_or(Error::BadDescription(Fault::Missing("identity")))?;
        let name = name.ok_or(Error::BadDescription(Fault::Missing("name")))?;
        let identity =
            Identity::from_text(identity).map_err(|_| Error::BadDescription(Fault::Identity))?;
        Self::new(identity, name)
    }

    /// The text form: `cell: 1`, `identity: ...`, `name: ...`, each ended by a line feed.
    pub fn to_text(&self) -> String {
        format!(
            "{FIRST_LINE}\nidentity: {}\nname: {}\n",
            self.identity, self.name
        )
    }

    /// Who the cell is.
    pub fn identity(&self) -> Identity {
        self.identity
    }

    /// What the cell is called. A label, not unique.
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for Description {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.name, self.identity)
    }
}

fn is_field(field: &str) -> bool {
    !field.is_empty() && field.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
}

fn once<'a>(slot: &mut Option<&'a str>, field: &'static str, value: &'a str) -> Result<()> {
    if slot.replace(value).is_some() {
        return Err(Error::BadDescription(Fault::Twice(field)));
    }
    Ok(())
}

/// A name is 1 to 64 characters with no control character and no space at its start or end.
pub(crate) fn check_name(name: &str) -> Result<()> {
    let why = if name.is_empty() {
        "it is empty"
    } else if name.chars().count() > 64 {
        "it is longer than 64 characters"
    } else if name.chars().any(char::is_control) {
        "it holds a control character"
    } else if name.starts_with(char::is_whitespace) || name.ends_with(char::is_whitespace) {
        "it starts or ends with a space"
    } else {
        return Ok(());
    };
    Err(Error::BadName { why })
}
