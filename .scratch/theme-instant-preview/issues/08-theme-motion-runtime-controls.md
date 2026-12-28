# 08: 主题动效运行时与控制（先接入 1 套 featured 主题）

**What to build:** 按工单 01 原型条件通过后用户已确认的**原生轻量范围**，建立主题动效运行时与完整控制面，并先在 1 套 featured 主题上端到端运行：用 Rune 渲染器驱动循环实现 Gentle 标题装饰 + 有界 Full 文档边缘粒子（小型自绘/许可 SVG 装饰 + 程序化 opacity/scale/translate/rotate/easing），不承诺上游 CSS mask/clip-path/offset-path/SVG dash/canvas 的像素级还原；保留 Gentle（默认）/ Full / Off 三档 + 四项默认开启保护开关（尊重系统减弱动态效果、输入暂停后 1.5 秒恢复、后台暂停、大文件禁用 ≥64 KiB UTF-8 源字节或 ≥30,000 Unicode 字符）。动效只出现在渲染文档表面（预览/即时预览/阅读），源码编辑器/设置/主题缩略图/静态导出保持静态；设置持久化、非法值回退与真机 UNVERIFIED 说明同步。

**Blocked by:** 1: 主题动效原型 gate, 4: 35 套上游内置主题与全主题程序化审计

**Status:** resolved

- [x] 实现渲染器驱动的原生动效运行时并接入 1 套 featured 主题：Gentle 标题装饰 + Full 有界边缘粒子；无应用逐帧布局工作，不依赖上游 CSS mask/canvas/shader 作为必需路径
- [x] 主题 preset 模型补充可选 featured 动效描述，仅 featured 内置主题关联动效，其他主题保持静态
- [x] 主题动效设置含 Gentle/Full/Off 与四项保护开关，默认 Gentle 且四项全开；设置持久化、缺失/非法值逐字段回退
- [x] 四保护实际生效：默认尊重系统 reduced-motion（静态，关闭该保护开关后按原型恢复循环）；输入时仅冻结动效子树不冻结输入，最后一次输入 1.5 秒后恢复并重置截止时间；焦点/可见性丢失冻结、恢复后继续；≥65,536 UTF-8 源字节或 ≥30,000 Unicode 字符禁用动效、低于阈值保持运行
- [x] 动效只在渲染文档表面播放，源码编辑器/设置/主题选择器/缩略图/静态展示保持静态；书房、非 featured 主题与自定义主题不播放
- [x] 单一 headless 接缝验收设置 UI、焦点/键盘/无障碍、390×844/360×640、持久化/回退与保护状态；支持废弃/静态降级路径
- [x] 记录素材归属/许可与体积影响；不新增网络权限或依赖；真机性能/生命周期/视觉列手动清单并标 UNVERIFIED；同步 README/设计/审计

## Completion (2026-12-28)

- Implemented and merged on `main` as `58bfdfc` (`923831b` feature + `59f2a60` docs), 14 new tests -> total 383; 148 golden PNGs with only 2 intentional pine-ink regenerations. Two-axis review reports archived at `.scratch/theme-instant-preview/reviews/08-{standards,spec}.md`.
- Two-axis review findings fixed in follow-up commit `a2f36ca` on `fix/08-review`: `plan()`/`build_motion_layer()`/`preview()` split to helpers (68 changed functions, 0 with CRAP >10, max CC 7; `theme_motion.rs` 100% lines 307/307); keyboard-inset motion geometry cases (390×844+300pt, 360×640+240pt), actual Gentle/Full/Off labels and switch-only help docs, reduced-motion re-enable assertion, `poll_typing_state` pure expiry/protection-off tests + doc attribution fixes, `Cx::system_reduced_motion()`/ticket-03 pre-seeding corrections, honest motion write-failure (no separate notice) docs, snapshot 10-pixel rounding root cause/pixels documented with 146/148 PNGs byte-identical, `theme_motion` added to coverage gate (13 core / 12 executable), dark non-featured preset palette assertions + custom dark static, `on_key` records input but returns `false` with pending-redraw poll commit and typing-pause clear on document clear/switch, stale audit header updated (383 tests, §23–§29), manual §11/§15 future-tense/L1/L3 fixes, and `quality/crap-baseline.json` refreshed (1,011 entries / 38 CC ≥10 / 95 CRAP >10).
- Verification: full `scripts/coverage.sh` with `cargo-llvm-cov 0.9.4` + LLVM 23 ran all **383** tests green (including `headless_theme` 18 tests / 148 golden PNGs without `AMARKDOWN_REGEN_SNAPSHOTS`) and all 12 executable core modules ≥80% lines (`theme_motion.rs 100.00% 307/307`); targeted motion suites 26 passed; `cargo fmt --check`, `git diff --check`, `cargo clippy --offline --all-targets -- -D warnings`, `cargo check --target aarch64-linux-android --offline`, `bash scripts/kotlin-check.sh` (113 classes) all passed; `scripts/crap-gate.sh --lcov ... --base 8bd29ff` passed (`0 of 68 touched functions score above 10`; `No changes since baseline`).
- On-device Android items remain **UNVERIFIED** per `docs/android-saf-manual-verification.md` §15: real-device FPS/frame scheduling/CPU/memory/battery, lifecycle focus/visibility delivery, system reduced-motion signal, first synchronous SVG decode/first-frame jank timing, soft keyboard/IME, SharedPreferences persistence, TalkBack, and visual/contrast verification across themes/font sizes.
