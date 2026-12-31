# 13: 即时预览查找替换

**What to build:** 在块级即时预览中提供与现有编辑模式等价的查找替换：字面量、默认 Unicode 全文大小写折叠、`Aa` 精确开关；查找在文档源码中定位匹配，滚动到包含匹配的块并将该块设为活动块/在其内联源码编辑器中选中匹配文本（同一块内可循环多个匹配），上一个/下一个可跨块循环；替换当前/全部替换写回共享源码并实时重渲染；零匹配无操作；保存失败保留草稿/阻止不安全导航；切换笔记/返回库遵循既有查询重置规则。

**Blocked by:** 11: 即时预览块级结构操作与写作工具, 12: 即时预览核心扩展块（表格/数学/图片/TOC）

**Status:** resolved

- [x] 即时预览可打开内联查找面板，输入查询后定位到首个匹配所在块并滚动/激活该块，在活动块内联源码编辑器中选中匹配；Enter/Shift+Enter 循环匹配/跨块跳转，Esc 关闭
- [x] 默认 Unicode 大小写不敏感（覆盖 `Straße`/`STRASSE` 等折叠案例），`Aa` 精确匹配；中文与重音文本正确
- [x] 替换当前、全部替换写回源码并实时重渲染相应块/后续块；空查询、零匹配或未命中的替换不改变文档
- [x] 匹配覆盖表格/数学/图片/TOC 等块源码；跨块替换后块结构按现有解析语义更新，不跳整页源码
- [x] 保存失败保留内存草稿并阻止不安全的导航；换笔记/返回库/切换模式按既有规则保留或重置查询
- [x] 无障碍、焦点、390×844/360×640 与软键盘几何通过单一 headless 接缝验收；无内部 key/硬编码 hex；同步审计与文档

实现完成备注（评审修复前快照）：分支 `ticket/13-instant-preview-find-replace` 在预览顶栏新增「查找」入口并复用共享 `editor::find_panel` / `FindSession`；标准块命中激活并选中匹配、自定义块滚动定位、替换经 `EditingSession` 实时重渲染并支持共享撤销（含 `replace_ranges` 单步撤销修复）；新增 `tests/headless_instant_find.rs` 9 项单一 headless 接缝验收，静态测试 509→518，有意刷新 104 张 `preview`/`blocks` golden（`library`/`edit-palette` 104 张不变），同步 `docs/amarkdown-audit.md` §48、README/README.zh-CN、设计/规格/GLOSSARY/QA/手动清单 §24 与 snapshot README；真机项仍 UNVERIFIED。验收清单保留未勾选，由主代理评审确认后关闭。

评审修复完成备注（`fix/13-review`，基于 main `a9404d9`）：修复两轴评审发现的 P2 替换当前偏移 bug（`replace_find_in_preview` 在 `!all` 时只按当前匹配的实际编辑区间映射活动块/选区，不再被其他未替换匹配平移）与 P2 自定义块 anchor 陈旧（无标准活动块时按实际替换区间重映射 `instant.anchor`，仅在存在时更新，切 Source 定位到新偏移）；补齐真实跨块 replace-all 块类型重解析测试、fold/tabs 替换实时重渲染与 replace-all 选区映射断言，并修正审计单元计数为 4/16/10。补充单一 headless 接缝回归：替换当前仅映射被替换匹配（跨块/回绕/缩短与加长）、跨块 replace-all 重解析、自定义块替换后锚点重映射并切 Source、打开面板前结算待处理 IME/本地编辑、无活动块 Esc 回焦「查找」与面板键盘 Tab/操作/`Aa`/上一个/下一个/替换/全部替换/关闭/Esc、预览替换当前与自定义块保存失败保留草稿/重试/阻止导航、CRLF/BOM/空白字节保真、以及 `tests/headless_theme.rs` 双视口 52 主题查找面板几何/令牌/a11y 矩阵。`tests/headless_instant_find.rs` 9→16 项、`tests/headless_theme.rs` 19→20 项，静态测试 518→**526**；红测修复前日志 `/tmp/opencode/f13-red-replace-current.log`、`/tmp/opencode/f13-red-anchor.log` 均 RC=101、修复后通过；定向 `headless_instant_find` 16 passed、`headless_theme` 新矩阵 1 passed；完整 `scripts/check.sh` RC=0（`/tmp/opencode/f13-full-check2.log`，47 个测试结果行合计 526 passed / 0 failed / 0 ignored，含 `headless_theme` 20 passed 与 208 张 golden PNG 逐字节通过，fmt/clippy/Android/Kotlin 全通过）；`coverage.sh --fast` RC=0（525 passed，23 个可执行核心模块 ≥80%）；`crap-gate.sh --base a9404d9` changed-function gate 0 of 1 >10（`State::replace_find_in_preview` CRAP 8.0），RC=1 仅既有 baseline regression 漂移（未刷新 baseline）。评审报告归档 `.scratch/theme-instant-preview/reviews/13-{spec,standards}.md`；文档/审计/snapshot README 测试计数与断言描述同步，`git status --short tests/snapshots/theme` 仅 README 文字更新、208 张 golden PNG 无变化；真机项仍 UNVERIFIED。验收清单已全部勾选，状态置为 resolved。
