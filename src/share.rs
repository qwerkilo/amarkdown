//! Platform document-sharing seam and wire result mapping.

use crate::wire::share as share_wire;

/// Why handing Markdown to the system share sheet failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShareError {
    /// No host share sheet is bound/available.
    Unavailable,
    /// Launching the share sheet failed.
    Failed,
}

/// Narrow platform seam for opening the system share sheet with a file name subject and
/// Markdown text.
pub trait Sharer {
    /// Hands `subject` and `markdown` to the platform share sheet.
    fn share(&self, subject: &str, markdown: &str) -> Result<(), ShareError>;
}

/// Host/test default when no share sheet is available.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailableSharer;

impl Sharer for UnavailableSharer {
    fn share(&self, _subject: &str, _markdown: &str) -> Result<(), ShareError> {
        Err(ShareError::Unavailable)
    }
}

/// Maps a `ShareBridge.shareText` wire result; unknown codes fail safely as [`ShareError::Failed`].
pub fn share_result_from_wire(code: &str) -> Result<(), ShareError> {
    match code {
        share_wire::RESULT_OK => Ok(()),
        share_wire::RESULT_UNAVAILABLE => Err(ShareError::Unavailable),
        _ => Err(ShareError::Failed),
    }
}
