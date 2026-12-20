# System Requirements

## Supported Platforms

| Platform | Minimum OS | Architecture | Status |
|---|---|---|---|
| Windows | Windows 10 21H2 / Windows 11 | x64 (`x86_64`) | Stable |
| Android | Android 11 (API 30) | ARM64 | Stable (debug-signed release APK) |
| Linux | Modern glibc distros (Ubuntu 22.04+ or equivalent) | x64 (`x86_64`) | Portable binary |
| macOS | macOS 13+ | Apple Silicon (`aarch64`) | Portable binary |

## Download Sizes & Times

Published asset sizes for the latest release (download-only estimates; 1 MB/s = 8 Mbps):

| Download | Size | @ 2 MB/s | @ 10 MB/s | @ 50 MB/s |
|---|---|---|---|---|
| Windows installer (`.exe`) | 9.7 MB | ~5 s | ~1 s | < 1 s |
| Windows portable (`.zip`) | 11.6 MB | ~6 s | ~1.2 s | < 1 s |
| Linux x64 (`.tar.gz`) | 13.0 MB | ~7 s | ~1.3 s | < 1 s |
| macOS Apple Silicon (`.tar.gz`) | 10.3 MB | ~5 s | ~1 s | < 1 s |
| Android arm64 (`.apk`) | 25.3 MB | ~13 s | ~2.5 s | ~0.5 s |
| Android debug (`.apk`) | 27.0 MB | ~14 s | ~3 s | ~0.6 s |
| `yt-dlp` (auto-installed, one-time) | ≈ 3 MB | ~2 s | < 1 s | < 1 s |
| `FFmpeg` + `ffprobe` (auto-installed, one-time) | ≈ 80 MB | ~40 s | ~8 s | ~2 s |

A Windows installer first run is ≈ 93 MB total (~47 s at 2 MB/s, ~10 s at 10 MB/s, ~2 s at 50 MB/s); engines are cached and reused on later launches.

## Hardware

- **RAM**: 512 MB minimum; 2 GB+ recommended when merging or converting HD/4K video with FFmpeg.
- **Storage**: ≈ 10–12 MB app (≈ 25–27 MB APK on Android) + ≈ 85 MB engines (`yt-dlp`, `ffmpeg`, `ffprobe`) + free space for downloaded media.
- **Network**: Internet connection required for fetching metadata, downloading media, and the one-time engine setup/updates.

## Engine Dependencies

MediaX checks for these automatically in **Diagnostics**:

| Dependency | Purpose | Official Source |
|---|---|---|
| `yt-dlp` | Metadata extraction, format listing, downloading | https://github.com/yt-dlp/yt-dlp |
| `ffmpeg` | Video/audio merging, conversion, remuxing | https://ffmpeg.org/download.html |
| `ffprobe` | Media stream probing and inspection | Bundled with FFmpeg |

On Windows, MediaX can download official `yt-dlp` and `ffmpeg` builds into its app-managed directory with SHA-256 verification. You can also install them manually via your system package manager and ensure they are on `PATH`.

## Optional Platform Components

- **Windows**: Microsoft Edge WebView2 Runtime (preinstalled on Windows 11 and most Windows 10 systems) for the embedded Watch / Preview fallback window. Without VLC or WebView2, MediaX falls back to your default browser.
- **VLC** (all desktops, optional): used for Watch / Preview direct streams and local playback when found; otherwise the embedded WebView2 player (Windows) or default browser/player is used.
- **Linux**: `libnotify` (`notify-send`) for desktop completion/failure notifications.
- **macOS**: Built-in `osascript` is used for native notifications.

## If the download doesn't work on your PC

See the **“If the download doesn't work on your PC”** section in the [README](../../README.md#-install) and [TROUBLESHOOTING.md](TROUBLESHOOTING.md) for browser/SmartScreen blocks, VC++ runtime, Linux shared libraries, macOS Gatekeeper, Android install issues and SHA-256 verification.
