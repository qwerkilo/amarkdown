# 09: 本地与 CI test 任务对齐

**What to build:** 对齐本地快速检查与 CI 测试任务：本地 `scripts/check.sh` 保持 fmt/clippy/离线测试/Kotlin 检查，并增加 aarch64-linux-android 目标检查（工具链缺失时显式 skip，`STRICT=1` 失败）；CI `test` 任务在 ubuntu 上准备 JDK、Kotlin 编译器、Android platform jar、Rune host Kotlin 源与 Android Rust target，严格运行 Kotlin 类型检查（`KOTLIN_CHECK_STRICT=1`）和 Android target 检查，同时保留既有 fmt、clippy、锁定测试。不加入密钥扫描步骤。

**Blocked by:** None (can start immediately)

**Status:** resolved

- [ ] `scripts/check.sh` 新增 `cargo check --target aarch64-linux-android --offline` 步骤：本地缺少 Android target/工具链时明确 `[skip]` 并继续，`STRICT=1`（或约定的严格开关，与 Android/Kotlin 现有语义一致）时失败；原有 fmt、clippy、离线测试与 Kotlin 检查顺序/行为保持。
- [ ] `.github/workflows/ci.yml` 的 `test` 任务安装固定版本 Rust 1.99.1 + `aarch64-linux-android` target、JDK、Kotlin 编译器、Android platform jar 与 Rune host Kotlin 源定位，运行 fmt、clippy、`cargo test --locked`（或锁定测试）、`KOTLIN_CHECK_STRICT=1` Kotlin 检查与 Android target 检查。
- [ ] 不添加任何密钥扫描/gitleaks 步骤或脚本（遵守本轮决定）。
- [ ] 本地验证：`bash -n scripts/check.sh scripts/kotlin-check.sh`；`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-main CARGO_BUILD_JOBS=5 bash scripts/check.sh` 通过；若本机具备 Android target 工具链，则该检查步骤实际运行并记录结果，否则如实说明 skip；`git diff --check` 干净。
- [ ] 明确承认 GitHub Actions 工作流无法在本机实际运行，仅做 YAML/命令审阅，结果中标注 workflow UNVERIFIED；不改变任何主题 golden PNG。


## Comments

- Closed after implementation commits `2e59d78..2796458` and two-axis review fix `7e6d696` on `main`; review reports saved under `.scratch/test-quality/reviews/`.
- Verification: `bash scripts/check.sh` passed (324 tests at review time; 325 after the retro audit-test addition), Android target check and Kotlin type-check (109 classes) passed; coverage and CRAP gates passed against real merge-base `37379d0`. Retro follow-up adds the CRAP base-equals-HEAD guard and closes the tracker state.
- Device-only Android SAF/SharedPreferences/share/clipboard/IME/keyboard items remain **UNVERIFIED**; see `docs/android-saf-manual-verification.md`.
