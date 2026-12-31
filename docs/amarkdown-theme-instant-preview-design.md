# AMarkdown 主题选择与即时预览编辑设计

## Summary

本设计补全两块此前延后的上游能力：**完整主题选择体系**（原 35 套上游静态主题 + 书房明/暗，2026-12-28 用户批准补齐 15 套 featured 主题后为 50 套上游 [18 浅 + 32 深] + 书房明/暗 = 52 preset，离线内置、浅/深主题槽、令牌级自定义主题编辑器与本地 JSON 导入导出、17 套 featured 主题经原型条件通过并确认的原生轻量范围动效）与**即时预览编辑**（把预览页变成默认可直接编辑的渲染编辑面，保留顶部「源码」编辑页与只读阅读模式；完整行内 WYSIWYG 原型 gate 已 FAIL，按锁定退路改为经用户重新确认的**块级即时编辑**：点击任意渲染块打开该块内联源码编辑器并实时重渲染，其他块保持渲染，tabs/fold/增强代码块通过整块源码入口编辑；**工单 10 已解决（基础块级编辑面已完成两轴评审修复）**，**工单 11 已解决（块级结构操作/11 项格式工具栏/12 项斜杠工具已完成两轴评审修复）**，**工单 14 自定义块整块源码入口已解决（两轴评审修复完成）**，工单 12 核心扩展块已在当前分支实现、待评审，工单 13/15 继续开放）。两条纵向切片共用一份设计、按主题优先独立交付；没有生成视觉原型（本轮未触发 Visualize）。

## Terms

权威定义见 `GLOSSARY.md`；本设计新增或修改的术语：

- **Theme preset**：命名、归类为浅色或深色的配色方案（50 套上游 [含 17 套 featured]、书房浅/深或自定义主题），为一个主题槽提供 StudyPalette 与语法色。_Avoid_: skin, color scheme, theme bundle, CSS theme。
- **Theme slot**：浅色或深色主题槽，只保存对应类别的主题；跟随系统同时使用两槽，固定浅/深只用对应槽；在主题选择器点选与当前生效类别不同的卡片会把外观切换为固定到该类别并立即生效。_Avoid_: theme variant, mode pair, light/dark switch。
- **Custom theme**：本地保存的自定义/导入主题，由 13 个 StudyPalette 语义色 + 语法高亮色组成，可离线导入导出为版本化 JSON。_Avoid_: user skin, downloaded theme, online theme, CSS theme。
- **Theme editor**：创建或编辑自定义主题的设置浮层，带实时示例预览与对比度警告。_Avoid_: theme workshop, CSS editor, theme builder。
- **Theme motion**：内置 featured 主题附带的装饰动效，受 Gentle/Full/Off 与四项保护开关约束；自定义主题为静态色板。_Avoid_: theme animation, particles mode, background effects。
- **Instant preview editor**：默认文档编辑面，每个顶层块保持渲染；点击任意标准 Markdown 块打开该块内联源码编辑器并实时重渲染，非活动块保持渲染；tabs/fold/增强代码块通过整块源码入口进入 Source editor。_Avoid_: WYSIWYG, live preview, realtime preview, rich-text editor。
- **Source editor**：顶部「源码」进入的整页原始 Markdown 编辑面，也是自定义块的整块源码入口；共享 EditingSession 自动保存与写作工具。_Avoid_: code mode, raw mode, markdown editor, text editor。
- 同时更新 **Study theme**（不再限定书房配色，而是当前主题 preset、生效外观与文档字号解析出的整套令牌）与 **Settings store**（持久化外观、主题槽、自定义主题与主题动效设置）。

## Why

用户指出 AMarkdown 还缺少上游 AutumnMark 的两项功能：

1. **主题选择**：当前只有书房明/暗两套固定配色（P4 外观模式只能选跟随系统/浅色/深色），无法像上游一样在 Preferences → Theme 中选择多种主题。
2. **即时预览下直接编辑**：当前流程是「只读预览 ↔ 整页 Markdown 源码编辑」，用户希望像上游默认的实时预览编辑器那样，在渲染出的即时预览界面里直接修改内容，而不是每次跳去编辑 Markdown 源码。

用户明确选择了上游完整方向：全部内置主题（原 35 套静态 + 2026-12-28 批准的 15 套 featured 补齐共 50 套上游）、完整主题体系（在线/自定义工坊/动效拆项确认后选择全离线 + 本地 JSON + 令牌编辑器 + 17 套 featured 主题），即时预览编辑（先原型验证完整行内 WYSIWYG；gate FAIL 后按锁定退路改用块级即时编辑并获用户重新确认），全量主题 golden 基线（2026-12-28 后 52 preset × 4 = 208 张）。主题动效原型 gate 为条件通过，用户已确认采用**原生轻量范围**（17 套 featured 主题的原生 Gentle 标题装饰 + 有界 Full 边缘粒子；不承诺上游 CSS mask/canvas 像素级还原）。

## Locked decisions

> 本 grill 没有标记 durable 问题，也没有写 ADR；以下是用户已确认、后续实现不应静默改变的锁定决策（与 Q1–Q29 逐一对应；被否选项与原因一并记录）。

- **两条独立纵向切片，主题先行（Q1 A）**：同一设计文档拆成可独立验收/回滚的两条交付线：①主题选择 ②即时预览编辑；即时预览先做原型 gate。拒绝：只做一个（用户要两个都推进）、合成一次性大切片（风险互相拖累）。
- **主题全集与离线边界（Q2 B / Q3 C→Q8 B / Q9 A；2026-12-28 用户批准范围更新）**：内置不再只有 35 套静态主题 + 书房明/暗 = 37 个类别作用域主题，而是补齐其余 15 套 featured 上游主题（7 浅 + 8 深）后为 **50 套上游主题（18 浅 + 32 深）+ 书房明/暗 = 52 个类别作用域主题**（52 个 theme preset；17 套 featured 全部带动效；既有 35 套相对顺序不变；上游其余 23 套插画/动漫封面主题不纳入）；不破坏离线保证——不做在线目录/下载/在线商店，不新增网络权限与 HTTP 依赖；支持本地主题 JSON 导入导出；自定义主题为**令牌级编辑器**而非 CSS/DevTools/AI 工坊。拒绝：在线商店（需 INTERNET 权限、客户端/缓存/审计改造）、完整 CSS+AI（Rune 无 CSS/WebView 主题引擎且需网络密钥）、只搬默认两套或精选 10 套（用户要全集）。
- **主题保真与对比度（Q11 A / Q18 A / Q28 A）**：主题静态色板映射全应用表面、Markdown 预览/即时编辑、源码编辑器、代码语法、数学块与自定义块；不做主题专属布局/字体。上游主题若在书房 1px 边框/次级文字/代码上达不到现有对比度审计，**最小幅度修正并逐项记录偏差**。内置主题必须通过现行对比度审计（工单 10 后每主题 115 文字 / 61 边框区域，全 52 主题 208 张共 **5,980 文字 / 3,172 边框区域**，书房 8 张子集 230 / 122；工单 14 后每主题 **118 / 61**、全量 **6,136 / 3,172**、书房 **236 / 122**——`blocks` 场景每块新增 1 个「源码」文字区域；工单 09 历史计数为每主题 117/59、全量 6,084/3,068、书房 234/118；工单 05 时 37 主题/148 张的 4,329/2,183 为更早历史快照）；自定义主题只严格校验格式/字段并实时显示对比度**警告**，仍允许保存和应用。
- **外观模式与槽位（Q4 A / Q22 A）**：保留现有「跟随系统 / 浅色 / 深色」三模式；跟随系统分别使用浅色槽+深色槽，固定浅/深只使用对应槽；书房浅色/深色仍是默认；槽内只允许对应类别主题（浅槽只列浅色类别，深槽只列深色类别）。自定义主题从当前主题复制（继承类别）或新建空白时选择类别，只出现在该类别选择器。
- **主题选择与编辑 UI（Q5 A / Q23 A / Q24 A）**：设置面板新增「主题」入口，打开独立 `StudySheet` 主题选择浮层，按浅色/深色分组显示卡片（名称、色板缩略预览、当前勾选）；点选写入对应类别槽并关闭返回设置；若所选类别与当前生效外观不同（例如固定浅色时选择深色卡片），同时把外观模式切换到该类别（固定深/浅）并持久化，使所选主题立即生效；选择当前已生效类别保持原模式（含跟随系统）。主题编辑器带固定小型真实示例卡（标题、正文、次级文字、强调按钮、链接、列表、代码块、边框），随编辑即时刷新。严格整份 JSON 校验（schema/名称/类别/颜色/语法色），任何错误整体拒绝并显示可读原因；同名导入自动生成带「副本」后缀的新名称，不覆盖现有主题。
- **主题 JSON 导入导出（Q19 A）**：系统文件选择器（SAF `ACTION_OPEN_DOCUMENT` / `ACTION_CREATE_DOCUMENT`）导入/导出 `.json` 主题文件；扩展 Kotlin/SAF 桥且不新增存储权限；headless 用可注入文件缝模拟。设备选择器行为保持 UNVERIFIED。
- **全量主题快照（Q17 B → Q21 A；2026-12-28 用户批准范围更新）**：52 个主题 × 现有 4 屏（library / preview / edit-palette / blocks）= **208 张 golden PNG**（书房浅/深对应既有 8 张不变，既有上游 35×4=140 张中原 138 张逐字节不变、`violet-diary` preview/blocks 2 张因新接入动效有意更新，新增 15×4=60 张）；所有主题另做程序化令牌/对比度/几何/无障碍检查。拒绝：每主题 8 屏 416 张（无对应第 5–8 屏）、只做 104 张（漏 edit-palette/blocks 像素回归）。（工单 05 时 37 主题/148 张为历史快照。）
- **主题动效（Q10 C / Q20 A / Q29 A，原型条件通过后已确认原生轻量范围；2026-12-28 补齐 15 套主题并全部接入）**：面向上游 **17 套 featured 主题**实现 Rune 渲染器驱动（原生循环）的 **Gentle 标题装饰 + 有界 Full 边缘粒子**，每套配一个项目自绘静态 SVG 装饰（17 个，合计 29,916 字节，无上游素材复制/外部许可），保留完整控制面：Gentle（默认）/ Full / Off 三档 + 四项保护开关（尊重系统减弱动态效果、输入暂停后 1.5 秒恢复、后台暂停默认开启；大文件禁用 ≥64 KiB UTF-8 源字节或 ≥30,000 字符为可选、默认关闭以在 virtualized 大文档保留动效，见审计 §45）。原型验证帧调度（30fps、next wake≈33.3ms）、`El::time_scale` 冻结/恢复、四保护、字体/主题/素材解码与体积；上游 CSS mask/clip-path/offset-path/SVG dash/canvas 效果不承诺像素级还原（视为近似或范围外，逐主题清单见研究笔记与审计 §30），其余 23 套插画/动漫封面主题不纳入。动效只在渲染文档表面（预览/即时预览/阅读）显示，源码编辑器/设置/主题缩略图/静态导出保持静态；自定义主题只做静态色板。原型报告 `docs/research/theme-motion-prototype.md`；Android 真机性能/视觉仍 UNVERIFIED。
- **即时预览编辑模型（块级退路已确认，替代 Q14 B / Q15 A 的行内模型；工单 10 已解决基础面）**：预览页本身成为默认即时预览编辑面；每个顶层渲染块保持渲染，点击标准 Markdown 块打开该块内联源码编辑器并实时重渲染，非活动块保持渲染、不跳整页源码；活动块显示该块 Markdown 源，离开后回到渲染外观。工单 10 交付范围：标题/段落/列表/待办/引用/代码等标准块（含表格/数学/图片/分割线/HTML 基础扫描与安全降级）、内联选区/删除/复制粘贴/IME/撤销重做经共享 `EditingSession`、自动保存/失败草稿/重试/阻止导航、模式切换选区/块偏移与滚动定位、阅读模式只读、新笔记空块、主题/外观切换保留活动块与草稿；tabs/fold/增强代码块保持既有渲染交互并在工单 10 不做内联编辑；工单 14 已补齐每块「源码」整块入口（不打开内联编辑器，Source 精确定位/滚动/返回保持，见 §32）；工单 11 已解决活动块内 Enter/Backspace 结构操作、Markdown 快捷前缀/格式工具栏/斜杠（两轴评审修复完成，见 §33）。表格/数学/图片/TOC 核心块深度（工单 12）已在当前分支实现待评审：表格/数学/图片/`[TOC]` 接入标准可编辑块、活动源实时重渲染并写回共享 `EditingSession`，TOC 保留嵌套链接跳转并提供「编辑目录」入口/空白轻点、空状态可编辑与阅读隐藏入口（详见 `docs/amarkdown-design.md` 与审计 §47）；即时预览查找替换（工单 13）、最终全量整合/刷新（工单 15）仍按后续工单开放。顶部保留「源码」按钮进入 Source editor；阅读模式保持只读并隐藏编辑入口。
- **完整行内 WYSIWYG 原型 gate（已 FAIL，块级退路已获重新确认）**：独立原型 `prototypes/wysiwyg/` 于 2026-12-26 实测失败（报告 `docs/research/wysiwyg-prototype.md`，提交 `72bfa99`）：Rune kit `Markdown` 仅渲染、无编辑/源↔渲染偏移映射；`TextArea` + concealing 仅支持纯文本子集且缺少表格/任务复选框/块图片/数学/TOC/自定义块；动态揭示活动标记破坏隐藏标记光标与复制语义。退路原型验证点击块→块内联源码编辑器→实时重渲染→自动保存/失败保留草稿可行。用户已确认采用**块级即时编辑**并据此更新规格与工单，不再实现完整行内 WYSIWYG。

## Routine choices

其余已答问题（均记录决定，不再重开）：

- **Q3 / Q10 / Q20 的拆分结果**：Q3 选择完整上游主题体系的意向，经 q8–q10、q20 落地为离线内置 50 套上游主题（原 35 套 + 2026-12-28 批准补齐 15 套 featured）+ 本地 JSON 自定义 + 17 套 featured 原生轻量动效（原型条件通过并确认范围）；在线目录、CSS/AI 工坊、DevTools、其余 23 套插画主题及完整上游 CSS/canvas 动效不进入本次交付。
- **Q7 / Q13 / Q16 的模式关系**：即时预览为默认编辑面；Source editor 保留但不再是默认；自定义块通过「源码」按钮定位进入 Source editor 后返回。
- **Q15 行内标记（已被原型 gate FAIL 取代）**：不实现渲染文本内的隐藏行内标记编辑；块级即时编辑中活动块显示该块 Markdown 源、非活动块保持渲染外观。
- **Q25 结构编辑（工单 11 已解决）**：块级语义——活动块内联源码编辑器中的 Enter/Backspace 与 Markdown 快捷前缀（`# `、`- `、`> `、``` 等）经实时重解析/重渲染生效（单 Enter 软换行、空行拆段、续列表/改标题/增删前缀，字面代码/数学/HTML 块保持普通换行与单字符删除，空列表项退出到新段落，CRLF 保持），11 项格式工具栏与 12 项斜杠操作活动块源码选区/插入点并复用 `format.rs`/`palette.rs`/`EditingSession`（pending IME 先提交、自定义块关闭内联编辑器并保留尾随文本），撤销/重做覆盖全部变更。
- **Q27 点击与切换**：单击已渲染块打开该块内联源码编辑器并定位/滚动该块；即时预览↔源码切换尽量保留活动块/块内选区或块偏移并滚动同一块，越界回退块首/末尾。
- **Q29 动效控制**：完整上游三档 + 四保护开关（三项保护默认开启，大文件禁用可选默认关闭，2026-12-31 调整见审计 §45），设置入口仍在主题相关设置内。

## Verified facts

- 上游 AutumnMark 文档（本地快照 `/tmp/opencode/autumnmark-docs`，根 `package.json` 版本 `0.32.16`）列出 **11 套浅色 + 24 套深色 = 35 套静态内置主题**，默认浅色 `松风明月`（id `pine-ink`）、默认深色 `暮紫日记`（id `violet-diary`）；上游 `featuredThemes` 共 40 套，前 17 套为核心 featured 主题（含 `pine-ink`/`violet-diary`），其余 23 套为带封面美术的插画/动漫主题（不纳入）。上游主题还包含在线主题、自定义 CSS/Chromium DevTools/AI 工坊、动效保护开关。**2026-12-28 用户批准**补齐 15 套缺失 featured 主题（7 浅 + 8 深）并全部接入动效，内置目录因此为 50 套上游（18 浅 + 32 深）+ 书房浅/深 = 52 preset。
- 上游 35 套静态清单（工单 04 固定，工单 09 后仍全部保留）：
  - 浅色（11）：Ayu Light、Catppuccin Latte、Everforest Light、GitBook Teal、Graphite Light、Gruvbox Light、松风明月、Rosé Pine Dawn、Solarized Light、Tokyo Night Light、Ulysses Light。
  - 深色（24）：暮紫日记、Ayu Dark、Ayu Mirage、Cadmium Dark、Catppuccin Mocha、cyberdream、Dracula、Everforest Dark、Gruvbox Dark、Horizon Dark、Kanagawa、Material Dark、Monokai Pro、Nightfox、Nord、One Dark、Oxocarbon Dark、Palenight、Rosé Pine、Rosé Pine Moon、Solarized Dark、Synthwave '84、Tokyo Night、Tokyo Night Storm。
- 当前 `StudyPalette` 有 **13 个语义色**（canvas、paper、ink、muted、border、accent、accent_surface、on_accent、code_bg、code_ink、code_muted、code_highlight、diff_removed）；`StudyTheme::for_theme` 保留书房兼容入口，`StudyTheme::resolve`/`for_preset` 解析任意主题槽 preset；`SettingsStore` 是键值字符串接口；主题 golden 覆盖 **52 preset × 4 屏 = 208 张**（书房 8 张 + 上游 200 张；工单 05 时 37/148 为历史快照）。
- 当前应用 Manifest 无 `INTERNET`/存储 `<uses-permission>`，`tests/offline_audit.rs` 禁止网络客户端依赖及网络权限；当前没有 WebView/CSS 主题引擎依赖。
- 设计/实现初期 Rune 栈（rev `fe9b5cf`；2026-12-30 已升级到 `0fd8df2`，见审计 §34）提供只读 Markdown 渲染、`TextArea`/`TextEdit` 纯文本编辑、自定义 fence 与 `BlockView`；没有现成富文本 WYSIWYG 编辑器或 CSS/WebView 主题层。工单 10 的块级编辑面只用 `TextArea` 承载活动块 Markdown 源并通过 `EditingSession::replace_range` 最小替换写回共享源码；未引入富文本/WYSIWYG 编辑或第二份文档缓冲。主题动效原型（`prototypes/theme-motion/`）条件通过：原生循环可驱动标题装饰/有界边缘粒子、30fps 调度与四保护均实测通过，但 Rune 循环只覆盖 opacity/scale/translate/rotate/easing 子集，无法直接执行上游 CSS mask/clip-path/offset-path/SVG dash/canvas；Android 真机仍 UNVERIFIED。
- 当前单 headless app seam（`tests/common` + `app_spec`/`app_with_state`）与 208 张主题 golden 的测试方案可行但显著增加基线体积/CI 时长；工单 04 已对原 37 preset 做程序化令牌/对比度/全表面/无障碍审计；工单 05 提交 148 张全主题 golden；工单 09 扩展为 **52 preset / 208 张 golden**，联合 PNG 审计为 **6,084 文字 / 3,068 边框区域**（8 张书房子集仍为 234 文字 / 118 边框区域）；工单 10 刷新 104 张（52 preview + 52 blocks = 4 张书房根文件 + 100 张上游），其余 104 张 library/edit-palette（4 张书房根文件 + 100 张上游）不变，审计保持 **5,980 文字 / 3,172 边框区域**（书房 230 / 122），全量 **418** 项测试；工单 14 仅刷新 52 张 `blocks.png`（2 张书房根文件 + 50 张上游），其余 156 张（52 preview + 52 library + 52 edit-palette：2 张书房根文件 + 50 张上游各场景）逐字节不变，审计 **6,136 文字 / 3,172 边框区域**（每主题 118/61，blocks 22/10；书房 236 / 122），工单 14 初始分支全量 **424** 项测试、两轴评审修复分支（`fix/14-review`）**431** 项（+4 `headless_instant_preview` +1 `headless_code_blocks` +2 `src/blocks.rs` 单元）；工单 11 初次落地新增 10 项集成 + 3 项单元测试至 **431**（分支快照），两轴评审修复新增 5 项集成 + 2 项单元测试至合并树 **444** 项（424 + 13 + 7）；合并工单 14 评审修复后当前合并树 **451** 项（444 + 7），208 张 golden 逐字节不变、审计保持 6,136/3,172（工单 11 分支快照 5,980/3,172，见审计 §32/§33）。
- 工单 08 已实现主题动效运行时与控制面：`src/theme_motion.rs` + `ThemeFeaturedMotion`/`ThemeOrnament`；工单 09 按 2026-12-28 用户批准补齐 15 套 featured 主题，**全部 17 套 featured 主题**均带 `ThemeOrnament`，共 17 个项目自绘 SVG（`assets/theme-motion/`，保留 1,228 字节 `title-branch.svg` + 16 个新增 1,519–2,275 字节，合计 29,916 字节）与渲染器 30 fps 有界 Rune 循环（Gentle 标题装饰 7 花瓣/2 雾斑/轨道；Full 追加 24 边缘粒子/4 边缘雾斑，颜色取自主题 palette），设置面板含「主题动效」强度 radio 与四保护 switch（默认 Gentle + 四开；`theme_motion_*` 键经既有设置桥、非法逐字段回退），输入暂停仅冻结动效子树、末次输入 1.5 s 重置恢复，减弱动效/失焦与后台/大文件（≥65,536 字节或 ≥30,000 字符）保护与静态降级全部在单一 headless 接缝验收（`tests/headless_theme_motion.rs` 11 项，含全 17 featured 解码/预览 blocks/阅读/三字号/双视口、全 33 非 featured+书房+自定义静态、四保护一致与 300/240pt 键盘 inset 几何；`tests/theme_motion_protocol.rs` 5 项）。工单 09 时全量 **387** 项测试通过，208 张主题 golden 中 146 张先前基线逐字节不变、新增 15 套 featured 60 张、暮紫日记 `preview.png`/`blocks.png` 因新接入动效有意更新（`pine-ink` 的 2 张与 60 张新增预览亦含装饰；内嵌夹具图 y=1225 的 10 像素取整副作用与根因见快照 README）；首次 17 个 SVG 解码宿主测量约 1 ms/个、Android 真机耗时 UNVERIFIED；其余 23 套插画/动漫主题不纳入，Android 真机性能/视觉仍 UNVERIFIED。

## Risks

1. **完整行内 WYSIWYG gate 已失败（已缓解）**：Q14 B 完整产品等价原型实测 FAIL；按 Q12 A 锁定退路改为**块级即时编辑**并已获用户重新确认。工单 10 已解决（顶层块扫描器/精确字节范围/活动块局部字段模型 + 最小替换写回共享 `EditingSession`/预览顶栏源码入口/阅读只读/新笔记空块/模式切换定位/共享撤销跨块重定位/转换前提交 IME/非活动块 `rune::memo` 稳定复用与长文档 headless 节点/子树验证/104 张 golden 刷新，当时 418 项测试通过，见 `docs/amarkdown-audit.md` §31）；工单 11 已解决活动块结构编辑、11 项格式工具栏与 12 项斜杠（含图片/自定义块/新块）、共享撤销/失败草稿、pending IME 提交、字面块保护/空项退段/CRLF 与活动态 a11y/几何/长文档验收（初次分支 431 项、评审修复后合并树 444 项测试通过、208 张 golden 不变，见审计 §33）；工单 14 已补齐自定义块整块「源码」入口（逐块互异可读名称、Source 精确范围选区/块首滚动/无内联编辑、返回同块与活动块/草稿/焦点保持，见 §32）；合并树当前 451 项测试（工单 14 评审修复分支 431 项、工单 11 评审修复合并树 444 项；合并树 451 项未重跑全量覆盖率/CRAP）、6,136/3,172 审计。后续工单 12–13/15 仍需按正式工单验收长文档设备端性能与核心块深度（Android 真机长文档输入延迟/FPS/内存保持 UNVERIFIED）。
2. **17 套 featured 主题动效范围（已缓解为轻量原生范围；工单 08 落地运行时，工单 09 已补齐 15 套新增主题并接入全部 17 套）**：按确认范围只做渲染器驱动的 Gentle 标题装饰 + 有界 Full 边缘粒子；上游 CSS mask/clip-path/offset-path/SVG dash/canvas/路径形变效果仅近似或不做，逐主题近似/归属记录在 `docs/research/theme-motion-prototype.md` + 审计 §30；资产只使用项目自绘小型 SVG（17 个合计 29,916 字节，无上游素材复制/第三方许可）；Android 真机 FPS/内存/生命周期/电池/首次解码仍 UNVERIFIED，需设备烟测（`docs/android-saf-manual-verification.md` §16）。
3. **50 套主题色板提取与对比度修正**：上游 CSS/桌面语义到 StudyPalette/语法色的映射可能存在无法直接映射的 token（阴影、渐变、装饰）；q11 最小修正会引入与上游的可见差异，已记录逐主题偏差表（388 + 42 = 430 项）并提供验收预览；15 套 featured 无 prismjs 文件，语法色按语义 fallback 记录。
4. **208 张 golden PNG**：基线体积与主题回归测试时间继续增加（工单 09 新增 60 张 + 更新 2 张，命名为 `upstream/<category>/<preset-id>/<scene>.png`；当前 208 张总大小见快照 README）；每个主题在明/暗类别只渲染一次，后续视觉改动仍需逐字节审查，避免评审噪声。
5. **自定义主题安全与一致性**：本地 JSON 需严格 schema/大小/字段/颜色校验，防止坏数据/超大文件阻塞 UI；SAF 文件选择器与自定义主题存储/迁移在真机仍为 UNVERIFIED；自定义主题对比度只警告不阻断可能产生低可访问性主题。
6. **离线约束与主题体系**：在线主题/CSS/AI 工坊已裁掉；若后续重新引入需新增网络权限、WebView/CSS 引擎与安全评估，不能绕过 `offline_audit` 静默加入。
7. **模式复杂度**：默认即时预览 + Source editor + 阅读模式 + 共享对话框/查找替换/大纲/斜杠/格式工具栏，任何焦点/键盘 inset/自动保存/导航阻塞回归都会影响当前 6,136/3,172 审计与 451 项测试（工单 14 初始 424 / 6,136·3,172、工单 14 评审修复分支 431、工单 11 初次分支 431 / 5,980·3,172、工单 11 评审修复合并树 444、合并树 451、工单 10 时 418 / 5,980·3,172、工单 09 时 6,084/3,068 与 387 项）；所有新增 UI 必须走同一 headless seam 并保持无内部 key/无硬编码期望主题 hex（测试自定义主题 fixture 输入色值除外）。
8. **主题槽分辨率与迁移**：旧安装没有主题槽/自定义主题键，需默认回退书房浅/深；删除当前自定义主题需回退对应类别书房；非法/缺失设置逐字段回退；主题动效设置非法值回退默认 Gentle/全开。

## Deferred

- 在线主题目录/下载/更新（需要网络权限、HTTP 客户端、证书/缓存/回退、offline audit 改造；重开条件：用户明确接受新网络权限与安全设计）。
- 完整上游自定义 CSS 编辑器 + Chromium DevTools + AI assistant 主题工坊（需要 WebView/CSS 引擎、外部 API key/网络；重开条件：单独可行性原型与安全/隐私评估通过）。
- 自定义块（tabs/fold/增强代码块）的嵌套行内即时编辑（Q13 A 首版只做整块源码入口；重开条件：核心即时预览稳定后再深化）。
- 在线/自定义主题的动效与上游 CSS mask/clip-path/offset-path/SVG dash/canvas 的完整还原（自定义主题静态；17 套 featured 动效采用经确认的原生轻量范围；重开条件：新增原型与性能/设备验证并通过范围确认）。

## Open threads

- 技术可行性 gate 均已完成：Q14 B 完整行内 WYSIWYG 原型 **FAIL**（2026-12-26，`docs/research/wysiwyg-prototype.md`），用户已确认采用锁定退路**块级即时编辑**并更新规格/工单；Q20 A 主题动效原型**条件通过**（`docs/research/theme-motion-prototype.md`，提交 `8a5c90c`），用户已确认采用**原生轻量范围**（17 套 featured 主题 Gentle 标题装饰 + 有界 Full 边缘粒子，四保护与三档强度；不承诺上游 CSS/canvas 像素级完整还原）；Android 真机性能/视觉仍 UNVERIFIED。
- 本 grill 的决策全部记录在本文与 `GLOSSARY.md`，含两项 gate 结果与重新确认；无未答复问题、无未写入的 ADR。
- 工单 08 交付原生轻量动效运行时/控制面/首套 `pine-ink` featured 主题（当时 8 项 headless 验收 + 5 项补充协议、全量 383 项测试、146/148 golden PNG 逐字节不变 + 2 张松风明月有意更新；历史快照）。
- 工单 09（2026-12-28 用户批准补齐 15 套 featured 主题）已实现 52 preset（50 上游 + 书房浅/深）与全部 17 套 featured 主题动效：17 个自绘 SVG 合计 29,916 字节；新增 42 项对比度偏差（总 430）；`tests/headless_theme_motion.rs` 11 项、`tests/theme_motion_protocol.rs` 5 项及 52 目录/208 张 golden PNG/6,084 文字·3,068 边框审计；全量 387 项测试通过，146 张先前基线逐字节不变 + 60 张新增 + 2 张暮紫日记 preview/blocks 有意更新（最终验证见 `docs/amarkdown-audit.md` §30）。工单 09 经两轴评审修复后关闭（`resolved`，报告归档 `.scratch/theme-instant-preview/reviews/09-{standards,spec}.md`）；Android 真机 52 主题/17 featured 动效性能/解码/字号/IME/TalkBack 仍 **UNVERIFIED**（`docs/android-saf-manual-verification.md` §16）。
- 工单 10（块级即时预览编辑基础面，已解决）：`src/instant.rs` 顶层标准 Markdown 块扫描/精确字节范围/活动块局部编辑状态与 12 项单元测试（含 `\[...\]` 显示数学、引用定义收集、源码差异偏移映射与跨块重定位），`src/blocks.rs` 仅新增 `instant_*` 转发辅助（不改既有解析函数/Block 结构），`src/view.rs` 默认即时预览（可点击 `article` 块、非活动块 `rune::memo` 缓存/节点稳定、跨块引用定义上下文、非活动文本可选可复制、活动内联源码卡 + 实时重渲染、固定顶栏 Tab 顺序）、阅读模式只读整篇渲染与自定义块/HTML 降级，`src/app.rs`/`src/session.rs` 共享撤销重做（源码差异映射活动块与选区）/转换前结束 IME 并提交局部编辑/选区/模式切换定位/自动保存与草稿语义，活动块变成自定义块/多块时干净关闭恢复渲染，新空笔记进入即时预览空块；`tests/headless_instant_preview.rs` 19 项验收（含 390×844/360×640/键盘 inset/长文档非活动块子树/节点/几何稳定/IME 与转换提交/剪贴板/失败保存与换笔记阻止/真实主题槽切换/双主题无障碍/未换行代码块点按与横滑滚动/共享撤销跨块偏移/自定义块边界/引用定义/文本选择与内部点击），全量当时 **418** 项测试通过（工单 09 时 387；当前合并树 451 项见下三节工单 11/14 记录（工单 14 初始 424、工单 14 评审修复分支 431、工单 11 初次分支 431、工单 11 评审修复 444、合并树 451））；104 张 golden（52 `preview` + 52 `blocks` = 4 张书房根文件 + 100 张上游）因移除「编辑」FAB 文字、顶栏「源码」按钮与标准块包装/留白有意刷新，104 张 `library`/`edit-palette`（4 张书房根文件 + 100 张上游）逐字节不变，审计保持 5,980 文字 / 3,172 边框（每主题 115/61，书房 230/122；详见 `docs/amarkdown-audit.md` §31）；两轴评审报告归档 `.scratch/theme-instant-preview/reviews/10-{standards,spec}.md`；工单 11 已解决，工单 12–15 仍 open（最新状态见下节）；Android 真机触摸/IME/性能 **UNVERIFIED**（`docs/android-saf-manual-verification.md` §17）。
- 工单 14（即时预览自定义块整块源码入口，已解决）：`src/blocks.rs` 为 `Block` 记录精确源码 `range`（不含闭行末尾换行；新增 CRLF/BOM/EOF/空行/缩进/相邻/嵌套块范围单元测试），`src/instant.rs` 增加自定义块 Source 返回状态（范围/源码快照/活动块选区）并用 `source_change` 映射回当前块；`enter_custom_block_source` 在提交未决 IME/局部编辑后按稳定 id+类型重解析当前块范围（防 blur/focus 提前提交导致陈旧偏移），返回时对删除/移动的自定义块确定性回退到最近剩余自定义块或无自定义块时的普通源码位置恢复，活动标准块被删除时重开最近可编辑标准块；`src/view.rs` 为即时预览中 tabs/fold/增强代码块各显示紧凑可聚焦「源码」按钮（逐块可区分的 `源码：{kind} {ordinal}` 名称、`strings::CUSTOM_SOURCE_HELP`、主题/字号 token，阅读模式隐藏；无标题增强代码块在无源码入口时保留左对齐语言标签），`src/app.rs` 精确选中块范围并聚焦 Source、返回滚动/聚焦同块或恢复原活动块草稿；tabs/fold/增强代码块交互保持且不做内联编辑。`tests/headless_instant_preview.rs` 现 **29** 项（工单 14 初始 6 项 + 两轴评审修复 4 项：未决 IME 提交后映射、删除/移动回退、活动块删除回退、键盘 inset/安全区按钮与 Source 光标几何）；`tests/headless_code_blocks.rs` 更新容纳「源码」按钮并新增无/有标题头部预览/阅读对齐测试（17 项）；`src/blocks.rs` 单元测试增至 9 项。208 张 golden 仅 **52 张 `blocks.png`** 有意刷新（2 张书房根文件 + 50 张上游；两轴评审修复后 208 张与 `8b5ce90` 逐字节一致），其余 **156 张**（52 preview + 52 library + 52 edit-palette：2 张书房根文件 + 50 张上游各场景）逐字节不变；精确像素分带与次级重排原因见快照 README，审计 **6,136 文字 / 3,172 边框区域**（每主题 118/61，blocks 22/10；书房 8 张 236/122；详见 `docs/amarkdown-audit.md` §32）；工单 14 评审修复分支 **431** 项测试全部通过（评审修复后全量覆盖率运行 40 套件、0 failed/0 ignored；合并树静态 **451** 项；见审计 §32）；工单 14 状态 `resolved`（初始实现合并于 `8b5ce90`，评审修复在 `fix/14-review` 分支，未推送）；Android 真机触摸/源码滚动选区/软键盘/IME/性能/TalkBack **UNVERIFIED**（`docs/android-saf-manual-verification.md` §18）。
- 工单 11（即时预览块级结构操作与写作工具，已解决）：`src/instant.rs` 活动块局部 `smart_enter`/`smart_backspace`/`apply_format_local`/`insert_local`/`reconcile_active` 与撤销空白待续重同步，两轴评审修复补齐字面块/围栏上下文保护、空列表项退段、pending IME 先提交、CRLF 与共享列表/任务前缀语法（`src/blocks.rs` 单一解析）、自定义块尾随文本安全关闭；`src/editor.rs` 抽出共享 `format_toolbar`/`slash_trigger`/`image_error_banner`，即时预览活动块卡片内嵌同一 11 项工具栏、右下角 `/` 按钮打开同一分组滚动 12 项斜杠面板；`src/app.rs`/`src/surface.rs` 将 11 项格式、12 项斜杠（含图片 picker/剪贴板粘贴写入活动块、自定义块生成并关闭内联编辑）接入活动块选区/插入点与同一 `EditingSession` 撤销/自动保存/失败草稿/重试/阻止导航；`tests/headless_instant_writing.rs` 15 项验收（结构/Enter/Backspace/前缀、11 项格式、12 项斜杠含图片/自定义块、选区插入撤销重做、pending IME、字面代码块、空项退段、CRLF、图片失败/粘贴、隐藏工具、写失败阻止导航、390×844/360×640+键盘 inset a11y、长文档）+ `src/instant.rs` 4 项新单元测试（共16）+ `src/blocks.rs` 1 项共享语法单元测试（共8）；工单 11 初次分支全量 **431** 项、两轴评审修复后当前合并树 **444** 项测试通过，208 张主题 golden PNG 逐字节不变（活动态工具不在默认静态场景），当前联合审计 6,136/3,172（分支快照 5,980/3,172、书房 236/122，详见 `docs/amarkdown-audit.md` §33）；评审报告归档 `.scratch/theme-instant-preview/reviews/11-{standards,spec}.md`，Android 真机项仍 **UNVERIFIED**（`docs/android-saf-manual-verification.md` §19）。
