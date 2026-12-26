# Standards-axis review — ticket 04 (`7bfbaed`)

- Repository: `/mnt/sdcard/Download/amarkdown`
- Fixed point: `c1c12c9`
- Reviewed implementation: `7bfbaed` (`feat(theme): add 35 upstream static themes and all-theme audits (ticket 04)`)
- Merge on `main`: `2ff0ab4` (`git diff 7bfbaed..2ff0ab4` is empty; same tree)
- Diff scope: 18 files, +2093/-246; branch `ticket/04-upstream-builtin-themes`
- Review mode: read-only (no repo files changed; `git status --short` empty). I did not execute the Rust test suite; test-count claims were verified statically by `#[test]` enumeration and named-symbol lookup.

## 1. Summary

**Hard findings (documented-standard violations)**

1. **`docs/research/upstream-theme-palettes.md` overstates what the named contrast test asserts (rule A5 / 37 presets).** The report defines A5 as `border` vs `paper`/`canvas`/`accent_surface` ≥ 1.2 and says “上述阈值在 `tests/headless_theme.rs` 的全部 37 个内置 preset … 上由 `contrast_audit_meets_documented_thresholds_for_all_builtin_themes` 断言”. The test only asserts `border` on `paper`. Three stated checks are not asserted, and for the two Study presets they would fail: `study-light` border `#dde4dc` vs canvas `#edf0eb` = **1.127**, vs accent_surface `#e1eee7` = **1.085**; `study-dark` border `#22312a` vs accent_surface `#173329` = **1.001**. This violates `CODING_STANDARDS.md` “Docs claims are executable. Every audit/README sentence claiming a behaviour is ‘tested’, ‘covered’, or ‘unchanged’ must name a concrete test in the same diff whose assertions actually prove it”.
   - `docs/research/upstream-theme-palettes.md:103` (A5 definition), `:110-112` (claim), `:114`
   - `tests/headless_theme.rs:2141-2146` (only `border on paper` asserted)

2. **Prism source provenance is internally contradictory and contradicts the pinned snapshot / audit claim.** The report says `prismjs/<id>.theme.css` has 31 files and parenthetically “`light` 对应 `packages/muya/src/assets/styles/prismjs/light.theme.css`”, then immediately says “`light`、`pine-ink`、`violet-diary`、`material-dark` 无对应 prismjs 文件，使用下文fallback”. The pinned snapshot directory actually contains 31 files in `prismjs/`, none named `light.theme.css`; the four themes named as fallback are exactly the four excluded from those 31. `docs/amarkdown-audit.md:522` repeats the same contradictory parenthetical. This is a documentation-accuracy violation of `CODING_STANDARDS.md` docs rules (and “Keep cross-surface docs in sync”); impact is low functionally but it is a factual claim about the extraction source, not a judgement call.
   - `docs/research/upstream-theme-palettes.md:16-18` (also typo `使用下文fallback`)
   - `docs/amarkdown-audit.md:522`
   - Actual snapshot: 31 `prismjs/*.theme.css` entries; no `light`, `pine-ink`, `violet-diary`, `material-dark`

**Everything else checked is either clean or a non-blocking judgement call** (see §3–§5). In particular:

- Static test count is exactly **341** (303 integration `#[test]` + 38 lib unit `#[test]`), matching README/audit/qa-process/design/upstream-alignment. All named new/changed tests exist.
- 388-deviation table is mechanically consistent with code: 388 `<br>` entries over 34 themes (+ `violet-diary` “无”), every `to` hex equals the corresponding value in `src/theme_builtin.rs`; 35×30 = 1050 hex literals, all lowercase opaque `#rrggbb`.
- No snapshot PNG changed; snapshot README rationale explains no regeneration; 8 Study PNGs remain byte-identical in git.
- No hardcoded expected hex, internal element keys, or private state added to new tests; zh-CN display names are in `src/strings.rs`.
- Direct `State::set_appearance_mode`/`set_theme_slot` setup and `tests/settings_protocol.rs` direct APIs are **acceptable setup / listed supplemental tests**, not seam violations (details in §4).

## 2. Verified checks (evidence)

| Check | Result |
|---|---|
| `git log c1c12c9..7bfbaed --oneline` | single commit `7bfbaed`; `2ff0ab4` merge tree identical |
| Test count | 303 integration `#[test]` + 38 in `src/**` = **341** |
| New test files/functions | `tests/headless_theme.rs` 18 tests (+2 new, 1 renamed); `tests/headless_theme_picker.rs` 8 (+1); `tests/settings_protocol.rs` 11 (+1); all audit-named symbols exist |
| Current-count docs | README 341; audit §21/header 341; qa-process 341; design 341; upstream alignment 341 | all current counts agree; remaining `337` occurrences are explicitly historical snapshots or design-history sections |
| Old test name | no remaining reference to `contrast_audit_meets_documented_thresholds_in_both_themes` |
| Deviation table | 388 entries, 34 themes, `violet-diary` none; all final values match `src/theme_builtin.rs`; no no-op deviations |
| Builtin specs | 35 specs = 11 Light + 24 Dark, order matches docs/audit; 13 palette + 17 syntax per spec; all 1050 hex valid lowercase `#rrggbb` |
| Display names | all 37 theme strings in `src/strings.rs`; each constant referenced (≥2 occurrences); no CJK in `src/theme_builtin.rs`; new src diff has no CJK outside `strings.rs` |
| Snapshot PNGs | no PNG paths in `git diff --name-only`; only `tests/snapshots/theme/README.md` changed |
| New test hygiene | `git diff -- tests/` added lines containing `#rrggbb`: none; internal key usage added: none (only moved `common` diagnostic `.key`); no `by_key` added |
| Supplemental pure tests | `builtin_presets_resolve_kit_and_syntax_tokens_from_their_palette` and `builtin_catalog_has_37_presets_ordered_by_category_and_reserves_all_ids` are explicitly listed as “列入本审计” in `docs/amarkdown-audit.md:525,527` |
| Seam | new acceptance test uses `tests/common` `TempRoot` + `launch_state_with_clipboard` (wraps `app_with_state`) and deterministic pumping; `settings_protocol` new test is listed supplemental protocol test |

## 3. Hard / documented-standard violations (detail)

### H1 — A5 threshold claim vs `contrast_audit_meets_documented_thresholds_for_all_builtin_themes`

**File:** `docs/research/upstream-theme-palettes.md:103,110-112`

```md
- **A5 `border`**：相对 `paper`/`canvas`/`accent_surface` ≥ 1.2
...
上述阈值在 `tests/headless_theme.rs` 的全部 37 个内置 preset（37 = 书房浅/深 + 35 上游）上由
`contrast_audit_meets_documented_thresholds_for_all_builtin_themes` 断言；...
```

**File:** `tests/headless_theme.rs:2141-2146`

```rust
assert_contrast(
    &format!("{theme_name} border on paper"),
    p.border,
    p.paper,
    1.2,
);
```

- The named test's only border assertion is `border` vs `paper`; it never checks `border` vs `canvas` or `accent_surface`. All other A1–A4/A6–A9/S1 surfaces are asserted correctly (`headless_theme.rs:2117-2199`). So the sentence “上述阈值…断言” is false for the `paper/canvas/accent_surface` part of A5.
- Computed WCAG ratios for the two Study presets that are part of the claimed 37:
  - `study-light`: border `#dde4dc` vs canvas `#edf0eb` = **1.127** (< 1.2), vs accent_surface `#e1eee7` = **1.085** (< 1.2).
  - `study-dark`: border `#22312a` vs accent_surface `#173329` = **1.001** (< 1.2).
  - All 35 upstream presets do clear 1.2 on those surfaces, but the test doesn't assert them there.
- Fix either: (a) state A5 as `paper` only for the 37-preset assertion and distinguish the upstream extraction rule; or (b) add assertions for the upstream/canvas/accent_surface cases and explicitly document Study exemptions. Whichever is chosen, the research report and audit wording must match `tests/headless_theme.rs` exactly.
- Citation: `CODING_STANDARDS.md` — **Docs claims are executable**; **Keep cross-surface docs in sync**.

### H2 — Prism source count/path contradiction

**Files:** `docs/research/upstream-theme-palettes.md:16-18`, `docs/amarkdown-audit.md:522`

```md
- Prism 语法高亮：`packages/desktop/src/renderer/src/assets/themes/prismjs/<id>.theme.css`
  （31 套；`light` 对应 `packages/muya/src/assets/styles/prismjs/light.theme.css`）。
  `light`、`pine-ink`、`violet-diary`、`material-dark` 无对应 prismjs 文件，使用下文fallback。
```

- Contradiction: `light` cannot both “correspond to muya prismjs” and “have no corresponding prismjs file”; the 31-file directory excludes `light` (and includes only 31 of 35 themes, leaving exactly the four listed fallback themes). The audit repeats “31 个 `prismjs/<id>.theme.css`（`light` 为 muya prismjs）” alongside the list of four fallback themes.
- Also fix the missing space typo `下文fallback` → `下文 fallback`.
- This is a **documentation accuracy** issue (not a test-coverage gap), but the provenance table is part of the ticket's deliverable and the audit claims are executable documentation.

## 4. Seam review — `headless_theme.rs` and `settings_protocol.rs` (resolved: acceptable)

`CODING_STANDARDS.md` requires new acceptance tests to go through `tests/common/mod.rs` launchers and observable assertions, and allows supplementary protocol/audit unit tests only when listed in `docs/amarkdown-audit.md`.

- **`tests/headless_theme.rs::all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit` — acceptable setup, not a seam violation.**
  - Uses `TempRoot` (`:694`) and `launch_state_with_clipboard(State::new(root.path()), …)` (`:698`), which is `tests/common/mod.rs:108-118` and wraps `app_with_state(...).headless_runtime(...)` (common launcher seam).
  - The direct calls in `apply_builtin_preset` (`headless_theme.rs:677-690`) are `state.set_appearance_mode(mode)` / `state.set_theme_slot(category, &id)` — public `State` app APIs (`src/app.rs:130,149`) also used by production UI (`src/library.rs:1866,1976-1990`). They are preconditions for the 37-preset matrix; assertions are on observable element roles, accessible names/states, geometry, element token colors, and raw element tree (`assert_a11y_clean`, `assert_elements_use_palette`, `find_by_role`, geometry helpers). No private fields, no internal keys, no state-value assertions.
  - The audit explicitly documents this split (`docs/amarkdown-audit.md:526`): the matrix switches presets through public state APIs while real card click/keyboard selection is covered separately in `headless_theme_picker.rs`. Consistent with existing `rt.set_system_dark(true)` setup used throughout this suite.
- **`tests/settings_protocol.rs::builtin_catalog_has_37_presets_ordered_by_category_and_reserves_all_ids` — acceptable.**
  - Pure protocol/model assertions using public `theme` APIs; explicitly listed as a supplemental pure protocol test in `docs/amarkdown-audit.md:527`. The standard permits supplementary protocol/audit unit tests only when listed; it is listed.
- **`tests/headless_theme.rs::builtin_presets_resolve_kit_and_syntax_tokens_from_their_palette` — acceptable.**
  - Pure token test on public `StudyTheme::for_preset`/preset fields; explicitly listed as “补充纯令牌测试，列入本审计” at `docs/amarkdown-audit.md:525`. No hardcoded expected hex.
- **No internal element key/private state/hardcoded theme hex in new tests**
  - `git diff -- tests/` added lines contain no hex literals.
  - New tests use roles/names/rect geometry/a11y state (`a11y_card_checked`, `accessible_name_of`), not keys. The only added `.key` occurrence is in moved `tests/common/mod.rs` diagnostic formatting (`assert_a11y_clean`), inherited code, not an assertion.
  - Fixture Chinese literals (`晨雾`, `星河`, `山间小记.md`, etc.) are test document/theme fixture data, consistent with existing integration tests; production UI copy remains in `src/strings.rs`.

## 5. Per-file / hunk findings

Legend: **H** = hard/documented-standard violation; **J** = judgement call / baseline smell (non-blocking); **OK** = no issue.

| File / hunk | Verdict | Notes / findings |
|---|---|---|
| `README.md` | OK (minor J) | Catalog/theme status/layout/341 count synced with code. Minor precision: line 147 says “all 35 upstream IDs are reserved against custom IDs”; audit correctly says all 37 built-in IDs (35 upstream + 2 Study) are reserved. Not false (subset), but “all 37 built-in IDs” would match code/audit. |
| `docs/amarkdown-audit.md` | **H2** + J | §21 counts, 388 numbers, tests list, surface matrix and 341 count match code; supplemental tests listed. H2: line 522 repeats contradictory “`light` 为 muya prismjs” with four fallback themes. J: line 527 says “每个内置槽只接受同类别…” for the named test, whose loop at `tests/settings_protocol.rs:794` explicitly filters out `STUDY_LIGHT_ID`; existing `app_settings_loads...` covers study-light cross-category via load fallback, but this named test skips one ID. |
| `docs/amarkdown-design.md` | OK | 37 preset/count/acceptance summary synced; 341 current count agrees. |
| `docs/amarkdown-theme-instant-preview-design.md` | OK | Risk count updated to 341 and golden/audit note accurate. Lines 24/61 describe pre-feature baseline facts (“当前只有…”) as design motivation/verified-at-design-time context; not presented as current runtime claims after ticket 04. |
| `docs/amarkdown-upstream-alignment.md` | OK | Ticket 03 section marked snapshot; ticket 04 section lists 37 catalog, mapping, 388 deviations, tests, 341; accurate. |
| `docs/qa-process.md` | OK | All current counts updated to 341; matrix/gates/scenarios/checklist consistent; no 337 current leftovers. |
| `docs/research/README.md` | OK | Index entry describes pinned 35-theme palette/syntax mapping and deviation table; accurate. |
| `docs/research/upstream-theme-palettes.md` | **H1, H2** | New report; 388-entry table mechanically matches all 1050 colors; A5/test claim false as detailed in H1; prism 31-file/light path contradiction and `下文fallback` typo in H2. Also notes snapshots exist only in `/tmp/opencode/...` — acceptable as research provenance (commit hash pinned), but ephemeral path should be treated as non-reproducible local note. |
| `src/lib.rs` | OK | Private `mod theme_builtin;` only. |
| `src/strings.rs` | OK | 35 new public constants; all used; Chinese and English upstream names centralized here; no CJK in `theme_builtin.rs`. |
| `src/theme.rs` | OK + J | Catalog ordering, lookup and category filtering correct; `from_colors` visibility is minimal `pub(crate)`; no dead API. J: `upstream_presets()` returns newly cloned `Vec<ThemePreset>` (`theme_builtin.rs:541-543`) and `builtin_presets()` (`theme.rs:367-383`) then clones the 11 light presets again while moving the dark remainder; `presets_for_category()` calls `builtin_presets()` twice per draw (`library.rs:1916` loop over both categories) and constructs Study presets each call. Avoidable per-frame copying/allocations; not a correctness issue, could return `&'static [ThemePreset]` or iterate `PRESETS` directly. |
| `src/theme_builtin.rs` | OK + J | 35 specs × (13 palette + 17 syntax) = 1050 valid lowercase opaque hex; IDs/categories/order match docs; all fields/functions used; `c()`/`preset()` consistent style. J: positional `[&str;13]`/`[&str;17]` tables rely on implicit field order (documented in research report and covered by resolution tests); acceptable data-table tradeoff. `upstream_preset` linear search+clone on each lookup is fine for 35 entries but contributes to the per-frame cloning note above. |
| `tests/common/mod.rs` | OK | Moves `accessible_name_of`/`assert_a11y_clean` into shared common (good de-duplication); callers compile; `.key` only for error diagnostics, not assertions; no dead helper. |
| `tests/headless_a11y.rs` | OK + J | Removes 128-line local duplicate and reuses common helper; extends selector audit to all 37 cards in both themes (matches audit claim). J (Middle Man): `fn name_of` (`:37-39`) is now a one-line wrapper forwarding to `accessible_name_of`; call the common helper directly or keep only if an alias is intentional. |
| `tests/headless_theme.rs` | OK seam / J duplicate | New test matrix is clean on seam/hex/key; H1 is primarily docs claim (this file's assertion is only paper; fix either doc or this test). J Duplicated Code: new `assert_canvas_fill` (`:594-613`) duplicates `tests/headless_theme_picker.rs:220-239`; new `palette_rgb_tokens` (`:640-646`) overlaps picker `palette_tokens` (`:288-305`); library token checks inline (`:705-717`) duplicate picker `assert_library_palette` (`:262-286`). J Duplicated Code: the 17-kind `[Syntax::Keyword, …]` list is repeated verbatim in `contrast_audit...` (`:2095-2113`) and `builtin_presets_resolve...` (`:2236-2254`), and the 12-token kit table (`:2217-2230`) overlaps the existing 35-token `study_kit_tokens_follow_the_study_palette_in_both_themes` table (`:2040-2074`). Consider shared list/helper. J assertion looseness: `assert_selector_elements_use_builtin_tokens` (`:656-668`) allows the union of all 37 palettes for the whole element tree while the selector is open; audit says allowance is for “选择器内各卡片缩略”, but it cannot distinguish chrome from swatches. Selector fill/heading/checked are separately asserted, so low risk. |
| `tests/headless_theme_picker.rs` | OK + J | 8 tests; default 37 cards/order/counts, upstream light immediate/dark deferred, unknown/removed fallback, overflow 37+10=47 cards at 390×844 and 360×640 with keyboard insets all match audit. J Duplicated Code: new `drag_picker` (`:152-174`) re-implements the touch gesture already in `tests/common/mod.rs:606-623` `swipe` (intentional slower/no-momentum variant, but could be parameterized/shared); `reveal_picker_card` (`:175-212`) uses unexplained magic offsets `64.0`, `14.0`, `100.0`, loop `0..80` (style/readability nit). No new hex/key; existing fixture hex unchanged. |
| `tests/settings_protocol.rs` | OK + J | New pure protocol test is listed in audit; checks 37 order/names/categories/unique IDs/presets_for_category custom-after-builtins/reserved IDs/fallback; no seam violation. J: `UPSTREAM_THEMES` (`:585-657`) duplicates production catalog data as test oracle (normally acceptable independence, but maintenance/name-sync risk); cross-category loop filter excludes `STUDY_LIGHT_ID` (`:794`) contrary to audit's “每个内置槽” wording (existing `app_settings_loads...` covers study-light cross-category load fallback, but `slot_accepts` check is skipped for it). |
| `tests/snapshots/theme/README.md` | OK + J | Accurately states 8 Study PNGs retained/no PNG regenerated, new 37-preset programmatic audit, 148 goldens deferred to ticket 05; historical P2/P3 border counts (86/110) are clearly dated history, latest count 118. J: lines 95-96 self-reference “与 `tests/snapshots/theme/README.md` 所述快照说明” inside that same README (circular/editorial artifact; drop the self-reference). |

## 6. Judgement-call smell summary (baseline mapping)

- **Duplicated Code**
  - `tests/headless_theme.rs:594-613` vs `tests/headless_theme_picker.rs:220-239` (`assert_canvas_fill`), plus palette-token helpers and library token checks; best fixed by moving palette/canvas/role helpers into `tests/common/mod.rs`.
  - `tests/headless_theme.rs:2095-2113` vs `:2236-2254` (same 17-element `Syntax::*` array in adjacent new tests).
  - `tests/headless_theme.rs:2217-2230` (12-token table) vs `:2040-2074` (existing 35-token table) — partial duplication.
  - `tests/headless_theme_picker.rs:152-174` `drag_picker` vs `tests/common/mod.rs:606-623` `swipe` — near-duplicate gesture implementation (justified by no-fling/slow behavior, but maintenance duplication).
  - `tests/settings_protocol.rs:585-657` `UPSTREAM_THEMES` duplicates catalog data from `src/theme_builtin.rs`; acceptable as an explicit test oracle but should be kept in sync if catalog changes.
- **Middle Man**
  - `tests/headless_a11y.rs:37-39` `fn name_of` one-line forwarding wrapper around `accessible_name_of`. Minor.
- **Primitive Obsession / Data Clumps (evaluated, not a violation)**
  - `src/theme_builtin.rs` uses positional `[&'static str; 13]`/`[&'static str; 17]` hex tables. This is a fixed immutable data table matching existing `StudyPalette`/`ThemeSyntaxPalette` JSON field order and is documented; all values are checked by tests. No change required, but a future field reorder would silently reinterpret arrays; keep the order note near the table or centralize a constructor explicitly if it grows further.
- **No dead/unused APIs or fields found**
  - `theme_builtin::{upstream_presets, upstream_preset}` both used by `src/theme.rs`; `ThemeSyntaxPalette::from_colors` used only by builtin construction via `pub(crate)`; all new `THEME_*` constants used; all new test helpers used; no unused imports/dead functions introduced.
- **Mysterious Name / magic literals**
  - `reveal_picker_card` numeric margins (`64.0`, `14.0`, `100.0`) are unexplained; minor style/readability nit, not a blocker.

## 7. Explicit “checked and clean” items from the request

- **341 test count and current docs**: static enumeration confirms 341; README/audit/qa-process/design/upstream-alignment all state 341 in current claims; historical 337 mentions are clearly historical/snapshot-labelled. No stale current count found.
- **No snapshot PNG regeneration / rationale**: no PNG in diff; `tests/snapshots/theme/README.md` explains why 8 Study PNGs are byte-identical and 148 goldens remain ticket 05. Rationale is accurate and exhaustive for a no-visual-change ticket. (Only self-reference nit at lines 95-96.)
- **Tests/audit coverage claims**: all named acceptance tests exist and assert claimed surfaces (except H1 A5 mismatch; study-light cross-category loop omission in one named test compensated by existing load test, noted as J).
- **388 deviations mapping**: verified 388 entries and exact final-value match against `src/theme_builtin.rs`.
- **zh-CN names in strings**: all upstream display names including 松风明月/暮紫日记 in `src/strings.rs`; no CJK in `src/theme_builtin.rs` or other changed production code.
- **Seam discipline**: accepted as setup (public state APIs, common TempRoot/app_with_state launcher, observable assertions) and listed supplemental protocol/pure tests (§4).
- **Unused/dead APIs, duplicate helpers, style/dead code**: no dead APIs; duplicate-helper observations in §5/§6.
