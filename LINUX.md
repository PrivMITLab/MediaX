# Linux Guide

MediaX provides a portable `x86_64` Linux binary (`MediaX-Linux`) built on Ubuntu runners in GitHub Actions.

## Quick Start

1. Download `MediaX-Linux` from [GitHub Releases](https://github.com/PrivMITLab/MediaX/releases).
2. Make it executable:
   ```bash
   chmod +x MediaX-Linux
   ./MediaX-Linux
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
- **Watch / Preview**: Opens the preview URL or local file in your default browser/player (`wry` embedded WebView2 is Windows-only).
- **Packaging**: AppImage/Flatpak packages are listed on the [ROADMAP.md](ROADMAP.md).
