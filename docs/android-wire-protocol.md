# Android wire protocol (Rust ↔ Kotlin)

The Rust core talks to the thin Kotlin shell only through two JNI bridge objects:

- `dev.amarkdown.SafBridge` — persisted SAF folder status, listing, read and write.
- `dev.amarkdown.ImageBridge` — system image picker launch and one-shot picked bytes.

All literals live in one place on each side:

- Rust: `src/wire.rs` (`wire::saf`, `wire::image`, `MAX_ANDROID_INPUT_BYTES`)
- Kotlin: `android/src/dev/amarkdown/Wire.kt`

Change both sides and this document together. Unknown status/error strings fall back to safe
errors (`Revoked` / `Unreadable` / picker failure), never silently succeed.

## SafBridge

| JNI static method | Returns | Meaning |
| --- | --- | --- |
| `rootStatus(): String` | `"none"`, `"ready"`, `"revoked"` | No folder stored / authorized and reachable / permission lost, invalid URI or unreachable. Reachability is cached in Kotlin, invalidated on app foreground (`onAppForeground`), tree pick and SAF errors. Called only on lifecycle sync/error sync, never on a timer poll. |
| `pickFolder(): String` | `"ok"`, `"unavailable"`, `"failed"` | Launch request for `ACTION_OPEN_DOCUMENT_TREE`. Launch failure also records a `takePickError` code and is surfaced non-blockingly on the folder gate. |
| `takePickError(): String` | `"none"`, `"permission_denied"`, `"failed"` | One-shot folder-picker failure recorded by `onTreePicked` (e.g. `takePersistableUriPermission` threw `SecurityException`). Consumed once by Rust and shown on the gate. |
| `listDir(path): ByteArray` | UTF-8 JSON envelope | `{"ok":true,"entries":[{"name":"…","is_dir":false,"size":123,"modified":1700000000}]}` or `{"ok":false,"error":"<code>"}`. `modified` is seconds or `null`; `size` is 0 for directories and when the provider omits `COLUMN_SIZE`. Missing optional columns are tolerated via `getColumnIndex`; malformed rows are skipped. |
| `readFile(path): ByteArray?` | bytes or `null` | `null` failure code is recorded in `lastError()`. Reads are bounded to 32 MiB (`too_large`). |
| `lastError(): String` | error code | Error from the last failed `readFile`. |
| `writeFile(path, bytes): String` | `"ok"` or error code | Best-effort non-truncating replacement of an existing file: create sibling temp document, write + flush + `fd.sync`, rename target to hidden backup, rename temp to original name, delete backup (restore backup if the swap fails). Never opens the target with `"wt"`. Providers without `createDocument` / `renameDocument` / `deleteDocument` fail with `"unwritable"` and leave the target untouched; swap restoring is best-effort if a provider fails mid-rename. |

Error codes: `not_found`, `revoked`, `invalid_name`, `unwritable`, `unreadable`, `too_large`.
`too_large` maps to Rust `FileError::TooLarge`; all others map to their named `FileError`.

Path arguments are `/`-separated, root-relative UTF-8 strings; `""` names the root for
`listDir` only. Kotlin rejects empty segments, `.` and `..`. Kotlin resolves document ids through
a small cache populated by listings/child queries (cleared on errors/changes) to avoid repeated
path-walk `ContentResolver` queries.

## ImageBridge

| JNI static method | Returns | Meaning |
| --- | --- | --- |
| `pickImage(): String` | `"ok"`, `"unavailable"`, `"failed"` | Launch `ACTION_PICK_IMAGES` (fallback `ACTION_OPEN_DOCUMENT` `image/*`). On `"ok"` Rust polls `takeResultStatus` and wakes with `wake_after`. |
| `takeResultStatus(): String` | `"none"`, `"pending"`, `"picked"`, `"cancelled"`, `"error"`, `"read_error"`, `"too_large"` | One-shot status. `pending` while the background thread reads the URI; terminal cancel/error statuses are cleared when read. `picked` keeps bytes/name until `takeResultBytes`. |
| `takeResultName(): String?` | display name or `null` | Optional picked file name (read before `takeResultBytes`). |
| `takeResultBytes(): ByteArray?` | bytes or `null` | Consumes the picked image's raw bytes and clears the one-shot result. |

`read_error` and `too_large` are distinct from launch failure `error`, so Rust shows distinct
copy: 「无法读取所选图片文件。」 / 「无法嵌入图片：图片过大，无法压缩到上限以内。」 vs
「无法打开系统相册选择器。」. The picker input read runs on a background thread with a
32 MiB cap (`MAX_PICK_BYTES`, mirrored by `wire::MAX_ANDROID_INPUT_BYTES`); a monotonic request
token discards stale results if a new pick starts. Rust decode/re-encode also runs on a worker
thread and is polled from the app poll hook.

The real JNI transport, ContentResolver provider quirks and these flows on a device remain
manually verified only; see `docs/android-saf-manual-verification.md`.
