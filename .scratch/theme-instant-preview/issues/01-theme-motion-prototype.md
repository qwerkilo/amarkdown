# 01: 主题动效原型 gate

**What to build:** 用独立、可丢弃的原型验证 Rune 原生 Android 应用是否能承载上游 17 套 featured 主题的装饰动效：帧调度/刷新驱动、素材加载与打包、目标性能预算、reduced-motion、输入时暂停、后台暂停与大文件禁用。原型结论必须记录到设计/审计文档；若原型不达标，明确给出退路（静态色板或仅轻量标题装饰）并回到设计与本规格确认，不直接把未验证动画带进正式实现。

**Blocked by:** None (can start immediately)

**Status:** resolved

- [ ] 独立原型可运行一个主题的标题装饰或背景动效，验证帧调度与至少一组素材加载路径
- [ ] 测量代表性场景的帧率/CPU/内存与 APK 体积影响，形成明确通过/不通过结论
- [ ] 验证 reduced-motion、输入暂停（1.5 秒恢复）、后台暂停、大文件禁用（≥64 KiB 或 ≥30,000 字符）在原型或文档中可落实
- [ ] 记录原型通过/失败结论与素材许可/归属初步核查；失败时记录降级建议供重新确认
- [ ] 原型保持可丢弃、不建立永久测试接缝或生产依赖

## Comments

- Gate completed 2026-12-26 at `70696ae` on `ticket/01-theme-motion-prototype`; merged into `main` as `8a5c90c`.
- Result: **conditional pass** — 24/24 policy checks and 35/35 headless runtime checks passed on Rune `fe9b5cf`; report `docs/research/theme-motion-prototype.md`. Rune native renderer loops cover opacity/scale/translate/rotate/easing but not upstream CSS mask/clip-path/offset-path/SVG dash/canvas; Android device performance/visuals remain UNVERIFIED.
- User confirmed the native lightweight scope on 2026-12-26: 17 featured themes with Gentle title decoration + bounded Full edge particles, three intensity levels and four protections; no pixel-faithful upstream CSS/canvas claim. Spec/design and tickets 08/09 were updated accordingly.
