#!/usr/bin/env python3
"""Mechanical test-seam and legacy coupling checks for tests/."""

from __future__ import annotations

import json
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASELINE = ROOT / "quality/test-hygiene-baseline.json"
ALLOWED_SUPPLEMENTARY = {
    "common/mod.rs",
    "files_provider.rs",
    "offline_audit.rs",
    "saf_protocol.rs",
    "session_protocol.rs",
    "settings_protocol.rs",
    "theme_file_protocol.rs",
    "theme_motion_protocol.rs",
    "wire_protocol.rs",
    "zh_cn_strings_audit.rs",
}
PATTERNS = {
    "by_key": re.compile(r"\bby_key\s*\("),
    "rt_state": re.compile(r"\brt\.state\b"),
    "private_editor": re.compile(r"\b(?:editor_mut|set_caret|select_range)\s*\("),
    "hex_color": re.compile(r"#[0-9a-fA-F]{6}\b"),
}


class TestHygieneError(Exception):
    pass


def scan(root: Path) -> dict[str, dict[str, int]]:
    tests = root / "tests"
    found: dict[str, dict[str, int]] = {}
    if not tests.is_dir():
        return found
    for path in sorted(tests.rglob("*.rs")):
        rel = path.relative_to(tests).as_posix()
        text = path.read_text(encoding="utf-8")
        if rel == "common/mod.rs" or rel.startswith("common/") or rel in ALLOWED_SUPPLEMENTARY:
            pass
        elif rel.startswith("headless_") and rel.endswith(".rs"):
            if "mod common;" not in text:
                raise TestHygieneError(f"tests/{rel}: headless test must import mod common")
        else:
            raise TestHygieneError(
                f"tests/{rel}: not a headless_*.rs test or allowlisted supplementary test"
            )
        counts = {name: len(pat.findall(text)) for name, pat in PATTERNS.items()}
        counts = {name: value for name, value in counts.items() if value}
        if counts:
            found[f"tests/{rel}"] = counts
    return found


def load_baseline(path: Path) -> dict[str, dict[str, int]]:
    if not path.is_file():
        return {}
    return json.loads(path.read_text(encoding="utf-8"))


def check(root: Path, baseline_path: Path) -> int:
    found = scan(root)
    baseline = load_baseline(baseline_path)
    regressions: list[str] = []
    for rel, counts in found.items():
        allowed = baseline.get(rel, {})
        for name, value in counts.items():
            limit = int(allowed.get(name, 0))
            if value > limit:
                regressions.append(f"{rel}: {name} {value} > baseline {limit}")
    if regressions:
        raise TestHygieneError("; ".join(regressions))
    return sum(sum(counts.values()) for counts in found.values())


def self_test() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        tests = root / "tests"
        tests.mkdir()
        (tests / "headless_ok.rs").write_text("mod common;\n#[test] fn ok() {}\n")
        assert check(root, root / "missing.json") == 0
        (tests / "headless_bad.rs").write_text("mod common;\n#[test] fn bad() { let x = by_key(\"a\"); }\n")
        try:
            check(root, root / "missing.json")
        except TestHygieneError:
            pass
        else:
            raise AssertionError("new coupling should fail")
        (tests / "random.rs").write_text("mod common;\n")
        try:
            check(root, root / "missing.json")
        except TestHygieneError:
            pass
        else:
            raise AssertionError("non-headless test should fail")


def main() -> int:
    self_test()
    try:
        total = check(ROOT, BASELINE)
    except TestHygieneError as error:
        print(f"[tests] FAIL: {error}", file=sys.stderr)
        return 1
    print(f"[tests] OK: seam and legacy coupling baseline satisfied ({total} tracked occurrences)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
