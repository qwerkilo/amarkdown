# 02: 完整行内 WYSIWYG 原型 gate

**What to build:** 用独立、可丢弃的原型验证 Rune 原生 Android 应用能否实现完整行内 WYSIWYG 即时预览编辑：隐藏行内标记，块内/跨块光标定位，选区/删除/复制/粘贴，IME 组合输入，撤销/重做，与现有编辑会话/自动保存联动，覆盖段落、标题、列表/待办、引用、代码块、表格、数学、图片占位、TOC、无障碍、长文档性能，以及可变主题令牌（明暗与多种色板，含极端对比/代码/数学块）。原型结论记录到设计/审计文档；不达标时明确退回块级即时编辑退路并重新确认范围。

**Blocked by:** None (can start immediately)

**Status:** resolved

- [ ] 原型验证渲染文本隐藏行内标记、活动元素标记显示、点击/块内/跨块光标定位
- [ ] 原型验证选区、删除、复制/粘贴、IME 组合输入、撤销/重做及自动保存联动
- [ ] 原型覆盖段落/标题/列表/引用/代码块/表格/数学/图片占位/TOC 的核心交互或给出明确不可行清单
- [ ] 原型验证可访问性焦点/名称、长文档性能与可变主题令牌外观
- [ ] 输出清晰通过/失败结论：通过则支撑正式即时预览实现；失败则按块级即时编辑退路重新确认并记录
- [ ] 原型保持可丢弃，不建立永久测试接缝或生产依赖

## Comments

- Gate completed 2026-12-26 at `72bfa99` on `ticket/02-wysiwyg-prototype`; merged into `main` as `95bdd62`.
- Result: **FAIL** for full inline WYSIWYG product-equivalence. Prototype `prototypes/wysiwyg/` 8/8 tests passed; report `docs/research/wysiwyg-prototype.md` documents Rune API limits and the passing block-level fallback prototype. User confirmed the fallback; spec/design/GLOSSARY and tickets 10–14 were updated at `157f201`.
