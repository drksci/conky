//! The one place frontmatter is read and written.
//!
//! Reading is YAML 1.2, by `saphyr`. A line scanner of the project's own runs first and fixes the
//! form a description keeps: a block mapping whose fields are `name: value` lines, each with the
//! lines under it, so that every byte that was read is kept and written back as it was. Then the
//! text is read as YAML, so that anything the scanner lets through is still valid YAML. Writing
//! is the project's own and is narrower than YAML: one rule for a value, in [`write_value`].
//!
//! No caller reads or writes a frontmatter line itself, and no `saphyr` type leaves this module.
//! The calls are narrow on purpose: the reader behind them can change without a caller changing.

use saphyr::{LoadableYamlNode, Scalar, Yaml};

use crate::Fault;

/// A line of the delimiter that opens and closes the frontmatter.
const DELIMITER: &str = "---\n";

/// One field of a frontmatter: its name, what follows the colon on its own line, and the lines
/// under it, each ended by a line feed. All three are slices of the text that was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field<'a> {
    /// The field's name.
    pub name: &'a str,
    /// What follows `name: ` on the field's own line, as written; empty when nothing does.
    pub value: &'a str,
    /// The lines under the field, as written; empty when there are none.
    pub under: &'a str,
}

/// One entry of a block sequence: its keys and values in the order written. Values are the text
/// inside any quotes.
pub type Entry = Vec<(String, String)>;

/// Splits a page into its frontmatter lines and its body. The frontmatter is what lies between
/// the opening and the closing line `---`; every line of it is ended by a line feed.
pub fn split(page: &str) -> Result<(&str, &str), Fault> {
    let rest = page.strip_prefix(DELIMITER).ok_or(Fault::NoFrontmatter)?;
    let mut at = 0;
    for line in rest.split_inclusive('\n') {
        if line == DELIMITER {
            return Ok((&rest[..at], &rest[at + line.len()..]));
        }
        at += line.len();
    }
    Err(Fault::Unclosed)
}

/// Reads the fields of a frontmatter, in the order written. A field appears once.
pub fn fields(front: &str) -> Result<Vec<Field<'_>>, Fault> {
    // Each field with where its lines under it begin and end in `front`.
    let mut found: Vec<(Field<'_>, usize, usize)> = Vec::new();
    let mut at = 0;
    for line in front.split_inclusive('\n') {
        let end = at + line.len();
        let text = line.strip_suffix('\n').ok_or(Fault::BadLine)?;
        if text.starts_with([' ', '-']) {
            found.last_mut().ok_or(Fault::BadLine)?.2 = end;
        } else {
            let (name, value) = match text.split_once(':') {
                Some((name, "")) => (name, ""),
                Some((name, rest)) => match rest.strip_prefix(' ') {
                    Some(value) if !value.is_empty() => (name, value),
                    _ => return Err(Fault::BadLine),
                },
                None => return Err(Fault::BadLine),
            };
            if !is_name(name) {
                return Err(Fault::BadLine);
            }
            if found.iter().any(|(field, ..)| field.name == name) {
                return Err(Fault::Twice(name.to_owned()));
            }
            let field = Field {
                name: &text[..name.len()],
                value: &text[text.len() - value.len()..],
                under: "",
            };
            found.push((field, end, end));
        }
        at = end;
    }
    Ok(found
        .into_iter()
        .map(|(field, from, to)| Field {
            under: &front[from..to],
            ..field
        })
        .collect())
}

/// Checks that frontmatter lines the scanner let through are one YAML mapping. Fields whose
/// values the caller reads are read first, so that their faults are the more exact ones.
pub fn validate(front: &str) -> Result<(), Fault> {
    if front.is_empty() || load(front)?.is_mapping() {
        Ok(())
    } else {
        Err(Fault::BadLine)
    }
}

/// Reads a value as written, plain or between single quotes, and gives the text it stands for.
/// A plain value that [`write_value`] would have quoted is refused.
pub fn read_value(raw: &str) -> Result<String, Fault> {
    if !raw.starts_with('\'') {
        return if is_plain(raw) {
            Ok(raw.to_owned())
        } else {
            Err(Fault::Unquoted)
        };
    }
    let source = format!("v: {raw}\n");
    let doc = load(&source).map_err(|_| Fault::BadQuote)?;
    match doc.as_mapping_get("v").map(string) {
        Some(Some(text)) => Ok(text),
        _ => Err(Fault::BadQuote),
    }
}

/// Writes a value: plain when it starts with a letter, holds only letters, digits, spaces and
/// `_ - . / +`, does not end in a space and is not `true`, `false` or `null` in any letter case;
/// otherwise between single quotes with each single quote doubled.
pub fn write_value(value: &str) -> String {
    if is_plain(value) {
        value.to_owned()
    } else {
        format!("'{}'", value.replace('\'', "''"))
    }
}

/// Reads the lines under a field as a sequence of mappings, each entry beginning `- key: value`.
/// A key or a value that is not a string, such as a plain `true` or `7`, is refused.
pub fn read_entries(under: &str) -> Result<Vec<Entry>, Fault> {
    let doc = load(under)?;
    let items = doc.as_sequence().ok_or(Fault::NotASequence)?;
    items
        .iter()
        .map(|item| {
            let pairs = item.as_mapping().ok_or(Fault::NotASequence)?;
            pairs
                .iter()
                .map(|(key, value)| {
                    let key = string(key).ok_or(Fault::BadLine)?;
                    let value = match value {
                        Yaml::Value(Scalar::String(text)) => text.to_string(),
                        Yaml::Value(_) => return Err(Fault::Unquoted),
                        _ => return Err(Fault::BadLine),
                    };
                    Ok((key, value))
                })
                .collect()
        })
        .collect()
}

/// Sets or removes one key of one entry of a block sequence, given as the lines under a field,
/// and gives the lines as they are afterwards. `entry` counts from 0. With `Some(value)` an
/// existing line of the key (with any lines indented under it) is replaced in place, and
/// otherwise the line is added as the entry's last line; the value is written by
/// [`write_value`]. With `None` the key's lines are removed, and an entry that does not hold the
/// key is left as it was. Every other byte is kept. An entry that does not exist is refused.
pub fn set_key(under: &str, entry: usize, key: &str, value: Option<&str>) -> Result<String, Fault> {
    let mut entries: Vec<Vec<String>> = Vec::new();
    for line in under.split_inclusive('\n') {
        if !line.ends_with('\n') {
            return Err(Fault::BadLine);
        }
        match (line.starts_with("- "), entries.last_mut()) {
            (false, Some(last)) => last.push(line.to_owned()),
            (true, _) => entries.push(vec![line.to_owned()]),
            (false, None) => return Err(Fault::NotASequence),
        }
    }
    let lines = entries.get_mut(entry).ok_or(Fault::NoSuchEntry(entry))?;
    // The key's lines: its own, then the lines indented further under it.
    let is_key_line = |line: &str| line.get(2..).is_some_and(|rest| !rest.starts_with(' '));
    let key_of = |line: &str| {
        line.get(2..)
            .and_then(|rest| rest.split_once(':'))
            .map(|(k, _)| k.to_owned())
    };
    let from = lines
        .iter()
        .position(|line| is_key_line(line) && key_of(line).as_deref() == Some(key));
    let range = from.map(|i| {
        let len = lines[i + 1..]
            .iter()
            .take_while(|line| !is_key_line(line))
            .count();
        i..i + 1 + len
    });
    match (value, range) {
        (Some(value), Some(range)) => {
            let lead = if range.start == 0 { "- " } else { "  " };
            lines.splice(range, [format!("{lead}{key}: {}\n", write_value(value))]);
        }
        (Some(value), None) => lines.push(format!("  {key}: {}\n", write_value(value))),
        (None, Some(range)) => {
            let first = range.start == 0;
            lines.drain(range);
            match lines.first_mut() {
                Some(next) if first => next.replace_range(..2, "- "),
                None => return Err(Fault::NotASequence),
                _ => {}
            }
        }
        (None, None) => {}
    }
    Ok(entries.concat().concat())
}

/// Reads text as one YAML document.
fn load(text: &str) -> Result<Yaml<'_>, Fault> {
    let mut docs = Yaml::load_from_str(text).map_err(|e| Fault::NotYaml(e.info().to_owned()))?;
    match docs.len() {
        1 => Ok(docs.remove(0)),
        _ => Err(Fault::NotASequence),
    }
}

/// The text of a node that is a string.
fn string(node: &Yaml<'_>) -> Option<String> {
    match node {
        Yaml::Value(Scalar::String(text)) => Some(text.to_string()),
        _ => None,
    }
}

/// Writes entries as the lines of a block sequence, each value by [`write_value`]. The keys are
/// the caller's and are names.
pub fn write_entries(entries: &[Vec<(&str, &str)>]) -> String {
    let mut out = String::new();
    for entry in entries {
        for (i, (key, value)) in entry.iter().enumerate() {
            out.push_str(if i == 0 { "- " } else { "  " });
            out.push_str(&format!("{key}: {}\n", write_value(value)));
        }
    }
    out
}

/// Whether text is a name of a field or a key: lowercase letters, digits, hyphens and
/// underscores, starting with a letter.
fn is_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_lowercase())
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

fn is_plain(value: &str) -> bool {
    value.starts_with(|c: char| c.is_ascii_alphabetic())
        && !value.ends_with(' ')
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '-' | '.' | '/' | '+'))
        && !["true", "false", "null"]
            .iter()
            .any(|word| value.eq_ignore_ascii_case(word))
}
