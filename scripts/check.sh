#!/usr/bin/env bash
# One-shot local verification for AMarkdown.
# Runs fmt check, script/doc consistency checks, clippy (-D warnings), the offline test suite,
# an Android target type-check (skips loudly if the Rust target is not installed; STRICT=1 fails
# instead; SKIP_ANDROID_CHECK=1 skips explicitly) and the Kotlin shell type-check
# (SKIP_KOTLIN_CHECK=1 skips explicitly).
# Build artifacts go to a per-worktree target dir under /tmp/opencode because
# /mnt/sdcard is mounted noexec on the primary dev host.
# Set CHECK_ONLINE=1 to let cargo fetch (e.g. on a fresh machine).
# Pass --fast for the inner loop: skips the heavy headless_theme*.rs suites (including the
# 208-PNG golden snapshot test); full check (and CI) must still run before merge.
# Pass --jobs N to run the full test suite in N parallel shards via scripts/test-shards.sh.
set -euo pipefail

cd "$(dirname "$0")/.."

fast=0
jobs=1
while [[ $# -gt 0 ]]; do
  case "$1" in
    --fast) fast=1; shift ;;
    --jobs)
      [[ $# -ge 2 ]] || { echo "--jobs needs a positive integer" >&2; exit 2; }
      [[ "$2" =~ ^[1-9][0-9]*$ ]] || { echo "invalid --jobs: $2" >&2; exit 2; }
      jobs="$2"; shift 2 ;;
    -h|--help)
      echo "usage: bash scripts/check.sh [--fast] [--jobs N]"
      exit 0
      ;;
    *)
      echo "unknown argument: $1 (usage: bash scripts/check.sh [--fast] [--jobs N])" >&2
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

script_start=$SECONDS
stage_start=$SECONDS
timing_entries=()
mark_stage() {
  local name="$1"
  local now=$SECONDS
  timing_entries+=("$name=$((now - stage_start))s")
  stage_start=$now
}

print_suite_timings() {
  python3 - "$1" <<'PY'
import re
import sys

current = None
for raw in open(sys.argv[1], encoding="utf-8", errors="replace"):
    line = raw.strip()
    match = re.search(r"Running (?:tests/([^/ ()]+)\.rs|unittests (src/[^ ()]+))", line)
    if match:
        current = match.group(1) or match.group(2)
    if "test result:" in line and "finished in" in line:
        took = re.search(r"finished in ([0-9.]+)s", line)
        if took:
            print(f"[timing] suite {current or 'lib'}: {took.group(1)}s")
            current = None
PY
}

run_tests() {
  local online="$1"
  local log
  log="$(mktemp "${TMPDIR:-/tmp}/amarkdown-check-tests.XXXXXX")"
  local -a cmd=(cargo test)
  if [[ "$online" != "1" ]]; then
    cmd+=(--offline)
  fi
  if [[ "$fast" == "1" ]]; then
    printf '[fast] skipping heavy theme suites (headless_theme*.rs incl. 208-PNG snapshots); run full check before merge/CI\n'
    cmd+=(--lib)
    local file base
    for file in tests/*.rs; do
      base="$(basename "$file" .rs)"
      case "$base" in
        headless_theme*) continue ;;
      esac
      cmd+=(--test "$base")
    done
  fi
  set +e
  "${cmd[@]}" 2>&1 | tee "$log"
  local rc=${PIPESTATUS[0]}
  set -e
  print_suite_timings "$log"
  rm -f "$log"
  return "$rc"
}

if [[ "${SKIP_DISK_CHECK:-0}" != "1" ]]; then
  bash scripts/clean-targets.sh --check
fi

cargo fmt --check
mark_stage fmt

python3 scripts/test_apk_build.py
python3 scripts/check-version.py
python3 scripts/check-docs.py
python3 scripts/check-issues.py
python3 scripts/check-tests.py
python3 scripts/rules-ablation.py self-test
mark_stage python

if [[ "${CHECK_ONLINE:-0}" == "1" ]]; then
  cargo clippy --all-targets -- -D warnings
else
  cargo clippy --offline --all-targets -- -D warnings
fi
mark_stage clippy

if [[ "$fast" == "1" || "$jobs" == "1" ]]; then
  if [[ "${CHECK_ONLINE:-0}" == "1" ]]; then
    run_tests 1
  else
    run_tests 0
  fi
else
  bash scripts/test-shards.sh --jobs "$jobs"
fi
mark_stage tests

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
mark_stage android

if [[ "${SKIP_KOTLIN_CHECK:-0}" != "1" ]]; then
  bash scripts/kotlin-check.sh
fi
mark_stage kotlin

printf '[timing] %s\n' "${timing_entries[*]} total=$((SECONDS - script_start))s"
