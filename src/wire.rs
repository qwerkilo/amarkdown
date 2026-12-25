//! Wire status/error codes shared between the Rust core and the thin Kotlin Android bridges.
//!
//! The full contract (methods, return values, one-shot semantics and JSON listing envelope) is
//! documented in `docs/android-wire-protocol.md`; Kotlin mirrors these literals in
//! `android/src/dev/amarkdown/Wire.kt`. Any change here must update both sides and that doc.

/// SAF folder/file bridge (`dev.amarkdown.SafBridge`) string protocol.
pub mod saf {
    /// `rootStatus`: no folder has been selected yet.
    pub const STATUS_NONE: &str = "none";
    /// `rootStatus`: persisted folder is authorized and reachable.
    pub const STATUS_READY: &str = "ready";
    /// `rootStatus`: previously chosen folder lost permission or is unreachable.
    pub const STATUS_REVOKED: &str = "revoked";

    /// `pickFolder`: system folder picker launched.
    pub const PICK_OK: &str = "ok";
    /// `pickFolder`: no bound Activity / picker could not launch.
    pub const PICK_UNAVAILABLE: &str = "unavailable";
    /// `pickFolder`: launching `ACTION_OPEN_DOCUMENT_TREE` threw.
    pub const PICK_FAILED: &str = "failed";

    /// `takePickError`: no pending folder-picker error.
    pub const PICK_ERROR_NONE: &str = "none";
    /// `takePickError`: `takePersistableUriPermission` was rejected by the system.
    pub const PICK_ERROR_PERMISSION_DENIED: &str = "permission_denied";
    /// `takePickError`: folder picker result was invalid or could not be launched.
    pub const PICK_ERROR_FAILED: &str = "failed";

    /// Generic success result of `writeFile`.
    pub const RESULT_OK: &str = "ok";

    /// Error codes in the JSON envelope, `lastError`, and mutation results.
    pub const ERROR_NOT_FOUND: &str = "not_found";
    pub const ERROR_ALREADY_EXISTS: &str = "already_exists";
    pub const ERROR_REVOKED: &str = "revoked";
    pub const ERROR_INVALID_NAME: &str = "invalid_name";
    pub const ERROR_UNWRITABLE: &str = "unwritable";
    pub const ERROR_UNREADABLE: &str = "unreadable";
    pub const ERROR_TOO_LARGE: &str = "too_large";

    /// Fallback UTF-8 JSON envelope when JNI cannot even return a listing.
    pub const JSON_UNREADABLE: &str = r#"{"ok":false,"error":"unreadable"}"#;
}

/// Image picker bridge (`dev.amarkdown.ImageBridge`) string protocol.
pub mod image {
    /// `pickImage`: picker launched (result arrives later through `takeResultStatus`).
    pub const PICK_OK: &str = "ok";
    /// `pickImage`: no bound Activity.
    pub const PICK_UNAVAILABLE: &str = "unavailable";
    /// `pickImage`: no system image picker intent could be launched.
    pub const PICK_FAILED: &str = "failed";

    /// `takeResultStatus` one-shot statuses.
    pub const STATUS_NONE: &str = "none";
    pub const STATUS_PENDING: &str = "pending";
    pub const STATUS_PICKED: &str = "picked";
    pub const STATUS_CANCELLED: &str = "cancelled";
    /// Picker could not be launched or failed unexpectedly.
    pub const STATUS_ERROR: &str = "error";
    /// Reading the chosen URI's bytes failed.
    pub const STATUS_READ_ERROR: &str = "read_error";
    /// Chosen image file exceeds the 32 MiB picker input cap.
    pub const STATUS_TOO_LARGE: &str = "too_large";
}

/// Settings bridge (`dev.amarkdown.SettingsBridge`) string protocol.
pub mod settings {
    /// `setSetting`: value stored.
    pub const RESULT_OK: &str = "ok";
    /// `setSetting`: no bound Activity / store unavailable.
    pub const RESULT_UNAVAILABLE: &str = "unavailable";
    /// `setSetting`: SharedPreferences write failed.
    pub const RESULT_FAILED: &str = "failed";
}

/// Share sheet bridge (`dev.amarkdown.ShareBridge`) string protocol.
pub mod share {
    /// `shareText`: system chooser launched.
    pub const RESULT_OK: &str = "ok";
    /// `shareText`: no bound Activity.
    pub const RESULT_UNAVAILABLE: &str = "unavailable";
    /// `shareText`: launching the chooser threw.
    pub const RESULT_FAILED: &str = "failed";
}

/// Android picker input size cap shared by `ImageBridge` and `SafBridge.readFile` (32 MiB).
pub const MAX_ANDROID_INPUT_BYTES: usize = 32 * 1024 * 1024;
