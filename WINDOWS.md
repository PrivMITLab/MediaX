# WINDOWS.md

Windows 10 / 11, x64.

## What ships

| Artifact | Description |
| --- | --- |
| `MediaX-Setup.exe` | Inno Setup installer: Start-menu shortcut, optional desktop shortcut, version info, uninstaller, log folder |
| `MediaX-Portable.exe` | Single-file portable binary; no installer, settings still stored in `%APPDATA%\MediaX` |

Both are produced by the `build.yml` GitHub Actions workflow on every `v*` tag, together with `SHA256SUMS.txt`. Nothing is published unless the build and the 78 unit tests pass.

MSI: currently not shipped. Inno Setup covers the installer requirements; a WiX-based MSI can be added later without changing the app.

## Data locations

| Purpose | Path |
| --- | --- |
| Settings + database | `%APPDATA%\MediaX\mediax.sqlite` |
| Managed yt-dlp / FFmpeg binaries | `%APPDATA%\MediaX\bin` |
| Thumbnails | `%APPDATA%\MediaX\thumbs` |
| Logs | `%APPDATA%\MediaX\logs\app.log` (daily rotation) |
| Default download dir | `%USERPROFILE%\Videos\MediaX` |

The installer removes only `%APPDATA%\MediaX\bin` on uninstall — your downloaded media and history stay untouched.

## Engines on Windows

- No Python is required: the dependency manager downloads the standalone `yt-dlp.exe` from the official yt-dlp GitHub releases and verifies it against the published `SHA2-256SUMS` before swapping it in (staged update with `.bak` rollback).
- FFmpeg is detected on PATH first; managed download support uses the gyan.dev release builds (SHA-256 published per build). Until the managed FFmpeg downloader ships, install FFmpeg manually and it will be detected automatically.

## Shortcuts

- `Ctrl+1…9`, `Ctrl+0` — switch pages
- `Ctrl+B` — toggle dark/light theme
- LineEdits accept Enter to trigger the primary action (fetch/search)

## Building locally

See BUILD.md → "Windows installer". The portable exe is simply `cargo build --release -p mediax-app` output renamed.
