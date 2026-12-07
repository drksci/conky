//! The program half a description names: `program`, the digest of a component's bytes, and
//! `answers`, the interface it answers.

use conky_cell::{Cell, Description, frontmatter};
use conky_link::Endpoint;
use sha2::{Digest, Sha256};

use crate::{ANSWERS, Error, Result};

const PROGRAM: &str = "program";
const ANSWERS_FIELD: &str = "answers";
const ALGORITHM: &str = "sha256:";

/// The program half a cell's description names, by the digest of its bytes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Program {
    digest: String,
}

impl Program {
    /// The program with this digest, written `sha256:` and 64 lowercase hexadecimal characters.
    pub fn new(digest: &str) -> Result<Self> {
        if is_digest(digest) {
            Ok(Self {
                digest: digest.to_owned(),
            })
        } else {
            Err(Error::BadProgram {
                why: "`program` is not `sha256:` and 64 lowercase hexadecimal characters",
            })
        }
    }

    /// The digest of these bytes, written as `program` is: `sha256:` and 64 lowercase
    /// hexadecimal characters.
    pub fn digest_of(bytes: &[u8]) -> String {
        let mut text = String::from(ALGORITHM);
        for byte in Sha256::digest(bytes) {
            text.push_str(&format!("{byte:02x}"));
        }
        text
    }

    /// The program a description names, or none when it has neither field. A `program` that is
    /// not a digest, one with no `answers` beside it, `answers` with no `program`, and an
    /// interface other than the one this layer answers are refused.
    pub fn of(description: &Description) -> Result<Option<Self>> {
        let bad = |why| Error::BadProgram { why };
        let (program, answers) = (description.field(PROGRAM), description.field(ANSWERS_FIELD));
        let (program, answers) = match (program, answers) {
            (None, None) => return Ok(None),
            (Some(_), None) => return Err(bad("`program` has no `answers` beside it")),
            (None, Some(_)) => return Err(bad("`answers` has no `program` beside it")),
            (Some(program), Some(answers)) => (program, answers),
        };
        let read = |field: frontmatter::Field<'_>| -> Result<String> {
            if !field.under.is_empty() || field.value.is_empty() {
                return Err(bad("a field is not a single value"));
            }
            frontmatter::read_value(field.value)
                .map_err(|_| bad("a field is not written by the rule for a value"))
        };
        let (program, answers) = (read(program)?, read(answers)?);
        if answers != ANSWERS {
            return Err(bad(
                "`answers` names an interface this layer does not answer",
            ));
        }
        Self::new(&program).map(Some)
    }

    /// The digest, `sha256:` and 64 lowercase hexadecimal characters.
    pub fn digest(&self) -> &str {
        &self.digest
    }

    /// The interface the program answers.
    pub fn answers(&self) -> &'static str {
        ANSWERS
    }
}

/// Names the program half of `cell`, or none: `program` and `answers` are set, each replaced in
/// place when it is there and otherwise added as the last field, or both removed. It is a rewrite
/// through the cell, kept in its home with every other byte kept, and takes effect at the cell's
/// next start.
pub fn name<E: Endpoint>(cell: &Cell<E>, program: Option<&Program>) -> Result<()> {
    Ok(cell.rewrite(|now| {
        let (program_lines, answers_lines) = match program {
            Some(program) => (
                format!(
                    "{PROGRAM}: {}\n",
                    frontmatter::write_value(program.digest())
                ),
                format!("{ANSWERS_FIELD}: {}\n", frontmatter::write_value(ANSWERS)),
            ),
            None => (String::new(), String::new()),
        };
        Ok(now
            .with_field(PROGRAM, &program_lines)?
            .with_field(ANSWERS_FIELD, &answers_lines)?
            .to_text())
    })?)
}

fn is_digest(text: &str) -> bool {
    text.strip_prefix(ALGORITHM).is_some_and(|hex| {
        hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    })
}
