# 03: 主题模型、主题槽与主题选择器（先跑通书房明暗）

**What to build:** 把 `StudyTheme` 从固定书房明/暗解析迁移为按 `ThemePreset` 解析，并交付完整的设置/选择链路（先用书房浅色与书房深色两个类别 preset 跑通）：保留现有跟随系统/浅色/深色外观模式、浅色主题槽与深色主题槽、默认仍为书房、缺失/非法设置回退书房；库页设置面板增加「主题」入口，打开独立书房 `StudySheet` 主题选择浮层，按浅色/深色分组显示带名称/色板缩略/当前勾选的卡片；点击卡片写入对应类别槽，当前生效则立即重绘，否则留待后续外观切换生效，并关闭返回设置。保持现有 8 张书房基线默认视觉不变（除必要的设置入口/浮层测试页面外）。

**Blocked by:** None (can start immediately)

**Status:** resolved

- [ ] 引入 `ThemePreset`/`ThemeCategory` 模型并让 `StudyTheme` 按当前生效主题槽、外观与字号解析；所有既有界面继续消费同一每帧主题
- [ ] 设置存储与 `AppSettings` 增加浅色主题槽、深色主题槽、自定义主题集合与动效设置键；缺失/非法字段逐项回退书房浅/深、空集合、默认动效设置；写入失败保留内存状态
- [ ] 跟随系统同时解析浅/深槽；固定浅色/深色只用对应槽；浅色槽只列出浅色 preset、深色槽只列出深色 preset
- [ ] 设置面板「主题」入口打开独立主题选择浮层，卡片含名称、色板缩略与勾选；点击写入对应槽并在生效时立即重绘，关闭后焦点归还；390×844 与 360×640 不裁剪
- [ ] 键盘/无障碍角色与名称正确；删除或非法自定义/缺失主题回退对应类别书房
- [ ] 单一 headless 应用接缝验收覆盖默认值、模式切换、槽位隔离、持久化、回退、写失败、焦点与几何；同步必要的设置/主题协议与审计说明

## Comments

- Implemented at `6ead397` on `ticket/03-theme-model-slots-picker`; merged into `main` as `30c7f7c`.
- Verification: `scripts/check.sh` passed with **337 tests**, fmt/clippy, Android target check, and Kotlin type-check (109 classes); 8 书房 golden PNGs stayed byte-identical; audit counts 234 text / 118 border regions.
- Two-axis review reports saved at `.scratch/theme-instant-preview/reviews/03-standards.md` and `03-spec.md`. Spec axis found no blocking defects; Standards hard findings (cross-surface doc sync, hardcoded-hex claim wording) and judgement/test-gap fixes were applied on `main` (docs sync, centralized `StudyPalette::token_colors`, stronger swatch/custom-face assertions, settings protocol validation/surface transition assertions, duplicate test helper cleanup). See `docs/amarkdown-audit.md` §18–§20.
- Deferred by ownership: 35 upstream themes/golden baselines/custom editor and JSON SAF bridge/motion runtime remain tickets 04–09; featured-motion descriptor on `ThemePreset` lands in ticket 08; same-category display-name uniqueness is enforced by ticket 06 editor. Real-device Android SharedPreferences/keyboard/touch behavior remains **UNVERIFIED**.
