# Changelog

All notable changes to MediaX are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
including prerelease identifiers (`-alpha.N`, `-beta.N`, `-rc.N`).

See [VERSIONING.md](VERSIONING.md) and [RELEASE_PROCESS.md](RELEASE_PROCESS.md) for the release lifecycle.

## [0.2.0-alpha.1](https://github.com/PrivMITLab/MediaX/compare/v0.1.0-alpha.1...v0.2.0-alpha.1) (2026-12-19)


### Features

* version SSOT, reliable preview player, native OS notifications, showcase site and polished docs ([20dccc5](https://github.com/PrivMITLab/MediaX/commit/20dccc50937cd9ead2efe30a0624eb656a14f266))
* **versioning:** restart SemVer lifecycle at 0.1.0-alpha.1 with prerelease support ([947b98c](https://github.com/PrivMITLab/MediaX/commit/947b98c516678c5c32176e35ba073bf47b85afd0))
* **versioning:** restart SemVer lifecycle at 0.1.0-alpha.1 with prerelease support ([a8a21de](https://github.com/PrivMITLab/MediaX/commit/a8a21dee61553539008c22852fffe4f8dacb32bb))


### Bug Fixes

* **ci:** satisfy rustfmt and gate core_version to Windows in build.rs ([3d86620](https://github.com/PrivMITLab/MediaX/commit/3d866209a4ed2729dfd5e4513e6e9608b8b48b3c))
* **ci:** update trivy-action tag to v0.36.0 ([695dca2](https://github.com/PrivMITLab/MediaX/commit/695dca289bb0748a406aa0aebb8ec524e2d80962))
* FFmpeg staging path collision, robust CI screenshot capture, app tests in CI ([835bba8](https://github.com/PrivMITLab/MediaX/commit/835bba86452f3cff0550b96fc4e4e9f6a0e203b3))
* silence non-Windows player dead-code warnings, add Pages enablement check and screenshot workflow ([4ef5125](https://github.com/PrivMITLab/MediaX/commit/4ef5125ab41c53c435b50513d76f9a37fc014508))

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
