//! A plug: one port of one cell, named by the cell's identity.

use core::fmt;

use conky_link::Identity;
use conky_port::{Kind, Port};

use crate::{Error, Result};

/// One port of one cell: the cell's identity, as 64 lowercase hexadecimal characters, then `/`,
/// then the port's name. That text is the plug's one written form. A plug names no address and no
/// name a person chose: where a cell runs is the caller's to say, and names that reach a key are
/// another layer's.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Plug {
    identity: Identity,
    port: String,
}

impl Plug {
    /// A plug. The port's name is checked by the port layer's rule for a name.
    pub fn new(identity: Identity, port: impl Into<String>) -> Result<Self> {
        let port = port.into();
        // The port layer's rule for a name is the rule of `Port::new`; the kind and the type here
        // are placeholders, and the port is not kept.
        Port::new(&port, Kind::In, "x").map_err(|e| Error::BadPlug {
            why: format!("the port is wrong: {e}"),
        })?;
        Ok(Self { identity, port })
    }

    /// Reads the written form `<identity>/<port>`.
    pub fn from_text(text: &str) -> Result<Self> {
        let bad = |why: String| Error::BadPlug { why };
        let Some((identity, port)) = text.split_once('/') else {
            return Err(bad(
                "there is no `/` between the identity and the port".into()
            ));
        };
        let identity = Identity::from_text(identity)
            .map_err(|e| bad(format!("the identity is wrong: {e}")))?;
        Self::new(identity, port)
    }

    /// The written form.
    pub fn to_text(&self) -> String {
        format!("{}/{}", self.identity, self.port)
    }

    /// The cell's identity.
    pub fn identity(&self) -> Identity {
        self.identity
    }

    /// The port's name.
    pub fn port(&self) -> &str {
        &self.port
    }
}

impl fmt::Display for Plug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.identity, self.port)
    }
}
