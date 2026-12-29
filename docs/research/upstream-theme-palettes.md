# 上游内置主题色板映射与偏差记录（工单 04 / 工单 09）

本文件记录 AMarkdown 内置 50 套上游主题色板的固定来源、确定性映射规则、对比度最小修正、
归属/许可说明与逐主题偏差清单：工单 04 固定的 35 套静态主题（11 浅 + 24 深）加上用户
2026-12-28 批准的范围补齐——工单 09 新增的 15 套 featured 主题（7 浅 + 8 深），其中全部
17 套 featured 主题（2 套既有 + 15 套新增）接入同一原生轻量动效运行时。运行时实现位于
`src/theme_builtin.rs`（固定数据）与 `src/theme.rs`（解析与 `StudyTheme` 路径）；本文与代码
同提交固定。

## 来源与版本固定

- 上游快照提交：`ec9524d7129e63b2e72bd43de3f031aa2a4ce85e`（AutumnMark）。
- 主题清单、显示名称、类别与 ID：`packages/website/content/docs/end-user/THEMES.md` 与
  `packages/desktop/src/common/theme.ts`。工单 04 固定 35 套上游静态内置主题（11 浅色 + 24
  深色）；工单 09 按用户批准补齐其余 15 套 featured 上游主题（7 浅色 + 8 深色），合计
  **50 套上游内置主题（18 浅 + 32 深）**，加书房浅/深共 **52 个类别作用域 preset**。默认浅色
  `pine-ink` 松风明月、默认深色 `violet-diary` 暮紫日记；`light` 显示为 GitBook Teal、`dark`
  显示为 Cadmium Dark。上游 `featuredThemes` 共 40 套，除上述 17 套外其余 23 套带封面美术的
  插画/动漫主题（`valley-rift` … `haku`）不纳入内置目录、不提取色板。
- 17 套 featured 冻结清单（上游顺序）：`pine-ink`(松风明月, light)、`begonia-letter`(海棠花笺,
  light)、`airmail`(晴空航邮, light)、`sakura-breeze`(落樱春信, light)、`moonlit-sakura`(月下樱笺,
  light)、`planetary-atlas`(行星图志, light)、`konoha-dawn`(木叶初晴, light)、`konoha-scroll`(木叶忍卷,
  light)、`violet-diary`(暮紫日记, dark)、`night-orbit`(星轨夜航, dark)、`grand-theatre`(鎏金剧场,
  dark)、`celestial-planet`(赤曜行星, dark)、`spiral-galaxy`(星河旋臂, dark)、`akatsuki-night`(晓夜鸦影,
  dark)、`spiral-night`(旋臂之夜, dark)、`zodiac-cosmos`(星辰十二宫, dark)、`akatsuki-moon`(晓月写轮,
  dark)。其中 `pine-ink` 与 `violet-diary` 在工单 04 的 35 套静态目录中已存在；其余 15 套为
  工单 09 新增。内置目录顺序保持既有 35 套相对顺序不变：浅色既有 11 套后追加 7 套新增浅色
  （begonia-letter → airmail → sakura-breeze → moonlit-sakura → planetary-atlas → konoha-dawn →
  konoha-scroll），深色既有 24 套后追加 8 套新增深色（night-orbit → grand-theatre →
  celestial-planet → spiral-galaxy → akatsuki-night → spiral-night → zodiac-cosmos →
  akatsuki-moon），每类书房 preset 仍排在首位。
- 主题 CSS 变量：`packages/desktop/src/renderer/src/assets/themes/<id>.theme.css`
  (`<id>` 为下表稳定 ID；`light.theme.css` 亦在快照中；新增 15 套的 CSS 在
  `/tmp/opencode/upstream-featured-themes/<id>.theme.css`)。
- Prism 语法高亮：`packages/desktop/src/renderer/src/assets/themes/prismjs/<id>.theme.css`
  （快照中共 31 套，无 `light`/`pine-ink`/`violet-diary`/`material-dark` 文件，也无工单 09
  新增 15 套 featured 主题的 prismjs 文件）。
  `light`、`pine-ink`、`violet-diary`、`material-dark` 与新增 15 套使用下文 fallback（其中
  `light` 取同文件 CodeMirror 规则，其余按语义 fallback）。
- 快照仅存在于本机分析临时目录（`/tmp/opencode/upstream-themes/`、
  `/tmp/opencode/upstream-featured-themes/` 与 `/tmp/opencode/autumnmark-docs/THEMES.md`）；
  仓库不新增 CSS、字体、背景素材或网络依赖，只固化 50×30 = 1,500 个 `#rrggbb` 上游色值到
  Rust 源，并通过既有 `ThemePreset`/`StudyTheme` 路径应用。

## 许可与归属

AutumnMark 及其主题样式按 **MIT License** 提供；本实现仅从固定提交的 CSS/prismjs 快照提取
颜色值并作必要的可读性修正，不复制其 CSS 规则、布局、字体或插画素材。上游文档列出的
配色灵感来源（Catppuccin、Dracula、Everforest、Gruvbox、Nord、Rosé Pine、Solarized、
Tokyo Night、Gogh Themes 等）与各自许可证仍归其作者所有；MIT 版权与许可声明随上游项目保留。

## 确定性映射规则

CSS 自定义属性按文件从上到下解析（同名变量取首次出现，优先 `:root`；`var(--x[, fallback])`
递归解析；`rgba()`/`rgb(r g b / a)` 为不透明 `#rrggbb` 时按指定底色 sRGB 合成；数值按 8-bit
（最近偶数舍入，个别通道与半入相差 1–2/255））。所有最终色值都是不透明 `#rrggbb`。50 套主题均按同一规则生成，特殊分支仅限下方
注明者。

新增 15 套 featured 主题的 CSS 没有标准 `--floatBgColor`/`--buttonBgColor`/`--editorColor50/60`/
`--tableBorderColor`/`--highlightColor` 等静态主题变量，而是使用 `--editorBgColor`、
`--editorColor`、`--themeColor`、`--codeBgColor`、`--sideBarBgColor` 与主题专属 `--folio-*` 语义变量
（`--folio-ink`/`--folio-soft`/`--folio-rule`/`--folio-print`/`--folio-second`/`--folio-tint`/
`--folio-quote`/`--folio-inline`/`--folio-literal`/`--folio-mark`/`--folio-mark-ink`）。为尽量贴近
上游语义，仅向现有候选链追加既有 35 套均未定义的变量（因此既有 35 套输出逐字节不变）：
`paper` 在 `--buttonBgColor` 与通用回退之间追加 `--folio-quote`；`muted` 在既有
`--editorColor50/60`、`--sideBarTextColor`、`--blockquoteTextColor` 缺失后取 `--folio-soft`；
`border` 在既有边框/分隔变量缺失后取 `--folio-rule`；`accent_surface` 在
`--themeColor10/20`、`--highlightColor` 缺失后取 `--folio-tint`。`moonlit-sakura` 额外定义
`--codeBlockBgColor`/`--codeBlockColor`（深色代码面板），按既有 `code_bg` 首选规则命中；12 套
新增主题沿用 `--codeBgColor`，`konoha-dawn` 与 `akatsuki-night` 未定义该变量，按既定回退取
`mix(ink, canvas, 8%)`。新增 15 套均无 `--deleteColor`、`--themeColor10/20` 与
`--highlightColor`，故 `code_highlight`/`diff_removed` 按既定 accent 18% / muted 20% 混合规则
再经 A8/A9 最小修正。

### 13 个 `StudyPalette` 语义色

| token | 映射规则（按顺序取第一个存在的变量） |
|---|---|
| `canvas` | `--editorBgColor` / `--editor-bg-color`；缺失时 `--itemBgColor`（仅 `light` 主题实际走此分支，取 `#ffffff`） |
| `paper` | `--floatBgColor` / `--float-bg-color` → `--buttonBgColor` / `--button-bg-color` → `pine-ink` 用 `--paper-tint` → `--folio-quote`（仅新增 featured 主题定义）→ `light` 用 `--sideBarBgColor` → 其他回退 `--itemBgColor`/`--sideBarBgColor`/`canvas` |
| `ink` | 首个非 `inherit` 的 `--editorColor`/`--editor-color` → `--strongColor`/`--strong-color` → `--headingColor` → `--sideBarTitleColor`，按 `paper` 合成透明色 |
| `muted` | `--editorColor50` / `--editor-color-50` → `--editorColor60` / `--editor-color-60` → `--sideBarTextColor` → `--blockquoteTextColor`/`--blockquote-text-color` → `--folio-soft`，按 `paper` 合成；均缺失时 `mix(ink, paper, 55%)` |
| `border` | `--tableBorderColor`/`--table-border-color` → `--hrColor`/`--hr-color` → `--floatBorderColor`/`--float-border-color` → `--sideBarBorderColor` → `--folio-rule`；均缺失时 `mix(ink, paper, 18%)` |
| `accent` | `--themeColor`/`--theme-color` → `--proseAccent` → `--linkColor`/`--link-color`，按 `paper` 合成透明色 |
| `accent_surface` | `--themeColor10` 按 `paper` 合成 → `--themeColor20`/`--highlightColor`/`--highlight-color` 按 `paper` 合成 → `--folio-tint`（仅新增 featured 主题定义）→ `mix(accent, paper, 10%)` |
| `on_accent` | `--buttonPrimaryFontColor`/`--button-primary-font-color`；缺失时按最终 `accent` 与白/黑对比度较高者取 `#ffffff` 或 `#000000`（`light`/`pine-ink` 取白，`violet-diary` 取黑） |
| `code_bg` | `--code-block-bg-color`/`--codeBlockBgColor` 按 `canvas` 合成（`light` 用 `--codeBgColor`）→ `--codeBgColor` 按 `canvas` 合成 → `mix(ink, canvas, 8%)` |
| `code_ink` | `--code-block-color`/`--codeBlockColor` → `--editorColor`/`--editor-color` 按 `code_bg` 合成 → `ink` |
| `code_muted` | `--editorColor60`/`--editor-color-60` → `--editorColor50`/`--editor-color-50` → `--sideBarTextColor` → `--editorColor`，均按 `code_bg` 合成；缺失时 `mix(code_ink, code_bg, 70%)` |
| `code_highlight` | 源色（`--highlightColor`/`--highlight-color` → `--mu-code-line-highlight` → `--themeColor20`）按其在 CSS 中的初始 alpha 混合到 `code_bg`；再取最接近初始 alpha 且满足 “高亮带/`code_bg` ≥ 1.2 且与 `code_bg` 同亮度侧以便同一 `code_ink` 达到 4.5” 的混合比；缺失源色时用 `accent` 以 18% 混合 |
| `diff_removed` | 源色 `--deleteColor`/`--delete-color`（缺失时用 `muted`）以 20% 混合到 `code_bg`；再取最接近 20% 且满足 “diff 带/`code_bg` ≥ 1.1 且与 `code_bg` 同亮度侧以便 `code_ink` 达到 4.5” 的混合比 |

### 17 个 `ThemeSyntaxPalette` 语法色

有 prismjs 的 31 套主题按 Prism token 组取色（每个语法类型取下列第一个存在的 token；同一组选取
首次声明的 `color` 值）：

| Syntax kind | Prism token 候选（依序） |
|---|---|
| `keyword` | `keyword`, `atrule` |
| `string` | `string`, `char`, `attr-value`, `selector`, `builtin` |
| `number` | `number`, `boolean` |
| `comment` | `comment`, `prolog`, `doctype`, `cdata` |
| `type` | `class-name`, `builtin`, `namespace` |
| `function` | `function` |
| `property` | `property`, `tag`, `constant`, `symbol` |
| `punctuation` | `punctuation` |
| `inserted` | `inserted` |
| `deleted` | `deleted` |
| `parameter` | `parameter`, `variable` |
| `heading` | `heading`, `atrule`, `function` |
| `link` | `url`, `attr-value`, `string` |
| `operator` | `operator`, `entity`, `url` |
| `regex` | `regex`, `important`, `variable` |
| `attribute` | `attr-name`, `tag` |
| `variable` | `variable`, `constant` |

Prism token 缺失时按语义回退：`comment=adjusted muted`；`property`/`punctuation`/`deleted`/
`parameter`/`attribute`/`variable=adjusted ink`；其余（`keyword`/`string`/`number`/`type`/
`function`/`inserted`/`heading`/`link`/`operator`/`regex`）=`adjusted accent`，再执行 S1 对比度修正。

无 prismjs 文件的 4 套主题的固定 fallback：

- `light`（GitBook Teal）：`light.theme.css` 的 CodeMirror 规则直接定义 `#414d58`（`comment`）、
  `#255d4f`（`heading`）、`#24578e`（`string`）、`#17604d`（`keyword`）、`#80450e`（`number`）、
  `#654383`（`function`/`type` 对应 `.cm-def`），`punctuation` 取 `--editorColor` `#3b454e`；
  其余语法类型复用上列最近语义组（`deleted`→comment、`regex`/`variable`→string、
  `link`/`inserted`→keyword、`property`/`operator`/`attribute`/`parameter`→number），再执行 S1 对比度修正。
- `pine-ink`、`violet-diary`、`material-dark`：无语义语法变量，未解析其内联 token/CodeMirror 选择器，
  按上面的语义 fallback（`muted`/`ink`/`accent` 派生）后再执行 S1。
- 工单 09 新增的 15 套 featured 主题：固定快照中没有对应 `prismjs/<id>.theme.css`（`prismjs/`
  仍只有既有 31 套静态主题文件），未解析其内联 `--folio-*`/CodeMirror 选择器作为语法 token，
  全部沿用上述语义 fallback（`comment` = adjusted `muted`；`property`/`punctuation`/`deleted`/
  `parameter`/`attribute`/`variable` = adjusted `ink`；其余 = adjusted `accent`），再执行 S1。
  逐主题来源/回退见下方「工单 09 新增主题来源与回退」。

### 对比度最小修正规则

按现有 WCAG 相对亮度阈值，对映射所得颜色仅在必要时作最小幅度 sRGB 调整：沿原色到黑或白的
直线（8-bit sRGB 通道空间二分搜索最小混合比例，取满足阈值且偏移最小的方向）调整到刚好通过；
不改变其他主题 token。规则编号如下（偏差表引用）：

- **A1 `accent`**：相对 `paper`/`canvas`/`accent_surface` ≥ 4.5
- **A2 `on_accent`**：相对 `accent` ≥ 4.5
- **A3 `ink`**：相对 `paper`/`canvas`/`accent_surface` ≥ 4.5
- **A4 `muted`**：相对 `paper`/`canvas`/`accent_surface` ≥ 3.0
- **A5 `border`**：相对 `paper` ≥ 1.2（与现有对比度审计的 hairline palette border 口径一致；
  不修改书房 border 以保持既有基线，也不将 `canvas`/`accent_surface` 作为 A5 的修正或断言目标）
- **A6 `code_ink`**：相对 `code_bg`/`code_highlight`/`diff_removed` ≥ 4.5
- **A7 `code_muted`**：相对 `code_bg` ≥ 3.0
- **A8 `code_highlight`**：按上文混合比规则；偏差表附最终 blend `f`
- **A9 `diff_removed`**：按上文混合比规则；偏差表附最终 blend `f`
- **S1 语法色**：每个语法 token 相对本主题 `code_bg` ≥ 4.5

上述阈值在 `tests/headless_theme.rs` 的全部 52 个内置 preset（52 = 书房浅/深 + 50 上游）上由
`contrast_audit_meets_documented_thresholds_for_all_builtin_themes` 断言（其中 border 仅断言
`paper` 对比度）；残留偏差全部列于下表（颜色均为相对上游映射及语义 fallback 的最终修正值）。

### 工单 09 新增主题来源与回退

| 主题 | 类别 | 固定来源 | 语法色来源/回退 | 偏差项 |
|---|---|---|---|---:|
| 海棠花笺 (`begonia-letter`) | light | `begonia-letter.theme.css`（`--editorBgColor`/`--editorColor`/`--themeColor`/`--codeBgColor`/`--sideBarBgColor`/`--folio-quote`/`--folio-soft`/`--folio-rule`/`--folio-tint`） | 无 prismjs → 语义 fallback | 0 |
| 晴空航邮 (`airmail`) | light | `airmail.theme.css`（同列变量） | 无 prismjs → 语义 fallback | 0 |
| 落樱春信 (`sakura-breeze`) | light | `sakura-breeze.theme.css`（同列变量） | 无 prismjs → 语义 fallback | 11 |
| 月下樱笺 (`moonlit-sakura`) | light | `moonlit-sakura.theme.css`（同列变量 + `--codeBlockBgColor`/`--codeBlockColor`） | 无 prismjs → 语义 fallback | 19 |
| 行星图志 (`planetary-atlas`) | light | `planetary-atlas.theme.css`（同列变量） | 无 prismjs → 语义 fallback | 0 |
| 木叶初晴 (`konoha-dawn`) | light | `konoha-dawn.theme.css`（同列变量） | 无 prismjs → 语义 fallback | 0 |
| 木叶忍卷 (`konoha-scroll`) | light | `konoha-scroll.theme.css`（同列变量） | 无 prismjs → 语义 fallback | 12 |
| 星轨夜航 (`night-orbit`) | dark | `night-orbit.theme.css`（同列变量） | 无 prismjs → 语义 fallback | 0 |
| 鎏金剧场 (`grand-theatre`) | dark | `grand-theatre.theme.css`（同列变量） | 无 prismjs → 语义 fallback | 0 |
| 赤曜行星 (`celestial-planet`) | dark | `celestial-planet.theme.css`（同列变量） | 无 prismjs → 语义 fallback | 0 |
| 星河旋臂 (`spiral-galaxy`) | dark | `spiral-galaxy.theme.css`（同列变量） | 无 prismjs → 语义 fallback | 0 |
| 晓夜鸦影 (`akatsuki-night`) | dark | `akatsuki-night.theme.css`（同列变量） | 无 prismjs → 语义 fallback | 0 |
| 旋臂之夜 (`spiral-night`) | dark | `spiral-night.theme.css`（同列变量） | 无 prismjs → 语义 fallback | 0 |
| 星辰十二宫 (`zodiac-cosmos`) | dark | `zodiac-cosmos.theme.css`（同列变量） | 无 prismjs → 语义 fallback | 0 |
| 晓月写轮 (`akatsuki-moon`) | dark | `akatsuki-moon.theme.css`（同列变量） | 无 prismjs → 语义 fallback | 0 |

上表 15 套合计 **42 项** 新偏差（既有 35 套 388 项不变），全部由确定性映射脚本按同一规则生成并
写入 `src/theme_builtin.rs`；新增主题全部通过 `contrast_audit_meets_documented_thresholds_for_all_builtin_themes`
与 `all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit`。

## 逐主题偏差清单（共 430 项 token 调整 = 既有 35 套 388 项 + 工单 09 新增 15 套 42 项）

| 主题 | 偏差（token 上游/fallback 映射值 → 最终值 (规则)） |
|---|---|
| Ayu Light (`ayu-light`) | `accent` #399ee6 → #276c9e (A1)<br>`muted` #a4a8ab → #818487 (A4)<br>`border` #dbdbdb → #d3d3d3 (A5)<br>`code_ink` #575f66 → #555c63 (A6)<br>`code_muted` #94999d → #878b8f (A7)<br>`syntax.keyword` #fa8d3e → #a25b28 (S1)<br>`syntax.string` #86b300 → #597700 (S1)<br>`syntax.number` #a37acc → #805fa0 (S1)<br>`syntax.comment` #abb0b6 → #6b6e71 (S1)<br>`syntax.type` #f2ae49 → #8e662b (S1)<br>`syntax.function` #f2ae49 → #8e662b (S1)<br>`syntax.property` #f07171 → #ad5151 (S1)<br>`syntax.inserted` #86b300 → #597700 (S1)<br>`syntax.deleted` #f07171 → #ad5151 (S1)<br>`syntax.parameter` #399ee6 → #2972a7 (S1)<br>`syntax.heading` #f2ae49 → #8e662b (S1)<br>`syntax.link` #4cbf99 → #317a62 (S1)<br>`syntax.operator` #4cbf99 → #317a62 (S1)<br>`syntax.regex` #399ee6 → #2972a7 (S1)<br>`syntax.attribute` #86b300 → #597700 (S1)<br>`syntax.variable` #399ee6 → #2972a7 (S1) |
| Catppuccin Latte (`catppuccin-latte`) | `accent` #1e66f5 → #1a58d3 (A1)<br>`muted` #999cac → #7a7c89 (A4)<br>`border` #ccd0da → #c6c9d3 (A5)<br>`code_ink` #4c4f69 → #4c4e68 (A6)<br>`code_muted` #8a8d9f → #828596 (A7)<br>`syntax.keyword` #8839ef → #8738ed (S1)<br>`syntax.string` #40a02b → #307820 (S1)<br>`syntax.number` #fe640b → #b34708 (S1)<br>`syntax.comment` #9ca0b0 → #666973 (S1)<br>`syntax.type` #1e66f5 → #1c5fe5 (S1)<br>`syntax.function` #1e66f5 → #1c5fe5 (S1)<br>`syntax.property` #d20f39 → #d00f39 (S1)<br>`syntax.inserted` #40a02b → #307820 (S1)<br>`syntax.deleted` #d20f39 → #d00f39 (S1)<br>`syntax.parameter` #df8e1d → #935d13 (S1)<br>`syntax.heading` #1e66f5 → #1c5fe5 (S1)<br>`syntax.link` #179299 → #12747a (S1)<br>`syntax.operator` #179299 → #12747a (S1)<br>`syntax.regex` #df8e1d → #935d13 (S1)<br>`syntax.attribute` #40a02b → #307820 (S1)<br>`syntax.variable` #df8e1d → #935d13 (S1) |
| Everforest Light (`everforest-light`) | `accent` #8da101 → #616e01 (A1)<br>`ink` #5c6a72 → #5c6971 (A3)<br>`muted` #a8ada6 → #818580 (A4)<br>`border` #e2ddc5 → #d8d3bd (A5)<br>`code_ink` #5c6a72 → #515d65 (A6)<br>`code_muted` #99a09b → #858c87 (A7)<br>`syntax.keyword` #f57d26 → #aa561a (S1)<br>`syntax.string` #8da101 → #667401 (S1)<br>`syntax.number` #df69ba → #a54e8a (S1)<br>`syntax.comment` #939f91 → #676f66 (S1)<br>`syntax.type` #dfa000 → #8f6600 (S1)<br>`syntax.function` #dfa000 → #8f6600 (S1)<br>`syntax.property` #f85552 → #bf423f (S1)<br>`syntax.inserted` #8da101 → #667401 (S1)<br>`syntax.deleted` #f85552 → #bf423f (S1)<br>`syntax.parameter` #3a94c5 → #2d739a (S1)<br>`syntax.heading` #dfa000 → #8f6600 (S1)<br>`syntax.link` #35a77c → #277a5b (S1)<br>`syntax.operator` #35a77c → #277a5b (S1)<br>`syntax.regex` #3a94c5 → #2d739a (S1)<br>`syntax.attribute` #8da101 → #667401 (S1)<br>`syntax.variable` #3a94c5 → #2d739a (S1) |
| GitBook Teal (`light`) | `accent` #15ac8e → #0f7964 (A1)<br>`border` #e6ecf1 → #d4d9de (A5)<br>`code_highlight` #bcdfdd → #badfdc (A8 f=0.208) |
| Graphite Light (`graphite`) | `accent` #6886aa → #506783 (A1)<br>`ink` #65696a → #626667 (A3)<br>`muted` #8c8e90 → #808183 (A4)<br>`border` #e5e5e5 → #cfcfcf (A5)<br>`code_ink` #505558 → #4e5356 (A6)<br>`syntax.keyword` #6886aa → #57708f (S1)<br>`syntax.string` #5f9ea0 → #477677 (S1)<br>`syntax.number` #7b68ee → #6d5cd3 (S1)<br>`syntax.comment` #969696 → #6e6e6e (S1)<br>`syntax.type` #b8860b → #8e6708 (S1)<br>`syntax.function` #b8860b → #8e6708 (S1)<br>`syntax.property` #cd5c5c → #b14f4f (S1)<br>`syntax.inserted` #5f9ea0 → #477677 (S1)<br>`syntax.deleted` #cd5c5c → #b14f4f (S1)<br>`syntax.parameter` #cd5c5c → #b14f4f (S1)<br>`syntax.heading` #b8860b → #8e6708 (S1)<br>`syntax.link` #708090 → #626f7d (S1)<br>`syntax.operator` #708090 → #626f7d (S1)<br>`syntax.regex` #cd5c5c → #b14f4f (S1)<br>`syntax.attribute` #5f9ea0 → #477677 (S1)<br>`syntax.variable` #cd5c5c → #b14f4f (S1) |
| Gruvbox Light (`gruvbox-light`) | `accent` #458588 → #336164 (A1)<br>`muted` #948a74 → #7d7562 (A4)<br>`border` #d9c79c → #d0be95 (A5)<br>`syntax.string` #79740e → #68630c (S1)<br>`syntax.comment` #928374 → #6a5f55 (S1)<br>`syntax.type` #b57614 → #86570f (S1)<br>`syntax.function` #b57614 → #86570f (S1)<br>`syntax.inserted` #79740e → #68630c (S1)<br>`syntax.parameter` #af3a03 → #ad3a03 (S1)<br>`syntax.heading` #b57614 → #86570f (S1)<br>`syntax.link` #427b58 → #3a6b4d (S1)<br>`syntax.operator` #427b58 → #3a6b4d (S1)<br>`syntax.regex` #af3a03 → #ad3a03 (S1)<br>`syntax.attribute` #79740e → #68630c (S1)<br>`syntax.variable` #af3a03 → #ad3a03 (S1) |
| 松风明月 (`pine-ink`) | `muted` #a7c2b5 → #6f8078 (A4)<br>`border` #d3ded1 → #c1ccc0 (A5)<br>`syntax.keyword` #396953 → #7f9e8f (S1)<br>`syntax.string` #396953 → #7f9e8f (S1)<br>`syntax.number` #396953 → #7f9e8f (S1)<br>`syntax.comment` #6f8078 → #8d9b94 (S1)<br>`syntax.type` #396953 → #7f9e8f (S1)<br>`syntax.function` #396953 → #7f9e8f (S1)<br>`syntax.property` #303c35 → #929995 (S1)<br>`syntax.punctuation` #303c35 → #929995 (S1)<br>`syntax.inserted` #396953 → #7f9e8f (S1)<br>`syntax.deleted` #303c35 → #929995 (S1)<br>`syntax.parameter` #303c35 → #929995 (S1)<br>`syntax.heading` #396953 → #7f9e8f (S1)<br>`syntax.link` #396953 → #7f9e8f (S1)<br>`syntax.operator` #396953 → #7f9e8f (S1)<br>`syntax.regex` #396953 → #7f9e8f (S1)<br>`syntax.attribute` #303c35 → #929995 (S1)<br>`syntax.variable` #303c35 → #929995 (S1) |
| Rosé Pine Dawn (`rose-pine-dawn`) | `accent` #907aa9 → #6d5d81 (A1)<br>`muted` #a49ead → #827e8a (A4)<br>`border` #e0d6cd → #d5cbc3 (A5)<br>`code_muted` #958ea3 → #8a8498 (A7)<br>`syntax.keyword` #907aa9 → #746389 (S1)<br>`syntax.string` #ea9d34 → #906020 (S1)<br>`syntax.number` #d7827e → #955a58 (S1)<br>`syntax.comment` #9893a5 → #6c6875 (S1)<br>`syntax.property` #b4637a → #9a5569 (S1)<br>`syntax.punctuation` #797593 → #6b6782 (S1)<br>`syntax.inserted` #ea9d34 → #906020 (S1)<br>`syntax.deleted` #b4637a → #9a5569 (S1)<br>`syntax.parameter` #b4637a → #9a5569 (S1)<br>`syntax.link` #56949f → #42717a (S1)<br>`syntax.operator` #56949f → #42717a (S1)<br>`syntax.regex` #b4637a → #9a5569 (S1)<br>`syntax.attribute` #ea9d34 → #906020 (S1)<br>`syntax.variable` #b4637a → #9a5569 (S1) |
| Solarized Light (`solarized-light`) | `accent` #268bd2 → #1c669b (A1)<br>`ink` #657b83 → #53656b (A3)<br>`muted` #aab2ac → #7a7f7b (A4)<br>`border` #dcd6c3 → #d0cab9 (A5)<br>`code_ink` #657b83 → #47565c (A6)<br>`code_muted` #9ca7a4 → #7f8785 (A7)<br>`syntax.keyword` #859900 → #616f00 (S1)<br>`syntax.string` #2aa198 → #1e746e (S1)<br>`syntax.number` #d33682 → #bb3074 (S1)<br>`syntax.comment` #93a1a1 → #616a6a (S1)<br>`syntax.type` #b58900 → #846400 (S1)<br>`syntax.function` #b58900 → #846400 (S1)<br>`syntax.property` #268bd2 → #1e6da5 (S1)<br>`syntax.punctuation` #586e75 → #576c73 (S1)<br>`syntax.inserted` #2aa198 → #1e746e (S1)<br>`syntax.deleted` #268bd2 → #1e6da5 (S1)<br>`syntax.parameter` #cb4b16 → #b64314 (S1)<br>`syntax.heading` #b58900 → #846400 (S1)<br>`syntax.link` #cb4b16 → #b64314 (S1)<br>`syntax.operator` #cb4b16 → #b64314 (S1)<br>`syntax.regex` #cb4b16 → #b64314 (S1)<br>`syntax.attribute` #2aa198 → #1e746e (S1)<br>`syntax.variable` #cb4b16 → #b64314 (S1) |
| Tokyo Night Light (`tokyo-night-light`) | `accent` #34548a → #2f4c7e (A1)<br>`muted` #7e8293 → #636674 (A4)<br>`border` #b0b1b7 → #acacb2 (A5)<br>`code_ink` #343b58 → #343a57 (A6)<br>`code_muted` #6f7487 → #6b6f82 (A7)<br>`syntax.string` #485e30 → #465b2f (S1)<br>`syntax.number` #965027 → #814522 (S1)<br>`syntax.comment` #9699a3 → #53555b (S1)<br>`syntax.property` #8c4351 → #853f4d (S1)<br>`syntax.inserted` #485e30 → #465b2f (S1)<br>`syntax.deleted` #8c4351 → #853f4d (S1)<br>`syntax.parameter` #8f5e15 → #744d11 (S1)<br>`syntax.link` #166775 → #145d6a (S1)<br>`syntax.operator` #166775 → #145d6a (S1)<br>`syntax.regex` #8f5e15 → #744d11 (S1)<br>`syntax.attribute` #485e30 → #465b2f (S1)<br>`syntax.variable` #8f5e15 → #744d11 (S1) |
| Ulysses Light (`ulysses`) | `accent` #0c8bba → #0a769f (A1)<br>`ink` #939393 → #6e6e6e (A3)<br>`muted` #b2b2b2 → #8b8b8b (A4)<br>`border` #e5e5e5 → #dddddd (A5)<br>`code_ink` #656565 → #4d4d4d (A6)<br>`code_muted` #999c9d → #86898a (A7)<br>`syntax.keyword` #0c8bba → #0a739b (S1)<br>`syntax.string` #1a9f7f → #147961 (S1)<br>`syntax.number` #7a70ba → #6c63a5 (S1)<br>`syntax.comment` #999999 → #6b6b6b (S1)<br>`syntax.type` #d16a3d → #a75431 (S1)<br>`syntax.function` #d16a3d → #a75431 (S1)<br>`syntax.property` #c75991 → #a84b7b (S1)<br>`syntax.inserted` #1a9f7f → #147961 (S1)<br>`syntax.deleted` #c75991 → #a84b7b (S1)<br>`syntax.parameter` #c75991 → #a84b7b (S1)<br>`syntax.heading` #d16a3d → #a75431 (S1)<br>`syntax.link` #708090 → #606d7b (S1)<br>`syntax.operator` #708090 → #606d7b (S1)<br>`syntax.regex` #c75991 → #a84b7b (S1)<br>`syntax.attribute` #1a9f7f → #147961 (S1)<br>`syntax.variable` #c75991 → #a84b7b (S1) |
| 暮紫日记 (`violet-diary`) | 无（上游映射颜色均达到阈值） |
| Ayu Dark (`ayu-dark`) | `muted` #636467 → #6e6f71 (A4)<br>`border` #131721 → #2f333b (A5)<br>`code_ink` #bfbdb6 → #f6f5f4 (A6)<br>`syntax.comment` #626a73 → #7a8188 (S1) |
| Ayu Mirage (`ayu-mirage`) | `muted` #797c7f → #848789 (A4)<br>`border` #272d38 → #444952 (A5)<br>`code_highlight` #a98c54 → #88744d (A8 f=0.449)<br>`code_ink` #cbccc6 → #fefffe (A6)<br>`syntax.comment` #5c6773 → #8c949d (S1) |
| Cadmium Dark (`dark`) | `accent` #409eff → #76baff (A1)<br>`on_accent` #ffffff → #474747 (A2)<br>`border` #363839 → #515354 (A5)<br>`code_highlight` #5885b4 → #5479a1 (A8 f=0.495)<br>`code_ink` #f8f8f2 → #fefefe (A6)<br>`syntax.number` #ae81ff → #c09eff (S1)<br>`syntax.comment` #9f9f9f → #afafaf (S1)<br>`syntax.property` #f92672 → #fc8cb4 (S1)<br>`syntax.inserted` #22863a → #84bc91 (S1)<br>`syntax.deleted` #b31d28 → #df9ea3 (S1)<br>`syntax.link` #e67e65 → #ec9a87 (S1)<br>`syntax.operator` #e67e65 → #ec9a87 (S1) |
| Catppuccin Mocha (`catppuccin-mocha`) | `muted` #7f849c → #8589a0 (A4)<br>`border` #313244 → #4a4b5a (A5)<br>`code_highlight` #6680b1 → #5f77a4 (A8 f=0.528)<br>`code_ink` #cdd6f4 → #ffffff (A6)<br>`syntax.comment` #6c7086 → #979aaa (S1) |
| cyberdream (`cyberdream`) | `border` #1e2124 → #373a3c (A5)<br>`syntax.comment` #7b8496 → #7f8899 (S1) |
| Dracula (`dracula`) | `accent` #bd93f9 → #d3b8fb (A1)<br>`on_accent` #ffffff → #515151 (A2)<br>`border` #44475a → #5a5d6d (A5)<br>`code_highlight` #8d75b9 → #806ca8 (A8 f=0.493)<br>`code_ink` #f8f8f2 → #fffffe (A6)<br>`syntax.keyword` #ff79c6 → #ff93d1 (S1)<br>`syntax.number` #bd93f9 → #c9a7fa (S1)<br>`syntax.comment` #6272a4 → #adb6d0 (S1)<br>`syntax.property` #ff79c6 → #ff93d1 (S1)<br>`syntax.deleted` #ff79c6 → #ff93d1 (S1) |
| Everforest Dark (`everforest-dark`) | `accent` #a7c080 → #a8c181 (A1)<br>`muted` #848277 → #97968c (A4)<br>`border` #343f44 → #4d575b (A5)<br>`code_highlight` #798c68 → #6a7c60 (A8 f=0.474)<br>`code_ink` #d3c6aa → #ffffff (A6)<br>`syntax.keyword` #e67e80 → #e98e90 (S1)<br>`syntax.comment` #859289 → #9faaa2 (S1)<br>`syntax.property` #e67e80 → #e98e90 (S1)<br>`syntax.deleted` #e67e80 → #e98e90 (S1) |
| Gruvbox Dark (`gruvbox-dark`) | `accent` #83a598 → #98b5aa (A1)<br>`muted` #948a74 → #968d77 (A4)<br>`border` #3c3836 → #514e4c (A5)<br>`code_highlight` #ae8832 → #907233 (A8 f=0.440)<br>`code_ink` #ebdbb2 → #fffffe (A6)<br>`syntax.keyword` #fb4934 → #fc7b6b (S1)<br>`syntax.number` #d3869b → #d58da1 (S1)<br>`syntax.comment` #928374 → #aba094 (S1)<br>`syntax.property` #fb4934 → #fc7b6b (S1)<br>`syntax.deleted` #fb4934 → #fc7b6b (S1) |
| Horizon Dark (`horizon-dark`) | `accent` #e95678 → #ec6a88 (A1)<br>`on_accent` #ffffff → #2e2e2e (A2)<br>`border` #232530 → #393a44 (A5)<br>`code_ink` #d5d8da → #d7dadb (A6)<br>`syntax.comment` #6c6f93 → #878aa7 (S1)<br>`syntax.property` #e95678 → #e95a7b (S1)<br>`syntax.deleted` #e95678 → #e95a7b (S1) |
| Kanagawa (`kanagawa`) | `accent` #7e9cd8 → #819ed9 (A1)<br>`border` #2a2a37 → #41414c (A5)<br>`code_ink` #dcd7ba → #f3f2e8 (A6)<br>`syntax.keyword` #957fb8 → #9d88bd (S1)<br>`syntax.comment` #727169 → #92928b (S1)<br>`syntax.property` #c34043 → #d47779 (S1)<br>`syntax.deleted` #c34043 → #d47779 (S1) |
| Material Dark (`material-dark`) | `accent` #f48237 → #f8ac79 (A1)<br>`on_accent` #ffffff → #4c4c4c (A2)<br>`ink` #959ca9 → #b8bdc5 (A3)<br>`border` #4f585e → #515a5f (A5)<br>`syntax.comment` #a0a7b4 → #abb1bd (S1) |
| Monokai Pro (`monokai-pro`) | `border` #403e41 → #5b595b (A5)<br>`code_highlight` #b39a57 → #85754e (A8 f=0.360)<br>`code_ink` #fcfcfa → #fffffe (A6)<br>`syntax.keyword` #ff6188 → #ff82a0 (S1)<br>`syntax.number` #ab9df2 → #ac9ef2 (S1)<br>`syntax.comment` #727072 → #aaa9aa (S1)<br>`syntax.property` #ff6188 → #ff82a0 (S1)<br>`syntax.deleted` #ff6188 → #ff82a0 (S1) |
| Nightfox (`nightfox`) | `accent` #719cd6 → #7aa3d9 (A1)<br>`muted` #777e87 → #7b828a (A4)<br>`border` #212e3f → #394554 (A5)<br>`code_ink` #cdcecf → #f1f1f2 (A6)<br>`syntax.keyword` #9d79d6 → #a584d9 (S1)<br>`syntax.comment` #738091 → #8a95a3 (S1)<br>`syntax.property` #c94f6d → #d5788f (S1)<br>`syntax.deleted` #c94f6d → #d5788f (S1) |
| Nord (`nord`) | `accent` #81a1c1 → #a7bed4 (A1)<br>`muted` #8a909e → #9398a5 (A4)<br>`border` #3b4252 → #515866 (A5)<br>`code_highlight` #657b95 → #637892 (A8 f=0.573)<br>`code_ink` #d8dee9 → #feffff (A6)<br>`syntax.keyword` #81a1c1 → #96b1cb (S1)<br>`syntax.number` #b48ead → #c3a5bd (S1)<br>`syntax.comment` #616e88 → #a6aebc (S1)<br>`syntax.property` #81a1c1 → #96b1cb (S1)<br>`syntax.deleted` #81a1c1 → #96b1cb (S1)<br>`syntax.link` #81a1c1 → #96b1cb (S1)<br>`syntax.operator` #81a1c1 → #96b1cb (S1) |
| One Dark (`one-dark`) | `accent` #4d78cc → #7093d6 (A1)<br>`on_accent` #ffffff → #2c2c2c (A2)<br>`muted` #5f6570 → #70767f (A4)<br>`border` #363839 → #383a3a (A5)<br>`code_ink` #abb2bf → #babfca (A6)<br>`code_muted` #757c8a → #838996 (A7)<br>`syntax.keyword` #c678dd → #d193e4 (S1)<br>`syntax.number` #d19a66 → #d49f6e (S1)<br>`syntax.comment` #5c6370 → #a6aab1 (S1)<br>`syntax.function` #61afef → #62b0ef (S1)<br>`syntax.property` #d19a66 → #d49f6e (S1)<br>`syntax.deleted` #d19a66 → #d49f6e (S1)<br>`syntax.parameter` #c678dd → #d193e4 (S1)<br>`syntax.heading` #c678dd → #d193e4 (S1)<br>`syntax.link` #56b6c2 → #57b7c3 (S1)<br>`syntax.operator` #56b6c2 → #57b7c3 (S1)<br>`syntax.regex` #c678dd → #d193e4 (S1)<br>`syntax.attribute` #d19a66 → #d49f6e (S1)<br>`syntax.variable` #c678dd → #d193e4 (S1) |
| Oxocarbon Dark (`oxocarbon-dark`) | `border` #262626 → #3f3f3f (A5)<br>`code_ink` #f2f4f8 → #fbfbfd (A6)<br>`syntax.comment` #525252 → #8c8c8c (S1) |
| Palenight (`palenight`) | `accent` #82aaff → #89aeff (A1)<br>`ink` #a6accd → #a8aece (A3)<br>`muted` #6c728d → #888da2 (A4)<br>`border` #32374d → #4a4e61 (A5)<br>`code_highlight` #627cb8 → #5d75ae (A8 f=0.543)<br>`code_ink` #a6accd → #fefefe (A6)<br>`code_muted` #787d9a → #7b809c (A7)<br>`syntax.comment` #676e95 → #9b9fb9 (S1)<br>`syntax.property` #f07178 → #f17e84 (S1)<br>`syntax.deleted` #f07178 → #f17e84 (S1) |
| Rosé Pine (`rose-pine`) | `border` #1f1d2e → #3a3947 (A5)<br>`code_highlight` #82709d → #806f9b (A8 f=0.591)<br>`code_ink` #e0def4 → #ffffff (A6)<br>`syntax.string` #31748f → #568da3 (S1)<br>`syntax.comment` #6e6a86 → #87839a (S1)<br>`syntax.inserted` #31748f → #568da3 (S1)<br>`syntax.attribute` #31748f → #568da3 (S1) |
| Rosé Pine Moon (`rose-pine-moon`) | `border` #2a273f → #444157 (A5)<br>`code_highlight` #8674a4 → #806e9d (A8 f=0.559)<br>`code_ink` #e0def4 → #fffeff (A6)<br>`syntax.comment` #6e6a86 → #918ea3 (S1)<br>`syntax.type` #3e8fb0 → #4f99b7 (S1)<br>`syntax.function` #3e8fb0 → #4f99b7 (S1)<br>`syntax.punctuation` #908caa → #908daa (S1)<br>`syntax.heading` #3e8fb0 → #4f99b7 (S1) |
| Solarized Dark (`solarized-dark`) | `accent` #268bd2 → #5da9dd (A1)<br>`ink` #839496 → #96a5a6 (A3)<br>`muted` #45656c → #6d878c (A4)<br>`border` #073642 → #204b55 (A5)<br>`diff_removed` #32353e → #3e353d (A9 f=0.256)<br>`code_ink` #839496 → #dce1e1 (A6)<br>`code_muted` #516e74 → #647e83 (A7)<br>`syntax.keyword` #859900 → #8fa114 (S1)<br>`syntax.string` #2aa198 → #39a89f (S1)<br>`syntax.number` #d33682 → #e174a9 (S1)<br>`syntax.comment` #586e75 → #8b9b9f (S1)<br>`syntax.type` #b58900 → #bb9315 (S1)<br>`syntax.function` #b58900 → #bb9315 (S1)<br>`syntax.property` #268bd2 → #4b9fda (S1)<br>`syntax.inserted` #2aa198 → #39a89f (S1)<br>`syntax.deleted` #268bd2 → #4b9fda (S1)<br>`syntax.parameter` #cb4b16 → #da815b (S1)<br>`syntax.heading` #b58900 → #bb9315 (S1)<br>`syntax.link` #cb4b16 → #da815b (S1)<br>`syntax.operator` #cb4b16 → #da815b (S1)<br>`syntax.regex` #cb4b16 → #da815b (S1)<br>`syntax.attribute` #2aa198 → #39a89f (S1)<br>`syntax.variable` #cb4b16 → #da815b (S1) |
| Synthwave '84 (`synthwave-84`) | `border` #34294a → #4c425f (A5)<br>`code_highlight` #ae5ca1 → #aa5a9e (A8 f=0.582)<br>`code_ink` #f8f8f2 → #ffffff (A6)<br>`syntax.comment` #848bbd → #8c93c1 (S1) |
| Tokyo Night (`tokyo-night`) | `muted` #727998 → #767d9b (A4)<br>`border` #24283b → #3d4151 (A5)<br>`code_ink` #a9b1d6 → #f7f8fb (A6)<br>`syntax.comment` #565f89 → #878eac (S1) |
| Tokyo Night Storm (`tokyo-night-storm`) | `muted` #707695 → #727896 (A4)<br>`border` #1f2335 → #393d4c (A5)<br>`code_ink` #c0caf5 → #f1f4fd (A6)<br>`syntax.comment` #565f89 → #8289a8 (S1) |
| 海棠花笺 (`begonia-letter`) | 无（上游映射颜色均达到阈值） |
| 晴空航邮 (`airmail`) | 无（上游映射颜色均达到阈值） |
| 落樱春信 (`sakura-breeze`) | `accent` #cf4e7b → #b8466e (A1)<br>`syntax.keyword` #b8466e → #b3446b (S1)<br>`syntax.string` #b8466e → #b3446b (S1)<br>`syntax.number` #b8466e → #b3446b (S1)<br>`syntax.type` #b8466e → #b3446b (S1)<br>`syntax.function` #b8466e → #b3446b (S1)<br>`syntax.inserted` #b8466e → #b3446b (S1)<br>`syntax.heading` #b8466e → #b3446b (S1)<br>`syntax.link` #b8466e → #b3446b (S1)<br>`syntax.operator` #b8466e → #b3446b (S1)<br>`syntax.regex` #b8466e → #b3446b (S1) |
| 月下樱笺 (`moonlit-sakura`) | `code_highlight` #392c46 → #4f2d48 (A8 final f=0.360, raw 0.180)<br>`code_muted` #3c3941 → #767379 (A7)<br>`syntax.keyword` #9c3051 → #c27f93 (S1)<br>`syntax.string` #9c3051 → #c27f93 (S1)<br>`syntax.number` #9c3051 → #c27f93 (S1)<br>`syntax.comment` #76545d → #a38d93 (S1)<br>`syntax.type` #9c3051 → #c27f93 (S1)<br>`syntax.function` #9c3051 → #c27f93 (S1)<br>`syntax.property` #3c3941 → #939296 (S1)<br>`syntax.punctuation` #3c3941 → #939296 (S1)<br>`syntax.inserted` #9c3051 → #c27f93 (S1)<br>`syntax.deleted` #3c3941 → #939296 (S1)<br>`syntax.parameter` #3c3941 → #939296 (S1)<br>`syntax.heading` #9c3051 → #c27f93 (S1)<br>`syntax.link` #9c3051 → #c27f93 (S1)<br>`syntax.operator` #9c3051 → #c27f93 (S1)<br>`syntax.regex` #9c3051 → #c27f93 (S1)<br>`syntax.attribute` #3c3941 → #939296 (S1)<br>`syntax.variable` #3c3941 → #939296 (S1) |
| 行星图志 (`planetary-atlas`) | 无（上游映射颜色均达到阈值） |
| 木叶初晴 (`konoha-dawn`) | 无（上游映射颜色均达到阈值） |
| 木叶忍卷 (`konoha-scroll`) | `accent` #d45517 → #b54814 (A1)<br>`syntax.keyword` #b54814 → #b14714 (S1)<br>`syntax.string` #b54814 → #b14714 (S1)<br>`syntax.number` #b54814 → #b14714 (S1)<br>`syntax.comment` #7f634c → #7e634c (S1)<br>`syntax.type` #b54814 → #b14714 (S1)<br>`syntax.function` #b54814 → #b14714 (S1)<br>`syntax.inserted` #b54814 → #b14714 (S1)<br>`syntax.heading` #b54814 → #b14714 (S1)<br>`syntax.link` #b54814 → #b14714 (S1)<br>`syntax.operator` #b54814 → #b14714 (S1)<br>`syntax.regex` #b54814 → #b14714 (S1) |
| 星轨夜航 (`night-orbit`) | 无（上游映射颜色均达到阈值） |
| 鎏金剧场 (`grand-theatre`) | 无（上游映射颜色均达到阈值） |
| 赤曜行星 (`celestial-planet`) | 无（上游映射颜色均达到阈值） |
| 星河旋臂 (`spiral-galaxy`) | 无（上游映射颜色均达到阈值） |
| 晓夜鸦影 (`akatsuki-night`) | 无（上游映射颜色均达到阈值） |
| 旋臂之夜 (`spiral-night`) | 无（上游映射颜色均达到阈值） |
| 星辰十二宫 (`zodiac-cosmos`) | 无（上游映射颜色均达到阈值） |
| 晓月写轮 (`akatsuki-moon`) | 无（上游映射颜色均达到阈值） |
