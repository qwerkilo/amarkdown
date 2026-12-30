# 06: 覆盖率实测与门禁扩围

**What to build:** 在 01–05 的新测试落盘后于最新 `main` 上生成新鲜覆盖率数据，记录所有非 Android 源码模块的行覆盖率；把稳定 ≥80% 行覆盖且非纯 UI 胶水的模块加入覆盖率门禁；未达标模块记录为候选而不强行设门槛；`wire.rs` 保持唯一 N/A，`android.rs` 不纳入 host 覆盖率门禁。同步更新覆盖率脚本、CI/QA/README/AGENTS 相关文案与审计文档中的测量表/纳入清单。

**Blocked by:** 01, 02, 03, 04, 05（即时预览活动块剪贴板与 CRLF/BOM 保真；文件库陈旧条目与确认期间权限撤销；即时预览权限撤销与删除当前笔记状态清理；主题文件挂起操作、部分设置失败与 gate 跨类别主题；动效阈值回归与弱断言清理）

**Status:** resolved

- [ ] 在最新代码上运行完整覆盖率工具生成新鲜 LCOV，不使用旧缓存结果；记录每个 `src/` 非 Android 模块行覆盖率表。
- [ ] 将稳定 ≥80% 且非纯 UI 胶水的模块加入覆盖率门禁，并在审计文档记录纳入/未纳入候选及理由。
- [ ] `wire.rs` 仍为唯一 N/A；其他门禁模块零可执行记录仍失败；`android.rs` 不纳入 host 门禁。
- [ ] `scripts/coverage.sh` 扩围后通过完整运行；同步 QA/README/AGENTS/CI 中文案。
- [ ] CRAP 维持改动函数 ≤10 + 基线不退化，变异维持 5 模块 report-only；不启用密钥扫描/Gherkin runner/e2e，不引入新依赖/权限。


## Comments

- Implemented in `64dedc8` and merged into `integration/test-quality-followup` as `f229c64`.
- Two-axis code review (fixed point `main` `81b5070`) reports archived at `.scratch/test-quality-followup/reviews/standards.md` and `.scratch/test-quality-followup/reviews/spec.md`; all findings fixed in `3c70782` and merged as `5db61bb` on `integration/test-quality-followup`.
- Final verification: full `bash scripts/check.sh` RC=0 with **468 tests** (0 failed / 0 ignored, including 208 theme golden PNGs byte-identical), fmt, clippy `-D warnings`, Android target check, Kotlin 6 app + 23 Rune host sources → 135 classes; `bash scripts/coverage.sh` RC=0 for **24 core modules** (23 executable ≥80% + `wire.rs` N/A); `bash scripts/crap-gate.sh --base 81b5070` OK (changed functions ≤10, baseline no regression after minimal 5-entry stale-drift refresh documented in audit §39–§40).
- Closeout evidence: `docs/amarkdown-audit.md` §39–§40; Android real-device SAF/IME/TalkBack/SharedPreferences/file association items remain **UNVERIFIED** per `docs/android-saf-manual-verification.md`; real mutation score remains UNVERIFIED (cargo-mutants absent); GitHub Actions workflows not executed locally.
