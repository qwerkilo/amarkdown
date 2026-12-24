# 10: 跟随系统明暗主题

**What to build:** 整个应用自动跟随 Android 系统的明暗设置（不提供手动切换）：系统为浅色时用 C《书房》的浅色色板，系统为深色时自动换成暗色色板；库页、预览、编辑、斜杠面板、代码块、胶囊标签页、折叠卡片与图片边界都正确套色且对比清晰。

**Blocked by:** 09 图片嵌入

**Status:** resolved

- [ ] 系统处于浅色时呈现 C《书房》浅色色板；系统处于深色时自动呈现暗色色板。
- [ ] 系统切换明暗时界面随之更新（无需用户手动操作；如经系统主题变化通知或重建 Activity）。
- [ ] 界面上没有手动主题切换开关（符合已定决策）。
- [ ] 浅色与深色两套下，库页、预览页、编辑页、斜杠面板全部正确套色（含代码块、胶囊标签页、折叠卡片、图片边界、状态文字）。
- [ ] 暗色下的文字与背景、边框与背景有清晰对比；暗色 PNG 快照经人工/脚本审核未见低对比区域。
- [ ] headless 分别以浅色与深色运行核心场景，输出 PNG 快照并断言元素树；两套快照均被保存为回归基线。

## Comments

- Resolved on `integration/amarkdown-v1` (ticket branch merged; code-review fixes in `163b04c`). Final verification: `cargo test --offline` → 130 passed across 18 suites. Device-only Android checks remain unverified in this environment — see `docs/android-saf-manual-verification.md` and `.scratch/amarkdown/reviews/`.
