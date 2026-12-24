# 02: 文件库与文档导航

**What to build:** 打开后进入全屏的「我的笔记」文件库：文件按文件夹分组成卡片列表，当前打开的文件用主色边框与勾选圆点标记；点一下文件卡片进入该文档的预览，点返回回到文件库。空文件夹、读取失败都有清楚提示，大目录依然流畅。

**Blocked by:** 01 应用骨架、headless 接缝与基础预览

**Status:** resolved

- [ ] 库页顶部显示「我的笔记」标题与路径胶囊（`设备 · 我的笔记` 形式），下方按文件夹分组展示文件卡片（文件名、大小等元信息；每组有文件夹标题与文件数量）。
- [ ] 当前打开的文件卡片带主色边框与勾选圆点标记；其它文件为普通细边框卡片。
- [ ] 点文件卡片进入该文档的预览；预览页点返回回到文件库。
- [ ] 空文件夹显示空状态提示，而不是空白或报错。
- [ ] 文件读取失败时显示非阻断错误提示，不崩溃且可返回库。
- [ ] 含大量文件（数千项）的文件夹使用虚拟化列表，滚动与元素树规模保持在合理范围。
- [ ] 上述场景由 headless 场景覆盖（元素树 + PNG）。

## Comments

- Resolved on `integration/amarkdown-v1` (ticket branch merged; code-review fixes in `163b04c`). Final verification: `cargo test --offline` → 130 passed across 18 suites. Device-only Android checks remain unverified in this environment — see `docs/android-saf-manual-verification.md` and `.scratch/amarkdown/reviews/`.
