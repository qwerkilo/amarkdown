# 04: 主题文件挂起操作、部分设置失败与 gate 跨类别主题

**What to build:** 经单一 headless 应用接缝与现有设置/主题桩补齐三段主题体验边界：①主题导入/导出挂起时再次点击导入或导出不会并发启动、覆盖待处理操作或误用旧结果，关闭选择器后迟到结果被忽略；②主题槽写入成功但外观模式写入失败时，内存中槽与固定外观都生效、显示非阻塞写入失败提示，重启后已写入/未写入键的结果可预测；③首次引导/撤销 gate 上外观固定浅色时选择深色主题卡片（及反向）立即切换固定外观、应用色板并把槽与外观持久化，重启后保持。

**Blocked by:** None (can start immediately)

**Status:** resolved

- [ ] 主题文件 pending 挂起时二次操作与关闭后迟到结果生命周期按既有语义验证，不覆盖/不并发/不改变主题集合。
- [ ] 部分写入失败（槽成功、外观失败）断言内存中槽与外观均更新、非阻塞提示出现、重启后行为符合约定。
- [ ] 首次引导与撤销 gate 上跨类别主题选择断言固定外观切换、色板更新、持久化与重启保持（含浅→深与深→浅）。
- [ ] 测试走单一 headless 接缝（必要时使用既有设置/协议桩），不依赖内部 element key 或硬编码主题期望 hex。
- [ ] 若补测暴露缺陷先失败后修复；不改变默认界面布局与既有 golden PNG；同步相关文档/当前测试计数。


## Comments

- Implemented in `65eb84a` and merged into `integration/test-quality-followup` as `866987bc`.
- Two-axis code review (fixed point `main` `81b5070`) reports archived at `.scratch/test-quality-followup/reviews/standards.md` and `.scratch/test-quality-followup/reviews/spec.md`; all findings fixed in `3c70782` and merged as `5db61bb` on `integration/test-quality-followup`.
- Final verification: full `bash scripts/check.sh` RC=0 with **468 tests** (0 failed / 0 ignored, including 208 theme golden PNGs byte-identical), fmt, clippy `-D warnings`, Android target check, Kotlin 6 app + 23 Rune host sources → 135 classes; `bash scripts/coverage.sh` RC=0 for **24 core modules** (23 executable ≥80% + `wire.rs` N/A); `bash scripts/crap-gate.sh --base 81b5070` OK (changed functions ≤10, baseline no regression after minimal 5-entry stale-drift refresh documented in audit §39–§40).
- Closeout evidence: `docs/amarkdown-audit.md` §39–§40; Android real-device SAF/IME/TalkBack/SharedPreferences/file association items remain **UNVERIFIED** per `docs/android-saf-manual-verification.md`; real mutation score remains UNVERIFIED (cargo-mutants absent); GitHub Actions workflows not executed locally.
