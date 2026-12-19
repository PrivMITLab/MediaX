# MediaX

![MediaX banner](docs/banner.png)

![CI](https://github.com/PrivMITLab/MediaX/actions/workflows/ci.yml/badge.svg)
![Desktop builds](https://github.com/PrivMITLab/MediaX/actions/workflows/build.yml/badge.svg)
![Android APK](https://github.com/PrivMITLab/MediaX/actions/workflows/android.yml/badge.svg)
![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Android-7C3AED.svg)

**"Download. Convert. Manage."**

A professional, local-first media downloader for **Windows, Linux, macOS and Android**, built in **Rust** with a **Slint** UI and powered by **yt-dlp** and **FFmpeg**.

- GitHub: https://github.com/PrivMITLab/MediaX
- Developer: PrivMITLab (GitHub: `PrivMITLab`)
- License: MIT for the application code; third-party engines keep their own licenses (see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md))
- Status: **v0.1.0 MVP** — the Rust core, desktop UI, CI/CD and release automation are implemented and tested; the Android integration is a Phase-8 scaffold with an honest capability list (see [ANDROID.md](ANDROID.md))

```
yt-dlp (structured JSON progress)  ─┐
                                    ├─►  mediax-core (Rust)  ─►  Slint UI
FFmpeg / FFprobe (processing)      ─┘         │
                                          SQLite (history, settings, archive)
```

## Feature overview

| Area | What works today |
| --- | --- |
| Download engine | yt-dlp with argument-array invocation, structured `%(progress)j` JSON progress (no terminal scraping), retries, rate limit, fragment concurrency, download archive, output templates |
| Format selection | Automatic best video+audio, resolution-capped selectors, manual format-id merge (video+audio via FFmpeg), only source-available resolutions are offered (144p–4320p ladder) |
| Audio Studio | Best-audio extraction, MP3/M4A/AAC/WAV/FLAC conversion, bitrate control, metadata + thumbnail embedding, lossy/lossless explanation |
| Playlists | Flat fetch, duplicate removal, per-entry selection, ranges, `--playlist-items` generation, full-playlist download |
| Subtitles | Track listing (manual + auto), language selection, SRT/VTT conversion, subtitle-only download, embedding |
| Queue | Priorities, concurrency slots, live %/speed/ETA/size, pause/resume (`.part` resume), cancel, auto-retry, manual retry, scheduled start (HH:MM) |
| FFmpeg Studio | FFprobe pre-inspection, remux MP4/MKV, transcode (H.264/H.265/VP9), audio codecs, scale, fps, CRF presets, live progress, cancellation, never overwrites silently |
| History & Library | SQLite history with search/filter/sort, re-download, open location, copy URL, duplicate detection, media library scan, thumbnail caching, temp cleanup |
| Dependency manager | Engine detection, version display, official-source updates with SHA-256 verification, staging + rollback (never silently replaces a working binary) |
| UI | Dark/light themes, sidebar navigation, 12 screens, toasts, empty/loading/error states, keyboard shortcuts (Ctrl+1..9/0, Ctrl+B), clipboard URL detection |

See [FEATURES.md](FEATURES.md) for the full list and [ARCHITECTURE.md](ARCHITECTURE.md) for how it fits together.

## Showcase

The desktop UI ships twelve screens behind a sidebar navigation, in a dark or light theme:

| # | Screen | Highlights |
| --- | --- | --- |
| 1 | Dashboard | live engine status, queue/failed/history counters, quick-start |
| 2 | New Download | URL paste, metadata preview, resolution & audio format pickers, subtitle selection |
| 3 | Format Explorer | full format table with codec, fps, bitrate, size, `format_id` for manual merges |
| 4 | Download Queue | priorities, concurrency slots, live %/speed/ETA, pause/resume/cancel/retry |
| 5 | Playlist Manager | per-entry selection, ranges, duplicate detection, full-playlist mode |
| 6 | Audio Studio | MP3/M4A/AAC/WAV/FLAC, bitrate, metadata + cover embedding |
| 7 | FFmpeg Studio | ffprobe inspection, remux/transcode/scale, CRF presets, cancellable jobs |
| 8 | Media Library | scan output folder, thumbnail grid, open/copy actions |
| 9 | Download History | SQLite-backed search/filter/sort, one-click re-download |
| 10 | Settings | output templates, rate limits, retries, archive, theme |
| 11 | Advanced Settings | extractor args, fragment concurrency, custom yt-dlp arguments |
| 12 | Diagnostics | engine versions, dependency updates with SHA-256 verification, log viewer |

## Responsible use

MediaX is a front-end for yt-dlp. Download only content you own or are authorized to download. The application does **not** bypass DRM, paywalls or access controls, and it sends no telemetry and requires no account.

## Install

### Windows

1. Grab `MediaX-Setup.exe` from the latest [release](../../releases) (or the portable exe).
2. On first launch, open **Diagnostics** and let the dependency manager fetch yt-dlp and FFmpeg from their official sources (checksum-verified). No Python installation is required.

### Linux / macOS

Build from source ([BUILD.md](BUILD.md)) and run the dependency manager the same way. Linux needs the standard Slint dev libraries (listed in BUILD.md).

### Android

Phase-8 scaffold: the Gradle project embeds CPython + yt-dlp via Chaquopy and posts foreground download notifications. Capabilities and limitations are documented honestly in [ANDROID.md](ANDROID.md).

## Building

```bash
cargo build --release -p mediax-app     # desktop binary
cargo test -p mediax-core               # 78 unit tests
```

Full instructions: [BUILD.md](BUILD.md). Platform packaging: [WINDOWS.md](WINDOWS.md).

## Documentation

- [BUILD.md](BUILD.md) — prerequisites and build steps
- [ARCHITECTURE.md](ARCHITECTURE.md) — module map and data flow
- [FEATURES.md](FEATURES.md) — complete feature matrix
- [WINDOWS.md](WINDOWS.md) — installer, portable build, shortcuts
- [ANDROID.md](ANDROID.md) — Chaquopy strategy, what works, what doesn't yet
- [TROUBLESHOOTING.md](TROUBLESHOOTING.md)
- [SECURITY.md](SECURITY.md) — subprocess safety, checksums, privacy
- [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)
- [CONTRIBUTING.md](CONTRIBUTING.md)

## Development status

Phases 1–7 and 9–10 of the roadmap are complete in this MVP (architecture, core engines, metadata/formats, queue, FFmpeg, UI, Windows packaging, tests/security, CI/CD). Phase 8 (Android) ships as a buildable scaffold with its adapter code in place. Track the remaining Android work in [ANDROID.md](ANDROID.md).
