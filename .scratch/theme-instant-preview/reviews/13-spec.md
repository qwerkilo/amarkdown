# 工单 13 Spec 轴评审：即时预览查找替换

- 评审范围：`0c9f6c1..a9404d9`（实现 `a0f9099`、快照 `12011c9`、文档 `f46bcea`、合并 `a9404d9`），只读评审，未修改仓库任何文件。
- 对照物：`.scratch/theme-instant-preview/issues/13-instant-preview-find-replace.md`（验收项 L9–L14）、`.scratch/theme-instant-preview/spec.md`（用户故事 42–61、即时预览架构 L152–L158、测试决策 L171–L180、基线 L197–L200）。
- 当前 HEAD：`a9404d940797d37c225a19c92845d6158bc3be46`（main），工作树干净。
- **Verdict：PASS WITH ISSUES**（核心验收全部落地且测试/文档大体真实；发现 1 个可复现的替换当前活动块重映射缺陷与 1 个审计计数笔误，详见 Issues）。

## 1. 验收项逐条核对

### 1.1 打开面板/输入/定位首匹配/滚动激活块/选中匹配/循环/Esc（票据 L9）
**PASS**
- 预览顶栏新增 `preview-find` 可聚焦圆钮（`strings::FIND`，`tab_index(4)`，介于阅读与大纲之间），`nav-actions` 间距 8→6 以容纳 7 个顶栏控件：`src/view.rs:177-214`。阅读模式不渲染顶栏与面板：`src/view.rs:263-280`。
- 面板复用 `editor::find_panel`，`role=search`、查询框 autofocus、Enter/Shift+Enter/Esc 路由：`src/editor.rs:385-406`、`src/editor.rs:400-402`、`src/app.rs:1624-1648`；预览在顶栏与主滚动区之间挂载面板：`src/view.rs:270-279`。
- `open_find` 守卫仅 Edit / 非阅读 Preview 且 doc 存在，先提交待写预览编辑，再从当前编辑面选区预填单行查询（与 Source editor 一致规则）：`src/app.rs:1403-1438`、`src/editor.rs:390-395`。
- 匹配命中标准块时 `open_preview_block_selection` 设置块内选区并通过 `row_key_for_offset` 滚动（含虚拟化路径）：`src/app.rs:1495-1565`、`src/app.rs:1567-1594`；Enter/Shift+Enter 及上一/下一个循环由共享 `FindSession` 驱动：`src/app.rs:1625-1638`、`src/find.rs:135-161`。
- 验收测试：`tests/headless_instant_find.rs:124`（入口/面板位置/空查询禁用/输入定位/同块与跨块循环/按钮环绕/`Aa`/Esc 回焦选区/键入替换并自动保存）、`:835`（虚拟化长文档跨块定位与环绕，挂载窗口有界）。

### 1.2 Unicode 全文大小写折叠 + `Aa` 精确（票据 L10）
**PASS**
- 共享 `find_matches` 默认 `rune_kit::search::Fold::default().find`，`Aa` 用精确字面量：`src/find.rs:267-288`；单元测试覆盖 `Straße/STRASSE`、`İstanbul`、希腊 sigma、重音、全角、中文：`src/find.rs:316-344`。
- 预览 headless 测试覆盖默认折叠（`STRASSE/strasse/istanbul/i/οδος/οδοσ/中文/查找/cafe/ŁÓDŹ/lodz/abc`）、选中整个 `Straße` 源码，以及 `Aa` 下 `STRASSE/straße/CAFÉ` 零匹配保留活动块/文档、`Straße/Café/中文/中文 查找` 命中、`中 文` 不命中：`tests/headless_instant_find.rs:288-387`。

### 1.3 替换当前/全部写回并实时重渲染；空查询/零匹配/未命中不改文档（票据 L11）
**PASS（附问题 1：替换当前在活动块外的重映射缺陷）**
- 替换经 `FindSession::replace_current/replace_all` → `EditingSession::replace_range/replace_ranges` 写回唯一共享源码，防抖自动保存、失败草稿/重试/阻止导航沿用共享会话：`src/find.rs:176-224`、`src/session.rs:420-496`、`src/app.rs:1650-1741`。
- 预览替换后刷新 blocks/preview/outline/stats/theme_motion 派生状态并重开活动块（不跳整页源码）：`src/app.rs:1697-1710`、`src/app.rs:1753-1762`。
- `replace_ranges` 改用 `replace_text_recorded`，全部替换成为共享撤销历史中的单次可撤销步骤：`src/session.rs:490-495`；测试验证替换当前/全部实时重渲染、磁盘防抖写回、共享撤销/重做与长度变化跨块重映射：`tests/headless_instant_find.rs:529-639`。
- 空查询/零匹配：按钮禁用，Enter/Shift+Enter 状态不变，文档字节不变：`tests/headless_instant_find.rs:171-184`、`:341-367`；`FindSession` 在空查询/零匹配/无效 range 时 no-op：`src/find.rs:178-209`、`src/find.rs:294-314`、`src/find.rs:432+` 单元测试。
- **问题 1**：`resync_preview_after_replace` 对 `replace_all == false` 但当前匹配不在活动块内时，仍然用 `old_matches`（全部旧匹配）调用 `map_after_batch_edits` 计算长度 delta，见 `src/app.rs:1701-1709`、`src/app.rs:1723-1740`、`src/app.rs:2254-2273`。此时只替换了 `current` 一个匹配，却把其他未替换匹配的长度变化也算进活动块偏移，活动块/选区会映射到错误块。可经「面板打开时点击另一块」或「多次点替换当前且当前匹配已跨块/回绕到活动块之前」触发；文档源码本身仍正确，但活动块/选区错位，且与 `docs/amarkdown-design.md:234`「替换当前把光标折叠在替换文本末尾」在活动块外场景不符。

### 1.4 表格/数学/图片/TOC 与自定义块语义；跨块替换后结构更新不跳整页源码（票据 L12）
**PASS（附观察）**
- 标准块（含 table/math/image/`[TOC]`）命中激活并选中匹配、表格替换结构更新：`tests/headless_instant_find.rs:390-435`（表格 `项目一`、行内/显示数学循环、图片 alt、`[TOC]`）、`:642-685`（段落替换为 `# 改变标题` 后块类型即时变化、无整页 Source、共享撤销恢复结构与字节）。
- 自定义块（tabs/fold/增强代码）命中时关闭标准内联块、记住源偏移并滚动自定义块行键，面板保持焦点且可替换，替换经共享源码实时重渲染：`src/app.rs:1511-1531`、`src/app.rs:1576-1585`；测试覆盖 fold/tabs/增强代码块的滚动可见性、源码按钮可聚焦与替换写回：`tests/headless_instant_find.rs:437-526`。语义与用户故事 50 + 架构决策（自定义块首版不嵌套内联编辑）一致，审计/设计/README/手动清单均有明示（`docs/amarkdown-audit.md:1492,1511`、`docs/amarkdown-design.md:233`）。
- 观察：自定义块内多个匹配时没有块内高亮/选区（仅状态计数与同一块滚动），且表格/数学/图片/TOC 只测了激活/选区未逐一测替换；均属非阻塞覆盖/UX 边界，通用路径成立。

### 1.5 保存失败保留草稿/重试/阻止不安全导航；换笔记/返回库/切换模式查询规则（票据 L13）
**PASS**
- `enter_reading` 先提交待写编辑、关闭内联块与查找面板并保留查询/替换/大小写；`enter_edit`/`show_preview`/`show_preview_action` 关闭面板保留同文档状态：`src/app.rs:1219-1242`、`src/app.rs:1287-1310`。阅读中所有 find 命令因 `find_editable_screen` 为 false 而 no-op：`src/app.rs:1403-1411`。
- 返回库/换笔记/清除当前文档/外部打开沿用既有 `find.reset()`（既有路径，工单未破坏）：`src/app.rs` 现有 reset 调用；共享 FindSession reset 清空全部字段：`src/find.rs:226-245`。
- 保存失败保留内存草稿/重试/阻止返回：`tests/headless_instant_find.rs:688-740`；阅读隐藏入口/只读、退出与预览↔源码切换保留查询/替换/大小写、返回库/换笔记重置：`tests/headless_instant_find.rs:743-832`；既有 `tests/headless_find.rs:643-682` 同步断言预览可重开并保留状态。

### 1.6 无障碍/焦点/双视口/软键盘几何/静态约束（票据 L14）
**PASS**
- 390×844（键盘 260）与 360×640（键盘 240）× 标准/特大字号 × 安全区 `[24,12,16,12]`：顶栏/面板/主滚动区/活动块卡片/内联编辑器均不越界不裁剪，Esc 关闭后主区恢复且焦点回活动块编辑器；明暗双主题面板/按钮颜色取自 `StudyPalette::paper/border`，匹配/零匹配与全部控件无障碍名称通过 `assert_a11y_clean`：`tests/headless_instant_find.rs:920-1109`。
- 单一 headless 接缝：新测试仅用 `common`、`launch_in`/`launch_local`、role/无障碍名称/temp root 字节/几何/键盘，未读私有 state、未断言内部 element key、未硬编码 hex（grep 新测试无 `#hex`/`.key(`/`rt.state`），颜色由 `StudyPalette::for_theme` 派生（`:1056-1074`）。
- 无新增 zh-CN 文案（`src/strings.rs` 仅注释更新 1 行）；无新依赖/权限/Kotlin/wire 改动（diff 仅 `src/`、`tests/`、`docs/`、README/GLOSSARY/`.scratch`）；`tests/zh_cn_strings_audit.rs`/`offline_audit.rs` 在全量日志通过。
- Tab 顺序显式 1..7 并在既有测试同步：`tests/headless_instant_preview.rs:270-277`、`tests/headless_document_actions.rs:99-125`、`tests/headless_theme.rs:2362-2388`；360 宽容量计算：顶栏内容宽 336−2×14=308，返回 38+6 动作钮 228+5×6 间距 30=296，可行无溢出。

## 2. 范围蔓延 / 既有功能回归

- **无 scope creep**：仅预览顶栏入口/共享面板挂载、`app.rs` find 预览路径与替换重映射、`editor.rs` 可见性、`session.rs` 1 行撤销修复、测试与文档；无无关重构、无新模块/依赖/权限/平台桥。
- **既有 edit find**：`find_editable_screen` 对 Edit 仍为 true（`src/app.rs:1403-1411`），预填/选择/状态逻辑未变，仅函数签名加 `Tx` 供预览滚动；`tests/headless_find.rs` 13 项通过，原断言仅把「预览无查找控件」更新为新入口并保留重开状态断言（`:659-682`）。
- **即时预览默认编辑/活动块编辑/撤销/斜杠/格式**：`instant.rs` 未改；`app.rs` 仅在 find 路径调用 `commit_block_editor_state`（无本地 diff 时 `commit_edit` 返回 None 无副作用，`src/instant.rs:900-918`）。`tests/headless_instant_writing.rs` 17 项与 `headless_instant_preview.rs` 33 项全通过。
- **阅读/大纲/TOC/分享/设置/主题动效/多目录/外部文件/返回手势**：相关源文件未改（仅 `view.rs` 顶栏新增按钮）；既有测试在全量日志中全部通过（含 `headless_reading`、`headless_outline`、`headless_document_actions`、`headless_theme_motion`、`headless_directories`、`headless_external_open`、`headless_back_gesture`）。
- **Golden**：`git diff --name-only` 仅 104 张 `preview.png`/`blocks.png`（50 上游 preview + 50 上游 blocks + 书房浅/深 preview/blocks 4 张 = 104），`library`/`edit-palette` 0 张变化；与审计 §48 / snapshot README 一致。根因（新增 1 个仅图标圆钮描边 + 弧距 8→6，`blocks` 复用预览顶栏）合理；联合审计 6,136 文字 / 3,432 边框（每主题 118/66、书房子集 236/132）与 `t13-theme2.log` 一致。

## 3. 文档 / 计数 / 审计 / 快照真实性

已核对并一致：
- `python3 scripts/check-docs.py` 输出 `audit sections 1..48, manual sections 1..24, current tests 518 (#[test] matched)`，RC=0；`git diff --check 0c9f6c1..a9404d9` RC=0。
- `/tmp/opencode/t13-full-check.log`：47 个 `test result` 行合计 **518 passed / 0 failed / 0 ignored**，RC=0，含 `headless_theme` 19 passed（208 PNG 快照/对比审计）与 Android/Kotlin 检查通过。
- `/tmp/opencode/t13-coverage.log`：46 个结果行合计 517 passed（fast 模式跳过 1 项 theme snapshot），23 个可执行核心模块 ≥80%，`wire.rs` N/A，数值（app 93.51%、session 92.97%、find 95.82%、blocks 97.29%、instant 95.92% 等）与审计 §48 完全吻合。
- `/tmp/opencode/t13-theme2.log`：19 passed、RC=0、208 PNG 对比度/区域统计与文档吻合；`/tmp/opencode/t13-theme.log` 的 1 项失败（`theme_controls_exist_only_in_the_settings_dialog` 断言 7 vs 6 顶栏按钮）是更新测试前的中间日志，随后主题重跑与全量 check 均已修复通过，非遗留缺陷。
- 快照实际：208 张 PNG、总大小 **18,116,278 字节**、单张 **42,317–137,720 字节**，与审计/README 完全一致；104 张修改清单核实仅 preview/blocks。
- 规格更新（`.scratch/theme-instant-preview/spec.md:156,197,200`）与 issue 备注（票据 L16，状态 `ready-for-agent`、验收框保持未勾选、注明待主代理评审）真实不冒称已关闭；真机项在 `docs/android-saf-manual-verification.md:649-657` §24、审计 §48 L1511、设计 L235、规格/README 均保留 **UNVERIFIED**。
- 审计 §48 L1508 验证记录内含定向/全量日志路径与具体结果，与日志相符；§48 L1510 如实记录 `scripts/crap-gate.sh --base 0c9f6c1` RC=1（仅 baseline regression，改动函数 CRAP ≤8，沿用既有惯例未刷新 baseline）——属已披露的可选质量门禁状态，非隐瞒。

**文档问题 2（Low，事实笔误）**：`docs/amarkdown-audit.md:1506` 写 "`src/{find,instant,blocks}.rs` 单元计数保持 16/16/10"，实际 `src/find.rs` 为 **4** 项、`src/instant.rs` 16、`src/blocks.rs` 10（grep `#[test]`：4/16/10；全量 518 计数包含 find.rs 4 项）。应为 4/16/10 或只列 instant/blocks 的 16/10。README 测试清单同样只列了 instant(16)/blocks(10) 未列 find(4)，不矛盾但建议一并澄清。

**文档问题 3（Low/过程）**：`quality/crap-baseline.json` 未刷新导致可选 `scripts/crap-gate.sh --base 0c9f6c1` 基线回归门禁 RC=1；审计 §48 已如实披露、改动函数 CRAP 全部 ≤8，且 CI/本地按项目约定为 opt-in，不构成 Spec 验收失败，但若主代理要求所有已记录验收入口全绿，需要在合并/后续提交刷新 baseline 或明确接受该既有漂移。

## 4. Issues 汇总

1. **[P2 / 需修复] 替换当前在活动块与当前匹配不同块时活动块/选区映射错误**
   - 证据：`src/app.rs:1685-1709`（对 `all=false` 也传全部 `old_matches`）、`src/app.rs:1717-1741`（仅当 `inside_active` 走 caret 分支，否则走 `map_after_batch_edits`）、`src/app.rs:2254-2273`（对所有 `matches` 累加 delta）。
   - 复现思路：文档多块多匹配；`查找` 命中后多次点「替换」使当前匹配跨块/回绕，或面板打开时点选另一块再点「替换」。只替换 1 个匹配，却按所有旧匹配长度变化平移活动块，活动块可能跳到相邻错误块且选区错误；文档字节不受影响。文档 `docs/amarkdown-design.md:234`/`README.md:40-41` 声称「替换当前保持光标在替换文本末尾」在该子场景不成立。
   - 建议：`!all` 时仅用 `current` 范围做单次 delta 映射（或统一在替换后定位到被替换匹配所在块并把光标折叠在替换末尾）；补一条重复「替换当前」跨块/回绕的 headless 回归测试。
2. **[P3 / 文档笔误] 审计 §48 单元测试计数 16/16/10 与实际 4/16/10 不符**（`docs/amarkdown-audit.md:1506`）。
3. **[P3 / 质量门禁记录] `scripts/crap-gate.sh --base 0c9f6c1` RC=1 仅 baseline regression**（已在 `docs/amarkdown-audit.md:1510` 如实记录；改动函数 CRAP ≤8）。

## 5. 结论

工单 13 的 6 条验收项、用户故事 42–61 中与本切片相关的全部行为、单一 headless 接缝约束、无 scope creep / 无新依赖权限 / 无新文案 / 无内部 key/硬编码 hex、104 张 golden 的范围与理由、518 测试/覆盖率/文档计数与真机 UNVERIFIED 标注均核实通过。核心功能可接受，但存在 1 个替换当前重映射边界缺陷（P2）与 1 处审计计数笔误（P3），建议修复/更正后关闭工单；故 verdict 为 **PASS WITH ISSUES**。
