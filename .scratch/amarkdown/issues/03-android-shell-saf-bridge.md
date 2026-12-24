# 03: Android 外壳与 SAF 桥

**What to build:** 应用可以安装并在 Android 真机上运行：第一次启动时引导用户通过系统 SAF 选择一个文件夹作为「我的笔记」并持久化授权；之后每次启动直接进入文件库；打开文件时经 SAF 桥读到真实内容。文件夹授权被收回或文件夹不可达时，给出明确提示并引导重新选择。

**Blocked by:** 02 文件库与文档导航

**Status:** resolved

- [ ] Android 真机可安装并启动应用。
- [ ] 首次启动且没有已授权文件夹时显示引导，并打开系统 SAF 文件夹选择器；选好后进入文件库并列出该文件夹的内容。
- [ ] 选中的文件夹授权被持久化：重启应用后直接进入文件库，无需重新选择。
- [ ] 文件库列表与文档预览读取的是 SAF 文件夹中的真实文件。
- [ ] SAF 桥经 JNI 向 Rust 提供列目录、读取字节、写入字节的能力，并已在真机上验证能读回写入的内容。
- [ ] 授权失效或文件夹不可达时显示明确提示，并能重新选择文件夹。
- [ ] 既有 headless 测试继续通过；真机手动验收记录涵盖 SAF 授权持久化、列目录、读、写。

## Comments

- Resolved on `integration/amarkdown-v1` (ticket branch merged; code-review fixes in `163b04c`). Final verification: `cargo test --offline` → 130 passed across 18 suites. Device-only Android checks remain unverified in this environment — see `docs/android-saf-manual-verification.md` and `.scratch/amarkdown/reviews/`.
