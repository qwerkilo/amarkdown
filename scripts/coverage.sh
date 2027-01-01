#!/usr/bin/env bash
# Coverage gate for AMarkdown core logic modules.
#
# Generates an LCOV profile with cargo-llvm-cov (using the pinned Rust 1.99.1 toolchain and its
# matching llvm-tools-preview LLVM 23 tools) and requires >=80% line coverage for 26 core modules
# (25 executable modules; wire.rs is explicitly N/A: constants only):
#   blocks block_index instant outline find format stats settings images wire saf files session
#   theme_file theme_motion document_index app surface library_session theme theme_builtin
#   theme_editor image_session image_picker root share
#
# Missing cargo-llvm-cov or llvm-tools-preview is reported as an explicit [skip] (exit 0) locally,
# but fails with STRICT=1 or CI=1. Use --lcov-only to generate/reuse LCOV without the threshold.
# Use --fast to skip only the 208-PNG golden snapshot test while still enforcing the module
# coverage thresholds (inner loop; full run before release).
# Environment overrides: LLVM_COV, LLVM_PROFDATA, LLVM_TOOLS_DIR, COVERAGE_OUT, STRICT.
set -euo pipefail

cd "$(dirname "$0")/.."

lcov_only=0
fast=0
for arg in "$@"; do
  case "$arg" in
    --lcov-only) lcov_only=1 ;;
    --fast) fast=1 ;;
    -h|--help)
      sed -n '2,15p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      printf 'unknown argument: %s\n' "$arg" >&2
      exit 2
      ;;
  esac
done

fail_missing() {
  printf '[skip] coverage: %s\n' "$*" >&2
  if [[ "${STRICT:-0}" == "1" || "${CI:-0}" == "1" ]]; then
    exit 1
  fi
  exit 0
}

command -v cargo-llvm-cov >/dev/null 2>&1 \
  || fail_missing "cargo-llvm-cov not found (cargo install cargo-llvm-cov --version 0.9.4)"
cargo llvm-cov --version >/dev/null 2>&1 \
  || fail_missing "cargo llvm-cov subcommand is not runnable"

# Locate matching LLVM tools. Prefer explicit overrides, then an extracted llvm-tools dir, then
# the active Rust toolchain sysroot (rustup component: llvm-tools-preview).
if [[ -n "${LLVM_COV:-}" || -n "${LLVM_PROFDATA:-}" ]]; then
  if [[ ! -x "${LLVM_COV:-}" || ! -x "${LLVM_PROFDATA:-}" ]]; then
    fail_missing "both LLVM_COV and LLVM_PROFDATA must be executable paths (set both to LLVM 23 tools)"
  fi
elif [[ -n "${LLVM_TOOLS_DIR:-}" ]]; then
  if [[ -x "$LLVM_TOOLS_DIR/llvm-cov" && -x "$LLVM_TOOLS_DIR/llvm-profdata" ]]; then
    export LLVM_COV="$LLVM_TOOLS_DIR/llvm-cov"
    export LLVM_PROFDATA="$LLVM_TOOLS_DIR/llvm-profdata"
  else
    fail_missing "LLVM_TOOLS_DIR=$LLVM_TOOLS_DIR lacks executable llvm-cov/llvm-profdata"
  fi
else
  rustc_version="$(rustc --version 2>/dev/null || echo 'rustc unavailable')"
  sysroot="$(rustc --print sysroot 2>/dev/null || true)"
  host="$(rustc -vV 2>/dev/null | sed -n 's/^host: //p' || true)"
  llvm_bin="$sysroot/lib/rustlib/$host/bin"
  if [[ -n "$sysroot" && -n "$host" && -x "$llvm_bin/llvm-cov" && -x "$llvm_bin/llvm-profdata" ]]; then
    export LLVM_COV="$llvm_bin/llvm-cov"
    export LLVM_PROFDATA="$llvm_bin/llvm-profdata"
  else
    fail_missing "llvm-tools-preview LLVM 23 tools not found for $rustc_version (rustup component add llvm-tools-preview --toolchain 1.99.1, or set LLVM_COV/LLVM_PROFDATA or LLVM_TOOLS_DIR)"
  fi
fi

if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
  name="$(basename "$PWD")"
  name="${name//[^A-Za-z0-9_.-]/_}"
  export CARGO_TARGET_DIR="/tmp/opencode/amarkdown-target-${name:-check}"
fi
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-5}"
out="${COVERAGE_OUT:-$CARGO_TARGET_DIR/coverage}"
mkdir -p "$CARGO_TARGET_DIR" "$out"
lcov="$out/lcov.info"

printf '[coverage] cargo-llvm-cov %s\n' "$(cargo llvm-cov --version)"
printf '[coverage] llvm-cov=%s\n' "$LLVM_COV"
printf '[coverage] target=%s\n' "$CARGO_TARGET_DIR"
printf '[coverage] lcov=%s\n' "$lcov"
report="$out/coverage-report.md"

cov_args=(--lcov --output-path "$lcov")
if [[ "$fast" == "1" ]]; then
  printf '[coverage] fast mode: skipping theme_snapshot_baselines_match_png_and_tree (thresholds still enforced)\n'
  cov_args+=(-- --skip theme_snapshot_baselines_match_png_and_tree)
fi
if [[ "${CHECK_ONLINE:-0}" == "1" || "${CI:-0}" == "1" ]]; then
  cargo llvm-cov "${cov_args[@]}"
else
  cargo llvm-cov --offline "${cov_args[@]}"
fi

if [[ "$lcov_only" == "1" ]]; then
  printf '[coverage] LCOV only (threshold check and report skipped): %s\n' "$lcov"
  exit 0
fi

python3 - "$lcov" "$report" <<'PY'
import os
import sys

lcov_path, report_path = sys.argv[1], sys.argv[2]
targets = [
    "blocks", "block_index", "outline", "find", "format", "stats", "settings",
    "images", "wire", "saf", "files", "session", "theme_file", "theme_motion",
    "document_index", "instant", "app", "surface", "library_session", "theme",
    "theme_builtin", "theme_editor", "image_session", "image_picker", "root", "share",
]
threshold = 80.0
allowed_no_code = {"wire"}

# Map target module -> {line: hit_count} across SF records.
records = {}
current = None
with open(lcov_path, encoding="utf-8", errors="replace") as handle:
    for raw in handle:
        line = raw.strip()
        if line.startswith("SF:"):
            path = line[3:].replace("\\", "/")
            base = path.rsplit("/", 1)[-1]
            module = base[:-3] if base.endswith(".rs") else None
            if module in targets and "/src/" in f"/{path}":
                current = module
                records.setdefault(module, {})
            else:
                current = None
        elif line.startswith("DA:") and current is not None:
            parts = line[3:].split(",")
            if len(parts) >= 2:
                try:
                    number = int(parts[0])
                    hits = int(parts[1])
                except ValueError:
                    continue
                old = records[current].get(number, 0)
                records[current][number] = max(old, hits)
        elif line == "end_of_record":
            current = None

def ranges(numbers):
    out = []
    start = prev = None
    for n in sorted(numbers):
        if start is None:
            start = prev = n
        elif n == prev + 1:
            prev = n
        else:
            out.append(f"{start}" if start == prev else f"{start}-{prev}")
            start = prev = n
    if start is not None:
        out.append(f"{start}" if start == prev else f"{start}-{prev}")
    return ", ".join(out)

failed = []
report_lines = [
    "# AMarkdown coverage summary",
    "",
    f"- lcov: `{lcov_path}`",
    f"- threshold: {threshold:.1f}% line coverage",
    "",
    "| Module | Status | Line coverage | Covered/Total |",
    "| --- | --- | ---: | ---: |",
]
print("==> Line coverage (threshold 80.0%)")
for module in targets:
    lines = records.get(module, {})
    total = len(lines)
    covered = sum(1 for hits in lines.values() if hits > 0)
    percent = (covered / total * 100.0) if total else 0.0
    if total == 0 and module in allowed_no_code and os.path.exists(f"src/{module}.rs"):
        print(f"  [N/A] src/{module}.rs: no executable lines (documented constants-only exception)")
        report_lines.append(f"| `src/{module}.rs` | N/A (no executable lines) | — | 0/0 |")
        continue
    status = "OK" if total and percent >= threshold else "LOW"
    print(f"  [{status:3}] src/{module}.rs: {percent:6.2f}% ({covered}/{total} lines)")
    report_lines.append(f"| `src/{module}.rs` | {status} | {percent:.2f}% | {covered}/{total} |")
    if status == "LOW":
        uncovered = [n for n, hits in lines.items() if hits == 0]
        if total == 0:
            detail = "no DA records for this module (missing/truncated LCOV or coverage misconfiguration)"
        elif uncovered:
            detail = f"uncovered lines: {ranges(uncovered)}"
        else:
            detail = "below threshold"
        failed.append(f"src/{module}.rs below {threshold:.1f}% ({percent:.2f}%, {covered}/{total}): {detail}")

enforced = len(targets) - len(allowed_no_code)
if failed:
    report_lines.extend(["", "## Failures", ""])
    report_lines.extend(f"- {item}" for item in failed)
else:
    report_lines.extend(
        ["", f"Result: OK — {enforced} executable modules ≥ {threshold:.1f}% "
             f"({', '.join(sorted(allowed_no_code))}.rs is N/A: no executable lines)."]
    )
with open(report_path, "w", encoding="utf-8") as handle:
    handle.write("\n".join(report_lines) + "\n")
print(f"[coverage] report: {report_path}")

if failed:
    print("\n[coverage] FAILED:", file=sys.stderr)
    for item in failed:
        print(f"  - {item}", file=sys.stderr)
    sys.exit(1)
print(f"\n[coverage] OK: {enforced} executable core modules >= {threshold:.1f}% line coverage (wire.rs N/A: no executable lines)")
PY
