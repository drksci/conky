//! What a cell is: its identity and its name, and what the layers above declare of it, in one
//! document in the form of a page that a person can read.

use core::fmt;

use conky_link::Identity;

use crate::{
    Error, Result,
    error::Fault,
    frontmatter::{self, Field},
};

/// The most bytes a description's text form may hold.
pub const LIMIT: usize = 4096;

/// The fields a description holds itself, which a layer above may not declare again.
const OWN: [&str; 3] = ["cell", "identity", "name"];

/// What a cell is. It travels; where the cell runs does not appear in it. It is a document in the
/// form of a page: frontmatter between two `---` lines, then a Markdown body. The cell reads
/// `cell`, `identity` and `name` and keeps every other field, and the body, as written.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Description {
    text: String,
    identity: Identity,
    name: String,
    /// Where the frontmatter ends in `text`, and where the body begins.
    front_end: usize,
    body_at: usize,
}

impl Description {
    /// A description of the cell with this identity and name, with no further field and no body.
    /// The name is checked.
    pub fn new(identity: Identity, name: impl Into<String>) -> Result<Self> {
        Self::with(identity, name, "", "")
    }

    /// A description with further fields, each a field line and the lines under it as a layer
    /// above writes them, and a body. A further field named `cell`, `identity` or `name`, one
    /// given twice, lines that are not fields, a body that does not end with a line feed and a
    /// description of more than [`LIMIT`] bytes are refused.
    pub fn with(
        identity: Identity,
        name: impl Into<String>,
        fields: &str,
        body: &str,
    ) -> Result<Self> {
        let name = name.into();
        check_name(&name)?;
        let refused = |fault| Error::BadFurther(fault);
        for field in frontmatter::fields(fields).map_err(refused)? {
            if let Some(own) = OWN.iter().find(|own| **own == field.name) {
                return Err(refused(Fault::Reserved(own)));
            }
        }
        frontmatter::validate(fields).map_err(refused)?;
        check_admit(&frontmatter::fields(fields).map_err(refused)?).map_err(refused)?;
        if !body.is_empty() && !body.ends_with('\n') {
            return Err(refused(Fault::BodyNotEnded));
        }
        let head = format!(
            "---\ncell: 1\nidentity: {}\nname: {}\n{fields}---\n",
            frontmatter::write_value(&identity.to_text()),
            frontmatter::write_value(&name),
        );
        if head.len() + body.len() > LIMIT {
            return Err(refused(Fault::TooLong));
        }
        Ok(Self {
            front_end: head.len() - "---\n".len(),
            body_at: head.len(),
            text: head + body,
            identity,
            name,
        })
    }

    /// The same description with one further field's lines replaced: `lines` is the field line
    /// and the lines under it, every line ended by a line feed, put in the place of the field of
    /// that `name`, or added after the last field when the description has none; empty `lines`
    /// remove the field. Every other byte is kept. The fields `cell`, `identity` and `name` are
    /// refused, and so is a result that has not the form of a description or is over [`LIMIT`].
    pub fn with_field(&self, name: &str, lines: &str) -> Result<Self> {
        let refused = |fault| Error::BadFurther(fault);
        if let Some(own) = OWN.iter().find(|own| **own == name) {
            return Err(refused(Fault::Reserved(own)));
        }
        let given = frontmatter::fields(lines).map_err(refused)?;
        if given.len() > 1 || given.first().is_some_and(|field| field.name != name) {
            return Err(refused(Fault::BadLine));
        }
        let mut front = String::new();
        let mut placed = lines.is_empty();
        for field in frontmatter::fields(self.frontmatter()).map_err(refused)? {
            if field.name == name {
                front.push_str(lines);
                placed = true;
            } else {
                let space = if field.value.is_empty() { "" } else { " " };
                front.push_str(&format!(
                    "{}:{space}{}\n{}",
                    field.name, field.value, field.under
                ));
            }
        }
        if !placed {
            front.push_str(lines);
        }
        let text = format!("---\n{front}---\n{}", self.body());
        Self::from_text(text.as_bytes()).map_err(|e| match e {
            Error::TooLong { .. } => refused(Fault::TooLong),
            other => other,
        })
    }

    /// Reads the text form. A field it does not know is kept, with the lines under it.
    pub fn from_text(text: &[u8]) -> Result<Self> {
        if text.len() > LIMIT {
            return Err(Error::TooLong { limit: LIMIT });
        }
        let text = core::str::from_utf8(text).map_err(|_| Error::BadDescription(Fault::NotText))?;
        let bad = Error::BadDescription;
        let (front, body) = frontmatter::split(text).map_err(bad)?;
        if !body.is_empty() && !body.ends_with('\n') {
            return Err(bad(Fault::BodyNotEnded));
        }
        let fields = frontmatter::fields(front).map_err(bad)?;
        match fields.first() {
            Some(first) if first.name == "cell" && first.value == "1" && first.under.is_empty() => {
            }
            _ => return Err(bad(Fault::FirstLine)),
        }
        let read = |field: &'static str| -> Result<String> {
            let Field { value, under, .. } = fields
                .iter()
                .find(|f| f.name == field)
                .ok_or(bad(Fault::Missing(field)))?;
            if !under.is_empty() {
                return Err(bad(Fault::UnderField(field)));
            }
            frontmatter::read_value(value).map_err(bad)
        };
        let identity = read("identity")?;
        let name = read("name")?;
        let identity = Identity::from_text(&identity).map_err(|_| bad(Fault::Identity))?;
        check_name(&name)?;
        frontmatter::validate(front).map_err(bad)?;
        check_admit(&fields).map_err(bad)?;
        Ok(Self {
            front_end: "---\n".len() + front.len(),
            body_at: text.len() - body.len(),
            text: text.to_owned(),
            identity,
            name,
        })
    }

    /// The text form: the document, as written.
    pub fn to_text(&self) -> String {
        self.text.clone()
    }

    /// The frontmatter lines, between the two `---` lines.
    pub fn frontmatter(&self) -> &str {
        &self.text["---\n".len()..self.front_end]
    }

    /// The body: Markdown text, empty or ended by a line feed.
    pub fn body(&self) -> &str {
        &self.text[self.body_at..]
    }

    /// A field of the frontmatter by its name, as written, or `None` when there is none.
    pub fn field(&self, name: &str) -> Option<Field<'_>> {
        // The text was checked when the description was made or read.
        frontmatter::fields(self.frontmatter())
            .ok()?
            .into_iter()
            .find(|field| field.name == name)
    }

    /// Who the field `admit` lists: those that may reach the cell at the link and ask it to
    /// describe itself. Empty when there is no such field.
    pub fn admitted(&self) -> Vec<Identity> {
        // The field was checked when the description was made or read.
        self.field("admit")
            .and_then(|field| frontmatter::read_value(field.value).ok())
            .and_then(|text| read_identities(&text))
            .unwrap_or_default()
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

/// Reads identities separated by one space, none twice, as `admit` is written. `None` when the
/// text is not such a list.
pub fn read_identities(text: &str) -> Option<Vec<Identity>> {
    let mut found: Vec<Identity> = Vec::new();
    for word in text.split(' ') {
        let identity = Identity::from_text(word).ok()?;
        if found.contains(&identity) {
            return None;
        }
        found.push(identity);
    }
    Some(found)
}

/// Writes identities as `admit` holds them: separated by one space.
pub fn write_identities(identities: &[Identity]) -> String {
    identities
        .iter()
        .map(Identity::to_text)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Checks the field `admit`, if there is one: one value, no lines under it, a list.
fn check_admit(fields: &[Field<'_>]) -> core::result::Result<(), Fault> {
    let Some(field) = fields.iter().find(|field| field.name == "admit") else {
        return Ok(());
    };
    if !field.under.is_empty() {
        return Err(Fault::BadAdmit);
    }
    let text = frontmatter::read_value(field.value)?;
    read_identities(&text).map(|_| ()).ok_or(Fault::BadAdmit)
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
