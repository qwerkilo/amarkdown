#!/usr/bin/env bash
# Print a compact summary of the newest exported device log (or a given path under logs/):
# metadata, ordered key timeline (process start/exit, input, ANR/hang/crash signals), signal
# counts and deduplicated Rune log samples.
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

python3 - "$log" <<'PY'
from __future__ import annotations

import collections
import re
import sys

path = sys.argv[1]
lines = open(path, encoding="utf-8", errors="replace").read().splitlines()
print(f"[log] {path}")
for line in lines[:8]:
    print(line)

signal_re = re.compile(
    r"APP_SCOUT_(?:WARNING|HANG)|MIUIScout (?:APP_SCOUT|ANR)|ANR in|FATAL EXCEPTION|"
    r"AndroidRuntime|UnsatisfiedLinkError|NoClassDefFoundError|OutOfMemoryError|"
    r"SIGSEGV|SIGABRT|has died|Force finishing|am_anr|am_crash|"
    r"Process \d+ created for dev\.amarkdown|Zygote\s*: Process \d+ created|"
    r"MotionEvent|KeyEvent|RuneView\.nativeFrame|back key|unregisterUIAgentListener",
    re.IGNORECASE,
)
print("\n[log] key signals / timeline (bounded 120 lines):")
shown = 0
for number, line in enumerate(lines, 1):
    if number <= 8:
        continue
    if signal_re.search(line):
        print(f"{number}: {line[:300]}")
        shown += 1
        if shown >= 120:
            print("[log] ... timeline truncated at 120 lines")
            break

counts = collections.Counter()
for line in lines:
    if "paint keep (scroll)" in line:
        counts["Rune paint keep (scroll) warnings"] += 1
    if "system timeout 3" in line:
        counts["libunwindstack system timeout 3 lines"] += 1
    for marker, label in [
        ("APP_SCOUT_WARNING", "MIUIScout APP_SCOUT_WARNING"),
        ("APP_SCOUT_HANG", "MIUIScout APP_SCOUT_HANG"),
        ("MIUIScout ANR", "MIUIScout ANR"),
        ("FATAL EXCEPTION", "FATAL EXCEPTION"),
        ("NoClassDefFoundError", "NoClassDefFoundError"),
        ("UnsatisfiedLinkError", "UnsatisfiedLinkError"),
        ("OutOfMemoryError", "OutOfMemoryError"),
        ("MotionEvent", "MotionEvent"),
        ("KeyEvent", "KeyEvent"),
    ]:
        if marker in line:
            counts[label] += 1
print("\n[log] signal counts:")
if counts:
    for label, count in counts.most_common():
        print(f"  {label}: {count}")
else:
    print("  (none matched)")

rune_messages = collections.Counter(
    re.sub(r"^.*?Rune\s+:\s*", "", line)
    for line in lines
    if re.search(r"\bRune\s+:", line)
)
if rune_messages:
    print("\n[log] Rune log samples (deduplicated):")
    for message, count in rune_messages.most_common(8):
        print(f"  x{count}: {message[:220]}")
PY
