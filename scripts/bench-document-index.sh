#!/usr/bin/env bash
# Repeatable DocumentIndex long-document refresh benchmark (debug + release).
# Usage: bash scripts/bench-document-index.sh [report.md]
# Env: DOCINDEX_BENCH_EDITS (default 1000), CARGO_TARGET_DIR, CARGO_BUILD_JOBS.
set -euo pipefail

cd "$(dirname "$0")/.."

export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/tmp/opencode/amarkdown-target-docindex-02}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-5}"
edits="${DOCINDEX_BENCH_EDITS:-1000}"
report="${1:-}"

emit() {
  local line="$1"
  printf '%s\n' "$line"
  if [[ -n "$report" ]]; then
    printf '%s\n' "$line" >> "$report"
  fi
}

if [[ -n "$report" ]]; then
  : > "$report"
fi

emit "# DocumentIndex benchmark"
emit "commit=$(git rev-parse --short HEAD 2>/dev/null || echo unknown)"
emit "target_bytes=288780 target_blocks=2000 edits=$edits"
debug_line="$(cargo run --offline --quiet --example docindex_bench -- "$edits")"
emit "$debug_line"
release_line="$(cargo run --offline --quiet --release --example docindex_bench -- "$edits")"
emit "$release_line"
