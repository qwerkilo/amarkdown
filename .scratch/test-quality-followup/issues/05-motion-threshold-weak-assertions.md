# 05: 动效阈值回归与弱断言清理

**What to build:** 补齐运行中编辑跨越动效保护阈值的回归，并清理动效测试中的弱断言/内部耦合：①在即时预览内联编辑使文档跨过或降回 64 KiB（UTF-8 源码字节）与 30,000 Unicode 字符阈值，再撤销后，动效保护随最新源码同步切换；②把可能假通过的 OR 断言改为精确验证目标编辑结果；③尽量把动效引擎 metadata、私有状态/内部 key 断言改为可观察的树/像素/几何/焦点行为，确需引擎级验证的纯协议断言迁入既有动效协议测试并在审计文档登记。

**Blocked by:** None (can start immediately)

**Status:** resolved

- [ ] 真实文档经即时预览编辑跨过/降回两个动效阈值的回归测试通过（可观察行为或已登记动效协议断言），撤销后状态一致。
- [ ] 原有 OR 断言改为精确验证实际目标编辑，能在错误实现下失败。
- [ ] 新增/修改测试不依赖内部 element key 或私有状态；必要的引擎级断言集中在既有动效协议测试中，不扩散到 headless 测试。
- [ ] 保持 17 套 featured 主题、保护开关与 208 张主题 golden PNG 逐字节不变；不改变默认界面布局。
- [ ] 同步相关文档/当前测试计数。


## Comments

- Implemented in `d9a99a8` and merged into `integration/test-quality-followup` as `6723e08`.
- Two-axis code review (fixed point `main` `81b5070`) reports archived at `.scratch/test-quality-followup/reviews/standards.md` and `.scratch/test-quality-followup/reviews/spec.md`; all findings fixed in `3c70782` and merged as `5db61bb` on `integration/test-quality-followup`.
- Final verification: full `bash scripts/check.sh` RC=0 with **468 tests** (0 failed / 0 ignored, including 208 theme golden PNGs byte-identical), fmt, clippy `-D warnings`, Android target check, Kotlin 6 app + 23 Rune host sources → 135 classes; `bash scripts/coverage.sh` RC=0 for **24 core modules** (23 executable ≥80% + `wire.rs` N/A); `bash scripts/crap-gate.sh --base 81b5070` OK (changed functions ≤10, baseline no regression after minimal 5-entry stale-drift refresh documented in audit §39–§40).
- Closeout evidence: `docs/amarkdown-audit.md` §39–§40; Android real-device SAF/IME/TalkBack/SharedPreferences/file association items remain **UNVERIFIED** per `docs/android-saf-manual-verification.md`; real mutation score remains UNVERIFIED (cargo-mutants absent); GitHub Actions workflows not executed locally.
