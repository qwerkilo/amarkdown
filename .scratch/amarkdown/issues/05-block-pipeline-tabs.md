# 05: 自定义块渲染管道 + 内容标签（tabs）

**What to build:** 预览支持源文件中用 `tabs` info-string 围栏写的内容标签块：渲染成横向胶囊标签条，默认选中第一组，点标签切换到对应内容（内容按标准 Markdown 渲染）。同时建立自定义块渲染管道：标准 Markdown 片段仍交内建组件渲染，自定义块被隔离渲染，未知或畸形的围栏退回普通围栏代码块，且渲染永远不改写 `source`。

**Blocked by:** 02 文件库与文档导航

**Status:** resolved

- [ ] `tabs` 围栏内按 `## 标题` 分节，渲染出对应的横向胶囊标签条与默认第一组的正文。
- [ ] 点击其它标签，正文区切换为该组内容；组内条目按列表等标准 Markdown 格式显示。
- [ ] 选中的标签用主色填充胶囊，未选中用强调底色胶囊（C《书房》样式）。
- [ ] 切换标签只改变界面显示状态，不修改 `source`。
- [ ] 未知 info-string 的围栏、畸形或未闭合的 `tabs` 围栏退回为普通围栏代码块显示，不崩溃。
- [ ] 标准 CommonMark/GFM 文档（无扩展块）的渲染与 01 一致；`source` 内容不被规范化或回写。
- [ ] headless 覆盖：tabs 文档默认态、切换标签后的状态、畸形围栏文档；断言元素树与 PNG。

## Comments

- Resolved on `integration/amarkdown-v1` (ticket branch merged; code-review fixes in `163b04c`). Final verification: `cargo test --offline` → 130 passed across 18 suites. Device-only Android checks remain unverified in this environment — see `docs/android-saf-manual-verification.md` and `.scratch/amarkdown/reviews/`.
