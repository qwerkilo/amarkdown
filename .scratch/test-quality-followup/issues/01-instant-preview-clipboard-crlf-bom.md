# 01: 即时预览活动块剪贴板与 CRLF/BOM 保真

**What to build:** 经单一 headless 应用接缝补齐并验证即时预览的三类内容保真行为：①活动块有未提交文本或 IME 组合输入时执行复制 Markdown / 分享 Markdown，复制与分享得到包含最新源码的内容且活动块/草稿/焦点不被破坏；②含 CRLF 与 UTF-8 BOM 的文档在即时预览应用多行斜杠片段/格式工具并撤销重做后，BOM、CRLF 与未编辑字节保持正确，新增多行沿用文档换行风格；③即时预览活动块粘贴损坏剪贴板图片时显示可读错误、源码/草稿/活动块不变、不触发多余保存或导航。发现缺陷时按先失败回归后修复执行。

**Blocked by:** None (can start immediately)

**Status:** resolved

- [ ] 三项场景都经单一 headless 应用接缝验证（角色/可访问名称/可见文本/焦点/写入字节/PNG），不新增 UI 接缝。
- [ ] 活动块未提交文本/IME 分享复制断言最新源码进入剪贴板或分享桩，且活动块、草稿和后续编辑保持正常。
- [ ] CRLF+BOM 文档的多行斜杠片段/格式修改及撤销重做断言 BOM 保留、换行风格一致、撤销重做字节精确。
- [ ] 即时预览损坏图片粘贴断言可读错误提示、活动块草稿不变且磁盘字节未写。
- [ ] 测试不依赖内部 element key、私有状态或私有字段；必要的纯逻辑补充测试登记在审计文档。
- [ ] 若修复代码，提交或测试注释写明失败回归的 red→green 证据，并同步相关文档/当前测试计数。


## Comments

- Implemented in `e0c4ffa` and merged into `integration/test-quality-followup` as `461f452`.
- Two-axis code review (fixed point `main` `81b5070`) reports archived at `.scratch/test-quality-followup/reviews/standards.md` and `.scratch/test-quality-followup/reviews/spec.md`; all findings fixed in `3c70782` and merged as `5db61bb` on `integration/test-quality-followup`.
- Final verification: full `bash scripts/check.sh` RC=0 with **468 tests** (0 failed / 0 ignored, including 208 theme golden PNGs byte-identical), fmt, clippy `-D warnings`, Android target check, Kotlin 6 app + 23 Rune host sources → 135 classes; `bash scripts/coverage.sh` RC=0 for **24 core modules** (23 executable ≥80% + `wire.rs` N/A); `bash scripts/crap-gate.sh --base 81b5070` OK (changed functions ≤10, baseline no regression after minimal 5-entry stale-drift refresh documented in audit §39–§40).
- Closeout evidence: `docs/amarkdown-audit.md` §39–§40; Android real-device SAF/IME/TalkBack/SharedPreferences/file association items remain **UNVERIFIED** per `docs/android-saf-manual-verification.md`; real mutation score remains UNVERIFIED (cargo-mutants absent); GitHub Actions workflows not executed locally.
