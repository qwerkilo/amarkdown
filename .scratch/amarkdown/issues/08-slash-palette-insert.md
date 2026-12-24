# 08: 斜杠命令面板与块插入

**What to build:** 编辑态下输入 `/` 会打开斜杠命令气泡面板且不留下字面斜杠，编辑态右下角 FAB 左侧的 `/` 圆钮也能打开同一面板。面板列出内容标签、折叠块、增强代码块三个命令（各带图标、名称、语法提示）；选中后在当前光标处插入对应的标准围栏片段，面板关闭、保持编辑态、光标停在片段末尾。点面板外或按 Esc 关闭面板且不改内容。

**Blocked by:** 04 编辑 ↔ 预览与自动保存；05 自定义块渲染管道 + 内容标签（tabs）；06 折叠块（fold）；07 增强代码块

**Status:** resolved

- [ ] 在编辑器里键入 `/` 时该字符不留在 `source` 中，斜杠命令面板打开。
- [ ] 编辑态有圆形 `/` 按钮（位于主色 FAB 左侧），点击打开同一面板。
- [ ] 面板固定三项：内容标签（`tabs`）、折叠块（`fold`）、增强代码块（`rust`）；每项带图标、名称与右侧等宽语法提示（定稿样式 C，无搜索过滤）。
- [ ] 在面板选中一项后，在当前光标位置插入对应的标准围栏片段；面板关闭、保持编辑态、光标落在片段末尾，继续输入会追加在片段之后。
- [ ] 点面板外空白或按 Esc 关闭面板，`source` 不变。
- [ ] 插入的 `tabs` 与 `fold` 片段切到预览后能正常渲染，且插入会触发自动保存。
- [ ] 插入时若没有可用光标位置（如刚切进编辑态），退化为在 `source` 末尾插入并可继续编辑。
- [ ] headless 覆盖：键入 `/` 打开、圆钮打开、选择三项后的 `source` 变化与光标行为、关闭不改内容。

## Comments

- Resolved on `integration/amarkdown-v1` (ticket branch merged; code-review fixes in `163b04c`). Final verification: `cargo test --offline` → 130 passed across 18 suites. Device-only Android checks remain unverified in this environment — see `docs/android-saf-manual-verification.md` and `.scratch/amarkdown/reviews/`.
