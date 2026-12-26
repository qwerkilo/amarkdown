# Standards-axis review — 6ead397 (ticket 03: theme model, slots, picker)

**Scope:** read-only review of `2a9f66c..6ead397` (`6ead397` only; working-tree changes outside the commit were ignored). Standards read from the commit/working tree: `CODING_STANDARDS.md`, `docs/qa-process.md`, `AGENTS.md`, plus existing patterns. No files or git state changed.

**Test-count check (static):** 299 `#[test]` in `tests/*.rs` + 38 in `src/*.rs` = **337**, matching README/audit/qa-process claims.

## Hard violations (documented standards)

### H1. Cross-surface docs are out of sync (CODING_STANDARDS.md “Keep cross-surface docs in sync”, lines 55–57; also Android-only docs rule lines 43–46)

The commit changes the theme semantic, adds a new settings dialog/picker and a new dialog surface, and changes the test count, but several cross-surface documents still describe the pre-ticket state:

- **`docs/amarkdown-theme-instant-preview-design.md:74`** still says “既有 234/118 审计与 **325 项测试**” while the commit/docs now assert **337** (verified count above). It also states the rule “所有新增 UI 必须走同一 headless seam 并保持无内部 key/无硬编码 hex”, which is relevant to H2.
- **`docs/amarkdown-upstream-alignment.md:135,143,161–164`** still describes the current model as `AppSettings { appearance, font_size, wrap_code }` and the settings panel as containing only `外观` / `文档字体` / `换行`; it has no theme slots, custom-theme collection, `主题` entry, theme selector sheet or updated `tests/settings_protocol.rs` counts. Example (line 135): “`AppSettings { appearance, font_size, wrap_code }`（默认 System / Standard / true）”; line 143 lists only the three settings sections.
- **`docs/amarkdown-design.md:20,104–106`** and **`.scratch/amarkdown/spec.md:144–147`** likewise still state `AppSettings { appearance, font_size, wrap_code }`, the three-section settings panel, and `StudyTheme::for_theme_with_font_size` as the resolution path; no theme entry/slots/picker are recorded. `docs/amarkdown-audit.md:501` says “设计/规格未改动（实现与已确认决策一致）”, but these current-design/spec docs are now stale relative to the new settings/theme model.
- **`docs/android-saf-manual-verification.md:225–259`** (§10 “P4 设置与分享（外观 / 字体 / 换行 / 复制 / 系统分享）”) still lists only appearance/font/wrap controls and only `appearance`/`font_size`/`wrap_code` under `amarkdown_settings.xml`; there is no device-checklist item for the new `主题` entry, theme selector sheet, slot persistence, keyboard/inset/scroll/touch behavior or new `theme_*`/`custom_themes` keys. `docs/amarkdown-audit.md:501` says real-device items remain UNVERIFIED “沿用手动清单”, but the manual checklist has no theme-picker items to execute.
- **`docs/android-wire-protocol.md:7`** still enumerates `SettingsBridge` as persistence for “(appearance mode, document font size, code-block wrapping)”. The generic bridge is unchanged (no wire constant change), but the doc’s description of what is persisted is stale now that theme keys/custom themes/motion keys use it.
- **Minor comment drift:** `src/sheet.rs:1–3` module doc still says the sheet is “one dialog layer for the outline, share, settings and library forms”, whereas README:162 and `src/library.rs:1955` add the theme-selector form. This is a concrete stale comment, lower severity than the docs above.

### H1b. Snapshot rationale (checked — no violation)

No golden PNGs were regenerated (`git diff --stat` shows only `tests/snapshots/theme/README.md` under snapshots). The new README bullet accurately states the 8 PNGs are unchanged and the 234/118 audit counts remain; no unmatched snapshot rationale finding.

### H2. Docs-claims claim is not literally executable (CODING_STANDARDS.md “Docs claims are executable”, lines 47–50)

`docs/amarkdown-audit.md:486` claims:

> “新测试不引用内部元素 key、私有状态或硬编码主题 hex（颜色断言全部来自 `StudyPalette` / 测试自定义主题的 palette token）”

and the design doc line 74 says “无硬编码 hex”. The new tests do **not** assert hex literals directly (all colour assertions are against `palette` fields), **but** they contain hardcoded hex literals in fixture builders:

- `tests/headless_theme_picker.rs:39–100` (`custom_theme`, `aurora_light`, `midnight_dark`): `"#a7b4c8"`, `"#5b6478"`, `"#2b3a55"`, `"#c3cde0"`, `"#06121f"`, `"#ffffff"`, `"#070c16"`, `"#15213a"`, `"#dbe4ff"`, `"#f6f8ff"`, `"#18213a"`, `"#1d4ed8"`, `"#0b1220"`, `"#111b2e"`, `"#e6edf7"`, `"#38bdf8"`.
- `tests/headless_theme_picker.rs:282–305` (`overflow_themes`): more hardcoded hex strings (`"#172033"`, `"#1d4ed8"`, `"#eef2f8"`, `"#38bdf8"`).
- `tests/settings_protocol.rs:180–195`: `test_hex("#101828")`, `test_hex("#38bdf8")`, `test_hex("#dbe4ff")`, `test_hex("#1d4ed8")`, `test_hex("#7c3aed")`.

If “硬编码主题 hex” means *no hardcoded hex tokens in colour assertions* (the parenthetical), the tests are clean and only the audit/design wording is too broad. If it means literally no hardcoded hex in new tests, the claim is false. Either reword the claim to “no hardcoded Study-theme hex in assertions” or derive the fixture colours from `StudyPalette`/named test tokens. This is a hard docs-claims mismatch as written.

## Headless-test / seam checks (no hard violation found)

- New acceptance tests live in `tests/headless_theme_picker.rs` and use `tests/common` (`TempRoot`, `launch_state_in` → `app_with_state`, deterministic pumping). They assert roles/accessible names/visible text/checked state/geometry/focus/keyboard/PNG-equivalent surface state, and read `MemorySettings` bytes; existing `tests/headless_settings.rs` uses the same seam and audit explicitly allows “真实磁盘或内存设置存储字节”.
- No new test references internal element `.key(...)` strings or private `State` fields. `card.path`/`element.path` scoping is element-tree access (allowed “element tree/geometry” and matches existing `dialog.path` usage in `headless_a11y.rs`).
- New supplementary tests in `tests/settings_protocol.rs` are all named in `docs/amarkdown-audit.md` §18:499, satisfying “supplementary protocol/audit unit tests allowed only when listed”.
- `tests/headless_a11y.rs` additions use public strings/roles/levels and check both themes; good.
- All new production UI copy is in `src/strings.rs` (`THEME`, `SETTINGS_THEME_HELP`, groups, preset names, check/entry glyphs); no new Chinese UI literal outside `strings.rs` (CJK in comments/fixtures is existing convention).

## Baseline smells (judgement calls — not hard violations)

### Duplicated Code

1. **Palette-token ordering duplicated in three places.**
   - `src/theme.rs:430–444`:
     ```rust
     fn palette_colors(palette: StudyPalette) -> [Color; 13] {
         [palette.canvas, palette.paper, palette.ink, palette.muted, palette.border,
          palette.accent, palette.accent_surface, palette.on_accent, ...]
     }
     ```
   - `src/library.rs:1806–1822`:
     ```rust
     fn theme_swatches(palette: theme::StudyPalette) -> [Color; 13] {
         [palette.canvas, palette.paper, palette.ink, ...]
     }
     ```
   - `tests/headless_theme_picker.rs:226–241` `palette_tokens` repeats the same 13 fields and names. A method on `StudyPalette` (or a shared token table) would remove the drift risk.

2. **Syntax-palette field list repeated five times in `src/theme.rs`.** `ThemeSyntaxPalette` fields (139–158), `from_kit` (161–183), `from_colors` (185–205), `colors` (207–228), `to_syntax_theme` (230–247), and `SYNTAX_FIELDS` (410–427) all repeat the same 17 names/order. The `colors[0..16]` positional mapping (e.g. `from_colors`: `keyword: colors[0], string: colors[1], ...`) is also brittle alongside the separate `SYNTAX_FIELDS` array.

3. **Headless test helpers copied from `tests/headless_settings.rs` and fixture helper duplicated across test files.** `tests/headless_theme_picker.rs:25–37` (`launch_with_store`), `:110–138` (`states_has`, `open_settings`, `open_picker`), `:158–224` (`assert_canvas_fill`, `assert_settings_palette`, `assert_library_palette`) closely duplicate existing helpers in `tests/headless_settings.rs`; `custom_theme` (`headless_theme_picker.rs:39–76`) is duplicated in concept by `tests/settings_protocol.rs:184–197` with different hardcoded hex. Moving shared launcher/assertion helpers into `tests/common/mod.rs` matches the standard’s “single seam” intent and avoids drift.

4. **Local `FailingStore` duplicates an existing file-level `FailingStore`.** `tests/settings_protocol.rs:114–123` already defines `struct FailingStore`; inside `set_theme_slot_persists_valid_choice_and_keeps_memory_on_write_failure` lines 352–362 define another `struct FailingStore` with the same `SettingsStore` impl. Reuse the module-level one.

5. **Dialog scaffold duplicated in `src/library.rs`.** `theme_selector_dialog` (`1890–1959`) repeats the header/scroll/body/`StudySheet::new` structure of `settings_dialog` (`1962–2068`) almost line-for-line (header row, heading level 2, round close button, scroll body, sheet height/on_close). A shared sheet helper would reduce this, though the duplication is modest.

### Primitive Obsession

- Theme slots are raw `String`s and preset IDs are raw `&str`: `src/settings.rs:216–221` (`light_theme: String`, `dark_theme: String`, `custom_themes: Vec<CustomTheme>`), `src/theme.rs:363` (`slot_accepts(slot_id: &str, ...)`) and `set_theme_slot(..., preset_id: &str, ...)` (313–333). Validity is enforced only at `AppSettings::load`/`set_theme_slot` call sites and JSON parsing; the public fields permit invalid combinations.
- `[Color; 13]` / `[Color; 17]` positional arrays with magic indices: `src/theme.rs:185–205`, `207–228`, `448–464` (`palette_from_colors`: `canvas: colors[0], paper: colors[1], ...`). This is the data-structure side of the repeated-list/shotgun-surgery risk above.
- `CustomTheme::new` (`src/theme.rs:299–313`) takes raw `id/name` and unvalidated `StudyPalette`/`ThemeSyntaxPalette`; `opaque_hex` (`466–469`) silently drops alpha (`color.hex()[..7]`), so a `CustomTheme` constructed with translucent colours is accepted in memory but changes on serialization. Parser (`parse_custom_theme`) validates opaque hex and ID/name rules; the public constructor bypasses them.

### Data Clumps

- `ThemePreset` (`src/theme.rs:255–266`) and `CustomTheme` (`289–295`) carry the exact same five fields (`id`, `name`, `category`, `palette`, `syntax`), and `CustomTheme::preset()` (`316–324`) copies all five field-by-field every time a custom card/resolve runs:
  ```rust
  pub struct ThemePreset { pub id: String, pub name: String, pub category: ThemeCategory,
      pub palette: StudyPalette, pub syntax: ThemeSyntaxPalette }
  pub struct CustomTheme { pub id: String, pub name: String, pub category: ThemeCategory,
      pub palette: StudyPalette, pub syntax: ThemeSyntaxPalette }
  ```
  Either make `CustomTheme` wrap/alias `ThemePreset` or share a common payload.

### Feature Envy / Message Chains

- `StudyTheme::resolve(settings: &AppSettings, ...)` (`src/theme.rs:740–752`) reaches into four `AppSettings` members (`effective_dark`, `slot_id`, `custom_themes`, `font_size`); meanwhile `AppSettings` (`src/settings.rs:239–248`, `313–333`) contains theme-slot validation logic calling back into `theme::slot_accepts` / `theme::study_id`. This creates a bidirectional `theme` ↔ `settings` module dependency and splits “what is a valid slot” across two modules.
- `src/library.rs:1929–1935` reaches through `s.settings` in the view:
  ```rust
  let selected = theme::resolve_preset(category, s.settings.slot_id(category), &s.settings.custom_themes);
  for (index, preset) in theme::presets_for_category(category, &s.settings.custom_themes)
  ```
  Selection/fallback resolution is model logic living in the library view; a `s.settings.selected_preset(category)` or theme helper would remove the chain and make the view thinner.

### Repeated Switches

- `ThemeCategory` mapping is re-matched across modules: `src/theme.rs:112–124` (`as_str`/`parse`), `125–135` (`study_id`), `270–283` (`ThemePreset::study` name), `src/settings.rs:303–307` (`slot_id`), `src/settings.rs:324–331` (two separate matches in `set_theme_slot`), and `src/library.rs:1925–1928` (group titles). For example `set_theme_slot`:
  ```rust
  match category {
      ThemeCategory::Light => self.light_theme = selected.to_owned(),
      ThemeCategory::Dark => self.dark_theme = selected.to_owned(),
  }
  let key = match category {
      ThemeCategory::Light => KEY_THEME_LIGHT,
      ThemeCategory::Dark => KEY_THEME_DARK,
  };
  ```
  Adding a category or a per-category key/name/label requires touching several switches. Not a hard violation (matches existing enum style), but a consolidation opportunity (`ThemeCategory::slot(&mut AppSettings)`, `storage_key`, etc.).

### Shotgun Surgery

- Adding a palette token means editing `StudyPalette` fields, `theme::palette_colors`, `theme::palette_from_colors`, `theme::PALETTE_FIELDS`, `library::theme_swatches`, and test `palette_tokens` (plus the card’s swatch strip implicitly). Adding a syntax kind means editing the five places in `ThemeSyntaxPalette`/`SYNTAX_FIELDS` listed above. This will be amplified by ticket 04’s 35 upstream themes; centralizing the token table now would reduce it.

### Divergent Change

- `src/theme.rs` now combines raw colour constants (`StudyPalette`), the preset catalog (`builtin_presets`/`resolve_preset`), the syntax palette, custom-theme JSON persistence/strict validation (`custom_themes_to_json`/`custom_themes_from_json`, 570–601), Rune Kit/Markdown mapping (`study_kit_for`), and `StudyTheme::resolve(&AppSettings, ...)`. Storage-schema changes, UI-copy changes, and rendering changes all land in one module. Not a hard violation, but the module has several independent reasons to change; splitting persistence/model resolution from rendering tokens may be worth considering before ticket 04.

### Speculative Generality / dead API

- `ThemeMotionSettings`, `ThemeMotionIntensity`, `MOTION_LARGE_FILE_BYTES`, `MOTION_LARGE_FILE_CHARS`, `MOTION_TYPING_PAUSE_SECONDS` and the `KEY_THEME_MOTION_*` keys (`src/settings.rs:133–184`, 208–234) are loaded/validated and tested, but have no production runtime/UI consumer or setter yet (only tests reference the new keys; README/audit say runtime/editor UI lands in later tickets). Ticket 03 explicitly requested the settings keys, so this is **ticket-sanctioned scope**, not an unrequested abstraction; still a classic speculative-generality smell until ticket 08 wires it up.
- `StudyTheme::for_theme` (`src/theme.rs:724–727`) and `StudyTheme::for_theme_with_font_size` (`729–738`) now have **no production callers** after `src/view.rs:120` switched to `StudyTheme::resolve`; their only callers are `tests/settings_protocol.rs:501,509`. They are effectively test-support/legacy public API kept for parity assertions; either keep deliberately as compatibility API or remove/mark as test helper so dead production surface does not accumulate.

### Middle Man (low concern)

- `src/app.rs:147–151`:
  ```rust
  pub fn set_theme_slot(&mut self, category: crate::theme::ThemeCategory, preset_id: &str) {
      let store = self.settings_store.as_ref();
      self.settings.set_theme_slot(category, preset_id, store);
  }
  ```
  is a one-line forwarder to `AppSettings::set_theme_slot`. It mirrors existing `State` setters (`set_wrap_code` etc.), so this is consistent existing architecture rather than a new defect.

### Mysterious Name / dead-confusing test code

- `tests/settings_protocol.rs:310–312`:
  ```rust
  let mut mismatched = custom_theme(STUDY_LIGHT_ID, "冒名", ThemeCategory::Light);
  mismatched.category = ThemeCategory::Light;
  ```
  `mismatched` is not mismatched, and the second line is a no-op self-assignment; the test comment says “Built-in slot IDs are valid only in their matching category and never resolved as custom”, but the fixture is rejected by the built-in-ID reservation rule (`valid_custom_id`), not by a category mismatch. Rename/remove the dead assignment or construct the intended wrong-category case.
- `src/library.rs:1806` `theme_swatches` actually returns a 13-colour array, not swatch elements; a name like `palette_tokens`/`swatch_colors` would match its behavior.

### Refused Bequest

- No inheritance/trait-refusal smell observed in this diff.

## Test-coverage / assertion-strength gaps (concrete)

1. **`assert_theme_card` doesn’t prove 13 swatch elements, only colour presence.** `tests/headless_theme_picker.rs:244–280` loops `palette_tokens(&preset.palette)` and asserts `inside.iter().any(|element| element.fill == color)` per token. For custom fixtures, `palette.accent_surface = palette.paper` (`tests/headless_theme_picker.rs:63`), so a single paper swatch satisfies both the `paper` and `accent_surface` checks; a missing/duplicated/mis-ordered swatch would still pass. Audit §18:491/496 describes “13 色板缩略” as covered; asserting the count of 13 swatch elements/geometry or distinct token mapping would make that claim executable. Default Study palettes are more distinct, so this is mainly a custom-theme assertion gap.
2. **Custom-theme propagation is asserted only on library/preview/editor/slash palette/settings.** `custom_theme_slot_applies_to_library_preview_editor_and_slash_palette` (`tests/headless_theme_picker.rs:904–949`) does not assert the theme selector sheet’s own chrome, outline/share sheets, or reading mode with a custom palette, while README claims “every surface reads that same theme”. Existing Study-theme tests cover those surfaces; a custom-palette assertion on selector/outline would close the gap.
3. **Surface state-transition gaps:** no test covers `close_settings`/`clear_for_screen_change` clearing an already-open theme selector, or `open_theme_selector` being a no-op when settings is not open / outside library (`src/surface.rs:190–199`). UI flow makes these hard to reach directly, so a listed supplementary unit test would be the place if required.
4. **Strict custom-theme JSON validation branches not exercised:** `tests/settings_protocol.rs:369–449` covers version/unknown root/missing palette/syntax/builtin ID/empty name/bad category/bad hex/duplicate ID, but not `valid_custom_id`/`valid_custom_name` whitespace/control/length bounds (`src/theme.rs:511–525`), 8-digit/uppercase hex edge cases, extra keys inside `palette`/`syntax`, non-string/non-object entries, or a collection with one valid + one invalid theme at the `AppSettings::load` layer (parser unit rejection is covered separately). The audit claims strict field validation; adding a few table rows would cover the code branches.
5. **Theme motion write path:** only load/default/parse is tested because no production setter exists yet; this is intentionally deferred to ticket 08, not a ticket-03 failure, but note the audit’s “写入失败保留内存状态” statement applies to theme slots only, not motion/custom collection writes.

## Verified-clean checklist items

- **337 test count** matches README/audit/qa-process; new `headless_theme_picker.rs` has 7 tests and new `settings_protocol.rs` tests are 5, all named in `docs/amarkdown-audit.md` §18:499.
- **No new zh-CN literals outside `src/strings.rs`** in production code (diff scan; CJK in test fixtures/comments is existing convention).
- **No golden PNGs regenerated**; snapshot README addition is accurate and no snapshot-rationale violation.
- **No bug-fix regression-test requirement** triggered (feature ticket).
- **Wire constants/Kotlin** unchanged; generic `SettingsBridge` supports new keys, so no missing cross-language code change (only the stale prose in `docs/android-wire-protocol.md:7` noted in H1).
- **Accessibility roles/labels** added for the new entry (button + label/help), cards (radio + label/checked), headings (level 2/3), and close button; `assert_a11y_clean` covers both themes.
- **Headless seam discipline** generally followed; no internal key/private-state assertion in new headless tests (path-prefix element-tree checks match existing accepted pattern).
