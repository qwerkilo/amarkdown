//! Local-directory file provider: the host/headless stand-in for Android's SAF tree.
//!
//! The core only addresses documents by a root directory plus a relative name, so this local
//! implementation can later be joined by the Android SAF bridge without touching state or view
//! code.

use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

/// A notes root on the local filesystem.
#[derive(Clone, Debug)]
pub struct LocalDir {
    root: PathBuf,
}

/// One entry returned by a directory listing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub is_dir: bool,
    /// Byte size for files; 0 for directories.
    pub size: u64,
    /// Last modification time as seconds since the Unix epoch, when available.
    pub modified: Option<u64>,
}

/// Why a file operation failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileError {
    /// The relative name is empty, absolute, or climbs out of the root.
    InvalidName,
    NotFound,
    Unreadable,
    /// The notes folder lost its persisted permission (SAF authorization revoked).
    PermissionLost,
    /// The file could not be written.
    Unwritable,
}

/// Platform-agnostic seam the library and document screens read through. The Android SAF bridge
/// will provide the second implementation; paths are `/`-separated relative to the notes root,
/// and `""` names the root itself.
pub trait FileProvider {
    /// Lists one directory under the root (`""` for the notes root).
    fn list_dir(&self, dir: &str) -> Result<Vec<Entry>, FileError>;
    /// Reads a document's bytes.
    fn read(&self, name: &str) -> Result<Vec<u8>, FileError>;
    /// Writes a document's bytes (overwriting the existing file).
    fn write(&self, name: &str, bytes: &[u8]) -> Result<(), FileError>;
    /// Reads a document as UTF-8 text.
    fn read_text(&self, name: &str) -> Result<String, FileError> {
        let bytes = self.read(name)?;
        String::from_utf8(bytes).map_err(|_| FileError::Unreadable)
    }
}

fn map_io(err: std::io::Error) -> FileError {
    match err.kind() {
        std::io::ErrorKind::NotFound => FileError::NotFound,
        _ => FileError::Unreadable,
    }
}

fn map_write_io(err: std::io::Error) -> FileError {
    match err.kind() {
        std::io::ErrorKind::NotFound => FileError::NotFound,
        _ => FileError::Unwritable,
    }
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

    /// Resolves a directory under the root; the empty name is the root itself.
    pub fn resolve_dir(&self, dir: &str) -> Result<PathBuf, FileError> {
        if dir.is_empty() {
            return Ok(self.root.clone());
        }
        self.resolve(dir)
    }

    /// Lists one directory under the root as sorted entries with size/modification metadata.
    /// Errors are values, never panics.
    pub fn list_dir(&self, dir: &str) -> Result<Vec<Entry>, FileError> {
        let path = self.resolve_dir(dir)?;
        let listing = std::fs::read_dir(path).map_err(map_io)?;
        let mut entries = Vec::new();
        for item in listing {
            let item = item.map_err(map_io)?;
            let Ok(name) = item.file_name().into_string() else {
                continue;
            };
            let file_type = item.file_type().ok();
            let metadata = item.metadata().ok();
            let is_dir = metadata
                .as_ref()
                .map(|meta| meta.is_dir())
                .or_else(|| file_type.map(|kind| kind.is_dir()))
                .unwrap_or(false);
            let size = if is_dir {
                0
            } else {
                metadata.as_ref().map(|meta| meta.len()).unwrap_or(0)
            };
            let modified = metadata
                .as_ref()
                .and_then(|meta| meta.modified().ok())
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|elapsed| elapsed.as_secs());
            entries.push(Entry {
                name,
                is_dir,
                size,
                modified,
            });
        }
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(entries)
    }

    /// Reads a document's bytes. Errors are values, never panics.
    pub fn read(&self, name: &str) -> Result<Vec<u8>, FileError> {
        let path = self.resolve(name)?;
        std::fs::read(path).map_err(map_io)
    }

    /// Writes a document's bytes. Errors are values, never panics.
    pub fn write(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        let path = self.resolve(name)?;
        std::fs::write(path, bytes).map_err(map_write_io)
    }

    /// Reads a document as UTF-8 text.
    pub fn read_text(&self, name: &str) -> Result<String, FileError> {
        let bytes = self.read(name)?;
        String::from_utf8(bytes).map_err(|_| FileError::Unreadable)
    }
}

impl FileProvider for LocalDir {
    fn list_dir(&self, dir: &str) -> Result<Vec<Entry>, FileError> {
        LocalDir::list_dir(self, dir)
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, FileError> {
        LocalDir::read(self, name)
    }

    fn write(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        LocalDir::write(self, name, bytes)
    }

    fn read_text(&self, name: &str) -> Result<String, FileError> {
        LocalDir::read_text(self, name)
    }
}
