# Standards-axis review — ticket 09 (built-in theme catalog 37→52 + 17 featured motions)

Range: `8be8c3e..8559d8d` (`4a233f0`, `2e95b37`, merge `8559d8d`).
Review is read-only; no repo files were modified. I did not rerun the full suite/coverage
(static verification + the existing local verification logs were used).

## Findings

### Critical
None.

### High
None.

### Medium

1. **Android manual checklist still contains active-looking 37-theme instructions that
   contradict the shipped 52-card UI.**
   - Evidence: `docs/android-saf-manual-verification.md:283-299` (§12 says the selector shows
     “35 套上游主题（11 浅 + 24 深）”, “全部 37 卡片”, “37 个内置 ID”, “388 处对比度最小修正”),
     and `:301,309` (§13 says “37 个内置主题卡片无编辑/删除入口”). These sections are not marked
     as historical snapshots or cross-referenced to the new §16, unlike §15 which points to §16
     (`:373-376`). The audit has an explicit historical-count note; this checklist does not.
   - Why it matters: a tester following §12/§13 on the current build will see 52 cards (19 light +
     33 dark), 430 deviations and 52 reserved IDs, and may report false failures; this violates
     the cross-doc sync requirement for manual-check lists.
   - Suggested fix: mark §11–§15 as historical ticket snapshots (with counts as of that ticket)
     and point to §16 for current 52/17 checks, or update the stale counts/references in §12/§13.

### Low

2. **Documented A8 final blend factor is wrong for `moonlit-sakura` `code_highlight`.**
   - Evidence: `docs/research/upstream-theme-palettes.md:150` says the deviation table records
     the final blend `f`; `:224` records `code_highlight #392c46 → #4f2d48 (A8 f=0.180)`.
     `#392c46` is the raw 18% blend; the final `#4f2d48` is `f=0.360` (sRGB contrast 1.2025 vs
     `code_bg #232b43`), and the derivation output in `/tmp/opencode/t09-featured-derived.json`
     itself records `blend f=0.360 (raw f=0.180)` (only row mismatching the generated deviations).
   - Why it matters: the research doc is the authoritative reproducibility record for the 430
     documented adjustments; the stated factor does not reproduce the listed final colour.
   - Suggested fix: change the row to `A8 f=0.360 (raw 0.180)` or clarify that it prints the raw
     factor (better to show both, matching the derivation output).

3. **Asset size/range statements are inconsistent with the 1,228-byte `title-branch.svg`.**
   - Evidence: `README.md:197-200` lists “17 … (16 new in ticket 09 + `title-branch.svg`; 260×64
     viewBox, 1,519–2,275 bytes each, 29,916 bytes total …)”; the existing `title-branch.svg` is
     1,228 bytes (verified), so “each” is false for the 17-file set. `docs/amarkdown-audit.md:715`
     says “单个 1,519–2,275 字节” after the 17-file total, which reads as all 17 too.
     `docs/android-saf-manual-verification.md:458` asks to confirm the APK “只增加自绘 SVG
     29,916 字节”, but relative to ticket 08 only the 16 new SVGs (28,688 bytes) are new; 1,228
     bytes of `title-branch.svg` were already embedded.
   - Why it matters: doc-claims accuracy; testers/reviewers can mis-check APK growth or the byte
     range (the binary size totals themselves are correct: 1,228 + 16 new = 29,916).
   - Suggested fix: state “16 new files 1,519–2,275 bytes; `title-branch.svg` 1,228 bytes; 29,916
     bytes total” and “APK increase from ticket 09 = 28,688 bytes of new SVG assets (29,916 bytes
     total SVG payload)”.

4. **Asset simplicity claim omits `<g>` and `stroke-dasharray`.**
   - Evidence: `docs/amarkdown-audit.md:705-706` says all 17 SVGs contain “仅 path/ellipse/circle/
     rect/line 与 fill/stroke/transform”; actual XML inspection finds `<g>` grouping and
     `stroke-dasharray` attributes in several new SVGs (plus normal geometry attributes
     `x/y/width/height/cx/cy/r/rx/ry`). `docs/research/theme-motion-prototype.md:409` similarly
     lists only “shape/stroke/fill/ellipse/circle/path/rect/rotate”. No scripts, gradients,
     masks, text, images, external refs or animation elements exist (verified).
   - Why it matters: minor factual mismatch in the audit narrative; the SVGs are still simple
     static assets and pass the protocol checks.
   - Suggested fix: say “static SVG shapes/`<g>` with fill/stroke/stroke-dasharray/transform
     attributes only; no gradients/masks/text/scripts/external refs”.

5. **Acceptance test directly instantiates the runtime helper for decode; invalid-SVG fallback
   is untested.**
   - Evidence: `tests/headless_theme_motion.rs:1226-1230` creates
     `ThemeMotionAssets::default()` and calls `assets.pixels(ornament).is_some()` directly inside
     the headless acceptance test rather than through `tests/common`/app state. The test is
     listed in audit §30, but `CODING_STANDARDS.md:9-14` directs feature tests through the
     single headless app seam and restricts supplementary unit/protocol tests to audit-listed
     ones. Separately, `src/theme_motion.rs:317-339` has a decode-failure fallback (`ok.then(…)`
     → `None`, draw nothing), but only valid assets are exercised; there is no test/seam for
     invalid SVG decode failure (all 17 assets naturally decode).
   - Why it matters: the decode assertion is a white-box helper call rather than observable app
     behaviour; the failure branch claimed as a fallback has no regression test.
   - Suggested fix: in the headless test assert the mounted ornament observably (e.g. in Gentle
     mode count an extra `role=presentation` ornament child / non-zero ornament element) or move
     the direct `ThemeMotionAssets` check into an audit-listed protocol test; optionally add a
     decode-failure seam/test if the fallback is meant to be guaranteed.

## Explicitly verified clean

### Catalog / palettes / strings / offline
- `src/theme_builtin.rs` has exactly 50 upstream specs: 18 Light + 32 Dark, 17 `Some(ThemeOrnament)`
  (unique), 33 `None`; `builtin_presets()` = 52 = 19 light + 33 dark including Study.
- All 15 new IDs/names/categories match the pinned upstream `theme.ts` snapshot
  (`/tmp/opencode/autumnmark-theme-src/packages/desktop/src/common/theme.ts`); no new theme
  aliases/names invented. Existing 35 specs' palette/syntax values are unchanged (diff adds only
  `ornament` fields).
- All 15 new palettes and 17 syntax arrays match the deterministic derivation output
  (`/tmp/opencode/t09-featured-derived.json`); all 15 CSS source files exist in the snapshot.
  Deviation table recount: 50 rows, 430 items total = 388 existing + 42 new, per-theme counts
  (11 + 19 + 12) match the doc; only the A8 `f` text in finding 2 differs.
- 15 new display-name constants live in `src/strings.rs`; no production zh-CN literals added
  outside `src/strings.rs` (only doc comments with theme names in `src/theme.rs`). All 52
  built-in IDs are reserved in settings/theme-file tests (`settings_protocol.rs`,
  `theme_file_protocol.rs`, `headless_theme_files.rs`).
- No changes to `Cargo.toml`/`Cargo.lock`, Android/Kotlin sources, manifest, resources, or
  wire protocol; no new dependency/CSS/WebView/network path.

### Motion runtime / assets / tests
- `ThemeOrnament` is `#[repr(u8)]` with explicit discriminants 0..16; `ThemeOrnament::ALL` and
  `ORNAMENT_SVGS[17]` are in matching order; protocol test checks every discriminant equals its
  `ALL` position, all 17 descriptors are unique, all 52 presets checked, and 33 non-featured +
  Study/custom stay `None`. `ornament_svg` is an O(1) index lookup (CC 1); touched functions
  stay small (`baseline_presets`/`preset`/`ornament_svg`; no new >10 CC function in `src/`).
- Assets: 17 files, 16 new + `title-branch.svg`, 29,916 bytes total, new range 1,519–2,275,
  title-branch 1,228; all XML-valid, shared `viewBox="0 0 260 64"`, distinct bytes, no
  script/external refs/images/filters/gradients/masks/text/animation; no path-data overlap with
  upstream `akatsuki-night.svg` (no copied anime/upstream asset found statically).
- Motion tests cover all 17 featured on `blocks`-fixture preview, reading mode, 3 font sizes,
  both 390×844/360×640 viewports, ornament bounds inside preview card, 30 fps wake bound, pose
  progress, Gentle/Full/Off, typing 1.5s freeze/resume, focus, visibility, reduced motion,
  large-file thresholds; and all 33 non-featured + Study + custom light/dark static at both
  viewports. Existing ticket-08 tests retain settings UI/a11y/keyboard geometry/fallback coverage.
- No per-frame app layout work added; existing renderer loop/`El::time_scale` mechanism reused.
- No added hardcoded theme hex in added test lines; no added internal element-key assertions;
  existing `rt.state.surface.is_reading()` assertions copied existing suite pattern, and the
  `KEY_THEME_*` persistence lookups match existing tests. Added tests count = 3
  (`headless_theme_motion` 8→11); total test function count = 386 statically.

### Snapshots
- 208 PNGs = 52×4 (8 Study root + 200 upstream); 60 added, exactly 2 modified
  (`violet-diary` preview+blocks), 146 prior PNGs byte-identical (verified via git status).
- 208 unique SHA-256; total 16,699,337 bytes; min/max 43,037/110,015; scene dimensions exact
  (390×844/390×1420/390×700); all 208 top-left pixels equal their preset's source `canvas` colour
  (checked against parsed Rust palettes for all 208).
- `violet-diary` pixel diffs match snapshot README exactly: preview 2,032 changed pixels
  (bbox x 41..368, y 93..1225; 2,022 in y=93..202 x=174..368 + 10 at y=1225 with the listed x
  coordinates; all max channel delta 1); blocks 2,028 pixels all in x=174..368, y=93..202.
- Snapshot README rationale covers the 60 new baselines / 2 refreshed / 146 unchanged and the
  arithmetic 52×117=6,084 text / 52×59=3,068 borders, Study subset 234/118; no unexplained pixel
  region found in the diff data.

### Docs / verification
- README/spec/tickets 09 & 15/design/upstream-alignment/audit §23–§30/QA/GLOSSARY/research/
  snapshot README carry consistent current numbers: 52 presets, 50 upstream (18+32), 19/33
  categories, 17 featured, 33 non-featured static, 430 deviations, 208 goldens, 6,084/3,068,
  386 tests; historical ticket 04/05/08 snapshots retained without rewriting history. No stale
  current-count claims found in README/spec/design/alignment/QA except the manual-checklist
  issue in finding 1.
- `git diff --check` and `cargo fmt --check` pass cleanly. Provided verification logs inspected:
  `/tmp/opencode/t09-coverage.log` sums **386 passed / 0 failed** across 39 suites and reports
  `[coverage] OK` with `theme_motion 100.00% (306/306)`; `/tmp/opencode/t09-crap.log` reports
  `[crap-gate] OK: changed functions <= 10 and no baseline regression`; `quality/crap-baseline.json`
  unchanged. Fast-check log exists (clippy/Android/Kotlin/fmt/diff-check). I did not rerun these
  heavy commands.
- `git status --short` is empty after review (no repo writes).

## UNVERIFIED device / external items

- Android real-device 52-theme rendering/performance, 17 featured motion FPS/frame scheduling/
  memory/battery, background/focus lifecycle, system reduced-motion signal, first synchronous SVG
  decode timing, variable font sizes/soft keyboard/IME/TalkBack, real APK size/packaging.
- Real SAF theme-file import/export, SharedPreferences persistence, clipboard/share, and other
  pre-existing device-only checklist items (manual checklist §1–§16 all remain UNVERIFIED).
- GitHub Actions workflows were not executed locally; mutation score (`cargo-mutants`) not run.

## Verdict
**PASS WITH FIXES** — no Critical/High functional, snapshot, coverage/CRAP, or test-seam
violations found. Fix the Medium stale manual-checklist counts and the Low doc/test-helper
precision items above before closing the ticket.
