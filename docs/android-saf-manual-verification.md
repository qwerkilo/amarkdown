# Android SAF 手动验收清单（真机）

本清单记录**只能在 Android 真机上验证**的验收项。自动化测试（`cargo test --offline`）只用宿主
上的本地目录 / 脚本化 provider 覆盖应用状态、`SafProvider` 协议与 Kotlin 源码类型检查；JNI
调用、真实 SAF 权限、DocumentsProvider 行为、系统选择器、软键盘/IME、真机后台与主题切换
**必须在设备上按本清单确认**。

> **当前状态（2026-12-25，本环境）**：`adb devices` 无设备，没有可用的 `rune` CLI / `kotlinc` /
> build-tools 35，因此下列**所有真机项全部未验证（UNVERIFIED）**。本地已完成的验证见文末。

## 前置：在具备 Android 工具链的机器上构建

需要：

- 与 `Cargo.toml` 相同 rev 的 Rune 源码（提供 Kotlin 宿主与 `rune` CLI）；
- Android SDK：platform（`android-35`，或 `rune android build --compile-sdk 34` 配合已装 platform）、
  build-tools **≥ 35.0.0**（`rune-cli` 打包需要 `zipalign -P 16`，34.0.0 不支持）、NDK、JDK 17+；
- Kotlin 编译器 `kotlinc`（2.0.21，`KOTLIN_HOME/lib/kotlin-stdlib.jar` 随附）；
- Rust 目标 `rustup target add aarch64-linux-android`（按需加 `armv7-linux-androideabi`）；
- USB 调试已开、`adb devices` 可见的真机或模拟器。

```bash
rune android build --abi arm64-v8a
# 默认输出：target/android/dev.amarkdown/amarkdown-arm64-v8a.apk（以命令打印的路径为准）
adb install -r target/android/dev.amarkdown/amarkdown-arm64-v8a.apk
# 或一步安装并启动：
rune android run --abi arm64-v8a
```

准备测试文件夹（示例）：

```bash
adb push fixtures /sdcard/Download/我的笔记
```

应用包名 `dev.amarkdown`，启动 Activity `dev.amarkdown.MainActivity`（`RuneActivity` 子类）。
`AndroidManifest.xml` **不申请**任何存储权限，也不申请网络权限：文件夹访问完全通过 SAF 授权。

## 验收项

逐项勾选并记录设备型号 / Android 版本 / 日期。**未勾选项视为未验证。**

### 1. 安装并启动，首次进入引导（UNVERIFIED）

- [ ] APK 安装成功，桌面图标「AMarkdown」可启动，不崩溃。
- [ ] 首次启动（尚未授权文件夹）显示引导：标题「选择「我的笔记」文件夹」、说明文字，以及主按钮
       「选择文件夹」（key `pick-folder`）；不显示空文件库。
- [ ] 应用启动始终进入文件库（或首次引导），不会因宿主环境变量直接跳进预览。
- [ ] 返回手势 / 切后台再回来不会卡死或白屏。

### 2. SAF 文件夹选择与授权（UNVERIFIED）

- [ ] 点「选择文件夹」弹出系统 DocumentsUI 的文件夹选择器（`ACTION_OPEN_DOCUMENT_TREE`）。
- [ ] 在系统选择器里按返回取消：应用仍停在引导页，不崩溃，不误进入空文件库，无错误横幅。
- [ ] 选择一个包含 `.md` 文件的文件夹（如 `Download/我的笔记`）并允许访问：
  - 返回应用后自动进入「我的笔记」文件库；
  - 列出该文件夹的真实内容（含中文文件名、子文件夹分组，如 `欢迎.md`、`旅行/周末.md`）。
- [ ] 若系统/Provider 拒绝持久化读写授权（`takePersistableUriPermission` 抛
      `SecurityException`）或选择器无法启动：引导页出现非阻断错误条
      （「系统未授予文件夹读写授权，请重新选择文件夹。」/「无法打开文件夹选择器，请稍后重试。」），
      不白屏，可再次点按钮重试。
- [ ] 在系统选择器之外无法读到的文件夹（例如刚选完立刻在「文件」应用里移走/删除）会进入第 5 项提示。

### 3. 授权持久化（UNVERIFIED）

- [ ] 从最近任务划掉应用后重新启动：**直接进入文件库**，不显示引导、不再次弹选择器。
- [ ] `adb shell am force-stop dev.amarkdown` 后重新启动：同样直接进入文件库。
- [ ] 重启设备后启动：同样直接进入文件库。
- [ ] （可选）查看已保存的树 URI：
      `adb shell run-as dev.amarkdown cat shared_prefs/amarkdown.xml` 应包含 `tree_uri`。

### 4. 读取真实文件（列目录 + 读取字节）（UNVERIFIED）

- [ ] 文件库卡片数量 / 名称 / 大小 / 修改时间与设备上文件夹实际内容一致。
- [ ] 点开任意 `.md` 卡片进入预览，标题与正文与磁盘上的真实文件一致（中文内容正常）。
- [ ] 点开子文件夹里的笔记，内容同样正确；预览元信息行显示真实分组名（子文件夹名或「根目录」）、
      路径/大小与自动保存状态。
- [ ] 含 0 字节文件、损坏 UTF-8 文件、超长文件名时不崩溃：前者空预览，损坏文件给出「无法读取」
      提示并留在文件库。
- [ ] 超过 32 MiB 读取上限的文件不崩溃、不 OOM：提示无法读取（`too_large`），文件库仍可用。
- [ ] 返回回到文件库，当前文件卡片带勾选标记，卡片元信息含「已自动保存」；滚动位置保持。

### 5. 授权失效 / 文件夹不可达（UNVERIFIED）

- [ ] 在文件库或预览/编辑状态下，到系统「文件」应用把已选文件夹改名、移走或删除（或移除可移动
      存储），再切回 AMarkdown（恢复前台/焦点）：立即切换到失效提示「无法访问「我的笔记」文件夹」+
      说明文字 + 按钮「重新选择文件夹」（key `pick-folder`，role `alert`），不显示旧列表。
      （授权同步发生在生命周期恢复/焦点/可见性、选择器返回及权限/读写错误时，不是定时轮询。）
- [ ] 在上述失效状态下彻底杀掉应用再启动：直接显示失效提示（而非首次引导）。
- [ ] 点「重新选择文件夹」→ 系统选择器 → 取消：仍停在失效提示，不崩溃。
- [ ] 点「重新选择文件夹」→ 选择有效文件夹：回到文件库并列出新文件夹内容；预览可读。
- [ ] 在预览页或编辑页时发生授权失效：恢复前台同样进入失效提示；重新选择后回到文件库，内存中
      未保存文档不导致崩溃。

### 6. SAF 桥写入并读回（JNI 写字节）（UNVERIFIED）

> 写路径是**尽力而为的不截断替换**：在同父目录 `createDocument` 临时文档，写入并
> `flush` + `fd.sync`，把原文件重命名为隐藏备份，再把临时文档重命名为原名，最后删除备份；
> 任一步失败会尽量恢复备份/清理临时文件，**从不用 `"wt"` 直接截断目标文件**。若 Provider
> 不支持 `createDocument`/`renameDocument`/`deleteDocument`，写入返回「不可写」且原文件保持
> 不变。SAF 没有原子覆盖原语，重命名交换的短暂窗口与部分 Provider 的清理行为需真机确认。

- [ ] 打开一篇真实笔记 → 进入编辑态 → 修改内容 → 等状态显示「已自动保存」→ 返回文件库 → 重新
      打开该笔记：预览显示修改后的内容（Rust 经 JNI `writeFile` 写入后 `readFile` 读回一致）。
- [ ] 用 `adb pull /sdcard/Download/我的笔记/<文件>.md` 或在设备文件管理器/其它编辑器中打开
      原文件，确认磁盘内容与编辑后的内容逐字节一致。
- [ ] 写入仅替换已有文件；不存在的文件返回「不存在」错误并显示「保存失败」，不静默新建/复活
      （新建、重命名、删除走独立的 `createFile` / `createDir` / `rename` / `delete`，见第 9 节）。
- [ ] 写入失败（例如移除存储、撤销权限或 Provider 拒绝写入/重命名）显示「保存失败」且内存内容
      保留；恢复可写后点「重试」成功写回。失败后点返回/切换另一篇笔记会被阻止在当前文档，不丢内存内容。
- [ ] 在删除/移走当前打开的 `.md` 后继续编辑：自动保存失败（「保存失败」），不会在磁盘上静默重建该文件。
- [ ] 在 `Download/我的笔记` 中写入后没有可见的 `.amarkdown-tmp-*` / `.amarkdown-bak-*` 残留；
      如果 Provider 不支持重命名/创建，记录其行为（应显示保存失败而非截断原文件）。
- [ ] 记录实际 Provider（DocumentsUI / 厂商文件管理器）的 `createDocument`、`renameDocument`、
      `deleteDocument`、`openFileDescriptor` + `fd.sync` 支持情况。

### 7. 自动保存、退后台、软键盘/IME 与系统主题（UNVERIFIED）

- [ ] 编辑后约 0.6 秒状态从「保存中…」变「已自动保存」，磁盘内容更新；连续快速输入只保留最终
      内容。
- [ ] 输入后立刻切到其它应用/按 Home 退后台：在后台期间（或返回后）立即 flush 写回；从最近任务
      杀掉后重新打开，最后一次修改仍在。
- [ ] 预览 ↔ 编辑切换不丢未保存改动；斜杠面板打开时切后台再回来不崩溃。
- [ ] 软键盘弹出时编辑页 `TextArea` 可滚动、焦点正确、回车换行、光标可见；输入法候选/组合输入
      （中文 IME）不吞字、不重复插入、不误触发 `/` 面板（组合输入中的 `/` 不打开面板）。
- [ ] 系统返回手势/返回键：预览/编辑返回文件库（保存失败时被阻止并留在当前文档，显示「保存失败」+「重试」），
      文件库再按返回按系统行为退出应用，不崩溃。
- [ ] 系统切换深色/浅色模式（快捷设置或系统设置）：库、预览、编辑、斜杠面板、代码块、胶囊标签页、
      折叠卡片、图片边界与状态文字全部随 `uiMode` 更新，当前文档/编辑内容/标签选择/折叠展开状态保留。
- [ ] 旋转屏幕 / 分屏不会丢失当前状态（`RuneActivity` 保留运行时；`MainActivity` 在 `onDestroy`
      解绑、新实例 `onCreate` 在 `super.onCreate` 前重新绑定 `SafBridge`/`ImageBridge`）。
- [ ] 厂商/OEM 文件管理器作为 DocumentsProvider 时缺少 `COLUMN_SIZE` / `COLUMN_LAST_MODIFIED`
      或其它可选列：列表仍可用（缺失大小按 0、修改时间显示为空，不崩、不整体 unreadable）。
- [ ] 大文件库滚动与从后台返回的响应：无 250ms 定时 SAF 查询导致的卡顿/ANR；返回前台同步文件夹
      状态时只做必要的可达性检查（可达性缓存于前台生命周期内，错误/重新选择后失效）。

### 8. 图片嵌入（相册选择 / 粘贴）（UNVERIFIED）

> **全部未验证**：本机没有 Android 设备，也没有可运行的系统相册 / Photo Picker；headless
> 测试（`tests/headless_image_embed.rs`）只用宿主固定本地图片替身覆盖同一接缝与重编码管道。
> 真机请逐项执行并记录设备型号 / Android 版本 / OEM 表现。

- [ ] 编辑态点 `/` 圆钮打开斜杠面板：第 4 项是「嵌入图片」，带着色图标方块、名称和右侧等宽
      `image` 提示，仍无搜索框。
- [ ] 点「嵌入图片」打开系统图片选择器（Android 13+ 优先 `ACTION_PICK_IMAGES`，不可用或旧版本
      回退 `ACTION_OPEN_DOCUMENT` + `image/*`）；`MainActivity.onActivityResult` 能收到
      `REQUEST_PICK_IMAGE = 0x5241`，Rune 自身 requestCode（0x5255..0x5267）仍正常转发。
- [ ] 选择器成功返回后字节在**后台线程**读取（UI 不卡顿），Rust 解码/重编码也在工作线程，结果经
      轮询插入；大图编码期间界面仍可响应（记录耗时）。
- [ ] 在系统选择器按返回取消：面板关闭并回到编辑态；文档内容、磁盘文件与「已自动保存」状态
      都不变；不出现错误提示；可以继续输入。
- [ ] 从相册选一张普通 PNG/JPEG/WebP：返回后在当前光标处插入
      `![<原文件名或 图片>](data:image/jpeg;base64,...)`；alt 非空且不含 `]` / 换行；面板关闭、
      保持编辑态并聚焦编辑器，光标停在插入片段之后；状态先「保存中…」再「已自动保存」。
- [ ] `adb pull` 该 `.md` 文件：里面只有 data URL，不引用外部文件；在应用内切到预览，图片直接
      显示为满内容宽、20px 圆角、1px 主题边线的图片而不是 alt 占位（只有损坏/缺失 data URL 才退回
      `MissingImage` 占位）。
- [ ] 选一张大于 2,000,000 字节的大图（高像素照片 / 大 PNG）：插入的 data URL base64 解码后的
      JPEG 字节数 ≤ 2,000,000；记录重编码耗时，以及编辑页软键盘输入 / 滚动是否流畅（大 base64
      单行源码可能较慢，需真机实测）。
- [ ] 选损坏或不支持的图片（例如把文本文件改名为 `.png` 后从选择器打开）：编辑页出现非阻断
      提示「无法嵌入图片：文件已损坏或格式不受支持。」，文档内容、磁盘文件与保存状态均不变，
      仍可继续编辑并自动保存。
- [ ] 选一个超过 32 MiB 相册输入上限的文件：不 OOM/不读入内存，显示「无法嵌入图片：图片过大，
      无法压缩到上限以内。」（与选择器启动失败/读取失败文案不同）。
- [ ] 模拟相册 URI 读取失败：显示「无法读取所选图片文件。」（非「无法打开系统相册选择器」），
      文档与保存状态不变。
- [ ] 在其它应用复制一张图片（相册 / 浏览器 / 聊天截图），回到编辑态长按粘贴：经同一管道嵌入
      `![图片](data:image/jpeg;base64,...)`（依赖 Rune 的 Android `ClipboardManager` 把图片
      URI 读成 PNG 后交给 `on_input_paste`）；失败时同样只显示非阻断提示。
- [ ] 普通文字 / 多行文本粘贴仍按纯文本路径插入，不被图片钩子吞掉或改写。
- [ ] 输入法 `commitContent` 图片粘贴（若输入法提供）走同一 `on_input_paste` 入口；GIF/WebP
      由 Rune 解码后再重编码为 JPEG。
- [ ] 已有待落盘的图片编辑时切后台 / 退出，沿用自动保存 flush 立即写回。

### 9. P3 文件管理（新建/重命名/删除、嵌套文件夹树、库内搜索）（UNVERIFIED）

> **全部未验证**：本机没有 Android 设备；以下流程的宿主验收由 `tests/headless_library_tree.rs`、
> `tests/headless_library_search.rs`、`tests/headless_library_actions.rs` 与 `tests/saf_protocol.rs`
> 覆盖，Kotlin 侧仅类型检查。真实 SAF `createDocument` / `renameDocument` / `deleteDocument`
> 在不同 DocumentsProvider 上的行为需逐项记录。

- [ ] 文件库顶栏右侧为主色圆钮「新建」（不再是旧的「更多」）；点开菜单含「新建笔记」「新建文件夹」，
      点空白遮罩/Esc/「取消」关闭并把焦点还给「新建」。
- [ ] 顶栏「新建笔记」表单默认 `未命名笔记`（已有则 `未命名笔记 2`…），自动聚焦输入框；确认后
      文件系统/SAF 中出现 0 字节的 `.md`（输入不含 `.md` 自动补全，输入 `.MD` 不重复追加），应用进入
      编辑页并聚焦源码编辑器，输入后自动保存字节正确。
- [ ] 顶栏「新建文件夹」默认 `新建文件夹`（已有则 `新建文件夹 2`…）；确认后留在文件库并显示新文件夹行。
- [ ] 文件夹行尾 `⋯`（无障碍名「操作：{name}」）菜单含「在此新建笔记」「在此新建文件夹」「重命名」
      「删除」；创建后父文件夹展开且新条目可见。根目录组行只有在此新建两项；若真实文件夹也名为
      `根目录`，文件夹行标题/操作名带路径限定（`根目录（文件夹）` / `操作：根目录（文件夹）`），
      根目录组保持 `根目录` / `操作：根目录`，两者菜单分别作用于根与真实文件夹。
- [ ] 笔记本/文件夹重命名预填完整当前名称（笔记含 `.md`），保存后磁盘路径更新、树与当前搜索刷新，
      不覆盖同名目标（笔记冲突显示行内 `同名文件已存在`，文件夹冲突显示 `同名文件夹已存在` 并
      保持对话框打开；`Straße.md` 与 `STRASSE.md` 按 Unicode 折叠视为同名冲突，
      provider `AlreadyExists` 仍是权威判定）。
- [ ] 名称校验：空白 trim 后为空 → `名称不能为空`；含 `/`、`\`、`.`、`..`、前导 `.` 或控制字符 →
      `名称无效`；错误时对话框保持打开、磁盘无任何写入。
- [ ] 删除确认框标题 `删除笔记` / `删除文件夹`，正文指名目标并警告不可撤销（文件夹明确说明全部内容
      递归删除）；「取消」/Esc/遮罩不删除；确认后文件夹及其全部子文件夹/笔记从设备删除。
- [ ] 只读/撤销权限/ Provider 拒绝时创建、重命名、删除均失败：行内显示对应 `FileError` 原因、对话框
      保持打开、树与磁盘不变；权限丢失时同页切回失效 gate。
- [ ] 当前打开文档同步：重命名当前笔记或祖先文件夹后，返回/预览元信息显示新路径，当前标记跟随；
      删除当前笔记或祖先文件夹清除当前会话与大纲/统计/查找/图片/阅读状态，当前标记消失；无关改动不动当前文档。
- [ ] 嵌套文件夹树：顶级文件夹默认展开、更深层点击展开时才懒加载；文件夹直接计数 `N 个文件` 正确；
      空文件夹显示「这个文件夹还没有笔记」；有子文件夹但无直接笔记不显示空提示；读取失败显示行内错误
      与「重试」；隐藏条目与非 `.md` 跳过；根目录组始终在最后；大嵌套目录滚动仍顺畅且元素树有界。
- [ ] 库内搜索：路径行下方搜索框占位/标签「搜索笔记」，输入即时筛选文件名或含 `/` 相对路径（Unicode
      全文大小写折叠，中文精确），非空时显示「清除搜索」按钮；无匹配显示「没有匹配的笔记」；结果按相对
      路径排序、卡片含相对文件夹路径元信息、显示 `N 个匹配`；搜索会递归加载尚未展开的文件夹；空/空白查询
      或清除后恢复原展开状态；查询与结果在打开笔记再返回后保留；授权变更/撤销后清空。
- [ ] 软键盘弹出时（390×844 与 360×640）搜索栏、清除钮、状态行与对话框/按钮位于键盘上方不被裁剪
      （headless 已覆盖该几何；真机仍需确认系统 IME inset 是否与宿主上报一致）；菜单/表单/删除确认
      对话框可由键盘 Return 确认、Esc/遮罩取消并归还焦点；明暗主题颜色与对比度符合书房色板。
- [ ] SAF 新方法真机行为：`createDocument` 对 `text/markdown` 与 `MIME_TYPE_DIR` 的支持、同名预检
      `already_exists`、同父目录 `renameDocument`（跨父目录由 Kotlin 返回 `invalid_name`，应用不发起移动）、
      目录递归 `deleteDocument`（遇子项失败时如实返回错误；已删除的子项不会回滚，因为 SAF 删除非事务性），
      以及新建失败后临时/半成品文档清理、Provider 自动改名（如 `name (1)`）时清理新文档/尝试恢复旧名并
      返回 `already_exists`（清理本身是尽力而为）、前台/错误/列目录/变更时缓存失效后的路径解析。
- [ ] 在其它应用/系统文件管理器修改文件夹（改名/移走/新建同名文件/删除缓存中已有文件）后回到应用：
      返回前台清除可达性与 doc-id 缓存，重试/刷新得到真实结果，不把已删除路径误报为 `already_exists`，
      不覆盖外部文件，树与搜索反映磁盘现状。

## 本机已完成的验证（2026-12-25 合并后复验，非真机）

- `cargo test --offline`：**255 个测试**全部通过（与 `docs/amarkdown-audit.md` 一致；含新增
  `tests/files_provider.rs` 8 项、`src/files.rs` 4 项单元测试、`tests/session_protocol.rs::close_*` 及
  P3 headless 搜索/操作/键盘布局扩展）。
- `cargo fmt --check`、`cargo clippy --offline --all-targets -- -D warnings`：通过。
- `cargo check --target aarch64-linux-android --offline`：通过（`src/android.rs` 新增
  `createFile` / `createDir` / `rename` / `delete` JNI 绑定在 Android 目标下类型检查通过）。
- Kotlin：用 Gradle 发行版自带的 `kotlin-compiler-embeddable-2.0.21.jar` 对 Rune 宿主 Kotlin
  源码 + `android/src/dev/amarkdown/{MainActivity,SafBridge,ImageBridge,Wire}.kt` 针对
  `platforms/android-34/android.jar` 编译通过（`K2JVMCompiler` 退出码 0）。
- Android 真机安装/启动/SAF/JNI/相册/IME/返回手势/系统主题切换/新建重命名删除与递归删除：**全部未验证**（无设备）。
- 已知未完成构建项：
  - `adb devices` 为空，无真机或模拟器；
  - `rune` CLI 未安装（离线构建受未缓存依赖限制）；build-tools 只有 34.0.0；SDK 仅
    `android-34`；NDK 27 为 linux-x86_64 预编译、未接入可用链接器；因此**没有产出 APK**。
