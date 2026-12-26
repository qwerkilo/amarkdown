# 06: headless BOM 与混合换行保真

**What to build:** 经单一 headless 应用接缝验证真实 Markdown 文件的字节保真：打开带 UTF-8 BOM 以及 CRLF、LF、孤立 CR、混合换行的笔记，只编辑中间一段并等待自动保存落盘后，磁盘上的 BOM 与所有未编辑区域的原始换行字节保持不变；不自动剥离 BOM、不自动规范化换行。若现有行为不满足则由失败测试驱动修复。

**Blocked by:** None (can start immediately)

**Status:** resolved

- [ ] 经 `tests/common` 与 `app_with_state` 打开临时根目录中包含 UTF-8 BOM + 混合换行（至少覆盖 CRLF 与孤立 CR、LF）的文档，进入编辑只改动中间文本并触发真实自动保存。
- [ ] 读回磁盘字节断言：开头 UTF-8 BOM 字节仍存在，所有未编辑行的换行字节（CRLF/LF/孤立 CR）与打开前一致；编辑内容按输入写入。
- [ ] 测试经真实键盘输入与可观察元素树/文件字节断言，不使用内部 key 或私有状态。
- [ ] 若产品代码需要修复，不新增会话状态来自动剥离/恢复 BOM，保持源文本字节保真；测试名称登记为 headless 验收（供工单 11 汇总审计）。
- [ ] 验证：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-main CARGO_BUILD_JOBS=5 bash scripts/check.sh` 通过；`git diff --check` 干净；不改变任何主题 golden PNG。


## Comments

- Closed after implementation commits `2e59d78..2796458` and two-axis review fix `7e6d696` on `main`; review reports saved under `.scratch/test-quality/reviews/`.
- Verification: `bash scripts/check.sh` passed (324 tests at review time; 325 after the retro audit-test addition), Android target check and Kotlin type-check (109 classes) passed; coverage and CRAP gates passed against real merge-base `37379d0`. Retro follow-up adds the CRAP base-equals-HEAD guard and closes the tracker state.
- Device-only Android SAF/SharedPreferences/share/clipboard/IME/keyboard items remain **UNVERIFIED**; see `docs/android-saf-manual-verification.md`.
