# 对照上游 AutumnMark 的功能对齐计划

上游参考：[Autumn-one/autumnmark](https://github.com/Autumn-one/autumnmark)（Electron/TypeScript 桌面 Markdown 编辑器，MarkText 衍生）。AMarkdown 只做 Android + Rune 原生可实现的高价值子集，保持离线、无新网络权限与书房视觉。

## 原则与非目标

- 采用上游规范语法，使上游 Markdown 文件在 AMarkdown 中正确渲染，AMarkdown 生成的文件在上游及其它 Markdown 编辑器中可读（comments 隐藏、正文保留）。
- 不做 / 延后：完整行内 WYSIWYG（已按原型退路改为块级即时编辑，见 `.scratch/theme-instant-preview/spec.md`）、Excalidraw、AI 侧栏、云上传器、视频、上游 CSS/鼠标手势/完整像素级主题动效（仅 17 套 featured 主题原生轻量动效，见 `docs/amarkdown-theme-instant-preview-design.md`）、自定义 CSS 工坊、多窗口、拼写检查。
- 图片保持单文件 JPEG data URL 主路径；延后拖拽缩放、相对路径/local-asset 转换、`am3:` 紧凑格式、视频、上传器与 Excalidraw。

## 优先级路线（逐项推进）

- **P0 扩展语法兼容**：上游 `tabs`、`fold`、增强代码块，启用 Rune 原生 math。
- **P1 阅读与导航（已实现）**：文档大纲/TOC、查找替换、文档统计（字数/字符）。
- **P2 写作工具（已实现）**：选择格式工具栏、扩展 slash/快捷插入、阅读/专注模式（可控时）。
- **P3 文件管理（已实现）**：新建/重命名/删除笔记与文件夹（含递归删除）、嵌套文件夹树、库内搜索。
- **P4 设置与分享（已实现）**：外观模式（跟随系统/浅/深）、字体/换行设置、复制/分享 Markdown；导出延后。
- **主题选择（工单 03/04/05/06/07/08/09 已实现）**：内置主题目录/浅深主题槽/主题选择 `StudySheet` 与设置键扩展；50 套上游主题（工单 04 的 35 套 + 工单 09 按 2026-12-28 用户批准补齐的 15 套 featured，共 52 preset 含书房浅/深）、208 张全主题 golden 基线（工单 05 的 148 张 + 工单 09 新增 60 张与刷新 2 张）、自定义主题编辑器（工单 06，见末节）、JSON 导入导出/SAF（工单 07，见末节）与全部 17 套 featured 原生轻量动效（工单 08/09，17 个自绘 SVG 合计 29,916 字节，见末节）已实现；即时预览采用已确认的块级即时编辑退路，工单 10 已解决（基础块级即时预览编辑面完成两轴评审修复），工单 11（即时预览块级结构操作与写作工具）已解决（完成两轴评审修复），工单 12 核心扩展块（表格/数学/图片/TOC）、工单 13 即时预览查找替换、工单 14 自定义块整块源码入口与工单 15 最终整合均已解决（工单 01–15 全部完成；工单 12/13 见审计 §47/§48，工单 15 见 §49）。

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
- 预览/编辑顶栏「大纲」圆钮打开书房浮层（`Dialog` 纸面卡 + 遮罩、关闭/点外/Esc 关闭、焦点归还，按安全区与软键盘 inset 留白且高度在可用空间内收缩），含标题「大纲」、顶部四项统计摘要、按级别缩进的滚动标题列表；无标题显示「没有标题」；选择条目后关闭浮层并跳转。
- `[TOC]` 仅在顶层独占段落且 trim 后恰为 `[TOC]`（区分大小写）时生效，成为无状态自定义块（不显示标记、不参与预览文字），渲染为按标题级别缩进的嵌套可点击列表，支持多个块；无标题时零高度空块；编辑源码保留字面 `[TOC]`；行内、代码/引用/列表/tabs/fold 内保持普通文本；`[TOC]` 作为 Setext 标题文字时是标题而不是目录块。

### 查找与替换

- Source editor 与即时预览共享顶栏「查找」圆钮（工单 13 在预览「阅读」与「大纲」之间新增）在顶栏下方打开同一内联 `role=search` 面板（编辑页在提示/卡片上方，预览固定在顶栏下、预览主滚动区上并收缩其高度）。第一行：查询 `TextInput`（搜索输入模式、自动聚焦）、匹配状态 `role=status`（`当前/总数`；非空查询零匹配显示「无匹配」；空查询隐藏并禁用操作）、上一个/下一个、`Aa` 区分大小写开关、关闭；第二行：替换输入、替换、全部替换。
- 匹配为字面量、非重叠、从左到右；默认 Unicode 全文法大小写折叠（Rune kit `search::Fold`：ß/ẞ→ss、İ→i、希腊 sigma 变体、重音与全角折叠；中文精确）不区分大小写，`Aa` 切到严格字面区分大小写；无正则/全词。预览命中标准块（含表格/数学/图片/`[TOC]`）时滚动入视口、激活该块内联编辑器并选中匹配文本；命中 tabs/fold/增强代码块时关闭标准内联块并滚动到自定义块（替换仍经共享源码重新渲染）；长文档虚拟化路径可定位远块；空查询/零匹配不改变活动块或文档。
- 打开时若当前编辑面（Source 编辑器或预览活动块）选区为非空单行文本则预填查询，否则保留同文档上次查询/替换/大小写；切预览↔编辑↔阅读关闭面板但保留查询/替换/大小写，打开另一篇或返回书库 `find.reset()`；阅读模式隐藏入口且只读。Enter=下一个、Shift+Enter=上一个（循环），Esc/关闭按钮关闭并聚焦编辑器/预览活动块编辑器；替换按钮不强制跳焦点。
- 替换经 `EditingSession` 的窄接口同步 `TextEdit` 与 `source`：替换当前移动光标到替换文本末尾并刷新匹配/当前（预览映射活动块/选区并实时重解析）；全部替换单趟应用全部匹配并作为共享撤销历史中的单次可撤销步骤（预览映射活动块/选区与块结构）；零匹配 no-op；沿用自动保存防抖、最新取胜写入、失败保留内存草稿与重试、失败阻止导航。

### 文档统计

- `DocumentStats::from_source` 纯计算：CJK（汉字/平假名/片假名/谚文）每字符计 1 字，非 CJK 的 Unicode 字母/数字连续串计 1 字，标点/符号/Markdown 标记/空白计 0；含空白字符数为 Unicode 标量总数，不含空白剔除空白；段落为空白行（仅空白亦为空行）分隔的连续非空行块；空文档全 0。
- 大纲浮层顶部显示四项：字数、字符数（含空白）、字符数（不含空白）、段落数；预览元信息追加 ` · N 字`。打开文档、输入、替换及查找替换引起的源码变化即时重算；不做持久化。

### 验证与文档

- fixtures 与对应 headless 测试迁移到上游语法；旧 ```` ```tabs ````/```` ```fold ```` 作为普通围栏代码块降级。
- 保持唯一 headless app seam；主题 golden PNG 尽量不变，仅当 fixture 进入快照且变化有意时重新生成并说明。
- 同步更新 `docs/amarkdown-design.md`、`.scratch/amarkdown/spec.md`、`README.md`。不写 ADR。
- P1 验收：`tests/headless_outline.rs`、`tests/headless_find.rs`、`tests/headless_stats.rs` 经同一 headless seam 覆盖大纲/TOC、查找替换、统计与明暗两套无障碍；因预览/编辑顶栏与元信息有意变化，重新生成 6 张非 library 主题基线（`light/dark-preview`、`light/dark-edit-palette`、`light/dark-blocks`；见 `tests/snapshots/theme/README.md`），`light/dark-library` 两图保持逐字节不变。

## P2 规范（已确认并实现）

### 选择格式工具栏

- 编辑页顶栏下方常驻横向可滚动 `role=toolbar` 工具栏（`strings::FORMAT_BAR`），11 个 ≥36pt 图标按钮依序为：加粗、斜体、删除线、行内代码、行内公式、链接、标题、引用块、项目符号、编号列表、待办列表；全部有 `strings.rs` 的无障碍名称与帮助，可点击/键盘聚焦激活，390pt 与 360pt 视口可通过横滑到达末尾动作。布局预算扣除工具栏高度，工具栏与查找面板同时打开时长文档卡片与编辑器在 390×844、360×640 均不裁剪/重叠。工单 11 起即时预览活动块卡内复用同一工具栏与纯 `format::apply`，对活动块源码选区/插入点执行全部 11 项动作并写回同一 `EditingSession` 撤销/自动保存/失败草稿路径。
- 纯变换 `format::apply(source, selection, action) -> FormatEdit` 不改源码：行内标记 `**`/`*`/`~~`/`` ` ``/`$` 对非空选区包裹（若选区自身已包裹或选区紧邻两侧有成对标记则只移除一层；`*`/`**` 按 CommonMark 标记层配对：`*` 仅在奇数长度 run 含斜体层、`**` 至少两个星号，因此 `**粗体**` 加斜体会包裹成 `***粗体***` 而不是误删一层变成斜体；相邻右侧标记确实属于环绕选区的配对时移除后保留周围字面字符，如 `*a*b*` 选 `a` → `ab*`、`**foo**bar**` 选 `foo` → `foobar**`），空选区插入成对标记、光标置中；链接生成 `[选中](url)` 或 `[链接](url)` 并选中 `url` 占位符。块操作作用于目标行（非空选区含全部相交行，结束于下一行行首时排除尾随空行，混合选区跳过空行；空选区当前行）：标题 `## `、引用 `> `、项目符号 `- `、待办 `- [ ] ` 与有序列表 `1. `、`2. `、… 均插入在行首空白缩进之后（保留缩进），并有前缀/编号检测同样跳过缩进逐行去一层；有选区时选区覆盖变换后的目标行，空光标按前缀长度映射位置；源字节边界安全（空文档/空选区/多行/CRLF）。动作经 `EditingSession::apply_format_edit` 更新编辑器缓冲、撤销历史与既有防抖自动保存，失败保存保留草稿/重试语义，完成后回焦 `source-editor`；`apply_format_edit` 对非法范围 no-op，与 `replace_range` 共享范围校验/拼接逻辑。

### 扩展斜杠命令面板

- `SlashCommand` 扩为 12 项：先保留上游块四项（内容标签、折叠块、增强代码块、嵌入图片），再新增标准 Markdown 八项（无序列表、有序列表、任务列表、引用、表格、分割线、数学公式、Mermaid 图表）。分组由命令元数据驱动，面板标题下依次为「上游块」四行、细分隔线、「标准 Markdown」八行；组标题为 `role=heading`、level 2，分隔线为 `role=separator`；名称/帮助/真实 Markdown 或上游语法提示与模板全部在 `strings.rs`（语法提示 `tabs`/`fold`/`rust`/`image`、`- `/`1. `/`- [ ] `/`> `/`| --- |`/`---`/`$$`/`mermaid`，不使用 `list`/`olist`/`task`/`quote`/`table`/`rule`/`math` 之类编造占位词；模板为无序/有序/任务/引用/2×2 GFM 表格/`---`/`$$` E=mc² 块/Mermaid `graph TD`）。
- 气泡保持 248pt 宽，主体按窗口/安全区/软键盘高度上限纵向滚动（390×844 全展开可见；360×640 与 300pt 键盘时滚动可达底部）；12 项均可点击/键盘激活且带 `role=button`、名称与帮助。选择模板经 `EditingSession::insert_snippet` 在光标/选区插入、关闭面板、回焦编辑器并走既有自动保存；「嵌入图片」仍启动选图流程。工单 11 起即时预览活动块内输入 `/` 或点右下角 `/` 按钮打开同一分组滚动面板，标准模板写入活动块选区/插入点（无活动块时追加新块），自定义块命令生成渲染自定义块，图片命令经同一 `ImageSession`/`ImagePicker` 流程写入活动块源码；全部进入共享撤销/自动保存/失败保留草稿与阻止导航。

### 预览阅读模式

- 预览顶栏在「大纲」旁提供「阅读」圆钮（`strings::READING`；工单 10/13 后顶栏为 `返回 / 源码 / 阅读 / 查找 / 大纲 / 主题 / 分享`，主题入口见下文，旧「编辑」FAB 已移除）；进入后隐藏顶栏（`DOC_NAV`）、预览元信息行与全部编辑入口（含活动块内联编辑器），保留 `main` 文档滚动区与卡片内容，底部内容内边距固定 24pt（不预留编辑 FAB 空间）。
- 阅读模式内右下角浮动「退出阅读」按钮（`strings::READING_EXIT`，可聚焦/Return 激活）按 16pt/20pt 锚定在安全区上方；Esc 经 `AppSpec::on_key` 在预览阅读态关闭阅读模式。进入时 `AppSurface` 切换到阅读态并有意关闭任何已打开的大纲/分享浮层与活动块，不改源码/磁盘；阅读内容整篇只读渲染、文本可选择。`open_note` 成功、`back_to_library`、`enter_edit`（以及 `show_preview`/回库）重置阅读态。

### 验证与文档

- 验收：`tests/headless_format.rs`、`tests/headless_palette.rs`、`tests/headless_reading.rs` 经单一 headless seam 覆盖全部 actions、空/非空选区、自包裹/外包围 toggle（含删除线/行内代码/行内公式）、相邻 `*` 标记与错配/三连标记配对、块操作/编号/缩进/单行局部选区/空行/CRLF、链接占位符选区、自动保存字节、失败草稿安全、几何 390×844/360×640、12 项面板真实语法提示/heading/separator/滚动插入、阅读模式按钮/Return/Esc/重置/关闭大纲浮层/链接/待办/图片内容交互；`tests/headless_a11y.rs` 与 `tests/headless_theme.rs` 覆盖明暗主题无障碍与 token 对比度。
- 主题基线：6 张非 library 基线在 P1/P2 落地时有意重新生成（`light/dark-preview`、`light/dark-edit-palette`、`light/dark-blocks`），`light/dark-library` 保持逐字节不变；P2 评审修复仅因斜杠面板右侧语法提示改为真实 Markdown 标记而重新生成 `light/dark-edit-palette` 两张，其余 6 张不变；P2 落地时审计 234 文字 / 86 边框区域（P3 后见下，见 `tests/snapshots/theme/README.md`）。
- 同步更新 `docs/amarkdown-design.md`、`.scratch/amarkdown/spec.md`、`README.md` 与 `GLOSSARY.md`（**Reading mode**）；不写 ADR。

## P3 规范（已确认并实现）

### 递归文件夹树与懒加载

- `Library` 为递归树（根节点 + 文件夹 `files`/`children`/`loaded`/`error`）：根级笔记仍显示为最后的虚拟「根目录」组；顶级文件夹默认展开并预先加载一层，更深层默认收起、首次展开经 provider 同步加载并缓存。隐藏条目（`.` 开头）与非 `.md` 跳过；文件夹按名称排序，笔记按名称排序。
- 文件夹行保留书房分组卡片外观：`role=button` 展开/收起圆钮（无障碍名「展开文件夹：{name}」/「收起文件夹：{name}」）、文件夹图标 + `role=heading` level 2 文件夹名 + 加载后直接计数 `N 个文件`、行尾 `⋯` 操作圆钮；深度每层缩进 16pt。虚拟根组使用独立 `root-group-*` key；若真实文件夹也名为 `根目录`，其标题/操作/展开收起名按路径限定为 `根目录（文件夹）`/`操作：根目录（文件夹）`/`展开或收起文件夹：根目录（文件夹）`，虚拟根组保持 `根目录`/`操作：根目录`。空文件夹（无直接笔记且无子文件夹）展开显示「这个文件夹还没有笔记」；仅有子文件夹而无直接笔记不显示空提示；加载失败显示行内 `role=alert` 错误行（独立 `folder-error-*` key）+「重试」按钮。当前文件主色边框 + 勾选标记保留；大嵌套树保持扁平 `virtual_rows` 虚拟化（有界元素树）。
- `LibrarySession` 拥有树、展开集合、懒加载缓存、扁平 `rows`、滚动与错误状态；树切换/搜索/菜单/对话框/文件管理命令返回 `LibraryEffect { created_note, renamed, deleted, folder_sync }`，生命周期命令 `pick_folder`/`sync_folder`/`reload`/`notice_failure`/`open_failed` 返回 `LibraryOutcome { changed, entered_library }`。

### 库内搜索

- 授权后的库页在路径行下方提供搜索栏：`TextInput` 标签/占位「搜索笔记」、前置搜索图标、非空时尾部 `role=button`「清除搜索」；搜索输入层在所有表面通过共享 `sheet::app_root` 保持挂载但仅在授权库页可见/可交互，隐藏时不接收焦点或输入，几何偏移/宽度与页头共享布局常量。
- 输入即时过滤，查询 trim；空/空白恢复树与先前展开状态。匹配笔记文件名或 `/` 相对路径（含 `/` 的路径查询如 `旅行/日本`），使用 Rune kit `search::Fold` Unicode 全文大小写折叠（ß/ẞ→ss、重音/全角等折叠，中文精确）。
- 首个非空查询递归加载全部尚未加载目录（缓存；单目录错误记录在该文件夹且不阻断其它目录与重试恢复）。结果以扁平笔记卡呈现并按相对路径排序：卡片名称 + 含相对文件夹路径的元信息（当前笔记保留主色边框/勾选与保存状态），`role=status` 显示 `N 个匹配`，无匹配显示「没有匹配的笔记」；点卡片打开笔记；查询与结果在打开/返回后保留，在文件夹授权变更/撤销时清空；390×844 与 360×640（含软键盘 inset）不裁剪，结果列表保持虚拟化（大量匹配有界元素树）。

### 操作、对话框与当前文档同步

- 顶栏右侧主色圆钮「新建」（替换旧「更多」）打开 `Dialog` 菜单（「新建笔记」「新建文件夹」，目标根）；每个笔记/文件夹行尾 `role=button` 圆钮（无障碍名「操作：{name}」）打开菜单：文件夹「在此新建笔记」「在此新建文件夹」「重命名」「删除」，笔记「重命名」「删除」，根目录组仅在此新建；菜单含「取消」并支持遮罩/Esc 关闭与焦点归还。
- 表单对话框标题「新建笔记」/「新建文件夹」/「重命名笔记」/「重命名文件夹」；单行 `TextInput` 自动聚焦，重命名预填完整当前名称（笔记含 `.md`）；默认唯一名：笔记 `未命名笔记`、`未命名笔记 2`…（字段不含 `.md`，确认时自动补 `.md`），文件夹 `新建文件夹`、`新建文件夹 2`…；按钮「取消」+「创建」/「保存」。重名比较与搜索共享 Rune kit `Fold`（全文双向折叠，`Straße` 与 `STRASSE` 冲突），provider `AlreadyExists` 仍为权威判定。
- 校验 trim 后：空 →「名称不能为空」；含 `/`、`\`、`.`、`..`、前导 `.`、控制字符 →「名称无效」；存在性经内存预检与 provider `AlreadyExists` 判定（不只依赖内存列表，外部新建目标也会行内冲突）→ 行内 `role=alert`「同名文件已存在」/「同名文件夹已存在」；错误保持对话框打开且绝不写入。
- 新建笔记创建 0 字节 `.md`，成功后打开该笔记（工单 10 起进入默认即时预览并聚焦空块内联编辑器；P3 当时为进入整页源码编辑并聚焦 `source-editor`）；新建文件夹留在库并展开父级显示新行；重命名/删除成功后刷新树与搜索并关闭对话框。删除确认标题「删除笔记」/「删除文件夹」，正文指名目标并警告不可撤销（文件夹明确说明所有内容递归删除），按钮「取消」/「删除」；确认删除笔记/递归删除文件夹；失败按 `FileError` 映射行内 `role=alert`，权限失败同步 gate/错误横幅；取消/Esc/遮罩/聚焦按钮的键盘 Return 可用并归还焦点；对话框层按安全区与键盘 inset 留白，390×844 与 360×640 含键盘均在视口内无溢出。
- 当前打开文档：重命名当前笔记或祖先文件夹通过 `EditingSession::relocate` 更新路径/显示名（当前标记跟随；预览元信息同步）；删除当前笔记/祖先文件夹经 `EditingSession::close` 清除当前会话与派生状态（大纲/块/统计/查找/图片错误/阅读/当前标记；下一文档不继承旧块折叠/标签状态）；无关目标不触碰当前会话；失败保持当前会话、树、搜索不变。

### 文件提供者与 SAF 协议

- `FileProvider` 新增 `create_file(name, bytes)`（独占、不覆盖）、`create_dir(name)`、`rename(from, to)`（文件/文件夹、不覆盖）、`delete(name)`（文件或递归目录）与 `FileError::AlreadyExists`；`write` 保持仅替换已有文件，不创建或复活已重命名/删除的文件。
- 共享 `files::valid_relative_path` 规则（`/` 分段；拒绝空段、`.`、`..`；根只用于列目录）同时用于 `LocalDir` 与 `SafProvider`；`library::{join_rel, parent_dir, child_under, is_same_or_within}` 统一路径边界计算。
- `LocalDir`：`create_file` 用 `OpenOptions::create_new` + `write_all` + `sync_all`，失败清理半成品，缺失父级 `NotFound`、已存在 `AlreadyExists`、不可写 `Unwritable`；`create_dir` 非递归独占；`rename` 预检后用 Linux/Android `renameat2(RENAME_NOREPLACE)`（`libc` syscall 封装，`libc` 已在离线 lock；窄范围 `allow(unsafe_code)`）原子不覆盖，外部目标竞态返回 `AlreadyExists` 且源保留；`write` 在临时文件写+同步后用 `renameat2(RENAME_EXCHANGE)` 交换并校验旧目标 dev/ino，目标已删除返回 `NotFound` 且不复活/清理临时文件，外部替换目标则回滚恢复并返回 `Unwritable`/清理临时文件；不支持原子交换的平台显式安全失败（限制已文档化）；`delete` 文件 `remove_file` / 目录 `remove_dir_all`。`NotesRoot` 与 `LibrarySession` 转发全部新方法。
- SAF：`SafTransport`/`SafProvider` 新增 `create_file`/`create_dir`/`rename`/`delete`（`"ok"` 或错误码）；Kotlin `SafBridge` 新增 `@JvmStatic` `createFile`（`.md` mime `text/markdown`，`createDocument` 后校验 display name 并 `writeAndSync`，写失败清理半成品）、`createDir`（`MIME_TYPE_DIR`，校验 display name）、`rename`（仅同父目录；跨父目录 `invalid_name`；源存在、目标不存在预检、`renameDocument` 后校验 display name，Provider 自动改名时尝试恢复旧名并返回 `already_exists`）、`delete`（递归子项后 `deleteDocument`，子项失败如实返回；删除非事务性，已删子项不回滚）；`onAppForeground` 清除 `childCache` 与可达性，`listDir` 从空缓存开始，变更/所有早退与错误路径失效缓存/可达性并更新/失效 doc-id 缓存，清理删除为尽力而为；`src/android.rs` 共享 JNI `(String, byte[])` 辅助并修复本地引用泄漏；`Wire.kt`/`src/wire.rs` 同步 `already_exists` 字面量；`docs/android-wire-protocol.md` 与 `docs/android-saf-manual-verification.md` 更新；无新权限/类型；真机行为 **UNVERIFIED**。

### 验证与文档

- 验收：`tests/headless_library_tree.rs`（6）、`tests/headless_library_search.rs`（9）、`tests/headless_library_actions.rs`（20）经单一 headless seam 覆盖全部树/搜索/操作与当前文档同步场景（含路径查询、虚拟化大结果集、隐藏搜索层不可交互、根目录同名防冲突、外部 provider 同名冲突、键盘 Return 删除、键盘 inset 对话框布局、删除当前文档清除派生状态），测试只断言可观察 role/名称/可见文本/几何/焦点/真实键盘输入/磁盘字节/PNG，P3 新增断言不使用内部元素 key、私有状态、直接编辑器变更或硬编码主题 hex；`tests/headless_library.rs` 更新旧「更多」断言为「新建」/搜索/嵌套夹具并保留空态/错误/大目录/当前标记覆盖；`tests/headless_a11y.rs` 新增 P3 树/搜索/菜单/对话框明暗审计，既有空文件夹/文件夹错误行审计改用 role/名称查询；`tests/headless_theme.rs` 覆盖新树/搜索/菜单/对话框的明暗书房 token 并使用 `StudyPalette` 取色。
- 补充协议/provider/单元测试（审计文档列出）：`tests/saf_protocol.rs` 覆盖 `create_file`/`create_dir`/`rename`/`delete` 调用、错误映射与路径校验；`tests/files_provider.rs` 覆盖 `LocalDir` 语义错误、共享路径/名称校验（含控制字符拒绝与 `Fold` 同名）与并发重命名不覆盖；`src/files.rs` 单元测试用确定性钩子验证外部创建/删除/替换竞态下不覆盖、不复活；`tests/session_protocol.rs` 覆盖 `EditingSession::close` 清理。
- 主题基线：P3 有意仅重新生成 `light/dark-library.png`（主色「新建」按钮、搜索栏、默认展开的 `旅行/` 嵌套夹具中的文件夹行控件、行尾操作钮），其余 6 张逐字节不变；P3 评审修复未改变任何视觉，8 张基线保持逐字节一致并审计 **234 文字 / 110 边框区域**；全量 **255** 项测试通过。
- 同步更新 `docs/amarkdown-design.md`、`.scratch/amarkdown/spec.md`、`README.md`、`GLOSSARY.md`（**Library folder tree** / **Library search** / **Library session**）、`docs/amarkdown-audit.md`、wire 协议、手动清单与快照 README；不写 ADR、不改历史 ticket。

## P4 规范（已确认并实现）

### 设置存储与外观模式

- `src/settings.rs`：`AppearanceMode { System, Light, Dark }`（默认 System）、`FontSize { Standard, Large, ExtraLarge }`（默认 Standard；缩放 1.0 / 1.15 / 1.30）、`AppSettings`（P4 初版 `{ appearance, font_size, wrap_code }`，默认 System / Standard / true；工单 03 扩展为 `{ appearance, font_size, wrap_code, light_theme, dark_theme, custom_themes, theme_motion }`，详见末节「主题选择（工单 03，已实现）」）。字符串键 `appearance` / `font_size` / `wrap_code`（工单 03 新增 `theme_light` / `theme_dark` / `custom_themes` / `theme_motion_intensity` / 四个 `theme_motion_*` 布尔键）、值 `system|light|dark`、`standard|large|extra_large`、`true|false`；解析按字段独立回退默认值，缺失/未知/非法值不拖累其它字段。
- `SettingsStore` 窄接缝：`get(&self, key) -> Option<String>` 与 `set(&self, key, value) -> Result<(), SettingsError>`（`Unavailable`/`Failed`）；宿主默认及测试共享 `MemorySettings`（`Arc<Mutex<HashMap>>`，克隆共享）；Android `AndroidSettings` 经 JNI 调 Kotlin `SettingsBridge`。`State::with_settings(root, store)` 在首帧前加载；外观/字体/换行变更立即更新内存并持久化，写失败保持当前有效选择不崩溃、不阻断 UI；工单 03 主题槽写入同样立即更新内存并持久化、写失败保留内存选择。
- `AppearanceMode::effective_dark(system_dark)`：System 跟随 `cx.system_dark()` 实时变化、Light 恒 false、Dark 恒 true；`view::view` 现用 `StudyTheme::resolve(&settings, cx.system_dark())` 按主题槽/有效外观/字号构建主题（P4 初版为有效外观 + 字号），所有表面（库/预览/编辑/大纲/斜杠面板/设置/分享/对话框/提示）同帧切换。
- Kotlin `SettingsBridge.kt`：`bind/unbind(activity)`（保存绑定的 Activity 引用，仅当 `activityRef === activity` 时解绑清空，与 SafBridge/ImageBridge/ShareBridge 一致）、`@JvmStatic getSetting(key): String?`（返回已存字符串或 `null`）、`setSetting(key, value): String`（仅写入方法返回 `"ok"` / `"unavailable"` / `"failed"`）；私有 SharedPreferences `amarkdown_settings`，`commit()` 落盘；无网络/权限/文件 API；`MainActivity` 在 `onCreate`/`onDestroy` 与 SafBridge/ImageBridge/ShareBridge 一同绑定/解绑。`src/wire.rs`/`Wire.kt` 同步字面量。

### 设置面板（库页齿轮）

- 文件库标题行右侧动作顺序：圆形纸面「设置」齿轮（在「新建」左侧）→ 主色「新建」；首次引导/授权失效页标题行右侧同样显示该齿轮（无「新建」时右对齐），并挂载设置/主题选择浮层，未授权文件夹也能切换主题。预览/编辑顶栏另新增直接打开分组主题选择器的圆形「主题」按钮（`返回 / 源码 / 阅读 / 查找 / 大纲 / 主题 / 分享` 与 `返回 / 查找 / 大纲 / 主题 / 分享`），关闭/遮罩/Esc 与选主题后归焦该按钮，不要求打开设置浮层；阅读模式下顶栏与主题入口隐藏。持久化设置齿轮在预览/编辑/阅读模式下隐藏（不可聚焦、不接收点击/不进入无障碍树）。齿轮经与搜索框相同的共享 `sheet::app_root` 基础层常驻跨屏挂载，避免跨屏卸载触发 Rune 拓扑断言；视觉位置与标题行对齐，390×844 与 360×640 不拥挤不重叠。
- 点击齿轮打开书房纸面 `Dialog`「设置」（`role=dialog`、标题 heading level 2、右上圆形关闭按钮「关闭」），内容纵向可滚动（390×844 与 360×640 含软键盘 inset 时全部控件可达）：工单 03 在顶部新增可聚焦「主题」入口（打开独立分组主题选择 `StudySheet`，按浅/深槽卡片选择并立即应用（跨类别选择同时切换固定外观）、关闭归焦入口；工单 06 在选择浮层增加复制当前/新建空白/自定义编辑删除与主题编辑器/删除确认，见下节「主题选择（工单 06，已实现）」）；分区 heading level 3「外观」「文档字体」「换行」；外观三行 `role=radio`「跟随系统」「浅色」「深色」+ checked 状态；字体三行 `role=radio`「标准」「大」「特大」+ checked 状态；换行 `role=switch`「代码块自动换行」+ checked 状态。点选或聚焦 Return 立即应用/持久化/重绘面板与全应用，无保存/应用按钮；关闭按钮/Esc/遮罩关闭并归焦齿轮。

### 文档字体大小与代码块换行

- `StudyTheme::resolve` 现按主题槽、有效外观与文档字号解析同一 `StudyTheme`；`StudyTheme::for_theme_with_font_size(dark, font_size)` 保留为书房兼容入口并生成缩放后的预览 `MarkdownStyle` 与 app 自有块字体：Markdown 正文/标题/列表/引用/表格/内置代码块、增强代码块标题/语言标签/代码行与 `max-lines` 展开/收起切换文字、tabs 胶囊与正文、fold 摘要与正文、`[TOC]` 行、行内/块级 math 布局全部按 1.0/1.15/1.30 缩放；UI chrome（库标题/编辑文档名/顶栏/按钮/FAB/设置与文件对话框/大纲浮层/查找与斜杠面板/状态与提示）保持固定字号。`StudyTheme::for_theme(dark)` 等价标准字号。
- 源码编辑器 `TextArea` 基础 13.5pt / 行高 24pt 按同比例缩放；`StudyTheme` 暴露缩放后的编辑器行高，`src/editor.rs` 由可用视口高度、键盘 inset、格式工具栏与查找面板预算推导源码最大高度与自动增高最小行数，三档字号在 390×844 / 360×640 长文档 + find 面板打开下不裁切不重叠。
- `wrap_code` 默认 true 且只影响代码块：`Markdown` 始终 `scroll_wide(false)`，因此表格/引用/diff 围栏保持约束宽度布局；开启时 `wrap_code(true)` 折行内置 Markdown 围栏代码（Rune kit 自动折行 + 2 列悬挂缩进），增强代码块文本 `.w_full().wrap().wrap_greedy()`；关闭时 `wrap_code(false)` 并通过 `code_frame` 钩子把每个内置代码卡片放入固定宽度卡片内的横向 `scroll_x` 视口（内容宽度按最长源码行测量，卡片不撑宽），增强代码块同样在卡片内横向 `scroll_x` 容器中单行显示，两者卡片都不越界；切换立即重渲染并持久化；源码编辑器始终换行、无横向滚动（Rune `TextArea` 无法关闭，已记录）。

### 复制与分享 Markdown

- 预览顶栏右侧动作顺序 `返回 / 源码 / 阅读 / 查找 / 大纲 / 主题 / 分享`（工单 13 在「阅读」与「大纲」之间新增「查找」，右侧动作组间距 8→6 以适配 360 宽安全区；工单 10 在「返回」与「阅读」间新增「源码」圆钮，进入整页 Source editor），编辑顶栏 `返回 / 查找 / 大纲 / 主题 / 分享`；「主题」为圆形纸面按钮（`strings::THEME`，帮助文案「选择浅色与深色主题」），直接打开主题选择器；「分享」为圆形纸面按钮（`strings::SHARE`，帮助文案），仅在打开文档的预览/编辑表面出现（阅读模式与其他页无）。
- `Dialog`「分享文档」：heading level 2 标题、截断的当前文件名、「复制 Markdown」（主色）「分享 Markdown」「取消」按钮；遮罩/Esc/取消关闭并尽量归焦触发钮；390×844/360×640 不溢出。
- 复制：取 `session.source()` 最新内存源码（含未保存编辑），用 Rune `Tx::copy_then` 写入真实剪贴板；不修改源码/磁盘/滚动/自动保存状态；成功关闭面板并显示左下底部锚定、非阻断 `role=status`「已复制 Markdown」，失败显示 `role=alert`「无法复制 Markdown」；toast 位于安全区/键盘 inset 之上、避开卡片/编辑输入区与右下 FAB/斜杠按钮，不占布局高度（不改变卡片/编辑器预算），2.0 秒自动消失并唤醒，重复触发重置计时，切屏/返回/切换文档清除，进入阅读模式清除且阅读态不渲染（退出不恢复）。
- 分享：`src/share.rs` 定义 `Sharer` trait（`share(subject, markdown) -> Result<(), ShareError>`，`ShareError::{Unavailable, Failed}`），宿主默认 `UnavailableSharer`；`State::with_sharer` 可注入测试 fake 记录调用/返回错误。分享成功关闭面板（无额外成功提示）；`Unavailable`/`Failed` 关闭并显示 `role=alert`「无法打开系统分享」2 秒；无打开文档时复制/分享 no-op。
- Android `ShareBridge.kt`：`bind/unbind(activity)`、`@JvmStatic shareText(subject, text): String` 返回 `"ok"` / `"unavailable"` / `"failed"`；以 `Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(EXTRA_SUBJECT, subject).putExtra(EXTRA_TEXT, text)` + `activity.startActivity(Intent.createChooser(...))` 打开系统选择器，异常返回 `failed`；无权限/网络/文件；`MainActivity` 生命周期绑定；`src/android.rs` `AndroidSharer` JNI 适配。

### 验证与文档

- 验收：`tests/headless_settings.rs`（12）、`tests/headless_document_actions.rs`（10）经单一 headless seam 覆盖齿轮/隐藏齿轮在预览/编辑/gate 的角色/无障碍/焦点/点击无作用与屏幕过渡、面板/外观（含设置面板与库/预览/编辑整屏画布 canvas token 断言）/字体（含三档 UI chrome 固定断言与增强代码块展开/收起标签缩放）/换行（含仅代码块受影响、表格/引用/diff 不变）/持久化/缺失/非法/空白回退/写失败/全表面强制外观/数学缩放/几何/分享面板/真实剪贴板读回/提示计时/底部 toast 位置与不占布局/阅读模式清除/切换文档清除/特大字号+查找+键盘 360×640 组合布局/fake sharer/错误/无文档 no-op；扩展 `tests/headless_a11y.rs`（P4 设置与分享两主题审计）、`tests/headless_library.rs`（齿轮与新建 390/360 几何）、`tests/headless_theme.rs`（设置/分享/提示 token 与对比度，预览代码面板断言收紧为精确 `role=code`/fill/border + 语言分组包装）。测试只断言可观察 role/名称/可见文本/几何/焦点/真实键盘/剪贴板内容/磁盘字节/PNG；颜色派生自 `StudyPalette`/`StudyTheme`，无硬编码 hex、无内部 key、无私有状态读取或直接编辑器改写。
- 补充协议测试（审计文档列出）：`tests/settings_protocol.rs`（5）覆盖设置字符串默认值/解析/序列化、逐字段回退（含空串与纯空白枚举值解析 `None`、空白存储值回退默认）、`MemorySettings` 共享、设置/分享 wire 结果映射（含未知值安全失败、宿主默认 `UnavailableSharer`）。
- 主题基线：8 张基线均有意重新生成——library 两张新增设置齿轮，preview/blocks/edit-palette 六张新增分享按钮；此外默认 `wrap_code(true)` 使 `light/dark-preview` 内置 rust 围栏长行采用自动折行 + 2 列悬挂缩进，代码续行缩进/排版相对 P3 有意变化（不止顶栏），`light/dark-blocks` 仅 app 自绘增强代码短行、library/edit-palette 无内置代码预览；审计 **234 文字 / 118 边框区域**（每主题 +4 边框区域）。P4 评审修复（底部 toast/阅读模式清除、max-lines 标签缩放、仅代码块换行、共享常量与断言修正）不改变默认基线，8 张 PNG 逐字节不变，计数仍为 234/118；全量 **285** 项测试通过。
- 同步更新 `docs/amarkdown-design.md`、`.scratch/amarkdown/spec.md`、`README.md`、`GLOSSARY.md`（Appearance mode / Document font size / Code block wrapping / Settings store / Share sheet）、`docs/amarkdown-audit.md`、`docs/android-wire-protocol.md`、`docs/android-saf-manual-verification.md`、`tests/snapshots/theme/README.md`；不写 ADR、不改历史 ticket。

## 主题选择（工单 03，已实现）

- **范围（工单 03 交付时快照）**：对应 `docs/amarkdown-theme-instant-preview-design.md` 与 `.scratch/theme-instant-preview/spec.md`；工单 03 先交付主题模型/槽位/选择器，35 套上游主题由工单 04 补齐（见下节「主题选择（工单 04，已实现）」），自定义主题编辑器/JSON 导入导出与 17 套 featured 原生轻量动效留给后续工单 06–09。上游 17 套 featured 主题动效已按原型条件通过结果确认原生轻量范围（Gentle 标题装饰 + 有界 Full 边缘粒子；不承诺 CSS mask/canvas 像素级还原）；完整行内 WYSIWYG 原型 FAIL 后即时预览采用块级即时编辑退路。
- **模型与持久化**：`ThemeCategory { Light, Dark }`、`ThemePreset`、`ThemeSyntaxPalette`、`CustomTheme`（版本化集合 JSON）；工单 03 交付时内置为 `study-light`/`study-dark` 两个书房 preset，工单 04 已扩充为 37 个（含 35 套上游主题）；`AppSettings` 新增 `light_theme`/`dark_theme`（默认书房）、`custom_themes`、`theme_motion`，键为 `theme_light`/`theme_dark`/`custom_themes`/`theme_motion_intensity`/四个 `theme_motion_*` 布尔键；缺失/非法/跨类别/已删除自定义槽逐项回退对应类别书房。`StudyTheme::resolve` 按槽位/有效外观/字号解析同一每帧主题。
- **选择器**：设置面板顶部「主题」入口（`role=button`，帮助文案）；独立书房 `StudySheet` 按浅色/深色分组显示卡片（名称、13 色板缩略、当前槽勾选、`role=radio` + checked）；点击/Return 写入对应类别槽并在当前生效时立即重绘、否则保存供后续生效；关闭/Esc/遮罩仅关闭浮层并归焦入口；390×844 与 360×640 含软键盘 inset 可滚动到达全部卡片。
- **验收（工单 03 收尾快照）**：`tests/headless_theme_picker.rs`（当时 7 项，单一 headless seam）+ `tests/settings_protocol.rs` 新增 5 项补充协议/模型测试 + `tests/headless_a11y.rs` 扩展主题选择浮层明暗审计；工单 03 合并时全量 **337** 项测试通过、8 张书房 golden PNG 逐字节不变（234 文字 / 118 边框区域）。`docs/android-wire-protocol.md`、`docs/android-saf-manual-verification.md`（§11 主题真机 UNVERIFIED 清单）与 `docs/amarkdown-audit.md` §18–§19 已同步；真机 Android SharedPreferences 持久化、键盘/触摸与自定义主题/动效导入仍为 **UNVERIFIED**。

## 主题选择（工单 04，已实现）

- **内置 37 套目录**：`src/theme_builtin.rs` 固定 35 套上游静态主题（浅色 11：`ayu-light`、`catppuccin-latte`、`everforest-light`、`light`(GitBook Teal)、`graphite`、`gruvbox-light`、`pine-ink`(松风明月)、`rose-pine-dawn`、`solarized-light`、`tokyo-night-light`、`ulysses`；深色 24：`violet-diary`(暮紫日记)、`ayu-dark`、`ayu-mirage`、`dark`(Cadmium Dark)、`catppuccin-mocha`、`cyberdream`、`dracula`、`everforest-dark`、`gruvbox-dark`、`horizon-dark`、`kanagawa`、`material-dark`、`monokai-pro`、`nightfox`、`nord`、`one-dark`、`oxocarbon-dark`、`palenight`、`rose-pine`、`rose-pine-moon`、`solarized-dark`、`synthwave-84`、`tokyo-night`、`tokyo-night-storm`），与书房浅/深组成 37 个类别作用域 `ThemePreset`（12 浅 + 25 深，含书房）。显示名称全部集中在 `src/strings.rs`；每类书房第一、其后上游主题按文档顺序、自定义主题在内置之后；35 个上游 ID 与 2 个书房 ID 均在 `custom_themes_from_json` 中保留拒绝覆盖。
- **固定来源与最小修正**：色板/语法色取自 AutumnMark 提交 `ec9524d7129e63b2e72bd43de3f031aa2a4ce85e` 的固定快照（`<id>.theme.css`、`prismjs/<id>.theme.css` 与 `THEMES.md`/`theme.ts` 名称类别）；确定性变量映射、`light`/`pine-ink`/`violet-diary`/`material-dark` 无 prismjs 的 fallback、MIT 归属与 388 项逐主题最小对比度修正全部记录在 `docs/research/upstream-theme-palettes.md`。无主题专属布局/字体/背景/CSS/WebView/网络或新依赖权限；所有主题仍经单一每帧 `StudyTheme` 路径进入全部表面。
- **验收与文档**：全 37 preset 的 13 语义色/17 语法色对比度审计、`StudyTheme::for_preset`/kit/syntax 纯令牌审计（`tests/headless_theme.rs::builtin_presets_resolve_kit_and_syntax_tokens_from_their_palette`）、全 37 主题跨全部表面 + 数学/代码/自定义块 + 无障碍 `all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit`、更新后的 8 项 `tests/headless_theme_picker.rs`（含上游明暗立即/延迟选择、完整 37 卡片顺序/类别/名称/勾选与 390×844/360×640 含键盘 inset 滚动几何、自定义在内置之后与非法/未知/删除回退）与 `tests/settings_protocol.rs::builtin_catalog_has_37_presets_ordered_by_category_and_reserves_all_ids` 通过；全量 **341** 项测试、8 张书房 golden PNG 逐字节不变（234 文字 / 118 边框区域），`tests/headless_a11y.rs` 扩展至 37 卡片名称/可聚焦审计。工单 04 未改 `.scratch` 工单状态；148 张全主题 golden PNG 已由工单 05 提交（见下节）、工单 06 自定义编辑器已实现（见下节）；JSON 导入导出/SAF（07）与主题动效运行时（08/09）仍待后续；真机 Android 视觉/键盘/触摸仍 **UNVERIFIED**。

## 主题快照（工单 05，已实现）

- **全量 golden**：37 个内置 preset × 4 屏（library / preview / edit-palette / blocks）= **148 张 PNG** 提交于 `tests/snapshots/theme/`；8 张书房根文件保持原路径并逐字节不变，140 张上游新增按 `upstream/<category>/<preset-id>/<scene>.png` 组织（浅 11×4=44 + 深 24×4=96）。
- **验收与文档**：`theme_snapshot_baselines_match_png_and_tree` 按各主题类别 `--theme light|dark` 渲染，宿主/headless 专用 `AMARKDOWN_THEME_PRESET` 经公开 `State::set_theme_slot` 选入对应槽位；逐字节比对 148 张、校验精确 PNG 目录树/148 张字节唯一/元素树与渲染像素来自当前 preset 色板，并联合审计 **4,329 文字 / 2,183 边框区域**（每主题 117/59；8 张书房子集仍 234/118）。未改生产 UI/主题默认值，不新增依赖/权限/CSS/WebView；同步 README、设计、QA、审计 §23 与快照 README；真机 Android 视觉仍 **UNVERIFIED**。

## 主题选择（工单 06，已实现）

- **自定义主题入口与管理**：设置「主题」浮层顶部新增可聚焦按钮「从当前主题复制」（帮助文案；复制当前生效主题的高亮槽 preset，继承浅/深类别、palette 与 syntax，默认名按类别唯一生成带「副本」后缀）与「新建空白」（默认当前生效类别，编辑器内用可聚焦 radio「类别：浅色/深色」选择并可切换，切换时重置为该类别书房 base）；自定义卡片追加「编辑主题：{name}」「删除主题：{name}」可聚焦按钮，内置卡片不渲染编辑/删除入口（只能复制）。编辑弹层 `主题编辑器` 为独立 `StudySheet`：名称输入、类别（空白可选/复制与编辑固定显示类别）、`恢复默认`、`取消`、`保存`、关闭按钮与完整滚动；所有 13 个 `StudyPalette` 语义色与 17 个语法高亮色均以带可读名称的 `TextInput` 编辑并以不透明 `#rrggbb` 校验。
- **示例卡与对比度警告**：编辑器固定小型真实示例卡（`role=region` 名称「主题实时示例卡」，含画布/纸卡/边框/标题/正文/次级文字/强调按钮/强调表面/链接/列表/含 17 语法 token 与高亮行的代码块/删除背景示例）随输入即时更新（无效字段暂回退 base 颜色保持可预览）；文字对比度（正文/次级/强调/按钮/代码/语法色按既有审计阈值）与边框（border/paper ≥1.2）不达标时实时显示可读 `role=alert` 警告，保存仍被允许。
- **校验、保存/重命名/删除与回退**：名称校验与库同名规则一致（非空、无首尾空白、无控制字符、≤64 字符，同类别的内置+自定义 preset 按对称 Unicode `Fold` 唯一，编辑排除自身）；颜色必填且严格 `#rrggbb`；任何字段错误均在字段下方行内 `role=alert` 展示并阻止整单保存（无半坏集合）。保存 upsert 版本化 `custom_themes` JSON（不自动改槽位；编辑已选 ID 即时生效；应用仍由点击卡片写槽）；重命名在编辑器名称字段保存并保持 ID；删除先确认（取消/Esc/遮罩归焦删除按钮；确认后焦点落到稳定的「从当前主题复制」按钮），删除已选浅/深槽主题时对应槽回退书房同类别并持久化。写失败保留全部内存集合/槽并显示非阻塞 `role=alert`「设置写入失败，主题已在当前会话中生效。」；原有 `SettingsStore` 键/JSON 不变，新增名称/ID/集合写入辅助供工单 07 复用。
- **验收与未验证项**：`tests/headless_theme_editor.rs`（10 项，单一 headless 应用接缝）覆盖空白/复制、实时示例与恢复默认、全部颜色字段、行内校验与不保存半坏主题、Fold 同类唯一/跨类同名、文字/边框警告仍可保存、编辑/重命名/自名不冲突、删除确认/非选中不影响槽/已选浅深槽回退、跨重启持久化、写失败内存保留与提示、390×844/360×640 含 300/240pt 键盘 inset 滚动到末字段、键盘类别/保存与焦点归还；`tests/headless_a11y.rs::theme_editor_validation_warnings_and_delete_sheets_pass_accessibility_audit_in_both_themes` 明暗审计；`tests/settings_protocol.rs::theme_editor_validation_and_custom_collection_write_rules`（审计列出的补充协议测试）覆盖共享名称/颜色/副本名/集合写入回退。工单 06 收尾时全量 **353** 项离线测试通过（原 341 + 工单 06 新增 12）；148 张主题 golden PNG 逐字节不变（8 张书房根文件 + 140 张上游；全量审计 4,329 文字 / 2,183 边框区域，书房子集仍 234/118；编辑器与选择器新控件不在 4 屏基线场景中）。工单 07 本地 JSON 导入导出/SAF 见下节；工单 08 动效运行时未实现；真机 Android SharedPreferences 持久化、软键盘/IME、TalkBack 与触摸滚动/视觉仍 **UNVERIFIED**。

## 主题文件导入导出（工单 07，已实现）

- **版本化单主题 JSON**：`src/theme_file.rs` 导出/解析精确字段 `schema: "amarkdown-theme"`、`version: 1`、`id`、`name`、`category`（`light`/`dark`）、`palette`（13 语义色）与 `syntax`（17 语法色），全部为不透明 `#rrggbb`；`theme_file_to_json` 产出稳定 pretty JSON 且可无损再导入；`parse_theme_file_bytes` 严格校验 64 KiB 原始字节上限（超限优先于 UTF-8 解码）、UTF-8、JSON 语法（含行列号）、重复（含转义等价键）/未知/缺失字段、类型、schema/version、类别、ID 形状/内置保留、共享名称形状与全部颜色字段，任何错误整体拒绝并由 `ThemeFileError::message()` 输出 `src/strings.rs` 中的具体可读原因。
- **同名副本、稳定/唯一 ID、槽位不变**：`prepare_imported_theme` 复用 `unique_theme_name`（同类别内置+自定义按对称 Unicode Fold 查重）生成「副本」/「副本 N」递增新名称，不覆盖现有；未冲突的合法 ID 保持稳定，与现有自定义 ID 冲突时由 `next_custom_theme_id` 分配下一个 `custom:N`；导入走 `AppSettings::upsert_custom_theme` 仅追加到对应类别集合，不自动切换浅/深槽；设置写失败保留内存集合并显示既有 `THEME_WRITE_FAILED` 非阻塞提示。
- **导出建议文件名**：`suggested_theme_filename` 清洗主题名（控制字符与 `/ \ : * ? " < > |` 替换，折叠空白/修剪首尾点、空格、下划线，截断 48 字符），清洗为空回退 `amarkdown-theme.json`，集合内建议名冲突按顺序加 `-2`/`-3` 后缀；导出使用当前保存的自定义主题颜色，`ACTION_CREATE_DOCUMENT` 仅建议标题，最终文件由用户选择。
- **单一 `ThemeFileIo` 平台缝与 Android SAF**：`ThemeFileIo` 提供 `open`/`save`/`take_open_result`/`take_save_result`（`Cancelled`/`Pending`/`Opened(bytes)`/`Saved`/`Failed`）；host/headless 默认 `UnavailableThemeFileIo`，测试注入 `FakeThemeFileIo`（同步/延迟/取消/错误/保存捕获）；Android Kotlin `SafBridge` 扩展 `openThemeFile`/`takeThemeOpenStatus`/`takeThemeOpenBytes`/`saveThemeFile`/`takeThemeSaveStatus`，使用 `ACTION_OPEN_DOCUMENT`/`ACTION_CREATE_DOCUMENT`（`application/json`，请求码 `REQUEST_THEME_OPEN=0x5242`、`REQUEST_THEME_SAVE=0x5243`，避开 Rune `0x5255..0x5267`），无存储权限；JNI `src/android.rs` 通过 `parse_theme_file_launch`/`parse_theme_open_status`/`parse_theme_save_status` 映射 `wire::theme_file`/`Wire.kt` 字面量（未知码安全失败）；读取上限 `MAX_THEME_FILE_BYTES=64 KiB` 与 Rust 同步，读取失败/过大/取消不改变主题，写入失败对新建文档尽力清理；挂起操作由 `AppSurface` 管理并在关闭选择器/设置/切屏时清除。
- **UI 与提示**：主题选择浮层动作区固定「导入主题」可聚焦按钮（帮助文案），自定义主题卡片动作行追加「导出主题：{name}」；选择浮层固定提示行成功 `role=status`（已导入/已导出主题「name」）、失败 `role=alert`（可读原因）；提示由 `AppSurface` 生命周期清除，打开编辑器/删除确认或开始新操作清理，异步结果仅在选择器仍打开时应用。
- **验收与未验证项**：`tests/headless_theme_files.rs`（7 项，单一 headless 应用接缝）覆盖导入/导出往返与提示生命周期、pending 异步结果轮询、同名递增副本与内置名冲突且不覆盖、非法/缺失/未知/重复/类型/颜色/类别/版本/schema/名称/ID/超大/非法 UTF-8/取消/读取失败整体拒绝、导入写失败内存保留与提示、当前颜色/清洗/默认/唯一建议文件名/导出写失败/取消/编辑后导出、390×844/360×640 含 300/240pt 键盘 inset 几何与键盘 Return/焦点/Esc；`tests/headless_a11y.rs::theme_file_import_export_actions_and_notices_pass_accessibility_audit_in_both_themes` 明暗审计动作与 `status`/`alert` 提示；`tests/theme_file_protocol.rs`（7 项）、`tests/saf_protocol.rs::theme_file_wire_status_codes_map_known_and_unknown_safely`、`tests/wire_protocol.rs` 扩展为审计列出的补充协议/schema/wire 测试。工单 07 收尾时全量 **369** 项离线测试（当时环境 368 项通过；既有 `tests/headless_theme.rs::all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit` 数学沙箱 flake 与基线 `ad10f9a` 同现，见审计 §27；工单 08 收尾时 **383** 项、工单 09 时 **387** 项；当前 **530** 项（工单 01–15 全部完成，见审计 §23–§49；历史：工单 14 初始 424、工单 14 评审修复分支 431、工单 11 初次落地分支 431、工单 11 两轴评审修复后合并树 444、合并树 451、工单 13 评审修复 526、工单 10 时 418、工单 09 时 387 项）），148 张主题 golden PNG 逐字节不变（8 张书房根文件 + 140 张上游；新控件/提示不在 4 屏基线场景中）。真机 Android 文件选择器/新建文档、SAF URI/权限、SharedPreferences 持久化、软键盘/IME、TalkBack 与触摸滚动仍 **UNVERIFIED**；工单 08 动效运行时见下节，后续即时预览已由工单 10/11/14 实现（见后文）。

## 主题动效（工单 08，已实现）

- **范围与上游对齐**：按用户确认的原生轻量范围，工单 08 先在 `theme.rs` 增加 `ThemeFeaturedMotion`/`ThemeOrnament`，仅 `pine-ink`（松风明月）带 featured descriptor，`src/theme_motion.rs` 提供渲染器驱动的 Gentle 标题装饰 + 有界 Full 文档边缘粒子；其余 16 套 featured 主题留给工单 09，非 featured/书房/自定义主题保持静态。上游 CSS mask/clip-path/offset-path/SVG dash/canvas 动效不承诺像素级还原；当前近似项：松枝标题装饰为 1,228 字节自绘 SVG 静态位图（`assets/theme-motion/title-branch.svg`，`include_bytes!`，项目自创无第三方许可来源），动效由 Rune `El::looping`（30 fps `LoopSpec`：7 标题花瓣节拍序列 + 2 雾斑透明度脉冲 + 轨道旋转/光点脉冲；Full 追加 24 边缘粒子 + 4 边缘雾斑）程序化驱动，颜色/透明度全部取自主题 `StudyPalette` 的 `accent`/`accent_surface`/`muted`，不使用 CSS/SVG 动画/canvas/WebView；素材体积 1,228 字节（静态 SVG，无外部资源），首次预览在 UI 线程同步解码后按 ornament 缓存（宿主原型测得约 1 ms；Android 真机耗时 **UNVERIFIED**，已列入手动清单 §15）。
- **控制面**：设置面板新增「主题动效」区：说明行 + 强度 radio「轻柔（Gentle）」「完整（Full）」「关闭（Off）」（无额外帮助文案）+ 四个带帮助文案的 switch「尊重系统减弱动态效果」「输入时暂停动效」「后台时暂停动效」默认开启、「大文件禁用动效」（≥65,536 字节或 ≥30,000 字符）可选默认关闭（2026-12-31 默认调整见审计 §45）；键 `theme_motion_intensity=gentle|full|off` 与 `theme_motion_respect_reduced_motion`/`theme_motion_pause_typing`/`theme_motion_pause_background`/`theme_motion_disable_large_files=true|false`（模型/键/加载回退由工单 03 预置，工单 08 新增 setter/UI/运行时接线），缺失/非法逐字段回退默认（Gentle、三项保护开、大文件禁用关），写失败保留内存选择且无单独提示（与普通设置一致）；未触碰保护键不写回，走既有 `SettingsBridge`/`SettingsStore`，无新权限/依赖/网络。
- **保护与表面**：`plan()` 仅对 featured + 渲染文档表面（预览/阅读；后续即时预览复用）且强度非 Off、大文件保护未触发、系统减弱动效保护未触发时挂载循环；否则 `Static` 仅保留静态装饰。后台/失焦或输入暂停返回 `Frozen`：循环保持精确相位，仅动效子树 `El::time_scale(0.0)`，输入/UI 完全可用；新输入重置 1.5 秒 `Tx::wake_at_key` 截止，到期/关闭保护经 `poll_typing_state` 清除；未处理按键不被消耗（阅读模式 Escape 仍处理），打开/切换/关闭文档清除旧输入暂停；焦点/可见性来自生命周期钩子；库、源码编辑器、设置、主题选择器/缩略图、其他非渲染表面静态；无每帧 app 布局工作（渲染器循环与 `Runtime::wake_at` 调度）。文档字节/字符计数在打开/切换/编辑源变化时缓存一次，不在每帧重新计数。
- **验收、快照与文档**：`tests/headless_theme_motion.rs`（8 项，单一 headless 接缝）覆盖设置 UI/键盘 Return/焦点/无障碍/390×844 与 360×640 及 300/240pt 键盘 inset 几何、预设/逐字段回退/跨重启持久化、强度/静态装饰、四保护（系统减弱动态效果默认静态→关闭保护恢复→重新开启再静态、1.5 秒输入暂停/新输入重置/切换文档清除、失焦/后台、65,536 字节/30,000 字符阈值及以下运行）与书房浅深/非 featured 浅深（匹配外观且断言解析到自身色板）/自定义浅深/非预览静态；`tests/theme_motion_protocol.rs`（5 项）覆盖 64 KiB/30,000 阈值与多字节 UTF-8、文档计数缓存/`clear_document`、`note_input` 重置与 `poll_typing_state` 到期/关闭保护纯状态转移、计划矩阵、仅 featured descriptor、资产 1,228 字节/UTF-8/内嵌常量；`tests/settings_protocol.rs` 覆盖默认/解析/回退与 `theme_motion_setters_persist_each_key_and_keep_memory_on_write_failure` 写失败内存保留；循环运行行为由 headless 测试验证。全量 **383** 项测试通过（工单 08 新增 14 项）；148 张主题 golden PNG 中 146 张逐字节不变，仅松风明月 `preview.png`/`blocks.png` 有意重新生成（静态装饰与动效层；差异主要为装饰区域 y=93..202，`preview.png` 另有内嵌夹具图 y=1225 的 10 个单通道 1 级取整像素，根因与精确像素见快照 README；审计 4,329 文字 / 2,183 边框保持通过）。同步更新 README、`docs/amarkdown-design.md`、本文件、`docs/amarkdown-audit.md` §29、`docs/qa-process.md`、`docs/android-wire-protocol.md`、`docs/android-saf-manual-verification.md` §15、`tests/snapshots/theme/README.md`、`GLOSSARY.md`（Theme motion runtime / Featured theme）与 `docs/amarkdown-theme-instant-preview-design.md`。Android 真机 FPS/内存/生命周期/视觉与其余 16 套 featured 主题（工单 09，已实现，见下节）**UNVERIFIED**。

## 主题目录补齐与 17 套 featured 动效（工单 09，已实现）

- **范围（2026-12-28 用户批准）**：补齐上游其余 15 套 featured 主题（7 浅 + 8 深）并全部接入原生轻量动效；内置目录扩为 **52 preset = 50 上游（18 浅 + 32 深）+ 书房浅/深**。既有 35 套上游主题相对顺序不变：浅色在原 11 套后追加 `begonia-letter`（海棠花笺）、`airmail`（晴空航邮）、`sakura-breeze`（落樱春信）、`moonlit-sakura`（月下樱笺）、`planetary-atlas`（行星图志）、`konoha-dawn`（木叶初晴）、`konoha-scroll`（木叶忍卷）；深色在原 24 套后追加 `night-orbit`（星轨夜航）、`grand-theatre`（鎏金剧场）、`celestial-planet`（赤曜行星）、`spiral-galaxy`（星河旋臂）、`akatsuki-night`（晓夜鸦影）、`spiral-night`（旋臂之夜）、`zodiac-cosmos`（星辰十二宫）、`akatsuki-moon`（晓月写轮）。冻结的 17 套 featured 为既有 `pine-ink`/`violet-diary` + 上述 15 套，全部带 `ThemeFeaturedMotion`；其余 33 套上游、书房、自定义主题保持静态；上游另外 23 套插画/动漫封面主题（valley-rift…haku）明确不纳入、不提取色板。
- **色板来源与偏差**：15 套新主题从同一固定提交 `ec9524d7129e63b2e72bd43de3f031aa2a4ce85e` 的 `<id>.theme.css` 提取 13 语义 + 17 语法色；这些主题无 `--floatBgColor`/`--editorColor50`/`--tableBorderColor` 等静态变量而使用 `--folio-*`，按文档化规则仅追加 `--folio-quote`（paper）、`--folio-soft`（muted）、`--folio-rule`（border）、`--folio-tint`（accent_surface）候选（既有 35 套输出不变）；15 套均无 prismjs 文件，语法色沿用语义 fallback 后 S1 对比度修正。新增 42 项偏差（总计 430 = 388 + 42），逐主题来源/回退与偏差清单见 `docs/research/upstream-theme-palettes.md`；`src/strings.rs` 增 15 个 zh-CN 名称常量；52 个内置 ID 全部保留，自定义集合/主题文件拒绝冒用；所有 52 套通过对比度/令牌/全表面/双视口无障碍审计。
- **17 套轻量动效与自绘素材**：`ThemeOrnament` 扩为 17 个 `#[repr(u8)]` 变体 + `ALL`，`BuiltinSpec.ornament: Option<ThemeOrnament>` 数据驱动（无 17 分支 match）；`src/theme_motion.rs` 用 `ORNAMENT_SVGS: [&[u8]; 17]` 索引 17 个 `assets/theme-motion/` 自绘 SVG（保留既有 `title-branch.svg` 1,228 字节，新增 16 个 1,519–2,275 字节，共 29,916 字节；统一 260×64 viewBox；项目自创无第三方许可/网络依赖；未复制上游 `akatsuki-night.svg`/动漫符号，`night-cloud.svg`/`crescent-moon.svg` 为原创抽象造型）。17 套共用同一 30 fps Rune 渲染器运行时（Gentle：静态装饰 + 2 雾斑 + 轨道/光点 + 7 花瓣；Full 追加 24 边缘粒子 + 4 边缘雾斑；palette 派生色）与三档强度/四保护/静态降级；上游 CSS mask/clip-path/offset-path/SVG dash/canvas/路径形变未还原，逐主题近似/未实现项记录在 `docs/research/theme-motion-prototype.md` 与审计 §30。未新增依赖/CSS/WebView/权限/网络。
- **验收、基线与文档**：`tests/headless_theme_motion.rs` 11 项（新增 17 featured blocks 预览/阅读 + 标准/大/特大字号 + 390×844/360×640 卡片边界（17 资产宿主解码在 `theme_motion_protocol.rs`，有效/无效 SVG 解码回退在 `theme_motion.rs` 单元测试）、33 非 featured/书房/自定义双视口静态、17 featured 三档强度与四保护一致）；`tests/theme_motion_protocol.rs` 5 项更新为冻结 17 清单/33 静态/17 资产字节与唯一性；`tests/settings_protocol.rs`、`tests/theme_file_protocol.rs`、`tests/headless_theme_picker.rs`、`tests/headless_a11y.rs` 等更新 52 目录（19 浅 33 深）与全 52 ID 保留。`tests/snapshots/theme/` 扩为 **208 张 golden PNG**（52×4；8 张书房根文件不变 + 200 张上游；新增 15 套 60 张 + `violet-diary` preview/blocks 2 张有意更新，其余 146 张逐字节不变），联合审计 **6,084 文字 / 3,068 边框区域**（书房子集 234/118）。全量 **387** 项离线测试通过（最终验证见审计 §30）；同步 README、设计文档、spec/工单 15、QA 流程、审计 §30、手动清单 §16、GLOSSARY 与快照 README；真机 52 主题/17 featured 动效性能/解码/字号/IME/TalkBack 仍 **UNVERIFIED**。

## 即时预览基础块级编辑（工单 10，已解决）

- **范围**：按已确认的块级即时编辑退路（完整行内 WYSIWYG 原型 gate FAIL；见 `.scratch/theme-instant-preview/spec.md` 与 `docs/amarkdown-theme-instant-preview-design.md` Q12/Q27）实现基础面：预览页成为默认块级即时预览编辑器；顶层标准 Markdown 块（段落、标题、列表/待办、引用、围栏/缩进代码，以及表格/数学/图片/分割线/HTML 基础扫描与安全降级，含 `$$`/`\[` 显示数学）保持渲染为可点击/可聚焦 `article` 块且无源码标记；点击在块位置打开内联源码卡片，只显示该块 Markdown 源并实时重渲染，其他块保持渲染；非活动块通过 `rune::memo` 按内容/主题/大纲键/数学就绪版本缓存复用（不重复重建、不裁剪，长文档 headless 验证节点身份/子树/相对几何稳定），未知/畸形内容安全降级不丢数据。非活动块文本保持可选中/复制（拖选不打开编辑器，轻点块打开）；跨块引用定义通过整文档渲染上下文解析；活动块被改写成自定义块/多块时干净关闭编辑器不重复或丢失活动槽且源码不损坏。
- **共享编辑与模式**：内联块编辑器经 `src/instant.rs` 的 `TextEdit` 字段模型计算最小差异并调用 `EditingSession::replace_range` 写回唯一共享源码缓冲，无第二文档缓冲；选区/删除/复制粘贴/IME 组合输入/撤销重做（共享历史 + Cmd/Ctrl+Z、Shift+Z、Ctrl+Y 路由；撤销/重做按源码差异映射活动块与选区）由内联字段保留，切换源码/阅读/完成/返回库等转换统一先结束 IME 组合并提交局部编辑；自动保存防抖、失败草稿保留/重试/阻止返回库与换笔记导航与 Source editor 相同；外观与固定主题槽切换保留活动块、焦点、内联文本与未保存草稿。预览顶栏 `返回 / 源码 / 阅读 / 查找 / 大纲 / 主题 / 分享`：源码进入原整页 Source editor 并保留活动块选区或块偏移，返回即时预览滚动同一块（首尾越界回退首/末块）；完成归还焦点到恢复的渲染块；阅读模式只读并隐藏编辑入口；新建笔记打开默认即时预览并聚焦空块；回到库/换笔记/删除当前文档清除活动块状态。
- **后续边界**：tabs/fold/增强代码块在工单 10 保持既有渲染与交互而不做内联编辑（整块「源码」入口见工单 14，已解决（两轴评审修复完成，见下节））；工单 11（Enter/Backspace 结构编辑、Markdown 快捷前缀、格式工具栏/斜杠操作活动块）已解决（两轴评审修复完成，见后文）；工单 12（表格/数学/图片/TOC 核心块深度）已解决（两轴评审修复完成；不改 Markdown 解析器，非活动渲染沿用现有 Markdown/math/图片路径，208 张 golden 逐字节不变，见审计 §47）；工单 13（即时预览查找替换）与工单 15（最终整合/全量基线刷新）已解决（工单 13 见审计 §48；工单 15 最终整合核验 208 张 golden 不变并新增 4 项跨切片回归，见审计 §49）。不引入隐藏行内标记、跨块字符光标或完整 WYSIWYG 语义。
- **验证与基线**：`tests/headless_instant_preview.rs` 19 项（含未换行代码块点按 vs 横向滑动并断言横向滚动、长文档非活动块子树/节点/几何稳定、真实主题槽切换、共享撤销跨块偏移、自定义块边界、待提交 IME 模式切换、跨块引用定义、非活动块文本选择/复制）+ `src/instant.rs` 12 项单元测试，单一 headless seam 仅断言可观察 role/名称/可见文本/几何/焦点/键盘/剪贴板/真实磁盘字节/PNG；更新 `headless_preview`/`headless_editor`/`headless_tabs`/`headless_document_actions`/`headless_theme`/`headless_library_actions`/`tests/common` 等以匹配默认即时预览、顶栏顺序与块包装；全量当时 **418** 项测试（工单 09 时 387 项；合并树当时 451 项见下三节工单 11/14 记录（工单 14 初始 424、工单 14 评审修复分支 431、工单 11 初次落地分支 431、工单 11 评审修复后合并树 444、合并树 451）；当前 530 项见审计 §49）。208 张主题 golden 中 104 张（52 `preview` + 52 `blocks`：4 张书房根文件 + 100 张上游）因移除「编辑」FAB 文字、顶栏新增「源码」按钮与可点击标准块包装/留白有意重新生成，其余 104 张（52 `library` + 52 `edit-palette`：4 张书房根文件 + 100 张上游）逐字节不变；联合审计保持 **5,980 文字 / 3,172 边框区域**（每主题 115/61，书房 230/122；工单 09 历史 6,084/3,068、234/118），见 `docs/amarkdown-audit.md` §31 与 `tests/snapshots/theme/README.md`。
- **文档与真机**：同步 README、`docs/amarkdown-design.md`、本文、`docs/amarkdown-theme-instant-preview-design.md`、`docs/qa-process.md`、`docs/amarkdown-audit.md` §31、`docs/android-saf-manual-verification.md` §17、`GLOSSARY.md`（Active block / Inline block editor）与快照 README；两轴评审报告归档 `.scratch/theme-instant-preview/reviews/10-{standards,spec}.md`；不写 ADR、不改写历史工单。Android 真机触摸/软键盘/IME 组合输入/主题切换/长文档性能全部 **UNVERIFIED**（§17）。

## 即时预览自定义块整块源码入口（工单 14，已解决）

- **范围**：块级即时预览中 tabs（`<!-- tabs -->`）、fold（`<!-- fold -->` / `<!-- fold open -->`）与增强代码块保持上游语法的渲染与交互（标签切换、折叠展开、`max-lines` 展开/收起、代码语法高亮/选中/横向滚动、主题令牌与文档字号缩放），并为每块显示紧凑可聚焦的「源码」按钮，无障碍名称按块区分（`源码：{kind} {ordinal}`，如内容标签/折叠块/代码块）；点击进入现有整页 Source editor，选中并滚动显示该自定义块精确源码范围（块首焦点，排除闭合行末尾换行），不打开标准块内联编辑器。首版不做自定义块内部嵌套行内编辑；点击块正文仍只执行既有 tabs/fold/code 交互；阅读模式隐藏「源码」按钮而保留只读自定义块渲染（无标题增强代码块在无「源码」按钮时保持原有左对齐语言标签布局）。
- **架构**：`Block` 由 `BlockView` 既有解析器记录精确 `range`（不复制解析逻辑），`src/instant.rs` 记录自定义块返回状态（自定义块范围、进入时源码快照、先前活动标准块范围/选区），复用 `SourceChange::map_offset`/`editable_blocks`/`block_at_offset` 在 Source 编辑后映射回当前自定义块与活动块；`State::enter_custom_block_source` 先提交未决 IME/局部编辑，再按自定义块 id+类型从提交后的块视图重解析当前精确范围（防 blur/focus 提前提交导致陈旧偏移；若该块已不存在则保持即时预览不变），再 `EditingSession::set_selection(range.end, range.start)` 选中整块并聚焦 `source-editor`（`reveal_caret_on_focus` 滚动块首）；返回经 `show_preview_action`/`restore_instant_position` 滚动到当前/最近自定义块根元素并聚焦其「源码」按钮（原自定义块被删除/移动时确定性回退到最近剩余自定义块；活动块存在时按 `block_at_offset` 重开包含/最近可编辑标准块并聚焦 `block-editor`，活动块被删除时仍确定性重开最近剩余块；无自定义块时回退普通源码位置定位）；失败保存草稿保留/重试/阻止导航规则不变；源码仍唯一由 `EditingSession` 拥有，无第二缓冲、无 new deps/权限/Kotlin/wire 改动。
- **验证与基线**：`tests/headless_instant_preview.rs` 扩为 **29** 项（工单 14 新增 6 项 + 评审修复新增 4 项：未决 IME 点击映射、删除/移动自定义块回退、活动块删除回退、键盘 inset/安全区按钮与 Source 光标几何；单一 headless 接缝，仅断言 role/名称/可见文本/几何/焦点/键盘/编辑选区与光标/真实磁盘字节/无障碍审计），覆盖三块交互与互异「源码」名称、精确源码范围进入/无内联编辑、45 节长文档源码滚动与返回同块、活动块草稿跨 Source 偏移映射保留、失败保存草稿/阻止导航/重试及返回聚焦、Tab/Enter/Space/焦点归还、明暗双主题 a11y、390×844/360×640 × 标准/特大字号几何；`tests/headless_code_blocks.rs` 更新以容纳「源码」按钮并新增有/无标题头部预览/阅读对齐测试（17 项）；`src/blocks.rs` 新增 2 项范围单元测试（CRLF/BOM/EOF/空行/缩进/相邻/嵌套，共 9 项）；`headless_tabs`/`headless_fold`/`headless_code_blocks`/`headless_a11y` 全部通过。208 张主题 golden 仅有意刷新 **52 张 `blocks.png`**（2 张书房根文件 + 50 张上游），其余 **156 张**（52 preview + 52 library + 52 edit-palette：2 张书房根文件 + 50 张上游各场景）逐字节不变；联合审计更新为 **6,136 文字 / 3,172 边框区域**（每主题 118/61，blocks 22/10；书房子集 236/122；工单 10 历史 5,980/3,172、230/122 保留）；精确像素分带与次级重排见快照 README；工单 14 评审修复分支 **431** 项（初始 424、工单 10 历史 418）；合并树静态 **451** 项；详见 `docs/amarkdown-audit.md` §32 与 `tests/snapshots/theme/README.md`。
- **文档与真机**：同步 README、`docs/amarkdown-design.md`、本文、`docs/amarkdown-theme-instant-preview-design.md`、`docs/qa-process.md`、`docs/amarkdown-audit.md` §32、`docs/android-saf-manual-verification.md` §18、`GLOSSARY.md`（Instant preview editor / Custom block source entry）与快照 README；两轴评审报告归档 `.scratch/theme-instant-preview/reviews/14-{standards,spec}.md`；工单 14 状态 `resolved`（初始实现合并于 `8b5ce90`，评审修复在 `fix/14-review` 分支，未推送；已合并到本地 `merge/14-fix` 分支）；Android 真机触摸「源码」按钮/块交互、Source 滚动选区光标、返回焦归与草稿、软键盘/IME、长文档性能与 TalkBack 全部 **UNVERIFIED**（§18）。

## 即时预览结构操作与写作工具（工单 11，已解决）

- **结构编辑**：活动块内单次 Enter 在普通段落插入软换行（不拆块），空行/连续两次 Enter 才拆成新段落块；列表/有序/待办行尾 Enter 继续下一项（保留 `*`/`+`/`-` 与有序任务标记，有序递增、待办重置为未勾选；列表/任务前缀语法与 `src/blocks.rs` 共享单一解析）；空列表项 Enter 删除前缀并留下空行退出列表，随后输入形成新段落；Markdown 快捷前缀 `# `、`- `、`> `、``` 等直接输入实时改写块类型；Backspace 在行首完整块前缀（列表/任务/有序必须含尾部空白）后移除整段标记并保留缩进。围栏/缩进代码、数学、HTML 等字面块内 Enter 保持普通换行、Backspace 只删单字符（仅围栏开/闭行保留围栏前缀移除）；CRLF 文档的结构插入保持 `\r\n`。`InstantPreview::reconcile_active` 拆分/合并重定位到光标所在标准块、活动块变为自定义/未知块时干净关闭并恢复渲染；自定义块斜杠命令即使插入点后仍有尾随文本也关闭内联编辑器并保留尾随文本；共享撤销/重做覆盖结构变更（含空白待续段与新块重定位）。
- **格式工具栏**：即时预览活动块卡内嵌与 Source editor 相同的 11 项 `role=toolbar` 选择格式工具栏（同一 `format::ALL_ACTIONS`/`strings::FORMAT_*`/`format::apply` 语义），操作活动块源码选区/插入点并实时重渲染；写回共享 `EditingSession`，支持键盘 Return 激活、撤销/重做、自动保存与失败草稿/重试/阻止导航；应用格式前先结束未提交 IME 组合并提交局部编辑。Source editor 工具栏行为不变。
- **斜杠面板**：活动块输入 `/` 或点右下角 `/` 按钮在即时预览打开相同的 248pt 分组滚动 12 项面板（heading/separator/键盘/触摸/滚动/Esc 焦点沿用既有模式）；8 项标准 Markdown 模板写入活动块选区/插入点或形成新块并实时渲染（先提交 pending IME，CRLF 文档保持 CRLF）；3 项上游自定义块命令生成渲染后的 tabs/fold/增强代码块并关闭内联编辑（尾随文本保留）；「嵌入图片」经同一 `ImageSession`/`ImagePicker` 写入活动块源码（含异步编码、剪贴板粘贴、取消/失败保留文档与 `role=alert` 错误横幅）；全部进入共享撤销与自动保存。
- **验收与文档**：`tests/headless_instant_writing.rs` 15 项（单一 headless 接缝）覆盖结构/Enter/Backspace/前缀、11 项格式动作、12 项斜杠命令（含图片与自定义块）、撤销/重做（含格式动作本身）、写失败草稿/阻止导航/重试、pending IME 格式/斜杠、围栏/缩进代码字面保护、无序/有序/任务空项退出新段、`*`/有序任务续项、CRLF、自定义块尾随文本、图片失败/粘贴、隐藏工具断言、a11y/焦点/键盘、390×844/360×640 + 260/240pt 键盘 inset 几何与长文档；`src/instant.rs` 单元测试增至 16 项、`src/blocks.rs` 单元测试增至 8 项（共享前缀语法）。工单 11 初次落地分支为 **431** 项测试（10 集成 + 3 单元）；两轴评审修复新增 5 集成 + 2 单元，当时合并树 **444** 项（424 + 13 + 7；当前 530 项见审计 §49）。208 张主题 golden PNG 未改（活动态工具栏/斜杠按钮不在默认静态场景），逐字节复验通过，当时联合审计 **6,136 文字 / 3,172 边框**（书房 236/122；分支快照 5,980/3,172、230/122；当前 6,136/3,432、236/132 见审计 §47–§49）；详见 `docs/amarkdown-audit.md` §33 与 `docs/android-saf-manual-verification.md` §19；评审报告归档 `.scratch/theme-instant-preview/reviews/11-{standards,spec}.md`，工单 11 已解决；真机触摸/IME/键盘/性能/TalkBack 仍 **UNVERIFIED**。不新增依赖/权限/wire/Kotlin/Golden 变化。

## 多目录浏览（已实现；真机项 UNVERIFIED）

- **范围与模型**：在既有单笔记根库上支持多个持久化 SAF 目录，一个活动目录驱动库树/搜索/CRUD；Host `LocalDir` 保持单根不可移除。`RootInfo`、`RootBackend`/`SafTransport` 新方法（`roots`/`roots_revision`/`select_root`/`remove_root`，带默认实现）与 `NotesRoot`/`LibrarySession` revision 驱动同步；`LibraryOutcome` 增加 `root_changed`/`authorization_changed`，活动根变化清空旧文档与搜索/展开/错误。
- **交互与 Android**：路径胶囊变为可聚焦按钮打开书房 `StudySheet`「目录」，设置面板顶部与「主题」并排「目录」入口；管理器列出根/当前标记/切换/移除/添加目录与「仅移除授权，不删除文件」说明；移除不删文件，活动根移除切到剩余根或回门禁，失效活动根可在门禁经管理器切换。`SafBridge.kt` 持久化 `roots_json`/`active_root_uri`/`roots_revision` 并迁移旧 `tree_uri`，`COLUMN_DISPLAY_NAME` 解析名称，新增 `rootsJson`/`rootsRevision`/`selectRoot`/`removeRoot` JNI 方法并清缓存/可达性、尽力释放持久化 URI 权限；无新权限/依赖/网络。
- **验收与文档**：`tests/headless_directories.rs`（7 项，单一 headless seam）、`tests/saf_protocol.rs` +2、`tests/wire_protocol.rs` +1；分支全量 **482** 项测试（base 472 + 10；合并后当前 **496**），208 张 golden PNG 逐字节不变；同步 `docs/amarkdown-design.md`、`.scratch/amarkdown/spec.md`、`README.md`、`GLOSSARY.md`（Directory manager / Authorized root）、`docs/amarkdown-audit.md` §42、`docs/android-wire-protocol.md` 与 `docs/android-saf-manual-verification.md` §21；真机添加/切换/移除、持久化、旧版迁移、失效活动根与 TalkBack 全部 **UNVERIFIED**。

## 2026-12-30 上游同步评估（AutumnMark develop / v0.33.6）

- **上游快照**：`Autumn-one/autumnmark` 默认开发分支 `develop` @ `3719886266d8f73ad2f3a86a9cfccc5af313ab6c`（2026-12-29；`package.json` 0.33.7 开发版，最新发布 v0.33.6 2026-12-29）。相对上次对照（v0.32.16 附近），上游在 v0.33.0–v0.33.6 主要更新了在线主题体系、Liquid Glass 主题、13 套内置 featured 的插画/封面/手势/音频、PowerPoint 导出、长文档/标签页/查找性能、紧凑图片编解码与输入法下工具栏稳定等。
- **明确排除（延续已确认约束：离线、无新网络/存储权限、Android + Rune 原生、书房视觉、不纳入版权角色素材/桌面专属能力）**：
  - 在线主题（GitHub Stars 登录、7 天离线限制、插件沙箱、在线下载/更新/捐赠规则）与 PicList HTTP 图片上传：与离线/无网络权限冲突，维持本地 JSON 导入导出与本地图片嵌入。
  - Liquid Glass 的实时窗口折射/系统毛玻璃/Windows 11 标题栏材质、Windows/Linux 菜单/系统窗口行为、桌面多标签页/拆分预览/启动恢复：桌面专属且 Rune 无 backdrop blur/refraction，维持既有 17 featured 原生轻量动效与静态色板范围。
  - 动漫/角色主题、章节封面、插画分隔线/表格/内容选项卡/TOC 图案、主题音频、指针手势交互、在线精选主题故事：版权/音频/指针范围外；继续仅使用自绘抽象 SVG ornament。
  - PowerPoint/HTML/PDF 导出增强（LaTeX/图片/主题底色）：本应用暂不提供导出（既有延后项）。
  - `am3:` 紧凑图片更快 WASM codec、本地图片拖拽缩放/相对路径：既有延后项，维持单文件 JPEG data URL 主路径。
  - 桌面标签页复用、按下切换、管理器缓存、分拆预览直接勾选任务等：无对应桌面 UI/范围外。
- **未来候选（本轮不实现；工单 12/13/15 均已完成，以下仍待用户选择后单独立项）**：
  1. **上标/下标格式按钮**：上游 v0.33.0 在格式工具栏新增 sup/sub，插入 HTML `<sup>`/`<sub>`；当前 Rune Markdown 默认把 raw HTML 按文本丢弃/显示（`html_as_text` 未开启），直接插入会暴露标签，需先定义 AMarkdown 原生兼容语法或等 Rune 支持。
  2. **输入法组字期间工具栏稳定**：v0.33.2 修复 WYSIWYG/源码/分栏格式工具栏在 IME 组字/确认时的稳定；与本项目工单 11「格式/斜杠前完成 IME 组合」方向一致，可在后续补 Source editor 静态工具栏的 IME 回归测试。
  3. **Liquid Glass 离线浅/深预设**：可作为静态色板近似（不含折射/模糊）评估加入主题目录，但那将把 52 preset 扩为 54 + 8 张 golden，需要单独确认与偏差/对比度审计。
  4. **长文档/查找性能**（共享解析/查找缓存、分页、只读缓存）：本应用已有虚拟行与长文档预算测试，暂不引入桌面分页架构。
- **结论**：本轮只完成 Rune 依赖升级到 `0fd8df2c22868b647138cae634ff9f9911ac6344`（官方 Rune skill 纳入工作流）与 208 张 golden 重栅格化（审计 §34）；不改变上游对齐范围或新增上游特性。

## 全量主题 × 即时预览整合（工单 15，已解决）

- **最终整合收尾（2026-12-31）**：主题切片（工单 01–09）与即时预览切片（工单 10–14）完成整合；未改动生产源码、依赖、权限、Kotlin/wire 或资产。上游对齐范围不变：在线主题/CSS/AI 工坊、插画/动漫主题、上游 CSS mask/clip-path/offset-path/SVG dash/canvas 像素级动效、桌面专属能力与导出仍为范围外/近似。208 张主题 golden PNG 与工单 13 评审修复基线逐字节一致（总大小 18,116,278 字节，单张 42,317–137,720 字节；6,136 文字 / 3,432 边框，书房 236/132），新增 4 项跨切片单一 headless 接缝整合回归（`tests/headless_theme_instant_integration.rs` 3 项 + `tests/headless_directories.rs` 1 项），当前静态测试 **530** 项；验收映射与完整门禁结果见 `docs/amarkdown-audit.md` §49。Android 真机项、CI 工作流与 cargo-mutants 真实分数仍 **UNVERIFIED**（`docs/android-saf-manual-verification.md` §25）。
