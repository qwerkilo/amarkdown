# Ticket 11 standards review

Range: `^8b5ce90..78809d0` (ticket 11 commits `e435f16` + `41854b2`, merged at `78809d0` over ticket 14 `8b5ce90`).
Scope: standards axis (`CODING_STANDARDS.md`, cross-surface docs claims, single headless seam, snapshot integrity, code quality/duplication/complexity evidence). No repository files were modified.

## Checks performed

Passed:
- `git diff --check 8b5ce90..78809d0`
- `cargo fmt --check`
- Static test count: **437** (`rg -c '#\[test\]' src tests`); `src` unit tests **54**; `tests/headless_instant_writing.rs` **10**; `tests/headless_instant_preview.rs` **25**; `src/instant.rs` **15**.
- Golden tree: **208** PNGs, all 208 SHA-256 unique, total **16,384,461** bytes, min/max **41,303 / 106,120** bytes (matches audit/snapshot README).
- Merge snapshot integrity: `8b5ce90..78809d0` changes only `tests/snapshots/theme/README.md`, no PNGs. Ticket 14's 52 `blocks.png` changes (53 files including README vs `6ba59b9`) are intact; ticket 11 branch `6ba59b9..41854b2` changed no PNGs (only README).
- Diff scope: only `src/{app,editor,instant,surface,view}.rs`, `tests/headless_instant_writing.rs`, and docs; no Cargo.toml/lock, Android/Kotlin/wire, permissions, dependencies, or theme assets changed.
- New integration tests use the single headless seam, public roles/names/text/geometry/focus/keyboard/disk bytes; no internal-key assertions, private-state access, direct `State` mutation, or hardcoded theme hex were introduced. New unit tests (`src/instant.rs`, +3) are named in audit §33.
- No production CJK copy added outside `src/strings.rs`; only test fixtures/unit assertions contain CJK.

Not run per instruction: full `cargo test`, coverage, CRAP, and `headless_theme` golden byte verification. Coverage/CRAP numbers in audit §33 were not independently reproduced. No temporary target directory was created.

## Findings

### High

1. **Smart Enter/Backspace corrupt literal blocks (fenced/indented code, math, HTML comments, etc.)**
   - `src/app.rs:925-935` routes plain Enter/Backspace to `smart_enter`/`smart_backspace` based only on modifiers and IME composition; it never checks the active block kind or whether the line is inside a literal region.
   - `src/instant.rs:399-454` (`smart_enter`, `smart_backspace`) and the prefix parsers at `src/instant.rs:1293-1347` / `1408-1420` operate purely on line text.
   - Reproduction: edit an active fenced/indented code block containing a line `- item`; placing the caret at that line and pressing Enter inserts `\n- ` into the code body. A code line `# ` (or an indented code line `    # `) followed by Backspace strips the literal `# ` prefix. The same applies to TeX lines in Math blocks and HTML comment lines. `matching_block_prefix_len` also accepts a closing fence line and 4-space-indented `# `/list prefixes.
   - This violates the ticket's prefix/block-structure semantics and `CODING_STANDARDS.md` ("Writes are non-truncating"/source preservation expectations in spirit): editing code must not rewrite literal content.
   - Suggested fix: make smart structure keys context-aware. Skip smart list Enter inside code/math/HTML/table blocks; for Backspace allow fence-prefix removal only on the opening fence line of a fenced block (preserve the existing `\`\`\`` prefix test), and skip heading/list/quote stripping inside code/math/HTML. Add headless regressions for Enter after `- item` and Backspace after `# `/`    # ` inside an active code block, asserting source bytes stay literal.

2. **Enter on an empty list item does not actually exit the list**
   - `src/instant.rs:422-425` deletes only `line_start..line_end` (the marker text), leaving `- 甲\n` for `- 甲\n- `.
   - In `src/instant.rs:993-1025`, `list_continuation` permits lazy continuation (`state.lazy && !block_starter`), so typing ordinary text next yields `- 甲\n新段`; the scanner keeps it as one `List` block, and CommonMark rendering likewise treats the non-indented next line as a lazy continuation of the list item. The cursor was not moved out of the list.
   - The new test `tests/headless_instant_writing.rs:360-370` asserts only the immediate string `"- 甲\n"` (and calls that exit), never typing after the alleged exit. This conflicts with the audit claim "空列表项 Enter 删除前缀退出列表" (`docs/amarkdown-audit.md:1002`).
   - Suggested fix: when removing an empty list item, leave/insert the blank-line separation needed to place the caret in a new paragraph outside the list (e.g. preserve/insert an extra newline; carefully handle both EOF and middle-of-list cases), and extend the headless test to type `新段` after the empty-item Enter and assert the active/new block is a `Paragraph` (not `List`) and renders outside the list.

### Medium

3. **New preview format/slash actions do not finish pending IME composition before mutating the local TextEdit**
   - `src/app.rs:1320-1324` (preview format branch) and `src/app.rs:1340-1367` (preview slash insertion) mutate the active local editor without calling `finish_composition`/`commit_block_editor_state`.
   - `src/instant.rs:342-368` implements `replace_local` via `self.editor.replace_text(next)`; Rune's `TextEdit::replace_text` cancels any active composition (`rune-edit/src/document.rs:371-388`). Existing transitions explicitly call `finish_composition` via `src/app.rs:868-873` (`commit_block_editor_state`), so preedit is not silently lost there.
   - Impact: tapping a format-toolbar action, slash trigger/command, or image insertion while an IME preedit is active can discard/cancel the preedit instead of committing it. No ticket-11 headless test exercises Preedit + toolbar/slash button.
   - Suggested fix: finish composition (and preferably commit the resulting local edit) before applying the local format/insert action, then reapply/commit; add a headless test with `Ime::Preedit` followed by a toolbar action and a slash command asserting the preedit is preserved in source/disk.

### Low

4. **Task-list continuation ignores the original bullet marker**
   - `src/instant.rs:1279-1284` defines `ListLineKind::Task(char)` but `next_line_prefix` matches `Task(_)` and hardcodes `- [ ] `. For `* [ ] 待办` (or `+ [ ]`), Enter switches the list marker to `- [ ] `.
   - Suggested fix: use the stored marker (`{marker} [ ] `) or make `Task` a unit variant if normalization is intentional; add a unit/headless expectation. This is also an unused-data smell.

5. **Duplicated Markdown prefix parser drifts from the canonical block parser**
   - The new `parse_list_line_prefix`/`parse_list_line_marker`/`parse_ordered_marker`/`is_*_prefix` helpers (`src/instant.rs:1293-1450`) reimplement grammar already in `src/blocks.rs` (`parse_list_marker` around `src/blocks.rs:1350-1396`, heading helper `atx_heading_content` around `1400-1416`).
   - Observable drift: `src/blocks.rs:1356-1360` rejects ordered markers with >9 digits while `parse_ordered_marker` (`src/instant.rs:1332-1345`) accepts arbitrary digits/u64; blocks parser accepts a bare `-`/`1.` marker (`after.is_empty()`, `src/blocks.rs:1370-1375`) while the smart parser requires trailing whitespace; the new parser treats 4-space-indented markers as list markers even though block scanning treats such lines as code.
   - This is a Duplicated Code judgement smell and contributes to finding 1. Suggested fix: reuse/expose the existing block-prefix helpers from `blocks.rs` (or one shared helper returning marker kind/offsets) instead of maintaining two grammars.

6. **Docs count/status inconsistencies introduced or left in the ticket-11 sync**
   - `docs/qa-process.md:14` still says `instant` has **12** unit tests, while the same region/line 13 and audit say **15** (ticket 11 added 3).
   - `docs/amarkdown-upstream-alignment.md:199` still ends with "后续即时预览未实现" even though the same line updates current counts and the document later documents ticket 10/11/14 instant preview.
   - `docs/amarkdown-upstream-alignment.md:219` still lists ticket 11 as remaining open, and `docs/amarkdown-design.md:207` says "11–13/15 仍 open", contradicting the new ticket-11 section in the merged docs (even if these originated in historical ticket-10/14 sections, they are unqualified present-tense statements).
   - `README.md:493` lists pure-logic unit matrices in `src/{find,stats,settings,saf,images,blocks}.rs`, omitting the now-15-test `src/instant.rs` matrix.
   - Suggested fix: update these lines to current 15 tests/current ticket-11 status (or label the old statements explicitly as historical snapshots).

7. **New preview image/error and hidden-tool claims lack targeted assertions**
   - `src/view.rs:288-290` mounts the extracted image error banner in preview, and `src/view.rs:795-820` wires clipboard image paste via `on_input_paste`, but the new test file only covers picker success and cancel (`tests/headless_instant_writing.rs:691-783`); existing image failure tests in `tests/headless_image_embed.rs` are Source-editor tests. Docs state preview shows `role=alert` on failure and supports paste (`docs/amarkdown-design.md:215`, `docs/amarkdown-upstream-alignment.md:234`, `docs/amarkdown-audit.md:1003`), with no preview-seam assertion.
   - The new geometry test (`tests/headless_instant_writing.rs:785-901`) checks toolbar/slash/editor/dialog containment in the viewport/visible rect but not pairwise non-overlap or toolbar visibility after `set_keyboard_inset`, while manual §19 claims all active-card controls are visible and non-overlapping. Reading/idle hiding of the new toolbar/slash button is also only structurally implied (existing reading test does not assert absence of `FORMAT_BAR`/`PALETTE_OPEN`).
   - Suggested fix: add headless tests for (a) failing picker in preview showing `role=alert` and leaving source/disk unchanged, (b) clipboard image paste in preview via the observable clipboard/disk seam, (c) toolbar/slash hidden in reading/idle after closing an active block, and (d) keyboard-inset geometry/non-overlap assertions (or qualify the docs claims).

8. **Minor cleanup / stale comment**
   - `src/instant.rs:348-365`: `let Some(active) = self.active.as_ref() ... let _ = active;` is an unused binding workaround; use an early `if self.active.is_none()` check.
   - `src/editor.rs:336-337`: comment says the toolbar sits "directly below ... the preview top bar while a block is active"; it is actually rendered inside the active block card (`src/view.rs:887`).

## Verified clean areas

- **Single seam / test hygiene:** New integration tests in `tests/headless_instant_writing.rs` use only public roles, accessible names/text, geometry, focus/keyboard, public `FileImagePicker` seam, and real temp-dir bytes; no new internal keys, private state, direct editor mutation, or hardcoded theme hex. Unit tests added in `src/instant.rs` are supplementally listed in audit §33 as required.
- **Shared logic:** `format::apply` and `palette::body` are reused rather than forked; format toolbar, slash trigger/popover, and image error banner are shared via `src/editor.rs`; Source editor path remains intact; failure draft retention/retry/navigation blocking uses shared `EditingSession` and is exercised for format, slash, and structure edits.
- **Scope/deps:** No scope creep into ticket 12/13/15 implementation, no new network/storage permissions, dependencies, Kotlin/wire/CSS/WebView/assets, and all new UI strings reuse existing `src/strings.rs` constants.
- **Snapshot/audit facts:** 208 golden PNGs are present and unique; ticket 14's 52 `blocks.png` changes remain intact through the merge; ticket 11 branch made no PNG changes; static counts match 437 / 10 / 25 / 15 / 54; audit §33 honestly labels coverage/CRAP/full-suite results as the 431-test ticket-11 branch snapshot and states merged-tree full verification (including `headless_theme` golden and full coverage) remains pending ticket 15. No false claim of merged-tree coverage was found.
- **Evidence:** `docs/amarkdown-audit.md` §33 and §32 numbering/ordering is coherent; manual §19 is marked device-UNVERIFIED; ticket 11 remains `ready-for-agent` for this review pass as expected.

## Verdict

**REQUEST CHANGES** — two High behavior defects (literal-block corruption by smart keys; empty-list Enter not actually exiting the list) violate ticket 11's advertised structure-editing semantics. Medium IME-composition handling and Low docs/test/cleanup items should be addressed with targeted headless regressions. Android real-device items remain **UNVERIFIED**.
