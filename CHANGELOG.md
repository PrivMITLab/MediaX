# Changelog

All notable changes to MediaX are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
including prerelease identifiers (`-alpha.N`, `-beta.N`, `-rc.N`).

See [VERSIONING.md](VERSIONING.md) and [RELEASE_PROCESS.md](RELEASE_PROCESS.md) for the release lifecycle.

## [Unreleased]

### Added
- Fresh SemVer + prerelease versioning lifecycle starting at `0.1.0-alpha.1`.
- Dedicated `.github/workflows/version-check.yml` enforcing SSOT and tag matching.
- Prerelease support in `scripts/version.py`, `android/app/build.gradle.kts`, and `crates/mediax-app/build.rs`.
- Build metadata env injection (`MEDIAX_VERSION`, `MEDIAX_CHANNEL`, `MEDIAX_GIT_SHA`) and numeric Windows PE version stripping.
- SemVer prerelease comparison (`compare_semver`, `is_update_available`) and official GitHub Release URL validation (`is_official_release_url`) in `mediax-core`.
- Versioned release artifact naming across Windows, Linux, macOS, and Android workflows.
- Automatic `prerelease: true` flag on GitHub Releases when tag contains `-`.
- `VERSIONING.md` and `RELEASE_PROCESS.md`.

## [0.1.0-alpha.1] - Unreleased

Initial prerelease target after the clean versioning reset.
Previous pre-reset development tags (`v0.1.0`–`v0.1.3`) and their GitHub Releases were removed on 2026-12-19 with maintainer approval; all source code and Git commit history were preserved.

[Unreleased]: https://github.com/PrivMITLab/MediaX/compare/main...HEAD
