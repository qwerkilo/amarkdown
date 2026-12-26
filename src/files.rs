//! Local-directory file provider: the host/headless stand-in for Android's SAF tree.
//!
//! The core only addresses documents by a root directory plus a relative name, so this local
//! implementation can later be joined by the Android SAF bridge without touching state or view
//! code.

use std::path::{Path, PathBuf};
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

/// Shared single-segment name rule for listing entries and paths: non-empty, no `.`/`..`, no
/// `/` or `\`, and no control characters.
pub fn valid_entry_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name
            .chars()
            .any(|ch| ch == '/' || ch == '\\' || ch.is_control())
}

/// Shared relative-path rule for every provider: `/`-separated segments, each passing
/// [`valid_entry_name`]. An empty path names the notes root and is valid only where `allow_root`
/// is set (directory listings). Host and SAF providers validate with this same rule before
/// touching disk or crossing JNI.
pub fn valid_relative_path(path: &str, allow_root: bool) -> bool {
    if path.is_empty() {
        return allow_root;
    }
    path.split('/').all(valid_entry_name)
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

#[cfg(unix)]
type EntryIdentity = (u64, u64);

#[cfg(unix)]
fn entry_identity(meta: &std::fs::Metadata) -> EntryIdentity {
    use std::os::unix::fs::MetadataExt;
    (meta.dev(), meta.ino())
}

#[cfg(not(unix))]
type EntryIdentity = (u64, u64);

#[cfg(not(unix))]
fn entry_identity(meta: &std::fs::Metadata) -> EntryIdentity {
    (meta.len(), meta.modified().ok().map_or(0, |_| 1))
}

#[cfg(any(target_os = "linux", target_os = "android"))]
const RENAME_NOREPLACE: libc::c_uint = 1;
#[cfg(any(target_os = "linux", target_os = "android"))]
const RENAME_EXCHANGE: libc::c_uint = 2;

#[cfg(any(target_os = "linux", target_os = "android"))]
fn renameat2(old: &Path, new: &Path, flags: libc::c_uint) -> std::io::Result<()> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;

    let old = CString::new(old.as_os_str().as_bytes())
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidInput, "NUL in path"))?;
    let new = CString::new(new.as_os_str().as_bytes())
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidInput, "NUL in path"))?;
    // SAFETY: both paths are live NUL-terminated C strings for the duration of the syscall; the
    // libc syscall wrapper is the same function used on Linux and Android (no API-30 symbol
    // dependency on Android, where `renameat2` is only exported from API 30).
    #[allow(unsafe_code)]
    let rc = unsafe {
        libc::syscall(
            libc::SYS_renameat2,
            libc::AT_FDCWD as libc::c_long,
            old.as_ptr(),
            libc::AT_FDCWD as libc::c_long,
            new.as_ptr(),
            flags as libc::c_long,
        )
    };
    if rc == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn rename_noreplace(from: &Path, to: &Path) -> std::io::Result<()> {
    renameat2(from, to, RENAME_NOREPLACE)
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn exchange_paths(a: &Path, b: &Path) -> std::io::Result<()> {
    renameat2(a, b, RENAME_EXCHANGE)
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn rename_noreplace(from: &Path, to: &Path) -> std::io::Result<()> {
    // Portable safe fallback: `hard_link` refuses an existing destination atomically on Unix
    // (no overwrite race), then the source name is removed. Directories cannot be hard-linked,
    // so fail safely instead of falling back to an overwriting rename; production/CI targets are
    // Linux/Android where `renameat2(RENAME_NOREPLACE)` handles all entry types atomically.
    let meta = std::fs::symlink_metadata(from)?;
    if meta.is_dir() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "atomic no-replace directory rename unavailable on this platform",
        ));
    }
    #[cfg(unix)]
    {
        std::fs::hard_link(from, to)?;
        std::fs::remove_file(from)?;
        Ok(())
    }
    #[cfg(not(unix))]
    {
        let _ = (from, to);
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "atomic no-replace rename unavailable on this platform",
        ))
    }
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn exchange_paths(a: &Path, b: &Path) -> std::io::Result<()> {
    // Atomic exchange is unavailable: fail safely without touching the target (caller removes
    // its temp file and reports Unwritable).
    let _ = (a, b);
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "atomic exchange unavailable",
    ))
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

    /// Canonical notes root (resolving a symlinked root), or the mapped I/O error.
    fn canonical_root(&self) -> Result<PathBuf, FileError> {
        std::fs::canonicalize(&self.root).map_err(map_io)
    }

    /// Walks `candidate` from itself toward the filesystem root and returns the first ancestor
    /// that exists (a dangling symlink itself counts as existing here). Missing trailing
    /// components are returned implicitly by `contained_path` via `strip_prefix`.
    fn existing_ancestor(candidate: &Path) -> Result<&Path, FileError> {
        for ancestor in candidate.ancestors() {
            match std::fs::symlink_metadata(ancestor) {
                Ok(_) => return Ok(ancestor),
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(err) => return Err(map_io(err)),
            }
        }
        Err(FileError::NotFound)
    }

    /// Canonicalizes `candidate`'s nearest existing ancestor, requires the result to stay inside
    /// `canonical_root`, and reattaches any not-yet-created trailing components. A dangling
    /// symlink resolves to no target and is rejected as an invalid name rather than an escape.
    fn contained_path(canonical_root: &Path, candidate: &Path) -> Result<PathBuf, FileError> {
        let ancestor = Self::existing_ancestor(candidate)?;
        let resolved = match std::fs::canonicalize(ancestor) {
            Ok(resolved) => resolved,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return Err(FileError::InvalidName);
            }
            Err(err) => return Err(map_io(err)),
        };
        if !resolved.starts_with(canonical_root) {
            return Err(FileError::InvalidName);
        }
        let tail = candidate
            .strip_prefix(ancestor)
            .map_err(|_| FileError::InvalidName)?;
        let full = if tail.as_os_str().is_empty() {
            resolved
        } else {
            resolved.join(tail)
        };
        if !full.starts_with(canonical_root) {
            return Err(FileError::InvalidName);
        }
        Ok(full)
    }

    /// Resolves a relative document name under the canonical root, refusing anything that escapes
    /// it through symlinks or path syntax. Returns the canonical path used for the actual I/O.
    pub fn resolve(&self, name: &str) -> Result<PathBuf, FileError> {
        if !valid_relative_path(name, false) {
            return Err(FileError::InvalidName);
        }
        let canonical_root = self.canonical_root()?;
        let candidate = canonical_root.join(name);
        Self::contained_path(&canonical_root, &candidate)
    }

    /// Resolves a directory under the root; the empty name is the canonical root itself.
    pub fn resolve_dir(&self, dir: &str) -> Result<PathBuf, FileError> {
        let canonical_root = self.canonical_root()?;
        if dir.is_empty() {
            return Ok(canonical_root);
        }
        if !valid_relative_path(dir, false) {
            return Err(FileError::InvalidName);
        }
        let candidate = canonical_root.join(dir);
        Self::contained_path(&canonical_root, &candidate)
    }

    /// Lists one directory under the root as sorted entries with size/modification metadata.
    /// Symlink entries that resolve outside the canonical root are skipped. Errors are values,
    /// never panics.
    pub fn list_dir(&self, dir: &str) -> Result<Vec<Entry>, FileError> {
        let canonical_root = self.canonical_root()?;
        let path = self.resolve_dir(dir)?;
        let listing = std::fs::read_dir(path).map_err(map_io)?;
        let mut entries = Vec::new();
        for item in listing {
            let item = item.map_err(map_io)?;
            if !Self::symlink_within_root(&item, &canonical_root) {
                continue;
            }
            if let Some(entry) = Self::entry_from_dir_entry(item) {
                entries.push(entry);
            }
        }
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(entries)
    }

    /// Whether `item` is safe to list: regular entries are kept; symlinks are kept only when
    /// they resolve inside `canonical_root`.
    fn symlink_within_root(item: &std::fs::DirEntry, canonical_root: &Path) -> bool {
        let is_symlink = item.file_type().is_ok_and(|kind| kind.is_symlink());
        if !is_symlink {
            return true;
        }
        std::fs::canonicalize(item.path()).is_ok_and(|target| target.starts_with(canonical_root))
    }

    /// Converts one directory entry to the provider's [`Entry`], ignoring invalid Unicode names.
    fn entry_from_dir_entry(item: std::fs::DirEntry) -> Option<Entry> {
        let name = item.file_name().into_string().ok()?;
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
        Some(Entry {
            name,
            is_dir,
            size,
            modified,
        })
    }

    /// Reads a document's bytes. Errors are values, never panics.
    pub fn read(&self, name: &str) -> Result<Vec<u8>, FileError> {
        let path = self.resolve(name)?;
        std::fs::read(path).map_err(map_io)
    }

    /// Replaces a document's bytes atomically: write a temp file in the same directory, sync it,
    /// then exchange it with the existing target using Linux/Android `renameat2(RENAME_EXCHANGE)`
    /// and verify the replaced directory entry still has the identity captured before the write.
    /// A target deleted or renamed away yields `NotFound` without resurrecting it; a target
    /// replaced by another writer is restored and the write fails with `Unwritable` (best-effort
    /// rollback if the second exchange fails). On platforms/filesystems without atomic exchange
    /// the write fails safely with `Unwritable` and leaves the target untouched. A failure at any
    /// step removes the temp file and leaves the existing document untouched (never truncated or
    /// half-written).
    pub fn write(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        self.write_with_hook(name, bytes, || {})
    }

    fn write_with_hook(
        &self,
        name: &str,
        bytes: &[u8],
        before_exchange: impl FnOnce(),
    ) -> Result<(), FileError> {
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
        let expected = match std::fs::symlink_metadata(&path) {
            Ok(meta) => entry_identity(&meta),
            Err(err) => return Err(map_io(err)),
        };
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
            before_exchange();
            if let Err(err) = exchange_paths(&tmp, &path) {
                let _ = std::fs::remove_file(&tmp);
                return Err(map_write_io(err));
            }
            let replaced = std::fs::symlink_metadata(&tmp)
                .ok()
                .map(|m| entry_identity(&m));
            if replaced.as_ref() == Some(&expected) {
                let _ = std::fs::remove_file(&tmp);
                return Ok(());
            }
            // Another writer replaced the target between the precheck and the exchange. Put its
            // entry back and remove our temp copy, failing the write instead of clobbering it.
            if exchange_paths(&tmp, &path).is_err() {
                // Last-resort restore of the externally replaced entry over our own temp copy.
                let _ = std::fs::rename(&tmp, &path);
            } else {
                let _ = std::fs::remove_file(&tmp);
            }
            return Err(FileError::Unwritable);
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

    /// Renames a file or directory without overwriting an existing destination using
    /// `renameat2(RENAME_NOREPLACE)` atomically (Linux/Android). The source must exist, the
    /// destination must be absent, and the destination parent must be a directory; failures leave
    /// both sides untouched.
    pub fn rename(&self, from: &str, to: &str) -> Result<(), FileError> {
        self.rename_with_hook(from, to, || {})
    }

    fn rename_with_hook(
        &self,
        from: &str,
        to: &str,
        after_precheck: impl FnOnce(),
    ) -> Result<(), FileError> {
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
        after_precheck();
        rename_noreplace(&from_path, &to_path).map_err(map_write_io)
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn temp_root(tag: &str) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "amarkdown-files-unit-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("create test root");
        root
    }

    fn leftover_temps(root: &Path) -> Vec<String> {
        std::fs::read_dir(root)
            .expect("read root")
            .filter_map(|entry| entry.ok())
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| name.starts_with(".amarkdown-tmp-"))
            .collect()
    }

    #[test]
    fn rename_does_not_overwrite_destination_created_after_precheck() {
        let root = temp_root("rename-race");
        std::fs::write(root.join("from.md"), b"source").unwrap();
        let dir = LocalDir::new(&root);

        let error = dir
            .rename_with_hook("from.md", "to.md", || {
                std::fs::write(root.join("to.md"), b"external").unwrap();
            })
            .unwrap_err();
        assert_eq!(error, FileError::AlreadyExists);
        assert_eq!(std::fs::read(root.join("from.md")).unwrap(), b"source");
        assert_eq!(std::fs::read(root.join("to.md")).unwrap(), b"external");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rename_directory_does_not_overwrite_destination_created_after_precheck() {
        let root = temp_root("rename-dir-race");
        std::fs::create_dir(root.join("from")).unwrap();
        std::fs::write(root.join("from/keep.md"), b"source").unwrap();
        let dir = LocalDir::new(&root);

        let error = dir
            .rename_with_hook("from", "to", || {
                std::fs::create_dir(root.join("to")).unwrap();
                std::fs::write(root.join("to/external.md"), b"external").unwrap();
            })
            .unwrap_err();
        assert_eq!(error, FileError::AlreadyExists);
        assert_eq!(std::fs::read(root.join("from/keep.md")).unwrap(), b"source");
        assert_eq!(
            std::fs::read(root.join("to/external.md")).unwrap(),
            b"external"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn write_does_not_resurrect_target_deleted_after_precheck() {
        let root = temp_root("write-delete-race");
        std::fs::write(root.join("note.md"), b"old").unwrap();
        let dir = LocalDir::new(&root);

        let error = dir
            .write_with_hook("note.md", b"new", || {
                std::fs::remove_file(root.join("note.md")).unwrap();
            })
            .unwrap_err();
        assert_eq!(error, FileError::NotFound);
        assert!(
            !root.join("note.md").exists(),
            "deleted target stays absent"
        );
        assert_eq!(leftover_temps(&root), Vec::<String>::new());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn write_does_not_overwrite_target_replaced_after_precheck() {
        let root = temp_root("write-replace-race");
        std::fs::write(root.join("note.md"), b"old").unwrap();
        let dir = LocalDir::new(&root);

        let error = dir
            .write_with_hook("note.md", b"new", || {
                std::fs::remove_file(root.join("note.md")).unwrap();
                std::fs::write(root.join("note.md"), b"external").unwrap();
            })
            .unwrap_err();
        assert_eq!(error, FileError::Unwritable);
        assert_eq!(
            std::fs::read(root.join("note.md")).unwrap(),
            b"external",
            "externally replaced target is restored"
        );
        assert_eq!(leftover_temps(&root), Vec::<String>::new());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn write_replaces_existing_file_and_rejects_missing_target_and_directory() {
        let root = temp_root("write-basic");
        std::fs::write(root.join("note.md"), b"old").unwrap();
        std::fs::create_dir(root.join("folder")).unwrap();
        let dir = LocalDir::new(&root);

        dir.write("note.md", b"new bytes")
            .expect("replace existing");
        assert_eq!(std::fs::read(root.join("note.md")).unwrap(), b"new bytes");
        assert_eq!(leftover_temps(&root), Vec::<String>::new());
        assert_eq!(
            dir.write("missing.md", b"x").unwrap_err(),
            FileError::NotFound
        );
        assert!(!root.join("missing.md").exists());
        assert_eq!(
            dir.write("folder", b"x").unwrap_err(),
            FileError::Unreadable
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
