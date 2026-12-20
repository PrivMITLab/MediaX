# macOS Guide

MediaX provides a portable Apple Silicon (`aarch64-apple-darwin`) archive `MediaX-<version>-macOS-arm64.tar.gz` built on `macos-latest` GitHub Actions runners. Requires **macOS 13+** on Apple Silicon (ARM64); Intel Macs are not supported by this pre-release.

## Quick Start

1. Download `MediaX-<version>-macOS-arm64.tar.gz` (~10.3 MB) from [GitHub Releases](https://github.com/PrivMITLab/MediaX/releases) and verify it against `SHA256SUMS.txt`.
2. Extract the archive and make the binary executable:
   ```bash
   tar -xzf MediaX-<version>-macOS-arm64.tar.gz
   chmod +x MediaX
   ./MediaX
   ```

## Gatekeeper (Unsigned Build)

Because release binaries are currently unsigned, macOS Gatekeeper may block the first launch. Right-click the app → **Open**, or allow it in **System Settings → Privacy & Security → Open Anyway**. If Gatekeeper still complains after extracting, remove the quarantine attribute after verifying the checksum:

```bash
xattr -dr com.apple.quarantine MediaX
```

## Installing Engines

MediaX fetches `yt-dlp` (≈ 3 MB) and `FFmpeg + ffprobe` (≈ 80 MB) automatically on first launch with SHA-256 verification. You can also install them with [Homebrew](https://brew.sh/):

```bash
brew install yt-dlp ffmpeg
```

## Platform Notes

- **Notifications**: Uses built-in `osascript` to display native macOS notifications.
- **Watch / Preview**: Plays in VLC when installed; otherwise opens the preview URL or local file in your default browser (the embedded WebView2 player is Windows-only).
- **Troubleshooting**: If the download or app does not open, see [TROUBLESHOOTING.md](TROUBLESHOOTING.md) or the “If the download doesn't work on your PC” section of the [README](../../README.md#-install).
