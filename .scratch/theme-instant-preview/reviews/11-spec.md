# Ticket 11 Spec-Axis Review (`78809d0`, range `8b5ce90..78809d0`)

**Verdict: PASS WITH ISSUES**

The ticket's core acceptance paths are implemented through the shared model and are covered by 10 new integration tests + 3 new unit tests (15 `src/instant.rs` unit tests total). No new buffer/WYSIWYG semantics, dependencies, permissions, Kotlin, wire or fixture changes were introduced. One real edge-case defect remains in smart structure keys inside code blocks, plus a CRLF/task-marker edge and several documentation overclaims/stale sentences. No blocking missing feature was found.

Checks run read-only: `git diff --check`, `cargo fmt --check`, static `#[test]` count (**437**), PNG counts (**208 total / 52 blocks**), git diffs for snapshots and docs, targeted source/test/doc inspection. Full suite / coverage / CRAP / `headless_theme` were **not** rerun (per instruction); runtime results rely on the recorded 431-test branch and merged-tree targeted record in audit §33.

## Blocking / missing

None.

## Partial / functional issues

1. **Smart Enter/Backspace fire inside fenced and indented code blocks (should fix).**
   `InstantPreview::smart_enter` and `smart_backspace` (`src/instant.rs:399-454`) never inspect `active.kind`; the key preview route unconditionally calls them while a block is active (`src/app.rs:925-938`). Inside a `Code` block:
   - Enter at the end of a code line such as `- item` injects `\n- ` (and indented code gets `\n    - `), corrupting literal code content.
   - Backspace immediately after a code line that happens to consist of a complete Markdown prefix (`- `, `# `, `1. `, ```` ``` ````, etc.) deletes the whole prefix instead of one character.
   This violates "Backspace removes a full prefix only at the right position" for code content. The existing test intentionally expects Backspace to remove a fence just typed into a paragraph (`tests/headless_instant_writing.rs:231-236`), so the fix must keep removing the block's own opening/closing fence line while suppressing list/heading/quote/fence smart operations on code body lines (and always suppressing `smart_enter` list continuation for `Code`). Add a fenced-code regression test with a `- item` line.
   - Files: `src/instant.rs:399-454`, `src/app.rs:925-938`.

2. **CRLF structure edits are not preserved or tested.**
   The scanner strips `\r` per line and excludes the final CRLF from block ranges (`src/instant.rs:757-771`, `900-916`), while `smart_enter` inserts a bare `\n` (`src/instant.rs:426`). In a CRLF document, Enter on a single-line list `- a` produces mixed endings (`- a\n- \r\n`). Toolbar formatting itself inherits Source CRLF semantics via shared `format::apply` (covered by `src/format.rs` / `headless_format`), but structure smart keys do not. Fix by preserving/detecting CRLF for smart insertion, and add a CRLF structure test.
   - Files: `src/instant.rs:399-454`, `src/instant.rs:757-771`, `900-916`.

3. **Task/ordered continuation details (low).**
   `ListLineKind::Task(_)` hardcodes `- [ ] ` and discards the original bullet marker (`*`/`+`), and ordered task syntax (`1. [ ]`) is parsed as `Ordered` so continuation drops the checkbox (`src/instant.rs:1283-1286`, `1307-1348`). `is_task_tail` also accepts `- [ ]` without a trailing space, so Backspace immediately after `]` removes the marker and leaves the following space (`src/instant.rs:1449-1456`). Tests cover only `- [ ] ` / `-`. Low-severity edge polish.

4. **Custom-block slash insertion does not always close the inline editor if text follows the insertion point (low/edge).**
   When a tabs/fold/enhanced-code snippet is inserted at the end or replaces the whole active block, `reconcile_region` closes the editor as claimed (`tests/headless_instant_writing.rs:632-643`). If the snippet is inserted before trailing paragraph text, `reconcile_region` retargets the active editor to that trailing standard block instead (`src/instant.rs:488-522`). The custom block itself is rendered and not inline-editable, so there is no nested WYSIWYG violation, but audit §33's absolute "custom commands close the inline editor" is only true for the tested end-of-block case. Either document the retarget behavior or close explicitly if required.
   - Files: `src/instant.rs:488-522`, `tests/headless_instant_writing.rs:632-643`.

## Documentation / test-claim issues

1. **Audit §33 stale reconcile claim (fix).** `docs/amarkdown-audit.md:1002` says `reconcile_active` makes the active block "变为自定义块或多块时干净关闭并恢复渲染". Ticket 11 changed multi-block edits (paragraph splits) to retarget the active editor to the caret block, and the test explicitly asserts the second split paragraph remains active (`src/instant.rs:456-486`, `tests/headless_instant_writing.rs:255-277`). Reword to "splits/merges retarget to the caret block; custom/unknown conversion with no remaining standard block closes".
2. **Single Enter vs paragraph split wording (clarify).** `README.md:37-38`, `docs/android-saf-manual-verification.md:555`, and audit test-matrix wording at `docs/amarkdown-audit.md:1005` imply a single Enter splits a paragraph. The test shows one Enter keeps a soft break inside the same paragraph block; splitting requires a blank line (two Enters) (`tests/headless_instant_writing.rs:255-264`, `1076-1081`). Clarify prose (and the test matrix wrongly attributes "段尾" splitting to `enter_splits...`; the end-of-paragraph case is in the long-document test).
3. **Inline-format undo assertion is mislabeled (low).** `tests/headless_instant_writing.rs:421-428` presses Cmd+Z once after typing `X` and asserts the formatted `**word**` state; that undoes the typed character, not the toolbar action. Format-action undo/redo *is* covered by the heading block toggle test (`487-511`) through the same shared history path, so coverage exists, but the comment/assertion message should be corrected or the format undo asserted directly.
4. **AGENTS test count (observation).** Repo `AGENTS.md` contains no test-count statement (only the 14-module coverage gate wording, which is current), so there is no stale 424/431 there. If the checklist expects AGENTS to state 437 explicitly, it would need adding; otherwise clean.

## Verified clean

- **Structure operations (normal paths):** `# `, `- `, `> `, ```` ``` ```` prefixes live reclassify and re-render; smart Backspace removes a full line-leading prefix preserving indentation and otherwise falls through; Enter splits on blank line, continues unordered/ordered/task markers (ordered increments, task resets to unchecked, indentation kept), exits empty list items; pending blank gap preserved; split retarget and focus restore; custom/unknown conversion closes when no standard block remains; long-document active editor stays in viewport. Tests: `tests/headless_instant_writing.rs:147-382`, `1030-1091`; unit tests `src/instant.rs:1722-1868`.
- **Format:** All 11 actions go through `format_toolbar` (`src/editor.rs:338-373`) and shared `format::apply` on the active block's local selection (`src/instant.rs:374-381`, `src/app.rs:1307-1328`), preserving Source editor selection/caret semantics (inner text selection, link URL placeholder, block prefix toggle-off, empty selection, indentation, shared pure function). Same roles/labels/help/38pt targets/horizontal scroll as Source editor. Keyboard Return activation, focus return, live render, autosave, shared undo/redo, failure draft/retry/navigation block, and hiding when idle/reading/closed are implemented and tested (`headless_instant_writing.rs:385-512`, `741-745`, `949-1027`).
- **Slash:** All 12 commands verified: 8 standard templates, 3 custom blocks (tabs/fold/enhanced code render and close in tested flow), image embed via `FileImagePicker` fake yielding new image block with valid JPEG data URL, autosave, cancel-preserves-draft/focus, palette closes. Shared grouped 248pt scrollable palette, keyboard focus/Return/Esc, touch clicks/swipes, `/` opens without entering source, selection replacement + undo/redo, 390×844+260pt and 360×640+240pt keyboard-inset geometry, a11y clean (`headless_instant_writing.rs:514-946`). Idle preview has no active card/tools; reading mode clears active and closes overlays (`src/surface.rs:173-180`, `src/view.rs:295-318`).
- **Architecture/scope:** Single `EditingSession` source/history/autosave all edits via `replace_range`/minimal diff; local `TextEdit` only transient view; no second buffer, hidden inline markers or cross-block cursor. No changes to `Cargo.*`, Android manifest/Kotlin/wire/strings; no new network/permissions/dependencies. No ticket 12/13/15 work leaked in (preview find remains edit-only; TOC/core-block depth not added; integration ticket 15 still open).
- **Tests:** 10 integration test names match audit; 3 new unit test names match; static count **437**; integration assertions use observable roles/names/text/geometry/focus/keyboard/disk bytes/PNG only, no internal element keys or hardcoded theme hex. `cargo fmt --check` and `git diff --check` pass.
- **Golden/docs:** Merge range `8b5ce90..78809d0` changes **0 PNGs** (only snapshot README text); across `6ba59b9..78809d0` exactly **52 `blocks.png`** change (50 upstream + 2 Study root), confirming ticket 11 left ticket 14's refreshed 52 and the other 156 byte-identical. 208 PNGs / 52 blocks exist. Audit header/§32/§33, snapshot README, manual §18/§19, README, QA, design, alignment, theme-design, GLOSSARY, spec, ticket 15 all consistently show **437** current tests, **208** goldens, **52/156** split, **6,136 / 3,172** (Study **236/122**), with ticket 11 branch historical **431 / 5,980 / 3,172 (Study 230/122)** clearly labeled historical and full merged-tree rerun deferred to ticket 15. Ticket 11 remains `Status: ready-for-agent` with unchecked boxes; tickets 12/13/14/15 boundaries unchanged.

## UNVERIFIED

- Merged-tree full `cargo test --offline` (including `headless_theme` 208-PNG byte verification), full coverage, CRAP, Android target check and Kotlin check were not rerun here; audit §33 explicitly marks them branch-only/deferred to ticket 15.
- Android device manual items in `docs/android-saf-manual-verification.md` §19 remain UNVERIFIED: real touch/manual keyboard/IME, soft-keyboard inset, system gallery picker/background JPEG re-encode, TalkBack, long-document performance/lifecycle, theme/appearance switching with active tools, no-new-permission APK check. CI workflows and `cargo-mutants` remain unexecuted.
- Code-block smart-key bug and CRLF structure behavior above were found by inspection/code-path analysis, not runtime execution.
