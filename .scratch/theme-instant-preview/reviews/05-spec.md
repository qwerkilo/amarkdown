# Spec-Axis Review — Ticket 05: 148 all-theme golden baselines

- Repo: `/mnt/sdcard/Download/amarkdown`
- Range: `59008eb` → `07ce780` (merge of `85951c9`)
- Review mode: read-only (only artifacts under `/tmp/opencode/amarkdown-review/` were written)
- Spec basis: `.scratch/theme-instant-preview/issues/05-all-theme-golden-baselines.md`, `.scratch/theme-instant-preview/spec.md` (theme slice, 148 goldens, testing, out-of-scope), `.scratch/theme-instant-preview/issues/04-upstream-builtin-themes-audit.md`
- Docs checked: `tests/snapshots/theme/README.md`, `docs/amarkdown-audit.md` (§23 + header counts), `README.md`, `docs/qa-process.md`, `docs/amarkdown-design.md`, `docs/amarkdown-upstream-alignment.md`, `docs/amarkdown-theme-instant-preview-design.md`, `.github/workflows/ci.yml`

## Verdict

**PASS (Spec axis), no blocking/missing items.** All five acceptance criteria are implemented and the quantitative claims in the docs match the committed tree exactly. Three non-blocking findings: one partial evidence gap on local↔CI golden reproducibility, one low-severity test-isolation gap for the new env var, and one low-severity test-assertion relaxation/stale comment.

## Independent verification performed

PNG tree / inventory (independent Python + Pillow check, script `/tmp/opencode/amarkdown-review/verify_pngs.py`):

- 148 PNG files exactly, matching the expected set computed from the 37 built-in presets (`study-light`, `study-dark` + 35 upstream parsed from `src/theme_builtin.rs`): 0 missing, 0 extra.
- Upstream layout: 35 preset directories (`11 light`, `24 dark`), each with exactly 4 PNGs; 140 added PNGs in diff, 0 modified/deleted PNGs (`git diff --name-status 59008eb..07ce780`).
- The 8 Study PNGs (`light/dark-{library,preview,edit-palette,blocks}.png`) are byte-identical to `59008eb` blobs (SHA-256 checked for all 8; all not in diff).
- 148/148 SHA-256 unique; no upstream PNG equals any Study PNG; 0 duplicates.
- Total bytes = **11,678,383** (exactly matches `docs/amarkdown-audit.md:549-550`); size range **43,037** (`upstream/dark/dark/blocks.png`) to **104,182** (`light-preview.png`) (matches doc range); identical per-scene dimensions across all 148: library 390×844, preview 390×1420, edit-palette 390×844, blocks 390×700.
- For all 140 upstream PNGs: top-left pixel equals that preset's `palette[0]` (`canvas`) and the image contains exact `paper` (`palette[1]`) and `accent` (`palette[5]`) pixels — 0 failures. So the new baselines demonstrably render each theme, not Study copies.

Non-PNG diff scope (`git diff --name-status`): only `README.md`, 5 docs files, `src/app.rs` (+9), `tests/common/mod.rs` (+2/-1), `tests/headless_theme.rs` (+298/−137 net), `tests/snapshots/theme/README.md`. No Cargo.toml/Cargo.lock, AndroidManifest, Kotlin, CSS, or dependency changes; `git diff --check` clean; worktree clean.

Not re-run (per instruction): full `headless_theme` suite (~208 s) and `scripts/check.sh` (~534 s). The local timing/count claims (`docs/amarkdown-audit.md:574-581`) are therefore accepted as documented measurements, but they are consistent with the static counts and exact PNG measurements above; no committed log artifact exists for them.

## Acceptance criteria matrix

1. **37 presets × 4 screens = 148 golden PNGs generated, clearly named/traceable — PASS.**
   - Naming rule implemented at `tests/headless_theme.rs:1511-1524`: Study keeps flat `light-<scene>.png` / `dark-<scene>.png`; upstream uses `upstream/<category>/<preset-id>/<scene>.png` with stable built-in IDs.
   - Docs: `tests/snapshots/theme/README.md:11-30` (rules, counts 8+44+96=148, scene table), `README.md` module table.
   - Verified actual tree equals expected computed from `theme::builtin_presets()`.

2. **Snapshot test byte-compares all 148; Study 8 identical to pre-ticket — PASS.**
   - `tests/headless_theme.rs:1568-1644` iterates `theme::builtin_presets()` (asserted 37) × 4 scenes, builds expected path set (asserted 148 unique), calls CLI per preset/scene with category-matched `--theme`, env var preset selection, and 4 scene args (`1526-1537`); passes per-scene roots/mtime-fixed library copy (`1579-1626`).
   - Non-regen exact-tree gate before rendering (`1642-1644`), byte equality against committed baseline (`1699-1712`), byte-uniqueness of all rendered PNGs (`1688-1693`), palette/scene/rendered pixel audit (`1679-1686`).
   - Study files verified byte-identical to `59008eb`; README records no intentional Study visual change (`tests/snapshots/theme/README.md:13-15,77-82`).

3. **Snapshot README documents theme set, filename rule, full count, regeneration command — PASS.**
   - `tests/snapshots/theme/README.md:1-59` covers 37 preset set, naming rule, 148 count, 4-scene table, exact regeneration command (`AMARKDOWN_REGEN_SNAPSHOTS=1 cargo test --offline --test headless_theme theme_snapshot_baselines_match_png_and_tree`), verification run, determinism (`mtime` pinned), post-regen tree check.
   - README also honestly documents rendered-glyph threshold change and the 8-Study vs 148-all audit counts (`61-76`).

4. **Audit docs sync 148 base, contrast region counts, 37-preset programmatic result — PASS.**
   - `docs/amarkdown-audit.md:8-12` header counts: 341 tests, 148 PNGs (8 byte-identical + 140 new), 4,329 text / 2,183 border regions.
   - `docs/amarkdown-audit.md:542-593` §23: tree/naming/counts, exact bytes/hashes match my verification, harness description, per-scene counts (library 27/25, preview 37/10, edit-palette 33/15, blocks 20/9; 117/59 per theme; ×37 = 4,329/2,183; Study subset 234/118), threshold change disclosed, local/snapshot validation records, doc sync list, boundary/UNVERIFIED notes.
   - Sync also present in `README.md`, `docs/qa-process.md`, `docs/amarkdown-design.md:122-125`, `docs/amarkdown-upstream-alignment.md:180-183`, `docs/amarkdown-theme-instant-preview-design.md` (facts/risk counts updated). Historical audit sections left unchanged, consistent with repo policy.
   - Arithmetic verified: 27+37+33+20=117; 25+10+15+9=59; 117×37=4329; 59×37=2183; 117×2=234; 59×2=118. Exact per-element counts are test-derived (test not re-run), but match the previously recorded Study per-scene counts.

5. **Golden generation/validation local+CI, offline, test asserts real PNG/observable semantics — PASS with partial evidence gap.**
   - Test is offline (local CLI/fixtures/fixed mtime), uses only public `State` API path via env selection, colors derived from `theme::builtin_presets()` (no hardcoded expected hex).
   - Production untouched except host/headless-only env var `AMARKDOWN_THEME_PRESET` (`src/app.rs:38,747-764`), inside `#[cfg(not(target_os = "android"))]` so compiled out on Android; test CLI helper clears it (`tests/common/mod.rs:683`). No new permissions/deps/CSS/WebView confirmed by diff scope.
   - CI reproducibility caveat: see Finding 2 (Partial).

## Findings

### Blocking
None.

### Missing
None.

### Partial (non-blocking)

**F2. Local↔CI golden reproducibility is asserted only conditionally, not guaranteed/tested.**
- Acceptance criterion 5 asks goldens to run consistently locally and in CI without network.
- The test itself is offline and deterministic given the toolchain/font environment, but CI runs plain `ubuntu-latest` with `cargo test --locked` and no pinned font setup (`.github/workflows/ci.yml:35-36`), while `docs/amarkdown-audit.md:589-591` explicitly says local verification used “钉住的 Rust 1.99.1 工具链/字体环境，CI 若字体/工具链环境不同需按 README 重新生成.” `docs/qa-process.md` also notes GitHub Actions workflows have not actually been executed locally.
- This is honestly documented (no false claim of CI verification), and no network is required by the test; however the criterion's “可在本地与 CI 一致运行” is therefore an unverified assumption rather than a measured fact. Recommend either pinning/installing the required fonts in CI or recording the exact font package/environment used and re-running the workflow once.

### Bugs / Low

**F3. New host env var is only stripped by `tests/common::run_cli`; six other CLI wrappers still inherit it.**
- `tests/common/mod.rs:683` correctly adds `.env_remove("AMARKDOWN_THEME_PRESET")`, matching its existing cleanup of `AMARKDOWN_ROOT`/`AMARKDOWN_OPEN`. However the separate local `run_cli` helpers in `tests/headless_code_blocks.rs:800-803`, `tests/headless_fold.rs:68-71`, `tests/headless_library.rs:659-662`, `tests/headless_palette.rs:1273-1276`, `tests/headless_preview.rs:651-654`, and `tests/headless_tabs.rs:172-175` still remove only `DISPLAY`, `WAYLAND_DISPLAY`, `AMARKDOWN_ROOT`, `AMARKDOWN_OPEN`.
- Impact: if a developer/CI environment exports `AMARKDOWN_THEME_PRESET=<upstream-id>` (e.g., after sourcing a regeneration command), those subprocess-based tests launch the app with a non-Study preset active in the category slot and can fail Study-palette/PNG assertions. Normal runs without the variable set are unaffected. Low severity; fix by stripping the variable in those wrappers too (or centralizing CLI env cleanup).

**F4. Rendered-glyph contrast assertion was relaxed for all themes, including the 8 Study baselines, and the function doc comment is now stale.**
- Before: `rendered >= 2.95` for every visible text element. Now: `let min_rendered = (declared * 0.40).min(2.95)` (`tests/headless_theme.rs:1260-1269`), explained by anti-aliasing on upstream themes at the 3:1/4.5:1 floors. Declared contrast checks (4.5/3.0, lines 1243-1255) remain strict and are the primary semantic check, so this is not blocking.
- Side effects: (a) the pre-existing Study baselines also lose the stricter rendered-pixel floor for low-declared-contrast text (e.g., 4.5 declared → 1.8 required instead of 2.95); byte-golden equality still catches any actual Study pixel change, so regression coverage for committed images is intact; (b) the doc comment at `tests/headless_theme.rs:1143-1146` still claims “glyph pixels themselves must reach 3:1,” contradicting the new threshold. The behavior change itself is documented in README lines 66-71 and audit lines 569-573.
- Low severity; consider scoping the relaxed rendered check to non-Study presets (or to declared < 7.375) and updating the comment.

### Scope creep
None. Diff touches only the snapshot harness env hook (`src/app.rs` host-only 9 lines), test cleanup/test loop, snapshot README/docs, and the 140 new PNGs. No out-of-scope ticket 06–09 functionality, no UI/theme default changes, no new dependencies/permissions/CSS/WebView.

## Other observations (not findings)

- `HEAVY_THEME_TEST_LOCK` correctly serializes the two CPU-heavy tests (`tests/headless_theme.rs:18-21`, `698-700`, `1569-1571`) with poison recovery.
- Exact-tree check collects `.png` files only (`1539-1565`), matching README's precise wording “精确 PNG 目录树”; non-PNG stray files are not checked, which is acceptable for the stated acceptance criterion.
- Regeneration does not delete stale extra PNGs automatically; it writes all 148 and then fails the exact-tree check (`1715-1716`), which still enforces the invariant.
- Env preset selection silently ignores unknown IDs (`src/app.rs:757-762`), acceptable for a harness-only hook; `run_cli` tests fail loudly on invalid snapshots via tree/color checks.
- 148 rendered-hash uniqueness check (`tests/headless_theme.rs:1688-1693`) plus non-regen byte equality implies committed baselines are unique as well; independently confirmed.
