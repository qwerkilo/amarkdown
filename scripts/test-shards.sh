#!/usr/bin/env bash
# Run the integration test suite in independent shards.
#
# The heavy theme/golden tests live in separate test binaries so they can be run
# on their own or across parallel CI/local shards:
#   light            lib + all non-theme integration tests
#   theme-snapshots  headless_theme_snapshots (208 golden PNG baselines)
#   theme-matrix     headless_theme_matrix (all-theme/font/viewport matrices)
#   theme-study      headless_theme (Study palette/token/runtime tests)
#   theme-motion     headless_theme_motion
#   theme-picker     headless_theme_picker
#   theme-editor     headless_theme_editor
#   theme-files      headless_theme_files
#   theme-instant    headless_theme_instant_integration
#
# Usage:
#   bash scripts/test-shards.sh [--shard NAME] [--jobs N] [--list]
# Default: all shards, --jobs 1. --jobs N runs shards concurrently (the theme
# shards are CPU-heavy and may contend on a busy host; prefer N=1 for them or
# use separate CI runners).
set -euo pipefail

cd "$(dirname "$0")/.."

shards=(light theme-snapshots theme-matrix theme-study theme-motion theme-picker theme-editor theme-files theme-instant)
selected=()
jobs=1
list=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --shard)
      [[ $# -ge 2 ]] || { echo "--shard needs a name" >&2; exit 2; }
      selected+=("$2"); shift 2 ;;
    --jobs)
      [[ $# -ge 2 ]] || { echo "--jobs needs a positive integer" >&2; exit 2; }
      [[ "$2" =~ ^[1-9][0-9]*$ ]] || { echo "invalid --jobs: $2" >&2; exit 2; }
      jobs="$2"; shift 2 ;;
    --list)
      list=1; shift ;;
    -h|--help)
      sed -n '2,23p' "$0" | sed 's/^# \{0,1\}//'
      exit 0 ;;
    *)
      printf 'unknown argument: %s\n' "$1" >&2
      exit 2 ;;
  esac
done

if [[ "$list" == "1" ]]; then
  printf '%s\n' "${shards[@]}"
  exit 0
fi

if [[ ${#selected[@]} -eq 0 ]]; then
  selected=("${shards[@]}")
fi
for name in "${selected[@]}"; do
  found=0
  for known in "${shards[@]}"; do
    [[ "$name" == "$known" ]] && found=1
  done
  if [[ "$found" != "1" ]]; then
    printf 'unknown shard: %s (use --list)\n' "$name" >&2
    exit 2
  fi
done

offline=()
if [[ "${CHECK_ONLINE:-0}" != "1" ]]; then
  offline=(--offline)
fi

run_shard() {
  local name="$1"
  local log="$2"
  {
    printf '[shard:%s] start\n' "$name"
    case "$name" in
      light)
        cargo test "${offline[@]}" --lib
        local file base
        for file in tests/*.rs; do
          base="$(basename "$file" .rs)"
          case "$base" in
            headless_theme*) continue ;;
          esac
          cargo test "${offline[@]}" --test "$base"
        done
        ;;
      theme-snapshots) cargo test "${offline[@]}" --test headless_theme_snapshots ;;
      theme-matrix)    cargo test "${offline[@]}" --test headless_theme_matrix ;;
      theme-study)     cargo test "${offline[@]}" --test headless_theme ;;
      theme-motion)    cargo test "${offline[@]}" --test headless_theme_motion ;;
      theme-picker)    cargo test "${offline[@]}" --test headless_theme_picker ;;
      theme-editor)    cargo test "${offline[@]}" --test headless_theme_editor ;;
      theme-files)     cargo test "${offline[@]}" --test headless_theme_files ;;
      theme-instant)   cargo test "${offline[@]}" --test headless_theme_instant_integration ;;
    esac
    printf '[shard:%s] done\n' "$name"
  } >"$log" 2>&1
}

if [[ "$jobs" == "1" || ${#selected[@]} -eq 1 ]]; then
  for name in "${selected[@]}"; do
    log="$(mktemp "${TMPDIR:-/tmp}/amarkdown-shard-${name}.XXXXXX")"
    if ! run_shard "$name" "$log"; then
      cat "$log" >&2
      rm -f "$log"
      exit 1
    fi
    tail -n 2 "$log"
    rm -f "$log"
  done
  exit 0
fi

tmp="$(mktemp -d "${TMPDIR:-/tmp}/amarkdown-shards.XXXXXX")"
pids=()
names=()
for name in "${selected[@]}"; do
  log="$tmp/$name.log"
  run_shard "$name" "$log" &
  pids+=("$!")
  names+=("$name")
done
status=0
for i in "${!pids[@]}"; do
  if ! wait "${pids[$i]}"; then
    status=1
    printf '[shard:%s] FAILED\n' "${names[$i]}" >&2
    cat "$tmp/${names[$i]}.log" >&2
  else
    tail -n 2 "$tmp/${names[$i]}.log"
  fi
done
rm -rf "$tmp"
exit "$status"
