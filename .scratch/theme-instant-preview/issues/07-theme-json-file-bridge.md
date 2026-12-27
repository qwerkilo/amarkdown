# 07: 主题 JSON 导入导出与 SAF 文件缝

**What to build:** 自定义主题的本地 `.json` 导入/导出：定义版本化主题文件 schema（schema 版本、ID、名称、类别、13 个语义色、语法高亮色），导入严格校验全部字段/颜色/类别/大小上限（64 KiB），任意错误整体拒绝并显示可读原因；同名导入（忽略大小写与首尾空白）自动生成带「副本」后缀并递增的新名称，不覆盖现有；导入成功加入对应类别且不自动切换当前槽；导出使用清洗后的建议文件名并可无损再导入。新增唯一注入式 `ThemeFileIo` 平台文件缝，host/headless 用 fake，Android 扩展 Kotlin SAF 桥（`ACTION_OPEN_DOCUMENT` / `ACTION_CREATE_DOCUMENT`，无存储权限），取消/读取失败/过大/非法 UTF-8/写入失败非破坏处理。

**Blocked by:** 6: 自定义主题编辑器

**Status:** resolved

- [ ] 版本化主题 JSON schema 与严格全量校验；非法/缺失/未知字段/颜色/类别/超大文件/非法 UTF-8 均整体拒绝并给出具体错误
- [ ] 同名导入自动生成「副本」后缀且递增不覆盖；导入成功加入对应类别不自动切换当前主题；导出内容可往返导入
- [ ] 主题浮层/编辑器提供导入/导出操作与成功/失败提示；取消文件选择不改变现有主题
- [ ] 注入式 `ThemeFileIo` 在 headless 测试中以 fake 提供打开/保存/错误；Android Kotlin SAF 桥实现打开/新建文档逻辑且无权限新增
- [ ] 协议补充测试覆盖 SAF 结果/状态码映射、wire 常量与 Kotlin 源字面量同步，更新 wire 协议与手动验证文档；设备文件选择器行为保持 UNVERIFIED
- [ ] 仅单一 headless 接缝完成用户可见验收；审计列出主题文件协议/校验补充测试

## Completion (2026-12-27)

- Implemented and merged on `main` as `b956279` (`55cad78`), 16 new tests -> total 369; `scripts/check.sh` green; Android target check and Kotlin check passed; 148 golden PNGs unchanged.
- Two-axis review findings (`/tmp/opencode/amarkdown-review/07-{standards,spec}.md`, archived `.scratch/theme-instant-preview/reviews/07-{standards,spec}.md`) fixed in follow-up commits: math timeout explained as tmpfs dual-target memory pressure with full 369 pass on one target; `SafBridge.writeAndSync` refuses non-empty docs via `rw`+`statSize<=0`; stale cancel token guards; bounded/sanitized error echoes; Unicode Fold filename dedupe; `theme_file.rs` added to coverage gate; lifecycle/dark geometry tests; docs/wire/manual sync.
- On-device Android SAF pickers, providers, SharedPreferences, keyboard/IME and TalkBack remain **UNVERIFIED**.
