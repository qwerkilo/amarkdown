# Ticket 08 Spec-Axis Review — Theme Motion Runtime & Controls

- Repo: `/mnt/sdcard/Download/amarkdown`
- Range: `^8bd29ff..58bfdfc` (base `8bd29ff`, HEAD `58bfdfc`)
- Review mode: read-only (no repo files modified, no commits/pushes)
- Contract: `.scratch/theme-instant-preview/issues/08-theme-motion-runtime-controls.md` (7 checkbox bullets at lines 9–15), plus `.scratch/theme-instant-preview/spec.md`, design, prototype report, docs, and tests.

## Verdict: PASS WITH ISSUES

No blocking/missing functional issues and no partially implemented acceptance item. All ticket acceptance behaviors are implemented and the required headless run passed. Issues found are low/documentation/process (stale or overstated docs, stale audit header/counts, unclosed ticket file) plus minor non-contract runtime edge observations.

---

## Findings

### Blocking / Missing

None.

### Partial (acceptance functionality)

None. All 7 ticket bullets are functionally satisfied (see Verified-clean checklist).

### Low / Documentation

1. **Audit top-level authoritative count is stale (369 / §23–§28 instead of 383 / §23–§29).**
   - Evidence: `docs/amarkdown-audit.md:8-12` says the current authoritative count is “369 项测试”, points to “§23–§28”, and ends the history at ticket 07. Ticket 08 adds §29 (`docs/amarkdown-audit.md:649-658`) and raises the total to 383; `README.md:388-390`, `docs/qa-process.md:6-7`, and `docs/amarkdown-audit.md:657` already say 383 / §23–§29. Actual `#[test]` count in `tests/` + `src/` is 383.
   - Suggested fix: update the header to 383 tests, §23–§29, and add “工单 08 新增 14 项至 383 (`headless_theme_motion` 8 + `theme_motion_protocol` 5 + `settings_protocol` 1)”.

2. **Protocol-test descriptions overstate what `tests/theme_motion_protocol.rs` asserts.**
   - Evidence:
     - `README.md:260` says the file covers “motion setting defaults/parse/fallback”, “typing-pause deadline reset/resume”, “asset attribution/size” and “Rune loop API usage”.
     - `docs/amarkdown-audit.md:655` says the 5 tests cover “1.5 s 截止重置/到期/保护关闭” and “内嵌/许可注记”.
     - Actual `tests/theme_motion_protocol.rs:35-290`: test 1 thresholds; test 2 (`:78-114`) only calls `note_input`/`clear_typing_pause` — it never calls `poll_typing`, advance time to expiry, or test protection-off expiry; test 3 plan matrix; test 4 descriptor isolation; test 5 checks byte length/`<svg` prefix/UTF-8 only (no attribution/license assertion, no Rune loop API usage).
     - Defaults/parse/fallback are actually in `tests/settings_protocol.rs:204-325`; expiry/poll_typing/protection-off are covered by `tests/headless_theme_motion.rs:784-850`; license attribution lives only in docs.
   - Suggested fix: trim README/audit wording to the real 5 assertions (or add a protocol test for `poll_typing` expiry/protection-off and asset SHA/bytes to match the claimed coverage). Functional behavior is covered elsewhere, so this is documentation accuracy, not a product gap.

3. **Documented motion labels/help text do not match the actual UI strings.**
   - Evidence: `docs/amarkdown-audit.md:653`, `docs/amarkdown-design.md:146`, `docs/amarkdown-upstream-alignment.md:204` quote radios as 「轻柔（默认）」「完整」「关闭」 and (audit) imply radio help copy. Actual strings are `src/strings.rs:309-311`: 「轻柔（Gentle）」「完整（Full）」「关闭（Off）」. `settings_radio_row` (`src/library.rs:1686-1724`) sets no `.help`; only the four switches use `.help` via `settings_switch_row` (`src/library.rs:1754-1787`).
   - Suggested fix: update docs to the actual labels and say help text is on the four switches (or add help to radios if intended).

4. **Audit §29 contains inaccurate API/attribution statements.**
   - Evidence: `docs/amarkdown-audit.md:652` says `系统减弱动效... Env::reduced_motion()`; no such API exists on `Env` — implementation calls `cx.system_reduced_motion()` (`src/view.rs:183`) and Rune exposes `Runtime::reduced_motion()` (`rune-runtime .../api/settings.rs:73-92`); the same audit line later correctly says `Cx::system_reduced_motion()`. The same line says `Settings 新增公共常量 ...` and `ThemeMotionSettings` helpers, but those constants/type/load already existed at base `8bd29ff` (`src/settings.rs:18-203`, added in ticket 03); ticket 08 adds only the `AppSettings` setters (`src/settings.rs:419-468`). “可按 Keyed 标志共享的输入暂停状态” is also unclear/not reflected in code.
   - Suggested fix: replace with `Cx::system_reduced_motion()` / `Runtime::reduced_motion()`, and describe settings keys/constants as pre-existing from ticket 03 with ticket 08 adding setters.

5. **Ticket 08 issue file was not closed out.**
   - Evidence: `.scratch/theme-instant-preview/issues/08-theme-motion-runtime-controls.md:7` still `**Status:** ready-for-agent`; all boxes at `:9-15` remain `- [ ]`; no completion section. Prior tickets, e.g. 07, were flipped to `resolved` with completion notes when merged (see `ac0398c` diff for `07-theme-json-file-bridge.md`).
   - Suggested fix: mark ticket 08 resolved, check the boxes, add completion line (commits `923831b`/`59f2a60`, 14 new tests → 383, 2 intentional PNG regenerations).

6. **Stale manual-checklist sentence referring to “future” motion UI.**
   - Evidence: `docs/android-saf-manual-verification.md:278-279` still says “后续工单启用自定义主题集合/动效控制 UI 后，对应 `custom_themes`/`theme_motion_*` 键也应可读回”. Both custom themes (ticket 06) and motion controls (ticket 08) now exist; §15 (`:371-407`) covers motion. 
   - Suggested fix: update section 11 wording to present tense or cross-reference §13/§15.

### Low / Runtime edge observations (non-blocking)

7. **Typing pause is not cleared on document close/switch.**
   - Evidence: `src/app.rs:668` (`clear_current_document`) clears doc counts only; `open_note` (`:762-776`) re-syncs counts but neither calls `clear_typing_pause()`. `note_input`/`poll_typing` live at `src/theme_motion.rs:193-224`. Opening another note within 1.5 s of previous input starts its preview Frozen until the old deadline expires.
   - Assessment: consistent with a global “last input + 1.5 s” rule, so not a contract violation; if pause should be per-document/interaction, call `clear_typing_pause()` on close/switch. Also, `State::set_theme_motion_pause_typing(false)` (`src/app.rs:188-198`) clears state without cancelling the keyed wake; this only leaves at most one harmless extra poll wake (Rune `wake_at_key` replaces same-key deadlines, no accumulation).
   - Typing pause after background: logic is sound by inspection (`poll_typing` clears when `now + 1e-9 >= due` regardless of focus/visibility, `changed=true` triggers redraw; `time_scale` preserves phase). Not directly tested crossing background, but no deadlock/bug found.

8. **`on_ime` hook is broader/narrower than “typing”.**
   - Evidence: `src/app.rs:1252-1255` attaches `.on_ime(...)` which calls `note_theme_motion_input(tx)` for every `Ime` event and returns false. In Rune, `Ime::Enabled/Disabled` route to the app hook, while `Preedit/Commit` go to a focused text field (`app_ime.rs` `ime_targets_app`); so keyboard show/hide arms the 1.5 s pause, and focused-field IME commits rely on change handlers (`apply_edit_outcome` at `src/app.rs:1068-1076`, used by `on_editor_change`) to trigger the pause. For ticket 08 surfaces this works (source editor change path + preview text-key path), and returning false does not break focused fields (targeted tests pass). Future instant-preview inline editors must ensure their change/edit handlers call `note_theme_motion_input`.
   - `on_key` (`src/app.rs:1194-1207`) now returns `true` for unhandled `Text/Backspace/Enter/Delete` after noting input; no regression observed in tests, but be aware those unhandled keys are now consumed.

---

## Verified-clean checklist (acceptance mapping)

1. **Renderer-driven native runtime wired to first featured theme (`pine-ink`), Gentle + bounded Full edge particles, no per-frame app layout, no upstream CSS/canvas/shader dependency, static fallback Off/static — CLEAN.**
   - `src/theme_motion.rs:24-30` constants/asset; `:283-372` 30 fps `LoopSpec` petals/haze; `:420-528` motion layer: Gentle = 7 title petals + 2 haze + orbit rotation/dot pulse; Full adds 24 edge particles + 4 edge haze, all bounded and palette-colored; `:380-416` static `theme-ornament` (tinted alpha mask of self-authored SVG, so rendered color derives from `StudyPalette` accent) drawn even when `plan` is Static; motion layer mounts only when `mounted()`. `src/view.rs:177-204` renders decoration only in preview/reading card. No `Cargo.toml`/`Cargo.lock`/manifest diff, no CSS/WebView, no new permissions. Loops are renderer `LoopSpec` paced at 30 fps; tests show `rt.animating()` + bounded `next_wake`, and phase preservation relies on Rune's `El::time_scale` (`set_node_time_scale` keeps exact place, verified in Rune source).

2. **Optional featured motion descriptor on preset model; only featured builtins; Study/non-featured/custom static — CLEAN.**
   - `src/theme.rs:289-344` `ThemeFeaturedMotion`/`ThemeOrnament`, `ThemePreset.featured_motion`, `has_featured_motion`; `:384` custom presets get `None`; `:876-880, 939` `StudyTheme.featured_motion` propagated. `src/theme_builtin.rs:31-36, 55` maps only `"pine-ink"`; `ThemePreset::study` leaves `None`. `tests/theme_motion_protocol.rs:238-281` verifies exactly 1 builtin featured and Study/non-featured/custom None. `tests/headless_theme_motion.rs:674-712` verifies Study light/dark, `ayu-light`, `dracula`, custom and model isolation.

3. **Settings Gentle/Full/Off + four protections default ON; persistence and per-field invalid/missing fallback; keys documented in wire protocol/SettingsBridge — CLEAN.**
   - Model/defaults/load/parse at `src/settings.rs:102-203` (seeded in ticket 03); ticket 08 setters `:419-468` and `State` wrappers `src/app.rs:174-209` update memory and persist per key (write failures keep memory). Invalid/missing fallback independently per field verified by `tests/settings_protocol.rs:268-325` and headless `tests/headless_theme_motion.rs:406-480` (intensity invalid→gentle; invalid/missing protection→on; sibling valid values preserved). Keys listed in `docs/android-wire-protocol.md:102-110` and `android/src/dev/amarkdown/SettingsBridge.kt:8-14`. UI section at `src/library.rs:2835-2935` with radios/switches, labels, `.help` on switches, `.checked`, focusable, `press_on_return`, palette-only colors; `src/strings.rs:306-319` centralized zh-CN strings.

4. **Four protections actually work — CLEAN (with edge notes above).**
   - Plan gates `src/theme_motion.rs:95-120`: non-featured/non-rendered/Off/large file (when protection on)/system reduced motion (when protection on) → Static; background focus/visibility (when protection on) + typing pause (when protection on) → Frozen; else Active. Runtime `:169-224`: cached byte/char counts on doc changes, `>= 65,536` UTF-8 bytes OR `>= 30,000` Unicode chars (`is_large_document:34-36`, inclusive as spec); `note_input` resets deadline to `now + 1.5`; `poll_typing` clears on expiry/protection off and arms keyed wake; `Tx::wake_at_key` replaces deadlines without accumulation (Rune `wake.rs` verified). App wiring: `sync_document` on `open_note`/`refresh_document_derived` (`src/app.rs:762-776, 965-971`), clear on delete (`:668`), input hooks on edit/find/key/ime (`:953-957, 1068-1076, 1194-1207, 1252-1255`), focus/visibility hooks (`:1235-1250`), poll expiry (`:1183-1188`), pause_typing-off clears (`:188-198`). `view::preview` passes live `cx.system_reduced_motion()`, cached large-file, typing pause, focus/visible (`src/view.rs:177-191`). `tests/headless_theme_motion.rs`: reduced motion default static and unprotect resumes (`:716-781`, simulated via `Runtime::set_system_reduced_motion`), typing freezes only motion subtree, resets deadline, resumes after 1.5s, interacts while frozen, protection off runs (`:783-850`), focus/visibility pause/resume and protection off (`:852-903`), exact 65,535/65,536 bytes and 29,999/30,000 chars plus protection off (`:905-975`).

5. **Motion only on rendered document surfaces (preview/reading); static on source editor/settings/theme selector/thumbnails/library; Study/non-featured/custom static — CLEAN.**
   - Only `src/view.rs:preview` calls `preview_decor`; library/editor/theme selector/thumbnail/settings never call it. `tests/headless_theme_motion.rs:613-712` checks library, settings, theme selector (including thumbnails), source editor and non-featured/Study/custom all have zero loops/presentation elements, and returning to preview resumes. Reading mode tested at `:565-577`.

6. **Single headless seam acceptance: settings UI, focus/keyboard/a11y, 390×844 + 360×640, persistence/fallback, protection states; accessible labels/roles; reduced motion via Runtime API; no internal keys/private state/hardcoded theme hex — CLEAN.**
   - `tests/headless_theme_motion.rs` (8 tests) runs through `tests/common` `launch_state_in`/`app_with_state`; asserts roles (`radio`/`switch`), accessible names, `.help` strings, checked/unchecked a11y states, focusable, Enter keyboard activation, escape close, `assert_a11y_clean`, geometry inside 390×844 light/dark and 360×640 light, persistence across reopen, invalid per-field fallback, write-failure memory retention, reduced-motion via Runtime API. No element keys asserted; no hardcoded theme hex in the new test files; colors/labels derived from `StudyPalette`/`strings`. It does read public `rt.state.surface.screen()/session.source()` (existing test convention, public fields, not private state).
   - Targeted verification run: `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-review08s CARGO_BUILD_JOBS=5 cargo test --offline --test headless_theme_motion --test theme_motion_protocol --test settings_protocol` → `headless_theme_motion` 8 passed, `theme_motion_protocol` 5 passed, `settings_protocol` 13 passed, exit 0. Target dir deleted afterwards. `cargo fmt --check` exit 0; `git diff --check 8bd29ff..58bfdfc` exit 0. `#[test]` count = 383; PNG count = 148.

7. **Asset attribution/license/size; no new network permissions or dependencies; Android manual checklist UNVERIFIED; README/design/audit sync — CLEAN with low doc nits above.**
   - `assets/theme-motion/title-branch.svg` is 1,228 bytes, SHA-256 `2113ead3fa96430a76ff8038c105028fc0817eb020c7c9c2d3f3fad26ed2a377`, byte-identical to `prototypes/theme-motion/assets/title-branch.svg`; `src/theme_motion.rs:30` `include_bytes!`; self-authored attribution recorded in `docs/research/theme-motion-prototype.md` production follow-up and README/audit; no new Cargo deps/lock changes, no Android manifest/permission changes, no CSS/WebView. Manual checklist §15 (`docs/android-saf-manual-verification.md:371-407`) lists all device checks as `[ ]` with **UNVERIFIED**. Docs updated: README, design, alignment, audit §29, qa-process, wire protocol, manual §15, snapshot README, research note, GLOSSARY, design doc; nits listed in findings.

---

## Snapshot strategy verification (148 PNGs; 146 unchanged, 2 regenerated)

- `git diff --name-only 8bd29ff..58bfdfc -- 'tests/snapshots/theme/**/*.png'` returns exactly 2 files: `upstream/light/pine-ink/preview.png` and `upstream/light/pine-ink/blocks.png`; tree still has exactly 148 PNGs. This matches the 146 unchanged (8 Study root + 138 upstream) claim.
- Pixel-diff against base (`8bd29ff`): both changed images differ only in the top preview-card decoration region (y 93–202: pine ornament + t=0 haze/orbit; preview.png has an additional 10 pixels of 1-unit card-clip AA rounding at y 1225). No broad theme/layout churn.
- Determinism at t=0: `snapshot_args` (`tests/headless_theme.rs:1547-1557`) passes no `--at` for preview/blocks; Rune headless timeline defaults `snap_frame = 0` when no `--at`/`--frames`/`--script`, so both render the deterministic virtual t=0 frame; static ornament is always mounted and haze/orbit initial phase is fixed; no wall-clock dependency. `theme_snapshot_baselines_match_png_and_tree` (`tests/headless_theme.rs:1589-1763`) asserts exact 148-path tree, exact bytes, and 148 unique rendered hashes.
- `blocks.png` should change: the “blocks” scene opens `blocks.md` in the Preview screen (`tests/headless_theme.rs:1682-1685`), so the preview card decoration legitimately appears there; library/edit-palette do not render the document surface. Regeneration is justified and minimal.
- Note: I did not rerun the ~3.5-minute full snapshot suite; this conclusion is from diff inspection/pixel analysis and the committed test/docs logic.

---

## UNVERIFIED Android device items (documented and still open)

- Real-device FPS/frame scheduling, CPU/memory/battery usage, sustained wake behavior, first-preview SVG decode latency, APK size impact.
- Android system reduced-motion preference signal (including toggling while app is open) and actual lifecycle background/focus pause/resume.
- Soft keyboard/IME behavior (including composition/preedit), 390×844 / 360×640 settings scrolling with keyboard inset, TalkBack reading of radio/switch labels/checked/help, touch scrolling.
- Visual verification of ornament/particle overlap, clipping, contrast, and font-size variants across light/dark categories (only light `pine-ink` is wired in ticket 08; remaining 16 featured themes belong to ticket 09).
- Full suite (383 tests), full snapshot test, `aarch64-linux-android` target check, and Kotlin shell check were not rerun by this review; only the 26 targeted tests listed above were run, and `cargo fmt --check` / `git diff --check` were verified.
