#!/usr/bin/env python3
"""Mechanical checks for the local Markdown issue tracker under .scratch/."""

from __future__ import annotations

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
STATUS_RE = re.compile(r"(?m)^(?:\*\*)?Status:(?:\*\*)?\s*(.+?)\s*$")
ALLOWED = {
    "needs-triage",
    "needs-info",
    "ready-for-agent",
    "ready-for-human",
    "wontfix",
    "claimed",
    "resolved",
}
TRIAGE = {"needs-triage", "needs-info", "ready-for-agent", "ready-for-human", "wontfix"}
FILE_RE = re.compile(r"^(\d{2})-[a-z0-9][a-z0-9-]*\.md$")
BLOCKED_RE = re.compile(r"(?m)^(?:\*\*)?Blocked by:(?:\*\*)?\s*(.*)$")


class IssueError(Exception):
    pass


def check_issues(root: Path) -> int:
    scratch = root / ".scratch"
    if not scratch.is_dir():
        return 0
    checked = 0
    for feature in sorted(p for p in scratch.iterdir() if p.is_dir()):
        issues_dir = feature / "issues"
        if not issues_dir.is_dir():
            continue
        if not (feature / "spec.md").is_file():
            raise IssueError(f"{feature.name}: issues/ exists without spec.md")
        numbers: set[int] = set()
        files = sorted(issues_dir.glob("*.md"))
        for index, path in enumerate(files, 1):
            match = FILE_RE.match(path.name)
            if not match:
                raise IssueError(f"{path.relative_to(root)}: invalid issue filename")
            number = int(match.group(1))
            if number in numbers:
                raise IssueError(f"{path.relative_to(root)}: duplicate issue number {number}")
            numbers.add(number)
            if number != index:
                raise IssueError(
                    f"{feature.name}: issue numbers must be contiguous from 01 "
                    f"(got {sorted(numbers)})"
                )
            text = path.read_text(encoding="utf-8")
            statuses = [s.strip() for s in STATUS_RE.findall(text)]
            if len(statuses) != 1:
                raise IssueError(
                    f"{path.relative_to(root)}: expected exactly one Status line, got {len(statuses)}"
                )
            if statuses[0] not in ALLOWED:
                raise IssueError(
                    f"{path.relative_to(root)}: invalid Status {statuses[0]!r}; "
                    f"allowed={sorted(ALLOWED)}"
                )
            checked += 1
        for path in files:
            text = path.read_text(encoding="utf-8")
            for line in BLOCKED_RE.findall(text):
                if line.strip().lower().startswith("none"):
                    continue
                for ref in re.findall(
                    r"(?:^|[,，;；]\s*)(\d{1,2})(?=\s*(?:[:：]|[,，;；]|$|[A-Za-z\u4e00-\u9fff]))",
                    line,
                ):
                    if int(ref) not in numbers:
                        raise IssueError(
                            f"{path.relative_to(root)}: Blocked by references missing issue {ref}"
                        )
    labels = root / "docs/agents/triage-labels.md"
    if labels.is_file():
        label_text = labels.read_text(encoding="utf-8")
        missing = sorted(role for role in TRIAGE if f"`{role}`" not in label_text)
        if missing:
            raise IssueError(f"docs/agents/triage-labels.md: missing labels {missing}")
    return checked


def self_test() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        feature = root / ".scratch/demo"
        issues = feature / "issues"
        issues.mkdir(parents=True)
        (feature / "spec.md").write_text("spec\n", encoding="utf-8")
        (issues / "01-first.md").write_text(
            "# 01\n\n**Status:** resolved\n\n**Blocked by:** none\n", encoding="utf-8"
        )
        (issues / "02-second.md").write_text(
            "# 02\n\n**Status:** ready-for-agent\n\n**Blocked by:** 01: first\n", encoding="utf-8"
        )
        assert check_issues(root) == 2
        (issues / "02-second.md").write_text(
            "# 02\n\n**Status:** bogus\n", encoding="utf-8"
        )
        try:
            check_issues(root)
        except IssueError:
            pass
        else:
            raise AssertionError("invalid status should fail")
        (issues / "02-second.md").write_text(
            "# 02\n\n**Status:** ready-for-agent\n\n**Blocked by:** 09\n", encoding="utf-8"
        )
        try:
            check_issues(root)
        except IssueError:
            pass
        else:
            raise AssertionError("missing blocker should fail")


def main() -> int:
    self_test()
    try:
        count = check_issues(ROOT)
    except IssueError as error:
        print(f"[issues] FAIL: {error}", file=sys.stderr)
        return 1
    print(f"[issues] OK: {count} issue files validated")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
