#!/usr/bin/env bash
# List or remove stale AMarkdown cargo target directories under /tmp/opencode.
# Default is a read-only report. --yes deletes every amarkdown-target-* except the current
# target. --all also deletes the current target (do not run while a build is active).
# Also runs `git worktree prune` and reports registered worktrees when deleting.
set -euo pipefail

cd "$(dirname "$0")/.."

yes=0
all=0
for arg in "$@"; do
  case "$arg" in
    --yes) yes=1 ;;
    --all) all=1 ;;
    -h|--help)
      echo "Usage: $0 [--yes] [--all]"
      echo "  (no args)  print target dirs and registered worktrees"
      echo "  --yes      delete all /tmp/opencode/amarkdown-target-* except the current target"
      echo "  --all      delete all those targets including the current one"
      exit 0
      ;;
    *)
      echo "unknown argument: $arg" >&2
      exit 2
      ;;
  esac
done

name="$(basename "$PWD")"
name="${name//[^A-Za-z0-9_.-]/_}"
current="${CARGO_TARGET_DIR:-/tmp/opencode/amarkdown-target-${name:-check}}"
root="/tmp/opencode"

printf 'Current target: %s\n' "$current"
printf 'Registered worktrees:\n'
git worktree list || true

shopt -s nullglob
targets=("$root"/amarkdown-target-*)
if [[ ${#targets[@]} -eq 0 ]]; then
  printf 'No %s/amarkdown-target-* directories found.\n' "$root"
  exit 0
fi

printf '\nTarget directories:\n'
for d in "${targets[@]}"; do
  [[ -d "$d" ]] || continue
  size="$(du -sh "$d" 2>/dev/null | awk '{print $1}')"
  marker=""
  if [[ "$d" == "$current" ]]; then marker=" (current)"; fi
  printf '  %-6s %s%s\n' "$size" "$d" "$marker"
done

if [[ "$yes" -eq 0 && "$all" -eq 0 ]]; then
  printf '\nDry run only — set CARGO_TARGET_DIR to mark the active target, or re-run with --yes/--all to clean.\n'
  exit 0
fi

for d in "${targets[@]}"; do
  [[ -d "$d" ]] || continue
  if [[ "$all" -eq 0 && "$d" == "$current" ]]; then
    printf 'keep %s (current)\n' "$d"
    continue
  fi
  printf 'remove %s (%s)\n' "$d" "$(du -sh "$d" 2>/dev/null | awk '{print $1}')"
  rm -rf -- "$d"
done

git worktree prune -v || true
printf '\nWorktrees after prune:\n'
git worktree list || true
printf 'Old registered worktrees whose directories still exist can be removed with `git worktree remove <path>`.\n'
df -h "$root" | tail -1 || true
