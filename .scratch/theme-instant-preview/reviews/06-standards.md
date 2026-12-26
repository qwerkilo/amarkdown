# Ticket 06 — Standards-axis code review

- **Range:** fixed point `b693c09` (main after ticket 05 review fixes) → HEAD `b7f1dfa` (`merge: ticket 06 custom theme editor`)
- **Scope:** non-binary source/test/doc diff; docs/standards checked: `CODING_STANDARDS.md`, `AGENTS.md`, `GLOSSARY.md`, `docs/qa-process.md`, `.scratch/theme-instant-preview/spec.md`, `.scratch/theme-instant-preview/issues/06-custom-theme-editor.md`, `docs/amarkdown-audit.md`, `tests/snapshots/theme/README.md`, plus README/design/upstream-alignment/theme-design/manual-verification changes.
- **Repo modifications:** none (only this report was written under `/tmp/opencode/amarkdown-review/`).
- **Verdict:** **Request changes / do not pass yet.** Core implementation, headless seam, validation, persistence, accessibility and docs counts are largely clean, but there are two medium standards/contract defects (stale theme notice lifecycle; dangling `§26` documentation claim) and two low follow-ups (stale editor/delete session state; `unique_theme_name` non-termination edge). No data-loss, security, offline, permission or dependency defect was found.

---

## Prioritized findings

### 1. [Medium] Theme write-failure notice is never cleared on settings/selector close or surface transitions

**Where:**
- `src/app.rs:167-176` (`record_theme_write` / `theme_notice_text` are the only reads/writes of `theme_notice`)
- `src/surface.rs:100-110` (`clear_for_screen_change` clears only `AppSurface` state)
- `src/surface.rs:190-205` (`close_settings` / `close_theme_selector` only flip booleans)
- `src/app.rs:442-451`, `src/app.rs:543-578`, `src/app.rs:570-578` (`clear_current_document` / `open_note` / `back_to_library` do not clear the theme session or notice)
- `src/library.rs:2720`, `src/library.rs:2803` (settings close button / `on_close` call `surface.close_settings()` directly)

**Concrete evidence:**
`State::theme_notice` is set to `Some(THEME_WRITE_FAILED)` on any failed theme write and to `None` only by a later successful theme write. No settings-close, selector-close, screen-change, or entering/leaving-library path clears it. `GLOSSARY.md` defines **App surface** as: “changing screens or entering/leaving the library clears all overlays, reading mode and any notice.” The only notice previously owned by `AppSurface` follows this rule; the new theme notice lives in `State` and is outside it.

Reachable user flow: use a failing store (read-only/full `SharedPreferences`) → Save/delete a custom theme or select a card → see the `role=alert` notice → close the theme selector and settings → navigate to preview/edit and back to library, or reopen Settings: the stale “设置写入失败，主题已在当前会话中生效。” alert is still rendered in `settings_dialog`/`theme_selector_dialog`/`theme_editor_dialog` (`src/library.rs:1980-1996`, `:2111`, `:2442`, `:2775`). It is not dismissible and does not time out.

**Test gap:** no test in `tests/headless_theme_editor.rs` closes/reopens settings or navigates after a failed theme write to assert the notice is cleared.

**Recommendation:** clear the theme notice when closing settings/theme selector and on any screen/entering-leaving-library transition (or move it under `AppSurface` so `clear_for_screen_change` owns it), and add a headless regression test.

---

### 2. [Medium] `docs/amarkdown-audit.md` §25 cites a nonexistent `§26` for merged integration revalidation

**Where:**
- `docs/amarkdown-audit.md:609-610` (both bullets say merged ticket 05 + ticket 06 final integration revalidation / 148 PNG + dual-viewport results are “见 §26”)
- `docs/amarkdown-audit.md:607` is the last section (`## 25. 工单 06：自定义主题编辑器收尾审计`); file ends at line 617. `grep -n '^## ' docs/amarkdown-audit.md` has no `## 26`.
- The dangling references were introduced by the merge resolution: `git diff 4f4893f b7f1dfa -- docs/amarkdown-audit.md` shows the merged §25 rewritten to point at §26, while neither `4f4893f` nor `b693c09` contains a §26.

**Concrete evidence / standard violated:**
`CODING_STANDARDS.md` — “Docs claims are executable. Every audit/README sentence claiming a behaviour is ‘tested’, ‘covered’, or ‘unchanged’ must name a concrete test in the same diff whose assertions actually prove it… Do not write coverage claims from intended behaviour alone; reviewers check the named test and assertion.” and “Keep cross-surface docs in sync.” The audit header, `README.md:356-357`, and `docs/qa-process.md:6` declare authoritative counts via §23–§25, but §25 specifically claims a final merged integration revalidation in a missing section. The ticket 06 branch was based on pre-ticket-05 `59008eb` (confirmed by graph: `4f4893f` parent `59008eb`), and HEAD is the merge `b7f1dfa`; the claimed merged revalidation record is absent.

**Recommendation:** either add the `§26` integration/revalidation record with actual merged results (including the 148-PNG snapshot run and both viewports), or remove the `§26` references and state precisely what was verified on which commit. If the merged snapshot suite was not rerun, label that honestly rather than claiming §26 results.

---

### 3. [Low] `ThemeEditorSession` draft and delete-confirm state survive selector/settings/surface close

**Where:**
- `src/theme_editor.rs:335-374` (`ThemeEditorSession` has `draft` and `delete_confirm`; `close_editor` clears only draft; `cancel_delete` clears only confirm; no `reset`)
- `src/surface.rs:190-205` (`close_settings`/`close_theme_selector` do not notify or reset `State::theme_editor`)
- `src/app.rs:228-230` (`close_theme_editor` only clears draft)
- `src/library.rs:2396-2400`, `src/library.rs:2633-2639` (editor/delete sheets mount whenever selector is open and the respective state is `Some`)

**Concrete evidence:**
`close_theme_selector` and `close_settings` only set `AppSurface` booleans; `clear_for_screen_change` only resets `AppSurface`. If the selector/settings closes or a screen transition runs while an editor draft or delete-confirmation id is set (programmatic transitions such as `open_settings`’s `open_exclusive`, `show_library`/`open_document` from lifecycle/library outcomes, or future callers), reopening the selector re-mounts the stale editor with old edited buffers or re-opens the stale delete confirmation. Normal stacked modal scrims make direct clicks hard, but the state invariant is not enforced and there is no cleanup test. This is the same lifecycle class as finding 1.

**Recommendation:** add a `ThemeEditorSession::reset()`/clear hook invoked on `close_theme_selector`, `close_settings`, and screen changes, and cover it in the headless seam.

---

### 4. [Low] `unique_theme_name` can loop forever for an untrimmed/control-character base name

**Where:** `src/theme.rs:624-648`

**Concrete evidence:**
`unique_theme_name` is public and advertised as returning a unique name while respecting the 64-char limit, but after a failed `theme_name_available(base, …)` it builds candidates as `format!("{}{suffix}", prefix.trim_end())`. The base’s leading whitespace/control characters are never removed: for a public caller passing e.g. `" A"` or `"A\n"`, every candidate still fails `validate_custom_name_shape` (`Untrimmed`/`Control`), so the `for ordinal in 1usize..` loop never returns and the `unreachable!("unique theme name loop always terminates under the 64-char cap")` assumption is false. Current editor callers happen to start from validated preset names, so this is not reachable from the ticket 06 UI today, but the helper is explicitly added for ticket 07 import reuse.

**Recommendation:** either validate/normalize trim of the base before the loop (and return a `Result`/documented precondition), or trim both ends of the prefix; add a protocol assertion for untrimmed/control base input.

---

### 5. [Low] Test gaps / weak assertions

- **No lifecycle cleanup tests** for findings 1 and 3 (notice clearing; draft/delete-confirm reset on selector/settings close or navigation).
- **Small-viewport geometry coverage is partial:** `tests/headless_theme_editor.rs:1416-1421` covers the editor dialog at 390×844 and 360×640 with 0/300/240pt keyboard insets, but does not assert the new theme-selector action row/custom edit-delete buttons or the delete-confirmation sheet inside the viewport at those sizes. Existing `tests/headless_theme_picker.rs` geometry tests pass (8/8) but predate the added selector action row and do not target those new controls. Ticket 06 asks for all new geometry at 390×844 and 360×640.
- **Built-in no-edit/delete check covers only Study light/dark:** `tests/headless_theme_editor.rs:471` loops `[Study light, Study dark]`, not all 37 built-ins (including 35 upstream). The production check uses `builtin_preset()` generically, so risk is low, but the acceptance statement “内置主题无编辑/删除入口” ideally asserts at least one/all upstream cards too.
- **Slot-write-failure notice is not asserted:** existing picker write-failure tests cover in-memory slot retention, while ticket 06 tests assert `THEME_WRITE_FAILED` only for save/delete failures; selecting a card through the UI with a failing store should also show the notice.
- **Minor focus/cancel gaps:** Cancel-button focus return and delete-confirmation scrim dismissal are documented in the manual checklist but not directly asserted (Esc/close/scrim for editor and Esc for delete are covered).

---

### 6. [Low] Maintainability / duplication observations (not blocking)

- `src/theme.rs::folded_names_equal` duplicates the logic of `src/library.rs::same_name`; the comment says they match, but nothing enforces they stay identical.
- `src/library.rs::theme_category_radio` duplicates `settings_radio_row` nearly line-for-line (only the accessible/visible title differs), and `theme_action_button`/`theme_card_action_button` overlap `dialog_button` styling; `src/library.rs` grew by ~766 lines to ~91 KB, moving theme-editor UI into a dedicated view module or reusing shared helpers would improve locality.
- Contrast thresholds in `src/theme_editor.rs::contrast_warnings` are hand-copied from the audit test thresholds (`tests/headless_theme.rs:2224-2314`) rather than shared production constants; docs call them “existing thresholds”, so drift risk is real if thresholds change later.
- `State::theme_editor_name_mut`/palette/syntax accessors use `.expect("theme editor is open")`; current on-edit callbacks only fire while mounted, so acceptable, but a panic path exists if lifecycle cleanup changes.

---

## Clean areas checked

- **Single headless app seam:** `tests/headless_theme_editor.rs` uses `tests/common/mod.rs` helpers (`launch_state_in` → `app_with_state`), `replace_text_input`, `tap_button`/`tap_role`, `press_key`, `swipe`, focus/geometry/a11y helpers. It asserts roles, accessible names, visible text, element geometry/fills, focus, keyboard activation, store bytes and rendered app surfaces; no internal element keys, private state reads, direct editor mutation, or hardcoded expected built-in theme hex. Seeded `CustomTheme`/hex values are fixture inputs and assertions derive expected colours from those inputs / public `StudyPalette`/`ThemePreset` data, matching the documented exception.
- **Supplementary protocol test is permitted and listed:** `tests/settings_protocol.rs::theme_editor_validation_and_custom_collection_write_rules` is explicitly named in `docs/amarkdown-audit.md:610,615` and the README test table; it covers name shape/64-char limit, symmetric Unicode `Fold` duplicates, built-in name reservation, cross-category allowance, strict opaque hex, unique copy names/IDs, upsert/delete JSON and failure-store memory retention.
- **Strings / copy centralization:** all new zh-CN labels, helper copy and sample-card text live in `src/strings.rs`; no UI literals leaked into `library.rs`/`theme_editor.rs`. `tests/zh_cn_strings_audit.rs` passes.
- **Offline / Android-host isolation / dependencies:** no `Cargo.toml`/`Cargo.lock`, Kotlin, wire, or permission changes in the range; `offline_audit.rs` passes; `theme_editor` is platform-agnostic; `AMARKDOWN_THEME_PRESET` remains host/headless-only and unchanged.
- **Counts and snapshot rationale:** counted `#[test]` functions = 353 (315 integration + 38 lib), matching docs; no PNG changes in the range (`git diff --stat` only touches `tests/snapshots/theme/README.md`), matching the documented 148-PNG / 4,329 text / 2,183 border / 8-study 234/118 unchanged claims. Ticket 06 snapshot README rationale is present and correctly says new selector/editor/delete controls are outside the four baseline scenes; no regenerated-PNG delta rationale was needed.
- **Ticket docs sync (except finding 2):** README, design, theme design, upstream alignment, QA process, audit header/§25, manual verification §13 UNVERIFIED section and snapshot README all updated with aligned counts/UNVERIFIED wording; GLOSSARY already contained Custom theme/Theme editor/App surface terms.
- **Implementation behavior:** blank/copy/edit modes, category inheritance/switch reset, 13 palette + 17 syntax fields, live sample card covering all 17 syntax tokens and 13 palette surfaces, health/status vs alert warnings, non-blocking save, inline validation/no partial save, duplicate names per category with Unicode folding, rename preserving ID/slot, delete confirmation/fallback for active and inactive selected slots, cross-restart persistence, write-failure in-memory retention + notice, and focus restoration all match the ticket/docs. Write-failure closing the editor and keeping the in-memory theme is documented and tested; the stricter document “keep draft with retry” rule is framed for note editing, so this is a judgement call and accepted here.
- **Accessibility:** new `theme_editor_validation_warnings_and_delete_sheets_pass_accessibility_audit_in_both_themes` passes in both light/dark; roles/names/checked states/focusability/alerts/status/region/heading levels and keyboard activation are covered.

## Verification run (this review)

```text
CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-amarkdown CARGO_BUILD_JOBS=5 \
  cargo test --offline --test headless_theme_editor --test settings_protocol --test zh_cn_strings_audit
=> 27 passed (3 suites, 60.69s)

... cargo test --offline --test headless_a11y \
  theme_editor_validation_warnings_and_delete_sheets_pass_accessibility_audit_in_both_themes
=> 1 passed (40.75s)

... cargo test --offline --test offline_audit --lib
=> 43 passed (2 suites, 2.73s)

... cargo test --offline --test headless_theme_picker
=> 8 passed (1 suite, 24.99s)

git diff --check b693c09..b7f1dfa
=> clean (exit 0)
```

The 148-PNG / 3.5-minute snapshot suite was intentionally not run per review instructions; finding 2 notes that the merged snapshot revalidation is exactly what the missing `§26` claims.

## Final verdict

**Request changes.** The feature implementation is solid and meets the headless-seam/a11y/validation/persistence requirements, but fix the theme-notice and theme-editor session lifecycle cleanup (findings 1 and 3) and correct/add the missing `§26` integration record or remove the dangling claim (finding 2) before accepting the standards axis. Findings 4–6 are low-severity follow-ups.
