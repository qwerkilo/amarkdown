//! Platform-agnostic SAF provider protocol.
//!
//! Kotlin's `SafBridge` exposes the persisted tree's status and list/read/write operations over
//! JNI as status strings, UTF-8 JSON listing envelopes and byte arrays. [`SafTransport`] is that
//! protocol in plain Rust, so [`SafProvider`] can be exercised on the host with a fake transport;
//! the Android-only `crate::android` module implements the transport with JNI calls.

use crate::files::{Entry, FileError, FileProvider};
use crate::root::{FolderError, FolderState, RootBackend};
use crate::wire::saf as wire;

/// JNI-shaped operations provided by the Kotlin `SafBridge` object.
pub trait SafTransport {
    /// `"none"` (no folder chosen), `"ready"`, or `"revoked"` (permission lost/unreachable).
    fn root_status(&self) -> String;
    /// `"ok"` when the system folder picker was launched; otherwise an error code.
    fn pick_folder(&self) -> String;
    /// One-shot folder-picker failure code ("none" means no failure), consumed on read.
    fn take_pick_error(&self) -> Option<String> {
        None
    }
    /// UTF-8 JSON listing envelope: `{"ok":true,"entries":[...]}` or
    /// `{"ok":false,"error":"<code>"}`.
    fn list_dir(&self, path: &str) -> String;
    /// File bytes, or `None` on failure (see [`SafTransport::last_error`]).
    fn read_file(&self, path: &str) -> Option<Vec<u8>>;
    /// Error code from the last failed [`SafTransport::read_file`].
    fn last_error(&self) -> String;
    /// `"ok"` or an error code. Replaces an existing file only (never creates one).
    fn write_file(&self, path: &str, bytes: &[u8]) -> String;
    /// `"ok"` or an error code. Exclusively creates a new document.
    fn create_file(&self, path: &str, bytes: &[u8]) -> String;
    /// `"ok"` or an error code. Exclusively creates a new directory.
    fn create_dir(&self, path: &str) -> String;
    /// `"ok"` or an error code. Renames without overwriting an existing destination.
    fn rename(&self, from: &str, to: &str) -> String;
    /// `"ok"` or an error code. Deletes a file or directory recursively.
    fn delete(&self, path: &str) -> String;
}

/// Android SAF-backed [`RootBackend`] / [`FileProvider`] talking to a [`SafTransport`].
pub struct SafProvider {
    transport: Box<dyn SafTransport>,
}

impl SafProvider {
    pub fn new(transport: impl SafTransport + 'static) -> Self {
        Self {
            transport: Box::new(transport),
        }
    }
}

fn parse_status(status: &str) -> FolderState {
    match status.trim() {
        wire::STATUS_READY => FolderState::Ready,
        wire::STATUS_NONE => FolderState::Unselected,
        _ => FolderState::Revoked,
    }
}

fn parse_error(code: &str) -> FileError {
    match code.trim() {
        wire::ERROR_NOT_FOUND => FileError::NotFound,
        wire::ERROR_ALREADY_EXISTS => FileError::AlreadyExists,
        wire::ERROR_REVOKED => FileError::PermissionLost,
        wire::ERROR_INVALID_NAME => FileError::InvalidName,
        wire::ERROR_UNWRITABLE => FileError::Unwritable,
        wire::ERROR_TOO_LARGE => FileError::TooLarge,
        _ => FileError::Unreadable,
    }
}

fn parse_pick_error(code: &str) -> Option<FolderError> {
    match code.trim() {
        "" | wire::PICK_ERROR_NONE => None,
        wire::PICK_ERROR_PERMISSION_DENIED => Some(FolderError::PermissionDenied),
        _ => Some(FolderError::PickerFailed),
    }
}

/// Validates a `/`-separated path relative to the SAF tree root. The empty path names the root
/// itself and is only valid for directory listings.
fn valid_path(path: &str, allow_empty: bool) -> bool {
    if path.is_empty() {
        return allow_empty;
    }
    path.split('/')
        .all(|segment| !segment.is_empty() && segment != "." && segment != "..")
}

fn json_str<'a>(value: &'a rune_json::Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(rune_json::Value::as_str)
}

fn parse_listing(json: &str) -> Result<Vec<Entry>, FileError> {
    let value = rune_json::parse_owned(json).map_err(|_| FileError::Unreadable)?;
    if !value
        .get("ok")
        .and_then(rune_json::Value::as_bool)
        .unwrap_or(false)
    {
        return Err(parse_error(
            json_str(&value, "error").unwrap_or("unreadable"),
        ));
    }
    let raw_entries = value
        .get("entries")
        .and_then(rune_json::Value::as_array)
        .ok_or(FileError::Unreadable)?;
    let mut entries = Vec::with_capacity(raw_entries.len());
    for item in raw_entries {
        let name = json_str(item, "name")
            .filter(|name| !name.is_empty())
            .ok_or(FileError::Unreadable)?;
        let is_dir = item
            .get("is_dir")
            .and_then(rune_json::Value::as_bool)
            .unwrap_or(false);
        let size = if is_dir {
            0
        } else {
            item.get("size")
                .and_then(rune_json::Value::as_u64)
                .unwrap_or(0)
        };
        let modified = item.get("modified").and_then(rune_json::Value::as_u64);
        entries.push(Entry {
            name: name.to_owned(),
            is_dir,
            size,
            modified,
        });
    }
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(entries)
}

impl RootBackend for SafProvider {
    fn root_state(&self) -> FolderState {
        parse_status(&self.transport.root_status())
    }

    fn pick_folder(&self) -> bool {
        self.transport.pick_folder().trim() == wire::PICK_OK
    }

    fn take_folder_error(&self) -> Option<FolderError> {
        self.transport
            .take_pick_error()
            .as_deref()
            .and_then(parse_pick_error)
    }
}

impl FileProvider for SafProvider {
    fn list_dir(&self, dir: &str) -> Result<Vec<Entry>, FileError> {
        if !valid_path(dir, true) {
            return Err(FileError::InvalidName);
        }
        parse_listing(&self.transport.list_dir(dir))
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, FileError> {
        if !valid_path(name, false) {
            return Err(FileError::InvalidName);
        }
        self.transport
            .read_file(name)
            .ok_or_else(|| parse_error(&self.transport.last_error()))
    }

    fn write(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        if !valid_path(name, false) {
            return Err(FileError::InvalidName);
        }
        let result = self.transport.write_file(name, bytes);
        if result.trim() == wire::RESULT_OK {
            Ok(())
        } else {
            Err(parse_error(&result))
        }
    }

    fn create_file(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        if !valid_path(name, false) {
            return Err(FileError::InvalidName);
        }
        let result = self.transport.create_file(name, bytes);
        if result.trim() == wire::RESULT_OK {
            Ok(())
        } else {
            Err(parse_error(&result))
        }
    }

    fn create_dir(&self, name: &str) -> Result<(), FileError> {
        if !valid_path(name, false) {
            return Err(FileError::InvalidName);
        }
        let result = self.transport.create_dir(name);
        if result.trim() == wire::RESULT_OK {
            Ok(())
        } else {
            Err(parse_error(&result))
        }
    }

    fn rename(&self, from: &str, to: &str) -> Result<(), FileError> {
        if !valid_path(from, false) || !valid_path(to, false) {
            return Err(FileError::InvalidName);
        }
        let result = self.transport.rename(from, to);
        if result.trim() == wire::RESULT_OK {
            Ok(())
        } else {
            Err(parse_error(&result))
        }
    }

    fn delete(&self, name: &str) -> Result<(), FileError> {
        if !valid_path(name, false) {
            return Err(FileError::InvalidName);
        }
        let result = self.transport.delete(name);
        if result.trim() == wire::RESULT_OK {
            Ok(())
        } else {
            Err(parse_error(&result))
        }
    }
}
