#!/usr/bin/env bash
# Build the signed release APK and optionally publish a GitHub release.
#
# Usage:
#   bash scripts/release.sh [--version X.Y.Z] [--publish] [--notes-file FILE]
#
# Without --publish this only bumps (when --version is given), builds and verifies
# the signed APK, and copies it to /tmp/opencode/amarkdown-v<version>-arm64-v8a.apk.
set -euo pipefail

cd "$(dirname "$0")/.."

version=""
publish=0
notes_file=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --version)
      [[ $# -ge 2 ]] || { echo "--version needs X.Y.Z" >&2; exit 2; }
      version="$2"; shift 2 ;;
    --publish) publish=1; shift ;;
    --notes-file)
      [[ $# -ge 2 ]] || { echo "--notes-file needs a path" >&2; exit 2; }
      notes_file="$2"; shift 2 ;;
    -h|--help)
      sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//'
      exit 0 ;;
    *)
      printf 'unknown argument: %s\n' "$1" >&2; exit 2 ;;
  esac
done

if [[ -n "$version" ]]; then
  python3 scripts/bump-version.py "$version"
fi
python3 scripts/check-version.py
python3 scripts/test_apk_build.py >/dev/null

bash scripts/build-apk-debug.sh --clean-target

current_version="$(python3 - <<'PY'
import re
from pathlib import Path
text = Path('Cargo.toml').read_text(encoding='utf-8')
m = re.search(r'(?ms)^\[package\].*?^version\s*=\s*"([^"]+)"', text)
print(m.group(1) if m else '')
PY
)"
[[ -n "$current_version" ]] || { echo "cannot read Cargo.toml version" >&2; exit 1; }

apk="/mnt/sdcard/Download/amarkdown-debug.apk"
asset_dir="/tmp/opencode"
asset="$asset_dir/amarkdown-v${current_version}-arm64-v8a.apk"
cp "$apk" "$asset"
sha="$(sha256sum "$asset" | awk '{print $1}')"
size="$(stat -c '%s' "$asset")"
printf '[release] version=%s size=%s sha256=%s asset=%s\n' "$current_version" "$size" "$sha" "$asset"

if [[ "$publish" -eq 1 ]]; then
  if [[ -n "$(git status --porcelain)" ]]; then
    echo "[release] FAIL: working tree is not clean; commit version changes before publishing" >&2
    exit 1
  fi
  tag="v${current_version}"
  if [[ -z "$notes_file" ]]; then
    notes_file="$(mktemp /tmp/opencode/amarkdown-release-notes.XXXXXX)"
    cat >"$notes_file" <<EOF
# AMarkdown ${tag} (Android)

- Asset: \`amarkdown-${tag}-arm64-v8a.apk\`
- Architecture: \`arm64-v8a\`
- Minimum Android: Android 8.0 (API 26)
- Size: ${size} bytes
- SHA-256: \`${sha}\`
EOF
  fi
  git push origin main
  if git rev-parse "$tag" >/dev/null 2>&1; then
    git push origin "$tag"
  else
    git tag -a "$tag" -m "AMarkdown ${tag}"
    git push origin "$tag"
  fi
  gh release create "$tag" "$asset" --title "AMarkdown ${tag} (Android)" --notes-file "$notes_file" --clobber
  gh release view "$tag" --json url,tagName,name,assets
else
  printf '[release] local artifact ready; pass --publish to create/push GitHub release %s\n' "v${current_version}"
fi
