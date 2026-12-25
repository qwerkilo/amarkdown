# 主题快照回归基线（TICKET 10）

`tests/headless_theme.rs::theme_snapshot_baselines_match_png_and_tree` 用真实 headless CLI
（`amarkdown --snap … --tree … --theme light|dark --scale 1`）渲染下列基线，逐字节比对
PNG，并同时断言元素树颜色与渲染 PNG 的对比度审计。

| 基线 | 场景 | 视口 |
|---|---|---|
| `light-library.png` / `dark-library.png` | 文件库（固定 mtime 的 fixtures 副本） | 390×844 |
| `light-preview.png` / `dark-preview.png` | `fixtures/preview.md` 完整预览（标题、列表、引用、链接、表格、代码、diff、mermaid、图片/缺失图、分类/字数/状态元信息行、返回/大纲顶栏） | 390×1420 |
| `light-edit-palette.png` / `dark-edit-palette.png` | 编辑页（返回/文档信息/查找/大纲顶栏）+ 斜杠命令面板打开 | 390×844 |
| `light-blocks.png` / `dark-blocks.png` | 内容标签、折叠块、增强代码块、行内代码与引用（含预览元信息/大纲顶栏） | 390×700 |

## 如何重新生成基线

只有在**有意的视觉改动**后才重新生成；请在 CI 相同的 Linux + 字体环境下运行（工具链
`rust-toolchain.toml` 钉住的 1.99.1；`/mnt/sdcard` 为 noexec，target 放 `/tmp`）。在仓库
根目录执行（不依赖旧 worktree 路径）：

```sh
CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target \
  AMARKDOWN_REGEN_SNAPSHOTS=1 \
  cargo test --offline --test headless_theme theme_snapshot_baselines_match_png_and_tree
```

再不带 `AMARKDOWN_REGEN_SNAPSHOTS` 跑一次确认基线可复现：

```sh
CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target \
  cargo test --offline --test headless_theme
```

## 确定性

- 渲染使用 Rune headless CPU 光栅器、固定虚拟时钟、`--scale 1`；重复运行 PNG 字节一致。
- 文件库快照使用 fixtures 的临时副本，并把每个文件的 mtime 固定为 `2026-01-15 00:00 UTC`
  （`1768435200`），避免 checkout 时间改变卡片上的日期。
- 其他场景界面不显示文件日期/时间。

## 自动审计（同一测试内）

- 元素树内所有非透明 `fill` / `color` / `borderColor` 必须是当前主题的 书房 色板 token。
- 渲染后的 PNG 与树联合审计：每个可见文字元素按其 rect 内主导背景像素计算声明的 WCAG
  对比度（正文/链接/代码等 ≥ 4.5，次要文字与大字 ≥ 3.0；色板/代码 token 另由
  `contrast_audit_meets_documented_thresholds_in_both_themes` 审计，syntax 颜色对两个代码
  底色均 ≥ 4.5）；字形像素相对背景最高对比度 ≥ 3.0；每个边框相对其描边表面 ≥ 1.2。
- 当前 8 张基线共审计 198 个文字区域（27+37+15+20 每主题 ×2）、64 个边框区域（12+8+5+7 每主题 ×2），全部通过
  （已覆盖新增的预览元信息行/状态与图片边框；P0 上游语法迁移后 library 基线因 fixture 体积/新增
  `code-block-max-lines.md` 卡片、blocks 基线因 `blocks.md` 文档字节数变化而有意重新生成，其余
  4 张基线保持逐字节不变）。
- P1 阅读与导航落地后有意重新生成 6 张基线（`light/dark-preview`、`light/dark-edit-palette`、
  `light/dark-blocks`）：预览/块场景元信息行追加 ` · N 字`、顶栏按钮由「更多」改为「大纲」，
  编辑+斜杠场景顶栏改为「查找」「大纲」；`light/dark-library` 两张基线保持逐字节不变。
  重新生成后审计计数不变（仍为 198 文字 / 64 边框区域）。

- P1 评审修复（大纲/TOC 嵌套与稳定锚点、查找面板布局与 Rune kit `Fold`、统计/无障碍测试改为可观察断言）未改变任何视觉样式，8 张基线保持与 `aaed3a8` 逐字节一致，无需重新生成。
