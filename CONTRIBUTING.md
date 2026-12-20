# CONTRIBUTING.md

Thanks for considering a contribution to MediaX!

## Ground rules

1. **No fake functionality.** Every button must do something real; progress must come from the actual engine output. This is the project's cardinal rule.
2. **No DRM circumvention, paywall bypass or access-control evasion** will be accepted, in any form.
3. **No telemetry, no accounts, no cloud.** MediaX stays local-first.
4. Business logic belongs in `mediax-core` (with tests). The `mediax-app` crate wires the UI to it (and holds a few UI-facing tests such as player HTML generation).
5. Keep platform adapters separate: `platform/windows.rs`, `platform/linux.rs`, `platform/macos.rs`, `platform/android.rs`. Don't hardcode binary locations.
6. Don't remove working features. Extend or refactor instead.

## Development workflow

```bash
cargo fmt --all                                                # formatting is CI-enforced
cargo clippy -p mediax-core --all-targets -- -D warnings
cargo clippy -p mediax-app --all-targets -- -D warnings
cargo test -p mediax-core
cargo test -p mediax-app
python3 scripts/version.py check                               # version SSOT gate
```

- Every new module in `mediax-core` ships with unit tests (see existing modules for the pattern: pure logic + `#[cfg(test)]` inline tests).
- Engine command builders must return argument arrays and have tests asserting the exact strings.
- Progress parsing must only accept structured JSON lines — no terminal-text scraping.
- Blocking work (window creation, OS calls) must never run on the Slint UI thread or a Tokio async worker; use dedicated threads or `spawn_blocking`.

## Versioning — never edit version literals

The repository-root `VERSION` file is the single source of truth. To bump the version:

```bash
python3 scripts/version.py bump 0.1.4
```

This updates `VERSION` and every pinned surface (`Cargo.toml`, `Cargo.lock` package entries, `packaging/windows/MediaX.iss`, README release badge, `SECURITY.md` supported-versions table, `docs/version.js`, `docs/index.html` markers). Android derives its version from `VERSION` at Gradle configure time. Release tags must equal `v` + `VERSION`; the release workflow fails otherwise.

## Git Hooks (Lefthook)

MediaX includes [Lefthook](https://github.com/evilmartians/lefthook) configuration in `lefthook.yml`:

- **pre-commit**: runs `scripts/version.py check`, `cargo fmt --all -- --check`, and a staged secret/token check.
- **commit-msg**: enforces [Conventional Commits](https://www.conventionalcommits.org/) for Release Please.
- **pre-push**: verifies version SSOT and runs `cargo clippy -p mediax-core --all-targets -- -D warnings` when core files change.

To enable locally:

```bash
lefthook install
```

To bypass for a single remote-only commit/push:

```bash
LEFTHOOK=0 git push
```

## Commits and PRs

- Follow [COMMIT_CONVENTION.md](COMMIT_CONVENTION.md): `<type>(<scope>): <emoji> <description>` (emoji **after** the colon for full Release Please compatibility).
  - Examples: `feat(player): ✨ add MPV playback`, `fix(queue): 🐛 prevent duplicate jobs`, `fix(security): 🔒 block SSRF redirect`.
- One logical change per PR; describe what you tested and on which platform.
- CI runs the commit/PR title check, version check, fmt, clippy (`-D warnings`), tests, a Linux build and the Android APK build. All must be green before review proceeds.

## Adding a platform feature

- Check `platform/<os>.rs` first; expose the capability through the shared `desktop.rs` dispatch or, for Android-only behavior, the `android.rs` adapter.
- Features that cannot work on a platform must be *disabled with an explanation*, never silently absent or faked (see `ANDROID_UNAVAILABLE_FEATURES`).
- Platform-specific crates belong under `[target.'cfg(windows)'.dependencies]` (or the matching target section) so other platforms don't pull them in.

## Docs & showcase site

- `docs/` is the GitHub Pages showcase site (plain HTML/CSS/JS, no build step). Version strings come from `docs/version.js` and `data-app-version` markers — `scripts/version.py` keeps them in sync.
- Screenshots live in `docs/screenshots/` and are referenced by both the site and `README.md`.
- Branding assets (`docs/icon.svg`, `docs/banner.png`, `docs/social-preview.png`, `assets/icon_1024.png`, `assets/MediaX.ico`, Android mipmaps) are generated from the SVG sources with `scripts/make_icons.py`.

## Reporting bugs

Include: app version (window title / Diagnostics page), OS, the Diagnostics dependency table, where the player or system notification was involved (player / notification behaviour), and the relevant tail of `<data-dir>/logs/app.log`. Redact private URLs if needed.

## Security issues

Use GitHub Security Advisories (private) — see [SECURITY.md](SECURITY.md).

## Thank you

Every bug report, fix, doc improvement and translation helps. See the Credits & thanks section in [README.md](README.md) — and thank you for making MediaX better.
