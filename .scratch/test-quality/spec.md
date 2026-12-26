# 测试体系与质量门禁规格

Status: ready-for-agent

## Problem Statement

AMarkdown 已有多组 headless 功能验收测试，但维护者无法快速判断测试是否完整覆盖**正常、边界、异常、权限、数据、回归**六类场景：纯逻辑模块几乎没有补充单元测试，SAF listing 条目名称、`LocalDir` 符号链接、编辑中权限撤销、`FileError::TooLarge` 的 UI 路径、UTF-8 BOM/混合换行等真实边界缺少覆盖，已有“wire 映射”测试也没有真正读取 Kotlin 源码。与此同时，代码复杂度没有可见性，改动函数没有 CRAP 门槛，覆盖率与变异测试没有度量，本地 `check.sh` 与 CI 检查范围不一致（缺 Android target 检查与严格 Kotlin 检查），也没有一份说明测试分类、门禁分层、场景映射与发布前检查的 QA 流程文档。维护者希望在不引入冗余运行时、不拖慢本地快速反馈、不伪造真机验证结论的前提下，补齐测试用例并建立分层可重复的质量门禁。

## Solution

分两批交付，每批独立验证、独立提交：

1. **测试分类补全与安全/数据修复**：用失败测试驱动修复两个本地可复现的边界缺陷——SAF listing 非法条目过滤、LocalDir 符号链接逃逸；补齐 wire↔Kotlin 真实源码一致性、图片 base64/data-URL/alt 纯逻辑矩阵、编辑中权限撤销与 pending autosave、`TooLarge` 错误 UI、BOM/混合换行保真、find/stats/settings/saf/blocks 纯逻辑单元、离线与 zh-CN 审计扩展；把“每个 bug 修复必须带失败→通过的回归测试”写入编码标准；同步审计文档并按六类测试矩阵记录。
2. **质量度量、CI 与 QA 流程**：新增本地脚本完成覆盖率（11 个核心纯逻辑模块每文件行覆盖 ≥80%）、CRAP 改动函数门禁（改动函数 ≤10，并用提交的基线防存量函数退化）与限定模块变异测试（五个目标模块，≥80% killed 指标，仅报告不阻塞 PR）；将本地 `check.sh` 与 CI 的 Android target 检查、严格 Kotlin 类型检查对齐；CI 增加阻塞的 `quality` 任务与手动/定时的 mutation 任务；新增 QA 流程文档（六类测试矩阵、分层门禁、命令、Given/When/Then 场景映射、发布前检查）并同步 README、AGENTS 与审计记录。

本轮不实施密钥扫描，不引入 Cucumber/Gherkin 运行器，不改变任何用户可见界面行为，8 张主题 golden PNG 保持逐字节不变；真实 Android 设备行为仍按手动验证清单诚实标注为 UNVERIFIED。

## User Stories

1. 作为维护者，我想要一份本项目的六类测试（正常、边界、异常、权限、数据、回归）现状矩阵，以便一眼看出测试强项与缺口。
2. 作为维护者，我想要每个发现的 bug 修复都带先失败后通过的回归测试，以便同类回归不会再次溜进主干。
3. 作为安全审阅者，我想要 SAF 列表返回的非法条目名称被丢弃且不进入路径或界面，以便恶意/损坏的 provider 输出无法注入路径穿越或控制字符。
4. 作为 SAF 协议测试者，我想要全非法列表返回空结果、合法条目保持排序，以便单个坏条目不致整个文件夹不可用也不导致崩溃。
5. 作为在笔记目录里使用符号链接的用户，我想要指向 notes root 之内的符号链接继续工作，而指向根外的链接在读取、写入、新建、改名、删除时被拒绝并在列表中跳过，以便我既不被误伤也无法通过链接逃出授权目录。
6. 作为主机文件提供者使用者，我想要当 notes root 本身是符号链接时仍以真实规范根为安全边界，以便相对路径解析一致且没有逃逸。
7. 作为维护者，我想要一个真正读取 Kotlin 源文件的 wire 一致性测试，以便 Rust 与 Kotlin 之间的状态码、错误码、pick 错误、结果字面量与 32 MiB 上限发生漂移时立刻失败。
8. 作为图片嵌入维护者，我想要 base64、data-URL（缺失/大写/额外参数/非图片 MIME/空 payload/超大 payload/非法字符/错误填充）与 `sanitize_alt` 的纯逻辑边界矩阵有单元测试，以便解码与替代文本清洗的异常路径有直接诊断。
9. 作为编辑中用户，我想要当权限在自动保存待写期间被撤销时不丢内存草稿、不写入磁盘、显示撤销 gate，并在恢复授权后仍能保存我的草稿，以便权限抖动不会造成数据丢失。
10. 作为读者，我想要打开超过读取上限的文件时看到明确的 `TooLarge` 错误提示且文件库仍可使用，以便大文件错误不会让应用卡死或崩溃。
11. 作为写作者，我想要带 UTF-8 BOM、CRLF、LF、孤立 CR 或混合换行的 Markdown 文件在打开、编辑并自动保存后保留未编辑部分的原始字节（BOM 与换行不被自动剥离或规范化），以便我的真实文件按我写下的格式保存。
12. 作为评审者，我想要 find、stats、settings、saf、blocks 等纯逻辑模块有本地边界/异常单元测试，以便失败能定位到具体函数而不是只从 headless 场景间接暴露。
13. 作为质检执行者，我想要覆盖率脚本对 11 个核心纯逻辑模块在完整测试套件下逐文件检查行覆盖率 ≥80%，以便低于门槛时 CI 失败并指出文件与百分比。
14. 作为维护者，我想要 CRAP 门禁对本次改动的函数强制 CRAP ≤10，以便新增或修改逻辑不能以低测试覆盖换取高复杂度。
15. 作为维护者，我想要已提交的全仓 CRAP 基线防止未改动函数的分数退化，以便覆盖率下降或复杂度增加不会悄悄恶化既有函数。
16. 作为维护者，我想要一个显式的基线更新方式，以便只有经过审阅的覆盖率/复杂度变化才刷新基线。
17. 作为维护者，我想要把现有 27 个圈复杂度 ≥10 的存量函数记录为重构债务而不是让它们阻塞当前工作，以便质量门禁可执行且透明。
18. 作为维护者，我想要变异测试脚本限定在 outline、find、format、stats、settings 五个纯逻辑模块并支持分片，以便我可以按需获得真实变异分数而不拖慢 PR。
19. 作为维护者，我想要变异测试以 ≥80% killed 为报告指标、通过手动或定时 CI 任务运行且不作为 PR 阻塞门禁，以便把成本高的测试放在异步节奏。
20. 作为贡献者，我想要本地检查保持快速，只运行 fmt、clippy、离线测试、Kotlin 检查与 Android target 检查，以便日常反馈不因覆盖率/变异测试变慢。
21. 作为贡献者，我想要缺少 Android/Kotlin/质量工具时本地脚本明确报告 skip，并在 STRICT 模式下失败，以便缺少依赖不会被误当成通过。
22. 作为贡献者，我想要 CI 的测试任务在 ubuntu 上运行 fmt、clippy、锁定测试、严格 Kotlin 检查和 Android target 检查，以便本地与 CI 的实际门禁一致。
23. 作为维护者，我想要 CI 的质量任务运行覆盖率与 CRAP 门禁并上传覆盖率/CRAP 报告产物，以便每次 PR 都有可复现的质量证据。
24. 作为维护者，我想要一个手动触发并可每周定时的 mutation workflow，以便在不阻塞 PR 的情况下周期性收集变异分数。
25. 作为新贡献者或评审代理，我想要 `docs/qa-process.md` 说明六类测试定义与矩阵、本地/CI/手动门禁、具体命令、Given/When/Then 场景映射与发布前检查清单，以便有单一入口理解如何验证项目。
26. 作为评审代理，我想要 Given/When/Then 场景映射只落在文档中而不引入 Cucumber 运行时或新依赖，以便不增加构建负担与重复接缝。
27. 作为维护者，我想要 `README.md`、`AGENTS.md`、`docs/amarkdown-audit.md` 与 CI 描述同步，以便文档里的检查命令和测试计数与实际一致。
28. 作为维护者，我想要 README 布局表提及新增质量脚本以及 QA 文档入口，以便读者能找到它们。
29. 作为测试审计者，我想要新的补充性协议/单元测试在审计文档中明确列出，并且新增的功能验收仍只通过单一 headless 应用接缝，以便不出现第二套 UI 验收机制。
30. 作为发布审阅者，我想要历史审计段落与旧计数保持冻结、只更新当前权威计数并记录新增计数，以便历史记录不被改写且当前结论可追溯。
31. 作为严格维护者，我想要本轮明确不创建密钥扫描脚本或 gitleaks CI 步骤，并把该决定记录为 Deferred 与重开条件，以便范围与用户决定一致。
32. 作为维护者，我想要视觉界面与 8 张主题 golden PNG 逐字节不变，以便本轮纯测试/工程改动不引入 UI 回归。
33. 作为维护者，我想要本体工作可以拆为两批独立验证与提交，以便测试/安全修复先落地，质量门禁随后接入，各自可审查。
34. 作为诚实状态报告者，我想要本地无法真实运行的 GitHub Actions 工作流与尚未运行的变异测试结果被标注为未验证，而不是声称通过，以便验证声明可信。

## Implementation Decisions

- **分批范围**：工作分两批——
  1. 测试分类补全 + 安全/数据修复 + 编码标准；
  2. 质量脚本、CI、QA 文档与质量基线。
  两批各自独立提交/验证；不改变产品功能行为。
- **TDD 安全修复**：
  - SAF listing 解析（provider 解析层）必须丢弃非法条目名称：空名、`.`、`..`、包含 `/` 或 `\`、包含控制字符；合法条目保留并按名称排序；全部非法返回空列表；使用或抽取共享名称校验规则与库表单/路径校验口径统一。
  - 本地目录提供者解析相对路径时必须在 canonical notes root 边界内：允许指向根内的符号链接；指向根外的目标在 read/write/create/rename/delete 返回 `FileError::InvalidName`；list_dir 跳过越界符号链接条目；实际文件操作使用规范化后的路径以避免解析与操作之间的重定向；root 本身为 symlink 时以 canonical root 为准；不破坏现有路径规则与已有测试。
- **wire ↔ Kotlin 一致性**：补充性测试读取 Rust wire 常量与 Kotlin 源文件（`Wire.kt`、`SafBridge.kt`、`ImageBridge.kt` 的字面量/上限常量），断言成功码、错误码、pick 错误、结果字符串以及 32 MiB 输入上限一致；该测试必须列入审计文档。
- **图片纯逻辑单元**：为 base64 解码、data-URL 解析与 alt 文本清洗补充单元测试，覆盖非法长度/填充/字符/空白、`data:` 头大小写与额外参数、缺失或非图片 MIME、空 payload、超大 payload 的安全拒绝、alt 中的方括号/控制字符/连续空白/路径分隔符处理。
- **headless 场景测试**：
  - 编辑中权限撤销：使用现有可脚本化后端把权限在编辑产生脏草稿、防抖尚未落盘时改为撤销，驱动条件满足保存失败（`PermissionLost`），断言不丢草稿、磁盘字节未变、显示撤销 gate；恢复授权后草稿仍可继续保存（不丢，不依赖私有状态）。
  - `FileError::TooLarge` UI：注入读取返回 TooLarge 的提供者路径，断言错误横幅展示可读文案、不崩溃、库保持可用（按现有错误映射与横幅模式）。
  - BOM/混合换行：打开含 BOM 与 CRLF/LF/孤立 CR/混合换行的源文，经编辑改动中间内容并自动保存，断言 BOM 与所有未编辑区域的原始换行字节保持不变；不新增会话状态、不自动剥离 BOM。
- **纯逻辑单元边界**：
  - find：空查询、Unicode 大小写折叠（ß/ẞ、土耳其 İ/ı、希腊 sigma、重音拉丁）、精确大小写模式、重叠/非重叠匹配、零匹配键盘无操作、非法范围替换不修改源。
  - stats：空文本、纯空白、CJK/拉丁/数字混排、标点、段落的空白行分隔计数。
  - settings：默认值、枚举解析/序列化、缺失/非法/空白逐字段独立回退、写入失败不阻断内存状态。
  - saf：错误码全部映射、picker 错误、缺失 `ok`/`entries`、畸形 JSON、非法路径拒绝。
  - blocks：扫描器对围栏、嵌套等长围栏、tabs/fold/增强代码元数据与畸形回退、top-level Markdown/标题/TOC 扫描的边界。
  - 以上测试不引入新的 UI 接缝、不直接断言内部 key/私有 UI 状态。
- **编码标准**：在既有 `CODING_STANDARDS.md` 增加评审条款：每个 bug 修复必须配一个修复前失败、修复后通过的回归测试；功能验收继续只走 headless 应用接缝；补充性单元/协议测试必须列在审计文档。
- **覆盖率工具与脚本**：新增本地脚本（`scripts/coverage.sh`），使用 `cargo-llvm-cov` 与 rustup 1.99.1 的 LLVM 23 工具（`llvm-tools-preview`）生成 lcov 与报告到独立 target 目录；对 11 个目标模块 `blocks`/`outline`/`find`/`format`/`stats`/`settings`/`images`/`wire`/`saf`/`files`/`session` 按完整测试套件逐文件检查行覆盖率 ≥80%；工具/组件缺失时显式 skip，`STRICT=1` 或 CI 模式失败。
- **CRAP 门禁与基线**：新增本地脚本（`scripts/crap-gate.sh`）调用 `cargo-crap 0.13`：
  - 改动函数门禁使用 `--base origin/<default-branch> --fail-changed --threshold 10`；
  - 全仓回归门禁使用提交的 `quality/crap-baseline.json`（`--format json --all-rows`）与 `--baseline ... --fail-regression`；
  - 脚本提供显式 `--update-baseline` 刷新基线，缺工具按 skip/STRICT 规则处理；
  - 现有 27 个 CC ≥10 函数（最高 `parse_inline` 40、`scan_top_level_markdown` 37、`LibrarySession::confirm_form` 32）作为重构债务记录，不强制本轮重构。
- **变异测试**：新增本地脚本（`scripts/mutants.sh`）调用 `cargo-mutants`，支持 `--file` 分片与报告输出，仅针对 `outline`/`find`/`format`/`stats`/`settings` 五个纯逻辑模块，报告 ≥80% killed 指标，不设 PR 阻塞；本机无 aarch64 预编译时提示需源码构建，CI 使用 ubuntu x86_64。
- **本地检查对齐**：更新 `scripts/check.sh`，保持 fmt/clippy/离线测试/Kotlin 检查的快速路径；增加 Android target 检查（aarch64-linux-android，缺工具链显式 skip，`STRICT=1` 失败）；保持现有 Kotlin 检查的跳过/严格语义。
- **CI 结构**：
  - `test` 任务：fmt、clippy、锁定测试；安装/准备 JDK、Kotlin 编译器、Android platform jar 与 aarch64-linux-android target；以 `KOTLIN_CHECK_STRICT=1` 运行 Kotlin 检查并运行 Android target check。
  - `quality` 任务：安装 Rust 1.99.1 + `llvm-tools-preview` 与固定版本的 `cargo-llvm-cov 0.9.4` / `cargo-crap 0.13.0` 预编译工具，运行覆盖率门禁与 CRAP 两段门禁，上传 lcov/CRAP 报告产物并阻塞失败。
  - 新增独立 mutation workflow（手动 `workflow_dispatch`，可选每周 schedule）运行变异脚本，仅报告不阻塞。
  - 不添加密钥扫描步骤（本决定为首要约束）。
- **QA 文档与同步**：新增 `docs/qa-process.md`，包含六类测试定义与矩阵、分层门禁（本地/CI/手动）、命令、Given/When/Then 场景映射（覆盖正常/边界/异常/权限/数据/回归的代表场景与对应 headless/补充测试）、发布前检查清单、设备未验证项链接；同步更新 `README.md`（布局表、验证说明、QA 入口）、`AGENTS.md`（指向 QA 流程）、`docs/amarkdown-audit.md`（本批次测试矩阵、补充性测试清单、新增计数、当前权威计数；历史段落保持冻结）。不新增 ADR、不改 `GLOSSARY.md`。
- **明确延期**：不实施密钥扫描（自写脚本、check.sh 集成或 gitleaks CI 均不做），记录为 Deferred 与重开条件；不引入 Cucumber/Gherkin 运行时；不做极深 Markdown 嵌套/超大单行压力测试；不新增 Android 真机 Instrumentation 测试；不引入 cargo-audit/deny 门禁；不重构 27 个存量高复杂度函数。

## Testing Decisions

- **好测试的标准**：功能验收只通过单一 headless 应用接缝（`tests/common` 的临时目录根、脚本化后端、启动器、确定性泵帧与元素/PNG/字节断言），断言外部可观察行为（role/无障碍名称/可见文本/几何/焦点/真实键盘输入/写出文件字节/PNG），不断言内部 element key、不读取或直接改写私有状态；补充性测试只针对纯逻辑或协议边界，并明确列入 `docs/amarkdown-audit.md`。测试必须离线、确定、可重复；任何“已测试/未改变”的声明都必须能对应到具体测试与该测试的断言。
- **测试接缝**（与用户确认一致）：
  1. **单一 headless 应用接缝**（功能验收主接缝）：运行中权限撤销 + pending autosave、TooLarge UI 路径、BOM/混合换行 round-trip；沿用现有辅助函数与 `TestBackend`/`TestBackendControl`，不新增 UI 接缝。
  2. **现有补充性提供者/协议接缝**：LocalDir symlink 逃逸用 `tests/files_provider.rs` 的文件系统行为测试；SAF 非法 listing 条目与 wire 映射用 `tests/saf_protocol.rs`（以及 wire 一致性测试）；明确列为补充性测试，不替代 headless 验收。
  3. **现有纯逻辑单元接缝**：`images`、`find`、`stats`、`settings`、`saf`、`blocks` 的 `#[cfg(test)]` 单元测试（`files`/`format`/`outline` 已有先例）；只看模块的公共/纯函数行为。
  4. **静态源码一致性检查**：读取 Kotlin 源文件比对 wire 常量，不引入运行时代码路径或新接缝。
- **被测试模块与新增覆盖**：
  - `SafProvider::parse_listing`、`LocalDir` 路径解析/读写/列举；
  - headless：编辑/自动保存/权限撤销、库错误横幅（TooLarge）、编辑器 BOM/换行保存；
  - 纯逻辑：`images`（base64/data URL/alt）、`find`、`stats`、`settings`、`saf`、`blocks` 扫描与解析、已有 `files`/`format`/`outline` 单元；
  - wire 字面量与 Kotlin 源。
- **先例**：headless 测试沿用 `tests/common/mod.rs` 与 `tests/headless_editor.rs`、`tests/headless_library_actions.rs`、`tests/headless_library_search.rs` 的模式；提供者/协议测试沿用 `tests/files_provider.rs`、`tests/saf_protocol.rs`、`tests/session_protocol.rs`、`tests/settings_protocol.rs`；单元测试沿用 `src/files.rs`、`src/format.rs`、`src/outline.rs` 的 `#[cfg(test)]`；验证入口沿用 `scripts/check.sh` 与 `.github/workflows/ci.yml`。
- **审计与快照**：
  - 新增协议/单元测试须列入 `docs/amarkdown-audit.md`；
  - 本轮不改 UI 主题/布局，8 张主题 golden PNG 必须逐字节不变，审计区域计数保持 234 文字 / 118 边框；
  - 更新当前权威测试计数并把历史计数段落保持冻结；
  - 不新增 Cucumber/Gherkin 依赖或 `.feature` 运行器。
- **工具与验收**：
  - 两批完成后运行 `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-main CARGO_BUILD_JOBS=5 bash scripts/check.sh`（fmt、clippy、离线测试、Kotlin 检查、Android target check）与 `git diff --check`；
  - 在可用环境实际运行覆盖率与 CRAP 脚本并记录结果；无法本地运行的 GitHub Actions 工作流与尚未运行的变异测试须在文档中明确标为未验证（不伪造通过）；
  - 真机 SAF/JNI/IME/SharedPreferences/分享/剪贴板行为仍为 UNVERIFIED，链接 `docs/android-saf-manual-verification.md`。

## Out of Scope

- 密钥扫描（自写脚本、`scripts/check.sh` 集成、CI gitleaks、历史扫描）——本轮明确不做，见 Deferred。
- Cucumber/Gherkin 运行时、`.feature` 执行器或新 BDD 依赖。
- 重构 27 个存量高复杂度函数（仅记录为债务；修改到它们时按改动函数门禁处理）。
- 极深 Markdown 嵌套/超大单行压力测试（未纳入本轮必做清单）。
- cargo-audit / cargo-deny 依赖漏洞门禁（advisory DB 网络拉取问题未验证）。
- Android 真机 Instrumentation/模拟器测试及任何真实设备行为验证。
- 产品功能或视觉修改、主题/布局调整、golden PNG 重新生成。
- 新领域术语或 ADR；`GLOSSARY.md` 保持不变。

## Further Notes

- 本规格基于已完成的测试质量设计 grilling（会话 `20261226-000601-c425`，19/19 问题已确认）；详细决定、被否选项、工具链实测事实与风险见 `docs/test-quality-design.md`（提交 `ab77129`）。
- 关键决定摘要：密钥扫描按用户选择暂缓（Q2 → D）；其他所有推荐选项均被接受（Q1/Q3–Q19 → A）。
- 建议实现顺序：先完成批次 1（TDD 修复 + 测试补全 + 规范/审计）并在 `scripts/check.sh` 下验证，再完成批次 2（质量脚本/基线/CI/QA 文档）并验证；两批可分别提交，最终合并回 `main` 并清理分支。
- CI 工具安装、GitHub Actions 行为与变异测试完整运行在本机不可真实执行，完成时须诚实标注未验证范围。
