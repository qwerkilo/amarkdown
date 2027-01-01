# AMarkdown quality properties

This project is a local, single-user Android Markdown editor with no network dependency. The
following properties are interpreted for that local architecture; distributed claims are not
pretended where no distributed system exists.

## Deadlock freedom

The Rune UI runs on one event loop and holds no application lock across callbacks. The only
background worker (`image_session` encode job) communicates through a channel and owns no shared
lock. `MemorySettings` takes a short `Mutex` only for one map operation and recovers poisoned
locks with `unwrap_or_else(|poisoned| poisoned.into_inner())`. There is no blocking join or nested
lock order in production code.

Evidence: `src/image_session.rs`, `src/settings.rs`; background jobs are bounded and polled by
`app::poll`.

## Graceful degradation

The app is offline-first and never requires network access. Degraded paths preserve the core
document:

- Unknown or malformed custom blocks fall back to ordinary Markdown.
- Invalid custom themes fall back to built-in slots; invalid SVG motion assets fall back to static
  decoration.
- Corrupt/oversized images, unavailable pickers, and hung encode workers surface a non-blocking
  error banner instead of blocking the editor.
- Failed library/SAF writes keep the in-memory draft with `保存失败` + retry.

Evidence: `tests/headless_tabs.rs`, `tests/headless_fold.rs`, `tests/headless_code_blocks.rs`,
`tests/headless_theme*.rs`, `tests/headless_image_embed.rs`, `tests/headless_manual_save.rs`.

## Information scent

Controls expose descriptive accessible names and help text; manual save uses `保存` with help
`立即保存当前文档`. Homepage labels identify the active root, search, folders, counts, and file
metadata before opening.

Homepage review (ui-ux-pro-max; Minimalism & Swiss Style + productivity tool micro-interactions)
identified these follow-up improvements:

1. Raise Android touch targets to at least 48dp: header round buttons are 38pt, folder toggles
   28pt, row `⋯` buttons 30pt, and search clear 28pt; keep visual glyphs small but expand hit areas.
2. Increase search field and search-clear hit height; current reserved search row is 28pt.
3. Do not show document-level `已自动保存` on the library when no document is open; use a
   notes/folder count or label it as the last document's save state.
4. Make the whole folder header row expand/collapse (with a separate overflow action) and add a
   primary `新建笔记` action to the empty state.
5. Keep 4/8dp spacing rhythm and verify muted metadata contrast (4.5:1) on both themes.

## Linearizability

There is no distributed replica. Locally, `EditingSession` serializes autosave and explicit save
through one provider; `LocalDir` replaces a file atomically with a temporary file and
`renameat2(RENAME_EXCHANGE)` plus identity verification, so readers see either the old or new
complete bytes. Android SAF is explicitly best-effort and non-atomic; this limitation is recorded
in `docs/android-wire-protocol.md` and `docs/android-saf-manual-verification.md`.

Evidence: `tests/files_provider.rs`, `tests/headless_manual_save.rs`,
`tests/headless_editor.rs`.

## Liveness

Background encode jobs have a bounded 30-second deadline and degrade to `无法嵌入图片：处理超时。`;
the Rune math sandbox enforces a per-formula deadline and falls back without blocking the UI.
Autosave is debounced and retried after failures; manual save reports completion or failure
immediately. Platform picker/SAF callbacks remain bounded by user cancellation and lifecycle
events.

Evidence: `src/image_session.rs` unit test, `tests/headless_math.rs`,
`tests/headless_manual_save.rs`, `tests/headless_theme_files.rs`.

## Optimistic UI

No server round-trip exists. Local edits, theme selection, and manual-save status update the
visible state immediately; persistence failures keep the in-memory choice/draft and surface a
notice rather than reverting the user's work silently.

Evidence: `tests/headless_theme_picker.rs`, `tests/headless_settings.rs`,
`tests/headless_manual_save.rs`.

## Perceived latency

Edits render locally without waiting for autosave; inactive preview blocks are memoized and long
documents are virtualized; save status shows `保存中…` while debounce is pending and `已自动保存`
after a write; manual save provides an immediate confirmation.

Evidence: `tests/headless_long_document_edit.rs`, `tests/headless_edge_cases.rs`,
`tests/headless_manual_save.rs`.

## Vacuously true

Tests that iterate built-in theme, syntax, or preset tables assert non-empty fixed counts (for
example 52 built-in themes and 17 syntax kinds) before iterating, and differential index tests
assert non-empty oracle snapshots. When adding new matrix tests, assert the sample count before
looping so an empty table cannot pass as green.

Evidence: `tests/headless_theme.rs`, `tests/headless_theme_matrix.rs`,
`src/document_index.rs` oracle tests.
