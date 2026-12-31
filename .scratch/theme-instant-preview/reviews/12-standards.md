# 工单 12 Standards 轴评审报告

- 评审范围：`97c6b8e..399dd71`（合并提交 `399dd71`；内容提交 `529c302` + 文档提交 `89b461e`，合并树与 `89b461e` 相同）
- 评审对象：即时预览核心扩展块（表格 / 行内与显示数学 / 图片 / `[TOC]`）
- 评审方式：只读静态审查 diff、实现与测试源码；运行 `python3 scripts/check-docs.py`；核对 `/tmp/opencode/t12-full-check2.log`。未修改仓库文件。

## Verdict: **PASS WITH FIXES**

总体实现方向正确，满足绝大多数硬性规范：单一无头接缝测试、无内部 key/私有状态/硬编码主题 hex 断言、zh-CN 文案集中、无新依赖/权限/网络/Kotlin/wire、计数与文档同步脚本通过、208 张 golden 未改。但发现 **1 个可复现状态的 TOC 活动编辑缺陷**，以及 **文档声称与测试断言不匹配（数学未就绪回退）**、若干测试缺口与陈旧注释，建议修复后合并。

---

## 按严重度排序的发现

### 1. [Medium — 实际行为缺陷] 活动 `[TOC]` 在尾部插入换行/遗留空白时动态 fallback 丢失编辑器

**位置**
- `src/view.rs:640-650`（`push_block_slots` 的 `BlockKind::Toc` 分支只接受 `active == Some(&block.range)` 的精确匹配）
- `src/view.rs:609-628`（`collect_dynamic_preview_slots` 无法补回活动槽）
- `src/instant.rs:1664-1675`（`is_pending_trailing_gap`：活动范围含块后空白时故意保持活动块打开）
- `src/view.rs:781-785`（`active_matches_slot` 失败时走动态 fallback）
- 文档对照：`GLOSSARY.md:148` 明确声称“clearing its text or leaving trailing blank lines keeps the editor open”。

**证据/复现路径（静态推演）**
1. 打开 `# 总览\n\n[TOC]\n\n## 一节\n`，点击「编辑目录」，TOC 活动范围为裁剪后的 `[TOC]`（不含换行）。
2. 光标在 `[TOC]` 末尾按 Enter（LF 文档）：`smart_enter` 对 `Toc` 走 `!allows_smart_list_structure` 分支返回 false（`src/instant.rs:609-625`），TextArea 插入 `\n` 并提交。
3. `commit_edit` 把活动范围扩成 `[TOC]\n`；`blocks.rs` 的 TOC 范围重新裁剪为不含换行的 `[TOC]`；`reconcile_active` 命中 `is_pending_trailing_gap`（唯一包含块、同起点、尾部纯空白），保持活动块打开但不 retarget。
4. `active_matches_slot` 为 false → 动态 fallback。`push_block_slots` 对 TOC 只比对精确 range：`Some([TOC]\n) != Some([TOC])`，于是推入 **非活动** Standard 槽且返回 false；Markdown 分块与活动范围不重叠，最终没有任何 `DynamicPreviewSlot::Active`。
5. 结果：源码已多出一个换行，但活动编辑卡片/文本框从界面消失（`self.instant.active()` 仍为 Some），与 `GLOSSARY.md:148` 的承诺相悖。表格/数学等来自 `BlockKind::Markdown` 的块走 `push_markdown_slots` 的 `active_in_chunk` 拆分，不受影响，因此这是 TOC 特化路径独有的回归风险。

**建议修复**
- `push_block_slots` 对 `BlockKind::Toc` 按与 Markdown 块一致的 pending-gap 语义处理：当 `active.start == block.range.start && active.end >= block.range.end`（或复用 `ranges_overlap`/包含判断）时输出 `Active`；必要时保留 `active` 完整范围供 `active_block_item` 使用。
- 补一个单一 headless 接缝回归测试：打开 TOC 编辑器、末尾按 Enter、断言文本框仍在且焦点保留、源码只增加换行、Done 返回正常（同时覆盖 GLOSSARY 的“tail blank line keeps editor open”）。现有 6 项测试均未触及该状态。

---

### 2. [Medium — Docs claims 不可执行 / 测试缺口] “数学异步未就绪回退”被文档写成已由测试断言覆盖，实际未验证

**位置**
- `docs/amarkdown-audit.md:1475`：“数学运行失败/未就绪保持源回退且可编辑”
- `docs/amarkdown-audit.md:1479`：把“异步未就绪/失败源回退”挂在 `inline_and_display_math_render_edit_tex_live_and_write_back` 名下
- `GLOSSARY.md:148`：“TeX source with async source fallback”
- `tests/headless_instant_core_blocks.rs:216-360`（只在 `pump_until_elements` 等数学渲染完成后断言渲染/布局差异；不检查未就绪前）
- `tests/headless_instant_core_blocks.rs:447-500`（只验证 `\notacommand` 失败后的源回退，且本身是独立测试）

**问题**
- “失败后源回退”有 `failed_math_keeps_source_fallback_in_inactive_and_active_blocks` 实证（且确实断言了回退文本与无数学 bitmap）。
- “异步未就绪时源回退”没有任何断言：数学测试一开始就 pump 到渲染完成，从未断言 loading 阶段保留 TeX 源；也没有确定性手段避免异步竞态。`docs/amarkdown-audit.md:1479` 把失败/未就绪回退归给数学主测试也不准确（失败属于单独测试）。按 `CODING_STANDARDS.md` 的 “Docs claims are executable”，应避免把未验证行为写成测试覆盖。

**建议**
- 最小修复：把文档改为“失败 TeX 源回退已由 `failed_math_keeps_source_fallback...` 验证；未就绪回退继承 Rune 数学客户端既有语义（未单独断言 / 或真机 UNVERIFIED）”，并删除数学主测试描述中的不实归属。
- 若希望真正验证未就绪回退：增加确定性异步控制（或利用现有 math 版本/假 job 协议接缝）断言未就绪阶段源文本可见、完成后切换；否则保持诚实标注。

---

### 3. [Low-Medium — 测试质量/文档精度] TOC“标题跳转”新测试实际只断言不误开编辑器；键盘激活未覆盖

**位置**
- `tests/headless_instant_core_blocks.rs:684-691`：注释写 “jumps without opening the source editor”，断言却只有 `find_by_role("textbox", BLOCK_EDITOR_LABEL).is_err()`，没有断言滚动偏移/目标标题进入视口。
- `docs/amarkdown-audit.md:1479` 将该测试描述为“嵌套目录与标题跳转”。

**说明**
- 既有 `tests/headless_outline.rs`（例如 `:471-490`、`:698-718`）确实断言了 `[TOC]` 点击后目标标题滚入视口、重复标题与插入标题场景；因此 **行为整体仍有回归保护**，不算功能缺失。
- 但新测试名 `..._nested_jumps_...` 与审计对该测试的说明超出了其断言能力；且新测试对 TOC 编辑入口/标题链接只用指针 `click`/`pointer_down+up`，未验证键盘 Enter/Space 激活（按钮设置了 `press_on_return` 但无断言），也未验证嵌套按钮不会触发父 `article` 的 `on_press` 的键盘路径。

**建议**
- 要么在新测试中补充滚动断言并区分键盘/指针验证（参照 `headless_outline.rs` 的做法），要么在审计中明确跳转由既有 `headless_outline.rs` 测试覆盖、新测试只负责“不误触编辑器 + 编辑流程”。

---

### 4. [Low — 测试缺口] 52 主题/自定义主题矩阵的覆盖面与断言强度

**位置**
- `tests/headless_theme.rs:1070-1194`（`assert_core_blocks_fit`）
- `tests/headless_theme.rs:1227-1284`（52 内置 + 2 自定义 × 3 字号 × 2 视口）
- `tests/headless_instant_core_blocks.rs:372-444`（活动编辑器仅默认主题 × 2 视口 × 3 字号）

**观察**
- 矩阵确实断言了 `presets.len() == 52`、逐个应用并检查非活动表格/行内与显示数学/嵌入图片/缺失占位/TOC 与 `TOC_EDIT` 的几何、canonical palette tokens 与 `assert_a11y_clean`，并泵到显示数学渲染完成，这部分质量较好。
- 但矩阵只断言表格容器 `fits(table.rect)` 与单元格颜色（`:1070-1128` 附近），未逐个 `fits` 表格单元格/缺失占位 alt 文本矩形；极端字号下单元格内部溢出不会触发断言（核心块单测另行检查了缺失 alt 在占位框内，但不在 52 主题矩阵中）。
- 3 档字号循环只调用 `set_font_size` 后断言几何/配色，不断言实际字号/行高或几何随档位变化；`tests/headless_settings.rs:744`、`:1575` 已分别覆盖表格/TOC 与数学的字号缩放，但**图片框、活动核心块编辑器、以及 52 主题下的活动编辑状态**没有对应缩放/主题矩阵验证。`docs/android-saf-manual-verification.md:647` 的“四类核心块与活动编辑器”主题/字号矩阵只是真机清单（已标 UNVERIFIED，不构成虚假声明），但审计 §47 的活动编辑器矩阵仅默认主题，建议在文档里说清边界或补测。
- 轻微测试夹具问题：`tests/headless_theme.rs:1208` 的深色自定义 fixture 与 `:1221` 都使用 `study_kit(true)`，浅色自定义主题误配深色 syntax kit；当前 fixture 无代码块，不影响断言，但应改为 `study_kit(false)` 以免未来误用。

---

### 5. [Low — 陈旧注释/命名] `editable_blocks` 文档注释仍声称 `[TOC]` 被排除

**位置**
- `src/instant.rs:1404-1406`：注释 “Custom blocks (`tabs`/`fold`/enhanced code) and `[TOC]` are left out”，但 `src/instant.rs:1414-1416` 已把 `BlockKind::Toc` 转为 `InstantBlockKind::Toc` 输出。

**建议**：更新注释，避免误导后续维护者认为 TOC 不在可编辑块列表中。另 `toc_block`/`toc_editable_block` 参数名 `block_index` 在即时预览路径实际传的是可编辑块 `ordinal`（仅用于元素 key 与 `activate_instant_block_by_ordinal`），可改名为 `ordinal` 或在文档注释说明两种调用场景；`src/blocks.rs:62` 对 `BlockKind::Toc` 的“stateless outline list”描述也建议补一句即时预览可编辑语义（非阻塞）。

---

### 6. [Low — 文档小漂移，非本工单引入但相关] Kotlin classes 数量在跨面文档不一致

- `README.md:577` 与 `docs/qa-process.md:25` 写 `145 classes`；
- `docs/amarkdown-audit.md` §46/§47 与实测日志 `/tmp/opencode/t12-full-check2.log` 写 `147 classes`。
- 基础提交 `97c6b8e` 已同时存在 145/147 两套数字（145 在 README/qa-process，147 在审计），不是 `529c302` 引入；但本次 `89b461e` 更新审计 §47 时未顺手统一，建议在后续文档同步时一并修正（低优先级）。

另：工单文件与人工清单旧文案写“37 套主题”，实际目录已是 52 套（测试已覆盖 52 套，属超集）；可在票据中更新为 52/52 内置，避免后续误读。

---

## 已核实符合 Standards 的项目

1. **单一 headless 接缝 / 断言对象**
   - `tests/headless_instant_core_blocks.rs` 6 项均经 `tests/common/mod.rs` 的 `launch_in`/`launch_in_viewport`/`launch_state`（`app_with_state(...).headless_runtime(...)`）启动；只断言 role、可访问名称、可见文本、焦点、几何、键盘输入、PNG/图片字节和真实磁盘字节。
   - 未发现 `.key` 断言、内部 element key 字符串、私有状态读取或硬编码主题 hex 断言（新增测试中 `.key` 搜索为 0；`tests/headless_theme.rs:1196-1224` 的 `#...` 是自定义主题 fixture 定义，断言使用 `palette` token 与 `assert_elements_use_palette`/`assert_border` 等解析值）。
   - 图片测试用既有 `FileImagePicker` seam；字节断言用公开 `decode_base64_data_url`；`StudyTheme::for_theme(false).palette.border` 用解析 token 而非 hex。

2. **zh-CN 文案集中**
   - 新增 `BLOCK_TOC`、`TOC_EDIT`、`TOC_EDIT_HELP` 全在 `src/strings.rs:244-248`；`src/view.rs` 新增 UI 文案全部引用 `strings::*`；diff 中 `src/` 新增行除这三处常量外无 CJK 字面量（测试中中文为文档数据，符合规则）。
   - 交互新元素 `TOC_EDIT` 具备 role=button、label、help、`focusable(true)`、`press_on_return()`；文章/列表/标题链接语义由 `assert_a11y_clean` 审计通过。

3. **文档声称/计数/快照**
   - `python3 scripts/check-docs.py` 通过：`[docs] OK: audit sections 1..47, manual sections 1..23, current tests 504 (#[test] matched)`。
   - 核对 `/tmp/opencode/t12-full-check2.log`：46 个测试套件汇总 `504 passed`、0 failed/0 ignored（`test result: ok.` 求和 504），与 `docs/amarkdown-audit.md`、`docs/qa-process.md`、`README.md`、`README.zh-CN.md`、`tests/snapshots/theme/README.md` 的 504 一致。
   - `tests/headless_theme.rs` 静态 `#[test]` 计数确为 19（新增 1 项），`tests/headless_instant_core_blocks.rs` 为 6 项，与审计 §47 一致。
   - diff 中**没有任何 PNG 变更**；208 张 golden 保持字节一致（`git diff --stat` 无 `.png`）；快照 README 仅同步计数，无 golden 理由缺口。
   - 其余审计/设计/README/人工清单/GLOSSARY 内容大体同步；`docs/android-saf-manual-verification.md` §23 正确标为真机 UNVERIFIED。

4. **离线/无新权限依赖**
   - diff 未触碰 `Cargo.toml`/`Cargo.lock`/`android/`/`AndroidManifest.xml`/wire 协议，无新依赖、权限、网络调用或 Kotlin 改动；`offline_audit` 在完整日志中通过。

5. **关键既有行为回归保护**
   - `TOC` 跳转/大纲/重复标题/插入标题由既有 `tests/headless_outline.rs` 与 `headless_a11y.rs` 覆盖，本 diff 未改 outline/heading key 路径；新 TOC 块保留 clickable 嵌套 list、阅读模式隐藏编辑入口、空标题零高度 list 与可编辑入口均有新断言。
   - 图片 data URL/缺失占位/现有嵌入流程整块替换/alt 清洗与写回、表格编辑写回、行内/显示数学 TeX 编辑与失败源回退均有直接测试与磁盘字节断言。
   - 保存失败草稿保留/阻止导航由既有 `headless_instant_preview::instant_preview_edit_autosaves_fails_keeps_draft_retries_and_blocks_navigation` 覆盖共享 `EditingSession` 路径（但未专门针对活动图片块替换或 TOC 编辑的失败分支补测，属可接受的测试加强点）。

---

## 测试缺口汇总（建议补强顺序）

1. **P1**：活动 TOC 尾部换行 / pending trailing gap 下编辑器保持打开（发现 #1 的回归测试）。
2. **P1**：数学“未就绪”源回退的确定性测试，或修正文档/GLOSSARY 不写成已测。
3. **P2**：TOC 标题跳转滚动断言（或引用既有测试）+ TOC 编辑入口/链接键盘 Enter 激活。
4. **P2**：活动核心块替换/编辑的保存失败草稿保持/阻止导航专项（可与现有失败测试合并）；活动图片块替换的错误/过大图片路径。
5. **P3**：52 主题/自定义主题矩阵补逐单元格/占位 alt 的 `fits`、确认字号应用（图片/活动编辑器），以及活动核心块在明暗/自定义主题下的几何与 a11y。
6. **P3**：TOC 源码从 `[TOC]` 改为普通段落/删除/空内容时的活动块收束与刷新（当前只测了加空格仍保持 TOC、空标题新增标题刷新）。

## 结论

实现与文档主体扎实，硬性 seam/文案/key/hex/离线/快照/计数规则基本无违规；建议按 **PASS WITH FIXES** 处理：至少修复 #1 的 TOC 活动编辑器动态 fallback 缺陷并校正 #2 的文档声称（或补上未就绪回退测试），其余作为测试加强和注释清理跟进。
