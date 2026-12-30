//! External-document seam: Markdown files opened from the Android file manager (`ACTION_VIEW` /
//! `ACTION_EDIT`) without becoming part of the authorized library folder.
//!
//! Kotlin `ExternalFileBridge` reads the intent URI on a background thread, holds one pending
//! open result and the active external URI, and exposes them over JNI as wire status/result codes.
//! [`ExternalDocuments`] is the platform-agnostic seam; host builds use
//! [`UnsupportedExternalDocuments`] and headless tests inject a scripted fake. Writes target the
//! active external URI through the provider's own stream replacement (best-effort, non-atomic and
//! provider-controlled — distinct from the SAF folder temp/backup swap).

use crate::files::{Entry, FileError, FileProvider};
use crate::wire::{external as wire, saf as saf_wire};

/// One-shot status of the external file-manager open flow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExternalOpenState {
    None,
    Pending,
    Picked,
    ReadError,
    TooLarge,
    Unsupported,
}

/// Maps a Kotlin `takePendingOpenStatus` wire code conservatively: unknown codes fail as
/// [`ExternalOpenState::ReadError`], never silently succeed.
pub fn parse_open_status(code: &str) -> ExternalOpenState {
    match code.trim() {
        wire::STATUS_NONE => ExternalOpenState::None,
        wire::STATUS_PENDING => ExternalOpenState::Pending,
        wire::STATUS_PICKED => ExternalOpenState::Picked,
        wire::STATUS_READ_ERROR => ExternalOpenState::ReadError,
        wire::STATUS_TOO_LARGE => ExternalOpenState::TooLarge,
        wire::STATUS_UNSUPPORTED => ExternalOpenState::Unsupported,
        _ => ExternalOpenState::ReadError,
    }
}

/// Maps an `ExternalFileBridge.writeActive` wire result to a [`FileError`]. Unknown codes fail as
/// [`FileError::Unreadable`], never success.
pub fn parse_write_result(result: &str) -> Result<(), FileError> {
    if result.trim() == saf_wire::RESULT_OK {
        return Ok(());
    }
    Err(match result.trim() {
        saf_wire::ERROR_NOT_FOUND => FileError::NotFound,
        saf_wire::ERROR_ALREADY_EXISTS => FileError::AlreadyExists,
        saf_wire::ERROR_REVOKED => FileError::PermissionLost,
        saf_wire::ERROR_INVALID_NAME => FileError::InvalidName,
        saf_wire::ERROR_UNWRITABLE => FileError::Unwritable,
        saf_wire::ERROR_TOO_LARGE => FileError::TooLarge,
        _ => FileError::Unreadable,
    })
}

/// Narrow platform seam for external file-manager documents: poll the one-shot pending open
/// status, read its display name/bytes, activate or discard the pending URI, write the current
/// external document back to its active URI, and clear the active URI when leaving it.
pub trait ExternalDocuments {
    /// Current pending-open status (terminal error statuses are consumed on read).
    fn open_state(&self) -> ExternalOpenState;
    /// Optional display name of the pending picked document (read before consuming bytes).
    fn pending_name(&self) -> Option<String>;
    /// Consumes the picked document bytes; the pending URI stays available until accepted or
    /// discarded so a failed flush or invalid UTF-8 never switches the active write-back target.
    fn take_pending_bytes(&self) -> Option<Vec<u8>>;
    /// Activates the pending URI as the active write-back target. Returns whether activation
    /// succeeded.
    fn accept_pending(&self) -> bool;
    /// Drops any pending open result/URI without touching the active write-back target.
    fn discard_pending(&self);
    /// Writes `bytes` to the active external URI (best-effort provider stream write).
    fn write_active(&self, bytes: &[u8]) -> Result<(), FileError>;
    /// Clears the active external URI (leaving the external document).
    fn clear_active(&self);
}

/// Host/headless default: no external file-manager integration.
pub struct UnsupportedExternalDocuments;

impl ExternalDocuments for UnsupportedExternalDocuments {
    fn open_state(&self) -> ExternalOpenState {
        ExternalOpenState::None
    }

    fn pending_name(&self) -> Option<String> {
        None
    }

    fn take_pending_bytes(&self) -> Option<Vec<u8>> {
        None
    }

    fn accept_pending(&self) -> bool {
        false
    }

    fn discard_pending(&self) {}

    fn write_active(&self, _bytes: &[u8]) -> Result<(), FileError> {
        Err(FileError::Unwritable)
    }

    fn clear_active(&self) {}
}

/// [`FileProvider`] over the active external document: session reads are unavailable (the open
/// bytes come from the pending-open seam) and writes always target the active external URI.
pub(crate) struct ExternalFileProvider<'a> {
    pub(crate) docs: &'a dyn ExternalDocuments,
}

impl FileProvider for ExternalFileProvider<'_> {
    fn list_dir(&self, _dir: &str) -> Result<Vec<Entry>, FileError> {
        Err(FileError::Unreadable)
    }

    fn read(&self, _name: &str) -> Result<Vec<u8>, FileError> {
        Err(FileError::Unreadable)
    }

    fn write(&self, _name: &str, bytes: &[u8]) -> Result<(), FileError> {
        self.docs.write_active(bytes)
    }
}

/// [`FileProvider`] used only for one external open: serves the already-validated pending bytes to
/// [`crate::session::EditingSession::open`] while forwarding any write to the external seam (the
/// caller has already flushed the previous active document, so `open` performs no write).
pub(crate) struct PendingOpenProvider<'a> {
    pub(crate) docs: &'a dyn ExternalDocuments,
    pub(crate) name: &'a str,
    pub(crate) source: &'a str,
}

impl FileProvider for PendingOpenProvider<'_> {
    fn list_dir(&self, _dir: &str) -> Result<Vec<Entry>, FileError> {
        Err(FileError::Unreadable)
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, FileError> {
        if name == self.name {
            Ok(self.source.as_bytes().to_vec())
        } else {
            Err(FileError::NotFound)
        }
    }

    fn write(&self, _name: &str, bytes: &[u8]) -> Result<(), FileError> {
        self.docs.write_active(bytes)
    }
}
