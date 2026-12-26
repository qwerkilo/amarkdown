# Ticket 04 Spec-Axis Review

- Repo: `/mnt/sdcard/Download/amarkdown`
- Fixed point: `c1c12c9`
- Reviewed implementation: `7bfbaed` (merged as `2ff0ab4`, branch `ticket/04-upstream-builtin-themes`)
- Mode: read-only review; no repo files modified or committed.
- Spec sources: `.scratch/theme-instant-preview/issues/04-upstream-builtin-themes-audit.md`, `.scratch/theme-instant-preview/spec.md`, `docs/amarkdown-theme-instant-preview-design.md`, `docs/research/upstream-theme-palettes.md`, `GLOSSARY.md`.

## Verification performed

- `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t04 CARGO_BUILD_JOBS=5 cargo test --offline --test headless_theme --test headless_theme_picker --test settings_protocol --test headless_a11y`
  - Result: `cargo test: 47 passed (4 suites, 55.48s)`.
- Full `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t04 CARGO_BUILD_JOBS=5 cargo test --offline`
  - Result: `cargo test: 341 passed (35 suites, 129.88s)` — matches the documented current count.
- `git diff --check c1c12c9..7bfbaed` clean.
- `git diff --numstat c1c12c9..7bfbaed -- tests/snapshots/theme/*.png` empty; no PNG changes across the commit.
- Independent Python checks against `src/theme_builtin.rs`, `docs/research/upstream-theme-palettes.md`, and the pinned local upstream snapshot (`/tmp/opencode/upstream-themes`, SHA file confirms `ec9524d7129e63b2e72bd43de3f031aa2a4ce85e`; `/tmp/opencode/autumnmark-docs/THEMES.md`):
  - 35 upstream presets parsed from `theme_builtin.rs`: 11 light + 24 dark, each with 13 palette + 17 syntax `#rrggbb` values.
  - Names/order exactly match `THEMES.md` light/dark tables; category list matches; IDs exactly match the 35 CSS file stems; the 4 themes without prismjs are exactly `light`, `pine-ink`, `violet-diary`, `material-dark` (31 prismjs files present).
  - Deviation table: 35 theme rows, 388 entries, all tokens/rules/from/to values parse cleanly; every `to` value exactly matches the corresponding Rust final token; rule labels correspond to token class (A1 accent, A2 on_accent, A3 ink, A4 muted, A5 border, A6 code_ink, A7 code_muted, A8 code_highlight, A9 diff_removed, S1 syntax.*); counts: A1 22, A2 5, A3 7, A4 22, A5 34, A6 28, A7 10, A8 13, A9 1, S1 246 = 388.
  - Re-ran the local derivation logic in `/tmp/opencode/theme-analysis/derive.py` against the pinned snapshot: produced 0 color mismatches and 0 deviation mismatches vs Rust and the doc table; all 35 upstream presets pass the documented contrast thresholds.

## Verdict

Core ticket 04 implementation is sound: all 35 upstream themes + Study are present with exact names/IDs/categories (37 total), mapping/deviation record is internally consistent and reproducible from the pinned snapshot, all-37 token/contrast/a11y/surface audits exist and pass, no forbidden CSS/WebView/network/layout/font changes or dependency changes, and all 8 Study golden PNGs remain byte-identical. I found **no blocking functional defect** in the theme catalog/resolution code. There are two partial/missing verification/doc items and two documentation-accuracy issues, listed below.

## (a) Requirements missing or partial

### A1. 360×640 geometry coverage is partial for the 37-theme surface audit (partial, low/medium risk)

- Ticket requirement: `.scratch/theme-instant-preview/issues/04-upstream-builtin-themes-audit.md:13` — "单一 headless 接缝覆盖主题切换跨全部表面（库、预览、源码编辑、设置、主题浮层、分享、大纲、斜杠、提示、数学、代码/自定义块）及 390×844/360×640 几何".
- Spec: `.scratch/theme-instant-preview/spec.md:164` — "所有 37 套主题的令牌/对比度（234 文字 / 118 边框口径及新增主题区域）与几何/无障碍通过程序化审计；…390×844 与 360×640 几何与焦点".
- What exists:
  - `tests/headless_theme.rs::all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit` (starts line 693) loops all 37 presets across library, settings, selector, preview (math/code/tabs/fold), outline, share, notices, reading, editor, slash palette. However it launches only once with `WINDOW` (= `(390.0, 844.0)` in `tests/common/mod.rs:20`) and asserts geometry against `WINDOW` only.
  - `tests/headless_theme_picker.rs::picker_fits_390x844_and_360x640_scrolls_to_all_cards_and_selects_by_keyboard` (lines 955–1105) does run both `(390,844)` and `(360,640)` with 0 / 300 / 240 keyboard insets, and checks settings + selector geometry, all 37 built-in cards (plus 10 custom cards), card width/name/focusable, last-card scroll reachability, keyboard Return selection. This part is solid.
  - Other suites have 360×640 tests (library, find, format, outline, palette, settings, document actions), but those exercise Study default themes, not the 37-theme matrix.
- Assessment: the all-37-theme surface matrix is only geometry-audited at 390×844; 360×640 is only audited for settings/theme selector. Because theme changes affect colors/tokens only (no layout/font changes), practical risk is low, but the literal ticket/spec requirement for 37-theme geometry at both viewports is only partially met. No geometry regression is observed.

### A2. Android manual verification checklist was not synced for ticket 04 / 37 themes (missing doc update, low/medium)

- Spec: `.scratch/theme-instant-preview/spec.md:158` requires syncing "…Android 手动验证清单…" as part of verification/docs; `spec.md:172` explicitly lists "真机手动：…37 主题真机渲染与性能…全部在 `docs/android-saf-manual-verification.md` 记录并保持 UNVERIFIED".
- Actual state: `docs/android-saf-manual-verification.md` is unchanged in `c1c12c9..7bfbaed` (`git diff --name-only` does not include it). Its only theme section remains `### 11. 主题模型、主题槽与主题选择器（工单 03）（UNVERIFIED）` (lines 262–281), which predates the 35 upstream themes and still speaks generally of theme cards; it contains no checklist item for 37 built-in themes / 35 upstream themes real-device rendering, switching all themes, or performance/contrast/scroll verification. The ticket-04 audit doc sync paragraph (`docs/amarkdown-audit.md` §21, around line 531) also omits this file.
- `GLOSSARY.md` itself already covers "35 upstream themes, brand 书房 light/dark, or custom theme" (line 88), so no GLOSSARY change was required.

## (b) Unasked scope creep

None found.

- Changed files are all directly ticket-04 related: `src/theme_builtin.rs` (new fixed data table), minimal `src/theme.rs` catalog wiring, `src/lib.rs` module declaration, `src/strings.rs` 35 display names, tests (`tests/common/mod.rs` helper move + `tests/headless_a11y.rs` reuse; `tests/headless_theme.rs`, `tests/headless_theme_picker.rs`, `tests/settings_protocol.rs`), docs (`README.md`, `docs/amarkdown-audit.md`, `docs/amarkdown-design.md`, `docs/amarkdown-theme-instant-preview-design.md`, `docs/amarkdown-upstream-alignment.md`, `docs/qa-process.md`, `docs/research/README.md`, new `docs/research/upstream-theme-palettes.md`, `tests/snapshots/theme/README.md`).
- No `Cargo.toml`/`Cargo.lock`, Android/Kotlin, manifest/permission, CSS/WebView/font/layout changes; no network calls or new dependencies.
- Moving `assert_a11y_clean`/`accessible_name_of` from `tests/headless_a11y.rs` into `tests/common/mod.rs` is needed to share the audit with `headless_theme.rs` and preserves behavior.
- `.scratch` ticket files were intentionally left untouched (documented in audit §21), consistent with prior ticket workflow; not scope creep.

## (c) Requirements that look implemented but are wrong / inaccurate

### C1. A5 border contrast rule is documented/tested inconsistently; "all 37 presets asserted" overclaim (low; no upstream runtime violation)

- `docs/research/upstream-theme-palettes.md:103` defines:
  - "**A5 `border`**：相对 `paper`/`canvas`/`accent_surface` ≥ 1.2"
- `docs/research/upstream-theme-palettes.md:110` claims:
  - "上述阈值在 `tests/headless_theme.rs` 的全部 37 个内置 preset（37 = 书房浅/深 + 35 上游）上由 `contrast_audit_meets_documented_thresholds_for_all_builtin_themes` 断言"
- Actual test `tests/headless_theme.rs:2085–2201` only asserts border against `paper` (`border on paper`, lines 2141–2146); it does not assert border against `canvas` or `accent_surface`.
- Independent calculation over all parsed palettes:
  - All 35 upstream theme palettes do satisfy border ≥ 1.2 against `paper`, `canvas`, and `accent_surface` (so the upstream-derived data/table is fine).
  - The two unchanged Study default palettes do **not** satisfy the documented A5 three-surface rule: Study light border/canvas = 1.127, border/accent_surface = 1.085; Study dark border/accent_surface = 1.001. Thus the statement that all 37 presets are asserted against the above thresholds is false if A5 is read as written.
  - `docs/amarkdown-audit.md` §21 accurately describes the actual test as `border 对 paper 1.2`; the overclaim is localized to `docs/research/upstream-theme-palettes.md`.
- Fix suggestion: either narrow A5 wording / line 110 to "border vs paper asserted; upstream derivation also targets all three surfaces", explicitly exempt/note Study defaults, or add the missing assertions for upstream themes while documenting Study defaults as pre-existing exceptions (do not alter Study defaults because the 8 golden PNGs must stay byte-identical).

### C2. "四舍五入" mapping rule is not exactly what generated the fixed colors (minor doc accuracy)

- `docs/research/upstream-theme-palettes.md:34` states: "数值按 8-bit 四舍五入".
- Recomputing the documented deterministic rules with half-up rounding changes 24 palette tokens by 1–2/255 compared with the committed fixed table (which matches Python's round-half-to-even used in the derivation). Examples:
  - Cadmium Dark `accent`: committed `#76baff`, half-up recompute `#78bbff`;
  - Solarized Dark `border`: committed `#204b55`, half-up `#224b56`;
  - Palenight `accent`: committed `#89aeff`, half-up `#8ab0ff`;
  - multiple `muted`/`accent_surface`/`on_accent` values differ by 1.
- The committed 388-entry deviation table and `src/theme_builtin.rs` are exactly consistent with each other; the issue is only that the doc calls the mapping rule reproducible while omitting the tie-to-even rounding behavior and the derivation script is not in the repo. Mentioning "round-half-to-even (Python round)" or committing the derivation script would make the rule fully reproducible. No contrast threshold violation results.

### C3. Minor plausibility note: `light` syntax fallback attribution is broader than the actual CodeMirror rules (informational)

- `docs/research/upstream-theme-palettes.md:86–89` says `light` (GitBook Teal) syntax colors are taken from `light.theme.css` CodeMirror rules, listing mappings including `deleted`, `inserted`, `regex`, `property`, `parameter`, `variable`.
- `light.theme.css` only defines CodeMirror groups for comment/linenumber/formatting, header/tag/quote, variable-2/3/string/string-2, link/url/keyword, number/attribute/operator, atom/def plus base editorColor. Tokens absent from those rules were mapped by analogy (e.g. `deleted` = comment color, `inserted` = keyword color, `regex`/`variable` = string color, `property`/`parameter` = number color). The chosen values are plausible and deterministic, and contrast passes; this is just a slight wording overstatement in the provenance description, not a data defect.

## Detailed verified checklist (no issue found)

1. **35 upstream themes + Study = 37 exact catalog**
   - `src/theme_builtin.rs:44–535` has exactly 35 `BuiltinSpec` entries: 11 `ThemeCategory::Light` + 24 `ThemeCategory::Dark`; every palette array has 13 colors and every syntax array 17 colors, all valid 6-digit opaque hex.
   - Names in `src/strings.rs:315–350` exactly match `THEMES.md` (including `GitBook Teal` for id `light`, `Cadmium Dark` for id `dark`, lowercase `cyberdream`, accented `Rosé Pine*`, `Synthwave '84`, Chinese `松风明月` / `暮紫日记`), and light/dark order matches design-doc Verified facts and upstream docs.
   - `builtin_presets()` (`src/theme.rs:367–384`) returns 37 in order: Study light, 11 upstream light, Study dark, 24 upstream dark; `presets_for_category()` puts built-ins first (Study first in category), custom themes after; `builtin_preset(id)` resolves all 37 including upstream; `ThemePreset::study` and `StudyPalette::light/dark` remain unchanged, defaults remain `study-light`/`study-dark`.
2. **Slot/fallback/reservation behavior**
   - `slot_accepts` rejects cross-category built-ins (including upstream), accepts only same-category custom IDs; `resolve_preset` falls back to Study of requested category for missing/unknown/cross-category/removed custom/removed upstream IDs; `AppSettings::load` (`src/settings.rs:239–248`) uses `slot_accepts` and falls back per-slot; `set_theme_slot` also falls back on invalid/wrong-category and keeps in-memory choice on store failure.
   - `valid_custom_id` rejects any of the 37 reserved built-in IDs; `tests/settings_protocol.rs:573–707` covers order/names/categories/uniqueness, category lookup, cross-category fallback, unknown/removed fallback, custom appended after built-ins, and all 37 reserved IDs rejected via `custom_themes_from_json`; `headless_theme_picker.rs` covers delayed/active slot selection for upstream light/dark, unknown upstream-style IDs, corrupt collection, persistence/write failure.
3. **13+17 mapping and 388 deviations**
   - Verified exact match of all 35×30 colors between Rust and the derivation from the pinned snapshot; every one of the 388 table entries matches the final Rust value and has correct rule label. All 35 upstream palettes pass the documented contrast thresholds (including A5 across paper/canvas/accent_surface). No fabricated/missing theme or color found.
4. **All-37 contrast + surface/a11y audit**
   - `contrast_audit_meets_documented_thresholds_for_all_builtin_themes` loops `theme::builtin_presets()` (= 37), checks ink/muted/accent on paper/canvas/accent_surface, on_accent/accent, border/paper, code ink/muted/highlight/diff pairs, and all 17 syntax kinds on each theme's `code_bg`.
   - `all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit` loops all 37 presets on each of: library, settings dialog, theme selector (checked card state + all built-in swatch tokens), preview document (heading/body/quote/code card/language tag/tabs/fold/math formula image waited per preset), outline sheet, share sheet, copy-success status notice, share-failure alert notice, reading mode + exit button, source editor, slash palette. Every surface runs palette-only token assertion and `assert_a11y_clean`. Math, code, tabs/fold custom blocks, editor, selector, share, outline, notices, reading are genuinely included.
   - `headless_a11y.rs::settings_share_sheets_and_notices_pass_accessibility_audit_in_both_themes` loops all 37 cards for focusable/name/checked states.
5. **No CSS/WebView/network/layout/font changes; 8 Study PNGs unchanged**
   - Diff touches only Rust data/catalog/strings/tests/docs; `study_kit_for`/`markdown_style`/layout constants unchanged; no new permissions/dependencies.
   - No PNG diff; `theme_snapshot_baselines_match_png_and_tree` passes in full 341-test run; snapshot README accurately documents keeping 8 Study baselines and defers 148 goldens to ticket 05.
6. **Docs/counts**
   - Current count 341 matches actual full test run; README/design/theme-design/upstream-alignment/qa-process/audit §21/research README/snapshot README are synced; `GLOSSARY.md` already covers the 35-theme/Study/custom model. Only the Android manual checklist sync (A2) is missing.

## Deferred items (not counted as defects)

- 148 all-theme golden PNGs (`tests/snapshots/theme` 37×4): explicitly ticket 05 (`05-all-theme-golden-baselines.md`), and docs honestly state they are deferred.
- Custom theme editor (ticket 06), JSON/SAF import-export (ticket 07), 17 featured theme motion runtime (tickets 08/09): out of ticket 04 scope; docs mark them deferred and spec excludes custom theme motion/online/CSS/AI workshop.
- Android real-device rendering/persistence/performance remains UNVERIFIED; the issue is only that the manual checklist was not extended with the new 37-theme items (A2).
