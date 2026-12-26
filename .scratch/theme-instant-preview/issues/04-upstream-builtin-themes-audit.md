# 04: 35 套上游内置主题与全主题程序化审计

**What to build:** 从固定上游版本引入全部 35 套上游静态主题（11 套浅色 + 24 套深色），与书房浅/深组成 37 个类别作用域内置 preset，并让主题完整作用于全应用表面、Markdown 预览/编辑、源码编辑器、代码语法、数学块与自定义块。主题数据驱动的色板与语法色需在每个主题下可读；若现有 234 文字 / 118 边框对比度审计不通过，做最小幅度修正并逐主题记录偏差。主题选择器展示并可选完整 37 主题目录。

**Blocked by:** 3: 主题模型、主题槽与主题选择器（先跑通书房明暗）

**Status:** resolved

- [ ] 内置全部 35 套上游主题（浅 11 + 深 24，名称与上游一致）+ 书房浅/深共 37 个 preset，按类别进入对应槽位
- [ ] 37 套主题全部通过语义色、语法色、数学与自定义块渲染；不引入主题专属布局/字体；不新增网络/CSS/WebView 依赖
- [ ] 对每套不达现行对比度阈值的主题做最小修正并记录逐主题偏差清单
- [ ] 37 套主题的令牌、对比度、几何、无障碍程序化审计通过；非法/缺失主题回退书房
- [ ] 单一 headless 接缝覆盖主题切换跨全部表面（库、预览、源码编辑、设置、主题浮层、分享、大纲、斜杠、提示、数学、代码/自定义块）及 390×844/360×640 几何
- [ ] 更新相关文档/审计；37 主题目录与默认书房行为稳定

## Comments

- Implemented at `7bfbaed` on `ticket/04-upstream-builtin-themes`; merged into `main` as `2ff0ab4`.
- Delivered all 35 upstream static themes (11 light + 24 dark) with exact documented IDs/names/categories plus Study light/dark = 37 category-scoped presets, deterministic CSS/prismjs-derived palette+syntax mapping with 388 recorded minimal contrast adjustments (`docs/research/upstream-theme-palettes.md`), all-37 programmatic token/contrast/syntax/a11y/surface audits at 390×844 and 360×640, and 341 passing offline tests; 8 Study golden PNGs byte-identical, no CSS/WebView/network/layout/font changes.
- Two-axis review reports saved at `.scratch/theme-instant-preview/reviews/04-standards.md` and `04-spec.md`; review fixes (doc claims/A5/prism provenance/rounding/light fallback, compact 360×640 full-surface matrix, manual verification §12, settings loop/a11y helper/SYNTAX_KINDS cleanup) recorded in `docs/amarkdown-audit.md` §22 without changing test count.
- 148 all-theme golden PNGs (ticket 05), custom theme editor (06), JSON/SAF import-export (07), and featured-theme motion runtime (08/09) remain out of scope; real-device 37-theme visual/contrast/keyboard/performance behavior remains **UNVERIFIED** (manual checklist §12).
