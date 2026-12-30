package dev.amarkdown

/**
 * Wire status/error literals shared with Rust (`src/wire.rs`).
 *
 * The full JNI contract is documented in `docs/android-wire-protocol.md`; any change here must
 * update the Rust constants and that document together.
 */
object Wire {
    // SafBridge.rootStatus / pickFolder / writeFile / createFile / createDir / rename / delete / listing errors.
    const val SAF_STATUS_NONE = "none"
    const val SAF_STATUS_READY = "ready"
    const val SAF_STATUS_REVOKED = "revoked"

    const val PICK_OK = "ok"
    const val PICK_UNAVAILABLE = "unavailable"
    const val PICK_FAILED = "failed"

    const val PICK_ERROR_NONE = "none"
    const val PICK_ERROR_PERMISSION_DENIED = "permission_denied"
    const val PICK_ERROR_FAILED = "failed"

    const val RESULT_OK = "ok"
    const val ERROR_NOT_FOUND = "not_found"
    const val ERROR_ALREADY_EXISTS = "already_exists"
    const val ERROR_REVOKED = "revoked"
    const val ERROR_INVALID_NAME = "invalid_name"
    const val ERROR_UNWRITABLE = "unwritable"
    const val ERROR_UNREADABLE = "unreadable"
    const val ERROR_TOO_LARGE = "too_large"

    // ImageBridge.pickImage / takeResultStatus.
    const val IMAGE_PICK_OK = "ok"
    const val IMAGE_PICK_UNAVAILABLE = "unavailable"
    const val IMAGE_PICK_FAILED = "failed"

    const val IMAGE_STATUS_NONE = "none"
    const val IMAGE_STATUS_PENDING = "pending"
    const val IMAGE_STATUS_PICKED = "picked"
    const val IMAGE_STATUS_CANCELLED = "cancelled"
    const val IMAGE_STATUS_ERROR = "error"
    const val IMAGE_STATUS_READ_ERROR = "read_error"
    const val IMAGE_STATUS_TOO_LARGE = "too_large"

    // SettingsBridge.setSetting.
    const val SETTINGS_RESULT_OK = "ok"
    const val SETTINGS_RESULT_UNAVAILABLE = "unavailable"
    const val SETTINGS_RESULT_FAILED = "failed"

    // ShareBridge.shareText.
    const val SHARE_RESULT_OK = "ok"
    const val SHARE_RESULT_UNAVAILABLE = "unavailable"
    const val SHARE_RESULT_FAILED = "failed"

    // SafBridge theme file open/save flow (ticket 07).
    const val THEME_FILE_PICK_OK = "ok"
    const val THEME_FILE_PICK_UNAVAILABLE = "unavailable"
    const val THEME_FILE_PICK_FAILED = "failed"
    const val THEME_FILE_STATUS_NONE = "none"
    const val THEME_FILE_STATUS_PENDING = "pending"
    const val THEME_FILE_STATUS_PICKED = "picked"
    const val THEME_FILE_STATUS_CANCELLED = "cancelled"
    const val THEME_FILE_STATUS_READ_ERROR = "read_error"
    const val THEME_FILE_STATUS_TOO_LARGE = "too_large"
    const val THEME_FILE_STATUS_SAVED = "saved"
    const val THEME_FILE_STATUS_WRITE_ERROR = "write_error"

    // ExternalFileBridge.takePendingOpenStatus.
    const val EXTERNAL_OPEN_STATUS_NONE = "none"
    const val EXTERNAL_OPEN_STATUS_PENDING = "pending"
    const val EXTERNAL_OPEN_STATUS_PICKED = "picked"
    const val EXTERNAL_OPEN_STATUS_READ_ERROR = "read_error"
    const val EXTERNAL_OPEN_STATUS_TOO_LARGE = "too_large"
    const val EXTERNAL_OPEN_STATUS_UNSUPPORTED = "unsupported"
}
