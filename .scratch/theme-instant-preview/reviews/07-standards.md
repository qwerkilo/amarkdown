# Ticket 07 — Standards Axis Review

- **Repository**: `/mnt/sdcard/Download/amarkdown`
- **Range**: `ad10f9a72` (fixed point) → `b956279` (merge: ticket 07 theme JSON import/export and SAF bridge; implementation `55cad78`)
- **Review type**: read-only standards review. No repository files were modified.
- **Docs/spec read**: `CODING_STANDARDS.md`, `AGENTS.md`, `GLOSSARY.md`, `docs/qa-process.md`, `.scratch/theme-instant-preview/spec.md`, `.scratch/theme-instant-preview/issues/07-theme-json-file-bridge.md`, plus changed README/design/upstream/audit/wire/manual/snapshot README sections.
- **Diff inspected**: all 28 changed files (3,382 insertions / 76 deletions), including `src/theme_file.rs`, `src/app.rs`, `src/surface.rs`, `src/library.rs`, `src/wire.rs`, `src/android.rs`, `src/strings.rs`, `src/theme.rs`, Kotlin `MainActivity.kt` / `SafBridge.kt` / `Wire.kt`, tests, and docs.

## Verdict

**Mostly compliant and technically solid.** The schema validator, import preparation/ID/name rules, UI wiring, notice/pending lifecycle, single injected `ThemeFileIo` seam, cross-language wire constants, and single-headless-seam acceptance coverage are well done. I found **no blocking functional bug in the normal import/export paths**, and all targeted suites I ran pass.

However, I cannot call the change fully clean on the Standards axis because:

1. The known failing full-suite test is being normalized in documentation while `scripts/check.sh` still cannot pass; the prior mitigation (`ad10f9a`) did not actually prevent the failure. It needs a real fix or explicit tracked quarantine, and the checklist must not describe the gate as passing.
2. New Android theme save writes directly to the picker URI with truncate mode (`"w"`) and deletes it on failure, which deviates from the documented non-truncating SAF write standard and from the wire doc's "never overwrites an existing document" claim.
3. Untrusted field/value strings from an imported file are echoed unbounded and unsanitized into the single `role=alert` notice row, which can blow out the layout / freeze the UI and inject control characters into accessibility text.

Remaining findings are low severity: missing token guard on Kotlin cancellation branches, no timeout/recovery for a stuck pending operation, filename uniqueness using `to_lowercase` rather than Unicode Fold, the "ignore leading/trailing whitespace" ticket wording not actually exercised because untrimmed names are rejected, and a few test-gap / duplication / coverage-gate notes.

---

## Findings (prioritized)

### F1 — HIGH (quality gate / documentation integrity): known failing full-suite test is documented as a "flake" while the release checklist still says `check.sh` passes

**Files/lines**
- `docs/amarkdown-audit.md:630` (368/369 pass; labels failure "既有数学沙箱 flake")
- `docs/amarkdown-audit.md:637` (verification says they re-ran with `--skip all_builtin_presets...`)
- `docs/qa-process.md:13` (reports 368/369 honestly), `docs/qa-process.md:116` (checklist: `bash scripts/check.sh` 通过 … 当前本环境已知既有数学沙箱 flake)
- `tests/headless_theme.rs:19-26` (test-only mutex), `:708-712` (monolithic 37-preset × 2-viewport test), `:794-806` (waits for math `img` "a^2")
- `tests/common/mod.rs:63-77` (`pump_until_elements` = 100,000 frame pump, no wall-clock budget; fails if math element never appears)
- `scripts/check.sh:27-30` (`cargo test --offline` is a hard `set -e` step)
- Previous mitigation commit `ad10f9a` only added `THEME_TEST_LOCK` inside `tests/headless_theme.rs` and claimed §23 lock fix (`docs/amarkdown-audit.md:625`).

**Evidence**
- `scripts/check.sh` runs `cargo test --offline` and will exit non-zero on the failing test; the checklist line "`bash scripts/check.sh` 通过（… 当前本环境已知既有数学沙箱 flake 见审计 §27）" describes a command that cannot pass in this environment.
- The failure is reported as reproducible at the exact same `360x640 Tokyo Night (tokyo-night) preview math` point on a clean baseline `ad10f9a` archive (audit §27/line 630). That is deterministic for this host, not an intermittent flake in the usual sense.
- The existing mitigation (`THEME_TEST_LOCK`) serializes tests only within the `headless_theme` test binary; the full-suite failure still occurred after that change. The underlying brittleness is `pump_until_elements` waiting for a Rune math rasterization that aborts at the 250 ms sandbox deadline under load/slow render; no retry, no timeout diagnostic, and a single test covers 37 presets × 2 viewports × every surface.
- Ticket-07-added tests are separate binaries and cargo runs test binaries sequentially, so this is not a ticket-07 regression; their own 7 headless + 1 a11y tests pass (verified below).

**Assessment / required action**
- **Not acceptable as a permanent resolution.** Transparently reporting 368/369 is honest, and it is reasonable to state that the failure is pre-existing and unrelated to ticket 07. But rewriting the release gate to bless a deterministic failing `check.sh` and calling it a flake is not.
- Either fix the root cause (e.g. raise/configure the Rune math sandbox timeout for tests, retry math render, avoid waiting on the rasterizer in this token/surface matrix, or split the 37-preset matrix and isolate/quarantine the math case with a tracked issue and explicit skip), or mark the test `#[ignore]`/quarantined with a documented issue and make the verification command/docs reflect that the gate is deliberately red/skipped. Do not say `bash scripts/check.sh` passes until it does.
- If math rendering is intentionally left as a known environment failure, add a tracked `.scratch/` issue and state the workaround command and why; document that 369/369 is not achieved, not just "368 pass, 1 known flake".

---

### F2 — MEDIUM (hard documented standard + doc overclaim): Android theme export writes directly with truncate mode instead of the temp/backup/rename SAF sequence; wire doc claims "never overwrites"

**Files/lines**
- `CODING_STANDARDS.md:24-27`: "Writes are non-truncating. … Android SAF writes use the temp/backup/rename best-effort sequence (documented device-unverified); never open the target in truncate mode as the first write."
- `android/src/dev/amarkdown/SafBridge.kt:1032-1069` (`onThemeFileSaved` calls `writeAndSync(resolver, uri, bytes)` on the picker-returned URI; on failure calls `deleteDocument(resolver, uri)`)
- `android/src/dev/amarkdown/SafBridge.kt:845-871` (`writeAndSync` calls `resolver.openFileDescriptor(uri, "w")` directly on the target)
- `docs/android-wire-protocol.md:37` (`saveThemeFile` … "never overwrites an existing document")
- `docs/android-saf-manual-verification.md` §14 (only says newly-created document cleanup; device UNVERIFIED)

**Evidence**
- The project's existing `SafBridge.writeFile`/`createFile` paths use temp/backup/rename (`SafBridge.kt:283-385`) and the standard requires that sequence for SAF writes.
- The new theme path opens the user-chosen URI in `"w"` mode (truncating/write mode) as the first and only write. For a normal `ACTION_CREATE_DOCUMENT` provider this is usually a brand-new empty document, so practical risk is low; but if an OEM/provider returns an existing URI (or grants a URI pointing at existing content), this truncates it and then `deleteDocument` on a write failure can delete that existing document. The docs' absolute "never overwrites an existing document" is not enforced by code.
- This is device-unverified by design, but the standard is still a documented hard rule; either use a temp/backup/rename approach (or create temp in the picked parent and rename over the returned URI, with restore on failure), or explicitly document the `ACTION_CREATE_DOCUMENT` new-URI exemption and soften the "never overwrites" guarantee. At minimum, do not claim "never overwrites" without a guard.

---

### F3 — MEDIUM (untrusted input echo / UI robustness): raw imported field names and schema/category values are echoed unbounded and unsanitized into a single alert notice

**Files/lines**
- `src/theme_file.rs:58-75` (`DuplicateField { field: String }`, `UnknownField { field: String }`, `UnsupportedSchema { value: String }`, `InvalidCategory { value: String }`)
- `src/theme_file.rs:82-108` (`ThemeFileError::message()` formats those raw strings via `strings::*`)
- `src/theme_file.rs:150-185` (`exact_fields` puts arbitrary JSON keys into `field_path`)
- `src/theme_file.rs:301`, `:320` (schema/category values from file)
- `src/strings.rs:437-466` (formatters embed the value)
- `src/library.rs:1991-2011` (`theme_notice_row` uses the message as both `.label` and a single wrapping `text(...)` in a non-scrolling fixed row above the scroll area; same row appears in selector/editor/settings at `src/library.rs:2168`, `:2468`, `:2801`)

**Evidence**
- A valid JSON object under the 64 KiB cap can contain an unknown/duplicate key of ~64 KiB, or a `schema`/`category` value of ~64 KiB (including `\n`, `\u0000` etc. after JSON unescaping). `parse_theme_file_bytes` rejects it correctly, but `message()` copies the raw string into the notice, which is rendered in a fixed, non-scrolling row above the scrollable theme list.
- Consequence: extremely long/control-laden error text can dominate the sheet, squeeze the scroll area to zero on 360×640 + keyboard, blow up layout/rendering cost on the UI thread, and produce nonsensical TalkBack labels. Tests only exercise short values (`"extra"`, `"sepia"`, etc.).
- The strict rejection and "no partial state change" behavior are correct; the issue is only the error presentation.

**Recommendation**
- Sanitize/escape control characters and truncate untrusted field/value snippets (e.g. ≤64 chars with ellipsis) in `ThemeFileError::message()` or at construction; consider a generic "unknown field" message without echoing oversized paths, and add a test with an overlong/control-character field/value to the protocol suite and a small-viewport geometry assertion using a long alert.

---

### F4 — LOW: Kotlin cancellation branches ignore the request token, contradicting the audit's stale-result claim

**Files/lines**
- `android/src/dev/amarkdown/SafBridge.kt:946-953` (`onThemeFileOpened`: result/cancel branch writes `CANCELLED` and clears bytes without checking `themeOpenToken`)
- `android/src/dev/amarkdown/SafBridge.kt:1032-1040` (`onThemeFileSaved`: cancel branch writes `CANCELLED` and clears `themeSaveBytes` without checking `themeSaveToken`)
- `docs/amarkdown-audit.md:633` claims "请求 token 防止过期后台结果覆盖新请求"

**Evidence**
- The success/error branches capture and verify the token (`SafBridge.kt:955-958`, `1041-1044`, `1061-1062`), but the early cancel branches do not. A stale cancelled result could overwrite a newer request's `PENDING`/`PICKED`/`SAVED` status or clear a newly saved pending byte array.
- In normal single-picker UI flow this is practically unreachable (the system picker serializes on top of the app and Rust refuses concurrent starts), so severity is low; still, the code and the audit sentence disagree and the guard is trivial to add (capture token before the `if`, verify inside the synchronized block).

---

### F5 — LOW: pending theme-file operation has no timeout/recovery; poll loops every 100 ms indefinitely while selector is open

**Files/lines**
- `src/app.rs:440-471` (`poll_theme_file`: if `take_open_result`/`take_save_result` returns `None`, always `tx.wake_after(100ms)`; no elapsed/cancel)
- `android/src/dev/amarkdown/SafBridge.kt:978-997`, `:1074-1083` (one-shot statuses reset only on next operation/status read)
- `src/app.rs:341-343`, `:351-353` (new import/export clicks silently no-op while `theme_file_pending().is_some()`)

**Evidence**
- If the Activity result is never delivered (Activity destroyed/recreated without preserving result, process edge, or provider/callback mismatch), the Rust pending state never clears while the selector remains open; import/export buttons remain visibly enabled but do nothing and the runtime wakes every 100 ms until the selector/settings close. Closing and reopening the selector is the only recovery (`AppSurface::clear_theme_transients`).
- Existing image-picker polling has a similar pattern, so this is consistent with the codebase; still worth a bounded timeout or lifecycle reset (e.g. clear pending on pause/resume or after N seconds with a readable failure) and a test for closed/stale pending results.

---

### F6 — LOW: suggested-filename uniqueness uses `to_lowercase()` instead of the Unicode case fold used elsewhere

**Files/lines**
- `src/theme_file.rs:364-390`, specifically `:378` and `:384`
- Contrast `src/theme.rs:575-591` (`folded_names_equal` using Rune `Fold` for theme names), which is the app's shared case-insensitivity semantics
- Docs claim "大小写不敏感去重" (e.g. `docs/amarkdown-design.md:136`, `tests/theme_file_protocol.rs:639-656` only tests ASCII "极光")

**Evidence**
- `candidate.to_lowercase()` does not equate Unicode case-fold equivalents such as `ß`/`SS` or `İ`/`i̇`; two custom themes with such names could receive filenames considered distinct in Rust but colliding on a case-insensitive external storage filesystem (the document provider may then auto-rename or overwrite-prompt).
- Severity low (suggestion is a hint; provider ultimately picks the filename), but the repo already has a fold helper; reuse it for consistency.

---

### F7 — LOW (spec wording ambiguity): "同名导入（忽略大小写与首尾空白）" is not literally supported; untrimmed names are rejected instead

**Files/lines**
- `.scratch/theme-instant-preview/issues/07-theme-json-file-bridge.md:3`: "同名导入（忽略大小写与首尾空白）自动生成带「副本」后缀并递增的新名称"
- `src/theme_file.rs:313-317` calls `theme::validate_custom_name_shape`; `src/theme.rs:559-573` returns `ThemeNameError::Untrimmed` for leading/trailing whitespace
- `tests/theme_file_protocol.rs:440-449` explicitly expects `ThemeNameError::Untrimmed`
- `docs/amarkdown-audit.md:631` documents "名称形状（…已 trim…）"

**Evidence**
- A file with `"name": " 极光 "` is rejected as invalid rather than being trimmed/compared against `"极光"` and renamed to a copy. The "ignore leading/trailing whitespace" requirement is therefore only vacuously satisfied for already-trimmed names.
- This is consistent with the shared custom-theme editor rule (ticket 06 requires stored names trimmed), and tests/docs explicitly bless rejection. Still, because the ticket wording explicitly mentions ignoring surrounding whitespace, it should be clarified whether the intended behavior is strict rejection (document that interpretation) or trim-before-compare. I would not block on this, but it is an unresolved requirement ambiguity.

---

### F8 — LOW: documented lifecycle claims lack corresponding headless assertions; new geometry coverage is light/one-theme only

**Files/lines**
- `docs/amarkdown-audit.md:632` and `:635`: describes pending ops cleared on selector/settings/screen/editor/delete/new-op and results applied only while selector open
- `tests/headless_theme_files.rs` (7 tests): checked in full; lifecycle test (`:278-402`) covers notice clear on selector close/reopen; pending test (`:404-447`) completes while selector open only.
- `tests/headless_theme_files.rs:864-959` geometry test loops only `dark = false` and only short names/status notices; no long error notice; doesn't assert copy/new-blank buttons on small+keyboard.

**Evidence / gaps**
- No test for: closing selector / switching screen / opening editor or delete-confirm while a pending operation exists and then delivering the stale result (should be ignored); cancel clearing a previous alert; pending `Cancelled`/`Failed` outcomes; long/control error notice geometry; dark-theme viewport geometry of the new selector actions; exported theme surviving an actual restart against the same store (store bytes parse is covered, and ticket 06 covers custom-theme restart, so low risk).
- The implementation looks correct for these paths (`AppSurface::clear_theme_transients` in `src/surface.rs:162-165`, selector check in `src/app.rs:448`/`:461`), but per `CODING_STANDARDS.md:47-50` docs sentences claiming covered behavior should name a test whose assertions actually prove it. Either add these assertions or scope the docs sentence to what the named tests prove.

---

### F9 — LOW (process/smell): new `src/theme_file.rs` pure-logic module is outside the coverage gate; some duplication

- `scripts/coverage.sh:103-104` enforces a fixed list of 10 executable modules + `wire.rs` N/A; the new 519-line pure-logic `src/theme_file.rs` (validator, import prep, filenames) is not included. `docs/qa-process.md` still correctly says 10 modules, so the docs are accurate, but the new validation logic has no ≥80% line-coverage gate (tests are fairly thorough by inspection). Consider adding `theme_file` (and existing `theme`) to the gate or documenting the exclusion.
- `src/theme_file.rs:225-243` `validate_file_id` duplicates the rules of private `src/theme.rs:532-538` `valid_custom_id`; if one drifts, file validation and persisted settings parsing can disagree. Similarly `theme_file.rs:242-259` `palette_value`/`syntax_value` overlap with `theme.rs:677+` serialization helpers. Low risk, small cleanup opportunity.
- Tests duplicate fixture/theme builders between `tests/headless_theme_files.rs:65-123` and `tests/theme_file_protocol.rs:55-124`; acceptable for independent protocol tests, just a smell.

---

## Focus item 3: assessment of the known math-sandbox failure

- **Verified facts**: the repository contains 369 `#[test]` functions; 148 theme PNGs (8 root 书房 + 140 upstream); ticket 07 adds 16 tests (7 `headless_theme_files`, 7 `theme_file_protocol`, 1 `saf_protocol`, 1 `headless_a11y`); `wire_protocol` added no test count. No PNG files changed in the range.
- **Ticket-07 relationship**: The failing test is the pre-existing `tests/headless_theme.rs::all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit`; ticket 07 does not touch it or its inputs. Cargo runs test binaries sequentially, so the new tests do not add concurrent load during that binary. It is fair to say it is not a ticket-07 regression.
- **Acceptability**: As a *known pre-existing failure*, documenting 368/369 transparently in the audit/QA matrix is honest. As a *released gate*, it is not acceptable to rename it "flake" and edit the release checklist to imply `scripts/check.sh` passes: the command actually exits non-zero, the failure reproduces deterministically on this host/baseline, and the earlier `THEME_TEST_LOCK` mitigation demonstrably did not resolve the full-suite failure. A real fix (or an explicit, tracked quarantine with an issue and documented skip command) is needed; the checklist should say the gate is blocked, not "passes with known flake".
- **Docs phrasing recommendation**: keep "369 tests; 368 pass; 1 known failure in baseline math test (not green)" and remove `check.sh` from "passing" until fixed; do not label a reproducible baseline failure as flaky without evidence of intermittent pass.

---

## Clean / compliant areas checked

- **Single headless app seam**: New user-visible acceptance tests (`tests/headless_theme_files.rs`) launch via `tests/common` (`TempRoot`, `State::with_settings(...).with_theme_file_io(io)` + `launch_state_in`) and assert roles/accessible names/help/visible text/focus/geometry/store bytes. No reads of internal element keys or private state in the new tests. Supplementary pure protocol/schema tests (`tests/theme_file_protocol.rs`, new `tests/saf_protocol.rs` test, extended `tests/wire_protocol.rs`) are explicitly listed in `docs/amarkdown-audit.md` §27 and README.
- **No hardcoded expected theme hex**: New tests derive action/theme colours from `StudyPalette`/fixture inputs (`fixture_hex`, explicit custom-theme input colours such as `#123456`, `#13579b`); colour assertions compare against the fixture input or `StudyPalette` fields, not built-in expected theme hex.
- **Schema strictness** (`src/theme_file.rs`): raw 64 KiB cap before decode (exact 64 KiB allowed, size precedence over UTF-8), strict UTF-8, JSON syntax errors with line/col, trailing content rejection, root non-object rejection, exact 7 root fields, duplicate detection after escape decoding, unknown fields at root/palette/syntax with paths, all 13 palette + 17 syntax fields required and each validated opaque `#rrggbb` (uppercase accepted, lowercase output), types checked, schema literal/version, category `light`/`dark` case-sensitive, ID empty/64-byte/shape/built-in-reserved, shared name shape validation; all errors map through `src/strings.rs`. Tests in `theme_file_protocol.rs` cover missing/unknown/duplicate/type/colour/limit/UTF-8/JSON/name/id/schema/version/category.
- **Import semantics**: `prepare_imported_theme` uses shared Unicode-Fold same-category uniqueness including built-ins, deterministic `副本`/`副本 N` increment, preserves free IDs, allocates next free `custom:N` on collision, never overwrites existing themes; `apply_theme_import` rejects whole-file errors before any state change, appends to category via `upsert_custom_theme`, does not touch slot keys, retains in-memory theme + shows `THEME_WRITE_FAILED` alert on settings write failure. Tests: `import_and_export_round_trip...`, `pending_theme_file_results...`, `same_name_imports...`, `invalid_unreadable...` (16 cases), `import_settings_write_failure...`.
- **Export semantics**: uses current saved `custom_themes` entry, lossless round-trip bytes (`parse_theme_file_bytes(export bytes) == theme`), sanitized/default/unique suggested filenames, failure/cancel status handling, UI export action only on custom cards (built-ins have no edit/export/delete). Tests: `export_uses_current_colours...`, protocol filename tests.
- **UI / notice / a11y**: selector actions fixed above scroll, import button role=button/focusable/help, card export button role=button/label with theme name, notice row role=status for success and role=alert for failure, label+visible text, cleared on selector/settings/screen/editor/delete/start-new lifecycle; existing sheet focus return and Escape behavior preserved. `tests/headless_a11y.rs` audits both themes; geometry test covers 390×844/360×640 with 0/300/240pt keyboard inset for selector/import/export/notices/Return/Escape/focus return.
- **Platform seam / Android isolation**: `ThemeFileIo` is a single injected trait; host default `UnavailableThemeFileIo`, Android default cfg-gated `AndroidThemeFileIo`; `src/theme_file.rs` has no Android/JNI/network dependencies. Kotlin additions use `ACTION_OPEN_DOCUMENT`/`ACTION_CREATE_DOCUMENT`, `CATEGORY_OPENABLE`, `application/json`, read/write URI grants, 64 KiB read cap, request codes `0x5242`/`0x5243` distinct and outside Rune's `0x5255..0x5267`, routed in `MainActivity.onActivityResult` before `super`. JNI signatures match Kotlin `@JvmStatic` methods; existing helpers delete local refs and clear exceptions; unknown wire codes map to safe failure. `docs/android-wire-protocol.md` documents all methods/status codes/request codes; Android device behavior remains clearly **UNVERIFIED** in manual checklist.
- **Cross-language wire consistency**: `src/wire.rs` `theme_file` module and Kotlin `Wire.kt` 11 literals match; `tests/wire_protocol.rs` checks all 44 Kotlin string constants, request code values/uniqueness/out-of-Rune range, `MAX_THEME_FILE_BYTES == 64*1024`. `docs/android-wire-protocol.md` updated in sync.
- **No new permissions/dependencies/network**: manifest unchanged with no `uses-permission`; Cargo.toml/Cargo.lock unchanged; top-level offline audit passes; new zh-CN error/copy strings all in `src/strings.rs` (zh-CN audit passes). No repo files modified by this review.
- **Docs counts / cross-sync**: verified 369 tests, 148 PNGs (8 root/140 upstream), 16 new tests, 44 Wire constants; README/qa-process/design/upstream alignment/snapshot README all updated to 369/§27 while preserving historical 353/341/337 snapshots; snapshot README explains no pixel changes (new controls/notices not in 4-screen scenes); GLOSSARY adds Theme file / Theme file IO; manual verification adds §14 clearly UNVERIFIED. No PNG snapshots changed in the diff.
- **Non-destructive import**: every invalid/cancelled/read-fail/too-large/UTF-8 case leaves existing collection bytes and slot keys unchanged; verified by tests and by code ordering (parse + prepare before upsert). (Export SAF write path caveat is F2.)

---

## Verification performed in this review

- `git diff --check ad10f9a..b956279` → clean.
- `cargo fmt --check` → OK.
- `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-amarkdown cargo clippy --offline --all-targets -- -D warnings` → no issues.
- `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-amarkdown cargo check --offline --target aarch64-linux-android` → passed.
- `bash scripts/kotlin-check.sh` → OK: 6 app + 19 Rune host sources → 113 classes.
- Targeted tests (all passed):
  - `cargo test --offline --test theme_file_protocol --test saf_protocol --test wire_protocol` → 17 passed (3 suites).
  - `cargo test --offline --test offline_audit --test zh_cn_strings_audit` → 10 passed (2 suites).
  - `cargo test --offline --test headless_theme_files` → 7 passed (23.85s).
  - `cargo test --offline --test headless_a11y theme_file_import_export_actions_and_notices_pass_accessibility_audit_in_both_themes` → 1 passed (11 other filtered; 10.82s).
- Static counts: `grep -rn "#\[test\]" tests/ src/ | wc -l` = 369; `find tests/snapshots/theme -name '*.png' | wc -l` = 148 (8 at root); new test counts 7/7/1/1 = 16.
- Did **not** run the full 369-test suite (long-running, includes the known failing math test), per task guidance.
- Repository left clean (`git status --porcelain` empty) after verification; only this report was written under `/tmp/opencode/amarkdown-review/07-standards.md`.
