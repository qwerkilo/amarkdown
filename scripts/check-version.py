#!/usr/bin/env python3
"""Check release version and coverage documentation consistency."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def cargo_toml_version() -> str:
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'(?ms)^\[package\].*?^version\s*=\s*"([^"]+)"', text)
    if not match:
        raise SystemExit("Cargo.toml: missing [package] version")
    return match.group(1)


def cargo_lock_version() -> str:
    text = (ROOT / "Cargo.lock").read_text(encoding="utf-8")
    match = re.search(
        r'(?ms)^\[\[package\]\]\s*\nname = "amarkdown"\nversion = "([^"]+)"', text
    )
    if not match:
        raise SystemExit("Cargo.lock: missing amarkdown package version")
    return match.group(1)


def apk_fallback_version() -> str:
    text = (ROOT / "scripts/apk-build.py").read_text(encoding="utf-8")
    match = re.search(r'def crate_version\(\)[\s\S]*?return "([^"]+)"', text)
    if not match:
        raise SystemExit("scripts/apk-build.py: missing crate_version fallback")
    return match.group(1)


def coverage_counts() -> tuple[int, int]:
    text = (ROOT / "scripts/coverage.sh").read_text(encoding="utf-8")
    match = re.search(r"targets = \[(.*?)\]", text, re.S)
    if not match:
        raise SystemExit("scripts/coverage.sh: missing targets list")
    names = re.findall(r'"([^"]+)"', match.group(1))
    no_code = re.search(r"allowed_no_code = \{(.*?)\}", text, re.S)
    no_code_names = re.findall(r'"([^"]+)"', no_code.group(1)) if no_code else []
    return len(names), len(names) - len(no_code_names)


def check() -> list[str]:
    errors: list[str] = []
    version = cargo_toml_version()
    for label, value in (
        ("Cargo.lock", cargo_lock_version()),
        ("scripts/apk-build.py fallback", apk_fallback_version()),
    ):
        if value != version:
            errors.append(f"{label} version {value!r} != Cargo.toml {version!r}")

    for rel in ("README.md", "README.zh-CN.md"):
        text = (ROOT / rel).read_text(encoding="utf-8")
        if f"versionName {version}+<short sha>" not in text:
            errors.append(f"{rel}: missing current versionName {version}+<short sha>")
    android_doc = (ROOT / "docs/android-build.md").read_text(encoding="utf-8")
    for needle in (
        f"`versionName` is `{version}+<short git sha>`",
        f"`versionName` (now `{version}+<short sha>`)",
        f"--version-name {version}+debug-manual",
    ):
        if needle not in android_doc:
            errors.append(f"docs/android-build.md: missing {needle!r}")

    total, executable = coverage_counts()
    ci = (ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8")
    match = re.search(
        r"Coverage gate \((\d+) core modules = (\d+) executable", ci
    )
    if not match:
        errors.append("ci.yml: missing coverage gate module counts")
    elif (int(match.group(1)), int(match.group(2))) != (total, executable):
        errors.append(
            f"ci.yml coverage gate says {match.group(1)}/{match.group(2)}, "
            f"coverage.sh targets {total}/{executable}"
        )
    return errors


def main() -> int:
    errors = check()
    if errors:
        for error in errors:
            print(f"[version] FAIL: {error}", file=sys.stderr)
        return 1
    total, executable = coverage_counts()
    print(
        f"[version] OK: app {cargo_toml_version()}, "
        f"coverage {total} core = {executable} executable + wire.rs N/A"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
