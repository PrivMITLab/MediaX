# Installation

Download official MediaX releases only from [GitHub Releases](https://github.com/PrivMITLab/MediaX/releases).
Always verify downloads against the published `SHA256SUMS.txt`.

## Windows 10/11 (x64)

- **Installer (recommended)**: Download `MediaX-<version>-Windows-x64-Setup.exe` and run it. No administrator rights are required (`PrivilegesRequired=lowest`).
- **Portable**: Download `MediaX-<version>-Windows-x64-Portable.zip`, extract, and run `MediaX.exe`.

> **Not yet verified by Microsoft.** This installer is not yet signed with a certificate Microsoft verifies, so Windows does not know its publisher and warns twice before installing:
> 1. If your browser says the file is not commonly downloaded, choose **Keep**, then **Keep anyway**.
> 2. When you open it, Windows says “Windows protected your PC” with an unknown publisher. Choose **More info**, then **Run anyway**.
> 3. If Smart App Control is on, Windows blocks this build and offers no way to run it. Please keep Smart App Control on and wait for the signed build.

See [WINDOWS.md](WINDOWS.md) for details, WebView2 notes, VLC playback, and engine setup.

## Android 11+

- Download `MediaX-<version>-Android-arm64.apk` (or `MediaX-<version>-Android-debug.apk` for testing).
- Enable installation from unknown sources for your browser/file manager when prompted.

See [ANDROID.md](ANDROID.md) for details and permissions.

## Linux (x64)

- Download `MediaX-<version>-Linux-x64.tar.gz` from Releases, extract, and run `./MediaX`.

See [LINUX.md](LINUX.md) for runtime dependencies (`libxkbcommon`, Wayland/X11, `notify-send`, `yt-dlp`, `ffmpeg`).

## macOS (ARM64)

- Download `MediaX-<version>-macOS-arm64.tar.gz` from Releases, extract, and run `./MediaX`.

See [MACOS.md](MACOS.md) for Gatekeeper and Homebrew engine notes.

## Verifying Checksums

**PowerShell (Windows):**
```powershell
Get-FileHash .\MediaX-<version>-Windows-x64-Setup.exe -Algorithm SHA256
```

**Linux / macOS:**
```bash
sha256sum -c SHA256SUMS.txt --ignore-missing
```
