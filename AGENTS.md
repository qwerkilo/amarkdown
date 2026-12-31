# Agent notes

Read as needed: `README.md` (Toolchain and build / Verification), `docs/qa-process.md`,
`CODING_STANDARDS.md`, `GLOSSARY.md`, `docs/adr/`, and `docs/agents/issue-tracker.md`.

Mechanical checks live in `bash scripts/check.sh` and `.github/workflows/` (plus
`scripts/check-docs.py`, `scripts/check-issues.py`, `scripts/check-tests.py`); do not duplicate
their commands or thresholds here.

Judgement calls checks cannot replace:

- Do not push unless the user asks.
- For real-device reports inspect the newest `logs/*.log` first; get explicit user confirmation
  before NP device crash/logcat reads.
- Device-only behaviour stays honestly UNVERIFIED in `docs/android-saf-manual-verification.md`.
- Bug fixes start with a failing regression test; docs claims must map to real tests/logs.
- Review judgement calls follow `CODING_STANDARDS.md`.
