# Standards-axis review — `integration/test-quality-followup` vs `main` (`81b5070`)

Read-only review of the full diff (`git diff --merge-base main`), untracked files (none), and commit messages. Standards sources read: `CODING_STANDARDS.md`, `AGENTS.md`, `README.md` Verification/testing, `docs/qa-process.md`, `docs/agents/*`, `GLOSSARY.md`, ADRs 0001–0003, `docs/test-quality-followup-design.md`, `.scratch/test-quality-followup/spec.md` and tickets 01–07, plus existing test conventions.

Overall: the branch is clean on production-code standards and the 13 new tests cover all 11 spec gaps through the single headless seam with strong observable assertions. The issues found are mainly documentation-claim accuracy and residual internal-key test coupling.

## 1. Documented-standard / spec violations

### M1 — Medium: new/modified tests assert settings storage keys (CODING_STANDARDS “Avoid asserting internal keys…”; spec User Story 25 / Implementation Decisions line 79 “新增测试不引入…存储键断言”)

`CODING_STANDARDS.md` says feature tests should assert observable behaviour and “Avoid asserting internal keys, private state or view internals”. The follow-up spec is stricter: User Story 25 says “新增或修改的测试不依赖内部 element key 前缀、私有 `State` 字段或存储键来断言功能结果”, and decision line 79 says “新增测试不引入内部 element key 前缀、私有状态或存储键断言”. The design (§6/§7) explicitly listed storage-key reads as weak assertions to remove/migrate or record as known debt.

Violations in new assertions:

- `tests/headless_theme_picker.rs:1075-1079` (`partial_settings_write_failure_slot_succeeds_appearance_fails_keeps_memory_and_restart_is_predictable`): asserts `backing.get(KEY_THEME_DARK)`, `KEY_THEME_LIGHT`, `KEY_APPEARANCE` directly.
- `tests/headless_theme_picker.rs:1572-1573` (`first_run_gate_fixed_light_selecting_dark_theme_switches_appearance_and_persists_across_restart`): asserts `store.get(KEY_THEME_DARK)` / `KEY_APPEARANCE`.
- `tests/headless_theme_picker.rs:1662-1665` (`revoked_gate_fixed_dark_selecting_light_theme_switches_appearance_and_persists_across_restart`): asserts `store.get(KEY_THEME_LIGHT)` / `KEY_APPEARANCE`.
- `tests/headless_theme_files.rs:454,470,489,515` (expanded `pending_theme_file_results_are_polled_without_losing_in_memory_state`): new `stored_themes_opt`/`stored_themes` assertions; those helpers read `KEY_CUSTOM_THEMES` directly (`tests/headless_theme_files.rs:120-123,518-522`).
- The new gate tests also seed state through `store.set(KEY_APPEARANCE, …)` (`tests/headless_theme_picker.rs:1036,1528,1613`), extending the same key coupling.

The same tests already contain observable alternatives (restart palette/checked radios, imported card presence, notices/status), so the raw store-key assertions are removable/redundant. Also, `docs/amarkdown-audit.md` §37 records the motion metadata cleanup but does **not** record storage-key assertions as known debt (design required recording unmigrated old tests rather than spreading coupling into new tests).

This is a reviewer judgement standard, not machine-enforced, but it is explicit in both the repo standard and the spec.

### D1 — Low/Medium: factually false verification claim in audit §39

`docs/amarkdown-audit.md:1160-1161` claims:

> `git diff 81b5070 -- tests/snapshots/theme` 为空（相对跟进前基线零变更，无新增/缺失路径）

That command is not empty: this diff modifies `tests/snapshots/theme/README.md` (+4/−2). The intended claim is true only for PNGs (`git diff main -- 'tests/snapshots/theme/**/*.png'` is empty; 208 PNGs byte-identical). Please correct the claim to say PNGs only or `-- '*.png'`.

### D2 — Low: audit §37 overstates the timing assertion of the new threshold test

`docs/amarkdown-audit.md:1056` says `inline_edit_across_motion_thresholds_and_undo_updates_protection` asserts “50/450ms 可观察姿态变化/静止”. That test only uses `assert_motion_running` / `assert_motion_static`, both of which sample poses across 450 ms (`tests/headless_theme_motion.rs:1351-1471`); the 50 ms checks live in other motion tests (`assert_poses_advance`). Minor wording inaccuracy.

### D3 — Low: docs-claim traceability gaps (CODING_STANDARDS “Docs claims are executable”)

- `docs/qa-process.md:15` (boundary matrix row) and `:163` (G/W/T row) claim the theme import/export pending repeat/late-result behaviour is tested in `tests/headless_theme_files.rs` without naming the concrete test (`pending_theme_file_results_are_polled_without_losing_in_memory_state`). The standard asks claims to name a concrete test; naming the file only is weak traceability.
- `README.md:79-82,545` describe the new behaviours only by counts/summaries, not concrete test names; the G/W/T mapping (§3) was updated for instant-preview/motion/theme tests, but the new library stale-row/revoked-confirm and partial-settings-failure scenarios appear only in the §1 matrix, not in the §3 G/W/T table, while audit §39 claims the G/W/T mapping was synced.

## 2. Baseline smells (Fowler ch. 3, judgement calls)

### S1 — Duplicated Code (low)

- `tests/headless_instant_writing.rs:1658-1663` and `:1738-1743`: identical corrupt-PNG fixture construction + `ClipboardImage::from_png` repeated in both halves of the same test; extract a small helper. Also duplicate `assert!(!has_text(&rt.elements(), strings::SAVING))` at `:1709` and `:1718`.
- `tests/headless_theme_picker.rs:1524-1607` vs `:1610-1699` (first-run light→dark vs revoked dark→light gate tests) are near-mirror ~80-line blocks; `assert_gate_palette` was extracted but the launch/select/assert/restart skeleton is duplicated. Same shape in `tests/headless_library_actions.rs:1054-1110` vs `:1112-1171` (revoked rename vs delete). Explicit duplication is defensible for acceptance tests, so this is a judgement call, not a blocker.
- `src/library_session.rs:545-554` restates the `root.sync()` + non-`Ready` + `reset_unauthorized` shape from `sync_folder` (`:322-339`); small enough today, but could share a preflight helper if it recurs.

### S2 — Fragile literal geometry heuristics (judgement call; spec Testing Decisions line 88 warns against fragile layout incidental values)

`tests/headless_theme_motion.rs:156-209`:

```rust
fn ornament_present(rt: &Runtime<State>) -> bool {
    decor_subtree(rt).iter().any(|element| {
        element.role == "presentation" && element.rect[2] > 50.0 && element.rect[3] < 120.0
    })
}
```

plus `decor_subtree` selecting the largest-area non-exiting `presentation` root. These are observable element-tree values (better than removed engine metadata), but the magic `50.0`/`120.0` box thresholds are incidental layout constants that can silently misidentify or break on layout changes. Prefer a stable role/name marker or named constants with rationale.

No other Fowler smells of note (no Middle Man/Refused Bequest/Repeated Switches/Speculative Generality found; doc multi-file sync is mandated by the cross-surface docs standard).

## 3. Test-quality / coverage / internal-coupling assessment

- All 11 spec gaps are covered by the 13 net-new tests, all via the single headless app seam (`tests/common`), except the explicitly allowed protocol updates in `tests/theme_motion_protocol.rs` which are registered in `docs/amarkdown-audit.md` §37. No new test seam was added.
- Strong observable assertions are used throughout:
  - pending inline text/IME copy+share exact clipboard/`FakeSharer` bytes, focus, active block, disk timing (`tests/headless_instant_preview.rs:469-637`);
  - CRLF+BOM exact bytes through format/slash + undo/redo (`tests/headless_instant_writing.rs:1473-1645`);
  - corrupt paste alert/accessible name/no mutation/no save/continued editing (`tests/headless_instant_writing.rs:1648-1770`);
  - stale library row inline `NotFound` alert + whole-tree byte snapshot (`tests/headless_library_actions.rs:37-63,985-1052`);
  - revoked-confirm gate + zero provider calls via `TestBackend` counters + tree snapshot (`tests/headless_library_actions.rs:1054-1171`, `tests/common/mod.rs:228-381`);
  - pending inline revoke draft/disk/gate/retry/reopen (`tests/headless_instant_preview.rs:848-934`);
  - delete-current-note state cleanup checks roles/text/focus/collapsed selection (`tests/headless_instant_preview.rs:936-1083`);
  - motion threshold edit/undo exact block+disk bytes and mounted/unmounted/pose checks (`tests/headless_theme_motion.rs:1351-1471`);
  - gate cross-category theme selection palette/radio/restart via observable UI (`tests/headless_theme_picker.rs:1524-1699`).
- Weak-assertion cleanup verified: `tests/headless_theme_motion.rs` no longer contains `animating(`, `loop_phase`, `presentation_count`, `next_wake`, `is_reading`, or `rt.state` assertions (grep clean); OR assertion replaced with exact text+disk equality; `decor_subtree` replaces engine metadata. Remaining weak points: S2 geometry heuristic and M1 storage keys.
- `MOTION_FPS == 30.0` (`tests/theme_motion_protocol.rs:178-181`) is a constant check, not a runtime cadence check; removing `next_wake <= 60ms` from headless means 30 fps scheduling is no longer directly behaviour-tested (pose advancement within 50 ms only proves progress, not cadence). Acceptable trade-off per spec (avoid engine metadata), but worth noting as reduced coverage of the 30 fps contract.
- Bug fixes satisfy the red→green standard: all three production changes have failing regression coverage and rationale:
  - `src/instant.rs:856-863` BOM scan — test comment `tests/headless_instant_writing.rs:1475-1481` + commit `e0c4ffa` body explicitly red→green.
  - `src/library_session.rs:542-554` confirm preflight — test comments `tests/headless_library_actions.rs:1075-1079,1133-1137` + commit `efbe74f` body with pre-fix failure counts.
  - `src/app.rs:433,455` drain stale theme-file results — commit `65eb84a` body names red evidence (`stale completed result must not be applied to the new pending import`) and green after fix; test expanded in `tests/headless_theme_files.rs:405-516`. (Test itself has no red→green comment, but commit rationale satisfies the standard.)
- Partial-settings test encodes the spec-agreed predictable partial persistence (slot key persisted, appearance old/default on restart) and verifies in-memory coordination + non-blocking notice; no source fix was required/claimed. This is consistent with spec line 71/ticket 04, though it is worth knowing the product does not roll back the successful slot write.
- No production UI copy outside `src/strings.rs`, no wire/Android/platform-seam/truncating-write/source-immutability changes in the diff.

## 4. Lightweight verification of docs/tool claims

Verified statically / from retained logs (read-only):

- Test count: `grep -c '^\s*#\[test\]'` totals **468** at HEAD vs **455** at `main` (+13). Per-file counts match docs exactly: `headless_instant_preview` 33, `headless_instant_writing` 17, `headless_library_actions` 24, `headless_theme_files` 7, `headless_theme_motion` 12, `headless_theme_picker` 14, `theme_motion_protocol` 5, `settings_protocol` 14, `offline_audit` 5, `zh_cn_strings_audit` 5, `src/instant.rs` 16, `src/blocks.rs` 10. Ticket breakdown +3/+3/+3/+3/+1 matches `git show --stat` per commit.
- Logs exist and corroborate: `/tmp/opencode/tq-07-check.log` (41 `Running` suites, result lines sum 468, 0 failed; `[android] OK`, `[kotlin] OK … 135 classes`), `/tmp/opencode/tq-07-coverage.log` and `tq-06-*` logs (41 result lines, sum 468, 0 failed; `[coverage] OK: 23 executable core modules >= 80.0% line coverage (wire.rs N/A)`), coverage skip logs and script behavior (`STRICT=1` skip exits 1 — re-verified).
- Coverage script: `bash -n scripts/coverage.sh` and `--help` pass (rc 0); target list has 24 modules = 23 executable + `wire.rs`, matching README/AGENTS/qa-process/CI text; help line range `sed -n '2,13p'` is correct.
- CRAP: JSON parse `main` vs HEAD: entries 1,011 both; CC≥10 38→39; CRAP>10 95 both; `src/` CRAP>10 54 both; exactly 5 entries changed (`theme_selector_dialog`, `LibrarySession::confirm_dialog`, `settings_gear_layer`, `AppSurface::open_exclusive`, `AppSurface::open_theme_selector`), matching audit §39. Logs match claimed `0 of 4 touched`, initial `5 regressed` → after `0 regressed, 14 improved, 195 new, 0 moved, 987 unchanged, 10 removed`, plus 8 skipped changed Rust files / `39 analyzed, 31 in LCOV, 31 matched`. Note the 5-entry refresh includes 4 functions not touched by this branch (pre-existing main changes); audit explains this, but it is a baseline-scope caveat worth retaining in review history.
- Golden PNGs: 208 files, 208 unique SHA-256, total 18,084,095 bytes, min 42,046 / max 137,720 — matches audit §39. `git diff main -- tests/snapshots/theme` changes only `README.md` (+4/−2), no PNGs; so the “PNG byte-identical” claim is accurate and the D1 “diff empty” sentence is not.
- Docs references: all `file.rs::fn` references newly added/updated in docs resolve to existing functions; `cargo fmt --check` rc 0, `git diff --check main` rc 0. Coverage `coverage-report.md`/`lcov.info` artifacts are no longer present under `/tmp/opencode/amarkdown-target-tq-07/coverage`, so the per-module percentages could not be re-derived; only the log end-state pass is verifiable.

## 5. Suggested fixes (in priority order)

1. Remove/replace raw `KEY_*` settings assertions in the new/modified tests with observable UI outcomes (restart palette/radio/card checks, notices, card presence), or explicitly document retained storage-key reads as known debt per design — M1.
2. Fix `docs/amarkdown-audit.md:1160-1161` to scope the empty diff claim to PNGs — D1.
3. Correct “50/450ms” wording for the threshold test (`docs/amarkdown-audit.md:1056`) — D2.
4. Name the concrete pending-theme-file test in `docs/qa-process.md:15/163` and consider adding the new library/partial-settings scenarios to G/W/T §3 — D3.
5. Optional cleanups: extract corrupt-PNG/helper or gate-test setup duplication (S1); replace `ornament_present` magic box thresholds with a stable marker or named constants (S2).
