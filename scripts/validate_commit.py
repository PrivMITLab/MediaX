#!/usr/bin/env python3
"""MediaX Conventional Commits + Gitmoji validator (Release Please compatible).

Format:
    <type>(<scope>): <emoji> <description>
    <type>!: <emoji> <description>

Emoji placement AFTER the colon is mandatory when an emoji is used so Google
Release Please keeps parsing `<type>`, `(<scope>)`, and `!` accurately.
"""

from __future__ import annotations

import argparse
import pathlib
import re
import sys

TYPE_EMOJI: dict[str, str] = {
    "feat": "✨",
    "fix": "🐛",
    "refactor": "♻️",
    "perf": "⚡",
    "docs": "📚",
    "test": "🧪",
    "build": "🔧",
    "ci": "🤖",
    "style": "🎨",
    "chore": "🧹",
    "revert": "⏪",
}

ALL_KNOWN_EMOJIS: tuple[str, ...] = tuple(dict.fromkeys((*TYPE_EMOJI.values(), "🔒", "💥")))

RECOMMENDED_SCOPES: tuple[str, ...] = (
    "core",
    "ui",
    "player",
    "audio",
    "image",
    "downloader",
    "yt-dlp",
    "ffmpeg",
    "engines",
    "queue",
    "database",
    "library",
    "updater",
    "dependencies",
    "packaging",
    "windows",
    "linux",
    "macos",
    "android",
    "docs",
    "security",
    "actions",
    "main",
    "deps",
    "readme",
    "clippy",
    "live",
    "playlist",
    "metadata",
)

MAX_HEADER_LEN = 100

HEADER_RE = re.compile(
    r"^(?P<type>[a-z]+)"
    r"(?:\((?P<scope>[a-z0-9._-]+)\))?"
    r"(?P<breaking>!)?"
    r": "
    r"(?P<subject>.+)$"
)

BOT_EXEMPT_PREFIXES: tuple[str, ...] = (
    "chore(main): release ",
    "chore(deps):",
    "build(deps):",
    "Merge ",
)


def validate_header(raw_header: str) -> tuple[bool, str]:
    header = raw_header.strip()
    if not header:
        return False, "Commit/PR header must not be empty."

    if len(header) > MAX_HEADER_LEN:
        return (
            False,
            f"Header is {len(header)} chars (max {MAX_HEADER_LEN}). Shorten the description.",
        )

    # Reject leading emojis that break Release Please parsing.
    if any(header.startswith(em) for em in ALL_KNOWN_EMOJIS):
        return (
            False,
            "Emoji MUST come after the colon, not before the commit type. "
            "Example: 'feat(player): ✨ add MPV playback' (NOT '✨ feat: add player').",
        )

    match = HEADER_RE.match(header)
    if not match:
        return (
            False,
            "Header must match '<type>(<scope>): <emoji> <description>'. "
            "Examples: 'feat(player): ✨ add MPV playback', 'fix(queue): 🐛 fix cancel race'.",
        )

    ctype = match.group("type")
    scope = match.group("scope")
    subject = match.group("subject").strip()

    if ctype not in TYPE_EMOJI:
        allowed = ", ".join(TYPE_EMOJI.keys())
        extra = " Use 'fix(security): 🔒 ...' instead of custom 'security:' type." if ctype == "security" else ""
        return (
            False,
            f"Unsupported commit type '{ctype}'. Allowed types: {allowed}.{extra}",
        )

    if not subject:
        return False, "Description after ': ' must not be empty."

    if header.startswith(BOT_EXEMPT_PREFIXES):
        return True, "OK (bot-compatible Conventional Commit)"

    # If the subject starts with a known emoji, verify it matches the type
    # (allow 🔒 for security-scoped commits and 💥 for breaking changes).
    for em in ALL_KNOWN_EMOJIS:
        if subject.startswith(em):
            expected = TYPE_EMOJI[ctype]
            is_security = em == "🔒" and scope == "security"
            is_breaking = em == "💥" and bool(match.group("breaking"))
            if em != expected and not is_security and not is_breaking:
                return (
                    False,
                    f"Emoji '{em}' does not match type '{ctype}' (expected '{expected}').",
                )
            desc = subject[len(em) :].strip()
            if not desc:
                return False, "Description after emoji must not be empty."
            break

    return True, "OK"


def run_self_test() -> int:
    cases: list[tuple[str, bool, str]] = [
        ("feat(player): ✨ add MPV playback integration", True, "feat with emoji"),
        ("fix(queue): 🐛 resolve cancellation issue", True, "fix with emoji"),
        ("refactor(engines): ♻️ simplify provider registry", True, "refactor with emoji"),
        ("perf(database): ⚡ optimise media library queries", True, "perf with emoji"),
        ("docs(readme): 📚 improve installation documentation", True, "docs with emoji"),
        ("test(engines): 🧪 add provider integration tests", True, "test with emoji"),
        ("build(deps): 🔧 update Rust dependencies", True, "build with emoji"),
        ("ci(actions): 🤖 improve GitHub Actions workflows", True, "ci with emoji"),
        ("style(ui): 🎨 polish Slint interface", True, "style with emoji"),
        ("fix(security): 🔒 resolve unsafe URL validation", True, "security scope emoji"),
        ("feat(core)!: 💥 drop legacy config format", True, "breaking change"),
        ("chore(main): release 0.1.0-alpha.7", True, "release-please PR title"),
        ("✨ feat: add player", False, "leading emoji rejected"),
        ("fix:", False, "missing description rejected"),
        ("update(ui): 🎨 tweak button", False, "invalid type rejected"),
        ("feat(BAD SCOPE): ✨ test", False, "invalid scope rejected"),
        ("fix(queue): ✨ wrong emoji", False, "emoji mismatch rejected"),
        ("security(url): 🔒 block private IP", False, "custom security type rejected"),
    ]
    failed = 0
    for msg, expect_ok, label in cases:
        ok, reason = validate_header(msg)
        if ok != expect_ok:
            print(f"FAIL [{label}]: '{msg}' -> ok={ok} (expected {expect_ok}): {reason}")
            failed += 1
        else:
            print(f"PASS [{label}]")
    if failed:
        print(f"\nSelf-test failed: {failed} case(s).")
        return 1
    print(f"\nSelf-test passed: {len(cases)}/{len(cases)} cases.")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--message", help="Single commit header or PR title to validate.")
    group.add_argument("--file", type=pathlib.Path, help="Commit message file (checks first line).")
    group.add_argument("--self-test", action="store_true", help="Run built-in validation test suite.")
    args = parser.parse_args()

    if args.self_test:
        return run_self_test()

    if args.file:
        text = args.file.read_text(encoding="utf-8")
        first = text.splitlines()[0] if text.splitlines() else ""
    else:
        first = args.message

    ok, reason = validate_header(first)
    if ok:
        print(f"Commit convention OK: {first}")
        return 0
    print(f"ERROR: Invalid commit/PR header: {first}", file=sys.stderr)
    print(f"REASON: {reason}", file=sys.stderr)
    print("SEE: COMMIT_CONVENTION.md", file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
