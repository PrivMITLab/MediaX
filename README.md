<div align="center">

<img src="docs/banner.png" alt="MediaX banner" width="100%"/>

# MediaX

**Download. Convert. Manage.**

A professional, local-first media downloader & converter for
**Windows 10/11 · Linux · macOS · Android 11+**
built in **Rust** with a **Slint** UI, powered by **yt-dlp** and **FFmpeg**.

[![CI](https://github.com/PrivMITLab/MediaX/actions/workflows/ci.yml/badge.svg)](https://github.com/PrivMITLab/MediaX/actions/workflows/ci.yml)
[![Desktop builds](https://github.com/PrivMITLab/MediaX/actions/workflows/build.yml/badge.svg)](https://github.com/PrivMITLab/MediaX/actions/workflows/build.yml)
[![Android APK](https://github.com/PrivMITLab/MediaX/actions/workflows/android.yml/badge.svg)](https://github.com/PrivMITLab/MediaX/actions/workflows/android.yml)
[![Release](https://img.shields.io/badge/release-v0.1.3-7C3AED.svg)](../../releases/latest)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Android-06B6D4.svg)
![Tests](https://img.shields.io/badge/tests-88%20passing-22C55E.svg)

[Download](#-install) · [Features](#-feature-overview) · [Build from source](#-building) · [FAQ](#-faq) · [Roadmap](#-roadmap)

</div>

---

## Why MediaX

Command-line yt-dlp is powerful — and intimidating. MediaX exposes the maximum
applicable power of yt-dlp and FFmpeg through a fast, modern, dark-mode GUI:

- **Zero terminal** — no console window, no shell scripts, no copying flags.
- **Zero manual setup** — on first launch the app downloads yt-dlp and FFmpeg
  from their *official* releases, verifies SHA-256 checksums, and activates
  them. Nothing else to install (no Python needed on Windows).
- **Zero telemetry** — local-first, no account, no cloud, no tracking.
- **Play before you download** — watch any fetched video (and live streams)
  in the embedded player window, then download exactly what you want.

```text
yt-dlp (structured JSON progress)  ─┐
                                    ├─►  mediax-core (Rust)  ─►  Slint UI
FFmpeg / FFprobe (processing)      ─┘         │
                                          SQLite (history, settings, archive)
```

## 📥 Install

### Windows 10/11 (recommended)

1. Grab **`MediaX-Setup.exe`** (or the portable `MediaX-Portable.exe`) from the
   [latest release](../../releases/latest).
2. Launch it. On first start MediaX runs a **one-time setup**: yt-dlp and FFmpeg
   are downloaded from their official channels with SHA-256 verification —
   progress is shown in the app. After that, paste a URL and go.

### Linux / macOS

Build from source ([BUILD.md](BUILD.md)), then let the same in-app dependency
manager fetch the engines. Linux needs the standard Slint dev libraries
(listed in BUILD.md).

### Android 11+

Buildable scaffold: the Gradle project embeds CPython + yt-dlp via Chaquopy
with a foreground download service and adaptive launcher icon. Honest
capability list in [ANDROID.md](ANDROID.md).

## ✨ Feature overview

| Area | What works today |
| --- | --- |
| **Download engine** | yt-dlp with argument-array invocation, structured `%(progress)j` JSON progress (no terminal scraping), retries, rate limit, fragment concurrency, download archive, output templates |
| **Auto-setup & updates** | first-run engine installer + one-click engine updates, SHA-256 verified, staged swap with `.bak` rollback |
| **In-app player** | embedded WebView2 player window (Windows) for fetched videos and **live streams**; system-browser fallback elsewhere |
| **Format selection** | automatic best video+audio, resolution-capped selectors, manual format-id merge via FFmpeg, only source-available resolutions offered (144p–4320p ladder) |
| **Thumbnails & preview** | real video thumbnails (jpg/png/webp) on the New Download card, embedded player for preview before download |
| **Audio Studio** | best-audio extraction, MP3/M4A/AAC/WAV/FLAC, bitrate control, metadata + cover embedding |
| **Playlists** | flat fetch, duplicate removal, per-entry selection, ranges, `--playlist-items` generation, full-playlist download |
| **Subtitles** | track listing (manual + auto), language selection, SRT/VTT, subtitle-only download, embedding |
| **Queue** | priorities, concurrency slots, live %/speed/ETA/size, pause/resume (`.part`), cancel, auto-retry, scheduled start (HH:MM) |
| **FFmpeg Studio** | ffprobe inspection, remux MP4/MKV, transcode H.264/H.265/VP9, scale, fps, CRF presets, live progress, cancellation, never overwrites silently |
| **History & Library** | SQLite history with search/filter/sort, re-download, duplicate detection, media library scan, temp cleanup |
| **UI/UX** | dark/light themes, animated sidebar with hover indicators, smooth progress bars, toasts, empty/loading/error states, keyboard shortcuts (Ctrl+1..9/0, Ctrl+B), clipboard URL detection |

See [FEATURES.md](FEATURES.md) for the complete matrix and
[ARCHITECTURE.md](ARCHITECTURE.md) for the module map.

## 🖥️ The twelve screens

| # | Screen | Highlights |
| --- | --- | --- |
| 1 | Dashboard | live engine status, setup banner, queue/failed/history counters, quick-start |
| 2 | New Download | URL paste, thumbnail + metadata card, Watch/Preview button, quality picker |
| 3 | Format Explorer | full format table — codec, fps, bitrate, size, `format_id` |
| 4 | Download Queue | priorities, slots, live %/speed/ETA, pause/resume/cancel/retry |
| 5 | Playlist Manager | per-entry selection, ranges, duplicate detection |
| 6 | Audio Studio | MP3/M4A/AAC/WAV/FLAC, bitrate, metadata + cover |
| 7 | FFmpeg Studio | probe/convert/scale, CRF presets, cancellable jobs |
| 8 | Media Library | output folder scan, thumbnails, open/copy |
| 9 | Download History | SQLite search/filter/sort, one-click re-download |
| 10 | Settings | output templates, rate limits, retries, archive, theme |
| 11 | Advanced Settings | extractor args, fragment concurrency, custom yt-dlp arguments |
| 12 | Diagnostics | engine versions, in-app updates, log viewer |

## 🛠️ Building

```bash
cargo build --release -p mediax-app     # desktop binary
cargo test -p mediax-core               # 80 unit tests
```

Full instructions: [BUILD.md](BUILD.md). Windows packaging:
[WINDOWS.md](WINDOWS.md).

## ❓ FAQ

**A terminal opens together with the app?**
Fixed in v0.1.1 — release builds are GUI-subsystem applications.

**The download button does nothing?**
That was the missing-FFmpeg case: best-quality downloads merge a video and an
audio stream, which needs FFmpeg. v0.1.1 installs it automatically on first
launch; you can also trigger it from **Diagnostics → Update engines**.

**The thumbnail tile is empty?**
Fixed in v0.1.1 — YouTube covers are usually `.webp` and MediaX now decodes
every common image format.

**Can I watch a video inside MediaX?**
Yes — fetch a URL, press **Watch / Preview**. YouTube videos and live streams
open in an embedded player window (Windows). Linux/macOS open the system
browser.

**Do I need Python?**
Not on Windows — the managed `yt-dlp.exe` is a standalone binary. Android uses
an embedded CPython via Chaquopy.

**Speed / size / ETA showed `--` and `0 B`?**
Fixed in v0.1.2: yt-dlp's post-download phase lines (`[Merger]`,
`[EmbedThumbnail]`) no longer erase the live counters, the true merged output
path is parsed from the `[Merger]` status line, and the verified on-disk size
is recorded in the queue and history.

**History said "file moved" / downloads went to the wrong folder?**
Fixed in v0.1.2 — the download template is now joined with your configured
download directory, so files land in `Downloads\MediaX` and history records
an absolute path.

**The maximize button did nothing?**
Fixed in v0.1.2 — the window had a hard-coded size. It now opens at
1180×760, is freely resizable, and has a 940×600 minimum.

**A download showed "Completed" with 0 B and no file?**
Fixed in v0.1.3 — the real root cause: MediaX never checked yt-dlp's exit
code, so a failed run (format unavailable, disk/name errors) was reported as
"Completed". Failed runs now surface yt-dlp's actual error message, and
successful ones keep verified byte counts.

**Can I rename the downloaded file?**
Yes (v0.1.3) — "Save as" on the New Download page sets a custom name; the
extension is added automatically. The New Download page also shows the BEST
video and audio formats with sizes, the final merge container (MP4/WebM),
and a warning when the URL is already in your history (duplicate detection).

**Where is the readable download date?**
v0.1.3 history rows show "Downloaded 19 Dec 2026, 09:31 AM" in your local
timezone instead of a raw UTC timestamp.

**Which player is used to open files?**
MediaX detects VLC (Diagnostics shows the resolved path) and plays videos
with it directly; otherwise the system default player opens the file.

**Which sites are supported?**
Everything yt-dlp supports — YouTube, YouTube Live, Instagram, Facebook, X/Twitter,
TikTok, Twitch, SoundCloud, Dailymotion and hundreds more. Paste any URL and
MediaX fetches its metadata.

**Does it bypass DRM or paywalls?**
No, and it never will. MediaX respects copyright and website rules; use it
only for content you own or are authorized to download.

## 🗺️ Roadmap

- [x] Core engines, queue, FFmpeg studio, 12-screen UI (v0.1.0)
- [x] One-time auto-setup, webp thumbnails, in-app player, UI animations (v0.1.1)
- [x] Live speed/ETA/size in the queue, correct output paths, resizable window, row hover states (v0.1.2)
- [x] Exit-code correctness (no fake "Completed"), BEST-format badges, save-as rename, duplicate warnings, friendly history dates, VLC playback backend, scrollable long pages (v0.1.3)
- [ ] Android: Slint UI mount + SAF integration (track in [ANDROID.md](ANDROID.md))
- [ ] Cross-platform embedded player (Linux/macOS webview)
- [ ] Download scheduling dashboard and bandwidth throttle UI polish

## 📚 Documentation

[BUILD.md](BUILD.md) · [ARCHITECTURE.md](ARCHITECTURE.md) ·
[FEATURES.md](FEATURES.md) · [WINDOWS.md](WINDOWS.md) ·
[ANDROID.md](ANDROID.md) · [TROUBLESHOOTING.md](TROUBLESHOOTING.md) ·
[SECURITY.md](SECURITY.md) · [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) ·
[CONTRIBUTING.md](CONTRIBUTING.md)

## ⚖️ Responsible use

MediaX is a front-end for yt-dlp. Download only content you own or are
authorized to download. The application does **not** bypass DRM, paywalls or
access controls, sends no telemetry and requires no account.

## 👤 Developer

**PrivMITLab** — GitHub: [PrivMITLab](https://github.com/PrivMITLab)
Repository: <https://github.com/PrivMITLab/MediaX>
License: MIT for the application code; yt-dlp, FFmpeg and Slint keep their own
licenses (see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)).
