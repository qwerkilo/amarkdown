# 10: 即时预览基础块级编辑面

**What to build:** 在完整行内 WYSIWYG 原型 gate FAIL 且用户确认块级退路后，把预览页变成默认的块级即时预览编辑器：每个顶层标准 Markdown 块保持渲染，点击段落、标题、列表/待办、引用或代码块等块时，在该块位置打开内联源码编辑器显示该块 Markdown 源并实时重渲染；其他块保持渲染且不跳整页源码。顶部保留「源码」按钮进入现有整页 Source editor；阅读模式保持只读并隐藏编辑入口。块内编辑与 Source editor 共用同一 `EditingSession` 源码缓冲、自动保存防抖、失败保留内存草稿/重试/阻止导航与撤销语义；活动块内联编辑器支持选区、删除、复制/粘贴、IME 组合输入与撤销/重做；切换即时预览↔源码尽量保留活动块/块内选区或块偏移并滚动到同一块，越界回退块首/末尾；主题/外观切换不丢当前活动块、块内编辑内容与未保存草稿。

**Blocked by:** 2: 完整行内 WYSIWYG 原型 gate, 5: 148 张全量主题 golden 基线, 7: 主题 JSON 导入导出与 SAF 文件缝, 9: 其余 16 套 featured 主题素材与动效

**Status:** resolved

- [x] 打开笔记默认进入块级即时预览：顶层渲染块可点击；预览不再只读，也不直接进入整页源码编辑器
- [x] 点击段落/标题/列表或待办/引用/代码块在该块位置打开内联源码编辑器，显示该块 Markdown 源并在编辑时实时重渲染该块；其他块保持渲染且不跳转整页 Source editor
- [x] 活动块内联源码编辑器支持选区、删除、复制/粘贴、IME 组合输入与撤销/重做；编辑写回共享编辑会话，非活动块保持渲染且不显示源码/行内标记
- [x] 顶部「源码」进入现有整页编辑器，「阅读」进入只读并隐藏编辑入口；即时预览↔源码切换保留活动块/块偏移或选区并滚动同一块，越界回退块首/末尾
- [x] 块级即时预览与 Source editor 共用自动保存防抖、失败保留内存草稿/重试/阻止导航；主题/外观切换不丢当前活动块、块内编辑内容或草稿
- [x] 单一 headless 接缝覆盖默认页、块点击、块内编辑/重渲染、IME 模拟输入、撤销重做、模式切换、自动保存/失败/重试、主题切换，及 390×844/360×640/长文档几何；非活动块不反复重建或裁剪
- [x] 不引入完整行内 WYSIWYG 的隐藏标记/跨块字符光标语义；测试仅断言可观察角色/名称/文本/几何/焦点/真实磁盘字节，无内部 key 或硬编码主题 hex；同步设计/审计文档


## Completion (2026-12-29)

- Implemented the block-level instant preview editor on `fix/10-review` (base `5224575`; integration merge pending). Two-axis review reports archived at `.scratch/theme-instant-preview/reviews/10-{standards,spec}.md` (Standards PASS WITH FIXES; Spec PASS WITH ISSUES).
- Review fixes commit: `a5f7f80` (`fix: complete ticket 10 instant preview review fixes`), followed by this docs/tracker commit. All review findings addressed: real Light-category upstream theme-slot switch assertions; inactive block text selection/copy restored while tap-to-edit still works; inactive standard blocks memoized with stable node/subtree/geometry verification; shared undo/redo remapped through current-source diffs; single active slot/custom-block boundary close; cross-block reference definitions; centralized pending IME composition + inline edit commit on Source/Reading/Done/library transitions; complete Tab order/Ctrl+Y/swipe/HTML-degradation/selection/focus-return coverage; snapshot README/audit counts fixed to 4 Study root + 100 upstream changed and unchanged; `\[...\]` display math scanner + tests; docs/manual/GLOSSARY/coverage-module counts synced.
- Verification: `cargo fmt --check`, `git diff --check`, `cargo clippy --offline --all-targets -- -D warnings`, `cargo check --target aarch64-linux-android --offline`, `bash scripts/kotlin-check.sh` all pass; full offline suite **418 passed / 0 failed** (40 test binaries, including 19 `tests/headless_instant_preview.rs` + 12 `src/instant.rs` unit tests) via `scripts/coverage.sh` RC=0; 14 core modules = 13 executable ≥80% + `wire.rs` N/A (`instant 96.76% (777/803)`); CRAP gate vs `5224575` with full LCOV: `0 of 30 touched functions >10`, `OK: changed functions <= 10 and no baseline regression`, baseline not refreshed; all 208 theme golden PNGs SHA-256-identical to `5224575` (no visual change). Exact commands/logs in `.scratch/theme-instant-preview/reviews/10-verification.md` and audit §31.
- Android real-device items (touch block edit/selection, IME/composition, long-document performance, theme switching, TalkBack) remain **UNVERIFIED**; see `docs/android-saf-manual-verification.md` §17. Ticket 15 final golden refresh remains pending.
