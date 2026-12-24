# 01: 应用骨架、headless 接缝与基础预览

**What to build:** 打开应用就能以选定的 C《书房》浅色样式看到一份 Markdown 文档的渲染预览：标题、段落、列表、加粗、引用、链接、GFM 表格、带语法高亮的围栏代码、Rune 内建的 diff 与图表围栏、内嵌图片，以及缺失图片的占位兜底都正常显示。同时应用能在宿主上 headless 运行并输出元素树与 PNG，供自动测试重复验证；界面默认中文，控件带无障碍标签。

**Blocked by:** None (can start immediately)

**Status:** resolved

- [ ] Rune 工程已搭起并钉住一个 `dev` rev；应用可在宿主以 headless 方式启动并渲染一份 fixture 文档的预览，输出元素树与 PNG。
- [ ] 预览正确显示标题、段落、列表、加粗、引用、链接、GFM 表格与围栏代码，围栏代码带语言语法高亮。
- [ ] 内建 diff 围栏与图表围栏正常显示。
- [ ] 内嵌图片在正文中正确显示；缺失或损坏图片显示占位兜底，不崩溃。
- [ ] 预览采用 C《书房》浅色视觉 token（大号粗体标题、白色细边卡片、深墨绿代码块等基础样式）。
- [ ] 界面文案为 zh-CN 且集中在字符串目录；返回、更多等控件有可读的无障碍标签。
- [ ] 提供可重复运行的 headless 测试命令（后续切片与 CI 的入口），对上述场景有元素树 + PNG 断言。
- [ ] fixture 文档经本地目录读取，无网络依赖。

## Comments

- Resolved on `integration/amarkdown-v1` (ticket branch merged; code-review fixes in `163b04c`). Final verification: `cargo test --offline` → 130 passed across 18 suites. Device-only Android checks remain unverified in this environment — see `docs/android-saf-manual-verification.md` and `.scratch/amarkdown/reviews/`.
