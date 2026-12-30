#!/usr/bin/env bash
# Print a compact summary of the newest exported device log (or a given path under logs/).
# Usage: bash scripts/android-log-summary.sh [logs/<file>.log]
set -euo pipefail

cd "$(dirname "$0")/.."
log="${1:-}"
if [[ -z "$log" ]]; then
  log="$(ls -t logs/*.log 2>/dev/null | head -n 1 || true)"
fi
if [[ -z "$log" || ! -f "$log" ]]; then
  echo "usage: bash scripts/android-log-summary.sh [logs/<file>.log]" >&2
  exit 1
fi
printf '[log] %s\n' "$log"
sed -n '1,8p' "$log"
printf '\n[log] app/crash/input signals (bounded):\n'
grep -nE 'dev\.amarkdown|Rune    |FATAL EXCEPTION|AndroidRuntime|UnsatisfiedLinkError|NoClassDefFoundError|on_press|MotionEvent' "$log" | head -n 120 || true
