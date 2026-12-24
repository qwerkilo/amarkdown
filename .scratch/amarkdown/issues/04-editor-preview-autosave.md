# 04: 编辑 ↔ 预览与自动保存

**What to build:** 在预览页点右下角主色 FAB「编辑」进入源码编辑；编辑态用等宽字体显示源码、回车换行；再点「预览」看到按最新源码渲染的结果，来回切换不丢未保存的改动。没有保存按钮：每次修改自动保存写回文件，状态在「保存中…」与「已自动保存」间转换；写入失败时显示「保存失败」、保留内存内容并可重试；写入过程不会把已有文件截成半截。

**Blocked by:** 02 文件库与文档导航

**Status:** resolved

- [ ] 预览页右下角有主色「编辑」FAB（铅笔图标 + 文字）；点击进入编辑态。
- [ ] 编辑态右下角 FAB 变为「预览」（眼睛图标 + 文字）；点击回到预览并渲染最新的 `source`。
- [ ] 编辑态是等宽字体的源码 TextArea，按回车插入换行（不是提交或关闭编辑器）。
- [ ] 在预览与编辑间来回切换不会丢失 `source` 的任何改动。
- [ ] 编辑后状态先显示「保存中…」，防抖后写回文件并显示「已自动保存」；写回的文件字节与编辑内容一致（headless 断言临时目录中的文件内容）。
- [ ] 连续快速输入只产生合并后的写回，最终文件内容始终为最新文本。
- [ ] 写入目标只读或不可写时显示「保存失败」，内存里的编辑内容不丢，恢复可写后重试能成功。
- [ ] 写入不会把原文件截成空文件或半截内容（临时文件后替换或等价的不截断策略）。
- [ ] 重新打开该文件时看到的是最后一次保存的内容。
- [ ] 退后台/暂停时立即 flush 留在真机手动验收；其余场景由 headless 覆盖。

## Comments

- Resolved on `integration/amarkdown-v1` (ticket branch merged; code-review fixes in `163b04c`). Final verification: `cargo test --offline` → 130 passed across 18 suites. Device-only Android checks remain unverified in this environment — see `docs/android-saf-manual-verification.md` and `.scratch/amarkdown/reviews/`.
