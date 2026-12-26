# Standards-axis review — ticket 05 (`07ce780`)

- Repository: `/mnt/sdcard/Download/amarkdown`
- Fixed point: `59008eb`
- Reviewed HEAD: `07ce780` (`merge: ticket 05 148 all-theme golden baselines`), implementation commit `85951c9` (merge tree identical: `git diff 85951c9..07ce780` empty)
- Diff scope: 150 files — 140 new upstream golden PNGs + 10 non-PNG files (`README.md`, 5 docs, `src/app.rs`, `tests/common/mod.rs`, `tests/headless_theme.rs`, `tests/snapshots/theme/README.md`). No `Cargo.toml`/`Cargo.lock`/`AndroidManifest.xml`/Kotlin/wire/`src/strings.rs` changes.
- Mode: read-only (no repo files modified; `git status --short` empty; report written under `/tmp/opencode/amarkdown-review/`). I did not run the 208 s golden test; I verified counts/hashes/PNG pixels/doc claims statically and with independent Python/Pillow checks.

## Verdict

**Conditional pass.** No production correctness regression and no violation of the seam / no-hardcoded-hex / offline / Android-isolation / count-accuracy standards. All 148 PNGs, exact tree, Study immutability and audited byte counts check out. Before closing ticket 05:

1. **Medium** — rendered-glyph contrast gate was weakened globally and the audit wording overstates it; justify/scope/strengthen it.
2. **Medium (acceptance gap)** — golden bytes are host-font dependent and CI/local consistency is not actually established (CI does not pin fonts; workflow still UNVERIFIED); fix or explicitly record as an unresolved acceptance caveat rather than claiming a pinned font environment.
3. **Low (docs accuracy)** — `README.md:219` says the 8 Study roots are byte-identical **since ticket 10**, which is factually contradicted by the repo history/snapshot README.

Items 4–6 below are non-blocking judgement/cleanup observations.

## Prioritized findings

### 1. Medium — rendered text contrast assertion loosened globally (`min(2.95, declared × 0.40)`)
- **Where:** `tests/headless_theme.rs:1260-1269` (changed line `1264`), documented in `docs/amarkdown-audit.md:570-573` and `tests/snapshots/theme/README.md:68-70`.
- **Evidence:** Before this diff every visible text element had to reach `rendered >= 2.95`. Now the required max rendered pixel contrast is `min(2.95, declared * 0.40)`: for 4.5:1 body text the floor drops to **1.80:1**; for 3.0:1 secondary/large text it drops to **1.20:1**. This applies to **all 148 snapshots, including the 8 existing Study baselines**, not just to the upstream boundary themes that motivated it.
- **Why it is a weak assertion:** `rendered` is the maximum contrast among any pixel in the text rect, while `declared` is computed from the tree's declared color. `assert_palette_only` only proves the tree color is *some* palette token; `assert_scene_colors` only checks selected controls. A renderer regression that paints a text element with the wrong palette token (e.g. muted instead of ink, ~2.0:1) can now pass the rendered check while previously failing `< 2.95`, even though its tree declaration remains 4.5:1. The audit sentence “同时仍要求可见字形与声明对比度相符” (`docs/amarkdown-audit.md:572-573`) is not supported by a 40% floor. No measured worst-case rendered ratios or per-theme exemption list is recorded to show why 0.40 (and not e.g. a blend-line check or a per-theme bound) is necessary.
- **Recommendation:** Record the observed minimum `rendered/declared` per theme (or at least the offending themes/values), scope any tolerance to elements/themes that actually need it, and/or replace the arbitrary fraction with a stronger anti-aliasing invariant (e.g. verify pixels lie along the declared-ink→background blend line, or keep ≥2.95 for the 8 Study baselines and non-boundary themes). At minimum, adjust the “相符” wording to say what is actually asserted.

### 2. Medium (acceptance gap / reproducibility risk) — golden baselines depend on host system fonts; CI does not pin them and consistency is UNVERIFIED
- **Where:** `docs/amarkdown-audit.md:589-592` (“钉住的 Rust 1.99.1 工具链/字体环境” / “CI 若字体/工具链环境不同需按 README 重新生成”), `tests/snapshots/theme/README.md:34-35` (“请在 CI 相同的 Linux + 字体环境下运行”), `tests/headless_theme.rs:1029`, `.github/workflows/ci.yml:35-37`.
- **Evidence:** Rune resolves system fonts at runtime through fontconfig (`/mnt/sdcard/Download/rune-src/crates/rune-text-fonts/src/system_fonts.rs:8,62`, `system_fonts/fontconfig.rs`, plus `/system/fonts` fallbacks). Every snapshot contains Chinese glyphs; the bytes therefore depend on the installed font files/fontconfig environment. The CI workflow installs Rust 1.99.1, JDK 17, Kotlin, and the Android SDK, but **no font package/fontconfig pin**; `tests/snapshots/theme/README.md` only says to use a CI-like font environment and to “regenerate if different”. Regenerating committed baselines inside a different CI environment is not a validation strategy (and CI must not fail on normal PRs). The repo itself records CI workflows have never been executed locally.
- **Ticket conflict:** `05-all-theme-golden-baselines.md` acceptance requires “主题 golden 生成/校验可在本地与 CI 一致运行，不依赖网络”. The assets are byte-compared offline, but local/CI byte-identical rendering is not demonstrated and is likely not true for a local aarch64/Termux host vs `ubuntu-latest`. The existing 8 baselines already carried this risk; ticket 05 multiplies it to 148 and asserts a “pinned font environment” that the repo/CI does not actually pin.
- **Recommendation:** Install/pin a specific font package + fontconfig setup in CI and document the exact environment (or embed/bundle the font(s) used for deterministic rendering), then run the workflow once and record the result. If that is out of scope, explicitly mark CI golden reproducibility as **UNVERIFIED / acceptance caveat**, not as “钉住的字体环境”.

### 3. Low (docs-accuracy violation of “Docs claims are executable / cross-doc sync”) — false “byte-identical since ticket 10” claim
- **Where:** `README.md:219` — “8 light/dark 书房 root files byte-identical since ticket 10”.
- **Evidence:** The 8 Study PNGs were introduced in ticket 10 (`3eea069`) and subsequently intentionally regenerated: `tests/snapshots/theme/README.md:82-86` (P1 regenerated 6), `:97-99` (P2 regenerated 6 + 2 edit-palette), `:100-103` (P3 regenerated library 2), `:111-112` (P4 regenerated **all 8**). They are only byte-identical **relative to pre-ticket-05 (`59008eb`)** (verified below), not since ticket 10. Fix to “byte-identical to the pre-ticket-05 baseline” or equivalent.

### 4. Low (judgement smell) — test-only production hook `AMARKDOWN_THEME_PRESET`
- **Where:** `src/app.rs:35-38` (`pub const THEME_PRESET_ENV`), `src/app.rs:755-762` in `State::default`; tests at `tests/headless_theme.rs:1667`, cleanup at `tests/common/mod.rs:683`; docs `README.md:281-283`, `docs/amarkdown-audit.md:555-556`.
- **Assessment (acceptable, non-blocking):** It is inside `#[cfg(not(target_os = "android"))]`, routes through public `State::set_theme_slot`, is transient on host (`MemorySettings`), is documented like existing `AMARKDOWN_ROOT`/`AMARKDOWN_OPEN`, and `run_cli` clears it to prevent host-env leakage. No private-state/Android violation.
- **Smell:** It is compiled into every host build and read in `State::default()` (not scoped to `--snap`/test harness), so any host launch with the env var set changes the slot; tests also duplicate the literal `"AMARKDOWN_THEME_PRESET"` instead of importing the public constant. Consider passing a `--preset` CLI snapshot flag or scoping to snapshot mode, and use `amarkdown::app::THEME_PRESET_ENV` in test helpers to avoid drift.

### 5. Low (judgement smell / runtime) — coarse `HEAVY_THEME_TEST_LOCK` serialization
- **Where:** `tests/headless_theme.rs:18-20` (static mutex), `:698-700`, `:1569-1571`; documented `docs/amarkdown-audit.md:565-567`.
- **Assessment:** Test-only, poison-recovering, and documented. It serializes the two heavy tests (~208 s snapshot + ~74 s surface ≈ 281 s `headless_theme` suite; full `check.sh` 534 s per audit), only within one test binary; if test binaries are later run in parallel (e.g. nextest) or another CPU-heavy test is added, the underlying `pump_until_elements` background-rasterizer starvation timeout can still flake. Acceptable as a stopgap; a deterministic wait/timeout fix in the surface test would be more robust. Runtime/CI impact is explicitly documented.

### 6. Low/Info — stale CI step name
- **Where:** `.github/workflows/ci.yml:35` still says “Headless tests (per document type, light/dark snapshots)” even though `cargo test --locked` now runs 148 all-theme golden baselines. Update the step label for cross-surface doc sync.

### 7. Info — minor test sharpness / efficiency notes (non-blocking)
- `audit_rendered_png_and_tree` verifies pixel palette content but never asserts the decoded PNG dimensions equal the scene viewport (`tests/headless_theme.rs:1154+`; `snapshot_args` sets sizes at `:1526-1536`). Committed baselines are protected by byte equality, but regeneration could accept a wrong-size render if layout/tree checks still pass; adding an explicit scene→`(width,height)` assertion (e.g. library/edit-palette 390×844, preview 390×1420, blocks 390×700) is trivial and strengthens regen. I independently verified all 148 dimensions are currently correct.
- `rendered_hashes: BTreeSet<Vec<u8>>` (`tests/headless_theme.rs:1647,1691`) retains all ~11.7 MB of rendered bytes solely for uniqueness; hashing or comparing digests would be leaner. Docs say “148 个 SHA-256 互不重复” (audit §23); the test actually asserts raw-byte uniqueness (equivalent for practical purposes; my independent SHA-256 check confirms 148 unique).
- Regen path fails closed on stale extra PNGs (does not delete them) and only walks `.png` files (README is allowed) — intentional/documented; okay.

## Verified checks (independent evidence)

| Check | Result |
|---|---|
| Diff / hygiene | `git diff --check 59008eb..07ce780` clean; `git status --short` clean; no dependency, permission, network, Kotlin, wire, or strings changes; only 140 new PNGs + 10 docs/source/test files. |
| Test counts | Static enumeration: **341** `#[test]` total (303 integration + 38 lib, matching prior reviews); `tests/headless_theme.rs` has **18** tests, matching audit §23. No new test function added; count unchanged. |
| PNG count / exact tree | `find tests/snapshots/theme -name '*.png'` and `git ls-files` both give **148**. Root has 8 Study files; 35 upstream dirs exactly equal the 35 `BuiltinSpec` IDs parsed from `src/theme_builtin.rs`; `upstream/light`: 11 dirs × 4 = 44; `upstream/dark`: 24 dirs × 4 = 96. 148 = 8+44+96. |
| Study immutability | All 8 root PNGs (`light/dark-{library,preview,edit-palette,blocks}.png`) are absent from `git diff --name-status 59008eb..07ce780`, and their current SHA-256 values equal `git show 59008eb:path` blobs byte-for-byte. `git status` shows no changes. |
| Unique hashes / sizes | Independent SHA-256: **148 unique**, no duplicates. Total **11,678,383 bytes** (matches audit §23 exactly); min **43,037** (`upstream/dark/dark/blocks.png`), max **104,182** (`light-preview.png`), matching audit §23 ranges. |
| Dimensions / PNG metadata | All 148 have expected dimensions: 37×390×700 (blocks), 37×390×1420 (preview), 74×390×844 (library + edit-palette). Sampled PNG chunks are only `IHDR`, `sRGB`, `IDAT`, `IEND` (no `tIME`/text timestamps). |
| Palette pixels | Decoded all 148 PNGs with Pillow against palettes parsed from `src/theme_builtin.rs` / `StudyPalette` in `src/theme.rs`: **0 failures** — every top-left pixel equals its preset's `canvas` RGBA; every image contains its preset's exact `paper` and `accent` RGB pixels. Confirms distinct theme renders, not Study copies. |
| Test assertions for tree/palette | `theme_snapshot_baselines_match_png_and_tree` builds expected paths from public `builtin_presets()` × 4 scenes (`tests/headless_theme.rs:1628-1644`), asserts exact recursive PNG set before compare (`:1642-1644`) and after regen writes (`:1715-1717`), asserts unique rendered bytes (`:1690-1693`), palette-only tree (`:1681`), scene colors (`:1682`) and PNG canvas/paper/accent pixels (`:1154-1190`). |
| Contrast audit counts (static) | Per-scene counts documented (library 27/25, preview 37/10, edit-palette 33/15, blocks 20/9) sum to 117/59; ×37 = 4,329/2,183; Study subset ×2 = 234/118. Arithmetic is consistent with prior 234/118. I did not execute the 208 s test to re-derive live counts. |
| Offline / deps / Android | No new crates/dependencies/manifest permissions; no network use; goldens compare local PNG files; `AMARKDOWN_THEME_PRESET` is excluded on Android via `cfg(not(target_os = "android"))`; `tests/common/mod.rs:679-683` strips host env leaks (`DISPLAY`, `WAYLAND_DISPLAY`, root/open/theme-preset). |
| No hardcoded expected hex / new internal keys | Added test code derives all expected colors from `preset.palette` (`p.*.hex()`) / `parse_hex_rgb`; diff adds no `#rrggbb` expectation literals and no new internal element keys/private-state assertions. Existing `edit_script` taps (`edit-fab`, `slash-button`) and existing key-based scene assertions are pre-existing from before this diff. |
| Seam | Uses the documented headless CLI path through `tests/common/mod.rs::run_cli` (part of the single headless Rune app seam) and public `State::set_theme_slot`; no new unit/protocol tests needing an audit listing. Consistent with pre-existing snapshot harness. |
| Cross-doc sync | README, audit header + §23, qa-process (§1/§3/§6 checklist), design doc ticket 05 section, theme-instant-preview design, upstream alignment, and snapshot README all agree on 341 tests / 148 PNGs / 4,329 text / 2,183 border / 234/118 Study / 8+44+96 naming / regen command. `docs/test-quality-design.md` still has dated 290-test / 8-PNG statements, but that document is a baseline-dated historical design snapshot (unchanged by ticket 03/04 too); not counted as a ticket-05 stale claim. |
| §23 factual claims | Checked against files: 8 SHA-256 unchanged (true), absent from diff (true), 35×4=140 (true), 11×4=44 + 24×4=96 (true), 11,678,383 B and 43,037–104,182 range (true), 148 hashes unique (true), env-hook description and `run_cli` cleanup (true), regen creates nested dirs and re-checks tree (true), `HEADLESS...` lock (true). |

## Clean areas explicitly checked

- **No production UI/default behavior change** on Android or host default path; `State::set_theme_slot` via env is host-only and transient; README explicitly documents Android ignores it.
- **No hardcoded theme hex, no private state/internal-key assertions, no test-only source changes beyond the env hook**; single headless seam respected; public `theme::builtin_presets()` used as source of truth.
- **All 148 PNGs present, tracked, correctly named/nested, dimension-correct, unique, palette-consistent, and metadata-deterministic**; the 8 Study roots are byte-identical to `59008eb`.
- **Regeneration path** writes all 148 nested paths and exact-tree-checks afterwards; normal path exact-tree-checks before rendering; missing/extra PNGs fail closed.
- **Docs/count synchronization** is thorough except the two minor stale/false wording points noted (`README.md:219`, CI step label); historical audit sections are preserved and clearly separated.
- **Test count remains 341** (`headless_theme.rs` 18), matching docs; no new dependencies/network/permissions; no Kotlin/wire changes.
- **Ticket status note (not a defect at review stage):** `.scratch/theme-instant-preview/issues/05-all-theme-golden-baselines.md` still says `**Status:** ready-for-agent`; ticket 04 was closed in its post-review fix commit (`59008eb`), so closure/run-comment is reasonably expected in the upcoming review-fix commit per `docs/agents/issue-tracker.md`, not this merge.
