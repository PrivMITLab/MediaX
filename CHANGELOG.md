# Changelog

All notable changes to MediaX are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
including prerelease identifiers (`-alpha.N`, `-beta.N`, `-rc.N`).

See [VERSIONING.md](docs/guides/VERSIONING.md) and [RELEASE_PROCESS.md](docs/guides/RELEASE_PROCESS.md) for the release lifecycle.

## [Unreleased]

## [0.1.0] - 2026-12-21

The first stable release. Everything from the alpha series is included below,
grouped by the area it improves.

### Features & Capabilities

- Complete downloader workspaces: New Download with metadata preview, BEST format chips and merge container, Format Explorer with every video/audio/subtitle stream, queue with live progress, priorities and retry.
- Playlists with per-video thumbnails, Inspect & Save thumbnail, and independent Video/Audio format and quality pickers.
- Audio Studio (MP3, M4A, AAC, WAV, FLAC with bitrate, metadata and cover art) and FFmpeg Converter (probe, remux, transcode, scale, compress).
- Social Media extractor browser, direct Image URL downloader with magic-byte validation and safe preview, and Live Streams checker/recorder.
- Media Library scanning with **Play local file** (VLC-first, system fallback) on Dashboard and Library.
- Terminal & Logs with structured, searchable/exportable logs and a live command runner.
- History backed by SQLite with search, filters, re-download and friendly dates.
- Settings & Advanced pages for output templates, rate limits, retries, archive, extractor args and live command preview.
- Diagnostics with real engine versions, automatic update checks and an inline changelog preview.
- Native system notifications, a full in-app credits/thank-you panel, and a working Watch preview.
- Standalone showcase website with 16 real screenshots, per-platform downloads, size/timing tables, requirements, help and FAQ.

### Bug Fixes & Stability

- Faster Diagnostics: engine checks now run in parallel and startup waits only for `yt-dlp` and `FFmpeg`.
- Windows: stopped the flashing `vlc.exe --version` popup and startup hang; all CLI subprocesses hide their console window.
- Playback: avoided the VLC `youtube.lua` 00:00 bug by passing referrer/caching and preferring muxed streams.
- Playlist 0-entries bug, cover thumbnail and scroll fixes; queue `Open` fallback and ControlFlow path fixes.
- UI: History toolbar height, Library change-folder/Play, New Download/Formats scrolling, mobile header overlap and light-mode contrast.
- Fixed WinError 32/retry spam, guarded live streams, and corrected release titles.
- Clean 1180x752 screenshots captured from a real Windows runner; responsive dashboard stats and credits layout.

### Performance & Smoothness

- Compact A/V tree (depth 12), expect validator, save-to-offload and planner compaction.
- Parallel engine diagnostics and instant reuse of cached engines on later launches.
- Deterministic screenshot capture with a fitted window and no taskbar or warning overlay.

### Security & Privacy

- No shell, ever: every engine invocation is an argument array; URLs are validated, filenames sanitized and paths kept inside the download directory.
- SHA-256 verified `yt-dlp` / `FFmpeg` updates, no telemetry, and all data kept local.
- Patched bundled SQLite (`rusqlite` 0.44 / `libsqlite3-sys` 0.41).
- OSV-Scanner, Trivy, Gitleaks and CodeQL gates; documented policy for unfixable transitive advisories.
- Code scanning and workflow permission alerts resolved; GitHub security policy and advisories enabled.

### Documentation & Guides

- Ten repository guides plus an on-site Documentation Hub with sections, filter and copy-raw actions.
- README, SYSTEM_REQUIREMENTS, INSTALLATION, WINDOWS, LINUX, MACOS, ANDROID, FEATURES, ARCHITECTURE and troubleshooting docs kept in sync.
- Versioning and release-process guides aligned with the root `VERSION` single source of truth.
- Showcase Changelog page with categorized releases and direct GitHub Release links.

### CI/CD & Release Engineering

- Version SSOT enforced across every pinned surface, with tag/version verification before release.
- Release Please prepares the changelog/version PR and now syncs all version surfaces on it.
- Manual `vMAJOR.MINOR.PATCH` tag pushes build, checksum, measure and publish the release; stable tags publish without the prerelease flag.
- Screenshots workflow publishes refreshed PNGs directly to `main` and redeploys Pages.
- Engine-version queries authenticated to avoid shared-runner rate limits.

### Maintenance & Dependencies

- Version promoted from `0.1.0-alpha.8` to stable `0.1.0`; single `VERSION` file drives Android, Cargo, installer and website.
- Dependency updates: rusqlite 0.44, libsqlite3-sys 0.41, hashlink 0.12.
- Repository hygiene: old alpha tags/releases removed, branch protection checks kept green.

## [0.1.0-alpha.8] - 2026-12-20

- Final polish pass: faster diagnostics, responsive dashboard, credits layout, real screenshots and vulnerability gates.
- Security: upgraded bundled SQLite and added an OSV ignore policy with reasons.

## [0.1.0-alpha.7] - 2026-12-20

- Fixed the Windows VLC startup hang and improved queue/ControlFlow fallbacks.
- Added the colorful Conventional Commits validator and PR title check.

## [0.1.0-alpha.6] - 2026-12-19

- Terminal & Logs, playlist scroll fix, retry-all-failed, History play and format summary.
- Engine registry/router, MPV JSON IPC, component manifest and automatic size report.

## [0.1.0-alpha.5] - 2026-12-19

- UX and scrolling fixes, WinError 32/retry spam fix, live-stream guard and release title fix.

## [0.1.0-alpha.4] - 2026-12-19

- Social media, image downloader, live streams, SVG icons and website fixes.

## [0.1.0-alpha.3] - 2026-12-19

- Midnight-violet redesign, gradient navigation, icon stat cards, theme toggle, collapsible sidebar and status bar.

## [0.1.0-alpha.2] - 2026-12-19

- Scroll views, VLC-first playback and app updates in Diagnostics; guides moved to `docs/guides/`.

## [0.1.0-alpha.1] - 2026-12-19

- Initial prerelease: downloader core, queue, formats and settings.
- First cross-platform CI builds and release pipeline.

[Unreleased]: https://github.com/PrivMITLab/MediaX/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/PrivMITLab/MediaX/compare/v0.1.0-alpha.1...v0.1.0
[0.1.0-alpha.8]: https://github.com/PrivMITLab/MediaX/compare/v0.1.0-alpha.7...v0.1.0-alpha.8
[0.1.0-alpha.7]: https://github.com/PrivMITLab/MediaX/compare/v0.1.0-alpha.6...v0.1.0-alpha.7
[0.1.0-alpha.6]: https://github.com/PrivMITLab/MediaX/compare/v0.1.0-alpha.5...v0.1.0-alpha.6
[0.1.0-alpha.5]: https://github.com/PrivMITLab/MediaX/compare/v0.1.0-alpha.4...v0.1.0-alpha.5
[0.1.0-alpha.4]: https://github.com/PrivMITLab/MediaX/compare/v0.1.0-alpha.3...v0.1.0-alpha.4
[0.1.0-alpha.3]: https://github.com/PrivMITLab/MediaX/compare/v0.1.0-alpha.2...v0.1.0-alpha.3
[0.1.0-alpha.2]: https://github.com/PrivMITLab/MediaX/compare/v0.1.0-alpha.1...v0.1.0-alpha.2
[0.1.0-alpha.1]: https://github.com/PrivMITLab/MediaX/releases/tag/v0.1.0-alpha.1
