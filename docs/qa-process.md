# AMarkdown 测试与质量流程（QA process）

当前 **575 项测试**；208 张主题 golden PNG；26 个核心模块（25 个可执行 + `wire.rs` N/A）行覆盖
≥80%；完整证据与历史计数见 `docs/amarkdown-audit.md` §55–§56。

## 门禁

- 本地默认：`bash scripts/check.sh`（`--fast` 仅跳过重型 `headless_theme*.rs` 套件；合并/CI 前跑完整）。`--jobs N` 通过 `scripts/test-shards.sh` 并行运行分片测试；`scripts/test-shards.sh --list` 可查看主题/快照分片。
  脚本执行磁盘预检（`scripts/clean-targets.sh --check`）、fmt、脚本/文档/工单/测试卫生检查（含 `check-version.py` 的版本与覆盖率模块计数一致性）、clippy `-D warnings`、离线测试、Android target check、Kotlin check。
- 磁盘清理：`bash scripts/clean-targets.sh --auto` 清理旧 target 与已合并的干净 worktree；`bash scripts/clean-targets.sh --check` 在可用空间不足时失败。
- 版本/发布：`python3 scripts/bump-version.py X.Y.Z` 同步版本引用；`bash scripts/release.sh [--version X.Y.Z] [--publish]` 构建、签名并可选发布 APK。
- CI：`.github/workflows/ci.yml` 的 `test` 与 `quality`；`.github/workflows/mutation.yml` 手动/定时变异报告。
- 可选质量：`bash scripts/quality-doctor.sh` → `bash scripts/coverage.sh`、`bash scripts/crap-gate.sh`
  （改动函数 ≤10 + 基线无回归；传 merge-base）、`bash scripts/mutants.sh`（五模块 report-only）。
- 真机：`docs/android-saf-manual-verification.md` 手工清单；本环境设备项均标 UNVERIFIED。
- 规则消融实验：`python3 scripts/rules-ablation.py self-test`（已接入 `check.sh`）；`blind`/`report` 子命令用于匿名补丁与中位数淘汰统计。

## 六类测试

| 类别 | 代表证据 |
| --- | --- |
| 正常 | `tests/headless_*.rs` 单一 headless 应用接缝（`tests/common` + `app_spec`/`app_with_state`） |
| 边界 | BOM/CRLF/孤立 CR、大小上限、键盘/小视口几何、深嵌套与长文档虚拟化 |
| 异常 | 失败保存保留草稿/重试/阻止导航、损坏图片、畸形语法回退、权限撤销 |
| 权限/授权 | gate/撤销/越界路径/symlink containment、外部文件打开与返回 |
| 数据完整性 | 非截断原子写入、源码不可变、wire↔Kotlin 同步、离线与 zh-CN 文案审计 |
| 回归 | 全量测试、208 张 golden PNG、覆盖率与 CRAP 基线 |

## 发布前检查

1. 完整 `bash scripts/check.sh`（含 208 张 golden）、Android target check、Kotlin check 通过。
2. 核心模块改动时跑完整 `scripts/coverage.sh` 与 `scripts/crap-gate.sh --base <merge-base>`。
3. 确认无新网络/存储权限，`tests/offline_audit.rs` 通过。
4. 真机未验证项在 `docs/android-saf-manual-verification.md` 保持 UNVERIFIED。
