# 06: 自定义主题编辑器

**What to build:** 从设置/主题选择器进入的自定义主题完整工作流：从当前主题复制（继承浅/深类别）或新建空白并选择类别；编辑 13 个 StudyPalette 语义色 + 语法高亮色组，其余 Kit/派生 token 自动派生；固定真实组件小型示例卡（标题/正文/次级文字/强调按钮/链接/列表/代码块/边框）随颜色编辑即时刷新；实时显示文字/边框对比度警告但允许保存；字段/颜色/名称非法行内报错且不保存；保存/重命名/删除自定义主题，删除当前选中主题回退对应类别书房；内置主题不可编辑或删除（只能复制）。

**Blocked by:** 4: 35 套上游内置主题与全主题程序化审计

**Status:** resolved

- [ ] 新建空白自定义主题可选浅/深类别；从当前主题复制自动继承类别并可保存为新自定义主题
- [ ] 主题编辑器提供 13 个语义色与语法色组输入、恢复默认、实时真实示例卡与实时对比度警告
- [ ] 颜色格式（不透明 `#rrggbb`）、必填、名称空/非法/重复校验行内提示，错误不保存半坏主题
- [ ] 保存/重命名/删除/应用完整可用；删除当前主题回退同类别书房；内置主题无编辑/删除入口
- [ ] 权限/写失败保留内存状态并提示；所有 keys/角色/无障碍/390×844 与 360×640 几何通过 headless 验收
- [ ] 审计列出自定义主题数据/校验补充测试；同步必要文档


## Comments

- Implemented at `4f4893f` on `ticket/06-custom-theme-editor`; merged into `main` as `b7f1dfa` (after ticket 05 conflict resolution combining 353 tests / 148 theme golden PNGs / 4,329 text / 2,183 border regions docs).
- Strict custom theme editor workflow delivered: blank/copy/edit with 13 semantic + 17 syntax colour fields, reset, live sample card, non-blocking contrast warnings, inline validation with no partial saves, Unicode-fold duplicate-name rejection, rename/edit preserving ID, delete confirmation with selected-slot fallback, persistence/write-failure memory retention and notice, full keyboard/focus/geometry/a11y coverage. Snapshot baselines unchanged.
- Spec-axis review PASS (0 blocking/missing); Standards review findings fixed in `docs/amarkdown-audit.md` §26 (AppSurface lifecycle cleanup, unique_theme_name sanitization, blank auto-name preservation, expanded tests/docs), reports saved at `.scratch/theme-instant-preview/reviews/06-{standards,spec}.md`. Total 353 tests, 148 goldens unchanged.
- Ticket 07 JSON/SAF import-export and ticket 08 motion runtime remain out of scope; real Android device persistence/IME/TalkBack/visual checks remain **UNVERIFIED** (`docs/android-saf-manual-verification.md` §13).
