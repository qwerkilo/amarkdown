# 暂不启用自动密钥扫描

当前仓库不跟踪 keystore、凭据或 `.env` 文件，历史 gitleaks 扫描为 0 命中。按用户确认，本轮不新增离线密钥扫描脚本、不接入 `scripts/check.sh`，也不在 CI 增加 gitleaks 步骤；由人工评审与发布前检查清单负责。若未来引入签名配置、发布凭据或 CI secrets，重新评估并优先采用离线高信号扫描脚本 + CI gitleaks 全历史扫描。

## Considered Options

- 自写离线高信号密钥扫描脚本并接入 `scripts/check.sh`。
- 在 CI 增加 gitleaks 全历史扫描。
- 同时实施上述两者。

## Consequences

- 接受当前无自动密钥扫描的风险；相关人工检查保留在 `docs/qa-process.md` 发布前清单。
- 当仓库开始包含签名/发布/CI 凭据时必须重开此决定。
