# 08: CRAP 门禁与基线

**What to build:** 新增 CRAP 门禁脚本，读取覆盖率 lcov、调用 `cargo-crap 0.13`：针对改动函数强制 CRAP ≤10（相对默认分支的 `--base ... --fail-changed --threshold 10`），并用提交的基线 JSON 防止全仓函数分数退化（`--baseline ... --fail-regression`）；支持显式刷新基线。生成并提交初始全仓基线，记录 27 个存量高复杂度函数为重构债务，不强制在本轮重构它们。

**Blocked by:** 7: 覆盖率脚本与 11 个核心模块 ≥80% 门禁

**Status:** resolved

- [ ] 新增 `scripts/crap-gate.sh`：定位/调用 `cargo-crap`（缺失时明确 skip，`STRICT=1` 失败）；接收 lcov 或复用覆盖率脚本产物；`--update-baseline` 用 `--format json --all-rows --output quality/crap-baseline.json` 刷新基线（目录/路径在实现中固定并文档化）。
- [ ] PR/门禁模式先执行改动函数检查（`--base <base> --fail-changed --threshold 10`），再执行基线回归检查（`--baseline <file> --fail-regression`）；任一失败返回非零；基线不存在/损坏时给明确错误（严格模式失败，否则显式 skip 并说明）。
- [ ] 生成并提交初始 `quality/crap-baseline.json`（完整全仓所有行，应小于功能源文件体积/可控；用 `--sort file` 保持稳定排序）；在结果/说明中记录 27 个 CC ≥10 存量函数作为重构债务（供工单 11 写入文档）。
- [ ] 工具可用时实际运行改动函数与回归检查（可对基线自身验证通过）并记录结果；工具不可用时 skip 行为可验证并诚实报告。
- [ ] 不将 CRAP 加入 `scripts/check.sh` 默认快速路径；不改变任何主题 golden PNG。
- [ ] 验证：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-main CARGO_BUILD_JOBS=5 bash scripts/check.sh` 通过；`bash -n scripts/crap-gate.sh`；`git diff --check` 干净。


## Comments

- Closed after implementation commits `2e59d78..2796458` and two-axis review fix `7e6d696` on `main`; review reports saved under `.scratch/test-quality/reviews/`.
- Verification: `bash scripts/check.sh` passed (324 tests at review time; 325 after the retro audit-test addition), Android target check and Kotlin type-check (109 classes) passed; coverage and CRAP gates passed against real merge-base `37379d0`. Retro follow-up adds the CRAP base-equals-HEAD guard and closes the tracker state.
- Device-only Android SAF/SharedPreferences/share/clipboard/IME/keyboard items remain **UNVERIFIED**; see `docs/android-saf-manual-verification.md`.
