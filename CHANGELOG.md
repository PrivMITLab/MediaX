# Changelog

All notable changes to MediaX are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Releases are automated via [Release Please](https://github.com/googleapis/release-please)
with manual tag approval (`vMAJOR.MINOR.PATCH`).

## [0.2.0](https://github.com/PrivMITLab/MediaX/compare/v0.1.3...v0.2.0) (2026-12-19)


### Features

* version SSOT, reliable preview player, native OS notifications, showcase site and polished docs ([20dccc5](https://github.com/PrivMITLab/MediaX/commit/20dccc50937cd9ead2efe30a0624eb656a14f266))


### Bug Fixes

* **ci:** update trivy-action tag to v0.36.0 ([695dca2](https://github.com/PrivMITLab/MediaX/commit/695dca289bb0748a406aa0aebb8ec524e2d80962))
* FFmpeg staging path collision, robust CI screenshot capture, app tests in CI ([835bba8](https://github.com/PrivMITLab/MediaX/commit/835bba86452f3cff0550b96fc4e4e9f6a0e203b3))
* silence non-Windows player dead-code warnings, add Pages enablement check and screenshot workflow ([4ef5125](https://github.com/PrivMITLab/MediaX/commit/4ef5125ab41c53c435b50513d76f9a37fc014508))

## [Unreleased]

### Added
- In-app **Credits & thanks** card on the Diagnostics screen with clickable upstream project links (`https://`-only guard).
- Release Please configuration (`release-please-config.json`, `.release-please-manifest.json`, `.github/workflows/release-please.yml`).
- Free GitHub security monitoring: Dependabot (Cargo & Actions), Gitleaks secret scanning, OSV-Scanner lockfile scanning, Trivy filesystem scanning, and PR dependency review.
- Community & health files: issue templates, PR template, `CODEOWNERS`, `CODE_OF_CONDUCT.md`, `SUPPORT.md`, `ROADMAP.md`, `INSTALLATION.md`, `SYSTEM_REQUIREMENTS.md`, `LINUX.md`, and `MACOS.md`.
- Concurrency cancellation and minimal explicit token permissions in CI workflows.

### Changed
- Reordered showcase screenshots in `docs/index.html` so the Dashboard is featured first.

## [0.1.3] - 2026-12-19

### Added
- Single-source-of-truth versioning via root `VERSION` and `scripts/version.py` enforced across CI, desktop builds, Android Gradle, GitHub Pages, `README.md`, and `SECURITY.md`.
- Rewritten Watch / Preview player using WebView2 direct streams on Windows with browser fallback and "Open in browser".
- Native OS notifications: WinRT toasts on Windows (with `PrivMITLab.MediaX` AUMID and fallback identity), `osascript` on macOS, and `notify-send` on Linux.
- Refreshed app icons, adaptive Android icons, banner, and social preview assets.
- GitHub Pages showcase website (`docs/`) and automated deployment workflow.
- Automated Windows CI screenshot capture workflow (`.github/workflows/screenshots.yml`).
- `BEST` format badges, rename support, duplicate download warnings, and friendly history labels.

### Fixed
- Download exit-code correctness on completion and errors.
- FFmpeg staging path collision during engine updates.
- Non-Windows player dead-code compiler warnings.

## [0.1.2] - 2026-12-19

### Added
- Live download speed, ETA, and file size display driven by yt-dlp JSON progress events.
- Correct output path resolution and resizable desktop window.

## [0.1.1] - 2026-12-19

### Added
- Desktop UX overhaul with first-run auto-setup for engine binaries.
- Initial in-app video preview player (Windows WebView2 via `wry` + `tao`).
- Thumbnail decoding and display for video metadata (`jpg`/`png`/`webp`).

### Fixed
- Updated `tao` 0.30 `EventLoop::new()` and `ControlFlow` API usage.

## [0.1.0] - 2026-12-19

### Added
- Initial cross-platform MediaX release built with Rust, Slint, yt-dlp, FFmpeg, FFprobe, SQLite, and Tokio.
- Desktop builds for Windows x64 (portable + Inno Setup installer), Linux x64, and macOS ARM64.
- Android APK build via Chaquopy and Kotlin foreground download service.
- Application icon and branding assets.
- Initial documentation set (`README.md`, `ARCHITECTURE.md`, `BUILD.md`, `FEATURES.md`, `WINDOWS.md`, `ANDROID.md`, `SECURITY.md`, `CONTRIBUTING.md`, `THIRD_PARTY_LICENSES.md`, `TROUBLESHOOTING.md`).

[Unreleased]: https://github.com/PrivMITLab/MediaX/compare/v0.1.3...HEAD
[0.1.3]: https://github.com/PrivMITLab/MediaX/releases/tag/v0.1.3
[0.1.2]: https://github.com/PrivMITLab/MediaX/releases/tag/v0.1.2
[0.1.1]: https://github.com/PrivMITLab/MediaX/releases/tag/v0.1.1
[0.1.0]: https://github.com/PrivMITLab/MediaX/releases/tag/v0.1.0
