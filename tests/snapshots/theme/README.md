# 主题快照回归基线（TICKET 14；工单 05 扩展为 148 张，工单 09 扩展为 208 张全主题，工单 10 刷新 104 张即时预览基线，工单 14 仅刷新 52 张 `blocks` 基线，2026-12-30 Rune `0fd8df2` 升级刷新全部 208 张；2026-12-30 文档顶栏主题入口刷新 156 张；工单 12 未改 golden；工单 13 仅刷新 104 张 `preview`/`blocks` 基线，104 张 `library`/`edit-palette` 不变；工单 15 最终整合核验未改动任何 PNG，208 张与工单 13 评审修复基线逐字节一致）

`tests/headless_theme.rs::theme_snapshot_baselines_match_png_and_tree` 用真实 headless CLI
（`amarkdown --snap … --tree … --theme light|dark --scale 1`，经宿主/headless 专用
`AMARKDOWN_THEME_PRESET=<preset-id>` 在启动时把该 preset 选入对应类别主题槽）渲染
**52 个内置主题 preset × 4 屏 = 208 张 golden PNG**：52 = 书房浅/深 2 + 上游 50
（18 浅 + 32 深 = 工单 04 的 35 套既有静态主题 + 工单 09 按 2026-12-28 用户批准补齐的 15 套
featured 主题），与 `theme::builtin_presets()`、`tests/headless_theme.rs` 的 52 preset
程序化审计及 `docs/research/upstream-theme-palettes.md` 使用同一目录与稳定 ID。测试逐字节
比对全部 208 张 PNG，同时断言精确 PNG 目录树、元素树颜色、实际渲染像素与对比度审计。

## 命名规则与全量计数

- **书房（Study）2 个 preset、8 张**：保留既有扁平文件名 `light-<scene>.png` /
  `dark-<scene>.png`（位于本目录根）；路径稳定；工单 05 导出的 8 张书房基线曾与工单 09 保持
  逐字节一致，工单 10 有意刷新其中 `preview`/`blocks` 4 张，工单 14 再有意刷新 `blocks` 2 张，
  其余 `library`/`edit-palette` 4 张保持（历史细节见下文各工单记录）。
- **上游 50 个 preset、200 张**：`upstream/<category>/<preset-id>/<scene>.png`，其中
  `<category>` 为 `light`（18 preset × 4 = 72 张）或 `dark`（32 preset × 4 = 128 张），
  `<preset-id>` 为内置目录的稳定上游 ID（如 `upstream/light/ayu-light/library.png`、
  `upstream/dark/tokyo-night/blocks.png`、`upstream/light/airmail/preview.png`、
  `upstream/dark/zodiac-cosmos/blocks.png`），`<scene>` 为下表四屏之一。
- 工单 09 新增 15 套 featured 主题（7 浅 + 8 深）各 4 张 = **60 张新 PNG**；既有 140 张上游
  基线中 `upstream/dark/violet-diary/preview.png` 与 `blocks.png`（2 张）因该主题新接入
  Gentle 装饰/动效有意刷新，其余 138 张与 8 张书房根文件（共 146 张）逐字节不变；工单 08 的
  `pine-ink` 4 张（含已带装饰的 preview/blocks）本轮保持逐字节不变。
- 合计 `8 + 72 + 128 = 208` 张 PNG（52 × 4）；每个主题以其类别对应的 `--theme light|dark`
  渲染，并在对应槽位选中该 preset，使 `StudyTheme::resolve` 解析到该主题色板。全部 208 张
  均为有意的独立基线：测试断言渲染 PNG 的左上角画布像素等于该 preset 的 `canvas` 色、画面含
  该 preset 的 `paper`/`accent` 像素且 208 张 PNG 字节互不重复，不是书房图片的复制。

| 场景（`<scene>`） | 覆盖基线 | 内容 | 视口 |
|---|---|---|---|
| `library` | 全部 52 主题（书房根文件 + 上游 `upstream/.../library.png`） | 文件库：顶栏「新建」+ 设置齿轮 + 路径行「已自动保存」+ 搜索栏 + 默认展开的文件夹行（展开/收起钮、直接计数、操作钮）+ 嵌套笔记卡 + 根目录组（固定 mtime 的 fixtures 副本） | 390×844 |
| `preview` | 全部 52 主题 | `fixtures/preview.md` 完整即时预览（标题、列表、引用、链接、表格、代码、diff、mermaid、图片/缺失图、分类/字数/状态元信息行、返回/源码/阅读/大纲/主题/分享顶栏；标准 Markdown 顶层块为可点击的独立渲染块，不显示源码标记） | 390×1420 |
| `edit-palette` | 全部 52 主题 | 编辑页（返回/文档信息/查找/大纲/主题/分享顶栏）+ 11 项选择格式工具栏 + 斜杠命令面板打开（两组 12 项，右侧真实 Markdown/上游语法提示） | 390×844 |
| `blocks` | 全部 52 主题 | 内容标签、折叠块、增强代码块（每块含紧凑可聚焦「源码」按钮：`源码：内容标签 1`/`源码：折叠块 2`/`源码：代码块 3`）、行内代码与引用（含预览元信息/返回/源码/阅读/大纲/主题/分享顶栏；标准 Markdown 块为可点击渲染块） | 390×700 |

## 如何重新生成基线

只有在**有意的视觉改动**后才重新生成；请在 CI 相同的 Linux + 字体环境下运行（工具链
`rust-toolchain.toml` 钉住的 1.99.1；`.github/workflows/ci.yml` 的 test 作业固定
`ubuntu-24.04` 并安装 `fonts-dejavu-core=2.37-8`、`fonts-droid-fallback=1:8.1.0r7-1~1.gbp36536b`
作为渲染/中文回退字体，工作流本身尚未在本机实际执行；`/mnt/sdcard` 为 noexec，target 放 `/tmp`）。
在仓库根目录执行（不依赖旧 worktree 路径）：

```sh
CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target \
  AMARKDOWN_REGEN_SNAPSHOTS=1 \
  cargo test --offline --test headless_theme theme_snapshot_baselines_match_png_and_tree
```

再不带 `AMARKDOWN_REGEN_SNAPSHOTS` 跑一次确认基线可复现：

```sh
CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target \
  cargo test --offline --test headless_theme
```

## 确定性

- 渲染使用 Rune headless CPU 光栅器、固定虚拟时钟、`--scale 1`；全部 52 主题共用固定场景、
  固定类别 `--theme` 与槽位选择，重复运行 PNG 字节一致。
- 文件库快照使用 fixtures 的临时副本，并把每个文件的 mtime 固定为 `2026-01-15 00:00 UTC`
  （`1768435200`），避免 checkout 时间改变卡片上的日期；全部 52 个 library 基线共用同一临时副本。
- 其他场景界面不显示文件日期/时间。
- 重新生成会写入全部 208 张（含 `upstream/` 嵌套目录），并在完成后校验 PNG 集合恰好等于预期
  208 条（无缺失、无多余 PNG）；不带 `AMARKDOWN_REGEN_SNAPSHOTS` 时逐张逐字节比对。

## 自动审计（同一测试内）

- 元素树内所有非透明 `fill` / `color` / `borderColor` 必须是当前解析 preset 的色板 token
  （颜色全部取自公开 `theme::builtin_presets()`，不硬编码期望 hex）。
- 渲染后的 PNG 与树联合审计：左上角像素必须是该 preset 的 `canvas` 色，画面必须含该 preset
  的 `paper` 与 `accent` 像素；每个可见文字元素按其 rect 内主导背景像素计算声明的 WCAG
  对比度（正文/链接/代码等 ≥ 4.5，次要文字与大字 ≥ 3.0；色板/代码 token 另由
  `contrast_audit_meets_documented_thresholds_for_all_builtin_themes` 审计全部 52 preset，
  syntax 颜色对每个 preset 的 `code_bg` ≥ 4.5）；字形像素相对背景最高对比度：书房 8 张保持
  ≥ 2.95:1，上游 50 主题 ≥ 2.0:1（容忍 3:1/4.5:1 边界主题的细字抗锯齿覆盖率，实测最差值由
  `AMARKDOWN_THEME_AUDIT_REPORT=1` 输出记录于 `docs/amarkdown-audit.md` §32）；每个边框相对其
  描边表面 ≥ 1.2；208 张 PNG 字节互不重复。
- **当前全量审计计数（工单 13 后；工单 12 未改默认视觉）**：每个主题 4 屏 = **118 个文字区域 / 66 个边框区域**
  （`library` 27/25、`preview` 36/13、`edit-palette` 33/16、`blocks` 22/12）；52 个内置主题共
  **6,136 个文字区域 / 3,432 个边框区域**，全部通过。8 张书房子集为 **236 文字 / 132 边框
  区域**（每主题 118/66 ×2）。工单 13 仅在 `preview` 与 `blocks` 顶栏新增「查找」圆钮的 1px
  描边（每主题边框 +2：preview 12→13、blocks 11→12；文字区域不变，按钮为仅图标圆钮），
  相比文档顶栏主题入口修复后的 **118/64**（6,136/3,328，书房 236/128，历史快照）、工单 14
  的 **118/61**（6,136/3,172，书房 236/122，历史快照）与工单 10 的 **115/61**（每主题；
  5,980/3,172，书房子集 230/122，历史快照）。工单 14 曾在 `blocks` 场景每块新增 1 个「源码」
  文字区域（3 块共 +3：19→22），按钮使用 accent_surface 填充/无边框文本胶囊故边框区域保持
  +0；工单 09 历史计数为 117/59、6,084/3,068、书房 234/118；工单 04/09 的全 52 preset 程序化
  令牌/对比度/语法色/全表面/无障碍审计继续由 `headless_theme` 覆盖；工单 05 引入、工单 09
  扩展、工单 10 刷新 104 张、工单 14 刷新 52 张、工单 13 刷新 104 张像素级 golden 基线。
- P1 阅读与导航落地后有意重新生成 6 张基线（`light/dark-preview`、`light/dark-edit-palette`、
  `light/dark-blocks`）：预览/块场景元信息行追加 ` · N 字`、顶栏按钮由「更多」改为「大纲」，
  编辑+斜杠场景顶栏改为「查找」「大纲」；`light/dark-library` 两张基线保持逐字节不变。
  重新生成后当时审计计数为 198 文字 / 64 边框区域。

- P1 评审修复（大纲/TOC 嵌套与稳定锚点、查找面板布局与 Rune kit `Fold`、统计/无障碍测试改为可观察断言）未改变任何视觉样式，8 张基线保持与 `aaed3a8` 逐字节一致，无需重新生成。
- P2 写作工具落地后有意重新生成 6 张基线（`light/dark-preview`、`light/dark-edit-palette`、
  `light/dark-blocks`）：预览/块场景顶栏新增「阅读」圆钮；编辑场景顶栏下新增 11 项选择格式工具栏
  （卡片与编辑器按预算下移/收缩）；斜杠面板扩展为两组 12 项并在 390×844 全展开可见；
  `light/dark-library` 两张基线保持逐字节不变。当前 8 张基线共审计 **234 个文字区域**
  （27+37+33+20 每主题 ×2）、**86 个边框区域**（12+9+14+8 每主题 ×2），全部通过；新增格式工具栏、
  阅读按钮与阅读模式「退出阅读」按钮的明暗 token 与对比度审计由
  `contrast_audit_meets_documented_thresholds_for_all_builtin_themes` 与
  `format_toolbar_and_reading_mode_use_study_tokens_in_both_themes` 覆盖。
- P2 评审修复后有意重新生成 `light-edit-palette.png` / `dark-edit-palette.png`：斜杠面板右侧语法
  提示从编造占位词（`list`/`olist`/`task`/`quote`/`table`/`rule`/`math`）改为真实 Markdown/上游标记
  （`- `/`1. `/`- [ ] `/`> `/`| --- |`/`---`/`$$`/`mermaid`，原有 `tabs`/`fold`/`rust`/`image` 不变）；
  面板布局、字号/墨色 token 与其余场景未变，其余 6 张基线保持逐字节不变；审计区域计数仍为
  234 文字 / 86 边框区域。

- P3 文件管理落地后有意仅重新生成 `light-library.png` / `dark-library.png`：顶栏原「更多」圆钮替换为主色
  「新建」圆钮（+ 图标），路径行下新增搜索栏（搜索图标、占位「搜索笔记」，非空时尾部「清除搜索」），
  文件夹组改为递归树行（展开/收起圆钮、文件夹图标 + heading、直接 `N 个文件` 计数、行尾 `⋯` 操作钮），
  并把 `preview.md` 放入默认展开的 `旅行/` 嵌套夹具以在基线中覆盖文件夹行与嵌套笔记卡及其行尾操作钮；
  其余 6 张基线保持逐字节不变。当前 8 张基线共审计 **234 个文字区域**（27+37+33+20 每主题 ×2）、
  **110 个边框区域**（24+9+14+8 每主题 ×2），全部通过；新增「新建」、搜索栏/清除钮、文件夹展开/操作钮、
  行操作与菜单/表单/删除确认对话框的明暗 token 与对比度审计由
  `library_p3_controls_search_menus_and_dialogs_use_study_tokens_in_both_themes` 与共享色板/对比度审计覆盖。

- P3 评审修复（原子文件提供者/replace-only 不复活、SAF 桥缓存与自动改名/清理语义、搜索层布局改为页头共享常量、
  隐藏层不可交互测试、对话框按安全区与软键盘 inset 留白、真实文件夹 `根目录` 与虚拟根组分离、P3 新增测试去除
  内部 key 与硬编码 hex）未改变任何基线视觉；8 张基线保持逐字节一致，无需重新生成，审计计数仍为
  **234 个文字区域 / 110 个边框区域**，全部通过。

- P4 设置与分享落地后有意重新生成全部 8 张基线：library 两张顶栏在「新建」左侧新增设置齿轮圆钮（纸面 + hairline 边框 + 墨色齿轮图标），preview/blocks/edit-palette 六张在预览/编辑顶栏右侧新增分享圆钮（返回 / 阅读或查找 / 大纲 / 分享，纸面圆钮）；默认标准字号保持不变。**除顶栏外，`light/dark-preview` 有意改变了代码块排版**：`wrap_code` 默认开启使内置 `rust` 围栏代码启用 Rune kit 自动折行（`wrap_anywhere` + `wrap_greedy`）与 2 列悬挂缩进（`hanging_indent_leading_whitespace`），长行续行相对 P3 基线缩进/折行位置发生变化；这是默认换行开启的预期视觉变化，不是基线损坏。`light/dark-blocks` 仅含 app 自绘的增强代码块（短行），`light/dark-edit-palette` 与 `light/dark-library` 无内置代码预览，除各自顶栏新增控件外无代码排版变化。8 张基线审计 **234 个文字区域**（27+37+33+20 每主题 ×2，与 P3 相同）与 **118 个边框区域**（25+10+15+9 每主题 ×2，较 P3 每主题 +4：齿轮、预览分享、编辑分享、blocks 顶栏分享），全部通过；新增设置/分享/提示的明暗 token 与对比度审计由 `settings_share_and_notices_use_study_tokens_in_both_themes` 与共享色板/对比度审计覆盖。
- P4 评审修复（底部 toast 提示、阅读模式清除提示、max-lines 切换字号缩放、仅代码块受换行开关影响、共享布局常量、隐藏齿轮/画布/快照测试断言等）未改变任何默认基线视觉：提示与 max-lines 切换不出现在 8 个基线场景中，代码换行关闭路径与默认基线无关，布局常量数值等价；8 张 PNG 逐字节保持不变，审计计数仍为 **234 个文字区域 / 118 个边框区域**，全部通过。

- 工单 03（主题模型、主题槽与主题选择器）未改变默认书房视觉：设置面板新增「主题」入口与独立主题选择浮层不出现在 8 张基线场景中，`theme_snapshot_baselines_match_png_and_tree` 未使用 `AMARKDOWN_REGEN_SNAPSHOTS` 仍逐字节通过，8 张 PNG 保持不变，审计计数仍为 **234 个文字区域 / 118 个边框区域**。新增主题模型/槽/选择器验收见 `tests/headless_theme_picker.rs` 与扩展后的 `tests/headless_a11y.rs` / `tests/settings_protocol.rs`（`docs/amarkdown-audit.md` §18）。

- 工单 04（35 套上游静态内置主题与全主题程序化审计）未改变默认书房视觉：新增主题只扩展
  `builtin_presets()`/选择器目录与数据表，未重新生成任何基线；`theme_snapshot_baselines_match_png_and_tree`
  未设 `AMARKDOWN_REGEN_SNAPSHOTS` 仍逐字节通过，8 张书房 PNG 保持不变，PNG 对比度审计仍为
  **234 个文字区域 / 118 个边框区域**。全 37 preset 的令牌/对比度/语法色/全表面（含数学、代码、
  自定义块、选择器、分享/大纲/提示、阅读、源码/斜杠）与无障碍程序化审计见
  `tests/headless_theme.rs::contrast_audit_meets_documented_thresholds_for_all_builtin_themes`、
  `builtin_presets_resolve_kit_and_syntax_tokens_from_their_palette`、
  `all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit`；上游映射/偏差见
  `docs/research/upstream-theme-palettes.md`（`docs/amarkdown-audit.md` §21）。

- 工单 05（148 张全主题 golden 基线）：新增上游 35×4=140 张
  `upstream/<category>/<preset-id>/<scene>.png`，8 张书房根文件保持原路径并逐字节不变；
  `theme_snapshot_baselines_match_png_and_tree` 逐字节验证全部 148 张，并校验精确 148 张 PNG
  目录树、148 张字节唯一、元素树/渲染像素/场景颜色与所解析 preset 色板一致；全量审计
  **4,329 文字 / 2,183 边框区域**（每主题 117/59）。宿主/headless 启动新增
  `AMARKDOWN_THEME_PRESET`（Android 忽略，经公开 `State` API 写入对应主题槽）仅供快照 harness
  输入使用，不改变生产 UI 或主题默认值。详见 `docs/amarkdown-audit.md` §23。

- 工单 06（自定义主题编辑器）未改变默认书房视觉：主题选择浮层新增「从当前主题复制」「新建空白」与
  自定义卡片「编辑/删除」按钮、`主题编辑器`/删除确认 `StudySheet` 均不出现在 4 屏基线场景中；
  `theme_snapshot_baselines_match_png_and_tree` 未设 `AMARKDOWN_REGEN_SNAPSHOTS` 仍逐字节通过，
  全部 148 张主题 PNG 保持不变（8 张书房根文件 + 140 张上游），书房子集对比度审计仍为 **234 个文字区域 / 118 个边框区域**（全量 148 张为 4,329 / 2,183）。自定义主题
  创建/复制/实时示例与恢复默认/行内校验与零半保存/文字边框警告仍可保存/编辑重命名/删除确认与已选槽
  回退/跨重启持久化/写失败内存保留提示/390×844 与 360×640 含键盘 inset 滚动和焦点验收见
  `tests/headless_theme_editor.rs`，明暗无障碍见
  `tests/headless_a11y.rs::theme_editor_validation_warnings_and_delete_sheets_pass_accessibility_audit_in_both_themes`，
  补充名称/颜色/集合写入协议规则见
  `tests/settings_protocol.rs::theme_editor_validation_and_custom_collection_write_rules`
  （`docs/amarkdown-audit.md` §25）。

- 工单 07（主题 JSON 导入导出与 SAF 文件缝）未改变默认书房视觉：主题选择浮层新增固定「导入主题」
  按钮与自定义卡片「导出主题」动作、固定成功/失败提示行，均不出现在 4 屏基线场景中；
  `theme_snapshot_baselines_match_png_and_tree` 未设 `AMARKDOWN_REGEN_SNAPSHOTS` 仍逐字节通过，
  全部 148 张主题 PNG 保持不变（8 张书房根文件 + 140 张上游），书房子集对比度审计仍为
  **234 个文字区域 / 118 个边框区域**（全量 148 张为 4,329 / 2,183）。主题文件 schema 往返/严格校验、
  同名「副本」与 ID 碰撞、取消/失败/过大/非法 UTF-8/写失败非破坏、当前颜色导出与清洗/默认/唯一建议
  文件名、单一 headless 接缝验收见 `tests/headless_theme_files.rs`，明暗无障碍见
  `tests/headless_a11y.rs::theme_file_import_export_actions_and_notices_pass_accessibility_audit_in_both_themes`，
  补充协议/schema/wire 测试见 `tests/theme_file_protocol.rs`、`tests/saf_protocol.rs` 与
  `tests/wire_protocol.rs`（`docs/amarkdown-audit.md` §27）。

- 工单 08（主题动效运行时与控制）有意仅重新生成 2 张基线：
  `upstream/light/pine-ink/preview.png` 与 `upstream/light/pine-ink/blocks.png`。松风明月是工单 08
  接入的首套 featured 主题，预览/块场景的渲染文档表面现在绘制静态松枝 SVG 装饰（1,228 字节
  自绘资产 `assets/theme-motion/title-branch.svg`，`include_bytes!` 内嵌，生成时显示在卡片右上）
  与 30 fps 受控 Gentle 标题装饰循环层（7 花瓣 + 2 雾斑 + 轨道旋转/光点；快照虚拟时钟不推进，
  `--at` 默认 0 时呈现起始相位与静态装饰）；library/edit-palette 不含渲染文档表面，其余 146 张
  基线逐字节保持不变（8 张书房根文件 + 138 张上游）。
  - **精确像素差异（对照 `8bd29ff`）**：`blocks.png` 共 12,522 个变化像素，全部位于卡片顶部装饰
    区域 y=93..202（x=173..368）；`preview.png` 共 12,039 个变化像素，其中 12,029 个位于
    y=93..202，另有 10 个位于内嵌夹具 PNG 图像内部的 y=1225（x=41,42,43,113,114,115,118,119,120,121；
    单通道 1 级取整差异，例如 (203,204,184)→(203,203,184)、(146,162,143)→(146,161,142)）。
  - **10 像素差异的根因（已复验，非布局/裁剪回归）**：工单 08 评审曾尝试移除预览纸卡外层
    `.clip_rounded(18.0)`；实测该裁剪的增删对输出无任何像素影响（`preview_decor` 装饰根自身已有
    `.clip_rounded(17.0)`，外层裁剪属冗余并已移除）。10 像素差异来自 Rune headless 渲染器在同一个
    预览纸卡内先绘制静态装饰 `Pixels` 图像元素、后绘制内嵌 fixture PNG 时的缩放取整顺序副作用：
    CLI 单场景变体复验显示——禁用整个装饰、仅解码装饰但不绘制、或仅保留装饰根元素（不挂载图像/循环）
    均与 `8bd29ff` 逐字节一致（0 差异）；仅挂载静态松枝图像即重现该 10 像素；把装饰移到 doc 之后
    绘制也消除该 10 像素，但会改变装饰与正文的叠放层次（1027 像素在装饰区域与正文重叠处变化），
    因此保留装饰在正文下方的原层次。元素树/布局/其余像素（包括 `preview.png` 的 y 除 1225 外的
    全部非装饰区域）均与基线一致；该副作用为确定性的 10 像素、仅影响松风明月（唯一挂载装饰图像的
    preset），其余 146 张 PNG 全部逐字节不变。
  `theme_snapshot_baselines_match_png_and_tree` 未设 `AMARKDOWN_REGEN_SNAPSHOTS` 逐字节验证全部
  148 张、精确 148 张 PNG 树与 148 张字节唯一，全量审计仍为 4,329 文字 / 2,183 边框区域
  （书房子集 234 / 118），松风明月预览/块场景的色板 token 审计排除装饰位图（`role=presentation` +
  `a11y_hidden`，无文本），其余颜色均来自当前 preset 的 `StudyPalette`。工单 08 验收见
  `tests/headless_theme_motion.rs`（8 项：设置 UI/键盘/无障碍/390×844 与 360×640 及 300/240pt
  键盘 inset 几何/回退/持久化、四保护与静态降级、非 featured 浅深解析断言）与
  `tests/theme_motion_protocol.rs`（5 项，补充逻辑测试：阈值/计数/截止状态转移/计划矩阵/featured
  descriptor/资产字节），设置协议扩展见 `tests/settings_protocol.rs`（`docs/amarkdown-audit.md`
  §29）；真机 Android 性能/生命周期/首次同步 SVG 解码/视觉仍 **UNVERIFIED**。

- 工单 09（主题目录补齐至 52 preset、17 套 featured 动效，2026-12-28 用户批准范围）：新增 15 套
  featured 主题（浅色 `begonia-letter`/`airmail`/`sakura-breeze`/`moonlit-sakura`/`planetary-atlas`/
  `konoha-dawn`/`konoha-scroll`，深色 `night-orbit`/`grand-theatre`/`celestial-planet`/
  `spiral-galaxy`/`akatsuki-night`/`spiral-night`/`zodiac-cosmos`/`akatsuki-moon`）各 4 张 = **60 张新
  基线**（`upstream/light/<id>/{library,preview,edit-palette,blocks}.png` 28 张 + `upstream/dark/<id>/...`
  32 张）；既有 `upstream/dark/violet-diary/preview.png` 与 `blocks.png`（2 张）因该主题新接入 Gentle
  标题装饰（静态自绘紫瓣丝带 SVG + 30 fps 动效起始相位）有意重新生成；其余 **146 张先前基线逐字节
  不变**（8 张书房根文件 + 138 张既有上游，含工单 08 已带装饰的 `pine-ink` 4 张）。15 套新主题的
  `preview`/`blocks` 场景现在绘制各自 1 个自绘 SVG 装饰（`assets/theme-motion/` 共 17 个、合计 29,916
  字节，`include_bytes!` 内嵌，项目自创无第三方许可/网络依赖，归属/字节/近似项见
  `docs/research/theme-motion-prototype.md` 与 `docs/amarkdown-audit.md` §30）与同一 30 fps 受控 Gentle
  循环层起始相位；`library`/`edit-palette` 不含渲染文档表面，仅体现新色板。工单 08 快照记载的 Rune
  headless 渲染器顺序副作用（先绘制静态装饰 `Pixels` 再缩放内嵌夹具 PNG，在预览图内嵌夹具 y≈1225
  产生至多 10 个单通道 1 级取整像素）同样适用于带装饰的 featured 预览场景；`violet-diary` 的 2 张
  更新与 15 套新主题的 60 张新基线均使用同一机制生成（新主题无旧基线可做像素 diff，其像素唯一性/
  色板/元素树/声明与渲染对比度审计全部通过）。`theme_snapshot_baselines_match_png_and_tree` 未设
  `AMARKDOWN_REGEN_SNAPSHOTS` 逐字节验证全部 **208 张**、精确 208 张 PNG 目录树与 208 张字节唯一，
  联合审计 **6,084 文字 / 3,068 边框区域**（52 主题 × 117/59；8 张书房子集仍 234/118）；SHA-256 与
  尺寸全部通过。当前 208 张总大小 **16,699,337 字节（约 15.9 MiB）**，每张 43,037–110,015 字节；
  场景尺寸 library/edit-palette 390×844、preview 390×1420、blocks 390×700。`violet-diary` 2 张
  有意变化的精确像素（对照工单 08 提交）：`preview.png` 共 2,032 个变化像素，其中 2,022 个位于卡片
  顶部装饰区域 y=93..202，另有 10 个位于内嵌夹具 PNG 图像内部 y=1225（x=41,42,43,113,114,115,
  118,119,120,121，单通道 1 级取整差异，与工单 08 松风明月记录相同）；`blocks.png` 共 2,028 个变化
  像素全部位于装饰区域 y=93..202（x=174..368）。15 套新主题的 60 张为全新基线，无旧图可比但使用
  同一装饰/渲染路径，因此同样适用该固件的 10 像素取整副作用说明。`AMARKDOWN_REGEN_SNAPSHOTS=1`
  全量重生成在固定宿主环境下耗时约 244 秒（4.1 分钟）；208 张逐字节快照验证耗时 260.03 s（`headless_theme` 全套 18 项在覆盖率运行中为
  339.89 s），完整验证见 `docs/amarkdown-audit.md` §30 最终验证。工单 09 验收见
  `tests/headless_theme_motion.rs`（11 项，含 17 featured 双视口/三字号/全保护与 33 非 featured+书房+
  自定义静态）与 `tests/theme_motion_protocol.rs`（5 项，冻结 17 清单与 17 资产字节）；真机 Android
  52 主题与 17 featured 动效性能/视觉/解码仍 **UNVERIFIED**（`docs/android-saf-manual-verification.md` §16）。

- 工单 10（即时预览基础块级编辑面；已解决）有意重新生成 **104 张基线**：全部 52 个主题的
  `preview.png` 与 `blocks.png`，即 **4 张书房根文件**（`tests/snapshots/theme/light-preview.png`、
  `dark-preview.png`、`light-blocks.png`、`dark-blocks.png`）+ **100 张上游**
  （`upstream/<category>/<preset-id>/{preview,blocks}.png`，50 preset × 2）。共同像素原因：
  ① 预览顶栏移除旧「编辑」FAB（其可见文字标签消失，每 `preview`/`blocks` 场景文字区域 -1，下边距
  不再预留 FAB 空间），并在「返回」与「阅读」之间新增仅图标的「源码」圆形按钮（1px 边框使边框
  区域 +1；顶栏顺序 `返回 / 源码 / 阅读 / 大纲 / 分享`，右侧动作组右移/重排）；② `preview` 场景
  的标准 Markdown 顶层块（标题、段落、列表、引用、表格、图片占位、代码块等）现各自渲染为可点击的
  独立块元素（无源码标记，外层 4pt 上下留白重新分配），改变块间距与文字布局；③ `blocks` 场景同样
  包含新顶栏、删除的编辑 FAB 与标准块（`BLOCKS_DOC` 的标题、段落、引用）。脚本逐像素复验
  （`d3e6756` 对比工单 10 提交）：104 张变更图全部像素变化覆盖顶栏、块区域与整页重排（`blocks`
  场景 37,678–42,918 变化像素，`preview` 场景 206,103–223,814 变化像素；390×1420 预览中 y=1225 处
  有 314 个像素随内嵌夹具内容整体位移/重排而变化，不再是工单 08/09 的孤立 10 像素取整现象——旧
  decor/内嵌图取整说明不单独适用于本次全页刷新）；`library.png` 不渲染文档顶栏/块，`edit-palette.png`
  通过脚本进入整页源码编辑器且其顶栏/格式工具栏/斜杠面板布局未变，因此这两组保持原状。**其余
  104 张基线逐字节不变**：全部 52 个 `library.png` 与全部 52 个 `edit-palette.png`（4 张书房根文件
  `light/dark-library.png`、`light/dark-edit-palette.png` + 100 张上游）。重新生成后不带
  `AMARKDOWN_REGEN_SNAPSHOTS` 逐字节复验全部 208 张通过，精确目录树/208 张字节唯一/色板 token/
  对比度审计通过；联合审计保持 **5,980 文字 / 3,172 边框区域**（每主题 115/61；`preview` 36/11、
  `blocks` 19/10；书房子集 230/122；最差渲染字形对比度 Study 3.63:1、upstream 2.23:1）；当前 208 张
  总大小 **16,293,386 字节（约 15.5 MiB）**，每张 39,209–106,120 字节（工单 09 时为 16,699,337 字节、
  43,037–110,015 字节，历史快照）；验证记录见 `docs/amarkdown-audit.md` §31。工单 10 评审修复
  （非活动块 memoization、文本可选、引用定义、IME 转换提交、撤销跨块重定位等）未改变默认视觉，208 张
  基线仍与 5224575 逐字节一致。工单 15 最终整合已完成核验且未改动任何 PNG（208 张与工单 13 评审修复基线逐字节一致，见审计 §49）。

- 工单 14（即时预览自定义块整块源码入口，已解决）有意仅重新生成 **52 张基线**：全部 52 个主题的
  `blocks.png`，即 **2 张书房根文件**（`tests/snapshots/theme/light-blocks.png`、
  `dark-blocks.png`）+ **50 张上游**（`upstream/<category>/<preset-id>/blocks.png`，18 浅 + 32 深）。
  `BLOCKS_DOC` 是唯一同时含 `<!-- tabs -->`、`<!-- fold -->` 与增强代码块（`title="safety.rs" {2}`）
  的 golden 场景；三块现在各新增紧凑可见「源码」按钮（tabs 标签条行右侧、fold 卡片头部折叠切换按钮
  右侧、增强代码块头部语言标签右侧，`accent_surface` 填充 + `accent` 文字、无边框、随 `font_scale`
  缩放）。**精确像素差异（本机脚本逐像素对照 `6ba59b9`，覆盖全部 52 张变更图）**：每张变化
  **8,115–8,134 个像素**（`light-blocks.png` 8,125、`dark-blocks.png` 8,128），全部变化像素 bbox
  `(20,198)–(369,623)`，且全部落在以下四条 y 分带内：
  ① tabs 标签条新增「源码」按钮 y=198–216、x=312–351（每张恒 704 px）；
  ② fold 头部带 y=353–371：新增「源码」按钮 x=299–339（707–708 px），以及折叠切换按钮让出横向宽度
  导致的 fold 摘要文字重新截断/重排 x=267–293（272–278 px，随主题换行/截断略有差异）；fold 卡片
  高度不变（按钮与原有行高同排）；
  ③ 增强代码块头部带 y=416–434：新增「源码」按钮 x=298–337（700–706 px）；语言标签左移 x=253–289
  （251–261 px）；标题 `safety.rs` 因 19pt 按钮高于原 18pt 标题行使头部高度 36→37px（+1px）而
  下移/重新栅格化 x=52–104（331–333 px，分为 x=52–92 与 x=94–104 两段字形簇）；
  ④ y=455–623：代码块正文/高亮行与下方引用块整体下移 1px 造成的抗锯齿/重排像素（每张
  5,128–5,145 px，`light-blocks.png` 5,135、`dark-blocks.png` 5,138）；无裁剪/无区域丢失（引用块仍
  在 390×700 内），tabs 标签条高度不变（按钮与原有行高同排）。上述四条带以外的像素逐像素不变。
  **其余 156 张基线逐字节不变**：
  全部 52 张 `preview.png`（`fixtures/preview.md` 无自定义块；2 张书房根文件 + 50 张上游）+ 全部
  52 张 `library.png` + 全部 52 张 `edit-palette.png`（同样各 2 张书房根文件 + 50 张上游），合计
  6 张书房根文件 + 150 张上游。重新生成后不带 `AMARKDOWN_REGEN_SNAPSHOTS` 逐字节复验全部 208 张
  通过，精确 208 张 PNG 目录树/208 张字节唯一/色板 token/对比度审计通过；联合审计更新为
  **6,136 文字 / 3,172 边框区域**（每主题 118/61；`preview` 36/11、`blocks` 22/10；书房子集
  **236/122**；最差渲染字形对比度 Study 3.63:1、upstream 2.23:1，与工单 10 相同）；当前 208 张
  总大小 **16,384,461 字节（约 15.6 MiB）**，每张 **41,303–106,120 字节**（工单 10 时为
  16,293,386 字节、39,209–106,120 字节，历史快照）；验证记录见 `docs/amarkdown-audit.md` §32。
  工单 14 测试与两轴评审修复（工单 14 分支 431 项测试）见同节；工单 15 最终整合已完成核验且未改动任何 PNG（208 张与工单 13 评审修复基线逐字节一致，见审计 §49）。

- 工单 11（即时预览活动块结构操作、11 项选择格式工具栏与 12 项斜杠
  工具，已解决）的格式工具栏与右下角 `/` 斜杠按钮仅在存在活动块时渲染，默认 `library`/`preview`/
  `blocks`/`edit-palette` 静态场景均无活动块，因此其分支与两轴评审修复提交均未重新生成任何 PNG；
  208 张基线全部与 `6ba59b9`/工单 14 合并树逐字节一致（无环境变量复验通过），联合审计在其 431 项
  测试分支上仍为 **5,980 文字 / 3,172 边框区域**（书房 230/122；见 `docs/amarkdown-audit.md` §33）。
  工单 11 评审修复合并树（444 项测试）仍保留工单 14 的 **52 张 `blocks.png`** 刷新与其余 **156 张**
  逐字节不变，联合审计为 **6,136 文字 / 3,172 边框区域**（书房 236/122，见 §32）。合并工单 14 两轴
  评审修复（`fix/14-review`，工单 14 分支 431 项测试）后合并树静态 451 项测试，视觉不变；
  工单 15 最终整合未改动任何视觉：208 张与工单 13 评审修复基线逐字节一致，静态测试 530 项（见审计 §49）。

- Rune 升级（2026-12-30，`anomalyco/rune` `fe9b5cfd5409a32d66958d3ecad4645197ae2c75` → `0fd8df2c22868b647138cae634ff9f9911ac6344`，官方 skill：`https://github.com/anomalyco/rune/blob/dev/skills/rune/SKILL.md`）有意重新生成 **全部 208 张基线**（8 张书房根文件 + 200 张上游；每场景 52 张）。精确像素原因（Rune changelog / 本机 Python 逐像素对照 `6d76e7b`）：
  1. **Bundled Inter 改用 unhinted 设计轮廓（Rune `2026-12-29-unhinted-bundled-inter.md` #13540）**：`rune-text-fonts` 在非 macOS native 上改用预打包的 `assets/web/Inter-{Regular,Medium,SemiBold}.ttf`，不再对小字号运行 TrueType hinting，因此全部场景的拉丁字母/数字/标点以设计轮廓重新栅格化，字形像素强度变化而非布局移动（全部 450 项非 golden 测试——含文本/几何/无障碍/交互/数学/动效——通过，确认无几何/语义位移）。各场景每张变化像素数（含书房根值）：`library` 11,056–11,590（`light-library.png` 11,446、`dark-library.png` 11,516；bbox x55–271/y75–836）、`preview` 2,147–2,247（2,203 / 2,240；bbox x51–297/y65–782）、`blocks` 1,079–1,169（1,138 / 1,169；bbox x52–281/y65–432）。
  2. **8-bit render target 默认启用 element-local TPDF dithering（Rune `2026-12-28-perspective-homography-and-8bit-dither.md` #7417/#10317）**：影响 `El::drop_shadow` 与未被标记为 float/10-bit 的隔离层合成。`edit-palette` 场景的斜杠面板/阴影区因此出现低幅度噪声（每张变化 8,239–30,080 px：`light-edit-palette.png` 29,531、`dark-edit-palette.png` 11,586；bbox x98–389/y16–843，其中 y16–30 的顶栏变化来自 Inter 字形）；全部 52 张 `edit-palette.png` 合计 1,100,122 变化像素中 **1,065,898（96.89%）单通道差 ≤4/255**，其余为字形差异。噪点使 PNG 增大（`edit-palette` 52 张总字节 4,813,315→6,218,760）。其他场景也混有少量低幅度 dither 边缘像素与 Inter 重栅格。
  3. 总体：**208 张全部变化**（无新增/删除路径，精确 208 张目录树，208 张 SHA-256 仍互异，尺寸与场景数量不变：`library`/`edit-palette` 390×844、`preview` 390×1420、`blocks` 390×700）；总大小 **16,384,461 → 18,019,026 字节（约 17.2 MiB）**，单张 **41,676–137,291 字节**（旧 41,303–106,120；工单 14 历史快照 16,384,461 字节，见上）；`edit-palette` 合计变化 1,100,122 px、`library` 596,485 px、`preview` 115,625 px、`blocks` 59,728 px。联合审计仍为 **6,136 文字区域 / 3,172 边框区域**（每主题 118/61；书房子集 236/122；最差渲染字形对比度 Study 3.63:1、upstream 2.23:1）；`tests/headless_theme.rs` 其余 17 项（对比度/色板/无障碍/几何/动效等）通过；完整验证与回退说明见 `docs/amarkdown-audit.md` §34。

- 文档顶栏主题入口修复（2026-12-30，`d495da2` 引导/失效页主题入口之后）有意重新生成 **156 张基线**：
  全部 52 主题的 `preview.png`、`blocks.png`、`edit-palette.png`，原因是预览/编辑顶栏新增仅图标
  1px 描边「主题」圆钮（`strings::THEME`，直接打开主题选择器；`blocks` 复用预览顶栏）。其余
  **52 张 `library.png`**（含 2 张书房根文件 `light-library.png`/`dark-library.png`）逐字节不变。
  精确 208 张目录树、208 张 SHA-256 互异；总大小 **18,019,026 → 18,084,095 字节（约 17.2 MiB）**，
  单张 **42,046–137,720 字节**（旧 41,676–137,291）。联合审计 **6,136 文字区域 / 3,328 边框区域**
  （每主题 118/64；较前 +156 边框 = 每主题 +3：`preview` 12、`blocks` 11、`edit-palette` 16 各 +1，
  `library` 保持 25；文字区域不变），8 张书房子集 **236 文字 / 128 边框区域**；最差渲染字形对比度
  仍为 Study 3.63:1、upstream 2.23:1；文档顶栏入口修复时为 455 项测试（新增
  `headless_theme_picker.rs::preview_and_edit_topbars_open_theme_picker_directly_and_return_focus`
  与固定外观跨类别选主题回归 `headless_theme_picker::fixed_light_selecting_dark_theme_switches_appearance_and_applies_immediately`、`settings_protocol::select_theme_card_switches_appearance_when_category_differs`）；
  测试质量跟进工单 01–05 再新增 13 项至 468 项静态测试（§37–§40），随后 Android 系统返回路由新增 4 项 `headless_back_gesture` 至 472，多目录浏览新增 10 项至 482（§42），外部文件打开分支再新增 12 项 `headless_external_open` + 2 项 `wire_protocol` 检查至 496 项，随后大文档默认保留主题动效回归新增 1 项至 497 项（§45），工单 12 核心扩展块再新增 6 项 `headless_instant_core_blocks` 验收 + 1 项 `headless_theme` 核心块全主题/自定义主题/三档字号矩阵（497→504），两轴评审修复再新增 5 项 `headless_instant_core_blocks` 回归至 509 项（§47）；以上均未改动任何 golden PNG，208 张与
  `f229c64`/`81b5070` 基线逐字节一致（见 `docs/amarkdown-audit.md` §37–§42、§47）。
- 多目录浏览（2026-12-30）未改动任何 golden PNG：路径胶囊「设备 · 我的笔记」仅在既有行容器上增加
  `role=button`/无障碍名称/帮助/可聚焦与按压回调，可见文字、字体、填充、圆角、内边距与位置不变；设置面板
  顶部并排的「目录」入口与目录管理器浮层不在 4 屏 golden 场景中。`theme_snapshot_baselines_match_png_and_tree`
  不带 `AMARKDOWN_REGEN_SNAPSHOTS` 逐字节验证全部 208 张通过（见 `docs/amarkdown-audit.md` §42）。
- 工单 13 即时预览查找替换（2026-12-31）有意重新生成 **104 张基线**：全部 52 主题的
  `preview.png` 和 `blocks.png`（`blocks` 复用预览顶栏），原因是预览顶栏新增仅图标 1px 描边
  「查找」圆钮（`strings::FIND`，位于「阅读」与「大纲」之间，`tab_index` 4，后续按钮顺延）
  并将右侧动作组间距由 8pt 调为 6pt 以在 360 宽安全区容纳 7 个顶栏控件；其余 **104 张
  `library.png` + `edit-palette.png`**（含 2 张书房根文件）逐字节不变。精确 208 张目录树、
  208 张 SHA-256 互异、尺寸/场景数量不变（`library`/`edit-palette` 390×844、`preview`
  390×1420、`blocks` 390×700）；总大小 **18,084,095 → 18,116,278 字节（约 17.3 MiB）**，
  单张 **42,317–137,720 字节**（旧 42,046–137,720）。联合审计 **6,136 文字区域 / 3,432 边框
  区域**（每主题 118/66；较前 +104 边框 = preview/blocks 每主题各 +1 边框描边，文字区域
  不变），8 张书房子集 **236 文字 / 132 边框区域**；最差渲染字形对比度仍为 Study 3.63:1、
  upstream 2.23:1。测试静态计数由 509 增至 518（工单 13 初始新增 9 项
  `tests/headless_instant_find.rs`，§48），两轴评审修复再新增 7 项 `headless_instant_find`
  回归与 1 项 `headless_theme` 52 主题查找面板矩阵至 526，工单 15 最终整合再新增 3 项
  `tests/headless_theme_instant_integration.rs` + 1 项 `tests/headless_directories.rs` 整合回归至 530，工单 01–06 的文档派生索引切片与两轴评审修复累计新增 39 项至 **579 项**（§50–§56），未改动任何 golden PNG，208 张仍与上述基线逐字节一致；
  `tests/headless_theme.rs::theme_controls_exist_only_in_the_settings_dialog`
  同步预览顶栏 7 按钮断言；详见 `docs/amarkdown-audit.md` §48–§49。

- **工单 15 最终整合核验（2026-12-31，无 PNG 刷新）**：`tests/snapshots/theme/` 精确 **208 张**
  PNG（8 张书房根文件 + 200 张上游），208 张 SHA-256 互异、尺寸场景不变；总大小
  **18,116,278 字节（约 17.3 MiB）**，单张 **42,317–137,720 字节**；联合审计 **6,136 文字 /
  3,432 边框区域**（每主题 118/66：`library` 27/25、`preview` 36/13、`edit-palette` 33/16、
  `blocks` 22/12；书房子集 236/132），最差渲染字形对比度 Study 3.63:1、upstream 2.23:1。
  工单 13 初始实现刷新 104 张 `preview`/`blocks`（新「查找」圆钮 + 右侧动作组 8→6pt），
  104 张 `library`/`edit-palette` 逐字节不变；工单 13 评审修复与工单 15 最终整合均未改视觉，
  208 张与工单 13 评审修复基线逐字节一致；`git diff --name-only 4cf6d61..HEAD -- tests/snapshots/theme`
  仅含本 README（无 PNG 变更）。静态测试 530 项（+3 `headless_theme_instant_integration` +
  1 `headless_directories`），完整门禁记录见 `docs/amarkdown-audit.md` §49。

- **自动保存默认关闭与退出提醒（2027-01-02）**有意重新生成 **156 张基线**：全部 52 主题的
  `preview.png`、`blocks.png`、`edit-palette.png`，原因是保存状态文案由「已自动保存」改为
  「已保存」并新增自动保存开关/未保存状态；其余 **52 张 `library.png`** 逐字节不变。
  精确 208 张目录树、208 张 SHA-256 互异、尺寸与场景数量不变；总大小 **18,073,448 字节
  （约 17.2 MiB）**，单张 **43,660–138,056 字节**；联合审计保持 **6,136 文字区域 / 3,432 边框
  区域**（书房子集 236/132），最差渲染字形对比度 Study 3.63:1、upstream 2.23:1；新增 4 项
  `headless_autosave` 验收测试至 **579 项**，详见 `docs/amarkdown-audit.md` §57。
