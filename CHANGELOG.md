# Changelog

All notable changes to MediaX are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
including prerelease identifiers (`-alpha.N`, `-beta.N`, `-rc.N`).

See [VERSIONING.md](docs/guides/VERSIONING.md) and [RELEASE_PROCESS.md](docs/guides/RELEASE_PROCESS.md) for the release lifecycle.

## [0.2.0](https://github.com/PrivMITLab/MediaX/compare/v0.1.0...v0.2.0) (2026-12-20)


### Features

* **core:** add EngineRegistry/Router, MPV JSON IPC, ComponentManifest & auto size report ([#30](https://github.com/PrivMITLab/MediaX/issues/30)) ([46f0176](https://github.com/PrivMITLab/MediaX/commit/46f0176058512d1f7520f376abbf2ab2a0debf44))
* **playlist:** ✨ add per-video thumbnails, Inspect & Save thumbnail + engine-versions CI ([#37](https://github.com/PrivMITLab/MediaX/issues/37)) ([e34dde1](https://github.com/PrivMITLab/MediaX/commit/e34dde1c81c0d15c9da132929b39ae3171a164d9))
* **site:** ✨ show full changelog, docs hub, security board and OG preview ([40316b6](https://github.com/PrivMITLab/MediaX/commit/40316b637a20ac59f294b080ee3ca4fd4bd6aba0))
* **ui:** add icons and smooth collapsible/expandable sidebar ([f365b46](https://github.com/PrivMITLab/MediaX/commit/f365b46c31075b6d31a4fc24e7e59f8bdfa76a86))
* **ui:** apply midnight-violet PageHeader, Card gradient, ProgressBar, and full-width status bar ([c1fde28](https://github.com/PrivMITLab/MediaX/commit/c1fde281e87f039a5f46a4fabe0c750c03b50f69))
* **ui:** premium midnight-violet redesign with gradient nav, icon StatCards, version badge, and theme toggle ([f4ef844](https://github.com/PrivMITLab/MediaX/commit/f4ef84448ebe5d265078117c43ec4300d136e248))
* v0.1.0-alpha.3 - premium UI redesign, silent Windows CLI, playlist/library/history & VLC fixes ([a1ffb4f](https://github.com/PrivMITLab/MediaX/commit/a1ffb4f639ce352a0d22f1d3a3e014be66f7bd25))
* v0.1.0-alpha.4 social media, image downloader, live streams, SVG icons & website fixes ([#27](https://github.com/PrivMITLab/MediaX/issues/27)) ([72547a2](https://github.com/PrivMITLab/MediaX/commit/72547a26b810fada42d6288bdade05087f8f7b92))
* v0.1.0-alpha.6 Terminal & Logs, Playlist scroll fix, Retry all failed, History Play & Format summary ([#29](https://github.com/PrivMITLab/MediaX/issues/29)) ([9348f33](https://github.com/PrivMITLab/MediaX/commit/9348f335b2111cd79b44576e9630789f8f1de8fd))


### Bug Fixes

* add ScrollView to New Download/Formats, VLC-first playback, and app updates in Diagnostics ([4f11073](https://github.com/PrivMITLab/MediaX/commit/4f110738b5648d678c02e52d2a3595c874f62079))
* add ScrollView to New Download/Formats, VLC-first playback, and app updates in Diagnostics ([c45a73d](https://github.com/PrivMITLab/MediaX/commit/c45a73dc435da9c0ad51488c12cf00c13da2e374))
* **app:** 🐛 speed up diagnostics and polish dashboard, credits layout ([b2765a2](https://github.com/PrivMITLab/MediaX/commit/b2765a2a662a27cdcfcfccc7d083466dd02c1c7e))
* **ci:** 🐛 use MEDIAX_START_PAGE for deterministic 16-page screenshot capture ([#35](https://github.com/PrivMITLab/MediaX/issues/35)) ([73ffc2f](https://github.com/PrivMITLab/MediaX/commit/73ffc2fac4f2473967e562bc8c9c5f7bc3c208c9))
* **ci:** 🐛 use PrintWindow for clean 1180x760 screenshots & bump to 0.1.0-alpha.8 ([#38](https://github.com/PrivMITLab/MediaX/issues/38)) ([14d4b8e](https://github.com/PrivMITLab/MediaX/commit/14d4b8e16d27d3a68d4333600ddc6428679cd3fd))
* **ci:** resolve Slint width binding loop and satisfy rustfmt ([9e584e0](https://github.com/PrivMITLab/MediaX/commit/9e584e069c9c4cb328f5f274db82e139e5d1a10e))
* **ci:** update stream_args test assertion and satisfy rustfmt ([6d731b3](https://github.com/PrivMITLab/MediaX/commit/6d731b3e8d01c4122ef63faa5513309714109e67))
* **player:** avoid VLC youtube.lua 00:00 bug, pass referrer/caching, prefer muxed stream ([ea0e585](https://github.com/PrivMITLab/MediaX/commit/ea0e585bc6640bf75eebcb5ae50af8c1a5cb8e4d))
* **playlist:** fix 0-entries bug, add cover thumbnail, and add Video/Audio format & quality selectors ([bc8e0ae](https://github.com/PrivMITLab/MediaX/commit/bc8e0ae5305010370a1c582cca2dd808d6575f5a))
* **security:** 🔒 upgrade rusqlite/libsqlite3-sys and add OSV ignore policy ([bbf951e](https://github.com/PrivMITLab/MediaX/commit/bbf951e792add3d7f67b852cf0ad9354775f2bcf))
* **ui:** fix History toolbar height, add Library Change folder & Play button, shorten VLC status ([ffa84ac](https://github.com/PrivMITLab/MediaX/commit/ffa84acc43e5d44fed89984346650a5e07413f3a))
* v0.1.0-alpha.5 UX/scrolling fixes, WinError 32/retry spam, Live Streams guard & release title ([#28](https://github.com/PrivMITLab/MediaX/issues/28)) ([6e321fe](https://github.com/PrivMITLab/MediaX/commit/6e321febe41f2c5ffa5896d666d5f5bac05bcc99))
* **windows:** 🐛 stop spawning vlc.exe --version popup and hang on startup ([#33](https://github.com/PrivMITLab/MediaX/issues/33)) ([631c686](https://github.com/PrivMITLab/MediaX/commit/631c6861ba0b3ebf57eaae57215bd133f45f1c0f))
* **windows:** fix ControlFlow path, improve queue Open fallback, taller Subtitles card ([bdd411b](https://github.com/PrivMITLab/MediaX/commit/bdd411b578c90b4f73f43d6fdd6738a0463fab69))
* **windows:** fix ControlFlow path, improve queue Open fallback, taller Subtitles card ([042f4e0](https://github.com/PrivMITLab/MediaX/commit/042f4e03c8dcebb721c1eb094b98cbe4188b48fc))
* **windows:** suppress flashing CMD windows via CREATE_NO_WINDOW on all CLI subprocesses ([3e0d10c](https://github.com/PrivMITLab/MediaX/commit/3e0d10ce4fcf0a91559f28cd7b380d942343cfe9))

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
