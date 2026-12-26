# 05: 148 张全量主题 golden 基线

**What to build:** 为 37 个主题 preset 各渲染现有 4 个主题屏幕（library、preview、edit-palette、blocks）并提交 148 张 golden PNG（书房现有 8 张 + 上游新增 140 张），使每套主题都有可逐字节验证的视觉回归基线；同步 snapshot 说明与审计计数，明确任何相对既有书房 8 张的有意变化（主题切片应保持默认书房视觉）。

**Blocked by:** 4: 35 套上游内置主题与全主题程序化审计

**Status:** ready-for-agent

- [ ] 37 个 preset × 4 屏 = 148 张主题 golden PNG 全部生成、命名清晰并按主题类别/主题 ID 可追溯
- [ ] 主题快照测试逐字节对比全部 148 张；默认书房 8 张与主题切片前保持一致（除明确记录的有意变更）
- [ ] snapshot README 说明主题集合、文件名规则、全量计数与 regeneration 命令
- [ ] 审计文档同步 148 张基数、对比度区域计数与 37 主题程序化检查结果
- [ ] 主题 golden 生成/校验可在本地与 CI 一致运行，不依赖网络；测试仅断言真实 PNG 与可观察语义
