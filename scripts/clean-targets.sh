#!/usr/bin/env bash
# List or remove stale AMarkdown cargo target directories under /tmp/opencode.
# Default is a read-only report. --yes deletes every amarkdown-target-* except the current
# target. --all also deletes the current target (do not run while a build is active).
# --auto also removes clean, already-merged ticket worktrees and their target dirs.
# --check fails when free space is below DISK_MIN_FREE_MB (default 1024).
set -euo pipefail

cd "$(dirname "$0")/.."

yes=0
all=0
auto=0
check=0
for arg in "$@"; do
  case "$arg" in
    --yes) yes=1 ;;
    --all) all=1 ;;
    --auto) auto=1; yes=1 ;;
    --check) check=1 ;;
    -h|--help)
      echo "Usage: $0 [--yes] [--all] [--auto] [--check]"
      echo "  (no args)  print target dirs and registered worktrees"
      echo "  --yes      delete all /tmp/opencode/amarkdown-target-* except the current target"
      echo "  --all      delete all those targets including the current one"
      echo "  --auto     like --yes, plus remove clean merged worktrees and their targets"
      echo "  --check    fail when free space is below DISK_MIN_FREE_MB (default 1024)"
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
root="${AMARKDOWN_TARGET_ROOT:-/tmp/opencode}"
mkdir -p "$root" 2>/dev/null || true

if [[ "$check" -eq 1 ]]; then
  free_mb="$(df -Pm "$root" 2>/dev/null | awk 'NR==2 {print $4}')"
  free_mb="${free_mb:-0}"
  threshold="${DISK_MIN_FREE_MB:-1024}"
  printf '[disk] free=%sMB threshold=%sMB root=%s\n' "$free_mb" "$threshold" "$root"
  if [[ "$free_mb" -lt "$threshold" ]]; then
    printf '[disk] FAIL: free space below threshold; run: bash scripts/clean-targets.sh --auto\n' >&2
    exit 1
  fi
  exit 0
fi

printf 'Current target: %s\n' "$current"
printf 'Registered worktrees:\n'
git worktree list || true

shopt -s nullglob
targets=("$root"/amarkdown-target-*)
if [[ ${#targets[@]} -eq 0 ]]; then
  printf 'No %s/amarkdown-target-* directories found.\n' "$root"
else
  printf '\nTarget directories:\n'
  for d in "${targets[@]}"; do
    [[ -d "$d" ]] || continue
    size="$(du -sh "$d" 2>/dev/null | awk '{print $1}')"
    marker=""
    if [[ "$d" == "$current" ]]; then marker=" (current)"; fi
    printf '  %-6s %s%s\n' "$size" "$d" "$marker"
  done
fi

if [[ "$yes" -eq 0 && "$all" -eq 0 ]]; then
  printf '\nDry run only — set CARGO_TARGET_DIR to mark the active target, or re-run with --yes/--all/--auto to clean.\n'
  exit 0
fi

if [[ "$auto" -eq 1 ]]; then
  main_root="$(git worktree list --porcelain 2>/dev/null | awk '/^worktree /{print $2; exit}')"
  if [[ -n "$main_root" && -d "$main_root" ]]; then
    while IFS= read -r path; do
      [[ -n "$path" && "$path" != "$main_root" && "$path" != "$(pwd -P)" ]] || continue
      [[ -d "$path" ]] || continue
      branch="$(git -C "$path" branch --show-current 2>/dev/null || true)"
      [[ -n "$branch" ]] || continue
      if [[ -n "$(git -C "$path" status --porcelain 2>/dev/null || true)" ]]; then
        printf 'keep worktree %s (dirty)\n' "$path"
        continue
      fi
      if git -C "$main_root" merge-base --is-ancestor "$branch" main 2>/dev/null \
        || git -C "$main_root" merge-base --is-ancestor "$branch" HEAD 2>/dev/null; then
        printf 'remove worktree %s (%s, merged and clean)\n' "$path" "$branch"
        git worktree remove "$path" || true
        git -C "$main_root" branch -d "$branch" >/dev/null 2>&1 || true
      fi
    done < <(git worktree list --porcelain 2>/dev/null | awk '/^worktree /{print $2}')
  fi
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
