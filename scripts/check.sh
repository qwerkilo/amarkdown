#!/usr/bin/env bash
# One-shot local verification for AMarkdown.
# Runs fmt check, clippy (-D warnings), the offline test suite, an Android target type-check
# (skips loudly if the Rust target is not installed; STRICT=1 fails instead) and the Kotlin
# shell type-check (skipped by SKIP_KOTLIN_CHECK=1).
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

skip_android() {
  printf '[skip] android-check: %s\n' "$*"
  if [[ "${STRICT:-0}" == "1" || "${ANDROID_CHECK_STRICT:-0}" == "1" ]]; then
    exit 1
  fi
}

if [[ "${SKIP_ANDROID_CHECK:-0}" == "1" ]]; then
  skip_android "disabled by SKIP_ANDROID_CHECK=1"
elif ! command -v rustup >/dev/null 2>&1 \
  || ! rustup target list --installed 2>/dev/null | grep -qx 'aarch64-linux-android'; then
  skip_android "Rust target aarch64-linux-android is not installed (rustup target add aarch64-linux-android --toolchain 1.99.1)"
elif [[ "${CHECK_ONLINE:-0}" == "1" ]]; then
  cargo check --target aarch64-linux-android
  echo "[android] OK: aarch64-linux-android cargo check passed"
else
  cargo check --target aarch64-linux-android --offline
  echo "[android] OK: aarch64-linux-android cargo check passed"
fi
