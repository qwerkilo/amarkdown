# Android wire protocol (Rust ↔ Kotlin)

The Rust core talks to the thin Kotlin shell only through five JNI bridge objects:

- `dev.amarkdown.SafBridge` — persisted SAF folder roots (multiple authorized tree URIs with one active root), root status/list/select/remove, listing, read, write and file-management operations (create file/folder, rename, delete) plus single-document theme JSON import/export (`ACTION_OPEN_DOCUMENT` / `ACTION_CREATE_DOCUMENT`).
- `dev.amarkdown.ImageBridge` — system image picker launch and one-shot picked bytes.
- `dev.amarkdown.SettingsBridge` — private SharedPreferences key/value settings persistence (appearance, font size, code wrap, theme slots, custom themes and theme-motion settings).
- `dev.amarkdown.ShareBridge` — system text share chooser launch.
- `dev.amarkdown.ExternalFileBridge` — Android file-manager `ACTION_VIEW` / `ACTION_EDIT` external Markdown open, one-shot pending status/name/bytes, active-URI write-back and clear.

All literals live in one place on each side:

- Rust: `src/wire.rs` (`wire::saf`, `wire::theme_file`, `wire::image`, `wire::settings`, `wire::share`, `wire::external`, `MAX_ANDROID_INPUT_BYTES`)
- Kotlin: `android/src/dev/amarkdown/Wire.kt`

`ExternalFileBridge.kt` is also the Android-only Activity entry target (the Activity calls `bind`/`unbind` and `handleIntent`; Rust calls only the static JNI methods below).

Change both sides and this document together. Unknown status/error strings fall back to safe
errors (`Revoked` / `Unreadable` / picker failure / settings or share failure), never silently
succeed (settings writes report `failed`, share reports `failed`).

## SafBridge

| JNI static method | Returns | Meaning |
| --- | --- | --- |
| `rootStatus(): String` | `"none"`, `"ready"`, `"revoked"` | Status of the active persisted root: `"none"` when no root is stored, `"ready"` when the active tree is authorized and reachable, `"revoked"` when permission was lost, the URI is invalid or the provider is unreachable. Reachability is cached per active tree URI and invalidated on app foreground (`onAppForeground`, which also clears the doc-id cache), tree pick, root select/remove, listings and every SAF error (including early validation/missing/unwritable mutation returns). Called only on lifecycle sync/error sync, never on a timer poll. |
| `rootsJson(): String` | UTF-8 JSON envelope | `{"ok":true,"active":"<uri>"\|null,"roots":[{"uri":"…","name":"…","active":true\|false}]}` for the persisted directory manager. Display names are resolved from the tree document's `COLUMN_DISPLAY_NAME` when a root is picked or migrated, falling back to a readable name derived from the tree document id (never failing the pick). Malformed persisted data degrades to an empty list; unexpected failures return `{"ok":false,"error":"unreadable"}`. Read-only (no file IO). |
| `rootsRevision(): String` | decimal revision | Revision of the persisted root list and active selection, bumped after a successful tree pick, `selectRoot` or `removeRoot` (`"0"` when unavailable). Rust `NotesRoot` compares it during lifecycle sync so an async picker result reloads the active listing even when `rootStatus` stays `"ready"`. |
| `selectRoot(uri): String` | `"ok"` or error code | Sets a persisted root as active (`not_found` when unknown, `unreadable` when no context). Bumps the roots revision and clears doc-id cache/reachability; all subsequent SAF operations use the newly active tree. Does not probe provider reachability immediately: the next `rootStatus` reports `revoked` if the selected root's permission is gone or unreachable. |
| `removeRoot(uri): String` | `"ok"` or error code | Removes a persisted root (`not_found` when unknown, `unreadable` when no context), best-effort releasing its persistable URI permission (`releasePersistableUriPermission` with read/write flags; failures ignored) and **never deleting any files**. Removing the active root switches to the first remaining root or clears the active selection when none remain. Bumps the roots revision and clears cache/reachability. |
| `pickFolder(): String` | `"ok"`, `"unavailable"`, `"failed"` | Launch request for `ACTION_OPEN_DOCUMENT_TREE`. On a successful pick result, the chosen tree URI is added to (or updated in) the persisted root list, becomes active, and bumps the roots revision; cancel/error leaves existing roots, active selection and revision unchanged. Launch failure also records a `takePickError` code and is surfaced non-blockingly on the folder gate/manager. |
| `takePickError(): String` | `"none"`, `"permission_denied"`, `"failed"` | One-shot folder-picker failure recorded by `onTreePicked` (e.g. `takePersistableUriPermission` threw `SecurityException`). Consumed once by Rust and shown on the gate. |
| `listDir(path): ByteArray` | UTF-8 JSON envelope | `{"ok":true,"entries":[{"name":"…","is_dir":false,"size":123,"modified":1700000000}]}` or `{"ok":false,"error":"<code>"}`. Every listing starts from a fresh doc-id cache (`childCache` cleared), then repopulates only observed children, so paths that disappeared from the provider cannot leave stale resolutions behind. `modified` is seconds or `null`; `size` is 0 for directories and when the provider omits `COLUMN_SIZE`. Missing optional columns are tolerated via `getColumnIndex`; malformed rows are skipped. Any error invalidates cache and reachability. |
| `readFile(path): ByteArray?` | bytes or `null` | `null` failure code is recorded in `lastError()`. Reads are bounded to 32 MiB (`too_large`). |
| `lastError(): String` | error code | Error from the last failed `readFile`. |
| `writeFile(path, bytes): String` | `"ok"` or error code | Best-effort non-truncating **replacement of an existing file only** (never creates or resurrects a missing/renamed/deleted file): create sibling temp document, write + flush + `fd.sync`, rename target to hidden backup, rename temp to original name, verify the final display name equals the target name, delete backup (restore backup if the swap fails or a provider auto-renamed the final document; auto-rename returns `already_exists`). Never opens the target with `"wt"`. Providers without `createDocument` / `renameDocument` / `deleteDocument` fail with `"unwritable"` and leave the target untouched. Swap/cleanup restoring and deletes are best-effort if a provider fails mid-rename; all early-return/error paths invalidate cache and reachability. |
| `createFile(path, bytes): String` | `"ok"` or error code | Exclusive create of a new Markdown document (`text/markdown`) under an existing parent; prechecks live destination absence (`already_exists`), creates via `DocumentsContract.createDocument`, verifies the resulting display name equals the requested name, writes + flush + `fd.sync`, and deletes the partial document on write failure. A provider auto-rename (for example `name (1)`) or unknown display name is cleaned up and reported as `already_exists`, never `"ok"`; cleanup deletes are best-effort because SAF has no transaction. Updates cached doc id/reachability on success; every early-return/error path invalidates cache and reachability. |
| `createDir(path): String` | `"ok"` or error code | Exclusive non-recursive directory create (`MIME_TYPE_DIR`) under an existing parent; existing destination returns `already_exists`, missing parent `not_found`; verifies the resulting display name equals the requested name (auto-rename is deleted and reported as `already_exists`). All early-return/error paths invalidate cache and reachability. |
| `rename(from, to): String` | `"ok"` or error code | Renames a file or directory in the **same tree parent only** without overwriting: source must exist, destination must be absent (`already_exists`), source/destination parents must exist and match (cross-parent requests return `invalid_name`); uses `DocumentsContract.renameDocument`, verifies the resulting display name equals the new name (provider auto-rename tries to restore the old name and returns `already_exists`), and refreshes cache. Failures preserve source and destination; all early-return/error paths invalidate cache and reachability. |
| `delete(path): String` | `"ok"` or error code | Deletes a document, or a directory after recursively deleting its children (`deleteDocument`); returns errors honestly if any child deletion fails (partial children already deleted stay deleted because SAF deletion is not transactional), and invalidates cache/reachability on both success and failure. |
| `openThemeFile(): String` | `"ok"`, `"unavailable"`, `"failed"` | Launches `ACTION_OPEN_DOCUMENT` (`CATEGORY_OPENABLE`, `application/json`, single-document read grant, request code `0x5242`); no storage permission is requested. `"ok"` means launched; result/bytes arrive through the one-shot status/bytes methods below. |
| `takeThemeOpenStatus(): String` | `"none"`, `"pending"`, `"picked"`, `"cancelled"`, `"read_error"`, `"too_large"` | One-shot status of the theme open flow. `pending` while the picker is open; `picked` keeps bytes until `takeThemeOpenBytes`; terminal cancel/error statuses clear after being read. Reads are bounded to 64 KiB (`MAX_THEME_FILE_BYTES`). |
| `takeThemeOpenBytes(): ByteArray?` | bytes or `null` | Consumes the picked theme file bytes and resets the open result; `null` while no picked bytes are pending. |
| `saveThemeFile(suggestedName: String, bytes: ByteArray): String` | `"ok"`, `"unavailable"`, `"failed"` | Launches `ACTION_CREATE_DOCUMENT` (`CATEGORY_OPENABLE`, `application/json`, `EXTRA_TITLE = suggestedName`, single-document write grant, request code `0x5243`) holding the pending export bytes; writes only into the freshly chosen document opened `rw` after verifying `statSize <= 0` (existing non-empty documents are refused without truncation) and requests no storage permission. |
| `takeThemeSaveStatus(): String` | `"none"`, `"pending"`, `"saved"`, `"cancelled"`, `"write_error"` | One-shot status of the theme save flow. On a chosen URI the pending bytes are written only after verifying the fresh document is empty (`statSize <= 0`), then flushed + `fd.sync`; a write failure (including non-empty target) best-effort deletes the freshly created partial document and reports `"write_error"`. Terminal statuses clear after being read; cancel results from stale request tokens are ignored. |

Error codes: `not_found`, `already_exists`, `revoked`, `invalid_name`, `unwritable`, `unreadable`, `too_large`.
`too_large` maps to Rust `FileError::TooLarge`; `already_exists` maps to `FileError::AlreadyExists`;
all others map to their named `FileError`. Unknown codes fall back to `Unreadable` (or the failing
method's documented fallback), never success.

Path arguments are `/`-separated, root-relative UTF-8 strings; `""` names the root for
`listDir` only, and create/rename/delete require non-root paths. Kotlin and Rust share the same
segment rule (reject empty segments, `.` and `..`); Rust's `LocalDir` and `SafProvider` both use
`files::valid_relative_path` before touching disk/JNI. Kotlin resolves document ids through a
small cache populated by fresh listings/child queries and cleared on foreground, tree pick,
root select/remove, listings, mutations and every error, to avoid repeated path-walk
`ContentResolver` queries while never trusting stale deleted paths; mutations also start from a
fresh cache so prechecks reflect live provider children. Lost permissions are surfaced as
`revoked`. Cleanup of temp/auto-renamed documents is best-effort on providers that reject
`deleteDocument`; all real-SAF behavior remains device-UNVERIFIED (see
`docs/android-saf-manual-verification.md`).

Multi-root persistence uses the private `amarkdown` SharedPreferences file: `roots_json` stores
the JSON array of `{uri,name}` entries, `active_root_uri` stores the active tree URI (absent when
none) and `roots_revision` stores the decimal revision. Legacy single-root `tree_uri` is migrated
once into a one-entry root list on first load and then removed; an explicit empty `roots_json`
(`"[]"`) is never resurrected from the legacy key. Removing a root never deletes files or
documents, only its stored entry and (best-effort) persisted URI permission; the active root's
tree is used unchanged by every existing SAF operation.

Theme-file request codes are `SafBridge.REQUEST_THEME_OPEN = 0x5242` and
`SafBridge.REQUEST_THEME_SAVE = 0x5243` (existing `REQUEST_PICK_TREE = 0x5240`,
`ImageBridge.REQUEST_PICK_IMAGE = 0x5241`; all stay outside Rune's `0x5255..=0x5267` range and
are routed in `MainActivity.onActivityResult`). Rust's `ThemeFileIo` seam
(`crate::theme_file`) maps the launch/status codes above via `parse_theme_file_launch`,
`parse_theme_open_status` and `parse_theme_save_status`: unknown codes fail safely as
`Failed`/`ReadFailed`/`WriteFailed`, never success. Android reads synchronously on the UI-thread
result callback with a 64 KiB cap (`SafBridge.MAX_THEME_FILE_BYTES`, mirrored by
`theme_file::MAX_THEME_FILE_BYTES`), and `State::poll` polls the one-shot results with
`tx.wake_after` while a theme-file operation is pending. Cancellation, read failure, too-large
files, invalid UTF-8 and write failure are non-destructive to existing themes; real device
picker/provider behavior remains UNVERIFIED. No new storage permissions or network access are
added (theme JSON content is validated strictly in Rust, including 64 KiB raw bytes, schema,
fields, name/id and `#rrggbb` colours).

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

## SettingsBridge

| JNI static method | Returns | Meaning |
| --- | --- | --- |
| `getSetting(key: String): String?` | stored value or `null` | Reads one setting from the private `amarkdown_settings` SharedPreferences file; `null` when absent or unavailable. Missing/malformed individual values fall back to defaults on the Rust side. |
| `setSetting(key: String, value: String): String` | `"ok"`, `"unavailable"`, `"failed"` | Persists one value with `SharedPreferences.Editor.commit()` (durable success); `unavailable` when the Activity is not bound, `failed` when commit fails or throws. Never crashes the app. |

`MainActivity.onCreate` binds and `onDestroy` unbinds alongside `SafBridge`/`ImageBridge`/
`ShareBridge`; `onActivityResult` routes folder-picker, image-picker and theme-file request codes
before delegating Rune's own codes. Settings keys/values are owned by `src/settings.rs`: `appearance=system|light|dark`,
`font_size=standard|large|extra_large`, `wrap_code=true|false`, `theme_light=<preset-id>`,
`theme_dark=<preset-id>` (the ID must match that slot's category; invalid/missing values fall back
to `study-light`/`study-dark`), `custom_themes=<versioned JSON collection>`,
`theme_motion_intensity=gentle|full|off`, and
`theme_motion_respect_reduced_motion`/`theme_motion_pause_typing`/`theme_motion_pause_background`/
`theme_motion_disable_large_files=true|false` (the Settings sheet motion section in ticket 08 reads
and writes these keys; the generic key/value bridge persists them and missing/invalid per-field
values fall back on the Rust side to `gentle`, three protections `true` and `theme_motion_disable_large_files=false` — the optional large-file disable switch is off by default so large documents keep theme motion). The JNI ABI remains one generic key/value
pair; Rust maps `"ok"` to success and unknown/`"failed"`/`"unavailable"` to
`SettingsError::{Failed,Unavailable}`. A write failure leaves the in-memory choice active and is
non-blocking (motion toggles show no separate notice, consistent with wrap/appearance; theme-slot
and theme-file writes surface the existing theme notice). No network, files, or permissions are
involved. Real-device SharedPreferences persistence remains manually verified only; see
`docs/android-saf-manual-verification.md`.

## ShareBridge

| JNI static method | Returns | Meaning |
| --- | --- | --- |
| `shareText(subject: String, text: String): String` | `"ok"`, `"unavailable"`, `"failed"` | Launches `Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_SUBJECT, subject).putExtra(Intent.EXTRA_TEXT, text)` through `Intent.createChooser(...)`; `unavailable` when the Activity is not bound, `failed` when start throws. |

Rust maps `"ok"` to success and `"unavailable"` / `"failed"` / unknown to
`ShareError::{Unavailable,Failed}`; both failure kinds show the non-blocking 「无法打开系统分享」
notice. No permissions, files, or network access are involved; the chooser hand-off itself
remains UNVERIFIED on device (see `docs/android-saf-manual-verification.md`).

## ExternalFileBridge

`AndroidManifest.xml` registers `MainActivity` (`android:launchMode="singleTop"`) for
`android.intent.action.VIEW` and `android.intent.action.EDIT` with categories `DEFAULT` +
`BROWSABLE`, schemes `content` + `file`, MIME filters `text/markdown` and `text/x-markdown`, plus a
separate `text/plain` filter constrained by `.md` / `.markdown` `pathPattern`s so unrelated text
files are not offered. `MainActivity.onCreate` binds the bridge and handles a cold-start intent
once (restored activities keep the Rune snapshot); `onNewIntent` handles a second intent and wakes
Rust with `runeView.postWake()`; `onDestroy` unbinds the Activity. No storage permission or network
access is requested. The Android-only `ExternalFileBridge.kt` reads the chosen URI through
`ContentResolver` on a background thread, resolves `OpenableColumns.DISPLAY_NAME` (falling back to
a dotted `lastPathSegment` or leaving the name null for Rust's `外部文件.md` fallback), and makes a
best-effort `takePersistableUriPermission` call for the intent's granted flags (catching
`SecurityException`; denied/non-persistable grants are ignored).

| JNI static method | Returns | Meaning |
| --- | --- | --- |
| `handleIntent(activity, intent): Boolean` | Activity call, not JNI | Captures `ACTION_VIEW`/`ACTION_EDIT` for a `content://` or `file://` URI, ignores history-replayed/invalid/null-data intents, rejects non-Markdown names/MIME before reading, starts a background bounded read (32 MiB, `MAX_OPEN_BYTES` mirrored by `wire::MAX_ANDROID_INPUT_BYTES`), and replaces any older pending result (monotonic request token, latest wins). |
| `takePendingOpenStatus(): String` | `"none"`, `"pending"`, `"picked"`, `"read_error"`, `"too_large"`, `"unsupported"` | One-shot pending-open status. `picked` keeps name/bytes until `takePendingOpenBytes`; terminal error statuses clear after being read. Rust polls this from `State::poll` and lifecycle foreground hooks, waking with `wake_after(100ms)` while `pending`. Unknown wire codes map conservatively to `ReadError`. |
| `takePendingOpenName(): String?` | display name or `null` | Optional pending display name read before consuming bytes; Rust trims/empty-checks and falls back to `strings::EXTERNAL_FALLBACK_NAME` (`外部文件.md`). |
| `takePendingOpenBytes(): ByteArray?` | picked bytes or `null` | Consumes the pending bytes and clears status/name, but **retains the pending URI** until `acceptPendingOpen` / `discardPendingOpen` so a failed flush or invalid UTF-8 never switches the active write-back target. Empty Markdown files are valid; Rust rejects invalid UTF-8 and discards the pending URI. |
| `acceptPendingOpen(): String` | `"ok"` or an error code | Activates the retained pending URI as the active write-back target (`"unwritable"` if none is pending). |
| `discardPendingOpen(): String` | `"ok"` | Drops the pending status/name/bytes/URI without changing the active write-back target. |
| `writeActive(bytes): String` | `"ok"`, `"revoked"`, `"unwritable"`, or mapped SAF error codes | Best-effort, **non-atomic, provider-controlled** replacement of the active external URI: `openOutputStream(uri, "wt")` with `"w"` fallback, write + flush, plus `fd.sync()` when the stream is a `FileOutputStream`. `SecurityException` maps to `"revoked"`, other failures to `"unwritable"`; unknown codes map to `Unreadable` in Rust, never success. Distinct from SafBridge's folder temp/backup rename swap. |
| `clearActive(): String` | `"ok"` | Clears the active external URI when leaving the document (back to library/gate). |

Rust's narrow seam is `src/external.rs` (`ExternalDocuments` trait, `UnsupportedExternalDocuments`
host default, Android JNI implementation in `src/android.rs`, scripted fake in `tests/common`).
`State::with_external_documents(...)` injects the fake for headless tests. On a picked result the
coordinator validates UTF-8, flushes the current document through its active provider (library root
or previous external URI), and on flush failure discards the pending external open while preserving
the current draft, `保存失败` status and retry; on success it opens through the same
`EditingSession` via a buffered `FileProvider` and routes subsequent reads/writes/flush/poll to the
external provider. External documents are independent sessions: they never enter the library tree,
rows, search or folder authorization, open even when the library folder is `Unselected`/`Revoked`,
and returning to the library (or folder gate) flushes them first, clears the active URI and closes
the session. Open failures show a non-blocking `alert` notice (also mounted over the library/folder
gate) without changing the current document. Host-observable external orchestration is covered by
`tests/headless_external_open.rs` (12 acceptance tests through the single headless app seam with a
fake `ExternalDocuments`), and wire/manifest/JNI consistency by
`tests/wire_protocol.rs::external_open_statuses_and_write_results_parse_conservatively` and
`external_bridge_manifest_and_jni_contract_match_rust_expectations`. Real-device chooser, provider,
permission-persistence and write-back behavior remain **UNVERIFIED** (see
`docs/android-saf-manual-verification.md` §20).

## Integration note (tickets 12–15)

Tickets 12 (preview core extension blocks), 13 (preview find/replace), 14 (custom-block source entry)
and 15 (theme × preview final integration) changed no JNI method names, bridge wire literals,
request codes, `SettingsBridge` keys or manifest permissions. All contracts above remain current;
the ticket-15 closeout added only tests/docs and refreshed `quality/crap-baseline.json` after the
full coverage run (see `docs/amarkdown-audit.md` §47–§49). Real-device picker, provider, permission
and write-back behavior stays **UNVERIFIED** (`docs/android-saf-manual-verification.md` §25).
