# MediaX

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
