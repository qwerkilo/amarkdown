# 02: 文件库陈旧条目与确认期间权限撤销

**What to build:** 经单一 headless 应用接缝补齐文件库两个安全边界：①列表后源笔记被外部删除，再对陈旧行执行重命名或删除时显示可读行内错误（role=alert），不重建目标、不误删其他文件，兄弟条目和树仍可操作；②打开重命名/删除确认弹窗期间目录权限被撤销并点击确认时进入撤销 gate，provider 不被调用、文件系统字节与列表保持原样。

**Blocked by:** None (can start immediately)

**Status:** resolved

- [ ] 外部删除后陈旧行重命名/删除场景由 headless 接缝驱动，断言可读错误、无重建/无兄弟条目消失、树仍可用。
- [ ] 确认弹窗打开后撤销权限并确认，断言撤销 gate 接管、磁盘文件字节与列表保持不变、无破坏性 provider 调用。
- [ ] 覆盖现有失败路径回归（草稿/导航/重试合同不被本改动破坏），测试只断言可观察行为。
- [ ] 若补测暴露缺陷，先有失败测试再修复，并记录 red→green 依据；不改变默认界面布局。
- [ ] 同步相关文档/当前测试计数。


## Comments

- Implemented in `efbe74f` and merged into `integration/test-quality-followup` as `70aa20f`.
- Two-axis code review (fixed point `main` `81b5070`) reports archived at `.scratch/test-quality-followup/reviews/standards.md` and `.scratch/test-quality-followup/reviews/spec.md`; all findings fixed in `3c70782` and merged as `5db61bb` on `integration/test-quality-followup`.
- Final verification: full `bash scripts/check.sh` RC=0 with **468 tests** (0 failed / 0 ignored, including 208 theme golden PNGs byte-identical), fmt, clippy `-D warnings`, Android target check, Kotlin 6 app + 23 Rune host sources → 135 classes; `bash scripts/coverage.sh` RC=0 for **24 core modules** (23 executable ≥80% + `wire.rs` N/A); `bash scripts/crap-gate.sh --base 81b5070` OK (changed functions ≤10, baseline no regression after minimal 5-entry stale-drift refresh documented in audit §39–§40).
- Closeout evidence: `docs/amarkdown-audit.md` §39–§40; Android real-device SAF/IME/TalkBack/SharedPreferences/file association items remain **UNVERIFIED** per `docs/android-saf-manual-verification.md`; real mutation score remains UNVERIFIED (cargo-mutants absent); GitHub Actions workflows not executed locally.
