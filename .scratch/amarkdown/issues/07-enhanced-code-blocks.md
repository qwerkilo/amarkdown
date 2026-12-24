# 07: 增强代码块

**What to build:** 预览支持增强代码块围栏：info string 形如 `<语言> title="<文件名>" {N,M}`（`title=` 与花括号行号列表都可省略）；渲染出带文件名标题行和语言小标签的代码块，被标注的行整行高亮，代码内容带语法高亮。

**Blocked by:** 05 自定义块渲染管道 + 内容标签（tabs）

**Status:** resolved

- [ ] `<语言> title="<文件名>" {N}` 的围栏渲染出文件名标题（如 `safety.rs`）、语言小标签（如 `rust`），第 N 行整行高亮。
- [ ] 行号列表 `{1,3}` 中每一行都整行高亮；省略花括号时没有高亮行。
- [ ] 省略 `title=` 时只显示语言小标签与代码，不显示文件名。
- [ ] 代码内容按语言语法高亮；高亮行底色与普通行有清晰区分（C《书房》深墨绿代码块）。
- [ ] 未知语言、畸形 title、畸形/越界行号安全回退（普通围栏代码块或忽略无效行号），不崩溃。
- [ ] 渲染不修改 `source`。
- [ ] headless 覆盖：带标题+高亮、仅语言、畸形 info string 三组 fixture 的元素树与 PNG。

## Comments

- Resolved on `integration/amarkdown-v1` (ticket branch merged; code-review fixes in `163b04c`). Final verification: `cargo test --offline` → 130 passed across 18 suites. Device-only Android checks remain unverified in this environment — see `docs/android-saf-manual-verification.md` and `.scratch/amarkdown/reviews/`.
