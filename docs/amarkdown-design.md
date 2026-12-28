# AMarkdown 设计文档

> 一个 Android 上的 Markdown 编辑器与查看器。架构基线：**Rust + Rune**。产品参考：[AutumnMark](https://github.com/Autumn-one/autumnmark)（桌面端 Markdown 编辑器，MarkText 血统）。Rune 为 [anomalyco/rune](https://github.com/anomalyco/rune)。

## Summary

AMarkdown 是一个 Android Markdown 编辑器与查看器，用 **Rust** 编写、以 **Rune**（anomalyco/rune，原生 GPU 渲染的 Rust UI 框架，支持 Android/iOS/Web/桌面，可 headless 渲染供 agent 验证）作为 UI 层。产品功能参考 AutumnMark 的核心理念：**单文件**嵌入图片（一张笔记 = 一个可移动的 `.md` 文件）、**扩展语法优雅降级**。核心是平台无关的 **解析/渲染层**：用 Rune kit 的 **内置 Markdown 组件**（CommonMark + GFM 表格 + 80 语言语法高亮 + 17 种图表 + 原生 math）做基座。扩展语法采用上游 AutumnMark 语法（详见 `docs/amarkdown-upstream-alignment.md`）：内容标签与折叠块用独占行的 HTML 注释定界（`<!-- tabs -->` / `<!-- fold -->`，其它编辑器只隐藏注释、正文仍可读），增强代码块用 **info-string fence**（`title=`、`{行号/区间}`、`max-lines=N|none`），数学公式走 Rune 原生 `math` feature（`$…$`、`$$…$$`、`\(...\)`、`\[...\]` 与 `math`/`latex` 围栏）。预览把标准 Markdown 片段交给内建组件、把自定义块隔离为 app 自有的 Rune 元素。编辑体验为 **TextArea 源码编辑 + 实时渲染预览切换**，并带常驻的 11 项选择格式工具栏、可纵向滚动的两组 12 项斜杠命令面板、预览阅读模式，以及递归文件夹树、库内实时搜索与笔记/文件夹的新建、重命名和递归删除（当前打开文档随重命名/删除同步）；文件层走 **SAF（Storage Access Framework）**，由薄 Kotlin shell 持有树 URI、经 **JNI** 把字节交给 Rust。自动保存（防抖 + 后台落盘）、斜杠命令面板、默认跟随系统且可在设置面板强制浅色/深色的外观模式、文档字体大小与代码块换行设置、复制/分享 Markdown、默认 zh-CN 界面；CI 用 **headless 渲染**逐文档类型验证。

## Visual direction

**选定样式：变体 C「书房」**（依据 `prototypes/ui/index.html` 的 `?variant=C`，2026-12-24 由用户选定；变体 A「纸页」、B「工坊」落选，保留在同一文件备查）。

- **整体气质**：编辑/书馆感，浅鼠尾草灰画布 + 白色纸面卡片，单一深绿强调色，大号粗体标题（30px / 800），内容信息层级以「主色胶囊 + 卡片」组织。
- **文档视图（预览）**：悬浮圆形顶栏按钮（返回、阅读、大纲、分享）；标题下方一行元信息 = 分类胶囊「旅行」+ 副信息（路径、大小、`N 字`）+ 自动保存状态；内容标签页（可带前言 Markdown）渲染为横向可滚动胶囊条（选中 = 主色填充），下方一张白色细边框圆角卡；折叠块是带图标方块的白色圆角卡（点击展开，`fold open` 默认展开）；独立 `[TOC]` 段落渲染为可点击缩进的大纲列表；图片满宽 20px 圆角；代码块是深墨绿面板，头部为文件名 + `rust` 小标签，高亮行整行底色，`max-lines` 超限时底部有「展开/收起」切换。大纲按钮打开书房纸面浮层（半透明墨色遮罩 + 顶栏统计摘要 字数/字符数（含空白）/字符数（不含空白）/段落数 + 按级别缩进的标题列表，点标题跳预览滚动或编辑光标；与其它书房浮层一致按安全区与软键盘 inset 留白，高度在可用空间内收缩）。预览顶栏「阅读」进入无顶栏/元信息/编辑 FAB 的阅读模式（进入时收起已有大纲浮层），保留卡片内容与链接/待办/图片交互，右下浮动「退出阅读」按钮或 Esc 退出。
- **编辑 ↔ 预览**：右下角主色 FAB，带图标+文字（预览页显示「编辑」+ 铅笔；编辑页显示「预览」+ 眼睛）；编辑页顶栏为返回、文档信息、「查找」「大纲」「分享」圆钮；顶栏下常驻横向滚动 11 项选择格式工具栏（加粗、斜体、删除线、行内代码、行内公式、链接、标题、引用块、项目符号、编号列表、待办列表），按选区包裹/去一层标记或逐行加/去块前缀并保留行首缩进；编辑页源码放在带 `/` 提示条的白色圆角卡片里；「查找」在顶栏下方展开内联查找替换面板（查询框 + 当前/总数或「无匹配」+ 上一个/下一个/`Aa`/关闭，第二行替换框 + 替换/全部替换），点关闭或 Esc 回焦编辑器。
- **斜杠面板**：编辑页时 FAB 左侧另有一个圆形 `/` 按钮；面板从 FAB 上方（右下）弹出 248px 宽的圆角气泡菜单，纵向可滚动，两组共十二项（「上游块」四项：内容标签/折叠块/增强代码块/嵌入图片；「标准 Markdown」八项：无序/有序/任务列表、引用、表格、分割线、数学公式、Mermaid 图表），组标题为 heading、组间为 separator 分隔线，每项 = 图标方块 + 名称 + 右侧真实 Markdown/上游语法提示（`tabs` / `fold` / `rust` / `image`；`- ` / `1. ` / `- [ ] ` / `> ` / `| --- |` / `---` / `$$` / `mermaid`），点空白处或 Esc 关闭。
- **文件浏览器**：全屏「我的笔记」页，顶栏大标题「我的笔记」右侧为圆形「设置」齿轮钮（在「新建」左侧）与主色圆钮「新建」，路径胶囊「设备 · 我的笔记」+ 自动保存状态行，其下为搜索栏（搜索图标 + 占位「搜索笔记」，非空时尾部「清除搜索」）；递归文件夹树的文件夹行保留书房白色细边框圆角卡语言（展开/收起圆钮、文件夹图标 + heading、直接 `N 个文件` 计数、行尾 `⋯` 操作钮），按深度每层缩进 16pt，根目录组始终最后；空文件夹显示「这个文件夹还没有笔记」，读取失败显示行内错误 + 「重试」；笔记卡为白色细边框圆角卡（图标方块、文件名、大小/日期等元信息、行尾 `⋯` 操作钮），当前文件卡片用主色边框 + 主色勾选圆点标记；搜索结果为扁平笔记卡（元信息含相对文件夹路径）；菜单与表单/删除确认使用书房纸面 `Dialog` 浮层（遮罩/Esc/取消关闭并归还焦点）。
- **色板（明 / 暗）**：画布 `#edf0eb` / `#0c120f`，纸面 `#fbfcf9` / `#111914`，正文 `#14201b` / `#e9f1eb`，次要 `#69766f` / `#93a49b`，边线 `#dde4dc` / `#22312a`，强调色 `#0e6b4f` / `#45c092`，强调底 `#e1eee7` / `#173329`，代码底 `#10231c` / `#0a100d`，高亮行 `#1c3d30` / `#17362b`。
- **字体与形状**：系统无衬线正文（15px / 1.78）；等宽字体用于源码与代码块；圆角 14–20px 与全圆胶囊；图标为 1.8px 线宽矢量；阴影仅用于 FAB、弹出层与抽屉（Elevation 级）。文档字号三档「标准 / 大 / 特大」（1.0 / 1.15 / 1.30）只缩放预览文档内容（含增强代码块「展开/收起」切换文字）与源码编辑器文字，顶栏/按钮/卡片/对话框/状态等 UI chrome 保持固定；预览代码块默认自动换行，关闭时仅代码块在卡片内横向滚动而不撑宽（表格/引用/diff 布局不变）。
- **设置与分享**：文件库顶栏「设置」齿轮（在「新建」左侧、常驻基础层但仅库页可见可交互）打开纵向可滚动的书房纸面 `Dialog`「设置」：外观（`role=radio` 跟随系统 / 浅色 / 深色，默认跟随系统）、文档字体（`role=radio` 标准 / 大 / 特大）、换行（`role=switch` 代码块自动换行，默认开）；选择立即应用并持久化，无需保存按钮，面板自身与所有界面即时随有效外观切换；关闭/Esc/遮罩归焦齿轮。预览与编辑顶栏的「分享」圆钮打开纸面 `Dialog`「分享文档」：当前文件名（截断）+「复制 Markdown」「分享 Markdown」「取消」；复制用真实系统剪贴板 `Tx::copy_then` 取当前最新内存源码并显示 2 秒左下底部锚定非阻断 toast「已复制 Markdown」/失败「无法复制 Markdown」（不占布局高度，避开卡片/输入区与右下按钮，进入阅读模式清除且不恢复）；分享经平台分享接缝打开系统选择器，失败显示 2 秒 `role=alert`「无法打开系统分享」；取消/Esc/遮罩归焦触发钮。
- **应用图标**：书房主题自适应图标（`res/mipmap-anydpi-v26/ic_launcher.xml`，背景 `#0e6b4f`、前景 `res/drawable/ic_launcher_foreground.png`）：中央纸面 `#fbfcf9` + 右上折角 `#dcebe3`，纸面上是衬线粗体 `M`（`#14201b`）+ 主色向下箭头（`#0e6b4f`）+ 两条 sage 书写线；`res/mipmap-xxxhdpi/ic_launcher.png` 为超采样导出的传统 PNG。全部平色、无渐变，与书房色板一致。
- **Rune 可行性**：只用纯色填充、1px 边框、圆角、文字、矢量图标、轻投影、半透明遮罩与按压态；无渐变、毛玻璃、滤镜、仅 hover 效果或 Web 字体。
- **被否方向**：A「纸页」= 暖纸页 + 衬线正文 + 底部居中分段切换 + 底部弹层斜杠面板；B「工坊」= 紧凑面包屑顶栏 + 下划线标签页 + 可搜索命令面板（Dialog）+ 左侧抽屉文件树 + 底部常驻命令条。

## Terms

- **Rune** — Anomalyco 的原生 GPU 渲染 Rust UI 框架（anomalyco/rune），目标 Android/iOS/Web/桌面。应用的 UI 层。*避免*：rune 脚本语言、rume、Rune Lang。
- **single-file** — 一张 markdown 笔记把图片嵌入自身，整份笔记是一个可移植文件（AutumnMark 的核心承诺）。*避免*：分离资源、多文件笔记。
- **graceful degradation** — 扩展语法建立在标准 markdown 构造上，任何其它编辑器都能完整渲染该文件。*避免*：专有语法、破坏性语法。
- **SAF** — Android Storage Access Framework：用户授权打开一个文件夹并读写其文件，无需原始路径。*避免*：原始文件路径、内部存储。
- **WYSIWYG** — 所见即所得：直接编辑渲染后的 markdown，而非源码面板。*避免*：源码编辑、纯文本编辑。
- **built-in Markdown** — Rune kit 的 `Markdown` 组件：渲染 CommonMark + GFM 表格、80 语言语法高亮、17 种图表、`MissingImage` 兜底；启用 `math` feature 后同时渲染 `$…$`、`$$…$$`、`\(...\)`、`\[...\]` 与 `math`/`latex` 围栏。*避免*：自写渲染器。
- **slash command** — 在编辑器中输入 `/` 打开的面板，用于插入一个块或扩展语法（AutumnMark 的 `/tabs`、`/fold`）。*避免*：仅工具栏、仅菜单。
- **autosave** — 编辑自动写回源文件（防抖，并在应用退后台时），无保存按钮。*避免*：手动保存、保存按钮。
- **SAF bridge** — 一个持有 SAF 树 URI 的薄 Kotlin shell，经 JNI 把文件字节交给 Rust，让 Android 类型不进入核心。*避免*：核心里的原始路径、核心里的 Android 类型。
- **info-string fence** — 信息字符串选择特殊渲染的围栏块，例如 ```diff、图表围栏或增强代码块（`lang title="…" {行号} max-lines=N`）；内置 Markdown 已用它实现 diff 围栏、图表与 `math`/`latex` 围栏。*避免*：用围栏实现内容标签/折叠块（P0 起它们改用上游 HTML 注释定界）。
- **comment-delimited block** — 上游 AutumnMark 的内容标签/折叠块语法：独占行 `<!-- tabs -->` / `<!-- /tabs -->`、`<!-- fold -->` 或 `<!-- fold open -->` / `<!-- /fold -->`；其它 Markdown 编辑器把它们当普通 HTML 注释隐藏，标题与正文仍可读。*避免*：用自写围栏把 tabs/fold 包起来。
- **document outline** — 当前打开文档按源顺序排列的顶层 Markdown 标题，每项带级别、纯文本显示文字、源码字节位置与内容派生的稳定预览锚点键；由预览/编辑顶栏「大纲」浮层与 table of contents block 共享。*避免*：TOC、标题列表、outline cache。
- **table of contents block** — 顶层独占段落 `[TOC]`（trim 后区分大小写）；预览渲染为按标题级别真正嵌套的 `list`/`listitem` 可点击大纲列表（跳级挂到最近更浅标题下），编辑源码保留字面量，位于代码/引用/列表/自定义块或非独立段落时保持普通文本。*避免*：自动目录、页首固定插槽、TOC widget。
- **find session** — 编辑页查找替换的进行中状态：查询/替换 `TextEdit` 缓冲区、大小写模式、字面量匹配与当前索引、面板开合；同文档切预览/编辑保留，换笔记或返回库重置。*避免*：search box、find controller、replace state。
- **find & replace** — 编辑页内联面板：字面量、非重叠、默认 Unicode 全文法大小写折叠（Rune kit `search::Fold`，覆盖 ß/ẞ→ss、İ→i、希腊 sigma 变体、重音与全角；中文精确）不区分大小写匹配，`Aa` 切到严格区分大小写，循环上一个/下一个、替换当前/全部替换（经 `EditingSession` 自动保存链路）。*避免*：预览内搜索、正则/全词匹配。
- **document statistics** — 由源码纯计算的 字数（每个 CJK 字与每段非 CJK 字母/数字连续串各计 1）、字符数（含/不含空白）、段落数（空行分隔的连续非空行块）；显示在大纲浮层顶部与预览元信息 ` · N 字`。*避免*：后台缓存统计、word counter、stats cache。
- **library folder tree** — 笔记根下的递归文件夹与笔记树，带每文件夹展开/已加载/错误状态；顶级文件夹默认展开并预先加载一层，更深层按需加载并缓存。*避免*：文件树视图、文件夹缓存、嵌套 listing。
- **library search** — 库内含 `/` 相对路径的实时过滤（Unicode 全文大小写折叠，中文精确），递归加载未加载文件夹；空/空白查询恢复展开树与先前展开状态。*避免*：全局搜索、搜索索引、find controller。
- **library session** — 笔记根授权 + 递归库树 + 扁平化 rows + 滚动/搜索/对话框菜单/错误视图状态，以及刷新与文件管理命令（返回供 `State` 应用的效果）。*避免*：library controller、library manager、folder state。
- **headless render** — 无设备运行 Rune 应用以渲染 PNG、导出元素树并驱动脚本化输入，使 agent 能验证自己的工作。*避免*：真机检查、手动 QA。

## Why

用户需要一个安卓上能用的 Markdown 编辑器与查看器；可参考 AutumnMark；架构要求使用 Rust + Rune。AutumnMark 是桌面端 Electron 的 MarkText 血统编辑器，卖点是单文件嵌入图片/手绘图形、扩展语法优雅降级；本产品要把这一理念搬到 Android，但用 Rust + Rune（原生 GPU 渲染、可 headless 验证）而非 Electron。

## Locked decisions

以下为**难逆且构成真实权衡**的决策（grill 中 `durable` 项）。每条给出决策、被否选项及落选原因。扩展语法的具体词法（P0）以 `docs/amarkdown-upstream-alignment.md` 为准：tabs/fold 用独占行 HTML 注释定界，增强代码块保留并扩展 info-string 围栏，另启用 Rune 原生 math。

- **Q1 编辑模型：源码面板 + 实时渲染预览（切换）。** 否：*实时 WYSIWYG*——需要在窄竖屏上处理光标/选区/输入法，Rune 尚未直接提供；*纯源码*——失去实时预览，体验更差。代价：两种模式需保持同步。
- **Q2 资源模型：单文件，图片以 data URL 嵌入。** 否：*分离为兄弟文件*——失去单文件可移植性，移动/分享/备份更繁琐；*混合（小图嵌入、大图引用）*——更复杂且仍非完全单文件。代价：文件更大、base64 开销、图片在文本流内。
- **Q3 扩展语法：核心集（内容 tabs、fold 块、增强代码块、原生 math）。** 否：*完整集含 Excalidraw 式手绘*——手绘需要画布与格式，Rune 无对应物；*无扩展（纯 CommonMark/GFM）*——失去参考产品的核心价值。代价：自建解析扩展层，手绘延后。
- **Q4 文档存放：SAF 用户可见文件夹树。** 否：*应用私有存储*——用户不拥有文件、卸载即失；*系统文档选择器单文件*——无文件夹归属，管理笔记库繁琐。代价：SAF URI 贯穿 JNI 边界、权限持久化。
- **Q5 渲染基座：Rune 内置 Markdown 组件，在其上叠 Q3 扩展。** 否：*pulldown-cmark + 自写映射*——重写 Rune 免费提供的部分；*comrak AST + 自写映射*——更重、同样重写。*说明：此问在 grilling 中因事实修正（Rune 自带 Markdown 组件）被重新打开。* 代价：若组件无节点钩子，自定义语法需一次轻量前后处理。
- **Q6 Rune 固定方式：钉住 dev 分支的 git rev。** 否：*用 0.0.0-dev.N 快照*——README 与 agent 文档按 git 仓库假定，快照滞后；*vendor 整个仓库*——维护负担。代价：Cargo git 依赖、周期 rev bump。
- **Q7 平台范围：Android 优先，核心（解析/渲染/文件）保持平台无关。** 否：*Android+iOS 同时*——现在平台工作翻倍；*仅 Android 无抽象*——封死后续。代价：定义一层薄平台 seam。
- **Q8 预览布局：切换（全屏编辑 ↔ 全屏预览）。** 否：*分屏*——约 360dp 宽屏被挤成两个窄栏；*横竖屏自适应*——两套路径。代价：模式切换、不能同屏可见。
- **Q9 插入方式：斜杠命令面板。** 否：*仅工具栏按钮*——固定按钮行不随语法扩展；*两者都要*——多余界面元素。代价：额外弹层、需按光标上下文过滤。
- **Q10 落盘时机：自动保存（防抖 + 退后台落盘）。** 否：*手动保存 + 脏标记*——后台被杀可能丢数据；*草稿 + 显式导出*——两步操作，非移动端预期。代价：写与编辑竞态，需串行化并 reload-safe。
- **Q12 SAF-Rust 边界：薄 Kotlin shell（Activity 持有 SAF 树 URI，经 JNI 交字节给 Rust）。** 否：*全部文件 IO 在 Kotlin*——把文件逻辑从核心拆走；*Rust 经 SAF 支持 VFS 抽象*——Android 类型进核心，破坏平台无关。代价：定义 JNI 边界、跨启动持久化权限授予。
- **Q14 图片来源与大小：相册选择 + 粘贴，嵌入前重编码为有上限 JPEG/WebP（约 1–2 MB）。** 否：*任意来源不设上限*——单文件膨胀；*严格 512 KB 上限*——过度有损/局促，且相机需权限流程。代价：有损重编码、偶尔触顶。
- **Q15 自定义块接入：上游语法（P0 更新，取代初版 info-string 围栏方案）。** 内容标签/折叠块用独占行 HTML 注释定界（`<!-- tabs -->`、`<!-- fold -->`/`<!-- fold open -->` 及各自闭合），由预分块隔离为自定义块；增强代码块仍用 info-string 围栏（`title=`、`{行号/区间}`、`max-lines=`）。否：*自定义节点格式*——需 fork 内置组件；*把 tabs/fold 做成围栏*——与上游 AutumnMark 文件不互通（旧 ```tabs/```fold 围栏现在按普通代码块降级）。代价：扫描器须跳过围栏代码块并处理嵌套 tabs 降级、摘要格式与严格回退。
- **Q16 首页：所选 SAF 文件夹的虚拟化递归文件树浏览。** 否：*仅最近文件*——隐藏其它文件；*两者都要*——额外导航层。代价：最近文件不直接呈现。P3 保持同一首页并加入文件夹展开/懒加载、库内搜索与笔记/文件夹新建、重命名、删除（不含移动/复制/拖拽/导入/导出，见 P3 节）。
- **Q17 长文档虚拟化：v1 整篇渲染进滚动容器。** 否：*按可见性虚拟化*——破坏 `markdown::find` 字节映射、复杂度高；*混合缓冲区*——在未测出需要前引入复杂度。代价：超大笔记打开需一次完整布局。

## Routine choices

非难逆、易改的决策。

- **主题：默认跟随 Android 系统设置，可在设置面板强制浅色/深色**（Q18 / P4）。Rune 从 `Kit` 读语义 token，明暗为同一代码路径；`系统` 模式实时跟随 `system_dark`，强制模式覆盖系统设置，所有表面（含对话框与提示）使用同一有效外观。
- **验证方式：每种文档类型的 headless 渲染测试进 CI**（Q19）。Rune headless 可渲染 PNG/导出元素树/驱动输入。
- **界面语言：默认 zh-CN**（Q20）。英文串仍写好，便于后续跟随 locale。

## P1 阅读与导航（已确认并实现）

- **大纲与 table of contents block（Q2/Q3/Q4/Q9）**：`Outline::from_source` 只扫描 `blocks` 顶层普通 Markdown 片段，支持 ATX 与 Setext 标题（链接引用定义段落即使后跟 `---` 也不当作 Setext 标题），将常见行内标记清理为显示文字并记录标题起始源码字节偏移：只在强调/加粗定界符合法成对时移除标记（保留 `foo_bar_baz`、`2 * 3` 字面符号）、剥离行内代码反引号、内联/引用/折叠/已定义快捷链接与图片取标签/alt、URI 与邮箱自动链接取内部文本、处理反斜杠转义；代码围栏/缩进代码、HTML 注释、引用、列表与 tabs/fold/增强代码块内部均排除。预览顶层 Markdown 块经 `Markdown::block_keys` 绑定由清理后标题文本（折叠空白、小写）FNV-1a 哈希与同哈希出现序号派生的稳定锚点键（插入无关标题不影响已有标题键，重复标题与哈希碰撞仍相异）以支持 `scroll_into_view`。独立顶层 `[TOC]` 段落成为无状态 `BlockKind::Toc`（参与自定义块形态清理），按标题级别渲染为真正嵌套的 `list`/`listitem` 可点击列表（跳级直接挂到最近更浅标题下，不造空条目），与大纲浮层共享行缩进/字体表；无标题时零高度空块，编辑源码保持字面 `[TOC]`。预览/编辑顶栏「大纲」打开 `Dialog` 浮层（书房纸面卡 + 遮罩、关闭/Esc/点外关闭、焦点归还、标题列表空态「没有标题」、顶部统计摘要）；点标题在预览滚动或在编辑页折叠光标到标题偏移并聚焦 `source-editor`。
- **查找与替换（find session，Q5/Q6/Q10）**：仅编辑页，「查找」按钮打开顶栏下方内联面板（search landmark）；`FindSession` 持有查询/替换 `TextEdit`、`case_sensitive`、匹配区间、当前索引与开合状态，命令返回 `FindEffect`。匹配为字面量、非重叠、从左到右；默认 Unicode 全文法大小写折叠（Rune kit `search::Fold`：ß/ẞ→ss、İ→i、希腊 sigma 变体、重音与全角；中文精确），`Aa` 切换严格字面区分大小写；状态 `当前/总数` 或「无匹配」，空查询隐藏并禁用操作。打开时若编辑器有非空单行选区则预填查询（判定集中在 `FindSession`），否则保留同文档上次查询；切预览/编辑保留查询/替换/大小写，换笔记/返回库 `reset()`；Enter=下一个、Shift+Enter=上一个（循环）、Esc/关闭回焦编辑器，零匹配时步进 no-op。面板打开时按面板高度收缩源码卡与编辑器最大高度（并下调自动增高最小行数），保证长文档编辑器不越过卡片裁剪。替换经 `EditingSession::replace_range/replace_ranges` 同步编辑器缓冲与源码（非法区间、非字符边界、乱序/重叠批次安全 no-op；`set_caret`/`select_range` 向字符边界向下钳制），沿用防抖自动保存、失败保留草稿与重试、失败阻止离开；替换当前将光标置于替换文本末尾并刷新匹配/当前。
- **文档统计（document statistics，Q7/Q11）**：`DocumentStats::from_source` 纯计算（空文档零）；打开文档与任何源码变化（输入、查找替换）即时重算；大纲浮层顶部四项（字数/字符数（含空白）/字符数（不含空白）/段落数）及预览元信息 ` · N 字` 同步更新。无持久化。

## P2 写作工具（已确认并实现）

- **选择格式工具栏（Q1/Q2/Q3/Q6/Q7/Q10）**：编辑页顶栏下常驻横向滚动工具栏（`role=toolbar`、`strings::FORMAT_BAR`，11 个 ≥36pt 图标按钮：加粗、斜体、删除线、行内代码、行内公式、链接、标题、引用块、项目符号、编号列表、待办列表；无障碍名称/帮助均在 `strings.rs`）。`src/format.rs` 以纯变换 `apply(source, selection, action) -> FormatEdit` 计算一次字节区间替换与结果选区（不改源码、UTF-8 字符边界安全、空选区/多行/CRLF 保守处理）：行内 `**`/`*`/`~~`/`` ` ``/`$` 非空选区自动包裹，选区自身或紧邻两侧已有一对标记时只移除一层（`*`/`**` 按 CommonMark 层配对：`*` 仅奇数长度 run 含斜体层、`**` 至少两个星号，避免把 `**粗体**` 误删成斜体；相邻配对移除后保留周围字面字符），空选区插入成对标记并把光标放在中间；链接生成 `[选中](url)`（空选区 `[链接](url)`）并选中 `url` 占位符；块操作按目标行（非空选区覆盖全部相交行，选区结束于下一行行首时排除尾随空行，混合选区跳过空行；空选区当前行）在行首空白缩进之后逐行加/去一层前缀——标题 `## `、引用 `> `、项目符号 `- `、待办 `- [ ] ` 与有序列表 `1. `、`2. ` …（检测已有前缀/编号时同样跳过缩进），保留行首缩进；选区覆盖变换后的目标行，空光标按前缀长度映射位置。所有动作经 `EditingSession` 窄接口进入编辑器撤销历史与既有防抖自动保存/失败草稿语义，完成后焦点回到 `source-editor`；布局预算扣除工具栏高度，390×844 与 360×640 下工具栏（含同时打开查找面板）与卡片/编辑器均在视口内。
- **扩展斜杠命令面板（Q1/Q4/Q8/Q10）**：`SlashCommand` 由 4 扩到 12，顺序保留上游块四项（内容标签、折叠块、增强代码块、嵌入图片）在前，新增标准 Markdown 八项（无序列表、有序列表、任务列表、引用、表格、分割线、数学公式、Mermaid 图表）；元数据驱动分组标题「上游块」「标准 Markdown」（`role=heading` level 2）与组间 `role=separator` 细线分隔，名称/帮助/真实 Markdown 或上游语法提示（`tabs`/`fold`/`rust`/`image`、`- `/`1. `/`- [ ] `/`> `/`| --- |`/`---`/`$$`/`mermaid`）/模板全在 `strings.rs`。面板保持 248pt 宽，主体按窗口/安全区/软键盘高度上限纵向滚动（390×844 全展开可见，360×640 与 300pt 键盘弹出时可滚动到达底部命令）；选择模板沿用 `EditingSession::insert_snippet` 在光标/选区插入并关闭面板、回焦编辑器，图片命令仍启动选图流程。
- **预览沉浸阅读模式（Q1/Q5/Q6/Q9/Q10）**：预览顶栏「大纲」旁新增「阅读」圆钮；进入后隐藏顶栏、元信息行与编辑 FAB，保留文档卡片/内容与安全区，底部内容内边距从保留编辑 FAB 的 96pt 收回为 24pt；右下角浮动「退出阅读」按钮（可点击、聚焦 Return）或 Esc（`AppSpec::on_key` 接收预览阅读态未处理 Escape）退出。进入时设置 `State::reading_mode = true` 并有意关闭任何已打开的大纲浮层（`outline_open = false`），不改源码、磁盘或光标；文档内链接/任务复选框/图片保持原有交互（无整屏拦截层）。`open_note` 成功、`back_to_library`、`enter_edit`（以及回库/回预览）重置阅读态；术语见 `GLOSSARY.md` **Reading mode**。
- **验证**：`tests/headless_format.rs`、`tests/headless_palette.rs`、`tests/headless_reading.rs`、`headless_a11y.rs` 与 `headless_theme.rs` 以可观察行为验收（角色/名称/可见文本/几何/焦点/文件字节/PNG）；6 张非 library 主题基线在 P1/P2 落地时有意重新生成，P2 评审修复仅因斜杠面板真实语法提示再次生成 `light/dark-edit-palette`，其余 6 张及 library 逐字节不变（见 `tests/snapshots/theme/README.md`）。

## P3 文件管理（已确认并实现）

- **范围与模型（Q8）**：笔记与文件夹完整 CRUD —— 新建笔记、新建文件夹、重命名笔记/文件夹、删除笔记/文件夹（递归）并经确认；不做移动/复制/拖拽/导入/导出；保持书房视觉、完全离线、不新增权限。`Library` 为递归树（根节点 + 文件夹的 `files`/`children`/`loaded`/`error`，根级笔记仍作为最后的虚拟「根目录」组），顶级文件夹默认展开并预先加载一层，更深层经 provider 按需加载；保留扁平行虚拟化。`LibrarySession` 拥有根授权、树、扁平 `rows`、滚动/错误横幅、展开集合（顶级默认展开）、懒加载缓存、搜索 `TextEdit`/结果与当前菜单/对话框状态；树切换、搜索、菜单/对话框与确认命令返回 `LibraryEffect`（`created_note`、`renamed`、`deleted`、`folder_sync`）；生命周期命令 `pick_folder`/`sync_folder`/`reload`/`notice_failure`/`open_failed` 返回 `LibraryOutcome { changed, entered_library }`。`State` 只负责应用效果：经 `EditingSession::relocate(new_rel)`/`close()` 更新或清除当前文档及派生状态（大纲/块/统计/查找/图片/错误/阅读/当前标记），新建笔记成功后进入编辑并聚焦 `source-editor`，权限失败同步 gate。名称规范化/唯一默认值/搜索匹配为库模块内纯辅助函数，不为测试另设内部接缝；`GLOSSARY.md` 增补 **Library folder tree**、**Library search** 并更新 **Library session**。
- **递归树与懒加载（Q2/Q6）**：文件夹行保留书房分组卡片外观：`role=button` 展开/收起圆钮（无障碍名「展开文件夹：{name}」/「收起文件夹：{name}」）、文件夹图标 + heading（保留 level 2 与文件夹名）+ 加载后直接计数 `N 个文件`、行尾操作圆钮；每层缩进 16pt；顶级默认展开、更深层默认收起并在展开时同步加载一次后缓存。空文件夹（无直接笔记且无子文件夹）展开显示「这个文件夹还没有笔记」；仅有子文件夹而无直接笔记不显示空提示；加载失败显示行内错误行 +「重试」；隐藏条目（`.` 开头）与非 `.md` 跳过；根目录组最后；当前文件主色边框/勾选标记保持；大嵌套树保持有界元素树虚拟化滚动。虚拟根组使用独立 `root-group-*` key；当真实文件夹也名为 `根目录` 时，其标题/操作/展开收起无障碍名按路径限定为 `根目录（文件夹）`/`操作：根目录（文件夹）`/`展开或收起文件夹：根目录（文件夹）`，虚拟根组仍为 `根目录`/`操作：根目录`，二者菜单与焦点不混淆；空行与错误行 key 分别为 `folder-empty-*`/`folder-error-*`。
- **库内搜索（Q2/Q6/Q9）**：授权后的库页在路径行下方显示搜索栏（`TextInput`，标签/占位「搜索笔记」，前置搜索图标，非空时尾部「清除搜索」圆钮）；输入即时筛选，trim 查询，空/空白恢复树及先前展开状态；按文件名或 `/` 相对路径（含 `/` 的路径查询如 `旅行/日本`）以 Rune kit `search::Fold` Unicode 全文大小写折叠匹配（中文精确）；首个非空查询递归加载尚未加载的目录并缓存，单目录错误记录在文件夹且不阻断其它目录与重试恢复。结果以扁平笔记卡呈现并按相对路径排序（卡片名称 + 含相对文件夹路径的元信息，当前笔记仍带主色边框/勾选与保存状态），`role=status` 显示 `N 个匹配`，无匹配显示「没有匹配的笔记」；点卡片打开笔记；查询与结果在打开/返回库后保留，在文件夹授权变更/撤销时清空；搜索输入层在所有表面通过共享 `sheet::app_root` 保持挂载但仅在授权库页可见/可交互（避免 Rune TextInput 跨屏卸载触发拓扑断言），其顶部偏移与宽度与页头共享布局常量且隐藏时不接收焦点/输入，390×844 与 360×640 含软键盘 inset 不裁剪；结果列表保持虚拟化（1500 匹配有界元素树）。
- **操作、对话框与当前文档（Q3/Q4/Q5/Q10）**：库顶栏右侧主色圆钮「新建」（替换旧「更多」）打开 `Dialog` 菜单（「新建笔记」「新建文件夹」，目标为根）；每个笔记/文件夹行尾 `⋯` 圆钮（无障碍名「操作：{name}」）打开菜单：文件夹含「在此新建笔记」「在此新建文件夹」「重命名」「删除」，笔记含「重命名」「删除」，根目录组仅在此新建两项；菜单含「取消」，点遮罩/Esc 关闭并归还焦点。表单对话框标题「新建笔记」/「新建文件夹」/「重命名笔记」/「重命名文件夹」，单行 `TextInput` 自动聚焦，重命名预填完整当前名（笔记含 `.md`），默认唯一名：笔记 `未命名笔记`、`未命名笔记 2`…（字段不含 `.md`，确认时自动补 `.md` 且用 `same_name` 的 Unicode `Fold` 全文双向比较检查重名，如 `Straße` 与 `STRASSE` 冲突），文件夹 `新建文件夹`、`新建文件夹 2`…；按钮「取消」+「创建」/「保存」。校验 trim：空 → 「名称不能为空」；含 `/`、`\`、`.`、`..`、前导 `.`、控制字符 → 「名称无效」；存在性经内存预检与权威 provider `AlreadyExists`（外部新建目标也捕获）→ 行内 `role=alert` 「同名文件已存在」/「同名文件夹已存在」，失败保持对话框打开且绝不写入。新建笔记创建 0 字节 `.md`，成功后打开并进入编辑、聚焦 `source-editor`；新建文件夹留在库并展开父级显示新行；重命名/删除成功后刷新树与搜索并关闭对话框。删除确认标题「删除笔记」/「删除文件夹」，正文指名目标并警告不可撤销（文件夹明确全部内容递归删除），按钮「取消」/「删除」；失败按 `FileError` 映射行内提示，权限失败同步 gate/横幅；确认与取消/Esc/遮罩/键盘 Return（聚焦按钮）可用，关闭尽量归还焦点；对话框层按安全区与 `max(bottom safe, keyboard inset)` 留白，390×844 与 360×640 含键盘均在视口内。重命名当前笔记或祖先文件夹更新 `EditingSession` 路径/显示名（当前标记跟随）；删除当前笔记/祖先文件夹清除当前会话与派生状态（含旧文档的折叠/标签/查找/大纲/统计/阅读/图片错误，下一文档不继承旧块 UI 状态）且无当前标记；无关目标不触碰当前会话；失败保持当前会话、树、搜索不变。
- **文件提供者与 SAF 协议（Q11）**：`FileProvider` 新增 `create_file(name, bytes)`（独占、不覆盖）、`create_dir(name)`、`rename(from, to)`（文件/文件夹、不覆盖）、`delete(name)`（文件或递归目录）、`FileError::AlreadyExists`，并更新文案/错误映射、SAF 与测试 fake；`write` 保持仅替换已有文件，绝不创建或复活已重命名/删除的文件。共享 `files::valid_relative_path` 规则（拒绝空段、`.`、`..`；根只允许列目录）同时用于 `LocalDir` 与 `SafProvider`；路径前缀/父子判断统一走 `library::{join_rel, parent_dir, child_under, is_same_or_within}`。`LocalDir`：`create_file` 用 `OpenOptions::create_new` + `write_all` + `sync_all` 并在失败时清理半成品（缺失父级 → `NotFound`，已存在 → `AlreadyExists`，不可写 → `Unwritable`）；`create_dir` 非递归独占；`rename` 预检后用 Linux/Android `renameat2(RENAME_NOREPLACE)`（窄范围 `libc` syscall 封装，`libc` 已在离线 lock 中）原子不覆盖重命名，EEXIST → `AlreadyExists`，失败保留源/目标；`write` 在临时文件写+同步后用 `renameat2(RENAME_EXCHANGE)` 交换并校验被替换目录项的 dev/ino：目标已删除返回 `NotFound` 且不复活、清理临时文件；外部替换目标则回滚/恢复外部条目、返回 `Unwritable` 并清理临时文件；不支持原子交换的平台显式安全失败（文档记录限制），无截断/半写。`delete` 文件 `remove_file` / 目录 `remove_dir_all`。`SafTransport` 新增 `create_file`/`create_dir`/`rename`/`delete` 返回 `"ok"` 或错误码；Kotlin `SafBridge` 新增 `@JvmStatic` `createFile`（`text/markdown`，写入失败清理半成品）/`createDir`（`MIME_TYPE_DIR`）/`rename`（仅同父目录，跨父目录 `invalid_name`，校验目标不存在）/`delete`（递归子项后再删目录，子项失败如实返回且不谎报部分成功），每次变更/错误路径（含早退）与前台恢复清理 `childCache`/可达性、`listDir` 从干净缓存开始、变更校验实际 display name（Provider 自动改名如 `name (1)` 时清理新文档/尝试恢复旧名并返回 `already_exists`），清理删除为尽力而为（SAF 非事务性）；`SecurityException`/`FileNotFoundException`/其它异常一致映射；`src/android.rs` 共享 `(String, byte[])` JNI helper 并修复字节数组分配失败时的本地引用泄漏；`Wire.kt`/`src/wire.rs` 同步 `already_exists` 字面量；`docs/android-wire-protocol.md` 与手动清单更新，无新权限/类型；真机行为仍标记 **UNVERIFIED**。
- **验证与文档（Q12）**：新增 `tests/headless_library_tree.rs`（6）、`tests/headless_library_search.rs`（9）、`tests/headless_library_actions.rs`（20）、`tests/files_provider.rs`（8，补充 provider/路径/名称规则）、`src/files.rs` 单元测试（5，确定性原子写/rename 竞态钩子）与 `tests/session_protocol.rs` 补充 `close` 清理测试，扩展 `headless_library.rs`（旧「更多」断言更新为「新建」/搜索/嵌套夹具，保持空态/错误/大目录/当前标记覆盖）、`headless_a11y.rs`（+1 P3 树/搜索/菜单/对话框明暗审计；空文件夹/文件夹错误行仍由既有 `library_empty_large_error_and_gate_states_pass_accessibility_audit` 覆盖并改用 role/名称断言）、`headless_theme.rs`（+1 P3 控件 token 审计、library 快照夹具加入默认展开的 `旅行/` 文件夹；P3 新增断言从 `StudyPalette`/`StudyTheme` 取色并按角色/路径查询，不使用内部 key 或硬编码 hex）、`tests/saf_protocol.rs`（+1 协议操作与错误映射）。功能验收走单一 headless seam，只断言可观察 role/名称/可见文本/几何/焦点/真实键盘输入/磁盘字节/PNG，不读写私有状态；补充协议/provider/单元测试在审计文档明确列出。P3 有意仅重新生成 `light/dark-library.png`（新「新建」按钮、搜索栏、文件夹行控件与嵌套夹具），其余 6 张逐字节不变；P3 评审修复未改变视觉，8 张基线仍逐字节一致并审计 **234 文字 / 110 边框区域**；全量测试 **255** 项通过；同步更新 README、设计文档、spec、upstream-alignment、audit、GLOSSARY、wire protocol、手动清单与快照 README；不写 ADR、不改历史 ticket。

## P4 设置与分享（已确认并实现）

- **范围与模型（Q8）**：`AppSettings` 在 P4 初版为 `{ appearance, font_size, wrap_code }`（默认 `跟随系统 / 标准 / true`），工单 03 已扩展为 `{ appearance, font_size, wrap_code, light_theme, dark_theme, custom_themes, theme_motion }`（详见下方「主题选择扩展（工单 03）」）；`src/settings.rs` 提供 `AppearanceMode`、`FontSize`（标准 1.0、大 1.15、特大 1.30）、按字段解析/序列化（未知/缺失的单字段回退默认值）与 `SettingsStore` 接缝（`get`/`set`，克隆共享的 `MemorySettings` 为宿主/测试默认，Android 为 SharedPreferences 经 `SettingsBridge`）；写入失败不阻止内存即时生效，不崩溃。
- **设置面板与外观（Q3/Q9）**：库页常驻齿轮（`strings::SETTINGS`，帮助文案，位于 `新建` 左侧）作为与搜索框相同的跨屏常驻基础层（仅授权库页可见/可交互，隐藏时不可聚焦不参与点击）打开「设置」`Dialog`（工单 03 在顶部新增「主题」入口，打开独立分组主题选择 `StudySheet`，见下方）：外观 `跟随系统`/`浅色`/`深色`、文档字体 `标准`/`大`/`特大` 均为可聚焦 `role=radio` + checked 状态，换行 `代码块自动换行` 为 `role=switch`；点击或聚焦 Return 立即生效、持久化并重绘面板与全应用；Esc/关闭/遮罩关闭并归焦齿轮；390×844 与 360×640（含键盘 inset）面板滚动可达全部控件。有效外观 = `系统` 取 `cx.system_dark()`、`浅色`/`深色` 强制覆盖，库/预览/编辑/大纲/斜杠面板/对话框/提示全部即时切换。
- **文档字体与代码块换行（Q4/Q5/Q10）**：当前主题解析入口为 `StudyTheme::resolve`（按主题槽、有效外观与字号，见下方）；`StudyTheme::for_theme_with_font_size` 保留为书房兼容入口并生成缩放后的预览 `MarkdownStyle`（正文/标题/列表/表格/引用/代码与行高，含原生行内/块级数学）与 app 自有块字体（增强代码块标题/语言标签/代码行/展开收起切换文字、标签胶囊、折叠摘要/正文、`[TOC]` 行）；`StudyTheme::for_theme` 保持标准字号；编辑器 `TextArea` 基础 13.5/24 按同一比例缩放，编辑器布局预算/最小行/最大高度由缩放行高与可用视口推导，390×844 与 360×640（含键盘 inset、查找面板与长文档）不裁切不重叠。`Markdown` 始终 `scroll_wide(false)`，`wrap_code` 默认开且只影响代码块：开启时 `Markdown::wrap_code(true)`（自动折行 + 2 列悬挂缩进）与增强代码块折行；关闭时内置代码经 `code_frame` 钩子在固定宽度卡片内包一层水平 `scroll_x` 视口（内容宽度按最长源码行测量）让长行在卡片内滚动而不撑宽，增强代码块同样在卡片内滚动；表格、引用与 diff 围栏保持约束布局不变；编辑页源码始终换行且无横向滚动（Rune `TextArea` 无法禁用，已记录）。
- **复制与分享（Q6/Q11）**：预览顶栏 `返回 / 阅读 / 大纲 / 分享`，编辑顶栏 `返回 / 查找 / 大纲 / 分享`；「分享」打开「分享文档」纸面 `Dialog`（标题 heading、当前文件名截断、`复制 Markdown` / `分享 Markdown` / `取消`，遮罩/Esc/取消关闭并尽量归焦触发钮）。复制取 `session.source()` 最新内存版本（含未保存编辑），经 Rune `Tx::copy_then` 写入真实剪贴板，成功关闭面板并显示左下底部锚定非阻断 toast `role=status`「已复制 Markdown」，失败显示 `role=alert`「无法复制 Markdown」，均 2.0 秒自动消失，重复触发重置计时，切屏/返回/切换文档清除，进入阅读模式清除且阅读态不渲染（退出不恢复）；toast 位于安全区/键盘 inset 之上、避开卡片/输入区与右下 FAB/斜杠按钮且不占布局高度；不改源码/磁盘/滚动/自动保存状态。分享经 `src/share.rs` 的 `Sharer` 接缝（`Unavailable`/`Failed`；宿主默认 `UnavailableSharer`，测试注入 `FakeSharer` 记录 `(subject, markdown)`），成功仅关闭面板；失败/不可用关闭并显示 `role=alert`「无法打开系统分享」2 秒；Android `ShareBridge.shareText` 用 `ACTION_SEND` `text/plain` + `EXTRA_SUBJECT`/`EXTRA_TEXT` 调 `Intent.createChooser`，无权限/文件/网络；无打开文档时两个动作均 no-op。
- **验证与文档（Q12）**：新增 `tests/headless_settings.rs`（12）、`tests/headless_document_actions.rs`（10），扩展 `tests/headless_a11y.rs`（+1）、`tests/headless_library.rs`（+1）、`tests/headless_theme.rs`（+1）；全部经单一 headless seam、仅断言可观察行为/真实剪贴板/文件字节/PNG，颜色从 `StudyPalette`/`StudyTheme` 派生，无内部 key/私有状态/直接改编辑器。`tests/settings_protocol.rs`（5）为审计列出的补充协议测试。8 张主题基线因新齿轮/分享按钮与默认换行有意全部重新生成；其中 `light/dark-preview` 的内置 rust 围栏长行因默认 `wrap_code(true)` 折行 + 2 列悬挂缩进使续行排版有意改变（不止顶栏），评审修复不改变默认基线（8 张 PNG 逐字节不变）；审计 **234 文字 / 118 边框区域**；全量 **285** 项测试通过。Android `SettingsBridge.kt`（保存绑定 Activity 并仅在 `activityRef === activity` 时解绑，`getSetting` 返回已存值/`null`，仅 `setSetting` 返回 `ok`/`unavailable`/`failed`）/`ShareBridge.kt`/`MainActivity` 绑定与 `src/android.rs` JNI 类型检查、Kotlin 类型检查通过；真机 SharedPreferences 持久化、系统分享选择器、剪贴板与软键盘仍 **UNVERIFIED**。

## 主题选择扩展（工单 03，已合并）

- **主题模型与槽位**：`ThemeCategory { Light, Dark }`、`ThemePreset`、`ThemeSyntaxPalette`（17 语法色）与 `CustomTheme`；内置目录含书房浅色/深色两个类别 preset（`study-light`/`study-dark`）与工单 04 补齐的 35 套上游静态主题（共 37，12 浅 + 25 深含书房；固定 ID/名称/顺序见下节与 `docs/research/upstream-theme-palettes.md`）。`AppSettings` 新增 `light_theme`/`dark_theme`（默认各 1 书房）、`custom_themes`（版本化 JSON 集合，当前默认空）与 `theme_motion`（强度 `gentle`/`full`/`off` 默认 Gentle、四项保护默认全开；运行与 UI 在工单 08）；缺失/非法/跨类别/已删除自定义槽逐项回退对应类别书房。
- **解析与选择器**：`StudyTheme::resolve(&settings, system_dark)` 按有效外观（跟随系统分别解析浅/深槽，固定浅/深只用对应槽）、对应类别槽与文档字号解析同一每帧 `StudyTheme`；`view::view` 传给所有表面。设置面板新增「主题」入口，打开独立书房 `StudySheet` 主题选择浮层：按「浅色」/「深色」分组卡片（名称、13 色板缩略、当前槽勾选），点击/Return 写入对应类别槽并在当前生效时立即重绘，否则保存供后续切换生效；关闭/Esc/遮罩仅关闭浮层并归还焦点到「主题」入口。设置键 `theme_light`/`theme_dark`/`custom_themes`/`theme_motion_*` 经既有通用 `SettingsBridge` 持久化；写失败保留内存选择。
- **验收与文档（工单 03 收尾快照 + 工单 04 扩展）**：`tests/headless_theme_picker.rs`（工单 03 时 7 项、工单 04 扩为 8 项，单一 headless seam）与 `tests/settings_protocol.rs`（工单 03 新增 5 项，工单 04 再新增内置目录/ID 保留 1 项）覆盖默认书房、分组卡片/焦点/键盘/几何、跟随系统与固定外观槽隔离、立即/延迟重绘、持久化/写失败、非法/缺失/已删除自定义回退与自定义浅色槽跨表面应用；`tests/headless_a11y.rs` 扩展主题选择浮层明暗审计。工单 03/04 收尾时全量 **341** 项测试通过，8 张书房 golden PNG 逐字节不变（234 文字 / 118 边框区域）；工单 05 后扩展为 148 张主题 golden PNG（4,329/2,183 审计区域），工单 06 时为 **353** 项、工单 07 后当前为 **369** 项测试（见下节）。当前主题设计/规格见 `docs/amarkdown-theme-instant-preview-design.md` 与 `.scratch/theme-instant-preview/spec.md`；真机 Android SharedPreferences/键盘/触摸仍为 **UNVERIFIED**。

## 主题选择扩展（工单 04，35 套上游内置主题与全主题审计）

- **内置 35 套上游主题**：`src/theme_builtin.rs` 固定 11 套浅色 + 24 套深色上游静态主题，与书房浅/深组成 37 个类别作用域 preset；上游稳定 ID 与显示名称（含中文「松风明月」「暮紫日记」）与上游 `THEMES.md`/`theme.ts` 一致，显示名称集中在 `src/strings.rs`。每类书房首位、上游按文档顺序、自定义在内置之后；全部 37 个内置 ID（35 上游 + 2 书房）对自定义主题 ID 保留。
- **来源、映射与偏差**：从固定 AutumnMark 提交 `ec9524d7129e63b2e72bd43de3f031aa2a4ce85e` 的 CSS/prismjs 快照按文档化规则提取 13 语义色 + 17 语法色，4 套无 prismjs 主题使用主题 CSS CodeMirror 色或文档化语义 fallback；逐主题最小对比度修正与 MIT 归属记录在 `docs/research/upstream-theme-palettes.md`。不新增主题专属布局/字体/背景/CSS/WebView/网络或依赖权限。
- **全主题审计与文档**：`tests/headless_theme.rs` 扩展 `contrast_audit_meets_documented_thresholds_for_all_builtin_themes` 到全部 37 preset，新增 `builtin_presets_resolve_kit_and_syntax_tokens_from_their_palette`（纯令牌补充测试，列入审计）与 `all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit`（37 preset 覆盖库页/设置/主题选择器/预览/数学/代码/自定义块/大纲/分享/提示/阅读/源码编辑/斜杠面板的 palette-only token、角色/名称/可访问性与几何）；`tests/headless_theme_picker.rs` 扩展至完整 37 卡片目录、顺序/类别/名称/勾选、上游立即/延迟槽位选择、非法/未知/已删除回退与 390×844/360×640 全目录滚动几何；`tests/settings_protocol.rs` 新增目录顺序/ID 保留补充协议测试。工单 04 收尾时全量 **341** 项测试，8 张书房 golden PNG 逐字节不变（234 文字 / 118 边框区域）；工单 05 后扩展为 148 张主题 golden PNG（4,329/2,183 审计区域），工单 06 时为 **353** 项、工单 07 后当前 **369** 项（见下节）。未改 `.scratch` 工单状态；真机 Android 视觉仍 **UNVERIFIED**。

## 主题快照扩展（工单 05，148 张全主题 golden）

- **全量基线**：`tests/snapshots/theme/` 提交 37 个内置 preset × 4 屏（library / preview / edit-palette / blocks）= **148 张 golden PNG**；8 张书房根文件保持原路径且逐字节不变（`light/dark-<scene>.png`），140 张上游新增按 `upstream/<category>/<preset-id>/<scene>.png` 组织（浅色 11×4=44，深色 24×4=96）。
- **渲染与审计**：`theme_snapshot_baselines_match_png_and_tree` 用 headless CLI 按各主题类别（`--theme light|dark`）渲染，宿主/headless 专用 `AMARKDOWN_THEME_PRESET=<preset-id>` 经公开 `State::set_theme_slot` 选入对应槽位，使 `StudyTheme::resolve` 解析到该 preset；逐字节验证全部 148 张、精确 148 张 PNG 目录树、148 张字节唯一、元素树/场景颜色/渲染像素（画布/纸张/强调色像素）与当前 preset 色板一致，并联合 PNG 审计 **4,329 文字 / 2,183 边框区域**（每主题 117/59）。37 preset 的令牌/对比度/语法/全表面/无障碍程序化审计与工单 04 保持不变；生产 UI/主题默认值无变化，不新增依赖/权限/CSS/WebView。

## 主题选择扩展（工单 06，自定义主题编辑器）

- **工作流与入口**：主题选择浮层顶部提供「从当前主题复制」（按当前生效外观解析的主题复制，继承其浅/深类别、palette 与 syntax，初始名自动生成带「副本」后缀的类别内唯一名称）与「新建空白」（编辑器内选择浅/深类别，切换类别将 base 重置为该类别书房色板/语法默认）；自定义主题卡片提供「编辑」「删除」入口（内置主题不渲染这些入口，只能经当前主题复制），编辑弹层可改名称（重命名保持稳定 ID）及全部 13 个 `StudyPalette` 语义色 + 17 个语法高亮色，并提供「恢复默认」（恢复打开时的基础色板/语法）与「保存/取消」。保存写入/替换版本化 `custom_themes` JSON 而不自动切换槽位选择（应用经卡片点击；若编辑的是已选中主题则因 ID 不变即时生效）；删除需确认弹层确认（取消归焦删除按钮，确认后焦点落到稳定的「从当前主题复制」按钮），删除已选浅/深槽主题时对应槽回退该类别书房 preset 并持久化；保存/删除/选槽写入失败保留全部内存状态、关闭弹层并显示非阻塞 `role=alert`「设置写入失败，主题已在当前会话中生效。」。
- **实时预览与对比度**：编辑器内固定真实示例卡（canvas 背景、paper 卡片与 border、标题/正文/次级文字、accent 按钮与 on_accent 文本、accent_surface 徽章、链接、列表、含全部 17 个语法色 token 的 code_bg/code_highlight 代码块及 diff_removed 行）随输入字段即时刷新；文字（正文/次级/强调/按钮/代码/17 语法色按现行对比度阈值）与边框（border/paper ≥1.2）不达标时实时显示文字/边框 `role=alert` 警告，仅警告不阻断保存或应用。
- **校验与持久化规则**：`theme::validate_custom_theme_name` 共享名称规则：非空、不得有首尾空白、不得含控制字符、≤64 字符，且在同类别的内置 + 自定义 preset 中按与库文件同名规则一致的对称 Unicode `Fold`（`strings::LANG`）唯一（编辑时排除自身 ID，内置名称保留）；`is_opaque_hex_color` 仅接受不透明 `#rrggbb`；编辑器对空/无效颜色、名称问题在对应字段下方行内 `role=alert` 报错并标记 `invalid`，任何错误整单不保存。现有集合 JSON 解析器保持工单 03 边界（只按 ID/形状严格校验，重复同名由编辑器与后续导入生成规则处理）；新增 `unique_theme_name`、`next_custom_theme_id`、`AppSettings::{upsert_custom_theme,delete_custom_theme,set_theme_slot_checked}` 供工单 07 复用。
- **验收与文档**：全部自定义主题用户流程由 `tests/headless_theme_editor.rs`（10 项，单一 headless seam）覆盖：空白/复制与继承类别、17 语法+13 语义字段与实时示例/恢复默认/保存应用、名称/颜色行内校验与零半保存、大小写/Unicode Fold 同类唯一与跨类别同名、文字/边框警告不阻断保存、编辑不改 ID/槽位与自名不冲突、重命名、删除确认/非选中不影响槽/已选浅深槽回退、跨重启持久化、写失败内存保留与提示、重复名拒绝，以及 390×844/360×640（含 300/240pt 键盘 inset）几何、真实滚动到末字段、键盘类别/保存与 Esc/关闭/遮罩/删除取消焦点归还；`tests/headless_a11y.rs::theme_editor_validation_warnings_and_delete_sheets_pass_accessibility_audit_in_both_themes` 明暗两主题审计编辑初始/校验错误/对比度警告/自定义卡片/删除确认；`tests/settings_protocol.rs::theme_editor_validation_and_custom_collection_write_rules`（审计列出的补充纯协议测试）覆盖共享名称/颜色/副本命名/写入与回退。工单 06 收尾时全量 **353** 项测试通过，148 张主题 golden PNG 逐字节不变（8 张书房根文件 + 140 张上游；自定义编辑器/选择器新控件不在 4 屏基线场景中；全量审计 4,329 文字 / 2,183 边框区域，书房子集仍 234/118）；真机 Android SharedPreferences 持久化、软键盘/IME/TalkBack 与触摸滚动仍 **UNVERIFIED**；工单 07 本地 JSON 文件导入导出/SAF 见下节，主题动效运行时/控制（工单 08）未实现。

## 主题文件导入导出（工单 07，已实现）

- **版本化单主题 JSON schema**：`src/theme_file.rs` 定义导出/导入格式为单一对象，精确字段 `schema`（固定 `"amarkdown-theme"`）、`version`（当前 1）、`id`、`name`、`category`（`light`/`dark`）、`palette`（13 个 `StudyPalette` 语义色）与 `syntax`（17 个语法高亮色），全部颜色必须为不透明 `#rrggbb`；`theme_file_to_json` 输出稳定 pretty JSON，`parse_theme_file_bytes` 先检查原始字节 ≤ 64 KiB（`MAX_THEME_FILE_BYTES`）再严格 UTF-8/JSON 解析，并逐层拒绝重复/未知/缺失字段、错误类型、schema/version、类别、ID 形状/内置保留与全部 30 个颜色字段错误；错误类型 `ThemeFileError` 映射到 `src/strings.rs` 的可读中文原因（含字段路径/行号列号），任何错误整体拒绝且不产生部分状态变化。
- **导入命名、ID 与槽位**：解析成功经 `prepare_imported_theme` 复用工单 06 规则：名称按同类别内置+自定义 preset 的对称 Unicode `Fold` 查重，同冲突自动生成「副本」/「副本 N」递增名称（不覆盖现有）；ID 合法且未占用时保持稳定，与已有自定义 ID 冲突时用 `next_custom_theme_id` 分配下一个 `custom:N`；导入主题只加入对应类别集合（`upsert_custom_theme`），不自动切换浅/深槽选中项；设置存储写入失败仍保留内存主题并显示既有 `THEME_WRITE_FAILED` 非阻塞提示。
- **导出内容与建议文件名**：自定义主题卡片新增「导出主题：{name}」动作，使用集合中当前保存的 13 语义色 + 17 语法色生成可无损再导入文件；建议文件名由 `suggested_theme_filename` 清洗（去除/替换控制字符与 `/ \ : * ? " < > |`，折叠空白与首尾点/下划线/空格，截断 48 字符），清洗为空回退 `amarkdown-theme.json`，同一集合内建议名冲突按集合顺序去重 `-2`/`-3`，始终以 `.json` 结尾。
- **ThemeFileIo 平台缝与 Android SAF**：唯一注入式 `ThemeFileIo`（`open`/`save`/`take_open_result`/`take_save_result`，返回 `Cancelled`/`Pending`/`Opened(bytes)`/`Saved`/`Failed`）由 `State::with_theme_file_io` 注入；host/headless 默认 `UnavailableThemeFileIo`、测试用 `tests/common` 的 `FakeThemeFileIo`（支持同步/延迟结果与保存捕获）；Android 在 Kotlin `SafBridge` 扩展 `openThemeFile`/`takeThemeOpenStatus`/`takeThemeOpenBytes`/`saveThemeFile`/`takeThemeSaveStatus`，使用 `ACTION_OPEN_DOCUMENT`/`ACTION_CREATE_DOCUMENT`（`application/json`，请求码 `0x5242`/`0x5243`，避开 Rune `0x5255..0x5267`），无新增存储权限；读取上限 64 KiB（`MAX_THEME_FILE_BYTES` 与 Rust 同步），取消、读取失败、过大、非法 UTF-8、写入失败均不改现有主题；写入失败对刚创建的新文档做尽力删除清理。`src/android.rs` 通过 JNI 适配并用 `parse_theme_file_launch`/`parse_theme_open_status`/`parse_theme_save_status` 映射 wire 状态，未知码安全失败；`src/wire.rs`/`Wire.kt`/`docs/android-wire-protocol.md` 同步。
- **UI 与提示生命周期**：主题选择浮层动作区固定显示可聚焦「导入主题」按钮（帮助文案 `从本地 JSON 文件导入自定义主题`），自定义主题卡片动作行追加「导出主题：{name}」；选择浮层顶部固定显示非阻塞提示（成功 `role=status`「已导入主题「{name}」」/「已导出主题「{name}」」，失败 `role=alert` 可读原因，既有写失败提示仍为 `role=alert`）。提示与挂起文件操作由 `AppSurface` 管理：关闭选择浮层/设置、切换屏幕/阅读模式、重新打开选择器、打开编辑器/删除确认或开始新操作时清理；异步结果仅在选择器仍打开时应用；打开导入/导出均不自动选主题。
- **验收与文档**：`tests/headless_theme_files.rs`（7 项，单一 headless 应用接缝）覆盖有效导入/导出往返与槽位不切换/提示生命周期、Android 式 pending 结果轮询、同名递增「副本」不覆盖与内置名冲突、非法/缺失/未知/重复字段/颜色/类别/版本/schema/名称/ID/超大/非法 UTF-8/取消/读取失败整体拒绝、导入设置写失败内存保留与提示、当前颜色导出/清洗/默认/唯一建议文件名/导出写失败/取消/编辑后导出、以及 390×844/360×640（含 300/240pt 键盘 inset）几何/键盘 Return/焦点/Esc 与 390×844/360×640 几何；`tests/headless_a11y.rs::theme_file_import_export_actions_and_notices_pass_accessibility_audit_in_both_themes` 明暗审计导入/导出动作与成功/失败提示。补充协议测试：`tests/theme_file_protocol.rs`（7 项：schema 往返、缺失/未知/重复/类型、全部 30 色非法校验、schema/version/类别/ID/名称规则、64 KiB/UTF-8/JSON 与错误文案、同名副本与 ID 碰撞准备、文件名清洗/默认/唯一）、`tests/saf_protocol.rs::theme_file_wire_status_codes_map_known_and_unknown_safely`、`tests/wire_protocol.rs` 扩展 Kotlin 字面量/请求码唯一且避开 Rune 区间/64 KiB cap 同步。当前全量 **369** 项测试（本环境 368 项通过；既有 `tests/headless_theme.rs::all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit` 数学沙箱 flake 与基线 `ad10f9a` 同现，见审计 §27），148 张主题 golden PNG 逐字节不变（8 张书房根文件 + 140 张上游；导入/导出新控件与提示不在 4 屏基线场景中）；真机 Android 文件选择器/建新文档、SAF 权限/URI、SharedPreferences 持久化、软键盘/IME/TalkBack 与触摸滚动仍 **UNVERIFIED**；工单 08 主题动效运行时/控制见下节，后续即时预览未实现。

## 主题动效运行时与控制（工单 08，已实现）

- **原生轻量范围**：`src/theme.rs` 新增 `ThemeFeaturedMotion`/`ThemeOrnament`，工单 08 仅 `pine-ink`（松风明月，浅色）带 featured 动效描述；`src/theme_motion.rs` 在渲染文档表面（当前预览与阅读模式；后续即时预览复用同一层）绘制静态松枝 SVG 装饰（`assets/theme-motion/title-branch.svg`，1,228 字节自绘项目资产，内嵌 `include_bytes!`，无外部许可/网络依赖）与受控 Rune 循环子树：Gentle 标题装饰 7 花瓣 + 2 雾斑 + 1 轨道旋转/光点脉冲（30 fps）；Full 追加 24 个文档左右边缘粒子 + 4 边缘雾斑，全部使用当前主题 `StudyPalette` 的 `accent`/`accent_surface`/`muted` 派生色；不承诺上游 CSS mask/clip-path/offset-path/SVG dash/canvas 像素级还原（仅记录近似/未实现）。
- **设置与回退**：设置面板新增「主题动效」区：说明行、强度 `role=radio` 三档「轻柔（默认）」「完整」「关闭」，以及四个默认开启、带可访问名称与帮助文本的 `role=switch`：尊重系统减弱动态效果、输入时暂停（末次输入 1.5 秒后恢复）、后台/失焦时暂停、大文件禁用（≥65,536 UTF-8 源字节或 ≥30,000 Unicode 字符）；设置键 `theme_motion_intensity=gentle|full|off` 与 `theme_motion_respect_reduced_motion`/`theme_motion_pause_typing`/`theme_motion_pause_background`/`theme_motion_disable_large_files=true|false` 走既有 `SettingsStore`；缺失/非法值逐字段回退默认（Gentle、四项保护开），未触碰的保护键不写回；写失败保留内存选择。所有新 zh-CN 文案集中在 `src/strings.rs`。
- **策略与保护**：`ThemeMotionRuntime` 缓存文档字节/字符计数（随文档源变化更新一次，不在每帧重新计数）；`plan()` 先判断 featured/渲染表面/Off/大文件/系统减弱动态效果返回 `Static`（不挂载循环，仅静态装饰），其余在后台/失焦或输入暂停时返回 `Frozen`（循环保持精确相位，仅动效子树 `El::time_scale(0.0)`，不阻塞任何输入/UI），否则 `Active`（Gentle/Full）；输入每次重置 1.5 秒 `Tx::wake_at_key` 截止，后台/失焦暂停并在恢复时继续；焦点/可见性来自 `State` 生命周期钩子；非 featured/书房/自定义主题以及库、源码编辑器、设置、主题选择器/缩略图、其他非渲染表面始终 `Static`。
- **验收与文档**：`tests/headless_theme_motion.rs`（8 项，单一 headless 接缝）覆盖设置 UI/角色/可访问名称/帮助文本/键盘 Return 与焦点/390×844 与 360×640 含键盘几何/预设与逐字段回退/持久化；测出主题预览与阅读动效、Gentle/Full/Off/静态装饰；非 featured/书房/自定义/库/设置/选择器/源码编辑器静态；系统减弱动态效果默认静态且关闭保护后恢复循环；输入仅冻结动效子树、1.5 秒恢复、新输入重置截止及交互不受阻；失焦/后台暂停恢复；大文件 65,536 字节与 30,000 字符阈值及以下运行。`tests/theme_motion_protocol.rs`（5 项）为审计列出的纯逻辑补充测试（默认/解析/回退、阈值边界、动效计划矩阵、仅 featured 内置主题带 descriptor、资产大小与内嵌）。`tests/settings_protocol.rs` 扩展 `theme_motion_setters_persist_each_key_and_keep_memory_on_write_failure`。全量 **383** 项测试通过（工单 08 新增 14 项）；148 张主题 golden PNG 中 146 张逐字节不变，仅松风明月 `preview.png`/`blocks.png` 因静态装饰与动效层有意重新生成（全量审计 4,329 文字 / 2,183 边框区域保持通过）。同步 README、`docs/amarkdown-design.md`、`docs/amarkdown-upstream-alignment.md`、`docs/amarkdown-audit.md` §29、`docs/qa-process.md`、`docs/android-wire-protocol.md`、`docs/android-saf-manual-verification.md` §15、`tests/snapshots/theme/README.md`、`GLOSSARY.md`（Theme motion runtime / Featured theme）与 `docs/amarkdown-theme-instant-preview-design.md`。Android 真机性能/FPS/内存/生命周期/视觉与后续 16 套 featured 主题（工单 09）**UNVERIFIED/未实现**；无新增网络/权限/依赖/CSS/WebView。

## Verified facts

经查证而非询问确立：

- **Rune** = anomalyco/rune，原生 GPU 渲染 Rust UI 框架，支持 macOS/Windows/Linux/iOS/Android/Web；**每应用可 headless 运行**（渲染 PNG、导出元素树、脚本化输入），供 agent 验证。
- **Rune kit 组件**：`TextInput`/`TextArea`（包装 `rune::TextEdit`；多行 `TextArea` 默认回车提交，**文档编辑器须 `.return_inserts_newline(true)`**）；虚拟化 `Tree`/`FileTree`（单链折叠、懒加载分支，5 万节点约 0.4ms）；`Table`（10 万+ 行）；**`Markdown` 组件**（feature `markdown`：CommonMark + GFM 表格、`markdown::find` 字节高亮、`MissingImage` 兜底、diff 围栏、80 语言语法高亮、17 种图表；feature `math`：沙箱 `wasmi` 后台渲染 `$…$`/`$$…$$`/`\(...\)`/`\[...\]` 与 `math`/`latex` 围栏，含 `$0.60` 等价格/变量保护与失败源码回退）。
- **Rune 预发布**：README 要求钉住 `dev` 的 rev（`dev` 从不重写）；亦发布 `0.0.0-dev.N` 快照（`rune-ui` 与配套 crate `rune-ui-highlights`/`rune-ui-headless`/`rune-ui-mermaid`/`rune-ui-kit`）。
- **Rune kit feature 默认**：`syntax` 与 `studio` 默认开启；`markdown` 为独立 feature。
- **AutumnMark** = 桌面 Electron 的 MarkText 血统编辑器；单文件嵌入图片/Excalidraw 手绘；扩展语法优雅降级（`/tabs`、`/fold`、`/excalidraw`、增强代码块）。

## Risks

- **Rune 预发布**：API 变动快，rev bump 可能需同步改代码；用 CI headless 渲染兜底。
- **内置 Markdown 可扩展性未定**：若组件不暴露节点钩子，Q3 自定义语法需前后处理而非节点级扩展（Q15 已按此预留）。
- **SAF + JNI 复杂度**：树 URI 持久化、跨进程权限、字节边界编解码均易错；薄 Kotlin shell 需保持最小。SAF 无原子交换/事务：写入替换、自动改名清理与递归删除部分失败只能尽力恢复并如实报错，真机 Provider 行为仍需逐项验证。
- **本地原子替换限制**：`LocalDir::write` 依赖 Linux/Android `renameat2(RENAME_EXCHANGE)` 与 dev/ino 校验；不支持的系统调用/文件系统显式安全失败（`Unwritable`）而非退化为可能复活/覆盖的 rename（非 Linux/Android 的 Unix 对非目录使用硬链接原子不覆盖回退，目录安全失败）；极小外部竞争窗口的恢复为尽力而为。
- **单文件膨胀**：data-URL 图片使 `.md` 变大，Q14 重编码上限是主要缓解。
- **无原生 WYSIWYG**：用户编辑源码而非所见即所得；部分期望 WYSIWYG 的用户可能不满（Q1 已权衡）。
- **软键盘/输入法**：`TextArea` 与 Android IME、焦点、滚动联动是典型坑位。
- **长文档**：v1 整篇渲染，超大笔记打开有布局成本（Q17 已接受并计划测量）。

## Deferred

- **嵌入式手绘图形（Excalidraw 式）**：Q3 选核心集而延后；若后续需要，选一个画布/图表方案（Rune kit 有 mermaid 与 17 种图表可参考）后重开。
- **相机拍照插入**：Q14 选相册+粘贴；如需相机，加权限与采集流程后重开。
- **iOS/Web 目标**：Q7 选 Android 优先；需要时重开（核心已平台无关）。
- **其它应用导入/分享进入 AMarkdown**：P4 已实现向系统分享出站（`ACTION_SEND` `text/plain`）；从其它应用导入/分享进入本应用未在 grilling 中讨论，作为后续功能加入，不改变现有决策。

## Open threads

无未决讨论点（Q5 曾因事实修正重开，已由用户重新选择解决；P4 设置与分享已按确认共识实现，无新 ADR）。
