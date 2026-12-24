# Android SAF 手动验收清单（真机）

Ticket 03（Android 外壳与 SAF 桥）中，**只能在 Android 真机上验证**的验收项记录在这里。
自动化测试（`cargo test --offline`）只用宿主上的本地目录 / 脚本化 provider 覆盖应用状态与
`SafProvider` 协议；JNI 调用、真实 SAF 权限与 DocumentsProvider 行为必须在设备上按本清单确认。

> **当前状态（2026-12-24）**：本机 `adb devices` 无设备，且没有可用的 `rune` CLI / `kotlinc` /
> build-tools 35，因此下列真机项**全部未验证**。本地已验证的部分见文末「本机已完成的验证」。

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

逐项勾选并记录设备型号 / Android 版本 / 日期。

### 1. 安装并启动，首次进入引导

- [ ] APK 安装成功，桌面图标「AMarkdown」可启动，不崩溃。
- [ ] 首次启动（尚未授权文件夹）显示引导：标题「选择「我的笔记」文件夹」、说明文字，以及主按钮
      「选择文件夹」（key `pick-folder`）；不显示空文件库。
- [ ] 返回键 / 切后台再回来不会卡死或白屏。

### 2. SAF 文件夹选择与授权

- [ ] 点「选择文件夹」弹出系统 DocumentsUI 的文件夹选择器（`ACTION_OPEN_DOCUMENT_TREE`）。
- [ ] 在系统选择器里按返回取消：应用仍停在引导页，不崩溃，不误进入空文件库。
- [ ] 选择一个包含 `.md` 文件的文件夹（如 `Download/我的笔记`）并允许访问：
  - 返回应用后自动进入「我的笔记」文件库；
  - 列出该文件夹的真实内容（含中文文件名、子文件夹分组，如 `欢迎.md`、`旅行/周末.md`）。
- [ ] 在系统选择器之外无法读到的文件夹（例如刚选完立刻在「文件」应用里移走/删除）会进入第 5 项提示。

### 3. 授权持久化

- [ ] 从最近任务划掉应用后重新启动：**直接进入文件库**，不显示引导、不再次弹选择器。
- [ ] `adb shell am force-stop dev.amarkdown` 后重新启动：同样直接进入文件库。
- [ ] 重启设备后启动：同样直接进入文件库。
- [ ] （可选）查看已保存的树 URI：
      `adb shell run-as dev.amarkdown cat shared_prefs/amarkdown.xml` 应包含 `tree_uri`。

### 4. 读取真实文件（列目录 + 读取字节）

- [ ] 文件库卡片数量 / 名称 / 大小 / 修改时间与设备上文件夹实际内容一致。
- [ ] 点开任意 `.md` 卡片进入预览，标题与正文与磁盘上的真实文件一致（中文内容正常）。
- [ ] 点开子文件夹里的笔记，内容同样正确。
- [ ] 含 0 字节文件、损坏 UTF-8 文件、超长文件名时不崩溃：前者空预览，损坏文件给出「无法读取」
      提示并留在文件库。
- [ ] 返回回到文件库，当前文件卡片带勾选标记；滚动位置保持。

### 5. 授权失效 / 文件夹不可达

- [ ] 在文件库状态下，到系统「文件」应用把已选文件夹改名、移走或删除（或移除可移动存储），
      再切回 AMarkdown：约 0.25s 内切换到失效提示「无法访问「我的笔记」文件夹」+ 说明文字 +
      按钮「重新选择文件夹」（key `pick-folder`，role `alert`），不显示旧列表。
- [ ] 在上述失效状态下彻底杀掉应用再启动：直接显示失效提示（而非首次引导）。
- [ ] 点「重新选择文件夹」→ 系统选择器 → 取消：仍停在失效提示，不崩溃。
- [ ] 点「重新选择文件夹」→ 选择有效文件夹：回到文件库并列出新文件夹内容；预览可读。
- [ ] 在预览页时发生授权失效：切回应用同样进入失效提示；重新选择后回到文件库。

### 6. SAF 桥写入并读回（JNI 写字节）

> Ticket 03 尚未提供编辑 UI（自动保存属于 Ticket 04）。在 04 合并前，写路径只能靠协议测试或临时
> 调试调用验证；**合并 Ticket 04 后请在真机按下面步骤补做**。

- [ ] 打开一篇真实笔记 → 进入编辑态 → 修改内容 → 等状态显示「已自动保存」→ 返回文件库 → 重新
      打开该笔记：预览显示修改后的内容（Rust 经 JNI `writeFile` 写入后 `readFile` 读回一致）。
- [ ] 用 `adb pull /sdcard/Download/我的笔记/<文件>.md` 或在设备文件管理器/其它编辑器中打开
      原文件，确认磁盘内容与编辑后的内容逐字节一致。
- [ ] 写入仅替换已有文件；不存在的文件返回「不存在」错误，不静默新建（v1 范围不含新建/重命名/删除）。
- [ ] 写入失败（例如把文件夹设为只读或移除存储后保存）显示「保存失败」且内存内容保留（依赖 04）。

### 7. 其他

- [ ] 旋转屏幕 / 切换深色模式 / 分屏不会丢失当前状态（`RuneActivity` 保留运行时；`MainActivity`
      在 `onDestroy` 解绑、新实例 `onCreate` 在 `super.onCreate` 前重新绑定 `SafBridge`）。
- [ ] 家具 / OEM 文件管理器作为 DocumentsProvider 时的兼容性（部分 provider 可能不返回
      `COLUMN_SIZE` / `COLUMN_LAST_MODIFIED` 或对 `openOutputStream(..., "wt")` 行为不同）：记录
      实际表现。

## 本机已完成的验证（2026-12-24，非真机）

- `cargo test --offline`：全部通过（20 个既有 headless 测试 + 4 个 ticket 03 headless 引导/
  失效/重选/读取测试 + 6 个 `SafProvider` 协议测试）。
- `cargo check --target aarch64-linux-android --offline`：通过（`src/android.rs` 的 JNI 代码在
  Android 目标下类型检查通过）。
- `cargo build --target aarch64-linux-android --lib --offline`（NDK 27 clang 作为 linker）：所有
  crate 与 `amarkdown` 的 Android 编译通过，**链接失败**：NDK 的 linux-x86_64 `clang` 在本机
  aarch64 上无法直接执行（`aarch64-linux-android26-clang: … clang: cannot execute: required file
  not found`，未接入 box64），因此没有产出 `libamarkdown.so`。
- Kotlin：用 Gradle 发行版自带的 `kotlin-compiler-embeddable-2.0.21.jar` 对 Rune 宿主 Kotlin
  源码 + `android/src/dev/amarkdown/{MainActivity,SafBridge}.kt` 针对 `platforms/android-34/android.jar`
  编译通过（`K2JVMCompiler` 退出码 0）。
- **未完成 / 失败项**：
  - `adb devices` 为空，无真机或模拟器，无法安装、启动或做任何 SAF/JNI 真机验证；
  - `rune` CLI 未安装；从 `/mnt/sdcard/Download/rune-src` 离线构建 `rune-cli` 失败（工作区依赖
    `psychoscript` 未缓存，且其 `rust-toolchain.toml` 要求额外组件/`wasm32-unknown-unknown`）；
  - `kotlinc` 未安装（仅用 Gradle 内嵌编译器做语法/API 校验，未产出 Kotlin 产物供打包）；
  - build-tools 只有 34.0.0，`zipalign` 不支持 `rune-cli` 要求的 `-P 16`；
  - SDK platform 只有 `android-34`；NDK 27 为 linux-x86_64 预编译、在本机靠 box64 运行，未验证链接。
  - 因此**没有产出 APK**；以上真机项留待具备完整工具链 + Android 设备的机器执行。
