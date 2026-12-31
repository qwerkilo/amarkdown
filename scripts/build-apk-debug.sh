#!/usr/bin/env bash
# Build, package, NP-sign and verify a debug AMarkdown APK on this host.
# Delegates to scripts/apk-build.py (Python 3, standard library only).
# Usage: bash scripts/build-apk-debug.sh [--no-sign] [--output PATH] [--clean-target|--keep-target] [--help]
set -euo pipefail

cd "$(dirname "$0")/.."
exec python3 scripts/apk-build.py "$@"
