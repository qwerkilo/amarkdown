# 对照上游 AutumnMark 的功能对齐计划

上游参考：[Autumn-one/autumnmark](https://github.com/Autumn-one/autumnmark)（Electron/TypeScript 桌面 Markdown 编辑器，MarkText 衍生）。AMarkdown 只做 Android + Rune 原生可实现的高价值子集，保持离线、无新网络权限与书房视觉。

## 原则与非目标

- 采用上游规范语法，使上游 Markdown 文件在 AMarkdown 中正确渲染，AMarkdown 生成的文件在上游及其它 Markdown 编辑器中可读（comments 隐藏、正文保留）。
- 不做 / 延后：实时 WYSIWYG、Excalidraw、AI 侧栏、云上传器、视频、动画/鼠标手势主题、自定义 CSS 工坊、多窗口、拼写检查。
- 图片保持单文件 JPEG data URL 主路径；延后拖拽缩放、相对路径/local-asset 转换、`am3:` 紧凑格式、视频、上传器与 Excalidraw。

## 优先级路线（逐项推进）

- **P0 扩展语法兼容**：上游 `tabs`、`fold`、增强代码块，启用 Rune 原生 math。
- **P1 阅读与导航（已实现）**：文档大纲/TOC、查找替换、文档统计（字数/字符）。
- **P2 写作工具**：选择格式工具栏、扩展 slash/快捷插入、阅读/专注模式（可控时）。
- **P3 文件管理**：新建/重命名/删除笔记、嵌套文件夹树/库内搜索。
- **P4 设置与分享**：外观模式（跟随系统/浅/深）、字体/换行设置、复制/分享 Markdown；导出延后。

## P0 规范（已确认）

### Tabs

- `<!-- tabs -->` / `<!-- /tabs -->` 独占行（允许行首尾空白，区分大小写）。
- 组内任意级别 ATX 标题，文本以 `| ` 或 `|\t`（及转义 `\| `）开头即开始新 tab；标题级别不决定边界。代码围栏、引用、列表中的标题不切分；不带 `|` 的标题留在当前 tab 正文；第一个 tab 标题前的内容作为 preamble 显示在标签栏上方。
- 嵌套完整 tabs 组在 P0 不递归交互：外层跳过嵌套区域，嵌套内容按普通 Markdown 在当前 tab 内降级显示。
- 未闭合或无 tab 标题的组整体回退普通 Markdown。预览标签只负责切换（只读）。

### Fold

- `<!-- fold -->`（默认收起）或 `<!-- fold open -->`（默认展开）开始，`<!-- /fold -->` 结束。
- 正文开头（跳过空行）必须是 ATX 标题或独立粗体段落（`**…**` / `__…__`）作为摘要，展示时剥离 `#`/粗体标记，其余内容为 Markdown 正文。
- 点击标题切换展开；用户切换覆盖默认态并随 BlockView 保存/清理。未闭合、摘要缺失/不在开头、标记不独占行的组整体回退普通 Markdown。

### 增强代码块

- 开围栏 `lang` 后接任意顺序、各至多一次的 `title="…"`、`{行号列表}`、`max-lines=N|none`；三类可独立使用、至少一个才算增强块。
- 行号支持单行与闭区间 `a-b`（1-based、含空行、逗号组合、去重、越界忽略）；非法/倒序/零/重复/未知 token 回退普通围栏代码块。
- 仅 `lang` 仍走 Rune 内置 Markdown。`max-lines=N` 且内容超限时按 N 行高度裁剪并显示「展开/收起」切换（每块展开状态存入 BlockView，随形态变化清理）；`max-lines=none` 始终完整显示；P0 不做拖拽调整高度与全局 compact 模式。

### Math

- 为 `rune-kit` 启用 `math` feature，采用 Rune 原生规则：`$…$`、`$$…$$`、`\(...\)`、`\[...\]` 与 Rune 支持的 `math`/`latex` 围栏；预览渲染，源码页保持原文；P0 不加开关。

## P1 规范（已确认并实现）

### 文档大纲与 [TOC]

- 大纲只收顶层普通 Markdown 标题（ATX 与 Setext 均支持）：跳过 fenced/indented code、HTML 注释、引用、列表及 tabs/fold/增强代码块内部（含标签标题与折叠摘要）；显示文本剥离 ATX 尾 `#`、强调 `*`/`_`、行内代码反引号与链接/图片目标；记录标题首行源码字节偏移；空文档/无标题为空大纲。
- 预览顶层 Markdown 块用 `Markdown::block_keys` 把标题源码偏移映射为稳定标题键，点大纲/`[TOC]` 条目 `scroll_into_view`；编辑页点条目折叠 `TextEdit` 光标到标题偏移并聚焦 `source-editor`。
- 预览/编辑顶栏「大纲」圆钮打开书房浮层（`Dialog` 纸面卡 + 遮罩、关闭/点外/Esc 关闭、焦点归还），含标题「大纲」、顶部四项统计摘要、按级别缩进的滚动标题列表；无标题显示「没有标题」；选择条目后关闭浮层并跳转。
- `[TOC]` 仅在顶层独占段落且 trim 后恰为 `[TOC]`（区分大小写）时生效，成为无状态自定义块（不显示标记、不参与预览文字），渲染为按标题级别缩进的嵌套可点击列表，支持多个块；无标题时零高度空块；编辑源码保留字面 `[TOC]`；行内、代码/引用/列表/tabs/fold 内保持普通文本；`[TOC]` 作为 Setext 标题文字时是标题而不是目录块。

### 查找与替换

- 仅编辑页：顶栏「查找」圆钮在顶栏下方打开内联 `role=search` 面板（在编辑器提示/卡片上方）。第一行：查询 `TextInput`（搜索输入模式、自动聚焦）、匹配状态 `role=status`（`当前/总数`；非空查询零匹配显示「无匹配」；空查询隐藏并禁用操作）、上一个/下一个、`Aa` 区分大小写开关、关闭；第二行：替换输入、替换、全部替换。
- 匹配为字面量、非重叠、从左到右；默认 Unicode 全文法大小写折叠（Rune kit `search::Fold`：ß/ẞ→ss、İ→i、希腊 sigma 变体、重音与全角折叠；中文精确）不区分大小写，`Aa` 切到严格字面区分大小写；无正则/全词。
- 打开时若编辑器选区为非空单行文本则预填查询，否则保留同文档上次查询/替换/大小写；切预览↔编辑保留，打开另一篇或返回书库 `find.reset()`。Enter=下一个、Shift+Enter=上一个（循环），Esc/关闭按钮关闭并聚焦编辑器；替换按钮不强制跳焦点。
- 替换经 `EditingSession` 的窄接口同步 `TextEdit` 与 `source`：替换当前移动光标到替换文本末尾并刷新匹配/当前；全部替换单趟应用全部匹配；零匹配 no-op；沿用自动保存防抖、最新取胜写入、失败保留内存草稿与重试、失败阻止导航。

### 文档统计

- `DocumentStats::from_source` 纯计算：CJK（汉字/平假名/片假名/谚文）每字符计 1 字，非 CJK 的 Unicode 字母/数字连续串计 1 字，标点/符号/Markdown 标记/空白计 0；含空白字符数为 Unicode 标量总数，不含空白剔除空白；段落为空白行（仅空白亦为空行）分隔的连续非空行块；空文档全 0。
- 大纲浮层顶部显示四项：字数、字符数（含空白）、字符数（不含空白）、段落数；预览元信息追加 ` · N 字`。打开文档、输入、替换及查找替换引起的源码变化即时重算；不做持久化。

### 验证与文档

- fixtures 与对应 headless 测试迁移到上游语法；旧 ```` ```tabs ````/```` ```fold ```` 作为普通围栏代码块降级。
- 保持唯一 headless app seam；主题 golden PNG 尽量不变，仅当 fixture 进入快照且变化有意时重新生成并说明。
- 同步更新 `docs/amarkdown-design.md`、`.scratch/amarkdown/spec.md`、`README.md`。不写 ADR。
- P1 验收：`tests/headless_outline.rs`、`tests/headless_find.rs`、`tests/headless_stats.rs` 经同一 headless seam 覆盖大纲/TOC、查找替换、统计与明暗两套无障碍；因预览/编辑顶栏与元信息有意变化，重新生成 6 张非 library 主题基线（`light/dark-preview`、`light/dark-edit-palette`、`light/dark-blocks`；见 `tests/snapshots/theme/README.md`），`light/dark-library` 两图保持逐字节不变。
