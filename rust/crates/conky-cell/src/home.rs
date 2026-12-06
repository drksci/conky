//! Where a cell is kept between runs: its secret and its description, and nothing else.
//!
//! One contract, two bodies. The memory home is a value and needs nothing. The folder home is a
//! folder of two small text files and is not built for the browser, which has no file system.

use core::fmt;
use std::sync::{Arc, Mutex};

use conky_link::Secret;

use crate::{Description, Error, Result};

/// The calls every home answers. A home keeps one cell.
pub trait Home: fmt::Debug + Send + Sync + 'static {
    /// Whether the home holds anything of a cell, a whole one or part of one.
    fn holds_any(&self) -> Result<bool>;

    /// Keeps a cell. A home that holds anything of a cell is refused, and is left as it was.
    fn keep(&self, secret: &[u8; 32], description: &Description) -> Result<()>;

    /// Gives back the cell kept: its 32 secret bytes and its description. The two are given as
    /// they were kept; that they belong together is checked by the caller.
    fn give(&self) -> Result<([u8; 32], Description)>;

    /// Replaces the description of the cell kept, whole: whoever reads the home finds the old
    /// description or the new one, never part of either. The secret is not touched. A home that
    /// cannot keep the new description gives an error and keeps the old one.
    fn rewrite(&self, description: &Description) -> Result<()>;
}

/// A home that lives as long as the value does. Cloning it gives another handle to the same
/// home. It needs nothing and builds on every target.
#[derive(Clone, Default)]
pub struct MemoryHome(Arc<Mutex<Option<Kept>>>);

/// The 32 secret bytes and the description of the cell a home keeps.
type Kept = ([u8; 32], Description);

impl MemoryHome {
    /// An empty home.
    pub fn new() -> Self {
        Self::default()
    }

    fn kept(&self) -> std::sync::MutexGuard<'_, Option<Kept>> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl fmt::Debug for MemoryHome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &*self.kept() {
            Some((_, description)) => write!(f, "MemoryHome(holds {description})"),
            None => f.write_str("MemoryHome(empty)"),
        }
    }
}

impl Home for MemoryHome {
    fn holds_any(&self) -> Result<bool> {
        Ok(self.kept().is_some())
    }

    fn keep(&self, secret: &[u8; 32], description: &Description) -> Result<()> {
        let mut kept = self.kept();
        if kept.is_some() {
            return Err(Error::HomeHoldsCell {
                home: "(a memory home)".into(),
            });
        }
        *kept = Some((*secret, description.clone()));
        Ok(())
    }

    fn give(&self) -> Result<([u8; 32], Description)> {
        self.kept().clone().ok_or_else(|| Error::NoCell {
            home: "(a memory home)".into(),
        })
    }

    fn rewrite(&self, description: &Description) -> Result<()> {
        match &mut *self.kept() {
            Some((_, kept)) => {
                *kept = description.clone();
                Ok(())
            }
            None => Err(Error::NoCell {
                home: "(a memory home)".into(),
            }),
        }
    }
}

/// The identity of a secret, without keeping the secret.
pub(crate) fn identity_of(secret: &[u8; 32]) -> conky_link::Identity {
    Secret::from_bytes(*secret).identity()
}

#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
pub use folder::FolderHome;

#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
mod folder {
    use core::fmt;
    use std::{
        fs::{self, OpenOptions},
        io::{ErrorKind, Write},
        path::{Path, PathBuf},
    };

    use super::Home;
    use crate::{Description, Error, Result};

    const SECRET: &str = "secret";
    const DESCRIPTION: &str = "description.md";
    /// Where a rewrite is written before it replaces `description.md` whole.
    const NEW: &str = "description.md.new";

    /// A home that is a folder the caller names, holding two files: `secret`, the secret as 64
    /// lowercase hexadecimal characters and a line feed, and `description.md`, the description's
    /// text form. On Unix `secret` is readable and writable by its owner only.
    #[derive(Clone)]
    pub struct FolderHome(PathBuf);

    impl FolderHome {
        /// The home at this folder. The folder is made when a cell is kept in it.
        pub fn at(path: impl Into<PathBuf>) -> Self {
            Self(path.into())
        }

        /// The folder.
        pub fn path(&self) -> &Path {
            &self.0
        }

        fn text(&self) -> String {
            self.0.display().to_string()
        }

        fn file(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }

        fn read(&self, name: &str) -> Result<Option<Vec<u8>>> {
            let path = self.file(name);
            match fs::read(&path) {
                Ok(bytes) => Ok(Some(bytes)),
                Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
                Err(_) => Err(Error::CannotRead {
                    path: path.display().to_string(),
                }),
            }
        }

        fn create(&self, name: &str, bytes: &[u8], owner_only: bool) -> Result<()> {
            let path = self.file(name);
            let cannot = || Error::CannotWrite {
                path: path.display().to_string(),
            };
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            if owner_only {
                std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            }
            #[cfg(not(unix))]
            let _ = owner_only;
            let mut file = match options.open(&path) {
                Ok(file) => file,
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                    return Err(Error::HomeHoldsCell { home: self.text() });
                }
                Err(_) => return Err(cannot()),
            };
            file.write_all(bytes).map_err(|_| cannot())
        }
    }

    impl fmt::Debug for FolderHome {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "FolderHome({})", self.0.display())
        }
    }

    impl Home for FolderHome {
        fn holds_any(&self) -> Result<bool> {
            let exists = |name: &str| {
                fs::symlink_metadata(self.file(name))
                    .map(|_| true)
                    .or_else(|e| match e.kind() {
                        ErrorKind::NotFound | ErrorKind::NotADirectory => Ok(false),
                        _ => Err(Error::CannotRead {
                            path: self.file(name).display().to_string(),
                        }),
                    })
            };
            Ok(exists(SECRET)? || exists(DESCRIPTION)?)
        }

        fn keep(&self, secret: &[u8; 32], description: &Description) -> Result<()> {
            // A folder that cannot even be looked at is not one that holds a cell; keeping fails
            // below with an error that names what could not be written.
            if self.holds_any().unwrap_or(false) {
                return Err(Error::HomeHoldsCell { home: self.text() });
            }
            fs::create_dir_all(&self.0).map_err(|_| Error::CannotWrite { path: self.text() })?;
            let mut line = hex(secret);
            line.push('\n');
            self.create(SECRET, line.as_bytes(), true)?;
            // The description is written last, so that a making cut short leaves a home that
            // opens to an error naming the missing file, never to a cell with the wrong name.
            let written = self.create(DESCRIPTION, description.to_text().as_bytes(), false);
            if written.is_err() {
                let _ = fs::remove_file(self.file(SECRET));
            }
            written
        }

        fn rewrite(&self, description: &Description) -> Result<()> {
            let new = self.file(NEW);
            let cannot = || Error::CannotRewrite {
                path: new.display().to_string(),
            };
            let mut file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&new)
                .map_err(|_| cannot())?;
            let kept = file
                .write_all(description.to_text().as_bytes())
                .and_then(|()| file.sync_all())
                .and_then(|()| fs::rename(&new, self.file(DESCRIPTION)));
            if kept.is_err() {
                let _ = fs::remove_file(&new);
                return Err(cannot());
            }
            Ok(())
        }

        fn give(&self) -> Result<([u8; 32], Description)> {
            let secret = self.read(SECRET)?;
            let description = self.read(DESCRIPTION)?;
            let (secret, description) = match (secret, description) {
                (Some(secret), Some(description)) => (secret, description),
                (None, None) => return Err(Error::NoCell { home: self.text() }),
                (None, Some(_)) => {
                    return Err(Error::PartOfCell {
                        home: self.text(),
                        missing: SECRET,
                    });
                }
                (Some(_), None) => {
                    return Err(Error::PartOfCell {
                        home: self.text(),
                        missing: DESCRIPTION,
                    });
                }
            };
            let secret = unhex(&secret).ok_or_else(|| Error::BadSecretFile {
                file: self.file(SECRET).display().to_string(),
            })?;
            Ok((secret, Description::from_text(&description)?))
        }
    }

    fn hex(bytes: &[u8; 32]) -> String {
        const DIGITS: &[u8; 16] = b"0123456789abcdef";
        let mut out = String::with_capacity(64);
        for byte in bytes {
            out.push(DIGITS[usize::from(byte >> 4)] as char);
            out.push(DIGITS[usize::from(byte & 15)] as char);
        }
        out
    }

    fn unhex(text: &[u8]) -> Option<[u8; 32]> {
        let text = text.strip_suffix(b"\n")?;
        if text.len() != 64 {
            return None;
        }
        let digit = |c: u8| match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'a'..=b'f' => Some(c - b'a' + 10),
            _ => None,
        };
        let mut out = [0u8; 32];
        for (i, pair) in text.chunks_exact(2).enumerate() {
            out[i] = (digit(pair[0])? << 4) | digit(pair[1])?;
        }
        Some(out)
    }
}
