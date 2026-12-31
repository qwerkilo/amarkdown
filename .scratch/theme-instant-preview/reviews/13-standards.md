# 工单 13 Standards 轴评审报告

- 评审范围：`0c9f6c1..a9404d9`（实现 `a0f9099`、快照 `12011c9`、文档 `f46bcea`、合并 `a9404d9`）
- 评审对象：即时预览块级查找替换（票据 13）
- 评审方式：只读静态审查 diff、实现/测试/文档源码与日志；核对 `/tmp/opencode/t13-full-check.log`、`t13-coverage.log`、`t13-crap.log`、`t13-theme2.log`、`t13-theme.log`，并独立统计 208 张 PNG。未修改仓库文件。
- 对照：`CODING_STANDARDS.md`、`AGENTS.md`、`docs/qa-process.md`、票据 13、`spec.md`、`docs/amarkdown-audit.md` §48、`README.md` Verification。

## Verdict: **PASS WITH FIXES**

实现主体、单一 headless 接缝、文案集中、golden 计数/区域/字节和全量/覆盖率日志均一致；没有发现源码数据损坏级高严重度缺陷。但存在两处需要修正的中等级问题（`replace_find_in_preview` 的 replace-current 偏移映射边界、自定义块替换后的 stale anchor），以及明确的文档声明与真实断言不一致（把“块内前缀重分类”写成“跨块结构变化/更新/测试覆盖”），应作为合入前修复项；其余为测试补强。

## 主要发现

### 1. [P1][文档声明与验收缺口] “跨块结构更新”被写成已测，但实际测试只做块内前缀重分类

- 票据 13 验收点要求：“跨块替换后块结构按现有解析语义更新，不跳整页源码”。
- 实际新增测试 `tests/headless_instant_find.rs:642-685`：源文档为 `# 标题\n\n第一段 alpha\n\n第二段 alpha\n\n尾段\n`，查询 `第二段`，替换为 `# 改标题`。匹配和替换都落在**同一个段落块**内，只把 `第二段` 改成 `# 改标题`，验证的是块内前缀重分类为标题、无整页 Source、以及一次 Undo；没有跨块匹配、跨块 replace-all 后的拆段/合并/删除/多块类型变化，也没有活动块/选区在这些结构变化后的映射断言。
- 但以下文档均把该测试描述为“跨块结构更新/变化已覆盖”：
  - `README.md:139`、`README.md:184`、`README.md:676`
  - `README.zh-CN.md:73`、`README.zh-CN.md:184`
  - `docs/amarkdown-design.md:235`（“跨块结构与撤销”）
  - `docs/qa-process.md:14`（“跨块结构更新”）
- 这违反 `CODING_STANDARDS.md` 的 “Docs claims are executable” 规则，并且直接漏掉票据验收点。审计 §48 `docs/amarkdown-audit.md:1501` 自身描述反而更准确（“把段落替换为 `# 标题` 后块类型即时更新”），说明文案在别处被放宽成了“跨块结构”。
- 建议：补一条单一 headless 回归，覆盖跨多个块匹配/替换导致块结构变化（例如段落变为列表/标题前缀、删除或合并块、列表多行前缀变化），断言多个块的可访问名称/类型、无整页 Source、活动块重定位、选区/光标、防抖磁盘字节及 Undo；同时把设计/README/QA 的表述改回测试实际断言，或在新测试通过后再保留“跨块结构变化”。

### 2. [P1/P2][正确性边界] replace-current 在活动块已切换到其他块时，错误用“全部旧匹配”做偏移映射

- `replace_find_in_preview` 在 `src/app.rs:1685-1686` 快照了 `old_matches = self.find.matches()`（当前查询的全部匹配）和 `current_range`，无论 `all` 真假都构造 `PreviewReplace`（`src/app.rs:1702-1708`）。
- `resync_preview_after_replace` 仅在 `!replace.all && inside_active` 时走直接重开活动块、光标落在替换末尾的快路径（`src/app.rs:1723-1732`）；否则在 `src/app.rs:1734-1740` 使用全部 `old_matches` 调用 `map_after_batch_edits`。
- 但 `all=false`（替换当前）实际只替换了 `current_range` 一个区间。若用户在查找面板打开期间点击了另一个块作为活动块，使当前匹配不位于活动块内，且替换位置之前还有其他未替换匹配，`map_after_batch_edits` 会把这些**未替换**匹配的长度差也累加进 `delta`，导致新活动块起点/选区映射到错误偏移，可能重开错误块或错误选区（源文档的替换本身仍由 `FindSession::replace_current` 正确执行）。
- 修复建议：当 `all=false` 时映射只使用 `current_range` 的单元素区间（或直接跳过未替换的 `old_matches`），仅 `all=true` 使用全量 `old_matches`；补一条 headless 回归：查询有多个匹配，打开面板后把活动块切到后续块，缩短/加长替换当前匹配，断言原活动块仍正确激活/选区偏移正确、磁盘字节正确。

### 3. [P2][边界正确性] 自定义块替换（无活动标准块）后 `instant.anchor` 未重映射

- 自定义块命中时 `reveal_find_match_preview` 会 `instant.close()` 并把 `anchor` 设为旧匹配的源偏移（`src/app.rs:1580-1584`）。
- 随后替换当前/全部时 `old_active` 为 `None`；`replace_find_in_preview` 只有 `old_active.as_ref()` 存在时才调用 `resync_preview_after_replace`（`src/app.rs:1701-1710`），因此源码改变后 `anchor` 仍是替换前的旧偏移。
- 之后从预览切到 Source，`carry_instant_selection` 会使用这个 stale `anchor`（`src/app.rs:1281-1283`），源偏移在替换长度变化后会落到错误位置；同时自定义块当前匹配替换后 `FindSession` 会把 `current` 推进到下一个匹配，但预览不会重新滚动/展示该匹配（与 Source replace-current 保持当前光标的行为一致，可接受，但 stale anchor 不应保留）。
- 建议：在 `source_changed` 且无活动块时，用实际替换区间映射/更新 `anchor`（或清除 anchor），并补一条自定义块替换后切换到 Source 的焦点/光标回归。

### 4. [P2][测试断言/文档覆盖] 自定义块替换重渲染与“选区映射”被审计描述夸大

- `docs/amarkdown-audit.md:1499` 宣称自定义块测试断言了“替换与实时重渲染”。实际：
  - fold 替换仅断言状态 `无匹配`、防抖前磁盘不变和防抖后磁盘字节（`tests/headless_instant_find.rs:460-473`），未断言预览 UI 中出现 `折叠更新`；
  - tabs 替换仅断言磁盘字节包含 `标签新内容`（`tests/headless_instant_find.rs:519-525`），未断言 UI 实时更新；
  - 只有增强代码块在 `tests/headless_instant_find.rs:492-501` 断言了替换后 `has_text_containing("fn run() {}")`。
- `docs/amarkdown-audit.md:1500` 宣称覆盖“较短多字节替换的跨块全部替换活动块/选区长度变化映射”。测试 `tests/headless_instant_find.rs:617-638` 在 replace-all 后只断言状态、`block_textbox_text`、UI 文本和磁盘字节，没有读取 `selection_range(&editor)` 断言选区映射结果；只证明了活动块文本被映射，未证明选区。
- 建议：补 fold/tabs 替换后的可见 UI 断言，以及在长度变化 replace-all 后按 Esc 关闭面板读取 `edit_range` 断言选区被映射到 `新`（或说明仅验证活动块文本/光标）；审计描述与断言对齐。

### 5. [P2/P3][覆盖缺口] 票面若干焦点/键盘/失败/边界路径无直接断言

按优先级列出：

1. **打开面板时已有活动块/未提交编辑/IME**：现有首测从空闲预览打开（`tests/headless_instant_find.rs:171-184`），二测通过 Esc 选区预填（`:319-336`）；没有覆盖“活动块正在编辑或有 pending IME/本地文本时点查找，先 commit 再定位”的 headless 场景。`settle_preview_find_edit`（`src/app.rs:1412-1418`）是本次新增关键路径，覆盖率日志显示 100%，但测试都是无局部未提交文本路径。
2. **Esc/焦点返回分支**：新测试只从查询框按 Esc（首测 `:193-206`、几何测试 `:1024-1030`）；`close_find` 在自定义块命中/无活动块时回焦 `preview-find` 的组合（`src/app.rs:1613-1618`）没有断言；从替换输入/`Aa`/面板按钮按 Esc、点击关闭按钮后焦点返回也没有专项断言（`tests/headless_find.rs:677-678` 只断言面板消失）。
3. **键盘操作**：`tests/headless_instant_preview.rs:268-290` 只测顶栏 Tab 顺序含“查找”；没有 Tab 穿过面板内查询/上一个/下一个/`Aa`/关闭/替换/全部替换的顺序与 Enter/Space 激活，也没有从焦点“查找”按钮按 Enter 打开面板。`assert_a11y_clean` 与 disabled/focusable 检查不等价于键盘可达性。
4. **保存失败路径**：`tests/headless_instant_find.rs:688-740` 只让 replace-all 失败并只验证 Back 被阻止；没有验证预览侧 replace-current 失败、自定义块替换失败、失败时点“源码”切模式后的草稿/重试/返回行为，或在失败状态下尝试切换笔记（现有 Source 失败测试 `tests/headless_find.rs:568-640` 也只验证 Back 和切 Preview）。
5. **自定义块/空白/跨块匹配边界**：`preview_block_for_range` + 空白回退（`src/app.rs:1495-1509,1586-1593`）没有测试；查询包含块间空行时选区被夹到单块末尾为折叠效果；块间空白匹配没有断言；replace 导致标准块变为自定义块时 `open_nearest_preview_block` 的收束路径未测；CRLF/BOM 下的预览替换字节保持未测。
6. **主题矩阵**：几何/a11y 测试只覆盖 Study 浅/深两主题（`tests/headless_instant_find.rs:1041-1108`），且只比较公开 `StudyPalette` 的 paper/border token；没有 52 主题 × 查找面板打开的矩阵。`docs/android-saf-manual-verification.md:654-656` §24 已标为真机/手动 UNVERIFIED，文档本身没有把它写成自动测试，但若票面“主题矩阵”需自动验收，应补入现有 `headless_theme` 矩阵或明确保留 manual UNVERIFIED。

## 硬性规则核对

- **单一 headless 接缝**：新增测试全部走 `tests/common` + `launch_in`/`launch_with_local`/`app_spec`/`app_with_state` 风格，没有新增单元/协议测试，也没有新增私有 UI 接缝；静态测试数 509→518 与 9 个 `#[test]` 一致。
- **内部 key/私有状态/硬编码 hex**：`tests/headless_instant_find.rs` 未使用 `rt.state`、`element.key`、内部 element key 断言或硬编码 `#rrggbb`；`editable`/active label/selection 均经公开 role、无障碍名称和 `ElementInfo` 读取。`tests/headless_instant_find.rs:1056-1074` 使用公开 `StudyPalette::for_theme(dark)` token 比较，不是硬编码 hex（低风险风格选择，不构成违规）。
- **zh-CN 文案集中**：`src/strings.rs` 仅更新注释；生产代码没有新增中文 UI 文案（`src/app.rs`/`src/view.rs`/`src/editor.rs` 新增中文仅在注释/文档中），测试 fixtures 中的中文属于允许的文档数据；全量 `zh_cn_strings_audit` 通过。
- **文档声明与断言**：除 F1、F4 外，其余 §48 测试描述与断言基本一致；`docs/amarkdown-audit.md:1501` 对结构测试的描述是准确的，应以此为准收紧其他文档。
- **Golden 计数/解释/区域/字节/日志**：独立核对全部一致：
  - 基线 208 张、当前 208 张，无缺失/多余；变化恰好 **104 张**：52 主题 × (`preview.png`,`blocks.png`，含 4 张 Study 根文件 `light/dark-{preview,blocks}.png` + 100 张上游)，其余 **104 张** `library.png` + `edit-palette.png` 逐字节未变。
  - 全部 104 张的像素差异 bounding box 均为 `(118,12)-(332,50)`（仅顶栏区域），与新「查找」按钮及右侧动作组间距 8→6 的解释一致；无正文/内容区二次 reflow 漏述。
  - 总字节 `18,116,278`（旧 `18,084,095`，+32,183）；全量最小 `42,317`、最大 `137,720`，与 `tests/snapshots/theme/README.md`、审计 §48、头部摘要一致；208 张 SHA-256 互异。
  - `t13-theme2.log` 208 行审计合计 **6,136 文字 / 3,432 边框**；每主题 118/66，preview 36/13、blocks 22/12、edit-palette 33/16、library 27/25，Study 8 张 236/132；最差对比度 Study 3.63:1、upstream 2.23:1，均与文档一致。`t13-theme.log`（第一次运行）因旧 6 按钮断言 `theme_controls_exist_only_in_the_settings_dialog` 失败（18 passed/1 failed），`t13-theme2.log` 是修复断言后的 19 passed 记录，审计引用的是后者，不是漂移。
- **全量/质量日志**：
  - `t13-full-check.log`：47 个结果行合计 **518 passed / 0 failed / 0 ignored**；`docs check audit 1..48, manual 1..24, current tests 518`；`android OK`、`kotlin 7 app + 23 host → 147 classes`、timing `fmt=2s clippy=2s tests=1198s android=19s kotlin=21s total=1243s`，与审计 §48 一致。
  - `t13-coverage.log`：46 个结果行合计 **517 passed**（fast 跳过 golden）；23 个可执行核心模块 ≥80%，`wire.rs` N/A；app 93.51% (1513/1618)、session 92.97% (304/327)、find 95.82% (321/335)、blocks 97.29% (1505/1547)、instant 95.92% (1599/1667)、format 99.12%、settings 99.76%，与 §48 一致。
  - `t13-crap.log`：changed-function gate **0 of 26 touched >10**（最高 `view.rs::preview` / `session.rs::replace_ranges` CRAP 8.0，`close_find` 6.7、`open_find` 5.1 等），baseline regression 失败为 19 regressed / 19 improved / 311 new / 963 unchanged / 10 removed；19 个 regressed 可对应审计列出的 9 项基线前漂移 + 10 项工单 13 函数，审计“仅 baseline regression 失败、未刷新 baseline”的结论与日志一致（日志中 `close_find`/`open_find` 显示 6.7/5.1 是四舍五入；`apply_library_outcome`/`format_date` 噪声不在 `t13-crap.log` 回归表，应是全量 JSON 口径的补充说明，不影响核心结论）。
- **未验证/计数漂移**：未发现测试计数/PNG/审计区域漂移；真机 IME/软键盘/TalkBack 触摸性能在 §24 保持 UNVERIFIED，诚实；主要问题是上述语义性文档过度声明（跨块结构、自定义块重渲染、选区映射）而非数字漂移。

## 实现正确性正面核对

- 复用 `FindSession`/`editor::find_panel`，没有第二套查找/源码状态；`Fold::default()` Unicode 全文折叠、`Aa` 精确、中文/重音/ß 均有真实断言。
- 预览查找命令前统一 `settle_preview_find_edit` 提交局部编辑/IME；替换通过 `EditingSession::replace_range/replace_ranges` 写回，`refresh_document_derived` 同步 blocks/preview/outline/stats/theme_motion。
- `replace_ranges` 改为 `replace_text_recorded`（`src/session.rs:458-496`），全部替换成为单步共享撤销；测试覆盖了 Undo/Redo，且无数据丢失。
- 阅读/模式切换/返回库/换笔记的 reset/retain 规则由 `find_editable_screen`、`enter_reading`、`enter_edit`、`show_preview`、`open_note`、`back_to_library`、`clear_current_document` 统一门控，测试覆盖主要行为。
- 顶栏新增「查找」的 Tab 顺序（`src/view.rs:168-214`）和 `headless_instant_preview`/`headless_document_actions`/`headless_theme` 既有断言已同步；360 宽安全区布局在测试几何和 104 张 golden 中一致。

## 建议修复顺序

1. 修正 F1 文档与测试：补跨块结构替换 headless 回归，或收紧所有“跨块结构”表述；这是硬性文档规则和票面验收缺口。
2. 修正 F2 `replace_find_in_preview` 的 `all=false` 映射区间并补回归。
3. 修正 F3 自定义块替换后的 anchor/源偏移同步。
4. 对齐 F4 审计断言描述并补 fold/tabs UI 更新与选区映射断言。
5. 按 F5 按优先级补 IME 打开 panel、Esc 焦点分支、面板 Tab/键盘、预览 replace-current/custom 保存失败、主题/长文档/CRLF 边界测试。
