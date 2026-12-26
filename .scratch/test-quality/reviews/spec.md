# Spec-axis review — test-quality batch

- Range: `37379d03..2796458` (12 commits), 26 changed files.
- Scope creep: none (no Cucumber/Gherkin dependency, no secret scanning, no new app features, all
  8 golden PNGs unchanged).
- Verdict: blocking CRAP failure and all high/medium/low findings addressed in review-fix commit
  `7e6d696`.

## Findings and resolutions

### Blocking / high (4)

1. **[Blocking] Changed-function CRAP gate failed against real merge base `37379d0`** —
   `LocalDir::contained_path` (CC 11, CRAP 11.1) and `LocalDir::list_dir` (CC 11, CRAP 11.0);
   earlier local run used `--base main` when `main == HEAD` (vacuously passed).
   **Resolved:** refactored helpers to CC ≤9; baseline is 667 entries with 27 legacy CC ≥10
   functions; verified against `37379d0`. Retro follow-up adds a base-equals-HEAD guard to reject
   vacuous local/CI runs.
2. **[High] BOM/mixed-newline test never exercised isolated CR** — fixture had only CRLF/LF.
   **Resolved:** real lone `\r` included and byte-asserted.
3. **[High] Coverage script treated any zero-DA module as N/A** — only `wire.rs` allowed.
   **Resolved:** explicit `wire` allowlist; other zero-record targets fail.
4. **[High] CI quality job forced `--offline` coverage on a fresh runner** — `cargo llvm-cov
   --offline` would fail without cached Rune git dependencies. **Resolved:** `CI=1`/`CHECK_ONLINE=1`
   runs online; local default stays offline.

### Medium (8)

5. Data-URL boundary accepted `MAX_IMAGE_BYTES + 1` decoded bytes. **Resolved:** decoded length
   check plus exact-cap and cap+1 tests.
6. Mutation JSON report omitted survived list and run commit. **Resolved:** report includes
   `commit` and `survived`; parsed from a mock `outcomes.json` containing missed mutants.
7. `find` unit tests missed invalid-range batch replacement. **Resolved:** added
   `find_replace_zero_matches_and_stale_invalid_ranges_leave_source_unchanged`.
8. Settings write-failure test was tautological. **Resolved:** test now drives production
   `AppSettings::{set_appearance_mode,set_font_size,set_wrap_code}` with a failing store.
9. Shared `valid_entry_name` was not used by library form validation. **Resolved:** validator calls
   the shared rule.
10. Coverage script emitted no readable report. **Resolved:** writes `coverage-report.md`, uploaded
    in CI `quality`.
11. CI quality/mutation workflows installed tools from source instead of pinned prebuilt binaries.
    **Resolved:** prebuilt `cargo-llvm-cov 0.9.4`, `cargo-crap 0.13.0` (SHA256SUMS checked) and
    `cargo-mutants 27.1.0`; workflows remain unexecuted locally (**UNVERIFIED**).
12. Offline/zh-CN audit extension was absent. **Resolved:** `offline_audit` checks workflows/scripts
    for no secret scanning and gate wiring; `zh_cn_strings_audit` scans scripts/workflows for CJK copy.

### Low (4)

13. Blocks unit matrix lacked equal-length nested fence case. **Resolved:** added assertion in
    `tabs_parse_preamble_sections_nested_fences_and_list_headings`.
14. TooLarge test derived expected banner from production helper. **Resolved:** independent literal
    expectation `无法读取「big.md」：文件过大，无法读取。`.
15. Docs order vs `check.sh` and `SKIP_ANDROID_CHECK` strict semantics inconsistent. **Resolved:**
    script runs Android target check before Kotlin (matches docs); explicit skip wins even under
    strict mode; QA doc distinguishes 10 executable modules + `wire.rs` N/A.
16. No separate scope-creep blocker found; minor docs edit in `docs/android-build.md` was
    consistent with alignment.

## Verified-good claims

- SAF listing filter, LocalDir containment, wire/Kotlin literals, headless permission/TooLarge,
  theme PNG byte-identity, coverage numbers, baseline regression gate, and YAML/syntax checks were
  independently confirmed during review; details are in the session record and updated audit §17.
- Device-only Android items, GitHub Actions execution and real mutation scores remain
  **UNVERIFIED**.

## Summary

- 1 blocking, 3 high, 8 medium, 4 low → all resolved or explicitly documented.
