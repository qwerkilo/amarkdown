# 01: SAF listing 非法名称过滤

**What to build:** SAF 列表解析把 provider 返回的条目名称当作不可信输入：空名、`.`、`..`、包含 `/` 或 `\`、包含控制字符的条目被丢弃，合法条目照常保留并按名称排序；全部条目非法时返回空列表而不是让整个文件夹报错。共享名称校验口径，与库表单和路径规则保持一致；补充协议安全回归测试，非法名称不会进入路径拼接或界面。

**Blocked by:** None (can start immediately)

**Status:** resolved

- [ ] 解析 SAF 列表时逐条校验名称，丢弃空名、`.`、`..`、含 `/` 或 `\`、含控制字符的条目；不以整目录失败代替单条过滤。
- [ ] 合法条目（含以点开头的隐藏文件，交给上层库过滤）保持原有属性（目录标记、大小、修改时间）并按名称排序。
- [ ] 全部条目非法时返回空条目列表；缺失/畸形 JSON、缺失 `entries`、未知错误码仍按既有错误语义处理。
- [ ] 新增 `tests/saf_protocol.rs` 安全用例覆盖每种非法名称、合法条目与混合输入、全非法输入、排序与既有错误映射；测试登记为补充性协议测试（供工单 11 汇总审计）。
- [ ] 共享名称校验规则，避免与库表单/路径校验口径漂移。
- [ ] 验证：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-main CARGO_BUILD_JOBS=5 bash scripts/check.sh` 通过；`git diff --check` 干净；不改变任何主题 golden PNG。


## Comments

- Closed after implementation commits `2e59d78..2796458` and two-axis review fix `7e6d696` on `main`; review reports saved under `.scratch/test-quality/reviews/`.
- Verification: `bash scripts/check.sh` passed (324 tests at review time; 325 after the retro audit-test addition), Android target check and Kotlin type-check (109 classes) passed; coverage and CRAP gates passed against real merge-base `37379d0`. Retro follow-up adds the CRAP base-equals-HEAD guard and closes the tracker state.
- Device-only Android SAF/SharedPreferences/share/clipboard/IME/keyboard items remain **UNVERIFIED**; see `docs/android-saf-manual-verification.md`.
