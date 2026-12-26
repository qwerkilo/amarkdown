# 10: CI quality 任务与变异测试

**What to build:** 为质量门禁提供 CI 落地与变异测试能力：CI 增加阻塞的 `quality` 任务运行覆盖率脚本与 CRAP 门禁并上传 lcov/报告产物；新增变异测试脚本，限定五个纯逻辑模块（`outline`、`find`、`format`、`stats`、`settings`），支持按文件分片与报告输出，以 ≥80% killed 为报告指标、不作为 PR 阻塞门禁；新增手动触发并可选每周定时运行的 mutation workflow。

**Blocked by:** 7: 覆盖率脚本与 11 个核心模块 ≥80% 门禁, 8: CRAP 门禁与基线, 9: 本地与 CI test 任务对齐

**Status:** resolved

- [ ] `.github/workflows/ci.yml` 新增 `quality` 任务：安装 Rust 1.99.1 + `llvm-tools-preview` 与固定版本（建议 `cargo-llvm-cov 0.9.4`、`cargo-crap 0.13.0`）的预编译工具/缓存，运行覆盖率脚本与 CRAP 两段门禁（使用默认分支 base 与提交的基线），上传 lcov 与 CRAP 报告产物；任一阈值/回归失败阻塞任务。
- [ ] 新增 `scripts/mutants.sh`：调用 `cargo-mutants`，仅针对 `outline`、`find`、`format`、`stats`、`settings` 五个模块，支持 `--file` 分片/过滤与报告输出路径，计算并打印 killed/total 百分比（目标 ≥80% killed，仅报告）；缺少工具或无 aarch64 预编译时给出明确提示/指引，不伪造成功。
- [ ] 新增 `.github/workflows/mutation.yml`（或等价独立 workflow）：`workflow_dispatch` 手动触发，可选每周 schedule；运行 `scripts/mutants.sh` 并上传变异报告；不阻塞 PR，不加入密钥扫描。
- [ ] 本地验收：`bash -n scripts/mutants.sh`；若工具可用则运行至少一个模块/分片并记录结果（若因本机无 aarch64 预编译/构建耗时未运行，如实标注未验证）；`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-main CARGO_BUILD_JOBS=5 bash scripts/check.sh` 通过；`git diff --check` 干净。
- [ ] 审阅 workflow YAML 语法与步骤，明确标注 GitHub Actions 与变异分数未在本机实际执行；不改变任何主题 golden PNG。


## Comments

- Closed after implementation commits `2e59d78..2796458` and two-axis review fix `7e6d696` on `main`; review reports saved under `.scratch/test-quality/reviews/`.
- Verification: `bash scripts/check.sh` passed (324 tests at review time; 325 after the retro audit-test addition), Android target check and Kotlin type-check (109 classes) passed; coverage and CRAP gates passed against real merge-base `37379d0`. Retro follow-up adds the CRAP base-equals-HEAD guard and closes the tracker state.
- Device-only Android SAF/SharedPreferences/share/clipboard/IME/keyboard items remain **UNVERIFIED**; see `docs/android-saf-manual-verification.md`.
