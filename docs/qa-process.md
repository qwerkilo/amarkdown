# AMarkdown 测试与质量流程（QA process）

本文档定义 AMarkdown 的六类测试、分层门禁、本地/CI 命令、Given/When/Then 场景映射与发布前检查。
设计决策见 `docs/test-quality-design.md`、`docs/test-quality-followup-design.md`、ADR 0001–0003 与
`.scratch/test-quality/spec.md`/`.scratch/test-quality-followup/spec.md`，工单见
`.scratch/test-quality/issues/01–11` 与 `.scratch/test-quality-followup/issues/01–07`。测试数量与审计区域的
最新权威计数见 `docs/amarkdown-audit.md` §23–§48 与 `tests/snapshots/theme/README.md`（当前 **526 项测试、208 张主题
golden PNG**（工单 13 即时预览查找替换新增 9 项 `tests/headless_instant_find.rs` 验收（509→518，§48），两轴评审修复再新增 7 项 `headless_instant_find` 回归与 1 项 `headless_theme` 52 主题查找面板矩阵（518→526，§48），均未改动任何 golden PNG；工单 13 有意刷新 104 张 `preview`/`blocks` golden（新预览「查找」圆钮与顶栏间距），104 张 `library`/`edit-palette` 逐字节不变；工单 12 核心扩展块新增 7 项：`tests/headless_instant_core_blocks.rs` 6 + `tests/headless_theme.rs` 1 个 52 主题/自定义主题/三档字号核心块矩阵（497→504，§47），两轴评审修复再新增 5 项 `headless_instant_core_blocks` 回归（504→509，§47），未改动任何 golden PNG，208 张逐字节不变；多目录浏览新增 10 项：`tests/headless_directories.rs` 7 + `tests/saf_protocol.rs` 2 + `tests/wire_protocol.rs` 1（§42），外部文件打开分支新增 12 项 `headless_external_open` 验收 + 2 项 `wire_protocol` 检查至 486（§41），此前 Android 系统返回分支新增 4 项 `headless_back_gesture` 至 472（468→472，`e6599ef`），均未改动任何 golden PNG；测试质量跟进工单 01–05 新增 13 项测试（455→468），未改动任何 golden PNG / 默认视觉，208 张逐字节与基线一致，详见审计 §37–§40；2026-12-30 文档顶栏主题入口修复有意刷新 156 张（52 `preview` + 52 `edit-palette` + 52 `blocks`，52 张 `library` 不变；总大小 18,084,095 字节，审计 6,136/3,328，书房 236/128，详见审计 §35）；2026-12-30 Rune `0fd8df2` 升级曾有意刷新全部 208 张（8 张书房根文件 + 200 张上游，总大小 18,019,026 字节，审计区域保持 6,136/3,172，详见审计 §34 历史）；工单 14 仅有意刷新 52 张 `blocks` 基线（2 张书房根文件 + 50 张上游），其余 156 张 `preview`/`library`/`edit-palette` 逐字节不变；工单 14 两轴评审修复分支新增 4 项 `headless_instant_preview` + 1 项 `headless_code_blocks` 集成测试与 2 项 `src/blocks.rs` 单元测试（工单 14 分支 431；未改变默认静态场景，208 张逐字节不变）；工单 11 初次落地新增 13 项测试（10 集成 + 3 单元），两轴评审修复新增 7 项（5 集成 + 2 单元），工单 11 评审修复后合并树 444 = 424 + 13 + 7 且未改变默认静态场景，208 张逐字节不变；合并工单 14 评审修复后 451 = 444 + 7，随后引导页/文档顶栏主题入口修复各 +1 至 453；工单 10 历史为刷新全部 104 张 `preview`/`blocks` 基线、其余 104 张 `library`/`edit-palette` 逐字节不变；工单 09 历史为 387 项测试、新增 60 张 + 暮紫日记 2 张更新、其余 146 张不变）、**6,136 文字 / 3,432 边框区域**（每主题 118/66，preview 36/13、edit-palette 33/16、blocks 22/12、library 27/25），书房 8 张子集 236 / 132（工单 12 历史 6,136/3,328、236/128；工单 10 历史 5,980/3,172、115/61、230/122；工单 11 分支保持 5,980/3,172、230/122；工单 09 历史 6,084/3,068、234/118））。

## 1. 六类测试定义与本项目矩阵

| 类别 | 定义 | 本项目覆盖与代表测试 | 已知边界/未验证 |
| --- | --- | --- | --- |
| 正常（Normal） | 用户主流程与核心合同按预期完成的端到端路径 | 全部 `tests/headless_*.rs` 经单一 headless 应用接缝（`tests/common` + `app_spec`/`app_with_state`）验证库、默认块级即时预览（`tests/headless_instant_preview.rs` 33 项：块点击/内联实时重渲染/IME/剪贴板/共享撤销重做/模式切换/自动保存/小视口与长文档/阅读只读/自定义降级/新空笔记，工单 14 自定义块交互与「源码」入口/精确 Source 选区/长文档滚动/活动块草稿保留/失败保存/键盘焦点与明暗 a11y/小屏字号几何与评审修复的未决 IME 点击映射、删除/移动回退、活动块删除回退、键盘 inset/安全区几何，以及跟进工单 01/03 的活动块未提交文本/IME 复制分享、待写防抖权限撤销恢复、删除当前笔记后活动块/自定义源码状态清理；`tests/headless_directories.rs` 7 项多目录管理/切换/移除/门禁恢复；`tests/headless_instant_writing.rs` 17 项：工单 11 结构前缀/Enter/Backspace、11 项格式工具栏、12 项斜杠含图片/自定义块、撤销重做/失败草稿阻止导航/pending IME、代码块字面保护、空列表项退出、CRLF、图片错误/剪贴板粘贴、隐藏工具/a11y/双视口几何/长文档，以及跟进工单 01 的 CRLF+BOM 多行格式/斜杠撤销重做精确字节与损坏剪贴板图片粘贴无副作用；`tests/headless_instant_core_blocks.rs` 11 项工单 12 表格/数学/图片/TOC 核心扩展块源码编辑/实时重渲染/写回/失败数学源回退/嵌入替换/TOC 刷新与空状态及双视口三档字号活动编辑器几何/a11y（含评审修复新增 5 项回归：活动 TOC 尾随换行挂载/焦点/实时目录、TOC 非标记重定位、剪贴板默认 alt 替换、TOC 保存失败草稿/重试/阻止导航、长文档虚拟化路径 TOC/表格编辑），另有 `headless_theme.rs` 52 主题+自定义主题×三档字号核心块矩阵 1 项 + 52 主题查找面板几何/令牌/a11y 矩阵 1 项；`tests/headless_instant_find.rs` 16 项工单 13 即时预览查找/替换验收：打开/输入/Enter/Shift+Enter/Esc/选区预填、Unicode 折叠与 `Aa` 精确（中文/重音/ß）、核心块与自定义块定位替换及 fold/tabs 实时重渲染、替换当前/全部实时重渲染+磁盘写回+共享撤销重做、跨块全部替换实时重解析块类型、替换当前仅按被替换匹配的跨块/回绕偏移映射、自定义块全部替换锚点重映射、打开面板前结算待处理 IME/本地编辑、键盘 Tab 顺序/激活与无活动块 Esc 回焦、替换当前/自定义块保存失败草稿/重试/阻止导航、CRLF/BOM/空白字节保真、阅读/模式切换/返回库/换笔记重置规则、虚拟化长文档跨块滚动、390×844/360×640 安全区/软键盘几何与明暗 a11y）、整页源码编辑、自动保存、查找/大纲/统计、格式工具栏、斜杠面板、阅读模式、文件管理、设置/主题选择/自定义主题编辑/主题 JSON 导入导出/分享、Android 系统返回路由及文件管理器外部 Markdown 打开/编辑（`tests/headless_external_open.rs` 12 项）；`tests/snapshots/theme/` 208 张全主题 golden PNG（52 preset × 4 屏）；当前静态 `cargo test --offline` **526** 项（468 + Android 系统返回 4 项 `headless_back_gesture` + 外部文件打开 12 项 `headless_external_open` + 2 项 `wire_protocol` 检查 + 多目录浏览 10 项 + 大文档默认动效 1 项 + 工单 12 核心扩展块 12 项（`headless_instant_core_blocks` 11 + `headless_theme` 1，§47；其中评审修复新增 5 项回归）+ 工单 13 即时预览查找替换 9 项（`headless_instant_find`，509→518，§48）+ 工单 13 评审修复 8 项（`headless_instant_find` 7 + `headless_theme` 52 主题查找面板矩阵 1，518→526，§48）；工单 14 初始 424、工单 14 评审修复分支 431、工单 11 初次落地分支 431、工单 11 两轴评审修复后合并树 444、合并树 451；测试质量跟进工单 01–05 新增 13 项至 468：工单 01 +3、工单 02 +3、工单 03 +3、工单 04 +3、工单 05 +1（审计 §37–§40），外部文件打开与系统返回收尾见 §41；含工单 08/09 主题动效控制/保护/静态降级/全 17 featured 主题验收 `tests/headless_theme_motion.rs` 12 项（含跟进工单 05 阈值编辑回归）与补充协议 `tests/theme_motion_protocol.rs` 5 项、工单 10/14 `tests/headless_instant_preview.rs` 33 项与 `src/instant.rs` 16 项单元测试（工单 10 时 12 项、工单 11 +3、评审修复 +1）与 `src/blocks.rs` 10 项单元测试（共享列表前缀语法 +1、工单 14 范围 +2）；数学沙箱 250ms 超时根因已在 `Cargo.toml` 用 `[profile.dev.package.wasmi] opt-level = 3` 修复，见审计 §27/§28/§31/§32/§33） | 真机 Android 键盘/IME/SAF 交互/触摸块编辑与动效性能/生命周期未验证 |
| 边界（Boundary） | 输入/状态的极端但合法取值：空值、超长、BOM/混合换行、权限临界、大小上限、深嵌套 | `tests/headless_editor.rs::autosave_preserves_utf8_bom_and_mixed_line_endings_byte_for_byte`、`tests/headless_editor.rs::permission_revoked_during_pending_autosave_preserves_draft_and_recovers`、`tests/headless_instant_writing.rs::crlf_bom_multi_line_format_and_slash_undo_redo_preserve_exact_bytes`（跟进工单 01）、`tests/headless_theme_files.rs::pending_theme_file_results_are_polled_without_losing_in_memory_state`（跟进工单 04：主题导入/导出挂起时重复/交叉操作与关闭选择器后迟到结果被忽略，重启仅见已确认主题）、`tests/headless_library_actions.rs::too_large_read_shows_readable_banner_and_library_stays_usable`、`tests/saf_protocol.rs::filters_invalid_saf_listing_entry_names`、`tests/files_provider.rs::local_dir_symlinks_stay_within_the_canonical_root`；纯逻辑单元矩阵 `src/{find,stats,settings,saf,images,blocks,instant}.rs`（`instant` 16 项扫描/最小差量/回退/引用定义/跨块映射/智能键上下文与 CRLF，`blocks` 10 项含共享列表/任务前缀语法与工单 14 评审新增 CRLF/BOM/EOF/空行/缩进/相邻/嵌套 `Block.range` 边界）；即时预览空文档/未知 HTML/未闭合围栏/24 节 48 块长文档/390×844 与 360×640（260/240pt 键盘 inset）几何（`tests/headless_instant_preview.rs`）；既有长文档/3000 文件虚拟化/空文档/键盘 inset 几何测试 | `src/wire.rs` 只有常量，行覆盖率为 `N/A`（无可执行行） |
| 异常（Error/Exception） | 非法输入、损坏数据、平台错误与保存失败 | 失败保存保留草稿+重试+阻止导航（`tests/headless_editor.rs::failed_save_*`、`tests/headless_instant_preview.rs::instant_preview_edit_autosaves_fails_keeps_draft_retries_and_blocks_navigation` 与工单 14 `tests/headless_instant_preview.rs::custom_source_failed_save_retains_draft_and_blocks_navigation`）、`TooLarge` 横幅保持库可用、畸形围栏/增强代码元数据回退（`tests/headless_tabs.rs`/`headless_fold.rs`/`headless_code_blocks.rs`）、损坏图片/非 image data URL、无效 UTF-8、SAF 非法列表名/畸形 JSON/错误码、自定义主题名称/不透明颜色行内校验/零半保存/重名（`tests/headless_theme_editor.rs`、`tests/settings_protocol.rs`）、主题文件严格 schema/64 KiB/UTF-8/取消/读写失败整体拒绝且不改现有主题（`tests/headless_theme_files.rs`、`tests/theme_file_protocol.rs`）、跟进工单的损坏剪贴板图片粘贴（`tests/headless_instant_writing.rs::corrupt_clipboard_image_paste_in_active_preview_block_shows_error_and_changes_nothing`）、外部删除后的陈旧列表重命名/删除（`tests/headless_library_actions.rs::stale_note_rename_and_delete_show_inline_not_found_without_side_effects`）、部分设置写入失败提示与可预测重启（`tests/headless_theme_picker.rs::partial_settings_write_failure_slot_succeeds_appearance_fails_keeps_memory_and_restart_is_predictable`）、外部打开失败/非法 UTF-8 非阻断提示保留当前文档（`tests/headless_external_open.rs::external_open_failures_and_invalid_utf8_show_alert_and_preserve_current_content`）、`src/images.rs` base64/data-URL/`sanitize_alt` 单元矩阵 | 真实 OEM SAF 异常响应、外部文件管理器/provider 异常与主题文件选择器未在本机设备验证 |
| 权限/授权（Permission/Authorization） | 文件夹授权 gate、撤销/恢复、越界路径与桥接权限边界 | `tests/headless_android_shell.rs`（未选/已授权/撤销、选文件夹失败一次性错误、生命周期同步）、`permission_revoked_during_pending_autosave_preserves_draft_and_recovers`（防抖前撤销、恢复后重试落盘）、`tests/headless_instant_preview.rs::permission_revoked_during_instant_pending_autosave_preserves_draft_and_recovers`（即时预览待写防抖撤销与恢复重试）、`tests/headless_library_actions.rs::revoking_permission_while_rename_dialog_open_confirms_into_gate_without_provider_call` 与 `revoking_permission_while_delete_confirm_open_confirms_into_gate_without_provider_call`（确认弹窗期间撤销进入 gate 且无 provider 调用）、`tests/saf_protocol.rs` 路径拒绝与 `revoked` 映射、`LocalDir` 越界 symlink 拒绝、`tests/headless_external_open.rs::external_open_and_back_work_without_authorized_library_folder`（库 Unselected/Revoked 时外部文档可打开、编辑写回、返回清活动 URI 回 gate；`external_open_flush_failure_preserves_library_draft_and_blocks_switch` 保留草稿且不切外部）；`RootBackend`/`TestBackend` 脚本化授权 | Android `takePersistableUriPermission`、真实 SAF/外部 URI 权限与 SharedPreferences 持久化 **UNVERIFIED** |
| 数据完整性（Data integrity） | 磁盘字节、源码不可变、原子写入、跨语言协议一致、离线/文案审计 | `LocalDir` 非截断原子写入/重命名/删除与 symlink containment（`tests/files_provider.rs`）、SAF 非截断写入协议与列表过滤（`tests/saf_protocol.rs`）、BOM/CRLF/LF/孤立 CR 保真（含跟进工单 01 即时预览 CRLF+BOM 撤销/重做字节精确与 BOM 扫描修复）、`tests/wire_protocol.rs::wire_constants_match_kotlin_sources_and_input_cap`、`tests/wire_protocol.rs` 新增 2 项外部桥状态/写结果保守解析与 manifest/JNI 合约静态检查、主题文件 JSON 往返/校验与 SAF 状态码映射（`tests/theme_file_protocol.rs`、`tests/saf_protocol.rs`）、部分设置写入失败后重启从已写键恢复、未写键回退默认（`tests/headless_theme_picker.rs::partial_settings_write_failure_slot_succeeds_appearance_fails_keeps_memory_and_restart_is_predictable`）、`tests/offline_audit.rs`、`tests/zh_cn_strings_audit.rs`、图片 `MAX_IMAGE_BYTES`/32 MiB 上限 | 真机 SAF 写入交换与系统剪贴板/分享/文件选择器未验证 |
| 回归（Regression） | 既有行为的可重复防退化门禁 | 全量 `cargo test --offline`（当前静态 **526** 项：工单 14 初始 424 + 工单 14 评审修复 7（431）+ 工单 11 初次落地 13 + 工单 11 评审修复 7（444）+ 合并工单 14 评审修复 7（451）+ 引导页主题入口 1（452）+ 文档顶栏主题入口 1（453）+ 固定外观主题卡片修复 2（455）+ 测试质量跟进工单 01–05 新增 13（468：工单 01 +3、工单 02 +3、工单 03 +3、工单 04 +3、工单 05 +1）+ Android 系统返回 4（472）+ 外部文件打开 14（12 `headless_external_open` + 2 `wire_protocol`，486，审计 §41）+ 多目录浏览 10（`headless_directories` 7 + `saf_protocol` +2 + `wire_protocol` +1，496，审计 §42）+ 工单 12 核心扩展块 12（`headless_instant_core_blocks` 11 + `headless_theme` 1，497→504，评审修复 504→509，审计 §47）+ 工单 13 即时预览查找替换 9（`headless_instant_find`，509→518，审计 §48）+ 工单 13 双轴评审修复 8（`headless_instant_find` 7 + `headless_theme` 52 主题查找面板矩阵 1，518→526，审计 §48）；工单 14 评审修复未改默认视觉，208 张逐字节与 `8b5ce90` 一致；跟进工单未改默认视觉，208 张逐字节不变；工单 12 未改默认静态场景，208 张逐字节不变；工单 13 有意刷新 104 张 preview/blocks（新预览「查找」按钮与顶栏间距），104 张 library/edit-palette 逐字节不变；工单 13 评审修复未改视觉，208 张逐字节不变）、208 张全主题 golden PNG 逐字节基线（精确 208 张 PNG 树；工单 13 仅刷新 104 张 preview/blocks，104 张 library/edit-palette 逐字节不变；工单 14 仅刷新 52 张 blocks，156 张 preview/library/edit-palette 逐字节不变；工单 11 分支与评审修复未改默认视觉，208 张逐字节不变；工单 10 历史刷新 104 张 preview/blocks，104 张 library/edit-palette 逐字节不变）、6,136 文字 / 3,432 边框对比度审计（书房 236/132；工单 10 历史 5,980/3,172、230/122）、`quality/crap-baseline.json` CRAP 回归门禁、`scripts/coverage.sh` 24 个核心模块（23 个可执行 + `wire.rs` N/A）行覆盖门禁（`wire.rs` N/A）、`scripts/mutants.sh` 手动变异报告（非阻塞） | GitHub Actions 工作流本机未实际执行；变异测试真实分数未运行；真实 Android 设备项全为 **UNVERIFIED** |

## 2. 分层门禁

| 层 | 位置 | 内容 | 缺失工具行为 |
| --- | --- | --- | --- |
| 本地快速校验 | `scripts/check.sh` | `cargo fmt --check` → `python3 scripts/test_apk_build.py` → `python3 scripts/check-docs.py` → `cargo clippy --offline --all-targets -- -D warnings` → `cargo test --offline`（完整模式；当前静态 **518** 项（含 208 张 golden 逐字节校验、工单 13 即时预览查找替换 §48 与工单 12 核心扩展块 §47；`--fast` 跳过全部重型 `headless_theme*.rs` 套件）；外部文件打开与系统返回收尾见审计 §41；多目录浏览收尾见审计 §42；测试质量跟进收尾见审计 §37–§40；引导页/文档顶栏主题入口修复见 §35；历史 455/451 见 §36/§34）；工单 11 评审修复合并树 444 见审计 §33，工单 14 评审修复分支 431 见审计 §32，合并树定向验证见后文）→ `cargo check --target aarch64-linux-android --offline` → `bash scripts/kotlin-check.sh`（当前 Rune `0fd8df2`：7 应用 + 23 Rune 宿主 Kotlin 源 → 147 classes；旧 Rune `fe9b5cf` 历史为 19 源 → 113 classes）；按 worktree 派生 `/tmp/opencode` target dir | Android target 缺失：打印 `[skip] android-check`，`STRICT=1`/`ANDROID_CHECK_STRICT=1` 失败（`SKIP_ANDROID_CHECK=1` 显式跳过，严格模式下也不失败）；Kotlin 缺失：打印 `[skip] kotlin-check`，`KOTLIN_CHECK_STRICT=1` 失败（`SKIP_KOTLIN_CHECK=1` 显式跳过） |
| CI test | `.github/workflows/ci.yml` `test` 任务 | Rust 1.99.1（rustfmt/clippy + `aarch64-linux-android` target）、JDK 17、Kotlin 2.0.21、Android platform `android-34`；fmt、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`、`KOTLIN_CHECK_STRICT=1 bash scripts/kotlin-check.sh`、`cargo check --target aarch64-linux-android --locked` | 本机只验证了 YAML 语法与命令审阅，GitHub Actions **UNVERIFIED** |
| CI quality（阻塞） | `.github/workflows/ci.yml` `quality` 任务 | 安装 Rust 1.99.1 + `llvm-tools-preview` 与固定版本预编译二进制 `cargo-llvm-cov 0.9.4`、`cargo-crap 0.13.0`（cargo-crap 用 `SHA256SUMS` 校验）；`STRICT=1 CI=1 bash scripts/coverage.sh`（24 个核心模块（23 个可执行 + `wire.rs` N/A）行覆盖 ≥80%，`wire.rs` 显式 N/A；CI 模式联网获取依赖）；`STRICT=1 CI=1 bash scripts/crap-gate.sh --lcov ... --base "$CRAP_BASE"`（改动函数 CRAP ≤10 + 基线无回归；base 取 PR base SHA / push 前提交 / `origin/main`）；始终上传 `coverage-out/lcov.info`、`coverage-out/coverage-report.md` 与 CRAP Markdown/JSON 报告（`actions/upload-artifact@v4`） | 本机未执行 workflow；脚本本机实际运行通过 |
| 手动/定时 mutation | `.github/workflows/mutation.yml` + `scripts/mutants.sh` | `workflow_dispatch` 或每周日 03:00 UTC；安装固定版本预编译 `cargo-mutants 27.1.0`，覆盖 `src/{outline,find,format,stats,settings}.rs`；JSON 报告记录运行 commit、killed/total 与 survived 列表；≥80% killed 仅报告，不阻塞 PR | 缺失 `cargo-mutants`：打印 `[skip] mutants`，`STRICT=1`/`CI=1` 失败；本机无 aarch64 预编译二进制，真实变异分数 **UNVERIFIED** |
| 设备手动清单 | `docs/android-saf-manual-verification.md` | SAF 选目录/授权持久化、读写/创建/重命名/删除、权限撤销、系统相册/剪贴板、设置/分享、IME/软键盘、文件管理器 VIEW/EDIT 外部 Markdown 打开/写回/生命周期（§20）与多目录浏览（§21）等 | 全部真机项 **UNVERIFIED**（本环境无 adb 设备） |

覆盖率、CRAP 与变异测试都不在 `scripts/check.sh` 默认快速路径中；本地/CI 可用显式命令运行：

```sh
# 覆盖率（24 个核心模块（23 个可执行 + `wire.rs` N/A） >=80% 行覆盖，wire.rs 显式 N/A；缺 cargo-llvm-cov 或 llvm-tools-preview 时 skip，STRICT=1/CI=1 失败）
bash scripts/coverage.sh
# 快速模式：仅跳过 208 张 golden 的慢速测试（仍执行全部 80% 模块阈值；插桩运行仍较慢，发布前用完整模式）
bash scripts/coverage.sh --fast
# 仅生成 lcov，跳过阈值与可读报告（供其他门禁复用）
bash scripts/coverage.sh --lcov-only

# CRAP 门禁（默认寻找 origin/main 或 main；本地在 main 上请给真实 merge-base，如 --base <commit>；
# 缺失工具/基线时 skip，STRICT=1/CI=1 失败；base 等于 HEAD 时本地跳过改动函数门禁只跑基线回归并明确打印 SKIP/PASS，
# STRICT=1/CI=1 直接失败以防 vacuous 通过）
bash scripts/crap-gate.sh --lcov /tmp/opencode/amarkdown-target-main/coverage/lcov.info --base 37379d0
# 有意变更复杂度/覆盖率后刷新基线（必须审查 JSON diff）
bash scripts/crap-gate.sh --update-baseline --lcov /tmp/opencode/amarkdown-target-main/coverage/lcov.info

# 手动变异测试（非阻塞报告；--file 可重复，--shard M/N 分片，--report 指定 JSON 摘要）
bash scripts/mutants.sh --file src/find.rs --shard 1/2 \
  --output-dir /tmp/opencode/mutants --report /tmp/opencode/mutants/report.json
```

`coverage.sh` 通过 `LLVM_COV`/`LLVM_PROFDATA`（或 `LLVM_TOOLS_DIR`）支持指定与 1.99.1 匹配的
LLVM 23 工具；默认从当前 Rust sysroot 读取 `llvm-tools-preview`，写 `lcov.info` 同时生成可读
`coverage-report.md`；本地用 `--offline`，`CI=1` 或 `CHECK_ONLINE=1` 时联网。`--fast` 跳过
`theme_snapshot_baselines_match_png_and_tree` 这一最慢的 208 张 golden 测试，但仍执行模块覆盖阈值（完整
覆盖运行通常需较长时间，普通功能合并以 `scripts/check.sh` 为默认门禁，覆盖率仅在改动核心模块或 CI/发布
前运行）。只有 `wire.rs` 允许无 `DA` 记录（常量表）；其余 23 个模块若 LCOV 无记录按失败处理；
`android.rs` 不纳入 host 门禁。`crap-gate.sh` 接收
`--lcov FILE` 或复用 `COVERAGE_OUT`/目标目录默认 `coverage/lcov.info`（缺失时以该目录为
`COVERAGE_OUT` 调用 `coverage.sh --lcov-only`）。`mutants.sh` 默认输出目录为
`$CARGO_TARGET_DIR/mutants`，写入 `mutants.out/outcomes.json` 与包含运行 commit、killed/total、
`survived` 列表的默认 `mutation-report.json`。

本机质量工具自检：`bash scripts/quality-doctor.sh` 是只读 readiness 报告，检查
`cargo-llvm-cov 0.9.4`、`cargo-crap 0.13.0`、LLVM 23 工具、`python3`/`git` 与
`quality/crap-baseline.json`；若固定工具只存在于 `/tmp/opencode/quality-probe`（可用
`AMARKDOWN_QUALITY_PROBE` 覆盖），会自动探测并打印可直接复制的 `export PATH=...` /
`export LLVM_TOOLS_DIR=...`。缺失必需工具退出 1；`cargo-mutants` 仅警告（可选、仅报告）。
当前主机实测 7 ok / 1 warn / 0 fail（warn 为 `cargo-mutants` 缺失）。

### 本地已执行的质量门禁结果

- **覆盖率**（本机 `cargo-llvm-cov 0.9.4` + 1.99.1 对应 LLVM 23 工具，`STRICT` 未触发 skip）：
  `coverage.sh` 通过并生成 `coverage-report.md`；历史覆盖率快照（当时 10 个可执行核心模块；工单 07 评审已将新 `theme_file` 模块加入 `scripts/coverage.sh`，工单 08 评审将 `theme_motion` 也纳入；工单 10 新增 `instant`；工单 06 实测扩围后当前共 24 个核心模块 = 23 个可执行 + `wire.rs` N/A（新增 `app`、`surface`、`library_session`、`theme`、`theme_builtin`、`theme_editor`、`image_session`、`image_picker`、`root`、`share`，见审计 §38）；下列旧百分比仅作历史快照）：
  `blocks 96.07% (1172/1220)`、`outline 88.69% (392/442)`、`find 95.82% (321/335)`、
  `format 98.68% (447/453)`、`stats 93.10% (81/87)`、`settings 100.00% (209/209)`、
  `images 92.28% (251/272)`、`saf 98.48% (195/198)`、`files 91.76% (412/449)`、
  `session 92.93% (289/311)`；`wire.rs` 仅为常量表、无执行行，lcov 无 `DA` 记录，脚本明确报告
  `[N/A] no executable lines`。缺失工具时 `[skip]` 退出 0、`STRICT=1` 退出 1 已验证；非 `wire`
  模块缺记录会判失败（脚本仅 allowlist `wire`）。**工单 09 交付提交全量重跑**（`scripts/coverage.sh` +
  `cargo-llvm-cov 0.9.4` + LLVM 23，386 项测试全部通过）：工单 09 时 13 个核心模块（12 可执行 + `wire.rs`
  N/A）全部 ≥80%——工单 08 最近完整百分比快照为 `blocks 96.07%`、`outline 88.69%`、`find 95.82%`、
  `format 98.68%`、`stats 93.10%`、`settings 99.75% (392/393)`、`images 92.28%`、`saf 98.48%`、
  `files 91.76%`、`session 92.93%`、`theme_file 94.82% (293/309)`、`theme_motion 100.00% (306/306)`、
  `wire.rs` N/A。评审修复后 `scripts/check.sh` 387 项全部通过、定向 LCOV `theme_motion 100.00% (315/315)`；
  工单 09 最新完整覆盖率见审计 §30。**工单 10 评审修复全量重跑**（418 项测试全部通过，40 个
  测试二进制/套件，含 `headless_theme` 18 项与 208 张无环境变量逐字节快照校验，`scripts/coverage.sh`
  RC=0）：当时 14 个核心模块 = 13 个可执行模块全部 ≥80% + `wire.rs` N/A；`blocks 96.32% (1204/1250)`、
  `instant 96.76% (777/803)`、`outline 88.69% (392/442)`、`find 95.82% (321/335)`、
  `format 98.68% (447/453)`、`stats 93.10% (81/87)`、`settings 99.75% (392/393)`、
  `images 92.28% (251/272)`、`saf 98.48% (195/198)`、`files 91.76% (412/449)`、
  `session 92.97% (304/327)`、`theme_file 94.82% (293/309)`、`theme_motion 100.00% (315/315)`；
  生成 `/tmp/opencode/amarkdown-target-f10/coverage/lcov.info` 与 `coverage-report.md`
  （日志 `/tmp/opencode/amarkdown-target-f10/coverage-run2.log`；详见审计 §31 与
  `.scratch/theme-instant-preview/reviews/10-verification.md`）。
- **CRAP**：`quality/crap-baseline.json` 用 `--threshold 10 --format json --all-rows --sort file`
  生成（工单 08 评审刷新后 **1,011 条函数记录，约 195 KiB，小于 `src/*.rs` 约 702 KiB**；旧基线
  667 条、约 130 KiB 为历史快照）；当前基线有 **39 个 CC ≥10 的存量函数**记为重构债务（工单 07 定向刷新 5 条后 `theme_selector_dialog` CC=10；此前历史为 38）
  （`LocalDir::contained_path` 经评审拆分降至 CC 9、`list_dir` 降至 CC 8），另有 95 个函数
  CRAP >10 作为既有存量、只在分数相对基线变差时由回归门禁拦截。工单 08 评审以完整 LCOV 实跑
  `--base 8bd29ff`：**68 个改动函数中 0 个 CRAP >10**（最高 CC 7、`theme_motion.rs` 行覆盖
  100%，`static_gate`/`preview`/`on_key` 等均 ≤7）；刷新基线后基线回归门禁 `No changes since
  baseline` / `OK: changed functions <= 10 and no baseline regression`（刷新为有意变更：新增
  prototypes/`theme_motion` 等 343 条记录、变更 9 条既有分数，其中 `on_key` CC 5→6、
  `State::default` CC 3→4、`settings_dialog` CC 2→3、`StudyTheme::for_theme_with_font_size` CC 1→2，
  `settings_wrap_row`/`study_kit` 降低，`preview` 9→7，`StudyTheme::for_theme` 覆盖率修正）。
  缺失工具/基线时的 skip 与 `STRICT=1` 失败、`--update-baseline` 刷新均已验证。vacuous base
  保护也已实测：`--base HEAD` 时本地明确打印 `[skip] ... base equals HEAD` 并只报告
  `PASS (baseline regression only)`，`STRICT=1` 直接失败（`rc=1`），真实 merge-base
  `37379d0`/`8bd29ff` 仍输出 `OK`。**工单 09** 以完整 LCOV（交付提交 386 项全量测试、998 s；评审修复后 387 项，见审计 §30）实跑
  `--base 8be8c3e`：3 个分析范围内改动函数全部 ≤ CRAP 10（`builtin_presets` CC 1/CRAP 1.0、
  `preset` CC 3/CRAP 3.0、`ornament_svg` CC 1/CRAP 1.0；0 of 3 >10），基线回归 0 regressed、
  1 improved（`ornament_svg` 2.0→1.0）、1 removed（`featured_motion` 3.0）、1,009 unchanged；
  `quality/crap-baseline.json` 未刷新（仍 1,011 条、38 个 CC≥10 存量债务）；详见审计 §30。
  **工单 10 评审修复** (`fix/10-review`, 修复提交 `a5f7f80`, base `5224575`) 以完整 LCOV（全量
  418 项测试）实跑
  `bash scripts/crap-gate.sh --lcov /tmp/opencode/amarkdown-target-f10/coverage/lcov.info --base 5224575`
  → **EXIT=0**：`0 of 30 touched functions score above 10`、`[crap-gate] OK: changed functions <= 10
  and no baseline regression`；基线回归（相对旧基线 JSON）`0 regressed、5 improved、106 new、
  0 moved、996 unchanged、10 removed`。口径说明：工单 10 交付记录曾把 changed-function gate 的
  `touched` 与基线回归的 `new/improved` 混写为 100 vs 102；两者是不同集合——changed gate 的 touched
  仅计相对 base 源码差异命中的分析范围内函数（本轮 30，0 >10），基线回归的 new/improved/removed
  统计相对早于工单 10 的 `quality/crap-baseline.json` 的全部函数身份/分数差异（本轮 106 new 含
  工单 10 全部 instant 新函数及评审新 helper，5 improved 含覆盖率驱动既有函数改善，10 removed
  为工单 10 删除/重命名的旧 helper）。`quality/crap-baseline.json` 未刷新（仍 1,011 条、38 个
  CC≥10 存量债务）；日志 `/tmp/opencode/amarkdown-target-f10/crap-run2.log` 与
  `.scratch/theme-instant-preview/reviews/10-verification.md`；详见审计 §31。
  **工单 11**（实现提交 `e435f16`, base `6ba59b9`；以下为工单 11 分支 431 项测试快照，合并树未重跑）以完整 LCOV（全量 431 项测试、41 套件全部通过）实跑
  `bash scripts/coverage.sh` → **RC=0**（当时 14 核心模块 = 13 可执行 ≥80% + `wire.rs` N/A；`instant 96.33%`），并实跑
  `bash scripts/crap-gate.sh --lcov /tmp/opencode/amarkdown-target-t11/coverage/lcov.info --base 6ba59b9`
  → **RC=0**：`0 of 57 touched functions score above 10`、`[crap-gate] OK: changed functions <= 10 and no
  baseline regression`；基线回归 `0 regressed、9 improved、150 new、0 moved、992 unchanged、10 removed`；
  `quality/crap-baseline.json` 未刷新（仍 1,011 条、38 个 CC≥10 存量债务）；日志
  `/tmp/opencode/amarkdown-target-t11/{coverage-t11,crap-t11}.log`。工单 11 两轴评审修复后的合并树
  （`fix/11-review`，对照 base `8b5ce90`）已以完整 LCOV 端到端复验：`scripts/coverage.sh` RC=0
  （41 套件/444 项测试全通过，含 208 张 golden 逐字节复验；14 核心模块 = 13 可执行 ≥80% + `wire.rs` N/A），
  `scripts/crap-gate.sh --base 8b5ce90` RC=0（`0 of 82 touched functions score above 10`、
  `0 regressed、11 improved、191 new、0 moved、990 unchanged、10 removed`，基线未刷新），详见审计 §33。
  **工单 06 实测扩围**（2026-12-30，最新代码 6723e08，`RUST_TEST_THREADS=1` 全量覆盖运行 41 套件/468 项全部通过、`scripts/coverage.sh --lcov-only` 与扩围后完整 `scripts/coverage.sh` RC=0）：
  24 个核心模块 = 23 个可执行模块全部 ≥80% + `wire.rs` N/A（`android.rs` 不纳入 host 门禁）；新增 10 个可执行模块
  `app 95.52% (1129/1182)`、`surface 100.00% (182/182)`、`library_session 95.51% (680/712)`、
  `theme 99.37% (626/630)`、`theme_builtin 100.00% (31/31)`、`theme_editor 97.08% (266/274)`、
  `image_session 95.74% (135/141)`、`image_picker 86.96% (20/23)`、`root 86.96% (60/69)`、
  `share 100.00% (9/9)`；既有关卡模块复测 `blocks 97.22%`、`instant 95.71%`、`outline 88.69%`、
  `find 95.82%`、`format 99.12%`、`stats 93.10%`、`settings 99.76%`、`images 92.28%`、`saf 98.48%`、
  `files 91.76%`、`session 92.97%`、`theme_file 94.82%`、`theme_motion 100.00%`、`wire.rs N/A`；
  纯 UI 胶水/入口/无执行行模块不纳入并记录于审计 §38 候选清单；完整逐模块表与证据见审计 §38。
  **工单 07 完整验证收尾**（2026-12-30，分支 tip 见 §39）：完整 `scripts/check.sh` **RC=0**：**468 项测试全部通过**（0 failed / 0 ignored，41 套件 + doc-tests 0，含 `theme_snapshot_baselines_match_png_and_tree` 208 张 golden 逐字节校验）、fmt、clippy `-D warnings`、Android target check（`aarch64-linux-android`）与 Kotlin（6 app + 23 Rune host → 135 classes）；`scripts/coverage.sh` **RC=0**（`RUST_TEST_THREADS=1`，41 套件/468 项全部通过；24 核心模块 = 23 可执行全部 ≥80% + `wire.rs` N/A；LCOV `/tmp/opencode/amarkdown-target-tq-07/coverage/lcov.info`、报告 `coverage-report.md`；临时 target 产物记录结果后已清理，完整输出见 `/tmp/opencode/tq-07-*.log`）。`scripts/crap-gate.sh --lcov /tmp/opencode/amarkdown-target-tq-07/coverage/lcov.info --base 81b5070` 首次运行 changed-function gate 通过（`0 of 4 touched functions score above 10`）但基线回归失败（`5 regressed`：`theme_selector_dialog` 8→10、`LibrarySession::confirm_dialog` 4.016→6.036、`settings_gear_layer` 2→3、`AppSurface::open_exclusive` 5→6、`AppSurface::open_theme_selector` 4→5；前 4 个来自主线 `d495da2`/`5dcc89f`/`ebe2317` 在基线 `a2f36ca` 后既有主题入口/固定外观修复未刷新基线，属规格仅刷新改动函数规则的最小例外；`confirm_dialog` 来自跟进工单 02 的授权复查）；按“仅刷新被改动/回归函数”规则定向更新 `quality/crap-baseline.json` 这 5 条（仍 1,011 条，不清理历史 CRAP >10 债务），重跑 **RC=0**：`0 of 4 touched functions score above 10`、`0 regressed、14 improved、195 new、0 moved、987 unchanged、10 removed`、`[crap-gate] OK: changed functions <= 10 and no baseline regression`；详见审计 §39–§40。
- **变异测试**：本机 `cargo-mutants` 二进制缺失（27.1.0 无 aarch64 Linux 预编译），
  `scripts/mutants.sh` 的 `[skip]`/`STRICT=1` 行为已验证；报告解析用临时模拟
  `outcomes.json`（含 missed 项）验证 commit 与 `survived` 列表输出，真实五模块变异分数未运行
  （**UNVERIFIED**）。

## 3. Given / When / Then 场景映射（按六类测试）

本项目不引入 Cucumber/Gherkin runner；以下用 G/W/T 记录验收场景到现有测试的映射。

| 类别 | Given（前置） | When（动作） | Then（可观察结果） | 测试映射 |
| --- | --- | --- | --- | --- |
| 正常 | 已授权临时根目录含 `note.md`，headless 应用启动 | 经库卡片打开（默认即时预览）→ 点顶栏「源码」进入整页 Source editor（或直接点块内联编辑）→ 输入文本 → 等待防抖自动保存 | 编辑器可见文本更新；磁盘字节包含新内容；预览/库状态按预期呈现 | `tests/headless_editor.rs` 既有 `autosave_debounces_coalesces_and_writes_latest_bytes` 等；`open_edit`/`type_text` 经可观察 role/name |
| 边界 | 文档以 UTF-8 BOM 开头并混合 CRLF / LF / 孤立 CR | 经单一 headless 接缝打开、进入编辑，将光标移到中间并插入字符，等待防抖落盘 | 磁盘字节与编辑器源码保留 BOM 与所有未编辑区域换行，末尾/中间编辑正确写入 | `tests/headless_editor.rs::autosave_preserves_utf8_bom_and_mixed_line_endings_byte_for_byte` |
| 异常 | 临时根目录有正常笔记与 `big.md`，`TestBackend` 让读取 `big.md` 返回 `FileError::TooLarge` | 点击库中 `big.md` | 仍停留文件库，`role=alert` 显示「文件过大，无法读取」理由并可关闭；`good.md` 仍可打开预览 | `tests/headless_library_actions.rs::too_large_read_shows_readable_banner_and_library_stays_usable` |
| 权限/授权 | 授权状态 `Ready`，编辑页有尚未到防抖时间的脏草稿 | 在落盘前把授权切为 `Revoked` 并推进时钟；随后恢复 `Ready`，重试保存 | 失败写入不触碰旧磁盘字节、不丢内存草稿并切到撤销 gate；恢复后仍显示「保存失败」+「重试保存」，重试成功写入最新草稿 | `tests/headless_editor.rs::permission_revoked_during_pending_autosave_preserves_draft_and_recovers` |
| 数据完整性 | 真实根目录含指向根外的文件/目录 symlink 与根内 symlink | 调用 `LocalDir` 的读/写/新建/改名/删除/列目录 | 越界 symlink 全部返回 `InvalidName` 且根外文件不变/不产生；根内 symlink 正常；列表跳过越界项 | `tests/files_provider.rs::local_dir_symlinks_stay_within_the_canonical_root`；SAF 列表对非法名称（`.`/`..`/`/`/`\`/控制字符/空）相同拒绝见 `tests/saf_protocol.rs::filters_invalid_saf_listing_entry_names` |
| 正常 | 主题选择浮层有空自定义主题编辑入口，含 13 语义色 + 17 语法色字段 | 新建空白或复制当前主题、输入非法/合法颜色与名称、保存并应用或删除 | 行内 `role=alert` 报错且不保存半坏集合；实时示例卡与文字/边框警告刷新但仍可保存；自定义卡片可编辑/重命名/确认删除，删除已选槽回退书房；写失败保留内存状态并提示 | `tests/headless_theme_editor.rs::blank_editor_has_all_fields_live_sample_reset_and_saves_a_custom_theme`、`invalid_name_and_colour_fields_show_inline_errors_without_partial_saves`、`delete_confirms_cancels_with_focus_and_falls_back_selected_slots`、`custom_theme_persists_across_restart_and_write_failure_keeps_memory_with_notice` |
| 正常/保护 | 设置面板含主题动效区（「轻柔（Gentle）」默认 /「完整（Full）」/「关闭（Off）」+ 三个默认开启的保护开关与默认关闭的「大文件禁用动效」可选开关），内置目录含 17 套 featured 主题与 33 套非 featured 上游 + 书房浅/深 | 切换强度与四保护，输入后再等待、失焦/切后台/恢复、切换文档、打开大文件（默认仍运行动效；开启「大文件禁用动效」后 ≥65,536 字节或 ≥30,000 字符才静态）及小文件、打开源码/设置/选择器/书房/深浅非 featured/自定义主题；在 17 featured × 2 视口 × 3 字号下打开 blocks 预览/阅读与解码装饰 | 仅 17 featured 渲染文档表面（预览/blocks/阅读）出现自绘装饰与受控循环；输入仅冻结动效子树并在末次输入 1.5 s 后恢复（新输入重置截止），失焦/后台暂停恢复，减弱动效默认静态且关闭保护恢复，大文件禁用而阈值以下运行（关闭输入暂停时保护仍随最新内存源码跨过/降回阈值在自动保存前即时切换）；设置持久化/非法逐字段回退；其余 33 非 featured 上游/书房/自定义/非渲染表面始终静态；装饰在卡片内不裁剪溢出 | `tests/headless_theme_motion.rs::settings_motion_controls_defaults_a11y_keyboard_and_viewport_geometry`、`all_featured_themes_decode_and_run_on_preview_blocks_reading_and_font_sizes`、`all_non_featured_upstream_study_and_custom_themes_stay_static_at_both_viewports`、`all_featured_themes_share_intensity_and_four_protection_rules`、`typing_pauses_only_motion_resumes_after_1_5s_and_resets_deadline`、`background_focus_and_visibility_pause_and_resume_motion`、`reduced_motion_defaults_static_and_disabling_protection_resumes_loops`、`large_files_disable_motion_at_byte_and_character_thresholds_and_below_run`、`motion_is_static_on_non_featured_study_custom_and_non_preview_surfaces`、`inline_edit_across_motion_thresholds_and_undo_updates_protection` |
| 异常/正常 | 主题选择浮层有「导入主题」与自定义卡片「导出主题」动作、fake `ThemeFileIo` | 导入合法/同名/非法/过大/非法 UTF-8 文件、取消或读写失败；导入/导出挂起时重复或交叉点击；导出自定义主题并修改颜色后再导出 | 导入成功加入对应类别且不自动切换槽、同名生成递增「副本」、持久化失败保留内存并提示；任意非法/取消/失败不改变现有主题并显示可读 `status`/`alert`；挂起期间不重叠启动另一操作、不应用迟到结果、重启后选择器卡片集合仅含已确认主题；导出使用当前颜色与清洗后的建议文件名且字节可无损再导入；关闭浮层/设置/切屏清除提示 | `tests/headless_theme_files.rs::import_and_export_round_trip_through_selector_with_notice_lifecycle`、`same_name_imports_get_incrementing_copy_names_and_never_overwrite`、`invalid_unreadable_cancelled_and_oversized_imports_leave_existing_themes_untouched`、`export_uses_current_colours_sanitized_unique_default_filenames_and_handles_failures`、`pending_theme_file_results_are_polled_without_losing_in_memory_state`（跟进工单 04：挂起重复/交叉操作与关闭后迟到结果忽略，重启卡片集合不变） |
| 异常/主题设置/权限 gate | 设置写入部分失败（主题槽成功、外观失败）且当前固定浅色；或首次引导/撤销 gate 处于固定浅/深外观而系统为另一明暗 | 选择跨类别深色/浅色主题卡片并经设置关闭、重启；或经设置 UI 建立固定外观后重启 | 当前内存立即应用所选主题与外观 radio，显示非聚焦 `role=alert` 写入失败提示并保持设置打开；gate/重启在相反系统明暗下仍按已持久化固定外观与槽位呈现，选择器卡片 checked 状态正确 | `tests/headless_theme_picker.rs::partial_settings_write_failure_slot_succeeds_appearance_fails_keeps_memory_and_restart_is_predictable`、`first_run_gate_fixed_light_selecting_dark_theme_switches_appearance_and_persists_across_restart`、`revoked_gate_fixed_dark_selecting_light_theme_switches_appearance_and_persists_across_restart` |
| 边界/异常/权限 | 库列出笔记后外部删除（陈旧行），另存兄弟笔记/目录；或重命名/删除确认弹窗打开并填名后授权被撤销 | 在陈旧行确认重命名/删除；或撤销后确认已打开弹窗 | 陈旧行显示可读 `role=alert` NotFound、弹窗保持打开、磁盘树不变且兄弟/树仍可用；撤销时 gate 接管并关闭弹窗、provider rename/delete 调用计数均为 0、磁盘不变，恢复授权回到原列表 | `tests/headless_library_actions.rs::stale_note_rename_and_delete_show_inline_not_found_without_side_effects`、`revoking_permission_while_rename_dialog_open_confirms_into_gate_without_provider_call`、`revoking_permission_while_delete_confirm_open_confirms_into_gate_without_provider_call` |
| 正常/边界/异常/权限 | fake `ExternalDocuments` 投递外部 `.md`（content/file URI 语义、显示名/无显示名回退、read/too_large/unsupported/非法 UTF-8 失败、写失败可恢复），当前库笔记或外部文档可带未保存草稿；库授权可能为 Ready/Unselected/Revoked | 冷启动或运行中轮询待打开结果；在即时预览/源码编辑外部文档并等待防抖；退后台/返回/切换第二个外部文件；库笔记脏草稿时打开外部文件；失败后重试；返回库/gate | 外部文档经共享 `EditingSession` 显示名称/内容并写回活动 URI；当前草稿先经活动 provider flush，失败保留草稿+「保存失败」+重试且不覆盖；打开失败显示非阻断 `alert` 且不改当前内容；不新增库行/不改库搜索或授权；无授权也能打开外部文档，返回清活动 URI 并回库/gate；390×844 与 360×640 a11y/几何通过 | `tests/headless_external_open.rs`（12 项：`external_open_from_library_shows_preview_and_back_returns_without_adding_row`、`external_instant_and_source_edits_autosave_back_to_active_uri`、`external_save_failure_keeps_draft_and_retry_writes_when_provider_recovers`、`external_back_flush_failure_stays_with_draft_and_retry_then_back_clears`、`external_open_while_library_note_dirty_flushes_library_draft_first`、`external_open_flush_failure_preserves_library_draft_and_blocks_switch`、`second_external_open_flushes_current_external_draft_and_switches_to_latest`、`rapid_and_pending_external_opens_keep_latest_pending_result`、`external_open_failures_and_invalid_utf8_show_alert_and_preserve_current_content`、`external_open_and_back_work_without_authorized_library_folder`、`external_document_supports_outline_reading_stats_and_find`、`external_preview_edit_and_failure_notice_pass_a11y_and_geometry_at_both_viewports`）；补充协议/静态检查 `tests/wire_protocol.rs` 新增 2 项（状态/写结果保守映射 + manifest/JNI 合约） |
| 正常/边界/异常 | 默认即时预览打开笔记（含空文档、混合块、24 节长文档、远端自定义块长文档、未知 HTML/未闭合围栏、自定义 tabs/fold/增强代码块），点击标准块或键盘 Enter，输入/IME/复制粘贴/撤销重做/完成，切到源码再返回，点击自定义块「源码」/Tab+Enter/Space 进入 Source 精确选区再返回，主题切换、保存失败后重试，390×844/360×640 含键盘 inset/安全区与标准/特大字号 | 标准块显示不含源码标记的可点击 `article`；活动块只显示自身 Markdown 源并实时重渲染且非活动块保持渲染；输入经共享 `EditingSession` 落盘/撤销重做（含内联与源码共享历史）；模式切换保留选区或在首尾回退到最近块并保持同一块滚动；自定义块保持 tabs/fold/增强代码块交互且不打开内联编辑器，每块「源码」按钮有独立可读名称，点击先提交未决 IME 并进入 Source 选中提交后精确自定义块范围及滚动块首，返回保留同文档/草稿/活动块/滚动与焦点（Source 偏移变化自动映射；自定义块删除/移动确定性回退到最近剩余按钮或普通定位；活动标准块删除重开最近可编辑块）；失败保存保留草稿/重试/阻止返回库与换笔记；阅读模式只读隐藏编辑入口；主题切换保留活动块/焦点/草稿；新笔记打开默认即时预览空块并聚焦 | `tests/headless_instant_preview.rs`（33 项，含工单 10 的 `default_screen_is_instant_preview_with_clickable_standard_blocks`、`each_standard_block_opens_its_own_markdown_source_and_live_renders_edits`、`inline_selection_delete_copy_paste_and_ime_compose_update_shared_source`、`inline_undo_redo_and_source_editor_share_one_history`、`mode_switch_preserves_selection_and_falls_back_to_nearest_block`、`instant_preview_edit_autosaves_fails_keeps_draft_retries_and_blocks_navigation`、`appearance_and_theme_switch_keep_active_block_editor_focus_and_unsaved_draft`、`small_viewports_and_keyboard_insets_keep_active_editor_usable`、`long_document_keeps_inactive_blocks_stable_and_scrolls_back_to_same_block`、`reading_mode_hides_inline_editing_and_custom_blocks_degrade_without_corruption`、`unsupported_markdown_and_empty_document_degrade_safely`、`active_inline_editor_passes_accessibility_audit_in_both_themes`、`source_editor_from_idle_preview_preserves_legacy_caret_and_returns_rendered_blocks`、`unwrapped_code_block_taps_open_inline_editor_and_swipe_scrolls_without_editing`、`inline_undo_after_earlier_block_edit_keeps_later_active_block`、`inactive_block_text_selection_and_inner_taps_preserve_editing_choice`、`cross_block_reference_definitions_resolve_in_rendered_and_live_preview`、`active_block_becoming_custom_block_closes_single_editor_without_corruption`、`transitions_commit_pending_inline_composition_and_preserve_draft`，以及工单 14 的 `custom_blocks_keep_interactions_and_open_exact_source_range_without_inline_editing`、`custom_source_entry_scrolls_source_and_returns_to_same_custom_block_in_long_document`、`custom_source_entry_preserves_active_inline_block_draft_across_source_edit`、`custom_source_failed_save_retains_draft_and_blocks_navigation`、`custom_source_buttons_support_keyboard_focus_return_and_both_theme_a11y`、`custom_block_source_buttons_fit_small_viewports_and_large_font_sizes` 与评审修复的 `custom_source_entry_with_pending_ime_maps_range_after_committing_before_block`、`custom_source_return_falls_back_when_custom_target_is_deleted_or_moved`、`custom_source_return_reopens_nearest_editable_block_when_active_block_deleted`、`custom_source_buttons_and_caret_respect_keyboard_insets_and_safe_areas`，以及跟进工单 01/03 的 `active_block_pending_text_and_ime_copy_share_latest_source_and_keep_editing`、`permission_revoked_during_instant_pending_autosave_preserves_draft_and_recovers`、`deleting_current_note_after_inline_edit_opens_clean_instant_preview`、`deleting_current_note_after_custom_source_entry_clears_return_and_selection`）；`src/instant.rs` 16 项单元测试与 `src/blocks.rs` 10 项单元测试 |
| 正常/边界/关键 | 即时预览活动块内输入 Enter/Backspace/`# `/`- `/`> `/``` 前缀、11 项格式动作、12 项斜杠命令（含嵌入图片/自定义块/新块）、选区插入、撤销重做、写失败重试、390×844/360×640 + 键盘 inset 与长文档 | 块结构实时重解析/重渲染（拆段/续列表/改标题/增删前缀）、共享格式工具栏与斜杠面板作用于活动块选区/插入点、图片 picker 写入活动块源码、所有变更进入同一 `EditingSession` 撤销/自动保存/失败草稿阻止导航；活动工具 a11y/焦点/键盘/几何通过且非活动块保持渲染 | `tests/headless_instant_writing.rs`（17 项：`structure_prefixes_backspace_and_undo_redo_change_active_block_kind_live`、`enter_splits_paragraph_and_continues_lists_and_tasks_with_undo_redo`、`format_toolbar_inline_actions_apply_to_active_block_selection_and_live_render`、`slash_palette_all_twelve_commands_insert_in_instant_preview_with_live_render_and_autosave`、`slash_image_embed_inserts_into_empty_active_block_and_renders_as_new_image_block`、`slash_palette_keyboard_touch_scroll_geometry_and_a11y_in_instant_preview`、`slash_insertion_at_active_selection_and_undo_redo_restore_source`、`instant_writing_failure_keeps_draft_blocks_back_navigation_and_retries`、`structure_edit_failure_keeps_draft_blocks_back_navigation_and_retries`、`long_document_structure_edit_keeps_active_editor_visible_and_other_blocks_rendered`，以及评审修复新增 `smart_structure_keys_stay_literal_inside_fenced_and_indented_code`、`empty_list_item_enter_exits_to_a_new_paragraph_for_unordered_ordered_and_task`、`crlf_structure_edits_preserve_crlf_line_endings`、`preview_format_and_slash_actions_finish_pending_ime_composition_first`、`clipboard_image_paste_embeds_into_active_preview_block_and_autosaves`，以及跟进工单 01 的 `crlf_bom_multi_line_format_and_slash_undo_redo_preserve_exact_bytes`、`corrupt_clipboard_image_paste_in_active_preview_block_shows_error_and_changes_nothing`）；`src/instant.rs` 16 项单元测试与 `src/blocks.rs` 10 项单元测试（含工单 14 范围测试） |

## 4. 密钥扫描与安全边界

按已确认决议（`docs/test-quality-design.md` Q2），本轮**不加入密钥扫描**（不引入
gitleaks/secret-scan 脚本或 CI 步骤）。若后续出现凭据文件、第三方密钥需求或用户要求，
再重新评估并在变更中单独落地；当前门禁依靠 `tests/offline_audit.rs`（新增断言 scripts/workflows
无密钥扫描并已接线 coverage/CRAP/mutants 门禁）、`tests/zh_cn_strings_audit.rs`（新增扫描
scripts/workflows 无 CJK 文案）与代码评审规则。越权/注入类边界由 SAF 路径/名称过滤、
LocalDir canonical-root symlink containment（含 dangling symlink 拒绝与 `contained_path`/`list_dir`
拆分后改动函数 CRAP ≤10）、wire/Kotlin 字面量同步测试与 Android 真机手动清单覆盖。

## 5. 发布前检查清单

- [ ] `bash scripts/check.sh` 通过（fmt、clippy `-D warnings`、全量离线测试当前静态 **526** 项（工单 13 即时预览查找替换及其评审修复 §48；工单 12 核心扩展块 §47；外部文件打开收尾见审计 §41；多目录浏览收尾见审计 §42；测试质量跟进完整收尾见审计 §37–§40；最新主题入口修复见 §35/§36；工单分支历史 444/431 与合并树定向结果见审计 §32/§33）、Android target 类型检查、Kotlin 类型检查；dev/test `wasmi` 已优化以稳定满足 Rune 250ms 数学沙箱时限，见审计 §27/§28）；严格模式或 CI 使用 `STRICT=1` / `KOTLIN_CHECK_STRICT=1`。
- [ ] `bash scripts/quality-doctor.sh` 通过（或仅 `cargo-mutants` 警告）；按输出设置 `PATH`/`LLVM_TOOLS_DIR`。
- [ ] `bash scripts/coverage.sh` 通过（24 个核心模块（23 个可执行 + `wire.rs` N/A） ≥80% 行覆盖，`wire.rs` 为文档化的 N/A；`LLVM_COV`/`LLVM_PROFDATA`/`LLVM_TOOLS_DIR` 或 `llvm-tools-preview` 可用；同时生成 `coverage-report.md`）；工单 10 修复后结果见审计 §31；工单 14 评审修复分支（431 项）结果见审计 §32（`instant` 96.17%、`blocks` 96.72%，13 模块全部 ≥80%）；工单 11 分支及评审修复合并树（444 项）结果见审计 §33；2026-12-30 Rune `0fd8df2` 升级后以 `RUST_TEST_THREADS=1` 全量复跑 451 项通过、当时 14 核心模块均达标，见审计 §34；工单 06 扩围后最新完整运行（41 套件/468 项、24 核心模块 = 23 可执行 + `wire.rs` N/A）见审计 §38。
- [ ] `bash scripts/crap-gate.sh --lcov <lcov> --base <merge-base>` 通过（改动函数 ≤10，`quality/crap-baseline.json` 无回归；本地在 `main` 上用真实分支 merge-base，CI 取 PR base SHA / push 前提交；base==HEAD 在 `STRICT=1`/`CI=1` 下直接失败；如需刷新基线须单独审查 JSON diff；工单 14 评审修复分支以 `--base 6ba59b9` 实跑 0 of 44 touched >10、0 regressed、基线未刷新，见审计 §32；工单 11 分支见审计 §33；Rune `0fd8df2` 升级分支相对 main 无源码改动、0 regressed、基线未刷新，见审计 §34）。
- [ ] 如改动复杂逻辑，手动触发 `.github/workflows/mutation.yml` 或本地运行 `scripts/mutants.sh`；≥80% killed 仅作报告指标，不阻塞 PR。
- [ ] 主题/布局改动：208 张 golden PNG（52 主题 × 4 屏）逐字节比对或说明有意更新理由（2026-12-30 Rune `0fd8df2` 升级有意刷新全部 208 张：8 张书房根文件 + 200 张上游，原因见审计 §34 与 snapshot README；工单 13 仅有意刷新 104 张 `preview`/`blocks`（52 主题 × 2 屏）：预览顶栏新增「查找」圆钮并将右侧动作组间距 8→6 以适配 360 宽，`blocks` 复用预览顶栏，其余 104 张 `library`/`edit-palette` 逐字节不变；工单 14 仅有意刷新 52 张 `blocks.png`：2 张书房根文件 + 50 张上游，因自定义块新增紧凑「源码」按钮，其余 156 张 preview/library/edit-palette（2 张书房根文件 + 50 张上游各场景）逐字节不变；工单 14 两轴评审修复未改变默认静态场景，208 张逐字节不变；工单 11 分支未改变默认静态场景，208 张逐字节不变；测试质量跟进工单 01–06 未改变默认静态场景，208 张逐字节不变（审计 §37–§40）；工单 10 历史刷新 104 张 `preview`/`blocks`：4 张书房根文件 + 100 张上游，其余 104 张 `library`/`edit-palette` 逐字节不变；工单 09 历史为新增 60 张 + 暮紫日记 2 张因静态装饰/动效更新、其余 146 张不变），`tests/snapshots/theme/README.md` 计数与 `docs/amarkdown-audit.md` §23–§40 同步。
- [ ] 主题动效改动：`tests/headless_theme_motion.rs`（13 项：原 8 项 + 17 featured 预览块/阅读/字号/双视口几何 + 33 非 featured/书房/自定义双视口静态 + 17 featured 三档强度与四保护一致 + 跟进工单 05 内联编辑跨/降回 64 KiB 与 30,000 字符阈值并撤销（经设置 UI 关闭输入暂停，自动保存前即时切换保护）+ 大文档默认保留动效回归（§45）；17 资产宿主解码在 `theme_motion_protocol.rs`，有效/无效 SVG 解码回退在 `theme_motion.rs` 单元测试）与 `tests/theme_motion_protocol.rs`（5 项：阈值/计数/截止到期与关闭保护纯状态转移/计划矩阵/17 featured 冻结清单与 17 个自绘资产字节）及 `tests/settings_protocol.rs`（默认/解析/回退/写失败保留内存/52 目录与 ID 保留）通过；Android 真机 FPS/内存/后台生命周期/减弱动效系统开关/首次同步 SVG 解码/17 主题视觉按 `docs/android-saf-manual-verification.md` §16 手工验证并标 **UNVERIFIED**，不得以 headless 结果代替真机结论。
- [ ] 文档与注释同步：README、CODING_STANDARDS、docs/qa-process、audit、wire 协议/手动清单按 CODING_STANDARDS 的文档规则核对。
- [ ] Android 真机项按 `docs/android-saf-manual-verification.md` 逐条执行并在发布记录标注结果；未执行前保持 **UNVERIFIED**，不要据本地模拟宣称已验证。
- [ ] CI 工作流（test/quality/mutation）需在 GitHub Actions 实际跑过一次；本地仅能验证 YAML 语法与命令。
- [ ] 确认没有把密钥/凭据加入仓库（当前无自动密钥扫描，人工/评审负责）。


`bash scripts/check.sh --fast` 跳过全部重型 `headless_theme*.rs` 套件（含 208 张 golden snapshot 测试）用于内循环，合并/CI 前必须运行完整 `bash scripts/check.sh`；脚本同时打印各套件与阶段耗时摘要。
