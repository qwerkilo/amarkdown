//! Document sharing seam and the transient notice used by copy/share actions.

use crate::wire::share as share_wire;

/// Seconds a document action notice stays visible before auto-dismissing.
pub const NOTICE_SECONDS: f64 = 2.0;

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

/// Accessibility role/live-region flavour of a document action notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentNoticeKind {
    /// Non-blocking success status (copy succeeded).
    Status,
    /// Non-blocking failure alert (copy/share failed).
    Alert,
}

impl DocumentNoticeKind {
    /// ARIA role spoken by the notice.
    pub fn role(self) -> &'static str {
        match self {
            DocumentNoticeKind::Status => "status",
            DocumentNoticeKind::Alert => "alert",
        }
    }
}

/// A transient non-blocking bottom toast shown over the document screens until `until` (app clock).
#[derive(Clone, Debug, PartialEq)]
pub struct DocumentNotice {
    /// Status or alert semantics.
    pub kind: DocumentNoticeKind,
    /// Copy from `strings.rs`.
    pub text: &'static str,
    /// App-clock deadline in seconds.
    pub until: f64,
}
