# 01: 建立 DocumentIndex 深模块边界与差分/基准护栏

**What to build:** 在不改变现有行为的前提下，把块视图、预览模型、大纲、统计、主题动效门控和查找匹配的全量派生计算收拢到单一 `DocumentIndex` 深模块；`State` 通过它刷新派生状态。同时建立“全量 oracle vs 增量实现”的确定性差分测试接缝、增量/全量回退计数接口，以及 288,780 字节 / 2,000 块长文档的 release/debug 基准，为后续增量切片提供正确性与性能护栏。

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] `DocumentIndex` 成为派生状态的唯一所有者；`State` 不再在每次 source 变化时分别驱动多套全量计算，现有外部行为保持不变
- [ ] 差分测试接缝可对同一文档/编辑序列比较全量 oracle 与增量实现，覆盖块、预览槽位、引用定义、大纲、统计、主题门控与查找匹配
- [ ] 提供可观测的增量命中/全量回退计数，测试可断言路径选择
- [ ] 长文档基准可重复运行并输出 release/debug 的中位数、p95 与 RSS；记录当前基线（公开派生组件 release 约 5.401ms、debug 约 68.826ms）
- [ ] 现有 530 项测试、208 张主题 golden PNG、单一 headless 应用接缝与离线/文案审计全部保持通过
- [ ] 新增/修改函数满足 CRAP ≤10；无新依赖、后台线程、外部索引或全文副本
