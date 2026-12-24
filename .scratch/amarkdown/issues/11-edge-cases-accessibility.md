# 11: 边界场景与无障碍收尾

**What to build:** 补齐并验证所有边界与可访问性细节：空文件、超长文档、无扩展块的纯文档、多块长文档、畸形围栏、损坏图片、读取错误等场景都不崩溃且表现可预期；所有按钮、文件卡片、面板项、标签页、折叠块都有可读的无障碍标签与 role；界面文案全部来自 zh-CN 字符串目录；运行期没有任何网络调用。

**Blocked by:** 10 跟随系统明暗主题

**Status:** resolved

- [ ] 空文档在预览中显示空状态或空白页，不崩溃，可进入编辑并自动保存。
- [ ] 超长文档可流畅滚动；headless 渲染在合理时间内完成，元素树规模合理。
- [ ] 多个自定义块按源文件顺序完整渲染，不丢块、不乱序。
- [ ] 畸形围栏、损坏图片、读取失败等异常场景有兜底或提示且不崩溃（回归汇总）。
- [ ] 所有图标按钮、文件卡片、斜杠面板项、标签页、折叠块具备无障碍 label 与合适 role。
- [ ] 所有界面文案来自 zh-CN 字符串目录，无散落硬编码遗漏（代码示例、文件名等数据除外）。
- [ ] 运行期不发起网络请求、无遥测（经代码审计或测试确认）。
- [ ] 全量 headless fixture 回归通过（含浅色与深色）。

## Comments

- Resolved on `integration/amarkdown-v1` (ticket branch merged; code-review fixes in `163b04c`). Final verification: `cargo test --offline` → 130 passed across 18 suites. Device-only Android checks remain unverified in this environment — see `docs/android-saf-manual-verification.md` and `.scratch/amarkdown/reviews/`.
