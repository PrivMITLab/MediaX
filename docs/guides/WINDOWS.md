# WINDOWS.md

Windows 10 / 11, x64.

## What ships

| Artifact | Description |
| --- | --- |
| `MediaX-<version>-Windows-x64-Setup.exe` | Inno Setup installer: Start-menu shortcut (with AppUserModelID), optional desktop shortcut, version info, uninstaller, log folder |
| `MediaX-<version>-Windows-x64-Portable.zip` | Portable archive containing `MediaX.exe`; no installer, settings still stored in `%APPDATA%\MediaX` |

Both are produced by the `build.yml` GitHub Actions workflow on every `v*` tag, together with `SHA256SUMS.txt`. Nothing is published unless the tag matches the root `VERSION` file, the build passes and the unit tests pass.

MSI: currently not shipped. Inno Setup covers the installer requirements; a WiX-based MSI can be added later without changing the app.

## Unsigned Installer Warning (SmartScreen / Smart App Control)

> **Not yet verified by Microsoft.** This installer is not yet signed with a certificate Microsoft verifies, so Windows does not know its publisher and warns twice before installing:
>
> 1. If your browser says the file is not commonly downloaded, choose **Keep**, then **Keep anyway**.
> 2. When you open it, Windows says “Windows protected your PC” with an unknown publisher. Choose **More info**, then **Run anyway**.
> 3. If Smart App Control is on, Windows blocks this build and offers no way to run it. Please keep Smart App Control on and wait for the signed build.

## Requirements

- Windows 10 or 11 (x64).
- **Nothing else to install manually.** `yt-dlp`, `FFmpeg` and `ffprobe` are installed automatically by the in-app dependency manager on first launch.
- Optional: **WebView2 Runtime** for the embedded preview window. Preinstalled on Windows 11; on Windows 10 install it once from [Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/). Without it, **Watch / Preview** and **Open in browser** open your default browser instead.
- If the exe fails to start with a missing-DLL error, install the [Microsoft Visual C++ 2015–2022 Redistributable (x64)](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist). It is already present on essentially every up-to-date Windows system.
- Optional: VLC for "Play file" (otherwise the system default player is used).

## Data locations

| Purpose | Path |
| --- | --- |
| Settings + database | `%APPDATA%\MediaX\mediax.sqlite` |
| Managed yt-dlp / FFmpeg / ffprobe binaries | `%APPDATA%\MediaX\bin` |
| Thumbnails | `%APPDATA%\MediaX\thumbs` |
| Logs | `%APPDATA%\MediaX\logs\app.log` (daily rotation) |
| Default download dir | `%USERPROFILE%\Videos\MediaX` (configurable in Settings) |

The installer removes only `%APPDATA%\MediaX\bin` on uninstall — your downloaded media and history stay untouched.

## Engines on Windows

- No Python is required: the dependency manager downloads the standalone `yt-dlp.exe` from the official yt-dlp GitHub releases and verifies it against the published `SHA2-256SUMS` before swapping it in.
- **FFmpeg + ffprobe** are installed from the official GyanD `ffmpeg-release-essentials` build; the download is verified against the SHA-256 checksum published by gyan.dev, extracted, staged in `bin\.staging`, and swapped in atomically (previous binaries kept as `.bak`).
- If `yt-dlp`, `ffmpeg` or `ffprobe` are already on `PATH`, they are detected and used instead; "Update engines" installs managed copies.
- The one-time setup is triggered on first launch and can be re-run any time from **Diagnostics → Update engines**.

## Preview player

- **Watch / Preview** resolves a direct stream with `yt-dlp -g` (`best[height<=720][ext=mp4]/best[height<=720]/best`) and plays it in an embedded WebView2 window with a native HTML5 `<video>` element (HLS via `hls.js`).
- If resolving fails, the YouTube embed / source watch page is loaded in the same window.
- If the embedded window cannot start, the page opens in your default browser and a toast explains why. **Open in browser** is always available.
- The player window has its own message loop (`ControlFlow::Wait`) so it uses no CPU while idle.

## Notifications

- When **Settings → Show notifications when downloads finish** is enabled, MediaX raises a native Windows toast in addition to the in-app toast, for: download finished, download failed, processing complete, engines ready.
- Toasts are shown under the app identity `PrivMITLab.MediaX`; on first use the app creates `HKCU\Software\Classes\AppUserModelId\PrivMITLab.MediaX` (`DisplayName = MediaX`). If Windows rejects the custom identity, MediaX falls back to the standard Windows toast identity automatically.
- If no toast appears, check **Settings → System → Notifications** and Focus Assist / Do Not Disturb.

## Shortcuts

- `Ctrl+1…9`, `Ctrl+0` — switch pages (Dashboard … Settings)
- `Ctrl+B` — toggle dark/light theme
- `Enter` in a LineEdit triggers the primary action (fetch/search)
- `Enter` / Esc dismiss focused dialogs as usual

## Building locally

See [BUILD.md](BUILD.md) → "Windows installer". The portable exe is simply the output of `cargo build --release -p mediax-app` renamed.
