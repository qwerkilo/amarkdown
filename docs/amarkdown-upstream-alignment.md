# 对照上游 AutumnMark 的功能对齐计划

上游参考：[Autumn-one/autumnmark](https://github.com/Autumn-one/autumnmark)（Electron/TypeScript 桌面 Markdown 编辑器，MarkText 衍生）。AMarkdown 只做 Android + Rune 原生可实现的高价值子集，保持离线、无新网络权限与书房视觉。

## 原则与非目标

- 采用上游规范语法，使上游 Markdown 文件在 AMarkdown 中正确渲染，AMarkdown 生成的文件在上游及其它 Markdown 编辑器中可读（comments 隐藏、正文保留）。
- 不做 / 延后：实时 WYSIWYG、Excalidraw、AI 侧栏、云上传器、视频、动画/鼠标手势主题、自定义 CSS 工坊、多窗口、拼写检查。
- 图片保持单文件 JPEG data URL 主路径；延后拖拽缩放、相对路径/local-asset 转换、`am3:` 紧凑格式、视频、上传器与 Excalidraw。

## 优先级路线（逐项推进）

- **P0 扩展语法兼容**：上游 `tabs`、`fold`、增强代码块，启用 Rune 原生 math。
- **P1 阅读与导航**：文档大纲/TOC、查找替换、文档统计（字数/字符）。
- **P2 写作工具**：选择格式工具栏、扩展 slash/快捷插入、阅读/专注模式（可控时）。
- **P3 文件管理**：新建/重命名/删除笔记、嵌套文件夹树/库内搜索。
- **P4 设置与分享**：外观模式（跟随系统/浅/深）、字体/换行设置、复制/分享 Markdown；导出延后。

## P0 规范（已确认）

### Tabs

- `<!-- tabs -->` / `<!-- /tabs -->` 独占行（允许行首尾空白，区分大小写）。
- 组内任意级别 ATX 标题，文本以 `| ` 或 `|\t`（及转义 `\| `）开头即开始新 tab；标题级别不决定边界。代码围栏、引用、列表中的标题不切分；不带 `|` 的标题留在当前 tab 正文；第一个 tab 标题前的内容作为 preamble 显示在标签栏上方。
- 嵌套完整 tabs 组在 P0 不递归交互：外层跳过嵌套区域，嵌套内容按普通 Markdown 在当前 tab 内降级显示。
- 未闭合或无 tab 标题的组整体回退普通 Markdown。预览标签只负责切换（只读）。

### Fold

- `<!-- fold -->`（默认收起）或 `<!-- fold open -->`（默认展开）开始，`<!-- /fold -->` 结束。
- 正文开头（跳过空行）必须是 ATX 标题或独立粗体段落（`**…**` / `__…__`）作为摘要，展示时剥离 `#`/粗体标记，其余内容为 Markdown 正文。
- 点击标题切换展开；用户切换覆盖默认态并随 BlockView 保存/清理。未闭合、摘要缺失/不在开头、标记不独占行的组整体回退普通 Markdown。

### 增强代码块

- 开围栏 `lang` 后接任意顺序、各至多一次的 `title="…"`、`{行号列表}`、`max-lines=N|none`；三类可独立使用、至少一个才算增强块。
- 行号支持单行与闭区间 `a-b`（1-based、含空行、逗号组合、去重、越界忽略）；非法/倒序/零/重复/未知 token 回退普通围栏代码块。
- 仅 `lang` 仍走 Rune 内置 Markdown。`max-lines=N` 且内容超限时按 N 行高度裁剪并显示「展开/收起」切换（每块展开状态存入 BlockView，随形态变化清理）；`max-lines=none` 始终完整显示；P0 不做拖拽调整高度与全局 compact 模式。

### Math

- 为 `rune-kit` 启用 `math` feature，采用 Rune 原生规则：`$…$`、`$$…$$`、`\(...\)`、`\[...\]` 与 Rune 支持的 `math`/`latex` 围栏；预览渲染，源码页保持原文；P0 不加开关。

### 验证与文档

- fixtures 与对应 headless 测试迁移到上游语法；旧 ```` ```tabs ````/```` ```fold ```` 作为普通围栏代码块降级。
- 保持唯一 headless app seam；主题 golden PNG 尽量不变，仅当 fixture 进入快照且变化有意时重新生成并说明。
- 同步更新 `docs/amarkdown-design.md`、`.scratch/amarkdown/spec.md`、`README.md`。不写 ADR。
