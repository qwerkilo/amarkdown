# AMarkdown 测试体系增量复核设计（docs profile）

> 注：本文是实施前的设计快照（记录当时基线：455 项静态测试、14 个核心模块）。实施后权威计数为
> **468 项测试**、**24 个核心模块（23 个可执行 + `wire.rs` N/A）**，完整收尾证据见
> `docs/amarkdown-audit.md` §38–§39；历史设计数字不回改。

- 日期：2026-12-30
- 前序设计：`docs/test-quality-design.md`（已落地 11 个工单与双轴评审修复）
- 本设计只覆盖增量复核与补缺；不重做已落地测试体系。

## 1. Summary

本项目已经有一套可运行的质量体系：455 项静态测试、208 张主题 golden PNG、14 个核心模块
（13 个可执行 + `wire.rs` N/A）≥80% 行覆盖门禁、CRAP 改动函数 ≤10 + 基线不退化门禁、
5 个纯逻辑模块的 report-only 变异测试、QA 流程文档与 CI/手动的质量工作流；密钥扫描在上一轮
由用户明确选择暂缓。

本轮用户再次确认目标：按项目性质复核正常/边界/异常/权限/数据/回归六类测试并补全合适缺口，
评估 CRAP（目标 10）、单元测试、Gherkin、QA 流程、质量指标、变异测试、覆盖率、密钥扫描、
越权/注入以及 e2e 是否需要调整，且尽可能交给子代理执行。结论是**增量复核、风险驱动补缺**：
保持现有门禁与唯一 headless 应用接缝，不引入 e2e 或 Gherkin runner，不启用密钥扫描，不追
历史 CRAP 债；补上审计发现的 11 个具体测试缺口并修正弱断言/内部耦合，同时先实测再扩覆盖率
门禁候选模块。

## 2. Terms

见 `GLOSSARY.md`。本次新增并记录：

- **Headless app seam**：唯一主要功能验收测试入口。
- **CRAP baseline**：改动函数 CRAP ≤10 之外的存量基线。
- **Report-only mutation testing**：五模块变异测试仅报告不阻断。

续用：

- **单一 headless 应用接缝**：`tests/common/mod.rs` 的 `app_spec`/`app_with_state` 启动真实
  Rune 应用，断言 role/名称/可见文本/几何/焦点/键盘/文件字节/PNG；纯逻辑与协议模块允许
  `#[cfg(test)]` 单元测试或已在 `docs/amarkdown-audit.md` 列出的补充协议测试。
- **六类测试**：正常、边界、异常、权限、数据完整性、回归。
- **CRAP 基线**：`quality/crap-baseline.json` 的历史函数记录；改动函数必须 ≤10 且不得相对
  基线退化。
- **Report-only 变异测试**：`scripts/mutants.sh` 跑五个纯逻辑模块，记录 killed 比例用于观察，
  不作为 PR 阻断。

## 3. Why

用户要求确认六类测试是否完整、是否有必要引入 CRAP（目标 10）、单元测试、Gherkin、QA 流程、
质量指标、Mutation Testing、覆盖率、密钥扫描（先确认）、越权/注入测试以及按情况考虑 e2e
框架，并希望实现工作尽量由子代理承担。

上一轮已经解决大部分基础设施问题，但近期新增了大量功能（52 套主题与 17 套动效、主题编辑
器、主题 JSON 导入导出、块级即时预览/结构编辑/写作工具、自定义块源码入口、Library 搜索/
树/文件操作、设置与分享等），测试数量增长到 455 项，但尚未针对这些新交互做完整六类缺口
复核；同时现有覆盖率门禁只覆盖早期 14 个核心模块，新增状态模块尚未纳入。

## 4. Locked decisions

相关 ADR：`docs/adr/0001-single-headless-app-seam.md`（单一 headless 接缝、无 Gherkin/e2e）、
`docs/adr/0002-crap-baseline-and-measured-coverage.md`（CRAP 改动函数与实测扩围覆盖率）、
`docs/adr/0003-defer-secret-scanning.md`（暂缓密钥扫描）。所有决定均可后续调整。用户逐轮确认的关键决议如下
（均为页面答复 `A`）：

1. **Q1 — 增量复核而非重做**：在现有 455 项测试与门禁基础上复核六类缺口，只补必要用例、
   修复与门禁缺口；不重新设计/替换已落地体系，不只出报告不改代码。
2. **Q2 — 密钥扫描继续暂缓**：不新增自写离线脚本、不接入 `scripts/check.sh`、不在 CI 增加
   gitleaks；维持人工评审 + 发布前检查清单。当前仓库无跟踪的 keystore/凭据文件，上一轮
   gitleaks 对工作树与全历史实测 0 命中。未来出现签名配置/CI secrets 或用户要求时再重开。
3. **Q3 — 不追 CRAP 历史债**：维持“改动函数 ≤10 + 基线不退化”；本轮不清理历史基线中的
   `src/` 54 个 >10 函数（29 个 >15、11 个 >30；多数 `android.rs` 无覆盖率记录，非 Android
   高值包括 `outline::parse_inline` 45.2、`blocks::scan_top_level_markdown` 37.3、
   `library_session::confirm_form` 32.0），也不放宽阈值到 ≤15。
4. **Q4 — 不引入 e2e 框架**：不引入 `tester-army/e2e` 或新的 Android instrumentation/
   UiAutomator 流水线；保持单一 headless 应用接缝 + `docs/android-saf-manual-verification.md`
   真机手动清单。本机与当前 CI 无 Android 设备/模拟器。
5. **Q5 — 先测量再扩覆盖率门禁**：先用现有覆盖率数据测量候选模块，把稳定达标（≥80% 行覆盖）
   且非纯 UI 胶水的新模块加入覆盖率门禁；变异测试维持现有 5 个模块（`outline`/`find`/
   `format`/`stats`/`settings`）report-only，不扩为阻断门禁。
6. **Q6 — Gherkin 保持不引入 runner**：继续使用 Rust headless 场景测试 + `docs/qa-process.md`
   的 Given/When/Then 映射；不引入 cucumber-rs 或 `.feature` 运行器。
7. **Q7 — 补测取舍标准**：优先真实风险缺口（权限/异常/数据完整性与回归防退化，其次边界），
   不追求重复堆数量；不以覆盖率为唯一指标，不只补新功能，也不为每个函数写单元测试。
8. **Q8 — 补上审计清单全部 11 项并修弱断言**：按第 6 节的缺口清单全部补测，同时修正可执行的
   弱断言/内部耦合；不选只补高风险子集或只修断言。
9. **Q9 — 保持测试层级约定**：功能验收只用单一 headless 应用接缝；纯逻辑/协议才允许直接
   `#[cfg(test)]` 单元或已列出的补充协议测试；不为新增 UI 组件大量补直接单元测试，也不把
   headless 测试改写成模块单元测试。

## 5. Routine choices

- 所有新增测试实现后同步更新 `docs/amarkdown-audit.md`、`docs/qa-process.md` 与当前测试计数；
  不修改历史工单快照。
- 实现可由子代理并行承担（用户明确要求“尽可能让子代理去做”），但必须遵循 `CODING_STANDARDS.md`：
  缺陷回归先失败后通过，功能测试走单一 headless seam，避免内部 key/私有状态断言，新增 UI
  文案只进 `src/strings.rs`，跨表面文档同步。
- 涉及 Rune 行为时遵循 `rune` skill：先查锁定 rev `0fd8df2c22868b647138cae634ff9f9911ac6344`
  的 Rust 源码/compiled examples/API index，再写实现；验证用 headless `Runtime`/CLI。
- 不新增 Rune 依赖、权限、网络或 APK Manifest 权限；沿用当前 208 张主题 golden 基线与
  6,136 文字 / 3,328 边框审计区域（任何有意视觉变更需单独写理由并刷新）。

## 6. Verified facts（探索与审计结果，非用户决策）

- 当前 `main` 合并主题切换修复后为 455 项静态测试；`scripts/check.sh` 完整运行 RC=0：
  455 passed / 0 failed / 0 ignored（含 208 张 golden 逐字节校验）、fmt、clippy `-D warnings`、
  Android target check、Kotlin 6 应用 + 23 Rune 宿主源 → 135 classes。
- 覆盖率门禁 `scripts/coverage.sh` 覆盖 `blocks`、`outline`、`find`、`format`、`stats`、
  `settings`、`images`、`wire`(N/A)、`saf`、`files`、`session`、`theme_file`、`theme_motion`、
  `instant` 共 14 模块；阈值 80% 行覆盖。
- 变异测试 `scripts/mutants.sh` 默认只跑 `src/outline.rs`、`src/find.rs`、`src/format.rs`、
  `src/stats.rs`、`src/settings.rs`，目标 ≥80% killed，report-only。
- 当前覆盖率门禁尚未纳入的新模块包括 `theme`、`theme_builtin`、`theme_editor`、`library_session`、
  `library`、`image_session`、`image_picker`、`surface`、`sheet`、`frame`、`palette`、`share`、
  `root`、`app`、`view`、`editor`、`android` 等。
- CRAP 基线 `quality/crap-baseline.json` 共 1011 个条目；其中 `src/` 下 54 个函数 CRAP >10
  （29 个 >15、11 个 >30），含 `android.rs` 等无覆盖率路径与 3 个大型解析/状态函数。
- 只读子代理审计（未改文件）发现 11 个具体六类缺口与若干弱断言：
  1. **正常**：即时预览活动块有未提交文本/IME 时复制/分享，现有 `headless_document_actions`
     只覆盖 Source editor，且分享路径可能未 `commit_block_editor_state` → 可能分享旧文本或丢失
     preedit。
  2. **边界**：含 CRLF+BOM 文档在即时预览做斜杠片段/格式修改及撤销重做，可能混入裸 LF 或破坏
     BOM（现有只测结构 Enter）。
  3. **边界**：主题导入/导出挂起时再次点击/第二个动作（`tests/headless_theme_files.rs` 只测关闭
     选择器）→ 平台选择器结果可能互相覆盖/取消。
  4. **异常**：列表后源笔记被外部删除再重命名/删除 → 陈旧行上的破坏性命令应显示可读错误、
     保留兄弟项且不误删/重建。
  5. **异常**：设置多键部分失败（`select_theme_card` 槽写入成功但 `appearance` 失败）→ 重启后
     槽/外观可能不一致；现有 `FailingStore` 总是全失败。
  6. **权限**：打开重命名/删除确认弹窗期间权限被撤销（现有只在新建时 `revoke_on_create`）→
     确认后应进入撤销 gate 且磁盘/树保持不变。
  7. **权限**：即时预览活动块待自动保存（防抖中）时权限撤销；现有撤销测试用整页 Source editor
     → gate 接管不得丢内联草稿/IME 或残留旧块状态。
  8. **数据完整性**：删除当前笔记前用过即时编辑/自定义块源码返回，再打开另一篇笔记 → 陈旧
     活动范围/源码返回状态不能影响下一篇文档。
  9. **异常**：即时预览粘贴损坏图片（成功粘贴已覆盖，损坏错误横幅只在 Source editor 测过）→
     错误路径不得关闭/丢失活动草稿或误触发保存。
  10. **回归**：通过内联编辑让文档跨过/降回 64 KiB 或 30,000 Unicode 字的动效阈值并撤销 →
      计数缓存应随源更新（现有只打开预设大小文件）。
  11. **回归**：首次引导/撤销 gate 下固定外观跨类别选主题（gate 测试只选同类别 Ayu Light）→
      新入口应切换固定外观并持久化。
- 弱断言/内部耦合：`tests/headless_theme_motion.rs:809` 的 OR 断言
  (`starts_with(before) || contains('新'))` 可能未验证目标编辑；动效测试大量断言引擎 metadata
  (`animating()`/`loop_phase`/`presentation_count`/`rt.state.surface`) 而非可观察像素/树；
  图片/主题测试直接读 `rt.state.image_session` 与存储 key；部分新测试依赖内部 key 或
  `by_key`/`file-card-*` 前缀。

## 7. Implementation plan（供后续实施代理执行）

按风险与依赖建议顺序（可并行但共享工作树需协调）：

1. **补测 11 项缺口（优先权限/数据/异常/回归）**：全部走单一 headless 应用接缝（必要时用
   现有协议测试 seam），逐项先写失败回归（缺陷类）再修复实现，新增测试登记到
   `docs/amarkdown-audit.md`。至少覆盖上述每个编号的具体场景与断言，不引入内部 key/私有状态
   依赖；若需新 helper 放入 `tests/common/mod.rs` 共享。
2. **修正弱断言/内部耦合**：将 `headless_theme_motion.rs:809` OR 断言改为精确验证目标编辑；
   能用 role/name/树/像素/几何断言的动效 metadata 断言改为可观察行为（确需引擎测量时移入
   已列出的协议测试并解释）；移除新测试对私有 `state` 与内部 key 的依赖或迁移到公开 API/
   可观察断言。
3. **覆盖率候选实测与门禁扩围**：在最新 `main` 上运行 `scripts/coverage.sh`（或
   `cargo llvm-cov` 生成 LCOV），记录 `src/` 各非 Android 模块行覆盖率；将行覆盖稳定 ≥80%
   且非纯 UI 胶水的新模块（如 `theme`、`theme_editor`、`library_session`、`image_session`、
   `surface`、`sheet`、`frame` 等待实测确认者）加入 `scripts/coverage.sh` 的 targets 与
   `docs/qa-process.md`/`README.md`/`AGENTS.md`/CI 文案；未达标模块不强行设门槛，先记录或补测。
   保持 `wire.rs` 为唯一 N/A；`android.rs` 继续不纳入 host 覆盖率门禁。
4. **验证与文档收尾**：运行完整 `bash scripts/check.sh`（当前约 >10 分钟，必要时 `--fast`
   内循环仅跳过 208 张 golden 检查，合并前跑完整）、`cargo test --offline`、`cargo fmt --check`、
   `cargo clippy --offline --all-targets -- -D warnings`、`cargo check --target
   aarch64-linux-android --offline`、`bash scripts/kotlin-check.sh`；更新权威测试计数、QA 流程、
   审计 §37+；不引入新 PNG 变更（除非测试补测本身暴露需修复的视觉缺陷，按既有 snapshot
   rationale 规则处理）。
5. **可交给子代理的工作**：只读审计/覆盖率测量可由子代理；实现可拆为（a）11 项测试补缺、
   （b）弱断言修正、（c）覆盖率门禁扩围与文档同步；每个子代理需带完整上下文并遵循
   `CODING_STANDARDS.md` 与 Rune skill。

## 8. Risks

- **测试脆弱性**：headless 动效/主题测试可能因 Rune 布局/字体/CJK 文案变化而脆弱；避免内部
  耦合可减少维护成本，但像素级断言仍依赖固定 Rune rev 与字体。
- **补测引入行为修复**：11 项缺口可能暴露真实缺陷（如活动块复制/分享未提交 IME、部分设置
  写入失败、权限撤销竞态），修复必须遵守 bug-fix red→green 与现有草稿/失败语义，避免为过
  测试改坏行为。
- **覆盖率门禁扩围过严**：新模块可能包含大量 UI 胶水或不可测分支；采用实测后再纳入策略，
  不达标的模块不强设 80% 门槛，避免无意义补测。
- **密钥扫描未启用**：用户明确选择暂缓；若未来加入签名/CI secrets，需重开 Q2 并优先采用
  离线高信号扫描 + CI gitleaks 全历史扫描。
- **Android 真机仍 UNVERIFIED**：本机无设备/模拟器，本轮不引入 e2e；真机 SAF/IME/TalkBack/
  SharedPreferences/文件关联等仍依赖 `docs/android-saf-manual-verification.md` 手动验证。
- **CRAP 历史债**：54 个 `src/` 函数 >10 留作基线记录；若后续新改动触及这些函数仍需满足改动
  后 ≤10，可能需要在修复时拆分函数。

## 9. Deferred

- **密钥扫描（Q2 继续暂缓）**：不创建离线扫描脚本、不改 `scripts/check.sh`、不加 CI gitleaks；
  重开条件：仓库引入签名/发布/CI 凭据配置，或用户要求启用。建议重开方案：离线高信号 grep
  脚本 + CI gitleaks 全历史扫描（当前 0 命中）。
- **Cucumber/Gherkin runner（Q6）**：不引入；重开条件：需要可执行 BDD 且 headless 测试无法表达。
- **e2e 框架（Q4）**：不引入 tester-army/e2e 或 Android instrumentation；重开条件：有可长期
  连接的真机/模拟器 CI 环境，或用户要求设备端自动化冒烟。
- **CRAP 历史债清理（Q3）**：不清 54 个 `src/` >10 函数；重开条件：用户要求全仓库 CRAP ≤10
  或某严重函数在改动中被触及。
- **覆盖率候选模块的最终名单**：设计阶段确认“实测后扩围”策略；具体纳入哪些 `src/` 模块以
  第 7 节第 3 步的新鲜 LCOV 实测结果为准，实施时在 `scripts/coverage.sh` 与文档记录。

## 10. Open threads

无未决讨论线程；页面 Finish 时所有 9 个问题均已答复（q1–q9 均为选项 A），无 reopened 问题。
