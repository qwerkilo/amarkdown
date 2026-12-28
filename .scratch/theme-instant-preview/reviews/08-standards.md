# Ticket 08 Standards Review — theme motion runtime & controls

- Range reviewed: `^8bd29ff..58bfdfc` on `main` (`923831b` feature + `59f2a60` docs merge).
- Review type: read-only standards axis. No repository files were modified, committed, or pushed.
- Verification run:
  - `cargo fmt --check` → passed; `git diff --check 8bd29ff..58bfdfc` → passed.
  - `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-review08 cargo test --offline --test theme_motion_protocol --test headless_theme_motion` → **13 passed** (5 + 8, 2 suites, 6.79s). Target dir was deleted afterwards.
  - `cargo-crap 0.13.0` complexity scan (`--no-cache --path .`) → measured CC for new functions (see Finding 1).
  - Static count of `#[test]` across `tests/` + `src/` = **383**; PNG tree = **148**; git diff touches only the 2 expected pine-ink PNGs.
  - Full 383-test suite / 148-PNG golden suite was **not** re-run (author claims `scripts/check.sh` green; targeted suites passed).
- Real Android device verification (FPS, memory/battery, lifecycle/focus delivery, system reduced-motion signal, IME/keyboard, SharedPreferences, TalkBack, real renderer/visual perception) remains **UNVERIFIED**.

## Findings

### Critical

None found.

### High

#### H1. Two new functions exceed the blocking CRAP ≤10 gate (`src/theme_motion.rs:95`, `src/theme_motion.rs:420`)

**Evidence**

`cargo-crap 0.13.0` reports:

- `src/theme_motion.rs:95` `plan` — cyclomatic complexity **13.0**
- `src/theme_motion.rs:420` `build_motion_layer` — cyclomatic complexity **13.0**

`scripts/crap-gate.sh:20` sets `threshold=10` and runs `cargo crap --base … --fail-changed`; `.github/workflows/ci.yml:91` runs that gate with `STRICT=1 CI=1` as a blocking quality job. Even at 100% line coverage, CRAP = CC = 13 > 10, so these changed/new functions cannot pass the gate. `scripts/check.sh` does not run CRAP, which is why the author's documented check did not catch this.

**Why it matters**

The blocking CI quality gate will fail on this merge; the documented quality contract requires changed functions to have CRAP ≤10. The functions are also doing too many unrelated gate/construction branches (static gates, freeze priority, background/typing flags; and all haze/orbit/petal/edge layer assembly).

**Suggested fix**

Split pure predicates/helpers so each function is ≤10:

- In `plan`: extract a `static_gate` / `blocked_static` helper and a `frozen_gate` helper (e.g. `fn static_reason(...)`, `fn should_freeze(...)`), so `plan` only chooses `Static` / `Frozen` / `Active`.
- In `build_motion_layer`: extract `add_haze_blobs`, `add_orbit`, `add_title_petals`, `add_full_edge_particles`, and `add_full_edge_haze` helpers.

Then re-run `scripts/crap-gate.sh --lcov … --base 8bd29ff` (and `scripts/coverage.sh` once the coverage target includes this module, see M2).

#### H2. Documentation claims test coverage that the named tests do not prove (`CODING_STANDARDS.md` "Docs claims are executable")

**Evidence (all verifiable in this diff)**

- `docs/amarkdown-design.md:148` says `tests/headless_theme_motion.rs` covers **「390×844 与 360×640 含键盘几何」**. The test (`tests/headless_theme_motion.rs:180-261`) only calls `launch_motion` at those viewport sizes; it never calls `set_keyboard_inset(...)` (compare `tests/headless_settings.rs:1412`). No keyboard-inset motion test exists.
- `docs/amarkdown-audit.md:653` says the three motion radios have **「带 checked/unchecked 状态与帮助文案」** and labels **「轻柔（默认）」「完整」「关闭」**. `src/library.rs:1686-1724` (`settings_radio_row`) sets no `.help(...)`; actual labels in `src/strings.rs:309-311` are `轻柔（Gentle）`, `完整（Full）`, `关闭（Off）`.
- `docs/amarkdown-audit.md:654` says `reduced_motion_defaults_static_and_disabling_protection_resumes_loops` covers **「再开恢复静态」**. The test ends at `tests/headless_theme_motion.rs:780-781` after disabling the protection; it never re-enables the switch or asserts static again.
- `docs/amarkdown-audit.md:655` says `tests/theme_motion_protocol.rs` covers **「1.5 s 截止重置/到期/保护关闭」**. `runtime_caches_document_counts_and_typing_deadline` (`tests/theme_motion_protocol.rs:78-114`) only asserts `note_input` return values/reset and `clear_typing_pause`; it never calls `poll_typing`, never advances to expiry, and never exercises protection-off polling.
- `README.md:260` and `docs/amarkdown-design.md:148` claim `tests/theme_motion_protocol.rs` covers **defaults/parse/fallback** and **Rune loop API usage**. That file does not test settings load/parse/fallback (those are in `tests/settings_protocol.rs:204` and `:268`) and contains no loop API test.
- `docs/amarkdown-audit.md:652` says reduced motion comes from `Env::reduced_motion()` in one clause and `Cx::system_reduced_motion()` in the next; implementation uses `cx.system_reduced_motion()` (`src/view.rs:183`).
- `docs/android-saf-manual-verification.md:399` says a read/write failure shows the existing non-blocking settings failure notice. `AppSettings::set_theme_motion_*` (`src/settings.rs:425-456`) discards store errors with `let _ = store.set(...)`, and `State::set_theme_motion_*` (`src/app.rs:174-210`) never calls `record_theme_write`; motion toggle failures are silent, unlike theme-slot writes.

**Why it matters**

This violates the explicit hard rule that every audit/README "tested/covered" claim must name a concrete test whose assertions prove it. Reviewers and downstream tickets will treat keyboard geometry, radio help, re-enable behavior, deadline expiry, and write-failure notice as verified when they are not. It also hides real coverage gaps (keyboard inset, re-enable, `poll_typing` expiry/off, actual text input).

**Suggested fix**

Pick one side for each claim and make it true:

- Add a keyboard-inset variant to the settings motion geometry test (e.g. `rt.set_keyboard_inset(300.0/240.0)` for 390×844 / 360×640) or remove `含键盘` from the design doc.
- Add `.help(...)` to motion radios (with strings in `src/strings.rs`) **or** correct the audit text and labels.
- Re-enable the reduced-motion switch in the test and assert static, or narrow the audit claim.
- Add direct `poll_typing` expiry / protection-off tests to `tests/theme_motion_protocol.rs` (or move the claim to the headless test that actually proves it), and remove the false defaults/parse/fallback and loop-API attribution from `theme_motion_protocol`.
- Fix the `Env::reduced_motion()` typo and either wire a write-failure notice for motion setters or remove that manual-checklist claim.

### Medium

#### M1. Snapshot README does not explain all committed pixel deltas in regenerated `preview.png` (`tests/snapshots/theme/README.md:159-171`)

**Evidence**

The README explains the 2 regenerated pine-ink PNGs as the static pine-branch ornament plus the 30 fps Gentle motion layer. Comparing `8bd29ff` with `58bfdfc`:

- `blocks.png`: 12,522 changed pixels, all in the top region `y=93..202` (decor/motion).
- `preview.png`: 12,029 changed pixels in `y=93..202` **plus 10 additional pixels at `y=1225`, `x=41,42,43,113,114,115,118,119,120,121`**, inside the embedded fixture image far below the 396pt decor layer. Example 1-channel deltas: `(203,204,184) → (203,203,184)` and `(146,162,143) → (146,161,142)`.

The README neither mentions nor explains these 10 pixels. `CODING_STANDARDS.md` requires exhaustive snapshot rationale for every regenerated golden PNG, including secondary raster/layout changes, not just the obvious new art.

**Why it matters**

It is impossible to tell from the rationale whether the embedded fixture image's color drift is an intentional rendering consequence or an accidental raster/clip regression (e.g. nested `clip_rounded` or image-cache path side effect). The baseline has been rewritten with an unexplained delta.

**Suggested fix**

Investigate the 10-pixel delta in the embedded fixture image (compare with/without the new nested decor clip or with motion disabled), either eliminate the unintended rendering change and regenerate, or document the exact cause and pixels in the snapshot README. Re-run the golden test after regeneration.

#### M2. New `theme_motion.rs` is omitted from the coverage gate (`scripts/coverage.sh:6-7,104`, `docs/qa-process.md:18,33`, `README.md:209,279,370`, `.github/workflows/ci.yml:81`, `AGENTS.md:17`)

**Evidence**

`scripts/coverage.sh:104` still lists 12 targets (`11 executable + wire.rs`):

```python
"blocks", "outline", "find", "format", "stats", "settings",
"images", "wire", "saf", "files", "session", "theme_file",
```

`src/theme_motion.rs` (528 lines: pure `plan`/threshold/runtime policy plus rendering layer) is absent. Ticket 07 set the precedent by adding the new pure-logic module `theme_file.rs` to this gate during review; ticket 08 added a new module and protocol tests but did not add it. The coverage script also won't catch missing LCOV records for `theme_motion.rs`.

**Why it matters**

The new runtime's policy and gating logic is now outside the ≥80% line-coverage contract and outside the missing-file guard. Branches such as `poll_typing` protection-off/expiry, `ThemeMotionAssets::pixels` decode failure, and future 16 featured themes can regress without the gate noticing; docs/counts (11 executable modules) are already inconsistent with the new runtime module.

**Suggested fix**

Add `"theme_motion"` to `targets` in `scripts/coverage.sh`, update the header/doc counts and CI step label (`12 executable + wire.rs` / `13 core modules`), and run `scripts/coverage.sh` to verify ≥80%. Add protocol tests for the currently unexercised runtime branches if needed.

#### M3. Non-featured dark preset negative test is vacuous (`tests/headless_theme_motion.rs:686-688`)

**Evidence**

```rust
for preset_id in ["ayu-light", "dracula"] {
    let store = MemorySettings::new();
    let mut rt = launch_motion(&root, store, Some(preset_id), false, (390.0, 844.0));
    ...
    assert_eq!(presentation_count(&rt), 0);
}
```

`dracula` is a **dark**-category preset. `launch_motion(..., dark=false, ...)` leaves the appearance at default System with system-dark=false, so `StudyTheme::resolve` uses the **light slot** (default `study-light`), not `dracula`. Thus the `dracula` iteration tests the study-light preview, and its "dracula stays static" message is false; only `ayu-light` actually renders a non-featured selected preset. The model-only assertion in `theme_motion_protocol.rs:248-262` does not compensate for the missing runtime dark-preset preview check.

**Why it matters**

A regression where a dark non-featured preset accidentally gets motion (e.g. wrong category resolution) would not be caught by this headless test, despite the test/doc claim that non-featured upstream themes stay static.

**Suggested fix**

Pass the matching system appearance per category (e.g. loop `(false, "ayu-light")`, `(true, "dracula")` and ideally a dark study slot check), and assert the resolved preview title/theme is actually the intended preset (e.g. via expected `StudyPalette` or preset-dependent text/label token) so the test cannot silently render study-light.

#### M4. `on_key` consumes text-editing keys globally on every screen (`src/app.rs:1191-1210`)

**Evidence**

The new branch:

```rust
if matches!(ev.key, Key::Text(_) | Key::Backspace | Key::Enter | Key::Delete) {
    s.note_theme_motion_input(tx);
    return true;
}
```

runs after the reading-Escape check on **all screens**, regardless of whether motion is mounted, whether the theme is featured, or whether `pause_while_typing` is enabled (`note_theme_motion_input` is a no-op when protection is off), and returns `true` (Rune's `on_key` "handled" result). In Rune's dispatch, an `on_key` returning true on the `!app_first` fallback path returns `Handled` before menu shortcuts/selection/page-scroll dispatch, and on the `app_first` path before focus handling. This is a global keyboard-behavior change outside the motion feature and can consume Backspace/Delete/Enter/modified shortcuts on library, settings, or dialogs even when the motion pause is disabled.

**Why it matters**

The ticket only needs to record/document typing input for motion pausing; consuming unrelated unhandled keys on every surface risks blocking shortcuts, default handlers, or host key bindings, and is not covered by a regression test outside motion.

**Suggested fix**

Call `note_theme_motion_input(tx)` and return `false` (leaving Escape's `true` intact), or explicitly scope to the motion surface and plain, unmodified keys. If consumption is intentional, add regression tests for library/settings/reading keyboard behavior.

#### M5. Cross-doc audit summary is stale (`docs/amarkdown-audit.md:7-12`)

**Evidence**

The header still says:

- “当前权威计数见最新主题切片收尾段落（**§23–§28**）”
- “**369 项测试** …（…工单 07 新增 16 项至 369 … 详见 §27–§28）”

The actual merged docs add §29 and claim **383 tests** (`docs/qa-process.md`, `README.md`, `docs/amarkdown-design.md`, §29 itself), with ticket 08 adding 14 tests (§29). The top summary was not updated.

**Why it matters**

`CODING_STANDARDS.md` requires cross-surface docs and test/audit counts to be updated in the same change. This header is the first authoritative summary a reader sees and contradicts the rest of the docs.

**Suggested fix**

Update lines 8–12 to point at `§23–§29`, state **383 tests**, and append the ticket-08 delta (8 headless + 5 protocol + 1 settings protocol = +14) while preserving the historical notes.

### Low

#### L1. Typing-pause test proves an unhandled key path and a button, not editable input (`tests/headless_theme_motion.rs:792-811`)

**Evidence**

`send_text_key` sends an unhandled `Key::Text("a")` while on the read-only preview screen (no text input is focused), then the test only opens the Outline button and asserts the dialog exists (`"input stays interactive while motion is frozen"`). No document text changes and no focused text field/IME/caret is exercised while frozen. This is reasonable as a temporary preview-only harness, but the docs/audit line 654 say "按钮/输入仍可用" and the ticket requirement is "输入时仅冻结动效子树不冻结输入", which this test does not fully prove for actual text editing.

**Suggested fix**

Once the preview has an inline source field (or by focusing a test text field/On-screen input if supported), assert actual text/IME edits still update the document while motion is frozen; until then, reword the doc/comment to say "unhandled key + UI button remain interactive" rather than "input remains editable".

#### L2. Ticket 08 is not closed in the tracker (`.scratch/theme-instant-preview/issues/08-theme-motion-runtime-controls.md:7`)

**Evidence**

The file still has `**Status:** ready-for-agent` and no `## Completion` / `## Comments` section; its checkboxes remain unchecked. Per `docs/agents/issue-tracker.md`, closing a ticket requires `**Status:** resolved` and a completion comment naming the merge commit, review-fix commit if any, and verification result; prior tickets 01–07 follow this convention.

**Suggested fix**

After fixes land, set status to `resolved`, append a completion entry naming merge `58bfdfc`, the follow-up fix commit, test result, and the Android-device UNVERIFIED items. Archive the two-axis review reports under `.scratch/theme-instant-preview/reviews/`.

#### L3. First pine-ink preview decodes the SVG synchronously on the UI thread (`src/theme_motion.rs:239-270`)

**Evidence**

`ThemeMotionAssets::pixels` calls `self.cache.load_scaled(...)`, then `image.wait()` synchronously on first use and stores the result. The comment acknowledges the ticket-01 prototype recommendation that production should let the async cache decode and draw nothing/static until ready; host decode is ~1 ms, but Android device timing is UNVERIFIED. This is a one-time cost, not per-frame, but it is a UI-thread stall on first opening pine-ink preview.

**Suggested fix**

For now document as measured host-only risk; before device rollout, consider async decode with a static/empty fallback and a deterministic test hook, or at minimum keep the asset under the 220px decode budget and include it in device timing checklist (which is already UNVERIFIED).

## Verified-clean / positive checks

- **Runtime gates/caching**: `is_large_document` correctly implements `>= 65,536` UTF-8 bytes or `>= 30,000` Unicode scalar values; `ThemeMotionRuntime::sync_document` is called on open/refresh and source changes, cleared on document close, and not recomputed per frame. Protocol tests cover byte/char boundaries (`65_535`/`65_536`, `29_999`/`30_000`) and multi-byte UTF-8; headless tests cover the exact file-size boundaries, including protection-off behavior.
- **Pause/freeze implementation**: `El::time_scale(0.0)` is applied only to `theme-motion-layer`; the static ornament is outside it. Escape exits reading mode; focus/visibility hooks update runtime flags on `app_with_state`; reduced motion uses `cx.system_reduced_motion()`; typing deadlines use replaceable `Tx::wake_at_key` with a dedicated `WakeKey`; toggling pause-typing off clears pending pause. The targeted 8 headless motion tests + 5 protocol tests passed.
- **Theme scoping**: only `pine-ink` has `ThemeFeaturedMotion`; Study, non-featured, and custom themes resolve to no motion descriptor. Surface gating is implemented in `view::preview` only; library/settings/theme selector/source editor have no decor or loops. Reading mode shares the rendered document surface.
- **Renderer scheduling / per-frame work**: loops are renderer-owned `El::looping` `LoopSpec`s at 30 fps (11 Gentle loops; Full adds 24 edge particles + 4 edge haze), bounded and cached; no app-side per-frame layout code. `rt.animating()`/pose changes and `next_wake <= 60ms` are asserted in headless tests. Static ornament/loops use only `role=presentation` + `a11y_hidden`, no text.
- **Settings persistence/fallback**: all five keys are loaded/parsed independently per field with defaults Gentle + all protections on; writes are non-blocking and preserve in-memory state; existing `MemorySettings`/Kotlin `SettingsBridge` key/value seam is used; new keys match `docs/android-wire-protocol.md` and `SettingsBridge.kt` KDoc; no new Cargo deps, network permissions, or wire constants.
- **Accessibility of controls**: motion radios and four protection switches expose role/label/checked/focusable; switches expose help text; keyboard Return activation persisted; settings audit `assert_a11y_clean` runs for 390×844 light/dark and 360×640 light in the headless test. (Radio help/docs mismatch is reported in H2.)
- **Tests/seam quality**: new acceptance tests live in `tests/headless_theme_motion.rs` via `tests/common` (`launch_state_in`, `TempRoot`), no internal `by_key` lookups, no hardcoded theme hex, no private state access; used `rt.state` public fields (existing pattern) and public `ElementInfo`/`loop_phase` introspection. `tests/theme_motion_protocol.rs` and `tests/settings_protocol.rs` are listed as supplementary protocol tests in the audit. No test pollution/global env mutation found; all temp roots are per-test. The `dracula` vacuous case is reported in M3.
- **Existing regressions**: `theme_controls_exist_only_in_the_settings_dialog` switch count was correctly updated 1→5; `headless_settings` scroll helper was adapted for the longer settings sheet; 146/148 PNGs are byte-identical per git diff/tree comparison and only the two pine-ink PNGs changed; `git diff --check`/`cargo fmt --check` pass. Settings scrolling/preview tests are not fully re-run here beyond the targeted motion suite.
- **Asset attribution/size**: `assets/theme-motion/title-branch.svg` is 1,228 bytes, SHA-256 `2113ead3…d2a377`, byte-identical to `prototypes/theme-motion/assets/title-branch.svg`; embedded with `include_bytes!`; provenance/self-authored/no third-party attribution is recorded in `docs/research/theme-motion-prototype.md` and audit §29; tint uses `p.accent.alpha(0.32)` as alpha mask (palette-derived final color). No external asset/network/font licensed content added.
- **Not verified**: real Android device FPS/GPU rendering, memory/battery, real focus/visibility delivery, OS reduced-motion signal, IME/keyboard/soft-keyboard inset, SharedPreferences persistence, TalkBack, visual quality/contrast of decorated pine-ink on device — all remain **UNVERIFIED** as documented. Full 383-test suite and all 148 snapshots were not re-run in this review.

## Verdict

**REQUEST CHANGES**

Blocking reasons: H1 (blocking CRAP quality gate fails at CC 13 for two new functions) and H2 (multiple hard-rule documentation claims are not backed by the named tests). Also address M1 (unexplained regenerated snapshot pixel delta), M2 (coverage gate omission), M3 (vacuous dark-preset negative test), M4 (global key consumption), and M5 (stale audit summary) before closing the ticket.
