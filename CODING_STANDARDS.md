# Coding standards — review-agent judgement calls

Mechanical rules are enforced by tooling/tests, not repeated here: `cargo fmt --check`,
`cargo clippy --all-targets -- -D warnings`, `tests/zh_cn_strings_audit.rs`,
`tests/offline_audit.rs`, the golden theme PNGs, and the CI workflow
(`.github/workflows/ci.yml`). This file covers judgement calls a reviewer should enforce on a
diff.

- **Feature tests use the headless app seam.** New acceptance tests go through
  `tests/common/mod.rs` (`TempRoot`, `app_spec`/`app_with_state` launchers, deterministic
  pumping) and assert observable behaviour: element/a11y roles, labels and visible text,
  element tree/geometry, rendered PNGs, and file bytes actually written to a temporary
  directory. Avoid asserting internal keys, private state or view internals; supplementary
  protocol/audit unit tests are allowed only when listed in `docs/amarkdown-audit.md`.
- **Bug fixes start with a failing regression test.** Every bug fix must add or strengthen a
  test that fails on the pre-fix code and passes after the fix. Name or describe the red→green
  link in the test or commit rationale; bug fixes do not ship test-less. Feature acceptance stays
  on the single headless app seam, and any supplementary protocol/unit test added with the fix
  must be listed in `docs/amarkdown-audit.md`.
- **Error paths preserve the user's draft.** A failed save must keep the in-memory edits,
  show 「保存失败」 with a retry path, and block navigating away or opening another note until
  the draft is flushed or the user explicitly abandons it. Do not replace the buffer with disk
  content when a flush returns failure.
- **Writes are non-truncating.** Local writes go through temp file + fsync + rename and refuse
  to recreate a vanished target. Android SAF writes use the temp/backup/rename best-effort
  sequence (documented device-unverified); never open the target in truncate mode as the first
  write.
- **Source text is immutable in the view layer.** Parsing comment-delimited upstream `tabs`/`fold`
  blocks and enhanced-code info-string fences, switching tabs, expanding folds and inserting via
  the palette must never rewrite or normalize `source`. Malformed/unclosed comment groups
  degrade to ordinary Markdown; malformed enhanced-code metadata and old `tabs`/`fold`
  info-string fences stay ordinary fenced code. Nested standard fences inside `tabs`/`fold` stay
  inside their block.
- **Wire changes are cross-language changes.** Editing the Rust ↔ Kotlin bridge means updating
  `src/wire.rs`, `android/src/dev/amarkdown/Wire.kt` and `docs/android-wire-protocol.md`
  together, keeping constants in sync (no scattered stringly-typed literals).
- **UI copy lives in `src/strings.rs` only.** New zh-CN labels/help/error copy belongs there;
  syntax tokens (`tabs`, `fold`, `rust`, `image`) and document data are not UI copy. Add
  accessibility roles/labels for every interactive or meaningful element as you add it.
  Fixtures inside `#[cfg(test)] mod tests` are document data: write readable Chinese literals there
  (the CJK audit skips test modules) rather than `\u{...}` escapes; production literals outside
  `src/strings.rs` remain audited.
- **Android-only behaviour stays behind the platform seam.** Core modules remain
  platform-agnostic; anything requiring Android types/JNI is gated (`cfg(target_os = "android")`
  or the `RootBackend`/`SafTransport`/`ImagePicker` seams). Document what is device-unverified
  in `docs/android-saf-manual-verification.md` instead of claiming local verification. A manual
  checklist entry is not implementation evidence: add the seam-level/headless regression test
  when possible and reserve UNVERIFIED for genuinely device-only behavior.
- **Preference entry points are reachable from the surfaces they affect.** When adding a
  user preference that changes document reading or editing (theme, typography, wrapping,
  motion), verify its entry point from the screens a user actually dwells on: first-run /
  revoked folder gate, authorized library, preview, and edit (or document the intended
  navigation path and test it in the manual checklist). Do not let a test that asserts an
  entry is hidden off the library encode a missing document-surface entry; exercise the real
  path (for example library -> open note -> switch theme).
- **Docs claims are executable.** Every audit/README sentence claiming a behaviour is "tested",
  "covered", or "unchanged" must name a concrete test in the same diff whose assertions actually
  prove it (or be labelled device/manual UNVERIFIED). Do not write coverage claims from intended
  behaviour alone; reviewers check the named test and assertion.
- **Snapshot rationale is exhaustive.** For every regenerated golden PNG, the snapshot README must
  explain all intentional pixel deltas — including secondary layout/reflow changes such as wrapped
  code indentation — not just the most obvious new button, and confirm unrelated baselines stayed
  byte-identical.
- **Keep cross-surface docs in sync.** Changing a top bar, dialog, wire bridge, font/wrap/theme
  semantic, or test/audit count requires checking README, design/spec, upstream alignment, audit,
  wire protocol, manual verification and snapshot README in the same change.
