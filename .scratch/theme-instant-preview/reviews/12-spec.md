# 工单 12（即时预览核心扩展块）Spec 轴评审

- 评审范围：`97c6b8e..399dd71`（合并提交 `399dd71`，内容实现 `529c302` + 文档/追踪 `89b461e`）
- 对照：`.scratch/theme-instant-preview/issues/12-instant-preview-core-blocks.md`、`.scratch/theme-instant-preview/spec.md`（用户故事 42–61、即时预览架构决策、测试决策、范围/关键约束）
- 方式：只读静态检查 + 复用作者留存的验证日志 + 运行 `python3 scripts/check-docs.py`（未修改仓库文件；未重跑重型测试套件，下文日志数据均来自 `/tmp/opencode/t12-*.log` 并已核对）
- **Verdict：PASS WITH ISSUES**（核心验收基本达成、测试与文档大体诚实，但存在一个 TOC 活动编辑器的真实边界缺陷，以及若干测试/文档小缺口）

---

## 1. 逐项验收对照

### 1.1 表格块（非活动 GFM 渲染 / 点击打开内联 Markdown 表源 / 实时重渲染 / 写回）

**PASS**

- 表格块由既有标准块扫描识别（`src/instant.rs:1327`），作为 `PreviewSlot::Standard` 使用既有 `markdown_rendered` 路径渲染，无解析器重写（`src/instant.rs:170-183`，`src/view.rs:845-863`）；本工单未改动表格解析逻辑，仅在 `tests/headless_instant_core_blocks.rs` 补齐验收。
- 非活动态断言了真实 `role=table`、2 个 `columnheader`、单元格可见文本、不泄漏 `| --- |` 源码、宽度不溢出（`tests/headless_instant_core_blocks.rs:147-183`）。
- 点击后活动卡片内 TextArea 文本精确等于 Markdown 表源（`tests/...:185-191`），键盘替换表源后实时渲染新表且旧单元格消失（`:197-206`），0.8s 防抖后磁盘字节精确写回（`:207-214`），「完成」后恢复为渲染表格（`:215-224`）。
- 活动编辑写回走共享 `EditingSession`（`src/instant.rs:900-917`、`src/app.rs:1108-1124`）。

### 1.2 行内与显示数学（现有数学客户端 / 主题 / 字号；TeX 源编辑实时重渲染；异步未就绪/失败源回退）

**PASS**

- 非活动态沿用既有 `markdown_rendered` + `rune_kit::math::collect`（`src/view.rs:689-693`、`src/view.rs:1289-1304` 未改），未引入第二套数学渲染。
- 测试以转义控制文档对比段落的 `text_size` 断言行内数学确实经数学客户端叠加渲染，并断言显示数学生成带 TeX 可访问名的 `img`，同时保留行内 TeX 源可读（`tests/headless_instant_core_blocks.rs:228-288`）。
- 行内数学所在段落块与多行显示数学块都可作为独立块激活，编辑器精确显示 TeX 源（`:290-296`、`:352-357`），实时重渲染与磁盘写回均有断言（`:296-331`、`:358-374`）。
- 失败数学在非活动与活动的源回退都有测试（`:446-501`）：失败时不生成 math bitmap、活动实时预览保留 `\notacommand{y}` 源文本、文档不变。

### 1.3 图片占位 / 嵌入图片（data URL、Markdown 源、嵌入流程替换写回、alt/文件名行为）

**PASS**

- 非活动态沿用既有 `markdown_rendered` 的 `images` 注册表、`missing_image(AltText)` 与 20pt 圆角/主题 hairline 图片框（`src/view.rs:1287-1294`）；测试断言 data URL 解码图片以内容尺寸渲染、半径 20、边框色取自 `StudyTheme` 令牌、缺失图片为紧凑占位且 alt 文字在占位框内（`tests/headless_instant_core_blocks.rs:516-564`）。
- 点击图片块打开包含完整 data URL 的 Markdown 图片源（`:566-577`）。
- 嵌入替换：`src/app.rs:1647-1655` 检测到当前活动块是 `InstantBlockKind::Image` 时，先提交 pending 编辑，再 `replace_all_local(markdown)` 整块替换（`src/instant.rs:570-580`），然后走统一提交；非图片块仍走原 `insert_snippet_on_preview`（`src/app.rs:1656-1658`），未改变既有插入语义。
- 测试验证通过 slash 面板图片项 + fake picker 替换后旧 alt/data URL 完全消失、生成 JPEG data URL、0.8s 后写回预期字节、alt 使用清洗后的文件名 `fresh photo.png`（原 `fresh]photo.png`），且完成后恢复渲染（`tests/...:564-626`）；占位图片改 alt 也写回（`:628-641`）。

### 1.4 `[TOC]`（非活动可点击嵌套目录跳转 / 点击打开源码编辑 / 源文变化刷新 / 无标题空状态）

**PASS WITH ISSUES（存在真实边界缺陷，见 2.1）**

- 结构接入：`BlockKind::Toc` 范围去掉行尾换行（`src/blocks.rs:514-521`），在 `PreviewModel::build` 中作为标准槽 `PreviewSlot::Standard` + `InstantBlockKind::Toc`（`src/instant.rs:184-198`），`editable_blocks` 同样包含 TOC（`src/instant.rs:1407-1421`）；未改 Markdown 解析器/BlockView 结构。
- 非活动态：`instant_block_item_source` 对 TOC 渲染 `toc_block(..., editable=true)`（`src/view.rs:836-837`），保留原有嵌套 `list`/`listitem` 与每个标题的跳转按钮（`src/view.rs:1109-1169`）；测试断言列表嵌套 1 个、标题入口可聚焦且带 `TOC_JUMP_HELP`、不泄漏字面 `[TOC]`（`tests/headless_instant_core_blocks.rs:645-681`）。既有 `tests/headless_outline.rs:405-491` 继续验证点击标题确实把远处标题滚入视口，并在本次完整回归中通过。
- 编辑入口：`toc_editable_block` 在列表外提供可见可聚焦「编辑目录」按钮（role=button、label/help 来自 `src/strings.rs:241-246`），并保留外层 article 空白区域的点击激活（`src/view.rs:1199-1235`、`src/view.rs:866-879`）；测试覆盖「编辑目录」点击、空白轻点、焦点回到渲染块、点击标题链接不误开编辑器（`tests/...:695-747`）。
- 阅读模式：`render_reading_blocks` 走 `toc_block(..., false)`（`src/view.rs:537`），不渲染编辑入口但保留标题链接；测试断言阅读模式 `TOC_EDIT` 缺失、标题按钮存在（`tests/...:683-694`）。
- 源文变化刷新：`StandardBlockVersion` 对 TOC 加入 `outline_signature`（`src/view.rs:563`、`670-674`、`1237-1246`），修改标题文本后非活动 TOC 实时刷新、旧项消失（`tests/...:749-766`）；无标题时保留零高度空 list，仍能通过编辑入口打开 `[TOC]` 编辑器，且添加标题后空 TOC 变为有项列表（`tests/...:794-831`）。
- 活动态：`active_block_item` 在 `kind == Toc && editor_text.trim() == "[TOC]"` 时实时渲染 `toc_block(..., false)`（`src/view.rs:925-927`），否则回退普通 Markdown 实时渲染；测试断言活动 TOC 实时预览列出全部标题（`tests/...:713-724`）。
- 文档同步：GLOSSARY 的 Table of contents block / Core extension block、README、审计 §47、手动清单 §23、设计/上游对齐/snapshot README 均更新；zh-CN 新文案集中在 `src/strings.rs`。

### 1.5 主题/自定义主题/三档字号/双视口几何与无障碍（单一 headless 接缝）

**PASS**

- 新增 `tests/headless_theme.rs:1227-1271` `core_extension_blocks_fit_all_builtin_and_custom_themes_and_font_sizes`：52 个内置主题（含书房浅/深）+ 2 个自定义浅/深主题 × 标准/大/特大三档字号 × 390×844/360×640，检查表格、行内/显示数学、data URL 图片、缺失占位、`[TOC]` 列表与「编辑目录」可读、不溢出、几何有效、主题令牌一致（`palette.ink`/`palette.border`，`assert_elements_use_palette`）及 `assert_a11y_clean`（`tests/headless_theme.rs:1047-1225`）。工单文字写 37 套主题，实际覆盖当前 52 套 + 自定义主题，满足且超出。
- 新增 `tests/headless_instant_core_blocks.rs:371-444` 在 390×844 / 360×640 × 三档字号下逐一激活 TOC/表格/数学/图片四个活动核心块，断言活动卡片与活动源码编辑器宽度不溢出、编辑器在视口高度内、编辑器聚焦、`role=textbox` 可访问名与 `assert_a11y_clean`。
- 颜色断言均从解析后的 `StudyPalette` 令牌派生，未新增硬编码主题 hex 断言；新测试不使用内部 element key 或私有状态读取（见 §3）。

---

## 2. 发现的问题

### 2.1 [功能缺陷 / 中等] 活动 TOC 源编辑器出现尾随换行（如按 Enter）时编辑器从界面消失

证据链（静态可确定）：

1. TOC 块的 `BlockKind::Toc` 范围去掉了行尾换行（`src/blocks.rs:514-521`），活动块初始范围与 TOC 标准槽范围精确相等。
2. 在 TOC 活动编辑器中输入换行（`TextArea` 设置 `return_inserts_newline(true)`，`src/view.rs:906`；LF 文档下 `smart_enter` 对 `Toc` 返回 false，`src/instant.rs:609-621`、`1571-1580`，随后由 TextArea 插入 `\n` 并触发 `on_change` → `commit_instant_local_edit`）。`commit_edit` 把 `active.range.end` 扩到 `start + new.len()`（`src/instant.rs:900-913`）。
3. 重新解析后 TOC 块范围仍是去掉换行的 `start..start+5`，而活动范围是 `start..start+6`（尾部包含空白 gap）。`reconcile_active` 认为这是 `pending trailing gap` 并保留较宽的活动范围（`src/instant.rs:713-732`、`747-785`、`1664-1675`）。
4. 渲染时 `active_matches_slot` 因范围不等返回 false，走动态回退路径（`src/view.rs:781-785`）。动态路径中 Markdown 块通过 `push_markdown_slots` 按范围重叠切分并强制插入 `DynamicPreviewSlot::Active`（`src/view.rs:578-607`），但 TOC 分支只做**精确相等**判断：`if active == Some(&block.range) { Active } else { Standard(TOC) }`（`src/view.rs:640-650`）。因此超集活动范围不会产生任何 `Active` 槽位，整文档只渲染非活动 TOC 块 + 后续块，**活动编辑器卡片和 `block-editor` 焦点被卸载**；用户按一次 Enter 后编辑界面消失（源码已写回，不丢字节），必须重新点击目录块才能继续编辑。
5. 影响：违反 spec 用户故事 51/48 对活动块结构键（Enter）与稳定编辑体验的要求，也违反工单 12「点击打开内联源码编辑器」的连续编辑预期。现有新测试 `toc_block_renders_nested_jumps...` 替换 TOC 源时只输入 `"  [TOC]  "`（无换行，`tests/headless_instant_core_blocks.rs:773`），未覆盖此路径；其他 Markdown/图片块因为走 `push_markdown_slots` 不受影响。
6. 建议修复（未改）：在 `push_block_slots` 的 `BlockKind::Toc` 分支按与 Markdown 块相同的范围重叠/包含逻辑处理 `active`（当活动范围重叠或包含 TOC 范围时产出 `Active` 槽位），并增加「活动 TOC 编辑器按 Enter/插入尾随空行后编辑器仍在且焦点保持」的 headless 回归测试。`render_dynamic_preview_slots` 对 `Active` 使用的是活动块 kind（`active_block_item` 从 `s.instant.active()` 取 `Toc`），TOC 实时预览本身能处理 `[TOC]\n`（`trim()` 相等，`src/view.rs:925`），所以只需补齐槽位。

### 2.2 [小] 新增 TOC 测试未正向断言标题跳转，只断言“未打开编辑器”

- `tests/headless_instant_core_blocks.rs:695-703` 点击标题按钮后只断言 `block-editor` textbox 不存在；没有断言目标标题滚动/可见状态。正向跳转由既有的 `tests/headless_outline.rs:471-491` 覆盖且本次完整运行通过，因此回归风险已被兜底，但工单验收测试本身证据链略弱（可补充滚动/焦点断言）。

### 2.3 [小] 未覆盖的关键边界（测试缺口）

- TOC 源文改成非 `[TOC]` 文本（如普通段落/小写 `[toc]`）后活动卡片的重定位/关闭行为无测试；静态看 `reconcile_active` 可处理，但未锁定。
- 图片通过剪贴板替换（`on_editor_paste` → `embed_bytes(..., None)`）时的默认 alt 路径未在新测试中覆盖；仅覆盖 picker 文件名路径（`tests/...:564-626`），共享 `finish_job`/`sanitize_alt` 实现但缺少端到端锁定。
- 新核心块未覆盖保存失败保留草稿/重试/阻止导航；实现复用统一 `commit_instant_local_edit`（`src/app.rs:1108-1124`），已有 headless 测试覆盖段落路径，风险低但工单验收可补一条。
- 长文档虚拟化路径（`> 256` 槽）下 TOC/核心块的活动编辑与新测试未覆盖；虚拟化路径本身按槽位渲染 TOC 正常，但 2.1 的尾部空白缺陷同样会在虚拟化文档触发。
- 主题矩阵覆盖的是非活动核心块（52+2 主题 × 三档字号 × 双视口）；活动核心块编辑器的 52 主题对比度/令牌未覆盖（活动几何仅在默认书房主题下覆盖三档字号/双视口）。活动编辑器使用 `theme.editor_kit`，现有主题矩阵 `verify_all_builtin_surfaces` 可能间接覆盖编辑器样式，但非本工单新增断言。

### 2.4 [文档/审计小不一致]

- 审计 §47 写 CRAP baseline 回归“only on 8 pre-existing baseline drift entries”并列出 8 个函数（`docs/amarkdown-audit.md:1484`），但对应日志 `/tmp/opencode/t12-crap2.log` 实际为 **9 regressed**（额外一项 `State::default` +0.02）；`State::default` 未被本工单修改，确属既有漂移，只是计数少算 1。changed-function 门禁 `0 of 17 touched functions score above 10` 与日志一致。
- `docs/qa-process.md:25` 在本次修改的行里仍写“当前 Rune 0fd8df2：7 应用 + 23 Rune 宿主 Kotlin 源 → 145 classes”，而审计 §47 与完整日志均为 **147 classes**（`README.md:577` 属历史快照语境，可不算）。
- `src/instant.rs:1404-1405` 的 `editable_blocks` 文档注释仍写“Custom blocks (`tabs`/`fold`/enhanced code) and `[TOC]` are left out”，与本工单新增 TOC 分支（`:1414-1417`）矛盾，属于过时注释。
- 其余计数/声明核对一致：`python3 scripts/check-docs.py` 输出 `audit sections 1..47, manual sections 1..23, current tests 504`；`/tmp/opencode/t12-full-check2.log` 汇总 46 个测试结果行共 **504 passed / 0 failed**；`/tmp/opencode/t12-coverage2.log` 45 个结果行共 **503 passed**、`blocks.rs 97.29%`、`instant.rs 95.92%`、`app.rs 93.99%`；208 张 golden PNG 无改动（`git diff --name-only 97c6b8e..399dd71 -- tests/snapshots/theme` 仅 `README.md`）；208 PNG 逐字节断言在完整日志中通过。真机项在手动清单 §23 保持 UNVERIFIED。

---

## 3. 测试质量评估

- **单一 headless 接缝**：新测试均经 `tests/common` 的 `launch_in` / `launch_in_viewport` / `launch_state...`（单一 `app_spec`/`app_with_state` 接缝），断言 role、可访问名/帮助文本、可见文本、rect 几何、焦点、键盘输入、真实磁盘字节；`tests/headless_instant_core_blocks.rs` 全文无 `rt.state` 私有状态读取、无内部 element key 断言、无硬编码主题 hex 断言（仅使用 `strings::` 可访问名与从 `StudyTheme`/`StudyPalette` 解析出的颜色）。
- **行为而非走过场**：表格/数学/图片/TOC 测试均先验证非活动渲染，再通过真实 UI 激活并键盘替换源码，断言实时渲染与 0.8s 后磁盘字节，超出只断言内部状态的弱测试；数学测试通过控制文档字号差异证明真实数学渲染而非纯文本；主题矩阵通过全 52 主题 + 自定义主题实际切换与逐元素几何/令牌/a11y 检查。
- **主要缺口**：即 2.1（未覆盖活动 TOC 尾随换行，且由此暴露真实缺陷）、2.2、2.3 所列边界。总体测试投入充分且非虚假；作者日志与静态计数一致，未发现伪造测试/文档数字。

---

## 4. 范围与回归检查

- **范围**：改动文件仅 19 个，全部围绕 TOC 接入标准可编辑块、图片整块替换、对应测试与文档；无 Cargo 依赖、Kotlin、wire 协议、Android Manifest/权限、网络调用改动；无无关重构或顺手优化。`src/blocks.rs` 仅 3 行范围修正、`src/view.rs` 仅必要渲染/Pos 调整，属于外科手术式修改。
- **既有功能**：
  - `headless_outline`（TOC 嵌套/跳转/Source 字面标记/Setext/非顶层排除/重复标题）在完整日志中通过；新测试也验证阅读模式隐藏编辑入口。
  - 大纲面板、`jump_to_heading`、heading block key 路径未改；`outline_signature` 只影响 TOC 标准块 memo version。
  - 208 张主题 golden 未刷新且完整测试通过。
  - 数学 source fallback 保持（失败数学测试）。
  - 自定义块 tabs/fold/增强代码块仍走 `PreviewSlot::Custom`/`render_block_view_item` 与既有「源码」入口（`src/instant.rs:199-210`、`src/view.rs:753-762`）；`custom_source_keys` 未含 TOC（`src/instant.rs:1469-1482`），TOC 不再占用 custom 槽位，读取路径正常。
  - 阅读模式只读、Source 模式、保存失败草稿/阻止导航均由共享 `EditingSession`/`EditingSession::replace_range` 路径继承；未在本次改动中绕开。
  - **唯一发现的行为回归/缺陷即 2.1 的动态回退 TOC 活动槽位缺失**（其余均正常）。

---

## 5. 结论与建议

**Verdict: PASS WITH ISSUES**

- 工单 12 的六项验收面（表格、数学、图片、TOC、主题/字号/视口几何与无障碍、文档/审计同步）总体已实现且大部分由单一 headless 接缝真实验证；无 scope creep、无解析器重写、无新增依赖/权限、208 张 golden 不变、测试计数 504 与日志一致、文档诚实标明 UNVERIFIED。
- 建议在合并/关闭前修复 **2.1**：`src/view.rs:640-650` 的 TOC 动态槽位分支需支持活动范围包含/重叠 TOC 块（复用 `push_markdown_slots` 的切分语义或等价处理），并新增活动 TOC 按 Enter/尾随空行保持编辑器挂载与焦点的回归测试；同时顺手更新 `src/instant.rs:1404-1405` 过时注释、`docs/qa-process.md:25` 的 Kotlin 类数（145→147）、审计 §47 的 CRAP baseline regressed 计数（8→9，或说明第 9 项 `State::default`）。
