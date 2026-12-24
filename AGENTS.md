## Agent skills

### Issue tracker

Issues live as markdown files under `.scratch/`. See `docs/agents/issue-tracker.md`.

### Triage labels

Five canonical triage roles map to label strings: needs-triage, needs-info, ready-for-agent, ready-for-human, wontfix. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one `GLOSSARY.md` + `docs/adr/` at the repo root. See `docs/agents/domain.md`.

### Working here

Before building or testing, read `README.md` → Toolchain and build / Verification, then run `bash scripts/check.sh` (fmt + clippy + offline tests; it derives a per-worktree `/tmp/opencode` target dir because `/mnt/sdcard` is noexec). Android prerequisites and APK signing (NP Manager `np_sign_apk`): `docs/android-build.md` + `bash scripts/android-doctor.sh`. Review judgement calls: `CODING_STANDARDS.md`. Verified Rune framework notes: `docs/research/README.md`.
