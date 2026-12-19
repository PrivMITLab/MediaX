# MediaX Roadmap

This roadmap tracks planned and completed work for MediaX. Priorities may shift based on community feedback and platform support.

## Completed (v0.1.0 – v0.1.3)

- [x] Core download engine powered by Rust, Tokio, SQLite, yt-dlp, FFmpeg, and FFprobe
- [x] Slint desktop UI with queue, history, format selector, playlist support, audio studio, media converter, and diagnostics
- [x] Live download progress, speed, size, and ETA driven by yt-dlp JSON events
- [x] Windows in-app Watch / Preview player (WebView2) with external browser fallback
- [x] Native OS notifications (Windows toast, macOS `osascript`, Linux `notify-send`)
- [x] Single-source-of-truth versioning (`VERSION` + `scripts/version.py`)
- [x] GitHub Actions CI, multi-platform builds (Windows, Linux, macOS, Android), and GitHub Pages showcase site
- [x] Automated screenshot capture workflow on Windows CI
- [x] Release Please, Dependabot, Gitleaks, OSV-Scanner, Trivy, and PR dependency review

## Planned

- [ ] Code signing for Windows installers and macOS app bundles
- [ ] Linux packaging formats (AppImage / Flatpak)
- [ ] Automated screenshot refresh PRs from CI captures
- [ ] Richer media library filtering and batch operations
- [ ] Expanded Android ABI builds and UI refinements
- [ ] Dedicated performance benchmark CI workflow with tracked metrics
