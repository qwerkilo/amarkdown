//! Local-directory file provider: the host/headless stand-in for Android's SAF tree.
//!
//! The core only addresses documents by a root directory plus a relative name, so this local
//! implementation can later be joined by the Android SAF bridge without touching state or view
//! code.

use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::UNIX_EPOCH;

/// A notes root on the local filesystem.
#[derive(Clone, Debug)]
pub struct LocalDir {
    root: PathBuf,
    /// Host-side stand-in for losing SAF write permission (chmod is bypassed when tests run as
    /// root, so headless tests flip this switch to exercise the unwritable path).
    writable: Arc<AtomicBool>,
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
    /// The destination name already exists (create/rename never overwrite).
    AlreadyExists,
    Unreadable,
    /// The notes folder lost its persisted permission (SAF authorization revoked).
    PermissionLost,
    /// Writing is not permitted (read-only, lost permission, or I/O failure).
    Unwritable,
    /// The document exceeds the provider's read size cap.
    TooLarge,
}

/// Platform-agnostic seam the library and document screens read through. The Android SAF bridge
/// will provide the second implementation; paths are `/`-separated relative to the notes root,
/// and `""` names the root itself.
pub trait FileProvider {
    /// Lists one directory under the root (`""` for the notes root).
    fn list_dir(&self, dir: &str) -> Result<Vec<Entry>, FileError>;
    /// Reads a document's bytes.
    fn read(&self, name: &str) -> Result<Vec<u8>, FileError>;
    /// Writes a document's bytes (replacing an existing file only; never creates a missing one).
    fn write(&self, name: &str, bytes: &[u8]) -> Result<(), FileError>;
    /// Creates a new file exclusively (fails with [`FileError::AlreadyExists`] instead of
    /// overwriting an existing file or directory).
    fn create_file(&self, _name: &str, _bytes: &[u8]) -> Result<(), FileError> {
        Err(FileError::Unwritable)
    }
    /// Creates a new directory non-recursively (fails with [`FileError::AlreadyExists`] when
    /// present; a missing parent is [`FileError::NotFound`]).
    fn create_dir(&self, _name: &str) -> Result<(), FileError> {
        Err(FileError::Unwritable)
    }
    /// Renames a file or folder without overwriting an existing destination.
    fn rename(&self, _from: &str, _to: &str) -> Result<(), FileError> {
        Err(FileError::Unwritable)
    }
    /// Deletes a file, or a directory recursively.
    fn delete(&self, _name: &str) -> Result<(), FileError> {
        Err(FileError::Unwritable)
    }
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
        std::io::ErrorKind::AlreadyExists => FileError::AlreadyExists,
        _ => FileError::Unwritable,
    }
}

impl LocalDir {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            writable: Arc::new(AtomicBool::new(true)),
        }
    }

    /// Host-side toggle simulating loss/restoration of write permission (for headless tests).
    pub fn set_writable(&self, writable: bool) {
        self.writable.store(writable, Ordering::SeqCst);
    }

    /// Whether writes are currently permitted by this provider.
    pub fn is_writable(&self) -> bool {
        self.writable.load(Ordering::SeqCst)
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

    /// Replaces a document's bytes atomically: write a temp file in the same directory, sync it,
    /// then rename over the target. A failure at any step removes the temp file and leaves the
    /// existing document untouched (never truncated or half-written).
    pub fn write(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        let path = self.resolve(name)?;
        if !self.is_writable() {
            return Err(FileError::Unwritable);
        }
        // Writes only replace existing documents; creating uses `create_file`, and a write
        // never recreates a file that was deleted or renamed after it was opened.
        match std::fs::metadata(&path) {
            Ok(meta) if meta.is_file() => {}
            Ok(_) => return Err(FileError::Unreadable),
            Err(err) => return Err(map_io(err)),
        }
        let parent = path.parent().ok_or(FileError::InvalidName)?;
        static NEXT_TMP: AtomicU64 = AtomicU64::new(0);
        for _ in 0..8 {
            let seq = NEXT_TMP.fetch_add(1, Ordering::Relaxed);
            let tmp = parent.join(format!(".amarkdown-tmp-{}-{seq}", std::process::id()));
            let mut file = match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp)
            {
                Ok(file) => file,
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(err) => return Err(map_write_io(err)),
            };
            let written = {
                use std::io::Write;
                file.write_all(bytes).and_then(|()| file.sync_all())
            };
            drop(file);
            if let Err(err) = written {
                let _ = std::fs::remove_file(&tmp);
                return Err(map_write_io(err));
            }
            if let Err(err) = std::fs::rename(&tmp, &path) {
                let _ = std::fs::remove_file(&tmp);
                return Err(map_write_io(err));
            }
            return Ok(());
        }
        Err(FileError::Unwritable)
    }

    /// Creates a new document exclusively: the parent must exist as a directory, the target must
    /// be absent, and bytes are written + synced before returning; a failed write removes the
    /// partial file. An existing file or directory is [`FileError::AlreadyExists`].
    pub fn create_file(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        let path = self.resolve(name)?;
        if !self.is_writable() {
            return Err(FileError::Unwritable);
        }
        let parent = path.parent().ok_or(FileError::InvalidName)?;
        match std::fs::metadata(parent) {
            Ok(meta) if meta.is_dir() => {}
            Ok(_) => return Err(FileError::NotFound),
            Err(err) => return Err(map_write_io(err)),
        }
        match std::fs::symlink_metadata(&path) {
            Ok(_) => return Err(FileError::AlreadyExists),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(map_write_io(err)),
        }
        let mut file = match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => file,
            Err(err) => return Err(map_write_io(err)),
        };
        let written = {
            use std::io::Write;
            file.write_all(bytes).and_then(|()| file.sync_all())
        };
        drop(file);
        if let Err(err) = written {
            let _ = std::fs::remove_file(&path);
            return Err(map_write_io(err));
        }
        Ok(())
    }

    /// Creates a new directory non-recursively. Existing entries are
    /// [`FileError::AlreadyExists`]; a missing parent is [`FileError::NotFound`].
    pub fn create_dir(&self, name: &str) -> Result<(), FileError> {
        let path = self.resolve(name)?;
        if !self.is_writable() {
            return Err(FileError::Unwritable);
        }
        let parent = path.parent().ok_or(FileError::InvalidName)?;
        match std::fs::metadata(parent) {
            Ok(meta) if meta.is_dir() => {}
            Ok(_) => return Err(FileError::NotFound),
            Err(err) => return Err(map_write_io(err)),
        }
        match std::fs::symlink_metadata(&path) {
            Ok(_) => return Err(FileError::AlreadyExists),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(map_write_io(err)),
        }
        std::fs::create_dir(&path).map_err(map_write_io)
    }

    /// Renames a file or directory without overwriting an existing destination. The source must
    /// exist, the destination must be absent, and the destination parent must be a directory;
    /// failures before the rename leave both sides untouched.
    pub fn rename(&self, from: &str, to: &str) -> Result<(), FileError> {
        let from_path = self.resolve(from)?;
        let to_path = self.resolve(to)?;
        if !self.is_writable() {
            return Err(FileError::Unwritable);
        }
        match std::fs::symlink_metadata(&from_path) {
            Ok(_) => {}
            Err(err) => return Err(map_write_io(err)),
        }
        if from == to {
            return Ok(());
        }
        match std::fs::symlink_metadata(&to_path) {
            Ok(_) => return Err(FileError::AlreadyExists),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(map_write_io(err)),
        }
        let parent = to_path.parent().ok_or(FileError::InvalidName)?;
        match std::fs::metadata(parent) {
            Ok(meta) if meta.is_dir() => {}
            Ok(_) => return Err(FileError::NotFound),
            Err(err) => return Err(map_write_io(err)),
        }
        std::fs::rename(&from_path, &to_path).map_err(map_write_io)
    }

    /// Deletes a file, or a directory and all of its contents recursively.
    pub fn delete(&self, name: &str) -> Result<(), FileError> {
        let path = self.resolve(name)?;
        if !self.is_writable() {
            return Err(FileError::Unwritable);
        }
        let meta = match std::fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(err) => return Err(map_write_io(err)),
        };
        let result = if meta.is_dir() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
        result.map_err(map_write_io)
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

    fn create_file(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        LocalDir::create_file(self, name, bytes)
    }

    fn create_dir(&self, name: &str) -> Result<(), FileError> {
        LocalDir::create_dir(self, name)
    }

    fn rename(&self, from: &str, to: &str) -> Result<(), FileError> {
        LocalDir::rename(self, from, to)
    }

    fn delete(&self, name: &str) -> Result<(), FileError> {
        LocalDir::delete(self, name)
    }
}
