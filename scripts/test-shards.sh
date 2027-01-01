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
# Test binaries are built once with `cargo test --no-run` and then executed
# directly, so parallel shards do not contend on cargo's target lock.
#
# Usage:
#   bash scripts/test-shards.sh [--shard NAME] [--jobs N] [--list]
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
      sed -n '2,25p' "$0" | sed 's/^# \{0,1\}//'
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
locked=()
if [[ "${CI:-0}" == "1" ]]; then
  locked=(--locked)
fi

targets_for_shard() {
  local name="$1"
  case "$name" in
    light)
      printf '%s\n' lib
      local file base
      for file in tests/*.rs; do
        base="$(basename "$file" .rs)"
        case "$base" in
          headless_theme*) continue ;;
        esac
        printf '%s\n' "$base"
      done
      ;;
    theme-snapshots) printf '%s\n' headless_theme_snapshots ;;
    theme-matrix)    printf '%s\n' headless_theme_matrix ;;
    theme-study)     printf '%s\n' headless_theme ;;
    theme-motion)    printf '%s\n' headless_theme_motion ;;
    theme-picker)    printf '%s\n' headless_theme_picker ;;
    theme-editor)    printf '%s\n' headless_theme_editor ;;
    theme-files)     printf '%s\n' headless_theme_files ;;
    theme-instant)   printf '%s\n' headless_theme_instant_integration ;;
  esac
}

# Build all selected target binaries once. JSON compiler-artifact messages tell us
# exactly which executable belongs to each target, avoiding a cargo lock per shard.
declare -A bins=()
build_log="$(mktemp "${TMPDIR:-/tmp}/amarkdown-shards-build.XXXXXX")"
build_json="$(mktemp "${TMPDIR:-/tmp}/amarkdown-shards-build-json.XXXXXX")"
build_args=(--no-run --message-format=json)
need_lib=0
declare -A need_test=()
for shard in "${selected[@]}"; do
  while IFS= read -r target; do
    if [[ "$target" == "lib" ]]; then
      need_lib=1
    else
      need_test["$target"]=1
    fi
  done < <(targets_for_shard "$shard")
done
if [[ "$need_lib" == "1" ]]; then
  build_args+=(--lib)
fi
for target in "${!need_test[@]}"; do
  build_args+=(--test "$target")
done
if [[ ${#build_args[@]} -eq 2 ]]; then
  printf 'no test targets selected\n' >&2
  exit 2
fi

printf '[shards] building %s targets...\n' "$((need_lib + ${#need_test[@]}))"
if ! cargo test "${offline[@]}" "${locked[@]}" "${build_args[@]}" >"$build_json" 2>"$build_log"; then
  cat "$build_log" >&2
  rm -f "$build_json" "$build_log"
  exit 1
fi
python3 - "$build_json" > "$build_json.map" <<'PY'
import json, sys
from pathlib import Path
bins = {}
for raw in Path(sys.argv[1]).read_text(encoding="utf-8", errors="replace").splitlines():
    try:
        msg = json.loads(raw)
    except json.JSONDecodeError:
        continue
    if msg.get("reason") != "compiler-artifact" or not msg.get("profile", {}).get("test"):
        continue
    target = msg.get("target", {})
    exe = msg.get("executable")
    if not exe:
        continue
    kinds = target.get("kind", [])
    key = "lib" if "lib" in kinds else target.get("name")
    if key:
        bins[key] = exe
for key, exe in sorted(bins.items()):
    print(f"{key}\t{exe}")
PY
while IFS=$'\t' read -r key exe; do
  [[ -n "$key" && -n "$exe" ]] && bins["$key"]="$exe"
done < "$build_json.map"
rm -f "$build_json" "$build_log" "$build_json.map"
if [[ ${#bins[@]} -eq 0 ]]; then
  printf 'build produced no test binaries\n' >&2
  exit 1
fi

run_shard() {
  local name="$1"
  local log="$2"
  local start=$SECONDS
  local failed=0
  {
    printf '[shard:%s] start\n' "$name"
    while IFS= read -r target; do
      [[ -n "$target" ]] || continue
      local exe="${bins[$target]:-}"
      if [[ -z "$exe" ]]; then
        printf '[shard:%s] missing test binary for target %s\n' "$name" "$target" >&2
        failed=1
        continue
      fi
      printf '[shard:%s] %s\n' "$name" "$target"
      if ! "$exe" 2>&1; then
        failed=1
      fi
    done < <(targets_for_shard "$name")
    if [[ "$failed" != "0" ]]; then
      return 1
    fi
    printf '[shard:%s] done in %ss\n' "$name" "$((SECONDS - start))"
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
    tail -n 3 "$log"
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
    tail -n 3 "$tmp/${names[$i]}.log"
  fi
done
rm -rf "$tmp"
exit "$status"
