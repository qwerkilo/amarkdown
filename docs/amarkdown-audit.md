# AMarkdown 边界、无障碍、文案与离线审计（TICKET 11）

本文件记录最终收尾审计的自动检查方式与结果；所有检查都可通过 `cargo test --offline` 重复执行。
除 `fixtures/` 的只读语料外，测试生成的文档都写在系统临时目录并通过 `TempRoot` 清理，不改动仓库文件。

## 1. 边界场景（`tests/headless_edge_cases.rs`）

| 场景 | 断言 | 结果 |
|---|---|---|
| 空文档 | 预览页正常渲染（空白卡片，无报错/崩溃），可点「编辑」，输入后防抖自动保存写回真实字节，回预览可见内容；浅/深色两套主题都跑 | 通过 |
| 超长文档 | 288,780 字节、1000 节（2000 个块）：元素树 2018 个元素；headless 启动+渲染 4.08s（断言 < 15s），30 次滚轮滚动 1.28s（断言 < 10s），滚动偏移 45000，树规模保持有界（断言 < 40,000）；Q17 已接受的整篇渲染保留，无需 `.windowed(true)` | 通过 |
| 多自定义块顺序 | 同一文档交错 2 个 `tabs`、2 个 `fold`、2 个增强代码块与标准 Markdown：元素 y 坐标严格按源顺序递增，锚点文本各只出现一次，自定义块 id 为 0..5 且不重复、不丢失 | 通过 |
| 畸形围栏 / 损坏图片 / 读取失败 | 复用 `malformed.md`、`fold-malformed.md`、`code-block-malformed.md` 验证回退为普通代码/文本；外链/损坏/非图片 data URL 显示带 alt 的缺失图占位；无效 UTF-8 与列表后被移走的文件显示非阻断 `alert` 横幅且可关闭，文件库仍可继续打开正常文件 | 通过 |
| 全量 fixture 明暗回归 | 全部 8 个仓库 fixture + 3 个生成边界文档（空文档、多块顺序、坏图）在浅色与深色下逐个打开：预览主区域与「编辑」FAB 存在、首行标题渲染进元素树与无障碍树、`app` 画布颜色跟随 `system_dark` | 通过 |

## 2. 无障碍审计（`tests/headless_a11y.rs`）

审计规则在 `assert_a11y_clean`：交互控件（button/tab/textbox/link 等）必须有非空无障碍名称且键盘可聚焦；
heading 必须有名称与 level；navigation/main/region/dialog/tablist/tabpanel/alert/status 必须有名称；
内容图片必须有 alt（命名 `figure` 内的示意图内部图元除外）。

覆盖状态（浅/深色各一轮，或按场景跑两色）：

- 文件库：常规分组、当前文件勾选、打开失败横幅、空状态、大目录虚拟化滚动（240 文件，树 < 700 元素）、根目录读取失败、子目录不可读；
- 首次引导与授权失效两个 gate；
- 预览：默认 fixture（标题/列表/引用/表格/链接/代码/图表/内嵌图/缺失图/损坏图）、内容标签切换、折叠块展开、增强代码块、外链/损坏/嵌入图；
- 编辑页：源码 `TextArea`、提示行、状态行（已自动保存 / 保存中… / 保存失败 + 重试）、「预览」FAB、`/` 圆钮、斜杠面板打开/关闭（Escape）、面板四项与说明、损坏图片的 `alert` 错误横幅。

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

- 斜杠面板三个插入片段常量 `SNIPPET_TABS`、`SNIPPET_FOLD`、`SNIPPET_CODE` 从 `src/palette.rs` 移入 `src/strings.rs`；
  `palette.rs` 以 `pub use crate::strings::{...}` 保留原路径；
- 编辑页 `/` 圆钮的文字改用既有的 `strings::EDIT_HINT_SLASH`；
- 其余源码中出现的汉字均只在注释/文档注释里（词法扫描已排除）；测试代码、fixture 语料与代码示例不在界面文案范围内。

## 4. 离线 / 无遥测审计（`tests/offline_audit.rs`）

- `AndroidManifest.xml`：没有任何 `uses-permission`（因此无 `INTERNET` / `ACCESS_NETWORK_STATE`）、没有 `<service>`、
  没有 analytics/telemetry/崩溃上报 SDK 组件；仅一个启动 Activity 与 Rune 的本地剪贴板/分享 ContentProvider。
- `Cargo.toml`：直接依赖固定为离线 Rune 栈 `rune`、`rune-core`、`rune-highlights`、`rune-json`、`rune-kit`；
  `Cargo.lock` 的 85 个解析包中没有 HTTP 客户端、TLS、网络运行时或遥测 SDK（审计测试维护拒绝清单）。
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

全量测试：104 个既有测试 + 17 个新增审计/边界测试 = 121 个，全部通过。
