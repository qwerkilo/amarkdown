#!/usr/bin/env bash
# One-shot local verification for AMarkdown.
# Runs fmt check, clippy (-D warnings) and the offline test suite.
# Build artifacts go to a per-worktree target dir under /tmp/opencode because
# /mnt/sdcard is mounted noexec on the primary dev host.
# Set CHECK_ONLINE=1 to let cargo fetch (e.g. on a fresh machine).
set -euo pipefail

cd "$(dirname "$0")/.."

if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
  name="$(basename "$PWD")"
  name="${name//[^A-Za-z0-9_.-]/_}"
  export CARGO_TARGET_DIR="/tmp/opencode/amarkdown-target-${name:-check}"
fi
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-5}"

echo "==> CARGO_TARGET_DIR=$CARGO_TARGET_DIR"

cargo fmt --check

if [[ "${CHECK_ONLINE:-0}" == "1" ]]; then
  cargo clippy --all-targets -- -D warnings
  cargo test
else
  cargo clippy --offline --all-targets -- -D warnings
  cargo test --offline
fi

if [[ "${SKIP_KOTLIN_CHECK:-0}" != "1" ]]; then
  bash scripts/kotlin-check.sh
fi
