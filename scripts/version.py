#!/usr/bin/env python3
"""MediaX version SSOT tool.

The plain-text ``VERSION`` file at the repository root is the single source
of truth for the project version. Every other place that must pin the
version is checked (``check``) and rewritten (``sync``) from it.

Usage:
    python3 scripts/version.py check          # CI gate: all surfaces match VERSION
    python3 scripts/version.py sync           # rewrite all pinned surfaces from VERSION
    python3 scripts/version.py bump 0.1.4     # write VERSION = 0.1.4, then sync
    python3 scripts/version.py show           # print the current version

Surfaces covered:
    * VERSION                              (source of truth)
    * .release-please-manifest.json        Release Please current version
    * Cargo.toml                           [workspace.package] version
    * Cargo.lock                           mediax-core / mediax-app package versions
    * packaging/windows/MediaX.iss         #define MyAppVersion
    * README.md                            release badge
    * SECURITY.md                          supported-versions table (current line)
    * docs/version.js                      showcase site runtime version
    * docs/index.html                      data-app-version markers (all of them)

The Android Gradle build reads VERSION directly at configure time
(android/app/build.gradle.kts), so it needs no pinned literal; ``check``
verifies that wiring is still present.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VERSION_FILE = ROOT / "VERSION"
SEMVER = re.compile(
    r"^(?P<major>\d+)\.(?P<minor>\d+)\.(?P<patch>\d+)(?:-(?P<pre>(?:alpha|beta|rc)\.\d+|[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?$"
)
VER_PAT = r"(?P<ver>\d+\.\d+\.\d+(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?)"

# (relative path, human label, regex with named groups pre / ver / post)
PINNED = [
    (
        ".release-please-manifest.json",
        "Release Please manifest version",
        re.compile(r'("\."\s*:\s*")' + VER_PAT + r'(")'),
    ),
    (
        "Cargo.toml",
        "workspace package version",
        re.compile(
            r"(?ms)(^\[workspace\.package\]\s*\n(?:.*\n)*?version\s*=\s*\")"
            + VER_PAT
            + r"(\")"
        ),
    ),
    (
        "packaging/windows/MediaX.iss",
        "Inno Setup MyAppVersion",
        re.compile(r"(#define\s+MyAppVersion\s+[\"'])" + VER_PAT + r"([\"'])"),
    ),
    (
        "README.md",
        "README release badge",
        re.compile(r"(release-v)" + VER_PAT + r"(-)"),
    ),
    (
        "SECURITY.md",
        "SECURITY supported-versions current line",
        re.compile(r"(\|\s*)" + VER_PAT + r"(\s*\|\s*Yes\b)"),
    ),
    (
        "docs/version.js",
        "showcase site version constant",
        re.compile(r'(window\.MEDIAX_VERSION\s*=\s*")' + VER_PAT + r'(")'),
    ),
    (
        "docs/index.html",
        "showcase site version markers",
        re.compile(r"(data-app-version(?:\s+[^>]*)?>\s*v?)" + VER_PAT + r"(<)"),
    ),
]


def read_version() -> str:
    raw = VERSION_FILE.read_text(encoding="utf-8").strip()
    if not SEMVER.match(raw):
        raise SystemExit(
            f"VERSION must be MAJOR.MINOR.PATCH[-prerelease], got: {raw!r}"
        )
    return raw


def version_code(version: str) -> int:
    """Same formula as android/app/build.gradle.kts (10_000 / 100 / 1).
    Strips any prerelease suffix (e.g. 0.1.0-alpha.1 -> 0.1.0 -> 100).
    """
    core = version.split("-", 1)[0]
    major, minor, patch = (int(p) for p in core.split("."))
    return major * 10_000 + minor * 100 + patch


def release_channel(version: str) -> str:
    if "-" not in version:
        return "stable"
    pre = version.split("-", 1)[1].lower()
    if pre.startswith("alpha"):
        return "alpha"
    if pre.startswith("beta"):
        return "beta"
    if pre.startswith("rc"):
        return "rc"
    return "prerelease"


def check_extension_manifest(version: str, sync: bool) -> list[str]:
    """Keep extensions/mediax-browser/manifest.json numeric version synced with VERSION."""
    path = ROOT / "extensions" / "mediax-browser" / "manifest.json"
    if not path.exists():
        return []
    core = version.split("-", 1)[0]
    text = path.read_text(encoding="utf-8")
    pattern = re.compile(r'("version"\s*:\s*")([^"]+)(")')
    m = pattern.search(text)
    if not m:
        return ["extensions/mediax-browser/manifest.json: missing version field"]
    if m.group(2) == core:
        return []
    if sync:
        new_text = pattern.sub(rf"\g<1>{core}\g<3>", text, count=1)
        path.write_text(new_text, encoding="utf-8", newline="\n")
        return []
    return [
        f"extensions/mediax-browser/manifest.json: version is {m.group(2)}, expected {core}"
    ]


def check_cargo_lock(version: str, sync: bool) -> list[str]:
    path = ROOT / "Cargo.lock"
    if not path.exists():
        return (
            ["Cargo.lock is missing (run `cargo generate-lockfile`)"]
            if not sync
            else []
        )
    problems: list[str] = []
    text = path.read_text(encoding="utf-8")
    for crate in ("mediax-core", "mediax-app"):
        pattern = re.compile(
            r'(name = "' + re.escape(crate) + r'"\nversion = ")([^"]+)(")'
        )
        m = pattern.search(text)
        if not m:
            problems.append(f"Cargo.lock: package {crate} not found")
            continue
        if m.group(2) != version:
            if sync:
                text = pattern.sub(rf"\g<1>{version}\g<3>", text, count=1)
            else:
                problems.append(
                    f"Cargo.lock: {crate} is {m.group(2)}, expected {version}"
                )
    if sync and problems == []:
        path.write_text(text, encoding="utf-8", newline="\n")
    return problems


def check_docs_downloads(version: str, sync: bool) -> list[str]:
    """Ensure every data-dl-asset link has a versioned href baked into HTML.

    Doing this at version-sync time keeps download links working with JS
    disabled and avoids deriving URLs from DOM text in JavaScript.
    """
    path = ROOT / "docs" / "index.html"
    if not path.exists():
        return ["docs/index.html is missing"] if not sync else []
    text = path.read_text(encoding="utf-8")
    pattern = re.compile(
        r'(data-dl-asset="(?P<suffix>[^"]+)"[^>]*?href=")'
        r'https://github\.com/PrivMITLab/MediaX/releases'
        r'(?:/download/v[0-9A-Za-z.\-]+/MediaX-[0-9A-Za-z.\-]+-[^"]+)?(")'
    )
    problems: list[str] = []
    expected_prefix = "https://github.com/PrivMITLab/MediaX/releases/download/v"

    def repl(m: re.Match[str]) -> str:
        suffix = m.group("suffix")
        return (
            m.group(1)
            + expected_prefix
            + version
            + "/MediaX-"
            + version
            + "-"
            + suffix
            + m.group(3)
        )

    matches = list(pattern.finditer(text))
    if not matches:
        return [] if sync else ["docs/index.html: no data-dl-asset download links found"]
    mismatched = []
    for m in matches:
        suffix = m.group("suffix")
        want = expected_prefix + version + "/MediaX-" + version + "-" + suffix
        if m.group(0).find(want) == -1:
            mismatched.append(suffix)
    if not mismatched:
        return []
    if sync:
        path.write_text(pattern.sub(repl, text), encoding="utf-8", newline="\n")
        return []
    return [
        f"docs/index.html: download link for {suffix} is not version {version}"
        for suffix in mismatched
    ]


def check_android_wiring() -> list[str]:
    path = ROOT / "android/app/build.gradle.kts"
    if not path.exists():
        return ["android/app/build.gradle.kts is missing"]
    text = path.read_text(encoding="utf-8")
    problems = []
    if "../VERSION" not in text:
        problems.append(
            "android/app/build.gradle.kts must read the version from ../VERSION"
        )
    if re.search(r'versionName\s*=\s*"\d', text):
        problems.append(
            "android/app/build.gradle.kts pins a literal versionName; read VERSION instead"
        )
    return problems


def rewrite_from_version(pattern: re.Pattern[str], text: str, version: str) -> str:
    def repl(m: re.Match[str]) -> str:
        return m.group(1) + version + m.group(3)

    return pattern.sub(repl, text)


def check(sync: bool = False) -> int:
    version = read_version()
    problems: list[str] = []
    changed: list[str] = []

    for rel, label, pattern in PINNED:
        path = ROOT / rel
        if not path.exists():
            problems.append(f"{rel}: file missing ({label})")
            continue
        text = path.read_text(encoding="utf-8")
        matches = list(pattern.finditer(text))
        if not matches:
            problems.append(f"{rel}: cannot find {label}")
            continue
        mismatched = [m.group("ver") for m in matches if m.group("ver") != version]
        if not mismatched:
            continue
        if not sync:
            problems.append(
                f"{rel}: {label} is {', '.join(sorted(set(mismatched)))}, expected {version}"
            )
            continue
        new_text = rewrite_from_version(pattern, text, version)
        if new_text != text:
            path.write_text(new_text, encoding="utf-8", newline="\n")
            changed.append(rel)

    problems.extend(check_cargo_lock(version, sync))
    problems.extend(check_extension_manifest(version, sync))
    problems.extend(check_docs_downloads(version, sync))
    problems.extend(check_android_wiring())  # advisory structure check, both modes

    if sync:
        print(f"MediaX version {version} -> synced {len(changed)} file(s)")
        for rel in changed:
            print(f"  updated {rel}")
        for p in problems:
            print(f"  warning: {p}")
        return 0

    if problems:
        print(f"Version SSOT check FAILED (VERSION={version}):")
        for p in problems:
            print(f"  - {p}")
        print("Run `python3 scripts/version.py sync` and commit the result.")
        return 1
    print(
        f"Version SSOT check OK: all surfaces report {version} "
        f"(channel={release_channel(version)}, versionCode={version_code(version)})"
    )
    return 0


def bump(new_version: str) -> int:
    if not SEMVER.match(new_version):
        raise SystemExit(f"Not a MAJOR.MINOR.PATCH version: {new_version!r}")
    VERSION_FILE.write_text(new_version + "\n", encoding="utf-8", newline="\n")
    print(f"VERSION = {new_version}")
    return check(sync=True)


def main(argv: list[str]) -> int:
    cmd = argv[1] if len(argv) > 1 else "check"
    if cmd == "check":
        return check(sync=False)
    if cmd == "sync":
        return check(sync=True)
    if cmd == "show":
        print(read_version())
        return 0
    if cmd == "bump":
        if len(argv) != 3:
            raise SystemExit("usage: scripts/version.py bump <major.minor.patch>")
        return bump(argv[2])
    raise SystemExit(__doc__)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
