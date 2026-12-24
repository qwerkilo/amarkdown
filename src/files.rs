//! Local-directory file provider: the host/headless stand-in for Android's SAF tree.
//!
//! The core only addresses documents by a root directory plus a relative name, so this local
//! implementation can later be joined by the Android SAF bridge without touching state or view
//! code.

use std::path::{Component, Path, PathBuf};

/// A notes root on the local filesystem.
#[derive(Clone, Debug)]
pub struct LocalDir {
    root: PathBuf,
}

/// Why a file operation on [`LocalDir`] failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileError {
    /// The relative name is empty, absolute, or climbs out of the root.
    InvalidName,
    NotFound,
    Unreadable,
}

impl LocalDir {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The directory this provider reads from.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Resolves a relative document name under the root, refusing anything that escapes it.
    pub fn resolve(&self, name: &str) -> Result<PathBuf, FileError> {
        let relative = Path::new(name);
        let plain = !name.is_empty()
            && relative
                .components()
                .all(|part| matches!(part, Component::Normal(_)));
        if !plain {
            return Err(FileError::InvalidName);
        }
        Ok(self.root.join(relative))
    }

    /// Reads a document's bytes. Errors are values, never panics.
    pub fn read(&self, name: &str) -> Result<Vec<u8>, FileError> {
        let path = self.resolve(name)?;
        std::fs::read(path).map_err(|err| match err.kind() {
            std::io::ErrorKind::NotFound => FileError::NotFound,
            _ => FileError::Unreadable,
        })
    }

    /// Reads a document as UTF-8 text.
    pub fn read_text(&self, name: &str) -> Result<String, FileError> {
        let bytes = self.read(name)?;
        String::from_utf8(bytes).map_err(|_| FileError::Unreadable)
    }
}
