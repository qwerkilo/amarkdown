#!/usr/bin/env bash
# Read-only readiness report for AMarkdown's quality gates (coverage, CRAP, mutation).
# Installs nothing. See docs/qa-process.md for the runbook.
set -u

cd "$(dirname "$0")/.."

ok=0
warn=0
fail=0
pass() { printf '  [ OK ] %s\n' "$*"; ok=$((ok + 1)); }
warnp() { printf '  [WARN] %s\n' "$*"; warn=$((warn + 1)); }
failp() { printf '  [FAIL] %s\n' "$*"; fail=$((fail + 1)); }
section() { printf '\n== %s ==\n' "$*"; }

probe="${AMARKDOWN_QUALITY_PROBE:-/tmp/opencode/quality-probe}"
hint_path=""
llvm_hint=""

section "Host and quality tools"
printf '  host: %s (%s)\n' "$(uname -m)" "$(uname -sr)"
printf '  local probe dir: %s%s\n' "$probe" "$([[ -d "$probe" ]] && echo '' || echo ' (absent)')"

if command -v python3 >/dev/null 2>&1; then
  pass "python3 $(python3 --version 2>&1 | awk '{print $2}')"
else
  failp "python3 not found (coverage and CRAP gates use python3)"
fi
if command -v git >/dev/null 2>&1; then
  pass "git $(git --version 2>/dev/null | awk '{print $3}')"
else
  failp "git not found (CRAP changed-function gate needs a base revision)"
fi
if command -v cargo >/dev/null 2>&1; then
  pass "cargo $(cargo --version 2>/dev/null | awk '{print $2}')"
else
  failp "cargo not found"
fi

llvm_cov_bin="$(command -v cargo-llvm-cov 2>/dev/null || true)"
if [[ -z "$llvm_cov_bin" && -x "$probe/bin/cargo-llvm-cov" ]]; then
  llvm_cov_bin="$probe/bin/cargo-llvm-cov"
  hint_path="$probe/bin"
fi
if [[ -z "$llvm_cov_bin" ]]; then
  failp "cargo-llvm-cov not found (install 0.9.4 or place it under $probe/bin)"
else
  version="$("$llvm_cov_bin" llvm-cov --version 2>/dev/null | head -1 || true)"
  if [[ "$version" == *"0.9.4"* ]]; then
    pass "cargo-llvm-cov 0.9.4 ($llvm_cov_bin)"
  else
    failp "cargo-llvm-cov at $llvm_cov_bin reported '${version:-unavailable}' (expected 0.9.4)"
  fi
fi

crap_bin="$(command -v cargo-crap 2>/dev/null || true)"
if [[ -z "$crap_bin" && -x "$probe/bin/crap/cargo-crap" ]]; then
  crap_bin="$probe/bin/crap/cargo-crap"
  hint_path="${hint_path:+$hint_path:}$probe/bin/crap"
fi
if [[ -z "$crap_bin" ]]; then
  failp "cargo-crap not found (install 0.13.0 or place it under $probe/bin/crap)"
else
  version="$("$crap_bin" --version 2>/dev/null | head -1 || true)"
  if [[ "$version" == *"0.13.0"* ]]; then
    pass "cargo-crap 0.13.0 ($crap_bin)"
  else
    failp "cargo-crap at $crap_bin reported '${version:-unavailable}' (expected 0.13.0)"
  fi
fi

llvm_cov_path=""
if [[ -n "${LLVM_COV:-}" || -n "${LLVM_PROFDATA:-}" ]]; then
  if [[ -x "${LLVM_COV:-}" && -x "${LLVM_PROFDATA:-}" ]]; then
    llvm_cov_path="$LLVM_COV"
  else
    failp "LLVM_COV/LLVM_PROFDATA are set but do not both point to executable tools"
  fi
elif [[ -n "${LLVM_TOOLS_DIR:-}" ]]; then
  if [[ -x "$LLVM_TOOLS_DIR/llvm-cov" && -x "$LLVM_TOOLS_DIR/llvm-profdata" ]]; then
    llvm_cov_path="$LLVM_TOOLS_DIR/llvm-cov"
  else
    failp "LLVM_TOOLS_DIR=$LLVM_TOOLS_DIR lacks executable llvm-cov/llvm-profdata"
  fi
else
  sysroot="$(rustc --print sysroot 2>/dev/null || true)"
  host="$(rustc -vV 2>/dev/null | sed -n 's/^host: //p' || true)"
  if [[ -n "$sysroot" && -n "$host" && -x "$sysroot/lib/rustlib/$host/bin/llvm-cov" && -x "$sysroot/lib/rustlib/$host/bin/llvm-profdata" ]]; then
    llvm_cov_path="$sysroot/lib/rustlib/$host/bin/llvm-cov"
  else
    candidate="$(find "$probe/llvm" -type f -path '*/bin/llvm-cov' -perm -u+x 2>/dev/null | sort | head -1 || true)"
    if [[ -n "$candidate" && -x "$(dirname "$candidate")/llvm-profdata" ]]; then
      llvm_cov_path="$candidate"
      llvm_hint="$(dirname "$candidate")"
    fi
  fi
fi
if [[ -n "$llvm_cov_path" ]]; then
  llvm_version="$("$llvm_cov_path" --version 2>/dev/null | sed -n 's/^.*LLVM version \([0-9][0-9.]*\).*/\1/p' | head -1 || true)"
  if [[ "$llvm_version" == 23* ]]; then
    pass "LLVM 23 tools ($llvm_cov_path)"
  else
    failp "LLVM tools at $llvm_cov_path reported version '${llvm_version:-unavailable}' (LLVM 23 required for Rust 1.99.1)"
  fi
else
  failp "LLVM 23 llvm-cov/llvm-profdata not found (set LLVM_COV/LLVM_PROFDATA or LLVM_TOOLS_DIR, or install llvm-tools-preview for 1.99.1)"
fi

if command -v cargo-mutants >/dev/null 2>&1; then
  version="$(cargo mutants --version 2>/dev/null | head -1 || true)"
  if [[ "$version" == *"27.1.0"* ]]; then
    pass "cargo-mutants 27.1.0 (optional report-only gate)"
  else
    warnp "cargo-mutants reported '${version:-unavailable}' (optional; expected 27.1.0)"
  fi
else
  warnp "cargo-mutants not found (optional report-only mutation gate; 27.1.0 has no aarch64 prebuilt)"
fi

if [[ -f quality/crap-baseline.json ]]; then
  if python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert isinstance(d.get("entries"),list)' quality/crap-baseline.json >/dev/null 2>&1; then
    pass "quality/crap-baseline.json present and parsed"
  else
    failp "quality/crap-baseline.json is invalid JSON (refresh with scripts/crap-gate.sh --update-baseline)"
  fi
else
  failp "quality/crap-baseline.json missing"
fi

if [[ -n "$hint_path" || -n "$llvm_hint" ]]; then
  printf '\nSuggested local environment for bash scripts/coverage.sh and scripts/crap-gate.sh:\n'
  [[ -n "$hint_path" ]] && printf '  export PATH="%s:$PATH"\n' "$hint_path"
  [[ -n "$llvm_hint" ]] && printf '  export LLVM_TOOLS_DIR="%s"\n' "$llvm_hint"
  printf '  # export the lines above before running coverage.sh / crap-gate.sh.\n'
fi

printf '\nSummary: %d ok, %d warn, %d fail\n' "$ok" "$warn" "$fail"
if ((fail > 0)); then
  echo "Quality gate prerequisites are incomplete. See docs/qa-process.md."
  exit 1
fi
echo "Quality gate prerequisites look ready (cargo-mutants is optional/report-only)."
