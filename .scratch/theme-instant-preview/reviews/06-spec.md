# Spec-Axis Review — Ticket 06: Custom Theme Editor

- Repo: `/mnt/sdcard/Download/amarkdown`
- Range: fixed point `b693c09` → HEAD `b7f1dfa` (`merge: ticket 06 custom theme editor`; implementation commit `4f4893f`)
- Review mode: read-only (only artifacts under `/tmp/opencode/amarkdown-review/` were written; repo worktree clean)
- Spec basis: `.scratch/theme-instant-preview/issues/06-custom-theme-editor.md`, `.scratch/theme-instant-preview/spec.md` (theme model, custom theme editor/validation/selection/persistence/testing/out of scope), `docs/amarkdown-theme-instant-preview-design.md`, `GLOSSARY.md`
- Docs checked: `README.md`, `docs/amarkdown-audit.md` (§23–§25), `docs/amarkdown-design.md`, `docs/amarkdown-upstream-alignment.md`, `docs/qa-process.md`, `docs/amarkdown-theme-instant-preview-design.md`, `docs/android-saf-manual-verification.md` §13, `tests/snapshots/theme/README.md`

## Verdict

**PASS (Spec axis), no blocking/missing functional items.** All six ticket 06 acceptance criteria and spec stories 17–26 are implemented and covered by the single headless app seam. The merge commit `b7f1dfa` resolves source/test conflicts cleanly (only ticket 05's host-only `AMARKDOWN_THEME_PRESET` hook is added to `src/app.rs`; ticket 06 tests are byte-unchanged vs `4f4893f`), and no ticket 07/08 scope creep or new permissions/dependencies was introduced.

Non-blocking findings remain, mainly in **merge-resolved docs**: the audit references a missing §26 for post-merge integration verification, the merge resolution backfilled ticket 05 counts into historical ticket 03/04 sections, and two section references were not renumbered. There are also two low-severity latent edge bugs and a few minor test-coverage gaps.

## Independent verification performed

| Check | Result |
|---|---|
| Diff scope (`b693c09..b7f1dfa`) | 18 files: `src/{app,lib,library,settings,strings,theme,theme_editor}.rs`, `tests/{headless_a11y,headless_theme_editor,settings_protocol}.rs`, docs/README/snapshot README. No `Cargo.toml`/`Cargo.lock`, `AndroidManifest`, Kotlin, wire, or PNG changes. |
| Merge resolution vs ticket 06 branch (`4f4893f..b7f1dfa`) | `src/` diff is only ticket 05's `THEME_PRESET_ENV` hook in `src/app.rs`; `tests/headless_theme_editor.rs`, `tests/headless_a11y.rs`, `tests/settings_protocol.rs` diff is empty. Source/test merge is clean. Docs merge has the findings below. |
| PNG baselines | `git diff --name-status b693c09 b7f1dfa -- tests/snapshots/theme` shows only `M tests/snapshots/theme/README.md`; all 148 PNGs are byte-unchanged (8 Study + 140 upstream). |
| Test count | Static `#[test]` count = **353**; `headless_theme_editor.rs` = 10, `headless_a11y.rs` = 11, `settings_protocol.rs` = 12. Matches docs. |
| Targeted tests run | `headless_theme_editor` **10 passed** (44.69s); `headless_theme_picker` **8 passed** (55.21s); `headless_a11y::theme_editor_validation_warnings_and_delete_sheets_pass_accessibility_audit_in_both_themes` **1 passed** (50.59s); `settings_protocol::theme_editor_validation_and_custom_collection_write_rules` **1 passed**; `zh_cn_strings_audit` + `offline_audit` **10 passed**. |
| Formatting/lint | `cargo fmt --check` OK; `cargo clippy --offline --all-targets -- -D warnings` no issues; `git diff --check b693c09 b7f1dfa` clean. |
| Not re-run | Full `scripts/check.sh` (Android target/Kotlin), full `headless_theme` 148-PNG snapshot suite (~3.5 min), and Android device checks. PNG immutability was verified from git; targeted tests above passed. |

## Acceptance criteria matrix

1. **Blank new custom theme with light/dark category; copy current theme inherits category/palette/syntax — PASS.**
   - `ThemeEditorDraft::new_blank` (`src/theme_editor.rs:92-111`) starts from Study palette/syntax for the chosen category; blank editor renders two `role=radio` category controls (`src/library.rs:2470-2489`); switching category resets base palette/syntax and default name (`src/theme_editor.rs:213-229`).
   - `ThemeEditorDraft::copy` (`src/theme_editor.rs:113-126`) copies `source.category/palette/syntax`; selector resolves the current effective theme from effective appearance (`src/library.rs:2049-2058`).
   - Tests: `blank_editor_has_all_fields_live_sample_reset_and_saves_a_custom_theme`, `live_contrast_warnings_are_non_blocking_and_blank_category_updates_palette`, `copy_uses_current_theme_inherits_category_and_cancel_paths_restore_focus`.

2. **13 semantic + 17 syntax inputs, reset defaults, realistic live sample card, live text/border contrast warnings non-blocking — PASS.**
   - `PALETTE_FIELDS = 13`, `SYNTAX_FIELDS = 17` (`src/theme_editor.rs:13-14`); labels/order match `StudyPalette::token_colors` and `ThemeSyntaxPalette::colors` (`src/strings.rs:434-487`, `src/theme.rs:97-132,246-266`).
   - `reset_colors` restores opening base (`src/theme_editor.rs:231-244`); sample card renders all 13 palette tokens and all 17 syntax tokens (`src/library.rs:2217-2394`); contrast warnings use the same thresholds as the existing audit (4.5/3.0/1.2) and never block save (`src/theme_editor.rs:297-332`).
   - Tests: `blank_editor_has_all_fields_live_sample_reset_and_saves_a_custom_theme`, `live_contrast_warnings_are_non_blocking_and_blank_category_updates_palette`.

3. **Strict opaque `#rrggbb`/required/name validation inline, no partial saves — PASS.**
   - `parse_opaque_hex` accepts only `#` + 6 ASCII hex digits (`src/theme.rs:492-499`); `validate_custom_theme_name` enforces non-empty, trimmed, no control chars, ≤64 scalar values, same-category Unicode `Fold` uniqueness against built-ins + customs, excluding self (`src/theme.rs:559-612`).
   - `ThemeEditorDraft::validate` returns per-field errors; `build_theme` returns `None` if any error (`src/theme_editor.rs:246-295`); `save_theme_editor` only sets `show_errors` and never writes on failure (`src/app.rs:269-286`). Inline `role=alert` errors and `TextInput.invalid` are rendered under fields (`src/library.rs:2172-2209,2446-2464,2550-2584`).
   - Tests: `invalid_name_and_colour_fields_show_inline_errors_without_partial_saves`, `duplicate_names_are_rejected_per_category_using_unicode_fold`, `edit_rejects_duplicate_same_category_name_without_overwriting`, plus `settings_protocol::theme_editor_validation_and_custom_collection_write_rules`.

4. **Save/rename/delete/apply complete; deleting selected theme falls back to Study and persists; built-ins have no edit/delete (copy only) — PASS.**
   - Save upserts versioned `custom_themes` JSON (`src/settings.rs:352-370`); rename keeps stable ID (`src/theme_editor.rs:288-291`); apply via card writes slot (`src/library.rs:1870-1873`); delete confirms then removes and falls back selected slot to matching Study preset and persists (`src/settings.rs:372-397`, `src/library.rs:2633-2680`).
   - Built-in cards return plain `theme_card` with no edit/delete actions (`src/library.rs:1948-1978`); custom cards add edit/delete buttons.
   - Tests: `edit_renames_and_updates_custom_theme_while_preserving_id_and_slot`, `delete_confirms_cancels_with_focus_and_falls_back_selected_slots`, `blank_editor_has_all_fields_live_sample_reset_and_saves_a_custom_theme`.

5. **Write failures keep in-memory state + notice; keys/roles/a11y/390×844 and 360×640 geometry pass headless — PASS.**
   - `set_theme_slot_checked`, `upsert_custom_theme`, `delete_custom_theme` mutate memory before store writes and return store result (`src/settings.rs:318-397`); `State::record_theme_write` sets `THEME_WRITE_FAILED` alert (`src/app.rs:159-172`); notice rendered in settings/selector/editor (`src/library.rs:1980-2001,2111,2442,2775`).
   - Editor/selector/delete sheets use `StudySheet` safe-area/keyboard padding (`src/sheet.rs:99-143`); editor geometry tested at 390×844/360×640 with 300/240pt keyboard insets (`tests/headless_theme_editor.rs:1416-1573`); a11y audited in both themes (`tests/headless_a11y.rs:1260-1389`).
   - Tests: `custom_theme_persists_across_restart_and_write_failure_keeps_memory_with_notice`, `editor_fits_small_viewports_with_keyboard_scrolls_to_last_field_and_saves_by_keyboard`, a11y test, and existing `headless_theme_picker` write-failure test.

6. **Audit lists supplementary custom-theme data/validation tests; docs synced — PASS with non-blocking docs findings.**
   - `docs/amarkdown-audit.md` §25 lists the 10 `headless_theme_editor` tests, 1 `headless_a11y` test, and 1 `settings_protocol` test; counts 353/148/4,329/2,183 and 8-Study-unchanged are synced across README, qa-process, design, upstream-alignment, theme-instant-preview design, snapshot README, and manual checklist.
   - Docs issues: see Findings 1–3 below.

## Spec stories 17–26

- **17 copy current theme inherits category — PASS** (`src/library.rs:2049-2058`, `src/theme_editor.rs:113-126`; tested).
- **18 blank new theme with light/dark choice — PASS** (`src/theme_editor.rs:92-111,213-229`; tested).
- **19 edit 13 semantic + syntax group — PASS** (13 + 17 fields; tested).
- **20 remaining Kit/derived tokens auto-derived — PASS** (`StudyTheme::for_preset` derives kit/markdown/syntax from palette/syntax, `src/theme.rs:890-913`).
- **21 realistic live sample card — PASS** (`src/library.rs:2217-2394`; all tokens tested).
- **22 contrast warnings non-blocking — PASS** (`src/theme_editor.rs:297-332`; tested).
- **23 invalid/missing/empty/overlong inline errors, no partial save — PASS** (`src/theme_editor.rs:246-295`; tested).
- **24 unique same-category name with readable duplicate/invalid errors — PASS** (`src/theme.rs:559-612`; tested).
- **25 delete with confirmation, selected theme falls back to Study — PASS** (`src/settings.rs:372-397`; tested for active light and inactive dark slots).
- **26 built-ins not editable/deletable, copy only — PASS** (`src/library.rs:1948-1978`; tested for Study light/dark; logic applies to all built-ins via `builtin_preset`).

## Findings (prioritized)

### 1. Medium (docs/integration) — Audit references a missing §26 for post-merge integration verification

- **Where:** `docs/amarkdown-audit.md:609`, `docs/amarkdown-audit.md:610`; related promise at `docs/amarkdown-audit.md:604`.
- **Evidence:** §25 says “合并工单 05 后的 148 张/双视口最终集成复验见 §26” and “合并工单 05 后为全部 148 张主题 golden PNG 与 4,329 文字 / 2,183 边框审计，见 §26”. The file ends at §25 (`docs/amarkdown-audit.md:617`); no §26 exists anywhere in `docs/`, `README.md`, `tests/`, or `.scratch/`. §24 also says “完整 `scripts/check.sh` 将在与工单 06 合并后的集成结果中复验”, which is the verification §26 was supposed to record.
- **Impact:** The merge commit claims a post-merge integration verification record that was never added. This is a docs/integration correctness gap, not a functional failure (targeted tests and static PNG checks pass).
- **Recommendation:** Add §26 with the actual post-merge verification result (full `scripts/check.sh`, 148-PNG snapshot run, dual-viewport all-theme audit), or remove the dangling §26 references and record the verification honestly as not run.

### 2. Medium/Low (docs accuracy) — Merge resolution falsifies historical ticket 03/04 counts

- **Where:** `docs/amarkdown-design.md:114` (merge-introduced); `docs/amarkdown-design.md:120` (pre-existing from `b693c09`, left inconsistent).
- **Evidence:** Line 114 now reads “工单 03/04 收尾时全量 **341** 项测试通过，148 张主题 golden PNG 逐字节通过（8 张书房保持不变 + 140 张上游新增；审计 **4,329 文字 / 2,183 边框区域**）”. At ticket 03/04 close only the 8 Study PNGs existed (234/118); ticket 05 added the 148 PNGs and 4,329/2,183 counts. The ticket 06 branch (`4f4893f`) had the accurate historical wording (“工单 03/04 收尾时 … 8 张书房 … 234/118”); the merge resolution replaced it with `b693c09`'s current-count wording and prefixed “工单 03/04 收尾时”, making the sentence explicitly false. Line 120 under the ticket 04 section similarly says “全量 341 项测试，148 张主题 golden PNG 逐字节通过 … 4,329 / 2,183”.
- **Impact:** Violates the repo's “历史文档不伪造” / cross-doc accuracy rule and contradicts `docs/amarkdown-audit.md` §23–§25 and the snapshot README.
- **Recommendation:** Restore the historical wording for ticket 03/04 (8 Study PNGs, 234/118) and keep current 353/148/4,329/2,183 counts only in the ticket 05/06 sections.

### 3. Low (docs/comment sync) — Stale section references after merge renumbering

- **Where:** `tests/settings_protocol.rs:845`; `tests/snapshots/theme/README.md:146`.
- **Evidence:** `tests/settings_protocol.rs:845` says “listed in `docs/amarkdown-audit.md` §23”, but ticket 06 is §25 (§23 is ticket 05). `tests/snapshots/theme/README.md:146` says “（`docs/amarkdown-audit.md` §24–§25）” for ticket 06 protocol rules; §24 is ticket 05 review fixes, ticket 06 is §25.
- **Impact:** Minor cross-reference drift from the merge renumbering; no functional impact.
- **Recommendation:** Update both references to §25.

### 4. Low (latent bug) — `theme::unique_theme_name` can loop forever for an untrimmed/control-character base

- **Where:** `src/theme.rs:624-649` (loop at `:638-647`).
- **Evidence:** If `theme_name_available(base, ...)` is false because `base` has leading whitespace or a control character, the loop builds `format!("{}{suffix}", prefix.trim_end())`. `trim_end()` only removes trailing whitespace, so leading whitespace/control characters persist in every candidate; `theme_name_available` is always false and `for ordinal in 1usize..` never terminates. The `unreachable!` claim at `:648` is therefore false for invalid bases.
- **Impact:** Not reachable via ticket 06 UI (all bases are validated preset/default names), but `unique_theme_name` is public and explicitly documented for ticket 07 reuse; an importer calling it before shape validation could hang.
- **Recommendation:** Trim/sanitize the base (or fall back to `THEME_DEFAULT_NAME` when shape validation fails) before the suffix loop, or document/enforce the valid-shape precondition.

### 5. Low (edge bug) — Switching blank category overwrites user-typed names starting with “未命名主题 ”

- **Where:** `src/theme_editor.rs:213-229` (`was_default` at `:217-220`).
- **Evidence:** `was_default` is true for any name equal to `未命名主题` **or starting with** `"未命名主题 "`. A user who types e.g. `未命名主题 我的` and then switches light/dark category has their name replaced by a generated default name.
- **Impact:** Low-probability UX bug; not covered by tests.
- **Recommendation:** Track whether the name is still the auto-generated default (e.g., compare against the generated default for the previous category) instead of prefix matching.

### 6. Low (test coverage gaps, non-blocking) — A few acceptance paths are implemented but not explicitly asserted

- **Where:** `tests/headless_theme_picker.rs:887-943` (slot-selection write failure), `tests/headless_theme_editor.rs:972-1080` (edit test), `tests/headless_theme_editor.rs:1121-1250` (delete test), `tests/headless_theme_editor.rs:1575-1718` (copy test).
- **Evidence:**
  - Slot-selection write failure keeps in-memory state (existing picker test) but does not assert the new `THEME_WRITE_FAILED` `role=alert` notice; save/delete failure notices are asserted in `headless_theme_editor`.
  - “恢复默认” is tested in blank mode, not in edit mode (implementation resets to opening base via `base_palette/base_syntax`, `src/theme_editor.rs:231-244`).
  - Delete confirmation scrim dismissal and 390×844/360×640 geometry are not explicitly tested (Esc cancel and confirm are tested; `StudySheet` shared behavior covers scrim).
  - Copying the current theme under `AppearanceMode::System` (system dark/light slot resolution) is not explicitly tested; forced light and forced dark are tested.
  - Editing a currently selected custom theme and verifying app repaint (not just slot/checked state) is not explicitly tested.
- **Impact:** Low; implementation logic is present and targeted tests pass.
- **Recommendation:** Add small assertions for slot-failure notice, edit-mode reset, delete scrim/geometry, system-mode copy, and selected-edit repaint.

## Other observations (non-blocking)

- **Delete location vs design wording:** `docs/amarkdown-theme-instant-preview-design.md:127` lists “保存/取消/删除” in the theme editor sheet, while implementation puts delete on custom theme cards (`src/library.rs:1948-1978`) with a separate confirmation sheet; the editor footer has only 恢复默认/取消/保存 (`src/library.rs:2586-2612`). Ticket acceptance (“内置主题无编辑/删除入口”) and audit §25 explicitly describe card-level delete, and the workflow is discoverable/complete, so this is a wording mismatch rather than a functional gap.
- **Stale write-failure notice:** `State::theme_notice` (`src/app.rs:73,167-175`) is only cleared by a later successful theme write; closing settings, switching screens, or reopening later leaves the alert visible. It is non-blocking and arguably acceptable, but could be cleared on screen change/close or made dismissible.
- **Duplicate `theme-notice` key across mounted layers:** `theme_notice_row` uses key `theme-notice` (`src/library.rs:1980-2001`) and is rendered simultaneously in settings and selector (and editor) when a notice is set (`:2111,:2442,:2775`). Tests pass, so Rune tolerates it, but it is a key-hygiene smell.
- **Validation error timing:** Inline field errors appear after the first Save attempt (`show_errors`), then update live; contrast warnings are live from the start. This matches the tests/docs (“行内报错” on save) but is worth noting if “live validation” was intended.
- **Ticket status:** `.scratch/theme-instant-preview/issues/06-custom-theme-editor.md` still says `Status: ready-for-agent`; audit §25 explicitly says `.scratch` status was not changed. Consistent with prior ticket workflow (status updated in review-fix commit), not counted as a defect here.

## Clean areas explicitly checked

- **No ticket 07/08 scope creep:** No `ThemeFileIo`, SAF import/export UI, `.json` file picker, motion runtime/controls, or new settings keys. New helpers (`validate_custom_theme_name`, `is_opaque_hex_color`, `unique_theme_name`, `next_custom_theme_id`, `AppSettings::{upsert_custom_theme,delete_custom_theme,set_theme_slot_checked}`) are used by ticket 06 and documented for ticket 07 reuse.
- **Offline/privacy:** No new dependencies, permissions, network calls, WebView/CSS, or AndroidManifest changes; `offline_audit` and `zh_cn_strings_audit` pass.
- **Single headless seam:** All functional tests go through `tests/common` + `State::with_settings`/`launch_state_in`; no new UI seam, no internal element-key assertions, no private-state assertions, no hardcoded expected theme hex (custom-theme fixture input hex only).
- **Persistence:** Reuses existing versioned `custom_themes` JSON (`CUSTOM_THEMES_VERSION = 1`), existing `SettingsStore` keys, per-field fallback, and in-memory retention on write failure.
- **Snapshots:** No PNG changes in `b693c09..b7f1dfa`; 8 Study root PNGs and 140 upstream PNGs remain byte-identical; snapshot README documents that new selector/editor controls are outside the 4 baseline scenes.
- **Device honesty:** `docs/android-saf-manual-verification.md` §13 marks all real-device items (SharedPreferences persistence, soft keyboard/IME, TalkBack, touch scrolling, low-contrast visual) **UNVERIFIED** and does not claim device verification.
