<div align="center">

<img src="docs/banner.png" alt="MediaX — Download. Convert. Manage." width="100%" />

# MediaX

**Download. Convert. Manage.**

A fast, private, local-first media downloader &amp; converter for
**Windows 10/11 · Linux · macOS · Android 11+**, built in **Rust** with a **Slint** UI,
powered by **yt-dlp** and **FFmpeg**.

[![CI](https://github.com/PrivMITLab/MediaX/actions/workflows/ci.yml/badge.svg)](https://github.com/PrivMITLab/MediaX/actions/workflows/ci.yml)
[![Desktop builds](https://github.com/PrivMITLab/MediaX/actions/workflows/build.yml/badge.svg)](https://github.com/PrivMITLab/MediaX/actions/workflows/build.yml)
[![Android APK](https://github.com/PrivMITLab/MediaX/actions/workflows/android.yml/badge.svg)](https://github.com/PrivMITLab/MediaX/actions/workflows/android.yml)
[![Release](https://img.shields.io/badge/release-v0.1.0-alpha.8-7C3AED.svg?style=flat-square)](../../releases/latest)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Android-06B6D4.svg?style=flat-square)](#-install)
[![Local-first](https://img.shields.io/badge/telemetry-0-22C55E.svg?style=flat-square)](#-privacy)

[**Website**](https://privmitlab.github.io/MediaX/) · [Download](../../releases/latest) · [Features](#-features) · [Requirements](#-requirements) · [Screenshots](#-screenshots) · [Credits](#-credits--thanks) · [Build from source](docs/guides/BUILD.md) · [FAQ](#-faq)

</div>

---

## Why MediaX

Command-line `yt-dlp` is powerful — and intimidating. MediaX puts the full power of
`yt-dlp` and `FFmpeg` behind a clean, fast, native interface:

| | |
|---|---|
| **Zero terminal** | No console windows, no shell scripts, no flags to memorize. |
| **Zero manual setup** | On first launch MediaX downloads the official `yt-dlp` and `FFmpeg` builds, verifies their SHA-256 checksums and activates them automatically. Pasting a URL is all you do. |
| **Zero telemetry** | Local-first: history, settings and media stay on your device. No account, no cloud, no tracking. |
| **Preview before download** | Watch any fetched video — including live streams — in the built-in player, or hand it straight to your browser. |
| **Native notifications** | Windows toast, macOS Notification Center and Linux `notify-send` tell you when a download or conversion finishes, even when the app is minimised. |
| **Never fake progress** | Percentage, speed, ETA and size come from yt-dlp's structured JSON progress — and the exit code is checked, so a failure is never reported as "Completed". |

```text
yt-dlp  (structured JSON progress)  ──┐
                                      ├──▶  mediax-core (Rust)  ──▶  Slint UI
FFmpeg / FFprobe  (processing)      ──┘            │
                                                   └──▶  SQLite (history · settings · archive)
```

## Screenshots

Real captures of the MediaX desktop app running on Windows:

| Dashboard | New Download |
| --- | --- |
| ![Dashboard](docs/screenshots/01-dashboard.png) | ![New Download](docs/screenshots/02-new-download.png) |
| **Format Explorer** | **Download Queue** |
| ![Format Explorer](docs/screenshots/03-format-explorer.png) | ![Download Queue](docs/screenshots/04-queue.png) |
| **Playlists** | **Audio Studio** |
| ![Playlists](docs/screenshots/05-playlists.png) | ![Audio Studio](docs/screenshots/06-audio-studio.png) |
| **FFmpeg Converter** | **Media Library** |
| ![FFmpeg Converter](docs/screenshots/07-ffmpeg-converter.png) | ![Media Library](docs/screenshots/08-media-library.png) |
| **History** | **Settings** |
| ![History](docs/screenshots/09-history.png) | ![Settings](docs/screenshots/10-settings.png) |
| **Advanced** | **Diagnostics** |
| ![Advanced](docs/screenshots/11-advanced.png) | ![Diagnostics](docs/screenshots/12-diagnostics.png) |

More details on the [showcase website](https://privmitlab.github.io/MediaX/#screens).

## ✨ Features

### Downloading
- **Single &amp; batch URLs** — queue several requests, set priorities and concurrency slots.
- **Format Explorer** — every video, audio and subtitle stream with codec, fps, bitrate, size and `format_id`.
- **Smart defaults** — BEST video + audio picked automatically, with sizes and the merge container shown up front; only source-available resolutions are offered (144p–4320p).
- **Playlist Manager** — flat playlist fetch, per-entry selection, ranges, `--playlist-items` generation and duplicate removal.
- **Subtitles** — manual + automatic tracks, SRT/VTT, subtitle-only downloads and embedding.
- **Save as** — custom file name on New Download (extension added automatically).
- **Duplicate detection** — warns when the URL is already in your history.

### Preview &amp; local video player
- **VLC-first playback** — **Watch / Preview** resolves a direct muxed stream via `yt-dlp -g` and launches VLC (`--network-caching=2000`, `--http-referrer`) with full native controls (play/pause, seek, volume, speed, subtitles, audio tracks, fullscreen), avoiding YouTube `Error 153` and broken `youtube.lua` `00:00` issues.
- **Standalone local player** — click **`▶ Play local file`** on **Dashboard** or **Media Library** to open any local video/audio file in VLC (or your system default player).
- If VLC is not installed, Windows falls back to the embedded WebView2 `<video>` player (when a direct stream is available), and every platform always keeps **Open in browser** using the real `watch?v=` URL.

### Windows Unsigned Build Notice (SmartScreen / Smart App Control)
> **Not yet verified by Microsoft.** This installer is not yet signed with a certificate Microsoft verifies, so Windows does not know its publisher and warns twice before installing:
> 1. If your browser says the file is not commonly downloaded, choose **Keep**, then **Keep anyway**.
> 2. When you open it, Windows says “Windows protected your PC” with an unknown publisher. Choose **More info**, then **Run anyway**.
> 3. If Smart App Control is on, Windows blocks this build and offers no way to run it. Please keep Smart App Control on and wait for the signed build.

### Queue &amp; engine management
- Live **% / speed / ETA / size**, pause/resume via `.part` files, cancel, retries and scheduled start (HH:MM).
- **Auto-setup &amp; updates** — one-click engine updates, SHA-256 verified, staged in `bin/.staging` and swapped atomically with `.bak` rollback.
- **Diagnostics &amp; auto-updates** — engine availability, real versions (`yt-dlp`, `ffmpeg`, `ffprobe`, `vlc`), paths, log folder, silent startup update check against GitHub Releases (respecting prerelease channel), and inline changelog preview.
- **System-level notifications** — Windows toast, macOS Notification Center, Linux `notify-send` on download finish, failure, conversion complete and engine setup ready (toggle in Settings).

### Convert, view, debug &amp; organise
- **Social Media &amp; Supported Sites** — detect platform/content type and browse the live searchable `yt-dlp --list-extractors` list with exact extractor count.
- **Direct Image URL Downloader** — SSRF-safe HTTP/HTTPS downloads with 50 MiB limit, magic-byte checks (`JPEG`, `PNG`, `WebP`, `GIF`, `AVIF`), unique filenames, and safe preview.
- **Live Streams** — detect `Live` / `Upcoming` / `Offline / VOD` status and record supported streams via `yt-dlp --hls-use-mpegts` (no fake `%` or ETA).
- **Terminal &amp; Logs** — live 500-entry error/event buffer, level filters, clipboard/file `.txt` bug-report export, and a safe shell-free console (`mediax info`, `yt-dlp`, `ffmpeg`, `ffprobe`).
- **Audio Studio** — extract MP3, M4A, AAC, WAV or FLAC with bitrate control, metadata and cover art.
- **FFmpeg Studio** — inspect with `ffprobe`, remux MP4/MKV, transcode H.264/H.265/VP9 with CRF presets, scale, change fps, live progress, cancellation, never overwrites silently.
- **History &amp; Library** — SQLite history with search, filters, friendly local dates, direct VLC `Play`, re-download, and a media library scan of your output folder.
- **UI/UX** — premium midnight-violet dark/light themes, 25 bundled `24×24` SVG icons, scrollable grouped collapsible sidebar (`MAIN`, `MEDIA TOOLS`, `LIBRARY`, `SYSTEM`) with live queue badge &amp; version card, full-width status bar, smooth progress, clamped toasts, keyboard shortcuts (`Ctrl+1…0`, `Ctrl+B`), clipboard URL detection, and zero flashing CMD windows on Windows.

## 📦 Install

### Windows 10/11 (x64) — recommended

1. Open the [latest release](../../releases/latest) and download **`MediaX-Setup.exe`** (installer) or **`MediaX-Portable.exe`** (single file, no install).
2. Run it. On first start MediaX performs a **one-time setup**: `yt-dlp` (≈ 3 MB) and `FFmpeg` (≈ 80 MB) are fetched from their official releases, SHA-256 verified and enabled automatically — progress is shown in the app.
3. Paste a URL, press **Fetch metadata**, optionally **Watch / Preview**, pick a quality and download.

> Optional: **WebView2 Runtime** (already present on Windows 11) enables the embedded preview.
> Without it the preview opens in your default browser. Download it from
> [Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/) if you want the in-app player on Windows 10.

### Linux / macOS

Build from source with [BUILD.md](docs/guides/BUILD.md) (Rust + the Slint system libraries on Linux),
then let the same in-app engine setup fetch `yt-dlp`/`FFmpeg` — or install them on your `PATH`.
The preview opens in your default browser.

### Android 11+

The APK embeds CPython and `yt-dlp` via Chaquopy; grab the ARM64 APK from the
[latest release](../../releases/latest). See [ANDROID.md](docs/guides/ANDROID.md) for the honest capability matrix.

### First-run setup time

| Component | Size | @ 2 MB/s | @ 10 MB/s | @ 50 MB/s |
| --- | --- | --- | --- | --- |
| `yt-dlp` (standalone) | ≈ 3 MB | ~2 s | < 1 s | < 1 s |
| `FFmpeg` + `ffprobe` | ≈ 80 MB | ~40 s | ~8 s | ~2 s |
| MediaX app (installer / portable) | ≈ 15 MB | ~8 s | ~2 s | < 1 s |

Times are download-only estimates; engines are cached in the app data folder and reused on every later launch.

## 🖥 Requirements — and what to do if your PC lacks something

MediaX is a single native binary. **No Python, no Node.js and no admin rights are required on Windows 10/11.**

| Requirement | Windows 10/11 x64 | Linux | macOS | Android |
| --- | --- | --- | --- | --- |
| **Rust 1.89+** | *Not needed* (prebuilt `.exe`) | Build only — [rustup.rs](https://rustup.rs) | Build only — [rustup.rs](https://rustup.rs) | *Not needed* (prebuilt APK) |
| **yt-dlp** | ✅ Auto-installed, SHA-256 verified | ✅ Auto-installed or on `PATH` | ✅ Auto-installed or on `PATH` | ✅ Bundled via Chaquopy |
| **FFmpeg + ffprobe** | ✅ Auto-installed (≈ 80 MB once) | ✅ Auto-installed or on `PATH` | ✅ Auto-installed or on `PATH` | Optional (see ANDROID.md) |
| **WebView2 Runtime** | Recommended — preinstalled on Windows 11. On Windows 10 install once from [Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/). **Without it, preview falls back to your default browser.** | *Not needed* | *Not needed* | *Not needed* |
| **VC++ Redistributable 2015–2022 (x64)** | Usually present. If **MediaX.exe does not start** with a DLL error, install from [Microsoft](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist). | *Not needed* | *Not needed* | *Not needed* |
| **Slint system libraries** | *Not needed* | Build only: `libxkbcommon-dev`, `libwayland-dev`, `libxkbcommon-x11-dev`, `libxcb1-dev`, `libxcb-render0-dev`, `libxcb-shape0-dev`, `libxcb-xfixes0-dev`, `libfontconfig1-dev` | *Not needed* | *Not needed* |
| **Python** | *Not needed* | *Not needed* | *Not needed* | *Embedded* (CPython 3.11) |
| **VLC (optional)** | Used for "Play file" when found; otherwise the default player | Optional | Optional | *Not needed* |
| **OS version** | Windows 10 or 11 (x64) | Modern glibc distro (X11/Wayland) | macOS 11+ (Apple Silicon) | Android 11+ (API 30) |
| **Disk space** | ≈ 15 MB app + ≈ 100 MB engines + your media | same | same | ≈ 60 MB APK + your media |
| **Internet** | Required for downloads and the one-time engine setup | same | same | same |

Per-platform details: [WINDOWS.md](docs/guides/WINDOWS.md) · [BUILD.md](docs/guides/BUILD.md) · [ANDROID.md](docs/guides/ANDROID.md) · [TROUBLESHOOTING.md](docs/guides/TROUBLESHOOTING.md).
Missing something? The **Diagnostics** page shows exactly which engine is missing and offers **Update engines** to install it.

## 🧱 Building from source

```bash
git clone https://github.com/PrivMITLab/MediaX
cd MediaX
cargo build --release -p mediax-app     # desktop binary → target/release/MediaX(.exe)
cargo test  -p mediax-core              # unit tests (no GUI needed)
```

Full instructions, CI details and packaging: [BUILD.md](docs/guides/BUILD.md) · [WINDOWS.md](docs/guides/WINDOWS.md) · [ARCHITECTURE.md](docs/guides/ARCHITECTURE.md).

### Versioning — one source of truth

The repository-root [`VERSION`](VERSION) file is the **single source of truth** for the app version.
`scripts/version.py` keeps every surface in sync and CI enforces it:

```bash
python3 scripts/version.py show        # current version
python3 scripts/version.py check       # CI gate: every surface must match VERSION
python3 scripts/version.py bump 0.1.4  # write VERSION and sync all surfaces
```

Synced surfaces: `Cargo.toml` workspace version, `Cargo.lock` (`mediax-core`, `mediax-app`),
`packaging/windows/MediaX.iss`, this README's release badge, the `SECURITY.md` supported-versions table,
`docs/version.js` and every `data-app-version` marker in `docs/index.html`.
The desktop build injects `MEDIAX_VERSION` from `VERSION` at compile time (window title, About, diagnostics),
Android Gradle reads `../VERSION` and derives `versionCode = major×10000 + minor×100 + patch`,
and the release workflow refuses to publish a tag that does not match `VERSION`.

## ❓ FAQ

<details>
<summary><b>Watch / Preview doesn't play a video?</b></summary>

On Windows, **Watch / Preview** resolves a direct stream with `yt-dlp -g` and plays it inside an embedded
WebView2 window (HTML5 `<video>`, HLS via `hls.js`). If the embedded window cannot start — usually a missing
WebView2 Runtime on Windows 10 — MediaX automatically opens the page in your default browser and tells you.
**Open in browser** is always available as a direct hand-off. On Linux and macOS the system browser is used.
</details>

<details>
<summary><b>No notification when a download finishes?</b></summary>

Enable **Settings → Show notifications when downloads finish**. MediaX raises a native OS notification
(Windows toast, macOS Notification Center, Linux `notify-send`) in addition to the in-app toast.
On Windows, check that Focus Assist / Do Not Disturb is not blocking notifications.
</details>

<details>
<summary><b>Do I need Python, yt-dlp or FFmpeg installed?</b></summary>

No. On first launch MediaX downloads the official standalone builds of `yt-dlp` and `FFmpeg` into its own
data folder and verifies their SHA-256 checksums. If they already exist on your `PATH`, they are detected and
used instead. Engines can be updated any time from **Diagnostics → Update engines**.
</details>

<details>
<summary><b>The download button does nothing / downloads fail to merge?</b></summary>

Best-quality downloads merge a video and an audio stream, which needs FFmpeg. If FFmpeg is missing, open
**Diagnostics → Update engines** to install it automatically. The app never reports a failed run as
"Completed" — the actual yt-dlp/FFmpeg error is shown in the toast and queue.
</details>

<details>
<summary><b>Speed / size / ETA show <code>--</code> or <code>0 B</code>?</b></summary>

Post-download lines (`[Merger]`, `[EmbedThumbnail]`) no longer erase live counters, the true
merged output path is parsed from the `[Merger]` line and the verified on-disk size is recorded.
</details>

<details>
<summary><b>History said "file moved" or downloads landed in the wrong folder?</b></summary>

The download template is joined with your configured download directory, so files land in
`Downloads\MediaX` (or your chosen folder) and history records an absolute path.
</details>

<details>
<summary><b>The maximize button did nothing?</b></summary>

The window opens at 1180×760, is freely resizable and has a 940×600 minimum.
</details>

<details>
<summary><b>A download showed "Completed" with 0 B and no file?</b></summary>

MediaX checks yt-dlp's exit code. Failed runs (format unavailable, disk/name errors)
now surface yt-dlp's actual error, and successful ones keep verified byte counts.
</details>

<details>
<summary><b>Can I rename the downloaded file?</b></summary>

Yes — **Save as** on New Download sets a custom name (extension added automatically). The page also shows the
BEST video and audio formats with sizes, the final merge container (MP4/WebM) and a duplicate warning.
</details>

<details>
<summary><b>Where is the readable download date?</b></summary>

History rows show "Downloaded 19 Dec 2026, 09:31 AM" in your local timezone instead of a raw UTC timestamp.
</details>

<details>
<summary><b>Which sites are supported?</b></summary>

Everything yt-dlp supports — YouTube and YouTube Live, Instagram, Facebook, X/Twitter, TikTok, Twitch,
SoundCloud, Dailymotion, Vimeo and hundreds more. Paste any URL and MediaX will try to fetch its metadata.
</details>

<details>
<summary><b>Is my data sent anywhere?</b></summary>

Never. No telemetry, no analytics, no account, no cloud. The only network traffic is the URL you ask MediaX
to fetch, the one-time engine downloads and yt-dlp's own thumbnail/metadata requests.
</details>

<details>
<summary><b>Does MediaX bypass DRM or paywalls?</b></summary>

No, and it never will. MediaX is a front-end for yt-dlp. Use it only for content you own or are authorized
to download, and respect each site's terms.
</details>

## 🙏 Credits &amp; thanks

MediaX stands on the shoulders of these open-source projects and people. Please visit, star and support them:

### Engines &amp; runtime
| Project | Role | License | Link |
| --- | --- | --- | --- |
| **yt-dlp** | Extraction &amp; download engine | Unlicense | [github.com/yt-dlp/yt-dlp](https://github.com/yt-dlp/yt-dlp) |
| **FFmpeg / ffprobe** | Merge, convert, inspect | LGPL/GPL | [ffmpeg.org](https://ffmpeg.org) |
| **Rust** | Language &amp; toolchain | MIT / Apache-2.0 | [rust-lang.org](https://www.rust-lang.org) |
| **Slint** | Native UI toolkit | GPL-3.0 / Royalty-free commercial | [slint.dev](https://slint.dev) |
| **SQLite + rusqlite** | History &amp; settings storage | Public domain / MIT | [sqlite.org](https://sqlite.org) · [rusqlite](https://github.com/rusqlite/rusqlite) |
| **Tokio** | Async runtime | MIT | [tokio.rs](https://tokio.rs) |

### Libraries
| Crate | Role | Link |
| --- | --- | --- |
| **wry &amp; tao** | Embedded WebView2 player window | [github.com/tauri-apps/wry](https://github.com/tauri-apps/wry) · [tao](https://github.com/tauri-apps/tao) |
| **notify-rust** | Native OS notifications (Windows toast) | [github.com/hoodie/notify-rust](https://github.com/hoodie/notify-rust) |
| **tauri-winrt-notification** | Windows toast backend | [github.com/tauri-apps/winrt-notification](https://github.com/tauri-apps/winrt-notification) |
| **image** | Thumbnail decoding (jpg/png/webp) | [github.com/image-rs/image](https://github.com/image-rs/image) |
| **rfd** | Native file dialogs | [github.com/PolyMeilex/rfd](https://github.com/PolyMeilex/rfd) |
| **open** | Open files, folders &amp; URLs | [github.com/Byron/open-rs](https://github.com/Byron/open-rs) |
| **arboard** | Clipboard URL detection | [github.com/1Password/arboard](https://github.com/1Password/arboard) |
| **serde / serde_json** | JSON parsing | [serde.rs](https://serde.rs) |
| **sha2** | Engine checksum verification | [github.com/RustCrypto/hashes](https://github.com/RustCrypto/hashes) |
| **chrono** | Local timestamps &amp; scheduling | [github.com/chronotope/chrono](https://github.com/chronotope/chrono) |
| **tracing / tracing-subscriber / tracing-appender** | Structured logs | [github.com/tokio-rs/tracing](https://github.com/tokio-rs/tracing) |
| **thiserror / tempfile / winresource** | Errors, test helpers, Windows resources | [github.com/dtolnay/thiserror](https://github.com/dtolnay/thiserror) · [tempfile](https://github.com/Stebalien/tempfile) · [winresource](https://github.com/mxre/winresource) |

### Packaging, Android &amp; CI
| Project | Role | Link |
| --- | --- | --- |
| **Inno Setup** | Windows installer | [jrsoftware.org/isinfo.php](https://jrsoftware.org/isinfo.php) |
| **Chaquopy** | CPython on Android | [chaquo.com/chaquopy](https://chaquo.com/chaquopy/) |
| **AndroidX / Kotlin** | Android runtime &amp; tooling | [developer.android.com](https://developer.android.com) |
| **GitHub Actions** | CI, cross-platform builds, releases &amp; Pages | [github.com/features/actions](https://github.com/features/actions) |

Full license texts and obligations: [THIRD_PARTY_LICENSES.md](docs/guides/THIRD_PARTY_LICENSES.md).
And a huge thank you to the maintainers of every transitive crate in `Cargo.lock` and to the yt-dlp, FFmpeg,
Rust and Slint communities — and to you for trying MediaX.

## 🗺 Roadmap

- [x] Core engines, queue, FFmpeg studio, 12-screen UI
- [x] One-time auto-setup, webp thumbnails, in-app player, UI animations
- [x] Live speed/ETA/size in the queue, correct output paths, resizable window, row hover states
- [x] Exit-code correctness, BEST-format badges, save-as rename, duplicate warnings, friendly history dates, VLC playback backend, scrollable long pages
- [x] Version SSOT + CI enforcement, reliable Watch/Preview via direct streams, native OS notifications, showcase site
- [ ] Android: Slint UI mount + SAF integration (track in [ANDROID.md](docs/guides/ANDROID.md))
- [ ] Cross-platform embedded player (Linux/macOS webview)
- [ ] Download scheduling dashboard and bandwidth-throttle UI polish

## 📚 Documentation

| Document | Contents |
| --- | --- |
| [BUILD.md](docs/guides/BUILD.md) | Building from source, Slint dependencies, packaging, CI |
| [WINDOWS.md](docs/guides/WINDOWS.md) | Windows artifacts, data locations, engines, shortcuts |
| [ANDROID.md](docs/guides/ANDROID.md) | Android scaffold, capabilities and limitations |
| [ARCHITECTURE.md](docs/guides/ARCHITECTURE.md) | Crates, module map, data flow, storage |
| [FEATURES.md](docs/guides/FEATURES.md) | Complete feature matrix |
| [TROUBLESHOOTING.md](docs/guides/TROUBLESHOOTING.md) | Fixing engine, download, player and notification issues |
| [SECURITY.md](SECURITY.md) | Subprocess safety, dependency integrity, privacy, supported versions |
| [THIRD_PARTY_LICENSES.md](docs/guides/THIRD_PARTY_LICENSES.md) | Third-party components and licenses |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Ground rules, workflow, reporting bugs |
| [Showcase website](https://privmitlab.github.io/MediaX/) | Interactive product tour, requirements, credits |

## ⚖️ Responsible use

MediaX is a front-end for yt-dlp. Download only content you own or are authorized to download.
The application does **not** bypass DRM, paywalls or access controls, sends no telemetry and requires no account.
Not affiliated with YouTube or any supported site.

## 👤 Developer

**PrivMITLab** — GitHub: [@PrivMITLab](https://github.com/PrivMITLab) · Repository: [PrivMITLab/MediaX](https://github.com/PrivMITLab/MediaX)

License: MIT for the application code; yt-dlp, FFmpeg and Slint keep their own licenses (see [THIRD_PARTY_LICENSES.md](docs/guides/THIRD_PARTY_LICENSES.md)).
