# Ticket 10 spec-axis code review — block-level instant preview editor

**Range:** `d3e6756..5224575` on `main` (`f5d42d2` feature, `0082c0d` docs, `5224575` merge)
**Mode:** Read-only review; no repository files modified/committed/pushed.
**Verdict:** **PASS WITH ISSUES** (core ticket-10 flow is implemented and coherent; one explicit acceptance checkbox has a vacuous test, several docs overclaim what is tested/implemented, and a few edge/selection regressions need decisions).

Checks executed: static inspection of all changed source/tests/docs, `git diff --check`, `cargo fmt --check`, static `#[test]` count, static/PNG hash-size analysis, spot PNG pixel-diff, doc claim cross-check. Full test suite / coverage / CRAP / golden audit were **not** re-run (per instructions; no `/tmp/opencode/amarkdown-target-t10` artifacts exist here).

---

## Blocking / Missing

### 1. Theme-slot switch half of the acceptance test is a no-op (invalid cross-category preset ID)
**Evidence**
- `tests/headless_instant_preview.rs:559` calls `s.set_theme_slot(ThemeCategory::Light, STUDY_DARK_ID)`.
- `STUDY_DARK_ID` is the Dark-category 书房 preset (`src/theme.rs:136-138`); `slot_accepts` rejects it for `Light` (`src/theme.rs:496-499`).
- `set_theme_slot_checked` silently falls back to `theme::study_id(Light)` = `STUDY_LIGHT_ID` (`src/settings.rs:330-334`), which is already the default light slot (`src/settings.rs:231`). Thus no theme changes, no write failure occurs, and the test's assertions (`tests/headless_instant_preview.rs:558-567`) prove nothing about a fixed theme-slot switch.
- Audit and design claim this was verified: `docs/amarkdown-audit.md:889-890` (“固定主题槽保留…”), `:920-921` (“运行时外观与固定主题槽切换保留…”); `docs/amarkdown-theme-instant-preview-design.md:91`.
- The system-appearance half (`rt.set_system_dark(true)`, test lines 544-556) is valid and does verify a real light→dark resolved-theme change preserves active block/focus/text/draft.

**Suggested fix:** Switch to a valid Light preset id different from `STUDY_LIGHT_ID` (e.g. a `Light` entry from `theme::builtin_presets()`), assert an observable token/text change from the resolved palette (no hardcoded hex), and keep the existing active-block/focus/draft assertions. Correct the docs claim if only system-appearance switching is tested.

---

## Partial / Coverage & edge gaps

### 2. Inactive rendered blocks are no longer text-selectable, contradicting the ticket's manual checklist and changing an existing feature
**Evidence**
- `src/view.rs:658-665` passes `selectable = false` for every inactive standard block; `markdown_chunk_selectable` applies `.selectable(selectable)` at `src/view.rs:1002`. Live preview is also false (`:715-722`).
- The previous preview-selectable test was renamed and moved to reading mode only: `tests/headless_preview.rs:592-` (`preview_text_is_selectable_in_reading_mode`); audit acknowledges the change at `docs/amarkdown-audit.md:935`.
- Manual §17 explicitly instructs device verification that paragraph text selection/long-press, task checkboxes, links and image taps remain usable inside blocks without triggering block editing: `docs/android-saf-manual-verification.md:477-478`. With `.selectable(false)` plus the `article` press handler (`src/view.rs:670-686`), text selection/long-press is gone in instant preview, and taps on links/checkboxes are likely captured by the block `on_press` (no `on_link`/`on_task` wiring exists in `src/`), so those manual expectations likely fail.

**Suggested fix:** Decide explicitly: either restore selectable rendered text (and suppress block activation for drag/selection/link/checkbox targets), or document the instant-preview selection tradeoff and rewrite manual §17 so it does not promise selection/link/checkbox behavior that is not implemented. At minimum verify link/checkbox taps in headless tests.

### 3. Several audit/test-coverage claims overstate what the 14 acceptance tests actually assert
**Evidence**
- **Ctrl+Y not tested:** `docs/amarkdown-audit.md:914-915` says the test covers `Ctrl+Z/Ctrl+Shift+Z/Ctrl+Y`; `tests/headless_instant_preview.rs:347-410` only sends `Mods::CMD` with `'z'` and shift+`'z'` (no `Key::Command('y')`, no `Mods::CTRL` and no actual source-editor redo assertions beyond shift+Z).
- **Tab order claim:** `docs/amarkdown-audit.md:901-902` claims measured `...分享 → 块 1 → 块 2 → …`; `tests/headless_instant_preview.rs:164-184` only Tabs five times through the top bar and never verifies Tab moves into block 1.
- **Element tree stability claim:** `docs/amarkdown-audit.md:944-945` says the long-doc test verifies “非活动块元素树在输入前后保持一致（不重建）”; `tests/headless_instant_preview.rs:653-718` only compares the first heading's rect, counts 47 live `article`s and one text occurrence. It does not compare the inactive element subtree/keys or prove no rebuild; it also never checks below-active block geometry stability.
- **Active-block mode-switch scroll untested:** ticket says instant↔Source scrolls the same block; tests verify selection/fallback (`tests/headless_instant_preview.rs:413-475`) and idle-preview Source→preview scroll (`:739-786`), but not that entering Source from a far active block scrolls the Source editor to it, nor that returning with an active block scrolls the active card into view.
- **Direct block switching without 完成 and keyboard Enter/Space activation untested** (implementation paths exist at `src/view.rs:677-684` and `.press_on_return()` at `:677`; Rune supports Space on focused on_press nodes, so this is a coverage gap rather than a known bug).
- **Memoization is explicitly deferred:** design Risk 1 says later tickets 11–15 still must validate “非活动块 memoization 长文档性能” (`docs/amarkdown-theme-instant-preview-design.md:69`), while checkbox 6 asks for non-active blocks not repeatedly rebuilt. Clarify what ticket 10 actually guarantees and either strengthen the test or scope the claim.

**Suggested fix:** Either add the missing assertions (Ctrl+Y, Tab→block, active-block Source/preview scroll, active-block switch, Enter/Space activation) or trim the audit/design claims to what is tested.

### 4. Per-block Markdown rendering changes cross-block reference-definition semantics
**Evidence:** Standard Markdown chunks are split into separate Rune `Markdown` instances per scanned block (`src/view.rs:512-585`), while the scanner classifies `[ref]: destination` as an independent Paragraph block (`src/instant.rs:606-611`, `:898-907`). A note using `[text][ref]` with a definition in another block previously rendered through one whole-chunk `Markdown` component; now the definition is parsed alone (not applying to the other block) and the reference block can render unresolved/literal. Only “source-safe” handling is tested (`[ref]: destination` range), not rendered link behavior.

**Suggested fix:** Test reference-style links / footnotes (if supported) and either pass definitions/document context into block rendering or document the degradation as a known ticket-12-scope limitation.

### 5. Active block edited into a custom-block boundary can produce multiple Active slots
**Evidence:** `push_markdown_slots` pushes `PreviewSlot::Active` once per overlapping Markdown chunk (`src/view.rs:539-547`), while `collect_preview_slots` iterates all BlockView chunks (`:555-585`), including custom blocks in between. Since the inline editor accepts arbitrary Markdown (`src/view.rs:699-713`) and `commit_edit` updates the active range (`src/instant.rs:222-240`) without closing/resetting active when `BlockView` reclassifies the range into tabs/fold/enhanced-code (or `[TOC]`), a user typing e.g. `<!-- fold -->` into an active block can make the active range overlap two Markdown chunks → two `PreviewSlot::Active` elements with the same key and the same field model. Not tested; ticket 14 handles custom blocks, but ticket 10 should degrade safely.

**Suggested fix:** Add a guard so an active range that no longer maps to exactly one editable standard block closes/resets or renders a single fallback active slot; add a regression test typing a custom-block marker into the active source.

---

## Low / Documentation

### 6. Wrong Rune revision hash in README (introduced in this range)
- `README.md:355` says `fe9b5cfd5410a32d66958d3ecad4645197ae2c75`; actual pinned rev (Cargo.toml:13-17, Cargo.lock, research docs) is `fe9b5cfd5409a32d66958d3ecad4645197ae2c75` (`5409`, not `5410`). Fix the typo.

### 7. Audit claims `\[` display-math scanner support that does not exist
- `docs/amarkdown-audit.md:860` says “显示数学块（`$$`/`\[`）”; `src/instant.rs:465-483` only recognizes lines starting with `$$`. `\[...\]` falls through to paragraph scanning. Ticket 12 owns math depth, so either remove `\[` from §31 or implement it and test it.

### 8. Stale current-flow docs
- `docs/qa-process.md:124` still says the normal flow is `经库卡片打开 → 点「编辑」`; the 「编辑」 FAB no longer exists (top bar 「源码」). Update to the new flow/selector.
- `docs/qa-process.md:148` still points coverage results at “工单 09 结果见审计 §30” while §31 is the current ticket-10 result (line 108 etc. already cite §31).
- `docs/amarkdown-design.md:90` and `docs/amarkdown-upstream-alignment.md:87` still state reading mode hides “编辑 FAB” in P1/P2 sections; these now describe pre-ticket-10 UI. Mark historical or update to topbar editing entries.

### 9. Golden audit-count rationale is likely misattributed
- `docs/amarkdown-audit.md:963-964` and `tests/snapshots/theme/README.md:86` attribute the per-scene `-1 text` to standard-block wrapping. The deterministic delta is better explained by removing the old preview `编辑` FAB's visible text (old `fab_button(... strings::EDIT ...)` was deleted in ticket 10) and adding the border-only 圆钮 「源码」 (`round_button` renders icon only) → `-1 text / +1 border` in both preview and blocks scenes. Counts themselves are arithmetically consistent (52×115=5,980, 52×61=3,172) and were not independently recomputed; correct the rationale or record the exact node diff.

### 10. Manual claims live re-render height is viewport-constrained
- `docs/android-saf-manual-verification.md:499` says “活动卡与实时渲染高度受可用视口约束”; implementation only caps the `TextArea` via `.max_height(max_h)` (`src/view.rs:696-704`); the live preview `Markdown` card (`:715-723`) has no height cap/clamp. Either cap the live preview (scrollable inner region) or correct the manual wording (the page itself scrolls).

### 11. Added private-state assertions in modified tests
- Despite the ticket's observable-only test constraint, new assertions were added to existing tests: `tests/headless_editor.rs:33` (`rt.state.surface.screen() == Screen::Preview`), `tests/headless_library_actions.rs:68,179` (same), `tests/headless_preview.rs:595` (`rt.state.surface.is_reading()`). `tests/headless_instant_preview.rs` itself is clean of key/state/hex assertions (it does call `rt.update` for setup, including the invalid theme call above). Prefer observable role/name/presence assertions (e.g. no `EDITOR_LABEL` textbox + navigation present, reading-exit present) if the constraint is enforced mechanically.

---

## Verified clean (static/evidence based)

- **Ticket 10 checkboxes 1–4 core behavior:** default note opens on `Screen::Preview` instant preview, not Source editor (`src/view.rs:139-200`, `tests/headless_instant_preview.rs:96-216`); standard heading/paragraph/list/todo/quote/code blocks are focusable clickable `article`s with labels/helpers and no hidden source markers; click opens inline card showing exact block source and live re-render while other blocks remain rendered (`src/view.rs:642-760`, tests `:218-280`); reading mode renders whole-chunk read-only and hides topbar/source/inline editing (`src/view.rs:443-460`, `:133-138`, tests `:789-845`); new empty notes open instant preview with empty inline editor focused (`src/app.rs:665-685`, `tests/headless_library_actions.rs:63-80,176-184`).
- **Byte-range scanner/minimal diff:** UTF-8 byte-boundary safe scanning/minimal replacement (`src/instant.rs:174-295`), exact ranges for headings/lists/quotes/code/tables/math/images/rules/HTML comments, custom blocks/tabs/fold excluded from inline editing, unclosed fences/unknown HTML degrade safely; 9 unit tests cover ranges/minimal diff/fallback/active state. Source is never rewritten except the intended replacement; integration test `unsupported_markdown_and_empty_document_degrade_safely` confirms bytes preserved.
- **Shared EditingSession / input:** inline `TextEdit` is a transient field model; every change commits via `commit_edit` → `EditingSession::replace_range` (`src/instant.rs:222-240`, `src/session.rs:419-454`); no second document buffer. Undo/redo route to shared `EditingSession::undo/redo` with resync (`src/app.rs:860-911`, `src/session.rs:344-355`), and shared history works inline↔Source. Selection/delete/copy/paste/IME preedit-not-committed-until-finish are covered and pass by observed test assertions (`tests/headless_instant_preview.rs:282-344,346-410`). Debounce/failure draft retention/retry/navigation blocking reuse the existing session path and are tested (`:477-532`).
- **Mode switch:** Source button enters existing Source editor with selection/caret carried and Source focus (`src/view.rs:173-179`, `src/app.rs:930-946`); preview FAB returns via `show_preview_action` restoring active block/selection or rendered block target with first/last fallback and `scroll_into_view` (`src/app.rs:958-1015`, `src/editor.rs:209`); tests cover selection preservation, Source edits updating active block, doc-start/end fallback, idle Source legacy caret, and idle far-block return scroll (`tests/headless_instant_preview.rs:412-475,739-786,922-953`).
- **App state hygiene:** instant state reset on open/back/library entry/delete/reading; active commit before reading/block switch/close (`src/app.rs:620-696,796-835,913-925`, `src/view.rs:181-187,449-452,675-684,731-736`); custom tabs/fold keep rendering/interactivity; swipe vs tap on unwrapped code tested (`tests/headless_instant_preview.rs:789-845,955-1012`).
- **Seam/a11y/geometry:** new test file uses role/name/text/geometry/focus/keyboard/clipboard/disk assertions with no element keys/private state/hardcoded hex; tests cover 390×844 and 360×640 with 260/240pt keyboard insets, long 48-block doc, both-theme a11y audits (`tests/headless_instant_preview.rs:570-651,653-787,900-920`). `cargo fmt --check` and `git diff --check` pass.
- **Test count:** static `#[test]` count across `src/` + `tests/` = **410** (no `#[ignore]`), including `tests/headless_instant_preview.rs` **14** and `src/instant.rs` **9**, matching 387+23 and all docs. Not executed, only statically verified.
- **Golden baselines:** independent check confirms **208** PNGs, exact total **16,293,386** bytes, min **39,209**, max **106,120**, **208** unique SHA-256 hashes; exactly **104** changed in range = all 52 themes' `preview.png` + `blocks.png` (4 study + 100 upstream); exactly **104** unchanged = all 52 `library.png` + `edit-palette.png`; no other PNGs changed. Dimensions unchanged; spot diff for `light-preview.png`/`light-blocks.png` shows full-page layout shift consistent with topbar Source button/spacer and standard-block spacing, while `light-library.png` is byte-identical. Audit counts 5,980 text / 3,172 border (Study 230/122) are arithmetically consistent and not independently recomputed.
- **Docs mostly synced:** README/design/alignment/theme design/audit §31/qa-process/manual §17/snapshot README/GLOSSARY/ticket 15 counts updated consistently (5,980/3,172, 410, 104/104); ticket 10 status left `ready-for-agent` pending review (audit says so); `scripts/coverage.sh` now includes `instant` (14 core modules / 13 executable + wire N/A); `quality/crap-baseline.json` unchanged at 1,011 entries; no Cargo/Manifest/dependency/permission changes. Pass baselines explained; no unexplained golden deltas.

---

## UNVERIFIED (not possible here / not rerun)

- **Android real-device** items in `docs/android-saf-manual-verification.md` §17 all UNVERIFIED: touch tap vs scroll/selection handles on blocks and code, soft keyboard insets/IME composition/candidates, clipboard, hardware-keyboard undo/redo, SAF autosave/failure/retry with real permissions, theme/theme-motion performance and visual, TalkBack, long-document input latency/FPS/memory, lifecycle/rotation/font-scale. Also note manual §17 item at line 477 likely cannot pass as written (see finding 2).
- **Not independently re-run:** full `cargo test --offline`, `cargo clippy`, Android target check, Kotlin type check, coverage percentages (including `instant 96.13%`), CRAP gate, golden snapshot audit report `5,980/3,172` and worst contrast values. No `/tmp/opencode/amarkdown-target-t10` logs are present here. GitHub Actions and `cargo-mutants` remain UNVERIFIED as recorded in docs.
