# 04: find/stats/settings/saf/blocks 纯逻辑边界单元

**What to build:** 为五个纯逻辑模块补齐本地单元测试，使边界与异常路径无需只靠 headless 场景间接暴露：查找的 Unicode 折叠与范围校验、文档统计的空白/CJK/标点边界、设置的解析与逐字段回退、SAF 错误码与畸形响应映射、内容块扫描器对围栏/嵌套/元数据/畸形的解析与回退。测试使用现有 `#[cfg(test)]` 补充性单元接缝，不新增 UI 接缝。

**Blocked by:** None (can start immediately)

**Status:** resolved

- [ ] `find` 单元：空查询、大小写折叠（`Straße`/`STRASSE`、`İstanbul`/`i`、希腊 sigma、重音拉丁）、`Aa` 精确匹配、非重叠/重叠匹配、零匹配无操作、非法范围批量替换保持源码不变。
- [ ] `stats` 单元：空文本、纯空白、CJK/拉丁/数字混排、标点、段落/空白行分隔计数与字数/字符数（含/不含空白）精确值。
- [ ] `settings` 单元：默认值、各枚举解析/序列化、未知/缺失/空白值逐字段独立回退、写入失败不阻断内存状态。
- [ ] `saf` 单元：所有成功/错误码映射、picker 错误映射、缺失 `ok`/`entries`、畸形 JSON、非法路径拒绝。
- [ ] `blocks` 单元：标准/嵌套等长围栏扫描、`tabs`/`fold`/增强代码块元数据边界与畸形回退、top-level Markdown/标题/TOC 扫描的边界输入（不测试私有 UI 状态）。
- [ ] 测试只通过模块公共/纯函数行为断言；若发现真实缺陷先写失败测试再按现有合同修复；测试名称登记为补充性单元测试（供工单 11 汇总审计）。
- [ ] 验证：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-main CARGO_BUILD_JOBS=5 bash scripts/check.sh` 通过；`git diff --check` 干净；不改变任何主题 golden PNG。


## Comments

- Closed after implementation commits `2e59d78..2796458` and two-axis review fix `7e6d696` on `main`; review reports saved under `.scratch/test-quality/reviews/`.
- Verification: `bash scripts/check.sh` passed (324 tests at review time; 325 after the retro audit-test addition), Android target check and Kotlin type-check (109 classes) passed; coverage and CRAP gates passed against real merge-base `37379d0`. Retro follow-up adds the CRAP base-equals-HEAD guard and closes the tracker state.
- Device-only Android SAF/SharedPreferences/share/clipboard/IME/keyboard items remain **UNVERIFIED**; see `docs/android-saf-manual-verification.md`.
