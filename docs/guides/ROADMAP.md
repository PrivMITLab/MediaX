# MediaX Roadmap

This roadmap tracks completed and planned work for MediaX. Priorities may shift based on community feedback and platform support.

## Completed (`v0.1.0` – `v0.3.0` + post-`v0.3.0` `main`)

- [x] Core download engine powered by Rust, Tokio, SQLite, yt-dlp, FFmpeg, and FFprobe
- [x] Slint desktop UI (16 screens) with grouped collapsible sidebar, SVG icons, dark/light themes, reduced-motion mode, and live `TOTAL SPEED` sparkline
- [x] Fast two-phase metadata fetch with in-memory cache, direct thumbnail download, `SkeletonBlock` / `ShimmerBar` loading states, and Cancel control
- [x] **Turbo Speed Engine** — parallel multi-connection direct HTTP byte-range downloads (1–16 connections) with fallback to resumable `curl -C -`, plus optional `aria2c` acceleration for `yt-dlp`
- [x] **Smart Folder Organization** — automatic per-site (`YouTube/`, `Instagram/`, `Pinterest/`, …) and media-type (`Video/`, `Audio/`, `Images/`, `Thumbnails/`, `Playlists/<name>/`) folders with optional channel and `YYYY-MM/` toggles + live preview
- [x] **Direct File Downloads** — `.exe`, `.zip`, `.iso`, `.pdf` and ordinary HTTP/HTTPS files classified and queued with resumable downloads
- [x] **Power Tools** — Clip/Trim time range (`--download-sections`), SponsorBlock sponsor removal, Split chapters, Batch URL importer, and streaming SHA-256 checksum verification + duplicate scanner
- [x] **Persistent Queue & Controls** — unfinished queue saved in SQLite and restored as `Paused`, filter pills with live counts, `Pause all` / `Resume all`, Dashboard Quick URL bar, and `Folder` shortcut on completed rows
- [x] **Per-video Playlist Queueing** — playlist cover preview, inspect modal, and individual per-video queueing
- [x] **MPV Playback Engine (JSON IPC)** — launches `mpv` with `--input-ipc-server` ahead of VLC, WebView2 (Windows), and system default player; reported in Diagnostics and `mediax info`
- [x] **System Tray + Close-to-Tray** — Slint `1.19` built-in `SystemTrayIcon` (`Show MediaX`, `Pause all`, `Resume all`, `Quit`) with opt-in `minimize_to_tray` setting
- [x] **Browser Extension (MV3) + `127.0.0.1:41923` Token Bridge** — pure `std::net` loopback bridge with constant-time `X-MediaX-Token` validation, Settings Copy Token UI, and Chrome/Edge/Brave extension with badge feedback & real MediaX icons
- [x] **Social Media, Image Downloader, Live Streams & Terminal/Logs** — live `yt-dlp --list-extractors` browser, SSRF-safe image downloads, `--hls-use-mpegts` live recording, and 500-entry safe shell-free console
- [x] **Native OS notifications** (Windows toast, macOS `osascript`, Linux `notify-send`)
- [x] **Optional SignPath Foundation OSS Windows code-signing workflow** in `.github/workflows/build.yml` + `docs/guides/SIGNPATH_SETUP.md`
- [x] Single-source-of-truth versioning (`VERSION` + `scripts/version.py`), Release Please, Dependabot, Gitleaks, OSV-Scanner, Trivy, CodeQL, PR dependency review, and automated Windows CI screenshot captures

## Planned

- [ ] Activate free SignPath Foundation OSS certificate (requires maintainer application + 2 GitHub secrets)
- [ ] Linux packaging formats (AppImage / Flatpak)
- [ ] macOS notarized app bundles
- [ ] Dedicated Download Scheduler UI & per-download bandwidth limits
- [ ] Dedicated MediaX LAN Send (local peer file transfer)
- [ ] Expanded Android ABI builds and UI refinements
- [ ] Automated performance benchmark CI workflow with tracked metrics
