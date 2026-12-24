# 09: 图片嵌入

**What to build:** 斜杠面板加入第四个命令「嵌入图片」，编辑态也支持粘贴图片：从相册选图或粘贴后，图片经重编码压到约 1–2 MB 上限，以 data URL 的 Markdown 图片语法 `![alt](data:image/…)` 嵌入当前文档；取消选择不改文档，失败时给非阻断提示。真机接系统相册选择器，headless 用固定本地图片输入。

**Blocked by:** 03 Android 外壳与 SAF 桥；08 斜杠命令面板与块插入

**Status:** resolved

- [ ] 斜杠命令面板出现第四项「嵌入图片」，带图标、名称与语法提示 `image`。
- [ ] 真机点选「嵌入图片」打开系统相册选择器；选图返回后图片被重编码，并以 data URL 的 Markdown 图片语法插入到光标处。
- [ ] 在相册选择器取消选择时，不修改文档也不触发保存。
- [ ] 编辑态粘贴图片时走同一图像管道并插入 data URL 图片。
- [ ] 大于大小上限的图片被重编码压缩到约 1–2 MB 以内（headless 断言插入的 data URL 解码后字节数不超过上限）。
- [ ] 生成的图片 Markdown 带有非空 alt 文本（默认「图片」或原文件名），可在源码中修改。
- [ ] 解码或编码失败（损坏 / 不支持的图片）时显示非阻断错误提示，文档内容与保存状态不受破坏。
- [ ] 插入后的图片在预览中直接显示，且是 data URL 内嵌的单文件形式（不引用外部文件）。
- [ ] headless 覆盖：固定本地图片输入的插入文本格式、大小上限、取消、失败路径；真机手动验收相册选择流程。

## Comments

- Resolved on `integration/amarkdown-v1` (ticket branch merged; code-review fixes in `163b04c`). Final verification: `cargo test --offline` → 130 passed across 18 suites. Device-only Android checks remain unverified in this environment — see `docs/android-saf-manual-verification.md` and `.scratch/amarkdown/reviews/`.
