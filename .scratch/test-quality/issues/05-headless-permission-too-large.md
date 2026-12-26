# 05: headless 权限撤销与 TooLarge UI

**What to build:** 经单一 headless 应用接缝验证两个真实边界：编辑产生脏草稿后在防抖写入前权限被撤销，保存失败时内存草稿不丢失、磁盘字节不变、界面显示撤销 gate，恢复授权后草稿仍可保存；以及读取文件返回 `FileError::TooLarge` 时，文件库显示可读错误横幅且仍能继续使用。必要时补充测试后端能力并修复发现的缺陷。

**Blocked by:** None (can start immediately)

**Status:** resolved

- [ ] 扩展共享测试后端的脚本化能力（如 TooLarge 读取注入）后，经 `tests/common` 与 `app_with_state` 启动 headless 应用，不新增 UI 接缝。
- [ ] 权限撤销场景使用现有 `TestBackendControl` 在编辑产生待写变更后切换为撤销状态，推进时间触发自动保存失败：断言 `PermissionLost` 失败路径下编辑器/模型草稿仍在（可观察文本或后续成功保存验证）、磁盘仍为旧字节、显示撤销 gate；恢复授权后可继续并成功保存草稿，不丢内容。
- [ ] `TooLarge` 场景让提供者 read 返回 `FileError::TooLarge`，断言文件库出现该错误的可读 `role=alert` 横幅文本、不崩溃、仍可打开其他正常笔记。
- [ ] 测试只断言可观察 role/名称/可见文本/焦点/真实磁盘字节，不断言内部 element key 或私有状态。
- [ ] 若修复产品代码，保持既有自动保存失败保留草稿与阻止导航合同；测试名称登记为 headless 验收（供工单 11 汇总审计）。
- [ ] 验证：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-main CARGO_BUILD_JOBS=5 bash scripts/check.sh` 通过；`git diff --check` 干净；不改变任何主题 golden PNG。


## Comments

- Closed after implementation commits `2e59d78..2796458` and two-axis review fix `7e6d696` on `main`; review reports saved under `.scratch/test-quality/reviews/`.
- Verification: `bash scripts/check.sh` passed (324 tests at review time; 325 after the retro audit-test addition), Android target check and Kotlin type-check (109 classes) passed; coverage and CRAP gates passed against real merge-base `37379d0`. Retro follow-up adds the CRAP base-equals-HEAD guard and closes the tracker state.
- Device-only Android SAF/SharedPreferences/share/clipboard/IME/keyboard items remain **UNVERIFIED**; see `docs/android-saf-manual-verification.md`.
