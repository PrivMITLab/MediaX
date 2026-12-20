# Linux Guide

MediaX provides a portable `x86_64` Linux archive `MediaX-<version>-Linux-x64.tar.gz` (~13.1 MB) built on Ubuntu runners in GitHub Actions.

## Quick Start

1. Download `MediaX-<version>-Linux-x64.tar.gz` from [GitHub Releases](https://github.com/PrivMITLab/MediaX/releases) and verify it against `SHA256SUMS.txt`.
2. Extract and make the binary executable:
   ```bash
   tar -xzf MediaX-<version>-Linux-x64.tar.gz
   chmod +x MediaX
   ./MediaX
   ```

## Runtime Dependencies

Install the standard windowing/font libraries if not already present (Debian/Ubuntu example):

```bash
sudo apt-get update
sudo apt-get install -y \
  libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libxcb1 libxcb-render0 libxcb-shape0 libxcb-xfixes0 \
  libfontconfig1 libnotify-bin
```

Install the media engines (or use your distro's package manager):

```bash
sudo apt-get install -y ffmpeg
# Install the latest yt-dlp release from https://github.com/yt-dlp/yt-dlp
```

## Platform Notes

- **Notifications**: Uses `notify-send` (`libnotify-bin`) when installed. Safe no-op if unavailable.
- **Watch / Preview**: Plays in VLC when installed; otherwise opens the preview URL or local file in your default browser/player (`wry` embedded WebView2 is Windows-only).
- **Wayland issues**: try `SLINT_BACKEND=winit-software ./MediaX` or run under XWayland.
- **Troubleshooting**: If the archive does not run, see [TROUBLESHOOTING.md](TROUBLESHOOTING.md) or the “If the download doesn't work on your PC” section of the [README](../../README.md#-install).
- **Packaging**: AppImage/Flatpak packages are listed on the [ROADMAP.md](ROADMAP.md).
