## Agent skills

### Issue tracker

Issues live as markdown files under `.scratch/`. See `docs/agents/issue-tracker.md`.

### Triage labels

Five canonical triage roles map to label strings: needs-triage, needs-info, ready-for-agent, ready-for-human, wontfix. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one `GLOSSARY.md` + `docs/adr/` at the repo root. See `docs/agents/domain.md`.

### Working here

Before building or testing, read `README.md` → Toolchain and build / Verification and `docs/qa-process.md`, then run `bash scripts/check.sh` (fmt + clippy + offline tests + Android target type-check + Kotlin shell type-check; it derives a per-worktree `/tmp/opencode` target dir because `/mnt/sdcard` is noexec). Missing Android target or Kotlin prerequisites print `[skip]` and continue locally; set `STRICT=1` / `ANDROID_CHECK_STRICT=1` / `KOTLIN_CHECK_STRICT=1` to fail instead (or `SKIP_ANDROID_CHECK=1` / `SKIP_KOTLIN_CHECK=1` to skip explicitly). Quality gates are opt-in: run `bash scripts/quality-doctor.sh` first (read-only readiness report and local `PATH`/`LLVM_TOOLS_DIR` hints), then `bash scripts/coverage.sh` (24 core modules = 23 executable modules ≥80% lines + `wire.rs` N/A, writes `coverage-report.md`), `bash scripts/crap-gate.sh` (changed functions ≤10 + `quality/crap-baseline.json` regression; `--update-baseline` refreshes; pass the branch merge-base — base==HEAD is skipped locally and fails under `STRICT=1`/`CI=1`), `bash scripts/mutants.sh` (five pure-logic modules, ≥80% killed report-only); missing tools skip locally unless `STRICT=1`/`CI=1`; CI workflows (`test`/`quality`/manual mutation) are defined in `.github/workflows/` and have not been executed locally. `bash scripts/clean-targets.sh [--yes|--all]` inspects/removes stale target directories and vanished worktrees. Android prerequisites, local debug APK build/sign/verify (`bash scripts/build-apk-debug.sh`, NP Manager `np_sign_apk`) and device logs: `docs/android-build.md`; read the newest exported `logs/*.log` first (`bash scripts/android-log-summary.sh`) for real-device behaviour reports, and get explicit user confirmation before NP device crash/logcat reads. Current authoritative test/audit counts and full closeout evidence live in `docs/amarkdown-audit.md` §39–§42 (496 tests = 468 + 4 Android system-back `headless_back_gesture` + 12 `headless_external_open` acceptance + 2 `wire_protocol` external checks + 7 `headless_directories` multi-root acceptance + 2 `saf_protocol` multi-root + 1 `wire_protocol` multi-root check; 208 theme golden PNGs byte-identical, 24 core modules = 23 executable + `wire.rs` N/A). Review judgement calls: `CODING_STANDARDS.md` (including bug-fix failing regression test, docs-claims and snapshot-rationale rules). Verified Rune framework notes: `docs/research/README.md`; real-device items remain UNVERIFIED in `docs/android-saf-manual-verification.md`.
