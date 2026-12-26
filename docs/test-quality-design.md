# AMarkdown 测试体系与质量门禁设计（docs profile）

- 日期：2026-12-26
- 会话：`20261226-000601-c425`（grill-docs-ui / docs finish profile）
- 仓库基线：`main` @ `4549e4a`（`merge: ScreenFrame architecture deepening`）
- 状态：19 个问题全部答复（19/19）；无 visual；无 ADR（均为可逆工程决策）
- 范围：测试分类补全、安全/数据回归修复、单元/协议补充测试、覆盖率、CRAP（目标 10）、变异测试、密钥扫描（本轮暂缓）、越权/注入与数据边界测试、QA 流程与 CI 对齐

> 说明：本仓库的领域术语仍以根目录 `GLOSSARY.md` 为准（`docs/agents/domain.md` 约定单上下文仓库用 `GLOSSARY.md`）。本次 grilling 未新增领域术语；CRAP、变异分数、lcov 等属于工程度量，不进入领域词表。

## 1. Summary

AMarkdown 现有 290 项测试（278 项集成测试 + 12 项内联单元测试）已经很好地覆盖了正常流程、部分边界、异常与回归，但存在五类缺口：纯逻辑单元边界矩阵稀薄、安全/权限边界（SAF listing 非法名称、`LocalDir` symlink 逃逸、wire↔Kotlin 同步测试名不副实）、若干真实数据边界（BOM/混合换行、编辑中权限撤销、`TooLarge` UI 路径）、质量度量与门禁（覆盖率、CRAP、变异测试）尚未建立，以及本地 `scripts/check.sh` 与 CI（`.github/workflows/ci.yml`）未包含 Android target 检查与严格的 Kotlin 检查。本设计把这些拆成两批可独立验证的落地工作：

1. **测试与安全/数据边界批次**：先以失败测试驱动修复两个本地可复现的越权/数据边界缺陷（SAF listing 非法名称过滤、`LocalDir` symlink 逃逸），补齐六类测试缺口（含 wire↔Kotlin 真实联动、图片 data-URL/alt 单元矩阵、权限撤销中自动保存、TooLarge UI、BOM/混合换行、纯逻辑单元），并把“每个 bug 修复必须带回归测试”写入 `CODING_STANDARDS.md`。
2. **质量度量与 QA 批次**：新增 `scripts/coverage.sh`、`scripts/crap-gate.sh`、`scripts/mutants.sh` 与 `quality/crap-baseline.json`，将核心纯逻辑模块行覆盖率 ≥80% 与改动函数 CRAP ≤10 + 基线防回退设为 CI 阻塞门禁，变异测试限定五个模块、以手动/定时任务报告 ≥80% killed（不阻塞 PR），同步 `docs/qa-process.md`、`README.md`、`AGENTS.md` 与 CI。

密钥扫描按 Q2 的决定**本轮不实施**（见 Deferred）。Gherkin 不引入 Cucumber 运行时（Q3），现有 headless 场景测试保持唯一功能验收接缝，QA 文档提供 Given/When/Then 场景映射。真机 Android SAF/JNI/IME/SharedPreferences/分享/剪贴板行为仍诚实标记为 **UNVERIFIED**。

## 2. Terms

- 领域术语：见根目录 `GLOSSARY.md`（本次未改）。
- 本设计使用的工程术语（不写入 `GLOSSARY.md`）：
  - **headless seam**：`tests/common/mod.rs` + `app_with_state`/`headless_runtime` 组成的唯一功能验收接缝。
  - **补充性测试**：纯逻辑/协议单元测试与 `tests/*_protocol.rs`，按 `CODING_STANDARDS.md` 必须在 `docs/amarkdown-audit.md` 明确列出。
  - **CRAP**：`complexity + complexity × (1 − coverage)` 的风险分；目标每函数 ≤10；存量高复杂度函数按债务管理。
  - **变异分数（mutation score）**：cargo-mutants 生成的变异中能被测试杀死（失败）的比例；目标 ≥80% killed。
  - **gate（门禁）**：失败会让 CI/提交检查红色阻塞的任务；指标型任务（mutation）只报告，不阻塞 PR。

## 3. Why

用户提出的目标（原话概括）是：确认本项目测试是否包含**正常、边界、异常、权限、数据、回归**等类型，按项目性质补全合适用例；评估并落地 Rust 生态的 CRAP（目标分数 10）、单元测试、Gherkin、QA 流程、质量指标、变异测试、覆盖率、密钥扫描（须先取得确认）、越权/注入测试；尽可能交给子代理执行。

现状的实测与审计结论：

- 测试数量不少，但主要集中在 headless 功能验收；28 个模块中只有 3 个有内联单元测试（`files.rs`/`format.rs`/`outline.rs` 共 12 项）。
- 已有安全相关测试主要覆盖路径字符串校验与授权状态模拟，但实际解析/文件系统边界存在两个可复现缺口（SAF listing 名称未校验、LocalDir `root.join` 跟随 symlink 逃逸），另有 EOF/BOM/权限撤销中保存/大文件 UI 路径未覆盖。
- 质量工具未接入：没有覆盖率、CRAP 或变异测试脚本/CI；`scripts/check.sh` 缺 Android target check，CI 缺 Kotlin 检查与 Android 检查；`README.md` 与 CI 实际门禁有漂移。
- 本机环境可获取 `cargo-llvm-cov 0.9.4`、`cargo-crap 0.13.0` 的 aarch64 预编译，但 `cargo-mutants 27.1.0` 无 aarch64 预编译；仓库现有 290 项测试与 658 个函数意味着全仓变异测试要数小时，必须限定范围/非阻塞。

## 4. Locked decisions

本次没有 `durable=true` 的 ADR 级决策（均可在后续迭代中调整），但以下打断/跨批次的核心决定按用户答复冻结，实施必须遵守：

1. **Q2 — 密钥扫描本轮暂不实施（用户选 D，覆盖推荐 A）**：不写离线密钥扫描脚本，不改 `scripts/check.sh`，不在 CI 增加 gitleaks。虽然仓库当前实测 0 命中，但按用户明确选择记录为 Deferred（见第 8 节）。Q5 中原本包含的密钥扫描/CI gitleaks 部分因此不执行（已在 Q5 thread 记录）。
2. **Q1 — 全套分批交付（A）**：先补测试分类与安全/回归缺口，再逐步接入覆盖率/CRAP/变异/质量脚本、CI 门禁与 QA 文档；两批可独立验证、独立提交。
3. **Q5 + Q6 + Q19 — 质量门禁分层（均 A）**：
   - 本地 `scripts/check.sh` 保持快速：`cargo fmt --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`、Kotlin 检查（保持现有 skip/STRICT 语义），并补 Android target check（工具链缺失时显式 skip，`STRICT=1` 失败）。
   - CI `test` 任务：fmt、clippy、离线/锁定测试、严格 Kotlin 类型检查（`KOTLIN_CHECK_STRICT=1`）与 Android target check。
   - CI `quality` 任务：覆盖率（cargo-llvm-cov，生成 lcov 与报告）+ CRAP 门禁（阻塞）。
   - 变异测试：`scripts/mutants.sh` + 手动/定时（`workflow_dispatch`，可加每周 schedule）CI 任务，目标模块 ≥80% killed 作为指标报告，不阻塞 PR。
   - 密钥扫描不在此列（见第 1 条）。
4. **Q6 + Q12 + Q13 — 覆盖率与 CRAP 具体门槛（均 A）**：
   - 覆盖率目标文件固定为 11 个：`src/blocks.rs`、`src/outline.rs`、`src/find.rs`、`src/format.rs`、`src/stats.rs`、`src/settings.rs`、`src/images.rs`、`src/wire.rs`、`src/saf.rs`、`src/files.rs`、`src/session.rs`；用**完整测试套件**（单元 + headless + 协议 + 新增测试）产生的 lcov 按文件统计行覆盖率，每文件 ≥80%，在 CI quality 任务阻塞；其余 UI/渲染/宿主模块只出报告不设阈值。
   - CRAP 门禁：CI quality 任务执行两段（或等价命令组合）：
     1. `cargo crap --lcov <lcov> --base origin/<default-branch> --fail-changed --threshold 10` — 改动函数 CRAP >10 即失败；
     2. `quality/crap-baseline.json`（全仓 `--format json --all-rows`，由 `scripts/crap-gate.sh --update-baseline` 生成/显式刷新）配合 `--baseline quality/crap-baseline.json --fail-regression` — 未改动函数分数退化即失败。
   - 存量 27 个圈复杂度 ≥10 的函数（最高：`parse_inline` CC=40、`scan_top_level_markdown` CC=37、`LibrarySession::confirm_form` CC=32）因为 CRAP ≥ CC，绝对阈值 10 无法在不重构/不排除的情况下通过；把它们记录为重构债务，不因存量债务阻塞本轮，基线防止继续恶化。
5. **Q7 + Q10 + Q15 + Q16 — 安全边界修复（均 A，TDD）**：
   - **SAF listing 非法名称**：`SafProvider::parse_listing` 丢弃非法条目——空名、`.`、`..`、包含 `/` 或 `\`、包含控制字符；合法条目照常列出并按名称排序；全部非法时返回空 Vec。实现时应复用/抽取共享名称校验规则，避免 Rust/Kotlin/库表单校验口径漂移。
   - **LocalDir symlink 逃逸**：对 `LocalDir` 根做 `canonicalize`；每次解析相对路径时，对最近存在的祖先做 `canonicalize`，要求规范化结果位于 canonical 根内，并让实际操作使用规范化路径（避免检查后再次跟随 symlink）；允许指向根内的合法 symlink；越界路径在 read/write/create/rename/delete 返回 `FileError::InvalidName`；`list_dir` 跳过指向根外的 symlink 条目。新增回归测试先红后绿。
   - 安全补测按本地威胁模型经 headless/protocol/文件系统接缝执行；真实 Android SAF/JNI/Intent 注入面仍为手工 UNVERIFIED。
6. **Q17 — BOM 与换行保真（A）**：源文本按 UTF-8 字节保真，不自动剥离起始 UTF-8 BOM（作为原文 `\u{feff}`）或规范化 CRLF/LF/孤立 CR/混合换行；新增 open→edit→save round-trip 测试断言未编辑字节（BOM 与换行）不变。
7. **Q18 — 本轮必须补全的测试清单（A，全纳入）**：
   - ① wire↔Kotlin 真实源码一致性测试（替代当前只查 Rust 常量、名不副实的检查）；
   - ② SAF listing 非法条目过滤 + LocalDir symlink 逃逸回归（含修复）；
   - ③ `src/images.rs` base64/data-URL/`sanitize_alt` 单元边界矩阵；
   - ④ 编辑中权限撤销（pending autosave → `PermissionLost`）与 `FileError::TooLarge` 的 UI 路径；
   - ⑤ UTF-8 BOM/混合换行 round-trip；
   - ⑥ 纯逻辑边界单元：`find`/`stats`/`settings`/`saf`/`blocks` 扫描解析等（以及已有模块缺口）；
   - ⑦ 扩展离线/zh-CN 审计并同步 `docs/amarkdown-audit.md`、README 与 QA 文档中的测试/审计计数（历史段落冻结，不改旧快照说明）。
8. **Q14 — 变异测试范围与触发（A）**：`scripts/mutants.sh` 支持 `--file` 分片；CI `workflow_dispatch`（可选每周 schedule）；初始五个模块 `outline.rs`、`find.rs`、`format.rs`、`stats.rs`、`settings.rs`；记录 ≥80% killed 指标，不作为 PR 门禁。本机如需运行 `cargo-mutants` 需从源码构建（暂无 aarch64 预编译），CI ubuntu-latest 可用 x86_64 预编译。
9. **Q4 — 测试分层边界（A）**：headless seam 仍是唯一功能验收面；补充性单元/协议测试只针对纯逻辑/协议边界，并列入 `docs/amarkdown-audit.md`，不得成为 UI 功能的第二验收接缝。

## 5. Routine choices

- **Q3（Gherkin）→ A**：不引入 cucumber-rs 或 `.feature` 运行器；保持现有 Rust headless 场景测试（测试名即用户场景），在 `docs/qa-process.md` 中提供 Given/When/Then 场景映射；新增测试沿用要求：走单 headless seam（或已列出的补充性协议测试），只断言 role/名称/可见文本/几何/焦点/文件字节/PNG。
- **Q4（单元测试程度）→ A**：见上文 Locked #9；单元测试不直接测试私有 UI 状态，优先测纯函数/解析/protocol 边界。
- **Q7（安全测试范围）→ A**：按本地威胁模型补充 SAF 权限/拒绝/撤销、路径穿越、非法文件名、畸形 Markdown/data URL/超大输入、wire 畸形返回、分享文件名/主题注入等；设备注入面明确标注 UNVERIFIED。
- **Q8（QA 流程落点）→ A**：新增 `docs/qa-process.md`，包含：
  - 六类测试（正常/边界/异常/权限/数据/回归）定义与本项目对应矩阵；
  - 分层门禁（本地 `scripts/check.sh` / CI `test`+`quality` / 手动 mutation / 真机手动清单）；
  - 本地脚本与 CI 命令；
  - Given/When/Then 场景映射（不引 Cucumber）；
  - 发布前检查清单与设备未验证项链接（`docs/android-saf-manual-verification.md`）。
  同步更新 `README.md`、`AGENTS.md`（指向 QA 文档）、`.github/workflows/ci.yml` 与 `docs/amarkdown-audit.md`。
- **Q9（回归测试规则）→ A**：在 `CODING_STANDARDS.md` 增加一条评审标准：**每个 bug 修复必须带先失败后通过的回归测试**（优先 headless seam；补充单元/协议测试须列入 audit）；本次缺口补测作为示例。
- **Q11（本地/CI 对齐）→ A**：
  - `scripts/check.sh` 增加 Android target check（`cargo check --target aarch64-linux-android --offline`），缺工具链显式 `[skip]` 并以 `STRICT=1` 失败；保持 Kotlin 检查现有 `KOTLIN_CHECK_STRICT` 语义；
  - CI `test` 任务增加 `rustup target add aarch64-linux-android` 与 Android check，并安装 Kotlin 编译器/JDK/Android platform jar 使 `KOTLIN_CHECK_STRICT=1` 真正可用（实现时固定下载来源/版本；可参考 `docs/android-build.md`）；
  - 修正 README 与 CI 之间已漂移的检查描述。
- **Q14 补充说明**：变异测试报告至少记录 killed/total、survived 列表与运行 commit；初始仅五个纯逻辑模块，避免全仓变异数小时阻塞。

## 6. Verified facts（本次探索核实，非用户决策）

### 6.1 现有测试盘点（290 项）

- 总测试数：**290**（278 项集成 + 12 项内联单元）。
- 集成测试 278 项，31 个文件：

| 类别/文件 | 数量 | 覆盖重点 |
|---|---:|---|
| `tests/headless_a11y.rs` | 10 | 明暗主题对比度、a11y 角色/名称/可聚焦审计 |
| `tests/headless_android_shell.rs` | 7 | 模拟 Android root：引导、授权/撤销/reselect、picker 错误 |
| `tests/headless_app_surface.rs` | 4 | overlay 互斥、阅读/分享清理、撤销清空 surface |
| `tests/headless_code_blocks.rs` | 16 | 增强代码围栏元数据/标题/高亮/max-lines/畸形回退 |
| `tests/headless_document_actions.rs` | 10 | 分享面板、复制未保存源文、notice 计时/位置/键盘/视口 |
| `tests/headless_edge_cases.rs` | 5 | 空文档、长文档性能预算、坏图/读失败、全 fixture 回归 |
| `tests/headless_editor.rs` | 12 | 编辑/预览、防抖、保存失败/重试、阻止导航、失焦落盘 |
| `tests/headless_find.rs` | 9 | 查找面板、Unicode 折叠、全部替换失败回滚/重试、状态保持 |
| `tests/headless_fold.rs` | 13 | fold 解析/覆盖/回退/a11y/CLI |
| `tests/headless_format.rs` | 13 | 11 个格式工具栏动作、toggle、CRLF 保留、失败/重试/撤销 |
| `tests/headless_image_embed.rs` | 13 | JPEG 重编码上限、picker/paste、取消/损坏/过大、竞态 |
| `tests/headless_library.rs` | 12 | 分组、空/缺失/错误/重试、坏 UTF-8、大目录虚拟化 |
| `tests/headless_library_actions.rs` | 20 | 新建/重命名/删除、校验、冲突、权限丢失、树/搜索同步 |
| `tests/headless_library_search.rs` | 9 | 实时搜索、Unicode、结果保留、撤销清空、1500 结果虚拟化 |
| `tests/headless_library_tree.rs` | 6 | 惰性嵌套树、隐藏/非 md 过滤、错误/重试、虚拟化 |
| `tests/headless_math.rs` | 1 | 行内/块级/围栏 math 渲染 |
| `tests/headless_outline.rs` | 7 | 大纲/TOC/标记/重复标题/视口/安全区键盘 |
| `tests/headless_palette.rs` | 14 | 斜杠命令、插入、IME、键盘、滚动、CLI |
| `tests/headless_preview.rs` | 10 | Markdown/GFM/diff/mermaid、图片、元信息、斜杠面板、fixtures |
| `tests/headless_reading.rs` | 6 | 阅读模式进入/退出/Esc/重置 |
| `tests/headless_settings.rs` | 12 | 外观/字体/换行开关、持久化/回退/写失败、布局 |
| `tests/headless_stats.rs` | 2 | 字数/字符/段落计数、CJK、实时更新 |
| `tests/headless_tabs.rs` | 17 | tabs 语法/嵌套/畸形回退/状态/CLI |
| `tests/headless_theme.rs` | 16 | 明暗 token、对比度、8 张 golden PNG、运行时切换 |
| `tests/files_provider.rs` | 8 | 路径规则、LocalDir 原子写/不覆盖/不复活、并发 rename、名称校验 |
| `tests/saf_protocol.rs` | 7 | SAF 状态/picker/错误映射、列表解析/排序、CRUD、路径拒绝 |
| `tests/session_protocol.rs` | 7 | UTF-8 字符边界、非法范围/批量无操作、原子多段替换、关闭 |
| `tests/settings_protocol.rs` | 5 | 默认值/解析/回退、wire 映射、sharer |
| `tests/offline_audit.rs` | 4 | 无网络/依赖/权限/拉取审计 |
| `tests/zh_cn_strings_audit.rs` | 3 | 中文文案集中在 `src/strings.rs` |

- 内联单元测试 12 项：`src/files.rs` 5 项、`src/format.rs` 5 项、`src/outline.rs` 2 项；其余 28 个模块无内联单元测试。

### 6.2 六类测试现状核对

| 类型 | 现状 | 主要缺口 |
|---|---|---|
| 正常（happy path） | **强**：每个功能面都有多组 headless 验收（预览、编辑、自动保存、库 CRUD/树/搜索、斜杠面板、设置、分享/复制、图片、math、tabs/fold/code、outline/TOC/find/format/stats） | 本轮补 `[TOC]`/安全修复后的正常路径回归保持 |
| 边界（boundary） | **较好但不均**：视口 390×844/360×640 与键盘、虚拟化（大目录/1500 搜索/长文档）、UTF-8 字符边界、CRLF（format/undo）、图片大小上限、max-lines/fold 边界、空文档/空文件夹 | UTF-8 BOM、孤立 CR、混合换行、极深嵌套/超长单行压力（本轮不引入压力测试，见 Deferred）、极端大输入 |
| 异常（error/exception） | **好**：自动保存失败/重试/阻止导航、全部替换失败、库读取/列表/缺失文件错误、畸形 code/tabs/fold、坏图、坏 UTF-8、SAF 畸形 JSON、unknown wire code 安全回退 | `FileError::TooLarge` 的 UI 路径仅 wire 映射测试；权限撤销时 pending autosave 缺测试 |
| 权限（permission/authorization） | **仅模拟**：`FakeSaf`/`TestBackend` 覆盖撤销/gate/重新选择/权限丢失；`LocalDir::set_writable` 只读；未覆盖编辑中权限撤销 + pending autosave（`TestBackend::check_ready` 返回 `PermissionLost`，现成可测） | SAF listing 条目名称未校验；LocalDir symlink 逃逸；真实 SAF 权限持久化/撤销/Intent 注入仍 UNVERIFIED |
| 数据（data integrity） | **核心强**：原子 LocalDir 写入（temp+fsync+renameat2 交换/验证）、不覆盖/不复活、并发 rename、Unicode 同名 Fold 冲突、自动保存最新字节、CRLF 保留、base64 data URL、读写回环 | SAF listing 非法名称注入；symlink 根逃逸；BOM/混合换行；`images.rs` base64/data URL/`sanitize_alt` 纯函数无直接单元测试；非 UTF-8 文件名被静默跳过无断言 |
| 回归（regression） | **好**：全 fixture 明暗回归、8 张主题 golden PNG、快照审计、运行时主题/tab 状态保持、文档动作；`tests/settings_protocol.rs` 的 “wire 映射” 实际未读取 `Wire.kt` | wire↔Kotlin 真实同步测试（`src/wire.rs` 常量与 `android/src/dev/amarkdown/{Wire.kt,SafBridge.kt,ImageBridge.kt}` 的 `32 MiB` 等未联动）；缺少“bug 修复必须带回归测试”的评审标准 |

### 6.3 代码级核实

- `src/files.rs:88–94` `valid_relative_path` 只拒绝空段、`.`、`..`（按 `/` 分段），不拒绝 `\`、控制字符；`LocalDir::resolve`（`src/files.rs:236–242`）直接 `self.root.join(name)`，不检查 symlink；`write/create_file/create_dir/rename/delete/list_dir/read` 都走 `resolve`/`resolve_dir`。
- `src/saf.rs:102–143` `parse_listing` 对 `name` 仅要求 `!name.is_empty()`，任何 `..`/含 `/`/控制字符名称都会进入 `Entry` 并可能被 `library` 用于路径拼接。
- `tests/common/mod.rs:262–351` `TestBackend`：`check_ready` 在 `FolderState != Ready` 时返回 `FileError::PermissionLost`；`TestBackendControl::set_state` 可在测试中改为 `Revoked`，适合编写“编辑中撤销权限 + pending autosave”的 headless 测试。
- `tests/settings_protocol.rs` 的 wire 测试只断言 Rust 字符串常量，并未读取 Kotlin 源文件；`tests/saf_protocol.rs` 的列表测试未覆盖非法条目名称。
- `src/images.rs` 的 `decode_base64`/`decode_base64_data_url`/`sanitize_alt`（约 93/215/251 行）没有内联单元测试；`find.rs`/`stats.rs`/`settings.rs`/`blocks.rs`/`saf.rs` 的纯逻辑只经 headless 间接覆盖。
- 现有脚本与 CI：
  - `scripts/check.sh`：`cargo fmt --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`、`scripts/kotlin-check.sh`（默认缺失依赖时 skip，`KOTLIN_CHECK_STRICT=1` 失败）；**不含 Android target check**。
  - `.github/workflows/ci.yml` 只有一个 `test` job：fmt、clippy、`cargo test --locked`；**不含 Kotlin 检查、Android target check、覆盖率、CRAP、变异或密钥扫描**。
  - `scripts/kotlin-check.sh` 需要 JDK、kotlinc 或 Gradle `kotlin-compiler-embeddable` jar、Android `android.jar`、Cargo git checkouts 中的 Rune Android host Kotlin 源。
  - `scripts/android-doctor.sh` 为只读环境体检；当前本机此前实测缺 `kotlinc`、build-tools 35、可行 NDK clang、`rune` CLI、adb 设备（不影响 host headless 测试）。
- 文档状态：`docs/android-saf-manual-verification.md` 全部真机项为 **UNVERIFIED**；`docs/amarkdown-audit.md` 当前权威测试计数为 290、审计区域 234 文字 / 118 边框。

### 6.4 工具链可行性实测（子代理 probe，非用户决策）

- 本机 `rustc 1.99.1`（host `aarch64-unknown-linux-gnu`，LLVM 23.1.1）；rustup 组件缺 `llvm-tools-preview`，可安装 `llvm-tools-aarch64-unknown-linux-gnu`（约 33.5 MB 下载，解压 162 MB，LLVM 23.1.1-rust-1.99.1-stable）；系统 Termux `llvm-cov 21.1.8` 与 Rust 1.99 profile 版本不兼容（raw profile version 11 vs expected 10），必须用 rustup 的 LLVM 23 工具。
- 网络：crates.io index/static、GitHub API/releases、rustup dist manifest 可访问；gh-proxy 下载 GitHub release 偶需重试。
- 预编译工具：`cargo-llvm-cov 0.9.4`（aarch64 可用，实测与 rustup LLVM 23 在 tiny crate 产出 lcov）；`cargo-crap 0.13.0`（aarch64 可用，实测 `--lcov`、`--threshold`、`--fail-above`、`--base REV`、`--fail-changed`、`--baseline FILE`、`--fail-regression`、`--format json --all-rows`）；`cargo-mutants 27.1.0` **无 aarch64 预编译**（需 `cargo install --locked cargo-mutants`，MSRV 1.88）；`cargo-audit 0.23.0`/`cargo-deny 0.22.3` 有 aarch64 预编译，但 audit 的 advisory DB 拉取 90s 超时（网络依赖，未纳入本轮）；`gitleaks 8.30.1` aarch64 可用（**但本轮 Q2 D 不实施**）。
- `cargo-llvm-cov` 0.9.4 支持 `--fail-under-file-lines`，可对每文件设定行覆盖阈值；CI ubuntu 的 Rust 1.99.1 发行版可安装 `llvm-tools-preview`（已核实 x86_64/aarch64 manifest 可用）。
- 全仓 CRAP 初扫（无 lcov 时每函数按 0% 覆盖，共 658 个函数）：**27 个函数 CC ≥10**（最高 `parse_inline` 40、`scan_top_level_markdown` 37、`LibrarySession::confirm_form` 32），76 个 ≥6，235 个 ≥3；因此全仓绝对阈值 10 不可行，必须采用 Q13 的改动函数 + 基线策略。
- 密钥扫描事实（仅记录供将来重开，不实施）：仓库 143 个跟踪文件、87 次提交，gitleaks 当前工作树与全历史均为 0 命中；无 `.env`/`.jks`/`.keystore`/证书等跟踪文件；本机 `/root/.android/debug.keystore` 在仓库外。

## 7. Implementation plan（两批，供实施代理执行）

### 批次 1：测试分类补全 + 安全/数据修复（TDD）

1. **先写失败回归测试，再修复**：
   - `tests/saf_protocol.rs`：SAF listing 注入条目（`".."`、`"."`、`"a/b"`、`"/abs"`、`"bad\\name"`、控制字符 `"a\u{0001}b"`、空名、重复名、非字符串/缺失 `entries`、截断 JSON），断言非法条目被丢弃、合法条目保序（按名称排序）、全非法返回空 Vec、不进入 library UI。
   - `tests/files_provider.rs`：根外 symlink 逃逸（`notes/escape -> /tmp/outside`）在 `read`/`write`/`create_file`/`create_dir`/`rename`/`delete` 全部拒绝（`InvalidName`），`list_dir` 跳过越界 symlink；根内 symlink（指向根内文件/目录）正常工作；根路径本身是 symlink 时以 canonical 根为边界；写操作不在根外创建/修改任何文件。
   - 修复 `SafProvider::parse_listing` 与 `LocalDir` 路径解析（共享规范路径校验；实现 canonical 根缓存/每次校验可选但必须不产生逃逸；避免 TOCTOU 使用规范化路径执行实际操作）。
2. **测试补全清单**（按 Q18）：
   - `tests/wire_kotlin_sync.rs`（或扩展 `tests/settings_protocol.rs`/`tests/saf_protocol.rs`，列入 audit）：读取 `src/wire.rs` 的 Rust 常量与 `android/src/dev/amarkdown/Wire.kt`、`SafBridge.kt`、`ImageBridge.kt` 对应字面量（含 `32 * 1024 * 1024` 上限），断言一致；处理 Rust 兼容层 `pub struct Entry` 现有 `parse_listing` 行为。
   - `src/images.rs` 单元矩阵（base64 非法长度/填充/非法字符/空白、data URL 格式：缺失/大写 `;base64`/额外参数/非图片 MIME/空 payload/超大 payload；`sanitize_alt`：`[`/`]`、控制字符、空白折叠、路径分隔符、空串）。
   - `tests/headless_editor.rs`（或新 headless 文件）：编辑中 `TestBackendControl::set_state(Revoked)` + pending autosave → `PermissionLost` 保存失败，草稿保留、磁盘不变、显示撤销 gate 且不丢草稿；恢复授权后不丢草稿（按现有设计合同实现/验证）。
   - 新 `TooLarge` UI 路径：fake provider 读取返回 `FileError::TooLarge`，断言库错误横幅文案（来自 `file_error_reason`/`open_error`）、库仍可用、不崩溃。
   - BOM/混合换行 round-trip：UTF-8 BOM + CRLF + LF + 孤立 CR 的 markdown 经打开→编辑（只改中间一段）→自动保存，断言 BOM 与未编辑行的原始换行字节保持不变。
   - 纯逻辑补充单元：
     - `find.rs`：空查询、大小写折叠（`Straße`/`STRASSE`、`İstanbul`/`i`、希腊 sigma）、重叠/非重叠、零匹配、非法范围替换保持无操作；
     - `stats.rs`：空文本、纯空白、CJK/拉丁/数字混排、标点、段落/换行计数；
     - `settings.rs`：默认值、各枚举解析/序列化、非法/缺失/空白回退、逐字段独立回退、写失败不阻断内存更新；
     - `saf.rs`：所有错误码映射、picker 错误、缺失 `ok`/`entries`、畸形 JSON、裁剪路径拒绝；
     - `blocks.rs`：围栏扫描、嵌套等长围栏、`tabs`/`fold`/增强代码元数据边界与回退、`[TOC]`/标题扫描（可复用/扩展现有测试，不测试私有 UI 状态）。
   - 扩展 `tests/offline_audit.rs`/`tests/zh_cn_strings_audit.rs`（如新增脚本/CI 常量/文案在审计覆盖范围）；在 `docs/amarkdown-audit.md` 列出所有补充性单元/协议测试与新增 headless 验收，更新测试计数、簇/区域计数（历史段落保持冻结）。
3. **标准与文档**：
   - `CODING_STANDARDS.md` 增加“每个 bug 修复必须带回归测试（先失败后通过）”规则。
   - 在 `docs/amarkdown-audit.md` 记录本批次（六类测试矩阵 + 新增测试 + 修复说明 + 290→新计数）。
   - `scripts/check.sh` 增加 Android target check（缺工具显式 skip，`STRICT=1` 失败）；保持现有 Kotlin 检查行为；`scripts/check.sh` 验证全绿。

### 批次 2：质量度量、CI 与 QA 流程

1. **脚本与配置**：
   - `scripts/coverage.sh`：定位 rustup 1.99.1 的 LLVM 23 工具（`llvm-tools-preview`；缺失时尝试/提示安装；缺失按 `QUALITY_STRICT` 或 `STRICT=1` 失败，否则显式 skip）；使用 `cargo-llvm-cov` 生成 lcov/报告到独立 target 目录（勿污染默认 target）；解析 lcov 对 Q12 的 11 个文件逐一检查行覆盖率 ≥80%；提供报告路径输出。
   - `scripts/crap-gate.sh`：调用 `cargo-crap` 读取 lcov；`--update-baseline` 用 `--format json --all-rows` 写入 `quality/crap-baseline.json`；PR/CI 模式按 Q13 两段命令检查（改动函数 ≤10、基线防退化）；缺工具明确 skip/STRICT 失败。
   - `scripts/mutants.sh`：调用 `cargo-mutants` 只针对 `outline.rs`、`find.rs`、`format.rs`、`stats.rs`、`settings.rs`，支持 `--file` 分片与报告输出，输出 mutation score（目标 ≥80% killed，仅报告）；缺工具/需源码编译时明确说明。
   - 密钥扫描：**不创建**脚本或 CI 步骤（Q2 D）。
2. **CI（`.github/workflows/ci.yml`）**：
   - `test` job：保留 fmt/clippy/`cargo test --locked`；安装/配置 JDK、Kotlin 编译器、Android platform jar 与 `aarch64-linux-android` rust target，运行 `KOTLIN_CHECK_STRICT=1 bash scripts/kotlin-check.sh` 与 Android target check。
   - `quality` job：安装 Rust 1.99.1 + `llvm-tools-preview`，获取 `cargo-llvm-cov 0.9.4` 与 `cargo-crap 0.13.0` 预编译（固定版本/校验和或缓存），运行 `scripts/coverage.sh` 与 `scripts/crap-gate.sh`（PR 使用 `origin/<default>` base），上传 lcov/CRAP 报告产物；门禁失败阻塞。
   - 新增 mutation workflow（如 `.github/workflows/mutation.yml`）：`workflow_dispatch` + 可选每周 schedule，使用 `scripts/mutants.sh`，仅报告不阻塞。
   - 注意：CI 工作流无法在本地真实运行，实施后在文档中如实标注 **workflow UNVERIFIED**。
3. **QA 文档与仓库文档同步**：
   - 新建 `docs/qa-process.md`（见 Q8 内容）；`README.md` 布局表/验证命令/QA 文档链接更新；`AGENTS.md` 加入 QA 流程引用；`docs/amarkdown-audit.md` 记录本次质量体系变更与最新测试/审计计数；`GLOSSARY.md` 不变。
   - 保留历史 audit 段落和旧计数冻结规则。
4. **验收**：
   - 每个批次运行 `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-main CARGO_BUILD_JOBS=5 bash scripts/check.sh`（fmt/clippy/测试/Kotlin/Android check），`git diff --check`，golden PNG 不变（本轮不应改变 UI 外观；若新增测试不改主题，8 张基线应逐字节一致）。
   - 覆盖率/CRAP 脚本按环境可用性实际运行并记录结果；如因本机工具/时间限制未跑通变异测试，文档注明未验证，不留虚假通过声明。
   - 分两个逻辑提交（批次 1、批次 2）或独立分支合并回 `main`；合并后清理分支。

## 8. Risks

- **CI Kotlin/Android 安装漂移**：`scripts/kotlin-check.sh` 依赖 JDK、Kotlin 编译器、`android.jar` 与 Rune checkout；GitHub Actions 上需可靠安装这些组件并固定版本，否则 CI `test` 会失败或退化为 skip。实现后须检查 workflow 语法与步骤，但本地无法真实执行 Actions。
- **覆盖率门槛的初始达成度未知**：11 个目标文件当前未实测覆盖率；`blocks.rs`/`images.rs`/`saf.rs` 等可能需要较多补充单元测试才能到 80%。若某文件确实难以达到，须先补测试或在实现中调整目标并显式记录决策，不能伪造覆盖率数字。
- **CRAP 基线稳定性**：基线依赖 lcov 覆盖率；若 lcov 生成路径/函数名或编译器版本变化导致分数漂移，`--fail-regression` 可能误报。基线必须显式更新并在 CI 固定 Rust/LLVM 工具链版本（1.99.1 + rustup LLVM 23）。
- **工具安装与离线本地检查**：`cargo-llvm-cov` 需要 rustup `llvm-tools-preview`；系统 LLVM 21 不兼容；本机 cargo-mutants 无 aarch64 预编译且源码构建 200+ 依赖、耗时长；脚本必须在缺失时清晰提示/STRICT 失败，默认 `scripts/check.sh` 不依赖这些工具，保持快速。
- **变异测试耗时与未验证**：即使限定 5 个模块，每个变异重跑整套测试仍很慢；CI 上可能分钟到小时级。它是手动/定时指标，不应阻塞 PR；首次运行结果未测，不要在本轮声称已达到 ≥80%。
- **安全修复回归风险**：`LocalDir` 引入 canonical 解析可能影响已有路径测试与合法 symlink 场景；必须保留根内 symlink 行为并先写全量行为测试。SAF listing 过滤不应破坏正常列表分页/排序与 wire 协议。
- **权限撤销/草稿恢复的真实行为**：mid-edit PermissionLost 测试可能暴露现有 `EditingSession`/`AppSurface` 在撤销后的会话保留/恢复路径问题；若发现行为缺陷，应作为本轮修复或明确记录，绝不能让草稿丢失。
- **密钥扫描风险（已接受）**：按用户决定暂不实施；仓库目前无密钥命中，但若将来引入签名配置/CI secrets，该风险需重开 Q2。

## 9. Deferred

- **密钥扫描（Q2 → D）**：暂不实施自写离线密钥扫描脚本，不接入 CI，不添加 gitleaks。重开条件：仓库开始包含签名/发布/CI 密钥配置，或用户要求启用；到时推荐 自写离线高信号 grep 脚本 + CI gitleaks 全历史扫描（仓库现为 0 命中）。
- **极深 Markdown 嵌套 / 超长单行压力测试**（审计 nice-to-have 未纳入 Q18 必做）：重开条件：解析器出现栈溢出/性能退化或大文档风险报告；可补 1000 层嵌套/多 MB 单段 bounded-time 测试。
- **真实 Android 设备自动化/Instrumentation 测试**：SAF 真机、JNI wire、IME、SharedPreferences、系统分享选择器、剪贴板与权限持久化仍为手工 UNVERIFIED；重开条件：有可用 Android 设备/模拟器 CI 环境。
- **cargo-audit / cargo-deny 依赖漏洞门禁**：网络 advisory DB 拉取在本地超时未验证；本轮不纳入 CI；重开条件：确认 CI 网络策略/缓存 advisory DB 后单独任务。
- **Cucumber/Gherkin 运行器**：Q3 明确不引入；仅 QA 文档提供 Given/When/Then 映射；重开条件：产品流程需要可执行 BDD 且 headless 测试无法表达时。

## 10. Open threads

无未决讨论线程。Q5 与 Q2 的冲突已通过 Q5 thread 说明并按 Q2 决定执行（不实施密钥扫描）。
