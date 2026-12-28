# 09: 其余 16 套 featured 主题原生轻量动效与素材

**What to build:** 将剩余 16 套 featured 主题（除工单 08 已接入的 1 套）的 **原生轻量范围**动效接入同一运行时：每套提供 Gentle 标题装饰与有界 Full 文档边缘粒子（小型自绘/许可 SVG 装饰与程序化循环；不承诺上游 CSS mask/clip-path/offset-path/SVG dash/canvas 像素级还原），冻结并记录 17 套 featured 主题清单，逐主题记录近似/未实现效果与素材归属/许可；非 featured 上游主题、其余 23 套插画/动漫封面主题、书房与自定义主题保持静态。

**Blocked by:** 8: 主题动效运行时与控制（先接入 1 套 featured 主题）

**Status:** ready-for-agent

- [ ] 17 套上游 featured 主题清单冻结并全部具备确认的原生轻量动效（Gentle 标题装饰 + 有界 Full 边缘粒子）与静态降级路径；清单外 23 套插画/动漫封面主题不纳入
- [ ] 17 套主题的装饰素材以小型自绘/许可资产归档，记录归属/许可/近似/未实现项与体积影响；不新增网络权限或依赖
- [ ] 三档强度与 reduced-motion/输入暂停 1.5 秒恢复/后台暂停/大文件禁用保护在全部 featured 主题上一致生效
- [ ] 非 featured 主题、书房、其余 23 套主题与自定义主题保持静态；源码编辑器、设置/主题选择器、缩略图/静态展示保持静态
- [ ] 全部 featured 主题在浅/深类别、可变文档字号下视觉可读且无越界/裁剪；性能预算不因新增主题回退
- [ ] 单一 headless 接缝验收 featured 主题列表、切换、设置/回退与静态降级；真机性能/视觉列手动清单并标 UNVERIFIED；同步 README/设计/上游对齐/审计

## Comments

- 2026-12-28（范围确认）：用户明确选择「补齐 15 套主题并全部接入动效（推荐）」——从固定上游提交
  `ec9524d7129e63b2e72bd43de3f031aa2a4ce85e` 补齐 15 套 featured 主题色板（7 浅 + 8 深），内置目录
  扩为 52 preset（50 上游 [18 浅 + 32 深] + 书房浅/深），全部 17 套 featured 主题接入同一原生轻量
  Rune 动效运行时（17 个自绘 SVG 装饰合计 29,916 字节），golden PNG 由 148 扩为 208 张（新增 60 张 +
  暮紫日记 preview/blocks 2 张有意刷新 + 其余 146 张不变）。实现、测试、文档与验证详见当前分支提交、
  `docs/amarkdown-audit.md` §30 与 `docs/research/{upstream-theme-palettes,theme-motion-prototype}.md`。
  状态暂保持 `ready-for-agent`，待评审后按约定关闭；真机 52 主题/17 featured 动效性能、解码、字号/
  IME/TalkBack 仍 **UNVERIFIED**（`docs/android-saf-manual-verification.md` §16）。
