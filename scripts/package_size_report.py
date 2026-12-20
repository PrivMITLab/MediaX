#!/usr/bin/env python3
"""Generate PACKAGE_SIZE_REPORT.md from actual release artifact measurements.

Usage:
    python3 scripts/package_size_report.py <release-dir> [--output PACKAGE_SIZE_REPORT.md]
"""

from __future__ import annotations

import argparse
import pathlib
import sys


def human_size(num: int) -> str:
    value = float(num)
    for unit in ("B", "KiB", "MiB", "GiB"):
        if value < 1024.0 or unit == "GiB":
            return f"{value:.2f} {unit}" if unit != "B" else f"{int(value)} B"
        value /= 1024.0
    return f"{num} B"


def build_report(release_dir: pathlib.Path) -> str:
    files = sorted(
        p for p in release_dir.iterdir() if p.is_file() and p.name != "PACKAGE_SIZE_REPORT.md"
    )
    lines = [
        "# MediaX Package Size Report",
        "",
        "Measured directly from built release artifacts (zero estimates).",
        "",
        "| Artifact | Size (bytes) | Human Size |",
        "|---|---:|---:|",
    ]
    total = 0
    for f in files:
        size = f.stat().st_size
        total += size
        lines.append(f"| `{f.name}` | {size:,} | {human_size(size)} |")
    lines.extend(
        [
            f"| **Total** | **{total:,}** | **{human_size(total)}** |",
            "",
        ]
    )
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("release_dir", type=pathlib.Path)
    parser.add_argument("--output", type=pathlib.Path, default=None)
    args = parser.parse_args()
    if not args.release_dir.is_dir():
        print(f"error: not a directory: {args.release_dir}", file=sys.stderr)
        return 1
    report = build_report(args.release_dir)
    if args.output:
        args.output.write_text(report, encoding="utf-8")
    else:
        print(report)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
