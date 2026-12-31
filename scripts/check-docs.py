#!/usr/bin/env python3
"""Mechanical consistency checks for audit/manual section numbering and current test counts."""

from __future__ import annotations

import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
AUDIT = ROOT / "docs/amarkdown-audit.md"
MANUAL = ROOT / "docs/android-saf-manual-verification.md"
COUNT_DOCS = [
    ("docs/amarkdown-audit.md", r"\*\*(\d+) 项测试"),
    ("README.md", r"current authoritative test/audit count is \*\*(\d+) tests"),
    ("README.zh-CN.md", r"当前权威测试/审计计数为 \*\*(\d+) 项测试\*\*"),
    ("docs/qa-process.md", r"当前 \*\*(\d+) 项测试"),
    ("tests/snapshots/theme/README.md", r"至 \*\*(\d+) 项\*\*"),
]
REF_DOCS = [
    "AGENTS.md",
    "README.md",
    "README.zh-CN.md",
    "docs/qa-process.md",
    "docs/amarkdown-design.md",
    "docs/amarkdown-upstream-alignment.md",
    "docs/amarkdown-audit.md",
    "docs/android-saf-manual-verification.md",
    "tests/snapshots/theme/README.md",
]


class AuditError(Exception):
    pass


def numbered_sections(text: str, pattern: str) -> list[int]:
    return [int(m.group(1)) for m in re.finditer(pattern, text, re.MULTILINE)]


def check_numbering(name: str, numbers: list[int]) -> None:
    expected = list(range(1, len(numbers) + 1))
    if numbers != expected:
        seen = set()
        duplicates = sorted({n for n in numbers if n in seen or seen.add(n)})
        missing = sorted(set(expected) - set(numbers))
        raise AuditError(
            f"{name}: numbered headings must be 1..{len(numbers)} unique; "
            f"duplicates={duplicates}, missing={missing}, got={numbers}"
        )


def check_counts(root: Path, expected: int | None = None) -> int:
    values: dict[str, int] = {}
    for rel, pattern in COUNT_DOCS:
        text = (root / rel).read_text(encoding="utf-8")
        match = re.search(pattern, text, re.DOTALL)
        if not match:
            raise AuditError(f"{rel}: missing current test count matching {pattern!r}")
        values[rel] = int(match.group(1))
    unique = set(values.values())
    if len(unique) != 1:
        raise AuditError(f"current test counts disagree: {values}")
    value = unique.pop()
    if expected is not None and value != expected:
        raise AuditError(f"current test count {value} != expected {expected}: {values}")
    return value


def actual_rust_test_count(root: Path) -> int:
    total = 0
    for folder in ("src", "tests"):
        directory = root / folder
        if not directory.is_dir():
            continue
        for path in sorted(directory.rglob("*.rs")):
            text = path.read_text(encoding="utf-8")
            total += len(re.findall(r"(?m)^\s*#\[test\]", text))
    return total


def check_references(root: Path, max_section: int) -> None:
    bad: list[str] = []
    for rel in REF_DOCS:
        text = (root / rel).read_text(encoding="utf-8")
        for match in re.finditer(r"§(\d+)", text):
            number = int(match.group(1))
            if number < 1 or number > max_section:
                bad.append(f"{rel}: §{number} (valid 1..{max_section})")
    if bad:
        raise AuditError("broken section references: " + "; ".join(bad))


def check_rule_docs(root: Path) -> None:
    required = [
        "AGENTS.md",
        "GLOSSARY.md",
    ]
    missing = [rel for rel in required if not (root / rel).is_file()]
    if missing:
        raise AuditError(f"missing required rule docs: {missing}")
    adr_dir = root / "docs/adr"
    if not adr_dir.is_dir():
        raise AuditError("missing docs/adr directory")
    adr_files = sorted(adr_dir.glob("*.md"))
    numbers = []
    for path in adr_files:
        match = re.match(r"^(\d{4})-", path.name)
        if not match:
            raise AuditError(f"docs/adr/{path.name}: filename must start with NNNN-")
        numbers.append(int(match.group(1)))
    check_numbering("docs/adr", numbers)
    link_re = re.compile(r"\[[^\]]+\]\(([^)]+)\)")
    for rel in required + [f"docs/adr/{p.name}" for p in adr_files]:
        text = (root / rel).read_text(encoding="utf-8")
        for target in link_re.findall(text):
            target = target.strip()
            if target.startswith(("http://", "https://", "#", "mailto:")):
                continue
            path_part = target.split("#", 1)[0]
            if not path_part:
                continue
            candidate = (root / rel).parent / path_part
            if not candidate.exists():
                raise AuditError(f"{rel}: broken local link target {target!r}")


def check_all_links(root: Path) -> None:
    link_re = re.compile(r"\[[^\]]+\]\(([^)]+)\)")
    for path in sorted(root.rglob("*.md")):
        rel = path.relative_to(root).as_posix()
        if rel.startswith((".git/", ".scratch/", "fixtures/", "prototypes/", "docs/research/")):
            continue
        text = path.read_text(encoding="utf-8")
        for target in link_re.findall(text):
            target = target.strip()
            if target.startswith(("http://", "https://", "#", "mailto:", "data:")):
                continue
            if target in {"url", "..."} or "…" in target or "data:image" in target:
                continue
            path_part = target.split("#", 1)[0]
            if not path_part:
                continue
            if not (path.parent / path_part).exists():
                raise AuditError(f"{rel}: broken local link target {target!r}")


def check_tree(root: Path) -> None:
    check_rule_docs(root)
    check_all_links(root)
    audit_numbers = numbered_sections(
        (root / "docs/amarkdown-audit.md").read_text(encoding="utf-8"), r"^## (\d+)\."
    )
    check_numbering("docs/amarkdown-audit.md", audit_numbers)
    manual_numbers = numbered_sections(
        (root / "docs/android-saf-manual-verification.md").read_text(encoding="utf-8"),
        r"^### (\d+)\.",
    )
    check_numbering("docs/android-saf-manual-verification.md", manual_numbers)
    check_references(root, max(audit_numbers[-1], manual_numbers[-1]))
    documented = check_counts(root)
    actual = actual_rust_test_count(root)
    if actual != documented:
        raise AuditError(
            f"docs current test count {documented} != actual #[test] count {actual} "
            "under src/ and tests/"
        )
    return actual


def self_test() -> None:
    check_numbering("ok", [1, 2, 3])
    for bad in ([1, 2, 2], [1, 3], [1, 2, 4, 3]):
        try:
            check_numbering("bad", bad)
        except AuditError:
            pass
        else:
            raise AssertionError(f"numbering {bad} should fail")
    with tempfile_root() as root:
        for rel, count in [
            ("docs/amarkdown-audit.md", 10),
            ("README.md", 10),
            ("README.zh-CN.md", 10),
            ("docs/qa-process.md", 10),
            ("tests/snapshots/theme/README.md", 10),
        ]:
            path = root / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            patterns = dict(COUNT_DOCS)
            filler = {
                "docs/amarkdown-audit.md": f"**{count} 项测试",
                "README.md": f"current authoritative test/audit count is **{count} tests",
                "README.zh-CN.md": f"当前权威测试/审计计数为 **{count} 项测试**",
                "docs/qa-process.md": f"当前 **{count} 项测试",
                "tests/snapshots/theme/README.md": f"至 **{count} 项**",
            }[rel]
            path.write_text(filler, encoding="utf-8")
        assert check_counts(root) == 10
        (root / "tests").mkdir(parents=True, exist_ok=True)
        (root / "tests" / "sample.rs").write_text(
            "#[test]\nfn one() {}\n  #[test]\nfn two() {}\n", encoding="utf-8"
        )
        assert actual_rust_test_count(root) == 2
        (root / "docs/qa-process.md").write_text("当前 **9 项测试", encoding="utf-8")
        try:
            check_counts(root)
        except AuditError:
            pass
        else:
            raise AssertionError("mismatched counts should fail")


class tempfile_root:
    def __enter__(self) -> Path:
        import tempfile

        self._tmp = tempfile.TemporaryDirectory()
        return Path(self._tmp.name)

    def __exit__(self, *_exc) -> None:
        self._tmp.cleanup()


def main() -> int:
    self_test()
    if "--ablation" in sys.argv[1:] or os.environ.get("AMARKDOWN_ABLATION") == "1":
        print("[docs] OK: ablation mode skips rule-doc/count checks")
        return 0
    try:
        count = check_tree(ROOT)
    except AuditError as error:
        print(f"[docs] FAIL: {error}", file=sys.stderr)
        return 1
    audit = numbered_sections(
        (AUDIT).read_text(encoding="utf-8"), r"^## (\d+)\."
    )
    manual = numbered_sections(
        (MANUAL).read_text(encoding="utf-8"), r"^### (\d+)\."
    )
    print(
        f"[docs] OK: audit sections 1..{audit[-1]}, "
        f"manual sections 1..{manual[-1]}, current tests {count} (#[test] matched)"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
