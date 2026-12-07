//! The rooms a machine offers, read from the field `rooms` of its local document.

use conky_cell::frontmatter;

use crate::{Error, Kind, Result};

const FIELD: &str = "rooms";
const KEY: &str = "kind";

/// The rooms a machine offers, in the order to try, and the kinds its document listed that this
/// build does not have.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Rooms {
    offered: Vec<Kind>,
    skipped: Vec<String>,
}

impl Rooms {
    /// Reads the rooms from a local document, a document in the form of a page. `rooms` is a
    /// block sequence with an entry for each kind, each holding `kind` once, no kind twice;
    /// other keys of an entry are skipped. A kind this layer does not build is skipped and said
    /// in [`skipped`](Self::skipped). A document with no `rooms` field offers
    /// [`Rooms::default`].
    pub fn of(document: &str) -> Result<Self> {
        let bad = |why| Error::BadRooms { why };
        let (front, _) = frontmatter::split(document)
            .map_err(|_| bad("the document is not in the form of a page, with frontmatter"))?;
        let fields = frontmatter::fields(front)
            .map_err(|_| bad("the frontmatter is not a list of fields"))?;
        let Some(field) = fields.into_iter().find(|field| field.name == FIELD) else {
            return Ok(Self::default());
        };
        if !field.value.is_empty() {
            return Err(bad("it is a single value, not a list"));
        }
        let entries = frontmatter::read_entries(field.under)
            .map_err(|_| bad("it is not a block sequence of entries with text values"))?;
        let mut seen: Vec<String> = Vec::new();
        let mut rooms = Self {
            offered: Vec::new(),
            skipped: Vec::new(),
        };
        for entry in &entries {
            let mut kinds = entry.iter().filter(|(key, _)| key == KEY);
            let (Some((_, kind)), None) = (kinds.next(), kinds.next()) else {
                return Err(bad("an entry has no `kind`, or has two"));
            };
            if seen.contains(kind) {
                return Err(bad("a kind is listed twice"));
            }
            seen.push(kind.clone());
            match Kind::offered(kind) {
                Some(kind) => rooms.offered.push(kind),
                None => rooms.skipped.push(format!(
                    "the kind `{kind}` is skipped: it is not built here, so list `component` or wait for the layer that builds it"
                )),
            }
        }
        Ok(rooms)
    }

    /// The kinds offered, in the order to try.
    pub fn offered(&self) -> &[Kind] {
        &self.offered
    }

    /// One line for each kind the document listed that this layer does not build.
    pub fn skipped(&self) -> &[String] {
        &self.skipped
    }

    /// Whether the kind `component` is offered.
    pub fn offers_component(&self) -> bool {
        self.offered.contains(&Kind::Component)
    }
}

impl Default for Rooms {
    /// Every kind this build has: `component` on a build with the feature `wasmtime`, and none
    /// otherwise.
    fn default() -> Self {
        Self {
            offered: if cfg!(feature = "wasmtime") {
                vec![Kind::Component]
            } else {
                Vec::new()
            },
            skipped: Vec::new(),
        }
    }
}
