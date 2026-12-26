#!/usr/bin/env bash
# CRAP gate for AMarkdown.
#
# Uses cargo-crap 0.13 with an LCOV profile (from scripts/coverage.sh) to enforce:
#   1. changed functions vs the base branch: CRAP <= 10 (--base ... --fail-changed)
#   2. repository-wide regression: no function score may rise vs the committed baseline
#      (quality/crap-baseline.json --fail-regression)
#
# Usage:
#   bash scripts/crap-gate.sh [--lcov FILE] [--base REV]
#   bash scripts/crap-gate.sh --update-baseline [--lcov FILE]
#
# Missing cargo-crap or LCOV is an explicit [skip] locally unless STRICT=1 (CI also sets STRICT=1).
# A missing or corrupt baseline is an explicit error/skip locally and fails under STRICT=1.
set -euo pipefail

cd "$(dirname "$0")/.."

baseline="${CRAP_BASELINE:-quality/crap-baseline.json}"
threshold=10
lcov=""
base="${CRAP_BASE:-}"
update_baseline=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --lcov)
      [[ $# -ge 2 ]] || { echo "--lcov needs a file argument" >&2; exit 2; }
      lcov="$2"
      shift 2
      ;;
    --base)
      [[ $# -ge 2 ]] || { echo "--base needs a git revision" >&2; exit 2; }
      base="$2"
      shift 2
      ;;
    --update-baseline) update_baseline=1; shift ;;
    -h|--help)
      sed -n '2,14p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      printf 'unknown argument: %s\n' "$1" >&2
      exit 2
      ;;
  esac
done

strict_fail() {
  [[ "${STRICT:-0}" == "1" || "${CI:-0}" == "1" ]]
}

skip_or_fail() {
  printf '[skip] crap-gate: %s\n' "$*" >&2
  if strict_fail; then
    exit 1
  fi
  exit 0
}

command -v cargo-crap >/dev/null 2>&1 \
  || skip_or_fail "cargo-crap not found (cargo install cargo-crap --version 0.13.0)"
cargo crap --version >/dev/null 2>&1 \
  || skip_or_fail "cargo crap subcommand is not runnable"

if [[ -z "$lcov" ]]; then
  name="$(basename "$PWD")"
  name="${name//[^A-Za-z0-9_.-]/_}"
  target_dir="${CARGO_TARGET_DIR:-/tmp/opencode/amarkdown-target-${name:-check}}"
  lcov="${COVERAGE_OUT:-$target_dir/coverage}/lcov.info"
fi

if [[ ! -f "$lcov" ]]; then
  requested_dir="$(dirname "$lcov")"
  requested_name="$(basename "$lcov")"
  printf '[crap-gate] LCOV not found at %s; generating via scripts/coverage.sh --lcov-only\n' "$lcov"
  COVERAGE_OUT="$requested_dir" bash scripts/coverage.sh --lcov-only
  if [[ "$requested_name" != "lcov.info" && -f "$requested_dir/lcov.info" ]]; then
    mv "$requested_dir/lcov.info" "$lcov"
  fi
fi
if [[ ! -f "$lcov" ]]; then
  skip_or_fail "LCOV file unavailable at $lcov (coverage toolchain missing?)"
fi

run_crap() {
  cargo crap --lcov "$lcov" --threshold "$threshold" --no-cache "$@"
}

if [[ "$update_baseline" == "1" ]]; then
  mkdir -p "$(dirname "$baseline")"
  printf '[crap-gate] updating baseline: %s (lcov: %s)\n' "$baseline" "$lcov"
  run_crap --format json --all-rows --sort file --output "$baseline"
  printf '[crap-gate] baseline written: %s\n' "$baseline"
  exit 0
fi

if [[ -z "$base" || "$base" =~ ^0+$ ]]; then
  base=""
  for candidate in origin/main main; do
    if git rev-parse --verify --quiet "${candidate}^{commit}" >/dev/null 2>&1; then
      base="$candidate"
      break
    fi
  done
fi
if [[ -z "$base" ]]; then
  printf '[error] crap-gate: no base revision found (use --base REV or CRAP_BASE)\n' >&2
  if strict_fail; then exit 1; else exit 0; fi
fi

if ! base_commit="$(git rev-parse --verify "${base}^{commit}" 2>/dev/null)"; then
  printf '[error] crap-gate: cannot resolve base revision: %s\n' "$base" >&2
  exit 1
fi
head_commit="$(git rev-parse --verify HEAD^{commit} 2>/dev/null || true)"
vacuous_base=0
if [[ -n "$head_commit" && "$base_commit" == "$head_commit" ]]; then
  vacuous_base=1
  printf '[crap-gate] WARNING: base %s resolves to HEAD (%s); the changed-function gate would be vacuous (pass --base <merge-base>)\n' "$base" "$head_commit" >&2
  if strict_fail; then
    printf '[crap-gate] FAILED: base equals HEAD under STRICT/CI; refusing a vacuous changed-function pass\n' >&2
    exit 1
  fi
fi

printf '[crap-gate] lcov=%s\n' "$lcov"
if [[ "$vacuous_base" == "1" ]]; then
  printf '[skip] crap-gate: changed-function gate skipped because base %s equals HEAD (local baseline regression still runs)\n' "$base"
else
  printf '[crap-gate] changed-function gate: CRAP <= %s vs base %s\n' "$threshold" "$base"
  if ! run_crap --base "$base" --fail-changed; then
    printf '[crap-gate] FAILED: changed function(s) exceed CRAP %s vs %s\n' "$threshold" "$base" >&2
    exit 1
  fi
fi

if [[ ! -f "$baseline" ]]; then
  skip_or_fail "baseline file not found: $baseline (run bash scripts/crap-gate.sh --update-baseline)"
fi
if ! python3 - "$baseline" <<'PY'
import json
import sys

path = sys.argv[1]
try:
    with open(path, encoding="utf-8") as handle:
        data = json.load(handle)
except (OSError, ValueError) as exc:
    print(f"invalid baseline JSON: {exc}", file=sys.stderr)
    sys.exit(1)
if not isinstance(data, dict) or not isinstance(data.get("entries"), list):
    print("invalid baseline JSON: missing entries list", file=sys.stderr)
    sys.exit(1)
PY
then
  skip_or_fail "baseline file is corrupt: $baseline (refresh with --update-baseline)"
fi

printf '[crap-gate] regression gate: compare against %s\n' "$baseline"
if ! run_crap --baseline "$baseline" --fail-regression; then
  printf '[crap-gate] FAILED: CRAP regression detected against %s\n' "$baseline" >&2
  exit 1
fi
if [[ "$vacuous_base" == "1" ]]; then
  printf '[crap-gate] PASS (baseline regression only; changed-function gate SKIPPED: base equals HEAD)\n'
else
  printf '[crap-gate] OK: changed functions <= %s and no baseline regression\n' "$threshold"
fi
