# Standards Review — Ticket 14 (instant preview custom-block whole-block source entry)

Repository: `/mnt/sdcard/Download/amarkdown`
Range: `^6ba59b9..8b5ce90` (`35def9d` feature, `f8315f8` docs, `1d5f9bc` refactor, `dea39e1` docs, `8b5ce90` merge)
Mode: read-only; no repo files modified. Report written under `/tmp/opencode/amarkdown-review/`.

## Findings

### High

#### H1. Stale custom-block range when a pending IME/local edit is committed at click time (`src/app.rs:998-1012`)

**Evidence**

- `view::source_entry_button` captures `block.range` when the button closure is built (`src/view.rs:1297-1324`), so the range passed to `State::enter_custom_block_source` is the range as of the last render.
- `enter_custom_block_source` takes that captured `range`, then calls `self.commit_block_editor_state(tx)` (`src/app.rs:1002`), then reads the *new* `session.source()` (`src/app.rs:1003`) and clamps/uses the *old* `range` offsets (`src/app.rs:1004-1012`).
- `commit_block_editor_state` finishes any pending IME composition and commits local editor text (`src/app.rs:865-885`, `src/instant.rs:338-342`). Pending IME preedit is deliberately not in the shared source until that step (existing test `transitions_commit_pending_inline_composition_and_preserve_draft`, `tests/headless_instant_preview.rs:1254-1298`).
- If the active standard block lies *before* the clicked custom block, finishing composition lengthens the source before that custom block; the custom block's offsets shift right by the inserted bytes, but `enter_custom_block_source` still selects/stores the pre-commit offsets. Result: Source opens with a selection shifted into the preceding block and clipped before the true block end; `begin_custom_source_return` (`src/instant.rs:202-216`) records the same stale range; typing in Source replaces the wrong span (data-corruption risk). Test 3 (`custom_source_entry_preserves_active_inline_block_draft_across_source_edit`, `tests/headless_instant_preview.rs:1825-1883`) only uses already-committed text, so this path is untested.

**Suggested fix**

Snapshot `old_source` before `commit_block_editor_state`, then map the received range through `instant::source_change(&old_source, &new_source)` (or resolve the clicked block identity from the re-parsed `BlockView` after commit) before clamping, recording `begin_custom_source_return`, and calling `set_selection`. Add a regression test: active standard paragraph *before* the tabs block, enter IME preedit, click that tabs block's 源码, and assert the Source selection equals the updated tabs source range (including the committed preedit before it).

### Medium

#### M1. Title-less enhanced-code header layout regressed without a source button (`src/view.rs:1401-1411`)

**Evidence**

- Base `6ba59b9:src/view.rs:1315-1350` rendered a title-less enhanced-code header with `justify_between()` and the language pill as the only child (left-aligned). The ticket-14 `code_header` now unconditionally inserts a growing spacer when `code.title` is `None`:
  `} else { header = header.child(row().grow(1.0)); }` (`src/view.rs:1409-1411`), pushing the language pill right even when `source` is `None` (reading mode and any no-source path).
- This contradicts the ticket acceptance checkbox 「无「源码」入口时渲染不回归」 (`.scratch/theme-instant-preview/issues/14-instant-preview-custom-block-source-entry.md:12`) and audit claim `docs/amarkdown-audit.md:954`/`956`. The golden `BLOCKS_DOC` code block has `title="safety.rs"` (`tests/headless_theme.rs:1060`), so golden PNGs and the loose existing assertion (`tag.rect[0] >= card.rect[0]`, `tests/headless_code_blocks.rs:486`) cannot catch title-less blocks.
- `docs/amarkdown-audit.md:956` describes the spacer as keeping the language tag right-aligned, but that alignment is a new change relative to base, not preserved behavior.

**Suggested fix**

Preserve the old no-title layout: when title is absent, render the language pill at the start, then a growing spacer, then the optional 源码 button; with `source == None` omit the spacer/button so the reading-mode tree matches base exactly. Add a geometry assertion (or golden/reading snapshot) for a title-less enhanced code block in reading mode and preview.

#### M2. Snapshot rationale is not exhaustive for the 52 regenerated `blocks.png` deltas (`tests/snapshots/theme/README.md:264-270`, `docs/amarkdown-audit.md:974-977`)

**Evidence**

Independent pixel diff (`6ba59b9` vs `8b5ce90`) confirms the headline numbers (8,115–8,134 px; `light` 8,125; `dark` 8,128; bbox `(20,198)–(369,623)`; y bands 198–216, 353–371, 416–434, 455–623), but the README/audit explain only the three buttons and the +1 px code header/body reflow. The actual changed-pixel clusters contain additional secondary deltas:

- Fold band (`y ≈ 353–371`): besides button x≈299–339 (708 px), **x≈267–293 (278 px)** changed — the fold summary text reflows/re-truncates because the toggle loses horizontal width to the new button.
- Code header band (`y ≈ 416–434`): besides button x≈298–337 (706 px), **x≈253–289 (261 px)** changed (language pill moved left ~48 px) and **x≈52–104 (333 px)** changed (title `safety.rs` re-rasterized/shifted down 1 px as header height goes 36→37 px).
- The README states 「fold 卡片高度不变…其余区域像素不变」 (`tests/snapshots/theme/README.md:269-270`), which is literally false for the fold-summary and code-header reflow clusters; CODING_STANDARDS.md requires the snapshot README to explain all intentional pixel deltas including secondary layout/reflow changes.

**Suggested fix**

Update `tests/snapshots/theme/README.md` and `docs/amarkdown-audit.md` §32 to document the fold-summary truncation shift (x267–293), language-pill left shift (x253–289), and title re-rasterization/vertical shift (x52–104), rather than saying the remaining area is unchanged.

#### M3. Documentation claims exceed what the named assertions prove (return focus after Source edits; deleted-block fallback)

**Evidence**

- `README.md:44-47` and `GLOSSARY.md:140` claim returning restores focus/scroll on the custom block's 源码 button with source edits remapping ranges through the diff. Test 1/2 assert focus return without edits; test 3 asserts active-block focus/selection remapping; test 4 (`custom_source_failed_save_retains_draft_and_blocks_navigation`, `tests/headless_instant_preview.rs:1885-1955`) edits the tabs block in Source and returns to preview but never asserts that the edited custom block's 源码 button regains focus (it only re-clicks it later). Thus the `ret.active == None` + edited-custom-range return path of `finish_custom_source_return` (`src/instant.rs:232-268`) is executed but not asserted.
- `docs/amarkdown-audit.md:955` claims 「原自定义块或活动块已不存在时消耗返回状态并安全回退既有普通源码位置恢复」. Code does not always fall back to `None`: when the saved active standard block was deleted but other editable blocks remain, `finish_custom_source_return` calls `block_at_offset` (`src/instant.rs:247-254`), which falls back to the nearest standard block (`src/instant.rs:933-944`) and reopens/focuses that instead; when a custom block is deleted adjacent to another custom block, `find_custom_source_block`'s `contains_start` (`src/instant.rs:962-975`) can match the neighboring block at the collapsed mapped offset. No test covers deleted-block fallback.
- `docs/amarkdown-audit.md:958` says button role/name/focusable/Enter/Space activation/reading hiding were all audited by `assert_a11y_clean`; Enter/Space activation and reading hiding are actually asserted separately in `custom_source_buttons_support_keyboard_focus_return_and_both_theme_a11y` (assert_a11y_clean only checks a11y tree properties).

**Suggested fix**

Add a focus assertion (`returned.focused`) after returning from a Source edit of the custom block (or a dedicated no-active-block edit+return test), decide/write code+tests for deleted-block fallback to match the doc wording (or narrow the doc claim), and correct the `assert_a11y_clean` attribution to the named test/assertions.

### Low

#### L1. Ticket 15 still cites pre-ticket-10-review counts (`410` / `5,980`) and audit wording leftovers

- `.scratch/theme-instant-preview/issues/15-theme-instant-preview-integration.md:13` says 「工单 10 后：… 5,980 文字 / 3,172 边框区域、全量 410 项」; ticket 10's preserved historical count is 418 (`README.md:444`, audit §31), and the current count after ticket 14 is 424 / 6,136. Ticket 15 is still open/blocked-by-14, but the parenthetical is stale relative to the prompt's cross-doc sync expectation.
- `docs/amarkdown-audit.md:981` records 「未推送/未合并」 which was true when written on the ticket branch but is now stale after merge `8b5ce90` (like ticket 10's historical "integration merge pending", could be labelled as point-in-time). `docs/amarkdown-audit.md:987` keeps ticket 14 `ready-for-agent` pending two-axis review — expected before this review, but update to resolved/completion after fixes land per issue-tracker flow.

#### L2. Block range edge cases rely on inspection, not tests

`emit_custom_block` (`src/blocks.rs:557-564`) strips trailing `\n`/`\r` from `close_end` and uses `markdown_start = close_end`, which by inspection handles CRLF, trailing blank lines, and adjacent custom blocks; the new tests only cover LF blocks without trailing spaces/blank lines. Consider adding unit/integration assertions for CRLF/EOF/trailing blank lines (BOM is a pre-existing parser limitation, not introduced here).

## Verified-clean / positive checks

- **Static checks run here**: `git diff --check 6ba59b9..8b5ce90` exit 0; `cargo fmt --check` exit 0; working tree clean at `8b5ce90`; no repo files modified.
- **Test count claims**: static `#[test]` count = **424** (373 integration across 38 test binaries + 51 unit in `src`; with lib/main/doc targets gives 41 suites); `headless_instant_preview` 25 (base 19, +6), `headless_code_blocks` 16, `headless_tabs` 17, `headless_fold` 13, `headless_a11y` 12; `src/instant.rs` unit tests remain 12; no new supplementary unit/protocol tests. Historical ticket 10 418/5,980/230/122 preserved in README/audit/QA/design/alignment.
- **Test seam quality**: new `tests/headless_instant_preview.rs` additions use `TempRoot`/`launch_*` helpers from `tests/common`, assert only roles/accessible names/visible text/geometry/focus/selection/caret/real disk bytes; no internal element keys, no private state, no hardcoded theme hex in added lines; `headless_code_blocks` updates only accommodate the new visible `源码` text / max-lines toggle predicate.
- **Strings/a11y**: new zh-CN copy (`CUSTOM_SOURCE_HELP`, `custom_source_label`) lives only in `src/strings.rs`; no added Chinese literals in production outside `strings.rs`; accessible names `源码：{kind} {ordinal}` are distinct per custom block and distinct from topbar `源码`; reading mode renders `allow_source_entry=false` and the new tests assert all three buttons disappear while tabs/fold/code remain interactive.
- **Refactors**: by inspection `blocks::parse_document` split (`scan_items`/`custom_construct_at`/`fenced_custom_at`/`comment_custom_at`/`tabs_construct_at`/`fold_construct_at`/`build_blocks`/`append_markdown_chunks`/`push_markdown_chunk`) preserves skip/unclosed/custom-id/TOC-chunk semantics and covers custom ranges with trailing newline stripping; `view::code_block` split is behavior-equivalent except the M1 title-less header spacer. Baseline `quality/crap-baseline.json` confirms prior CC18 `parse_document` and CC22 `code_block`; new helper branch counts appear ≤10. `quality/crap-baseline.json` unchanged; audit explicitly says coverage/CRAP were **not rerun** (no overclaim).
- **Golden PNGs verified independently**: exactly 208 PNGs, 208 unique SHA-256; exactly 52 changed files all `blocks.png` (2 Study root + 50 upstream: 18 light/32 dark); other 156 (`preview`/`library`/`edit-palette`) byte-identical to `6ba59b9`; total bytes **16,384,461**, per-file **41,303–106,120**; changed pixel counts **8,115–8,134**, root light 8,125 / dark 8,128, union bbox `(20,198)–(369,623)`. `BLOCKS_DOC` is the only golden scene with all three custom blocks and `fixtures/preview.md` has none, so "blocks only" rationale is sound.
- **Audit arithmetic**: per-theme 118/61 = `library 27/25 + preview 36/11 + edit-palette 33/15 + blocks 22/10`; 52 themes → 6,136/3,172; Study 2 themes × 4 screens → 236/122; blocks text 19→22 (+3 buttons), borders unchanged 10 (no border), contrast values identical to ticket 10. Audit execution itself was not rerun here (per instruction).
- **Interaction/failure semantics**: transition commits via shared `commit_block_editor_state`; keys `tabs-block-{id}`/`fold-wrapper-{id}`/`code-group-{id}` and `custom-source-{id}` exist and match view keys; reading mode hides buttons; active block restore via `SourceChange::map_offset` covered by test 3; failed-save draft/retry/navigation blocking covered by test 4; no new dependencies, permissions, wire/Kotlin changes, or CSS/WebView assets in diff; full-test flaky `long_document_renders_within_budget...` note is documented in audit §32/ticket 14.

## Not independently verified

- Full offline suite and `headless_theme` snapshot/audit runs (claims in audit §32/ticket 14 not rerun here).
- `cargo clippy --offline --all-targets -- -D warnings`, Android target check, Kotlin shell check (documented as passing in audit/ticket).
- Coverage (`scripts/coverage.sh`) and CRAP gate (`scripts/crap-gate.sh`) were explicitly **not rerun** by the implementer; audit states this honestly and baseline was not refreshed.
- Android real-device items remain **UNVERIFIED** (`docs/android-saf-manual-verification.md` §18): touch/IME/soft keyboard, Source selection/caret/scroll, focus return, TalkBack, long-document performance.

## Verdict

**REQUEST CHANGES** — Fix H1 (stale range on pending IME/local commit; data-corruption risk in Source) and address M1–M2 (title-less code header layout regression + hard-rule incomplete snapshot rationale) and M3 (doc/test claim alignment) before treating ticket 14 as verified. The core rendering, tests/seam, PNG counts, audit arithmetic, and documentation sync are otherwise largely clean.
