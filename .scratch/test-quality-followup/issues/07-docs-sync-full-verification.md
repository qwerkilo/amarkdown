# 07: 文档同步与完整验证收尾

**What to build:** 完成本轮测试质量补测与门禁扩围的统一文档收尾和最终验证：同步权威测试计数、审计新章节、QA 流程矩阵/门禁结果、README/AGENTS/CI 受影响文案（历史快照不回改）；运行完整 `scripts/check.sh`（含 208 张主题 golden 逐字节校验）、`scripts/coverage.sh`、`scripts/crap-gate.sh --base <merge-base>`、Android target check 与 Kotlin shell check，并记录可复现结果；确认未引入密钥扫描/Gherkin runner/e2e/新权限/网络/依赖，Android 真机项仍标 UNVERIFIED。

**Blocked by:** 06（覆盖率实测与门禁扩围）

**Status:** ready-for-agent

- [ ] 权威测试计数、审计新章节、QA 矩阵/门禁结果与 README/AGENTS/CI 文案一致，历史快照保留不回改。
- [ ] 完整 `bash scripts/check.sh` 通过（fmt、clippy `-D warnings`、全量离线测试、Android target、Kotlin），208 张主题 golden PNG 逐字节一致。
- [ ] `bash scripts/coverage.sh` 与 `bash scripts/crap-gate.sh --base <merge-base>` 通过并记录结果；无未声明的视觉/权限/网络/依赖变更。
- [ ] 不启用密钥扫描/Gherkin runner/e2e；不清理 CRAP 历史债或扩大变异门禁。
- [ ] 明确记录 Android 真机 SAF/IME/TalkBack/SharedPreferences 等仍为 UNVERIFIED，并指向手动清单。
