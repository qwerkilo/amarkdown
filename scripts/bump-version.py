#!/usr/bin/env python3
"""Update AMarkdown version references in one place.

Updates Cargo.toml, Cargo.lock, scripts/apk-build.py fallback, README/README.zh-CN
version examples, and docs/android-build.md version examples. Run
`python3 scripts/check-version.py` afterwards (the script does this automatically).
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def replace_once(path: Path, pattern: str, replacement: str, label: str) -> str | None:
    text = path.read_text(encoding="utf-8")
    updated, count = re.subn(pattern, replacement, text, count=1, flags=re.S | re.M)
    if count == 0:
        return f"{label}: pattern not found"
    if updated == text:
        return None
    return updated


def main() -> int:
    parser = argparse.ArgumentParser(description="Bump AMarkdown version references")
    parser.add_argument("version", help="new semantic version, e.g. 0.1.2")
    parser.add_argument("--dry-run", action="store_true", help="print changes without writing")
    args = parser.parse_args()
    version = args.version
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        print(f"invalid version: {version!r} (expected X.Y.Z)", file=sys.stderr)
        return 2

    updates: dict[Path, str] = {}
    errors: list[str] = []

    def apply(path: Path, pattern: str, replacement: str, label: str) -> None:
        result = replace_once(path, pattern, replacement, label)
        if isinstance(result, str) and result.startswith(f"{label}:"):
            errors.append(result)
        elif result is not None:
            updates[path] = result

    apply(
        ROOT / "Cargo.toml",
        r'(^\[package\].*?^version\s*=\s*")[^"]+(")',
        rf'\g<1>{version}\g<2>',
        "Cargo.toml",
    )
    apply(
        ROOT / "Cargo.lock",
        r'(^\[\[package\]\]\s*\nname = "amarkdown"\nversion = ")[^"]+(")',
        rf'\g<1>{version}\g<2>',
        "Cargo.lock",
    )
    apply(
        ROOT / "scripts/apk-build.py",
        r'(def crate_version\(\)[\s\S]*?return ")[^"]+(")',
        rf'\g<1>{version}\g<2>',
        "scripts/apk-build.py",
    )
    for rel in ("README.md", "README.zh-CN.md", "docs/android-build.md"):
        apply(
            ROOT / rel,
            r'(\d+\.\d+\.\d+)(\+(?:<short sha>|<short git sha>|debug-manual))',
            rf'{version}\g<2>',
            rel,
        )

    if errors:
        for error in errors:
            print(f"[bump] FAIL: {error}", file=sys.stderr)
        return 1

    for path, text in updates.items():
        if not args.dry_run:
            path.write_text(text, encoding="utf-8")
        print(f"[bump] {'would update' if args.dry_run else 'updated'} {path.relative_to(ROOT)}")
    if args.dry_run:
        return 0
    return subprocess.call([sys.executable, str(ROOT / "scripts/check-version.py")])


if __name__ == "__main__":
    raise SystemExit(main())
