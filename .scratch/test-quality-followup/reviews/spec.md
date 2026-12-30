# Spec-axis review — test-quality follow-up (main..integration/test-quality-followup)

Reviewer: spec-axis subagent (read-only; no repo files modified).
Fixed point: `main` = `81b50704b896e6aacd773d2a299c64ae2c15324d`.
Branch tip reviewed: working tree (HEAD `ead709f`, includes merge commits for the 7 tickets).

## Verdict

**No blocking findings.** All 11 required gap scenarios, the weak-assertion cleanup, the 10-module coverage
expansion, the 468-test / 208-PNG / 24-module counts, the no-golden-change / no-dependency / no-permission
boundary, and the Android UNVERIFIED statements are present and mostly sound. Findings below are
scope/assertion-quality issues rather than missing deliverables.

---

## (a) Missing or partial requirements

### Medium — New/modified tests assert persisted storage keys despite the spec's explicit "no storage-key assertions" rule

- Spec `.scratch/test-quality-followup/spec.md:79`: "新增测试不引入内部 element key 前缀、私有状态或存储键断言，无法迁移的旧测试在审计文档中记录为已知债务但不扩散到新测试。"
- User Story 25 (same file): "而不是使用可访问角色/名称、可见文本、状态、几何、文件字节或 PNG".
- The new ticket-04 tests added in `tests/headless_theme_picker.rs` assert `KEY_THEME_DARK`, `KEY_THEME_LIGHT`,
  and `KEY_APPEARANCE` directly:
  - `partial_settings_write_failure_slot_succeeds_appearance_fails_keeps_memory_and_restart_is_predictable`
    (`tests/headless_theme_picker.rs:1030`, assertions at 1074-1079);
  - `first_run_gate_fixed_light_selecting_dark_theme_switches_appearance_and_persists_across_restart`
    (`:1524`, 1572-1573);
  - `revoked_gate_fixed_dark_selecting_light_theme_switches_appearance_and_persists_across_restart`
    (`:1610`, 1661-1665).
- The modified `pending_theme_file_results_are_polled_without_losing_in_memory_state`
  (`tests/headless_theme_files.rs:405`) adds multiple `stored_themes(&store)` / `stored_themes_opt(&store)`
  assertions keyed on `KEY_CUSTOM_THEMES` (470, 489, 515) on top of observable radio/status assertions.
- Mitigation/context: ticket 04 explicitly asks for "持久化槽为新值而外观为旧值或默认" and the restart
  assertions are also present and observable, and existing theme tests already used these key constants.
  However the design doc identified "主题测试直接读…存储 key" as internal coupling to remove, and the audit
  (§37–§39) never records this as retained known debt. At minimum this should be documented as an accepted
  exception; ideally persistence should be asserted via restart-visible behaviour rather than key reads
  (except the minimal `AppearanceWriteFailureStore` hook needed to inject the failure).

### Medium — CRAP baseline refresh touches 4 functions not changed in this branch, beyond the spec's narrow exception

- Spec line 81: "不更新或清理历史 CRAP 基线（除非新增/改动函数使基线按规则必须刷新时，仅刷新被改动函数并审阅 diff）".
- `quality/crap-baseline.json` diff updates 5 entries. Only one is for a function changed by this branch
  (`LibrarySession::confirm_dialog`, ticket 02 at `src/library_session.rs:542`). The other four are existing
  `main` functions whose baseline records were already stale before this branch:
  - `src/library.rs` `theme_selector_dialog` (line 2097→2112, CC 8→10, CRAP 8→10)
  - `src/sheet.rs` `settings_gear_layer` (CC 2→3)
  - `src/surface.rs` `AppSurface::open_exclusive` (CC 5→6)
  - `src/surface.rs` `AppSurface::open_theme_selector` (CC 4→5)
- This is honestly documented in `docs/amarkdown-audit.md` §39 (1178-1193) and `docs/qa-process.md:144`, and it
  does not clear the 54 `src/` CRAP >10 debt entries nor relax the ≤10 threshold. Still, the literal spec rule
  only permits refreshing *changed* functions; refreshing 4 inherited-baseline regressions is scope beyond
  that exception (it also raises the baseline's CC≥10 count 38→39 for `theme_selector_dialog`).

### Low — Unmigrated pre-existing private-state / internal-key tests are not recorded as known debt

- Spec line 79: "无法迁移的旧测试在审计文档中记录为已知债务但不扩散到新测试。"
- Ticket 05 also asks to clean up internal coupling in motion tests and avoid private state/internal keys in
  new/modified tests. The motion tests were cleaned (verified below), but existing unmigrated tests still
  contain the design-identified coupling and the audit's §37–§39 never lists them as known debt:
  - `tests/headless_android_shell.rs:291,304,328` read `rt.state.surface.screen()`; `:329` reads
    `rt.state.session.doc()`.
  - `tests/headless_a11y.rs:740` reads `s.image_session.error()` directly from state.
  - Numerous `by_key(...)` / `file-card-*` internal-key assertions remain in `tests/headless_a11y.rs`,
    `tests/headless_android_shell.rs`, `tests/headless_code_blocks.rs`, etc.
- These files are unmodified by the branch, so this is a documentation/partial-cleanup gap rather than a new
  regression; the spec required recording unmigrated old debt in the audit.

### Low — Ticket 03 custom-source return-state test does not actually exercise the custom-source return path

- Ticket 03 criterion: "删除当前笔记前使用过活动块编辑与自定义块源码入口，删除后打开另一篇笔记断言无旧活动块/选区/源码返回残留。"
- `deleting_current_note_after_custom_source_entry_clears_return_and_selection`
  (`tests/headless_instant_preview.rs:1018`) opens the custom-source editor, asserts the selection, then presses
  `BACK` (`:1050`) directly to the library. It never presses 预览 (`show_preview_action`), so
  `finish_custom_source_return` is never exercised; and when the reopened note later enters Source via the
  preview `SOURCE` button (`:963`, helper `assert_clean_instant_preview_after_delete`), `enter_edit` clears the
  custom return state first (`src/app.rs:1024`). Also `back_to_library` (`src/app.rs:853`) and `open_note`
  (`:821`) both call `instant.reset()`, which clears `source_return`.
  Result: the test cannot fail if a stale `source_return` survived into the new note unless it somehow
  manifested as focus/selection on open; the "源码返回残留" claim is weakly asserted. It does still assert
  clean preview/no active block/no inherited selection after delete+reopen.
- Similarly, the custom-source test never edits the custom block before deleting (only opens the entry), and
  the inline-edit deletion test also leaves via BACK before deleting (which is the only UI path to delete).

### Low — Ticket 05 threshold regression waits 1.6 s before every motion assertion

- Ticket 05: "动效保护随最新源码同步切换" and "运行中编辑跨越…并撤销后状态一致".
- `inline_edit_across_motion_thresholds_and_undo_updates_protection`
  (`tests/headless_theme_motion.rs:1351`) advances 1.6 s after every edit/undo before calling
  `assert_motion_static`/`assert_motion_running` (e.g. 1385-1393, 1403-1411, 1421-1429, 1439-1447). That is
  after the 1.5 s typing pause and after the autosave debounce. It still fails if protection only reflected
  the initial file size (so it is not vacuous), but it cannot distinguish immediate live-source sync from
  sync-after-autosave/after-typing-deadline. Checking right after the edit (or at least before 1.5 s) would
  match "随最新源码同步切换" more precisely.
- The byte/char boundary values themselves are correct and strong: 65,535 vs 65,536 UTF-8 bytes, 29,999 vs
  30,000 Unicode chars, both up and down plus undo/redo and exact disk bytes.

### Low — Ticket 04 pending theme-file test does not cover export-while-import-pending

- Ticket 04 criterion: "主题文件 pending 挂起时二次操作与关闭后迟到结果生命周期按既有语义验证，不覆盖/不并发/不改变主题集合。"
- Extended `pending_theme_file_results_are_polled_without_losing_in_memory_state`
  (`tests/headless_theme_files.rs:405`) covers: repeated import while import pending; repeated export while
  export pending; import while export pending; close+late open result; close+late save result; fresh import/
  export after reopen discarding stale completed results. It does not test export while an import is pending
  (though no custom theme exists at that point in the fixture, and both paths share the same
  `theme_file_pending()` guard). Acceptable coverage, minor asymmetry.

### Low — Ticket 01 copy/share test does not assert selection/caret preservation

- User Story 6 / ticket 01 mention not losing preedit or changing selection/focus. The new test
  (`tests/headless_instant_preview.rs:469`) verifies clipboard/share content contains pending text + IME,
  textbox text remains, share sheet closes, focus returns to the share trigger, draft autosaves, and
  subsequent editing works. It does not assert the active block's caret/selection is preserved after the
  share sheet closes (it refocuses the textbox manually). Ticket 01's checklist wording ("活动块、草稿和后续
  编辑保持正常") is satisfied; the stricter User Story 6 selection wording is only partially checked.

---

## (b) Scope creep / unasked-for changes

- **No accidental golden PNG / manifest / dependency / permission / network changes.** Verified:
  - `git diff 81b5070 -- tests/snapshots/theme` shows only `tests/snapshots/theme/README.md` (4+/2-, counts
    prose); actual PNG tree has 208 files and no diffs.
  - No diff in `Cargo.toml`, `Cargo.lock`, `AndroidManifest.xml`, `android/`, `src/android.rs`, `src/wire.rs`,
    `scripts/check.sh`, `scripts/mutants.sh`, `.github/workflows/mutation.yml`.
  - `.github/workflows/ci.yml` changes are step-name text only (`148`→`208` golden snapshots, `14`→`24` core
    modules).
- **Production source changes are 3 minimal fixes**, justified by the spec's bug-fix clause
  (`.scratch/test-quality-followup/spec.md:113`: "若 11 项补测中发现真实行为缺陷…先建立最小失败回归再修复，
  并在提交信息中写明假设与 red→green 证据"):
  - `src/instant.rs:850-865` (exclude document-leading UTF-8 BOM from editable block source) — red→green
    documented in commit `e0c4ffa` and test comment at `tests/headless_instant_writing.rs:1474-1478`.
  - `src/library_session.rs:542-555` (preflight `root.sync()` before confirming a mutating dialog) —
    red→green documented in commit `efbe74f` and test comments at
    `tests/headless_library_actions.rs:1073,1130`.
  - `src/app.rs:431-433,455` (drain stale platform open/save result before a fresh request) — red→green
    documented in commit `65eb84a`.
  None changes default layout/visuals/permissions/network/dependencies.
- **`tests/common/mod.rs:228-258,362-370`** adds `rename_calls`/`delete_calls` counters to the existing
  `TestBackend` seam. Spec says "不新增测试接缝"; this extends the existing `TestBackend` rather than creating
  a new seam, and is used for the ticket-02 "provider 不被调用" assertion. Low-risk, but worth noting as the
  only test-harness API addition.
- **`tests/theme_motion_protocol.rs`** adds `MOTION_FPS == 30.0` and byte-threshold toggle/shrink assertions to
  existing protocol tests; explicitly allowed by spec ("确需引擎级断言，迁入既有协议测试"), and documented in
  audit §37.
- **`quality/crap-baseline.json`** refresh includes 4 non-branch functions (see Medium above) — the main
  out-of-branch diff not asked for by tickets 01–05, though ticket 07's "CRAP 基线不退化" forced a decision
  and the audit discloses it.
- Docs updated are in-scope (`README.md`, `AGENTS.md`, `docs/qa-process.md`, `docs/amarkdown-audit.md`,
  `docs/test-quality-followup-design.md` pre-implementation snapshot note, `tests/snapshots/theme/README.md`);
  historical audit sections and `.scratch` tickets/spec were not edited.

---

## (c) Implemented but weak / wrong / vacuous assertions

1. **Ticket 03 deletion test's source-return assertion is weak** (see Low above):
   `tests/headless_instant_preview.rs:1018-1061` + helper `:921-974`. `back_to_library`/`open_note` both call
   `instant.reset()` (`src/app.rs:821,853`), clearing `source_return`, and the helper's Source-entry assertion
   goes through `enter_edit`, which calls `clear_custom_source_return()` (`src/app.rs:1024`), so the test can't
   detect a stale `source_return` unless it leaked into focus/selection on open. It also never modifies the
   custom block or returns via 预览.
2. **Ticket 05 threshold test's timing masks live-vs-deferred sync** (see Low above):
   `tests/headless_theme_motion.rs:1385-1447` always waits 1.6 s before checking motion. Not vacuous (fails
   against initial-file-only protection), but weaker than "随最新源码同步切换".
3. **Ticket 03 inline/edit deletion test doesn't verify stale custom-return state via a real return cycle** and
   only checks old text absence + no active editor + collapsed Source selection; the helper also only checks
   "active block group ordinal 2" absent rather than "no active block anywhere", though the
   `BLOCK_EDITOR_LABEL` textbox absence covers all ordinals. Good enough for active-block residue.
4. **Ticket 01 copy/share selection preservation not asserted** (Low above): text and IME content are asserted
   exactly, but caret/selection preservation is not; `share` trigger focus is asserted rather than active-block
   focus/selection restoration (share sheet closes and focus returns to trigger by design).
5. **Storage-key assertions in new tests** (Medium above) are an implementation-coupled assertion style the
   spec explicitly told new tests to avoid. The observable restart assertions already cover the behavior.
6. **Doc claims about ephemeral artifacts**: `docs/qa-process.md:144` and audit §39 cite LCOV/report files under
   `/tmp/opencode/amarkdown-target-tq-07/coverage/`; that directory no longer exists on this host (only
   `/tmp/opencode/tq-07-*.log` remains). The logs do contain the full results and match the recorded table, so
   the claims are reproducible from logs, but the exact artifact paths are currently stale. Low/nit.

Things that are **strong and correct**:
- Weak OR assertion was genuinely replaced by exact source/disk equality:
  `tests/headless_theme_motion.rs:949-983` (old `starts_with(before) || contains('新')` → exact
  `textbox_text(&rt) == edited` and disk bytes == edited).
- Motion test metadata/private-state cleanups are real: diff removes `loop_phase`, `animating()`,
  `presentation_count`, `rt.state.surface`, `rt.state.session`, `next_wake`; new helpers use accessibility
  `presentation` role + parent links + geometry poses (`:156-199,211-246,370-386`) and settings UI/restart.
  Grep over `tests/headless_theme_motion.rs` finds no remaining `loop_phase`/`animating()`/`presentation_count`/
  `rt.state` usage; only `||` left is numeric delta helper logic.
- New ticket 01 CRLF+BOM test asserts exact full-file bytes, BOM at start, no bare LF, undo/redo exact bytes,
  both format toolbar and multi-line slash snippet (`tests/headless_instant_writing.rs:1473-1570`).
- New corrupt-paste test asserts alert role + a11y text, unchanged source/disk, no image, focus stays on editor,
  no SAVING/autosave, no extra navigation, and preserves an existing unsaved draft
  (`tests/headless_instant_writing.rs:1648-1770`).
- Ticket 02 stale-row test uses whole-tree byte snapshot equality (no recreation/misdelete), role=alert
  NotFound, dialog stays open, siblings/tree still usable (`tests/headless_library_actions.rs:985-1051`).
- Ticket 02 revoked-confirm tests assert zero provider call attempts (`TestBackend` counters increment before
  `check_ready`), gate takeover, dialog cleared, full-tree unchanged, and unchanged library listing after
  restore (`:1054-1165`).
- Ticket 04 gate cross-category tests check both directions (first-run fixed light→dark and revoked fixed
  dark→light), immediate appearance radio, palette application on gate/settings, persistence, and restart
  (`tests/headless_theme_picker.rs:1524-1699`).
- Ticket 04 partial settings failure test checks slot persisted/appearance old, in-memory dark palette/radio,
  non-focusable `role=alert` theme-write-failed notice, settings stays open, predictable restart
  (`tests/headless_theme_picker.rs:1030-1113`).

---

## (d) Checklist against spec/diff/doc/tests

### 11 gap scenarios — all present (mapping)

| # | Scenario (spec Implementation Decisions item) | Test location |
| --- | --- | --- |
| 1 | Pending text/IME copy + share | `tests/headless_instant_preview.rs:469` |
| 2 | CRLF+BOM format/slash + undo/redo exact bytes | `tests/headless_instant_writing.rs:1473` |
| 3 | Theme import/export pending repeated + late results | `tests/headless_theme_files.rs:405` (extended existing) |
| 4 | Stale row after external delete rename/delete | `tests/headless_library_actions.rs:985` |
| 5 | Partial settings write failure (slot OK, appearance fail) | `tests/headless_theme_picker.rs:1030` |
| 6 | Revoked permission while confirm dialog open | `tests/headless_library_actions.rs:1054,1112` |
| 7 | Revoke during instant pending autosave + recover/retry | `tests/headless_instant_preview.rs:848` |
| 8 | Delete current note after inline/custom-source, open clean note | `tests/headless_instant_preview.rs:977,1018` |
| 9 | Corrupt clipboard image paste | `tests/headless_instant_writing.rs:1648` |
| 10 | Inline edit across/down 64 KiB + 30k chars + undo | `tests/headless_theme_motion.rs:1351` + protocol `tests/theme_motion_protocol.rs:87-99` |
| 11 | First-run/revoked gate cross-category theme + restart | `tests/headless_theme_picker.rs:1524,1610` |

All go through the single headless app seam (`tests/common` + `State`/`Runtime`); no new UI seam; no private
State fields in new tests (except storage-key observations in ticket 04, and public `State` methods).
Necessary protocol additions are registered in `docs/amarkdown-audit.md` §37.

### Weak-assertion cleanup

- OR assertion fixed (`tests/headless_theme_motion.rs:949-983`). ✔
- Motion test engine metadata/private-state reads removed and replaced with tree/pose/geometry/focus
  observations (`tests/headless_theme_motion.rs:154-246`, diff verified); `MOTION_FPS`/byte-threshold moved into
  `tests/theme_motion_protocol.rs` and documented in audit §37. ✔
- Remaining old private-state/internal-key tests not documented as known debt — see Medium/Low findings.

### Coverage expansion / measurement table

- Fresh LCOV evidence: `/tmp/opencode/tq-06-first-coverage.log`, `/tmp/opencode/tq-06-final-coverage.log`,
  `/tmp/opencode/tq-07-coverage.log`; run at code containing tickets 01–05 (`6723e08`) and again after gate
  expansion (`tq-07`), 41 suites/468 tests, `RC=0`, `[coverage] OK: 23 executable core modules >= 80.0% line
  coverage (wire.rs N/A)`.
- `scripts/coverage.sh:106-111` targets list has exactly 24 modules (13 existing + 10 new + wire); `wire` is
  the only `allowed_no_code`; zero-DA non-wire modules fail (`status = LOW` when `not total`); `android.rs` is
  not in targets. CI step name, README, AGENTS, qa-process, audit all say 24 = 23 executable + `wire.rs` N/A.
- Audit §38 table (`docs/amarkdown-audit.md:1073-1108`) matches the `tq-07-coverage.log:796-823` values
  exactly for all 23 executable modules + wire N/A. Every non-Android executable module measured ≥80% (lowest
  `image_picker`/`root` 86.96%). UI glue exclusions documented (`view`, `library`, `editor`, `sheet`, `frame`,
  `palette`, `strings`, `main`) with reasons; all non-gated modules recorded as candidates. Note judgment call:
  design doc §7 listed `sheet`/`frame` as example candidates and both measure ≥98%, but audit explains why
  they are pure layout glue; defensible under spec's "非纯 UI 胶水" criterion.
- Spec asked "在最新 `main` 上…在 01–05 新测试落盘后…生成新鲜 LCOV": `6723e08` is on the integration branch
  descending from `main` (`main` is ancestor) and contains tickets 01–05; later `tq-07` rerun covers current
  tests. Meets intent (not a literal checkout of branch `main`, which would lack the new tests).

### Authoritative counts and docs

- `grep -rn '#\[test\]' tests/ src/ | wc -l` = **468**; `/tmp/opencode/tq-07-check.log` sums
  `test result: ok` = **468 passed / 0 failed / 0 ignored** across 42 result lines (41 suites + doc-tests 0).
- Golden PNGs: **208** files under `tests/snapshots/theme`; no PNG diffs vs `81b5070`; golden test
  `theme_snapshot_baselines_match_png_and_tree ... ok` in check log.
- Counts/24-module wording synchronised in `README.md`, `AGENTS.md`, `docs/qa-process.md`,
  `docs/amarkdown-audit.md` top authority note + §37–§39, `tests/snapshots/theme/README.md`, CI step names.
  Historical sections/counts retained (audit top note replaced only; §37–§39 appended). `.scratch` tickets/spec
  untouched.
- Test-file counts in README/qa-process match actual: instant_preview 33, instant_writing 17,
  library_actions 24, theme_picker 14, theme_files 7, theme_motion 12, theme.rs 18 (208 snapshots).
  Ticket additions: 01 +3, 02 +3, 03 +3, 04 +3, 05 +1 = 13 (455→468).

### CRAP / mutation / secret scan / Gherkin / e2e / Android

- **CRAP**: no script change; `--base 81b5070` logs show changed-function gate `0 of 4 touched functions
  score above 10`, baseline regression initially failed 5 regressed (`tq-07-crap.log`), then after targeted
  baseline refresh (`tq-07-crap-after.log`) `0 regressed`, `[crap-gate] OK: changed functions <= 10 and no
  baseline regression`. Baseline still 1,011 entries; 54 `src/` CRAP >10 untouched; 39 CC≥10 noted. The 4
  non-branch baseline entries refresh is the Medium scope finding above.
- **Mutation**: `scripts/mutants.sh` and `.github/workflows/mutation.yml` unchanged; still 5 modules
  (`outline/find/format/stats/settings`) report-only; docs/qa-process mark real score **UNVERIFIED**. ✔
- **Secret scan**: no script/CI gitleaks/check.sh change; `offline_audit`/`zh_cn_strings_audit` logs pass;
  ADR 0003 and qa-process §4 retain reopening conditions. ✔
- **Gherkin/e2e**: no Cucumber runner, no e2e/instrumentation deps/workflows; only G/W/T doc mapping added to
  qa-process §3. ✔
- **Android UNVERIFIED**: audit §39 (`docs/amarkdown-audit.md:1207-1210`) explicitly states SAF/IME/TalkBack/
  SharedPreferences/theme touch+performance/background lifecycle remain UNVERIFIED and points at
  `docs/android-saf-manual-verification.md` §11/§16–§19; qa-process lines 29, 187 and README line 90 also keep
  UNVERIFIED. Full `scripts/check.sh` log shows Android target check OK and Kotlin `6 app + 23 Rune host → 135
  classes` (not device verification). ✔
- **No new UI strings/permissions/deps**: no `src/strings.rs` change; no new manifest permission/Cargo/network
  changes; CJK fixture literals covered by existing `zh_cn_strings_audit` (5 passed per log). ✔

---

## Suggested follow-up (prioritized, optional)

1. Either replace new storage-key assertions with restart/observable assertions (keeping only the minimal
   failure-injection hook) or record an explicit exception/known-debt note in audit §37/§39 (Medium).
2. In ticket 03 custom-source deletion test, actually create/edit via custom source, return via 预览 to set a
   live return target, then delete/reopen and assert no stale return/scroll/focus (Medium test-strength).
3. Record the pre-existing unmigrated private-state/internal-key tests as known debt in audit §37 or §39 per
   spec line 79 (Medium/Low).
4. Consider whether the 4 non-branch CRAP baseline entries should be noted as a deliberate exception to spec
   line 81 or split into a separate baseline-maintenance change (Medium/Low).
5. Optionally tighten ticket 05 threshold assertions to check protection immediately after edit before 1.6 s,
   and add the export-while-import-pending direction in ticket 04 (Low).
