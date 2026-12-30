# 03: 即时预览权限撤销与删除当前笔记状态清理

**What to build:** 经单一 headless 应用接缝验证两个即时预览状态边界：①活动块编辑产生待写变更后，在自动保存防抖触发前权限被撤销，草稿保留、磁盘不写入、撤销 gate 接管，恢复授权后仍可看到保存失败/重试并成功保存最新源码；②在即时预览使用活动块编辑或自定义块源码入口后删除当前笔记，再打开另一篇笔记时不会继承旧活动块、选区或源码返回状态，新笔记以干净即时预览状态显示。

**Blocked by:** None (can start immediately)

**Status:** resolved

- [ ] 活动块防抖待写期间权限撤销：草稿保留、磁盘旧字节不变、撤销 gate 出现；恢复授权后重试保存最新源码成功。
- [ ] 删除当前笔记前使用过活动块编辑与自定义块源码入口，删除后打开另一篇笔记断言无旧活动块/选区/源码返回残留。
- [ ] 测试通过现有 headless 接缝与测试后端撤销能力驱动，不断言内部 element key 或私有状态。
- [ ] 若发现缺陷先写失败回归再修复，保持既有草稿/失败保留语义；不改变默认界面布局或 golden PNG。
- [ ] 同步相关文档/当前测试计数。


## Comments

- Implemented in `b071ac7` and merged into `integration/test-quality-followup` as `020774de`.
- Two-axis code review (fixed point `main` `81b5070`) reports archived at `.scratch/test-quality-followup/reviews/standards.md` and `.scratch/test-quality-followup/reviews/spec.md`; all findings fixed in `3c70782` and merged as `5db61bb` on `integration/test-quality-followup`.
- Final verification: full `bash scripts/check.sh` RC=0 with **468 tests** (0 failed / 0 ignored, including 208 theme golden PNGs byte-identical), fmt, clippy `-D warnings`, Android target check, Kotlin 6 app + 23 Rune host sources → 135 classes; `bash scripts/coverage.sh` RC=0 for **24 core modules** (23 executable ≥80% + `wire.rs` N/A); `bash scripts/crap-gate.sh --base 81b5070` OK (changed functions ≤10, baseline no regression after minimal 5-entry stale-drift refresh documented in audit §39–§40).
- Closeout evidence: `docs/amarkdown-audit.md` §39–§40; Android real-device SAF/IME/TalkBack/SharedPreferences/file association items remain **UNVERIFIED** per `docs/android-saf-manual-verification.md`; real mutation score remains UNVERIFIED (cargo-mutants absent); GitHub Actions workflows not executed locally.
