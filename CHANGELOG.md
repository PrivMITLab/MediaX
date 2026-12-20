# Changelog

All notable changes to MediaX are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
including prerelease identifiers (`-alpha.N`, `-beta.N`, `-rc.N`).

See [VERSIONING.md](docs/guides/VERSIONING.md) and [RELEASE_PROCESS.md](docs/guides/RELEASE_PROCESS.md) for the release lifecycle.

## [0.1.1-alpha.8](https://github.com/PrivMITLab/MediaX/compare/v0.1.0-alpha.8...v0.1.1-alpha.8) (2026-12-20)


### Bug Fixes

* **app:** 🐛 speed up diagnostics and polish dashboard, credits layout ([b2765a2](https://github.com/PrivMITLab/MediaX/commit/b2765a2a662a27cdcfcfccc7d083466dd02c1c7e))
* **security:** 🔒 upgrade rusqlite/libsqlite3-sys and add OSV ignore policy ([bbf951e](https://github.com/PrivMITLab/MediaX/commit/bbf951e792add3d7f67b852cf0ad9354775f2bcf))

## [Unreleased]

### Added
- **Showcase website audit fixes (`docs/`)**: added per-platform download cards (Windows Setup/Portable, Linux, macOS, Android), the exact Microsoft unsigned / SmartScreen / Smart App Control warning callout, SHA-256 verification commands, Changelog link, and fixed 404 versioned download URLs & `docs/guides/` links.
- **Automatic in-app update check & changelog preview**: non-blocking startup check queries GitHub Releases (respecting the `Include prereleases` toggle) and displays a banner on **Dashboard** & **Diagnostics** with release notes summary and **`Open release ↗`**.
- **Standalone local video player**: added **`▶ Play local file`** button on **Dashboard** and **Media Library** (opens native file picker and plays via **VLC** with full controls, falling back to system default).
- Documented the **prerelease-only lifecycle** (`skip-github-release: true` until manually tagging a stable release) and added the Microsoft unsigned/SmartScreen warning across `WINDOWS.md`, `INSTALLATION.md`, and `docs/index.html`.

### Fixed
- Website mobile header overlap at `375px` width, light-mode contrast for `<code>` / `.inline-link` / floating pills, and missing screenshot badge overlap (`.shot-ph` fallback).
- Broken website doc links pointing to root instead of `docs/guides/`.
- Dedicated `.github/workflows/version-check.yml` enforcing SSOT and tag matching.
- Prerelease support in `scripts/version.py`, `android/app/build.gradle.kts`, and `crates/mediax-app/build.rs`.
- Build metadata env injection (`MEDIAX_VERSION`, `MEDIAX_CHANNEL`, `MEDIAX_GIT_SHA`) and numeric Windows PE version stripping.
- SemVer prerelease comparison (`compare_semver`, `is_update_available`) and official GitHub Release URL validation (`is_official_release_url`) in `mediax-core`.
- Versioned release artifact naming across Windows, Linux, macOS, and Android workflows.
- Automatic `prerelease: true` flag on GitHub Releases when tag contains `-`.
- `VERSIONING.md` and `RELEASE_PROCESS.md`.

## [0.1.0-alpha.1] - Unreleased

Initial prerelease target for MediaX.

[Unreleased]: https://github.com/PrivMITLab/MediaX/compare/main...HEAD
