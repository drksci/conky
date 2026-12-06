//! Keys: a secret of 32 bytes names an endpoint by the public key it holds.

use core::fmt;

use ed25519_dalek::{SigningKey, VerifyingKey};

use crate::{Error, Result};

/// Who an endpoint is: an ed25519 public key. Its text form is 64 lowercase hexadecimal characters.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Identity([u8; 32]);

impl Identity {
    /// Reads the text form back. Anything that is not 64 lowercase hexadecimal characters that
    /// spell a valid public key is an error.
    pub fn from_text(text: &str) -> Result<Self> {
        let raw = text.as_bytes();
        if raw.len() != 64 {
            return Err(Error::BadIdentity {
                why: "it is not 64 characters long",
            });
        }
        let mut bytes = [0u8; 32];
        for (i, pair) in raw.chunks_exact(2).enumerate() {
            bytes[i] = (digit(pair[0])? << 4) | digit(pair[1])?;
        }
        Self::from_bytes(bytes)
    }

    /// Takes 32 bytes that are a public key.
    pub fn from_bytes(bytes: [u8; 32]) -> Result<Self> {
        VerifyingKey::from_bytes(&bytes).map_err(|_| Error::BadIdentity {
            why: "the bytes are not a valid public key",
        })?;
        Ok(Self(bytes))
    }

    /// The 32 bytes of the public key.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// The text form: 64 lowercase hexadecimal characters.
    pub fn to_text(&self) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut out = String::with_capacity(64);
        for byte in self.0 {
            out.push(HEX[usize::from(byte >> 4)] as char);
            out.push(HEX[usize::from(byte & 15)] as char);
        }
        out
    }
}

fn digit(c: u8) -> Result<u8> {
    match c {
        b'0'..=b'9' => Ok(c - b'0'),
        b'a'..=b'f' => Ok(c - b'a' + 10),
        _ => Err(Error::BadIdentity {
            why: "it holds a character that is not a lowercase hexadecimal digit",
        }),
    }
}

impl fmt::Display for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_text())
    }
}

impl fmt::Debug for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Identity({})", self.to_text())
    }
}

/// The 32 bytes that make an identity. The caller supplies them; the link never reads a key from
/// a file, the environment or any setting of the machine. Its debug form hides the bytes, and it
/// has no display form.
pub struct Secret([u8; 32]);

impl Secret {
    /// A secret from 32 bytes.
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// A new secret from the operating system's randomness. Native targets only: on WebAssembly
    /// the caller supplies the 32 bytes.
    #[cfg(not(target_family = "wasm"))]
    pub fn generate() -> Result<Self> {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(|_| Error::Unavailable {
            what: "the operating system gave no randomness".into(),
        })?;
        Ok(Self(bytes))
    }

    /// The identity this secret names.
    pub fn identity(&self) -> Identity {
        Identity(SigningKey::from_bytes(&self.0).verifying_key().to_bytes())
    }

    #[cfg(feature = "iroh")]
    pub(crate) fn expose(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Secret(of {})", self.identity())
    }
}
