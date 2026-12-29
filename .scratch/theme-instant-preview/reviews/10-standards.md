# Ticket 10 Standards-axis review — block-level instant preview editor

Range: `^d3e6756..5224575` (`f5d42d2` feature, `0082c0d` docs, merge `5224575`)
Repository: `/mnt/sdcard/Download/amarkdown` (read-only review; no repo files modified)

## Method / static verification performed

- Read `CODING_STANDARDS.md`, issue 10 (and 11–15 boundaries), spec / design / prototype / theme-instant-preview design, `GLOSSARY.md`, README, QA, audit §31, manual checklist §17, snapshot README, and all changed source/tests.
- `git diff --stat` / full source and docs diffs; `git diff --check` → exit 0; `cargo fmt --check` → exit 0; working tree clean.
- Static test count: 362 integration `#[test]` + 48 source unit `#[test]` = **410** (matches claim; 14 new in `headless_instant_preview.rs`, 9 in `src/instant.rs`; 0 ignored).
- Golden PNG verification with `git show` + Python/SHA-256:
  - 208 PNGs total, 104 changed, 104 byte-identical.
  - 104 changed = exactly 52 `preview` + 52 `blocks` (4 Study root + 50 upstream × 2 = **100 upstream**, not 96); 104 unchanged = exactly 52 `library` + 52 `edit-palette` (4 Study root + 100 upstream).
  - 208 unique SHA-256 hashes; total 16,293,386 bytes; image sizes 39,209–106,120 bytes. These totals match README/audit/snapshot README.
  - Audit arithmetic is consistent: 52 × (27+36+33+19=115) = 5,980 text; 52 × (25+11+15+10=61) = 3,172 borders; Study 8 screens = 230/122. Full report count was not re-run (no full suite/coverage per instruction; `/tmp/opencode/amarkdown-target-t10` is not present).
- Diff scan for new production CJK literals outside `src/strings.rs` (only comments/fixtures found); scan of new acceptance tests for internal keys / private state / hardcoded hex (none in `headless_instant_preview.rs`; only pre-existing screen assertions in modified tests).
- No changes to `Cargo.toml`/`Cargo.lock`, `android/`, permissions, network dependency, or `scripts/check.sh`.
- No Android device available; all real-device items remain **UNVERIFIED** (manual §17).

## Findings

### Critical

None.

### High

#### H1. Coverage gate count is not synced across AGENTS.md and CI workflow
- **Evidence:** `AGENTS.md:17` still says `scripts/coverage.sh (12 executable core modules ≥80% lines, wire.rs N/A ...)`; `.github/workflows/ci.yml:81` still names the step `Coverage gate (12 executable core modules >= 80% lines; wire.rs N/A)`.
- Current actual gate: `scripts/coverage.sh:5-7,102-105` has **14 core modules = 13 executable + `wire.rs` N/A** (with `instant` added). README/QA/audit were updated to 13 executable / 14 core.
- **Why it matters:** Violates the hard “keep cross-surface docs in sync” rule and the ticket’s explicit requirement to sync coverage counts across README/AGENTS/QA/audit/CI/scripts. The CI step label and contributor instructions now misdescribe the enforced gate.
- **Fix:** Update both to `13 executable core modules` (or `14 core modules = 13 executable + wire.rs N/A`), and check for any other workflow/step/help text still using 12.

#### H2. “Inactive blocks stay stable / are not rebuilt” is neither implemented nor proven; docs overclaim it
- **Evidence:**
  - `src/view.rs:524-572` rescans every Markdown chunk (`scan_markdown_blocks`) and creates a fresh `PreviewSlot` list on every view render; `src/view.rs:588-639` creates a fresh `El` for every standard/custom/active slot on every render. There is no memoization/caching of inactive blocks; `refresh_document_derived` also re-parses `BlockView` on every committed keystroke.
  - `tests/headless_instant_preview.rs:666-718` collects `heading_rects` for 12 headings, but after typing only compares `heading_rects[0]` (`699-701`), counts articles (47), and checks horizontal bounds (`703-718`). It never inspects the other 11 rects, element identity/paths, exiting/duplication, or full-tree stability. An implementation that recreates all inactive elements with identical geometry/count would pass.
  - Docs claim far more: `docs/amarkdown-audit.md:925` (“非活动块元素树稳定/未重建/未裁切”), `:944` (“非活动块元素树在输入前后保持一致（不重建/不裁切）”), and README/QA repeat the same. Meanwhile `docs/amarkdown-theme-instant-preview-design.md:69` says later tickets 11–15 still need to verify “非活动块 memoization 长文档性能”.
- **Why it matters:** Ticket 10 requires “非活动块不反复重建或裁剪” and CODING_STANDARDS requires docs claims to be executable. This acceptance item is unproven (and currently the view rebuilds all slot elements), while audit/README present it as verified.
- **Fix:** Either add real memoization and strengthen the headless test (compare all inactive articles’ observable snapshots—role/name/text/rect/path or element stability—before/after each keystroke, and assert no exiting/duplicate inactive nodes), or downgrade the claims honestly and leave the performance item for ticket 15. At minimum copy all `heading_rects` and compare every entry, not just index 0.

### Medium

#### M1. Snapshot README / audit give the wrong 104-image breakdown and incomplete rationale for regenerated featured previews
- **Evidence:**
  - `tests/snapshots/theme/README.md:232-240` and `docs/amarkdown-audit.md:950-956` say the 104 refreshed images are `8 张书房根文件 + 96 张上游` and the 104 unchanged are likewise `8 张书房根文件 + 96 张上游`. Actual verified counts: refreshed = **4** Study root files (`light/dark-{preview,blocks}.png`) + **100** upstream (`50 presets × 2`); unchanged = **4** Study root files (`light/dark-{library,edit-palette}.png`) + **100** upstream. The parenthetical in snapshot README lists only four root files (`light/dark-preview`, `light/dark-blocks`) yet calls them 8.
  - Ticket 10’s snapshot rationale (`tests/snapshots/theme/README.md:232-247`) attributes the refresh only to the new 源码 button and 4pt block wrappers/spacing. It does not mention the previously documented Rune decor/embedded-fixture rounding drift (`y≈1225`, 10 single-level pixels) that applies to regenerated featured previews, nor any pixel-diff evidence for the regenerated `preview`/`blocks` scenes beyond the generic description. CODING_STANDARDS requires exhaustive rationale for every regenerated golden PNG, including secondary reflow/rendering artifacts.
- **Why it matters:** `CODING_STANDARDS.md` (“Snapshot rationale is exhaustive”; “Docs claims are executable”) is a hard rule; the README currently misstates which baselines changed and leaves the known decor/rounding artifact class unaddressed after 17 featured previews were regenerated.
- **Fix:** Correct the breakdown to `4 Study + 100 upstream` for both sets (and `8 total Study root` where referring to all 208), add an explicit note/pixel-diff summary for featured `preview.png` regenerations (or state and verify why the y≈1225 artifact no longer applies at those coordinates), and update audit §31 consistently. Also update `tests/snapshots/theme/README.md:79`, which still points the current worst-contrast measurement to audit §30 instead of current §31.

#### M2. Audit §31 claims `\[` display-math scanning that does not exist
- **Evidence:** `docs/amarkdown-audit.md:860` lists “显示数学块（`$$`/`\[`）”. `src/instant.rs:465-483` (`display_math_block`) only strips `$$` and never recognizes `\[...\]`; no `InstantBlockKind::Math` unit test covers `\[` (the nine unit tests only use `$$`).
- **Why it matters:** Docs-claims-executable violation. A `\[...\]` block currently falls through to paragraph scanning and is labeled/edited as a paragraph (rendering may still work, but the documented block classifier does not behave as claimed).
- **Fix:** Implement `\[...\]` block recognition in `display_math_block` (plus unit test for exact range/kind), or remove `\[` from the audit claim and clarify ticket 12 scope.

#### M3. Manual §17 requires paragraph text selection/long-press in instant preview, but the implementation disables selection
- **Evidence:** `docs/android-saf-manual-verification.md:477-478` tells the tester to verify “段落文本选择/长按、待办复选框、链接、图片点击在块内保持可用且不误触发块编辑”. In instant preview `src/view.rs:658-666` renders standard blocks with `markdown_chunk_selectable(..., false)` (`selectable` is passed to `Markdown::selectable` at `src/view.rs:1002`), and `tests/headless_preview.rs` was changed so text selection is tested only in reading mode (`preview_text_is_selectable_in_reading_mode`). No instant-preview test covers selection/long-press or link/checkbox/image click not triggering block activation.
- **Why it matters:** The manual checklist describes a behavior the code explicitly disables (at least text selection) and doesn’t test the remaining content interactions under the new `article` press wrapper. Real-device results would be misleading.
- **Fix:** Decide intended behavior: if selection should stay disabled in edit preview, update §17 and design docs to say selection is reading-mode only and specify long-press/tap behavior; if required, implement/test it. Add a headless test for link/task/image taps inside an inactive article not falsely opening the inline editor (or document it as future work).

#### M4. Theme-slot switch test is vacuous because it passes a cross-category ID that falls back to the existing default
- **Evidence:** `tests/headless_instant_preview.rs:535-567` calls `rt.set_theme_slot(ThemeCategory::Light, STUDY_DARK_ID)` after `rt.set_system_dark(true)`. `settings.rs:330-337` routes through `theme::slot_accepts`; `STUDY_DARK_ID` is dark-category, so the light slot falls back to `study-light` (already the default). With system dark active, the effective theme resolves from the dark slot (`study-dark`), unchanged. Thus neither the active theme nor any rendered token changes in this phase. Nevertheless audit §31:920-921 and README/design claim “运行时外观与固定主题槽切换保留活动块/焦点/草稿” is verified by this test.
- **Why it matters:** Docs-claims-executable violation: the fixed-theme-slot part of the ticket (“主题/外观切换不丢当前活动块...”) is not actually exercised; a bug that reset state only on real theme-slot changes would pass.
- **Fix:** Use a valid non-default preset for the currently effective category (e.g., system dark active + set `ThemeCategory::Dark` to a distinct dark preset/custom theme), assert an observable theme change (palette-derived element color/audit token via public theme info, not hardcoded hex) and that the active block/focus/text/draft survive; or change appearance appropriately. Update audit/test claims.

#### M5. Shared undo/redo resyncs with a stale absolute block offset and can reopen the wrong block
- **Evidence:** `src/app.rs:864-875` captures `active_start = active.range.start` before calling `session.undo/redo`, then `resync_active_block(active_start, ...)` (`:899-910`) applies `block_at_offset` to the post-undo source. If the undone/redone step changes text in an earlier block (shared history can contain edits from other blocks or the Source editor), `active_start` is no longer the active block’s start. Example: active short block starts at 11 after an earlier block gained 5 bytes; undoing the earlier edit shrinks it to start 5 while `block_at_offset(blocks, 11, ...)` can select the following block (or last block when offset ≥ source length).
- **Why it matters:** The ticket requires shared undo/redo to keep the active block/source/selection synchronized, including history spanning inline and Source edits. This path can silently jump the active editor to a different block and apply subsequent edits there.
- **Fix:** Track active block identity/relative position across the edit (e.g., map offset via the source diff returned by undo/redo, or select the block containing the max(0, active_start delta)-adjusted range / use the new shared editor selection rather than raw old start), and add a regression test that undoes an edit in an earlier block while a later block is active.

#### M6. Active slot rendering drops/duplicates the active card when inline edits make the active range overlap custom blocks
- **Evidence:** `src/view.rs:524-552` `push_markdown_slots` pushes `PreviewSlot::Active` for every Markdown chunk overlapping `active`, returning `true`; `collect_preview_slots` (`:555-573`) loops all blocks and ORs `active_added` but never guards against emitting `Active` more than once. If an active block’s text becomes a custom block (e.g., typing `<!-- fold -->…<!-- /fold -->` inside the inline editor), `BlockView` splits source into Markdown/Custom chunks: if only custom chunk covers it, no `Active` slot is emitted (editor disappears while `instant.active` remains stale); if Markdown + custom + Markdown chunks are covered, two `PreviewSlot::Active` slots render duplicate `preview-block-active`/`block-editor` keys. `commit_edit` (`src/instant.rs:222-240`) does not reconcile active kind/structure.
- **Why it matters:** Ticket 10 lets users type arbitrary Markdown and promises safe degradation/no corruption; this edge creates duplicate controls/focus loss and can confuse state. It is especially relevant before ticket 11 handles structural edits.
- **Fix:** Compute active slot emission globally once (guard `if active_added`), define behavior when active range intersects custom blocks (e.g., keep one active card based on full active range and exclude custom chunk from split, or close/reopen fallback), and add regression tests that transform an active paragraph into a custom block and back.

#### M7. Source-button transition does not flush the active inline field; transition APIs rely on call-site-only commits
- **Evidence:** `src/view.rs:176-179` Source button calls `s.enter_edit()` directly, unlike reading (`:184-187`), block activation (`:680-684`), and `完成` (`src/app.rs:913-917`) which call `on_block_editor_change`. `State::enter_edit` (`src/app.rs:930-936`) and `State::enter_reading` (`:919-926`) operate from `instant.selection_in_source()` / `instant.close()` without committing the local `TextEdit` first. While TextArea `on_change` normally commits each edit, any deferred edit (IME preedit/focus-transition ordering or a future caller) would be discarded when switching to Source or reading.
- **Why it matters:** Error/draft-preservation standard and mode-switch requirement; the Source topbar is a primary escape path from the inline editor and should be symmetric with reading/complete/block-switch.
- **Fix:** Make the state transition own the commit (pass `Tx`/clock or add a `commit_pending_instant_change(tx)` inside `enter_edit`/`enter_reading`), and keep call sites simple; add a test that exercises switching immediately after input/IME composition.

#### M8. Current-behavior docs are still stale after ticket 10 across design / upstream-alignment / theme-design
- **Evidence:**
  - `docs/amarkdown-design.md:90` still describes preview reading mode hiding the “编辑 FAB” and reducing bottom padding from the FAB-reserved 96pt (both removed/changed by ticket 10).
  - `docs/amarkdown-design.md:95` still says newly created notes enter Edit and focus `source-editor` (contradicts updated `:98` and ticket 10 behavior).
  - `docs/amarkdown-design.md:107` still lists preview topbar as `返回 / 阅读 / 大纲 / 分享` (missing 源码).
  - `docs/amarkdown-upstream-alignment.md:87` repeats the removed preview 编辑 FAB / 96pt description.
  - `docs/amarkdown-theme-instant-preview-design.md:65` says “当前全量 **387** 项测试通过” in Verified facts, while `:64` and `:91` say 410.
- **Why it matters:** Cross-surface sync is a hard documented standard; these statements describe current UI/counts wrongly and will mislead implementers/reviewers.
- **Fix:** Update the live descriptions (or explicitly mark historical P2/P3/P4 text) to describe the pinned preview topbar with 源码, no preview FAB, 24pt padding, and empty-note instant preview; change “当前 387” to current 410 (retain 387 only when explicitly labelled historical).

### Low

#### L1. README documentation errors introduced by this diff
- **Evidence:** `README.md:355` changed the pinned Rune revision from `fe9b5cfd5409a32d66958d3ecad4645197ae2c75` to `fe9b5cfd5410a32d66958d3ecad4645197ae2c75`; `Cargo.toml:13-17`, `Cargo.lock`, and `docs/android-build.md:36` all use `fe9b5cfd5409...`. `README.md:429` references `docs/amarkdown-audit.md §23–§32`, but the audit ends at `§31` (`docs/amarkdown-audit.md` has sections through 31; header/QA correctly say §23–§31).
- **Why it matters:** Wrong pinned revision and dangling cross-reference are factual doc regressions; Rune rev is a build-critical claim.
- **Fix:** Restore `fe9b5cfd5409a...` and change `§23–§32` to `§23–§31` (plus snapshot README line 79 §30→§31 noted in M1).

#### L2. Test gaps / weak assertions around focus, swipe, extras and content interactions
- **Evidence:**
  - `tests/headless_instant_preview.rs:985-1011` swipes the unwrapped code block and only asserts the inline editor did not open; it never asserts horizontal scroll offset/content position changed, despite audit §31:932-933 claiming “横向滑动只滚动不误开编辑器”.
  - `close_instant_block` (`src/app.rs:913-917`) removes the focused 完成 button without requesting focus return to the restored article (or any target); tests never assert focus after 完成/back to rendered block. Other code in this repo explicitly restores focus on removing overlays.
  - `default_screen_is_instant_preview...` (`tests/headless_instant_preview.rs:114-124`) checks only BACK/SOURCE/READING/OUTLINE buttons, omitting SHARE from the button-presence loop (Tab order includes it at 164-184).
  - `unsupported_markdown_and_empty_document_degrade_safely` edits only the last article; it does not click/edit the unknown HTML/comment block or prove HTML blocks stay independent and don’t swallow following Markdown, despite audit §31:878-879 claiming that.
  - `assert_active_block` (`:65-72`) carries a dead `label` binding (`let _ = label`) and `default_screen...` has unused `elements`/`let _ = &elements` (`:143,161`).
- **Why it matters:** Several audit/README claims rely on these tests asserting more than they do; focus/scroll/data-degradation gaps could hide regressions.
- **Fix:** Assert scroller offset/child position changes after swipe; pass `Tx` and restore focus to rendered article key on 完成 (assert focus); include SHARE/FAB checks; add explicit HTML-block separation/edit test; remove dead locals.

#### L3. Unreachable/redundant branches, misplaced/stale comments, and minor duplication
- **Evidence:**
  - `src/instant.rs:259-261`: `minimal_change` checks `prefix > old_end || prefix > new_end`, which is unreachable because `suffix` is computed on `old[prefix..]` / `new[prefix..]` and clipped to their minimum lengths.
  - `src/app.rs:1008-1013`: both branches of the `if target.range.start == 0 && blocks.len() == 1 && source.trim().is_empty()` return `rendered_block_key(0)` because `target_index` is necessarily 0 for the one placeholder block; redundant branch.
  - `src/app.rs:882`: doc comment “Shared undo/redo chord mapping…” is placed above `active_local_caret`, while the actual `block_editor_history_command` at `:1471` has no doc comment.
  - `src/app.rs:1393-1396`: `on_key` doc still says “before instant-preview inline editing lands”, stale after this ticket.
  - `src/app.rs:883-911`: `active_local_caret`/`resync_active_block` reach into `instant.editor()` fields and re-implement local-selection clamping/`floor_char_boundary` logic already encapsulated by `InstantPreview::selection_in_source`/`local_selection_offset`; move helpers onto `InstantPreview` to avoid drift (Feature Envy/duplication judgement call).
  - **Duplication judgement call:** `src/instant.rs:325-658` reimplements a substantial top-level block state machine parallel to `src/blocks.rs:517-690` (`scan_top_level_markdown` + lists/quotes/fences/HTML/TOC scanners); the 10 `instant_*` forwarding helpers reuse leaf predicates but not the scanner itself. This is why divergences (e.g., M2 `\[`) are easy; consider extending `BlockView` to expose block spans for both outline/TOC and instant slots.
  - `src/instant.rs` unit test “out-of-range active ranges are rejected” (`:867-870`) actually gets `None` only because the local editor text is empty (`minimal_change` returns `None`); `open` clamps `100..200` to `6..6`, and `editable_range` would accept it. Test the rejection path with non-empty local text or assert the clamping behavior explicitly.
- **Why it matters:** Dead branches/comments and duplicated parser logic increase maintenance risk and make the review harder; none are runtime blockers.
- **Fix:** Remove unreachable check/redundant branch; move comment to `block_editor_history_command`; update stale comment; expose local-selection helpers on `InstantPreview`; plan parser unification; strengthen the out-of-range unit test.

#### L4. Verification artifacts / claims for coverage and CRAP are not retained and the audited figures have a small arithmetic ambiguity
- **Evidence:** `docs/amarkdown-audit.md:1018-1020` reports `0 of 100 touched functions` and “5 improved, 97 new, 0 moved, 996 unchanged, 10 removed”; 5 + 97 = 102, so “100 touched” is not explained by the listed breakdown. No LCOV/CRAP log or `/tmp/opencode/amarkdown-target-t10` artifact is committed/present; coverage percentages and CRAP counts cannot be independently reproduced without running the full coverage gate (not run per review instruction).
- **Why it matters:** Verification claims should be reproducible; an unexplained count discrepancy makes the audit evidence hard to check.
- **Fix:** Retain the tool summary in a durable log or clarify cargo-crap’s definition/count (e.g., two new functions excluded because no executable/LCOV coverage), and ensure the numbers reconcile. (The static counts and script wiring do match otherwise.)

## Clean / verified areas (no issues found)

- **Scope/seams:** New acceptance tests all go through `tests/common` (`launch_in`/`launch_state...`/`Runtime`/`TempRoot`), assert observable roles/names/text/geometry/focus/keyboard/IME/clipboard/real file bytes; no new test uses internal element keys/private state/hardcoded theme hex. `src/instant.rs` unit tests are listed in audit §31. `tests/common::open_edit` and existing tests were migrated to 源码/`nav-source` systematically (only old `preview-fab` for the Edit screen FAB remains, which is still the current Edit screen FAB).
- **Draft/autosave core path:** `commit_edit` computes minimal UTF-8-boundary replacements into the shared `EditingSession`; failed write keeps draft and retry/block-navigation test passes conceptually (`headless_instant_preview.rs:478-532`); no second document buffer introduced; `enter_reading` closes active card and reading renders whole chunks read-only; `open_note`/`back_to_library` flush/block as before.
- **String/a11y basics:** All new zh-CN labels/help/kind names are in `src/strings.rs`; production code uses those constants. Topbar has explicit 1–5 tab order and tests assert it; active card/editor/完成/live preview expose roles/labels; dialogs/overlays hidden in reading mode.
- **Offline/no-permissions:** No dependency, manifest, Android, or network changes; `offline_audit` inputs unchanged; no new `unsafe`; scanner uses bounded loops, byte ranges checked for char boundaries in `open`/`commit_edit`/`set_selection`.
- **Golden tree and audit arithmetic:** 208 PNG counts, 104 changed/104 unchanged sets, 208 unique hashes, total 16,293,386 bytes, min/max sizes, and 5,980/3,172 + Study 230/122 arithmetic all independently confirmed (aside from the wrong 8/96 breakdown and rationale omission in M1).
- **Coverage script:** `scripts/coverage.sh` correctly adds `instant`, lists 14 modules with `wire.rs` allowlisted, and README/QA/audit coverage counts are consistent (only AGENTS/CI stale per H1).

## Verdict

**PASS WITH FIXES** — No critical defects, and the core block-level instant preview path is coherent and well covered at the seam. Fix H1–H2 and the Medium doc/test/edge-case items before treating the ticket as verified; real Android device items (touch/swipe/IME/TalkBack/performance/theme visuals) remain **UNVERIFIED**.
