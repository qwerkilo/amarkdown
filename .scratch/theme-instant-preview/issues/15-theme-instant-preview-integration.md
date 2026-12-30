# 15: 全量主题 × 即时预览整合、golden 刷新、边界与文档收尾

**What to build:** 完成两条切片的最终整合：将块级即时预览编辑面与全部 52 套主题（50 套上游 [18 浅 + 32 深] + 书房浅/深；2026-12-28 用户批准补齐 15 套 featured 主题）及 17 套 featured 主题已确认的原生轻量动效（Gentle 标题装饰 + 有界 Full 边缘粒子）设置联动，刷新正式 208 张 golden PNG（52 主题 × 4 屏）并逐项记录因即时预览入口/静态动效规则产生的有意像素变化；跑通跨主题切换、长文档/小屏/软键盘、草稿保存失败与重试、无障碍/键盘、阅读模式、模式切换位置保持等全链路边界；同步全部项目文档、QA/审计计数、wire 协议、手动验证清单与 snapshot README；确保全量测试、Android 类型检查、Kotlin 类型检查、覆盖率与 CRAP 门禁通过，真机项与上游 CSS/canvas 动效未还原项保持未验证/诚实标注。

**Blocked by:** 7: 主题 JSON 导入导出与 SAF 文件缝, 9: 其余 16 套 featured 主题素材与动效, 13: 即时预览查找替换, 14: 即时预览自定义块整块源码入口

**Status:** ready-for-agent

- [ ] 52 主题 × 4 屏 golden PNG 最终刷新为 208 张（工单 10 已因默认即时预览顶栏「源码」按钮与标准块可点击包装刷新全部 104 张 preview/blocks，104 张 library/edit-palette 保持逐字节不变；工单 09 历史为 60 张新增 featured + 暮紫日记 preview/blocks 2 张有意更新 + 146 张不变），snapshot README 说明有意像素变化、静态动效规则与未变基线；书房默认基线变化有记录
- [ ] 全链路 headless 回归覆盖：即时预览默认页、全部主题/外观/字号、featured 动效静态与保护开关、长文档/小屏/软键盘/键盘/无障碍、失败草稿/重试/阻止导航、阅读模式、模式切换定位与查找重置
- [ ] 主题切片与即时预览切片交互无回归（包括分享/复制、大纲/TOC、统计、设置、阅读模式、格式工具栏、斜杠与图片嵌入）
- [ ] 同步 README、设计文档、上游对齐、审计、wire 协议、Android 手动验证清单、GLOSSARY 与 snapshot README；真机、CI 与上游 CSS/canvas 动效未还原项诚实标注 UNVERIFIED
- [ ] `bash scripts/check.sh`、Android target 检查、Kotlin 类型检查、覆盖率门禁与 CRAP 门禁通过；不新增网络权限/依赖；`offline_audit` 保持通过（工单 14 后当前：52 preset、208 golden PNG、6,136 文字 / 3,172 边框区域、全量 431 项测试；工单 10 历史为 5,980/3,172、418 项；工单 09 历史为 6,084/3,068、387 项；工单 15 仍为 ready-for-agent，完成整合后关闭）
- [ ] 无内部 key 断言、无硬编码期望主题 hex（自定义主题 fixture 输入色值除外）、所有 zh-CN 文案在 strings 模块；测试总数与审计区域计数同步
