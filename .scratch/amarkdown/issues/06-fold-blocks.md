# 06: 折叠块（fold）

**What to build:** 预览支持 `fold` info-string 围栏：默认收起，只显示一行摘要（首行文本，过长以省略号截断）；点击展开后显示完整内容（支持标准 Markdown）；展开状态下再点收起。

**Blocked by:** 05 自定义块渲染管道 + 内容标签（tabs）

**Status:** resolved

- [ ] `fold` 围栏在预览中默认收起，显示为单行摘要（取首行文本，超长截断省略号）。
- [ ] 点击折叠块展开，显示完整内容并按标准 Markdown 渲染（段落、列表等）。
- [ ] 展开状态下再次点击可收起；开关只改界面状态，不修改 `source`。
- [ ] 样式符合 C《书房》：白色细边圆角卡片 + 图标方块 + 展开箭头。
- [ ] 畸形或未闭合的 `fold` 围栏退回普通围栏代码块，不崩溃。
- [ ] 多个折叠块各自独立展开/收起。
- [ ] headless 覆盖：收起态、展开态、再收起后的元素树与 PNG。

## Comments

- Resolved on `integration/amarkdown-v1` (ticket branch merged; code-review fixes in `163b04c`). Final verification: `cargo test --offline` → 130 passed across 18 suites. Device-only Android checks remain unverified in this environment — see `docs/android-saf-manual-verification.md` and `.scratch/amarkdown/reviews/`.
