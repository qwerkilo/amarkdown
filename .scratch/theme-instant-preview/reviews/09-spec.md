# Ticket 09 Spec-Axis Review — `^8be8c3e..8559d8d` (main)

- Reviewer: subagent (read-only spec-axis review)
- Repo: `/mnt/sdcard/Download/amarkdown`
- Range verified: `8be8c3e..8559d8d` (`4a233f0` feat, `2e95b37` docs, merge `8559d8d`)
- Scope: ticket 09 acceptance checkboxes (all 6), user-approved 2026-12-28 scope (15 new featured themes, 17 featured motions, 52 presets, 208 golden PNGs), docs/spec sync.
- Verdict: **PASS WITH ISSUES** (no blocking/missing or functional partial findings; five low/documentation inaccuracies, no code defect found).

I did not modify the repo, commit, push, or run the full test suite/coverage (per instruction). I ran read-only scripts, `git diff --check` (clean), `cargo fmt --check` (clean), XML/hash/palette/PNG pixel verification. No cargo target dir was created; repo remains clean.

## Findings

### Blocking / missing

None.

### Partial

None. All six acceptance items are satisfied by implementation + tests/docs. Documentation issues below are low-severity accuracy/consistency problems, not functional gaps.

### Low / documentation

1. **Wrong `--codeBgColor` source claim for two new themes** — `docs/research/upstream-theme-palettes.md:60-61,69-70,162,167,173`
   - Line 60-61 says the 15 new CSS files use `--codeBgColor`; line 69-70 says “其余 14 套新增主题沿用 `--codeBgColor`”; table rows for `konoha-dawn` (line 167) and `akatsuki-night` (line 173) say `（同列变量）`, which refers to line 162's list including `--codeBgColor`.
   - Actual upstream CSS: `moonlit-sakura` uses `--codeBlockBgColor` (as documented), and **both `konoha-dawn.theme.css` and `akatsuki-night.theme.css` define no `--codeBgColor` at all** (no match anywhere in those files). The implementation correctly uses the already-documented mapping fallback `mix(ink, canvas, 8%)`, yielding `#efece5` (konoha-dawn) and `#25242d` (akatsuki-night), matching `src/theme_builtin.rs:300,741`. So 12 themes use `--codeBgColor`, 1 uses `--codeBlockBgColor`, 2 use the fallback.
   - Fix: change “其余 14 套” to “其中 12 套” and note `konoha-dawn`/`akatsuki-night` use the `mix(ink, canvas, 8%)` fallback in the source table.

2. **A8 blend-factor label wrong for `moonlit-sakura`** — `docs/research/upstream-theme-palettes.md:150,224`
   - Rule line 150 says the deviation table records the final blend `f` for A8; line 224 records `code_highlight #392c46 → #4f2d48 (A8 f=0.180)`.
   - Independent calculation: initial 18% blend is `#392c46` (contrast vs `code_bg #232b43` = 1.083 < 1.2). The final `#4f2d48` equals accent `#9c3051` blended at **f = 0.360** into `#232b43` (contrast 1.202). `0.180` is the initial alpha, not the final blend factor.
   - Fix: `(A8 f=0.360)` or label as `initial alpha 0.180 → final f=0.360`. The actual palette value is correct and passes thresholds.

3. **Stale 37-theme counts in manual checklist §12/§13** — `docs/android-saf-manual-verification.md:283,287,291,296,297,309`
   - §12 says “37 preset”, “全部 37 卡片”, “37 个内置 ID”, “全部 37 场景…388 处对比度最小修正”; §13 line 309 says “37 个内置主题卡片无编辑/删除入口”.
   - Current app has 52 built-in cards/IDs and 430 deviations; §16 (lines 411+) already describes the 52-card/17-featured checklist. §12/§13 are under ticket-04/06 headings, but unlike audit/design/alignment they are not explicitly marked historical/superseded and read as live verification steps.
   - Fix: add “历史快照，当前 52 主题见 §16” cross-reference to §12/§13 or update the counts to 52/430.

4. **Ornament size range wording ambiguous for the pinned 1,228-byte asset** — `README.md:199-200`, `docs/amarkdown-audit.md:714-715`
   - README says “17 self-authored static SVG ornaments … (16 new in ticket 09 + `title-branch.svg`; 260×64 viewBox, 1,519–2,275 bytes each, 29,916 bytes total)”. `title-branch.svg` is 1,228 bytes, so “1,519–2,275 bytes each” is only true for the 16 new files. Audit line 715 says “单个 1,519–2,275 字节” right after “17 个合计 29,916 字节”, same ambiguity.
   - Fix: state “16 new: 1,519–2,275 bytes each; pinned `title-branch.svg`: 1,228 bytes; 17 total: 29,916 bytes” (prototype doc/design doc already phrase this precisely).

5. **Confusing typing-freeze wording in research note** — `docs/research/theme-motion-prototype.md:423`
   - “输入 1.6s 内冻结并 1.5s 恢复” contradicts behaviour/tests: motion freezes immediately on input and resumes 1.5 s after the last input (headless test checks frozen at +0.05 s and resumed at +1.62 s). “1.6s 内冻结” is misleading.
   - Fix: “输入时立即冻结、末次输入 1.5s 后恢复”.

Optional test-hardening suggestion (not a defect): `tests/theme_motion_protocol.rs:383-421` asserts per-asset range `512..=2_560`, distinctness, and `total <= 17*2_560`, but not the documented exact 29,916 total or exact per-file sizes. Pinning the total would prevent docs/asset drift.

## Acceptance item verification

1. **Frozen 17 featured list, 52-preset catalog, non-featured/Study/custom static, 23 excluded, colors/contrast — VERIFIED**
   - Parsed upstream `/tmp/opencode/t01-upstream/common/theme.ts`: first 17 `featuredThemes` entries match Rust `SPECS` exactly in ID, Chinese display name, and category/order: `pine-ink`…`konoha-scroll` (8 light), `violet-diary`…`akatsuki-moon` (9 dark). All 15 new IDs/names/categories/backgrounds match upstream `theme.ts` and CSS; strings centralized in `src/strings.rs:343-382`.
   - `SPECS` has 50 upstream (18 light + 32 dark), all 13+17 opaque `#rrggbb`, unique IDs/names; old 35 entries' palette/syntax byte-unchanged; old relative order preserved; new light/dark appended after existing entries (`src/theme_builtin.rs:52-819`, `src/theme.rs:443-467`). `builtin_presets()` yields 52 = 19 light / 33 dark including Study first per category.
   - All 23 remaining upstream featured cover themes (`valley-rift`…`haku`, parsed from `featuredThemes` len 40) are absent from catalog. Only 17 presets carry `featured_motion: Some(ThemeOrnament)`, all distinct; 33 non-featured + 2 Study + custom have `None`.
   - Independently re-derived all 15 new palettes from the upstream CSS + documented mapping rules: every color matches; exactly 42 documented deviations across 3 themes (sakura-breeze 11, moonlit-sakura 19, konoha-scroll 12; others 0); each base value fails its threshold and final passes. All 38 deviating syntax tokens and the remaining 17-token fallbacks verified. All 50 upstream palettes pass every documented threshold (min observed: ink 4.5, muted 3.0, accent 4.5, border 1.24, on_accent 4.52, code_ink 4.5, code_muted 3.0, highlight band 1.2, diff tint 1.1); all 50×17 syntax colors ≥4.5 vs their `code_bg`.
   - 52 IDs reserved in `tests/settings_protocol.rs` and `tests/theme_file_protocol.rs` (all 52 looped); tests not re-executed.

2. **17 small self-authored/licensed ornament assets, embedded/decodable, attribution/approximations/size documented, no new deps/perms/CSS/WebView, no copied anime assets — VERIFIED**
   - `assets/theme-motion/` has exactly 17 SVGs: `title-branch.svg` 1,228 B + 16 new = 28,688 B; total **29,916 B**; per-file sizes match all docs. 17 unique SHA-256 content hashes.
   - Every SVG is well-formed XML, `viewBox="0 0 260 64"`, UTF-8, `<svg ` root; tags only `svg/g/path/ellipse/circle/rect`; no `<script>/<text>/<image>/<use>/<style>/gradients/mask/filter/foreignObject/event attrs/external href`; no `/tmp` or upstream path references. Shared 30-char shingles with upstream `akatsuki-night.svg` are only the SVG `xmlns` namespace header (11 chars-window slices); no visual content copied.
   - `src/theme_motion.rs:32-50` embeds all 17 via `include_bytes!` in enum-discriminant order matching `ThemeOrnament`/`ALL`; `tests/headless_theme_motion.rs:1225-1231` asserts Rune decode returns `Some` for all 17; asset test asserts size/UTF-8/viewBox/distinct bytes.
   - Docs record attribution/licence (project-original abstract geometry, no third-party licence/network), per-file sizes, `akatsuki-night.svg` non-use, and a full 17-row upstream-vs-native approximation/omission table in `docs/research/theme-motion-prototype.md` + audit §30. `git diff --name-status` confirms no Cargo.toml/lock, android manifest/Kotlin, CSS/HTML/JS changes; only 4 `src/*.rs` files changed (plus tests, docs, SVGs, snapshots). No Android INTERNET permissions added (manifest untouched).

3. **Three intensities + four protections across every featured theme; static fallback — VERIFIED**
   - Generic runtime (`src/theme_motion.rs:113-168,435-611`) gates all 17: Static on non-featured/non-rendered surface/Off/large file/respected reduced motion; Frozen on typing or focus/visibility loss when enabled; Active Gentle vs Full (+24 edge particles +4 edge haze). Static ornament is always drawn for featured themes outside the frozen subtree (outside the `time_scale` shell); loops only mount when plan is mounted. Palette-derived colors; all loops `.fps(30)`.
   - `tests/headless_theme_motion.rs:1435-1554` loops over all 17 featured themes and checks Gentle/Full(+24 bounded)/Off(static ornament kept)/typing freeze+1.5s resume/focus resume/visibility resume/reduced-motion unmount+static/resume/large-file static+ornament. The one-time protection-disable toggle behaviour is covered in this file's existing reduced-motion/typing/large-file tests (`:906-1224`) on the shared generic runtime. `tests/theme_motion_protocol.rs` covers plan matrix, thresholds (65,536 B / 30,000 chars), typing deadline state transitions, and 17-asset descriptors.

4. **Non-featured/Study/excluded/custom static; editor/settings/picker/thumbnails/static displays static — VERIFIED**
   - `preview_decor` is only called from `src/view.rs:191` in the preview/reading rendered-document surface; `preview_decor` returns `None` immediately if `featured_motion` is `None` (`src/theme_motion.rs:439-446`). The decor layer is inserted before document content in the card (`src/view.rs:199-203`), so document text paints above it.
   - `tests/headless_theme_motion.rs:1334-1433` loops all 33 non-featured upstream + Study light/dark + custom light/dark at both 390×844 and 360×640 with 0 loops, `!animating()`, 0 `role=presentation` elements on preview and reading; `:762-904` verifies library, settings, theme selector/thumbnails, and source editor are loop-free/presentation-free while source remains editable. 23 excluded themes are absent from catalog (parsed upstream list vs 50 `SPECS`).

5. **Readable/no overflow at both viewports & font sizes; performance not regressed — VERIFIED (automated geometry); visual/manual UNVERIFIED**
   - `tests/headless_theme_motion.rs:1225-1332` runs every one of the 17 featured themes at 390×844 and 360×640, checks palette resolution, blocks content/code rendering, Gentle loops active, then Standard/Large/ExtraLarge font sizes (`1.0/1.15/1.30`) with all `role=presentation` decor elements inside both preview card and viewport, 30 fps `next_wake <= 60ms`, loop poses advance, and reading mode motion + bounds. No post-ticket-09 app per-frame layout changes; loops are renderer-driven and bounded (11 Gentle / 39 Full including orbit dot; fixed counts in `TITLE_PETALS=7`, `EDGE_PARTICLES=24`). Generic runtime shared across all 17; no per-theme branch.
   - Automated tests assert bounds, not direct glyph-occlusion/visual readability; visual/fps/battery/decode timing on device remain manual UNVERIFIED (§16). No performance regression in app code path (only 4 src files; motion runtime wiring from ticket 08 unchanged in app/view).

6. **Single headless seam, tests, real-device UNVERIFIED, docs sync — VERIFIED with low doc issues (#1–#5 above)**
   - Single seam tests expanded: `headless_theme_motion` 11 tests, `headless_theme` 52 preset/208 golden audit, `headless_theme_picker` 52 cards/19 light+33 dark/new light+dark keyboard reach/select, `headless_a11y` loops all 52, `settings_protocol` 52 rows/id reservation, `theme_file_protocol` all 52 IDs reserved, `headless_theme_files` new ID rejection. No new hardcoded expected theme hex in changed tests (checked added lines; only pre-existing custom fixture input), no new internal element-key assertions (grep of added test lines; only temp-root tags/font names).
   - Golden plan independently verified: exact tree 208 PNGs = 8 root Study + 72 upstream/light + 128 upstream/dark (209 files incl README); `git diff --name-status 8be8c3e..8559d8d` shows 60 A + 2 M PNGs (`violet-diary/{preview,blocks}.png`) + README M, no deletes; therefore all **146** other prior PNGs byte-identical. 208 unique SHA-256; total **16,699,337 B**, min **43,037** max **110,015**, dims exact (52 390×700; 104 390×844; 52 390×1420). All 200 upstream PNGs' top-left pixel = palette canvas and contain paper+accent; 8 Study PNGs unchanged bytes.
   - `violet-diary` exact pixel-rationale verified against `8be8c3e`: preview 2,032 changed px (2,022 in y=93..202; 10 at y=1225 x=41,42,43,113,114,115,118,119,120,121; outside max channel delta 1); blocks 2,028 changed px all in y=93..202, x=174..368. Matches snapshot README. 60 new PNGs have no old baseline and README notes same embed fixture rounding mechanism. 10-px note is present.
   - Test count independently counted: **386** `#[test]` functions (348 integration + 38 src unit) matches; `headless_theme_motion` 11, `theme_motion_protocol` 5 (+3 new headless_theme_motion tests). Audit region arithmetic 52×117/59 = 6,084/3,068; Study 2×117/59 = 234/118 consistent (scene counts 27+37+33+20=117, 25+10+15+9=59); I did not re-run the snapshot/audit binary to regenerate the count.
   - Docs sync: README, design, upstream alignment, audit header+§30, qa-process, manual §16, spec scope note/§Further Notes, ticket 15 counts (52/208/386/6,084/3,068), GLOSSARY (Theme preset/Featured theme/Theme motion runtime), snapshot README, research README/palette/motion docs updated. Historical closed-ticket sections in audit/design/alignment/snapshot README retain 37/148 as explicitly historical snapshots (audit header documents this convention); ticket 09 comment explains status remains `ready-for-agent` pending review; ticket 15 still `ready-for-agent` (not implemented). `docs/android-wire-protocol.md` has no preset ID list/count; its `theme_light=<preset-id>` category-validated description remains correct and no wire/Kotlin change is needed (wire/Kotlin untouched, tests unchanged).
   - Real-device manual §16 is fully marked UNVERIFIED (52-card selection, TalkBack/IME/soft keyboard, 17-featured visual/fps/memory/battery/lifecycle/reduced-motion signal/first sync SVG decode/font sizes/APK size). `docs/research/upstream-theme-palettes.md` deviations table count 42/430 verified numerically; all 15 new CSS lack `--deleteColor`/`--themeColor10/20`/`--highlightColor`; prismjs snapshot has 31 files and none for the new themes.

## Independently checked vs. claimed-only

- **Independently checked**: git diff/name-status, fmt/diff-check, catalog counts/order/names/categories against upstream `theme.ts`, 23 excluded, palette extraction + 42 deviations + thresholds for all 50 presets, 17 SVG bytes/XML/content/provenance/non-copying/hash uniqueness, no deps/android/CSS changes, motion gate code/static surface placement, test count and changed-test hygiene, 208 PNG tree/totals/hashes/dims/canvas pixel checks, violet-diary exact pixel-diff rationale, docs counts and stale-reference scan.
- **Not independently executed** (per instruction / no device): full cargo test suite (386), coverage (`scripts/coverage.sh` / 12 executable modules ≥80%), CRAP gate, clippy, Android target check, Kotlin check, snapshot regeneration/audit binary (hence 6,084/3,068 region counts are verified only by arithmetic + code inspection, not re-counted), runtime timings (244 s regen / 260 s verify / 998 s coverage), and all Android real-device items. Audit §30's coverage/CRAP claims are plausible and consistent with the changed-file scope (only 3 production functions touched: `preset`, `builtin_presets`, `ornament_svg`), but not re-run here.

## Android device items still UNVERIFIED (`docs/android-saf-manual-verification.md` §16)

52-card picker/TalkBack/IME/soft-keyboard reachability; 17 featured visual/fps/CPU/memory/battery/background lifecycle/system reduced-motion signal/first synchronous SVG decode; Standard/Large/XL font-size readability and non-occlusion on device; APK size growth; theme-file/settings persistence on device. Also future instant-preview surface is not in this ticket (still listed as future in spec/README), and upstream CSS mask/clip-path/offset-path/SVG dash/canvas effects remain documented approximations/omissions.

## Final verdict

**PASS WITH ISSUES** — functional acceptance for all six ticket 09 items is met and independently verified where feasible; findings are five low-severity documentation corrections (incorrect `--codeBgColor` source note and A8 f label, stale §12/§13 manual 37 counts, ambiguous ornament size range wording, misleading “1.6s内冻结” wording), plus optional test hardening. No blocking or partial functional defects found.
