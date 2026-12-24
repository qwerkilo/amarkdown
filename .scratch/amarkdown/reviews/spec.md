# SPEC-axis review — AMarkdown integration branch (990ab05 vs main a2428e9)

Read-only review completed. Spec, design, tickets 01–11, docs, all source/Kotlin, and tests were inspected; the nested-fence failure below was reproduced against the built headless binary. No files were modified.

## A. Significant findings

### F1 — WRONG (High): valid fenced code inside `tabs`/`fold` breaks fence matching and swallows later blocks
- Spec line 91: “`tabs`：围栏内以 `## 标题` 分节，每节余下内容按标准 Markdown 渲染”; line 92: fold “展开后渲染完整块内容（支持标准 Markdown）”; ticket 11 line 11: “多个自定义块按源文件顺序完整渲染，不丢块、不乱序.”
- `src/blocks.rs:126-151`: the outer scanner finds the *first* line satisfying `is_closing_fence` after the opening fence and never skips nested fences. `parse_tabs` (`src/blocks.rs:294-311`) explicitly tries to track nested fences, but it has already been handed an inner body that ends at the nested fence’s closing line when the inner fence is the same length as the outer one.
- Reproduction (headless CLI, 390×1420): a ```` ```tabs ```` block with sections `## 甲`, `## 乙`, and a normal ```` ```rust ```` code block inside `甲`, followed by ```` ```fold ```` and a trailing paragraph, produced: only tab `甲` (no `乙`), `甲` body ending in an unclosed rust fence, the later fold displayed as literal `"```fold\n后面的折叠块\n正文"` text, and only the preamble/suffix Markdown chunks. Later custom blocks are lost/mangled.
- Test blind spot: `tests/headless_tabs.rs:231` hides this by using a 4-backtick outer fence with a 3-backtick inner fence. Equal-length nested fences (the normal case) are untested. Same root cause applies to `fold` bodies containing markdown fenced code.

### F2 — WRONG (High, Android path): SAF writes truncate the existing document in place
- Spec line 99: “写入采用临时文件再替换等不截断旧文件的策略（在 SAF 能力内实现）”; ticket 04 line 16: “写入不会把原文件截成空文件或半截内容（临时文件后替换或等价的不截断策略）.”
- `android/src/dev/amarkdown/SafBridge.kt:240-249`: `openOutputStream(docUri, "wt")` opens the existing document directly and writes into it. There is no temp `createDocument` + rename/replace, so the target is truncated before bytes are written; a crash/kill mid-write leaves a truncated file.
- The headless provider does implement temp+fsync+rename (`src/files.rs:171-209`), and the headless test asserts only that local path (`tests/headless_editor.rs:451-461`). The manual verification doc even records `openOutputStream(..., "wt")` provider differences (`docs/android-saf-manual-verification.md:101-103`) without addressing non-truncation.

### F3 — WRONG (Medium–High): failed-save edits are silently discarded when navigating away/reopening; library has no failure/retry surface
- Spec line 99 / user story 43: “失败保留内存内容并可重试”; ticket 04 line 15: “写入目标只读或不可写时显示「保存失败」，内存里的编辑内容不丢，恢复可写后重试能成功.”
- `src/app.rs:226-228`: `open_note()` calls `self.flush_pending()` and ignores its failure, then overwrites `self.doc`/`self.autosave` with disk contents at `src/app.rs:229-245`. `back_to_library()` (`src/app.rs:258-264`) keeps the dirty doc in memory but shows the library with no save status; `src/library.rs:376-482` never renders `save_status`. Reopening the same file or opening another file after a failed write therefore loses the unsaved in-memory text with no warning.
- Test coverage (`tests/headless_editor.rs:484-547`) only verifies retry while remaining on the edit screen with the retry button visible; navigation-after-failure is untested. (Related: the saved “重试” affordance exists only in `src/view.rs:229-250` and the edit topbar `src/editor.rs:53`.)

### F4 — MISSING (Medium): Design C preview meta row and library autosave status are absent
- Spec line 87: “分类胶囊 + 副信息 + 自动保存状态行”; design line 14: “标题下方一行元信息 = 分类胶囊「旅行」+ 副信息 + 自动保存状态”; design line 17: library “路径胶囊「设备 · 我的笔记」+ 自动保存状态.” Prototype C: `prototypes/ui/index.html:709-710` (path pill + saved status), `:771-772` (pill + meta text + saved status).
- `src/view.rs:124-133`: `preview-meta` contains only right-aligned `save_status`; no category pill, no sub-info, no document title/name row (the Markdown heading sits inside the card). `src/library.rs:411-425`: header has only the path pill; no status at all. `save_status` is referenced only by `src/view.rs:202` and `src/editor.rs:53`.

### F5 — PARTIAL (Medium): Design C image treatment and ticket-10 “图片边界” are not implemented
- Design line 14: “图片满宽 20px 圆角”; prototype C line 290 (`width:100%; border-radius:20px; border:1px solid var(--rule)`). Ticket 10 line 12: “浅色与深色两套下…含代码块、胶囊标签页、折叠卡片、图片边界、状态文字.”
- `src/view.rs:286-300` passes images only through `Markdown::images`; `src/theme.rs:192-219` has no image width/radius/border styling. Headless CLI tree inspection of `fixtures/preview.md` shows the embedded image at **280×160** inside the 350pt card (inner width ~314), `radius: 4`, no `borderColor`; missing-image text rows are full content width. Dark-theme tests (`tests/headless_theme.rs:274-280`) check missing-image text ink only, not a picture boundary.

### F6 — MISSING (Medium): CI wiring absent despite Q19 / Testing Decisions
- Spec line 116: “CI 对每个文档类型跑 headless 渲染（对应 Q19）”; design line 66: “每种文档类型的 headless 渲染测试进 CI（Q19）”; ticket 01 line 15 calls the command a future-“CI 的入口”. There is no `.github/` directory or any other CI workflow in the repo; only the local `cargo test --offline` command exists. (Ticket 01’s literal “command” box passes; the spec’s CI requirement is unimplemented.)

### F7 — PARTIAL (Medium–Low): “single headless test seam” / assertion discipline is only partly followed
- Spec line 106: “唯一的测试接缝…这就是整个功能唯一的自动测试面，不另设内部模块级测试接缝”; line 107: “只断言外部可观察行为…不断言内部函数名、私有结构或特定组件实现…通过无障碍 role / 标签与可见文本定位元素”; line 86: “SAF 桥本身不进入自动测试接缝.”
- Extra seams/module-level assertions:
  - `tests/saf_protocol.rs:1-11, 24-115` tests `SafProvider` with a fake `SafTransport` (besides the intended manual-only bridge).
  - `tests/headless_theme.rs:1581-1667` directly calls `theme::StudyPalette` / `study_kit` and asserts token fields.
  - `tests/offline_audit.rs:233-262` and `tests/headless_image_embed.rs:388-390` call internal `images::decode_base64_data_url`, `encode_base64`, `MAX_IMAGE_BYTES`.
  - Several suites bypass `app_spec`/`app_with_state` and launch the view directly with `Runtime::new(State::new(...), view, ...)`, skipping lifecycle hooks (`tests/headless_android_shell.rs:31-35`, `tests/headless_library.rs:31-32`, `tests/headless_tabs.rs:127`, `tests/headless_fold.rs:118`, `tests/headless_code_blocks.rs:479-484`).
  - Tests heavily assert internal component keys/state (`by_key(..., "edit-fab")`, `back.key == "nav-back"` at `tests/headless_preview.rs:99-103`, `s.editor = TextEdit::default()` at `tests/headless_palette.rs:773-775`) rather than only role/label/visible text.
- Spec line 116 fixture corpus asks for per-document-type files incl. 长文档/空文档; `fixtures/` has 8 md files and only `preview.md` for images; long/empty docs are generated inline in `tests/headless_edge_cases.rs:170,246`. PNG assertions exist for snapshot scenes, not every scenario in the testing list.

### F8 — PARTIAL / UNVERIFIED (known device-only, not code defects by itself): manual verification record is unticked and incomplete
- `docs/android-saf-manual-verification.md:7-8` itself states “当前状态…全部未验证”; `:156-163` confirms no device/APK/JNI link/`kotlinc`/build-tools. So ticket 03 boxes 1–6 (APK install/start, real SAF picker, real persistence across restart, real SAF read, real JNI read-back write, real revocation) and ticket 09 box 2/4/9 (real gallery picker, Android clipboard paste, real device flow) are partial/unverified, with code/headless stand-ins only.
- Ticket 04 line 18 explicitly leaves background/pause flush for “真机手动验收”; the manual doc has no dedicated autosave/background-flush check (only an image-edit bullet at `:135`), and no dedicated Android soft-keyboard/IME or back-gesture items (IME is mentioned only as smoothness note at `:124`; the spec line 117 lists 软键盘/IME 行为 and 退后台 flush 时机 as manual scope). Ticket 03 line 15 asks for a manual verification record covering SAF persistence/list/read/write; what exists is a checklist template with zero completed results.

### F9 — WRONG (Low): SAF directory-pick result failures are swallowed silently
- `android/src/dev/amarkdown/SafBridge.kt:81-91`: if `takePersistableUriPermission` throws `SecurityException`, `onTreePicked` returns silently without persisting or surfacing anything. Combined with `pick_folder()` returning `bool` ignored by the gate (`src/library.rs:312-314`), a provider rejecting persistable write permission leaves the user stuck on onboarding with no error. Ticket 03 asks for clear guidance/re-selection behavior.

### F10 — WRONG (Low): Android image read/oversize failures report “picker failed”
- `android/src/dev/amarkdown/ImageBridge.kt:91-103,147-165`: read failure or input >32 MiB sets `STATUS_ERROR`; `src/android.rs:454-469` maps `"error"` to `PickOutcome::Failed`; `src/app.rs:336-337` maps `Failed` to `IMAGE_ERROR_PICKER` = “无法打开系统相册选择器。” Ticket 09 line 15 expects an image decode/encode error message for unreadable/corrupt/unsupported images. The 32 MiB source cap can also reject a huge image that might otherwise compress under the cap.

### F11 — WRONG (Low): host LocalDir write creates missing files; SAF path returns `not_found`
- `src/files.rs:174-206` writes a temp file and renames it to `path` without checking the target existed, so a deleted/moved open document is silently recreated on autosave on the host. `SafBridge.kt:234-240` returns `"not_found"` for a missing target. `docs/android-saf-manual-verification.md:94` states “写入仅替换已有文件；不存在的文件返回「不存在」错误，不静默新建（v1 范围不含新建/重命名/删除）”, and spec out-of-scope line 126 excludes file management. Host and Android providers therefore disagree, and the headless seam cannot catch this path.

### F12 — PARTIAL (Low): file library does not use Rune `Tree`/`FileTree`
- Spec line 98: “大目录用 Rune 的虚拟化 `Tree`/`FileTree` 组件”; ticket 02 line 14 only requires a virtualized list with bounded tree. `src/library.rs:449-461` uses `.virtual_rows(...)` with `.virtual_overscan(...)` and custom flat rows. Functional virtualization passes (3000-file test), so this is a literal spec implementation-decision deviation, not a behavior failure.

### F13 — PARTIAL (Low): tabs/fold info strings are more lenient than “malformed fence fallback”
- Spec line 94: “任何未识别 / 畸形的围栏退回普通围栏代码块”; tickets 05/06 require malformed cleanup fallback. `src/blocks.rs:169-177` matches only the first word case-insensitively, ignoring any trailing info string for tabs/fold; `tests/headless_fold.rs:429-464` explicitly locks in `FOLD 备注=甲` / `~~~Fold` as fold blocks. This is a deliberate lenient extension, but diverges from strict “tabs/fold info-string fence”/malformed-fallback wording. (Enhanced-code info strings are parsed strictly.)

### F14 — WRONG (Low, docs): project docs are stale/inaccurate
- `README.md:8-14` still says only Ticket 02 is done and “SAF bridge, editor/autosave, extension fences… land in later tickets,” and its layout table `:16-30` lists only the ticket 01/02 modules/tests. `tests/snapshots/theme/README.md:20` gives regeneration path `/mnt/sdcard/Download/amarkdown-wt/10-system-theme`, an old worktree. `docs/android-saf-manual-verification.md:87-88` still says Ticket 03 “尚未提供编辑 UI…在 04 合并前” although Ticket 04 is merged.

### F15 — SCOPE CREEP (Low, 4 items)
1. `AMARKDOWN_OPEN` launch-to-preview env var bypasses library-first navigation (`src/app.rs:25-26,566-570`; `README.md:43-44`); spec says startup enters the library. `AMARKDOWN_ROOT` is a host/test override in the same family.
2. `LocalDir::set_writable` test-only hook lives in production core (`src/files.rs:16-19,84-92`), an internal test seam not requested by the spec.
3. `ImageBridge` 32 MiB picker input cap (`ImageBridge.kt:21,147-160`) is an added limit not in the spec, with the error-mapping issue in F10.
4. The theme snapshot README and stale README status are extra documentation artifacts with inaccurate content (F14).

---

## B. Ticket acceptance matrix

### 01 — App skeleton / headless preview
- ✅ Rune dev rev pinned (`Cargo.toml:14-19` all five rune crates at `fe9b5cfd…`), headless runtime + CLI tree/PNG.
- ✅ CommonMark/GFM/code highlighting (built-in `Markdown`; tests pass).
- ✅ Built-in diff + mermaid fences.
- ✅ Embedded image + missing/corrupt placeholders.
- ✅ Light C 书房 tokens.
- ✅ zh-CN catalog + back/more accessible names.
- ✅ Repeatable headless command (`cargo test --offline`, CLI) with tree/PNG assertions; ⚠️ no CI workflow wired (F6).
- ✅ Fixture read via local directory, no network.

### 02 — Library & navigation
- ✅ Header title/path pill “设备 · 我的笔记”, folder groups with title/count, cards with filename/meta.
- ✅ Current card accent border + check dot; others hairline. (`src/library.rs:531-595`)
- ✅ Card opens preview; back returns library and restores scroll.
- ✅ Empty root/subfolder states.
- ✅ Read failure/corrupt UTF-8 non-blocking banner; library stays usable.
- ✅ Large folder virtualized and bounded tree (3000-file test); ⚠️ uses `virtual_rows`, not `Tree`/`FileTree` (F12).
- ✅ Headless tree+PNG coverage.
- Design gap outside ticket: missing library autosave status (F4).

### 03 — Android shell & SAF bridge
- ⚠️ Device install/start: unverified (no APK; F8).
- ⚠️ Onboarding + picker: onboarding/headless FakeSaf ✅; real `ACTION_OPEN_DOCUMENT_TREE` unverified (F8; code `SafBridge.kt:63-77`, `MainActivity.kt:29-40`).
- ⚠️ Persistence: SharedPreferences + `takePersistableUriPermission` code present; real restart persistence unverified (F8; `SafBridge.kt:81-91,269-296`).
- ⚠️ Real SAF listing/read: JNI + Kotlin `DocumentsContract` code present; headless uses temp dir; device unverified (F8).
- ⚠️ JNI list/read/write + on-device read-back: host protocol tests exist, but explicit “已在真机上验证能读回写入的内容” is not satisfied; Android write is also truncating (F2, F8).
- ⚠️ Revocation/reselect: headless FakeSaf tests pass; real revocation unverified (F8; `SafBridge.kt:49-61,279-296`, `src/app.rs:199-215`).
- ⚠️ Existing headless tests pass (121); manual record covers sections for SAF persistence/list/read/write, but is an unticked checklist, not a completed real-device record (F8).

### 04 — Editor/preview & autosave
- ✅ Preview “编辑” FAB (pencil + text); enters edit.
- ✅ Edit “预览” FAB (eye + text); returns and renders latest source.
- ✅ Monospace `TextArea`, `.return_inserts_newline(true)` (`src/editor.rs:96-113`), Enter inserts newline.
- ✅ Toggling preserves source.
- ✅ Status 保存中… → debounce (0.6s) → 已自动保存; bytes asserted in temp dir.
- ✅ Rapid edits coalesce; final file latest.
- ⚠️ Failure/retry: in-place failure keeps memory and retry works, but navigating away/reopening silently drops unsaved memory (F3).
- ⚠️ Non-truncating write: LocalDir temp+rename ✅; Android SAF directly `"wt"` truncates (F2).
- ✅ Reopen shows last saved content (same session + fresh launch).
- ⚠️ Background/pause flush manual device check unrecorded; hooks wired in `app_with_state` (`src/app.rs:614-630`) and headless focus/visibility/close test passes.

### 05 — Block pipeline + tabs
- ✅ `## ` splitting, horizontal pill strip, first selected.
- ⚠️ Switching + Markdown body renders for lists/headings, but standard Markdown fenced code inside tabs can mis-parse and lose sections/subsequent blocks (F1).
- ✅ Selected accent fill / unselected accent surface.
- ✅ Switching is UI-only; source unchanged.
- ✅ Unknown/malformed/unclosed fallback (⚠️ trailing-info leniency F13).
- ✅ Plain CommonMark/GFM unchanged; source never rewritten (subject to F1 rendering loss, not source mutation).
- ✅ Headless tree+PNG coverage.

### 06 — Fold blocks
- ✅ Collapsed by default, first nonblank line summary, 24-char + `…`/truncate (`src/view.rs:508-521`).
- ⚠️ Expand renders full Markdown body; nested fenced code block inside fold hits the same outer-fence bug (F1).
- ✅ Re-collapse, independent folds; UI-only.
- ✅ C 书房 card/icon square/chevron.
- ✅ Malformed/unclosed fallback (⚠️ trailing-info leniency F13).
- ✅ Multiple independent toggles.
- ✅ Headless tree+PNG coverage.

### 07 — Enhanced code blocks
- ✅ `<lang> title="…" {N}` renders filename, language tag, full-row highlight.
- ✅ Multiple `{1,3}`, omitted braces no highlights.
- ✅ Omitted title shows only language tag + code.
- ✅ Built-in syntax highlighter + distinct highlight row in dark ink-green panel.
- ✅ Unknown language renders without syntax colors; malformed title/braces fallback; out-of-range ignored (huge numbers ignored; only-huge fence falls back safely).
- ✅ Source unchanged.
- ✅ Headless tree+PNG for titled/language-only/malformed fixtures.

### 08 — Slash palette
- ✅ Typing `/` consumed before insertion, opens palette, caret kept (`src/app.rs:406-418`).
- ✅ Round `/` button immediately left of FAB opens same palette.
- ✅ Four fixed items with icon/name/mono syntax hint `tabs`/`fold`/`rust`/`image`; no search (ticket 08’s “three” is superseded by ticket 09/spec four).
- ✅ Selection inserts at caret, closes palette, stays edit, caret after snippet, typing appends.
- ✅ Outside tap / Esc closes without changing source.
- ✅ Inserted tabs/fold render; insertion triggers autosave.
- ✅ No-usable-caret fallback appends at end (tested by corrupting editor state; real entry caret is at end via Rune `replace_text`).
- ✅ Headless coverage.

### 09 — Image embedding
- ✅ Fourth palette item with icon/name/`image` hint.
- ⚠️ Device gallery picker flow unverified; host `FileImagePicker` + Kotlin `ImageBridge` present, reencode/insert-at-caret covered headless (F8).
- ✅ Cancel leaves doc/autosave untouched (headless; Android cancel status path present).
- ⚠️ Host clipboard image paste pipeline ✅; Android clipboard image paste unverified (F8; `.on_input_paste` hook `src/editor.rs:107-111`, `src/app.rs:367-375`).
- ✅ Large image reencoded to JPEG ≤ 2,000,000 bytes (headless BMP test).
- ✅ Non-empty alt (sanitized original filename or 「图片」), editable in source; note: no dedicated “user fills alt” step despite user-story 49 wording, consistent with ticket 09 box 6.
- ✅ Corrupt/unsupported image non-blocking alert banner, doc/status untouched; ⚠️ Android read/oversize error copy wrong (F10).
- ✅ Preview renders decoded data URL (PNG/WebP tested); external paths rejected to placeholder; no external file reference.
- ⚠️ Real-device gallery flow checklist unticked/unverified (F8).

### 10 — System theme
- ✅ Light/dark Study palettes match design hexes.
- ✅ Runtime system dark switch updates all surfaces and preserves state (`tests/headless_theme.rs:1362-1458`); Android host forwards `onConfigurationChanged` dark mode (`RuneActivity.kt:411-416`) and manifest lists `uiMode`; device runtime switch unverified.
- ✅ No manual theme toggle test passes.
- ⚠️ Library/preview/edit/palette/code/tabs/fold/status themed ✅, but **图片边界** is missing (F5).
- ✅ Scripted dark contrast audit (176 text regions / 56 borders thresholds, `tests/snapshots/theme/README.md:40-47`).
- ✅ Eight light/dark PNG baselines committed + tree assertions.

### 11 — Edge cases & accessibility
- ✅ Empty doc blank preview, edit + autosave in both themes.
- ✅ Long doc 288,780 bytes / 1000 sections renders under budget, scrolls, bounded tree; Q17 full render accepted.
- ⚠️ Simple multi-block order test passes, but F1 means fenced code inside tabs/fold can drop/mangle later custom blocks (“不丢块、不乱序” not universal).
- ✅ Malformed fences/corrupt images/read failures fallback + alerts.
- ✅ A11y audit: all interactive controls named/focusable; headings/landmarks/tabs/tabpanels/folds/alerts/images named; `tests/headless_a11y.rs`.
- ✅ zh-CN strings centralized; source audit passes (syntax hints in `palette.rs` are tokens, not copy).
- ✅ Offline/no-telemetry audit: manifest no permissions/services, Cargo.lock deny list, source scan, data-URL-only images, no link/image fetch handlers (`tests/offline_audit.rs`). Link long-press handing URL to OS browser is explicitly documented as user action.
- ✅ Full fixture regression light/dark (121 tests pass).

---

## C. Locked decisions / Implementation Decisions check

| Decision | Status |
|---|---|
| Q1 source edit ↔ preview toggle | ✅ |
| Q2 single-file data-URL images | ✅ (JPEG output; alt auto-derived) |
| Q3 core extensions tabs/fold/enhanced code | ✅ (F1 parser bug on nested fences) |
| Q4 SAF user folder tree | ✅ code; device unverified |
| Q5 built-in Markdown + extension overlay, no self-written renderer | ✅ |
| Q6 Rune dev git rev pinned | ✅ `Cargo.toml:14-19`, `Cargo.lock` committed |
| Q7 Android-first, platform-agnostic core | ✅ file-provider/root seam; Android only in `cfg(target_os="android")` module + Kotlin |
| Q8 full-screen edit/preview switch | ✅ |
| Q9 slash palette | ✅ |
| Q10 autosave debounce/background/serialized | ⚠️ debounce/serialized/hooks ✅; SAF non-truncating ❌ (F2); failure navigation loss ❌ (F3); device background flush unverified (F8) |
| Q12 Kotlin SAF shell/JNI boundary | ✅ implemented; device unverified (F8); write truncation F2; sweep error F9 |
| Q14 picker+paste, reencode JPEG/WebP cap | ✅ host/headless JPEG ≤2MB; device unverified (F8); error mapping F10 |
| Q15 info-string fences & graceful fallback | ⚠️ mostly ✅; nested-fence bug F1; lenient tabs/fold info F13; enhanced code strict fallback ✅ |
| Q16 virtualized file browsing | ⚠️ virtualized `virtual_rows`, not `Tree`/`FileTree` (F12) |
| Q17 full-doc rendering | ✅ accepted and tested |
| Q18 theme follows system, no toggle | ✅ (runtime switch headless; Rune host forwards dark config) |
| Q19 headless per-doc-type tests in CI | ⚠️ tests exist; CI absent (F6); test seam deviations F7 |
| Q20 zh-CN default, central strings | ✅ (design routine “English strings written too” not present, but spec says 本期只有 zh-CN) |
| Preview + edit + library-only three surfaces | ✅ |
| Document view-state no source mutation | ✅ (tabs/fold/palette) |
| Image cancel/failure non-blocking | ✅ except Android copy F10 |
| File provider seam (root/list/read/write/auth) | ✅ (`FileProvider`/`RootBackend`/`NotesRoot`; Kotlin holds tree URI) |
| Empty/long/malformed edge handling | ✅ except nested-fence case F1 |
| Offline/no telemetry | ✅ |
| Design C visual direction | ⚠️ F4 (meta/status), F5 (image), F12 component choice |

---

## D. Design C discrepancies that matter
1. **Preview meta row** missing category pill「旅行」+ sub-info; only save status right-aligned (`src/view.rs:124-133` vs design line 14, prototype `:771-772`).
2. **Library header** missing autosave status next to path pill (`src/library.rs:411-425` vs design line 17, prototype `:709-710`); file cards also show `size · date` instead of prototype’s `size · 已自动保存` (`src/library.rs:537-580` vs prototype `:721`) — minor.
3. **Images** are natural-size, radius 4, no border/full-width (`src/view.rs:286-300`, tree probe 280×160) vs design “图片满宽 20px 圆角” / prototype `:290`; directly affects ticket 10 “图片边界”.
4. Library uses `virtual_rows` rather than `Tree`/`FileTree` (F12).

---

## E. Counts & single worst spec issue

Using one primary category per finding above (F1–F15):
- **WRONG**: 7 findings (F1, F2, F3, F9, F10, F11, F14) — 3 high/medium core/Android, 4 low.
- **MISSING**: 2 findings (F4, F6).
- **PARTIAL**: 5 findings (F5, F7, F8, F12, F13), plus per-ticket matrix caveats.
- **SCOPE CREEP**: 1 bundle (F15, 4 sub-items: `AMARKDOWN_OPEN`/host env bypass, `LocalDir::set_writable`, `ImageBridge` 32 MiB cap, stale extra docs).
- Distinct from this: device-only acceptance items in F8 are unverified/partial by environment, not proven code defects, though ticket 03 boxes 1–6 and ticket 09 device flows are not yet evidenced by a completed real-device record.

**Single worst spec issue:** **F1** — the block pipeline’s outer fence scanner ignores nested fences, so ordinary fenced code inside `tabs`/`fold` silently truncates/mangles later sections and subsequent custom blocks (reproduced with the real headless app). **F2** is the worst Android-only spec gap (direct `"wt"` write violates the explicit non-truncating SAF requirement), and **F3** is the most serious data-safety edge in the failure path.
