# 03: wire↔Kotlin 一致性与图片纯逻辑矩阵

**What to build:** 增加真正读取 Kotlin 源文件的 wire 一致性回归测试，防止 Rust 与 Android Kotlin 桥接之间的状态码、错误码、picker 错误、结果字面量以及 32 MiB 输入上限发生漂移；为图片模块的 base64、data-URL 解析和 alt 文本清洗补全纯逻辑单元边界矩阵。若测试发现真实不一致或边界缺陷，按失败测试→修复→通过的顺序同步修复。

**Blocked by:** None (can start immediately)

**Status:** resolved

- [ ] 新增补充性源码一致性测试：读取 `src/wire.rs` 常量与 `android/src/dev/amarkdown/Wire.kt`、`SafBridge.kt`、`ImageBridge.kt` 的对应字面量与 `32 * 1024 * 1024` 上限，逐项断言一致；不再出现只查 Rust 常量却名不副实的情况。
- [ ] 若发现不一致，修复 Rust/Kotlin 与协议文档并让测试回归通过；测试登记为补充性协议一致测试（供工单 11 审计汇总）。
- [ ] 为 `src/images.rs` 增加 `#[cfg(test)]` 单元测试覆盖：base64 非法长度/填充/非法字符/空白、data-URL 头缺失/大小写 `;base64`/额外参数/非图片 MIME/空 payload/超大 payload、`sanitize_alt` 的方括号、控制字符、连续空白折叠、路径分隔符、空串与混合名称。
- [ ] 单元测试只断言公共/纯函数行为，不引入 UI 接缝、不依赖私有状态；新增测试更新后不改变产品行为（除上述必要修复）。
- [ ] 验证：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-main CARGO_BUILD_JOBS=5 bash scripts/check.sh` 通过；`git diff --check` 干净；不改变任何主题 golden PNG。


## Comments

- Closed after implementation commits `2e59d78..2796458` and two-axis review fix `7e6d696` on `main`; review reports saved under `.scratch/test-quality/reviews/`.
- Verification: `bash scripts/check.sh` passed (324 tests at review time; 325 after the retro audit-test addition), Android target check and Kotlin type-check (109 classes) passed; coverage and CRAP gates passed against real merge-base `37379d0`. Retro follow-up adds the CRAP base-equals-HEAD guard and closes the tracker state.
- Device-only Android SAF/SharedPreferences/share/clipboard/IME/keyboard items remain **UNVERIFIED**; see `docs/android-saf-manual-verification.md`.
