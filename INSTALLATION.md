# Installation

Download official MediaX releases only from [GitHub Releases](https://github.com/PrivMITLab/MediaX/releases).
Always verify downloads against the published `SHA256SUMS.txt`.

## Windows 10/11 (x64)

- **Installer (recommended)**: Download `MediaX-Setup.exe` and run it. No administrator rights are required (`PrivilegesRequired=lowest`).
- **Portable**: Download `MediaX-Portable.exe` and run it directly from any writable folder.

See [WINDOWS.md](WINDOWS.md) for details, WebView2 notes, and engine setup.

## Android 11+

- Download `MediaX-Android-arm64.apk` (or `MediaX-Android-debug.apk` for testing).
- Enable installation from unknown sources for your browser/file manager when prompted.

See [ANDROID.md](ANDROID.md) for details and permissions.

## Linux (x64)

- Download `MediaX-Linux` from Releases, mark it executable (`chmod +x MediaX-Linux`), and run it.

See [LINUX.md](LINUX.md) for runtime dependencies (`libxkbcommon`, Wayland/X11, `notify-send`, `yt-dlp`, `ffmpeg`).

## macOS (ARM64)

- Download `MediaX-macOS` from Releases, mark it executable (`chmod +x MediaX-macOS`), and run it.

See [MACOS.md](MACOS.md) for Gatekeeper and Homebrew engine notes.

## Verifying Checksums

**PowerShell (Windows):**
```powershell
Get-FileHash .\MediaX-Setup.exe -Algorithm SHA256
```

**Linux / macOS:**
```bash
sha256sum -c SHA256SUMS.txt --ignore-missing
```
