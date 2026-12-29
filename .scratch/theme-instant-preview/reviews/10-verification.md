# Ticket 10 review-fix verification record (2026-12-29)

Worktree: `/mnt/sdcard/Download/amarkdown-wt/10-review` (branch `fix/10-review`, base `5224575`).
Code/tests review-fix commit: `a5f7f80` (docs/tracker commit follows on the same branch).

## Static / compile checks

- `cargo fmt --check` → pass (exit 0)
- `git diff --check` → pass (exit 0)
- `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f10 CARGO_BUILD_JOBS=5 cargo clippy --offline --all-targets -- -D warnings` → pass, no issues
- `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f10 CARGO_BUILD_JOBS=5 cargo check --target aarch64-linux-android --offline` → pass (`Finished dev profile`, 65 crates compiled)
- `bash scripts/kotlin-check.sh` → pass (`6 app sources + 19 Rune host sources -> 113 classes`)

## Targeted suites run during iteration

- `tests/headless_instant_preview.rs`: 19 passed
- `cargo test --lib`: 51 passed (including 12 `src/instant.rs` unit tests)
- `tests/headless_math.rs`: 1 passed
- `tests/offline_audit.rs`: 5 passed

## Full offline tests + coverage

Command:

```sh
PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH" \
CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f10 \
CARGO_BUILD_JOBS=5 \
COVERAGE_OUT=/tmp/opencode/amarkdown-target-f10/coverage \
bash scripts/coverage.sh
```

Result: exit 0 (40 test binaries/suites, **418 passed, 0 failed, 0 ignored**; 208 golden PNGs
verified byte-for-byte with env unset). Coverage report/log:
`/tmp/opencode/amarkdown-target-f10/coverage-report.md` / `coverage/lcov.info` /
`/tmp/opencode/amarkdown-target-f10/coverage-run2.log`.

```
  [OK ] src/blocks.rs:  96.32% (1204/1250 lines)
  [OK ] src/outline.rs:  88.69% (392/442 lines)
  [OK ] src/find.rs:  95.82% (321/335 lines)
  [OK ] src/format.rs:  98.68% (447/453 lines)
  [OK ] src/stats.rs:  93.10% (81/87 lines)
  [OK ] src/settings.rs:  99.75% (392/393 lines)
  [OK ] src/images.rs:  92.28% (251/272 lines)
  [N/A] src/wire.rs: no executable lines (documented constants-only exception)
  [OK ] src/saf.rs:  98.48% (195/198 lines)
  [OK ] src/files.rs:  91.76% (412/449 lines)
  [OK ] src/session.rs:  92.97% (304/327 lines)
  [OK ] src/theme_file.rs:  94.82% (293/309 lines)
  [OK ] src/theme_motion.rs: 100.00% (315/315 lines)
  [OK ] src/instant.rs:  96.76% (777/803 lines)
[coverage] OK: 13 executable core modules >= 80.0% line coverage (wire.rs N/A: no executable lines)
```

## Snapshot integrity

- All 208 PNGs under `tests/snapshots/theme/` have byte-identical SHA-256 to `5224575`
  (`git show 5224575:<path>` vs working tree; 208 checked, 0 mismatch). No PNGs regenerated.
- Pixel-cause audit of the earlier ticket-10 delivery refresh (`d3e6756` vs `5224575`): 104 changed
  (`preview` 52 + `blocks` 52 = 4 Study root files [2 preview + 2 blocks] + 100 upstream
  [50 preview + 50 blocks]) and 104 unchanged (`library` 52 + `edit-palette` 52 = 4 Study root +
  100 upstream); changed-pixel counts: blocks 37,678–42,918, preview 206,103–223,814; all 52
  previews change 314 px at y=1225 due to full-page reflow.

## CRAP gate (full LCOV, after committing code/tests)

Command:

```sh
PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH" \
CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f10 \
bash scripts/crap-gate.sh \
  --lcov /tmp/opencode/amarkdown-target-f10/coverage/lcov.info --base 5224575
```

Result: exit 0 on `a5f7f80`; log `/tmp/opencode/amarkdown-target-f10/crap-run2.log`.

```
[crap-gate] changed-function gate: CRAP <= 10 vs base 5224575
0 of 30 touched functions score above 10.
...
↑ 0 regressed  ↓ 5 improved  ★ 106 new  ↔ 0 moved  · 996 unchanged  — 10 removed
[crap-gate] OK: changed functions <= 10 and no baseline regression
```

`quality/crap-baseline.json` was not refreshed. The 30 "touched" changed-gate functions (source
diff vs `5224575`) and the baseline-regression deltas (`5 improved + 106 new + 10 removed`, against
the older committed baseline JSON that predates ticket 10 delivery) are different comparison sets;
both come from the real run above.
