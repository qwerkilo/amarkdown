# Standards-axis review — test-quality batch

- Range: `37379d03..2796458` (12 commits), 26 changed files.
- Verdict: changes requested; all hard violations and the actionable judgement/smell items were
  addressed in review-fix commit `7e6d696`.
- Verification after fixes: `scripts/check.sh` (324 tests at the time; 325 after the retro audit-test
  addition), coverage gate, CRAP changed-function gate at merge-base `37379d0`, Android target check,
  Kotlin check (109 classes).

## Findings

### Hard violations (6)

1. **BOM/line-ending test did not cover isolated CR** — `tests/headless_editor.rs` fixture only
   contained CRLF/LF and the literal text `"CR 段"`, while docs/ticket claimed isolated-CR coverage.
   **Resolved:** fixture now contains a real `0x0D` byte, asserts CRLF/LF/lone-CR presence, and the
   byte-fidelity assertion message matches the covered bytes.
2. **CRAP changed-function gate failed at the real merge base** — `LocalDir::contained_path` (CRAP
   11.09) and `LocalDir::list_dir` (CRAP 11.00) exceeded 10 vs `37379d0`; the local ticket run had
   compared against `main == HEAD` and was vacuous. **Resolved:** split the helpers (`contained_path`
   CC 9, `list_dir` CC 8 and small helpers), refreshed the 667-entry baseline (27 legacy CC ≥10
   functions), verified the gate against `37379d0`, and corrected docs/CI base handling.
3. **Coverage script exempted any module with zero DA records** — only `wire.rs` should be N/A.
   **Resolved:** `wire` is the sole allowlist; any other target with zero records fails.
4. **`SKIP_ANDROID_CHECK=1` failed under `STRICT=1`** — contract said explicit skip. **Resolved:**
   explicit skip prints `[skip]` and exits 0 even with `STRICT=1`; missing-tool skip still fails
   under strict. Verified with `STRICT=1 SKIP_ANDROID_CHECK=1 SKIP_KOTLIN_CHECK=1 scripts/check.sh`.
5. **Bug fixes lacked red→green rationale** — SAF listing filter, LocalDir symlink containment and
   image data-URL boundary commits were subject-only and tests did not describe pre-fix failure.
   **Resolved:** each regression test now carries a pre-fix failure comment; the review-fix commit
   body records the red→green links.
6. **Shared name rule not used by library form validator** — `library::validate_name` duplicated
   `valid_entry_name`. **Resolved:** validator now calls the shared rule (keeping its leading-dot
   rule).

### Judgement calls (7)

- `crap-gate.sh` fallback ignored a custom `--lcov` path → now invokes `coverage.sh --lcov-only`
  with `COVERAGE_OUT` derived from the requested path.
- Help output leaked shell statements → comment ranges tightened.
- `LocalDir` dangling symlinks returned `NotFound` instead of `InvalidName` → fixed via
  `existing_ancestor` + canonicalize failure mapping; residual TOCTOU race documented in audit.
- Image data-URL cap was off by one decoded byte → now rejects `decoded.len() > MAX_IMAGE_BYTES`
  with exact-cap and cap+1 tests.
- Escaped CJK fixtures made unit tests less readable → retro follow-up lets the CJK audit skip
  `#[cfg(test)]` modules and restores readable literals.
- QA doc step order differed from `check.sh` → script reordered to match docs (Android then Kotlin).
- Ticket 07 asked for a readable coverage report → `coverage-report.md` generated and uploaded by CI.

### Smells (3)

- Duplicated target-dir/skip boilerplate across scripts (deferred cleanup, not correctness).
- SAF invalid-name matrices duplicated between `src/saf.rs` unit tests and `tests/saf_protocol.rs`
  (kept as parser/protocol layers).
- BOM fixture named `"CR 段"` while not containing a lone CR → removed by the real lone-CR fixture.

## Summary

- Hard violations: 6 → resolved.
- Judgement calls: 7 → resolved or explicitly documented.
- Smells: 3 → 2 deliberate/acceptable, 1 resolved.
