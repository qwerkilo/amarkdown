# 07: 覆盖率脚本与 11 个核心模块 ≥80% 门禁

**What to build:** 新增本地覆盖率脚本，使用 rustup 1.99.1 的 LLVM 23 工具与 `cargo-llvm-cov` 在独立 target 目录生成全量测试套件的 lcov/报告，并对 11 个核心纯逻辑模块逐文件检查行覆盖率 ≥80%：`blocks`、`outline`、`find`、`format`、`stats`、`settings`、`images`、`wire`、`saf`、`files`、`session`。工具或 `llvm-tools-preview` 缺失时明确 skip；严格模式（`STRICT=1`）或 CI 模式失败。若任一目标文件低于阈值，在本工单补足测试（不降低阈值、不伪造数字）。

**Blocked by:** 1: SAF listing 非法名称过滤, 2: LocalDir 符号链接边界, 3: wire↔Kotlin 一致性与图片纯逻辑矩阵, 4: find/stats/settings/saf/blocks 纯逻辑边界单元, 5: headless 权限撤销与 TooLarge UI, 6: headless BOM 与混合换行保真

**Status:** resolved

- [ ] 新增 `scripts/coverage.sh`：定位 rustup 1.99.1 LLVM 23 的 `llvm-cov`/`llvm-profdata`（缺 `llvm-tools-preview` 时提示缺失，`STRICT=1` 失败，否则显式 `[skip]`）；运行 `cargo-llvm-cov` 生成 lcov 与可读报告到独立 target/输出目录。
- [ ] 脚本解析 lcov，逐文件输出并强制检查 11 个目标模块行覆盖率 ≥80%；未达标列出文件名、百分比与未覆盖行摘要并返回非零；脚本支持 `--lcov-only` 或等价选项便于其它门禁复用（不强制）。
- [ ] 工具不在本机时 skip 行为可验证；工具可用时实际运行脚本并记录结果；若任一目标文件未达 80%，补充相应测试使其达标，不改动阈值口径。
- [ ] 不将覆盖率任务加入 `scripts/check.sh` 默认快速路径；不改变任何主题 golden PNG。
- [ ] 验证：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-main CARGO_BUILD_JOBS=5 bash scripts/check.sh` 通过；`bash -n scripts/coverage.sh`；`git diff --check` 干净；在结果中如实说明覆盖率脚本是否实际跑通或缺少工具。


## Comments

- Closed after implementation commits `2e59d78..2796458` and two-axis review fix `7e6d696` on `main`; review reports saved under `.scratch/test-quality/reviews/`.
- Verification: `bash scripts/check.sh` passed (324 tests at review time; 325 after the retro audit-test addition), Android target check and Kotlin type-check (109 classes) passed; coverage and CRAP gates passed against real merge-base `37379d0`. Retro follow-up adds the CRAP base-equals-HEAD guard and closes the tracker state.
- Device-only Android SAF/SharedPreferences/share/clipboard/IME/keyboard items remain **UNVERIFIED**; see `docs/android-saf-manual-verification.md`.
