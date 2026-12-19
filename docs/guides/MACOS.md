# macOS Guide

MediaX provides a portable Apple Silicon (`aarch64-apple-darwin`) binary (`MediaX-macOS`) built on `macos-latest` GitHub Actions runners.

## Quick Start

1. Download `MediaX-macOS` from [GitHub Releases](https://github.com/PrivMITLab/MediaX/releases).
2. Make it executable:
   ```bash
   chmod +x MediaX-macOS
   ./MediaX-macOS
   ```

## Gatekeeper (Unsigned Build)

Because release binaries are currently unsigned, macOS Gatekeeper may block the first launch. You can inspect and remove the quarantine attribute if you verified the checksum from `SHA256SUMS.txt`:

```bash
xattr -d com.apple.quarantine ./MediaX-macOS
```

## Installing Engines

Using [Homebrew](https://brew.sh/):

```bash
brew install yt-dlp ffmpeg
```

## Platform Notes

- **Notifications**: Uses built-in `osascript` to display native macOS notifications.
- **Watch / Preview**: Opens the preview URL or local file in your default browser/player (the embedded WebView2 player is Windows-only).
