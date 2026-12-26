# 02: LocalDir 符号链接边界

**What to build:** 本地目录提供者以规范化的 notes root 为安全边界：指向根内的符号链接继续可用，指向根外的符号链接在读取、写入、新建文件/目录、重命名、删除时都被拒绝（`InvalidName`），目录列表跳过越界的符号链接条目；notes root 自身是符号链接时以规范根为准。所有实际文件操作使用规范化后的路径，保证解析与操作之间不会因符号链接重定向而逃出根目录。补充文件系统回归测试。

**Blocked by:** None (can start immediately)

**Status:** resolved

- [ ] 路径解析将根目录规范化，并对目标最近存在的祖先做规范化；解析结果必须位于规范根之内，实际读写/列目录/新建/改名/删除使用规范化路径。
- [ ] 根内合法符号链接（指向根内文件或目录）的读取、列举与写入按正常行为工作，不被误伤。
- [ ] 指向根外的符号链接在 `read`、`write`、`create_file`、`create_dir`、`rename`、`delete` 均返回 `FileError::InvalidName`，且不会在根外创建、修改或删除任何文件。
- [ ] `list_dir` 跳过指向根外的符号链接条目；根路径本身为符号链接时，行为仍以规范根为边界。
- [ ] 新增 `tests/files_provider.rs` 回归用例覆盖越界 symlink（文件与目录、各操作）、根内 symlink、根自身为 symlink、列表过滤以及越界目录不被触碰；（如纯逻辑 helper 有边界）可在内部单元测试补充。
- [ ] 现有 `tests/files_provider.rs` 与全部 headless 测试保持通过；不改变任何主题 golden PNG。
- [ ] 验证：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-main CARGO_BUILD_JOBS=5 bash scripts/check.sh` 通过；`git diff --check` 干净。


## Comments

- Closed after implementation commits `2e59d78..2796458` and two-axis review fix `7e6d696` on `main`; review reports saved under `.scratch/test-quality/reviews/`.
- Verification: `bash scripts/check.sh` passed (324 tests at review time; 325 after the retro audit-test addition), Android target check and Kotlin type-check (109 classes) passed; coverage and CRAP gates passed against real merge-base `37379d0`. Retro follow-up adds the CRAP base-equals-HEAD guard and closes the tracker state.
- Device-only Android SAF/SharedPreferences/share/clipboard/IME/keyboard items remain **UNVERIFIED**; see `docs/android-saf-manual-verification.md`.
