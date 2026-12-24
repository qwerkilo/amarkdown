# Standards-axis review — AMarkdown (`integration/amarkdown-v1`)

## Hard violations (documented standards)

**None found.**

Checked against the repo's actual standards sources:
- `AGENTS.md` / `docs/agents/*.md`: only issue-tracker, triage, and domain-doc conventions. `docs/agents/domain.md:11` explicitly says missing `GLOSSARY.md` / `docs/adr/` must **not** be flagged.
- `README.md`: build/test commands and toolchain pin match `rust-toolchain.toml` / `Cargo.toml` / `Cargo.lock`. (Stale content is reported below as docs drift, not a code-standard breach.)
- `docs/amarkdown-audit.md`: the documented copy-centralization and offline rules appear satisfied — no CJK literals outside `src/strings.rs`, no literal UI text in view calls, manifest has no permissions/services, direct deps are the five pinned Rune crates.
- Global `编码行为准则` has no code-style rules beyond simplicity/surgical-change goals; formatting/clippy-enforced items skipped.

---

## Major-risk issues (not documented-standard breaches; flagged as major)

### 1. Failed save is silently discarded when opening another file — **Major, data loss**
`src/app.rs:226-244`, `258-264`, `452-480`

```rust
pub fn open_note(&mut self, rel_path: &str) -> bool {
    // Flush any pending edits to the previously open document before switching files.
    self.flush_pending();
    match FileProvider::read_text(&self.root, rel_path) {
        Ok(source) => {
            self.editor.replace_text(source.clone());
            self.autosave = Autosave::saved(source.clone());
            self.doc = Some(Document { ... source });
```

`flush_pending()` returns `bool`, but on write failure it only sets `status = Failed` (`app.rs:474-477`) and returns `true`; `open_note` ignores the failure and immediately replaces `self.doc` / `self.editor` / `self.autosave`. Likewise `back_to_library()` calls `self.flush_pending()` then hides the failed status in the library (`app.rs:258-264`). Path: edit → make save fail → tap another card (or back, then reopen) → in-memory edits are lost with no warning. Existing tests only cover failed save while staying on the document (`tests/headless_editor.rs:485`).

### 2. Android SAF write truncates in place, unlike the atomic local writer — **Major, data loss**
`android/src/dev/amarkdown/SafBridge.kt:240-250`

```kotlin
val stream = tree.ctx.contentResolver.openOutputStream(docUri, "wt")
...
stream.use { out ->
    out.write(bytes)
    out.flush()
}
```

`LocalDir::write` carefully writes a temp file + `sync_all` + rename so failures never corrupt the note (`src/files.rs:171-209`); the Android path opens the real document with `"wt"` (truncate) and writes directly. Disk-full, process kill, or provider failure mid-write leaves a truncated/corrupt `.md` with no rollback. The manual-verification doc itself notes OEMs may behave differently with `"wt"` (`docs/android-saf-manual-verification.md:101-103`).

### 3. Optional SAF columns use `getColumnIndexOrThrow` — **Major, Android SAF compatibility**
`android/src/dev/amarkdown/SafBridge.kt:128-133`

```kotlin
val sizeCol = cursor.getColumnIndexOrThrow(DocumentsContract.Document.COLUMN_SIZE)
...
val modifiedCol = cursor.getColumnIndexOrThrow(DocumentsContract.Document.COLUMN_LAST_MODIFIED)
```

`docs/android-saf-manual-verification.md:101-103` explicitly expects some OEM providers may omit `COLUMN_SIZE` / `COLUMN_LAST_MODIFIED`; using `OrThrow` makes any such provider throw and collapse the **entire directory listing** into `"unreadable"` (`catch (_: Exception)`, lines 170-172), instead of tolerating missing metadata. Use `getColumnIndex` and treat `< 0` / `isNull` as optional.

### 4. UI-thread blocking SAF polling/I/O and image work — **Major, Android jank/ANR risk**
- `src/app.rs:19,588-593` polls `sync_folder()` every 250 ms on every platform root; `SafProvider::watches_access()` is always `true` (`src/saf.rs:125-127`). On Android that calls `SafBridge.rootStatus()` → `authorized()` (persisted permissions) + `rootReachable()`, which runs a synchronous `contentResolver.query(...)` **4×/second on the UI thread** (`SafBridge.kt:279-296`; `src/android.rs:5-6`: "All calls happen on the UI thread").
- `SafBridge.readFile` uses unbounded `it.readBytes()` (`SafBridge.kt:203-205`), and every read/write/list re-walks each path segment with a `ContentResolver` child query on the UI thread (`SafBridge.kt:358-365`, `324-355`).
- `ImageBridge.onImagePicked` reads up to `MAX_PICK_BYTES = 32 MiB` synchronously on the UI thread in the activity-result callback (`ImageBridge.kt:91,147-165`). Then `poll` invokes `handle_pick_outcome` → `encode_image_for_embed` (decode + up to 8 downscale rounds × 5 JPEG qualities) on the UI thread (`src/app.rs:348-355,580-586`).

---

## Moderate issues (judgement calls with correctness impact)

### 5. Folder-picker launch failure is silently swallowed — moderate UX/correctness
`src/app.rs:193-195` returns `bool`; `src/library.rs:312-314` discards it:
```rust
.on_press(|s: &mut State| {
    s.pick_folder();
});
```
`SafProvider::pick_folder` maps anything other than `"ok"` to `false` (`src/saf.rs:121-123`), and JNI returns `"unavailable"`/`"failed"` (`src/android.rs:365-367`). If `ACTION_OPEN_DOCUMENT_TREE` cannot launch, the button does nothing with no feedback.

### 6. Custom-block UI state keyed by unstable ordinal `usize` — moderate correctness + Primitive Obsession
`src/app.rs:142-147`, `src/blocks.rs:57-76`
```rust
pub active_tabs: HashMap<usize, usize>,
pub expanded_folds: HashMap<usize, bool>,
```
```rust
/// Ordinal among custom blocks in the document; keys per-block UI state.
id: usize,
```
`ids` are ordinals recomputed by `blocks::parse`. `on_editor_change` (`app.rs:422-441`) never clears `active_tabs` / `expanded_folds`; inserting/removing a custom block while editing can silently migrate an expanded-fold/tab selection onto a different block. Key by a stable block identity (source offset/hash) or clear these maps on source change.

---

## Baseline smells (judgement calls)

### 7. Duplicated Code — integration-test harness copied across almost every test file
Examples: `TempRoot` appears in **11** test files (`tests/headless_library.rs:37-82`, `tests/headless_editor.rs:34-78`, `tests/headless_a11y.rs`, `tests/headless_theme.rs`, …); `by_key` in **12**; `pump` in **11**; `color` in **9**; `text_exact` in **8**; `png_rgba` / `run_cli` / `tree_elements` in **7** each; `near` / `type_text` / `j_str` / `j_rect` in **6** each. Extract into `tests/common/mod.rs` (or a shared test-support crate) to stop per-file drift (already visible: some `has_text` helpers ignore `exiting`, others don't, e.g. `tests/headless_editor.rs:122-126` vs `tests/headless_library.rs:95-99`).
Also `tests/zh_cn_strings_audit.rs:172-212` copies the directory walker twice and again from `tests/offline_audit.rs:13-32`.

### 8. Duplicated Code — library header and state panels
`src/library.rs:264-295` (folder gate) and `src/library.rs:381-425` (library view) repeat the same navigation header, title, and path pill markup; `folder_gate`/`empty_state`/`error_state` (`library.rs:316-347`, `629-691`) repeat the same icon-square + title + body panel structure. Extract `library_header(p)` and a shared state-panel builder.

### 9. Repeated Switches — `SlashCommand` matched six times
`src/palette.rs:31-91` has six parallel `match self` blocks (`key`, `name`, `help`, `syntax`, `snippet`, `icon`). Adding a fifth command requires editing six sites and risks mismatched keys/snippets. Collapse into one metadata table/struct per command (or derive the accessors from one match). Related duplication: `src/app.rs:297-305` special-cases `SlashCommand::Image` separately from `snippet() -> Option`.

### 10. Repeated Switches / Duplicated Code — `FileError` copy mapping
`src/strings.rs:156-165`, `168-178`, `181-188` each match on `FileError` with overlapping but differently worded reasons (e.g. `Unreadable` is "没有读取权限或文件已损坏" in one, "没有读取权限" in another). Centralize the error→reason mapping. Minor related copy: `LocalDir::read_text` (`src/files.rs:165-169`) reimplements the `FileProvider::read_text` default (`src/files.rs:56-59`), and the trait impl delegates back to it (`files.rs:225-227`).

### 11. Duplicated Code — SAF child-listing in Kotlin
`android/src/dev/amarkdown/SafBridge.kt:107-161` (`listDir`) and `324-355` (`findChild`) both build `buildChildDocumentsUriUsingTree`, query the same projection, fetch id/name/mime columns, and test `MIME_TYPE_DIR`. Extract a cursor/query helper; this also gives one place to fix finding #3.

### 12. Primitive Obsession — stringly-typed Rust↔Kotlin status/error protocol
`src/saf.rs:41-57` (`"ready"`, `"none"`, `"not_found"`, `"revoked"`, `"invalid_name"`, `"unwritable"`) and `121-156` mirror literals in `SafBridge.kt:49-61,367-368` and `ImageBridge.kt:22-26` (`"picked"`, `"cancelled"`, `"error"`), with no shared constants or typed schema. A typo on either side silently maps to `Revoked`/`Unreadable`/`Failed` via catch-all `_ =>`. At minimum centralize constants on both sides and document the wire contract in one place.

### 13. Speculative Generality / dead code
- `pub const DEFAULT_DOC: &str = "preview.md";` (`src/app.rs:22`) is unused anywhere.
- `palette.rs:10-12` re-exports `strings::{SNIPPET_CODE, SNIPPET_FOLD, SNIPPET_TABS}` to "preserve old path", but nothing imports them from `palette` — pure leftover re-export/Middle Man.
- `src/library.rs:218`: `let era = if z >= 0 { z } else { z - 146_096 } / 146_097;` — `z = days + 719_468` where `days` comes from `u64` seconds/86,400, so the negative branch is unreachable.
- `RootBackend::local_path` / `NotesRoot::root()` (`src/root.rs:29-32,76-79`) expose a host-only test seam (returns `""` on Android); only tests assert on it (`tests/headless_preview.rs:93`). Consider `#[cfg(test)]` or keep but note it is test-only surface.

### 14. Divergent Change — `State` / `src/app.rs` owns many unrelated reasons to change
`src/app.rs:112-150` mixes root authorization, library listing, document/editor/autosave session, image-picker flow, palette state, block UI state, and lifecycle hooks (`578-630`). Folder polling/sync, autosave persistence, and image-embed currently all edit the same large struct/impl. Not urgent for v1, but consider extracting an autosave session and a folder/picker controller so each changes for one reason.

### 15. Documentation drift (minor, judgement)
- `README.md:6-14`: Status still says Ticket 02 and "later tickets land in later tickets" although tickets 01–11 are merged; Layout table (`README.md:18-30`) omits `src/blocks.rs`, `src/editor.rs`, `src/palette.rs`, `src/saf.rs`, `src/root.rs`, `src/android.rs`, `src/image_picker.rs`, the new tests, `android/`, and docs.
- `tests/snapshots/theme/README.md:20`: regeneration instructions hardcode another worktree path `cd /mnt/sdcard/Download/amarkdown-wt/10-system-theme`, which does not exist in a normal checkout. Use a repo-relative `cd`/placeholder.
- `docs/android-saf-manual-verification.md:87-88` still says Ticket 03 has no edit UI and "合并 Ticket 04 后请在真机按下面步骤补做", though Ticket 04 is merged; checklist stays visibly stale/unverified.

---

## Counts

- **Hard documented-standard violations: 0**
- **Judgement calls / baseline smells: 15** (of which **4 are major risk issues**: #1 failed-save data loss, #2 non-atomic SAF write, #3 optional SAF columns, #4 UI-thread SAF/image blocking; #5–#6 moderate correctness/UX; #7–#15 maintainability/smell/docs).

**Single worst issue:** Finding #1 — `src/app.rs:226-244` ignores `flush_pending()` failure and overwrites the open document/editor state in `open_note()`, silently discarding unsaved edits whenever a save has failed and the user opens another note (same exposure via `back_to_library()` at `app.rs:258-264`).
