#!/usr/bin/env python3
"""Generate the showcase site's changelog and documentation data files.

Source of truth: CHANGELOG.md and docs/guides/*.md. The generated JS files are
plain globals consumed by docs/app.js, so the site needs no build step or
network request to render them.

    python3 scripts/generate_site_data.py
"""

from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CHANGELOG = ROOT / "CHANGELOG.md"
GUIDES = ROOT / "docs" / "guides"
OUT_CHANGELOG = ROOT / "docs" / "changelog-data.js"
OUT_DOCS = ROOT / "docs" / "docs-data.js"
RELEASES = "https://github.com/PrivMITLab/MediaX/releases/tag/v"

TONES = {
    "Added": "features",
    "Features": "features",
    "Features & Capabilities": "features",
    "Fixed": "fixes",
    "Bug Fixes": "fixes",
    "Bug Fixes & Stability": "fixes",
    "Performance Improvements": "performance",
    "Performance & Smoothness": "performance",
    "Security": "security",
    "Security & Privacy": "security",
    "Documentation": "docs",
    "Documentation & Guides": "docs",
    "Build System": "ci",
    "Continuous Integration": "ci",
    "CI/CD & Release Engineering": "ci",
    "Miscellaneous Chores": "maintenance",
    "Code Refactoring": "maintenance",
    "Tests": "maintenance",
    "Styles": "maintenance",
    "Reverts": "maintenance",
    "Maintenance & Dependencies": "maintenance",
}

CATEGORY = {
    "WINDOWS.md": "Setup",
    "INSTALLATION.md": "Setup",
    "SYSTEM_REQUIREMENTS.md": "Setup",
    "ARCHITECTURE.md": "Core",
    "FEATURES.md": "Core",
    "MCP_TOOLS.md": "API",
    "AGENT_INTEGRATIONS.md": "Clients",
    "PRIVACY_SECURITY.md": "Security",
    "RELEASE_PROCESS.md": "Release",
    "VERSIONING.md": "Release",
    "BUILD.md": "Dev",
    "ANDROID.md": "Dev",
    "LINUX.md": "Dev",
    "MACOS.md": "Dev",
    "TROUBLESHOOTING.md": "Help",
    "ROADMAP.md": "Status",
}


def parse_releases() -> list[dict]:
    lines = CHANGELOG.read_text(encoding="utf-8-sig").splitlines()
    releases: list[dict] = []
    current: dict | None = None
    group: dict | None = None
    for raw in lines:
        line = raw.rstrip()
        if line.startswith("## ["):
            # Keep a Changelog: "## [1.2.3] - 2026-01-01"
            # Release Please:  "## [1.2.3](compare-url) (2026-01-01)"
            m = re.match(
                r"## \[([^\]]+)\](?:\([^)]*\))?(?:\s+-\s+([^(]+?))?(?:\s*\((\d{4}-\d{2}-\d{2})\))?",
                line,
            )
            if not m:
                continue
            version = m.group(1).strip()
            date = (m.group(2) or m.group(3) or "").strip()
            if version == "Unreleased":
                current = {
                    "version": "Unreleased",
                    "date": "in progress",
                    "url": "https://github.com/PrivMITLab/MediaX/compare/main...HEAD",
                    "groups": [],
                }
                releases.append(current)
                group = None
                continue
            current = {"version": version, "date": date, "url": RELEASES + version, "groups": []}
            releases.append(current)
            group = None
        elif current is not None and line.startswith("### "):
            name = line[4:].strip()
            group = {"title": name, "tone": TONES.get(name, "features"), "items": []}
            current["groups"].append(group)
        elif current is not None and re.match(r"^[-*] ", line):
            if group is None:
                group = {"title": "Highlights", "tone": "features", "items": []}
                current["groups"].append(group)
            item = re.sub(r"^[-*] ", "", line).strip()
            item = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", item)
            item = item.replace("**", "")
            if item:
                group["items"].append(item)
        elif current is not None and line.startswith("## "):
            current, group = None, None
    return [r for r in releases if r["groups"]]


def parse_guides() -> list[dict]:
    guides: list[dict] = []
    for path in sorted(GUIDES.glob("*.md")):
        lines = path.read_text(encoding="utf-8-sig").splitlines()
        title = path.stem.replace("_", " ")
        sections: list[str] = []
        for line in lines:
            if line.startswith("# ") and title == path.stem.replace("_", " "):
                title = line[2:].strip()
                break
        for line in lines:
            if line.startswith("## "):
                section = line[3:].strip()
                if section and section not in sections:
                    sections.append(section)
        guides.append({
            "title": title,
            "category": CATEGORY.get(path.name, "Guide"),
            "path": f"docs/guides/{path.name}",
            "sections": sections[:12],
        })
    guides.sort(key=lambda g: (g["category"], g["title"]))
    return guides


def write_js(path: Path, name: str, value: object) -> None:
    payload = json.dumps(value, ensure_ascii=False, indent=2)
    path.write_text(
        "// Generated by scripts/generate_site_data.py — do not edit by hand.\n"
        f"window.{name} = {payload};\n",
        encoding="utf-8",
        newline="\n",
    )


def main() -> None:
    releases = parse_releases()
    guides = parse_guides()
    write_js(OUT_CHANGELOG, "MEDIAX_CHANGELOG", releases)
    write_js(OUT_DOCS, "MEDIAX_DOCS", guides)
    print(f"Wrote {OUT_CHANGELOG.relative_to(ROOT)} ({len(releases)} releases)")
    print(f"Wrote {OUT_DOCS.relative_to(ROOT)} ({len(guides)} guides)")


if __name__ == "__main__":
    main()
