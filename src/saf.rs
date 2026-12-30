//! Platform-agnostic SAF provider protocol.
//!
//! Kotlin's `SafBridge` exposes the persisted tree's status and list/read/write operations over
//! JNI as status strings, UTF-8 JSON listing envelopes and byte arrays. [`SafTransport`] is that
//! protocol in plain Rust, so [`SafProvider`] can be exercised on the host with a fake transport;
//! the Android-only `crate::android` module implements the transport with JNI calls.

use crate::files::{Entry, FileError, FileProvider, valid_entry_name, valid_relative_path};
use crate::root::{FolderError, FolderState, RootBackend, RootInfo};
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
    /// UTF-8 JSON root-list envelope: `{"ok":true,"active":"<id>","roots":[{"uri":"…","name":"…","active":true}]}`.
    fn roots_json(&self) -> String {
        String::new()
    }
    /// Decimal revision/signature of the persisted root list and active selection.
    fn roots_revision(&self) -> String {
        String::new()
    }
    /// `"ok"` or an error code. Selects a persisted root as active.
    fn select_root(&self, _id: &str) -> String {
        String::new()
    }
    /// `"ok"` or an error code. Removes a persisted root authorization without deleting files.
    fn remove_root(&self, _id: &str) -> String {
        String::new()
    }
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

fn parse_result(result: &str) -> Result<(), FileError> {
    if result.trim() == wire::RESULT_OK {
        Ok(())
    } else {
        Err(parse_error(result))
    }
}

fn require_path(path: &str, allow_root: bool) -> Result<(), FileError> {
    if valid_relative_path(path, allow_root) {
        Ok(())
    } else {
        Err(FileError::InvalidName)
    }
}

fn json_str<'a>(value: &'a rune_json::Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(rune_json::Value::as_str)
}

fn parse_root_entry(item: &rune_json::Value, top_active: Option<&str>) -> Option<RootInfo> {
    let id = json_str(item, "uri")
        .or_else(|| json_str(item, "id"))?
        .trim();
    if id.is_empty() {
        return None;
    }
    let name = json_str(item, "name")
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(id);
    let active = item
        .get("active")
        .and_then(rune_json::Value::as_bool)
        .unwrap_or(false)
        || top_active == Some(id);
    Some(RootInfo {
        id: id.to_owned(),
        name: name.to_owned(),
        active,
        removable: true,
    })
}

fn parse_roots(json: &str) -> Vec<RootInfo> {
    let Ok(value) = rune_json::parse_owned(json) else {
        return Vec::new();
    };
    if !value
        .get("ok")
        .and_then(rune_json::Value::as_bool)
        .unwrap_or(false)
    {
        return Vec::new();
    }
    let Some(raw_roots) = value.get("roots").and_then(rune_json::Value::as_array) else {
        return Vec::new();
    };
    let top_active = json_str(&value, "active");
    let mut roots: Vec<RootInfo> = Vec::with_capacity(raw_roots.len());
    for item in raw_roots {
        if let Some(root) = parse_root_entry(item, top_active)
            && !roots.iter().any(|existing| existing.id == root.id)
        {
            roots.push(root);
        }
    }
    roots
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
        let name = json_str(item, "name").ok_or(FileError::Unreadable)?;
        if !valid_entry_name(name) {
            continue;
        }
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

    fn roots(&self) -> Vec<RootInfo> {
        parse_roots(&self.transport.roots_json())
    }

    fn roots_revision(&self) -> u64 {
        self.transport.roots_revision().trim().parse().unwrap_or(0)
    }

    fn select_root(&mut self, id: &str) -> bool {
        self.transport.select_root(id).trim() == wire::RESULT_OK
    }

    fn remove_root(&mut self, id: &str) -> bool {
        self.transport.remove_root(id).trim() == wire::RESULT_OK
    }
}

impl FileProvider for SafProvider {
    fn list_dir(&self, dir: &str) -> Result<Vec<Entry>, FileError> {
        require_path(dir, true)?;
        parse_listing(&self.transport.list_dir(dir))
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, FileError> {
        require_path(name, false)?;
        self.transport
            .read_file(name)
            .ok_or_else(|| parse_error(&self.transport.last_error()))
    }

    fn write(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        require_path(name, false)?;
        parse_result(&self.transport.write_file(name, bytes))
    }

    fn create_file(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        require_path(name, false)?;
        parse_result(&self.transport.create_file(name, bytes))
    }

    fn create_dir(&self, name: &str) -> Result<(), FileError> {
        require_path(name, false)?;
        parse_result(&self.transport.create_dir(name))
    }

    fn rename(&self, from: &str, to: &str) -> Result<(), FileError> {
        require_path(from, false)?;
        require_path(to, false)?;
        parse_result(&self.transport.rename(from, to))
    }

    fn delete(&self, name: &str) -> Result<(), FileError> {
        require_path(name, false)?;
        parse_result(&self.transport.delete(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saf_error_and_picker_result_mappings_cover_known_and_unknown_codes() {
        for (code, expected) in [
            ("not_found", FileError::NotFound),
            ("already_exists", FileError::AlreadyExists),
            ("revoked", FileError::PermissionLost),
            ("invalid_name", FileError::InvalidName),
            ("unwritable", FileError::Unwritable),
            ("unreadable", FileError::Unreadable),
            ("too_large", FileError::TooLarge),
            (" unknown ", FileError::Unreadable),
            ("", FileError::Unreadable),
        ] {
            assert_eq!(parse_error(code), expected, "error {code:?}");
        }
        assert_eq!(parse_result("ok"), Ok(()));
        assert_eq!(parse_result(" ok "), Ok(()));
        assert_eq!(
            parse_result("already_exists"),
            Err(FileError::AlreadyExists)
        );
        assert_eq!(parse_result("unknown"), Err(FileError::Unreadable));
        assert_eq!(parse_result(""), Err(FileError::Unreadable));

        assert_eq!(parse_pick_error(""), None);
        assert_eq!(parse_pick_error("none"), None);
        assert_eq!(
            parse_pick_error("permission_denied"),
            Some(FolderError::PermissionDenied)
        );
        assert_eq!(parse_pick_error("failed"), Some(FolderError::PickerFailed));
        assert_eq!(parse_pick_error("other"), Some(FolderError::PickerFailed));
    }

    #[test]
    fn saf_listing_parses_valid_entries_and_filters_invalid_names() {
        let listing = parse_listing(
            r#"{"ok":true,"entries":[
                {"name":"b.md","is_dir":false,"size":9,"modified":123},
                {"name":"folder","is_dir":true,"size":99},
                {"name":"..","is_dir":false},
                {"name":"a/b.md","is_dir":false},
                {"name":"bad\\name","is_dir":false},
                {"name":"bad\u0007name","is_dir":false},
                {"name":"","is_dir":false},
                {"name":".hidden.md","is_dir":false,"size":2}
            ]}"#,
        )
        .expect("valid listing");
        let names: Vec<&str> = listing.iter().map(|entry| entry.name.as_str()).collect();
        assert_eq!(names, [".hidden.md", "b.md", "folder"]);
        assert_eq!(listing[0].size, 2);
        assert_eq!(listing[1].size, 9);
        assert_eq!(listing[1].modified, Some(123));
        assert!(listing[2].is_dir);
        assert_eq!(listing[2].size, 0, "directory sizes normalize to zero");

        assert_eq!(
            parse_listing(r#"{"ok":true,"entries":[{"name":".."},{"name":"a/b"}]}"#).unwrap(),
            []
        );
        assert_eq!(
            parse_listing(r#"{"ok":false,"error":"too_large"}"#).unwrap_err(),
            FileError::TooLarge
        );
    }

    #[test]
    fn saf_malformed_listing_and_paths_fail_safely() {
        for malformed in [
            "not json",
            r#"{"ok":true}"#,
            r#"{"ok":true,"entries":{}}"#,
            r#"{"ok":true,"entries":[{"is_dir":false}]}"#,
            r#"{"ok":true,"entries":[{"name":7}]}"#,
            r#"{"ok":false,"error":"unknown"}"#,
        ] {
            assert_eq!(
                parse_listing(malformed).unwrap_err(),
                FileError::Unreadable,
                "malformed listing {malformed:?}"
            );
        }

        assert_eq!(require_path("", true), Ok(()));
        assert_eq!(require_path("", false), Err(FileError::InvalidName));
        for invalid in ["/abs", "../escape", "a//b", "a\\b", "a\u{1}b", ".", ".."] {
            assert_eq!(
                require_path(invalid, true),
                Err(FileError::InvalidName),
                "{invalid:?}"
            );
            assert_eq!(
                require_path(invalid, false),
                Err(FileError::InvalidName),
                "{invalid:?}"
            );
        }
        for valid in ["note.md", "旅行/周末.md", ".hidden.md"] {
            assert_eq!(require_path(valid, true), Ok(()), "{valid:?}");
            assert_eq!(require_path(valid, false), Ok(()), "{valid:?}");
        }
    }
}
