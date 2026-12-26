# 11: 规范、QA 文档与审计同步

**What to build:** 把测试与质量规则沉淀成可执行的仓库文档：在编码标准加入“每个 bug 修复必须带失败→通过的回归测试”的评审规则；新增 QA 流程文档，覆盖六类测试定义与项目矩阵、分层门禁（本地快速检查 / CI test 与 quality / 手动定时 mutation / 设备手动清单）、实际命令与阈值、Given/When/Then 场景映射（不引 Cucumber）、发布前检查清单与真机未验证项链接；同步 README、AGENTS 与审计文档的补充测试清单/当前权威计数，历史审计段落保持冻结，并如实标注未验证范围（CI 工作流、变异分数、真机）。

**Blocked by:** 1: SAF listing 非法名称过滤, 2: LocalDir 符号链接边界, 3: wire↔Kotlin 一致性与图片纯逻辑矩阵, 4: find/stats/settings/saf/blocks 纯逻辑边界单元, 5: headless 权限撤销与 TooLarge UI, 6: headless BOM 与混合换行保真, 7: 覆盖率脚本与 11 个核心模块 ≥80% 门禁, 8: CRAP 门禁与基线, 9: 本地与 CI test 任务对齐, 10: CI quality 任务与变异测试

**Status:** resolved

- [ ] `CODING_STANDARDS.md` 增加规则：每个 bug 修复必须包含修复前失败、修复后通过的回归测试；功能验收只走单一 headless 应用接缝，补充性协议/单元测试须在 `docs/amarkdown-audit.md` 明确列出。
- [ ] 新增 `docs/qa-process.md`：六类测试（正常/边界/异常/权限/数据/回归）定义与当前矩阵；分层门禁说明（`scripts/check.sh` 范围、CI test/quality 任务、mutation 手动定时、设备手动清单链接）；本地与 CI 实际命令、覆盖率 11 个目标模块 ≥80%、CRAP 改动函数 ≤10 + 基线防退化、变异测试五模块 ≥80% killed 仅报告、27 个存量高复杂度函数债务；Given/When/Then 场景映射（覆盖六类代表场景及其测试）；发布前检查清单；明确密钥扫描本轮不实施及重开条件、设备项 UNVERIFIED。
- [ ] `README.md` 同步布局/脚本/文档入口与验证命令；`AGENTS.md` 指向 QA 流程；说明本地缺少工具时的 skip 与 `STRICT=1` 行为。
- [ ] `docs/amarkdown-audit.md` 新增本批次审计段落，列出全部新增/扩展的 headless 验收与补充性协议/单元测试名称，记录安全修复与测试计数（用实际运行的全量测试数更新当前权威计数、审计区域计数保持 234 文字 / 118 边框）；历史段落中的旧计数保持冻结不改。
- [ ] 文档声明与代码一致：所有“已测试/已修复/未变化/阈值”表述都能对应真实存在的测试或脚本结果；CI 工作流与变异分数未本机实际运行处标为未验证；8 张主题 golden PNG 逐字节一致，`GLOSSARY.md` 不变。
- [ ] 验证：`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-main CARGO_BUILD_JOBS=5 bash scripts/check.sh` 通过（包含最新全量测试）；`git diff --check` 干净；记录最终测试数与新增文件清单。


## Comments

- Closed after implementation commits `2e59d78..2796458` and two-axis review fix `7e6d696` on `main`; review reports saved under `.scratch/test-quality/reviews/`.
- Verification: `bash scripts/check.sh` passed (324 tests at review time; 325 after the retro audit-test addition), Android target check and Kotlin type-check (109 classes) passed; coverage and CRAP gates passed against real merge-base `37379d0`. Retro follow-up adds the CRAP base-equals-HEAD guard and closes the tracker state.
- Device-only Android SAF/SharedPreferences/share/clipboard/IME/keyboard items remain **UNVERIFIED**; see `docs/android-saf-manual-verification.md`.
