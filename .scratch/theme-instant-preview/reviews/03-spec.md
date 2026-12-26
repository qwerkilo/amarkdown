# Spec-axis review — Ticket 03 (theme model, theme slots, theme picker)

- Repo: `/mnt/sdcard/Download/amarkdown`
- Fixed point: `2a9f66c`
- Reviewed commit: `6ead397` (merged as `30c7f7c`; branch `ticket/03-theme-model-slots-picker`)
- Review mode: read-only (no repo files modified or committed)
- Spec sources: `.scratch/theme-instant-preview/issues/03-theme-model-slots-picker.md`, `.scratch/theme-instant-preview/spec.md`, `docs/amarkdown-theme-instant-preview-design.md`, `GLOSSARY.md`

## Verdict

**No blocking functional defects found for ticket 03's Spec acceptance criteria.** The theme preset/slot model, resolution, settings fallback/write-failure behavior, picker UI, focus/keyboard/a11y, geometry and tests are implemented and pass. The only verified issues are **documentation-sync partials** (wire-protocol settings key list and Android manual checklist were not updated) plus a couple of low-severity audit/model-clarity gaps. Early `CustomTheme`/versioned-collection work is mostly a justified foundation for tickets 06/07 rather than stray scope, with one forward-compatibility note.

## Tests run

1. `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t03 CARGO_BUILD_JOBS=5 cargo test --offline --test headless_theme_picker --test settings_protocol`
   - Result: **17 passed** (7 `headless_theme_picker` + 10 `settings_protocol` incl. 5 new).
2. Supplementary suites:
   `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t03 CARGO_BUILD_JOBS=5 cargo test --offline --test headless_settings --test headless_a11y --test headless_theme --test offline_audit --test zh_cn_strings_audit`
   - Result: **48 passed** across all 5 suites (includes 8 unchanged Study golden PNGs and 234/118 contrast audit).

## Findings

### (a) Requirements missing or partial

#### S1 — Minor (docs sync): wire protocol document and Kotlin bridge comment still list only the old settings keys

Ticket 03 line 14 asks: “同步必要的设置/主题协议与审计说明”. Spec line 158: “同步更新 README、设计文档、上游对齐、审计、**wire 协议**、Android 手动验证清单、GLOSSARY 与 snapshot README”.

Verified:
- `docs/android-wire-protocol.md:78-80` still says: “Settings keys/values are owned by `src/settings.rs` (`appearance=system|light|dark`, `font_size=standard|large|extra_large`, `wrap_code=true|false`)”, omitting the eight new keys from `src/settings.rs:15-22` (`theme_light`, `theme_dark`, `custom_themes`, `theme_motion_intensity`, and the four `theme_motion_*` booleans).
- `docs/android-wire-protocol.md:7` and `android/src/dev/amarkdown/SettingsBridge.kt:10-12` still describe persisted settings as only appearance/font/wrapping.

The JNI ABI itself did not change (generic key/value store), so this is documentation-only, but it is stale documentation of the settings protocol contract.

#### S2 — Minor (docs sync): Android manual checklist lacks ticket-03 theme picker/slot/key verification

Spec line 158 requires syncing the Android manual verification checklist and keeping device items **UNVERIFIED**; ticket line 14 requires settings/theme protocol + audit sync.

Verified:
- `docs/android-saf-manual-verification.md:225-236`, `258-259` still covers only P4 appearance/font/wrap in Settings, and line 258-259 lists only `appearance`/`font_size`/`wrap_code` in `amarkdown_settings.xml`.
- There is no checklist item for the new 「主题」 entry, grouped picker, 390×844/360×640 + soft-keyboard picker geometry, theme-slot persistence (`theme_light`/`theme_dark`), or the new custom/motion keys; section 7 (`:128-130`) only covers appearance mode following system theme.
- `docs/amarkdown-audit.md:488` says real-device SharedPreferences persistence “沿用手动清单”, but the manual checklist does not mention the new keys/theme flow.

Low severity, but it leaves the device-unverified surface for ticket 03 undocumented.

#### S3 — Minor (overall spec model partial, deferred to later tickets): `ThemePreset` has no optional featured motion descriptor

Spec line 109: “引入 `ThemeCategory`（Light / Dark）与 `ThemePreset`：稳定 ID、显示名称、类别、13 个 StudyPalette 语义色、完整语法高亮色组，**以及可选的 featured 动效描述**。”

Verified: `src/theme.rs:253-266` defines `ThemePreset { id, name, category, palette, syntax }` with no motion description field. This does not break ticket 03 (ticket 03 says “先用书房浅色与书房深色两个类别 preset 跑通”, and motion runtime is tickets 08/09, blocked on ticket 04), but tickets 04/08 will need to extend the shared `ThemePreset` model rather than having the spec's full model in place now. Treat as deferred-by-ownership, not a ticket-03 failure.

#### S4 — Low (audit wording / validation boundary): “重名” is claimed rejected, but the parser only rejects duplicate IDs

`docs/amarkdown-audit.md:487` and `:499` say the custom-theme collection parser rejects “重名” (duplicate names). Verified implementation:
- `src/theme.rs:594-595` rejects only duplicate `theme.id` (`existing.id == theme.id`).
- `src/theme.rs:584-600` does not check duplicate display `name` values within a category.
- Spec user story 24 / design line 37 require unique display names per category, and ticket 06 line 8 assigns duplicate-name validation to the editor. So duplicate-name enforcement may legitimately belong to ticket 06, but then the audit claim “拒绝重名” is inaccurate; if it means duplicate IDs, it should say “重复 ID”.
- Consequence if duplicate-name data is seeded: the picker can render two same-category cards with identical accessible names, making role/name lookup and screen-reader identification ambiguous.

#### S5 — Nuance (not a defect): write-failure retention is exercised for theme slots only

Ticket line 10 says settings gains theme slots, custom-theme collection and motion keys, and “写入失败保留内存状态”. In this diff:
- `AppSettings::set_theme_slot` (`src/settings.rs:313-333`) writes + retains memory on failure; tested in `tests/settings_protocol.rs` and `tests/headless_theme_picker.rs`.
- `custom_themes` and `theme_motion` have load/parse/default/serialize helpers (`src/theme.rs:570-600`, `src/settings.rs:102-197`) but no `SettingsStore` write/apply path yet; that is explicitly deferred to tickets 06 (editor save/delete) and 08 (motion controls) in `docs/amarkdown-audit.md:501`.
This is consistent with ticket 03's scope, but means the ticket's general write-failure sentence is only end-to-end verified for theme slots in this commit.

### (b) Scope creep in the diff

Early custom-theme model, versioned collection JSON, strict validation and motion-settings constants were added ahead of tickets 06/07/08:

- `src/theme.rs:287-599`: `CustomTheme`, `ThemeSyntaxPalette` (17 colors), opaque `#rrggbb` parsing, strict exact-key objects, ID/name length/charset checks (`valid_custom_id` at `:511-517`, `valid_custom_name` at `:519-525`), duplicate-ID/built-in-ID rejection, versioned collection JSON (`custom_themes_to_json`/`custom_themes_from_json` at `:570-600`).
- `src/settings.rs:102-197`: `ThemeMotionIntensity`, `ThemeMotionSettings`, large-file 64 KiB / 30,000-char and 1.5 s constants, per-field fallback loading.
- `src/library.rs:1924-1947` and tests: picker lists custom themes by category and tests a selected custom slot across library/preview/editor/slash/settings.

Assessment: **mostly appropriate, not harmful scope creep.**
- Ticket line 10 explicitly asks for a custom-theme collection key plus invalid/deleted custom-theme fallback; spec line 118 explicitly says “自定义主题集合（版本化 JSON 持久化）”; spec line 109 says built-in and custom presets share the same model. A `CustomTheme` -> `ThemePreset` conversion (`src/theme.rs:315-324`) and collection persistence are therefore a reasonable foundation.
- Motion keys/defaults are required by ticket line 10; only the threshold constants (`src/settings.rs:133-137`) are pulled forward from ticket 08.
- **Overlap/divergence risk to reconcile in tickets 06/07:** ticket 07 (`.scratch/.../07-theme-json-file-bridge.md:3`) owns the versioned **single-theme file schema**, strict whole-file validation, 64 KiB size limit, and duplicate-name/copy-suffix import logic. Current collection JSON uses an envelope `{version, themes: [...]}` with no size cap and no display-name uniqueness; ticket 06 owns duplicate-name validation. Keep `parse_custom_theme`/serialization reusable, but avoid implementing two divergent validation/name-uniqueness rules. Also current built-in ID reservation (`src/theme.rs:516` via `builtin_preset`) only covers the two Study IDs until ticket 04 adds 35 built-ins; a forward note for ticket 04/06 is to reserve a custom ID prefix or reserve the full built-in ID set before user custom themes can be created (currently no user path to create them, so this is not a live bug).
- Minor: the picker's custom-theme listing and cross-surface custom-slot test go beyond “先用书房明暗跑通”, but they directly exercise the required fallback/slot model and “所有既有界面继续消费同一每帧主题”; acceptable.

### (c) Implemented requirements that look wrong

**None verified.** Code reasoning and running tests confirm the following AC mappings:

| Ticket acceptance item | Result | Evidence (current tree) |
| --- | --- | --- |
| `ThemePreset`/`ThemeCategory` model; `StudyTheme` resolves by effective slot/appearance/font; all existing UI consumes one per-frame theme | Pass (with S3 deferred model field) | `src/theme.rs:103-127,253-392,740-778`; `src/view.rs:119-128` resolves once and passes `&StudyTheme` to library/preview/editor/settings/share/outline/palette. No production caller remains on `StudyTheme::for_theme*` (only tests use them). |
| Settings store/AppSettings add light slot, dark slot, custom collection, motion keys; per-field fallback; write failure keeps memory | Pass | `src/settings.rs:15-22,207-295,302-333`; `KEY_*` load in `AppSettings::load` at `:253-294`; `load_theme_slot` `:239-248`; tests `settings_protocol.rs:215-360` + headless write-failure test. Motion/custom writes deferred (S5). |
| Follow-system resolves both slots; fixed light/dark uses matching slot; picker groups category-only lists | Pass | `StudyTheme::resolve` uses `settings.effective_dark(system_dark)` (`theme.rs:740-752`); `presets_for_category` filters category (`theme.rs:345-360`); `library.rs:1924-1947`; headless tests cover system/fixed/deferred/immediate. |
| Settings 「主题」 entry opens independent `StudySheet`; cards show name, palette swatch, check; click writes slot, immediate vs deferred redraw, closes to settings with focus return; 390×844 and 360×640 unclipped | Pass | Entry `library.rs:1775-1804`, picker `library.rs:1890-1960`, card `:1824-1876`, `src/surface.rs:182-205`, `StudySheet` focus return/safe/keyboard sizing `src/sheet.rs:98-143`; headless tests (including 12-theme overflow, 390×844/360×640 with 300/240 keyboard inset, swipe scroll to last card, focus return after Escape/close/scrim/card selection). |
| Keyboard/a11y roles and names correct; deleted/invalid custom or missing theme falls back to Study category | Pass | Cards `role=radio`, label, `checked`, focusable, `press_on_return`; headings/dialog roles in `library.rs:1890-1960`; a11y audit in `tests/headless_a11y.rs:1261-1296`; fallback `theme.rs:362-392` + `settings.rs:239-248,313-333`; headless `invalid_missing_and_removed_theme_slots_fall_back_to_study` and protocol tests. |
| Single headless seam acceptance covers defaults, mode switching, slot isolation, persistence, fallback, write failure, focus, geometry; supplementary protocol/audit docs synced | Pass (docs partial S1/S2/S4) | 7 new tests in `tests/headless_theme_picker.rs` using `tests/common` headless seam and role/name/geometry/focus/store observations; 5 new tests in `tests/settings_protocol.rs`; audit §18 exists; 8 Study goldens unchanged and 234/118 audit unchanged. |
| Keep existing 8 Study default baselines unchanged | Pass | `headless_theme.rs::theme_snapshot_baselines_match_png_and_tree` passed without regeneration; no snapshot PNG diffs in `6ead397`. |

## Other verified observations (not defects)

- `StudyTheme::for_preset` preserves the old Study token mapping exactly: `study_kit_for` is the extracted old `study_kit` body (`src/theme.rs:602-683`); default Study `StudyTheme::resolve` matches legacy palette/syntax/editor metrics (tested `tests/settings_protocol.rs:498-511`).
- Syntax color behavior for Study light/dark is unchanged because both Study presets capture `study_kit(true)` syntax colors (`theme.rs:281-282`), matching prior `SyntaxTheme::from_kit(&study_kit(true))`.
- `AppSettings::load` validates both slots independently; corrupt custom collection falls back to empty then slot fallback to Study (`theme.rs:584-600`, `settings.rs:270-284`), matching ticket's “空集合” fallback wording.
- Picker closes only the selector and preserves settings under Escape/scrim/close/card actions; screen change / closing settings clears selector state (`surface.rs:100-146,189-205`).
- No CJK app copy was added outside `src/strings.rs` (new copy at `strings.rs:307-318`); `zh_cn_strings_audit` and `offline_audit` passed.
- Potential keyboard-entry focus behavior (after pressing Enter on 「主题」, tests explicitly call `focus_by_role` on a card rather than relying on Tab traversal into the sheet) was not verified as a bug; it matches the existing settings-sheet test convention and Rune `Dialog` focus-return handling. Not counted as a finding.

## Suggested follow-ups (all non-blocking)

1. Update `docs/android-wire-protocol.md` line 7 / 78-83 and `SettingsBridge.kt` KDoc to include the new `theme_light`, `theme_dark`, `custom_themes`, and `theme_motion_*` settings keys/values.
2. Add an Android manual checklist item (UNVERIFIED) for the theme selector, keyboard/touch/focus, 390×844/360×640 geometry, and SharedPreferences round-trip of `theme_light`/`theme_dark` (and new keys), including failure behavior.
3. Clarify `docs/amarkdown-audit.md` “重名” wording (duplicate ID vs duplicate display name) and decide whether collection load-time validation should reject duplicate display names per category or leave that to ticket 06.
4. When ticket 04/08 extend `ThemePreset`, add the optional featured motion descriptor; when tickets 06/07 add editor/file import, reconcile validation/schema with the existing collection parser and reserve built-in/custom ID namespaces.
