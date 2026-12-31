#!/usr/bin/env python3
"""Helpers for pre-registered steering-doc ablation experiments.

Subcommands:
  self-test                 run built-in unit tests
  blind --spec JSON --out DIR
                            create shuffled anonymized patches (patch-NN.diff) + mapping.json
  report --runs JSON --out FILE
                            aggregate run records, medians, and elimination decision
"""

from __future__ import annotations

import argparse
import json
import random
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


class AblationError(Exception):
    pass


def strip_patch_metadata(diff: str) -> str:
    lines = []
    for line in diff.splitlines():
        if line.startswith("index ") or line.startswith("Binary files "):
            continue
        lines.append(line)
    return "\n".join(lines) + ("\n" if lines else "")


def read_session(path: Path) -> dict:
    data = json.loads(path.read_text(encoding="utf-8"))
    info = data.get("info", {})
    tokens = info.get("tokens", {})
    time = info.get("time", {})
    reads: list[str] = []
    for message in data.get("messages", []):
        if not isinstance(message, dict):
            continue
        content = message.get("content", [])
        if not isinstance(content, list):
            continue
        for part in content:
            if not isinstance(part, dict) or part.get("type") != "tool":
                continue
            if part.get("name") not in ("read", "read_file"):
                continue
            inp = part.get("state", {}).get("input", {}) or {}
            value = inp.get("path") or inp.get("filePath") or inp.get("file_path")
            if value and value not in reads:
                reads.append(value)
    return {
        "input_tokens": int(tokens.get("input", 0)),
        "output_tokens": int(tokens.get("output", 0)),
        "reasoning_tokens": int(tokens.get("reasoning", 0)),
        "cache_read_tokens": int(tokens.get("cache", {}).get("read", 0)),
        "cost_usd": float(info.get("cost", 0.0)),
        "duration_s": round((time.get("idle", 0) - time.get("created", 0)) / 1000.0, 1),
        "reads": reads,
    }


def median(values: list[float]) -> float:
    if not values:
        raise AblationError("median of empty list")
    ordered = sorted(values)
    mid = len(ordered) // 2
    if len(ordered) % 2:
        return float(ordered[mid])
    return (ordered[mid - 1] + ordered[mid]) / 2.0


def build_blind(spec_path: Path, out_dir: Path, seed: int) -> dict[str, str]:
    spec = json.loads(spec_path.read_text(encoding="utf-8"))
    if not isinstance(spec, dict) or not spec:
        raise AblationError("blind spec must be a non-empty JSON object of name -> {base, head}")
    items = []
    for name, refs in spec.items():
        if not isinstance(refs, dict) or "base" not in refs or "head" not in refs:
            raise AblationError(f"{name}: need base and head refs")
        diff = subprocess.check_output(
            ["git", "diff", f"{refs['base']}..{refs['head']}", "--", "src", "tests"],
            cwd=ROOT,
            text=True,
            errors="replace",
        )
        items.append((name, strip_patch_metadata(diff)))
    random.Random(seed).shuffle(items)
    out_dir.mkdir(parents=True, exist_ok=True)
    mapping = {}
    for index, (name, patch) in enumerate(items, 1):
        patch_name = f"patch-{index:02d}"
        (out_dir / f"{patch_name}.diff").write_text(patch, encoding="utf-8")
        mapping[patch_name] = name
    (out_dir / "mapping.json").write_text(json.dumps(mapping, indent=2) + "\n", encoding="utf-8")
    return mapping


def build_report(runs_path: Path, out_path: Path, threshold: float = 2.0) -> dict:
    raw = json.loads(runs_path.read_text(encoding="utf-8"))
    records = raw.get("runs", raw) if isinstance(raw, dict) else raw
    if not isinstance(records, list) or not records:
        raise AblationError("runs JSON must be a non-empty list")
    rows = []
    for record in records:
        session = record.get("session")
        session_data = read_session(Path(session)) if session else {}
        auto_score = float(record.get("auto_score", 0))
        review_score = float(record.get("review_score", 0))
        rows.append(
            {
                "name": record["name"],
                "group": record["group"],
                "auto_score": auto_score,
                "review_score": review_score,
                "total": auto_score + review_score,
                **{k: record.get(k, session_data.get(k)) for k in (
                    "input_tokens",
                    "output_tokens",
                    "cost_usd",
                    "duration_s",
                )},
            }
        )
    groups: dict[str, list[dict]] = {}
    for row in rows:
        groups.setdefault(row["group"], []).append(row)
    medians = {g: median([r["total"] for r in group]) for g, group in groups.items()}
    if "C" not in medians:
        raise AblationError("report requires group C as the baseline")
    decisions = {}
    for group in sorted(groups):
        if group == "C":
            continue
        delta = medians[group] - medians["C"]
        decisions[group] = {
            "median": medians[group],
            "delta_vs_C": delta,
            "keep": delta >= threshold,
        }
    lines = [
        "| Group | Run | Auto | Blind | Total | Input tokens | Output tokens | Cost | Seconds |",
        "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for row in rows:
        lines.append(
            f"| {row['group']} | {row['name']} | {row['auto_score']:g} | "
            f"{row['review_score']:g} | {row['total']:g} | "
            f"{row.get('input_tokens', '')} | {row.get('output_tokens', '')} | "
            f"{row.get('cost_usd', '')} | {row.get('duration_s', '')} |"
        )
    lines.append("")
    for group, value in sorted(medians.items()):
        lines.append(f"- Median total {group}: {value:g}")
    for group, decision in decisions.items():
        action = "keep" if decision["keep"] else "delete"
        lines.append(
            f"- {group} vs C: delta={decision['delta_vs_C']:g} "
            f"(threshold {threshold:g}) -> {action}"
        )
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    result = {"medians": medians, "decisions": decisions, "rows": rows}
    out_path.with_suffix(".json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    return result


def self_test() -> None:
    patch = "index abc..def 100644\n--- a/src/a.rs\n+++ b/src/a.rs\n+fn x() {}\nBinary files a/x.png and b/x.png differ\n"
    cleaned = strip_patch_metadata(patch)
    assert "index " not in cleaned and "Binary files" not in cleaned
    assert "+fn x() {}" in cleaned
    assert median([9, 10, 9]) == 9
    assert median([1, 2, 3, 4]) == 2.5
    with tempfile.TemporaryDirectory() as tmp:
        tmp_path = Path(tmp)
        session = {
            "info": {
                "tokens": {"input": 10, "output": 2, "reasoning": 1, "cache": {"read": 3}},
                "cost": 0.01,
                "time": {"created": 1000, "idle": 3000},
            },
            "messages": [
                {"content": [{"type": "tool", "name": "read", "state": {"input": {"path": "src/a.rs"}}}]}
            ],
        }
        session_path = tmp_path / "s.json"
        session_path.write_text(json.dumps(session), encoding="utf-8")
        parsed = read_session(session_path)
        assert parsed["input_tokens"] == 10 and parsed["duration_s"] == 2.0
        assert parsed["reads"] == ["src/a.rs"]
        runs = []
        for group, score in [("A", 9), ("A", 10), ("B", 10), ("B", 9), ("C", 9), ("C", 9)]:
            runs.append({"name": f"{group}-{score}", "group": group, "auto_score": 8,
                         "review_score": score - 8, "session": str(session_path)})
        runs_path = tmp_path / "runs.json"
        runs_path.write_text(json.dumps({"runs": runs}), encoding="utf-8")
        report = build_report(runs_path, tmp_path / "report.md", threshold=2.0)
        assert report["medians"]["C"] == 9
        assert report["decisions"]["A"]["keep"] is False
        assert report["decisions"]["B"]["keep"] is False
        assert (tmp_path / "report.md").is_file()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="cmd", required=True)
    sub.add_parser("self-test")
    blind = sub.add_parser("blind")
    blind.add_argument("--spec", required=True)
    blind.add_argument("--out", required=True)
    blind.add_argument("--seed", type=int, default=20261231)
    report = sub.add_parser("report")
    report.add_argument("--runs", required=True)
    report.add_argument("--out", required=True)
    report.add_argument("--threshold", type=float, default=2.0)
    args = parser.parse_args()
    try:
        if args.cmd == "self-test":
            self_test()
            print("[rules-ablation] OK: self-test passed")
        elif args.cmd == "blind":
            mapping = build_blind(Path(args.spec), Path(args.out), args.seed)
            print(json.dumps(mapping, indent=2))
        else:
            result = build_report(Path(args.runs), Path(args.out), args.threshold)
            print(json.dumps({"medians": result["medians"], "decisions": result["decisions"]}, indent=2))
    except (AblationError, OSError, subprocess.CalledProcessError) as error:
        print(f"[rules-ablation] FAIL: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
