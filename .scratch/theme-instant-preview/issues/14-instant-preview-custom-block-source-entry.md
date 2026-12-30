# 14: 即时预览自定义块整块源码入口

**What to build:** 在块级即时预览中保持 `tabs`（`<!-- tabs -->`）、`fold`（`<!-- fold -->`/`<!-- fold open -->`）与增强代码块按上游语法的渲染和交互（标签切换、折叠展开、代码最大行展开/收起、主题与字号），并为每块提供可聚焦的「源码」按钮：点击进入现有整页 Source editor，把光标/选区与滚动定位到该自定义块源码范围，退出返回即时预览并保持同一文档、草稿与活动块/滚动位置；这些自定义块不打开块内联源码编辑器，首版不实现自定义块内层行内编辑。

**Blocked by:** 10: 即时预览基础块级编辑面

**Status:** ready-for-agent

- [x] tabs、fold、增强代码块在块级即时预览中继续按上游语法渲染与交互（含 tabs 切换、fold 展开/折叠、代码最大行展开/收起）
- [x] 每个自定义块显示可聚焦、可读名称的「源码」按钮；点击进入 Source editor 并定位到该块源码范围，不打开标准块的块内联编辑器
- [x] 从 Source editor 返回即时预览后保留当前文档、未保存草稿、活动块/滚动位置；写失败草稿保留与阻止导航规则不变
- [x] 自定义块内部嵌套行内编辑不出现在首版；无「源码」入口时渲染不回归
- [x] 无障碍、键盘、焦点与 390×844/360×640/长文档几何通过单一 headless 接缝验收；同步文档与审计

## Implementation (2026-12-29)

Implemented on `ticket/14-instant-custom-block-source-entry` (base `6ba59b9`), status kept `ready-for-agent` for the two-axis review pass.

- Rendering/state: `Block` now records its exact `range` from the existing `BlockView` parser; `InstantPreview` records a custom-block source-return snapshot (block range, entry source, active standard block + selection) and maps both back through `SourceChange::map_offset` after Source edits. `src/view.rs` adds compact focusable 「源码」 buttons with distinct accessible names (`源码：内容标签 1` / `源码：折叠块 2` / `源码：代码块 3`, help in `src/strings.rs`) to tabs/fold/enhanced-code blocks only in instant preview (hidden in reading mode; custom block interactions unchanged and no nested inline editor). `State::enter_custom_block_source` commits any pending inline edit/IME, selects the exact custom block range in `EditingSession`, enters the full-page Source editor and focuses `source-editor` (revealing block start); `restore_instant_position` restores the active inline block/draft/selection or scrolls/focuses the same custom block's 「源码」 button on return; failed-save draft retention/retry/navigation blocking unchanged.
- Tests: `tests/headless_instant_preview.rs` 19→25 (6 new: custom interactions + exact range + no inline editor; source scroll/long-doc return; active block draft + offset mapping across Source edit; failed save draft/blocking/retry; Tab/Enter/Space/focus return + both-theme a11y; 390×844/360×640 × standard/extra-large geometry). `tests/headless_code_blocks.rs` updated for the new visible 「源码」 text while still asserting max-lines=none has no expand/collapse toggle. `headless_tabs` 17, `headless_fold` 13, `headless_code_blocks` 16, `headless_a11y` 12, `headless_instant_preview` 25 passed.
- Golden: intentionally regenerated only 52 `blocks.png` baselines (2 Study root + 50 upstream) for the three new 源码 buttons; the other 156 PNGs (52 preview + 52 library + 52 edit-palette: 6 Study root + 150 upstream) stayed byte-identical. Changed pixels 8,115–8,134 per image, bbox `(20,198)–(369,623)`; 208 unique PNGs, total 16,384,461 bytes (41,303–106,120); audit **6,136 text / 3,172 border regions** (118/61 per theme, blocks 22/10, Study subset 236/122). Snapshot regen + audit run `1 passed` (654.96s).
- Docs: updated README, `docs/amarkdown-design.md`, `docs/amarkdown-upstream-alignment.md`, `docs/amarkdown-theme-instant-preview-design.md`, `docs/qa-process.md`, `docs/amarkdown-audit.md` §32, `docs/android-saf-manual-verification.md` §18, `GLOSSARY.md` (Instant preview editor / Custom block source entry), `tests/snapshots/theme/README.md`.
- Complexity/verification: commit `1d5f9bc` splits the touched high-CC functions (`blocks::parse_document` baseline CC18 and `view::code_block` baseline CC22) into small helpers with identical parse/render output (208 PNGs byte-identical, `headless_theme` snapshot verify 376.85s). After refactor: fmt/diff/clippy `-D warnings`/Android target check/kotlin-check pass; targeted suites (`headless_instant_preview` 25, `headless_tabs` 17, `headless_fold` 13, `headless_code_blocks` 16) pass; full offline run excluding the existing load-sensitive 15s-budget `headless_edge_cases::long_document_renders_within_budget_with_bounded_tree_and_scrolls` (which passed standalone) = **423 passed / 0 failed**; the pre-refactor feature commit passed full **424/424** (41 suites). Optional `coverage.sh`/`crap-gate.sh` not rerun this round (quality-doctor 7 ok / 1 warn / 0 fail; baseline not refreshed). Android real-device items remain **UNVERIFIED**.
