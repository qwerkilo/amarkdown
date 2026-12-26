#!/usr/bin/env bash
# Mutation testing helper for AMarkdown.
#
# Runs cargo-mutants (27.1.0) over five pure-logic modules by default:
#   src/outline.rs  src/find.rs  src/format.rs  src/stats.rs  src/settings.rs
# The killed ratio (>=80% target) is report-only and never blocks PRs.
#
# Usage:
#   bash scripts/mutants.sh [--file GLOB]... [--shard M/N] [--output-dir DIR] [--report FILE]
#
# --file filters the mutated files (repeatable; replaces the default five-module list).
# --shard runs one cargo-mutants shard (e.g. 1/4).
# --output-dir receives cargo-mutants' mutants.out directory (default under CARGO_TARGET_DIR).
# --report sets the JSON summary path (default <output-dir>/mutation-report.json), including
# run commit, counts, killed ratio and the survived (missed) mutant list.
set -euo pipefail

cd "$(dirname "$0")/.."

files=()
shard=""
output_dir=""
report=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --file)
      [[ $# -ge 2 ]] || { echo "--file needs a glob/path argument" >&2; exit 2; }
      files+=("$2")
      shift 2
      ;;
    --shard)
      [[ $# -ge 2 ]] || { echo "--shard needs M/N" >&2; exit 2; }
      shard="$2"
      shift 2
      ;;
    --output-dir)
      [[ $# -ge 2 ]] || { echo "--output-dir needs a directory" >&2; exit 2; }
      output_dir="$2"
      shift 2
      ;;
    --report)
      [[ $# -ge 2 ]] || { echo "--report needs a file" >&2; exit 2; }
      report="$2"
      shift 2
      ;;
    -h|--help)
      sed -n '2,15p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      printf 'unknown argument: %s\n' "$1" >&2
      exit 2
      ;;
  esac
done

if [[ -n "$shard" && ! "$shard" =~ ^[0-9]+/[0-9]+$ ]]; then
  printf 'invalid --shard %q (expected M/N, e.g. 1/4)\n' "$shard" >&2
  exit 2
fi

if [[ ${#files[@]} -eq 0 ]]; then
  files=(
    src/outline.rs
    src/find.rs
    src/format.rs
    src/stats.rs
    src/settings.rs
  )
fi

if [[ -z "$output_dir" ]]; then
  if [[ -n "${MUTANTS_OUTPUT:-}" ]]; then
    output_dir="$MUTANTS_OUTPUT"
  else
    if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
      name="$(basename "$PWD")"
      name="${name//[^A-Za-z0-9_.-]/_}"
      export CARGO_TARGET_DIR="/tmp/opencode/amarkdown-target-${name:-check}"
    fi
    output_dir="${CARGO_TARGET_DIR}/mutants"
  fi
fi
mkdir -p "$output_dir"
report="${report:-$output_dir/mutation-report.json}"
mkdir -p "$(dirname "$report")"

if ! command -v cargo-mutants >/dev/null 2>&1; then
  printf '[skip] mutants: cargo-mutants not found (expected 27.1.0; it has no prebuilt aarch64 Linux binary, so build from source or run on x86_64 CI)\n' >&2
  if [[ "${STRICT:-0}" == "1" || "${CI:-0}" == "1" ]]; then
    exit 1
  fi
  exit 0
fi
if ! cargo mutants --version >/dev/null 2>&1; then
  printf '[skip] mutants: cargo mutants subcommand is not runnable\n' >&2
  if [[ "${STRICT:-0}" == "1" || "${CI:-0}" == "1" ]]; then
    exit 1
  fi
  exit 0
fi

outcomes_dir="$output_dir/mutants.out"
outcomes_file="$outcomes_dir/outcomes.json"
rm -rf "$outcomes_dir"

args=(mutants --output "$output_dir" --no-times)
for file in "${files[@]}"; do
  args+=(--file "$file")
done
if [[ -n "$shard" ]]; then
  args+=(--shard "$shard")
fi

printf '[mutants] output-dir=%s\n' "$output_dir"
printf '[mutants] files=%s\n' "${files[*]}"
[[ -n "$shard" ]] && printf '[mutants] shard=%s\n' "$shard"

set +e
cargo "${args[@]}"
cmd_rc=$?
set -e

if [[ ! -f "$outcomes_file" ]]; then
  printf '[error] mutants: cargo-mutants produced no %s (exit %s)\n' "$outcomes_file" "$cmd_rc" >&2
  if [[ "$cmd_rc" -ne 0 ]]; then
    exit "$cmd_rc"
  fi
  exit 1
fi

commit="$(git rev-parse HEAD 2>/dev/null || echo unknown)"
python3 - "$outcomes_file" "$report" "$shard" "$commit" "${files[@]}" "$cmd_rc" <<'PY'
import json
import sys

outcomes_path, report_path, shard, commit, *rest = sys.argv[1:]
cmd_rc = int(rest[-1])
files = rest[:-1]
with open(outcomes_path, encoding="utf-8") as handle:
    data = json.load(handle)
total = int(data.get("total_mutants", 0))
caught = int(data.get("caught", 0))
missed = int(data.get("missed", 0))
timeout = int(data.get("timeout", 0))
unviable = int(data.get("unviable", 0))
success = int(data.get("success", 0))
percent = (caught / total * 100.0) if total else 0.0
target = 80.0
survived = []
for outcome in data.get("outcomes", []):
    if not isinstance(outcome, dict) or outcome.get("summary") != "MissedMutant":
        continue
    scenario = outcome.get("scenario", {})
    name = None
    if isinstance(scenario, dict):
        mutant = scenario.get("Mutant")
        if isinstance(mutant, dict):
            name = mutant.get("name")
        elif isinstance(mutant, str):
            name = mutant
    survived.append(name or json.dumps(scenario, sort_keys=True, ensure_ascii=False))
report = {
    "tool": "cargo-mutants",
    "version": data.get("cargo_mutants_version"),
    "commit": commit,
    "files": files,
    "shard": shard or None,
    "total_mutants": total,
    "caught": caught,
    "missed": missed,
    "timeout": timeout,
    "unviable": unviable,
    "success": success,
    "killed_percent": round(percent, 2),
    "target_percent": target,
    "target_met": percent >= target,
    "survived": survived,
    "cargo_exit_code": cmd_rc,
    "outcomes_path": outcomes_path,
}
with open(report_path, "w", encoding="utf-8") as handle:
    json.dump(report, handle, indent=2, ensure_ascii=False)
    handle.write("\n")
print(
    f"[mutants] total={total} killed={caught} ({percent:.1f}%) "
    f"missed={missed} timeout={timeout} unviable={unviable} success={success}"
)
print(f"[mutants] killed target >= {target:.0f}% (report-only): {'MET' if percent >= target else 'BELOW TARGET'}")
print(f"[mutants] commit={commit} survived={len(survived)}")
print(f"[mutants] report: {report_path}")
PY

# Exit codes 0/2/3 all mean the mutant run produced a valid outcomes file; a low kill ratio or
# missed mutants are report-only (never a PR blocker). Baseline failures and internal errors fail.
if [[ "$cmd_rc" -eq 0 || "$cmd_rc" -eq 2 || "$cmd_rc" -eq 3 ]]; then
  exit 0
fi
exit "$cmd_rc"
