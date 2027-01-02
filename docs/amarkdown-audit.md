# AMarkdown 边界、无障碍、文案与离线审计（TICKET 11）

> 注：P0 上游语法对齐（见 `docs/amarkdown-upstream-alignment.md`）后，内容标签/折叠块改用独占行
> HTML 注释定界、增强代码块扩展行号区间与 `max-lines`、并启用 Rune 原生 math；本文件第 1/6 节
> 关于旧 `tabs`/`fold` info-string 围栏与嵌套围栏的记录属于当时审计历史，已由 P0 规范取代。
>
> 计数说明：各阶段段落中的测试数/审计区域数是当时提交的快照（如 P2/P3 段落的 234/86、234/110），
> 保留作历史记录、不再回改。当前权威计数见最新主题切片收尾、测试质量跟进收尾、外部文件打开收尾、多目录浏览收尾、回顾工具改进、性能优化、大文档动效、第二轮回顾、工单 12 核心扩展块、工单 13 即时预览查找替换、工单 15 最终整合与文档派生索引工单 01–06 收尾段及两轴评审修复段（§23–§56）与 `tests/snapshots/theme/README.md`：
> **579 项测试、208 张主题 golden PNG（工单 13 有意刷新 104 张 `preview`/`blocks` = 52 主题 × 2 屏，104 张 `library`/`edit-palette` 逐字节不变；总大小 18,116,278 字节、单张 42,317–137,720 字节；此前 2026-12-30 文档顶栏主题入口修复刷新 156 张 = 52 `preview` + 52 `edit-palette` + 52 `blocks`、52 张 `library` 不变，总大小 18,084,095 字节、单张 42,046–137,720 字节；Rune `0fd8df2` 升级为 208 张/18,019,026 字节，详见 §35 与 §34 历史；测试质量跟进工单 01–05 新增 13 项测试（455→468）、Android 系统返回 `headless_back_gesture` 4 项（468→472）、外部文件打开分支新增 12 项 `headless_external_open` 验收 + 2 项 `wire_protocol` 检查（472→486，§41）、多目录浏览新增 10 项（486→496：`headless_directories` 7 + `saf_protocol` +2 + `wire_protocol` +1，§42）、工单 06 实测扩围覆盖率至 24 个核心模块，均未改动任何 PNG，208 张逐字节不变，详见 §37–§42）；大文档默认保留主题动效回归新增 1 项（496→497，§45）；工单 12 核心扩展块新增 6 项 `headless_instant_core_blocks` 验收 + 1 项 `headless_theme` 52 主题/自定义主题/三档字号矩阵（497→504），两轴评审修复再新增 5 项 `headless_instant_core_blocks` 回归（504→509，§47），208 张 golden PNG 逐字节不变、6,136 文字 / 3,328 边框区域不变；工单 13 即时预览查找替换新增 9 项 `headless_instant_find` 验收（509→518，§48），有意刷新 104 张 `preview`/`blocks` golden、104 张 `library`/`edit-palette` 逐字节不变；工单 13 两轴评审修复新增 7 项 `headless_instant_find` 回归 + 1 项 `headless_theme` 52 主题查找面板矩阵（518→526，§48），未改动任何 golden PNG，208 张逐字节不变；工单 15 最终整合新增 3 项 `headless_theme_instant_integration` + 1 项 `headless_directories` 整合回归（526→530，§49），未改动任何 golden PNG，208 张与工单 13 评审修复基线逐字节一致；文档派生索引工单 01–06 新增 31 项（530→561，§50–§55）与两轴评审修复新增 8 项（561→569，§56）均未改动任何 golden PNG；
> 6,136 个文字区域 / 3,432 个边框区域**（其中书房子集 8 张 / 236 文字·132 边框；工单 12 历史 6,136/3,328、236/128；工单 10 历史 5,980/3,172、230/122；工单 14 历史 6,136/3,172、236/122）；
> （§17 收尾时为 325 项；工单 03 新增 12 项至 337；工单 04 新增 4 项至 341；工单 05 扩展为 37 主题 × 4 屏 = 148 张 golden，测试函数数不变；工单 06 新增 12 项至 353；工单 07 新增 16 项至 369：`headless_theme_files` 7 + `theme_file_protocol` 7 + `headless_a11y` 1 + `saf_protocol` 1；工单 08 新增 14 项至 383：`headless_theme_motion` 8 + `theme_motion_protocol` 5 + `settings_protocol` 1；工单 09 新增 3 项至 **386**（`headless_theme_motion` 8→11），评审修复新增 1 项 `src/theme_motion.rs` 单元测试至 **387**，并将内置目录由 37 扩为 52 preset、golden 由 148 扩为 208 张（+60 新增，2 张 violet-diary 有意刷新，146 张逐字节不变）；本机全量复验 387 项全部通过，详见 §27–§30；工单 10 新增 14 项集成 + 9 项 `src/instant.rs` 单元测试至 **410**；两轴评审修复再新增 5 项集成 + 3 项 `src/instant.rs` 单元测试至 **418**，刷新 104 张 preview/blocks 并保持 104 张 library/edit-palette 不变，审计保持 5,980/3,172（§31）；工单 14 新增 6 项集成测试至 **424**，仅刷新 52 张 blocks（2 张书房根文件 + 50 张上游），保持 156 张 preview/library/edit-palette 逐字节不变，审计 6,136/3,172、书房 236/122（§32）；工单 11 初次落地新增 10 项 `tests/headless_instant_writing.rs` 集成 + 3 项 `src/instant.rs` 单元测试至 **431**（分支快照；与工单 14 合并后 437 = 424 + 13），两轴评审修复再新增 5 项 `headless_instant_writing` 集成（10→15）与 2 项单元（`src/instant.rs` 15→16、`src/blocks.rs` 7→8）至当前合并树 **444**（424 + 13 + 7），208 张主题 golden 逐字节不变，当前审计保持 6,136/3,172、书房 236/122（工单 11 分支 5,980/3,172、书房 230/122；§33）；工单 14 两轴评审修复新增 4 项 `headless_instant_preview` + 1 项 `headless_code_blocks` 集成测试与 2 项 `src/blocks.rs` 单元测试至工单 14 分支 **431**，208 张 golden 与 `8b5ce90` 逐字节一致，审计保持 6,136/3,172、书房 236/122；合并工单 14 评审修复后当前合并树 **451**（444 + 7），随后首次引导/授权失效页主题入口修复 +1 至 **452**、文档顶栏主题入口修复 +1 至 **453**（§35）；工单 14 初始 424、工单 11 初次分支 431、工单 11 评审修复后合并树 444（§32/§33））。

本文件记录最终收尾审计的自动检查方式与结果；所有检查都可通过 `cargo test --offline` 重复执行。
除 `fixtures/` 的只读语料外，测试生成的文档都写在系统临时目录并通过 `TempRoot` 清理，不改动仓库文件。

## 1. 边界场景（`tests/headless_edge_cases.rs`）

| 场景 | 断言 | 结果 |
|---|---|---|
| 空文档 | 预览页正常渲染（空白卡片，无报错/崩溃），可点「编辑」，输入后防抖自动保存写回真实字节，回预览可见内容；浅/深色两套主题都跑 | 通过 |
| 超长文档 | 288,780 字节、1000 节（2000 个块）：预览虚拟化后首屏仅挂载 86 个元素（断言 < 4,000、article < 200），headless 启动+渲染 0.90s（断言 < 30s；2026-12-31 回顾由 15s 放宽以避免并发主机负载误报，见 §43），30 次滚轮滚动 1.33s（断言 < 10s），滚动偏移 45,194，远处标题未挂载时可通过大纲面板跳转挂载；历史全量渲染为 2018 个元素 / 4.08s（§44 性能优化） | 通过 |
| 多自定义块顺序 | 同一文档交错 2 个 `tabs`、2 个 `fold`、2 个增强代码块与标准 Markdown：元素 y 坐标严格按源顺序递增，锚点文本各只出现一次，自定义块 id 为 0..5 且不重复、不丢失 | 通过 |
| 畸形围栏 / 损坏图片 / 读取失败 | 复用 `malformed.md`、`fold-malformed.md`、`code-block-malformed.md` 验证回退为普通代码/文本；外链/损坏/非图片 data URL 显示带 alt 的缺失图占位；无效 UTF-8 与列表后被移走的文件显示非阻断 `alert` 横幅且可关闭，文件库仍可继续打开正常文件 | 通过 |
| 全量 fixture 明暗回归 | 全部 9 个仓库 fixture + 3 个生成边界文档（空文档、多块顺序、坏图）在浅色与深色下逐个打开：预览主区域与「编辑」FAB 存在、首行标题渲染进元素树与无障碍树、`app` 画布颜色跟随 `system_dark` | 通过 |

## 2. 无障碍审计（`tests/headless_a11y.rs`）

审计规则在 `assert_a11y_clean`：交互控件（button/tab/textbox/link 等）必须有非空无障碍名称且键盘可聚焦；
heading 必须有名称与 level；navigation/main/region/dialog/tablist/tabpanel/alert/status 必须有名称；
内容图片必须有 alt（命名 `figure` 内的示意图内部图元除外）。

覆盖状态（浅/深色各一轮，或按场景跑两色）：

- 文件库：常规分组、当前文件勾选、打开失败横幅、空状态、大目录虚拟化滚动（240 文件，树 < 700 元素）、根目录读取失败、子目录不可读；
- 首次引导与授权失效两个 gate；
- 预览：默认 fixture（标题/列表/引用/表格/链接/代码/图表/内嵌图/缺失图/损坏图）、内容标签切换、折叠块展开、增强代码块、`code-block-max-lines.md` 的 `max-lines` 裁剪与「展开/收起」切换按钮（role/label、可聚焦、expanded 状态、两种状态均通过 `assert_a11y_clean`，浅/深色各一轮）、外链/损坏/嵌入图；
- 编辑页：源码 `TextArea`、提示行、状态行（已自动保存 / 保存中… / 保存失败 + 重试）、「预览」FAB、`/` 圆钮、斜杠面板打开/关闭（Escape）、面板十二项（上游块四项 + 标准 Markdown 八项，含 `role=heading` level 2 的分组标题与 `role=separator` 分隔线）与说明、损坏图片的 `alert` 错误横幅、11 项选择格式工具栏（`role=toolbar` 名称「格式工具栏」、每项 role=button/名称/帮助/可聚焦/≥36pt 触摸目标）均在明暗两套主题通过审计；
- P1 阅读与导航：预览/编辑顶栏「大纲」按钮与浮层（标题列表、空态「没有标题」、关闭按钮/Esc/遮罩关闭与焦点归还）、嵌套 `list`/`listitem` `[TOC]` 树与条目、编辑页「查找」面板（空查询/有匹配/无匹配状态、`Aa` 开关、禁用按钮、输入与按钮命名）、浮层顶部四项统计摘要，均在浅/深色各一轮通过 `assert_a11y_clean`。审计规则对 `inert`（模态浮层背景）与 `disabled` 控件仍检查 role 与非空无障碍名称，仅跳过可聚焦要求；其余交互控件仍要求名称与键盘可达。
- P2 写作工具：预览顶栏「阅读」圆钮（名称/可聚焦/明暗 paper 与 hairline 边框 token）、阅读模式（隐藏顶栏/元信息/编辑 FAB 后 `main` 命名区域、`退出阅读` 按钮名称/可聚焦/明暗 accent 与 on-accent token、文档内容与 `checkbox` 名称保留）、Esc 退出后恢复普通预览；`tests/headless_a11y.rs::reading_mode_passes_accessibility_audit_in_both_themes` 在明暗两套主题通过 `assert_a11y_clean`，且普通预览保留 `阅读` + `大纲` 按钮。
- P3 文件管理：文件夹展开/收起按钮、行尾操作按钮、搜索输入与清除按钮、搜索匹配/无结果状态、顶栏/行菜单及选项、表单与删除确认对话框、校验/冲突 `role=alert` 行内错误在明暗两套主题通过 `assert_a11y_clean`（`tests/headless_a11y.rs::library_p3_tree_search_menus_and_dialogs_pass_accessibility_audit_in_both_themes`）；**空文件夹状态与文件夹错误/重试行由既有 `library_empty_large_error_and_gate_states_pass_accessibility_audit` 覆盖**（后者已从内部 key 断言改为 `role=alert` + 无障碍名称查询），P3 新增审计测试本身不创建空文件夹或加载失败文件夹；库常规状态审计同步更新为「新建」+ 搜索栏。
- P4 设置与分享：设置齿轮、设置 `Dialog`（heading / 外观与字体 `radio` / 换行 `switch` 的名称、checked 状态与可聚焦）、预览/编辑顶栏分享圆钮、分享 `Dialog`（标题/文件名/三个操作）、复制成功 `role=status` 与分享失败 `role=alert` 提示在明暗两套主题通过 `assert_a11y_clean`（`tests/headless_a11y.rs::settings_share_sheets_and_notices_pass_accessibility_audit_in_both_themes`）；隐藏于预览/编辑/文件夹 gate 的齿轮不进入无障碍树、角色查询失败、不可聚焦，且点击其原矩形位置不打开设置、不改变当前屏幕（`tests/headless_settings.rs::settings_gear_stays_hidden_noninteractive_and_unfocusable_off_library`，覆盖库→预览→编辑→库→撤销 gate 过渡）。

审计后修复的缺口：

- 四个 `role="main"` 滚动主区域原本没有无障碍名称，新增 zh-CN 文案并加 `label`：
  `strings::LIB_MAIN`（文件库内容）、`GATE_MAIN`（文件夹授权）、`PREVIEW_MAIN`（文档预览）、`EDIT_MAIN`（源码编辑）。
- 增强代码块卡片（`role="code"`）原本无名称，新增 `strings::code_block_label(language, title)`（如「safety.rs · rust 代码块」）；
  外层 `code-group` 仍保留语言名（既有测试依赖）。
- 其余按钮、文件卡片、面板项、标签页、折叠块、图片 alt、状态/警报原本已具备正确 role 与名称，审计确认无遗漏。
- 说明：Rune kit `TextArea` 会额外生成一个不可聚焦的外层 `role="textbox"` 结构包裹元素（`source-editor`），
  真正可聚焦并带 `strings::EDITOR_LABEL` 名称的输入节点是 `input`；审计要求所有可聚焦交互节点有名称。

## 3. zh-CN 文案审计（`tests/zh_cn_strings_audit.rs`）

- 扫描 `src/**/*.rs`（`strings.rs` 除外）：内建轻量 Rust 词法扫描去掉行/块注释后，检查所有普通/原始字符串字面量，
  不得含任何 CJK 字符或中文标点；
- 扫描所有视图源码：`text(...)`、`label(...)`、`help(...)`、`description(...)`、`placeholder(...)`
  不得直接接收字符串字面量（也检查 `format!("…")` 形式），只能传动态表达式或 `strings::*`；
- 扫描 `android/src/**/*.kt`：不含 CJK，且不使用 `Toast.` / `AlertDialog` / `.setTitle(` / `.setMessage(` 写界面文案
  （Kotlin shell 只做 SAF/图片桥，系统文件夹选择器文案由系统提供）。

本轮移动/收敛的文案：

- 斜杠面板三个插入片段常量 `SNIPPET_TABS`、`SNIPPET_FOLD`、`SNIPPET_CODE` 集中定义在 `src/strings.rs`；
  （评审后又移除了 `palette.rs` 中已无引用的 `pub use` 重导出）；
- 编辑页 `/` 圆钮的文字改用既有的 `strings::EDIT_HINT_SLASH`；
- 评审后新增的文件夹选择失败 / 权限拒绝文案（`FOLDER_PICK_ERROR`、`FOLDER_PERMISSION_ERROR`）、
  图片读取失败文案（`IMAGE_ERROR_READ`）与共享 `FileError` 原因映射集中在 `src/strings.rs`；
- P1 新增文案集中在 `src/strings.rs`：大纲/查找/关闭/没有标题/标题列表/目录/跳转帮助、查找查询与替换
  输入标签/占位、上一个/下一个/区分大小写（`Aa`）/替换/全部替换/无匹配、四项统计标签，以及
  `preview_meta` 追加 ` · N 字`、`word_count`、`stat_entry`、`find_match_status` 辅助；
  `text(...)`/`label(...)`/`placeholder(...)` 等均只传动态表达式或 `strings::*`；
- P2 新增文案全部集中在 `src/strings.rs`：格式工具栏地标与 11 项动作名称/帮助（`FORMAT_BAR`/
  `FORMAT_*`/`FORMAT_*_DESC`）、链接默认文字与 `url` 占位（`FORMAT_LINK_TEXT`/`FORMAT_LINK_URL`）、
  斜杠面板两组标题（`PALETTE_GROUP_UPSTREAM`/`PALETTE_GROUP_MARKDOWN`）、新增 8 项名称/帮助/真实
  Markdown 语法提示（`- `/`1. `/`- [ ] `/`> `/`| --- |`/`---`/`$$`/`mermaid`）与 8 个标准模板
  （`SNIPPET_*`）、预览「阅读」与「退出阅读」（`READING`/`READING_EXIT`）；`EDIT_HINT` 更新为
  当前 12 项扩展面板提示；`format.rs`、`palette.rs`、`editor.rs`、`view.rs`、`app.rs` 只引用
  `strings::*`；
- 其余源码中出现的汉字均只在注释/文档注释里（词法扫描已排除）；测试代码、fixture 语料与代码示例不在界面文案范围内。

## 4. 离线 / 无遥测审计（`tests/offline_audit.rs`）

- `AndroidManifest.xml`：没有任何 `uses-permission`（因此无 `INTERNET` / `ACCESS_NETWORK_STATE`）、没有 `<service>`、
  没有 analytics/telemetry/崩溃上报 SDK 组件；仅一个启动 Activity 与 Rune 的本地剪贴板/分享 ContentProvider。
- `Cargo.toml`：直接依赖固定为离线 Rune 栈 `rune`、`rune-core`、`rune-highlights`、`rune-json`、`rune-kit`
 外加用于 Linux/Android `renameat2` syscall 封装的 `libc`（版本已在离线 `Cargo.lock` 中作为 Rune 传递依赖存在，
  不新增解析包/下载）；`Cargo.lock` 的解析包中没有 HTTP 客户端、TLS、网络运行时或遥测 SDK（审计测试维护拒绝清单）。
- 源码扫描：`src/**/*.rs` 与 `android/**/*.kt` 不含 `std::net` / socket / HTTP 客户端 / 遥测 API，也没有 `http(s)://` 字面量。
- 图片：`Markdown::images` 只接入本地 `ImageStore`，`decode_base64_data_url` 仅接受
  `data:image/<type>;base64,...`，外链、`file://`、`content://`、相对路径与非图片 data URL 一律返回 `None`
  并落到缺失图占位（`MissingImage::AltText`）。应用不安装 `.on_image` 抓取器。
- 链接：预览不安装 `.on_link` / `.on_link_tx` 处理器；应用内点击链接不会发起任何请求。
  Rune 内建链接长按/右键菜单可能在用户**明确操作**时把 `http(s):`/`mailto:` 交给系统浏览器打开
  （Android 侧由 Rune 平台层处理），这是用户主动跳转，不是应用内网络请求或遥测。

## 5. 复跑命令

```sh
export CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target CARGO_BUILD_JOBS=5
cargo test --offline
cargo test --offline --test headless_edge_cases -- --nocapture   # 含长文档耗时输出
cargo test --offline --test headless_a11y
cargo test --offline --test zh_cn_strings_audit
cargo test --offline --test offline_audit
```

全量测试：P0 评审修复后 130 个，P1/P2 增补至 203 个，P3 增补至 232 个，P3 评审修复后 255 个，P4 增补至 280 个（P4 评审修复后 **285 个测试**），全部通过（最新明细见 §13）。

## 6. 评审修复后的边界与正确性变更

- **嵌套围栏（F1）**：`blocks.rs` 外层扫描器在 `tabs`/`fold` 体内追踪嵌套标准围栏（包括与
  外层等长的 ```` ```rust ```` 与 ```` ``` ````），`## ` 分节只认顶层行；后续自定义块保持源顺序。
  新增等长嵌套 + 尾部块测试，并加入 `fixtures/multiple-blocks.md`。
- **严格 info string（F13）**：`tabs`/`fold` 只接受整体 trim 后恰好等于该词（ASCII 大小写不敏感，
  允许首尾空白）；带尾随 token 的围栏回退为普通围栏代码块。增强了代码块语法保持严格。
- **失败保存阻止导航（F3/F11）**：`flush_pending()` 返回 `Result<bool, FileError>`；`open_note()` /
  `back_to_library()` 写入失败时停留在当前表面并保留内存源码与「保存失败」+「重试」。宿主
  `LocalDir::write` 目标缺失返回 `NotFound`，绝不静默重建；写入为临时文件 + fsync + `renameat2(RENAME_EXCHANGE)` + dev/ino 校验（见 §12）。
- **块 UI 状态（标准 #6）**：`State` 记录自定义块种类序列；编辑插入/移除/重排块时清空
  `active_tabs`/`expanded_folds`，状态不会迁移到别的块。
- **设计 C 元信息/状态（F4）**：预览元信息行 = 分类胶囊（库模型真实分组，或「根目录」）+ 真实
  路径/大小副信息 + 右对齐自动保存状态；库头部路径胶囊旁显示自动保存状态，当前卡片元信息追加
  状态文案。
- **图片边界（F5）**：通过 Rune `Markdown::image_frame` 把已解码图片设为满内容宽、20px 圆角、
  1px 主题边线（浅 `#dde4dc` / 深 `#22312a`），缺失图继续用 `MissingImage::AltText` 满宽占位。
  浅/深色测试断言宽度、圆角与边线颜色，8 张 PNG 基线已重新生成。
- **文件夹选择/图片失败文案（F9/F10/标准 #5）**：选择器启动失败与 `takePersistableUriPermission`
  拒绝以一次性错误码回到 Rust，在 gate 上显示非阻断错误条；Android 图片桥区分启动失败
  `error`、读取失败 `read_error`、输入过大 `too_large`，映射到不同文案，不再一律「无法打开系统相册选择器」。
- **SAF 写入/列目录/读取（F2/标准 #3/#11/标准 #4）**：Kotlin `SafBridge` 用共享 cursor helper，
  `getColumnIndex` 容忍缺失可选列；读取有 32 MiB 上限（`too_large`）；写入改为尽力而为的不截断
  替换（同父目录临时文档 + `fd.sync` + 备份/重命名交换/清理，不支持这些操作的 Provider 安全失败
  且不截断原文件）；缓存可达性与 path→doc-id 解析，移除 UI 线程 250ms 定时 `rootStatus()` 轮询，
  仅在生命周期恢复/焦点/可见性、选择器返回与权限/读写错误时同步文件夹。详见
  `docs/android-wire-protocol.md` 与 `docs/android-saf-manual-verification.md`。
- **异步图片（标准 #4）**：Kotlin 相册字节读取移到后台线程并带请求令牌；Rust 解码/重编码在
  工作线程执行，由 app poll 配合 `wake_after` 取回一次性结果。headless 测试用
  `tests/common/mod.rs::pump_until` 等可观察状态确定性等待。
- **测试夹具/清理（标准 #7–#15）**：抽取 `tests/common/mod.rs`（TempRoot/启动器/元素树/PNG/CLI
  辅助）；所有直接 `Runtime::new` 测试改为 `app_spec`/`app_with_state` 生命周期接缝；新增
  `fixtures/empty.md` 与 `fixtures/multiple-blocks.md`（长文档仍按测试需要生成，避免仓库内放
  数百 KB 生成物）；库头部/状态面板、`SlashCommand` 元数据表、`FileError` 文案映射、wire
  常量集中；移除死代码（`DEFAULT_DOC`、palette 重导出、不可达 era 分支、重复
  `LocalDir::read_text`）；`tests/saf_protocol.rs`（P3 起含 `create_file`/`create_dir`/`rename`/`delete`
  与 `already_exists`/路径校验协议测试）、`tests/files_provider.rs`（P3 评审新增：`LocalDir` 语义边界、
  共享路径/名称规则、并发重命名不覆盖）、`src/files.rs` 单元测试（P3 评审新增：确定性原子写/rename
  外部竞态钩子）、`tests/session_protocol.rs`（含 P3 评审新增 `EditingSession::close` 清理）、主题
  token/对比度与审计套件是明确记录的**补充性**检查，规格中的功能测试接缝仍是 headless 应用接缝；
  补充测试亦直接测 `images` 解码与 `SafProvider` 协议（SAF 桥真机行为仍只做手动验收）。

## 7. 已知偏离与理由（F12 / F15 / 标准 #14）

- **F12 虚拟化列表组件**：库页使用 Rune `virtual_rows`（含 overscan）自定义分组卡片行，而非
  字面 `Tree`/`FileTree`。这是 ticket 02 已接受的虚拟化列表方案：设计 C 的库是「文件夹分组 + 卡片 +
  当前勾选 + 空组/错误行」而非可展开树；3000 文件虚拟化测试与有界元素树（< 600）继续通过。
  若未来需要可折叠树形浏览再评估 `Tree`/`FileTree`。
- **F15 宿主环境覆盖**：`AMARKDOWN_ROOT` / `AMARKDOWN_OPEN` 仅用于宿主/headless 测试与 CLI 快照，
  Android 目标忽略 `AMARKDOWN_OPEN`，生产 Android 始终库优先启动（`State::default` 受限编译）。
- **F15 测试专用开关**：`LocalDir::set_writable` 是测试支持接口（root 下 chmod 无法模拟只读），
  生产流程不调用；注释明确标注。
- **F15 图片输入上限**：Android 相册选择器读取保留 32 MiB 输入上限（`ImageBridge.MAX_PICK_BYTES`
  / `wire::MAX_ANDROID_INPUT_BYTES`），超限有独立 `too_large` 状态与文案；重编码输出上限仍为
  2,000,000 字节 JPEG。该上限在 README、wire 协议与手动清单中记录。
- **标准 #14 Divergent Change**：`State` 仍是应用协调器（屏幕路由、生命周期、斜杠面板与图片
  效果应用）；已抽取库切片为 `src/library_session.rs` 的 `LibrarySession`（拥有 `NotesRoot`、
  已加载 listing 与扁平 rows、滚动偏移、打开失败横幅与文件夹 gate 错误；`pick_folder` /
  `sync_folder` / `reload` / `notice_failure` / `open_failed` 返回 `LibraryOutcome { changed,
  entered_library }` 供 `State` 应用屏幕切换，并经 `FileProvider` 转发读写，`EditingSession`
  直接接收 `&s.library`）；编辑/自动保存切片为 `src/session.rs` 的 `EditingSession`
  （拥有打开文档、源码缓冲与自动保存状态，经 `FileProvider` 读写，不接触 `Tx`/唤醒/焦点），
  块解析/块视图状态切片为 `src/blocks.rs` 的 `BlockView`（拥有解析块、每块选中 tab/折叠
  展开状态、最近同步源码与块种类序列；`sync` 对相同源码幂等，种类序列变化时清空每块视图
  状态），以及图片操作切片为 `src/image_session.rs` 的 `ImageSession`（拥有选择器 seam、
  异步平台选择器等待状态、后台最新优先的 JPEG 重编码作业与错误文案，经 `ImageEffect` 由
  `State` 应用插入/面板焦点/重绘；不接触 `Tx`/`Screen`/`Document`/`EditingSession`）。
  主题令牌切片为 `src/theme.rs` 的 `StudyTheme`（按系统明暗一次解析 palette、surface/editor
  `Kit`、`MarkdownStyle` 与暗色语法主题；预览、编辑器、库页与斜杠面板共享同一实例，不再各自
  重建 Kit 或逐代码块重建语法主题）。`State` 只保留应用级编排与副作用。更早还抽取了 `wire`
  模块、库头部/状态面板、palette 元数据表；仍推迟的架构项为库页虚拟化列表改用字面
  `Tree`/`FileTree`（见上方 F12）与 `State` 路由/生命周期控制的完整控制器拆分，以避免在 v1
  收尾引入大范围重构。

## 8. 评审修复后的复验（本环境）

- `cargo test --offline`：**130 个测试全部通过**（详见最终提交报告；含新增 F1/F3/F4/F5/F9/F10/F11/
  标准 #6 测试与异步图片等待逻辑）。
- `cargo fmt --check`、`cargo clippy --offline --all-targets -- -D warnings`：通过。
- `cargo check --target aarch64-linux-android --offline`：通过。
- Kotlin 类型检查（Gradle 内嵌 `kotlin-compiler-embeddable-2.0.21.jar` + `android-34/android.jar`）：
  通过（`Wire.kt`、`SafBridge.kt`、`ImageBridge.kt`、`MainActivity.kt`）。
- 主题快照基线已重新生成并提交；无 `AMARKDOWN_REGEN_SNAPSHOTS` 时逐字节比对通过。
- **CI**：`.github/workflows/ci.yml` 已加入（Rust 1.99.1 上跑 `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test --locked`），但本环境未运行 GitHub Actions workflow。
- **真机仍未验证**：真实 SAF Provider（列目录/读取/写交换及 OEM 列缺失）、持久化授权跨重启、
  权限撤销、系统相册选择器、剪贴板图片粘贴、软键盘/IME、系统 `uiMode` 运行时切换、返回手势、
  退后台 flush 时机、APK 打包（本机无 `rune` CLI / build-tools 35 / 设备）。

## 9. 环境归档（retro 改进）

- 经核实的 Rune 框架事实与探针示例归档到 `docs/research/`（原先只在 `/tmp`）；设计阶段关于
  “Rune 无 Markdown 组件/无钩子则预分块”的假设已被实现修正，见 `docs/research/README.md`。
- 本地一键校验：`bash scripts/check.sh`（按 worktree 派生 `/tmp/opencode` target，跑 fmt + clippy +
  offline tests）。本环境的 `/mnt/sdcard` 是 noexec。
- Android 就绪检查：`bash scripts/android-doctor.sh`；构建前提与 **APK 签名用 NP Manager**
  （`np_sign_apk`，MCP 端点 `http://127.0.0.1:8787/mcp`）的记录见 `docs/android-build.md`。
- 评审判断类标准与 issue tracker 约定已按 AI 规则审计精简；当前见 `AGENTS.md` 与
  `scripts/check-issues.py`（原 `CODING_STANDARDS.md`/`docs/agents/` 已删除）。

## 10. P1 阅读与导航收尾审计（大纲/TOC、查找替换、文档统计）

- **全量测试**：`cargo test --offline` 共 **173 个测试**全部通过（P0 基线 148 + P1 新增 25：
  `headless_outline.rs` 6、`headless_find.rs` 9、`headless_stats.rs` 2、`headless_a11y.rs` 新增 2、
  `tests/session_protocol.rs` 4、`src/outline.rs` 单元测试 2）。功能验收全部走 headless 应用
  接缝，只断言 observable 行为（role / 无障碍名称 / 可见文本 / 几何 / 焦点 / 文件字节），
  不再断言内部元素 key、私有编辑器状态或按 key 查主题色；驱动选区与光标使用真实键盘输入
  （`tests/common/mod.rs` 共享 `tap_key` / `tap_button` / `click_role_nth` / `select_all` /
  `press_repeat` / `open_edit` / `launch_in_viewport` 等用户输入辅助）。
- **补充协议/单元测试（CODING_STANDARDS 允许并列）**：
  - `tests/session_protocol.rs`：直接验证 `EditingSession` 窄接口协议（`set_caret` /
    `select_range` 向 UTF-8 字符边界向下钳制并限制到源码长度；`replace_range` 对越界/逆序/
    非字符边界 no-op；`replace_ranges` 对空批次/乱序/重叠/非边界/越界批次整批 no-op 且不启动
    自动保存；合法批次单趟替换、光标落最后替换末尾、防抖后落盘；P2 补充 `apply_format_edit`
    对越界/逆序/非字符边界格式范围整次 no-op 且不启动自动保存、合法格式编辑将 selection 在结果
    源码中向下钳制到字符边界并防抖落盘）。headless seam 只暴露合法用户编辑路径，无法构造
    非字符边界/乱序批次，故按标准列此补充协议测试。
  - `src/outline.rs` 单元测试：验证稳定标题锚点键在插入无关标题时保持不变、重复标题键相异、
    哈希碰撞经同哈希出现序号区分；以及行内纯文本清理对字面 `_`/`*`、强调、链接/引用/自动链接、
    图片 alt、转义、行内代码的边界（用户路径由 `headless_outline.rs` 验收）。
- **大纲与 `[TOC]`（`tests/headless_outline.rs`）**：ATX + Setext 顶层提取；行内纯文本清理只移除
  合法成对强调/加粗定界（保留 `foo_bar_baz`、`2 * 3` 字面 `_`/`*`）、剥反引号、`[text](url)` /
  `[text][ref]` / `[text][]` / 已定义快捷引用 / 图片 alt / URI 与邮箱自动链接取可见文本、处理转义；
  4 空格缩进代码、HTML 注释、引用、列表、tabs/fold/增强代码块（含标签标题/折叠摘要）排除；
  链接引用定义段落即使后跟 `---` 也不成为 Setext 标题；trim 后独立 `[TOC]` 识别、行内/引用/
  列表/代码/自定义块内保持字面；标题锚点键由清理后标题文本哈希 + 同哈希序号派生并在
  `Markdown::block_keys` 中按源码偏移绑定；大纲浮层标题顺序、级别缩进与字体层级、打开/关闭
  （Esc、关闭按钮、遮罩）、焦点归还、无标题空态、长列表滚动、预览 `scroll_into_view`（含重复
  标题按源顺序点击正确标题）与编辑光标定位 + 源码编辑器聚焦（实际键入验证偏移）；`[TOC]`
  按标题级别真正嵌套 `list`/`listitem` 树（跳级挂最近更浅标题、无空条目）、多个块、无标题零高度
  空块、编辑源码字面保留、插入新标题后既有条目跳转仍正确；`[TOC]` 作为 Setext 标题文字时是标题。
- **查找替换（`tests/headless_find.rs`）**：空查询隐藏状态并禁用操作；自动聚焦、`role=search`、
  控制位于顶栏与源码卡之间；状态 `当前/总数` 与「无匹配」；Enter/Shift+Enter 与按钮循环
  上一个/下一个，零匹配步进 no-op 不编辑也不启动自动保存；`Aa` 严格字面大小写模式；默认
  大小写不敏感匹配使用 Rune kit `search::Fold`（`Straße` 查 `STRASSE`、`İstanbul` 查 `i`、
  希腊 final sigma 变体、`Café`/`Łódź` 重音与大小写、中文精确）；字面量元字符、无全词限制、
  非重叠；单行键盘选区预填查询、多行选区保留旧查询；替换当前光标落替换末尾（实际键入验证）、
  自动保存；全部替换含大小写变体、防抖落盘；只读目标写失败保留草稿/「保存失败」/重试，返回与
  预览返回被阻止而预览切换保留草稿与失败状态；切预览保留查询/替换/大小写，返回库/换笔记
  `reset`；预览无查找入口；长文档在 390×844 与 360×640 下打开/关闭查找面板时顶栏、面板、
  卡片与编辑器几何均在视口内且编辑器不越过卡片裁剪（自动增高最小行数随可用高度下调）。
- **文档统计（`tests/headless_stats.rs`）**：混合中英文/数字/标点/下划线分词（CJK 逐字、
  ASCII 连串计 1、符号与标记计 0）、含/不含空白字符数、空文档全 0、仅空白行分段、相邻非空行合段；
  预览元信息精确断言 `路径 · 大小 · strings::word_count(N)`；大纲浮层四项统计以可见标签/数值与
  `stat_entry` 无障碍组合名断言且位于标题列表上方；输入与全部替换后实时重算，替换结果自动保存后
  回预览元信息同步。
- **文案与无障碍**：所有 P1 界面文案仅位于 `src/strings.rs`（`tests/zh_cn_strings_audit.rs`
  通过；新增 `strings::EDIT_CARD` 区域名）；`tests/headless_a11y.rs` 在明/暗两套主题覆盖大纲浮层、
  `[TOC]` 嵌套列表、统计摘要、查找面板（空查询/匹配/切换大小写/无匹配/关闭）均通过
  `assert_a11y_clean`；审计循环对 `inert` 与 `disabled` 元素仍校验 role/名称，仅跳过可聚焦要求。
- **离线**：未新增依赖、权限或网络调用；`tests/offline_audit.rs` 保持通过（`src/` 无网络 URL/API）。
- **主题快照**：未重新生成任何 PNG；评审修复后 8 张基线仍与 `aaed3a8` 逐字节一致
  （`headless_theme` 快照回归 + 198 个文字区域 / 64 个边框区域对比度审计全部通过；`light/dark-library`
  亦保持逐字节不变）。P1 最初有意重新生成的 6 张基线见 `tests/snapshots/theme/README.md`。
- **文档同步**：`GLOSSARY.md` 增补 **Table of contents block** / **Find session** /
  **Document statistics** 及 *Avoid* 行；`docs/amarkdown-design.md`、`README.md`、
  `docs/amarkdown-upstream-alignment.md` 与 `.scratch/amarkdown/spec.md`（含验收条目 55 的控件清单）
  更新为当前大纲/嵌套 TOC/查找会话（Rune kit `Fold`）/统计术语与行为。

## 11. P2 写作工具收尾审计（选择格式工具栏、扩展斜杠面板、预览阅读模式）

- **全量测试**：`cargo test --offline` 共 **203 个测试**全部通过（P1 基线 173 + P2 新增 30：
  `tests/headless_format.rs` 13、`tests/headless_reading.rs` 6、`tests/headless_palette.rs` 新增 2
  并把原四命令测试更新为 12 项两组、`tests/headless_a11y.rs` 新增 1、`tests/headless_theme.rs`
  新增 1、`tests/session_protocol.rs` 新增 2、`src/format.rs` 单元测试 5；`headless_image_embed.rs`
  中面板按钮计数随有意扩展更新为 12）。功能验收全部走单一 headless 应用接缝，只断言可观察行为
  （role / 无障碍名称 / 可见文本 / 几何 / 焦点 / 实际键入后的编辑器文本 / 文件字节 / PNG）；
  P2 新测试不使用内部元素 key、不读写私有编辑器状态，选区由真实键盘 `KeyEvent` + `Mods` 辅助驱动
  （`tests/common/mod.rs` 新增共享触摸滑动 `swipe` 用于横向/纵向滚动）。阅读模式重置与进入时关闭
  大纲浮层因阅读态隐藏了返回/编辑/大纲控件，无法从可见 UI 触发，故在独立场景内用最小公开 `State`
  转换调用覆盖并在测试注释说明，其余断言只观察 chrome/文本/文件字节。
- **补充协议/单元测试（CODING_STANDARDS 允许并列）**：
  - `tests/session_protocol.rs` 新增 `apply_format_edit` 对越界/逆序/非字符边界格式编辑范围整次
    no-op 且不启动自动保存，以及合法格式编辑把 selection 在结果源码中向下钳制到 UTF-8 字符边界并
    防抖落盘；headless seam 无法构造非法字节范围格式编辑，故按标准列此补充协议测试。
  - `src/format.rs` 单元测试验证 `apply` 对 UTF-8 字符边界内/越界/逆序选区向下钳制、块操作保留
    行首缩进与 CRLF、混合选区跳过空行，以及相邻/错配/三连 `*` 标记成对判定；用户路径由
    `headless_format.rs` 验收。
- **格式工具栏（`tests/headless_format.rs`）**：编辑页顶栏下常驻 `role=toolbar`「格式工具栏」，11 个
  动作依序为加粗/斜体/删除线/行内代码/行内公式/链接/标题/引用块/项目符号/编号列表/待办列表，均断言
  role=button、label/accessible_name/help 来自 strings、可聚焦、≥36pt，390×844 与 360×640 下几何在
  视口内、按钮纵向位于工具栏高度内且与顶栏/查找面板/卡片无重叠；末端动作初始被横向裁剪，真实触摸横滑
  后完整可见并可点击；空选区逐个动作验证插入标记对/块前缀 + 光标位置（动作后键入字符验证）与防抖
  落盘字节；链接空/选区分别生成 `[链接](url)` 与 `[word](url)` 并验证键入替换选中的 `url` 占位符；
  选区包裹保留内层文本选中（键入验证）、Bold/Italic/Strikethrough/InlineCode/InlineMath 自身包裹与
  紧邻两侧标记 toggle off、相邻标记 `*a*b*` 选 `a` → `ab*` 与 `**foo**bar**` 选 `foo` → `foobar**`
  显式断言、`***word***` 与错配 `**foo**` 加斜体/加粗层语义；块操作单/多行、单个行内局部选区、
  有序编号、所有前缀在行首缩进后插入并保留缩进、尾随空行排除、混合选区空行跳过、CRLF 行尾保留与
  第二次点击 toggle off、空行/行首/行尾光标位移；保存失败（只读 LocalDir）保留编辑器草稿与现有文件
  字节、显示「保存失败」、恢复后可重试写入；键盘聚焦 Return 激活、动作后焦点回编辑器、Ctrl/Cmd+Z
  撤销恢复源码。
- **扩展斜杠面板（`tests/headless_palette.rs`）**：顶部标题下「上游块」四项 + `role=separator` 细分隔线
  +「标准 Markdown」八项，两分组标题为 `role=heading` level 2 且有可访问名称，固定顺序、每组图标方块/
  名称墨色/右侧等宽真实 Markdown 语法提示（`tabs`/`fold`/`rust`/`image`、`- `/`1. `/`- [ ] `/`> `/
  `| --- |`/`---`/`$$`/`mermaid`）、按钮总数 12 无搜索框、无障碍名称/帮助/分组文本齐全；360×640 下
  气泡保持 248pt 宽度与视口内，底部命令初始在滚动视口外，真实触摸纵滑后逐项显现并点击，8 个新命令
  逐项验证插入模板原文（无序/有序/任务/引用/2×2 表格/`---`/`$$` 数学块/Mermaid `graph TD`）到编辑器
  文本、防抖后文件字节、保存状态与焦点回编辑器；300pt 软键盘下面板保持在键盘上方且可滚动选择底部
  Mermaid；Return 键盘激活表格命令；原有四项命令、插入替换选区、无可用光标回退追加与损坏图片错误
  流程测试保持通过；headless CLI 元素树/PNG 测试更新为按 role/label/text/path 断言 12 项两组、heading/
  separator、真实语法提示与主题色（仅 CLI 脚本输入仍用两次 key tap），不再只断言旧四项。
- **预览阅读模式（`tests/headless_reading.rs`）**：预览顶栏「阅读」圆钮与「大纲」并排且 role/名称/
  可聚焦/纸面 hairline token 正确；点击后隐藏顶栏/返回/阅读/大纲/编辑 FAB/元信息行/分类胶囊，保留
  `main` 文档滚动区与卡片内容，标题上移至收回的 chrome 空间；文档内链接文本、任务复选框与内嵌图片
  仍在树中且 `try_click` 可点击/命中，不离开阅读模式；右下角浮动「退出阅读」按钮（accent FAB、16pt/
  20pt 锚定、36pt+ 触摸目标、可见文本、可聚焦）点击、聚焦后 Return 或页面级/按钮聚焦态 Esc 均退出并
  恢复 chrome，不改源码/文件字节；进入阅读模式有意关闭已打开的大纲浮层并在测试中说明；`open_note`
  成功、`back_to_library`、`enter_edit`（及随后的「预览」）重置阅读态并保持源码字节不变；明暗两套主题
  `assert_a11y_clean` 与 token 颜色断言（从 `StudyPalette` 取值，不重复硬编码 hex）通过。
- **主题快照与对比度**：P2 落地时有意重新生成 6 张非 library 基线（`light/dark-preview`：顶栏新增
  「阅读」；`light/dark-edit-palette`：新增 11 项格式工具栏、12 项两组斜杠面板使卡片/编辑器按预算
  收缩；`light/dark-blocks`：顶栏新增「阅读」），`light/dark-library` 逐字节不变。P2 评审修复因斜杠
  面板右侧语法提示改为真实 Markdown 标记，仅重新生成 `light/dark-edit-palette` 两张，其余 6 张
  基线保持不变。**P2 当时** 8 张基线审计 **234 文字 / 86 边框区域**（原 198/64；P3/P4 重新生成后的计数见 §12/§13），全部通过；另有
  `format_toolbar_and_reading_mode_use_study_tokens_in_both_themes` 覆盖格式工具栏、阅读按钮与
  阅读模式「退出阅读」按钮在明暗两套书房 token 下的填充/边框/文字/图标颜色，全局
  `contrast_audit_meets_documented_thresholds_for_all_builtin_themes` 覆盖其前景/背景 token 对比度。
- **离线与文案**：未新增依赖、权限或网络调用；`tests/offline_audit.rs` 与
  `tests/zh_cn_strings_audit.rs` 保持通过；P2 新文案全部在 `src/strings.rs`，由
  `ui_rendering_sources_do_not_pass_literal_text_to_widgets` 扫描确认视图源码只传 `strings::*`
  或动态表达式。
- **文档同步**：`GLOSSARY.md` 增补 **Reading mode** 并记录进入时关闭大纲浮层且不改文档；
  `docs/amarkdown-design.md`、`docs/amarkdown-upstream-alignment.md`、`.scratch/amarkdown/spec.md`、
  `README.md` 与 `tests/snapshots/theme/README.md` 更新为 P2 已实现行为（12 项两组真实语法提示、
  格式工具栏、阅读模式及大纲浮层收拢）、补充测试列表与快照审计计数。

## 12. P3 文件管理收尾审计（递归文件夹树、库内搜索、新建/重命名/删除）

- **全量测试**：`cargo test --offline` 共 **255 个测试**全部通过（P3 基线 232 + P3 评审修复新增 23：
  `tests/headless_library_search.rs` 6→9（+3）、`tests/headless_library_actions.rs` 14→20（+6）、
  `tests/files_provider.rs` 新增 8、`src/files.rs` 单元测试新增 5、`tests/session_protocol.rs` 6→7（+1）；
  `tests/headless_library_tree.rs` 6 项不变；`tests/headless_a11y.rs` 的 P3 新增 1 项、
  `tests/headless_theme.rs` 的 P3 新增 1 项与 `tests/saf_protocol.rs` 的 P3 新增 1 项数量不变；既有
  `tests/headless_library.rs` 11 项保留并仅更新根目录组 key）。功能验收全部走单一 headless 应用接缝，
  **只断言可观察行为**：role / 无障碍名称 / 可见文本 / 几何 / 焦点 / 真实键盘输入（含共享
  `replace_text_input` / `press_escape` / `tap_scrim` / `assert_rect_inside_viewport` / `has_role_name`
  辅助）/ 实际写入磁盘的字节与目录存在性 / PNG。P3 新增测试**不使用内部元素 key**、不读写私有状态、
  不直接修改编辑器；P3 新增颜色断言从 `StudyPalette`/`StudyTheme` 派生，未硬编码主题 hex（历史测试中的
  既有 key/hex 样式断言不属于 P3 新增测试）；zh-CN 文案全部位于 `src/strings.rs`（`tests/zh_cn_strings_audit.rs`
  通过）。
- **补充协议 / provider / 单元测试（CODING_STANDARDS 允许并列，明确列出）**：
  - `tests/saf_protocol.rs`：P3 扩展 `SafTransport` fake 使宿主可验证 `SafProvider` 的
    `create_file`/`create_dir`/`rename`/`delete` 协议调用与返回值、`already_exists` 及
    `not_found`/`revoked`/`unwritable`/`invalid_name` 错误映射、所有新方法对越界/空/`..`/`.`/`//` 路径的
    前置拒绝（非法路径不跨桥）；真实 SAF/JNI `createDocument`/`renameDocument`/`deleteDocument`
    与递归删除仍只做真机手动验收（`docs/android-saf-manual-verification.md` 第 9 节，全部 UNVERIFIED）。
  - `tests/files_provider.rs`：补充 provider 边界契约（headless UI 难以确定性构造）——`LocalDir`
    `create_file`/`create_dir` 缺失父级/已存在/不可写、`delete` 缺失、`rename` 缺失源/已有目标保留双方、
    共享 `valid_relative_path` 规则与 `SafProvider` 不跨桥拒绝、并发线程重命名与外部 `create_new`
    竞态永不覆盖/丢失源、`validate_name` 控制字符拒绝与 trim、`same_name` Unicode `Fold` 双向比较、
    `child_under`/`is_same_or_within` `/` 边界。
  - `src/files.rs` 单元测试（5 项）：通过私有确定性钩子在预检与原子调用之间制造外部竞态，证明
    `renameat2(RENAME_NOREPLACE)` 不覆盖外部新建文件/目录目标且源保留、`write` 对已删除目标返回 `NotFound`
    不复活并清理临时文件、对外部替换目标回滚恢复且返回 `Unwritable`、正常原子替换与目录/缺失错误。
  - `tests/session_protocol.rs`：P1 起直接验证 `EditingSession` 窄接口协议；本轮新增 `close` 清理文档/
    源码/编辑器/自动保存状态且不触碰磁盘。
- **递归文件夹树（`tests/headless_library_tree.rs`）**：顶级文件夹默认展开并显示直接计数、更深层默认
  收起且首次展开才同步显示嵌套笔记与计数、再次收起隐藏；嵌套文件夹行/笔记卡相对顶级缩进 16pt；
  隐藏条目与非 `.md` 跳过；空文件夹显示「这个文件夹还没有笔记」且零直接计数正确，仅有子文件夹但无直接
  笔记的文件夹不显示空提示；子目录加载失败显示 `role=alert` 行（独立 `folder-error-*` key）与「重试」，
  修复后重试恢复并显示笔记与计数；当前文件卡片主色边框 + 勾选标记在预览返回后仍跟随；1500 篇嵌套笔记
  的深层展开/深滚保持元素树有界且早/远行挂载卸载正确。测试只通过角色/名称/可见文本与元素几何断言，
  不引用内部 key。
- **库内搜索（`tests/headless_library_search.rs`）**：搜索框位于路径行下方、可聚焦、标签/占位
  「搜索笔记」；非空出现「清除搜索」；实时按文件名与含 `/` 相对路径过滤（`日本`、`旅行/日本`、
  `旅行/日本/京都` 命中嵌套目录笔记、`STRASSE` 命中 `Straße.md`、`cafe` 命中 `CAFÉ.md`、中文精确）；
  结果卡按根相对路径排序、元信息含相对文件夹路径；`role=status`「N 个匹配」/「没有匹配的笔记」；空白
  查询与清除恢复树及先前折叠状态；递归加载未展开的深层目录并缓存；单目录加载错误不阻断兄弟目录匹配、
  重试后恢复并可被搜索；查询与结果在打开笔记并返回后保留且当前标记可见；文件夹授权撤销切到 gate 并
  隐藏搜索框/清理结果，重新授权后查询清空、完整树恢复；隐藏搜索层在预览/编辑/gate 不出现、不可聚焦
  不吞键入，且预览/编辑期间查询保留；1500 个匹配的结果列表滚动保持有界元素树与可读 `main`；390×844
  与 360×640（含 240pt 键盘 inset）搜索框/清除钮/状态/结果卡均在视口内。
- **操作、对话框与当前文档（`tests/headless_library_actions.rs`）**：顶栏「新建」菜单新建笔记（默认
  `未命名笔记`，0 字节 `.md`，确认后进入编辑并聚焦 `source-editor`、键入字符后防抖落盘）与新建文件夹；
  默认唯一名跳过已有名称（`未命名笔记 2`/`3`、`新建文件夹 2`）、trim、显式 `.MD` 不重复追加；文件夹行
  菜单「在此新建笔记/文件夹」并展开父级显示新条目；根目录组 `操作：根目录` 菜单仅「在此新建笔记/文件夹」
  （无重命名/删除）并在根创建，真实文件夹 `根目录` 使用 `操作：根目录（文件夹）` 且拥有完整菜单；表单
  校验空与 `/`、`\`、`.`、`..`、前导 `.` 保持对话框打开且磁盘无写入（键盘输入会过滤控制字符，
  通过 `rt.paste("坏\u{0001}名字")` 注入控制字符后仍以「名称无效」拒绝并保持对话框打开、磁盘无写入；
  `validate_name` 同时由 `tests/files_provider.rs` 单元测试覆盖 trim 与各类控制字符）；`Straße`/`STRASSE` Unicode `Fold` 内存冲突与外部磁盘
  冲突（provider `AlreadyExists`，含外部新建目标后的笔记/文件夹重命名）分别显示「同名文件已存在」与
  「同名文件夹已存在」行内 alert 且不覆盖、对话框保持打开；只读 `LocalDir` 下新建/重命名/删除失败保留
  对话框、树、磁盘，权限丢失切回失效 gate；笔记/文件夹重命名、同名校验、同名无变化关闭；删除笔记与
  递归删除文件夹的确认/取消/Esc/遮罩/聚焦「删除」按钮键盘 Return、正文指名与不可撤销警告；重命名当前
  笔记与祖先文件夹后当前标记与预览路径同步、删除当前笔记/祖先文件夹清除标记与旧文档派生的块折叠/标签/
  查找/大纲/统计/阅读状态（下一同形态文档不继承旧折叠展开与标签选择）、无关改动不影响当前文档、删除
  当前后打开别的笔记正常；搜索中重命名/删除即时刷新结果与树；菜单/表单 Esc、取消、遮罩关闭并归还焦点
  （顶栏与行操作触发点）；390×844 与 360×640 下顶栏控件、长删除确认框与表单/按钮在视口内，并额外在
  键盘 inset 300pt/240pt 下断言搜索框、删除确认框及按钮、新建表单输入/按钮均位于视口减去键盘区域内。
- **无障碍与主题**：`tests/headless_a11y.rs` 新增 P3 树/搜索/顶栏与行菜单/表单与校验/删除确认在明暗
  两套主题通过 `assert_a11y_clean`；空文件夹与文件夹错误/重试行由既有
  `library_empty_large_error_and_gate_states_pass_accessibility_audit` 覆盖，其文件夹错误行断言已改为
  `role=alert` + 无障碍名称（不引用内部 key）；`tests/headless_theme.rs` 新增
  `library_p3_controls_search_menus_and_dialogs_use_study_tokens_in_both_themes` 覆盖「新建」、搜索栏/
  清除钮、展开/操作钮、搜索状态、菜单选项、表单输入/按钮、校验 alert、删除确认与警告文字的明暗书房
  token，并从 `StudyPalette` 取色；P3 修改到的既有暗色文件库断言也改为按角色/路径查询搜索框与
  `StudyPalette::dark()` token，不新增内部 key 或硬编码 hex；`tests/headless_library.rs` 库无障碍断言
  更新为「新建」/收起文件夹/操作按钮与搜索框。
- **主题快照与对比度**：P3 有意仅重新生成 `tests/snapshots/theme/light-library.png` /
  `dark-library.png`（主色「新建」按钮、路径行下搜索栏、文件夹展开/操作钮/计数与默认展开的 `旅行/`
  嵌套夹具），其余 6 张基线保持逐字节不变；P3 评审修复未改变任何视觉（搜索层几何改为共享常量但数值
  等价、对话框增加键盘 inset 留白仅影响键盘弹出时），8 张基线仍逐字节一致，**P3 当时**共审计 **234 个文字
  区域**（27+37+33+20 每主题 ×2）、**110 个边框区域**（24+9+14+8 每主题 ×2），全部通过；library 边框
  区域由 12 增至 24（每主题）以覆盖新搜索栏与文件夹/行操作圆钮（P4 重新生成后的边框计数见 §13）。
- **离线与 Android**：新增直接依赖 `libc`（已在离线 `Cargo.lock` 中，由 Rune 传递依赖并缓存；仅用于
  `renameat2` syscall 封装，无网络/遥测/权限/Android 类型）；`tests/offline_audit.rs` 更新允许的直接依赖
  列表并通过。`src/wire.rs`、`Wire.kt`、`SafBridge.kt`、`src/android.rs` 与
  `docs/android-wire-protocol.md` 同步（新增 `already_exists` 与 `createFile`/`createDir`/`rename`/`delete`，
  并修正缓存失效、自动改名校验、递归删除诚实报错、跨父目录 `invalid_name` 与清理尽力而为语义）；
  `src/android.rs` 抽取 `(String, byte[])` JNI helper 修复本地引用泄漏；Kotlin 类型检查通过，
  `cargo check --target aarch64-linux-android --offline` 通过；真机 SAF 文件管理流程全部未验证。
- **评审修复（正确性/清洁度）**：`LocalDir` 原子不覆盖重命名与原子不复活/不覆盖外部替换写入（含确定性
  竞态测试）；`SafBridge` 清缓存/失效/自动改名清理/恢复、同父重命名契约与删除诚实性；共享路径规则与
  `Fold` 同名规则；虚拟根组与真实 `根目录` 文件夹 key/无障碍名分离、`folder-error-*` key 分离；移除
  死代码（`SearchNote`、`LibraryEffect.changed`、`total_files/recount`、重复字符串常量）与重复的
  `Folder::find`/加载/对话框校验/路径前缀/JNI/测试 backend 样板；拆分 `FormKind`/`ConfirmKind`；搜索层
  布局常量与四根共享挂载 helper；对话框键盘 inset 留白。同步更新 `README.md`、`GLOSSARY.md`、
  `docs/amarkdown-design.md`、`docs/amarkdown-upstream-alignment.md`、
  `docs/android-wire-protocol.md`、`docs/android-saf-manual-verification.md`、`.scratch/amarkdown/spec.md`、
  `tests/snapshots/theme/README.md`；未写 ADR、未改历史 ticket。`tests/headless_math.rs` 的 worker warm-up
  是既有独立测试稳定性变更（commit `9d214f6`），与 P3 功能无关，继续保留。

## 13. P4 设置与分享收尾审计（外观模式、文档字体、代码块换行、复制/分享）

- **全量测试**：`cargo test --offline` 共 **285 个测试**全部通过（P3 255 + P4 共新增 30：`tests/headless_settings.rs` 12、`tests/headless_document_actions.rs` 10、`tests/settings_protocol.rs` 5、`tests/headless_a11y.rs` +1、`tests/headless_library.rs` +1、`tests/headless_theme.rs` +1；其中 P4 评审修复新增 `headless_settings.rs` 3 项与 `headless_document_actions.rs` 2 项）。P4 功能验收经单一 headless 应用接缝，只断言可观察行为：role / 无障碍名称与 checked 状态 / 可见文本 / 几何 / 焦点 / 真实键盘激活 / 真实剪贴板内容读回校验 / 磁盘字节 / PNG；新增测试不使用内部元素 key、不读写私有状态、不直接修改编辑器；颜色断言全部从 `StudyPalette` / `StudyTheme` 派生，无硬编码主题 hex；zh-CN 文案全部在 `src/strings.rs`（`tests/zh_cn_strings_audit.rs` 通过）。
- **设置与外观（`tests/headless_settings.rs` 12 项）**：齿轮打开设置面板（标题/分区 heading、六项 radio 可聚焦、switch 可聚焦、默认勾选 跟随系统/标准/开）、Esc/遮罩/关闭按钮关闭并归还焦点、键盘聚焦齿轮 Return 打开与聚焦 radio Return 选择；隐藏齿轮在预览/编辑及屏幕过渡中不进入角色/无障碍树、不可聚焦，点击其原矩形不打开设置且不离开当前屏幕；首次引导与授权失效 gate 显示右对齐齿轮并可打开设置/主题入口（`settings_gear_stays_hidden_off_library_and_is_available_on_the_folder_gate` 与 `headless_theme_picker.rs::first_run_folder_gate_exposes_settings_and_theme_picker`）；外观强制浅色/深色覆盖相反的系统明暗并在设置面板、库/预览/编辑表面即时将整屏 `group` 画布填充断言为 `StudyPalette::{light,dark}().canvas`（`appearance_radios_force_light_and_dark_immediately_and_theme_the_dialog` 与 `forced_appearance_overrides_system_on_preview_edit_outline_palette_and_notices`），同时验证设置面板标题/面板、大纲/斜杠面板、复制状态与分享失败提示，切回跟随系统后实时跟随 `set_system_dark`；文档字体标准/大/特大缩放预览正文/标题/列表/引用/表格/内置代码/增强代码块标题/语言标签/代码行与展开/收起切换标签/tabs 胶囊与正文/fold 摘要与正文/TOC 行/源码编辑器文字与行高，并在三个档位断言 UI chrome 固定（库标题 26/32、编辑文档名 13/18、提示 11.5）而行内/块级原生数学渲染位图与段落布局随特大档放大（先以未断言的 `$$q$$` 预热数学工作线程，同 `tests/headless_math.rs` 的既有稳定性做法）；增强代码块 `max-lines` 展开/收起标签在标准/特大档（390×844、360×640）按 12.5/18 缩放且切换始终位于代码卡片内（`extra_large_max_lines_toggle_scales_and_stays_inside_code_card`）；代码块换行开关验证默认开启时内置与增强代码块长行折行且无横向滚动，关闭时均单行显示、宽度超出视口但在卡片/滚动视口内且真实横向拖动滚动成功，长行卡片不越出 390 视口，设置面板切换即时重渲染并持久化；`code_wrap_only_changes_code_blocks_not_tables_quotes_or_diff` 断言换行开关只影响内置（含无语言围栏）与增强代码块，表格/引用/diff 块的宽高与相对布局在开/关两态一致且表格保持列宽约束；跨 `State` 重开同 `MemorySettings` 恢复三项、非法/缺失/空白值逐字段回退且合法兄弟保留、写失败 store 仍在内存即时生效且面板可正常关闭不崩溃；390×844 与 360×640 下含软键盘 inset 设置面板可滚动达全部控件并激活，三档字体编辑页长文档（120 段）叠加格式工具栏与查找面板在键盘 inset 下顶栏/工具栏/查找面板/编辑器卡片与 textbox wrapper 均在可见视口内且顺序不重叠。
- **复制/分享（`tests/headless_document_actions.rs` 10 项）**：预览顶栏按钮顺序 `返回/阅读/大纲/分享`、编辑顶栏 `返回/查找/大纲/分享`，分享按钮可聚焦/帮助文案；分享面板标题 heading、文件名、三操作按钮可聚焦；取消/Esc/遮罩关闭并归还焦点到分享按钮、键盘聚焦取消 Return 关闭；编辑页输入未保存文字后复制，真实剪贴板内容读回等于最新内存源码（含未保存编辑）且磁盘仍为旧内容、随后正常防抖保存只写一次；复制成功显示 `role=status`「已复制 Markdown」约 2 秒自动消失，重复复制重置计时（第一次到期时间后仍显示），切预览/编辑或返回库清除提示；真实剪贴板 `fail_writes` 后复制显示 `role=alert`「无法复制 Markdown」约 2 秒且磁盘不变；注入 `FakeSharer` 在编辑页记录 `(文件名, 最新未保存源码)` 且成功不发额外提示、预览页（已保存）再次记录同一模型且不改变磁盘；`Unavailable`/`Failed` 与宿主默认 `UnavailableSharer` 均关闭面板并显示 `role=alert`「无法打开系统分享」2 秒后消失；无打开文档时命令无面板/无剪贴板/无 sharer 调用/文件不变；390×844 与 360×640 长文件名下预览/编辑顶栏按钮、分享面板与按钮均在视口内，编辑文档名截断且不压住「查找」按钮。提示位置与阅读模式行为由 `notice_is_bottom_toast_clear_of_actions_and_card_and_clears_in_reading` 验证：预览/编辑普通模式的提示固定为左下角底部 toast（距底部 20pt、位于安全区/键盘 inset 之上，宽度不超过可用宽度一半），不遮挡编辑 FAB/斜杠钮/预览 FAB、不覆盖预览卡片或编辑器卡片/输入区，出现前后 main/卡片几何不变；键盘 240pt inset 下同样位于键盘上方且避开卡片/按钮；进入阅读模式清除提示（依赖 `enter_reading_mode` 清空并在阅读态不渲染，退出不恢复），切换文档不显示旧提示。`notice_with_find_keyboard_and_extra_large_layout_fits_360x640` 覆盖此前缺测的组合场景（特大字号 + 查找面板打开 + 240pt 键盘 inset + 360×640 + 复制提示）：顶栏/格式工具栏/查找面板/编辑器卡片/编辑器 wrapper 均在可见视口且顺序不重叠，提示可见且为不改变卡片/编辑器几何的非阻断 toast，预览/斜杠按钮不越界。测试只断言可观察行为，不引用内部 key。
- **无障碍与主题审计**：`tests/headless_a11y.rs` 新增 `settings_share_sheets_and_notices_pass_accessibility_audit_in_both_themes`，覆盖设置 dialog、跨屏隐藏齿轮、预览/编辑分享、分享 dialog、复制状态与分享失败提示在明暗两套 `assert_a11y_clean`（预览/编辑隐藏齿轮不在角色查询/无障碍树/焦点中且点击无作用、gate 齿轮可见可打开设置/主题另由 `tests/headless_settings.rs::settings_gear_stays_hidden_off_library_and_is_available_on_the_folder_gate` 与 `tests/headless_theme_picker.rs::first_run_folder_gate_exposes_settings_and_theme_picker` 覆盖）；`tests/headless_theme.rs` 新增 `settings_share_and_notices_use_study_tokens_in_both_themes`（齿轮/设置 dialog/选中与未选中 radio/switch 轨道与滑块/分享按钮/分享 sheet 主次操作/状态与 alert 提示 token 均取自 `StudyPalette`）；`theme_controls_exist_only_in_the_settings_dialog` 改为按顶栏子树计数（4 个按钮）并断言齿轮仅设置面板存在、离库隐藏。`tests/headless_library.rs` 新增库顶栏齿轮与「新建」在 390×844/360×640 的尺寸/位置/不重叠/标题不拥挤/设置面板在视口内并归还焦点。`tests/headless_theme.rs::dark_preview_uses_dark_study_palette` 的代码面板断言有意收紧：不再用 `code|group` + 宽度宽松过滤，改为精确要求恰好 2 个 `role="code"`、`fill=#0a100d`、`borderColor=#17362b` 的面板分别包含 rust/diff 文本，并额外断言默认开启换行后内置 rust 代码保留透明 `role="group"` 语言包装（其内为 `role="code"` 卡片），不把 wrapper 误当代码面板。
- **补充协议 / 单元测试（CODING_STANDARDS 允许并列，明确列出）**：`tests/settings_protocol.rs`（5 项）覆盖 `AppSettings` 默认值、枚举 `as_str()/parse()` 与未知值、`effective_dark` 系统/强制规则、`FontSize` 缩放比例、`load` 缺失/非法/空白/合法混合的逐字段回退（显式断言空串与纯空白枚举值解析返回 `None`、空白存储值加载回退 `AppSettings::default()`）、`MemorySettings` 克隆共享读写、失败 store 错误类型、`settings_result_from_wire`/`share_result_from_wire` 对 `"ok"`/`"unavailable"`/`"failed"`/未知/空串的映射（与 `Wire.kt` 字面量一致）、宿主默认 `UnavailableSharer`。这些协议/映射难以经 headless UI 确定性注入真实 Android JNI/平台失败，故按标准列为补充测试，不替代 headless 功能接缝。
- **主题快照与对比度**：P4 有意重新生成全部 8 张主题基线：library 两张新增设置齿轮（纸面圆钮 + hairline 边框 + 墨色齿轮），preview/blocks/edit-palette 六张新增分享圆钮（预览/编辑顶栏）；默认标准字号保持不变，且 **`light/dark-preview` 的视觉变化不止顶栏**——`wrap_code` 默认开启使内置 rust 围栏长行采用 `wrap_anywhere` + `wrap_greedy` 与 2 列悬挂缩进（续行相对该行缩进再悬挂 2 列），代码续行缩进/折行位置相对 P3 有意变化；`light/dark-blocks` 只有 app 自绘增强代码短行，library/edit-palette 无内置代码预览，除各自顶栏控件外未变。当前 8 张基线审计 **234 个文字区域**（27+37+33+20 每主题 ×2，与 P3 相同）、**118 个边框区域**（25+10+15+9 每主题 ×2，较 P3 每主题 +4：齿轮、预览分享、编辑分享、blocks 顶栏分享），全部通过；`tests/snapshots/theme/README.md` 已记录准确原因与计数。P4 评审修复（提示改为底部 toast 且阅读模式清除、max-lines 标签随文档字号缩放、换行开关仅作用于代码块、共享布局常量、隐藏齿轮/画布/快照断言等）不改变默认基线：提示与展开/收起标签不在 8 个快照场景，换行关闭路径与默认基线无关，布局常量数值等价，因此 8 张 PNG 逐字节保持不变，计数仍为 234/118。
- **Android / 离线**：新增 `android/src/dev/amarkdown/SettingsBridge.kt`（私有 SharedPreferences `amarkdown_settings`；`@JvmStatic getSetting(key): String?` 返回已存字符串或 `null`，仅 `setSetting(key, value): String` 返回 `ok`/`unavailable`/`failed`，`commit()` 落盘）与 `ShareBridge.kt`（`ACTION_SEND` `text/plain` + `EXTRA_SUBJECT`/`EXTRA_TEXT` + `Intent.createChooser`，返回 `ok`/`unavailable`/`failed`）；`MainActivity` 生命周期与 SafBridge/ImageBridge 一同绑定/解绑；`SettingsBridge` 与 `SafBridge`/`ImageBridge`/`ShareBridge` 一样保存绑定的 Activity 引用并在 `unbind(activity)` 仅当 `activityRef === activity` 时清空（修复此前比较共享 `applicationContext` 导致旧 Activity 解绑清掉新绑定、读写失效的缺陷）；`src/wire.rs`/`Wire.kt` 新增 settings/share 字面量（`tests/settings_protocol.rs` 镜像校验）；`src/android.rs` 新增 `AndroidSettings`/`AndroidSharer` JNI 适配（复用字符串参数 JNI helper，Android-only 编译通过）；`docs/android-wire-protocol.md` 与 `docs/android-saf-manual-verification.md` 第 10 节同步。无新增权限、网络、文件或依赖；`tests/offline_audit.rs` 与 `tests/zh_cn_strings_audit.rs` 通过。Kotlin 类型检查（Gradle 自带 `kotlin-compiler-embeddable-2.0.21.jar` + Rune 宿主 Kotlin 源码 + 全部 `android/src/dev/amarkdown/*.kt` + `platforms/android-34/android.jar`）通过；真机 SharedPreferences 持久化、系统分享选择器、系统剪贴板与软键盘 inset 全部 **UNVERIFIED**。
- **实现备注与设计约束**：设置齿轮与搜索框一样挂在跨屏常驻基础层（隐藏时不可交互；授权库页与首次引导/授权失效 gate 可见，预览/编辑隐藏），避免新增库页控件在跨屏卸载时触发 Rune 预发布 `memo_reuse` 停放节点拓扑断言；齿轮/按钮位置共享 `ROUND_BUTTON_SIZE`/`LIB_HEADER_GAP` 等常量而非散落数字；`settings_row_group` 去除未用 theme 参数。代码块换行开关只作用于代码块：`Markdown` 始终 `scroll_wide(false)`（表格/引用/diff 始终保持约束宽度布局），开启时 `wrap_code(true)` 折行内置围栏代码、增强代码块折行；关闭时 `wrap_code(false)` + `code_frame` 钩子把每个内置代码卡片放入固定宽度卡片内的 `scroll_x` 视口（内容宽度按最长源码行 `rune::text::measure` 计算，卡片不撑宽），增强代码块同样在卡片内横向滚动；`code_frame` 缓存键包含字号缩放。编辑器 `TextArea` 始终换行（Rune 限制已记录）。提示采用 `document_notice` 左下方底部锚定非阻断 toast（距底部 20pt、基于 `max(bottom safe, keyboard inset)`，宽度上限为可用宽度一半，无布局占位），不覆盖卡片/编辑器输入区与右下 FAB/斜杠按钮；绝对截止时间 2.0 秒由 poll 到期清除并唤醒，重复触发重置；`enter_reading_mode` 清空提示且阅读模式不渲染，切屏/返回/切文档清除。增强代码块 `max-lines` 展开/收起文字使用 `theme.font_scale`。同步更新 `README.md`、`GLOSSARY.md`（Appearance mode / Document font size / Code block wrapping / Settings store / Share sheet）、`docs/amarkdown-design.md`、`.scratch/amarkdown/spec.md`、`docs/amarkdown-upstream-alignment.md`、`docs/android-wire-protocol.md`、`docs/android-saf-manual-verification.md`、`tests/snapshots/theme/README.md`；未写 ADR、未改历史 ticket。`tests/headless_math.rs` 的 worker warm-up 仍是既有独立测试稳定性变更（commit `9d214f6`），与 P4 无关，继续保持。

## 14. AppSurface 架构抽取（屏幕、浮层、阅读模式与提示）

- **全量测试**：`cargo test --offline` 共 **289 个测试**全部通过（P4 评审修复后 285 + 本次新增 `tests/headless_app_surface.rs` 4 项）。新增验收测试经单一 headless 应用接缝（`TempRoot`、`TestBackend`、`app_with_state`/`headless_runtime`）断言可观察的 role / 无障碍名称 / 可见文本 / 元素树渲染结果，以及公开 `AppSurface` 窄查询辅助确认 gate 清理；不使用内部元素 key 或私有状态。
- **屏幕过渡清除浮层（`palette_closes_on_preview_library_open_note_and_enter_edit_transitions`）**：编辑页打开斜杠面板后经 `show_preview`、返回库、`open_note` 切文档与重新 `enter_edit`，`插入块` dialog 均不残留或复活（修复旧实现 palette 跨 `open_note`/`back_to_library`/`enter_edit`/`show_preview` 泄漏）。
- **阅读模式关闭分享面板（`entering_reading_closes_share_sheet_and_exit_does_not_restore_it`）**：预览打开 `分享文档` 后进入阅读模式，`退出阅读` 按钮可见而分享 dialog/标题/复制操作不存在；退出阅读恢复普通顶栏且分享 sheet 不复活。
- **浮层互斥与屏幕门控（`overlays_are_mutually_exclusive_and_screen_gated`）**：库页上 outline/share/palette 命令均为 no-op（仅 settings 合法）；预览上 settings/palette 非法调用不扰动已打开 outline；outline↔share、share↔outline、palette/share/outline 两两互斥；阅读模式所有 open_* 均 no-op；close_settings/close_outline 幂等。
- **授权撤销 gate 清理 surface（`revoked_authorization_gate_clears_reading_overlays_and_notice`）**：通过 `TestBackend` 将授权改为 `Revoked` 并触发焦点同步，`无法访问「我的笔记」文件夹` gate 显示；公开查询与重新授权后可观察结果确认阅读模式、设置 dialog、分享 sheet、复制提示与编辑页 palette 均被清理且不泄漏回重新授权后的库/编辑屏（修复旧实现仅在 `entered_library` 清阅读而无视撤销时全部浮层/提示的漂移）。
- **主题基线**：本次为可逆内部状态归属重构，无视觉变更；未设置 `AMARKDOWN_REGEN_SNAPSHOTS` 的金色快照测试通过，8 张主题 PNG 与 HEAD 逐字节一致，审计区域数保持 **234 文字 / 118 边框区域**。
- **实现备注**：新增 `src/surface.rs` 的 `AppSurface`（`Screen`、互斥 overlay、阅读模式、`DocumentNotice`/`DocumentNoticeKind`/`NOTICE_SECONDS` 从 `src/app.rs`/`src/share.rs` 迁入）；`State` 只保留 `pub surface: AppSurface` 与高层编排，移除纯转发与旧公开字段/方法；`State::show_document_notice` 调 `surface.show_notice` 后仍 `tx.wake_at(deadline)`，`poll` 合并 `surface.poll_notice(t)`；视图/编辑器/库直接调用 `state.surface.*`；所有可变更 `folder_state` 的路径在非 `Ready` 时统一 `surface.show_library()`。未写 ADR、未改历史 ticket；GLOSSARY 的 App surface 术语已在基线提交 `8f89c8e`。

## 15. Study sheet 架构抽取（书房对话框与共享根层）

- **全量测试**：`cargo test --offline` 共 **290 个测试**全部通过（AppSurface 抽取后 289 + 本次新增 `tests/headless_outline.rs::outline_sheet_fits_safe_area_and_stays_above_keyboard_inset` 1 项）。
- **新增验收（`outline_sheet_fits_safe_area_and_stays_above_keyboard_inset`）**：在 390×844（无键盘 / 300pt 键盘）与 360×640（240pt 键盘）三种视口下打开大纲浮层，断言 dialog、内置关闭按钮与首个标题条目均位于可见视口（键盘 inset 之上），宽度不超过 342pt，高度不超过可用预算 `(window.1 - keyboard - 32).max(180)`；覆盖此前大纲浮层不按安全区/键盘留白、固定 480 高在窄屏或键盘弹出时溢出的缺陷。
- **统一书房对话框（`src/sheet.rs` 的 `StudySheet`）**：大纲、分享、设置与库菜单/表单/确认四处 `Dialog` 统一经 `StudySheet` 构建：共享宽度公式 `(window.0 - 48).clamp(260, 342)`、scrim `palette.ink.alpha(0.35)`、`body_padded(true)`、`click_outside(true)`、供焦触发键、容器安全区/键盘留白（`16 + top/right/left`，`16 + max(bottom, keyboard_inset)`）与高度模式（`Fit` / `Fixed` 按可用高度收缩 / `Max`）。分享/设置无内置标题栏；大纲保留标题栏 + `关闭` 按钮；库对话框保留内置标题栏且无关闭按钮（外观与重构前一致）。各对话框的关闭/Esc/遮罩回调与焦点归还原触发钮不变。
- **共享根层挂载（`sheet::app_root`）**：持久搜索框与设置齿轮基础层、`base_layers`/`root_with_base_layers` 从 `src/library.rs` 移入 `src/sheet.rs`，preview / edit / library / folder gate 四个根统一经 `app_root` 挂载基础层 + 该屏 overlay 层（斜杠 popover 仍由 editor 组装；大纲/分享/库/设置 sheet 挂在各自 closure）。
- **主题基线**：`Study sheet` 抽取在 390×844 标准视图下未改变既有对话框几何；8 张主题 PNG 逐字节保持不变，审计区域数保持 **234 文字 / 118 边框区域**；`scripts/check.sh`（fmt、clippy `-D warnings`、全部 290 项离线测试、Kotlin 类型检查 109 类）、`cargo check --target aarch64-linux-android --offline`、`git diff --check` 均通过。GLOSSARY 的 Study sheet 术语在基线提交 `f40d1cb`；未写 ADR、未改历史 ticket。

## 16. Screen frame 与固定 chrome 指标抽取

- **全量测试**：`cargo test --offline` 共 **290 个测试**全部通过（与 Study sheet 抽取后一致；本次为行为等价重构，未新增或删除测试）。全部几何验收套件原样通过，未修改任何几何断言。
- **`ScreenFrame`（`src/frame.rs`）**：统一解析每帧的窗口尺寸、安全区 `[top, right, bottom, left]` 与 `bottom_inset = max(safe_area[2], keyboard_inset)`，提供 `available_width()`（窗口宽减左右安全区，下限 0）与 `available_height(reserve)`（窗口高减顶安全区、`bottom_inset` 与预留高度，下限 0）。`view::preview`、`editor::edit`、`library::folder_gate`、`library::view`、`StudySheet::show`、持久搜索层与齿轮层均由 `ScreenFrame::read(cx)` 读取；`view::document_notice` 改为接收 `&ScreenFrame`。sheet 自身的宽度/间距常量保留在 `src/sheet.rs`。
- **固定 chrome 指标（`src/frame.rs`）**：
  - 共享：`ROUND_BUTTON_SIZE`（由 `view.rs` 迁入）、`TOPBAR_PX/PT`、`FAB_HEIGHT`、`FLOATING_MARGIN_X`、`FLOATING_BOTTOM_GAP`、`FAB_CLEARANCE`、`NOTICE_LEFT_GAP`；
  - 编辑：`EDIT_TOPBAR_PB`、`EDIT_TOPBAR_HEIGHT = TOPBAR_PT + ROUND_BUTTON_SIZE + EDIT_TOPBAR_PB`、`FORMAT_BUTTON_SIZE`、`FORMAT_BAR_PAD_Y`、`FORMAT_BAR_HEIGHT = FORMAT_BUTTON_SIZE + 2*FORMAT_BAR_PAD_Y`、`EDIT_SCROLL_PT`、`EDIT_CONTENT_VERTICAL = EDIT_SCROLL_PT + FAB_CLEARANCE`、`EDIT_HINT_PAD_Y`、`EDIT_HINT_LINE_HEIGHT`、`EDIT_HINT_HEIGHT`、`EDIT_HINT_RULE_HEIGHT`、`EDITOR_CARD_BORDER_WIDTH`、`EDITOR_CARD_BORDER`、`EDIT_CONTENT_GAP`、`FIND_PANEL_PAD_Y/ROW_HEIGHT/ROW_GAP`、`FIND_PANEL_EXTRA_HEIGHT`、`PALETTE_GUTTER`、`PALETTE_TOP_MARGIN`、`PALETTE_VERTICAL_RESERVE`；
  - 库：`LIB_HEADER_PX/PT/GAP`、`LIB_TITLE_ROW_HEIGHT`、`LIB_PATH_ROW_HEIGHT`、`LIB_SEARCH_ROW_HEIGHT`、`LIB_SEARCH_TOP` 从 `library.rs` 迁入，`library.rs` 页头与 `sheet.rs` 搜索/齿轮层共同引用。
  所有预算常量由 builder 实际使用的同一组原始常量推导，消除“第二份字面量”；一次性局部 padding/字号/颜色/列表行几何保持原位。
- **行为等价**：所有数值与重构前一致（58/46/100/34/1/2/86/98/96 等预算值不变），无视觉布局变化；8 张主题 golden PNG 逐字节保持不变，审计区域数保持 **234 文字 / 118 边框区域**。
- **验证**：`scripts/check.sh`（fmt、clippy `-D warnings`、290 项离线测试、Kotlin 检查 109 类）、`cargo check --target aarch64-linux-android --offline`、`git diff --check` 通过。GLOSSARY 的 Screen frame 术语在基线提交 `7a90be0`；README 布局表与架构说明同步；历史段落中的旧常量归属保持冻结，未写 ADR、未改历史 ticket。

## 17. 测试质量与 QA 门禁收尾审计（边界/异常/权限/数据/回归）

- **全量测试**：`cargo test --offline` 共 **325 个测试**全部通过（Screen frame 后 290 + 本批次新增 35：`src/*.rs` 内部单元测试新增 26（`blocks` 7、`images` 5、`settings` 4、`find` 4、`stats` 3、`saf` 3），集成测试新增 9（`tests/saf_protocol.rs` +1、`tests/files_provider.rs` +1、新套件 `tests/wire_protocol.rs` +1、`tests/headless_editor.rs` +2、`tests/headless_library_actions.rs` +1、`tests/offline_audit.rs` +1、`tests/zh_cn_strings_audit.rs` +2），即 38 个 lib 单元测试 + 287 个集成测试）。功能验收仍只走单一 headless 应用接缝（只断言 role / 无障碍名称 / 可见文本 / 几何 / 焦点 / 键盘输入 / 真实磁盘字节 / PNG）；新增安全修复与边界回归用可观察断言，不读取内部 element key 或私有状态。
- **SAF 列表与路径安全（工单 01）**：`src/saf.rs` 的 `parse_listing` 对 provider 返回的每条名称经共享 `files::valid_entry_name` 校验（非空、非 `.`/`..`、不含 `/`、`\` 或控制字符），非法条目丢弃、合法条目保留并按名称排序、全非法返回空列表而不是整目录错误；`valid_relative_path` 同步拒绝 `\`/控制字符；库表单 `library::validate_name` 改为调用同一 `valid_entry_name`（仅保留前导点规则）消除名称校验口径漂移。新增协议回归 `tests/saf_protocol.rs::filters_invalid_saf_listing_entry_names`（混合/全非法/缺失 `entries`/非字符串名称；注释标明修复前失败行为），并扩展 `rejects_escaping_or_malformed_paths_before_reaching_the_bridge`；`tests/files_provider.rs::shared_path_rule_rejects_empty_dot_and_duplicate_segments` 覆盖新规则。`src/saf.rs` 单元 `saf::tests::{saf_error_and_picker_result_mappings_cover_known_and_unknown_codes, saf_listing_parses_valid_entries_and_filters_invalid_names, saf_malformed_listing_and_paths_fail_safely}`。
- **LocalDir 符号链接 containment（工单 02）**：`LocalDir` 以 `canonicalize` 后的根为边界（根自身为 symlink 时用规范目标），`resolve`/`resolve_dir` 通过 `existing_ancestor` + `contained_path` 对最近存在祖先规范化并确认仍在规范根内，dangling symlink 返回 `FileError::InvalidName`；越界 symlink 的读/写/新建文件/新建目录/重命名/删除均返回 `InvalidName`，`list_dir` 经 `symlink_within_root` 跳过越界 symlink 并保留根内合法 symlink。评审后拆分 `contained_path`（CC 9）、`list_dir`（CC 8）、`existing_ancestor`/`symlink_within_root`/`entry_from_dir_entry` 使所有改动函数 CRAP ≤10。新增 `tests/files_provider.rs::local_dir_symlinks_stay_within_the_canonical_root` 覆盖文件/目录越界链接、dangling 链接、各操作不触碰根外目标、根内链接正常读写、列表过滤、根自身为 symlink；既有原子写/重命名/删除测试保持通过。并发本地写者在解析后替换目录的 TOCTOU 级联仍依赖规范化路径（未引入 fd-relative openat 重写），属已记录限制。
- **跨语言协议与图片纯逻辑矩阵（工单 03）**：新套件 `tests/wire_protocol.rs::wire_constants_match_kotlin_sources_and_input_cap` 读取 `android/src/dev/amarkdown/{Wire,SafBridge,ImageBridge}.kt`，逐项断言 Rust `wire::{saf,image,settings,share}` 全部 33 个字面量与 Kotlin 常量一致，并核对 `MAX_READ_BYTES`/`MAX_PICK_BYTES` 均等于 `wire::MAX_ANDROID_INPUT_BYTES`（32 MiB）；发现并修复 `src/images.rs::decode_base64_data_url` 接受空 payload 及解码后超过 `MAX_IMAGE_BYTES` 1 字节的边界（现拒绝空 payload、超长编码与 `decoded.len() > MAX_IMAGE_BYTES`，测试注释标明修复前失败断言）；`src/images.rs` 单元矩阵 `images::tests::{base64_roundtrips_known_vectors, base64_rejects_malformed_lengths_padding_and_characters, data_url_parser_accepts_embedded_images_and_rejects_malformed_headers_and_payloads(含 exact 2,000,000 与 2,000,001 边界), sanitize_alt_cleans_brackets_controls_whitespace_and_path_separators, image_pipeline_rejects_empty_and_corrupt_bytes_without_panicking}`。
- **纯逻辑边界单元（工单 04）**：`src/find.rs`（`find_matches_handles_empty_inputs_and_literal_case_sensitive_ranges`、`find_matches_uses_full_unicode_case_folding`、`find_session_tracks_matches_navigation_and_reset`、`find_replace_zero_matches_and_stale_invalid_ranges_leave_source_unchanged`）、`src/stats.rs`（`stats_of_empty_and_whitespace_only_sources_are_zero`、`stats_count_cjk_words_runs_characters_and_paragraphs`、`stats_ignore_punctuation_symbols_and_count_paragraph_blocks`）、`src/settings.rs`（`settings_defaults_and_enum_parse_serialize_roundtrip`、`settings_load_falls_back_per_field_for_missing_invalid_and_blank_values`、`memory_settings_share_values_and_failing_store_keeps_in_memory_changes`（通过生产 `AppSettings::{set_appearance_mode,set_font_size,set_wrap_code}` 在失败 store 下断言内存值保留）、`settings_wire_result_maps_known_and_unknown_codes_safely`）、`src/blocks.rs`（`plain_and_old_fenced_documents_stay_markdown`、`unclosed_and_malformed_comment_groups_fall_back_to_markdown`、`tabs_parse_preamble_sections_nested_fences_and_list_headings`（含等长嵌套围栏断言）、`fold_parses_summary_defaults_and_toggles_view_state`、`enhanced_code_parses_metadata_ranges_clipping_and_expansion`、`top_level_markdown_scan_finds_headings_and_toc_and_excludes_containers`、`markdown_spans_skip_custom_blocks_and_toc_markers`）。`#[cfg(test)] mod tests` 内的文档/夹具数据不属于 UI 文案：`tests/zh_cn_strings_audit.rs` 扫描时显式跳过测试模块并允许可读中文字面量（新增 `cfg_test_modules_are_exempt_from_cjk_literal_scan_but_production_is_not` 证明生产字面量仍被检出），因此这些夹具恢复为可读中文，不再使用 `\u{...}` 转义（仅保留 `\u{7}`/`\u{1}`/`\u{3000}` 等控制或空白转义）。
- **headless 权限撤销与 TooLarge、BOM/换行保真（工单 05/06）**：`tests/common/mod.rs` 的 `TestBackendControl::fail_read` 可脚本化指定路径读取错误；`tests/headless_editor.rs::permission_revoked_during_pending_autosave_preserves_draft_and_recovers` 在防抖前撤销授权，断言失败写入保留磁盘旧字节、不丢内存草稿、显示撤销 gate，恢复授权后仍显示「保存失败」+「重试保存」并成功写入最新草稿；`tests/headless_library_actions.rs::too_large_read_shows_readable_banner_and_library_stays_usable` 注入 `FileError::TooLarge`，以独立字面量 `无法读取「big.md」：文件过大，无法读取。` 断言 `role=alert` 横幅（不联动生产 helper）且库保持可用；`tests/headless_editor.rs::autosave_preserves_utf8_bom_and_mixed_line_endings_byte_for_byte` 夹具含真实孤立 `\r` 字节（并经字节断言确认 CRLF/LF/孤立 CR 均存在），在含 UTF-8 BOM 的文档中间插入文本，断言未编辑区域字节、BOM 与混合换行逐字节保留。
- **质量门禁与工具脚本（工单 07/08/09/10）**：新增 `scripts/coverage.sh`（`cargo-llvm-cov 0.9.4` + 1.99.1 对应 LLVM 23；当时 10 个可执行模块 ≥80% 行覆盖；仅 `wire.rs` allowlist 为 N/A，其他零 DA 模块判失败；写 `lcov.info` + 可读 `coverage-report.md`；本地离线、`CI=1`/`CHECK_ONLINE=1` 联网；缺失工具本地 skip，`STRICT=1`/`CI=1` 失败；`--lcov-only`），本机实际运行通过：`blocks 96.07 (1172/1220)`、`outline 88.69 (392/442)`、`find 95.82 (321/335)`、`format 98.68 (447/453)`、`stats 93.10 (81/87)`、`settings 100.00 (209/209)`、`images 92.28 (251/272)`、`saf 98.48 (195/198)`、`files 91.76 (412/449)`、`session 92.93 (289/311)`；新增 `scripts/crap-gate.sh` 与 `quality/crap-baseline.json`（`cargo-crap 0.13`，`--sort file --all-rows`，当时 667 条函数记录约 130 KiB、27 个 CC ≥10 存量函数作为重构债务；工单 08 评审已刷新为 1,011 条 / 38 个 CC ≥10 / 95 个 CRAP >10，见 §29；改动函数门禁以真实 merge-base `37379d0` 实跑通过，基线回归门禁 passed；retro 增加 vacuous base 保护——`--base HEAD` 本地跳过改动函数门禁、只跑基线回归并打印 `PASS (baseline regression only)`，`STRICT=1`/`CI=1` 直接失败，已实测）；新增 `scripts/quality-doctor.sh`（只读检查 `cargo-llvm-cov 0.9.4`、`cargo-crap 0.13.0`、LLVM 23 工具、`python3`/`git`、基线 JSON；探测 `/tmp/opencode/quality-probe` 并打印可复制的 `PATH`/`LLVM_TOOLS_DIR` export；`cargo-mutants` 缺失仅警告；本机实测 7 ok / 1 warn / 0 fail）；新增 `scripts/mutants.sh`（cargo-mutants 27.1.0，五模块，`--file`/`--shard`/`--output-dir`/`--report`，报告含运行 commit 与 survived 列表，≥80% killed 仅报告，缺失工具 skip/`STRICT=1` 已验证，真实变异分数未运行 **UNVERIFIED**）；`scripts/check.sh` 增加 Android target 检查（顺序与文档一致为 fmt/clippy/tests → Android target → Kotlin；缺 target 打印 `[skip] android-check`，`STRICT=1`/`ANDROID_CHECK_STRICT=1` 失败，`SKIP_ANDROID_CHECK=1` 严格模式下仍显式跳过）；`.github/workflows/ci.yml` 增加 `test` 的 Kotlin/Android 严格步骤与阻塞 `quality` 任务（预编译 llvm-cov/crap、`CI=1` 在线依赖、coverage/CRAP 门禁、以 PR base SHA/push 前提交/origin/main 为 base、上传 lcov + coverage-report + CRAP 报告），新增 `.github/workflows/mutation.yml`（手动/每周日、预编译 cargo-mutants、报告产物），工作流仅做 YAML 解析与命令审阅，GitHub Actions **UNVERIFIED**。
- **规范、文档与验证**：`CODING_STANDARDS.md` 增加“每个 bug 修复必须先有失败回归测试并列出补充测试”的规则；新增 `docs/qa-process.md`（六类测试矩阵、分层门禁、G/W/T 场景映射、发布前清单与不引入密钥扫描/ Cucumber 的决定）；同步 `README.md`、`AGENTS.md`、`docs/android-build.md`、`docs/qa-process.md`。两轴评审后扩展审计：`tests/offline_audit.rs::quality_gates_stay_secret_scan_free_and_wired_to_quality_scripts` 检查 scripts/workflows 无密钥扫描工具且 CI 接线 coverage/CRAP/mutants；`tests/zh_cn_strings_audit.rs::quality_scripts_and_workflows_contain_no_cjk_copy` 检查脚本与工作流无 CJK 文案。本机验证：`bash scripts/check.sh`（fmt、clippy `-D warnings`、325 项离线测试、Android target 检查、Kotlin 类型检查 6 应用 + 19 Rune 宿主源 → 109 classes）通过；`cargo check --target aarch64-linux-android --offline` 通过；8 张主题 golden PNG 逐字节保持不变，审计仍为 **234 个文字区域 / 118 个边框区域**；`tests/offline_audit.rs`（5 项）/`tests/zh_cn_strings_audit.rs`（5 项）通过；`scripts/quality-doctor.sh` 7 ok / 1 warn / 0 fail；没有新增依赖、权限或网络调用。真实 Android 设备 SAF/SharedPreferences/系统分享/剪贴板/IME 项全部保持 **UNVERIFIED**。


## 18. 主题模型、主题槽与主题选择器收尾审计（工单 03 收尾快照；37 主题扩充见 §21）

- **本地校验**：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t03 CARGO_BUILD_JOBS=5 bash scripts/check.sh` 通过（`cargo fmt --check`、`cargo clippy --offline --all-targets -- -D warnings`、全部 337 项离线测试、`aarch64-linux-android` `cargo check`、Kotlin 109 classes）；`git diff --check` 通过。
- **全量测试（工单 03 收尾快照）**：`cargo test --offline` 共 **337 个测试**全部通过（§17 的 325 项 + 工单 03 新增 12 项：`tests/headless_theme_picker.rs` 7 项、`tests/settings_protocol.rs` 5 项）；`tests/headless_a11y.rs::settings_share_sheets_and_notices_pass_accessibility_audit_in_both_themes` 扩展覆盖主题选择浮层（不新增测试项）。功能验收全部走单一 headless 应用接缝（`tests/common` + `app_spec`/`app_with_state`），只断言 role/无障碍名称/可见文本/几何/焦点/键盘/真实磁盘或内存设置存储字节/PNG；新测试不引用内部元素 key 或私有状态；所有颜色断言均来自 `StudyPalette` / 测试自定义主题的 palette token，不在断言中硬编码 hex（自定义主题 fixture 的输入色值以 `#rrggbb` 测试数据字面量提供，仅用于构造自定义主题，不用于期望配色比较）；zh-CN 文案全部在 `src/strings.rs`。
- **主题模型与解析（`src/theme.rs`）**：引入 `ThemeCategory`（`Light`/`Dark`）、`ThemePreset`、`ThemeSyntaxPalette`（17 个语法色）与 `CustomTheme`；工单 03 交付时内置目录为书房浅色/书房深色两个类别作用域 preset（ID `study-light`/`study-dark`），35 套上游主题已由工单 04 扩充（§21）。`StudyTheme::resolve(&AppSettings, system_dark)` 按有效外观（跟随系统时分别解析浅/深槽，固定浅/深只用对应槽）、对应类别主题槽与文档字号解析同一每帧 `StudyTheme`，`view::view` 仍只构建一次并传给库页/预览/源码编辑/设置/斜杠面板。`resolve_preset`/`slot_accepts`/`load` 对缺失、未知、跨类别、内置 ID 冲突或已不存在的自定义槽逐项回退对应类别书房 preset；`StudyPalette::light/dark/for_theme` 与 `study_kit` 保留。`custom_themes_to_json`/`custom_themes_from_json` 以版本 1 JSON 持久化自定义主题集合（严格校验 version、id/name、category、13 个语义色与 17 个语法色 `#rrggbb`、拒绝重复 ID/内置 ID/未知或缺失字段；同类别显示名称唯一性由工单 06 主题编辑器校验，解析器当前只按 ID 去重；任何非法内容整体回退空集合）。
- **设置模型与持久化（`src/settings.rs`）**：`AppSettings` 新增 `light_theme`/`dark_theme`（默认 `study-light`/`study-dark`）、`custom_themes`（默认空）与 `theme_motion: ThemeMotionSettings`（强度 `gentle`/`full`/`off` 默认 Gentle，四个保护开关默认全开，另定义大文件 64 KiB / 30,000 字符与输入暂停 1.5 秒常量供工单 08 使用）；新增键 `theme_light`、`theme_dark`、`custom_themes`、`theme_motion_intensity`、`theme_motion_respect_reduced_motion`、`theme_motion_pause_typing`、`theme_motion_pause_background`、`theme_motion_disable_large_files`。缺失/非法字段逐项回退；`set_theme_slot` 校验类别并写入对应槽，store 写入失败保留内存选择且不阻断界面（沿用既有设置写失败语义）。仅使用既有通用键值 `SettingsBridge`，无 Kotlin/wire 改动、无新权限/依赖；真机 SharedPreferences 持久化仍为 **UNVERIFIED**（沿用手动清单）。
- **主题选择 UI（`src/library.rs`、`src/surface.rs`、`src/strings.rs`）**：设置面板滚动区顶部新增可聚焦「主题」入口（`SETTINGS_THEME_HELP` 帮助），打开独立书房 `StudySheet`（标题「主题」，`theme_selector_dialog`）；内容按「浅色」/「深色」分组列出匹配类别 preset（内置在前、自定义其后），卡片 `role=radio` 带可读名称、当前槽 `checked` 状态、名称文本、13 色板缩略色块与当前槽勾选「✓」；点击或聚焦 Return 写入对应类别槽并关闭回设置；若该槽驱动当前有效外观则下一帧立即用新 `StudyTheme` 重绘，否则仅保存供切换外观/系统明暗时生效。`AppSurface::open_theme_selector/close_theme_selector` 仅在已打开的库页设置面板上生效，关闭设置或切屏时清除；Esc/关闭按钮/遮罩仅关闭选择浮层并归还焦点到「主题」入口。360×640/390×844（含 300/240pt 软键盘 inset）下浮层位于可见视口内并滚动可达全部卡片。
- **验收覆盖（`tests/headless_theme_picker.rs` 7 项，单一 headless 应用接缝）**：
  - `settings_theme_entry_opens_grouped_study_picker_and_closes_with_focus_return`：默认两书房卡片按浅/深分组顺序、名称/13 色板缩略/勾选、role/名称/可聚焦；Esc/关闭按钮只关闭选择器回到设置并归还焦点；键盘聚焦入口 Return 打开、聚焦卡片 Return 选择并写槽。
  - `follow_system_resolves_both_slots_and_selection_applies_or_defers_by_slot`：跟随系统浅/深分别使用浅/深槽；选当前生效浅槽立即重绘设置面板/画布；选非生效深槽只持久化不改变当前浅色，切系统深色后生效并切回；切回书房浅色立即生效。
  - `fixed_appearance_uses_only_matching_slot_and_stores_other_category_for_later`：固定浅/深只用对应类别槽（系统明暗相反也不影响）；选生效槽立即重绘，选另一类别槽仅存储，切换外观后立即采用。
  - `invalid_missing_and_removed_theme_slots_fall_back_to_study`：缺失/未知自定义槽、跨类别槽与损坏的自定义主题集合均回退对应类别书房，选择器只显示两书房卡片且勾选书房。
  - `selected_theme_slots_persist_across_restart_and_write_failure_keeps_memory`：浅/深槽选择跨重启恢复且选择器勾选一致；写入失败 store 下内存即时生效、切换系统明暗仍按内存槽解析、应用可正常关闭，重启后未落盘的存储仍回退默认书房。
  - `picker_fits_390x844_and_360x640_scrolls_to_all_cards_and_selects_by_keyboard`：390×844 与 360×640（含 300/240pt 键盘 inset）设置与主题浮层在可见视口内；溢出主题列表可真实滑动手势滚到末尾卡片，键盘聚焦 Return 选中、关闭并归还焦点、槽值写入。
  - `custom_theme_slot_applies_to_library_preview_editor_and_slash_palette`：自定义浅色槽同步作用于库页（标题/新建/齿轮/画布）、预览（标题/纸卡/画布）、源码编辑（文本/画布）、斜杠面板与设置面板。
- **无障碍与主题扩展**：`tests/headless_a11y.rs::settings_share_sheets_and_notices_pass_accessibility_audit_in_both_themes` 在明暗两套主题下对设置面板「主题」入口与打开后的主题选择浮层（dialog/heading level、明暗分组标题 level 3、卡片 radio 名称与可聚焦、关闭后设置面板）通过 `assert_a11y_clean`。`tests/headless_theme.rs` 既有 8 张书房 PNG 与 234 文字 / 118 边框对比度审计全部保持通过；未重新生成任何 PNG。
- **补充协议测试（`tests/settings_protocol.rs` 新增 5 项，明确列为补充检查）**：`theme_slot_and_motion_defaults_roundtrip_enum_values`（默认槽/空集合/Gentle+四保护全开/阈值/枚举解析严格性）、`app_settings_loads_theme_slots_custom_themes_and_motion_per_field`（自定义集合/槽/动效合法恢复，非法/跨类别/缺失/损坏集合逐项回退）、`set_theme_slot_persists_valid_choice_and_keeps_memory_on_write_failure`、`custom_theme_collection_json_roundtrips_and_rejects_invalid_data`（版本/未知字段/非法类别/颜色/重复 ID/内置 ID/空名拒绝与确定性往返；显示名称重复不在此解析器拒绝、留给工单 06 编辑器）、`study_theme_resolution_uses_effective_category_slot_and_font_size`（跟随系统/固定外观槽隔离、字号缩放、缺失回退、默认与既有 `StudyTheme::for_theme*` 一致）。这些纯设置/协议测试不替代 headless 功能验收。
- **主题快照与文档**：8 张 golden PNG 逐字节未变（`tests/headless_theme.rs::theme_snapshot_baselines_match_png_and_tree` 未设 `AMARKDOWN_REGEN_SNAPSHOTS` 通过，`git diff` 无快照改动；审计仍为 234 文字 / 118 边框区域）；`tests/snapshots/theme/README.md` 增补说明。同步更新 `README.md`（设置/主题行为、布局模块表、计数）、`docs/qa-process.md`（当前计数与主题选择覆盖）、本审计；`GLOSSARY.md` 既有 Theme preset/Theme slot/Custom theme/Theme editor/Theme motion/Instant preview editor/Source editor 与更新后的 Study theme/Settings store 已覆盖本工单实现，无缺失术语需补；设计/规格未改动（实现与已确认决策一致）。未改动 `.scratch` 工单状态。
- **范围边界与未验证项**：工单 08 只接入 1 套 featured 主题（松风明月）与共享运行时/设置/保护/静态降级；其余 16 套 featured 主题及其逐主题素材/近似清单（工单 09）、后续即时预览表面与即时预览编辑（后续工单）未实现。首次 pine-ink 预览的装饰 SVG 解码为 UI 线程同步 `ImageCache::load_scaled` + `Image::wait` 并按 ornament 缓存（宿主 ticket 01 测得约 1 ms；Android 真机首次解码/首帧卡顿 **UNVERIFIED**，已记入 `docs/research/theme-motion-prototype.md` 与 `docs/android-saf-manual-verification.md` §15 真机检查项）。不新增网络/存储权限、依赖、CSS/WebView、外部字体或主题专属布局；`tests/offline_audit.rs`、`tests/zh_cn_strings_audit.rs` 通过。Android 真机 FPS/帧调度/内存/电量/前后台生命周期/系统减弱动效信号/软键盘与 TalkBack/浅深主题与可变字号视觉全部 **UNVERIFIED**（`docs/android-saf-manual-verification.md` §15）。

## 19. 原型 gate 记录（工单 01 主题动效 / 工单 02 完整行内 WYSIWYG）

- **工单 01 主题动效原型（条件通过）**：独立可丢弃原型位于 `prototypes/theme-motion/`，报告见 `docs/research/theme-motion-prototype.md`（提交 `70696ae`，合并 `8a5c90c`）。Rune `fe9b5cf` 原生渲染循环（opacity/scale/translate/rotate/easing + 小型 SVG/位图解码）实测通过：策略矩阵 24/24、headless 运行时 35/35；30fps 场景 `animating=true`、`next_wake≈33.3ms`；输入经 `El::time_scale(0)` 冻结并 1.5 秒 keyed wake 恢复；`on_focus(false)`/`on_visibility(false)` 冻结与恢复；reduced-motion 卸载/关闭保护恢复；64 KiB UTF-8 源字节或 30,000 字符大文件禁用及边界；源码编辑器/设置无动效层。上游 17 套 featured 主题的 CSS mask/clip-path/offset-path/SVG dash/canvas 无法由 Rune 循环直接还原，其余 23 套插画/动漫封面主题不在范围；Android 真机 FPS/内存/生命周期/视觉与 APK 影响未验证。用户已确认**原生轻量范围**：17 套 featured 主题做原生 Gentle 标题装饰 + 有界 Full 边缘粒子，保留三档强度与四项保护开关，不承诺上游像素级完整还原；设计/规格与工单 08/09 已同步。
- **工单 02 完整行内 WYSIWYG 原型（FAIL）**：独立可丢弃原型位于 `prototypes/wysiwyg/`（8/8 测试通过、14 张证据 PNG），报告见 `docs/research/wysiwyg-prototype.md`（提交 `72bfa99`，合并 `95bdd62`）。Rune kit `Markdown` 只读渲染、无源↔渲染偏移映射/行内编辑；`TextArea` + conceal 仅有纯文本子集，缺少表格/任务复选框/块图片/数学/TOC/自定义块，动态揭示活动标记破坏隐藏标记光标与复制语义；完整产品等价 FAIL，退路原型（点击块→块内联源码编辑器→实时重渲染→共享自动保存/失败保留草稿重试）PASS。用户已确认锁定退路**块级即时编辑**；设计、规格、`GLOSSARY.md` 与工单 10–14 已同步。原型未改生产 `src/`/`tests/`/依赖；本记录未改变 337 项测试与 8 张书房 golden 基线。

## 20. 工单 03 两轴评审修复

- **评审报告**：`.scratch/theme-instant-preview/reviews/03-standards.md` 与 `03-spec.md`（固定点 `2a9f66c`，评审 `6ead397`）。Spec 轴无阻塞功能缺陷；Standards 轴 2 项硬性文档问题 + 若干判断性 smell/覆盖缺口。
- **跨文档同步**：更新 `docs/amarkdown-design.md`（P4 模型/设置面板/解析入口注记 + 新增「主题选择扩展（工单 03）」节）、`.scratch/amarkdown/spec.md` 的设置模型/外观面板/解析入口注记、`docs/amarkdown-upstream-alignment.md`（原则、路线、P4 设置/解析注记 + 末节「主题选择（工单 03，已实现）」）、`docs/android-wire-protocol.md`（总览与 SettingsBridge 键契约）、`docs/android-saf-manual-verification.md` §11 主题槽/主题选择器 UNVERIFIED 清单、`src/sheet.rs` 模块注释；`docs/amarkdown-theme-instant-preview-design.md` 风险计数更新为 337 项测试。
- **文档声明精确化**：审计 §18 与设计风险说明改为“颜色断言均来自 `StudyPalette`/测试自定义主题 palette token，不在断言中硬编码 hex；自定义主题 fixture 输入色值以 `#rrggbb` 测试数据提供”，与测试实际一致。
- **代码/测试质量修复**：`StudyPalette::token_colors`/`from_token_colors` 统一 13 色顺序（JSON 序列化、选择器缩略色块与测试共用；删除 `palette_colors`/`palette_from_colors`/`theme_swatches` 重复清单）；`tests/headless_theme_picker.rs` 的卡片断言现在要求恰好 13 个 12×12 色块并逐 token 校验出现次数（覆盖重复色值/缺块）；自定义主题用例扩展覆盖主题选择浮层、页签/大纲/分享浮层与阅读模式颜色；`tests/settings_protocol.rs` 删除重复 `FailingStore` 与无意义自赋值，补充非法 ID/名称、额外字段、非对象条目、8 位 hex、损坏混合集合回退与 `AppSurface` 主题选择器守卫断言（均并入既有测试，测试总数仍为 337）。
- **延期判断项**：`ThemePreset` 的 featured 动效描述留待工单 08；主题模块进一步拆分/原语类型包装/同类别显示名称在集合解析层的唯一性留待工单 04/06（当前由工单 06 编辑器与后续解析边界统一处理）；`StudyTheme::for_theme*` 保留为书房兼容入口。
- **验证**：`cargo fmt --check`、`cargo clippy --offline --all-targets -- -D warnings`、全量 337 项离线测试（含目标 17 项与相关无障碍/主题套件）、Android target 检查与 Kotlin 109 classes 检查通过（见提交前 `scripts/check.sh` 记录）；8 张主题 golden PNG 逐字节不变，审计区域仍为 **234 文字 / 118 边框区域**；`git diff --check` 干净。

## 21. 工单 04：35 套上游内置主题与全主题程序化审计

- **本地校验**：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t04 CARGO_BUILD_JOBS=5 bash scripts/check.sh` 通过（`cargo fmt --check`、`cargo clippy --offline --all-targets -- -D warnings`、全部 **341** 项离线测试、`aarch64-linux-android` `cargo check`、Kotlin 109 classes）；`git diff --check` 通过。
- **内置目录（`src/theme_builtin.rs`、`src/theme.rs`、`src/strings.rs`）**：新增 35 套上游静态主题数据（11 浅色 + 24 深色）并与书房浅/深组成 **37 个**类别作用域 `ThemePreset`（12 浅 + 25 深含书房）。稳定 ID 与上游一致：浅色 `ayu-light`、`catppuccin-latte`、`everforest-light`、`light`(GitBook Teal)、`graphite`、`gruvbox-light`、`pine-ink`(松风明月)、`rose-pine-dawn`、`solarized-light`、`tokyo-night-light`、`ulysses`；深色 `violet-diary`(暮紫日记)、`ayu-dark`、`ayu-mirage`、`dark`(Cadmium Dark)、`catppuccin-mocha`、`cyberdream`、`dracula`、`everforest-dark`、`gruvbox-dark`、`horizon-dark`、`kanagawa`、`material-dark`、`monokai-pro`、`nightfox`、`nord`、`one-dark`、`oxocarbon-dark`、`palenight`、`rose-pine`、`rose-pine-moon`、`solarized-dark`、`synthwave-84`、`tokyo-night`、`tokyo-night-storm`；显示名称（含中文）全部在 `src/strings.rs`。`builtin_presets()` 顺序为 [书房浅, 浅色 11 上游, 书房深, 深色 24 上游]（每类书房第一、后续按文档顺序），`presets_for_category()` 保持内置在前、自定义在后；`builtin_preset(id)` 查 37 个保留 ID，`valid_custom_id`/`custom_themes_from_json` 拒绝自定义主题占用任意内置 ID（35 上游 + 2 书房）。`StudyPalette::light/dark` 默认值与 `ThemePreset::study` 不变，8 张书房 PNG 保持逐字节不变。
- **固定来源、确定性映射与最小修正（`docs/research/upstream-theme-palettes.md`）**：从固定 AutumnMark 提交 `ec9524d7129e63b2e72bd43de3f031aa2a4ce85e` 的快照提取 `<id>.theme.css` 与 31 个 `prismjs/<id>.theme.css`（快照不含 `light`/`pine-ink`/`violet-diary`/`material-dark` 的 prismjs 文件），显示名/类别取自 `THEMES.md`/`theme.ts`；无网络抓取、无 CSS/字体/背景/插画素材入库。文档记录确定性 CSS 变量/Prism token 映射、`light`/`pine-ink`/`violet-diary`/`material-dark` 的语法色 fallback、MIT 许可/归属与逐主题全部 **388 项** token 最小 sRGB 对比度修正（含 A1–A9 语义色、S1 语法色规则与每主题 from→to 清单，其中 A5 border 审计/修正仅以 `paper` 为基准）；所有最终色值均为不透明 `#rrggbb`。未新增依赖、权限、主题专属布局/字体/背景/CSS/WebView；所有主题仍经唯一每帧 `StudyTheme::resolve`/`for_preset` 路径传给库页、预览/块、源码编辑、设置、主题选择器、斜杠、分享/大纲与提示。
- **程序化审计与 headless 验收（单一 app 接缝，无内部 key/私有状态/硬编码期望 hex）**：
  - `tests/headless_theme.rs::contrast_audit_meets_documented_thresholds_for_all_builtin_themes`（扩展原双书房对比度审计）：循环全部 37 个 `builtin_presets()`，逐 preset 断言 `ink`/`muted`/`accent` 对 `paper`/`canvas`/`accent_surface`（4.5/3.0/4.5）、`on_accent` 对 `accent` 4.5、`border` 对 `paper` 1.2、`code_ink` 对 `code_bg`/`code_highlight`/`diff_removed` 4.5、`code_muted` 对 `code_bg` 3.0、`code_highlight` 对 `code_bg` 1.2、`diff_removed` 对 `code_bg` 1.1，以及 17 个语法色对各自 `code_bg` 4.5；颜色全部取自 `ThemePreset`/`StudyPalette`/`ThemeSyntaxPalette` token。
  - `tests/headless_theme.rs::builtin_presets_resolve_kit_and_syntax_tokens_from_their_palette`（**补充纯令牌测试，列入本审计**）：全部 37 preset 经 `StudyTheme::for_preset` 解析后 `palette`/`kit.dark`/`editor_kit.dark`、12 项关键 kit 语义 token 与 17 个 syntax token 均与本主题 palette/syntax 精确一致（无硬编码 theme hex）。
  - `tests/headless_theme.rs::all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit`（新增，在 `390x844` 与 `360x640` 两个视口分别经公开 `State::set_appearance_mode`/`State::set_theme_slot` 逐 preset 切换；实际选择器卡片点击/键盘由 `headless_theme_picker` 单独验收）：全部 37 preset 逐表面断言派生 palette token 与 `assert_a11y_clean`——库页、设置面板、主题选择器（含当前卡片 a11y `checked` 状态与全部内置色板缩略允许集）、预览文档（标题/正文/引用/代码卡/语言标签/内容 tabs 选中与未选中/fold 摘要/数学公式 `role=img` 可读名称）、大纲浮层、分享浮层、复制成功 `status` 与分享失败 `alert` 提示、阅读模式及退出按钮、源码编辑器、斜杠面板；同时断言画布填充、对话框/浮层几何在对应视口内，元素树非透明 `fill`/`textColor`/`borderColor` 仅来自解析后的主题 palette（选择器内各卡片缩略允许全部 37 主题色板 token）、无硬编码期望 hex。数学渲染每个 preset 通过 `pump_until_elements` 等待该主题的公式位图。
  - `tests/settings_protocol.rs::builtin_catalog_has_37_presets_ordered_by_category_and_reserves_all_ids`（**补充纯协议测试，列入本审计**）：37 个内置 preset 的精确 ID/名称/类别与文档顺序（12 浅/25 深，`study-light` 首位浅色、`study-dark` 首位深色）、名称/ID 唯一性、`builtin_preset` 查表、自定义在 37 内置之后、全部 37 个内置 ID（含书房浅/深）只接受同类别槽且跨类别/未知/已删除回退到对应类别书房、全部 37 个内置 ID 经 `custom_themes_from_json` 拒绝被自定义主题冒用、非保留自定义 ID 仍可解析。
  - `tests/headless_theme_picker.rs`（**8 项**，原 7 项更新 + 新增 `upstream_builtin_cards_select_light_immediately_and_defer_dark_by_slot`）：默认选择器列出全部 37 卡片（12 浅/25 深）、精确名称顺序/分组/13 色板缩略/勾选；选中上游浅色（GitBook Teal）立即重绘设置面板并写入浅槽，选中上游深色（暮紫日记）在浅色生效时仅延迟保存、系统转深色后生效；非法/缺失/删除自定义与未知/移除上游风格 ID 回退书房；溢出测试以 37 内置 + 10 自定义=47 卡片在 390×844 与 360×640（含 300/240pt 键盘 inset）验证选择器在视口内、真实慢速滑动可到达末卡片、卡片宽度/焦点/名称/键盘 Return 选择、自定义在内置之后、末自定义深色延迟写入；`reveal_picker_card` 用受控无惯性拖动滚动，不靠内部 key。`follow_system`/`fixed_appearance`/`persisted slots` 等原有用例改用可见卡片滚动后点击/键盘选择。
  - `tests/headless_a11y.rs::settings_share_sheets_and_notices_pass_accessibility_audit_in_both_themes` 扩展主题选择浮层循环全部 37 卡片（可聚焦、无障碍名称），并继续通过 `assert_a11y_clean`；全表面 37 主题无障碍审计由上面的 `all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit` 逐 preset 调用 `assert_a11y_clean` 覆盖。
- **测试快照与 8 张书房基线**：`cargo test --offline --test headless_theme theme_snapshot_baselines_match_png_and_tree` 未设 `AMARKDOWN_REGEN_SNAPSHOTS` 通过，8 张书房 golden PNG 逐字节不变（`git diff` 无 `tests/snapshots/theme/*.png` 改动），PNG 联合审计仍为 **234 个文字区域 / 118 个边框区域**；`tests/snapshots/theme/README.md` 已注明当前仅 8 张书房基线、工单 04 全主题程序化审计与工单 05 的 148 张全主题 golden。
- **文档同步**：更新 `README.md`（主题状态、37 目录/上游映射、布局表新增 `src/theme_builtin.rs`/研究文档、341 计数）、`docs/amarkdown-design.md`（主题选择扩展工单 04）、`docs/amarkdown-upstream-alignment.md`（新增工单 04 对齐节并修正工单 03 历史快照措辞）、`docs/amarkdown-theme-instant-preview-design.md`（风险计数/审计说明）、`docs/qa-process.md`（当前 341 计数、覆盖门槛未变说明）、`docs/research/upstream-theme-palettes.md` 与 `docs/research/README.md` 索引、`tests/snapshots/theme/README.md`。`GLOSSARY.md` 既有 Theme preset/Theme slot/Study theme/Settings store 等术语定义已覆盖本实现，无新术语需改；未改 `.scratch` 工单状态。
- **与后续工单边界与未验证项**：本工单只交付 35 套静态上游色板、37 目录与全主题程序化审计；148 张全主题 golden PNG（工单 05）、自定义主题编辑器（06）、本地 JSON 导入导出/SAF（07）、17 套 featured 原生轻量动效与后续（08/09）保持待办。无新增网络/存储权限、依赖、CSS/WebView 或主题专属字体/布局；`tests/offline_audit.rs`、`tests/zh_cn_strings_audit.rs` 通过；Android 真机主题渲染/视觉/性能与设备选择器仍为 **UNVERIFIED**（真机 37 主题/切换/可读性清单见 `docs/android-saf-manual-verification.md` §12）。

## 22. 工单 04 两轴评审修复

- **评审报告**：`.scratch/theme-instant-preview/reviews/04-standards.md` 与 `04-spec.md`（固定点 `c1c12c9`，评审 `7bfbaed`）。两轴均无阻塞功能缺陷；Spec 确认 341 项测试、37 preset、388 项偏差与代码/快照一致。
- **文档声明修复**：`docs/research/upstream-theme-palettes.md` 将 A5 明确为仅 `border` 对 `paper` ≥1.2（与 `contrast_audit_meets_documented_thresholds_for_all_builtin_themes` 的真实断言一致，并注明不修改书房 border/不将 canvas/accent_surface 作为 A5 断言目标）；修正 Prism 来源自相矛盾（31 个 prismjs 文件，无 `light`/`pine-ink`/`violet-diary`/`material-dark`；`light` 从 `light.theme.css` CodeMirror 规则映射并明确其余类型为语义复用）；8-bit 取整改为最近偶数说明；`light` 语法 fallback 不再把未直接定义的类型归于 CodeMirror。同步 `docs/amarkdown-audit.md` §21 的 Prism 表述与 `tests/snapshots/theme/README.md` 去除自引用，`README.md` 改为全部 37 个内置 ID 保留。
- **验收与文档补齐**：`tests/headless_theme.rs::all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit` 现在对 **390×844 与 360×640** 两个视口分别跑全部 37 preset × 全表面/无障碍矩阵（同一测试函数，计数仍 341；新增视口标识于断言消息）；`tests/settings_protocol.rs` 跨类别槽循环移除 `STUDY_LIGHT_ID` 过滤，覆盖全部 37 内置；`tests/headless_a11y.rs` 删除 `name_of` 转发包装直接调用 `accessible_name_of`；`tests/headless_theme.rs` 提取共享 `SYNTAX_KINDS` 常量去重。`docs/android-saf-manual-verification.md` 新增 §12「37 主题程序化审计」真机 UNVERIFIED 清单（选择器全目录/逐主题全表面/持久化回退/视觉/无障碍/性能）。
- **判断性项保留说明**：测试辅助函数在 `headless_theme.rs` / `headless_theme_picker.rs` 的局部重复、`drag_picker` 与 `swipe` 的受控慢速差异、`ThemePreset` 目录每次装配的小规模分配保留为后续维护优化；不影响行为/验收。
- **验证**：`cargo fmt`、目标测试（`headless_theme` 18 项含双视口矩阵、`headless_theme_picker` 8 项、`headless_a11y` 11 项、`settings_protocol` 10 项）通过；最终 `scripts/check.sh` 341 项测试、fmt/clippy、Android target 与 Kotlin 109 classes 全绿；`git diff --check` 干净；8 张书房 golden PNG 保持逐字节不变（234 文字 / 118 边框区域）。真机 37 主题视觉/性能/键盘仍 **UNVERIFIED**。

## 23. 工单 05：148 张全主题 golden 基线

- **全量 golden 基线（`tests/snapshots/theme/`）**：37 个内置 preset × 4 屏（library / preview /
  edit-palette / blocks）= **148 张 PNG**。8 张书房既有根文件（`light-<scene>.png` /
  `dark-<scene>.png`）保持原路径、内容与工单 05 之前逐字节一致（8 个 SHA-256 与修改前完全相同，
  未出现在 `git diff` 中）；新增 35 个上游主题 × 4 = 140 张按
  `upstream/<category>/<preset-id>/<scene>.png` 组织（浅色 11×4=44 张、深色 24×4=96 张），
  `<preset-id>` 为 `theme::builtin_presets()` 的稳定上游 ID。148 张合计 11,678,383 字节
  （43,037–104,182 字节/张，目录约 12 MB），148 个 SHA-256 互不重复；全部为有意基线而非书房
  图片复制。
- **快照 harness（`tests/headless_theme.rs`、`src/app.rs`、`tests/common/mod.rs`）**：
  - `theme_snapshot_baselines_match_png_and_tree` 遍历公开 `theme::builtin_presets()` 的全部
    37 preset × 4 scene，按 preset 类别传 `--theme light|dark`（与 tree `dark_system` 一致），
    并通过宿主/headless-only 环境变量 `AMARKDOWN_THEME_PRESET=<preset-id>`
    （`src/app.rs::THEME_PRESET_ENV`，Android 忽略）经公开 `State::set_theme_slot` 按
    `ThemePreset.category` 选入对应槽位，使 `StudyTheme::resolve` 解析到该 preset；未改生产
    UI/主题默认值，无新增依赖/权限/CSS/WebView。
  - 测试断言精确 148 张 PNG 目录树（递归收集相对路径，缺失或多余 PNG 即失败）、148 张渲染
    字节互不重复、元素树非透明颜色仅来自当前 preset 色板、场景关键控件颜色、渲染 PNG 左上角
    像素等于该 preset `canvas` 且画面含 `paper`/`accent` 像素；全部颜色由
    `theme::builtin_presets()`/`StudyPalette` 派生，无硬编码期望 hex。`AMARKDOWN_REGEN_SNAPSHOTS=1`
    路径自动创建 `upstream/...` 目录并写入全部 148 张，写后同样校验精确树；`tests/common` 的
    CLI helper 清除该环境变量，避免宿主环境污染。
  - `tests/headless_theme.rs` 的 18 项测试通过 test-only `THEME_TEST_LOCK` 串行，避免 cargo 并行测试线程与快照子进程争抢 CPU 使数学光栅器在 Rune 250 ms 沙箱时限下偶发超时（合并工单 06 后评审修复扩展为全部 18 项测试串行）。
  - 渲染 PNG/树联合审计扩展到全部 148 张：每主题 4 屏 = **117 文字 / 59 边框区域**
    （library 27/25、preview 37/10、edit-palette 33/15、blocks 20/9），全 37 主题合计
    **4,329 文字 / 2,183 边框区域**（8 张书房子集仍为 234 / 118，与工单 04 一致）。声明对比度
    门槛保持 4.5/3.0；抗锯齿字形像素门槛：书房 8 张保持 ≥2.95:1，上游 35 主题 ≥2.0:1
    （37 主题实测最差 2.23:1、书房最差 3.63:1），以容纳上游 3:1 / 4.5:1 边界主题的细字在 CPU
    光栅器下无法达到满像素覆盖率；详见 §24 评审修复与实测记录。工单 04 的 37 preset 令牌/对比度/语法色/全表面/无障碍程序化审计保留。
- **本地校验**：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t05 CARGO_BUILD_JOBS=5 bash
  scripts/check.sh` 通过（`cargo fmt --check`、`cargo clippy --offline --all-targets -- -D warnings`、
  全部 **341** 项离线测试、`aarch64-linux-android` `cargo check`、Kotlin 109 classes；总耗时
  534 秒；`tests/headless_theme.rs` 18 项 281.59 秒）；`git diff --check` 干净。
- **快照验证**：未设 `AMARKDOWN_REGEN_SNAPSHOTS` 直接运行
  `cargo test --offline --test headless_theme theme_snapshot_baselines_match_png_and_tree`
  通过（208 秒，148 张逐字节一致）；`AMARKDOWN_REGEN_SNAPSHOTS=1` 全量生成通过（218 秒，
  写后精确树检查通过），并验证 148 张 PNG 尺寸、唯一哈希与渲染色板像素。
- **文档同步**：更新 `tests/snapshots/theme/README.md`（命名规则、148 张计数、场景表、
  regeneration、确定性与全量审计 4,329/2,183、工单 04 程序化审计上下文）、`README.md`
  （主题状态、模块/基线目录表、宿主环境变量 `AMARKDOWN_THEME_PRESET`、权威计数）、
  `docs/qa-process.md`（当前计数、回归门禁与发布清单 §23）、`docs/amarkdown-design.md`
  （新增工单 05 节与计数）、`docs/amarkdown-upstream-alignment.md`（路线与新增工单 05 节）、
  `docs/amarkdown-theme-instant-preview-design.md`（当前事实/风险计数）、本审计顶部权威计数
  与本 §23。历史审计段落保持原样；未改 `.scratch` 工单状态。
- **边界与未验证项**：不新增 Android 权限、依赖、CSS/WebView 或主题专属字体/布局；37 主题
  golden 生成/校验全离线（本地 Linux CPU 光栅器 + 钉住的 Rust 1.99.1 工具链/字体环境），CI
  若字体/工具链环境不同需按 README 重新生成；Android 真机 37 主题视觉/性能/键盘/触摸仍
  **UNVERIFIED**；全量 golden 测试约 3.5 分钟（CI 时长增加已记录）；自定义主题编辑器/JSON
  导入导出（06/07）与主题动效运行时（08/09）仍待后续。


## 24. 工单 05 两轴评审修复

- **评审报告**：`.scratch/theme-instant-preview/reviews/05-standards.md` 与 `05-spec.md`（固定点 `59008eb`，评审 `85951c9` / merge `07ce780`）。Spec 判 PASS（无阻塞/遗漏）；Standards 列 2 个 Medium（全量对比度阈值放宽无实测依据、CI 字体未固定）与 4 个 Low。
- **字形对比度门槛收紧并有实测依据**：`tests/headless_theme.rs::audit_rendered_png_and_tree` 现按主题类别区分：书房 8 张保持原始 **≥2.95:1**，35 套上游主题固定 **≥2.0:1**（不再对全部 148 张统一放宽到 `min(2.95, declared×0.40)`）；声明对比度检查保持 4.5/3.0/1.2。报告实测全 148 张最差：书房 **3.63:1**（`light-edit-palette.png`），上游 **2.23:1**（`upstream/dark/solarized-dark/blocks.png`），全部通过；测试注释、`tests/snapshots/theme/README.md` 与本节/§23 文案同步。审计报告额外输出每条 `min rendered glyph` 与最差值，便于后续复核。
- **本地/CI 字体环境固定**：`.github/workflows/ci.yml` 的 test/quality 作业固定 `ubuntu-24.04`；test 作业在构建前安装与本地基线一致的 `fonts-dejavu-core=2.37-8`、`fonts-droid-fallback=1:8.1.0r7-1~1.gbp36536b`，执行 `fc-cache -f` 并打印 `fc-match`；步骤名更新为 148 张主题快照。工作流仍未在本机实际执行（**UNVERIFIED**），已同步 `tests/snapshots/theme/README.md` 的重新生成环境要求。
- **测试环境变量与快照校验强化**：`tests/headless_theme.rs`、`tests/common/mod.rs` 与 6 个含本地 `run_cli` 的测试文件统一引用公开常量 `amarkdown::app::THEME_PRESET_ENV`（并移除继承的该环境变量，防止导出环境污染）；快照循环增加每个场景的 PNG 像素尺寸断言（library/edit-palette 390×844、preview 390×1420、blocks 390×700）。
- **文档措辞修正**：`README.md` 将书房 8 张基线的“since ticket 10”改为“相对工单 05 前 `59008eb` 逐字节一致”，并同步当前 148 张基线/4,329 文字/2,183 边框计数；本处不改变任何 PNG 基线、测试函数数（341）或生产行为。
- **验证**：`cargo fmt --check`、相关测试编译通过；收紧门槛后独立运行 `cargo test --offline --test headless_theme theme_snapshot_baselines_match_png_and_tree` 通过（187.09 秒，148 张逐字节一致）。完整 `scripts/check.sh` 将在与工单 06 合并后的集成结果中复验。


## 25. 工单 06：自定义主题编辑器收尾审计

- **本地校验**：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t06 CARGO_BUILD_JOBS=5 bash scripts/check.sh` 通过（`cargo fmt --check`、`cargo clippy --offline --all-targets -- -D warnings`、全部 **353** 项离线测试、`aarch64-linux-android` `cargo check`、Kotlin 109 classes；工单 06 分支基于 `59008eb`，当时仅含 8 张书房 PNG，合并工单 05 后的 148 张/双视口最终集成复验见 §26）；`git diff --check` 通过。
- **全量测试（工单 06 收尾快照）**：`cargo test --offline` 共 **353 个测试**全部通过（§22 的 341 项 + 工单 06 新增 12 项：`tests/headless_theme_editor.rs` 10 项、`tests/headless_a11y.rs::theme_editor_validation_warnings_and_delete_sheets_pass_accessibility_audit_in_both_themes` 1 项、`tests/settings_protocol.rs::theme_editor_validation_and_custom_collection_write_rules` 1 项）；既有 `tests/headless_theme_picker.rs` 8 项、`tests/headless_theme.rs`（工单 06 分支含 8 张书房 PNG 逐字节与 234 文字 / 118 边框审计；合并工单 05 后为全部 148 张主题 golden PNG 与 4,329 文字 / 2,183 边框审计，见 §26）原样通过。功能验收仍只走单一 headless 应用接缝（`tests/common` + `app_spec`/`app_with_state`），只断言 role/无障碍名称/可见文本/几何/焦点/键盘/真实设置存储字节/PNG；新测试不读取内部 element key 或私有状态，颜色断言来自 `StudyPalette`/测试自定义主题 fixture 输入色值（测试输入 hex 仅作自定义主题数据/新增值，不用于硬编码期望主题配色）。
- **模型与共享规则（`src/theme.rs`、`src/theme_editor.rs`、`src/settings.rs`）**：`theme::validate_custom_theme_name` 共享名称规则（非空、无首尾空白、无控制字符、≤64 Unicode scalar values、同类别的内置+自定义 preset 按与 `library::same_name` 一致的对称 Unicode `Fold` + `strings::LANG` 唯一；编辑排除自身 ID；内置名称保留；解析器 `custom_themes_from_json` 保持工单 03 的 ID/形状/色值严格校验与只按 ID 去重边界，重复同名由编辑器与后续导入副本规则处理）；`theme::is_opaque_hex_color` 严格 `#rrggbb`（拒绝短/长/alpha/空白）；`unique_theme_name` 生成带「副本」/递增后缀且不超 64 字符的类别内唯一名称；`next_custom_theme_id` 分配非保留且不重复的 `custom:N`；`CustomTheme`/版本化 JSON 集合路径保持不变，供工单 07 复用。`AppSettings::{upsert_custom_theme,delete_custom_theme,set_theme_slot_checked}` 保留内存变更、返回 store 结果；删除已选槽时同时回退并持久化对应类别书房 preset；`SettingsStore` 键/JSON 未改。
- **编辑器状态与校验（`src/theme_editor.rs`、`src/app.rs`）**：`ThemeEditorSession`/`ThemeEditorDraft` 持有名称/13 语义色/17 语法色的 `TextEdit` 缓冲区、模式（空白/复制/编辑）、类别、打开时 base palette/syntax、`show_errors` 与删除确认 ID。空白切换类别会重置为该类别书房 `StudyPalette`/syntax 并更新默认名称；复制继承当前生效主题（按有效外观解析槽）的类别/palette/syntax 并生成唯一副本名；编辑保持稳定 ID；恢复默认重置 30 个颜色字段到打开时 base；有效示例色对无效输入回退 base；对比度警告按既有阈值检查正文/次级/强调对 paper/canvas/accent_surface、on_accent/accent、code_ink 对 code_bg/code_highlight/diff_removed、code_muted/code_bg、全部 17 语法色/code_bg 与 border/paper ≥1.2，仅警告不阻断保存。`State` 负责打开/关闭/保存/删除/写失败非阻塞通知（`THEME_WRITE_FAILED`）。
- **UI（`src/library.rs`、`src/strings.rs`）**：主题选择浮层顶部新增可聚焦「从当前主题复制」（帮助文案）与「新建空白」（帮助文案），二者 `role=button`；自定义主题卡片在原 radio 卡片下追加「编辑主题：{name}」「删除主题：{name}」可聚焦按钮（内置卡片无此入口，原卡片名称/13 色板缩略/勾选结构不变）；`主题编辑器` `StudySheet` 为独立弹层（标题 heading level 2、关闭钮、可滚动字段区与固定底部「恢复默认/取消/保存」），包含名称、类别（空白为两个 `role=radio`「类别：浅色」「类别：深色」+ checked；复制/编辑显示固定类别文本）、实时示例卡（`role=region`「主题实时示例卡」：canvas 底、paper 卡与 border、标题/正文/次级文字、accent 按钮/on_accent、accent_surface 徽章、链接、列表、code_bg/code_highlight 代码块含 17 语法 token、diff_removed 行）与对比度警告/健康 `role=status`；字段错误在对应控件下方显示 `role=alert` 行内文案并将 `TextInput` 标记 `invalid`；删除从卡片进入独立确认 `StudySheet`（取消/确认删除/Esc/遮罩）。全部 zh-CN 文案集中在 `src/strings.rs`；保存不自动改槽（点击卡片应用；编辑已选 ID 保持槽位即时生效）；写失败关闭当前弹层/确认并在设置或选择浮层显示可读 `role=alert` 非阻塞提示；焦点归还：编辑器由复制/新建/编辑按钮打开，Esc/关闭/遮罩/保存归焦对应触发键，删除取消归焦删除按钮，确认删除后卡片已移除时焦点落到稳定的「从当前主题复制」按钮（`tx.focus_when_shown`），选择浮层/设置保持既有归焦行为。未新增弹层外菜单或网络/权限/依赖。
- **验收覆盖（单一 headless 应用接缝）**：`tests/headless_theme_editor.rs`（10 项）逐一覆盖：`blank_editor_has_all_fields_live_sample_reset_and_saves_a_custom_theme`（选择器两个自定义入口与内置无编辑/删除、空白编辑器全部 13+17 字段/类别/示例卡全部 token 颜色/健康状态、实时修改 canvas/ink/keyword、恢复默认、保存 JSON 真实字节与零槽位变更、卡片应用重绘设置与槽持久化）；`copy_uses_current_theme_inherits_category_and_cancel_paths_restore_focus`（复制当前书房浅色/当前深色自定义主题继承类别与 base、Esc/关闭/遮罩归焦与不保存、保存副本不改槽）；`invalid_name_and_colour_fields_show_inline_errors_without_partial_saves`（空名/首尾空白/超长/空色/8 位 hex/短 hex 行内报错且无半保存，修正后完整保存）；`duplicate_names_are_rejected_per_category_using_unicode_fold`（同类别自定义/内置重名、大小写 Fold、跨类别同名）；`live_contrast_warnings_are_non_blocking_and_blank_category_updates_palette`（文字/边框警告实时出现且仍保存，空白切换深色类别更新 base 并保存到深色分组）；`edit_renames_and_updates_custom_theme_while_preserving_id_and_slot`（编辑预填、取消不变、自名保存不冲突、重命名+改强调色保持 ID/槽/其他主题、归焦）；`edit_rejects_duplicate_same_category_name_without_overwriting`；`delete_confirms_cancels_with_focus_and_falls_back_selected_slots`（取消归焦、删除非选中不动槽、删除已选浅色立即回退并继续隐藏已删卡、删除已选深色延迟槽回退深色书房、集合 JSON 清空）；`custom_theme_persists_across_restart_and_write_failure_keeps_memory_with_notice`（跨重启读取/应用槽、写失败保存/删除均保留内存集合与槽并显示 `role=alert` 提示、持久存储未变）；`editor_fits_small_viewports_with_keyboard_scrolls_to_last_field_and_saves_by_keyboard`（390×844、360×640 含 300/240pt 键盘 inset 弹层在视口内、关闭/保存/名称可见、类别 radio 键盘 Return、真实触摸滑动可到末语法字段、聚焦输入、键盘 Return 保存归焦）。
- **无障碍与补充协议测试**：`tests/headless_a11y.rs::theme_editor_validation_warnings_and_delete_sheets_pass_accessibility_audit_in_both_themes` 在明暗两套主题审计选择器新动作、空白编辑器 dialog/heading/全部颜色 textbox/类别 radio/示例 region、名称空错误、文字+边框警告、带自定义卡片的悬停、删除确认 dialog/按钮、Esc 取消与关闭设置；`tests/settings_protocol.rs::theme_editor_validation_and_custom_collection_write_rules`（明确列为补充纯协议测试）覆盖名称形状/64 边界/对称 Fold 重名/内置保留/跨类别允许/颜色严格十六进制/唯一副本名与 ID/`upsert_custom_theme` 与 `delete_custom_theme` 的 JSON 往返与槽回退/失败 store 保留内存。
- **快照与文档**：工单 06 未重新生成书房 PNG；合并工单 05 后全部 148 张主题 golden PNG 逐字节不变（`theme_snapshot_baselines_match_png_and_tree` 未设 `AMARKDOWN_REGEN_SNAPSHOTS` 通过；8 张书房根文件与 140 张上游基线均不变；全量审计 4,329 文字 / 2,183 边框区域，书房子集 234/118）；`tests/snapshots/theme/README.md` 追加说明自定义主题编辑器/选择器新控件不在 4 屏基线场景中。同步更新 `README.md`、`docs/amarkdown-design.md`、`docs/amarkdown-upstream-alignment.md`、`docs/qa-process.md`、`docs/amarkdown-theme-instant-preview-design.md` 计数、本审计与 `docs/android-saf-manual-verification.md` §13 真机 UNVERIFIED 清单；`GLOSSARY.md` 既有 Theme editor/Custom theme/Settings store/Study theme 定义已覆盖本实现（无新术语）；未改 `.scratch` 工单状态。
- **范围边界与未验证项**：工单 06 只交付自定义主题创建/编辑/实时预览/警告/保存/重命名/删除/回退与本地集合持久化；工单 07 本地 `.json` 导入导出/SAF `ThemeFileIo` 桥与工单 08 主题动效运行时/控制未实现（仅复用现有版本化集合模型、副本命名/校验/ID 辅助）。无新增网络权限、依赖或主题专属布局/字体/背景/CSS；`tests/offline_audit.rs` 与 `tests/zh_cn_strings_audit.rs` 通过。Android 真机 SharedPreferences 持久化、软键盘/IME、TalkBack、触摸滚动与自定义低对比度主题视觉全部 **UNVERIFIED**。


## 26. 工单 06 两轴评审修复与合并后复验

- **评审报告**：`.scratch/theme-instant-preview/reviews/06-standards.md` 与 `06-spec.md`（固定点 `b693c09`，评审 `4f4893f` / merge `b7f1dfa`）。Spec 判 PASS（无阻塞/缺失）；Standards 为 Request changes：2 个 Medium（主题写失败提示不随关闭/切屏清理、审计引用不存在的 §26）与若干 Low（草稿/删除确认残留、`unique_theme_name` 边界、测试缺口与重复 helper）。
- **主题瞬态状态归入 AppSurface**：`ThemeEditorSession` 与主题写失败 `theme_notice` 从 `State` 移入 `src/surface.rs` 的 `AppSurface`；`close_all_overlays`、`close_settings`、`close_theme_selector`、`open_theme_selector` 与所有屏幕/阅读切换统一清空草稿、删除确认与提示。主题卡片选择先关闭选择器再 `set_theme_slot`，使槽写入失败提示仍显示在背后的设置面板；删除/保存失败在关闭选择器或设置后不残留。`ThemeEditorSession::open_delete_confirm` 只保留单一主题弹层状态，并实现 `Debug`；`ThemeEditorSession::clear` 同时清空 draft 与 delete confirmation。`AppSurface` 文档/行为保持公开只读访问，无新增权限/依赖。
- **名称边界修复**：`theme::unique_theme_name` 先剔除非首尾控制字符并 trim 再生成候选（含全空白/控制字符基名回退默认名），消除空白或控制字符导致的无限循环；`ThemeEditorDraft` 记录 `auto_name`，空白编辑类别切换只在该名称仍等于自动生成名称时重命名，不再覆盖用户输入的「未命名主题 …」名称（恢复默认仍重置颜色）。补充协议测试覆盖未 trim/控制字符/全控制字符基名。
- **测试补齐（扩展既有用例，测试函数总数不变仍为 353）**：`headless_theme_editor` 扩展演示：槽写入失败提示在设置中显示、关闭设置后消失且重开不复现；选择器关闭清除主题失败提示；屏幕切换清除草稿（重新打开为默认名并可保存）；编辑态恢复默认颜色；小屏 360×640+240pt 键盘下选择器动作、自定义卡片编辑/删除按钮与删除确认/取消几何，以及上游 Ayu Light 内置卡片无编辑/删除入口。`settings_protocol` 增加未 trim/控制字符 `unique_theme_name` 断言；`headless_a11y` 保持明暗主题编辑器无障碍审计。
- **文档与历史修正**：`docs/amarkdown-design.md` 将工单 03/04 历史验收行恢复为当时 341 项测试 / 8 张书房 PNG / 234 文字·118 边框，并另行说明工单 05/06 的 148 张 golden 与当前 353 项；`tests/settings_protocol.rs` 注释改引 §25，`tests/snapshots/theme/README.md` 改引 §25；本节补全此前缺失的 §26；其余当前计数保持 353 / 148 / 4,329 / 2,183。保留未改的 Low 判断项：`unique_theme_name`/Fold 比较与对比度阈值的小规模重复、系统外观复制与删除遮罩点击未单列测试（现有取消/焦点/明暗测试覆盖主路径）。
- **数学测试超时加固**：合并后首次完整 `headless_theme` 复验在并行测试线程争抢下偶发 `360x640 Tokyo Night (tokyo-night) preview math` 超时（Rune 数学沙箱 250ms 单公式时限，`pump_until_elements` 超时保护触发），而单个测试与独立串行重跑均通过。将其余测试也纳入同一 test-only `THEME_TEST_LOCK`：`tests/headless_theme.rs` 全部 18 项测试串行执行（替换原仅两个重测试加锁；§23 文案同步），重跑 18 项全部通过（245.48 秒，含 148 张 golden PNG 逐字节与 37 主题全表面/数学矩阵）。
- **合并后复验**：`cargo fmt --check`、`clippy --offline --all-targets -- -D warnings` 通过；全量离线测试 **353 项全部通过**（38 项单元 + 297 项其余集成 + 18 项 `headless_theme` 含 148 张 golden PNG 逐字节；测试函数数不变）；`cargo check --target aarch64-linux-android --offline` 与 Kotlin（6 应用 + 19 宿主源 → 109 classes）通过。原单次 `scripts/check.sh` 因本地工具调用 10 分钟上限被截断，按等价分片完成上述验证；148 张 PNG 与 8 张书房根基线未变，审计仍 4,329 文字 / 2,183 边框（书房子集 234/118）。真实 Android 设备 SharedPreferences、软键盘/IME、TalkBack、触摸滚动与低对比度视觉仍 **UNVERIFIED**。

## 27. 工单 07：主题 JSON 导入导出与 SAF 文件缝收尾审计

- **全量测试（工单 07 收尾 + 评审修复快照）**：全量离线测试 **369 项全部通过**（含 `tests/headless_theme.rs` 18 项与 148 张主题 golden PNG 逐字节、精确 PNG 树与 4,329 文字 / 2,183 边框审计，书房子集仍 234/118；无 `AMARKDOWN_REGEN_SNAPSHOTS`）。此前 `all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit` 在 `360x640 Tokyo Night (tokyo-night) preview math` 触发 250ms Rune 数学沙箱超时。**根因纠正**：后续在干净 `main`（不含新改动）复现该失败，确认并非单纯 tmpfs 双 target 内存压力，而是 dev/test 构建的 `wasmi` 解释器未优化，在 slower host/负载下超出 Rune 每公式 250ms 墙钟上限；`Cargo.toml` 新增 `[profile.dev.package.wasmi] opt-level = 3` 后，同一 `all_builtin` 用例稳定通过（约 37 秒，不触发 `pump_until_elements` 超时）。工单 07 新增 16 项：`tests/headless_theme_files.rs` 7 项、`tests/theme_file_protocol.rs` 7 项、`tests/saf_protocol.rs` 1 项、`tests/headless_a11y.rs` 1 项；`tests/wire_protocol.rs` 扩展既有 1 项不增测试函数数。功能验收仍只走单一 headless 应用接缝（`tests/common` + `app_spec`/`app_with_state`），只断言可观察 role/无障碍名称/可见文本/几何/焦点/键盘输入/真实设置存储字节/导出捕获字节/PNG。
- **版本化单主题 JSON schema（`src/theme_file.rs`、`src/strings.rs`）**：导出/导入文档为单一 JSON 对象，精确字段 `schema`（固定 `"amarkdown-theme"`，常量 `THEME_FILE_SCHEMA`）、`version`（当前 `1`，常量 `THEME_FILE_VERSION`）、`id`、`name`、`category`（`light`/`dark`）、`palette`（13 个 `StudyPalette` 语义色，顺序 `canvas/paper/ink/muted/border/accent/accent_surface/on_accent/code_bg/code_ink/code_muted/code_highlight/diff_removed`）与 `syntax`（17 个语法高亮色，顺序 `keyword/string/number/comment/type/function/property/punctuation/inserted/deleted/parameter/heading/link/operator/regex/attribute/variable`），全部颜色必须为不透明 `#rrggbb`（接受大写十六进制，导出统一小写）。`theme_file_to_json` 输出稳定 pretty JSON 且可无损再导入（`parse_theme_file_bytes` 逐字段还原 `CustomTheme`）。校验顺序与规则：原始字节 > `MAX_THEME_FILE_BYTES`（64 KiB，等长 64 KiB 允许）优先返回 `TooLarge`，随后严格 UTF-8（`InvalidUtf8`）、JSON 解析（`InvalidJson` 带行/列，拒绝尾随内容/非法转义等）、顶层非对象（`NotObject`）；顶层及 `palette`/`syntax` 每层拒绝重复字段（含 `\u006eame` 解码等价重复，报字段路径如 `name`、`palette.canvas`、`syntax.keyword`）、未知字段（含路径）、缺失字段（含路径）与错误类型（含路径）；随后严格校验 schema/version、类别、ID（非空、≤64 字节、无首尾/内部空白与控制字符、非内置保留 ID → `ThemeFileIdError::{Empty,TooLong,Shape,Reserved}`）、名称形状（复用 `theme::validate_custom_name_shape`：非空、已 trim、无控制字符、≤64 Unicode scalar values；内置同名允许作为文件内容，由导入阶段生成副本）与全部 30 个颜色字段（每个缺失/非法颜色返回具体字段路径 `palette.<key>`/`syntax.<key>`）。`ThemeFileError::message()` 将每类错误映射为 `src/strings.rs` 的具体可读中文文案（含字段路径/颜色中文标签/行列号/版本/非法类别值/ID 原因/名称原因），任何错误整体拒绝且不产生部分变化；`prepare_imported_theme` 对合法解析结果先按类别 `unique_theme_name`（同类别内置+自定义对称 Unicode Fold；`副本`/`副本 N` 递增且不超 64 字符）处理同名，再在自定义 ID 冲突时用 `next_custom_theme_id` 分配下一个 `custom:N`，否则保持文件 ID；`suggested_theme_filename` 清洗控制字符与 `/ \ : * ? " < > |`（替换 `_`）、折叠空白、修剪首尾点/空格/下划线并截断 48 字符，清洗为空回退 `amarkdown-theme.json`，集合内建议文件名按顺序大小写不敏感去重加 `-2`/`-3`。
- **导入/导出应用接线（`src/app.rs`、`src/surface.rs`）**：`State::with_theme_file_io` 注入唯一 `ThemeFileIo`；`import_theme_file` 仅在选择器打开且无挂起操作时启动，清旧提示后处理 `Cancelled`（无变化）、`Failed`（可读 alert：不可用/读取失败/过大）、`Opened(bytes)`（解析失败 alert；成功 `upsert_custom_theme` 并加入对应类别，写存储成功显示 `role=status`「已导入主题「{name}」」，写失败仍保留内存主题并显示既有 `role=alert`「设置写入失败，主题已在当前会话中生效。」）；不调用 `set_theme_slot`，导入主题不自动切换槽。`export_theme_file(id)` 取集合中当前保存的自定义主题（当前 13+17 色值）经 `theme_file_to_json` 导出，传入 `suggested_theme_filename` 与全部自定义主题计算清洗/唯一建议名；`Saved` → `role=status`「已导出主题「{name}」」、`Cancelled` 无提示、`Failed` → 可读 `role=alert`（不可用/写失败/通用失败）；`Pending` 与 Android 式异步结果由 `poll_theme_file` 在 `poll` 中轮询（`tx.wake_after(100ms)`），结果仅在选择器仍打开时应用。`AppSurface` 持有 `ThemeNotice { kind: Status|Alert, message }` 与 `ThemeFilePending { Open, Save { theme_name } }`；关闭选择器/设置、清空全部浮层、切换屏幕/阅读模式、重新打开选择器、打开编辑器/删除确认或开始新操作时清除提示与挂起操作，避免旧结果/提示残留与选择器+编辑器重复渲染同名 `theme-notice` 行。选择浮层提示行固定在标题/动作区与滚动列表之间（导入/导出即时可见）。
- **平台缝与 Android SAF 桥（`src/theme_file.rs`、`src/android.rs`、`src/wire.rs`、`android/src/dev/amarkdown/{SafBridge,Wire,MainActivity}.kt`、`docs/android-wire-protocol.md`）**：`ThemeFileIo` trait 定义 `open()`/`save(suggested_name, bytes)`/`take_open_result()`/`take_save_result()` 返回 `ThemeFileOpenOutcome::{Cancelled,Pending,Opened(Vec<u8>),Failed(ThemeFileIoError)}` 与 `ThemeFileSaveOutcome::{Cancelled,Pending,Saved,Failed}`（错误 `Unavailable/Failed/ReadFailed/WriteFailed/TooLarge`）；host/headless 默认 `UnavailableThemeFileIo`，tests/common 提供可队列同步/延迟结果并捕获建议文件名+字节的 `FakeThemeFileIo`。Android 在既有 `SafBridge` 扩展 `openThemeFile`/`takeThemeOpenStatus`/`takeThemeOpenBytes`/`saveThemeFile`/`takeThemeSaveStatus`：`ACTION_OPEN_DOCUMENT` 与 `ACTION_CREATE_DOCUMENT`（`CATEGORY_OPENABLE`、`application/json`、`EXTRA_TITLE`、单文档读/写授权），无新增存储权限；新请求码 `REQUEST_THEME_OPEN = 0x5242`、`REQUEST_THEME_SAVE = 0x5243`（既有 `REQUEST_PICK_TREE=0x5240`、`REQUEST_PICK_IMAGE=0x5241`；均避开 Rune `0x5255..=0x5267`），`MainActivity.onActivityResult` 先路由并以 `super` 保留 Rune 请求码。读取同步有界于 `MAX_THEME_FILE_BYTES = 64 * 1024`（与 Rust `theme_file::MAX_THEME_FILE_BYTES` 同步，超限 `too_large`；EOF 正常、I/O 异常 `read_error`、取消 `cancelled`）；保存写入复用 `writeAndSync`（flush + `fd.sync`），取消不写、失败对刚创建的新文档尽力 `deleteDocument` 清理并返回 `write_error`，从不覆盖已有文档；请求 token 防止过期后台结果覆盖新请求。`src/wire.rs` 新 `theme_file` 模块与 `Wire.kt` 的 11 个 `THEME_FILE_*` 字面量一一对应；Rust 纯映射 `parse_theme_file_launch`/`parse_theme_open_status`/`parse_theme_save_status` 将已知码映射为上述枚举、未知/大小写不符码安全失败为 `Failed`/`ReadFailed`/`WriteFailed`；`AndroidThemeFileIo` 经 JNI（`SafBridge` 同 class）实现 `ThemeFileIo`。`wire_protocol` 测试额外校验四个 SAF 请求码互异且全部位于 Rune 区间之外，`REQUEST_THEME_OPEN/SAVE` 与 Rust 常量一致，`MAX_THEME_FILE_BYTES` 等于 Rust 64 KiB。`tests/offline_audit.rs` 保持无权限/无网络依赖断言通过。
- **UI（`src/library.rs`、`src/strings.rs`）**：主题选择浮层动作列固定两行（原有「从当前主题复制」「新建空白」行 + 全宽「导入主题」按钮，可聚焦、`role=button`、名称与帮助文案集中在 `src/strings.rs`）；自定义主题卡片动作行追加「导出主题：{name}」可聚焦按钮（内置主题仍无导出/编辑/删除）；自定义主题卡片保持原有 radio 名称/色板缩略/checked 结构。选择浮层提示行 `theme_notice_row` 按 `ThemeNotice.kind` 输出 `role=status` 或 `role=alert`、可读名称及可见文本、不抢焦点；打开编辑器/删除确认清旧提示避免重复同名行。全部新文案（导入/导出按钮及帮助、已导入/已导出模板、读/写/选择器失败、主题文件 schema/字段/类型/颜色/ID/名称/版本/类别/过大/UTF-8/JSON 错误）位于 `src/strings.rs`，通过 `tests/zh_cn_strings_audit.rs`。
- **验收覆盖（单一 headless 应用接缝）**：`tests/headless_theme_files.rs`（7 项）逐一覆盖：`import_and_export_round_trip_through_selector_with_notice_lifecycle`（导入按钮角色/名称/帮助/焦点、成功 `role=status`、导入主题卡片 unchecked 且当前书房槽 checked、集合真实存储字节与输入主题完全一致、浅/深槽键未写、关闭/重开选择器清除提示、点击卡片后才写槽并按导入 canvas 重绘、导出自定义卡片捕获清洗建议名与完整可再导入字节、成功提示、关闭清除、全新集合重新导入还原完全一致主题）；`pending_theme_file_results_are_polled_without_losing_in_memory_state`（延迟 open/save 先 pending 无部分变化，补全结果后导入/导出提示与集合正确）；`same_name_imports_get_incrementing_copy_names_and_never_overwrite`（同名+同 ID 连续导入生成「极光 副本」「极光 副本 2」与不同新 ID、原主题字节/颜色不变、输入新颜色生效、内置名「书房浅色 副本」、槽键仍无写入）；`invalid_unreadable_cancelled_and_oversized_imports_leave_existing_themes_untouched`（取消、读取失败、选择器不可用、平台 too_large、非法 UTF-8、>64 KiB、缺失/未知/重复字段、非法颜色/类别/版本/schema/名称/内置 ID、畸形 JSON 共 16 个场景：每项显示具体可读 alert 或取消无 alert，现有集合字节不变、现有卡片保留、拒绝主题不出现、槽不变）；`import_settings_write_failure_keeps_theme_in_memory_and_notifies`（写失败导入卡片仍在内存、store 未变、显示 `THEME_WRITE_FAILED` alert、不显示成功 status；恢复后下一次导入将两项一并持久化）；`export_uses_current_colours_sanitized_unique_default_filenames_and_handles_failures`（导出写失败 alert 不改存储/无成功 status、取消无提示、建议文件名无非法字符且 `.json`、导出字节解析等于原主题、跨类别同名清洗冲突得到不同建议名、空清洗名回退 `amarkdown-theme.json`、编辑并保存 canvas 颜色后再导出使用新颜色且 ID/名称/语法保持、集合更新）；`import_export_keyboard_focus_geometry_and_notices_fit_small_viewports`（390×844、360×640、390×844+300pt、360×640+240pt 键盘 inset：选择浮层/导入按钮/自定义卡片导出按钮/导入成功与导出成功提示均在可见视口内，聚焦 import/export 按键盘 Return 触发 fake open/save，Esc 关闭选择器清提示并归焦设置「主题」入口）。
- **无障碍与补充协议/schema/wire 测试（审计列出的补充测试）**：`tests/headless_a11y.rs::theme_file_import_export_actions_and_notices_pass_accessibility_audit_in_both_themes` 明暗两主题审计选择器导入/导出自定义动作名称与可聚焦、导入成功 status、导入读取失败 alert、导出成功 status、导出写失败 alert、关闭后清除提示与全场景无 a11y 违规；`tests/theme_file_protocol.rs`（7 项，补充纯协议/schema 测试）：`theme_file_schema_roundtrips_all_fields_and_uses_versioned_schema`（精确 7 字段/13+17 顺序/`#rrggbb`/亮暗往返/大写 hex 归一）、`theme_file_rejects_missing_unknown_duplicate_and_wrong_type_fields`（顶层与 palette/syntax 全部缺失字段、未知字段、重复字段含 `\u` 转义等价、顶层与颜色/卡片错误类型、非对象根）、`theme_file_rejects_invalid_colours_in_every_palette_and_syntax_field`（全部 30 字段 × 10 种非法颜色 + 中文字段/标签错误文案）、`theme_file_rejects_schema_version_category_id_and_name_rules`（schema/version/类别/ID 8 种非法/名称 6 种非法/64 字符名称与内置同名允许）、`theme_file_enforces_64_kib_limit_utf8_json_syntax_and_error_messages`（64 KiB 整/超 1 字节、UTF-8/超限优先、malformed JSON 行/列、错误文案模板）、`imported_theme_names_copy_increment_and_ids_collide_safely`（副本递增/ID 稳定与冲突分配/跨类别同名/Unicode case Fold/内置名/64 字符截断/占用 ID 确定性）、`export_suggested_filename_is_sanitized_default_and_unique`（非法字符清洗、空清洗默认、跨类别同名去重确定性、长名截断唯一）；`tests/saf_protocol.rs::theme_file_wire_status_codes_map_known_and_unknown_safely`（launch/open/save 已知状态与未知/大小写码安全映射）；`tests/wire_protocol.rs::wire_constants_match_kotlin_sources_and_input_cap` 扩展校验 44 个 Wire.kt 字符串常量、四个 SAF 请求码唯一且避开 Rune 区间、`THEME_FILE_REQUEST_*` 与 Rust 常量一致、`MAX_THEME_FILE_BYTES` 与 Rust 64 KiB 一致。
- **验证与文档**：`bash scripts/check.sh` 的 `cargo fmt --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`（369 项全部通过，含 `headless_theme` 18 项与 148 张主题 golden PNG 逐字节，无 `AMARKDOWN_REGEN_SNAPSHOTS`）全部通过；`cargo check --target aarch64-linux-android --offline` 通过；`bash scripts/kotlin-check.sh` 通过（6 应用 + 19 Rune 宿主 Kotlin 源 → 113 classes）。同步更新 `README.md`、`docs/amarkdown-design.md`、`docs/amarkdown-upstream-alignment.md`、`docs/qa-process.md`、`docs/amarkdown-theme-instant-preview-design.md` 计数、本审计 §27–§28、`GLOSSARY.md`（新增 Theme file / Theme file IO）、`tests/snapshots/theme/README.md`、`docs/android-wire-protocol.md` 与 `docs/android-saf-manual-verification.md` §14 真机 UNVERIFIED 项；评审报告归档 `.scratch/theme-instant-preview/reviews/07-{standards,spec}.md`，工单 07 标记 `resolved`。
- **范围边界与未验证项**：工单 07 只交付自定义主题本地 `.json` 导入导出、严格 schema 校验、副本命名/ID 冲突处理、单一 `ThemeFileIo` 缝与 Android SAF 文件桥；工单 08 主题动效运行时/控制与后续即时预览工单未实现。无新增网络/存储权限、依赖、CSS/WebView 或主题专属布局/字体；`tests/offline_audit.rs`、`tests/zh_cn_strings_audit.rs` 通过。Android 真机文件选择器（`ACTION_OPEN_DOCUMENT`/`ACTION_CREATE_DOCUMENT`）、新建文档写入/失败清理、SAF URI 授权、SharedPreferences 持久化、软键盘/IME、TalkBack、触摸滚动与导出文件在真实 Provider 上的行为全部 **UNVERIFIED**。

## 28. 工单 07 两轴评审修复与合并后复验

- **评审报告与结论**：`.scratch/theme-instant-preview/reviews/07-{standards,spec}.md`（固定点 `ad10f9a`，评审 `ad10f9a..b956279`）。Spec PASS、无阻塞/功能缺失（6 条验收全实现），Standards 判 PASS 但指出 High/Medium/Low 文档与标准问题；两者共同指出审计 §27/QA 将数学超时误记为不可解释 flake、31 个 prism 来源与 A5 等历史内容、以及本次修复项。
- **High 验证真实性与资源诊断**：`all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit` 的超时最初归因为 `/tmp` tmpfs 双 target 内存压力；后续在干净 `main` 复现并纠正为 dev/test 未优化 `wasmi` 解释器越过 Rune 250ms 数学沙箱时限，已通过 `Cargo.toml` `[profile.dev.package.wasmi] opt-level = 3` 修复（同一用例约 37 秒稳定通过）；全量 369 项通过。`docs/qa-process.md` 同步根因与修复说明。
- **Medium 写入/错误回显**：`SafBridge.kt::writeAndSync` 由 `openFileDescriptor(uri, "w")` 改为 `"rw"` 并先检查 `statSize <= 0`（非空/已存在内容拒绝写入、不截断），写后 flush + `fd.sync`；代码块 `openThemeFile`/`saveThemeFile` 使用请求 token，取消分支只在 token 匹配时写状态/清字节，避免旧请求结果覆盖新状态。`src/theme_file.rs` 新增 `safe_echo`：JSON 派生字段/值中的控制字符替换为空格、trim 并截断 32 字符后再拼错误提示，保证错误行不撑破布局/不注入控制字符；导入/导出文件名去重从 `to_lowercase` 改为 `theme::folded_names_equal` 的完整 Unicode `Fold`（`Straße` 与 `STRASSE` 视为同名而生成 `-2`），`theme::folded_names_equal` 提为 `pub(crate)`。
- **Low 健壮性与覆盖**：`saf_protocol`/`theme_file_protocol` 增加回显与 Fold 断言；`headless_theme_files` 的 pending 测试扩展“关闭选择器取消挂起 + 迟到结果被忽略 + 重开后可正常导入”恢复路径，几何测试增加 360×640+240pt 键盘深色主题场景；`scripts/coverage.sh` 将新纯逻辑模块 `theme_file.rs` 纳入 12 核心模块（11 可执行 + `wire.rs` N/A）门槛，同步 `.github/workflows/ci.yml` 步骤说明、README、AGENTS、docs/qa-process、审计与 wire/手动清单；`SafBridge.kt`/wire/手动清单补充 `statSize`、token 与 UNVERIFIED 说明；工单 07 两轴报告归档并标记 `resolved`。规范/协议测试补充见 `tests/theme_file_protocol.rs`（错误回显/文件名折叠）与 `tests/headless_theme_files.rs`（生命周期/深色几何）。
- **名称解释（Spec 评审 Low）**：导入 `name` 首尾空白由共享自定义名称形状规则整体拒绝（`ThemeNameError::Untrimmed`，`tests/theme_file_protocol.rs` 与 `tests/headless_theme_files.rs` 覆盖）；因所有合法导入名称本身已 trim，同名比较沿用对称 Unicode `Fold`（`theme::folded_names_equal`），即大小写折叠 + 已 trim 名称等价。
- **范围边界与未验证项**：无新增网络/存储权限、依赖、CSS/WebView、主题专属布局/字体或新 UI 测试接缝；Android 真机 `ACTION_OPEN_DOCUMENT`/`ACTION_CREATE_DOCUMENT`、写入 `statSize`/encrypted provider、SharedPreferences、软键盘/IME、TalkBack、触摸滚动与真实 Provider 行为全部 **UNVERIFIED**。

## 29. 工单 08：主题动效运行时与控制面收尾审计

- **范围与交付**：按用户确认的原生轻量范围实现 `src/theme_motion.rs` 与 `ThemeFeaturedMotion`/`ThemeOrnament`（`src/theme.rs`）：工单 08 仅接入首套 featured 内置主题松风明月（`pine-ink`，浅色）；渲染文档表面（当前预览 + 阅读模式，后续即时预览复用同一层）绘制静态松枝 SVG 装饰（`assets/theme-motion/title-branch.svg`，1,228 字节，自绘项目资产，与原型 `prototypes/theme-motion/assets/title-branch.svg` 相同，`include_bytes!` 内嵌，无第三方内容/许可或网络依赖、无新权限/依赖/CSS/WebView）与 30 fps Rune `El::looping` 受控循环子树：Gentle 标题装饰 7 花瓣（`LoopSpec::sequence` 错峰）+ 2 雾斑（`LoopSpec::opacity`）+ 1 轨道旋转（`LoopSpec::rotation`）与光点脉冲；Full 追加 24 个文档左右边缘粒子 + 4 边缘雾斑，全部颜色取主题 `StudyPalette` 的 `accent`/`accent_surface`/`muted`；不承诺上游 CSS mask/clip-path/offset-path/SVG dash/canvas 像素级还原；其余 16 套 featured 主题留给工单 09，非 featured/书房/自定义主题保持静态。
- **运行时与保护（`src/theme_motion.rs`、`src/app.rs`、`src/settings.rs`、`src/theme.rs`）**：`ThemeMotionPlan::{Static,Frozen{full},Active{full}}` 与纯 `plan(featured, settings, MotionContext)`（拆为 `static_gate`/`should_freeze` 小助手，所有改动函数 CC ≤10）；`ThemeMotionRuntime` 记录焦点/可见性（`State` 生命周期钩子传入）、`sync_document` 在文档源变化时缓存 UTF-8 字节/Unicode scalar 计数（而非每帧计数）、`note_input` 设置 1.5 s 截止并每次输入重置、`clear_typing_pause` 清除、`clear_document` 在无文档时同时清缓存计数与输入暂停、`poll_typing_state` 纯状态转移（`TypingPoll::{Idle,Pending(due),Cleared(changed)}`）实现到期/关闭保护清除，`poll_typing` 仅薄封装 `Tx::wake_at_key` 带键唤醒；`State::poll` 轮询到期并注册唤醒，文档打开/切换时同步缓存并清除旧输入暂停；`view::preview`（预览/阅读共用）每帧计算计划并把 `theme_motion::preview_decor` 插入预览/阅读共用的纸卡。`on_key` 记录输入但返回 `false` 不消耗键（经 `State::theme_motion_input_pending` 由下一帧 `poll` 提交重绘并注册唤醒），只保留阅读模式 Escape 的 `true`；`on_ime` 与编辑变化路径继续记录输入。`Static` 仅静态装饰（不挂载循环）；`Frozen` 循环保持相位，仅动效子树 `El::time_scale(0.0)`（输入/UI 不冻结，不挂载于非渲染表面）；`Active` 运行；`Off`/非 featured/非渲染表面/大文件（默认开，≥65,536 字节或 ≥30,000 字符）/系统减弱动效（默认尊重，`Cx::system_reduced_motion()`，headless 测试经 `Runtime::set_system_reduced_motion(true)` 模拟）直接 `Static`；`ThemeMotionSettings` 类型、键与常量 `MOTION_LARGE_FILE_BYTES=65,536`、`MOTION_LARGE_FILE_CHARS=30_000`、`MOTION_TYPING_PAUSE_SECONDS=1.5` 及逐字段加载/回退辅助由工单 03 在 `src/settings.rs` 预置，工单 08 新增五个 `AppSettings` setter（写失败保留内存选择、不显示单独提示，与换行/外观等普通设置一致）及 `State` 封装/UI/运行时接线；缺失/非法值逐字段回退 Gentle 与四保护开，未触碰键不写回；无新 Cargo 依赖。
- **设置 UI 与无障碍（`src/library.rs`、`src/strings.rs`）**：设置面板「代码块自动换行」之后新增「主题动效」区：说明行取 `strings::SETTINGS_MOTION_NOTE`（仅 featured 内置主题在预览与阅读中显示装饰动效；编辑器、设置与缩略图保持静态）、`role=radio` 三档「轻柔（Gentle）」「完整（Full）」「关闭（Off）」（带 checked/unchecked 状态；radio 无额外帮助文案）、四个默认 `checked` 的 `role=switch`「尊重系统减弱动态效果」「输入时暂停动效」「后台时暂停动效」「大文件禁用动效」（各带 `strings::MOTION_*_HELP` 帮助文案），样式/颜色仅取 `StudyTheme`/`StudyPalette`；控件可聚焦、键盘 Return 激活（测试覆盖）、Escape/遮罩关闭并归还焦点；所有新 zh-CN 文案集中在 `src/strings.rs`，由 `tests/zh_cn_strings_audit.rs` 审计；无硬编码期望主题 hex。
- **验收覆盖（单一 headless 应用接缝 `tests/headless_theme_motion.rs`，8 项）**：`settings_motion_controls_defaults_a11y_keyboard_and_viewport_geometry`（390×844 明/暗、360×640 及 390×844+300pt、360×640+240pt 键盘 inset：设置入口、滚动到动效区、dialog 与全部 radio/switch 均在可见视口内、默认 radio 轻柔 checked、四 switch checked/名称/帮助/可聚焦、radio 键盘切换与持久化写入、键盘 Return 切 switch 写存储、各场景 `assert_a11y_clean` 无违规；新增设置控件的 palette-only 令牌审计由既有 `all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit` 的 37 preset 设置表面审计覆盖）；`settings_motion_persist_across_reopen_and_invalid_values_fall_back_per_field`（非法/缺失/空白/跨字段逐项回退，真实 `SettingsStore` 写入与跨重启读取，写失败保留内存选择）；`featured_motion_runs_on_preview_and_reading_with_gentle_full_and_static_artwork`（预览/阅读动效运行、Full 粒子数多于 Gentle、Off 静态装饰仍在且无循环、装饰子树仅 `role=presentation` + `a11y_hidden`、`rt.animating()` 与姿态推进证据）；`motion_is_static_on_non_featured_study_custom_and_non_preview_surfaces`（非 featured 上游浅色 `ayu-light`/深色 `dracula` 在匹配外观下断言画布解析为各自 preset 色板而非书房；书房浅/深、自定义浅/深静态；库/设置/主题选择器/源码编辑器静态；返回预览恢复）；`reduced_motion_defaults_static_and_disabling_protection_resumes_loops`（系统减弱动效默认静态但静态装饰保留；关闭尊重保护后循环恢复；重新开启保护后再次静态且保留静态装饰）；`typing_pauses_only_motion_resumes_after_1_5s_and_resets_deadline`（输入后循环保持相位冻结，未处理按键不被消耗且界面按钮保持可交互——只读预览无文本编辑器、源码编辑器无动效；1.5 s 后恢复，新输入重置截止，保护关闭时不冻结；切换文档清除旧输入暂停使新文档立即运行）；`background_focus_and_visibility_pause_and_resume_motion`（失焦/不可见暂停且保持相位，恢复焦点/可见后继续，关闭保护后不再暂停）；`large_files_disable_motion_at_byte_and_character_thresholds_and_below_run`（65,536 字节=禁用、65,535=运行；30,000 字符=禁用、29,999=运行；关闭保护后大文件运行；仅静态装饰）；测试均经 `tests/common` 启动/真实设置存储/headless 运行，不读内部 element key/私有状态，主题颜色来自 `StudyPalette`/`StudyTheme` 或自定义主题输入值，文件写入仅临时目录。
- **补充协议/逻辑测试（审计列出）**：`tests/theme_motion_protocol.rs`（5 项：`large_document_thresholds_match_utf8_bytes_and_unicode_scalars`、`runtime_caches_document_counts_and_typing_deadline`、`motion_plan_covers_intensity_protections_and_surfaces`、`only_featured_builtin_presets_carry_motion_and_study_custom_stay_static`、`self_authored_ornament_asset_is_tiny_and_embedded`）覆盖 64 KiB/30,000 阈值含多字节 Unicode 与边界、`ThemeMotionRuntime` 计数缓存与 `clear_document` 清除暂停、`note_input` 截止重置及 `poll_typing_state` 纯状态转移（Pending 保持/到期 Cleared/关闭保护 Cleared/Idle；实际 `Tx::wake_at_key` 循环恢复由 `tests/headless_theme_motion.rs::typing_pauses_only_motion_resumes_after_1_5s_and_resets_deadline` 证明）、计划矩阵（强度/四保护优先级/表面/焦点可见性）、37 preset 仅 featured 带 descriptor 且书房/非 featured/自定义静态、资产 1,228 字节/`<svg ` 前缀/UTF-8/内嵌常量（许可归属记录在本文档与研究笔记，不由该测试解析断言）；`tests/settings_protocol.rs`（既有 `theme_slot_and_motion_defaults_roundtrip_enum_values`、`app_settings_loads_theme_slots_custom_themes_and_motion_per_field` 与工单 08 新增 `theme_motion_setters_persist_each_key_and_keep_memory_on_write_failure`）覆盖五键默认/序列化/逐字段回退/写失败内存保留与未触碰保护键不写回；`tests/headless_settings.rs` 既有滚动 helper 因设置面板新增动效区而改为循环滚动到「代码块自动换行」开关可见（仅测试辅助，不改变产品视觉语义）；既有 `tests/headless_theme.rs::theme_controls_exist_only_in_the_settings_dialog` 的设置面板 switch 计数断言由 1 更新为 5（1 换行 + 4 动效保护，测试函数数不变）。
- **快照策略与结果**：148 张主题 golden PNG 中 146 张逐字节不变（8 张书房根文件全部不变 + 138 张上游不变）；仅 `upstream/light/pine-ink/preview.png` 与 `upstream/light/pine-ink/blocks.png` 有意重新生成——松风明月预览/块场景现在含静态松枝装饰与 Gentle 动效起始相位（快照虚拟时钟不推进，`--at` 默认 0），library/edit-palette 无渲染文档表面保持原样。`blocks.png` 共 12,522 个变化像素全部位于卡片顶部装饰区域 y=93..202（x=173..368）；`preview.png` 共 12,039 个变化像素：12,029 个位于 y=93..202，另有 10 个位于内嵌夹具 PNG 图像内部的 y=1225（x=41,42,43,113,114,115,118,119,120,121，单通道 1 级取整差异，例如 (203,204,184)→(203,203,184)）。评审定位：删除/保留纸卡外层 `.clip_rounded(18.0)` 对输出无像素影响（`preview_decor` 装饰根自身已 `clip_rounded(17.0)`，该外层裁剪为冗余并已移除）；10 像素差异也不是裁剪或布局偏移，而是 Rune headless 渲染器在卡片内先绘制静态装饰 `Pixels` 图像元素、后绘制内嵌 fixture PNG 时的缩放取整顺序副作用——CLI 单场景复验：禁用整个装饰、仅解码不绘制、仅保留装饰根元素均与 8bd29ff 逐字节一致（0 差异），仅保留静态松枝图像即重现该 10 像素，将装饰移到 doc 之后绘制也消除该 10 像素（但会改变装饰与正文的叠放层次，因此不采用），元素树/布局/其余像素均无变化。`theme_snapshot_baselines_match_png_and_tree`（未设 `AMARKDOWN_REGEN_SNAPSHOTS`）逐字节验证全部 148 张、精确 148 张 PNG 树与 148 张字节唯一，全量 4,329 文字 / 2,183 边框对比度审计与色板 token 审计继续通过（装饰位图 `role=presentation`/`a11y_hidden` 无文本，元素树颜色均取 `StudyPalette`）；`tests/snapshots/theme/README.md` 记录 2 张重生成理由、精确像素区域与根因。
- **验证与环境**：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t08 CARGO_BUILD_JOBS=5 bash scripts/check.sh` 通过（`cargo fmt --check`、`cargo clippy --offline --all-targets -- -D warnings`、全量 **383** 项离线测试 0 失败、`aarch64-linux-android` `cargo check`、Kotlin 113 classes）；`git diff --check` 通过。工单 08 新增 14 项测试（`tests/headless_theme_motion.rs` 8 + `tests/theme_motion_protocol.rs` 5 + `tests/settings_protocol.rs` 1），既有 369 项全部通过。
- **范围边界与未验证项**：工单 08 只接入 1 套 featured 主题（松风明月）与共享运行时/设置/保护/静态降级；其余 16 套 featured 主题及其逐主题素材/近似清单（工单 09）、后续即时预览表面与即时预览编辑（后续工单）未实现。不新增网络/存储权限、依赖、CSS/WebView、外部字体或主题专属布局；`tests/offline_audit.rs`、`tests/zh_cn_strings_audit.rs` 通过。Android 真机 FPS/帧调度/内存/电量/前后台生命周期/系统减弱动效信号/软键盘与 TalkBack/浅深主题与可变字号视觉全部 **UNVERIFIED**（`docs/android-saf-manual-verification.md` §15）。

- **两轴评审修复（`fix/08-review`，基线 `8bd29ff`/合并 `58bfdfc`）**：Standards/Spec 报告归档 `.scratch/theme-instant-preview/reviews/08-{standards,spec}.md`，工单 08 标记 `resolved`。
  - **H1 CRAP**：`plan()` 拆为 `static_gate`/`should_freeze`，`build_motion_layer()` 拆为 `motion_layer_shell`/`add_haze_blobs`/`add_orbit`/`add_title_petals`/`add_full_edge_particles`/`add_full_edge_haze`；`view::preview()` 抽 `preview_meta_row`/`preview_floating`。`cargo-crap 0.13.0` + `cargo-llvm-cov 0.9.4` 全量 LCOV 结果：68 个改动函数 0 个 CRAP >10，最高 CC 7；`src/theme_motion.rs` **100.00%（307/307）**、`preview` CC 7/覆盖 100%、`on_key` CC 6/覆盖 93.8%；`quality/crap-baseline.json` 审查刷新为 1,011 条后 `scripts/crap-gate.sh --base 8bd29ff` 输出 `OK: changed functions <= 10 and no baseline regression`。
  - **H2 文档可执行**：（a）`settings_motion_controls_defaults_a11y_keyboard_and_viewport_geometry` 扩展 390×844+300pt 与 360×640+240pt 键盘 inset，断言 dialog/radio/switch 全部位于可见视口，且 scroll helper 改为双向小步滚动；（b）所有文档改为实际标签「轻柔（Gentle）/完整（Full）/关闭（Off）」并明确帮助文案仅由四个 switch 携带；（c）`reduced_motion_defaults_static_and_disabling_protection_resumes_loops` 重新开启尊重保护并再次断言静态与静态装饰保留；（d）`ThemeMotionRuntime::poll_typing_state` 抽为无 `Tx` 纯状态转移（`TypingPoll::{Idle,Pending,Cleared}`），`runtime_caches_document_counts_and_typing_deadline` 扩展覆盖截止重置/Pending/到期/关闭保护清除/`clear_document`，文档把默认/解析/回退归到 `tests/settings_protocol.rs`+headless、循环 API 归到 `tests/headless_theme_motion.rs`；（e）修正 `Env::reduced_motion()` → `Cx::system_reduced_motion()`（headless 经 `Runtime::set_system_reduced_motion(true)`），并注明 `ThemeMotionSettings` 类型/常量/键/加载回退由工单 03 预置、工单 08 新增 setter/UI/运行时接线；（f）手动清单改为「写失败内存选择生效、不弹单独失败提示（与普通设置一致；主题槽/文件写入才显示既有主题提示）」。
  - **M1 快照**：148 张 PNG 中 146 张逐字节不变；`blocks.png` 12,522 个变化像素全在 y=93..202；`preview.png` 12,039 个变化像素（12,029 在 y=93..202 + 内嵌夹具图 y=1225 的 10 个单通道 1 级取整像素）。移除冗余纸卡外层 `.clip_rounded(18.0)` 无像素影响；CLI 变体复验（禁用装饰/仅解码/仅根元素均与 `8bd29ff` 0 差异；仅静态松枝图像重现 10 像素；装饰移到 doc 后绘制也消除但改变叠放层次，不采用）确认根因是 Rune headless 渲染器先绘制装饰 `Pixels` 图像后缩放内嵌 PNG 的顺序副作用，已在 `tests/snapshots/theme/README.md` 详尽记录精确像素与根因。
  - **M2 覆盖门禁**：`scripts/coverage.sh` targets/注释、`.github/workflows/ci.yml` 步骤名、README、AGENTS、docs/qa-process 与审计计数统一为 13 核心模块 = 12 可执行 + `wire.rs` N/A；本机全量 `scripts/coverage.sh`（`cargo-llvm-cov 0.9.4` + LLVM 23，全量 **383** 项测试通过）12 个可执行模块全部 ≥80%，`theme_motion.rs 100.00% (307/307)`。
  - **M3/M4/M5 与 Spec Low**：非 featured 负例改为匹配外观（`ayu-light` 浅色 / `dracula` 深色）并断言画布解析为各自 `StudyPalette`（非书房），补充自定义深色静态；`on_key` 记录输入但返回 `false`（Escape 阅读退出仍 `true`），通过 `State::theme_motion_input_pending` 让下一帧 `poll` 提交重绘并注册 wake，`clear_document`/`open_note` 清除旧输入暂停，扩展输入测试覆盖切换文档清除暂停，既有 `headless_reading`/`headless_editor`/`headless_library_*` 全量通过；仅扩展现有测试函数（不新增测试函数数），全量总数仍 **383** 项；审计头更新为 383 / §23–§29；手动清单 §11 改为现在时并交叉引用 §13/§15；L1 改为「未处理按键与界面按钮保持可交互（只读预览无文本编辑器；源码编辑器无动效）」；L3 首次同步 SVG 解码宿主约 1 ms/Android UNVERIFIED 记入本审计、研究笔记与手动清单 §15。
  - **本机验证**：`cargo fmt --check`、`git diff --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo check --target aarch64-linux-android --offline`、`bash scripts/kotlin-check.sh`（6 应用 + 19 Rune 宿主源 → 113 classes）全部通过；全量 383 项测试在 `scripts/coverage.sh` 下通过（含 `headless_theme` 18 项与 148 张 golden 逐字节、无 `AMARKDOWN_REGEN_SNAPSHOTS`），`scripts/crap-gate.sh --base 8bd29ff` 通过；`tests/headless_theme_motion.rs`/`tests/theme_motion_protocol.rs`/`tests/settings_protocol.rs` 定向运行 26 项通过。Android 真机性能/生命周期/系统减弱动效信号/首次同步解码/软键盘/TalkBack 与视觉仍 **UNVERIFIED**。

## 30. 工单 09：其余 16 套 featured 主题动效、15 套主题补齐与审计收尾

- **用户批准范围（2026-12-28）**：工单 09 原需为剩余 16 套 featured 主题接入动效，但其中 15 套当时
  不在内置目录。用户明确选择「补齐 15 套主题并全部接入动效（推荐）」：从固定上游快照
  `ec9524d7129e63b2e72bd43de3f031aa2a4ce85e` 提取 15 套 featured 主题的色板到内置目录（7 浅 +
  8 深），使内置目录成为 **52 个类别作用域 preset = 50 套上游（18 浅 + 32 深）+ 书房浅/深（2）**；
  全部 **17 套 featured 主题**可选并带原生轻量动效，33 套非 featured 上游、书房与自定义主题静态；
  上游其余 23 套带封面美术的插画/动漫主题（`valley-rift`…`haku`）明确不纳入、不提取色板。
- **目录与顺序（`src/theme_builtin.rs`、`src/theme.rs`、`src/strings.rs`）**：既有 35 套上游相对
  顺序不变；浅色在原 11 套后追加 `begonia-letter`（海棠花笺）、`airmail`（晴空航邮）、
  `sakura-breeze`（落樱春信）、`moonlit-sakura`（月下樱笺）、`planetary-atlas`（行星图志）、
  `konoha-dawn`（木叶初晴）、`konoha-scroll`（木叶忍卷）；深色在原 24 套后追加 `night-orbit`
  （星轨夜航）、`grand-theatre`（鎏金剧场）、`celestial-planet`（赤曜行星）、`spiral-galaxy`
  （星河旋臂）、`akatsuki-night`（晓夜鸦影）、`spiral-night`（旋臂之夜）、`zodiac-cosmos`
  （星辰十二宫）、`akatsuki-moon`（晓月写轮）。每类书房预设仍排首位；`builtin_presets()` 52 个
  预设（19 浅 / 33 深含书房），15 个新增 zh-CN 显示名集中在 `src/strings.rs`；52 个内置 ID
  （含新增 15 个）均在自定义集合/主题文件解析及槽位解析中保留（`tests/settings_protocol.rs`、
  `tests/theme_file_protocol.rs`、`tests/headless_theme_files.rs`）。
- **冻结的 17 套 featured 清单**：`pine-ink`（松风明月，浅）、`begonia-letter`（海棠花笺，浅）、
  `airmail`（晴空航邮，浅）、`sakura-breeze`（落樱春信，浅）、`moonlit-sakura`（月下樱笺，浅）、
  `planetary-atlas`（行星图志，浅）、`konoha-dawn`（木叶初晴，浅）、`konoha-scroll`（木叶忍卷，浅）、
  `violet-diary`（暮紫日记，深）、`night-orbit`（星轨夜航，深）、`grand-theatre`（鎏金剧场，深）、
  `celestial-planet`（赤曜行星，深）、`spiral-galaxy`（星河旋臂，深）、`akatsuki-night`（晓夜鸦影，深）、
  `spiral-night`（旋臂之夜，深）、`zodiac-cosmos`（星辰十二宫，深）、`akatsuki-moon`（晓月写轮，深）。
  其余 33 上游 + 书房浅/深 + 自定义均 `featured_motion: None`。
- **色板来源、回退与对比度偏差（`docs/research/upstream-theme-palettes.md`）**：15 套新增 CSS 使用
  `--folio-*` 变量且无对应 prismjs 文件；映射规则仅向既有候选链追加 `--folio-quote`（paper）、
  `--folio-soft`（muted）、`--folio-rule`（border）、`--folio-tint`（accent_surface），既有 35 套
  输出不变；15 套语法色均按文档化语义 fallback（comment=muted、property/punctuation/deleted/
  parameter/attribute/variable=ink、其余=accent）并执行 S1；`moonlit-sakura` 深色代码面板由
  `--codeBlockBgColor`/`--codeBlockColor` 命中既有 code_bg/code_ink 首选规则。新增 **42 项**最小
  sRGB 对比度偏差（sakura-breeze 11、moonlit-sakura 19、konoha-scroll 12，其余 12 套 0 项），
  合计 **430 项** = 既有 388 + 新增 42；逐主题来源/回退表与全部偏差记录在色板研究文档。所有 52 套
  通过 `contrast_audit_meets_documented_thresholds_for_all_builtin_themes`、
  `builtin_presets_resolve_kit_and_syntax_tokens_from_their_palette` 与
  `all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit`（390×844 与 360×640 双视口、全
  表面、数学/代码/自定义块、主题选择器全 52 卡片）。
- **17 套自绘装饰素材与归属/许可（`assets/theme-motion/`、`src/theme_motion.rs`）**：全部 17 个
  SVG 为 AMarkdown 项目自创抽象几何（统一 `260×64` viewBox，`<svg ` 根，仅静态形状与 `<g>` 分组，
  以及 fill/stroke/stroke-dasharray/transform 等属性与常规几何属性（x/y/width/height/cx/cy/r/rx/ry），
  无渐变/mask/文字/脚本/外链），随项目分发、无第三方署名/许可或网络
  依赖；未复制上游 `akatsuki-night.svg`（6,501 字节）或任何动漫/授权符号（`night-cloud.svg` 与
  `crescent-moon.svg` 为面向 `akatsuki-night`/`akatsuki-moon` 的原创夜云红月/新月花瓣盘造型）。
  保留工单 08 的 `title-branch.svg` 1,228 字节；工单 09 新增 16 个：`violet-diary.svg` 1,760、
  `begonia-letter.svg` 1,730、`airmail.svg` 1,618、`sakura-breeze.svg` 2,275、`moonlit-sakura.svg`
  2,142、`planetary-atlas.svg` 1,836、`konoha-dawn.svg` 2,031、`konoha-scroll.svg` 1,710、
  `night-orbit.svg` 1,519、`grand-theatre.svg` 1,941、`celestial-planet.svg` 1,695、`spiral-galaxy.svg`
  1,830、`night-cloud.svg` 1,638、`spiral-night.svg` 1,666、`zodiac-cosmos.svg` 1,702、
  `crescent-moon.svg` 1,595。16 个新增合计 28,688 字节，17 个合计 **29,916 字节（≈29.2 KiB）**，
  16 个新增文件各 1,519–2,275 字节（`title-branch.svg` 为 1,228 字节；全部在约 0.5–2.5 KiB 预算内）；`include_bytes!` 内嵌进二进制、按
  `ThemeOrnament` 首次解码缓存，无外部文件/权限/依赖/CSS/WebView。`ThemeOrnament` 扩为 17 个
  `#[repr(u8)]` 变体 + `ALL`；`BuiltinSpec.ornament: Option<ThemeOrnament>` 数据字段取代 match，
  `ornament_svg` 以 `ORNAMENT_SVGS: [&[u8]; 17]` 索引（无 17 臂 match，CC ≤10）。
- **动效运行时与保护（全 17 套共用，不新增逐主题分支）**：17 套主题共用 `src/theme_motion.rs` 的
  30 fps Rune 渲染器驱动轻量运行时：Gentle 始终绘制静态装饰 + 2 雾斑 + 1 轨道旋转/光点 + 7 标题
  花瓣（`LoopSpec::sequence`/`opacity`/`rotation`）；Full 追加 24 个文档左右边缘粒子 + 4 边缘雾斑
  （总数有界）；颜色全部取主题 `StudyPalette` 的 `accent`/`accent_surface`/`muted`；只挂载在渲染
  文档表面（预览/blocks/阅读），源码编辑器/设置/选择器/缩略图/库页/提示静态；Off/系统减弱动态
  效果（默认尊重）/大文件（默认禁用，≥65,536 UTF-8 字节或 ≥30,000 Unicode 字符）保持静态装饰、
  不挂载循环；输入暂停只冻结动效子树（`El::time_scale(0.0)`）并在末次输入 1.5 s 后 keyed wake
  恢复（新输入重置）；失焦/后台暂停恢复；`ThemeMotionSettings`/`State` 接线与设置面板不变。未还原
  上游 CSS mask/clip-path/offset-path/SVG dash（`stroke-dashoffset`）/渐变/conic-gradient/
  `filter: blur`/路径形变（`d: path()`）/canvas/Web Animations/逐主题随机分布，逐主题近似与未实现
  项清单记录在 `docs/research/theme-motion-prototype.md` 的 17 行对照表（含 `akatsuki-night` 人物
  剪影/乌鸦完全未使用/未复制，`violet-diary` 涟漪/blur 光球未还原，`airmail` 纸飞机 offset-path 与
  航线 dash 未还原等）。
- **验收覆盖（单一 headless 应用接缝 + 审计列出的补充协议测试）**：
  - `tests/headless_theme_motion.rs` 扩为 **11 项**（原 8 项保留）：新增
    `all_featured_themes_decode_and_run_on_preview_blocks_reading_and_font_sizes`（17 套 featured ×
    390×844/360×640 两视口 × blocks 文档预览/阅读/标准·大·特大
    三字号：色板解析、blocks 渲染、30 fps wake ≤60ms、Gentle ≥7 循环、姿态推进、全部 `role=presentation`
    装饰元素位于预览卡片与视口边界内）；`all_non_featured_upstream_study_and_custom_themes_stay_static_at_both_viewports`
    （33 非 featured 上游 + 书房浅/深 + 自定义浅/深 × 双视口：解析自身色板、0 循环、`!animating`、
    0 presentation 装饰）；`all_featured_themes_share_intensity_and_four_protection_rules`（17 套逐套
    验证 Gentle/Full（+24 边缘粒子且 ≤+32）/Off（保留静态装饰）/输入暂停与 1.5s 恢复/失焦暂停恢复/
    不可见暂停恢复/减弱动效静态/大文件静态）。原 8 项继续覆盖设置 UI/键盘/无障碍/300·240pt 键盘
    inset 几何、逐字段回退/持久化、pine-ink 细节、输入/后台/大文件、非 preview 表面静态。
  - `tests/theme_motion_protocol.rs`（5 项补充纯逻辑测试）：`only_featured_builtin_presets_carry_motion_and_study_custom_stay_static`
    按冻结 17 清单逐套核对 `featured_motion` 与 ornament（17 featured + 33 非 featured 上游 + 2 Study；
    ornament 唯一且 `ThemeOrnament::ALL` 与判别值顺序一致）；`self_authored_ornament_assets_are_tiny_embedded_and_distinct`
    验证 17 个资产 0.5–2.5 KiB、`<svg ` 前缀、UTF-8、统一 `viewBox="0 0 260 64"`、字节互异、判别值
    与表索引一致、总字节有界并在宿主 `ThemeMotionAssets` 解码返回 Some；`src/theme_motion.rs` 单元测试
    `ornament_decode_returns_pixels_for_valid_svg_and_none_for_invalid_svg` 覆盖有效 SVG 解码与非 SVG
    解码失败回退 None/不绘制；阈值/计数缓存/计划矩阵/输入截止测试保留。
  - `tests/settings_protocol.rs::builtin_catalog_has_52_presets_ordered_by_category_and_reserves_all_ids`
    更新为精确 52 行（19 浅 / 33 深）、50 个新增/既有上游按文档顺序、52 个唯一 ID/名称、全部 52 个
    内置 ID 被自定义集合拒绝、跨类别槽解析回退书房、预设类别过滤（20 浅 + 34 深含自定义）；
    `tests/theme_file_protocol.rs` 与 `tests/headless_theme_files.rs` 验证全部 52 个内置 ID（含
    `begonia-letter`/`akatsuki-moon` 等新增 ID）在主题文件中被保留拒绝；`tests/headless_theme_picker.rs`
    验证选择器 52 卡片顺序/19 浅 33 深/13 色板缩略/默认与损坏回退、`tests/headless_a11y.rs` 循环
    全 52 卡片名称/可聚焦；`tests/headless_theme.rs` 全 52 预设令牌/对比度/全表面/无障碍审计。
  - **全量测试**：387 项（工单 08 的 383 项 + 工单 09 新增 3 项 `headless_theme_motion` + 评审修复新增 1 项 `src/theme_motion.rs` 单元测试），详见下方最终验证与评审修复记录。
- **Golden 基线与快照策略**：`tests/snapshots/theme/` 扩为 **208 张 PNG = 52 主题 × 4 屏**。相对工单
  08 提交：8 张书房根文件 + 138 张既有上游 PNG（含 `pine-ink` 4 张，其预览/blocks 已在上轮带装饰）
  共 **146 张逐字节不变**；`upstream/dark/violet-diary/preview.png` 与 `blocks.png`（2 张）因新接入
  Gentle 装饰/静态紫瓣丝带 SVG 有意更新（library/edit-palette 无渲染文档表面，保持原样）；
  **60 张新增**（15 套新 featured × 4 屏：浅色 7 套 28 张、深色 8 套 32 张）中每套 preview/blocks 均含
  该主题的自绘静态装饰与 30 fps 动效起始相位（`--at` 默认 0），library/edit-palette 只含新色板。
  与工单 08 相同的 Rune headless 渲染器顺序副作用（先绘制静态装饰 `Pixels` 再缩放内嵌夹具 PNG）在
  featured 预览场景产生内嵌夹具图 y=1225 附近至多 10 个单通道 1 级取整像素；该副作用对 15 套新主题
  无旧基线可对比、与 `pine-ink`/`violet-diary` 同机制，已记录在 `tests/snapshots/theme/README.md`；
  单元/元素树/布局/色板审计断言全通过（装饰图像 `role=presentation` + `a11y_hidden` 无文本，不参与
  色板 token 断言）。全部 208 张字节唯一、精确 208 张目录树、PNG 尺寸（library/edit-palette
  390×844、preview 390×1420、blocks 390×700）、左上角 canvas 像素与 paper/accent 像素存在性、联合
  PNG/树审计 **6,084 文字 / 3,068 边框区域**（每主题 117/59；书房子集 8 张仍 234/118）。
- **同步文档**：`README.md`（52 目录/50 上游/17 featured/17 自绘资产/208 golden/6,084·3,068/387 tests/
  模块与测试表）、`docs/amarkdown-design.md`（新增工单 09 节与历史计数标注）、
  `docs/amarkdown-upstream-alignment.md`（新增工单 09 节与路线更新）、
  `docs/amarkdown-theme-instant-preview-design.md`（2026-12-28 范围更新、计数、Risks/Open threads）、
  `.scratch/theme-instant-preview/spec.md`（范围更新块与 37/148→52/208）、
  `.scratch/theme-instant-preview/issues/15-theme-instant-preview-integration.md`（52/208）、
  `docs/qa-process.md`（52/208/6,084·3,068/387 与门禁说明）、`docs/amarkdown-audit.md` 头部与本节、
  `docs/android-saf-manual-verification.md` §16 真机 UNVERIFIED 清单、`GLOSSARY.md`（Theme preset/
  Featured theme/Theme motion runtime 更新）、`tests/snapshots/theme/README.md`、
  `docs/research/theme-motion-prototype.md`（17 套对照表/素材/近似项）与
  `docs/research/upstream-theme-palettes.md`（50 套来源/回退/430 偏差）。历史已关闭工单 04/05/08 的
  37/148 快照保留为历史，不伪造过去提交；工单 09 经两轴评审修复后关闭（`resolved`），评审报告归档 `.scratch/theme-instant-preview/reviews/09-{standards,spec}.md`。
- **最终验证**：全部在本机离线复跑（2026-12-28，`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t09`、
  `CARGO_BUILD_JOBS=5`；本机无 Android 设备）：
  - `cargo fmt --check`、`git diff --check`：通过（无输出）；`cargo clippy --offline --all-targets -- -D warnings` 零警告通过；
    `cargo check --target aarch64-linux-android --offline` 通过；`bash scripts/kotlin-check.sh` 输出
    `[kotlin] OK: 6 app sources + 19 Rune host sources -> 113 classes`；四项快速检查合计 73 s（RC=0）。
  - 定向套件（292 s，RC=0）：`headless_theme_motion` 11、`theme_motion_protocol` 5、`settings_protocol` 13、
    `headless_theme_picker` 8、`headless_theme_editor` 10、`headless_theme_files` 7、`headless_a11y` 12、
    `theme_file_protocol` 7、`wire_protocol` 1、`offline_audit` 5、`zh_cn_strings_audit` 5，加
    `headless_theme -- --skip theme_snapshot_baselines_match_png_and_tree` 17（跳过 1 张 208 PNG 快照测试），
    共 **101 passed / 0 failed（12 个套件）**。
  - 快照重生成：`AMARKDOWN_REGEN_SNAPSHOTS=1 cargo test --offline --test headless_theme
    theme_snapshot_baselines_match_png_and_tree -- --nocapture` → 1 passed、0 failed，244.27 s；生成精确 208 张
    PNG（60 张新增 + 2 张 `violet-diary` 替换，146 张保持原字节），合计 16,699,337 字节、208 个唯一 SHA-256。
  - 快照无环境变量复验：`AMARKDOWN_THEME_AUDIT_REPORT=1 cargo test --offline --test headless_theme
    theme_snapshot_baselines_match_png_and_tree -- --nocapture` → 1 passed、0 failed（17 filtered out），260.03 s
    （含编译/启动总耗时 261 s）；208 条场景审计报告合计 **6,084 文字 / 3,068 边框区域**（每主题 117/59；
    8 张书房子集仍 234/118）；最差渲染字形对比度 Study 3.63:1、upstream 2.23:1；每张 PNG 左上角 canvas
    像素与 paper/accent 像素存在性、208 张字节唯一/精确目录树通过；`violet-diary` 有意的 2 张像素差异：
    `preview.png` 2,032 px（2,022 在 y=93..202 + 10 个在 y=1225 的单通道 1 级取整），`blocks.png` 2,028 px
    全部在 y=93..202；PNG 最小 43,037 字节、最大 110,015 字节。
  - 全量测试 + 覆盖率：`PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH"
    CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t09 CARGO_BUILD_JOBS=5
    COVERAGE_OUT=/tmp/opencode/amarkdown-target-t09/coverage bash scripts/coverage.sh` → RC=0，998 s（16m38s）；
    工单 09 交付提交的全量 **386 项测试全部通过**（39 个测试二进制/套件，含 0 失败/0 忽略；评审修复后当前 387 项，见下方评审修复记录），12 个可执行核心模块全部 ≥80%
    （`wire.rs` N/A）：`blocks 96.07% (1172/1220)`、`outline 88.69% (392/442)`、`find 95.82% (321/335)`、
    `format 98.68% (447/453)`、`stats 93.10% (81/87)`、`settings 99.75% (392/393)`、`images 92.28% (251/272)`、
    `saf 98.48% (195/198)`、`files 91.76% (412/449)`、`session 92.93% (289/311)`、`theme_file 94.82% (293/309)`、
    `theme_motion 100.00% (306/306)`、`wire.rs N/A`；生成 `/tmp/opencode/amarkdown-target-t09/coverage/lcov.info`
    与 `coverage-report.md`。未单独整跑 `scripts/check.sh` 包装脚本，而是逐项执行其 fmt/clippy/Android/Kotlin
    检查，并由上述 `coverage.sh` 完整跑完全部 386 项离线测试（满足等价全量验证）；评审修复后的 387 项全量结果见下方评审修复记录。
  - CRAP：`PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH"
    CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t09 bash scripts/crap-gate.sh
    --lcov /tmp/opencode/amarkdown-target-t09/coverage/lcov.info --base 8be8c3e` →
    `[crap-gate] OK: changed functions <= 10 and no baseline regression`。相对 `8be8c3e` 的 3 个分析范围内改动
    函数全部通过：`builtin_presets` CC 1 / 覆盖率 100% / CRAP 1.0、`preset` CC 3 / 100% / CRAP 3.0、
    `ornament_svg` CC 1 / 100% / CRAP 1.0（0 of 3 touched functions score above 10；另有 8 个改动文件不在
    分析范围：测试、SVG 资产、快照与字符串常量/文档）。基线回归门禁通过：0 regressed、1 improved
    （`ornament_svg` 由 2.0 改善为 1.0）、0 new、0 moved、1,009 unchanged、1 removed（`featured_motion` 原 3.0）；
    `quality/crap-baseline.json` **未刷新**（仍 1,011 条、38 个既有 CC≥10 债务函数；工具提示的 38 analyzed /
    30 LCOV scope mismatch 为既有 `prototypes/`/`docs/research/examples/` 与 Android-only `src/android.rs` 不在
    单元 LCOV 中的历史情况）。
  - 已知未覆盖/未验证：无 Android 设备，§16 真机项全部 **UNVERIFIED**；GitHub Actions workflow 本机未执行；
    `cargo-mutants` 缺失（aarch64 无预编译），真实变异分数未运行。
- **范围边界与未验证项**：不新增网络/存储权限、Cargo 依赖、CSS/WebView、外部字体或主题专属布局；
  `tests/offline_audit.rs` 与 `tests/zh_cn_strings_audit.rs` 保持通过；`scripts/coverage.sh` 无新增模块
  （13 核心模块不变）；`quality/crap-baseline.json` 未刷新（如最终 CRAP 结果需要则记录）。Android 真机
  52 主题选择/17 套 featured 动效 FPS/帧调度/内存/电量/后台生命周期/系统减弱动效信号/首次同步 SVG
  解码/标准·大·特大字号视觉/软键盘与 IME/TalkBack 全部 **UNVERIFIED**（`docs/android-saf-manual-verification.md` §16）。

- **两轴评审修复（2026-12-29，`fix/09-review`）**：两轴报告归档 `.scratch/theme-instant-preview/reviews/09-{standards,spec}.md`（Standards PASS WITH FIXES；Spec PASS WITH ISSUES）。
  - **文档修正**：`docs/android-saf-manual-verification.md` 将 §12–§15 标为历史工单快照并指向 §16（当前 52 主题 / 17 featured 动效 / 430 偏差 / 52 内置 ID）；§16 APK 增量改为相对工单 08 新增 16 个自绘 SVG 28,688 字节（17 个总量 29,916 字节，其中既有 `title-branch.svg` 1,228 字节）；`docs/research/upstream-theme-palettes.md` 明确仅 12 套新增主题使用 `--codeBgColor`，`konoha-dawn`/`akatsuki-night` 按既定回退取 `mix(ink, canvas, 8%)`，moonlit-sakura `code_highlight` 偏差改记为 `A8 final f=0.360, raw 0.180`；README/审计资产范围改记为“16 个新文件 1,519–2,275 字节（既有 1,228 字节），17 个共 29,916 字节”；SVG 原语描述补全 `<g>`/`stroke-dasharray`/常规几何属性；`docs/research/theme-motion-prototype.md` 将输入暂停表述改为“输入时立即冻结并在最后一次输入 1.5s 后恢复”；当前测试计数统一为 387。
  - **测试与解码回退**：`tests/headless_theme_motion.rs` 移除直接调用 `ThemeMotionAssets::pixels()` 的白盒断言（保留可观察的 `role=presentation` 装饰、边界、循环与姿态断言）；17 个资产的宿主解码断言迁入审计列出的补充测试 `tests/theme_motion_protocol.rs::self_authored_ornament_assets_are_tiny_embedded_and_distinct`；`src/theme_motion.rs` 抽出 `decode_ornament_svg` 并新增单元测试 `ornament_decode_returns_pixels_for_valid_svg_and_none_for_invalid_svg` 覆盖有效 SVG 解码与无效 SVG 回退 `None`（+1 测试至 387）。
  - **复验（本机无 Android 设备）**：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f09 CARGO_BUILD_JOBS=5 bash scripts/check.sh` → RC=0（`cargo fmt --check`、clippy `-D warnings`、`cargo test --offline` **387 项全部通过**、Android target 检查、Kotlin 113 classes 均通过；含 208 张 golden 逐字节校验）。定向 `cargo llvm-cov` LCOV（lib + motion 协议/headless 套件）测得 `src/theme_motion.rs` **100.00% (315/315)**；`cargo-crap` 对本次改动的 2 个函数：`ThemeMotionAssets::pixels` CC 2 / 覆盖率 100% / CRAP 2.0、`decode_ornament_svg` CC 1 / CRAP 1.0（均 ≤10；完整 LCOV 未在修复轮重跑，`quality/crap-baseline.json` 未刷新）。真机 52 主题/17 featured 动效相关项仍全部 **UNVERIFIED**（§16）。

## 31. 工单 10：块级即时预览编辑基础面两轴评审修复收尾审计（已解决）

- **状态与退路**：完整行内 WYSIWYG 原型 gate 已 FAIL（`docs/research/wysiwyg-prototype.md`），按
  `docs/amarkdown-theme-instant-preview-design.md` Q12/Q27 的锁定退路实现**块级即时预览编辑**。
  工单 10 解决：2026-12-29 完成统一两轴评审修复（Standards PASS WITH FIXES；Spec PASS WITH
  ISSUES；报告归档 `.scratch/theme-instant-preview/reviews/10-{standards,spec}.md`），
  `.scratch/theme-instant-preview/issues/10-instant-preview-basic-editor.md` 标为 resolved 并勾选
  全部验收项；后续工单 11（Enter/Backspace 结构编辑、Markdown 快捷前缀、格式工具栏/斜杠操作活动块）、
  12（表格/数学/图片/TOC 核心块深度）、13（即时预览查找替换）、14（自定义块整块源码入口/定位）
  与 15（最终整合/全量基线刷新）保持 open，工单 15 的最终 golden 刷新仍待后续完成。
- **两轴评审修复结果（本轮 `fix/10-review`，base `5224575`）**：
  1. **真实浅色主题槽切换**（Spec blocking）：`tests/headless_instant_preview.rs::appearance_and_theme_switch_keep_active_block_editor_focus_and_unsaved_draft` 从 `builtin_presets()` 选一个与书房浅色 ink 不同的真实上游浅色 preset，经公开 `State::set_theme_slot(ThemeCategory::Light, &preset_id)` 切换并以 `StudyTheme::for_preset` 解析的色断言活动内联文本颜色实际改变，同时断言活动块/焦点/内联文本/未保存草稿与继续输入、防抖后真实落盘；保留运行时系统外观浅→深→浅切换断言。
  2. **非活动块文本可选与点击编辑并存**（Spec）：移除非活动标准块的 `.selectable(false)` 限制，恢复 `selectable(true)`（保留内联实时渲染默认可选）；`inactive_block_text_selection_and_inner_taps_preserve_editing_choice` 在 headless 验证 I-beam、拖选（不打开编辑器、活动块保持）、真实剪贴板复制非活动块选中文本、以及轻点块/内部控件仍打开该块内联编辑器；手动清单 §17 如实记录触摸区分与链接/待办/图片整块点击行为。
  3. **非活动块真实稳定复用**（Spec/ticket 复选框 6）：`src/view.rs` 用 `rune::memo` 以内容、块类型、整文档引用定义、大纲锚点键、主题/语法/字号/换行与 `rune_kit::math::collect`/`math::version` 数学就绪版本作为版本键缓存非活动标准块；活动块输入只重建活动槽位。`long_document_keeps_inactive_blocks_stable_and_scrolls_back_to_same_block` 在 24 节/48 块长文档中比较输入前后每个非活动 `article` 的保留元素子树签名、公开运行时布局节点 id/parent id 与块相对几何，断言不变、无横向裁剪且 frame damage 不含非活动路径，同时保留末块点击/模式切换同块滚动。文档统一表述为 headless 节点/子树/几何稳定，真机 FPS/输入延迟仍 UNVERIFIED。
  4. **共享撤销/重做按当前源码重定位**（Spec）：`src/instant.rs` 新增 `SourceChange`/`source_change`（前后最小差异区间）与 `InstantPreview::resync_after_source_change`/`map_offset`；`src/app.rs` 的撤销/重做在内联编辑器活跃时以当前源码差异重算活动块范围/类型/局部文本/选区/焦点锚点，不再沿用旧绝对偏移。单元测试 `source_change_maps_offsets_across_insertions_and_deletions`、`resync_after_source_change_keeps_a_later_block_active` 与集成测试 `inline_undo_after_earlier_block_edit_keeps_later_active_block` 覆盖在较早块插入/删除后撤销仍保持后块活动、选区与文本正确。
  5. **活动块改为自定义块/多块边界**（Spec）：`src/view.rs` 渲染槽位保证单活动槽位；`src/app.rs::reconcile_active_instant_block` 在活动局部编辑落回共享源后按当前 `editable_blocks`/`block_at_offset` 校验活动范围——若范围变成 tabs/fold/增强代码块或多块/不可编辑则干净关闭活动编辑器并恢复渲染，清空文本保留同一块编辑器以便继续输入；`active_block_becoming_custom_block_closes_single_editor_without_corruption` 断言只剩一个活动槽或零个、无重复/丢失活动块且源码与磁盘字节完整。
  6. **跨块引用定义**（Spec）：`instant::document_reference_definitions` 扫描文档引用定义块（跳过围栏/自定义块），`view` 将其作为上下文前缀注入每个非活动块与活动实时预览渲染，保持既有预览跨块解析语义；`cross_block_reference_definitions_resolve_in_rendered_and_live_preview` 验证定义块在渲染块/活动实时预览中均解析为链接且编辑定义块后可见文本更新；限制（多段引用定义/脚注等复杂语法按块级扫描去重，留待核心块工单）记录于此。
  7. **模式/表面转换统一提交 IME 与局部编辑**（Spec）：`AppState::commit_block_editor_state` 在进入整页源码、阅读模式、完成、返回库/打开其他笔记前统一调用 `finish_composition()` 提交未决 IME 组合并调用 `commit_edit` 写回共享会话（必要时刷新会话/草稿）；`transitions_commit_pending_inline_composition_and_preserve_draft` 验证带待提交组合/局部未提交编辑转换到源码/阅读/完成后源码、内存草稿与磁盘按预期保留。
  8. **主题/外观 + 模式切换 + 自动保存**：上述主题测试与 `instant_preview_edit_autosaves_fails_keeps_draft_retries_and_blocks_navigation` 覆盖真实浅色主题槽/系统外观切换保留活动块、焦点、内联文本与未保存草稿，以及失败保留内存草稿/重试/阻止返回库和换笔记导航。
  9. **测试声明缺口与去白盒**：`inline_undo_redo_and_source_editor_share_one_history` 覆盖 Ctrl+Y 重做；`default_screen_is_instant_preview_with_clickable_standard_blocks` 完整校验 5 顶栏按钮→各块 `article` 的 Tab 顺序；`unsupported_markdown_and_empty_document_degrade_safely` 与 `reading_mode_hides_inline_editing_and_custom_blocks_degrade_without_corruption` 覆盖未知 HTML/未闭合围栏/空文档与自定义块降级；`unwrapped_code_block_taps_open_inline_editor_and_swipe_scrolls_without_editing` 断言横向滚动偏移真实改变且不打开编辑器；`each_standard_block_opens_its_own_markdown_source_and_live_renders_edits`/`mode_switch_preserves_selection_and_falls_back_to_nearest_block` 覆盖完成焦点归还与模式定位；移除修改/新增测试中的私有状态直接访问（改用 role/名称/文本/几何/焦点/剪贴板/真实磁盘/公开运行时元素与布局观测），删除新增死代码/局部变量；新测试无硬编码主题 hex 或内部 key 常量。
  10. **快照与审计口径**：脚本核对基线（`d3e6756` vs 工单 10）：208 张 = 104 变更（52 `preview` + 52 `blocks` = **4 张书房根文件 + 100 张上游**）+ 104 不变（52 `library` + 52 `edit-palette` = **4 张书房根文件 + 100 张上游**）；修正快照 README/审计中曾误写的 8/96 拆分；像素原因穷尽为移除「编辑」FAB 可见文字（文字区域 -1、释放 96pt 底部预留）、新增仅图标 1px 边框「源码」圆钮（边框区域 +1）、块包装/间距重排；逐像素脚本确认 `blocks` 变更 37,678–42,918 px、`preview` 206,103–223,814 px，`preview` y=1225 有 314 个像素随整页重排/内嵌夹具位移而变（非旧 decor 孤立 10px 取整）；审计区域 5,980/3,172 与书房子集 230/122 不变；本轮评审修复未改变默认 UI，208 张 PNG 与 `5224575` 逐字节一致。`src/instant.rs` 增加 `\[...\]` 显示数学扫描与单元测试（扫描 `scans_task_lists_tables_math_images_rules_and_custom_offsets` 覆盖），审计声明与实现一致。
  11. **文档同步**：README 修正 Rune rev `fe9b5cf`（5410→5409 笔误）、`§23–§32`→`§23–§31`、当前测试 418 与快照 4+100 拆分；QA/设计/upstream-alignment/theme-design 更新工单 10 已解决、默认即时预览/源码按钮/新笔记空块/阅读模式无编辑 FAB/96pt 说明、手动清单 §17 非活动文本可选择/链接待办图片整块点击/编辑高度约束与实时渲染自然增高的区别；GLOSSARY、快照 README、scripts/coverage.sh 头、AGENTS、CI 将覆盖率门禁计数同步为 **14 核心模块 = 13 可执行 + `wire.rs` N/A**；CRAP 统计口径按真实运行记录核对（见下）。
  12. **代码质量**：清理新增死分支/冗余局部状态；`src/instant.rs` 扫描/差异/重定位复用 `SourceChange` 与共享行判定辅助，不重复修改既有解析极限；保留函数复杂度 ≤ CRAP 10 且全模块覆盖率 ≥80%（见下）。不新增依赖/网络/权限/Kotlin/wire 变更。
  13. **归档与跟踪**：两轴报告归档 `.scratch/theme-instant-preview/reviews/10-{standards,spec}.md`；本 §31 记录修复后测试/覆盖率/CRAP 与残余边界；工单 10 已 resolved，当时 11–15 open（其中工单 11 现已在 §33 解决，12–15 仍见各自状态）。
- **数据模型与扫描（`src/instant.rs`、`src/blocks.rs` 仅新增转发辅助）**：`Block` 与既有解析函数
  保持原样；`src/blocks.rs` 仅新增 10 个 `instant_*` 转发辅助（CC1–2）复用既有行判定。
  `src/instant.rs` 新增 `InstantBlockKind`
  （Paragraph/Heading/List/TaskList/Quote/Code/Table/Math/Image/ThematicBreak/Html/Other）、
  `EditableBlock { range, kind }`、`ActiveBlock { range, kind }`、`InstantPreview`（唯一活动块、
  活动块局部 `TextEdit` 字段模型、块偏移锚点）及纯扫描器 `scan_markdown_blocks`/
  `editable_blocks`/`block_at_offset`/`floor_char_boundary`/`selection_in_source`/
  `source_change`/`resync_after_source_change`/`minimal_change`/`commit_edit`；`editable_blocks`
  仅消费 `BlockView` 既有 `BlockKind::Markdown { start, text }` 并据 `start` 计算精确文档字节范围。
  扫描器复用 `blocks.rs` 的围栏、标题、列表/引用/代码/HTML 行判定（不重写 Rune Markdown 解析/渲染），
  按顶层常见 Markdown 块边界切分并精确保留 UTF-8 字节范围：ATX/Setext 标题、段落（含链接引用定义/
  HTML 注释安全处理）、列表与待办列表、引用、围栏/缩进代码、GFM 表格（含无外管线的表头/分隔行与
  `| --- |` 判定）、显示数学块（`$$`/`\[`）、独占图片段落、分割线、HTML 注释块；自定义
  tabs/fold/增强代码块不进入 `editable_blocks` 内联范围，未知 HTML/未闭合围栏/畸形内容安全降级保留
  原文且不丢数据；空文档给 0 字节占位块。单元矩阵 12 项覆盖基本块精确范围、任务/表格/数学/图片/
  分割线/自定义偏移、跨块引用定义收集、源码差异偏移映射与跨块重同步、Setext 与未闭合围栏、
  自定义跳过与空文档、最小差量单区间、活动块本地编辑/选区/关闭锚点、有序/缩进/惰性引用/HTML/
  数学变体、无外管线表格与引用定义忽略、首尾偏移回退。为工单 11–14 提供统一顶层块描述符与活动块
  状态基础。
- **块级即时预览渲染（`src/view.rs`）**：预览按「标准非活动块 / 自定义块 / 活动块」有序槽位
  生成并保证单一活动槽；每个标准非活动块 `article` 带可访问名称「编辑块 n：{类型}」与帮助
  「点击编辑此块」，可聚焦、`press_on_return`/点击激活（Enter/Space/指针），不显示源码或行内
  标记，内部复用 `markdown_chunk_selectable`（保留标题锚点键、表格/数学/图片/代码高亮/diff/mermaid
  等既有渲染；文本可选可复制；代码块在 `wrap_code=false` 时内容位于 `scroll_x` 内，内层按压
  目标位于滚动视口之内，使横向滑动被 Rune 滚动接管取消而不误开编辑器，轻点仍打开该块；外层卡片
  空白仍由块按压处理）。非活动标准块用 `rune::memo` 版本键（源码文本、块类型、引用定义、大纲
  锚点键、palette、语法主题、字号、换行、`math_version`）缓存，并用 `rune_kit::math::collect` 登记
  数学依赖，保证数学异步渲染完成时仅目标块重建；跨块引用定义作为前缀注入块级渲染上下文。
  活动块卡片（group 标签「正在编辑块 n：{类型}」）含标题行 +「完成」按钮、绑定的块局部 `TextArea`
  （`strings::BLOCK_EDITOR_LABEL`「块 Markdown 源码」、`return_inserts_newline(true)`、自动增高、
  按可用高度/键盘 inset 限制最大高度）与「实时渲染」区（局部 Markdown 实时渲染，高度随文档自然
  增长由页面滚动，不单独限制或裁剪）；其他块保持渲染且不挂载编辑器/源码。`完成` 先结束 IME
  组合并提交局部编辑，随后关闭活动卡并归还焦点到恢复渲染块。阅读模式改走只读整篇块渲染
  （无 `article`/活动卡/源码，文本可选），隐藏顶栏、元信息与所有编辑入口并在进入时关闭活动块与
  浮层；退出后恢复可点击块。空文档活动块占位提示「空白文档，点击开始编辑」而非渲染空白。
  未知 HTML 块保留在独立标准块槽位并可通过块编辑查看/修改其源码，不吞入后续 Markdown、不损坏源码。
- **共享编辑、撤销重做与模式定位（`src/editor.rs`、`src/session.rs`、`src/app.rs`）**：
  `EditingSession` 具有共享 `undo`/`redo`/`set_selection`/`selection`（块内联与 Source editor 共享唯一
  源码缓冲、撤销历史、防抖自动保存、失败草稿保留/重试/阻止返回库与换笔记导航）。内联 `TextArea` 变更经 `InstantPreview::commit_edit` 计算最小单区间差异调用
  `EditingSession::replace_range` 写回；内联 `on_key_preview` 捕获 Cmd/Ctrl+Z、Shift+Z、Ctrl+Y
  转共享历史，撤销/重做后 `resync_after_source_change` 按当前源码差异重定位活动块/局部文本/选区/
  焦点，保留 `inline_undo_after_earlier_block_edit_keeps_later_active_block` 回归测试。
  `enter_edit` 保留活动块局部选区映射或块偏移锚点并滚动同块；`show_preview_action` 返回后按
  当前共享选区/块偏移定位/重开同一块（越界钳制首/末块），空闲预览返回只渲染块不挂载编辑器。
  所有模式/表面转换（Source/阅读/完成/返回库/换笔记）经 `commit_block_editor_state` 先
  `finish_composition` 再提交局部编辑；返回库/换笔记/删除当前文档清除 `instant` 状态与活动块。
  预览顶栏在保留树中固定于滚动内容之后（视觉置顶 + spacer）并使用显式 `tab_index(1..5)` 保证
  Tab 顺序；`tests/headless_theme.rs` 的元素树/区域审计、主题槽切换、新建笔记与既有无障碍测试
  同步更新；`preview_floating` 删除旧编辑 FAB，改由顶栏「源码」圆钮与「阅读」圆钮承担入口。
- **验证（本轮 `fix/10-review`）**：
  - `cargo fmt --check`、`git diff --check`：通过。
  - `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f10 CARGO_BUILD_JOBS=5 cargo clippy --offline --all-targets -- -D warnings`：通过（无警告）。
  - `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f10 CARGO_BUILD_JOBS=5 cargo check --target aarch64-linux-android --offline`：通过（65 crates compiled，Finished dev）；`bash scripts/kotlin-check.sh`：通过（6 app + 19 Rune host sources → 113 classes）；真机 Android 项仍 **UNVERIFIED**。
  - 全量离线测试：**418 项全部通过**（`tests/headless_instant_preview.rs` 19 项 + `src/instant.rs` 12 项单元测试；无失败/忽略）。
  - 主题 golden：工作树 208 张 PNG SHA-256 与 `5224575` 逐字节一致（0 mismatch；本轮无 UI 变更、未重新生成任何 PNG）；全量无环境变量 golden 校验在 `scripts/coverage.sh` 中通过（`headless_theme` 18 项）。
  - 完整覆盖率：见下节命令与数字；`scripts/coverage.sh` 头/README/AGENTS/QA/CI 均同步为 14 核心模块 = 13 可执行 + `wire.rs` N/A。
  - CRAP：见下节命令与结果；`quality/crap-baseline.json` 未刷新（如未刷新则明确说明）。
- **验收测试矩阵**：
  - `tests/headless_instant_preview.rs`（19 项）：默认即时预览/块类型可点击且无源码标记与完整 Tab 顺序（顶栏 5 按钮→各块文章）；逐类块点开展示自身 Markdown 源并实时重渲染/共享源码/磁盘字节/完成恢复与焦点归还；选区/删除/复制/粘贴/IME 组合输入与写回；共享撤销/重做（含 Shift/Ctrl+Y）与较早块编辑后撤销保持后块活动；模式切换选区保留/源码编辑回写/首尾块回退；自动保存防抖/写失败保留草稿/重试/阻止返回库与换笔记；运行时外观与真实浅色主题槽切换保留活动块/焦点/内联文本/未保存草稿；390×844 与 360×640（260/240pt 键盘 inset）活动编辑器可用/完成可达/实时渲染自然增高；24 节 48 块长文档非活动块子树/布局节点/几何稳定/无裁剪/末块点击/源码返回同块；非活动文本 I-beam/拖选/剪贴板复制不误开编辑器与内部/空白点击打开块；跨块引用定义在渲染与活动实时预览解析；活动块改成自定义块边界单活动槽/干净关闭/源码完整；转换前结束待提交 IME 与提交局部草稿；阅读模式只读/自定义块/未知 HTML/未闭合围栏/空文档安全降级；新空笔记默认即时预览；未换行代码块横滑实际滚动且不打开编辑器、点按打开；明暗两主题活动块无障碍审计；空闲预览进源码/返回渲染块。
  - `src/instant.rs`（12 项）：覆盖上述扫描/最小差量/活动块/引用定义/源码差异映射/跨块重同步/回退。
  - 既有测试同步：`headless_preview`（可选中测试移入阅读模式/选择语义）、`headless_editor`（默认即时预览 + 「源码」入口）、`headless_tabs`（标准块 `article` 包装）、`headless_document_actions`（预览顶栏顺序）、`headless_theme`（顶栏 5 按钮与快照/令牌/无障碍审计）、`headless_library_actions`（新笔记进入默认即时预览空块编辑器）、`tests/common`（`open_edit` 经源码按钮）、`headless_math`/`headless_surface`/`headless_image_embed`/`headless_reading`/`headless_app_surface`/`headless_theme_editor` 等机械迁移已按需更新；移除修改测试中新增私有状态断言，仅断言可观察 role/名称/文本/几何/焦点/键盘/剪贴板/真实磁盘字节/公开运行时元素树与布局观测，无内部 key/硬编码主题 hex。
- **Golden 基线与审计计数（工单 10 交付；本轮修复未改视觉）**：208 张 = 52 主题 × 4 屏；工单 10 有意重新生成 104 张（52 `preview` + 52 `blocks`）：
  **4 张书房根文件**（`light/dark-preview.png`、`light/dark-blocks.png`）+ **100 张上游**
  （`upstream/<category>/<preset-id>/{preview,blocks}.png`）；其余 **104 张逐字节不变**（52
  `library` + 52 `edit-palette`：4 张书房根文件 + 100 张上游）。像素原因（已用脚本逐像素核对
  `d3e6756` vs 工单 10）：① 删除旧预览「编辑」FAB 的可见文字标签（文字区域 -1、释放 96pt 底部预留），
  ② 顶栏新增仅图标 1px 描边「源码」圆钮（边框区域 +1、右侧动作组重排），③ 标准顶层块独立可点击
  渲染包装/4pt 上下留白重排；`blocks` 变更 37,678–42,918 px，`preview` 206,103–223,814 px；390×1420
  预览 y=1225 有 314 个像素随整页重排/夹具内容位移而变化，不再归因于工单 08/09 的孤立 decor/取整
  现象；`library`/`edit-palette` 不渲染预览顶栏/块，因此不变。联合审计保持 **5,980 文字 / 3,172
  边框区域**（每主题 115/61：library 27/25、preview 36/11、edit-palette 33/15、blocks 19/10；
  书房子集 8 张 **230/122**；最差渲染字形对比度 Study 3.63:1、upstream 2.23:1；工单 09 历史
  6,084/3,068、234/118）。快速复验（本机，无 Android 设备）：`headless_instant_preview` 19 项通过
  （1 suite）；`cargo test --lib` 51 项通过；`headless_math` 1 项通过；主题/无障碍/golden 全量由
  `coverage.sh` 全量测试覆盖。
- **覆盖率结果**：`PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH" CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f10 CARGO_BUILD_JOBS=5 COVERAGE_OUT=/tmp/opencode/amarkdown-target-f10/coverage bash scripts/coverage.sh` → **RC=0**；40 个测试二进制/套件共 **418 项测试全部通过（0 failed / 0 ignored）**，含 208 张无环境变量逐字节 golden 校验；14 个核心模块 = 13 个可执行模块全部 ≥80% + `wire.rs` N/A：`blocks 96.32% (1204/1250)`、`instant 96.76% (777/803)`、`outline 88.69% (392/442)`、`find 95.82% (321/335)`、`format 98.68% (447/453)`、`stats 93.10% (81/87)`、`settings 99.75% (392/393)`、`images 92.28% (251/272)`、`saf 98.48% (195/198)`、`files 91.76% (412/449)`、`session 92.97% (304/327)`、`theme_file 94.82% (293/309)`、`theme_motion 100.00% (315/315)`、`wire.rs N/A`；生成 `/tmp/opencode/amarkdown-target-f10/coverage/lcov.info` 与 `coverage-report.md`（日志 `/tmp/opencode/amarkdown-target-f10/coverage-run2.log`；摘要固化于 `.scratch/theme-instant-preview/reviews/10-verification.md`）。
- **CRAP 结果**：在修复提交 `a5f7f80`（`fix/10-review`，base `5224575`）上以完整 LCOV 实跑
  `PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH" CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f10 bash scripts/crap-gate.sh --lcov /tmp/opencode/amarkdown-target-f10/coverage/lcov.info --base 5224575` → **RC=0**：`0 of 30 touched functions score above 10`、`[crap-gate] OK: changed functions <= 10 and no baseline regression`；基线回归（相对 `quality/crap-baseline.json`）`0 regressed、5 improved、106 new、0 moved、996 unchanged、10 removed`。口径说明：changed-function gate 的 30 是相对 `5224575` 源码差异命中的分析范围内函数；基线 JSON 早于工单 10 交付，因此其 106 new（含工单 10 新增 `instant` 等函数及本轮新 helper）、5 improved（含覆盖率驱动的既有函数分数改善）与 10 removed 是相对旧基线的全部差异，两者不是同一比较集合（本轮真实运行日志 `/tmp/opencode/amarkdown-target-f10/crap-run2.log`；工具同时提示 39 analyzed / 31 in LCOV / 31 matched 的既有 Android-only/prototype 范围差异）。`quality/crap-baseline.json` **未刷新**（仍 1,011 条、38 个 CC≥10 存量债务）。
- **范围边界与未验证项**：不新增网络/存储权限、Cargo 依赖、CSS/WebView、外部字体或主题专属布局；
  `tests/offline_audit.rs` 与 `tests/zh_cn_strings_audit.rs` 保持通过；`scripts/coverage.sh` 现为
  **14 核心模块（13 可执行 + `wire.rs` N/A）**；`quality/crap-baseline.json` 未刷新（若最终
  CRAP 结果需刷新则单独说明）。已知限制：跨块引用定义按扫描到的定义块收集（不解析脚注/复杂
  多段定义）；链接跳转/待办勾选/图片查看未单独接线，整块点击打开内联编辑器；非活动稳定性的
  FPS/输入延迟/内存只在 headless 结构/几何层面验证；Android 真机 52 主题选择/17 套 featured
  动效/触摸点击与文本选择/IME/软键盘/长文档性能/TalkBack/后台生命周期全部 **UNVERIFIED**
  （`docs/android-saf-manual-verification.md` §16/§17）；GitHub Actions workflow 本机未执行；
  `cargo-mutants` 缺失（aarch64 无预编译），真实变异分数未运行；工单 15 最终 golden 刷新待后续。

## 32. 工单 14：即时预览自定义块整块源码入口收尾审计

### 范围与实现

- **范围**：块级即时预览中 tabs（`<!-- tabs -->`）、fold（`<!-- fold -->` / `<!-- fold open -->`）与增强代码块按上游语法保持渲染与交互（tabs 标签切换、fold 展开/收起、增强代码块 `max-lines` 展开/收起、语法高亮/选中/横向滚动、主题与字号缩放），并为每块提供紧凑、可聚焦、可见的「源码」按钮：点击先提交未决 IME/局部编辑并进入现有整页 Source editor，选中并滚动到该自定义块提交后的精确源码字节范围（焦点位于块首），不打开标准块内联编辑器；返回即时预览保持同一文档、未保存草稿、进入前的活动标准块（若有）与滚动/焦点位置；失败保存草稿保留/重试/阻止导航规则不变；自定义块首版不做嵌套行内编辑，点击块正文仍执行既有自定义块交互；阅读模式隐藏全部「源码」按钮但自定义块仍渲染，无标题增强代码块在无「源码」入口时保持原左对齐渲染（无源码入口路径不回归）。
- **数据模型与 Source 返回状态（`src/blocks.rs`、`src/instant.rs`、`src/app.rs`）**：`Block` 新增 `range: Range<usize>`，由既有 `BlockView::parse` 记录每块精确源码范围；tabs/fold 从开定界行首到闭定界行尾、增强代码块从开围栏行首到闭围栏行尾，并去掉闭行末尾 `\n`/`\r\n`（不改变任何解析/渲染规则、不复制解析器，`Toc`/`Markdown` 块同样携带确切范围；单元测试覆盖 CRLF/BOM（含首行 BOM 既有不支持限制）、EOF/尾随空行、前导空行/缩进、相邻与嵌套范围）。`InstantPreview` 新增 `source_return: Option<CustomSourceReturn>`（进入时的自定义块范围、完整源码快照、活动标准块范围与全局选区）与 `RestoredPosition { scroll_key, focus_key }`；`begin_custom_source_return` 捕获状态。`State::enter_custom_block_source(tx, id, kind)` 在 `commit_block_editor_state` 提交未决 IME/局部编辑后，经 `source_entry_range` 按自定义块稳定序号+类型从提交后的 `BlockView` 重解析当前精确范围；若该自定义块在提交后已不存在（例如极端结构变更）则保持即时预览不变，绝不沿用陈旧捕获范围或对错误字节设置选区/替换；随后记录返回状态并选中当前范围。`finish_custom_source_return` 复用 `SourceChange::map_offset` 把自定义块范围和活动块/选区映射到 Source 编辑后的当前源码，并消费返回状态：若进入前有活动标准块，则通过 `editable_blocks`/`block_at_offset` 确定性重开包含映射起点/其后首个/首尾回退的最近可编辑标准块并以夹取选区恢复（即使原活动块在 Source 中被删除也重开最近剩余标准块；若不存在任何可编辑标准块则清除活动态并返回 None 走普通恢复）；无活动块时 `find_custom_source_block` 先找与映射范围重叠的当前源码入口自定义块，找不到（原块已删除/移动）则回退到距离映射起点最近的剩余源码入口自定义块（同距离按文档顺序取靠前者）并返回其滚动根键与源码按钮键（`custom_source_keys`/`custom_source_button_key`：`tabs-block-{id}`/`fold-wrapper-{id}`/`code-group-{id}` 与 `custom-source-{id}`）；若文档已无源码入口自定义块则返回 None，由 `restore_instant_position` 回退既有普通源码位置恢复（按 Source 光标/选区滚动最近标准块；无标准块时仅重置状态、无滚动焦点目标、不 panic）。状态只保存在 `InstantPreview`，不暴露到视图；离开文档/返回库/换笔记/删除当前文档/阅读模式/普通顶栏「源码」/`reset` 清除返回状态。
- **交互与布局（`src/view.rs`、`src/strings.rs`、`src/app.rs`）**：`render_block_view_item` 只在即时预览自定义块槽位 `allow_source_entry=true`（阅读模式 `false`，`[TOC]` 不渲染「源码」）。`source_entry_button` 是紧凑的 `role=button` 行：`focusable(true)`、`press_on_return`、可见文案 `strings::SOURCE`「源码」、逐块互异无障碍名称 `strings::custom_source_label(id + 1, kind)`（例如「源码：内容标签 1」「源码：折叠块 2」「源码：代码块 3」）、帮助 `strings::CUSTOM_SOURCE_HELP`，填充 `accent_surface`、文字 `accent`、字号/内边距随 `font_scale` 缩放，无边框，全部来自当前 `StudyPalette`/`StudyTheme`。布局：tabs 标签条与按钮作为同一行兄弟（按钮位于标签条右侧，不污染 `tablist` 角色且不增加行高）；fold 折叠卡片头部行把折叠切换按钮 `grow` 后与按钮并列（不嵌套于切换按钮内，不增加卡片高度）；增强代码块头部语言标签右侧放按钮，仅当存在标题（标题 `grow`）或存在「源码」入口（spacer）时才把工具行推到右侧；无标题且无源码入口（阅读模式）时省略 spacer，语言标签保持工单 14 前的左对齐布局；有标题/源码入口时 19pt 按钮使头部行高 36→37px（仅 golden 光影下移 1px，不影响裁剪）。`State::enter_custom_block_source` 先 `commit_block_editor_state` 结束未提交 IME 并提交活动块局部编辑，重解析当前范围后 `begin_custom_source_return` 记录状态，`EditingSession::set_selection(range.end, range.start)` 选中整块并让焦点落在块首（`source-editor` 的 `reveal_caret_on_focus(true)` 滚动显示块首），关闭查找、进入 Edit 屏幕并 `focus_when_shown("source-editor", false)`；不进入块内联编辑器。`restore_instant_position` 先消费自定义块返回状态：活动块存在/回退最近块则重开并返回 `ACTIVE_BLOCK_KEY`/`block-editor` 焦点目标；否则返回当前重叠/最近自定义块根键与源码按钮焦点键；无自定义块时走普通恢复。`show_preview_action` 统一 `scroll_into_view` 并聚焦目标；`enter_edit`/`enter_reading` 清除自定义返回状态。失败保存草稿保留、重试与阻止返回库/换笔记完全沿用共享 `EditingSession`；无第二文档缓冲、无新依赖/网络/权限/Kotlin/wire/CSS/WebView/资产。
- **复杂度整理（保持改动函数低 CRAP）**：补齐功能时同步把原有的高复杂度函数拆分，避免改动既有 CC18/CC22 函数触碰 changed-function CRAP 门禁：`blocks::parse_document` 拆为 `scan_items`/`custom_construct_at`/`fenced_custom_at`/`comment_custom_at`/`tabs_construct_at`/`fold_construct_at`/`build_blocks`/`append_markdown_chunks`/`push_markdown_chunk`（解析结果与块顺序完全不变）；`view::code_block` 拆为 `code_spans`/`code_header`/`code_line_rows`/`code_line_row`/`edge_copy_breaks`/`code_body`/`code_toggle`（渲染元素树/布局/像素完全不变，208 张快照逐字节复验通过）；评审修复新增 `source_entry_range`、`tabs_strip_row`、`fold_header`、`trim_custom_block_end` 等小 helper，使 `tabs_block`/`fold_block`/`emit_custom_block` 回到基线复杂度且全部新拆分/新增/修改函数分支计数均 ≤10；`quality/crap-baseline.json` 未刷新；coverage/CRAP 门禁本轮已按验收要求实跑（精确结果见下文验证记录）。
- **zh-CN 文案与无障碍**：新增 `strings::CUSTOM_SOURCE_HELP`「在整页源码编辑器中编辑这个块」与 `strings::custom_source_label(ordinal, kind)`（`源码：{kind} {ordinal}`），全部新文案在 `src/strings.rs`；按钮的 `role=button`、逐块无障碍名称、`focusable`、帮助与无障碍树属性由 `assert_a11y_clean` 在明暗两主题的预览/Source/阅读场景审计（`custom_source_buttons_support_keyboard_focus_return_and_both_theme_a11y`）；Tab 按文档顺序到达、Enter/Space 激活、返回焦点归还与阅读模式隐藏则在同一测试中由具体按键和角色查询断言证明（`assert_a11y_clean` 自身不执行按键激活断言）。无内部 element key 或硬编码期望主题 hex 测试断言。

### 验收测试（单一 headless seam）

- `tests/headless_instant_preview.rs` 由 19 扩为 **29** 项：工单 14 新增 6 项，两轴评审修复新增 4 项（全部仅断言 role/无障碍名称/可见文本/几何/焦点/键盘/编辑选区与光标/真实磁盘字节）：
  1. `custom_blocks_keep_interactions_and_open_exact_source_range_without_inline_editing`：tabs 标签切换/fold 展开/增强代码块 max-lines 展开收起不打开内联编辑器且不改写源码字节；三块「源码」按钮可聚焦、宽度在视口内、可见文本「源码」×3、无障碍名称互异；逐块点击进入整页 Source editor（不出现块内联编辑器），编辑选区精确等于该块源码范围且光标存在；返回预览聚焦同一「源码」按钮、视图状态/文档/磁盘字节保持；阅读模式隐藏三块按钮仍保留 tabs 切换且不改源码。
  2. `custom_source_entry_scrolls_source_and_returns_to_same_custom_block_in_long_document`：45 节长文档远端 tabs 块点击「源码」后 Source 选区精确、caret 矩形位于 Source 视口 wrapper 与窗口内（真实滚动可见）；返回后聚焦该「源码」按钮且按钮位于预览主滚动视口内，tab 切换可用，磁盘字节不变。
  3. `custom_source_entry_preserves_active_inline_block_draft_across_source_edit`：打开标准段落活动块输入未保存草稿（磁盘尚未写），点击 tabs 块「源码」时草稿提交进共享源码并选中块范围；在 Source 粘贴更长 tabs 块使后续活动块偏移变化，返回即时预览重开同一活动块（标签/文本/焦点）并可继续输入；tab 切换展示新内容；防抖后磁盘字节为自定义块更新 + 活动块草稿续写。
  4. `custom_source_failed_save_retains_draft_and_blocks_navigation`：在自定义块 Source 选区粘贴新 tabs 内容后只读文件写入失败，返回预览显示更新内容与「保存失败」+「重试保存」、磁盘保持旧字节，并断言返回焦点落在编辑后的自定义块「源码」按钮；返回库与 `open_note("other.md")` 被阻止；只读时重试仍失败；恢复可写重试写入最新草稿并显示「已自动保存」，再次点击「源码」选区跟随更新后的块范围。
  5. `custom_source_buttons_support_keyboard_focus_return_and_both_theme_a11y`：明暗两主题下预览/Source/阅读场景均通过 `assert_a11y_clean`（仅审计角色/名称/可聚焦/帮助/对比度等树属性）；同一测试另行用真实按键断言 Tab 按文档顺序到达三块「源码」按钮，Enter 打开 Source（选区精确、无内联编辑器），返回焦点归还对应按钮，Space 同样激活，以及阅读模式隐藏全部「源码」按钮且自定义块内容仍渲染。
  6. `custom_block_source_buttons_fit_small_viewports_and_large_font_sizes`：390×844 与 360×640 × 标准/特大字号（4 组）下 tabs 切换可用且无内联编辑器；三块「源码」按钮滚动可达、宽度不溢出视口；非换行/标签/折叠后增强代码块 `CODE_EXPAND` 可达并展开隐藏行。
  7. `custom_source_entry_with_pending_ime_maps_range_after_committing_before_block`（评审修复 H1）：先前活动标准段落在自定义块之前、输入本地草稿并进入 IME 预编辑；点击 tabs 块「源码」后断言预编辑提交进前置段落、Source 文本为提交后完整源码、选区精确等于提交后偏移处的 tabs 块范围；粘贴替换仅替换该块，活动草稿跨往返保留，磁盘最终字节正确。
  8. `custom_source_return_falls_back_when_custom_target_is_deleted_or_moved`（评审修复 M3）：覆盖点击的自定义块被删除但另一自定义块仍在时聚焦最近剩余自定义块（当前新 id 的「源码：折叠块 1」）、全部自定义块被删除时回退普通源码定位且不打开内联编辑器/无陈旧按钮、以及移动重排自定义块后返回确定性聚焦映射范围重叠的首个自定义块（「源码：折叠块 1」）且不 panic，均验证最终磁盘字节。
  9. `custom_source_return_reopens_nearest_editable_block_when_active_block_deleted`（评审修复 M3）：活动标准块在 Source 中被删除后返回确定性重开最近剩余可编辑标准块（夹取选区、聚焦内联编辑器）且不选中错误块。
  10. `custom_source_buttons_and_caret_respect_keyboard_insets_and_safe_areas`（评审修复 Spec）：390×844/360×640 × 标准/特大字号 + 安全区 `[24,12,16,12]` + 260/240pt 键盘 inset 下三块源码按钮在预览滚动可达并位于水平安全区/可见底部之上，进入 Source 后选区精确且 caret 位于编辑器 wrapper 与可见区，返回后聚焦按钮仍可见。
- `tests/headless_code_blocks.rs` 既有 3 处断言更新以容纳增强代码块头部新增的可见「源码」按钮：`language_only_block_shows_tag_without_filename_and_plain_fence_stays_builtin` 期望卡片文本增加 `strings::SOURCE`；`max_lines_clips_code_with_expand_collapse_toggle_and_none_stays_full` 与 `max_lines_none_duplicate_and_invalid_attributes_keep_expected_fallbacks` 的「max-lines=none 无展开/收起切换」断言改为仅拒绝 `CODE_EXPAND`/`CODE_COLLAPSE` 命名按钮（不误判新「源码」按钮），仍验证裁剪/展开/收起交互与源码不变；新增 `titled_and_untitled_code_headers_align_with_and_without_source_entry`（评审修复 M1）断言有/无标题增强代码块在即时预览与阅读模式（无源码入口）下的标题/语言标签/源码按钮几何，证明无标题阅读模式标签回到左对齐。`headless_tabs` 17 项、`headless_fold` 13 项、`headless_code_blocks` 17 项、`headless_a11y` 12 项全部通过。
- 新增测试无内部 element key、私有状态或硬编码期望主题 hex；补充单元测试（已在 CODING_STANDARDS 允许下列明）：`src/blocks.rs` 新增 2 项范围测试 `custom_block_ranges_preserve_crlf_bom_blank_lines_and_indentation`（CRLF、BOM 在文档其他位置的字节偏移、首行 BOM 既有不支持降级、EOF/尾随空行、缩进）与 `custom_block_ranges_cover_adjacent_and_nested_blocks`（相邻 tabs/fold/code 精确范围、嵌套 tabs/fold/code 标记留在外层单块范围内、增强代码正文内标记不产生嵌套块）；`src/blocks.rs` 单元测试 7→9，`src/instant.rs` 既有 12 项单元测试不变；测试总数 **418 → 424**（工单 14 初始 +6 集成）→ **431**（评审修复 +4 `headless_instant_preview` +1 `headless_code_blocks` 集成 +2 `src/blocks.rs` 单元）。

### Golden 基线与审计计数（工单 14）

- `tests/snapshots/theme/` 仍为 **208 张**（52 主题 × 4 屏）。本工单有意仅重新生成 **52 张 `blocks.png`**：**2 张书房根文件**（`light-blocks.png`、`dark-blocks.png`）+ **50 张上游**（`upstream/<category>/<preset-id>/blocks.png`，18 浅 + 32 深），原因是唯一同时包含 tabs/fold/增强代码块的 `BLOCKS_DOC` 场景现在为三块各新增紧凑「源码」按钮（tabs 标签条行右侧、fold 卡片头部行右侧、增强代码块头部语言标签右侧）。
- **精确像素差异（本机脚本逐像素对照 `6ba59b9`，覆盖全部 52 张变更图）**：每张变化 **8,115–8,134 个像素**（`light-blocks.png` 8,125、`dark-blocks.png` 8,128），全部变化像素 bbox `(20,198)–(369,623)`，且全部落在以下四条 y 分带内：① tabs 标签条新增「源码」按钮 y=198–216、x=312–351（每张恒 704 px）；② fold 头部带 y=353–371：新增「源码」按钮 x=299–339（707–708 px），折叠切换按钮让出宽度使 fold 摘要文字重新截断/重排 x=267–293（272–278 px，随主题略有差异）；③ 增强代码块头部带 y=416–434：新增「源码」按钮 x=298–337（700–706 px）、语言标签左移 x=253–289（251–261 px）、标题 `safety.rs` 因头部高度 36→37px 下移/重栅格化 x=52–104（331–333 px，分 x=52–92 与 x=94–104 两段字形簇）；④ y=455–623：代码正文/高亮行与下方引用块整体下移 1px 导致的抗锯齿/重排像素（每张 5,128–5,145 px，`light-blocks.png` 5,135、`dark-blocks.png` 5,138）；上述四带以外像素逐像素不变；无裁剪/无元素丢失（引用块仍完整位于 390×700 内），tabs 标签条与 fold 卡片行高不变。
- **其余 156 张基线逐字节不变**：全部 52 张 `preview.png` + 52 张 `library.png` + 52 张 `edit-palette.png`（每场景 2 张书房根文件 + 50 张上游；`preview.md` 无自定义块，library/edit-palette 不渲染自定义块），合计 6 张书房根文件 + 150 张上游。208 张 PNG 字节互不相同、精确目录树一致；当前总大小 **16,384,461 字节（约 15.6 MiB）**，每张 **41,303–106,120 字节**（工单 10 历史 16,293,386 字节、39,209–106,120 字节）。
- **审计计数**：联合审计更新为 **6,136 文字区域 / 3,172 边框区域**（每主题 118/61：`library` 27/25、`preview` 36/11、`edit-palette` 33/15、`blocks` 22/10；`blocks` 三块「源码」按钮各 +1 文字、无边框），书房子集 8 张 **236 文字 / 122 边框区域**；最差渲染字形对比度 Study 3.63:1、upstream 2.23:1（色板/声明与渲染对比度阈值全部通过）。评审修复未改动渲染像素：208 张 golden PNG 与 `8b5ce90` 逐字节一致（仍为 52 张 `blocks.png` 相对 `6ba59b9` 有意变化、其余 156 张不变，208 张字节唯一，总大小 16,384,461 字节、每张 41,303–106,120 字节）。历史工单 10 的 5,980/3,172、115/61、230/122 与 104/104 基线拆分保留在 §31 与快照 README。

### 验证记录与残余边界

- **提交与合并状态**：初始实现提交 `35def9d`（功能 + 测试 + 文档 + 52 张 blocks 基线）、`f8315f8`（当前计数同步）、`1d5f9bc`（将改动到的高复杂度 `parse_document`/`code_block` 拆分为低复杂度 helper，行为/像素不变）、`dea39e1`（文档收尾）已合并到 `main`（merge `8b5ce90`）。两轴评审报告归档 `.scratch/theme-instant-preview/reviews/14-standards.md`（Standards: REQUEST CHANGES）与 `14-spec.md`（Spec: PASS WITH ISSUES）；H1/M1/M2/M3/LOW 修复提交在 `fix/14-review` 分支（基于 `8b5ce90`，未推送；已连同工单 11 评审修复合并于本地 `merge/14-fix` 分支）。工单 14 状态更新为 `resolved` 并附完成记录；工单 12–13/15 保持 open（工单 11 已解决，见 §33）。
- **定向测试（评审修复迭代，最终由下述全量覆盖率运行统一定稿）**：`cargo test --offline --test headless_instant_preview custom_` → 12 passed（含新增 4 项 + 既有自定义块 8 项）；`cargo test --offline --test headless_code_blocks titled_and_untitled_code_headers_align_with_and_without_source_entry` → 1 passed；`cargo test --offline --lib blocks::tests::custom_block_ranges` → 2 passed；`cargo test --offline --lib` → 53 passed；`cargo test --offline --test headless_code_blocks --test headless_tabs --test headless_fold` → 47 passed（17+17+13）。最终新增 helper `tabs_strip_row`/`fold_header`/`trim_custom_block_end` 后重新触发全量覆盖率运行并验证全部 431 项通过。
- **快照与像素复核**：Python 脚本逐像素对照 `6ba59b9` 复核全部 52 张 `blocks.png` 的精确分带与计数（每张变化 8,115–8,134 px，bbox `(20,198)–(369,623)`；tabs 按钮 704 px；fold 摘要重排 x267–293 272–278 px + 按钮 x299–339 707–708 px；代码标题 x52–104 331–333 px、语言标签 x253–289 251–261 px、按钮 x298–337 700–706 px；正文/引用下移 y455–623 5,128–5,145 px；四带以外无变化像素）。当前 208 张 PNG 与 `8b5ce90` 逐字节一致（208 个唯一 SHA-256；相对 `6ba59b9` 仍仅 52 张变化、156 张不变；总大小 16,384,461 字节、每张 41,303–106,120 字节）；不需要重新生成任何基线。最终全量覆盖率运行中 `headless_theme` **18 passed**（含 208 张无环境变量逐字节 golden 校验与 6,136/3,172 审计，套件耗时 354.04s）。
- **静态检查（评审修复后复跑）**：`cargo fmt --check`、`git diff --check` 通过；`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f14 CARGO_BUILD_JOBS=3 cargo clippy --offline --all-targets -- -D warnings` 通过（`Finished dev profile`，无 warning）；`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f14 CARGO_BUILD_JOBS=3 cargo check --target aarch64-linux-android --offline` 通过（`Finished dev profile`）；`bash scripts/kotlin-check.sh` 通过（6 app sources + 19 Rune host sources → 113 classes）。日志 `/tmp/opencode/amarkdown-target-f14/{clippy-f14,android-check-f14}.log`。
- **全量离线测试与覆盖率（`fix/14-review` 分支评审修复后最终实跑，431 项；合并树 451 项未重跑全量覆盖率）**：`RUST_TEST_THREADS=1 PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH" CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f14 CARGO_BUILD_JOBS=3 COVERAGE_OUT=/tmp/opencode/amarkdown-target-f14/coverage bash scripts/coverage.sh` → **RC=0**，40 个测试套件 **431 passed / 0 failed / 0 ignored**（含 `headless_instant_preview` 29 passed、`headless_code_blocks` 17 passed、`headless_tabs` 17 passed、`headless_fold` 13 passed、`headless_a11y` 12 passed、`headless_theme` 18 passed 含 208 张无环境变量逐字节 golden 校验 354.04s；`offline_audit` 5 项与 `zh_cn_strings_audit` 5 项通过；日志 `/tmp/opencode/amarkdown-target-f14/coverage-run-f14e.log`）。LCOV `/tmp/opencode/amarkdown-target-f14/coverage/lcov.info`，报告 `/tmp/opencode/amarkdown-target-f14/coverage/coverage-report.md`；14 核心模块 = 13 可执行模块全部 ≥80% + `wire.rs` N/A：`blocks 96.72% (1358/1404)`、`instant 96.17% (879/914)`、`outline 88.69% (392/442)`、`find 95.82% (321/335)`、`format 98.68% (447/453)`、`stats 93.10% (81/87)`、`settings 99.75% (392/393)`、`images 92.28% (251/272)`、`saf 98.48% (195/198)`、`files 91.76% (412/449)`、`session 92.97% (304/327)`、`theme_file 94.82% (293/309)`、`theme_motion 100.00% (315/315)`、`wire.rs N/A`。**环境敏感 flake 如实记录**：先前一次默认并行线程的覆盖率尝试在并发主机负载下命中既有 15s 耗时预算测试 `tests/headless_edge_cases.rs::long_document_renders_within_budget_with_bounded_tree_and_scrolls`（15.69s > 15s，日志 `coverage-run-f14c.log`）；该测试单独重跑 **1 passed**（18.10s），最终全量以 `RUST_TEST_THREADS=1` 顺序运行 431 项全部通过（无失败/忽略）。
- **CRAP 门禁（`fix/14-review` 分支评审修复后最终实跑，431 项 LCOV）**：`PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH" CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f14 bash scripts/crap-gate.sh --lcov /tmp/opencode/amarkdown-target-f14/coverage/lcov.info --base 6ba59b9` → **RC=0**：`0 of 44 touched functions score above 10`、`[crap-gate] OK: changed functions <= 10 and no baseline regression`；基线回归（相对 `quality/crap-baseline.json`）`0 regressed、7 improved、137 new、0 moved、994 unchanged、10 removed`；`quality/crap-baseline.json` **未刷新**（日志 `/tmp/opencode/amarkdown-target-f14/crap-run-f14c.log`）。过程记录：评审修复中先把行内联 0 覆盖的 `range_distance` 移除为无分支距离计算，并将 `tabs_strip_row`/`fold_header`/`trim_custom_block_end` 抽出，使 `tabs_block`/`fold_block`/`emit_custom_block` 回到基线 CC 且 changed gate 与基线回归全部通过，无需刷新基线。
- **残余边界与未验证项**：无新增网络/存储权限、Cargo 依赖、Kotlin/wire 协议、CSS/WebView、外部字体或主题资产；`tests/offline_audit.rs` 与 `tests/zh_cn_strings_audit.rs` 由全量套件覆盖。自定义块内部嵌套行内编辑仍为首版范围外（通过整块「源码」入口进入 Source）；首行紧邻自定义定界/围栏的 UTF-8 BOM 仍不识别（既有解析限制，已在 `src/blocks.rs` 单元测试记录）；无自定义块时返回走普通源码位置恢复；Android 真机触摸「源码」按钮/tabs/fold/code 交互、Source 选区/滚动/caret、返回焦点与草稿保持、软键盘/IME、长文档性能与 TalkBack 全部 **UNVERIFIED**（`docs/android-saf-manual-verification.md` §18）；GitHub Actions workflow 本机未执行；`cargo-mutants` 缺失（报告指标未运行）；工单 14 已 `resolved`，工单 15 最终全量整合/刷新待后续。

- **合并树验证（本地 `merge/14-fix`，合并 `main` e73da54 与 `fix/14-review` 30651af；静态 `#[test]` 451 项、208 张 golden PNG 仍在；未重跑全量覆盖率/CRAP/`headless_theme`）**：`cargo fmt --check`、`git diff --check` 通过；`cargo test --offline --no-run` 通过；`cargo clippy --offline --all-targets -- -D warnings` 通过（无 warning）；定向测试全部通过：`headless_instant_preview` 29、`headless_instant_writing` 15、`headless_code_blocks` 17、`headless_tabs` 17、`headless_fold` 13、`headless_a11y` 12、`cargo test --offline --lib blocks::` 10、`cargo test --offline --lib instant::` 16（合计 129 项）；208 张 golden PNG 中工单 14 刷新 52 张 `blocks`、其余 156 张与工单 11 均保持逐字节不变，合并树未重跑 `headless_theme` 全量像素校验。

## 33. 工单 11：即时预览块级结构操作与写作工具（已解决）

> 验证口径：本节点保留工单 11 初次分支（base `6ba59b9`，431 项测试）的实测记录，并记录随后统一两轴评审修复（`fix/11-review`，base 合并树 `78809d0` / 对照 `8b5ce90`）的完整复验；工单 11 评审修复合并树为 **444** 项测试（424 + 13 + 7），208 张 theme golden PNG 逐字节不变，当前 golden 审计为 **6,136 文字 / 3,172 边框区域**（书房 236/122；工单 11 分支自身保持 5,980/3,172、书房 230/122 的历史）。评审报告归档 `.scratch/theme-instant-preview/reviews/11-{standards,spec}.md`，工单 11 标记 resolved。 合并工单 14 评审修复后当前合并树静态 **451** 项（工单 11 分支实测记录保留为 444；合并树未重跑全量覆盖率/CRAP，合并树定向结果见 §32）。

- **范围与架构**：在工单 10 的块级即时预览活动块内补齐结构编辑与现有写作工具，复用 `src/format.rs`/`src/palette.rs`/`src/strings.rs`、`src/blocks.rs` 共享列表/任务前缀解析与共享 `EditingSession`，不引入第二份文档缓冲、富文本 WYSIWYG 或新依赖/权限/Kotlin/wire。`src/instant.rs` 活动块局部字段模型新增 `apply_format_local`/`insert_local`/`smart_enter`/`smart_backspace`/`reconcile_active` 与结构键上下文/围栏行/行尾辅助：单次 Enter 在普通段落插入软换行（不拆块），空行/连续两次 Enter 才拆段；列表/有序/待办行尾 Enter 插入下一项标记（保留 `*`/`+`/`-` 与有序任务复选框、有序递增、待办重置未勾选、保留缩进），空列表项 Enter 删除标记并留下空行退出列表，后续输入形成新段落（`reconcile_active` 在首/中/尾空白间隙保持待续，下个编辑重定位到新块）；`# `、`- `、`> `、``` 等快捷前缀实时重解析/重渲染改变块类型；Backspace 只在行首完整块前缀（列表/任务/有序含尾部空白）后移除整段标记（保留缩进），普通位置/字面块内仍删单字符。智能键按活动块类型/上下文守卫：围栏/缩进代码、数学、HTML、表格等字面/非结构块内 Enter 保持普通换行、Backspace 不进前缀逻辑（仅围栏开/闭行允许移除围栏前缀）；CRLF 文档中所有结构插入/普通 Enter/空项退出使用 `\r\n`，斜杠插入也按活动块行尾规范化。`reconcile_active` 在标准块拆段/合并时重定位到光标所在块，在活动区域出现自定义/未知未覆盖内容时干净关闭并恢复渲染（包括自定义块斜杠命令插入点后仍有尾随文本时也关闭内联编辑器并保留尾随文本字节），并保留空白待续段；`resync_after_source_change` 保留撤销新块文本后的空白待续状态；重定位后由 `commit_instant_local_edit` 安排焦点回活动编辑器。所有变更仍经 `commit_edit` 最小替换写回共享 `EditingSession`，覆盖撤销/重做、防抖自动保存、写失败草稿保留/重试与导航阻止。
- **11 项格式工具栏与 12 项斜杠面板复用**：`src/editor.rs` 抽出共享 `format_toolbar`/`slash_trigger`/`image_error_banner`；`src/view.rs` 在活动块卡片（group「正在编辑块 n：类型」）内嵌同一 11 项 `role=toolbar`（`strings::FORMAT_BAR`、`strings::FORMAT_*`、`icons`/`format::ALL_ACTIONS`），并在活动块存在且非阅读/非空闲预览时在右下角显示同一圆形 `/` 按钮与 248pt 分组滚动气泡（`palette::body`）；预览在图片失败时显示既有非阻断 `role=alert` 横幅（已加 headless 断言）。`src/surface.rs` 新增 `open_preview_palette`（仍仅在 Preview 非阅读且活动块可开时可用；`open_palette` 仍仅限源编辑屏，工单 10 的 `headless_app_surface` 约束保持不变）。`src/app.rs` 的 `State::apply_format` 在即时预览活动块上先经 `commit_block_editor_state` 结束未提交 IME 并提交局部编辑，再调用纯 `format::apply` 操作局部选区/插入点并提交共享历史后恢复块编辑器焦点；`State::insert_command` 在预览先提交 pending IME，再对活动块局部选区/插入点复用 `strings::SNIPPET_*` 模板（CRLF 按块行尾规范化），在无活动块时追加新块；自定义 tabs/fold/增强代码块命令创建渲染后的自定义块并关闭内联编辑器（尾随文本保留）；「嵌入图片」复用既有 `ImageSession`/`ImagePicker` 流程写入活动块源码，取消/失败保留文档（`can_embed` 在 Preview 非阅读也为真），剪贴板粘贴图片同样写入活动块并自动保存；Source editor 格式工具栏/斜杠/图片流程保持原样；读取模式/空闲预览不渲染活动工具。
- **评审修复问题逐项**：1) 智能 Enter/Backspace 依活动块类型守卫，围栏/缩进代码、数学/HTML 等字面块不再被注入列表标记或剥离字面前缀，仅保留围栏开/闭行前缀移除与普通块的既有行为；2) 空列表项 Enter 以空行真正退出（不再留下会被懒续行吞并的 `- 甲\n`），后续输入渲染新段落（无序/有序/任务均测）；3) 预览格式工具栏与斜杠/图片操作先 `commit_block_editor_state` 提交 pending IME 再应用动作；4) 共享 `blocks::parse_list_prefix` 统一列表/任务/有序语法（保留 `*`/`+`/`-` 与 `1. [ ]` 有序任务、拒绝超 9 位有序数字与 4 空格缩进块起始、Backspace 要求尾部空白、智能键复用同一解析）并保留 CRLF；5) 自定义块斜杠插入无论尾随文本与否均关闭内联编辑器并保留尾随文本；6) 行内格式撤销断言改为真实撤销/重做格式动作，补齐预览图片失败 alert、剪贴板粘贴、阅读/空闲隐藏工具与键盘 inset 非重叠断言，并清理未用绑定/旧注释；7) 文档修正多块重定位/关闭语义、单 Enter 软换行 vs 空行拆段、计数与状态，归档评审报告。
- **验收测试矩阵（单一 headless app seam + 列出的单元测试）**：
  - `tests/headless_instant_writing.rs`（15 项）：原 10 项（`structure_prefixes_backspace_and_undo_redo_change_active_block_kind_live`、`enter_splits_paragraph_and_continues_lists_and_tasks_with_undo_redo`、`format_toolbar_inline_actions_apply_to_active_block_selection_and_live_render`、`slash_palette_all_twelve_commands_insert_in_instant_preview_with_live_render_and_autosave`、`slash_image_embed_inserts_into_empty_active_block_and_renders_as_new_image_block`、`slash_palette_keyboard_touch_scroll_geometry_and_a11y_in_instant_preview`、`slash_insertion_at_active_selection_and_undo_redo_restore_source`、`instant_writing_failure_keeps_draft_blocks_back_navigation_and_retries`、`structure_edit_failure_keeps_draft_blocks_back_navigation_and_retries`、`long_document_structure_edit_keeps_active_editor_visible_and_other_blocks_rendered`）更新覆盖：单 Enter 软换行与双 Enter 拆段、`*`/有序任务续项与空项退出、11 项格式动作真实撤销/重做、自定义块光标在中间带尾随文本关闭并保留字节、图片失败 alert/粘贴/阅读隐藏/空闲隐藏、键盘 inset 下工具栏/编辑器/完成/斜杠均在可视区且彼此不重叠；新增 5 项：`smart_structure_keys_stay_literal_inside_fenced_and_indented_code`（围栏/缩进代码 Enter/Backspace 字面保护）、`empty_list_item_enter_exits_to_a_new_paragraph_for_unordered_ordered_and_task`（无序/有序/任务/`*` 任务/有序任务退出后输入新段落 + 部分任务前缀 Backspace 单字符）、`crlf_structure_edits_preserve_crlf_line_endings`（列表续项/空项退出/普通段落 Enter 保持 CRLF）、`preview_format_and_slash_actions_finish_pending_ime_composition_first`（pending IME 后格式与斜杠保留预编辑文本）、`clipboard_image_paste_embeds_into_active_preview_block_and_autosaves`（预览剪贴板图片粘贴/真实 JPEG data URL/自动保存）。全部仅断言 role/无障碍名称/可见文本/几何/焦点/键盘/真实剪贴板/真实磁盘字节/元素树公开观测，不使用内部 key、私有状态或硬编码主题 hex。
  - `src/instant.rs`（16 项，新增 4 项）：原新增 3 项保持并按新语义更新；新增 `smart_keys_guard_literal_blocks_crlf_task_markers_and_empty_exit` 覆盖围栏/缩进代码/数学上下文保护、开/闭围栏、`*`/有序任务续项、CRLF 结构插入与空项退段；`src/blocks.rs`（8 项，新增 1 项）`shared_list_prefix_grammar_covers_tasks_markers_limits_and_spacing` 覆盖共享解析与块起始缩进/数字上限/任务尾部空白，验证两个调用方不漂移。
  - 既有回归：`headless_instant_preview` 25 项、`headless_format` 13 项、`headless_palette` 14 项、`headless_image_embed` 13 项、`headless_app_surface` 4 项、`headless_theme`（含 208 PNG 审计）保持通过；`headless_a11y`/`zh_cn_strings_audit`/`offline_audit` 保持通过。
- **Golden 与审计基线**：工单 11 未改变任何默认静态场景（新增格式工具栏/右下斜杠按钮/活动工具仅在活动块存在时渲染，默认 `preview`/`blocks`/`library`/`edit-palette` 场景无活动块），208 张主题 golden PNG 全部与 `6ba59b9`（工单 11 分支）及合并树 `78809d0` 逐字节一致，未重新生成任何 PNG；精确目录树/208 张字节唯一/色板 token/PNG 对比度审计与联合审计保持 **6,136 文字 / 3,172 边框区域**（每主题 118/61，书房 8 张 236/122；工单 11 分支自身为 5,980/3,172、230/122；工单 09 历史 6,084/3,068、234/118）。`tests/snapshots/theme/README.md` 记录工单 11 分支与评审修复未改默认基线。
- **验证（本机，无 Android 设备；两轴评审修复后 `fix/11-review` 实测）**：
  - `cargo fmt --check`、`git diff --check`：通过。
  - `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f11 CARGO_BUILD_JOBS=3 cargo clippy --offline --all-targets -- -D warnings`：通过（No issues found）。
  - `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f11 CARGO_BUILD_JOBS=3 cargo check --target aarch64-linux-android --offline`：通过（65 crates compiled，Finished dev profile；最终增量复跑 1 crate 4.16s）；`bash scripts/kotlin-check.sh`：通过（6 app sources + 19 Rune host sources -> 113 classes）；本工单未改 Kotlin/wire/Android。
  - 定向套件：`headless_instant_writing` 15 项通过、`headless_instant_preview` 25 项通过；`cargo test --offline --lib` 56 项（含 `instant` 16 + `blocks` 8）通过；静态 `#[test]` 总数在工单 11 评审修复合并树为 **444**（`headless_instant_writing` 15 + `headless_instant_preview` 25 + `src/instant.rs` 16；合并工单 14 与评审修复前分支 431/合并 437）；合并工单 14 评审修复后当前合并树静态 **451**（`headless_instant_preview` 29 + `headless_instant_writing` 15 + `headless_code_blocks` 17 + `src/instant.rs` 16 + `src/blocks.rs` 10 等）。
  - 全量离线测试（`scripts/coverage.sh` 内 `cargo llvm-cov --offline` 全量跑）：**RC=0**；41 个测试套件/二进制共 **444 项全部通过（0 failed / 0 ignored）**，含 `headless_theme` 18 项（含 `theme_snapshot_baselines_match_png_and_tree` 无环境变量逐字节复验 208 张 golden PNG 与 6,136/3,172 审计）；日志 `/tmp/opencode/amarkdown-target-f11/coverage-f11-run4.log`（首轮 coverage 在并发主机负载下既有 15s 预算测试 `long_document_renders_within_budget_with_bounded_tree_and_scrolls` 以 15.31s 超时失败，单独复跑 13.94s 通过，随后无并发全量复跑通过）。
  - 完整覆盖率：`PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH" CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f11 CARGO_BUILD_JOBS=3 COVERAGE_OUT=/tmp/opencode/amarkdown-target-f11/coverage bash scripts/coverage.sh` → **RC=0**；14 核心模块 = 13 可执行模块全部 ≥80% + `wire.rs` N/A：`blocks 97.06% (1419/1462)`、`instant 95.43% (1441/1510)`、`outline 88.69% (392/442)`、`find 95.82% (321/335)`、`format 99.12% (449/453)`、`stats 93.10% (81/87)`、`settings 99.75% (392/393)`、`images 92.28% (251/272)`、`saf 98.48% (195/198)`、`files 91.76% (412/449)`、`session 92.97% (304/327)`、`theme_file 94.82% (293/309)`、`theme_motion 100.00% (315/315)`、`wire.rs N/A`；生成 `/tmp/opencode/amarkdown-target-f11/coverage/lcov.info` 与 `coverage-report.md`（日志 `/tmp/opencode/amarkdown-target-f11/coverage-f11-run4.log`）。
  - CRAP：`PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH" CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f11 bash scripts/crap-gate.sh --lcov /tmp/opencode/amarkdown-target-f11/coverage/lcov.info --base 8b5ce90` → **RC=0**：`0 of 82 touched functions score above 10`、`[crap-gate] OK: changed functions <= 10 and no baseline regression`；基线回归 `0 regressed、11 improved、191 new、0 moved、990 unchanged、10 removed`。口径说明：为让上次更新于工单 08 的陈旧基线在不刷新 `quality/crap-baseline.json` 下通过，评审修复除将自身 `blocks::block_starter_line` 新增条件提取为 `is_list_starter_line` 外，还将工单 14 引入的既有基线回归 `view::fold_block`、`view::tabs_block`、`blocks::emit_custom_block` 中新增的单分支/末尾换行裁剪循环提取为低复杂度 helper（`fold_header`/`tabs_strip_row`/`custom_block_end`（合并后与工单 14 评审修复分支等价 helper `trim_custom_block_end` 同名替换，行为一致），行为与像素完全一致，208 张 golden 逐字节复验通过）；`quality/crap-baseline.json` **未刷新**（仍 1,011 条、38 个 CC≥10 存量债务；日志 `/tmp/opencode/amarkdown-target-f11/crap-f11.log`）。
  - 快照校验：独立脚本对照 `78809d0` 的 208 张 PNG 做 git blob hash 比对：`base_pngs=208 worktree_pngs=208 different=0 missing=0`；`headless_theme` 18 项（含无环境变量逐字节比对 208 张、精确目录树与联合审计）在 run4 通过；审计仍 **6,136 文字 / 3,172 边框区域**、书房 236/122，未重新生成任何 PNG。
- **范围边界与未验证项**：无新增网络/存储权限、Cargo 依赖、Kotlin/wire、CSS/WebView、外部字体；`docs/android-saf-manual-verification.md` §19 列出的 Android 真机触摸/手动键盘与 IME/软键盘 inset/相册图片选择与后台重编码/TalkBack/长文档性能/生命周期全部 **UNVERIFIED**；GitHub Actions 与 `cargo-mutants` 仍按既有记录未执行。评审报告归档 `.scratch/theme-instant-preview/reviews/11-{standards,spec}.md`，工单 11 已标记 resolved；工单 12/13/15 保持 open。

## 34. 2026-12-30 Rune 升级审计（`0fd8df2`）

### 升级范围与结果

- **依赖升级**：`Cargo.toml` 的 5 个 Rune git 依赖全部从 `fe9b5cfd5409a32d66958d3ecad4645197ae2c75` 升级到 `0fd8df2c22868b647138cae634ff9f9911ac6344`（2026-12-30，`anomalyco/rune` `dev`）；`Cargo.lock` 更新（新增/更新 Rune workspace 成员，65 处新 rev 引用）；`rust-toolchain.toml` 仍为 Rust 1.99.1。[官方 Rune skill](https://github.com/anomalyco/rune/blob/dev/skills/rune/SKILL.md) 已安装到本机 `~/.config/opencode/skills/rune/SKILL.md` 并在 `README.md`/`docs/research/README.md` 记录链接；`scripts/kotlin-check.sh` 改为从 `Cargo.toml` 解析 Rune rev 前 7 位定位 cargo git checkout 的 Android host Kotlin 源，避免硬编码旧 rev 漂移。
- **API/行为兼容**：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-rune CARGO_BUILD_JOBS=4 cargo check --offline --all-targets` 首跑通过（1m37s），无源码修改；`cargo test --offline --lib` 58 项通过；升级后首次完整 `cargo test --offline --no-fail-fast` 结果 **450 通过 / 1 失败**（唯一失败为 `theme_snapshot_baselines_match_png_and_tree`：`light-library.png` 80987 vs 77048 字节，其余 17 项 `headless_theme` 与全部其它套件通过），证明无 API/布局/无障碍/行为回归；`docs/research/` 历史笔记保留旧 rev 记录并在 README 标明当前 pin 与官方 skill 来源优先顺序。
- **快照重新生成**：`AMARKDOWN_REGEN_SNAPSHOTS=1 AMARKDOWN_THEME_AUDIT_REPORT=1 ... cargo test --offline --test headless_theme theme_snapshot_baselines_match_png_and_tree -- --nocapture` → RC=0（307.08s），重新生成 **208/208 张** PNG（8 张书房根文件 + 200 张上游，仍精确 208 张目录树、208 张 SHA-256 互异、尺寸不变）。总大小 **16,384,461 → 18,019,026 字节（约 17.2 MiB）**，单张 **41,676–137,291 字节**；各场景每张变化像素：`library` 11,056–11,590（书房 11,446/11,516）、`preview` 2,147–2,247（2,203/2,240）、`blocks` 1,079–1,169（1,138/1,169）、`edit-palette` 8,239–30,080（29,531/11,586）；52 张 `edit-palette` 合计 1,100,122 变化像素中 1,065,898（96.89%）单通道差 ≤4/255（TPDF dither），其余为字形重栅格。审计区域保持 **6,136 文字 / 3,172 边框**（每主题 118/61；书房 236/122），最差渲染字形对比度 Study 3.63:1、upstream 2.23:1（与升级前一致）。
- **归因（Rune `changelog/unreleased/`）**：
  1. `2026-12-29-unhinted-bundled-inter.md`（#13540）：非 macOS native 的 bundled Inter 改用 unhinted `assets/web/Inter-{Regular,Medium,SemiBold}.ttf`，13 ppem 等小字号不再 TrueType hinted，拉丁字母/数字/标点以设计轮廓重栅格化（无布局位移；450 项非 golden 测试全部通过，几何/交互/无障碍未变）。
  2. `2026-12-28-perspective-homography-and-8bit-dither.md`（#7417/#10317）：8-bit render target 默认启用 element-local TPDF dithering（含 `El::drop_shadow` 与隔离层合成），给 `edit-palette` 斜杠面板/阴影区带来低幅度（主要为 ±1/255）噪点并使 PNG 增大；其余场景也有少量低幅度 dither 边缘像素。该项可通过 `App::dither(false)` 关闭但本轮保留 Rune 默认值，未修改应用行为。
- **测试与门禁（最新 Rune）**：`cargo fmt --check`、`git diff --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo check --target aarch64-linux-android --offline` 均通过；`bash scripts/kotlin-check.sh` 通过（`[kotlin] rune_host=.../0fd8df2/crates/rune/android/src/main/java`；6 应用 + 23 Rune 宿主 Kotlin 源 → **135 classes**，旧 Rune 为 19 源 → 113 classes）。
- **复验记录（最新 Rune，2026-12-30）**：
  - 默认并行 `RUST_TEST_THREADS` 的首次 `scripts/coverage.sh` 在既有 15s 预算测试 `headless_edge_cases::long_document_renders_within_budget_with_bounded_tree_and_scrolls` 以 16.59s 失败（instrumented/并发负载；非 Rune 行为回归；非覆盖率同测单独运行 15.14s 通过）；按工单 14/11 相同做法以 `RUST_TEST_THREADS=1` 顺序复跑通过。
  - `RUST_TEST_THREADS=1 PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH" CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-rune CARGO_BUILD_JOBS=4 COVERAGE_OUT=/tmp/opencode/amarkdown-target-rune/coverage bash scripts/coverage.sh` → **RC=0**：**41 个测试套件/451 项全部通过（0 failed / 0 ignored）**，含 `headless_theme` 18 项（无环境变量逐字节复验 208 张 golden）与 `offline_audit`/`zh_cn_strings_audit`；13 个可执行核心模块全部 ≥80% + `wire.rs` N/A：`blocks 97.22% (1503/1546)`、`instant 95.24% (1460/1533)`、`outline 88.69% (392/442)`、`find 95.82% (321/335)`、`format 99.12% (449/453)`、`stats 93.10% (81/87)`、`settings 99.75% (392/393)`、`images 92.28% (251/272)`、`saf 98.48% (195/198)`、`files 91.76% (412/449)`、`session 92.97% (304/327)`、`theme_file 94.82% (293/309)`、`theme_motion 100.00% (315/315)`、`wire.rs N/A`；LCOV `/tmp/opencode/amarkdown-target-rune/coverage/lcov.info`、报告 `coverage-report.md`。
  - CRAP：`bash scripts/crap-gate.sh --lcov /tmp/opencode/amarkdown-target-rune/coverage/lcov.info --base 6d76e7b` → **RC=0**，`[crap-gate] OK: changed functions <= 10 and no baseline regression`（相对 main 无 .rs 源码改动；基线回归 `0 regressed、11 improved、192 new、0 moved、990 unchanged、10 removed`，其中 `new` 为早于工单 10 的基线身份差异；`quality/crap-baseline.json` 未刷新，仍 1,011 条/38 个 CC≥10 存量债务）。
  - `tests/snapshots/theme/README.md` 已写入逐场景/逐像素理由、旧/新总大小与审计计数，并保留工单 10/14 历史说明；未改动任何源码逻辑、权限、依赖权限、Kotlin/wire 协议或网络配置。
- **未验证/边界**：Android 真机 52 主题/17 featured 动效与新版 Rune 渲染性能、IME、触摸、TalkBack 仍 **UNVERIFIED**（`docs/android-saf-manual-verification.md` §16/§18/§19）；GitHub Actions 与 `cargo-mutants` 未执行；本轮仅本机 Linux headless 与 Android target cargo check/Kotlin 类型检查。

## 35. 2026-12-30 主题入口可达性修复（引导/失效页与文档顶栏）

- **问题与证据**：真机日志 `logs/30_12-20-19-07_021.log` 显示应用已授权文件夹并从文件库点开 `README.md`（`on_press` 命中 `file-card-README.md`），随后停留在预览页；原设置齿轮仅在授权库页可见且预览/编辑顶栏没有主题入口，用户因此找不到切换主题的入口。
- **首次引导/授权失效页（`d495da2`）**：`src/sheet.rs::settings_gear_layer` 在 `FolderState::Ready` 库页与引导/失效 gate 均可见（gate 无「新建」时右对齐）；`src/library.rs::folder_gate` 挂载 `settings_dialog` 与 `theme_overlays`（主题选择器/编辑器/删除确认），未授权文件夹也能打开设置并切换主题。回归测试：`tests/headless_theme_picker.rs::first_run_folder_gate_exposes_settings_and_theme_picker`、更新后的 `tests/headless_settings.rs::settings_gear_stays_hidden_off_library_and_is_available_on_the_folder_gate`。
- **文档顶栏直接入口（本次）**：`src/view.rs` 预览顶栏与 `src/editor.rs` 编辑顶栏在「大纲」与「分享」之间新增仅图标 1px 描边「主题」圆钮（`ICON_THEME`、`strings::THEME`、帮助 `SETTINGS_THEME_HELP`），点击直接 `AppSurface::open_theme_selector()`；`AppSurface` 允许预览/编辑无设置直开并作为互斥 overlay（阅读模式 no-op），`src/library.rs::theme_overlays` 挂载到预览/编辑根层，`theme_selector_dialog` 按来源选择焦点归还 trigger（`settings-theme`/`preview-theme`/`edit-theme`）。回归测试 `tests/headless_theme_picker.rs::preview_and_edit_topbars_open_theme_picker_directly_and_return_focus` 先红（预览顶栏找不到「主题」按钮）后绿；同步更新 `tests/settings_protocol.rs` 直开/互斥/阅读模式/切屏清理断言、`tests/headless_document_actions.rs` 顶栏顺序与几何、`tests/headless_theme.rs` 顶栏计数（预览 6 / 编辑 5）与仅允许主题入口按钮、`tests/headless_instant_preview.rs` Tab 顺序（顶栏 6 按钮）。
- **Golden 基线与审计**：有意重新生成 **156 张**（全部 52 主题的 `preview.png` + `edit-palette.png` + `blocks.png`，顶栏新增 1px 描边「主题」圆钮），**52 张 `library.png`** 逐字节不变；208 张目录树/唯一哈希/尺寸不变（`preview` 390×1420、`blocks` 390×700、`library`/`edit-palette` 390×844）；总大小 **18,019,026 → 18,084,095 字节**，单张 **42,046–137,720 字节**。联合审计 **6,136 文字区域 / 3,328 边框区域**（每主题 118/64，较前 +156 边框 = 每主题 +3；`library` 27/25 不变、`preview` 36/12、`edit-palette` 33/16、`blocks` 22/11；文字区域不变），书房子集 **236 文字 / 128 边框**；最差渲染字形对比度 Study 3.63:1、upstream 2.23:1 不变。`tests/snapshots/theme/README.md` 与 `docs/qa-process.md`/`README.md` 已同步当前权威计数（453 tests / 208 PNG / 6,136·3,328），历史计数保留。
- **验证**：完整 `scripts/check.sh` 通过（453 项测试，0 failed / 0 ignored；fmt、clippy `-D warnings`、Android target check、Kotlin 6 应用 + 23 Rune 宿主源 → 135 classes）；`git diff --check` 通过。Android 真机新顶栏「主题」按钮/触控/TalkBack/键盘自动弹出等仍 **UNVERIFIED**（见 `docs/android-saf-manual-verification.md`）。


## 36. 2026-12-30 固定外观下选择其他类别主题不生效修复

- **问题与复现**：用户把外观固定为「浅色」后，在主题选择器点选深色主题（如书房深色/上游深色）只写入深色槽，界面仍保持浅色外观，必须再手动切到「深色」外观才生效。旧 headless 测试 `fixed_appearance_uses_only_matching_slot_and_stores_other_category_for_later` 把这种延迟生效当作预期。
- **失败回归测试（red → green）**：新增 `tests/headless_theme_picker.rs::fixed_light_selecting_dark_theme_switches_appearance_and_applies_immediately`，在 headless 应用接缝中启动固定浅色 + 深色主题，点击深色卡片后断言：主题选择器关闭回设置、焦点归还、整个设置面板/画布立即解析为所选深色主题色板、外观 radio 变为 `APPEARANCE_DARK`、`KEY_THEME_DARK` 与 `KEY_APPEARANCE=dark` 持久化、重启后仍为该深色主题。修复前在 `selecting a dark theme under fixed light applies it immediately` 失败，修复后通过。
- **实现**：`src/settings.rs` 新增 `AppSettings::select_theme_card(category, preset_id, current_dark, store)`：先按既有规则写入/校验对应类别槽，若所选类别与当前生效明暗不同，则同时把 `AppearanceMode` 固定到该类别并持久化 `appearance`，再返回槽/外观两次写入结果；`src/app.rs` 新增 `State::select_theme_card` 并通过 `record_theme_write` 显示非阻塞写入失败提示；`src/library.rs` 的主题卡片点击改调 `select_theme_card`，使用当前 `theme.kit.dark` 判断是否需要切换外观。`State::set_theme_slot` 保留给宿主/CLI 启动覆盖与内部协议调用，不改变外观。
- **行为**：跟随系统时选择当前已生效类别保持跟随系统；选择其他类别会固定到该类别并立即应用；固定浅/深时选择同类别保持固定模式；选择另一类别切换固定外观并立即应用；同类别卡片与主题编辑器等既有槽位行为保持。写入失败时内存槽与外观切换仍生效并显示既有非阻塞提示。
- **测试与文档同步**：`tests/headless_theme_picker.rs` 更新旧“延迟生效”断言并新增上述回归（11 项）；`tests/settings_protocol.rs` 新增 `select_theme_card_switches_appearance_when_category_differs` 覆盖同类别保持跟随系统、跨类别切换并持久化、双向切换与写失败保留内存（11 项）。同步 `README.md`、`GLOSSARY.md`、`docs/amarkdown-design.md`、`docs/amarkdown-theme-instant-preview-design.md`、`docs/amarkdown-upstream-alignment.md`、`docs/android-saf-manual-verification.md`（§11 真机项仍 UNVERIFIED）与 `tests/snapshots/theme/README.md` 当前计数；未改动任何 golden PNG/布局/权限/依赖/网络/Kotlin/wire 协议。
- **验证**：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-main CARGO_BUILD_JOBS=5 bash scripts/check.sh` 为 **RC=0**：455 项测试全部通过（含 208 张 golden 快照逐字节校验、`headless_theme_picker` 11 项、`settings_protocol` 14 项）、fmt、clippy `-D warnings`、Android target check、Kotlin 6 应用 + 23 Rune 宿主源 → 135 classes；另以 `--fast` 跑过同一套检查（454 通过 + 跳过 1 项 golden snapshot）。`git diff --check` 干净；未改动任何 golden PNG、布局默认值、权限、依赖、网络、Kotlin 或 wire 协议。Android 真机主题卡片触摸/键盘/持久化仍 **UNVERIFIED**。

## 37. 工单 05：动效阈值回归与弱断言清理

- **新回归（单一 headless 接缝）**：`tests/headless_theme_motion.rs::inline_edit_across_motion_thresholds_and_undo_updates_protection` 在即时预览内联编辑小段落，经设置 UI 关闭输入暂停后，分别让真实源码跨过/降回 64 KiB（UTF-8 字节）与 30,000 Unicode 字符阈值并撤销：先断言活动块文本与跨阈值后的动效层挂载/卸载及 450ms 可观察姿态变化/静止（此时磁盘仍保持编辑前字节，证明大型文件保护随最新内存源码即时切换而非等自动保存），再推进防抖后断言磁盘写入字节精确；静态 featured 装饰保留。未发现实现缺陷，无需源码修复。
- **弱断言修正**：`motion_is_static_on_non_featured_study_custom_and_non_preview_surfaces` 的原 `starts_with(before) || contains('新')` 改为断言源码编辑器与磁盘字节精确等于追加后的完整文本（返回预览前落盘），未输入或输入错位都会失败。
- **清理引擎 metadata/私有状态耦合**：`tests/headless_theme_motion.rs` 移除 `loop_phase`、`animating()`、`presentation_count`、`rt.state.surface`、`rt.state.session`、`next_wake` 断言；改用元素树 `presentation` 角色与父子关系（叶子 `presentation` 子节点识别静态装饰，无魔法尺寸阈值）定位装饰子树，断言动效元素挂载数量、装饰姿态在 450ms 内的可观察变化或冻结（50ms 姿态推进由其他动效用例覆盖）、静态装饰仍在预览卡片内，以及工具栏/阅读退出/源码编辑器等可观察角色与焦点；开关/持久化仍经设置 UI 与重开观察。
- **补充协议断言（既有 `tests/theme_motion_protocol.rs`，无新接缝）**：`motion_plan_covers_intensity_protections_and_surfaces` 固定 `MOTION_FPS == 30.0`；`runtime_caches_document_counts_and_typing_deadline` 增加 64 KiB 字节阈值上下切换与缩回后 `large_document()` 清除的同步断言，配合既有 30,000 字符与阈值边界纯逻辑矩阵。
- **边界**：未改生产源码、默认布局、主题/纹理、208 张 golden PNG、权限/依赖/网络/Kotlin/wire；完整检查与全局计数同步由工单 07 收尾。

## 38. 工单 06：覆盖率实测与门禁扩围

- **实测口径与证据（2026-12-30，最新代码 `6723e08`，已含工单 01–05）**：在隔离目标目录重新生成新鲜 LCOV（不复用旧缓存），使用
  `cargo-llvm-cov 0.9.4` + Rust 1.99.1 对应 LLVM 23 工具：
  `RUST_TEST_THREADS=1 PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH" CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-tq-06 CARGO_BUILD_JOBS=4 COVERAGE_OUT=/tmp/opencode/amarkdown-target-tq-06/coverage bash scripts/coverage.sh --lcov-only`
  → **RC=0**；全量测试 **41 套件 / 468 项全部通过（0 failed / 0 ignored）**；LCOV
  `/tmp/opencode/amarkdown-target-tq-06/coverage/lcov.info`（日志 `/tmp/opencode/tq-06-first-coverage.log`）。
  下表按 LCOV `DA` 记录逐模块合并（同一行取最大命中）统计每个 `src/*.rs` 非 Android 模块的行覆盖率；`wire.rs`、
  `icons.rs`、`lib.rs` 的无 `DA` 记录分别是常量表 / 图标常量 / 模块导出与 `android_main!` 宏；`android.rs` 为 Android-only
  host cfg 模块（0/0），按决定不纳入 host 门禁，故不在非 Android 表中计入门禁。

| Module | Line coverage | Covered/Total | Gate |
| --- | ---: | ---: | --- |
| `src/app.rs` | 95.52% | 1129/1182 | included（新） |
| `src/blocks.rs` | 97.22% | 1503/1546 | included（既有） |
| `src/editor.rs` | 100.00% | 481/481 | excluded（UI 渲染胶水） |
| `src/files.rs` | 91.76% | 412/449 | included（既有） |
| `src/find.rs` | 95.82% | 321/335 | included（既有） |
| `src/format.rs` | 99.12% | 449/453 | included（既有） |
| `src/frame.rs` | 100.00% | 14/14 | excluded（UI 布局常量胶水） |
| `src/icons.rs` | — | 0/0 | excluded（SVG 常量数据，无 DA） |
| `src/image_picker.rs` | 86.96% | 20/23 | included（新） |
| `src/image_session.rs` | 95.74% | 135/141 | included（新） |
| `src/images.rs` | 92.28% | 251/272 | included（既有） |
| `src/instant.rs` | 95.71% | 1472/1538 | included（既有） |
| `src/lib.rs` | — | 0/0 | excluded（导出/宏入口，无 DA） |
| `src/library.rs` | 99.10% | 2413/2435 | excluded（UI 面板/弹层胶水） |
| `src/library_session.rs` | 95.51% | 680/712 | included（新） |
| `src/main.rs` | 100.00% | 3/3 | excluded（二进制入口胶水） |
| `src/outline.rs` | 88.69% | 392/442 | included（既有） |
| `src/palette.rs` | 100.00% | 223/223 | excluded（斜杠面板 UI 胶水） |
| `src/root.rs` | 86.96% | 60/69 | included（新） |
| `src/saf.rs` | 98.48% | 195/198 | included（既有） |
| `src/session.rs` | 92.97% | 304/327 | included（既有） |
| `src/settings.rs` | 99.76% | 410/411 | included（既有） |
| `src/share.rs` | 100.00% | 9/9 | included（新） |
| `src/sheet.rs` | 98.41% | 124/126 | excluded（StudySheet 布局胶水） |
| `src/stats.rs` | 93.10% | 81/87 | included（既有） |
| `src/strings.rs` | 95.43% | 188/197 | excluded（zh-CN 文案/格式化 UI 胶水） |
| `src/surface.rs` | 100.00% | 182/182 | included（新） |
| `src/theme.rs` | 99.37% | 626/630 | included（新） |
| `src/theme_builtin.rs` | 100.00% | 31/31 | included（新） |
| `src/theme_editor.rs` | 97.08% | 266/274 | included（新） |
| `src/theme_file.rs` | 94.82% | 293/309 | included（既有） |
| `src/theme_motion.rs` | 100.00% | 315/315 | included（既有） |
| `src/view.rs` | 99.88% | 1636/1638 | excluded（Rune 视图渲染胶水） |
| `src/wire.rs` | — | 0/0 | included（唯一 `allowed_no_code` N/A：常量表） |

- **扩围决定（纳入 10 个新模块，共 24 核心模块 = 23 可执行 + `wire.rs` N/A）**：所有非 Android 可执行模块实测均
  ≥80%（最低 `image_picker`/`root` 86.96%，其次 `outline` 88.69%），没有低于 80% 的可执行候选。按“稳定 ≥80% 且非纯 UI
  胶水”纳入：`app`（应用 State 导航/会话编排）、`surface`（AppSurface 屏幕/浮层/通知状态机）、`library_session`（库树/搜索/确认/权限会话逻辑）、
  `theme`（主题模型/槽位/自定义主题校验与解析）、`theme_builtin`（固定 52 预设目录构造）、`theme_editor`（草稿/校验/对比度警告逻辑）、
  `image_session`（图片编码任务状态机）、`image_picker`（平台图片选择 seam + host 读取）、`root`（笔记根授权状态与 FileProvider 转发）、
  `share`（分享 seam + wire 结果映射）。既有关卡 13 模块按同一新鲜数据复测全部 ≥80% 并保留；`wire.rs` 仍是唯一
  `allowed_no_code` N/A，其余 23 个门禁模块零 `DA` 记录仍按失败处理；`android.rs` 不纳入 host 门禁。
- **未纳入候选与理由**：`view.rs`、`library.rs`、`editor.rs`、`sheet.rs`、`frame.rs`、`palette.rs`、`strings.rs` 虽实测
  ≥80%（多为 98–100%），但属于 Rune 视图渲染、布局几何/弹层、slash 面板或 zh-CN 文案展示胶水，由 headless 可观察测试覆盖而不作为核心逻辑硬门禁；
  `main.rs`（100%，3/3）为二进制入口胶水；`lib.rs`/`icons.rs` 无 `DA` 记录（模块导出/宏入口与 SVG 常量数据，非 `wire.rs` 不允许作为
  N/A 加入）；`android.rs` 仅 Android 目标编译（host 0/0）按决定排除。以上候选均不强行设门槛，无低于 80% 的可执行模块需要记录为补测候选。
- **脚本/CI/文档同步**：`scripts/coverage.sh` 的 targets 扩至上述 24 个模块并同步头部说明/`--help` 范围（`wire` 仍为唯一
  `allowed_no_code`，非 `wire` 零记录失败与 `STRICT`/`CI` skip 语义不变）；`.github/workflows/ci.yml` coverage step 名称同步为
  “24 core modules = 23 executable + wire.rs N/A”；`README.md`、`AGENTS.md`、`docs/qa-process.md` 同步当前模块数/纳入清单与本次结果。
  CRAP 门禁仍为改动函数 ≤10 + `quality/crap-baseline.json` 不退化（未改脚本/基线），变异测试仍为 5 模块 report-only（未改脚本/工作流）；
  未启用密钥扫描/Gherkin runner/e2e，未引入新依赖/权限/网络，未修改任何 golden PNG、生产源码、Kotlin/wire 协议或布局。
- **扩围后完整验证**：脚本扩围后执行
  `RUST_TEST_THREADS=1 PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH" CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-tq-06 CARGO_BUILD_JOBS=4 COVERAGE_OUT=/tmp/opencode/amarkdown-target-tq-06/coverage bash scripts/coverage.sh`
  → **RC=0**；**41 套件 / 468 项测试全部通过**；24 核心模块 = 23 可执行模块全部 ≥80% + `wire.rs` N/A，生成
  `/tmp/opencode/amarkdown-target-tq-06/coverage/lcov.info` 与 `coverage-report.md`（日志 `/tmp/opencode/tq-06-final-coverage.log`）。
  另外 `bash -n scripts/coverage.sh`、`bash scripts/coverage.sh --help`、`git diff --check` 通过；缺失 `cargo-llvm-cov` 时
  `env PATH=/usr/bin:/bin bash scripts/coverage.sh` 打印 `[skip]` 并退出 0，`STRICT=1` 退出 1（日志
  `/tmp/opencode/tq-06-skip-{local,strict}.log`）；定向文档审计 `offline_audit` 5 项、`zh_cn_strings_audit` 5 项全部通过
  （直接复跑覆盖率构建中的测试二进制）。CRAP 与变异脚本/基线未改，工单 07 再做最终全量 `scripts/check.sh` 与全局计数同步。
  Android 真机能力仍 **UNVERIFIED**，本工单未执行/声称真机验证。

## 39. 工单 07：文档同步与完整验证收尾（测试质量跟进）

- **范围与计数同步（分支 `ticket/tq-07-docs-sync`，基于 integration 合并树 `f229c64`）**：
  同步文档中的当前权威计数为 **468 项静态测试**（455 + 跟进工单 01–05 新增 13 项：工单 01 +3
  `headless_instant_preview`/`headless_instant_writing`、工单 02 +3 `headless_library_actions`、工单 03 +3
  `headless_instant_preview`、工单 04 +3 `headless_theme_picker`、工单 05 +1 `headless_theme_motion`）、
  **208 张主题 golden PNG**（52 preset × 4 屏；本跟进未改任何 PNG）、**6,136 文字 / 3,328 边框区域**、
  **24 个核心覆盖率模块 = 23 个可执行 + `wire.rs` N/A**（工单 06 实测扩围，见 §38）；已同步
  `README.md`、`AGENTS.md`、`docs/qa-process.md`（六类矩阵、G/W/T 映射、门禁结果与发布前清单）、
  `docs/test-quality-followup-design.md`（顶部标注实施前快照并指向当前权威计数）、
  `tests/snapshots/theme/README.md` 与 `.github/workflows/ci.yml` 测试步骤名（`148`→`208 theme golden
  snapshots`，纯文案），并在 `docs/amarkdown-audit.md` 顶部更新权威计数；历史工单/快照段落仅保留原记录，
  未回改历史数字；未修改 spec、ticket markdown 或其他工作树。
- **完整 `scripts/check.sh`（全量，非 `--fast`）**：
  `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-tq-07 CARGO_BUILD_JOBS=4 bash scripts/check.sh`
  → **RC=0**（日志 `/tmp/opencode/tq-07-check.log`）：
  - `cargo fmt --check` 通过；`cargo clippy --offline --all-targets -- -D warnings` 通过（无 warning）；
  - `cargo test --offline` **468 passed / 0 failed / 0 ignored**（41 个测试套件 + doc-tests 0 项），
    其中 `tests/headless_theme.rs::theme_snapshot_baselines_match_png_and_tree ... ok`（208 张 golden
    逐字节校验通过，测试耗时超过 60s 但最终通过）；
  - `cargo check --target aarch64-linux-android --offline` → `[android] OK: aarch64-linux-android cargo
    check passed`；`bash scripts/kotlin-check.sh` → `[kotlin] OK: 6 app sources + 23 Rune host sources ->
    135 classes`（`rune_host=.../0fd8df2/crates/rune/android/src/main/java`，无 skip）。
- **Golden PNG 逐字节与目录树复核**：`tests/snapshots/theme/` 共 **208 张 PNG**，SHA-256 **208 个互不重复**，
  总大小 **18,084,095 字节**，单张 **42,046–137,720 字节**；`git diff 81b5070 -- 'tests/snapshots/theme/**/*.png'`
  为空（208 张 PNG 相对跟进前基线零变更，无新增/缺失路径；仅 `tests/snapshots/theme/README.md` 计数说明
  有 +4/−2 文档改动），全量 golden 测试通过。未刷新任何 golden PNG。
- **覆盖率（全量 `scripts/coverage.sh`）**：
  `PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH"
  CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-tq-07 RUST_TEST_THREADS=1 bash scripts/coverage.sh`
  → **RC=0**（日志 `/tmp/opencode/tq-07-coverage.log`）：**41 套件 / 468 项测试全部通过**（0 failed /
  0 ignored，含 208 张无环境变量逐字节 golden）；**24 核心模块 = 23 个可执行模块全部 ≥80% + `wire.rs`
  N/A**，逐模块结果与 §38 表一致：
  `blocks 97.22% (1503/1546)`、`outline 88.69% (392/442)`、`find 95.82% (321/335)`、
  `format 99.12% (449/453)`、`stats 93.10% (81/87)`、`settings 99.76% (410/411)`、
  `images 92.28% (251/272)`、`saf 98.48% (195/198)`、`files 91.76% (412/449)`、
  `session 92.97% (304/327)`、`theme_file 94.82% (293/309)`、`theme_motion 100.00% (315/315)`、
  `instant 95.71% (1472/1538)`、`app 95.52% (1129/1182)`、`surface 100.00% (182/182)`、
  `library_session 95.51% (680/712)`、`theme 99.37% (626/630)`、`theme_builtin 100.00% (31/31)`、
  `theme_editor 97.08% (266/274)`、`image_session 95.74% (135/141)`、`image_picker 86.96% (20/23)`、
  `root 86.96% (60/69)`、`share 100.00% (9/9)`、`wire.rs N/A`。LCOV 与可读报告当时写入
  `/tmp/opencode/amarkdown-target-tq-07/coverage/{lcov.info,coverage-report.md}`（仅临时 target 产物，
  未提交；记录结果后该临时目录已清理，完整运行输出保留在 `/tmp/opencode/tq-07-coverage.log`，
  `coverage-report.md` 位于 `$CARGO_TARGET_DIR/coverage/`，仓库未跟踪该目录）。
- **CRAP 门禁（base `81b5070`，并记录首次失败与最小基线修复）**：
  `PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH"
  bash scripts/crap-gate.sh --lcov /tmp/opencode/amarkdown-target-tq-07/coverage/lcov.info --base 81b5070`
  首次运行（日志 `/tmp/opencode/tq-07-crap.log`）：changed-function gate **通过**（`0 of 4 touched
  functions score above 10`；8 个改动 Rust 文件在分析范围外被跳过，39 analyzed / 31 in LCOV / 31 matched
  的 Android-only/prototype/examples 警告为既有范围），但基线回归 **失败**（`CRAP_RC=1`）：
  `5 regressed`（`theme_selector_dialog` 8→10、`LibrarySession::confirm_dialog` 4.016→6.036、
  `settings_gear_layer` 2→3、`AppSurface::open_exclusive` 5→6、`AppSurface::open_theme_selector` 4→5；
  伴随 `14 improved、195 new、0 moved、982 unchanged、10 removed`）。其中前 4 个来自跟进分支之前主线
  已合并的主题入口/固定外观提交（基线最后更新于工单 08 评审 `a2f36ca`，此后主线 `d495da2`
  `settings_gear_layer`、`5dcc89f` 文档顶栏入口涉及 `theme_selector_dialog`/`AppSurface::open_exclusive`/
  `AppSurface::open_theme_selector`、`ebe2317` 固定外观切换涉及 `theme_selector_dialog`，均未刷新基线），
  `confirm_dialog` 来自跟进工单 02 的确认对话框授权复查（+2 CC、CRAP 6.036 ≤10）。按规格
  “仅刷新被改动/回归函数、不清理历史 CRAP 债务”，这 4 条非分支改动刷新是对已合并主线遗留基线漂移的
  最小例外（不回退它们则 `crap-gate.sh` 以 4 regressed 失败；保留它们只让 baseline 与当前分析函数一致，
  不放宽阈值且不清历史债），仅定向更新 `quality/crap-baseline.json` 中这 5 条记录的
  line/cyclomatic/coverage/crap/uncovered（基线仍 **1,011 条**，未全量重生成，未触碰 95 个历史
  CRAP >10 函数；`theme_selector_dialog` CC 到 10 使基线 CC≥10 计数 38→39）。审阅 diff 后重跑
  （日志 `/tmp/opencode/tq-07-crap-after.log`）
  → **RC=0**：`0 of 4 touched functions score above 10`、`0 regressed、14 improved、195 new、0 moved、
  987 unchanged、10 removed`、`[crap-gate] OK: changed functions <= 10 and no baseline regression`。
- **未声明变更/边界核对**：
  - 视觉/权限/网络/依赖：`git diff 81b5070..f229c64 -- tests/snapshots/theme AndroidManifest.xml
    Cargo.toml Cargo.lock android/ src/android.rs src/wire.rs scripts/check.sh scripts/mutants.sh
    .github/workflows/mutation.yml` 为空；跟进分支生产源码改动仅 `src/instant.rs` BOM 扫描范围修复、
    `src/library_session.rs` 确认前授权复查、`src/app.rs` 丢弃关闭选择器前迟到结果 3 处最小行为修复，
    无布局/主题/权限/网络/依赖/Kotlin 协议变化。工作树与 base 无 keystore/`.env`/凭据/密钥文件。
  - 门禁边界：未启用密钥扫描（无脚本/CI step 变更，`offline_audit` 5 项通过）、未引入 Cucumber/Gherkin
    runner 或 e2e/仪器化测试，变异测试仍为 5 个纯逻辑模块 report-only（脚本/工作流未改，真实分数仍
    **UNVERIFIED**，本机缺 `cargo-mutants` aarch64 预编译；`bash scripts/quality-doctor.sh` 实测
    7 ok / 1 warn / 0 fail）；CRAP 历史债未清理、阈值未放宽。
  - 文档编辑后定向复跑 `offline_audit` 5 项与 `zh_cn_strings_audit` 5 项通过（均 5 passed / 0 failed）；
    `git diff --check` 通过、`git status --short` 仅包含本工单文档 + `quality/crap-baseline.json`
    5 条定向刷新（提交后工作树 clean）。
  - **Android 真机项仍全部 UNVERIFIED**：SAF 选目录/持久化授权、写入交换、系统相册/剪贴板/分享/文件
    选择器、IME/软键盘/键盘 inset、TalkBack、SharedPreferences 持久化、主题卡片触摸与动效性能/后台
    生命周期等均未在本机设备执行，不得以 headless 结果代替；按 `docs/android-saf-manual-verification.md`
    手动清单（§11/§16/§17/§18/§19 等）逐条验证后再更新状态。GitHub Actions workflow 本机未实际执行；
    工单 07 未修改/关闭任何 issue markdown（由父代理审阅后处理）。

## 40. 测试质量跟进两轴评审修复（2026-12-30）

- **存储键/内部状态断言清理**：新增/修改的 headless 测试不再读设置存储键或种子 `KEY_APPEARANCE`。
  `tests/headless_theme_picker.rs::partial_settings_write_failure_slot_succeeds_appearance_fails_keeps_memory_and_restart_is_predictable`
  改经设置 UI 选择固定浅色，`AppearanceWriteFailureStore` 仅保留根据 `KEY_APPEARANCE` 键注入失败的测试钩子，
  重启在深色系统下通过可观察浅色色板、外观 radio 与已持久化深槽卡片验证可预测行为；
  `first_run_gate_fixed_light_selecting_dark_theme_switches_appearance_and_persists_across_restart` 与
  `revoked_gate_fixed_dark_selecting_light_theme_switches_appearance_and_persists_across_restart` 同样经设置 UI
  建立固定外观并删除原始 store key 断言；
  `tests/headless_theme_files.rs::pending_theme_file_results_are_polled_without_losing_in_memory_state`
  以重启后选择器卡片集合与状态提示替代 `stored_themes`/`stored_themes_opt` 键读取，并补齐导入挂起期间的导出
  尝试、导出挂起期间的导入/重复操作、关闭后迟到导入/导出结果忽略与重启持久化验证。
- **测试强度补强**：`tests/headless_instant_preview.rs::active_block_pending_text_and_ime_copy_share_latest_source_and_keep_editing`
  增加复制后中间光标插入位置与分享后选区替换边界断言；
  `deleting_current_note_after_custom_source_entry_clears_return_and_selection` 在自定义块 Source 编辑后经
  「预览」返回（实际消费自定义源码返回状态并恢复活动块草稿），离开/删除/打开另一篇后仍断言无旧活动块、选区
  或源码返回残留（未发现生产缺陷，无需源码修复）；`tests/headless_theme_motion.rs::inline_edit_across_motion_thresholds_and_undo_updates_protection`
  经设置 UI 关闭输入暂停，先断言跨阈值保护在自动保存前随内存源码即时切换（磁盘仍为旧字节），再推进防抖断言
  精确磁盘字节，避免重复 1.6s 等待；`ornament_present` 改以装饰子树的叶子 `presentation` 节点结构化识别，移除
  50/120 魔法尺寸阈值；`tests/headless_instant_writing.rs` 提取损坏 PNG 剪贴板夹具并移除重复断言；
  `tests/headless_library_actions.rs` 提取撤销确认镜像夹具。
- **已知债务（按规格 line 79 记录、不扩散到新测试）**：`tests/headless_android_shell.rs` 的
  `rt.state.surface.screen()`/`rt.state.session.doc()`、`tests/headless_a11y.rs` 的 `s.image_session.error()`
  与 `rt.state.session.source()`、`tests/headless_code_blocks.rs` 的 `rt.state.session.source()` 等旧断言保留；
  既有 headless 套件（`tests/headless_a11y.rs`、`headless_android_shell.rs`、`headless_code_blocks.rs`、
  `headless_edge_cases.rs`、`headless_editor.rs`、`headless_fold.rs`、`headless_image_embed.rs`、
  `headless_library.rs`、`headless_preview.rs`、`headless_tabs.rs`、`headless_theme.rs` 等）仍使用 `by_key`/
  内部 key 查询；旧 `headless_theme_picker.rs`/`headless_theme_files.rs`/`headless_theme_editor.rs`/
  `headless_theme_motion.rs`/`headless_settings.rs` 用例仍直接读写 `KEY_*` 设置键。以上均为本分支未改动的
  既有债务，后续迁移时改为可观察角色/名称/文本/重启行为断言；设置键序列化/回退协议合同仍由
  `tests/settings_protocol.rs` 验证。
- **CRAP 基线例外**：`quality/crap-baseline.json` 的 4 条非分支改动函数刷新是基线最后更新 `a2f36ca` 之后
  主线 `d495da2`/`5dcc89f`/`ebe2317` 遗留漂移的最小例外（详见 §39）；回退会令门禁报 4 regressed，保留仅使
  基线追平当前分析函数，未清理历史 CRAP >10 债务、未放宽阈值或改脚本。
- **文档与验证**：修正 §37 阈值断言时序与 §39 PNG diff/临时产物路径说明，补齐 `docs/qa-process.md` §1/§3
  具体测试名 G/W/T 映射；当前权威计数仍为 **468 项测试**（本次未增删测试函数）、**208 张 golden PNG**、
  **24 个核心模块 = 23 个可执行 + `wire.rs` N/A**。隔离
  `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-tq-review` 下验证：`cargo fmt --all -- --check` 通过；
  `cargo clippy --offline --all-targets -- -D warnings` RC=0；定向套件 `headless_theme_picker` 14、
  `headless_theme_files` 7、`headless_instant_preview` 33、`headless_instant_writing` 17、
  `headless_library_actions` 24、`headless_theme_motion` 12 全部通过；`cargo test --offline --test
  offline_audit --test zh_cn_strings_audit` 5+5 通过；完整
  `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-tq-review CARGO_BUILD_JOBS=4 bash scripts/check.sh`
  RC=0：**468 passed / 0 failed / 0 ignored**（42 个结果行含 doc-tests 0；含 208 张 golden 逐字节通过）、
  fmt、clippy、Android target check 与 Kotlin（6 app + 23 Rune host → 135 classes）均通过（日志
  `/tmp/opencode/tq-review-check.log`）；`git diff --check` 干净。未重跑 `scripts/coverage.sh`/
  `scripts/crap-gate.sh`（本次仅测试/文档改动，未改 `src/`、脚本或基线；按既有
  `/tmp/opencode/tq-07-crap.log` 与基线 diff 复核，回退那 4 条非分支刷新会重现 4 regressed 失败，故保留
  并记录本节例外）。

## 41. Android 文件管理器打开/编辑外部 Markdown 与系统返回收尾（2026-12-30）

- **范围**：实现系统文件管理器点击/编辑 `.md`/`.markdown` 时用 AMarkdown 打开并写回。
  - `AndroidManifest.xml`：`MainActivity` 设 `android:launchMode="singleTop"`；新增两组
    `VIEW` + `EDIT` intent-filter（`DEFAULT` + `BROWSABLE`，`content` + `file` scheme）：
    `text/markdown`/`text/x-markdown`，以及约束 `.*\\.md`/`.*\\.markdown` `pathPattern` 的
    `text/plain`（避免劫持无关文本）；未新增权限/服务/网络/依赖。
  - 新 `android/src/dev/amarkdown/ExternalFileBridge.kt`：后台线程读取有界 32 MiB URI 字节
    （`MAX_OPEN_BYTES` 对齐 `wire::MAX_ANDROID_INPUT_BYTES`）、`OpenableColumns.DISPLAY_NAME`
    与点号 `lastPathSegment` 显示名回退（仍缺失时 Rust 用 `strings::EXTERNAL_FALLBACK_NAME`
    「外部文件.md」）、best-effort `takePersistableUriPermission`（`SecurityException` 等忽略）、
    Markdown 名称/MIME 拒绝、单调 token 最新 pending 结果、两阶段 pending URI（`takePendingOpenBytes`
    保留 URI，`acceptPendingOpen`/`discardPendingOpen` 才切换或丢弃），以及活动 URI 的
    **provider 控制、非原子、best-effort** 写回（`openOutputStream "wt"` 回退 `"w"` + flush +
    `FileOutputStream.fd.sync()` 尽力；`SecurityException`→`revoked`，其他→`unwritable`）
    与 `clearActive`；所有失败返回 wire code，不崩溃。`MainActivity` 在 `onCreate`（仅
    `savedInstanceState == null` 冷启动处理一次）、`onNewIntent`（处理后 `runeView.postWake()`）
    接线，`onDestroy` 解绑。
  - 新 `src/external.rs`：`ExternalDocuments` trait（pending 状态/名称/字节、accept/discard、
    active 写回、clear）、`UnsupportedExternalDocuments` host 默认、wire 状态/写结果保守解析
    （未知状态→`ReadError`、未知写结果→`Unreadable` 而非成功）、`ExternalFileProvider` /
    `PendingOpenProvider` 适配 `FileProvider`。`State::with_external_documents(...)` 注入测试
    fake；`State::poll`/前台生命周期 hook 轮询 pending（`pending` 时 `wake_after(100ms)`）。
  - `src/session.rs`：`EditingSession::open/flush/poll` 参数改为 `&dyn FileProvider`（object-safe
    coercion，既有调用兼容）。`src/app.rs`：pending 打开先校验 UTF-8 并经当前活动 provider
    （库根或上一个外部 URI）flush 当前草稿，失败保留草稿/「保存失败」+重试并丢弃 pending 外部
    打开；成功经同一 `EditingSession` 打开，后续 flush/poll/retry/生命周期写回全部走外部
    provider；外部文档不进库树/行/搜索/授权，库未授权（Unselected/Revoked）时也能显示；返回
    先 flush 外部 URI，失败保留草稿+重试，成功清活动 URI、关闭独立会话并回库/gate；库笔记
    仅在退出外部文档后可打开。失败/超大/不支持/非法 UTF-8 用现有非阻断 `alert` notice 与
    `src/strings.rs` 新文案提示。
  - 最小跨面修改（因必要而非顺手改动）：`src/wire.rs` + `Wire.kt` 追加 6 个
    `EXTERNAL_OPEN_STATUS_*` 常量；`src/android.rs` 追加 `ExternalFileBridge` JNI 绑定；
    `src/strings.rs` 新增 5 条 UI 文案；`src/view.rs` 仅在外部文档激活时跳过文件夹 gate；
    `src/sheet.rs` 仅修正 gate 齿轮在外部文档上隐藏，并将同一 document notice 挂到库/gate
    root layer（使库/gate 上的外部打开失败提示可见）。未改 `SafBridge.kt`/库/编辑器/协议
    其他行为，未新增依赖/权限/网络。
- **新增测试与静态计数**：基线 `e6599ef` 为 **472 项**（468 + Android 系统返回 4 项
  `tests/headless_back_gesture.rs`）；本分支新增 **14 项** → **486 项**静态测试：
  - `tests/headless_external_open.rs` **12 项**（单一 headless app seam + `FakeExternalDocuments`）：
    `external_open_from_library_shows_preview_and_back_returns_without_adding_row`、
    `external_instant_and_source_edits_autosave_back_to_active_uri`、
    `external_save_failure_keeps_draft_and_retry_writes_when_provider_recovers`、
    `external_back_flush_failure_stays_with_draft_and_retry_then_back_clears`、
    `external_open_while_library_note_dirty_flushes_library_draft_first`、
    `external_open_flush_failure_preserves_library_draft_and_blocks_switch`、
    `second_external_open_flushes_current_external_draft_and_switches_to_latest`、
    `rapid_and_pending_external_opens_keep_latest_pending_result`、
    `external_open_failures_and_invalid_utf8_show_alert_and_preserve_current_content`、
    `external_open_and_back_work_without_authorized_library_folder`、
    `external_document_supports_outline_reading_stats_and_find`、
    `external_preview_edit_and_failure_notice_pass_a11y_and_geometry_at_both_viewports`。
  - 补充协议/静态检查（按审计豁免规则列入）`tests/wire_protocol.rs` **2 项**：
    `external_open_statuses_and_write_results_parse_conservatively`（6 状态 + 未知回退、
    write `ok`/7 错误码/未知不成功）、
    `external_bridge_manifest_and_jni_contract_match_rust_expectations`（manifest
    VIEW/EDIT/DEFAULT/BROWSABLE/content/file/MIME/pathPattern/singleTop、ExternalFileBridge
    7 个 `@JvmStatic` JNI 方法名与 Rust `src/android.rs` CStr 对应、MainActivity bind/unbind/
    handleIntent/onNewIntent/postWake 接线、`MAX_OPEN_BYTES` 对齐）；既有
    `wire_constants_match_kotlin_sources_and_input_cap` 常量表同步由 44 项扩为 50 项。
- **验证证据（隔离 `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-external`，`CARGO_BUILD_JOBS=4`）**：
  - `cargo test --offline --test headless_external_open --test wire_protocol`：**15 passed**
    （12 + 3 wire_protocol，含既有常量测试）。
  - `cargo fmt --all -- --check`：通过；`cargo clippy --offline --all-targets -- -D warnings`：
    RC=0 无 warning；`cargo check --target aarch64-linux-android --offline`：通过；
    `bash scripts/kotlin-check.sh`：`[kotlin] OK: 7 app sources + 23 Rune host sources -> 145
    classes`（含新 `ExternalFileBridge.kt`）。
  - `cargo test --offline --test offline_audit --test zh_cn_strings_audit`：**10 passed**；
    `--test saf_protocol --test session_protocol --test files_provider`：**25 passed**。
  - 完整 `RUST_TEST_THREADS=2 CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-external
    CARGO_BUILD_JOBS=4 bash scripts/check.sh`：**RC=0**（日志
    `/tmp/opencode/external-check-full2.log`）：44 个结果行合计 **486 passed / 0 failed / 0
    ignored**（含 `tests/headless_theme.rs::theme_snapshot_baselines_match_png_and_tree ... ok`
    208 张 golden 逐字节校验）；fmt、clippy `-D warnings`、Android target check
    （`[android] OK`）、Kotlin（`[kotlin] OK: 7 app sources + 23 Rune host sources -> 145
    classes`）均通过。共享主机上默认线程数的两次全量尝试仅在既有
    `headless_edge_cases::long_document_renders_within_budget_with_bounded_tree_and_scrolls`
    墙钟预算失败（基线 `e6599ef` 在同一负载下也实测 15.32s 失败，非本分支回归；本分支同测
    14.62s 通过）；最终以 `RUST_TEST_THREADS=2` 完整通过。未重跑 `scripts/coverage.sh` /
    `scripts/crap-gate.sh`（按任务只要求 touched 函数复杂度 ≤10，上述实测 49 个改动函数最高
    CC=9）。
  - `tests/snapshots/theme/**/*.png` 相对 `e6599ef` **零字节改动**（未刷新任何 golden PNG）；
    仅 `tests/snapshots/theme/README.md` 计数说明更新，208 张仍逐字节一致。
  - 改动函数复杂度：用 `PATH=/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH
    cargo crap --base e6599ef --format json --all-rows --no-cache` 实测 **49 个改动/新增 Rust
    函数全部 cyclomatic ≤ 10**（最高 `parse_write_result` 9、`parse_open_status` 8、
    `State::poll_external_open` 7，其余 ≤7；无 LCOV 时该命令以 0% 覆盖率悲观显示 CRAP fail 属预期，
    本分支按任务要求未重跑 coverage）；未改 `scripts/coverage.sh` 或 CRAP 基线。
- **真机边界**：文件管理器 chooser、`singleTop`/`onNewIntent` 唤醒、content/file URI 读取、
  provider 显示名、写回/失败/撤销权限、非原子 provider 写回限制、进程死亡后 URI 权限持久化、
  无库授权冷启动、TalkBack/键盘/双视口均按 `docs/android-saf-manual-verification.md` §20
  手工验证并保持 **UNVERIFIED**；不得用 headless/fake 结果代替真机结论。

## 42. 多目录浏览（2026-12-30）

- **范围与实现**：在既有单笔记根库上支持多个持久化已授权目录（Android SAF tree URI），一个活动目录驱动
  整个库（文件夹树、搜索、CRUD 保持原语义且只作用于活动根）；Host `LocalDir` 保持单根不可移除。
  `src/root.rs` 新增 `RootInfo { id, name, active, removable }` 与 `RootBackend::{roots,
  roots_revision, select_root, remove_root}` 默认实现；`NotesRoot` 缓存根列表/revision，`sync()` 在
  状态、根列表或 revision 变化时返回 true；`src/saf.rs` 新增 `SafTransport::{roots_json,
  roots_revision, select_root, remove_root}` 默认实现与 `SafProvider` 多根 JSON 解析（容错重复/空 id/
  缺名/畸形信封）；`src/android.rs` JNI 适配新增 `rootsJson`/`rootsRevision`/`selectRoot`/`removeRoot`。
  `LibrarySession` 新增 `roots`/`select_root`/`remove_root`，`LibraryOutcome` 增加 `root_changed` 与
  `authorization_changed`；活动根变化或首次授权时重载列表并清空搜索/展开/打开错误/对话框，非活动根变化
  保留当前库状态。`State` 应用 outcome 时在活动根变化时清除当前文档与派生状态并回库，`AppSurface` 新增
  互斥 `directory_manager_open` 覆盖层（切屏/撤销/系统返回/其他覆盖层均清理）。
- **管理器与平台行为**：库页/门禁页路径胶囊「设备 · 我的笔记」保持原可见文字/填充/圆角/内边距/几何不变，
  增加 `role=button`、可聚焦、无障碍名同文字、帮助「管理已授权的笔记目录」与按压回调打开书房
  `StudySheet`「目录」；设置面板顶部与「主题」并排新增「目录」入口（仅授权库或已有根时显示，其他控件
  纵向位置不变）。管理器列出根名称与活动「当前」标记、非活动项「切换」（无障碍名「切换到『name』」）、
  每项「移除」（「移除『name』」）、说明「仅移除授权，不删除文件」与「添加目录」；空根门禁不暴露入口/
  空面板。`android/src/dev/amarkdown/SafBridge.kt` 以 `roots_json`/`active_root_uri`/
  `roots_revision` 持久化并首次迁移旧 `tree_uri`（显式空 `roots_json` 不复活），选目录/迁移经树文档
  `COLUMN_DISPLAY_NAME` 解析显示名并回退树文档 id 可读名（Kotlin 无 CJK 文案）；新增四个 `@JvmStatic`
  方法，复用既有 `ok`/`not_found`/`unreadable` 错误码；`selectRoot`/`removeRoot`/选目录/前台/列表/变更/
  错误路径清空 doc-id 缓存与可达性，`removeRoot` 尽力 `releasePersistableUriPermission` 且不删除任何
  文件，移除活动根切到首个剩余根或清空活动选择；`docs/android-wire-protocol.md` 同步。
- **新增/迁移测试**：新增 `tests/headless_directories.rs`（7 项，单一 headless seam + 多根 fake，仅断言
  可观察 role/名称/文本/几何/焦点/键盘/真实磁盘字节）：`first_pick_creates_active_root_and_empty_gate_has_no_manager_entry`、
  `add_second_root_keeps_first_switches_roots_and_isolates_search_crud`（含添加第二根、切换、搜索/CRUD
  隔离、同名共享文件当前标记清除、磁盘持久化、移除非活动/最后根与文件保留）、
  `removing_active_root_switches_to_remaining_root_and_keeps_files`、
  `picker_cancel_and_errors_preserve_roots_and_show_manager_error`、
  `revoked_active_root_gate_exposes_manager_and_can_switch_or_remove_to_other_root`、
  `host_local_dir_stays_single_root_in_the_directory_manager`、
  `directory_manager_a11y_focus_geometry_and_surface_cleanup`（390×844 与 360×640 a11y/几何/焦点归还/
  系统返回/覆盖层互斥/切屏与撤销清理）。`tests/saf_protocol.rs` 新增 2 项
  `maps_multi_root_envelopes_selection_removal_and_revision` 与
  `notes_root_revision_detects_picker_result_and_root_mutations`；`tests/wire_protocol.rs` 新增 1 项
  `kotlin_saf_bridge_multi_root_methods_and_migration_match_rust_transport`；迁移既有
  `tests/headless_theme.rs::theme_controls_exist_only_in_the_settings_dialog`（库页 header 按钮计数
  1→2，断言路径胶囊为可聚焦目录按钮且仍无主题控件）。全量 **482** 项测试（base e6599ef 472 =
  原审计 468 + Android 系统返回 `headless_back_gesture` 4；本分支新增 10 → 482）。
- **验证**（`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-multidir CARGO_BUILD_JOBS=4`）：
  - 完整 `bash scripts/check.sh`（日志 `/tmp/opencode/multidir-full-check2.log`）→ **RC=0**：
    **482 passed / 0 failed / 0 ignored**（44 个结果行含 doc-tests 0；含
    `theme_snapshot_baselines_match_png_and_tree ... ok`，208 张 golden 不带
    `AMARKDOWN_REGEN_SNAPSHOTS` 逐字节校验通过），`cargo fmt --check`、`cargo clippy --offline
    --all-targets -- -D warnings`、`cargo check --target aarch64-linux-android --offline` →
    `[android] OK` 与 `bash scripts/kotlin-check.sh` → `[kotlin] OK: 6 app sources + 23 Rune host
    sources -> 137 classes`（Gradle embedded `kotlin-compiler-embeddable-2.0.21.jar` +
    `platforms/android-34/android.jar`）全部通过。首次运行（`/tmp/opencode/multidir-full-check.log`）
    仅因并发主机负载下 `headless_edge_cases::long_document_renders_within_budget_with_bounded_tree_and_scrolls`
    的 15s 墙钟阈值测得 15.23s 失败；该测试单独复跑通过，第二次完整运行通过，未改测试阈值。
  - 定向验证：`headless_directories` 7、`saf_protocol` 11、`wire_protocol` 2、`headless_settings` 12、
    `headless_android_shell` 7、`headless_app_surface` 4 等全部通过；`cargo fmt --check`、
    `cargo clippy --offline --all-targets -- -D warnings`、Android target check 通过。
  - 视觉/权限/依赖：`git diff e6599ef -- 'tests/snapshots/theme/**/*.png'` 为空，208 张主题 golden PNG
    未重新生成且不带 `AMARKDOWN_REGEN_SNAPSHOTS` 逐字节通过；路径胶囊仅新增无障碍/交互属性不改变绘制；
    `AndroidManifest.xml`/`Cargo.toml`/`Cargo.lock`/`assets`/`res` 无改动，无新权限/网络/依赖/资产。
  - 质量门禁（覆盖率/CRAP）：本轮**未完成**（可选项；覆盖率运行在完整 `scripts/check.sh` 通过后按
    指示中止，未生成 LCOV、未运行 `scripts/crap-gate.sh`，未修改 `quality/crap-baseline.json` 或脚本）。
- **真机项仍全部 UNVERIFIED**：多目录添加/切换/移除、SharedPreferences 根列表与活动根持久化、旧
  `tree_uri` 迁移、显示名解析、失效活动根在门禁管理器切换/移除、权限释放、缓存/可达性刷新与 TalkBack/
  键盘/几何按 `docs/android-saf-manual-verification.md` §21 手工验证；本机 headless 结果不代表真机通过。

## 43. 回顾工具改进（2026-12-31）

- **范围**：仅流程、脚本、测试与文档改进；不修改应用行为、wire、依赖、权限或 golden PNG；测试静态计数保持 **496**，仍为 208 张主题 golden PNG 逐字节一致。
  - `docs/agents/issue-tracker.md`：新增规则——用户明确提出但待确认/延后的功能请求，立即写入 `.scratch/<slug>/issues/01-<slug>.md`（`**Status:** needs-info`，已确定则为 `ready-for-agent`），不再只留在聊天里；完成后按常规更新状态/注释。
  - `scripts/test_apk_build.py`（5 项 unittest）+ `scripts/check.sh`：覆盖 `ndk_compiler_wrappers`（aarch64 + box64 必须返回 wrapper 作为 cargo linker，以及原生分支）、`so_layout` 的 `(method, offset, size)` 顺序与缺少 `lib/arm64-v8a/libamarkdown.so` 的拒绝、`device_path` 映射。回归此前 APK 构建脚本的三个缺陷（`bin_dir.parent.name` 判定、原始 clang 误作 linker、`so_layout` tuple 解包顺序；修复提交见 `d1e5154`）。
  - `scripts/check-docs.py`（内置自检）+ `scripts/check.sh`：检查 `docs/amarkdown-audit.md` `## N.` 与 `docs/android-saf-manual-verification.md` `### N.` 唯一且连续、关键文档中的 `§N` 引用不越界、audit/README/qa-process/snapshot README 的当前测试数一致；文档目录/QA/AGENTS 已同步脚本说明，`AGENTS.md` 移除易变的计数分解并改为指向本文件摘要与 `docs/qa-process.md`。
  - `tests/headless_edge_cases.rs`：超长文档启动+渲染预算由 15s 放宽至 30s（正常 ~14s；并发主机曾测得 15.23s/15.32s 误报），元素树/顺序/滚动断言不变。
  - `scripts/coverage.sh --fast`：跳过最慢的 `theme_snapshot_baselines_match_png_and_tree` 并打印说明，仍执行 24 个核心模块阈值；README/`docs/qa-process.md` 明确默认合并门禁为 `scripts/check.sh`，覆盖率只在核心模块改动或 CI/发布前运行。
  - `docs/research/rune-kit-and-android.md` §5.6 与 `docs/research/README.md`：记录已验证的 Rune Android 返回派发链（`El::on_back_gesture` → `App::on_back_gesture` → `Key::Escape` → 未处理则 Activity 结束）及 `Runtime::back_gesture(BackGestureEvent::Committed)` 回归接缝；`CODING_STANDARDS.md` 明确手动清单条目不是实现证据。
- **验证**：
  - `python3 scripts/test_apk_build.py` → 5 项通过（0.03s）。
  - `python3 scripts/check-docs.py` → `[docs] OK: audit sections 1..43, manual sections 1..21, current tests 496`。
  - 定向 `headless_edge_cases` 通过；`bash -n scripts/*.sh` 与 `cargo fmt --check` 通过；最终全量 `scripts/check.sh`（`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-retro`）通过，日志 `/tmp/opencode/retro-full-check.log`（详见收尾汇报）。


## 44. 大文档性能与安装包优化（2026-12-31）

- **问题复盘（logs/31_12-08-13-35_809.log）**：打开大 Markdown 后主线程在 `RuneView.nativeFrame` 持续渲染旧的全量块树，`MIUIScout App` 记录 `APP_SCOUT_WARNING`（2.5s）→ `APP_SCOUT_HANG`（5.0s）并触发 ANR；同时 release 未优化导致 Rune 帧循环很慢。此前 `libamarkdown.so` 为未剥离 debug 产物（约 201 MB），APK 约 202 MB。
  - **Cargo release profile**：`[profile.release] opt-level = 3`、`lto = "fat"`、`codegen-units = 1`、`strip = "symbols"`（`Cargo.toml`）。
  - **APK 构建**：`scripts/apk-build.py` 新增 `--profile release|dev`，默认 `release`（`--release` + 读取 `target/aarch64-linux-android/release/libamarkdown.so`）；保留 Android 16 KiB 对齐与 NP 签名校验；`scripts/test_apk_build.py` 增补 `profile_dir` 测试（6 项 unittest 通过）。
  - **长文档预览虚拟化**：`src/instant.rs::PreviewModel` 按文档 revision 缓存标准/自定义预览槽位、reference definitions、editable blocks 与稳定行键；`src/view.rs::render_preview_document` 在超过 `PREVIEW_VIRTUAL_THRESHOLD = 256` 个槽位时使用 `virtual_rows_key_with`（估算 88pt + overscan 0.75/0.5）只构建与挂载可见块；未匹配活动块（临时 trailing-gap/未提交编辑）时保留 legacy 动态槽位回退。（尝试同时启用 Rune `Markdown::windowed(true)` 时 `headless_instant_writing::enter_splits_paragraph_and_continues_lists_and_tasks_with_undo_redo` 稳定栈溢出崩溃，已撤回该开关，长文档改由外层 `virtual_rows` 保护。）
  - **大纲跳转与键查找**：虚拟化预览中 `jump_to_heading` 通过 `PreviewModel::row_key_for_offset` 使用稳定块行键调用 `scroll_into_view`；`Outline::block_keys_in` 改为按 offset 二分查找，避免每个块线性扫描全部标题。
  - **大文档测试**：`tests/headless_edge_cases.rs::long_document_renders_within_budget_with_bounded_tree_and_scrolls` 改为断言首屏 `article < 200`、元素树 < 4,000、远处标题 “第 999 节” 初始未挂载、滚动后挂载后续章节，并通过「大纲」面板滚动点击远处标题验证虚拟行挂载；实测 86 元素 / 0.90s 渲染 / 1.33s 滚动（旧实现 2018 元素 / 4.08s，见 §1 历史行）。
- **验证**：完整 `scripts/check.sh` **RC=0**（日志 `/tmp/opencode/perf-full-check3.log`）：**496 项测试全部通过**（0 failed / 0 ignored，45 个测试二进制/doc-tests 0），208 张主题 golden PNG 逐字节通过，`cargo fmt --check`、`clippy -D warnings`、Android target check、Kotlin 7 app + 23 Rune host sources → 147 classes 全部通过；`scripts/test_apk_build.py` 6 项通过；`scripts/check-docs.py` 报告 `audit sections 1..44, manual sections 1..22, current tests 496`。定向 `headless_edge_cases`（含虚拟化 + 大纲跳转）通过。最终 release-profile APK 经 `scripts/build-apk-debug.sh` 构建并经 NP Manager 签名：`/sdcard/Download/amarkdown-debug.apk`，size=45,003,533 bytes（此前 debug-profile 为 202,244,877 bytes，缩小约 77.7%），version=`0.1.0+43b2544`（versionCode 1，含 §45 大文档动效默认修复），SHA-256=`b466c7c6f199c5de441868d44c22172d66923f1a7d9222a70075b527a5acf0cf`；DEX 含 1001 个 `kotlin/*` 类，V2/V3 签名校验通过，`.so` 未压缩且 ZIP/ELF 16 KiB 对齐，`resources.arsc` 偏移 22232。真实 Android 设备上的大文档交互、ANR 消失与 APK 体积收益仍按 `docs/android-saf-manual-verification.md` §22 标记 **UNVERIFIED**。


## 45. 大文档默认保留主题动效（2026-12-31）

- **问题复现（用户反馈）**：打开 280 KB 大文档后速度正常，但 featured 主题的装饰动效（标题花瓣/轨道/边缘粒子）消失，只剩静态装饰。新增单一 headless 接缝回归 `tests/headless_theme_motion.rs::large_document_keeps_theme_motion_running_by_default_even_when_virtualized`（1800 段、>280 KB、>256 槽位触发虚拟化，默认 `MemorySettings::new()`，松风明月主题点击打开并等待 0.2s）：修复前 `motion_count == 0`（红灯，与用户症状一致），修复后 `motion_count >= TITLE_PETALS` 且姿态随 450ms 推进。
- **根因**：`ThemeMotionSettings::default().disable_large_files` 原为 `true`，`theme_motion::static_gate` 对 ≥64 KiB 或 ≥30,000 字符的文档返回 `Static`；大文档预览虚拟化（§44）后该保护不再需要默认启用，却仍让 280 KB 文档失去主题动效。
- **修复**：`src/settings.rs` 将 `disable_large_files` 默认改为 `false`（「大文件禁用动效」仍可在设置中手动开启；开启后阈值行为不变），其余三项保护（系统减弱动态效果、输入暂停、后台暂停）保持默认开启；同步更新 `docs/amarkdown-design.md`、`docs/amarkdown-theme-instant-preview-design.md`、`docs/amarkdown-upstream-alignment.md`、`docs/android-wire-protocol.md`、`docs/android-saf-manual-verification.md` §15/§16/§22、`docs/qa-process.md`、`README.md`、`tests/snapshots/theme/README.md`。
- **测试同步**（测试静态计数 496→497）：新增上述大文档默认动效回归；`large_files_disable_motion_at_byte_and_character_thresholds_and_below_run` 改为默认四档全部运行动效、显式置 `theme_motion_disable_large_files=true` 时才在阈值静态；`inline_edit_across_motion_thresholds_and_undo_updates_protection` 显式置该保护为 true；`all_featured_themes_share_intensity_and_four_protection_rules` 改为大文档默认仍运行动效、开启保护后静态；`settings_motion_controls_defaults_a11y_keyboard_and_viewport_geometry` 断言前三开关默认 checked、大文件开关默认 unchecked；`settings_protocol` 与 `theme_motion_protocol` 断言默认值及开启/关闭切换。
- **最终 APK**：`/sdcard/Download/amarkdown-debug.apk` 45,003,533 字节，version=`0.1.0+43b2544`，SHA-256=`b466c7c6f199c5de441868d44c22172d66923f1a7d9222a70075b527a5acf0cf`（V2/V3、16 KiB 对齐、ZIP 完整）。
- **验证**：新增回归红灯→绿灯已实跑（`/tmp/opencode/motion-large-red.log` 中 `motion_count == 0` 失败 → `/tmp/opencode/motion-large-green.log` 通过）；定向 `headless_theme_motion`（13 项）、`theme_motion_protocol`（5 项）、`settings_protocol`（14 项）通过；完整 `scripts/check.sh` **RC=0**（日志 `/tmp/opencode/motion-full-check.log`）：**497 项测试全部通过**（0 failed / 0 ignored），208 张主题 golden PNG 逐字节通过，fmt、clippy `-D warnings`、Android target check、Kotlin 7 app + 23 Rune host sources → 147 classes 全部通过；`scripts/check-docs.py` 报告 audit 1..45 / manual 1..22 / current tests 497。208 张 golden PNG 未改动。真实 Android 设备上的大文档动效流畅度仍按 `docs/android-saf-manual-verification.md` §22 标记 **UNVERIFIED**。


## 46. 第二轮回顾：内循环速度、计数校验、日志摘要与构建提示（2026-12-31）

- **`scripts/check.sh --fast`**：不再只跳过单个 golden 测试，而是跳过全部 `tests/headless_theme*.rs` 重型套件（含 208 张 PNG golden），保留 lib 与其他所有集成/协议测试、fmt、`test_apk_build.py`、`check-docs.py`、clippy、Android target 与 Kotlin 检查；完整模式仍执行 `cargo test --offline` 全量。脚本新增每套件 `[timing] suite ...` 与阶段/总耗时摘要。`--fast` 实测（日志 `/tmp/opencode/retro2-fast-check.log`）RC=0、38 个套件耗时行、`total=478s`（其中 tests 阶段 403s 含冷编译；重型主题套件已跳过）。
- **`scripts/check-docs.py`**：新增实际 `#[test]` 静态计数校验（扫描 `src/` 与 `tests/` 的 `*.rs`，与 audit/README/qa-process/snapshot README 文档当前计数对比），不一致即失败；本轮报告 `current tests 497 (#[test] matched)`，并在自检中覆盖计数函数。
- **`scripts/android-log-summary.sh`**：改为 Python 摘要：保留日志头 8 行，按文件顺序输出关键时间线（进程创建/退出、输入、`APP_SCOUT_WARNING/HANG`、`MIUIScout ANR`、崩溃等，最多 120 行），输出信号计数（含 `Rune paint keep (scroll)` 与 `libunwindstack system timeout 3` 去重计数）与去重 Rune 日志样本；用 `logs/31_12-08-13-35_809.log` 验证能直接显示 `APP_SCOUT_HANG` 与 `RuneView.nativeFrame` 栈帧。
- **Rune 坑点沉淀**：`docs/research/rune-kit-and-android.md` §6 第 21 条记录 Rune `0fd8df2` 下 `.windowed(true)` 在 `headless_instant_writing` split/undo 测试稳定栈溢出、已由外层 `virtual_rows` 替代；`src/view.rs::markdown_rendered` 增加注释警告。
- **APK 构建提示**：`scripts/apk-build.py` 构建前打印 target 目录状态（existing/fresh 与预计是否复用）与完成总耗时；`docs/android-build.md`/`README.md` 建议同一修复周期复用 `--target-dir`，最终再清理。
- **验证**：`python3 -m py_compile scripts/{apk-build,check-docs,test_apk_build}.py`、`bash -n scripts/*.sh`、`python3 scripts/test_apk_build.py`（6 项）、`python3 scripts/check-docs.py`（audit 1..46 / manual 1..22 / tests 497）均通过；`scripts/check.sh --fast` **RC=0**（38 套件 / 435 项测试，总耗时 478s，日志 `/tmp/opencode/retro2-fast-check.log`）；完整 `scripts/check.sh` **RC=0**（45 结果行 / **497 项测试**、208 张 golden PNG 逐字节校验通过、fmt/clippy/Android/Kotlin 通过，总耗时 1052s，日志 `/tmp/opencode/retro2-full-check.log`）。208 张 golden PNG 未改动；测试静态计数保持 497。

## 47. 即时预览核心扩展块（工单 12，两轴评审修复完成；2026-12-31）

- **实现范围**：在块级即时预览中让表格、行内/显示数学公式、图片块与 `[TOC]` 按标准块级模型工作，同时保持现有非活动块渲染路径与既有 Markdown 解析器不变：
  - **标准槽接入 `[TOC]`**：`src/blocks.rs` 的 `BlockKind::Toc` 范围去掉行尾换行，`src/instant.rs` 的扫描/预览模型把独立 `[TOC]` 段落映射为 `PreviewSlot::Standard` + `InstantBlockKind::Toc`（保留 `BlockKind::Toc` 与既有 custom 槽），避免重写 Markdown 解析器；源文变化通过 `outline_signature` 使非活动 TOC 记忆失效并刷新。
  - **表格/数学/图片**：非活动态沿用现有 Rune Markdown GFM 表格、异步数学客户端（源回退语义不变）与图片/data-URL 渲染及主题/字号 token；点击对应块打开该块内联 `块 Markdown 源码` 编辑器（表格显示 Markdown 表源、数学显示 TeX 源、图片显示含 data URL 的 `![alt](...)` 源），编辑经 `EditingSession` 最小替换实时重渲染并写回/防抖自动保存。活动图片块经现有嵌入图片/剪贴板流程整块替换，保留 alt 清洗/文件名默认行为；数学运行失败保持源回退且可编辑（由 `failed_math_keeps_source_fallback_in_inactive_and_active_blocks` 验证）；异步未就绪阶段由 Rune 数学客户端默认显示源文本，未单独断言。
  - **`[TOC]` 交互**：非活动态保留可点击嵌套 `list`/`listitem` 标题链接及跳转（不改大纲/heading key 路径）；在 `role=list` 外提供可见可聚焦「编辑目录」入口（文案集中在 `src/strings.rs`：`TOC_EDIT`/`TOC_EDIT_HELP`、`TOC_JUMP_HELP`），同时外层块空白轻点/块 `article` 点击打开 `[TOC]` 源码编辑；活动态实时渲染嵌套目录；阅读模式隐藏编辑入口但保留标题链接可点击；无标题时保留零高度空 `list` 且入口仍可点击编辑。活动 TOC 编辑器的动态槽位按与 Markdown 块相同的重叠/包含语义保持 Active（含插入尾随换行/空行），关闭时按包含的活动范围恢复焦点。不破坏既有 outline/TOC 跳转。
  - **约束**：不新增 Cargo 依赖/Kotlin/wire 协议/网络或存储权限/资产；所有新增 zh-CN UI 文案在 `src/strings.rs`；未新增纯逻辑单元测试或协议测试（全部验收走单一 headless 应用接缝）；未新增内部 element key 或硬编码主题 hex 断言。两轴评审修复仅补充 5 项 `headless_instant_core_blocks` 单一接缝回归测试与文档/注释校正，仍不新增单元/协议测试、依赖、权限或网络。
- **验收测试（静态计数 497→504，评审修复后 509）**：
  - 新增 `tests/headless_instant_core_blocks.rs`（11 项单一 `app_spec`/`app_with_state` 接缝验收，断言 role/无障碍名称/可见文本/几何/焦点/键盘/磁盘字节/PNG 风格图片，不读私有状态或内部 key）：`table_block_renders_edits_inline_source_live_and_writes_back`（GFM 表格非活动渲染、点击打开 Markdown 表源、实时重渲染、写回共享源码/磁盘字节）、`inline_and_display_math_render_edit_tex_live_and_write_back`（行内/显示数学按现有数学客户端/主题/字号渲染，点击打开 TeX 源实时重渲染并写回）、`failed_math_keeps_source_fallback_in_inactive_and_active_blocks`（失败数学在非活动/活动块均保持源回退且不生成数学 bitmap）、`image_block_renders_embedded_and_placeholder_and_replaces_via_embed_flow`（data URL 单文件图片/缺失占位 alt、点击图片 Markdown 源、现有嵌入选择流程替换写回、alt/文件名行为）、`toc_block_renders_nested_jumps_edits_inline_refreshes_and_keeps_empty_state_editable`（嵌套目录、指针与键盘 Enter 标题跳转滚动目标入视口、「编辑目录」入口/指针与键盘 Enter 激活、空白轻点、`[TOC]` 源码编辑、标题源变化实时刷新、无标题空状态仍可编辑、阅读隐藏编辑入口）、`active_core_block_editors_fit_both_viewports_and_font_sizes_with_a11y`（390×844 与 360×640 × 标准/大/特大字号下四类活动块编辑器几何不溢出与 a11y）、`toc_editor_stays_mounted_focused_and_live_after_enter_trailing_newline`（活动 TOC 按 Enter 插入尾随换行后编辑器仍挂载聚焦、实时目录保留、写回与完成恢复）、`toc_source_edited_to_lowercase_or_paragraph_retargets_active_block`（TOC 源改为小写 `[toc]`/普通段落时活动块重定位而不断开，改回 `[TOC]` 恢复目录）、`image_block_replaced_via_clipboard_paste_uses_default_alt_and_writes_back`（剪贴板图片整块替换使用默认 alt 与 JPEG data URL 并写回）、`toc_block_save_failure_keeps_draft_retries_and_blocks_navigation`（TOC 保存失败保留草稿/焦点、重试与阻止返回/切笔记）、`long_virtualized_document_keeps_toc_and_table_editing_mounted`（长文档虚拟化路径下活动 TOC 尾随换行与表格编辑挂载写回），后 5 项为两轴评审修复回归。
  - `tests/headless_theme.rs` 新增 1 项 `core_extension_blocks_fit_all_builtin_and_custom_themes_and_font_sizes`（19 项总计）：全部 52 内置主题（含书房浅/深）+ 2 个自定义浅/深主题 × 三档文档字号 × 390×844/360×640，检查表格/行内与显示数学/嵌入图片/缺失占位/可点击 `[TOC]` 与「编辑目录」入口可读、不溢出/视口内、主题 token 与无障碍；断言逐表格单元格与缺失占位 alt 文本不溢出且在占位框内，并验证三档字号实际改变内联核心块排版（字号/行高单调递增）；自定义浅色主题语法 kit 使用浅色版本；非活动块渲染使用既有路径，208 张 golden 静态场景未变；活动核心块编辑器几何与无障碍仅在默认书房主题下按双视口/三档字号覆盖（未做 52 主题活动编辑器矩阵）。
  - 无新增单元测试；`src/instant.rs` 16 项与 `src/blocks.rs` 10 项单元计数不变。
- **Golden 与审计**：未运行任何 golden 重生成；208 张主题 golden PNG 已由完整 `theme_snapshot_baselines_match_png_and_tree`（19 项主题套件全部通过）逐字节复验保持不变（默认静态 `preview`/`blocks` 场景不含本次变化的活动态或新块内容），6,136 文字 / 3,328 边框区域保持（书房 236/128）；`tests/snapshots/theme/README.md` 仅同步测试计数与工单 12 说明，无 PNG 变化。
- **实现提交验证（评审修复前）**：定向 `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t12 CARGO_BUILD_JOBS=4 cargo test --offline --test headless_instant_core_blocks` **6 passed**；`--test headless_theme core_extension_blocks_fit_all_builtin_and_custom_themes_and_font_sizes` **1 passed (18 filtered out)**。最终树完整 `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t12 CARGO_BUILD_JOBS=4 bash scripts/check.sh` **RC=0**（日志 `/tmp/opencode/t12-full-check2.log`）：**46 个套件 / 504 项测试通过**（0 failed / 0 ignored，含 `headless_theme` 19 项与 `theme_snapshot_baselines_match_png_and_tree` 208 张 golden PNG 逐字节校验通过）、`fmt=1s`、`clippy=7s`（`-D warnings`）、`[docs] OK: audit sections 1..47, manual sections 1..23, current tests 504 (#[test] matched)`、`[android] OK: aarch64-linux-android cargo check passed`、`[kotlin] OK: 7 app sources + 23 Rune host sources -> 147 classes`，总耗时 1174s；`cargo fmt --check`、`git diff --check` 通过。
- **质量门禁（实现提交快照，评审修复前；工具可用）**：`PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH" CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t12 CARGO_BUILD_JOBS=4 bash scripts/coverage.sh --fast` **RC=0**（日志 `/tmp/opencode/t12-coverage2.log`）：**45 个套件 / 503 项测试通过**（fast 模式仅跳过 `theme_snapshot_baselines_match_png_and_tree`），23 个可执行核心模块全部 ≥80% 行覆盖（`src/blocks.rs` 97.29% 1505/1547、`src/instant.rs` 95.92% 1599/1667、`src/app.rs` 93.99% 1314/1398；`wire.rs` N/A）。`bash scripts/crap-gate.sh --lcov /tmp/opencode/amarkdown-target-t12/coverage/lcov.info --base 97c6b8e` **RC=1**，但 changed-function 门禁通过：**17 个改动函数 CRAP 全部 ≤10**（`0 of 17 touched functions score above 10`，含 `toc_block` CC2/CRAP 2.0、`toc_block_list` 2.0、`toc_editable_block` 1.0、`push_block_slots` 8.1、`editable_blocks` 8.3）；唯一失败在 baseline regression 门禁，因提交的 `quality/crap-baseline.json` 早于基线上既有的 Android 返回/外部打开/多目录/大文档改动而漂移，日志 `/tmp/opencode/t12-crap2.log` 实际列出 9 个基线前已存在的回归（`app_root` +2.0、`State::back_to_library` +2.0、`State::jump_to_heading` +1.98、`State::open_note`/`State::poll`/`State::clear_current_document`/`settings_gear_layer`/`view` 各 +1.0，以及未修改的 `State::default` +0.02；原记录漏计该第 9 项），ticket 12 改动函数无回归，按工单惯例未刷新 `quality/crap-baseline.json`。
- **评审修复验证（`fix/12-review`，基于 `399dd71`）**：定向 `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-12-instant-preview-core-blocks CARGO_BUILD_JOBS=4 cargo test --offline --test headless_instant_core_blocks` **11 passed**；`--test headless_outline` **7 passed**；`--test headless_theme core_extension_blocks_fit_all_builtin_and_custom_themes_and_font_sizes` **1 passed (18 filtered out)**；`python3 scripts/check-docs.py` 输出 `audit sections 1..47, manual sections 1..23, current tests 509 (#[test] matched)`；`cargo fmt --check`、`git diff --check` 通过。`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-12-instant-preview-core-blocks CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=2 bash scripts/check.sh --fast` **RC=0**（日志 `/tmp/opencode/f12-fast-check.log`）：**39 个套件 / 446 项测试通过**（0 failed / 0 ignored；`--fast` 跳过全部 `headless_theme*.rs` 套件，包括 208 张 golden PNG 校验）、`fmt`、`clippy -D warnings`、Android target check、Kotlin 7 app + 23 Rune host sources → 147 classes 全部通过，总耗时 510s；完整全量（含 208 张 golden）留给主代理/票据 15 收尾。208 张 golden PNG 未改动（`git status --short tests/snapshots/theme` 仅 `README.md`）。
- **真机/边界**：真机触摸/IME/软键盘/TalkBack/性能仍 **UNVERIFIED**（`docs/android-saf-manual-verification.md` §23）。

## 48. 即时预览查找替换（工单 13，两轴评审修复完成；2026-12-31）

- **实现范围**：在块级即时预览中复用既有 `FindSession`、共享内联查找替换面板与 `EditingSession` 窄接口，不建立第二套查找或文档源码状态：
  - **入口/面板/输入**：`src/view.rs` 预览顶栏在「阅读」与「大纲」之间新增可聚焦 38pt 圆钮「查找」（`strings::FIND`，`tab_index` 1..7，右侧动作组间距 8→6 以适配 360 宽安全区），面板固定在顶栏下方、预览主滚动区上方并收缩 `preview-scroll` 高度；`src/editor.rs` 的 `find_panel`/`panel_button` 共享给 Source editor 与预览。查询/替换输入、状态 `当前/总数`/「无匹配」、`Aa` 开关、上一个/下一个、替换/全部替换、关闭/Esc、Enter/Shift+Enter 循环、禁用态命名/不可聚焦、查询框自动聚焦与选区预填在两种屏幕一致（无新增 zh-CN 文案，复用 `strings::FIND*`）。
  - **定位与激活块**：`src/app.rs` 在预览查找命令前经 `commit_block_editor_state` 提交待写局部编辑/IME；匹配范围优先落在 `PreviewModel::editable()` 标准块（含表格/数学/图片/`[TOC]`）时调用 `InstantPreview::open` 激活该块、把匹配映射为块内 `TextEdit` 选区、通过 `row_key_for_offset` 滚动块入视口（覆盖长文档 `virtual_rows` 虚拟化路径）；同块多匹配与跨块匹配上下循环。命中 tabs/fold/增强代码块等自定义块时关闭标准内联块、记录源偏移并滚动到自定义块稳定行键（不沉默/卡死，替换仍经共享源码重新渲染自定义块）；块间空白匹配回退到最近标准块并夹取选区。空查询/零匹配不改变活动块、选区或文档。
  - **替换/撤销**：替换当前/全部经 `FindSession::replace_current/replace_all` → `EditingSession::replace_range/replace_ranges` 写回共享源；预览路径在刷新块/预览/大纲/统计缓存后，以 `map_after_batch_edits` 将旧活动块范围与选区按**实际被替换区间**映射到新源码并重开活动块：替换当前（`!all`）只按当前匹配的单次区间映射（匹配在活动块内时光标折叠在替换文本末尾；活动块不在该匹配内时保持其文本/选区，不被其他未替换匹配的长度变化平移）；全部替换按整批旧匹配映射活动块/选区并在跨块 replace-all 时实时重解析匹配块的块类型（不跳整页 Source）。无标准活动块（自定义块命中）时，`instant.anchor` 仅在存在时按同一实际替换区间重映射并在切到 Source 时落到正确新偏移（不存在时保持 `None`）。自定义 fold/tabs 块替换后实时重渲染新内容。`src/session.rs` 的 `replace_ranges` 由丢弃历史的 `replace_text` 改为 `replace_text_recorded`，使全部替换成为共享撤销/重做历史中的单次可撤销步骤（内联块/Source 通用）；沿用防抖自动保存、失败保留内存草稿 + 「保存失败」/重试 + 阻止返回/切笔记。
  - **状态清理/阅读**：`enter_reading` 关闭查找面板并保留查询/替换/大小写，阅读模式隐藏顶栏「查找」与面板且替换/步进命令为 no-op（只读）；`enter_edit`/`show_preview`/`show_preview_action` 关闭面板而保留同文档查询状态；`open_note`/`back_to_library`/`clear_current_document` 与外部打开沿用 `find.reset()`（清空查询/替换/大小写/匹配/面板）。预览面板在 390×844 / 360×640、安全区与软键盘 inset 下与活动块内联编辑器同屏不裁剪。
  - **约束**：不新增 Cargo 依赖/网络/存储权限/Kotlin/wire 改动/`.scratch` 以外资产；不新增纯逻辑单元测试或协议测试（全部新增验收走单一 headless 应用接缝，不读私有状态/内部 element key/硬编码主题 hex）；复用既有 `strings::FIND*`，未新增 zh-CN 文案。
- **两轴评审修复（`fix/13-review`，基于 `a9404d9`）**：
  - **替换当前偏移 bug（P2）**：`replace_find_in_preview` 在 `!all` 时只把当前匹配区间交给 `PreviewReplace`/`map_after_batch_edits`（`all` 才传全部旧匹配），修复活动块已切换到其他块/当前匹配跨块或回绕时被未替换匹配长度差错误平移的问题；新增 `preview_find_replace_current_remaps_only_the_replaced_match` 覆盖回绕到末匹配（active 在中间块、替换在后方且前面有多个未替换匹配，缩短替换）与重开后的当前匹配在 active 前方（加长替换），断言活动块文本/选区、实时渲染与磁盘字节。修复前该测试失败（日志 `/tmp/opencode/f13-red-replace-current.log`，RC=101），修复后通过。
  - **自定义块 anchor（P2）**：无标准活动块时捕获 `instant.anchor()` 并按实际替换区间映射（仅 `Some` 时更新、保持字符边界），修复替换后切 Source 的陈旧偏移；新增 `preview_find_custom_block_replace_all_remaps_source_anchor` 在自定义 tabs 块命中后跨块全部替换（前序匹配长度变化）并切 Source 断言选区落在重映射后的替换起点。修复前该测试失败（日志 `/tmp/opencode/f13-red-anchor.log`，RC=101，Source 选区 45..45 vs 期望 43..43），修复后通过。
  - **测试与文档一致性（P1）**：新增 `preview_find_cross_block_replace_all_reparses_block_kinds_live` 覆盖跨多个块的 replace-all 将两个段落块实时重解析为标题块（块类型变化、活动块/选区映射、无整页 Source、磁盘字节与共享撤销）；既有 fold/tabs 自定义块替换测试补充可见 UI 实时重渲染断言；长度变化 replace-all 测试补充 `Esc` 后 `edit_range` 选区映射断言；审计计数数字修正为实际 `src/{find,instant,blocks}.rs` 单元 4/16/10。README/README.zh-CN/design/qa/spec 收敛为测试实际断言的措辞（不再声称块数变化/未断言内容）。
  - **测试缺口（P1/P2）**：新增 `preview_find_open_settles_pending_inline_edit_and_ime_without_losing_bytes`（待处理本地文本/IME 打开面板前结算）、`preview_find_panel_keyboard_tab_order_activation_and_focus_return`（无活动块 Esc 回焦「查找」、Tab 顺序、上一个/下一个/`Aa`/关闭按钮键盘激活、替换/全部替换键盘激活、面板 Esc 回焦）、`preview_find_replace_current_and_custom_failures_keep_draft_retry_and_block_navigation`（预览替换当前与自定义块替换保存失败草稿/重试/阻止返回）、`preview_find_crlf_bom_matches_and_replace_preserve_exact_bytes`（BOM+CRLF 匹配/替换字节保真与空白查询）；`tests/headless_theme.rs` 新增 `find_panel_fits_uses_palette_and_passes_a11y_for_all_builtin_presets` 在 390×844 与 360×640 下对 52 个内置主题逐一检查查找面板/按钮/活动编辑器几何不溢出、主题令牌、`assert_a11y_clean` 与页面调色板一致性。
- **验收测试（静态计数 509→518→526）**：新增 `tests/headless_instant_find.rs`（16 项单一 `app_spec`/`app_with_state` 接缝验收，断言 role/无障碍名称/可见文本/几何/焦点/键盘/临时目录真实字节）：
  - `preview_find_opens_navigates_wraps_case_and_esc_selects_match`（顶栏入口/面板位于顶栏与主滚动区之间/空查询禁用与无活动块/输入定位首块/Enter 与 Shift+Enter 同块及跨块循环/按钮环绕/`Aa` 重算/Esc 回焦活动块编辑器选区且输入替换选中文本并自动保存）；
  - `preview_find_unicode_folding_and_case_sensitive_exact`（默认 Unicode 全文折叠覆盖 `Straße`↔`STRASSE`/İstanbul/希腊 sigma/中文/重音/ŁÓDŹ/全角，`Aa` 精确匹配；零匹配保留活动块/文档/代码区且按钮禁用）；
  - `preview_find_covers_core_and_custom_blocks_without_stalling`（表格/行内与显示数学/图片/`[TOC]` 标准块激活与选区；tabs/fold/增强代码块自定义块关闭内联块、滚动源码按钮入预览视口并可经共享源码替换与实时重渲染，含 fold/tabs 替换后可见新内容断言）；
  - `preview_find_replaces_current_and_all_live_with_disk_writeback_and_undo`（替换当前/全部实时重渲染+防抖磁盘写回+光标/状态，共享撤销/重做含全部替换单步回滚；较短多字节替换的跨块全部替换活动块文本与 `Esc` 后选区长度变化映射及写回）；
  - `preview_find_replace_updates_block_structure_without_jumping_to_source`（把段落替换为 `# 标题` 后块类型即时更新、无整页源码、共享撤销恢复段落与字节）；
  - `preview_find_replace_current_remaps_only_the_replaced_match`（评审修复新增：回绕+点击中间活动块后替换当前缩短/加长，仅当前匹配 delta 映射活动块文本/选区/实时渲染/磁盘字节）；
  - `preview_find_cross_block_replace_all_reparses_block_kinds_live`（评审修复新增：跨两块 replace-all 将两个段落实时重解析为标题、活动块/选区映射、无整页源码、写回与撤销）；
  - `preview_find_custom_block_replace_all_remaps_source_anchor`（评审修复新增：自定义 tabs 块命中/跨块全部替换后切 Source，断言选区落在重映射后的自定义替换起点）；
  - `preview_find_open_settles_pending_inline_edit_and_ime_without_losing_bytes`（评审修复新增：活动块本地文本+IME preedit 打开面板前提交、查询命中且写回不丢字节）；
  - `preview_find_panel_keyboard_tab_order_activation_and_focus_return`（评审修复新增：Tab 到「查找」并 Enter 打开、无活动块 Esc 回焦、面板 Tab 顺序、上一个/下一个/`Aa` checked 状态/关闭/替换/全部替换键盘激活与最终 Esc 回焦）；
  - `preview_find_replace_current_and_custom_failures_keep_draft_retry_and_block_navigation`（评审修复新增：预览替换当前与自定义块替换保存失败保留草稿/实时渲染、重试按钮、阻止 Back 与恢复后写回）；
  - `preview_find_crlf_bom_matches_and_replace_preserve_exact_bytes`（评审修复新增：BOM+CRLF 下多字节替换字节保真与空白查询计数）；
  - `preview_find_replace_failure_keeps_draft_retries_and_blocks_navigation`（保存失败保留草稿/活动块/重试按钮、阻止返回、恢复可写后重试写回并允许返回库）；
  - `preview_find_mode_switch_reading_and_reset_rules`（阅读隐藏入口/只读/不改文件；阅读退出与预览↔源码切换关闭面板但保留查询/替换/大小写；返回库与换笔记重置查询/替换/大小写/匹配）；
  - `preview_find_locates_virtualized_long_document_blocks_and_wraps`（>256 槽位虚拟化长文档仅挂载有界窗口，查询定位近端/进入远端匹配跨块滚动挂载并保持挂载窗口有界，再环绕回近端）；
  - `preview_find_panel_fits_small_viewports_keyboard_safe_areas_and_a11y`（390×844 键盘 260 / 360×640 键盘 240 + 安全区 `[24,12,16,12]` × 标准/特大字号下顶栏/面板/主滚动区/活动块卡片与内联编辑器均在可见区域/安全区/键盘上方，关闭后面板消失且焦点回活动块编辑器；明暗双主题确认面板与按钮使用主题 paper/border token 并通过 `assert_a11y_clean`，匹配/零匹配态与全部标签/开关/输入无障碍名称）。
  - `tests/headless_theme.rs::find_panel_fits_uses_palette_and_passes_a11y_for_all_builtin_presets`（评审修复新增，theme 套件 19→20 项）：390×844 与 360×640 两个视口下对 52 个内置主题逐一打开查找面板（有匹配并激活标准块），断言查找按钮/面板 paper/border 令牌、面板与顶栏/主滚动区/活动编辑器几何不溢出、`assert_elements_use_palette` 与 `assert_a11y_clean`，不改动任何 golden PNG。
  - 同步更新既有测试：`tests/headless_find.rs::find_state_survives_preview_and_resets_when_returning_to_library_or_switching_note` 断言预览具备可聚焦「查找」入口且可重开保留查询/替换/大小写；`tests/headless_instant_preview.rs::default_screen_is_instant_preview_with_clickable_standard_blocks` 的顶栏 Tab 顺序加入「查找」；`tests/headless_document_actions.rs::share_buttons_are_in_topbar_order_and_sheet_close_paths_return_focus` 预览顶栏顺序加入「查找」；`tests/headless_theme.rs::theme_controls_exist_only_in_the_settings_dialog` 预览顶栏按钮数 6→7。无新增单元/协议测试，`src/{find,instant,blocks}.rs` 单元计数为 4/16/10。
- **Golden 与审计**：仅初始实现有意刷新 **104 张**主题 golden PNG（全部 52 主题的 `preview.png` 与 `blocks.png` = 52 × 2；`blocks` 复用预览顶栏）：预览顶栏新增仅图标 1px 描边「查找」圆钮，并将 `nav-actions` 间距 8pt→6pt 以在 360 宽安全区容纳 7 个控件（`tab_index` 顺延）。其余 **104 张 `library.png` + `edit-palette.png`**（含 2 张书房根文件）逐字节不变；精确 208 张目录树/208 张 SHA-256 互异/尺寸与场景不变；总大小 **18,084,095 → 18,116,278 字节（约 17.3 MiB）**，单张 **42,317–137,720 字节**（旧 42,046–137,720）。联合审计 **6,136 文字区域 / 3,432 边框区域**（每主题 118/66；`preview` 36/13、`blocks` 22/12、`edit-palette` 33/16、`library` 27/25；较工单 12 历史 6,136/3,328、236/128 仅增加 preview/blocks 各 1 个按钮描边 ×52×2 = +104 边框，文字区域不变），8 张书房子集 **236 文字 / 132 边框区域**；最差渲染字形对比度 Study 3.63:1、upstream 2.23:1。两轴评审修复未改 UI/视觉，**208 张 golden PNG 保持逐字节不变**（`git status --short tests/snapshots/theme` 仅 `README.md` 文字更新）。详见 `tests/snapshots/theme/README.md` 与 `docs/amarkdown-design.md`。
- **验证记录（初始实现）**：定向 `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t13 CARGO_BUILD_JOBS=4 cargo test --offline --test headless_instant_find` **9 passed**；`--test headless_find --test headless_instant_preview`（含 lib）**100 passed**；`headless_a11y`/`headless_instant_writing`/`headless_instant_core_blocks`/`headless_reading`/`headless_outline` **53 passed**；`headless_instant_find`/`headless_find`/`headless_document_actions` **28 passed**；`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t13 CARGO_BUILD_JOBS=4 AMARKDOWN_THEME_AUDIT_REPORT=1 cargo test --offline --test headless_theme -- --nocapture` **19 passed**（含 `theme_snapshot_baselines_match_png_and_tree`，日志 `/tmp/opencode/t13-theme2.log`）：208 张 PNG 审计逐场景与上面一致（每主题 118 文字 / 66 边框；total 6,136 / 3,432；Study 236 / 132；preview 36/13、blocks 22/12、edit-palette 33/16、library 27/25；最差 Study 3.63:1、upstream 2.23:1）。完整 `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t13 CARGO_BUILD_JOBS=4 bash scripts/check.sh` **RC=0**（日志 `/tmp/opencode/t13-full-check.log`）：47 个测试结果行合计 **518 passed / 0 failed / 0 ignored**（含 `headless_theme` 19 项与 208 张 golden PNG 逐字节校验通过）、`fmt=2s`、`clippy=2s`（`-D warnings`）、`tests=1198s`、`android=19s`（`aarch64-linux-android cargo check passed`）、`kotlin=21s`（7 app + 23 Rune host sources → 147 classes）、`total=1243s`，docs 报告 `audit sections 1..48, manual sections 1..24, current tests 518 (#[test] matched)`。
- **评审修复验证（`fix/13-review`，基于 `a9404d9`）**：红测记录 `/tmp/opencode/f13-red-replace-current.log`、`/tmp/opencode/f13-red-anchor.log` 修复前 RC=101、修复后通过；定向 `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f13 CARGO_BUILD_JOBS=4 cargo test --offline --test headless_instant_find` **16 passed / 0 failed**（日志 `/tmp/opencode/f13-instant-find.log`）；`--test headless_theme find_panel_fits_uses_palette_and_passes_a11y_for_all_builtin_presets` **1 passed (19 filtered out)**（日志 `/tmp/opencode/f13-theme-find.log`）；`headless_find` 9 + `headless_instant_preview` 33 + `headless_a11y` 12 passed（日志 `/tmp/opencode/f13-targeted.log`）。完整 `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f13 CARGO_BUILD_JOBS=4 bash scripts/check.sh` **RC=0**（日志 `/tmp/opencode/f13-full-check2.log`）：47 个测试结果行合计 **526 passed / 0 failed / 0 ignored**（含 `headless_instant_find` 16 passed、`headless_theme` 20 passed 与 208 张 golden PNG 逐字节校验通过）、`fmt=2s`、`python=1s`（docs 报告 `audit sections 1..48, manual sections 1..24, current tests 526 (#[test] matched)`）、`clippy=1s`（`-D warnings`）、`tests=781s`、`android=28s`（`aarch64-linux-android cargo check passed`）、`kotlin=23s`（7 app + 23 Rune host sources → 147 classes）、`total=836s`。快速覆盖率 `PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH" CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-f13-cov CARGO_BUILD_JOBS=4 COVERAGE_OUT=/tmp/opencode/amarkdown-target-f13-cov/coverage bash scripts/coverage.sh --fast` **RC=0**（日志 `/tmp/opencode/f13-coverage.log`）：46 个测试结果行合计 **525 passed / 0 failed / 0 ignored**（fast 仅跳过 golden 单测），23 个可执行核心模块全部 ≥80% 行覆盖（`wire.rs` N/A），`src/app.rs` 93.68%（1526/1629）、`src/session.rs` 92.97%（304/327）、`src/find.rs` 95.82%（321/335）、`src/blocks.rs` 97.29%（1505/1547）、`src/instant.rs` 95.92%（1599/1667）、`src/format.rs` 99.12%、`src/settings.rs` 99.76%，报告 `/tmp/opencode/amarkdown-target-f13-cov/coverage/coverage-report.md`。`bash scripts/crap-gate.sh --lcov /tmp/opencode/amarkdown-target-f13-cov/coverage/lcov.info --base a9404d9` changed-function 门禁通过：**0 of 1 touched function score above 10**（`State::replace_find_in_preview` CC8/CRAP 8.0/coverage 95.5%）；**RC=1** 仅 baseline regression（日志 `/tmp/opencode/f13-crap2.log`）：`19 regressed / 19 improved / 311 new / 963 unchanged / 10 removed`，与初始实现快照相同属既有 `quality/crap-baseline.json` 漂移（含 baseline 之前的 main/工单函数），未刷新 baseline。评审修复提交 `18e281f`（代码+测试）后文档/审计/归档收尾提交另记；`git status --short tests/snapshots/theme` 仅 `README.md` 文字更新、208 张 golden PNG 无变化。
- **质量门禁（初始实现，可选；2026-12-31 实测）**：`PATH="/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH" CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t13-cov CARGO_BUILD_JOBS=4 COVERAGE_OUT=/tmp/opencode/amarkdown-target-t13-cov/coverage bash scripts/coverage.sh --fast` **RC=0**（日志 `/tmp/opencode/t13-coverage.log`，`--fast` 仅跳过 `theme_snapshot_baselines_match_png_and_tree`）：46 个测试结果行合计 **517 passed / 0 failed / 0 ignored**；23 个可执行核心模块全部 ≥80% 行覆盖（`wire.rs` N/A），其中 `src/app.rs` 93.51%（1513/1618）、`src/session.rs` 92.97%（304/327）、`src/find.rs` 95.82%（321/335）、`src/blocks.rs` 97.29%（1505/1547）、`src/instant.rs` 95.92%（1599/1667）、`src/format.rs` 99.12%、`src/settings.rs` 99.76%，报告 `/tmp/opencode/amarkdown-target-t13-cov/coverage/coverage-report.md`。`cargo crap --lcov /tmp/opencode/amarkdown-target-t13-cov/coverage/lcov.info --threshold 10` changed-function gate 相对 `0c9f6c1` 通过：**0 of 26 touched functions score above 10**（新增/修改函数实测最高：`view.rs::preview` CC8/CRAP 8.0、`session.rs::replace_ranges` CC8/CRAP 8.0、`app.rs::replace_find_in_preview` 6.01、`close_find` 6.68、`open_find` 5.06、`reveal_find_effect` 5.03、`reveal_find_match_preview` 4.52、`resync_preview_after_replace` 4.0、`map_after_batch_edits` 5.0、`find_editable_screen` 5.07、其他新 helper ≤3）。`bash scripts/crap-gate.sh --lcov /tmp/opencode/amarkdown-target-t13-cov/coverage/lcov.info --base 0c9f6c1` **RC=1**（日志 `/tmp/opencode/t13-crap.log`），仅 baseline regression 门禁失败：提交的 `quality/crap-baseline.json` 早于基线 main 上既有改动，且工单 13 在共享查找/预览路径自然增加分支；按工单 12/既有惯例未刷新 baseline。除工单 12 已记录的 9 项基线前漂移（`app_root` +2.0、`back_to_library` +2.0、`jump_to_heading` +1.98、`open_note`/`poll`/`clear_current_document`/`settings_gear_layer`/`view` 各 +1.0、`State::default` +0.02）外，本次涉及函数的基线变化为 `close_find` 3.01→6.68（CC3→6，cov 73.3%）、`reveal_find_effect` 2.0→5.03（CC2→5）、`open_find` 3.01→5.06（CC3→5）、`toggle_find_case`/`on_find_query_change`/`find_next`/`find_prev`/`replace_find_current`/`replace_find_all` 各 +1.0（CC +1，来自预览/阅读门控与预览分支）、`preview` 7.0→8.0（CC7→8）；另 `apply_library_outcome` +0.01、`format_date` +0.00 为 fast 模式覆盖率噪声；全部改动/新增函数 CRAP ≤8。
- **真机/边界**：真机软键盘 IME 组合/中文输入、触摸选择/滚动、TalkBack 焦点与性能仍 **UNVERIFIED**（`docs/android-saf-manual-verification.md` §24）；自定义块命中不打开内联编辑器而是滚动到自定义块并保留替换能力是既有「整块源码入口」模型下的一致行为。

## 49. 工单 15：全量主题 × 即时预览整合、golden 核验、边界与文档收尾（2026-12-31）

- **结论与范围**：完成主题切片（工单 01–09）与即时预览切片（工单 10–14）的最终整合收尾；票据 01–15 全部 `resolved`。未改动任何生产源码、Cargo 依赖、`AndroidManifest.xml`/权限、Kotlin/`wire` 协议、主题资产或 `src/strings.rs` UI 文案；仅在单一 headless 应用接缝新增 **4 项**组合场景整合回归（`tests/headless_theme_instant_integration.rs` 3 项 + `tests/headless_directories.rs` 1 项），静态测试数 **526 → 530**。新增断言只使用可观察 role/无障碍名称/可见文本/几何/焦点/键盘/真实磁盘字节和由 `builtin_presets()`/`StudyTheme::for_preset` 派生的主题 token；无内部 element key、无私有状态、无硬编码期望主题 hex（测试文档数据中的中文/标点仅作 fixture 数据）；未新增 zh-CN UI 文案；`offline_audit` 与 `zh_cn_strings_audit` 保持通过。
- **验收项 → 具体测试映射（无重复新增已有覆盖场景）**：
  - **即时预览默认页**：`tests/headless_instant_preview.rs::default_screen_is_instant_preview_with_clickable_standard_blocks`（默认可点击渲染块/顶栏 7 按钮/Tab 顺序/点块显示自身源码/完成恢复）；`tests/headless_editor.rs` 与 `headless_preview` 回归仍通过。
  - **52 主题 × 外观/字号**：`tests/headless_theme.rs::all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit`（52 preset × 库/设置/选择器/预览/大纲/分享/提示/阅读/源码/斜杠 × 双视口）、`core_extension_blocks_fit_all_builtin_and_custom_themes_and_font_sizes`（52 内置 + 2 自定义 × 三档字号 × 双视口，即时预览核心块几何/字体缩放/palette/a11y）、`find_panel_fits_uses_palette_and_passes_a11y_for_all_builtin_presets`（52 主题 × 活跃内联编辑器 + 查找面板 × 双视口）、`contrast_audit_meets_documented_thresholds_for_all_builtin_themes` 与 `builtin_presets_resolve_kit_and_syntax_tokens_from_their_palette`；外观/槽位解析 `tests/settings_protocol.rs::defaults_parse_serialize_and_effective_appearance`、`study_theme_resolution_uses_effective_category_slot_and_font_size`，系统跟随与固定外观切换 `headless_theme_picker.rs::follow_system_resolves_slots_and_category_selection_applies_immediately`、`selecting_other_category_theme_switches_fixed_appearance_and_applies_immediately`、`fixed_light_selecting_dark_theme_switches_appearance_and_applies_immediately`；字号缩放 `headless_settings.rs::document_font_size_scales_preview_content_and_editor_text`、`document_font_size_scales_math_blocks_and_inline_layout`、`headless_instant_core_blocks.rs::active_core_block_editors_fit_both_viewports_and_font_sizes_with_a11y`；新增 `tests/headless_theme_instant_integration.rs::theme_picker_from_active_inline_draft_applies_theme_and_preserves_editing` 覆盖活跃内联草稿/IME 中经顶栏选择上游深色预设触发外观切换、palette/ink 即时应用、活动块内容保留与精确自动保存。
  - **17 套 featured 动效静态/保护开关**：`tests/headless_theme_motion.rs` 13 项（`all_featured_themes_decode_and_run_on_preview_blocks_reading_and_font_sizes`、`all_non_featured_upstream_study_and_custom_themes_stay_static_at_both_viewports`、`all_featured_themes_share_intensity_and_four_protection_rules`、`reduced_motion_defaults_static_and_disabling_protection_resumes_loops`、`typing_pauses_only_motion_resumes_after_1_5s_and_resets_deadline`、`background_focus_and_visibility_pause_and_resume_motion`、`large_files_disable_motion_at_byte_and_character_thresholds_and_below_run`、`large_document_keeps_theme_motion_running_by_default_even_when_virtualized`、`inline_edit_across_motion_thresholds_and_undo_updates_protection`、`motion_is_static_on_non_featured_study_custom_and_non_preview_surfaces`、`featured_motion_runs_on_preview_and_reading_with_gentle_full_and_static_artwork`、`settings_motion_controls_defaults_a11y_keyboard_and_viewport_geometry`、`settings_motion_persist_across_reopen_and_invalid_values_fall_back_per_field`）；补充逻辑 `tests/theme_motion_protocol.rs` 5 项。
  - **长文档/小屏/软键盘/键盘/无障碍**：`headless_instant_preview.rs::small_viewports_and_keyboard_insets_keep_active_editor_usable`、`long_document_keeps_inactive_blocks_stable_and_scrolls_back_to_same_block`、`active_inline_editor_passes_accessibility_audit_in_both_themes`、`custom_source_buttons_and_caret_respect_keyboard_insets_and_safe_areas`；`headless_instant_writing.rs::slash_palette_keyboard_touch_scroll_geometry_and_a11y_in_instant_preview`、`long_document_structure_edit_keeps_active_editor_visible_and_other_blocks_rendered`；`headless_instant_core_blocks.rs::active_core_block_editors_fit_both_viewports_and_font_sizes_with_a11y`、`long_virtualized_document_keeps_toc_and_table_editing_mounted`；`headless_instant_find.rs::preview_find_panel_fits_small_viewports_keyboard_safe_areas_and_a11y`、`preview_find_panel_keyboard_tab_order_activation_and_focus_return`、`preview_find_locates_virtualized_long_document_blocks_and_wraps`；`headless_outline.rs::outline_sheet_fits_safe_area_and_stays_above_keyboard_inset`；`headless_a11y.rs` 12 项与 `headless_theme.rs` 全主题 `assert_a11y_clean`；新增 `headless_theme_instant_integration.rs::outline_stats_and_toc_jump_from_pending_inline_ime_commit_and_keep_draft`（长文档远端标题跳转 + 活动内联 IME 草稿）与 `system_back_in_instant_preview_flushes_inline_draft_and_blocks_failed_save`。
  - **保存失败草稿/重试/阻止导航**：`headless_instant_preview.rs::instant_preview_edit_autosaves_fails_keeps_draft_retries_and_blocks_navigation`、`permission_revoked_during_instant_pending_autosave_preserves_draft_and_recovers`、`custom_source_failed_save_retains_draft_and_blocks_navigation`；`headless_instant_writing.rs::instant_writing_failure_keeps_draft_blocks_back_navigation_and_retries`、`structure_edit_failure_keeps_draft_blocks_back_navigation_and_retries`；`headless_instant_core_blocks.rs::toc_block_save_failure_keeps_draft_retries_and_blocks_navigation`；`headless_instant_find.rs::preview_find_replace_failure_keeps_draft_retries_and_blocks_navigation`、`preview_find_replace_current_and_custom_failures_keep_draft_retry_and_block_navigation`；`headless_editor.rs` 失败回归；`headless_external_open.rs` 写回失败回归；新增 `headless_theme_instant_integration.rs::system_back_in_instant_preview_flushes_inline_draft_and_blocks_failed_save`（系统返回路径提交内联草稿并落盘；写失败时停留、保留草稿与「保存失败」/重试，恢复后重试再返回库）。
  - **阅读模式**：`headless_reading.rs` 6 项；`headless_instant_preview.rs::reading_mode_hides_inline_editing_and_custom_blocks_degrade_without_corruption`、`transitions_commit_pending_inline_composition_and_preserve_draft`；`headless_instant_find.rs::preview_find_mode_switch_reading_and_reset_rules`；`headless_external_open.rs::external_document_supports_outline_reading_stats_and_find`；`headless_a11y.rs::reading_mode_passes_accessibility_audit_in_both_themes`；`headless_theme.rs` 全主题阅读表面 token/a11y。
  - **模式切换位置保持与查找重置**：`headless_instant_preview.rs::mode_switch_preserves_selection_and_falls_back_to_nearest_block`、`source_editor_from_idle_preview_preserves_legacy_caret_and_returns_rendered_blocks`；`headless_instant_find.rs::preview_find_mode_switch_reading_and_reset_rules`；`headless_find.rs::find_state_survives_preview_and_resets_when_returning_to_library_or_switching_note`；`headless_instant_preview.rs::custom_blocks_keep_interactions_and_open_exact_source_range_without_inline_editing` 等 10 项自定义块源码入口往返。
  - **分享/复制交互**：`headless_instant_preview.rs::active_block_pending_text_and_ime_copy_share_latest_source_and_keep_editing`（活动内联文本 + 待提交 IME 的复制/分享包含最新源码且保持活动块/光标/草稿/焦点）；`headless_document_actions.rs` 10 项（顶栏顺序/复制/分享/失败/提示触发/阅读清除/小屏几何）；`headless_theme.rs` 分享面板与提示 token；`headless_a11y.rs` 设置/分享审计。
  - **大纲/TOC 与统计交互**：`headless_outline.rs` 7 项（`outline_sheet_lists_cleaned_top_level_headings_and_closes`、`outline_sheet_empty_state_and_jumps_from_preview_and_edit`、`toc_renders_nested_clickable_lists_and_source_marker_stays_literal_in_edit`、`toc_ignores_misplaced_and_custom_markers_and_handles_no_headings_and_trimmed`、`outline_sheet_fits_safe_area_and_stays_above_keyboard_inset` 等）；`headless_instant_core_blocks.rs` 的 TOC 嵌套跳转/编辑目录/空状态/刷新/活动态/长文档 7 项；`headless_stats.rs` 2 项（`stats_summary_and_preview_meta_update_after_typing_and_replace_all`、`stats_handle_empty_documents_symbols_whitespace_lines_and_cjk_runs`）；新增 `headless_theme_instant_integration.rs::outline_stats_and_toc_jump_from_pending_inline_ime_commit_and_keep_draft`（打开大纲时统计包含待提交 IME 文本、标题列表跳转远端目标入视口、活动块草稿保留与防抖字节写回）。
  - **设置交互**：`headless_settings.rs` 12 项；`headless_theme_picker.rs` 14 项（含 `preview_and_edit_topbars_open_theme_picker_directly_and_return_focus`、入口/gate 可达性、跨类别固定外观切换与持久化）；`headless_theme_editor.rs` 10 项、`headless_theme_files.rs` 7 项；`headless_theme_motion.rs::settings_motion_controls_defaults_a11y_keyboard_and_viewport_geometry`、`settings_motion_persist_across_reopen_and_invalid_values_fall_back_per_field`；新增 `headless_theme_instant_integration.rs::theme_picker_from_active_inline_draft_applies_theme_and_preserves_editing`（从预览活跃内联草稿直接打开主题选择器）。
  - **格式工具栏/斜杠/图片嵌入交互**：`headless_format.rs` 13 项；`headless_instant_writing.rs` 17 项（活动块 11 项格式工具栏、12 项斜杠命令含 tabs/fold/增强代码块/嵌入图片、剪贴板粘贴、写失败草稿）；`headless_palette.rs` 14 项；`headless_image_embed.rs` 13 项；`headless_instant_core_blocks.rs::image_block_renders_embedded_and_placeholder_and_replaces_via_embed_flow`、`image_block_replaced_via_clipboard_paste_uses_default_alt_and_writes_back`。
  - **多目录交互**：`headless_directories.rs` 8 项（新增 `multi_directory_instant_preview_inline_edits_stay_in_active_root`：A 根活跃内联编辑自动保存只写 A、切换 B 后同名笔记显示 B 并在 B 内联编辑只写 B、切回 A 显示 A 编辑字节且无泄漏活动编辑器）；既有 7 项管理器/隔离/失效恢复/双视口 a11y/几何/系统返回；`saf_protocol.rs` 多根/修订与 `wire_protocol.rs` Kotlin/JNI 多根一致性。
  - **外部文件交互**：`headless_external_open.rs` 12 项（含 `external_instant_and_source_edits_autosave_back_to_active_uri`、写失败草稿/重试、返回刷出失败、库笔记脏草稿先刷出、外部打开失败、无授权 gate、外部文档大纲/阅读/统计/查找一致性、双视口 a11y/几何）；`wire_protocol.rs` 外部协议/manifest/JNI 检查。
  - **系统返回交互**：`headless_back_gesture.rs` 4 项（预览/源码编辑/阅读与大纲浮层/库页）；新增 `headless_theme_instant_integration.rs::system_back_in_instant_preview_flushes_inline_draft_and_blocks_failed_save`（活跃内联草稿经系统返回提交刷出；写失败阻止返回并保留草稿/重试）。
- **新增测试（526→530，单一 headless 应用接缝）**：
  - `tests/headless_theme_instant_integration.rs`（3 项，无内部 key/私有状态/硬编码主题 hex）：`outline_stats_and_toc_jump_from_pending_inline_ime_commit_and_keep_draft`、`theme_picker_from_active_inline_draft_applies_theme_and_preserves_editing`、`system_back_in_instant_preview_flushes_inline_draft_and_blocks_failed_save`。
  - `tests/headless_directories.rs::multi_directory_instant_preview_inline_edits_stay_in_active_root`（+1，7→8）。
  - 不新增纯逻辑单元/协议测试；`src/{blocks,instant,find,theme_motion,...}.rs` 单元计数保持 58 项总计不变。
- **Golden PNG 最终基线核验（工单 15 未改动任何 PNG）**：
  - `tests/snapshots/theme/` 精确 **208 张** PNG（52 preset × 4 屏：8 张书房根文件 + 200 张上游），208 张 SHA-256 互异、尺寸场景不变（`library`/`edit-palette` 390×844、`preview` 390×1420、`blocks` 390×700）；总大小 **18,116,278 字节（约 17.3 MiB）**，单张 **42,317–137,720 字节**。
  - 最终基线来源：工单 13 初始实现有意刷新 **104 张** `preview`/`blocks`（预览顶栏新增仅图标 1px 描边「查找」圆钮、右侧动作组间距 8→6pt 以容纳 360 宽安全区 7 控件），**104 张** `library`/`edit-palette` 逐字节不变；工单 13 两轴评审修复未改视觉；工单 15 最终整合未改视觉。`git diff --name-only 4cf6d61..HEAD -- tests/snapshots/theme` 只包含 `README.md`（无 PNG 变更）。
  - 联合审计 **6,136 个文字区域 / 3,432 个边框区域**（每主题 118/66；`library` 27/25、`preview` 36/13、`edit-palette` 33/16、`blocks` 22/12；书房 8 张 **236 / 132**）；最差渲染字形对比度 Study 3.63:1、upstream 2.23:1（与工单 13 一致）；`tests/headless_theme.rs::theme_snapshot_baselines_match_png_and_tree` 完整逐字节通过（含精确目录树、208 张字节唯一、palette token、PNG 像素/边框/对比度审计与 `AMARKDOWN_THEME_AUDIT_REPORT=1` 报告）。逐像素/逐场景 rationale 见 `tests/snapshots/theme/README.md`（工单 13 段）。
- **验证记录（本轮实跑，最终树：530 项 / 208 PNG 不变）**：
  - 完整 `CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t15 CARGO_BUILD_JOBS=4 bash scripts/check.sh` 日志 `/tmp/opencode/t15-full-check.log` **RC=0**：**48 套件 / 530 passed / 0 failed / 0 ignored**（含 `theme_snapshot_baselines_match_png_and_tree` 无环境变量逐字节验证全部 208 张并通过联合审计），`[docs] OK: audit sections 1..49, manual sections 1..25, current tests 530 (#[test] matched)`，`cargo fmt --check`、`python3 scripts/test_apk_build.py`（6 tests OK）、`cargo clippy --offline --all-targets -- -D warnings`、`cargo check --target aarch64-linux-android --offline`（`[android] OK`）与 Kotlin（gradle-embedded：`7 app sources + 23 Rune host sources -> 147 classes`、`[kotlin] OK`）全部通过；阶段耗时 `fmt=1s python=1s clippy=2s tests=936s android=17s kotlin=21s total=978s`。
  - `scripts/quality-doctor.sh` 日志 `/tmp/opencode/t15-quality-doctor.log` **RC=0**：**7 ok / 1 warn / 0 fail**（warn 为可选 `cargo-mutants` 缺失；`cargo-llvm-cov 0.9.4`、`cargo-crap 0.13.0`、LLVM 23 工具、`quality/crap-baseline.json` 就绪）。
  - 完整 `scripts/coverage.sh`（非 `--fast`，`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-t15 CARGO_BUILD_JOBS=4`，PATH 按 doctor 提示）日志 `/tmp/opencode/t15-coverage.log` **RC=0**：47 套件 / 530 tests passed、0 failed / 0 ignored；`Result: OK — 23 executable modules ≥ 80.0% (wire.rs is N/A: no executable lines)`（24 核心模块 = 23 个可执行模块全部 ≥80% + `wire.rs` N/A：`blocks 97.29%`、`outline 88.71%`、`find 95.82%`、`format 99.12%`、`stats 93.10%`、`settings 99.76%`、`images 92.28%`、`saf 94.36%`、`files 91.76%`、`session 92.97%`、`theme_file 94.82%`、`theme_motion 100.00%`、`instant 95.92%`、`app 93.80%`、`surface 100.00%`、`library_session 94.06%`、`theme 99.37%`、`theme_builtin 100.00%`、`theme_editor 97.08%`、`image_session 95.74%`、`image_picker 86.96%`、`root 87.40%`、`share 100.00%`；最低 `image_picker 86.96%`）；LCOV `/tmp/opencode/amarkdown-target-t15/coverage/lcov.info`（777,107 字节），报告 `/tmp/opencode/amarkdown-target-t15/coverage/coverage-report.md`（1,402 字节）。
  - CRAP：初跑 `scripts/crap-gate.sh --lcov /tmp/opencode/amarkdown-target-t15/coverage/lcov.info --base 4cf6d61`（分支首个测试提交 `aaa8487` 后，`HEAD != 4cf6d61`，避免 base==HEAD 空洞跳过）日志 `/tmp/opencode/t15-crap-before.log`：changed-function gate 输出 `No scored function was touched against 4cf6d61.`（0 个新增/修改生产函数，满足 ≤10）；基线回归因旧基线早于 4cf6d61 的既有漂移失败（**RC=1**：`↑ 18 regressed ↓ 19 improved ★ 311 new ↔ 0 moved · 964 unchanged — 10 removed`，当前 93/1,312 个函数 CRAP >10）。按项目 `--update-baseline` 以完整 LCOV 刷新 `quality/crap-baseline.json`（日志 `/tmp/opencode/t15-crap-update.log` RC=0；旧基线副本 `/tmp/opencode/t15-crap-baseline-before.json`）：**1,011 → 1,312 条目；CC ≥10 存量债务 39 → 35（移除 4 个分支前 main 已不存在/重构的旧高复杂度条目：`State::apply_library_effect`、`parse_document`、`parse_list_marker`、`code_block`；无新增高 CC 条目，共享高 CC 条目复杂度无变化）；CRAP >10 95 → 93；无覆盖记录 166 → 182**。仅有的新条目中的高 CRAP 函数 `system_back_available`（CRAP 72.0 / CC 8 / 宿主覆盖 0%）与 `src/android.rs::call_with_bytes`（CRAP 12.0 / CC 3 / Android-only 不纳入 host LCOV）均为分支前 main 既有代码，不是工单 15 新增/修改（本分支 `git diff 4cf6d61..HEAD -- src` 为空，changed gate 0 touched），因此不存在把本分支新增/修改函数的高 CRAP 掩盖进基线的情况；18 regressed/311 new/10 removed 均来自基线（最后刷新于工单 07 时期）与当前 main 之间既有 ticket 08–14 代码漂移，完整 LCOV 刷新为当前真实快照，既有高复杂度债务（如 `outline::parse_inline` CC 40、`blocks::scan_top_level_markdown` CC 37、`prototypes/...` 等）继续如实记录待重构。复审后重跑 `scripts/crap-gate.sh --lcov /tmp/opencode/amarkdown-target-t15/coverage/lcov.info --base 4cf6d61` 日志 `/tmp/opencode/t15-crap-after.log` **RC=0**：`No scored function was touched against 4cf6d61.`、`↑ 0 regressed ↓ 0 improved ★ 0 new ↔ 0 moved · 1,312 unchanged — 0 removed`、`[crap-gate] OK: changed functions <= 10 and no baseline regression`。
  - `bash scripts/mutants.sh --output-dir /tmp/opencode/t15-mutants` 日志 `/tmp/opencode/t15-mutants.log` **RC=0** `[skip] mutants: cargo-mutants not found (expected 27.1.0; ...)`；真实变异分数保持 **UNVERIFIED**（不宣称通过），GitHub Actions 工作流亦未在本机执行。
  - `git diff --check` 通过；`python3 scripts/check-docs.py` `[docs] OK: audit sections 1..49, manual sections 1..25, current tests 530 (#[test] matched)`；`python3 scripts/test_apk_build.py` 6 tests OK；`tests/offline_audit.rs` 与 `tests/zh_cn_strings_audit.rs` 均在 530 项全量通过；`git diff --name-only 4cf6d61..HEAD -- tests/snapshots/theme` 仅 `tests/snapshots/theme/README.md`（无 PNG 变更）。
- **UNVERIFIED / 残余边界**：Android 真机项（触摸/IME/软键盘/TalkBack/主题与 17 featured 动效 FPS/内存/生命周期/自定义主题持久化/SAF 文件选择器/多目录/外部文件/系统返回）保持 **UNVERIFIED**（新增 `docs/android-saf-manual-verification.md` §25，既有 §1–§24 保留）；GitHub Actions 工作流未在本机执行；`cargo-mutants` 本机缺失（`scripts/mutants.sh` 按 skip 规则退出，真实变异分数 **UNVERIFIED**，不宣称通过）；上游 CSS mask/clip-path/offset-path/SVG dash/canvas 动效仍为近似/范围外；自定义块嵌套行内编辑仍为范围外；未新增网络/存储权限、依赖、Kotlin/wire 协议或资产。

## 50. 工单 01：DocumentIndex 边界、差分 oracle 与长文档基准（2026-12-31）

- **结论与范围**：新增 `src/document_index.rs`，把块视图、预览模型、大纲、统计、主题动效门控运行时与查找会话收拢到单一 `DocumentIndex` 深模块；`State` 持有 `index` 并通过它刷新派生状态，保留 `Deref`/`DerefMut` 兼容既有 `state.blocks` 等测试接缝。初版仍调用现有全量解析/计算实现并保留为正确性 oracle，仅对未变化 source 走增量 no-op 路径；未新增依赖、后台线程、rope 或全文副本，现有 530 项测试行为不变（新增 6 项单元测试后当前 536 项）。
- **实现要点**：
  - `DocumentIndex::refresh(source) -> RefreshPath` 统一刷新全部派生切片；初版通过 source 指纹在 source 未变化时选 `Incremental`，否则 `FullFallback`；`IndexCounters` 暴露 `incremental_hits`/`full_fallbacks` 与 `reset_counters()`；`DocumentIndex::refresh_find(source)` 经索引内的 `FindSession` 更新打开面板的匹配。
  - `DerivedSnapshot` 与 `DocumentIndex::oracle_snapshot(source, query, case_sensitive)` 构成确定性差分接缝：逐项比较块、预览槽位/可编辑块/引用定义、大纲、统计、主题动效门控字节/字符计数与 `large_document`、查找匹配/查询/大小写模式；`matches_oracle` 提供布尔比较，后续增量切片可直接复用同一接缝。
- **新增测试（530→536，6 项 `src/document_index.rs` 单元测试）**：`refresh_counts_full_fallback_then_incremental_hit_for_unchanged_source`、`refresh_selects_fallback_again_after_source_changes`、`fixtures_match_full_oracle_across_edit_sequences`、`edge_documents_match_full_oracle_across_edit_sequences`、`case_sensitive_find_and_theme_gate_match_oracle`、`reset_clears_all_derived_slices`；差分语料覆盖仓库全部 fixtures 与空文档、BOM/CRLF、孤立 CR、CJK/emoji、嵌套/未闭合 tabs/fold/增强代码块、TOC、引用定义、重复标题、表格/数学/图片、虚拟化长文档，以及单字符插入/删除、跨块替换、粘贴、引用定义/结构边界编辑与查找刷新。
- **基准（288,780 字节 / 2,000 预览槽位，1000 次中段单字符编辑）**：`bash scripts/bench-document-index.sh`（`examples/docindex_bench.rs`）可重复运行并输出 debug/release 的中位数、p95 与 `/proc/self/status` VmRSS。本轮实测：debug median **42.027 ms** / p95 **43.952 ms** / RSS **17,308 KiB**；release median **4.075 ms** / p95 **4.427 ms** / RSS **6,360 KiB**（`counters` 均为 `incremental_hits=0, full_fallbacks=1001`）。规格/票据记录的旧基线为公开派生组件 release 约 **5.401 ms**、debug 约 **68.826 ms**（20 次平均）；本工单尚未启用增量快路径，因此仍按全量 oracle 计时，作为后续切片对照基线。
- **验证记录**：
  - 定向：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-01 CARGO_BUILD_JOBS=5 cargo test --offline --lib document_index::tests` **6 passed**；`--test headless_find --test headless_outline --test headless_stats --test headless_instant_preview --test headless_tabs --test headless_fold --test headless_instant_find` **97 passed（7 suites）**；`--test offline_audit` **5 passed**。
  - 快速门禁：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-01 CARGO_BUILD_JOBS=5 bash scripts/check.sh --fast` **RC=0**（`fmt=2s python=1s clippy=9s tests=398s android=18s kotlin=22s total=450s`；含 `[android] OK`、`[kotlin] OK: 7 app sources + 23 Rune host sources -> 147 classes`、`offline_audit`/`zh_cn_strings_audit` 通过、`docs` 报告 `audit sections 1..50, manual sections 1..25, current tests 536`）。
  - 基准命令：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-01 CARGO_BUILD_JOBS=5 bash scripts/bench-document-index.sh /tmp/opencode/docindex-bench-baseline.md`（debug 1000 次编辑与 release 1000 次编辑；release 结果见上）。
  - 完整门禁：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-01 CARGO_BUILD_JOBS=5 bash scripts/check.sh` **RC=0**（含 208 张主题 golden PNG；`fmt=1s python=2s clippy=2s tests=1078s android=2s kotlin=21s total=1106s`，全部套件含 `headless_theme`、`headless_theme_motion`、`offline_audit`、`zh_cn_strings_audit` 通过，`docs` 报告 `audit sections 1..50, manual sections 1..25, current tests 536`）。

## 51. 工单 02：块级局部解析、统计 monoid 与主题动效门控增量（2026-12-31）

- **结论与范围**：新增 `src/block_index.rs`，复用现有块视图与 `scan_markdown_blocks` 作为叶子解析器；普通文本编辑只重扫受影响叶子及必要边界邻块，后续叶子只平移偏移；`DocumentStats` 改为按块 `BlockSummary`（字符数、非空白字符数、CJK/拉丁词 run、段落连接状态）可结合聚合；`ThemeMotionRuntime::sync_counts` 由增量聚合更新 64 KiB / 30,000 字符门控。结构边界、自定义块/TOC、围栏/HTML 注释/代码块、跨块替换与畸形自定义定界符回退全量 oracle；未新增依赖、后台线程、rope 或全文副本。测试计数 536→545（新增 9 项）。
- **实现要点**：
  - `LeafIndex` 从 `BlockView` 叶子块构建摘要、引用定义标记与畸形自定义定界符检测；`try_update` 校验受影响叶子、重扫窗口、边界/类型一致性，失败不改索引；`DocumentIndex::refresh` 普通编辑走 `Incremental`，其余走 `FullFallback`；`IndexCounters` 新增 `block_rescans`/`shifted_blocks` 可观测计数。
  - `BlockView::apply_incremental` 仅拼接受影响 Markdown 块文本并平移后续块偏移；`PreviewModel::build` 由叶子索引重建槽位与引用定义；`Outline::from_source` 复用已有 Markdown 块范围避免全量 `parse_document`（后续工单 03–04 再加入 `PreviewModel::apply_incremental` / `Outline::apply_incremental`）。
  - 统计摘要新增于 `src/stats.rs` 并以行对齐分块差分测试覆盖空文档、CJK/拉丁词 run、跨块段落、BOM/CRLF/孤立 CR、Unicode/emoji；`ThemeMotionRuntime::sync_counts` 单元测试覆盖双阈值与清空。
- **新增测试（536→545）**：`src/stats.rs` 2 项 `BlockSummary` 结合/边界测试、`src/theme_motion.rs` 1 项阈值测试、`src/block_index.rs` 1 项畸形定界符测试、`src/document_index.rs` 4 项增量路径/结构回退/动效阈值/随机编辑差分测试，以及 `tests/headless_long_document_edit.rs` 1 项长文档编辑、预览/自定义块源码/自动保存字节/草稿失败重试回归；`DerivedSnapshot` 增加叶子块与畸形标志，oracle 差分逐项比较。
- **基准（288,780 字节 / 2,000 预览槽位，1000 次编辑）**：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-02 CARGO_BUILD_JOBS=5 bash scripts/bench-document-index.sh /tmp/opencode/docindex-bench-ticket02.md`：debug median **20.809 ms** / p95 **21.519 ms** / RSS **17,880 KiB**；release median **2.327 ms** / p95 **3.179 ms** / RSS **6,420 KiB**（`counters` 为 `incremental_hits=1000, full_fallbacks=1, block_rescans=2000, shifted_blocks=0`）。相对工单 01 基线（debug 42.027 ms / release 4.075 ms）约 2.0x / 1.75x 提升；基准文档的 211 KB padding 位于最后一个段落块，中段编辑命中该大叶子及邻块，因此 `shifted_blocks=0`，后续工单 03–05 仍需把大纲/预览槽位/查找局部化以达成 100 倍目标。100 次编辑短跑 release median **1.893 ms** / p95 **3.121 ms**。
- **验证记录**：
  - 定向：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-02 CARGO_BUILD_JOBS=5 cargo test --offline --lib document_index::tests` **10 passed**、`block_index::tests` **1 passed**、`stats::tests` **5 passed**、`theme_motion::tests` **2 passed**；`--test headless_find --test headless_outline --test headless_stats --test headless_instant_preview --test headless_tabs --test headless_fold --test headless_code_blocks --test headless_instant_find` **114 passed（8 suites）**；`--test headless_long_document_edit` **1 passed**。
  - 快速门禁：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-02 CARGO_BUILD_JOBS=5 bash scripts/check.sh --fast` **RC=0**（`fmt=1s python=2s clippy=2s tests=300s android=14s kotlin=17s total=336s`；`[android] OK`、`[kotlin] OK: 7 app sources + 23 Rune host sources -> 147 classes`、`docs` 报告 `audit sections 1..51, manual sections 1..25, current tests 545`）。
  - 重型主题套件（`--fast` 跳过项）：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-02 CARGO_BUILD_JOBS=5 cargo test --offline --test headless_theme_motion --test headless_theme` **33 passed（2 suites，含 208 张 golden PNG 逐字节一致）**；`--test headless_theme_editor --test headless_theme_files --test headless_theme_instant_integration --test headless_theme_picker` **34 passed（4 suites）**。完整单命令 `scripts/check.sh` 未重跑，保持 **UNVERIFIED**（545 项测试已由快速门禁与上述重型套件分别覆盖）。
- **UNVERIFIED / 残余边界**：Android 真机性能/IME/触摸/TalkBack 保持 **UNVERIFIED**；预览槽位/引用定义/TOC 与大纲/查找的逐块局部更新按规格留给工单 03–05（当前普通编辑路径仍重建预览槽位列表并扫描大纲行，故本工单不宣称 100 倍目标达成）；`cargo-crap`/`cargo-llvm-cov` 本机未安装，CRAP 门禁为 UNVERIFIED；完整单命令 `scripts/check.sh` 未重跑。

## 52. 工单 03：大纲与标题稳定锚点增量（2026-12-31）

- **结论与范围**：`Outline` 改为按标题条目维护偏移、级别、文本、规范化文本哈希与重复标题出现序号；普通文本编辑仅替换受影响叶子窗口内的标题并平移后续条目偏移，标题文本变化只重算受影响哈希的出现序号与稳定锚点键，不再全量扫描整篇 Markdown 提取标题。定义行编辑、标题新增/删除/级别变更、结构边界或窗口校验失败回退全量 oracle；预览 `block_keys`、大纲面板与 `[TOC]` 继续共用 `State`/`DocumentIndex` 中的同一 `outline`。未新增依赖、后台线程、rope 或全文副本；测试计数 545→550（新增 5 项）。
- **实现要点**：
  - `OutlineEntry` 缓存 `hash`/`ordinal`；`Outline` 缓存引用定义标签集合，`apply_incremental(new_source, old_window, new_window, delta)` 替换旧窗口条目、按 `delta` 平移后续偏移，并对受影响哈希按文档顺序重算出现序号与键，窗口非法时不修改原结果。
  - `LeafIndex::try_update` 返回 `LeafUpdate`（含新旧重扫窗口与 delta）；`DocumentIndex::apply_incremental` 在叶子更新、块视图拼接后应用大纲增量（评审修复后定义块改为增量重建定义串，不再整篇回退）；定义块编辑现由 `LeafBlock::link_definition` 驱动的 `LeafUpdate.definitions_changed` 增量重建定义串。
- **新增测试（545→550）**：`src/outline.rs` 2 项（增量平移/重复标题序号与键、非法窗口不改状态）；`src/document_index.rs` 2 项（增量标题文本编辑导致重复标题序号/键变化、全部 fixtures 随机标题编辑与全量大纲 oracle 逐项一致并覆盖增量/回退两条路径）；`tests/headless_long_document_edit.rs` 1 项长文档编辑后大纲列表、远标题跳转滚动定位与自动保存字节回归。
- **基准（288,780 字节 / 2,000 预览槽位，1000 次中段单字符编辑）**：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-03 CARGO_BUILD_JOBS=5 bash scripts/bench-document-index.sh /tmp/opencode/docindex-bench-ticket03.md`：debug median **7.517 ms** / p95 **8.724 ms** / RSS **18,568 KiB**；release median **1.205 ms** / p95 **1.550 ms** / RSS **6,124 KiB**（`incremental_hits=1000, full_fallbacks=1, block_rescans=2000, shifted_blocks=0`）。相对工单 02（debug 20.809 ms / release 2.327 ms）约 2.8x / 1.9x 提升；预览槽位与查找局部更新仍留给后续工单。
- **验证记录**：
  - 定向：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-03 CARGO_BUILD_JOBS=5 cargo test --offline --lib document_index::tests` **12 passed**、`outline::tests` **4 passed**；`--test headless_outline --test headless_stats --test headless_instant_preview --test headless_tabs --test headless_fold --test headless_code_blocks --test headless_find --test headless_instant_find --test headless_long_document_edit` **116 passed（9 suites）**。
  - 快速门禁：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-03 CARGO_BUILD_JOBS=5 bash scripts/check.sh --fast` **RC=0**（`fmt=1s python=1s clippy=8s tests=389s android=4s kotlin=21s total=424s`；`[docs] OK: audit sections 1..52, manual sections 1..25, current tests 550`、`[android] OK`、`[kotlin] OK: 7 app sources + 23 Rune host sources -> 147 classes`、`offline_audit`/`zh_cn_strings_audit` 通过）。
  - 重型主题套件（`--fast` 跳过项）：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-03 CARGO_BUILD_JOBS=5 cargo test --offline --test headless_theme_motion --test headless_theme --test headless_theme_editor --test headless_theme_files --test headless_theme_instant_integration --test headless_theme_picker` **67 passed（6 suites，含 208 张 golden PNG 逐字节一致）**。
- **UNVERIFIED / 残余边界**：Android 真机性能/IME/触摸/TalkBack 保持 **UNVERIFIED**；`cargo-crap`/`cargo-llvm-cov` 本机未安装，CRAP 门禁为 UNVERIFIED；完整单命令 `scripts/check.sh` 未重跑（快速门禁与上述重型主题套件已分别覆盖）。

## 53. 工单 04：预览槽位、引用定义与 TOC 增量（2026-12-31）

- **结论与范围**：`PreviewModel` 新增按块局部增量更新 `apply_incremental`：普通正文编辑只重建受影响叶子窗口的预览槽位与可编辑块范围，后续槽位/可编辑块仅按编辑 delta 平移偏移而不重扫全文；文档级引用定义串保持缓存不重建；`[TOC]`、表格/数学/图片核心块与 tabs/fold/增强代码自定义块在增量/回退后与全量 oracle 逐项一致。定义行编辑、结构边界、自定义块、畸形/不确定编辑仍回退全量 oracle；保留虚拟化窗口、`rune::memo` 稳定键、活动块/选区与自动保存/失败草稿/重试/阻止导航语义。未新增依赖、后台线程、rope 或全文副本；测试计数 550→555（新增 5 项）。
- **实现要点**：
  - `LeafUpdate` 暴露受影响窗口的 `replace_start`/`replace_end`；`PreviewModel::apply_incremental` 校验槽位/叶子数量、ordinal 与标准块计数一致、后续范围可平移后，仅 splice 受影响槽位/可编辑块并平移后续范围；引用定义保持已缓存字符串，不重建无关定义；`IndexCounters` 新增 `preview_slots_rebuilt`/`preview_slots_shifted`/`definition_rebuilds` 观测增量与全量重建。
  - `DocumentIndex::apply_incremental` 经增量预览更新并累计计数；全量回退重建预览时计数全部槽位与定义重建；`Outline::apply_incremental` 拒绝非行首扫描窗口（如 BOM 后偏移），避免局部窗口虚构标题上下文，触发安全回退。
  - 差分测试新增 `ordinary_edit_updates_only_affected_preview_slots_and_keeps_definitions`、`definition_edits_rebuild_definitions_and_ordinary_edits_keep_them_cached`、`core_and_custom_preview_slots_match_oracle_after_edits`、`random_preview_edits_match_oracle_and_keep_slot_keys`（覆盖全部 fixtures 与边界文档、槽位/可编辑块/引用定义/TOC/核心块/自定义块源码入口与稳定键）；`tests/headless_long_document_edit.rs` 新增长文档虚拟化预览槽位、TOC 更新、活动块/选区与自动保存回归，并扩展现有长文档失败草稿重试/阻止导航回归。
- **新增测试（550→555）**：`src/document_index.rs` 4 项（预览槽位/定义/TOC/核心与自定义块/随机差分），`tests/headless_long_document_edit.rs` 1 项（长文档虚拟化预览槽位、TOC、活动块/选区与自动保存）；`src/outline.rs` 既有非法窗口测试补充 BOM 中段窗口拒绝用例。
- **基准（288,780 字节 / 2,000 预览槽位，1000 次中段单字符编辑）**：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-04 CARGO_BUILD_JOBS=5 bash scripts/bench-document-index.sh /tmp/opencode/docindex-bench-ticket04.md`：debug median **8.366 ms** / p95 **8.390 ms** / RSS **18,400 KiB**；release median **1.294 ms** / p95 **1.367 ms** / RSS **5,952 KiB**（`incremental_hits=1000, full_fallbacks=1, block_rescans=2000, shifted_blocks=0, preview_slots_rebuilt=4000, preview_slots_shifted=0, definition_rebuilds=1`；基准文档中段位于末尾巨型 padding 叶子，故增量预览重建仅 2 槽位/次、定义重建仅首次全量，剩余耗时来自该大叶子的局部重扫与统计，100 倍性能验收留给工单 06）。
- **验证记录**：
  - 定向：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-04 CARGO_BUILD_JOBS=5 cargo test --offline --lib` **80 passed**；`--test headless_long_document_edit --test headless_instant_preview --test headless_instant_core_blocks --test headless_tabs --test headless_fold --test headless_code_blocks --test headless_find --test headless_outline --test headless_stats --test headless_instant_find` **128 passed（10 suites）**；差分 oracle 覆盖全部 fixtures/边界文档随机普通正文编辑与定义/TOC/核心块/自定义块编辑。
  - 快速门禁：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-04 CARGO_BUILD_JOBS=5 bash scripts/check.sh --fast` **RC=0**（`fmt=1s python=2s clippy=1s tests=213s android=2s kotlin=21s total=240s`；`[docs] OK: audit sections 1..53, manual sections 1..25, current tests 555`、`[android] OK`、`[kotlin] OK: 7 app sources + 23 Rune host sources -> 147 classes`、`offline_audit`/`zh_cn_strings_audit` 通过）。
  - 重型主题套件（`--fast` 跳过项）：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-04 CARGO_BUILD_JOBS=5 cargo test --offline --test headless_theme_motion --test headless_theme --test headless_theme_editor --test headless_theme_files --test headless_theme_instant_integration --test headless_theme_picker` **RC=0，67 passed（6 suites）**，含 `headless_theme` 20 项通过（208 张主题 golden PNG 逐字节一致）。
- **UNVERIFIED / 残余边界**：Android 真机性能/IME/触摸/TalkBack 保持 **UNVERIFIED**；`cargo-crap`/`cargo-llvm-cov` 本机未安装，CRAP 门禁为 UNVERIFIED（新增/修改生产函数已拆分为小函数，手工审查圈复杂度 ≤10）；完整单命令 `scripts/check.sh` 未重跑（快速门禁 488 项 + 重型主题 67 项合计覆盖 555 项测试与全部 golden）。

## 54. 工单 05：查找匹配增量与替换后的派生同步（2026-12-31）

- **结论与范围**：`DocumentIndex` 新增按叶子块分段的 `FindCache`；查找面板打开时，普通文档编辑只重算受影响叶子窗口的匹配段，后续匹配偏移按编辑 delta 平移，不再全量扫描整篇 source；查询文本与大小写切换仍走既有全量搜索语义；跨块/换行查询在编辑时安全回退全量查找；替换当前/全部替换（含跨块与自定义块）保持活动块、选区、预览、大纲、统计与磁盘字节一致，失败保存保留草稿、重试与阻止导航语义不回归。未新增依赖、权限、网络、后台线程、rope 或全文副本；测试计数 555→559（新增 4 项）。
- **实现要点**：
  - `FindCache` 通过 `Option<Box<FindCache>>` 持有以避免扩大 `DocumentIndex` 在深层渲染栈上的体积；它按 `LeafBlock` 范围划分覆盖全文的连续匹配段（段边界位于换行之后，保证无换行查询不会跨段），缓存每段匹配；`FindCache::apply_update` 校验旧缓存与新叶子数量/边界，重扫 `replace_start..replace_start+rescanned` 段并平移后续匹配，返回重扫段数与平移匹配数；`from_matches` 复用已算出的全量匹配分组，不重复扫描 source。
  - `DocumentIndex::refresh` 在普通编辑成功后应用查找增量并记录缓存内的 `refreshed` 标志；`refresh_find` 在已由 `refresh` 增量同步时直接返回，否则按既有 `FindSession::source_changed` 全量重算并重建缓存；新增 `find_segments_rescanned`/`find_matches_shifted`/`find_full_recomputes` 计数器。
  - `DocumentIndex::open_find`/`query_find`/`toggle_find_case`/`close_find`/`reset_find`/`replace_find_current`/`replace_find_all` 作为 `State` 的单一协调入口；查询/大小写变化与替换沿用现有 `FindSession` 行为，替换后缓存失效并在后续刷新重建；`oracle_snapshot` 改为直接写入任意查询（含多行）以支持差分 oracle。
  - 新增差分测试 `random_edit_and_find_replace_sequences_match_full_oracle` 在全部 fixtures 前两项与边界文档上随机交替普通编辑、查询变化、大小写切换、替换当前与全部替换，逐次比较完整 `DerivedSnapshot` 与全量 oracle，并断言增量查找与全量回退路径均被覆盖；另有定向增量匹配/平移计数测试、查询/大小写/多行查询回退测试，以及 `tests/headless_long_document_edit.rs` 中经单一 headless 应用接缝的长文档查找面板增量编辑、自定义块/跨块全部替换、大纲/TOC/统计/磁盘字节同步与键盘/无障碍回归。
- **新增测试（555→559）**：`src/document_index.rs` 3 项（`incremental_find_updates_affected_blocks_and_shifts_other_matches`、`find_query_and_case_changes_keep_full_search_semantics`、`random_edit_and_find_replace_sequences_match_full_oracle`），`tests/headless_long_document_edit.rs` 1 项（`long_document_find_panel_edit_custom_blocks_and_cross_block_replace_sync`）。
- **基准（288,780 字节 / 2,000 预览槽位，1000 次中段单字符编辑）**：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-05 CARGO_BUILD_JOBS=5 bash scripts/bench-document-index.sh /tmp/opencode/docindex-bench-ticket05-final4.md`：debug median **10.704 ms** / p95 **11.170 ms** / RSS **18,360 KiB**；release median **1.293 ms** / p95 **1.362 ms** / RSS **5,964 KiB**（`incremental_hits=1000, full_fallbacks=1, block_rescans=2000, shifted_blocks=0, preview_slots_rebuilt=4000, preview_slots_shifted=0, definition_rebuilds=1, find_segments_rescanned=0, find_matches_shifted=0, find_full_recomputes=0`；基准未打开查找面板）。相对工单 04 记录（debug 8.366 ms / release 1.294 ms）release 基本持平（-0.001 ms），debug 为同宿主运行波动；查找面板打开时的增量匹配由上述单元/差分测试验证。
- **验证记录**：
  - 定向：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-05 CARGO_BUILD_JOBS=5 cargo test --offline --lib` **83 passed**；`cargo test --offline --test headless_find --test headless_instant_find --test headless_long_document_edit --test headless_outline --test headless_stats --test headless_instant_preview --test headless_tabs --test headless_fold --test headless_code_blocks --test headless_a11y` **130 passed（10 suites）**。
  - 快速门禁：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-05 CARGO_BUILD_JOBS=5 bash scripts/check.sh --fast` **RC=0**（`fmt=2s python=1s clippy=8s tests=346s android=4s kotlin=20s total=381s`；`[docs] OK: audit sections 1..54, manual sections 1..25, current tests 559`、`[android] OK`、`[kotlin] OK: 7 app sources + 23 Rune host sources -> 147 classes`、`offline_audit`/`zh_cn_strings_audit` 通过）。
  - 重型主题套件（`--fast` 跳过项）：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-05 CARGO_BUILD_JOBS=5 cargo test --offline --test headless_theme_motion --test headless_theme --test headless_theme_editor --test headless_theme_files --test headless_theme_instant_integration --test headless_theme_picker` **67 passed（6 suites，含 `headless_theme` 20 项与 208 张 golden PNG 逐字节一致）**。
- **UNVERIFIED / 残余边界**：Android 真机性能/IME/触摸/TalkBack 保持 **UNVERIFIED**；`cargo-crap`/`cargo-llvm-cov` 本机未安装，CRAP 门禁为 UNVERIFIED（新增/修改生产函数已拆分为小函数，手工审查圈复杂度 ≤10）；含换行查询的编辑查找走全量回退（语义与 oracle 一致）；完整单命令 `scripts/check.sh` 未重跑（快速门禁 492 项 + 重型主题 67 项合计覆盖 559 项测试与全部 golden）。

## 55. 工单 06：100 倍性能验收、回退覆盖与全量门禁收尾（2026-12-31）

- **结论与范围**：在 288,780 字节 / 1,000 节 / 2,000 块长文档上验收增量派生刷新达到 release 中位数 ≤0.054 ms（相对规格 5.401 ms 基线 ≥100 倍）目标；普通编辑命中增量路径、结构编辑命中全量回退均由 `IndexCounters` 与测试断言覆盖；差分 oracle 覆盖全部 fixtures 与随机编辑/查找替换序列，逐次比较完整 `DerivedSnapshot`（块、预览槽位/可编辑块、引用定义、大纲、统计、主题门控与查找匹配）。未新增依赖、权限、网络、后台线程或 rope。
- **实现要点**：
  - 基准文档改为把 padding 均匀分布到 1,000 节段落中（仍精确 288,780 字节 / 2,000 预览槽位 / 2,000 叶子块），中段编辑选择第 500 节普通段落中的非结构字符，真实触发局部叶子重扫与后续块/槽位平移；此前 215,890 字节 padding 集中在末尾单一巨型段落，中段字节落入该巨型叶子导致局部重扫仍为 O(巨型块) 且 `shifted_blocks=0`，不能代表规格的 1,000 节长文档。巨型单段块仍按块级叶子粒度重扫，作为残余边界记录。
  - `source_change` 改为 4 KiB 分块切片比较（复用优化后的 slice 比较），去掉相等判断的重复全文扫描；`DocumentIndex::refresh` 通过 `IncrementalPlan` 单次准备增量计划，`locate_owner`/`LeafIndex::find_affected` 改为按有序范围二分定位。
  - `BlockView::apply_incremental` 原位替换 owner 块文本与 `synced_source` 中的编辑范围（等长单字符编辑不复制全文、不重新分配），后续块仅平移偏移；`LeafIndex::try_update` 在叶子数不变时原位覆盖窗口并 O(1) 校验后续范围；`PreviewModel::apply_incremental` 原位覆盖槽位/可编辑块并 O(1) 校验后续范围；`Outline::apply_incremental` 对未变化标题窗口走原位偏移平移快速路径，一般标题变化原位平移/覆盖并只重算受影响哈希的后续序号与键。
- **新增/扩展测试（559→561）**：`src/document_index.rs` 新增 `long_document_middle_edit_is_incremental_and_structural_edit_falls_back`（精确 288,780 字节 / 2,000 块基准形态，断言普通中段编辑增量计数与结构编辑回退计数及完整 oracle 一致），并把随机编辑序列与随机编辑/查找替换序列的 fixtures 覆盖从部分扩到全部 11 个 fixtures；`src/instant.rs` 新增 `source_change_scans_long_prefixes_suffixes_and_utf8_boundaries`（>4 KiB 前后缀、多字节边界与分块边界插入）；`tests/headless_long_document_edit.rs` 在单一 headless 应用接缝的长文档普通编辑处新增 `IndexCounters` 断言（增量命中、无全量回退、局部重扫 1..=3 块、定义不重建）。
- **基准（288,780 字节 / 2,000 预览槽位，1000 次中段单字符编辑）**：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-06 CARGO_BUILD_JOBS=5 bash scripts/bench-document-index.sh /tmp/opencode/docindex-bench-ticket06.md`：debug median **0.307 ms** / p95 **0.328 ms** / RSS **17,932 KiB**；release median **0.026 ms** / p95 **0.026 ms** / RSS **5,624 KiB**（`incremental_hits=1000, full_fallbacks=1, block_rescans=3000, shifted_blocks=997000, preview_slots_rebuilt=5000, preview_slots_shifted=997000, definition_rebuilds=1, find_segments_rescanned=0, find_matches_shifted=0, find_full_recomputes=0`；基准未打开查找面板；初始全量刷新 5.773 ms）。release 中位数相对 5.401 ms 基线约 **208x**，达到 ≤0.054 ms 目标（p95 0.026 ms）；相对工单 05 的 1.293 ms（巨型 padding 叶子基准）与本次新基准结构不可直接逐毫秒比较，按规格形态重新测量后达到验收目标。
- **验证记录**：
  - 完整门禁：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target CARGO_BUILD_JOBS=5 bash scripts/check.sh`（日志 `/tmp/opencode/ticket06-full-check2.log`）**RC=0**，**49 套件 / 561 项通过 / 0 失败 / 0 忽略**（含 208 张 golden PNG 逐字节快照测试通过）、`fmt`、clippy `-D warnings`、`[android] OK: aarch64-linux-android cargo check passed`、`[kotlin] OK: 7 app sources + 23 Rune host sources -> 147 classes`、`offline_audit`/`zh_cn_strings_audit` 通过；`[docs] OK: audit sections 1..55, manual sections 1..25, current tests 561`（耗时 `fmt=1s python=2s clippy=2s tests=1039s android=20s kotlin=21s total=1085s`；首次运行仅因宿主磁盘写满在 golden 临时目录失败，清理构建产物后完整重跑通过）。
  - 覆盖率与 CRAP（工单 06 记录已由 §56 修正）：工单 06 当时的 `--fast` 覆盖率与 `--base 2c7ae13` CRAP 记录不作为最终门禁证据；最终完整覆盖率（含新增 `document_index`/`block_index`，26 核心模块 = 25 可执行 ≥80% + `wire.rs` N/A）与以真实 merge-base `main`（`2516e3e`）运行的 CRAP 结果见 §56。
- **UNVERIFIED / 残余边界**：Android 真机性能/IME/触摸/TalkBack 保持 **UNVERIFIED**；单段巨型段落（数百 KB）编辑仍按块级叶子重扫该块，不在 100 倍承诺内；含换行查询的编辑查找仍走全量回退（语义与 oracle 一致）。（注：以上工单 06 的均匀 padding 基准与 `--fast`/`--base 2c7ae13` 门禁记录已被 §56 的两轴评审修复取代；最终验收以 §56 恢复的原始 288,780 字节/2,000 块形态、merge-base `2516e3e` 与完整覆盖率/CRAP 门禁为准。）

## 56. 文档派生索引两轴评审修复（2027-01-01）

- **结论与范围**：修复 `integration/document-index` 两轴评审（standards + spec）全部高/中优先级发现，并清理可维护性/低优先级项；未新增依赖、权限、网络、后台线程或 rope，未改动 208 张 golden PNG。最终测试计数 561→**569**（新增 8 项评审回归）。
- **核心修复**：
  - **CRAP 与新模块覆盖**：删除高圈复杂度的 `segment_range_at` 及其分段查找缓存，改为按编辑窗口（含查询长度 padding）局部重算查找匹配；`scripts/coverage.sh` 纳入 `document_index.rs` 与 `block_index.rs`，核心模块扩为 26 个（25 个可执行 ≥80% + `wire.rs` N/A）；CRAP 以真实 merge-base `main`（`2516e3e`）与完整 LCOV 运行。
  - **晚失败回退与无第二份全文副本**：`BlockView` 删除 `synced_source` 全文副本，`sync` 始终从 source 重解析；增量失败后的 `refresh_full` 真正重建块视图（红→绿回归 `late_incremental_failure_reparses_blocks_from_source` 与 `block_view_sync_reparses_after_incremental_source_change`）。索引通过 `refresh_with_change`/`refresh_with_changes` 接收显式 `SourceChange`（批量替换按旧坐标顺序应用，窗口重叠/结构编辑回退全量），直接 `refresh(source)` 仅用轻量指纹判未变化，不再每次编辑做全文 diff；`State` 的 `Deref`/`DerefMut` 代理已移除。
  - **Math/核心扩展块与窄回退**：`LeafKind::EDITABLE_LEAF_KINDS` 纳入 `Math`/`Code`，数学块编辑增量更新（`math_and_inline_punctuation_edits_stay_incremental`）；回退谓词不再拒绝行首/内联标点普通编辑，仅拒绝 custom/fence/TOC 行与结构定界符文本，保留结构边界经局部重扫校验失败后的全量回退；TOC 与自定义块按规格回退。
  - **定义块增量与索引**：`LeafBlock::link_definition` 不再死代码，`LeafUpdate.definitions_changed` 仅在定义块编辑时重建引用定义串（并同步大纲定义集），普通编辑保持定义缓存。
  - **巨型段落快速路径与原始基准**：恢复共享的 `benchmark_document_source()` 原始 288,780 字节 / 2,000 块形态（padding 集中于末尾段落）；单行段落内部纯字母数字编辑走 `LeafIndex::try_fast_inline_update`，局部更新摘要/范围而不重扫巨型叶子，`Outline::shift_after` 跳过无标题扫描；基准 example 在 release 下强制断言中位数 ≤0.054 ms 与 ≥100x（否则非零退出），并输出 debug/release 中位数、p95、启动全量刷新耗时、RSS 与计数器。
  - **查找一致性与增量**：移除重复状态的 `FindCache`，`refresh`/`refresh_with_change` 在查找面板打开时始终同步 `FindSession::matches`（含换行查询的 padded 局部窗口增量，`refresh_always_syncs_find_matches_without_refresh_find`）；`replace_find_current`/`replace_find_all` 不再丢弃增量查找状态，替换后的下一次编辑继续增量（`replace_find_preserves_incremental_find_for_following_edit`）。
  - **差分语料与畸形检测**：新增撤销/重做差分 `undo_redo_sequences_match_full_oracle` 与 288KB/2000 块长文档随机差分 `long_document_random_edits_match_oracle_and_exercise_both_paths`；补齐未闭合增强代码等边界语料；修复代码围栏内 custom 定界符误报（`custom_delimiters_inside_code_fences_are_not_malformed`）。
  - **清理与文档**：移除 `block_index.rs`/`instant.rs` 不可达 splice 分支、统一 `SourceChange::delta` 与 `shiftable_bounds`、`DocumentStats::from_source` 复用 `BlockSummary` monoid、基准生成器共享；审计移除不存在的符号引用，快照 README 将 530→569 归因修正为工单 01–06 与评审修复。
- **验证记录（最终实跑，2027-01-01）**：
  - 完整门禁（合并 `integration/document-index` 最新 tip 后）：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-fix CARGO_BUILD_JOBS=5 bash scripts/check.sh --jobs 2`（日志 `/tmp/opencode/docindex-check-merged6.log`）**RC=0**，全部 **569 项测试**通过 / 0 失败 / 0 忽略（含 208 张主题 golden PNG 逐字节快照测试通过）、`fmt`、`python3 scripts/test_apk_build.py`、`scripts/check-issues.py`/`check-tests.py`、`rules-ablation self-test`、clippy `-D warnings`、`[android] OK: aarch64-linux-android cargo check passed`、`[kotlin] OK: 7 app sources + 23 Rune host sources -> 147 classes`、`offline_audit`/`zh_cn_strings_audit` 通过、`[docs] OK: audit sections 1..56, manual sections 1..25, current tests 569`（耗时 `fmt=3s python=2s clippy=2s tests=1227s android=2s kotlin=24s total=1260s`）；合并 tip 后顺带修复其拆分主题测试引入的共享 `theme_helpers` 未使用导入告警与 `fn check` 夹具/断言不一致，未改动任何 golden PNG。
  - 完整覆盖率（非 `--fast`，含 208 张 golden 测试）：`PATH=/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-fix CARGO_BUILD_JOBS=5 bash scripts/coverage.sh`（日志 `/tmp/opencode/docindex-coverage-full2.log`）**RC=0**，**25 个可执行核心模块行覆盖全部 ≥80%**（26 核心模块 = 25 可执行 + `wire.rs` N/A），569 项测试通过；关键模块：`blocks.rs` 97.48%、`block_index.rs` 98.30%、`document_index.rs` 96.95%、`outline.rs` 94.13%、`stats.rs` 98.62%、`instant.rs` 95.22%、`app.rs` 93.76%、`session.rs` 95.92%、`find.rs` 95.68%（最低 `image_picker.rs` 86.96%）；LCOV `/tmp/opencode/amarkdown-target-docindex-fix/coverage/lcov.info` 与 `coverage-report.md` 位于同目录。
  - CRAP：`PATH=/tmp/opencode/quality-probe/bin:/tmp/opencode/quality-probe/bin/crap:$PATH bash scripts/crap-gate.sh --lcov /tmp/opencode/amarkdown-target-docindex-fix/coverage/lcov.info --base 2516e3e`（日志 `/tmp/opencode/docindex-crap-final2.log`）**RC=0**：changed-function gate 以真实 `main` merge-base `2516e3e` 检查全部改动/新增函数 **≤10**（无 fail；`segment_range_at` 已删除，`try_fast_inline_update` 拆分为 `plan_fast_inline`/`fast_apply_inline` 等小函数）；基线因本轮新增/删除函数与覆盖率变化按最终 LCOV `--update-baseline` 刷新为 **1,462 条**（`segment_range_at` 条目已移除，刷新后 `0 regressed / 0 new / 0 removed`），重跑输出 `OK: changed functions <= 10 and no baseline regression`。
  - 基准（恢复原始 288,780 字节 / 2,000 块形态，padding 集中于末尾段落，1,000 次中段单字符编辑）：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-docindex-fix CARGO_BUILD_JOBS=5 bash scripts/bench-document-index.sh /tmp/opencode/docindex-bench-final.md` **RC=0**；debug median **0.121 ms** / p95 **0.122 ms** / 初始全量 **78.719 ms** / `source_change` 探测 **0.0291 ms** / RSS **16,904 KiB**；release median **0.007 ms** / p95 **0.008 ms** / 相对 5.401 ms 基线 **720.1x** / 初始全量 **11.129 ms** / `source_change` 探测 **0.0221 ms** / RSS **5,168 KiB**（`incremental_hits=1000, full_fallbacks=0, block_rescans=1000, shifted_blocks=0, preview_slots_rebuilt=1000, preview_slots_shifted=0, definition_rebuilds=0`）。`examples/docindex_bench.rs` 在 release 下强制断言 median ≤0.054 ms 与 ≥100x（否则非零退出）；启动/虚拟化滚动/大纲跳转预算由完整门禁中的 `headless_edge_cases` 与 `headless_long_document_edit` 回归通过覆盖。
  - 其他：`git diff --name-only 2516e3e...HEAD -- tests/snapshots/theme` 仅 `README.md`（208 张 PNG 无改动）；`python3 scripts/check-docs.py` 输出 `[docs] OK: audit sections 1..56, manual sections 1..25, current tests 569`；未新增依赖/权限/网络/后台线程/rope（`Cargo.toml`/`Cargo.lock` 无变更）。
- **UNVERIFIED / 残余边界**：Android 真机性能/IME/触摸/TalkBack 保持 **UNVERIFIED**；`EditingSession::edit_changed` 对 TextArea 整段文本仍使用分块 `source_change`（release 实测约 **0.022 ms**，见基准 `source_change_ms`），显式范围编辑/替换/基准走 O(edit) 变更；中段普通编辑仍线性平移后续块/槽位/叶子偏移（约 1,000 项，为 O(N) 结构平移，当前目标基准形态编辑末尾巨型段 `shifted_blocks=0`，普通中段单元测试覆盖 >900 项平移且完整门禁通过）；批量替换中窗口重叠或跨块的结构编辑回退全量；数百 KB 单段巨型块的非纯字母数字/非内部编辑仍按叶子重扫，不在 100 倍承诺内。

## 57. 自动保存默认关闭与未保存退出提醒（2027-01-02）
- **范围**：`AppSettings` 新增持久化 `autosave` 开关，默认 `false`；设置面板「保存」分组提供「自动保存」开关（`SettingsBridge` 通用键，无新权限）。自动保存关闭时编辑只更新内存草稿并显示「有未保存更改」，不启动防抖写入；手动「保存」仍立即写入。退出文档时若关闭自动保存且存在未保存修改，打开「未保存的修改」确认框，提供「保存 / 不保存 / 取消」；「保存」失败保留草稿与重试路径，「不保存」恢复磁盘源文本后离开。系统返回手势同样先关闭该确认框或触发退出提醒。
- **测试**：新增 `tests/headless_autosave.rs` 4 项单缝验收（默认关闭不写盘 + 手动保存、设置开关开启后防抖保存并持久化、退出确认框取消/不保存/保存三路径、设置存储持久化）；旧验收套件通过测试辅助显式启用自动保存保持原有防抖路径。`.cargo/config.toml` 增加 `RUST_MIN_STACK = "8388608"`，避免 Rune 字体整形在默认 2 MiB libtest 线程栈上因本批代码布局变化触发的边界栈溢出。
- **视觉与文档**：有意重新生成 156 张主题 golden（52 主题 × `preview`/`blocks`/`edit-palette`，保存状态文案改为「已保存」），52 张 `library` 逐字节不变；208 张总大小 **18,073,448 字节**、单张 **43,660–138,056 字节**、SHA-256 互异；联合审计保持 **6,136 文字 / 3,432 边框区域**（书房 236/132）；当前静态测试 **579 项**。完整门禁与真机项见最终验证记录；Android 真机自动保存开关/退出确认框/系统返回与持久化保持 **UNVERIFIED**。
