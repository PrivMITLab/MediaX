# System Requirements

## Supported Platforms

| Platform | Minimum OS | Architecture | Status |
|---|---|---|---|
| Windows | Windows 10 21H2 / Windows 11 | x64 (`x86_64`) | Stable |
| Android | Android 11 (API 30) | ARM64 | Stable (debug-signed release APK) |
| Linux | Modern glibc distros (Ubuntu 22.04+ or equivalent) | x64 (`x86_64`) | Portable binary |
| macOS | macOS 13+ | Apple Silicon (`aarch64`) | Portable binary |

## Hardware

- **RAM**: 512 MB minimum; 2 GB+ recommended when merging or converting HD/4K video with FFmpeg.
- **Storage**: ~100 MB for MediaX + engines (`yt-dlp`, `ffmpeg`, `ffprobe`), plus free space for downloaded media.
- **Network**: Internet connection required for fetching metadata, downloading media, and updating engine binaries.

## Engine Dependencies

MediaX checks for these automatically in **Diagnostics**:

| Dependency | Purpose | Official Source |
|---|---|---|
| `yt-dlp` | Metadata extraction, format listing, downloading | https://github.com/yt-dlp/yt-dlp |
| `ffmpeg` | Video/audio merging, conversion, remuxing | https://ffmpeg.org/download.html |
| `ffprobe` | Media stream probing and inspection | Bundled with FFmpeg |

On Windows, MediaX can download official `yt-dlp` and `ffmpeg` builds into its app-managed directory with SHA-256 verification. You can also install them manually via your system package manager and ensure they are on `PATH`.

## Optional Platform Components

- **Windows**: Microsoft Edge WebView2 Runtime (preinstalled on Windows 11 and most Windows 10 systems) for the embedded Watch / Preview window. Without it, MediaX falls back to your default browser.
- **Linux**: `libnotify` (`notify-send`) for desktop completion/failure notifications.
- **macOS**: Built-in `osascript` is used for native notifications.
