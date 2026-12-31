# Coding standards — review-agent judgement calls

Mechanical rules are enforced by `scripts/check.sh`, the tests, golden PNGs and CI; do not repeat
them here. This file covers judgement calls a reviewer should enforce on a diff.

- **Bug fixes start with a failing regression test.** Add or strengthen a test that fails on the
  pre-fix code and passes after the fix; describe the red→green link in the test or commit.
- **Acceptance tests assert observable behaviour.** Use the single headless app seam and choose
  meaningful boundaries/stress cases; supplementary protocol/unit tests are for pure logic/protocol
  only and must be listed in `docs/amarkdown-audit.md` (`scripts/check-tests.py` enforces the seam
  structure and legacy-coupling baseline).
- **Preserve the user's draft on errors.** Failed saves keep in-memory edits, show 「保存失败」 with
  retry, and block unsafe navigation until flushed or explicitly abandoned.
- **Android-only behaviour stays behind the platform seam.** Keep core modules platform-agnostic;
  document device-only gaps as UNVERIFIED in `docs/android-saf-manual-verification.md`. A manual
  checklist entry is not implementation evidence; add a seam/headless test when possible.
- **Preference entry points are reachable from the surfaces they affect.** Exercise the real path
  from first-run/revoked gate, library, preview and edit in tests or the manual checklist; do not
  encode a missing document-surface entry as an expectation.
- **Docs claims are executable.** Every "tested/covered/unchanged" claim must name a concrete test
  and assertion (or be labelled device/manual UNVERIFIED), not intended behaviour alone.
- **Snapshot rationale is exhaustive.** For every regenerated golden PNG explain all intentional
  pixel deltas (including secondary reflow) and confirm unrelated baselines stayed byte-identical.
- **Keep cross-surface docs semantically in sync.** Changing a top bar, dialog, wire bridge,
  font/wrap/theme semantic or test/audit count requires updating the affected README, design/spec,
  alignment, audit, wire protocol, manual checklist and snapshot README in the same change.
- **Deferred requests stay tracked.** A user-requested feature deferred pending design/approval
  gets a `.scratch/<slug>/issues/01-<slug>.md` ticket in the same round; see
  `docs/agents/issue-tracker.md`.
