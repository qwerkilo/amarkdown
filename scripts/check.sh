#!/usr/bin/env bash
# One-shot local verification for AMarkdown.
# Runs fmt check, clippy (-D warnings), the offline test suite, an Android target type-check
# (skips loudly if the Rust target is not installed; STRICT=1 fails instead; SKIP_ANDROID_CHECK=1
# skips explicitly) and the Kotlin shell type-check (SKIP_KOTLIN_CHECK=1 skips explicitly).
# Build artifacts go to a per-worktree target dir under /tmp/opencode because
# /mnt/sdcard is mounted noexec on the primary dev host.
# Set CHECK_ONLINE=1 to let cargo fetch (e.g. on a fresh machine).
# Pass --fast to skip the 208-PNG golden snapshot test for the inner loop; full check (and CI)
# must still run before merge.
set -euo pipefail

cd "$(dirname "$0")/.."

fast=0
for arg in "$@"; do
  case "$arg" in
    --fast) fast=1 ;;
    -h|--help)
      echo "usage: bash scripts/check.sh [--fast]"
      exit 0
      ;;
    *)
      echo "unknown argument: $arg (usage: bash scripts/check.sh [--fast])" >&2
      exit 2
      ;;
  esac
done

if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
  name="$(basename "$PWD")"
  name="${name//[^A-Za-z0-9_.-]/_}"
  export CARGO_TARGET_DIR="/tmp/opencode/amarkdown-target-${name:-check}"
fi
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-5}"

echo "==> CARGO_TARGET_DIR=$CARGO_TARGET_DIR"

cargo fmt --check
python3 scripts/test_apk_build.py
python3 scripts/check-docs.py

if [[ "${CHECK_ONLINE:-0}" == "1" ]]; then
  cargo clippy --all-targets -- -D warnings
  if [[ "$fast" == "1" ]]; then
    printf '[fast] skipping theme_snapshot_baselines_match_png_and_tree (use full check before merge/CI)\n'
    cargo test -- --skip theme_snapshot_baselines_match_png_and_tree
  else
    cargo test
  fi
else
  cargo clippy --offline --all-targets -- -D warnings
  if [[ "$fast" == "1" ]]; then
    printf '[fast] skipping theme_snapshot_baselines_match_png_and_tree (use full check before merge/CI)\n'
    cargo test --offline -- --skip theme_snapshot_baselines_match_png_and_tree
  else
    cargo test --offline
  fi
fi

if [[ "${SKIP_ANDROID_CHECK:-0}" == "1" ]]; then
  printf '[skip] android-check: disabled by SKIP_ANDROID_CHECK=1\n'
elif ! command -v rustup >/dev/null 2>&1 \
  || ! rustup target list --installed 2>/dev/null | grep -qx 'aarch64-linux-android'; then
  printf '[skip] android-check: Rust target aarch64-linux-android is not installed (rustup target add aarch64-linux-android --toolchain 1.99.1)\n'
  if [[ "${STRICT:-0}" == "1" || "${ANDROID_CHECK_STRICT:-0}" == "1" ]]; then
    exit 1
  fi
elif [[ "${CHECK_ONLINE:-0}" == "1" ]]; then
  cargo check --target aarch64-linux-android
  echo "[android] OK: aarch64-linux-android cargo check passed"
else
  cargo check --target aarch64-linux-android --offline
  echo "[android] OK: aarch64-linux-android cargo check passed"
fi

if [[ "${SKIP_KOTLIN_CHECK:-0}" != "1" ]]; then
  bash scripts/kotlin-check.sh
fi
