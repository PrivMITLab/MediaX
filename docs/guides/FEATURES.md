# FEATURES.md

Complete feature matrix for the current release. ✅ = implemented and exercised by the UI; 🧪 = implemented in `mediax-core` with tests but not yet surfaced as a dedicated screen; 📋 = planned, see the linked notes.

## Next-gen upgrades (PR #46 – #67 on `main`)

- ✅ **Turbo Speed Engine**: parallel multi-connection HTTP byte-range downloader (1–16 chunks for files ≥ 4 MB, combined `%`/speed/ETA, fallback to `curl -fSL -C -`) plus optional `aria2c` external multi-connection downloader toggle in Settings → Network.
- ✅ **Smart Folder Organization**: automatic per-site (`YouTube/`, `Instagram/`, `Pinterest/`, `SoundCloud/`, and all 1,000+ yt-dlp extractors) and media-type (`Video/`, `Audio/`, `Images/`, `Thumbnails/`, `Playlists/<name>/`) folder tree with live preview and optional channel / `YYYY-MM/` subfolders.
- ✅ **Browser Extension (MV3) + `127.0.0.1:41923` Token Bridge**: Chrome/Edge/Brave MV3 extension with right-click **Download with MediaX**, toolbar badge feedback (`OK` / `!`), popup quick-send & URL paste, real MediaX icons, and a pure `std::net` loopback bridge authenticated with a constant-time `X-MediaX-Token` header.
- ✅ **System Tray + Close-to-Tray**: Slint `1.19` built-in `SystemTrayIcon` (`Show MediaX`, `Pause all`, `Resume all`, `Quit`) with opt-in `minimize_to_tray` setting when downloads are active or queued.
- ✅ **MPV JSON IPC Playback Engine**: prioritizes `mpv` (`--input-ipc-server`) ahead of VLC, WebView2 (Windows), and system default player for both local playback and direct stream previews; reports `mpv` path in Diagnostics and `mediax info`.
- ✅ **Persistent Queue & Controls**: unfinished queue persisted in SQLite (`pending_queue`) and restored safely as `Paused` on launch, filter pills with live per-state counts, `Pause all` / `Resume all`, Dashboard Quick URL bar, sidebar `TOTAL SPEED` 20-bar vector sparkline, and `Folder` shortcut on completed rows.
- ✅ **Power Tools**: Clip/Trim time range (`--download-sections`, `--force-keyframes-at-cuts`), SponsorBlock removal (`--sponsorblock-remove sponsor`), Split chapters (`--split-chapters`), Batch URL importer, Direct file classification (`Programs`/`Compressed`/`Documents`), and streaming SHA-256 checksum verifier + duplicate scanner in Media Library.
- ✅ **Reduced-motion mode**: disables shimmer/transition animations for low-resource PCs and accessibility.
- ✅ **Optional SignPath Foundation OSS Windows Code Signing**: guarded CI step in `.github/workflows/build.yml` + maintainer guide `docs/guides/SIGNPATH_SETUP.md`.

## Universal platform & new screens (v0.1.0-alpha.4 – alpha.7)

- ✅ **Social Media & Supported Sites**: URL platform/content detector, platform notes, and live searchable `yt-dlp --list-extractors` browser with exact extractor count.
- ✅ **Direct Image URL Downloader**: SSRF-safe HTTP/HTTPS downloader (blocks localhost/private IPs), 50 MiB limit, magic-byte validation (`JPEG`, `PNG`, `WebP`, `GIF`, `AVIF`), sanitized unique filenames, and safe preview.
- ✅ **Live Streams Detection & Recording**: `Live` / `Upcoming` / `Offline / VOD` / `Unknown` status check, playlist URL guard, quality/audio-only/container selectors, and `--hls-use-mpegts` start/stop recording (no fake `%` or ETA).
- ✅ **Developer `Terminal & Logs`**: 500-entry ring buffer, level filters (`All`, `Errors`, `Warn`, `Info`, `Commands`), search, `Copy logs`, `Export .txt`, and safe shell-free console (`mediax info`, `yt-dlp`, `ffmpeg`, `ffprobe`).
- ✅ **Grouped Collapsible Sidebar**: `MAIN`, `MEDIA TOOLS`, `LIBRARY`, `SYSTEM` sections inside a scrollable sidebar with 25 bundled `24×24` SVG icons.
- ✅ **Queue & History upgrades**: duplicate URL / `WinError 32` guard, terminal-only failure notifications, `Retry all failed`, 1-click `View logs`, direct VLC `Play` in History, and Format Explorer selection summary bar.
- 🧪 **Multi-engine core (`EngineRegistry` / `EngineRouter`)**: lazy engine registry, deterministic URL routing, `mpv` JSON IPC (`--input-ipc-server`) module, and `ComponentManifest` schema with downgrade guard.

## URL management

- ✅ Single URL download (New Download)
- ✅ Multiple URL input (queue several requests)
- ✅ Playlist URL support (Playlist Manager)
- ✅ Clipboard URL detection (desktop poller, 1.5 s)
- ✅ URL validation (scheme, control chars, length, metacharacters)
- ✅ Metadata extraction before downloading (`--dump-single-json`)
- ✅ Thumbnail preview (fetched via yt-dlp, cached in the data dir; jpg/png/webp decoded)
- ✅ Title, uploader/channel, duration, description display
- ✅ Extractor information shown (`source: <extractor>`)
- ✅ Clear error messages for unsupported URLs (toast with yt-dlp's stderr tail)
- ✅ Duplicate detection against history (warning on New Download)

## Video preview player

- ✅ **Watch / Preview** resolves a direct media URL with `yt-dlp -g` (`best[height<=720][ext=mp4]/best[height<=720]/best`, no playlist)
- ✅ VLC-first playback when VLC is installed (`--network-caching=2000`, `--http-referrer`), with full native controls
- ✅ Native HTML5 `<video>` playback in an embedded WebView2 window on Windows when VLC is absent (bypasses site embed restrictions)
- ✅ Live HLS streams (`.m3u8`) via `hls.js` when the WebView cannot play HLS natively
- ✅ Watch/embed page fallback when no direct stream can be resolved
- ✅ Automatic system-browser fallback when neither VLC nor WebView2 is available (or on Linux/macOS), with an explanatory toast
- ✅ **Open in browser** button for a direct hand-off
- ✅ Player window event loop uses `ControlFlow::Wait` (idle preview uses no CPU)
- ✅ Player launch runs off the async worker pool (`spawn_blocking`)

## Video download

- ✅ Best available video+audio (`bestvideo*+bestaudio/best`)
- ✅ Best combined format (fallback chain)
- ✅ BEST video/audio format badges with sizes and final merge container (MP4/WebM)
- ✅ Video-only formats (Format Explorer list)
- ✅ Audio-only formats (Format Explorer list)
- ✅ Resolution selection, capped selectors (`height<=N`)
- ✅ FPS information per format
- ✅ Codec information per format (vcodec/acodec)
- ✅ Container information (ext)
- ✅ File size estimation (exact then approximate)
- ✅ HDR information (`dynamic_range` note on formats)
- ✅ Format ID selection + manual video+audio merge via FFmpeg
- ✅ Automatic selection with sane fallbacks
- ✅ Separate video+audio download merged by FFmpeg (`--merge-output-format mp4`)
- ✅ Only source-available resolutions offered (144p … 4320p ladder)
- ✅ Save-as custom file name (extension added automatically)
- ✅ Exit-code correctness: a failed yt-dlp run is never reported as "Completed"

## Audio Studio

- ✅ Best available audio
- ✅ MP3 / M4A / AAC conversion (`-x --audio-format --audio-quality`)
- ✅ WAV / FLAC (lossless targets)
- ✅ Original audio (no conversion)
- ✅ Bitrate selection (32–320 kbit/s)
- ✅ Metadata embedding (`--embed-metadata`)
- ✅ Thumbnail embedding (`--write-thumbnail --embed-thumbnail`, skipped for WAV)
- ✅ Audio file inspection (FFprobe info in the Converter)
- ✅ Source availability + conversion explanation shown in the screen

## Playlist Manager

- ✅ Fetch playlist info (`--flat-playlist`)
- ✅ Playlist title and entry list
- ✅ Individual selection, select all / deselect all
- ✅ Selected-items download (collapsed `--playlist-items` ranges)
- ✅ Full playlist download
- ✅ Playlist ordering preserved (1-based positions)
- ✅ Aggregate progress per item (one queue item = one playlist run)
- ✅ Failed item retry (queue retry, automatic retry policy)
- ✅ Duplicate detection (entry dedupe + history duplicate warning)
- 🧪 Playlist download history table (`playlist_history`) — recorded, UI view pending

## Subtitle Manager

- ✅ List available subtitles (manual + automatic)
- ✅ Language selection (multi-select)
- ✅ Download subtitles (`--write-subs --write-auto-subs`)
- ✅ SRT / VTT conversion (`--convert-subs`)
- ✅ Embed subtitles (`--embed-subs`, MP4/MKV)
- ✅ Subtitle-only download (skip-download mode)
- ✅ Language preferences persisted in settings

## Download manager

- ✅ Concurrent download configuration (settings, live queue slots)
- ✅ Fragment concurrency (`-N`)
- ✅ Percentage, speed, ETA, downloaded size, total size (from structured JSON progress; post-processing lines never erase live counters)
- ✅ Pause / resume (process kill + `.part` continuation)
- ✅ Cancel
- ✅ Retry failed (automatic retries, then manual retry)
- ✅ Queue priority (low/normal/high)
- ✅ Automatic retry configuration
- ✅ Download scheduling (HH:MM start time, queue markers)
- ✅ Notifications on completion: in-app toast **and native OS notification** (Windows toast, macOS Notification Center, Linux `notify-send`) for finish, failure, conversion complete and engines ready
- ✅ Bandwidth limits (`-r`, from settings)
- ✅ Maximum simultaneous downloads
- ✅ Temporary files in the download dir (yt-dlp `.part`), startup cleanup option
- ✅ Automatic cleanup of incomplete temporary files (`cleanup_temp_files`)

## FFmpeg processing

- ✅ Video/audio merge (download post-merge + manual format merge)
- ✅ MP4 remux / MKV remux (stream copy)
- ✅ Video transcoding (H.264/H.265/VP9, CRF presets)
- ✅ Audio conversion (AAC/MP3/FLAC/Opus/WAV/copy)
- ✅ Resolution conversion (scale filter, ladder options)
- ✅ Bitrate configuration
- ✅ FPS conversion (60/30/24)
- ✅ Metadata inspection (FFprobe pre-inspection shown before processing)
- ✅ Thumbnail extraction (builder + tests; used for thumbnails)
- ✅ Subtitle embedding (mov_text builder)
- ✅ File/codec/duration information
- ✅ Processing progress (`-progress -` → `out_time_ms`)
- ✅ Processing cancellation (notify → kill)
- ✅ Output quality presets
- ✅ Never silently overwrites (`ensure_output_free` + `-n`)

## Advanced yt-dlp configuration

- ✅ Extractor arguments (validated)
- ✅ Output templates (settings)
- ✅ Download archive (data-dir archive file)
- ✅ Rate limit, concurrent fragments, retries, fragment retries, socket timeout
- ✅ Overwrite behavior (`--no-overwrites` toggle)
- ✅ Metadata / thumbnail / subtitle / post-processing options
- ✅ Custom arguments with validation (no shell, flag-token whitelist)
- ✅ Live command preview (`yt-dlp …` string)
- ✅ Dangerous options are not exposed as normal controls

## History & library

- ✅ Download history (SQLite)
- ✅ Search history (title/URL)
- ✅ Filter video/audio
- ✅ Sort by date (asc/desc via order enum), title, size
- ✅ Friendly local dates (`Downloaded 19 Dec 2026, 09:31 AM`)
- ✅ Re-download
- ✅ Open file location
- ✅ Copy source URL
- ✅ Delete entry / clear history (files kept)
- ✅ Duplicate detection
- ✅ Local media library scan
- ✅ Thumbnail caching
- ✅ SQLite persistence + `VACUUM INTO` backups
- ✅ Downloads stay accessible if the app is uninstalled

## UI/UX

- ✅ Dark and light themes (persisted)
- ✅ Sidebar navigation (desktop)
- ✅ Modern typography, rounded cards, subtle animations
- ✅ Progress indicators, format tables, thumbnail previews
- ✅ Empty / loading / error states
- ✅ Toast notifications + native OS notifications
- ✅ Keyboard shortcuts (Ctrl+1..9/0 pages, Ctrl+B theme)
- ✅ Resizable window (1180×760 default, 940×600 minimum)
- ✅ Touch-friendly widgets (Slint std widgets)
- 📋 Bottom navigation shell on Android (same `.slint` sources; see ANDROID.md)

Screens: Dashboard, New Download, Format Explorer, Download Queue, Playlists, Audio Studio, FFmpeg Converter, Media Library, History, Settings, Advanced, Diagnostics — all twelve exist and are wired to real backend callbacks.

## Dependency manager

- ✅ Detect yt-dlp / FFmpeg / FFprobe versions and paths
- ✅ Engine availability + health status
- ✅ Platform compatibility report
- ✅ Install/update yt-dlp from official GitHub releases with SHA-256 verification (`SHA2-256SUMS`)
- ✅ Install/update FFmpeg + ffprobe from official GyanD release builds with SHA-256 verification (checksum published by gyan.dev)
- ✅ Staged updates in `bin/.staging` with atomic swap and `.bak` rollback
- ✅ Automatic one-time setup on first launch
- ✅ One-click "Update engines" on Diagnostics

## Android (Phase 8)

- 🧪 Buildable Gradle project with Chaquopy (CPython 3.11 + yt-dlp); version derived from root `VERSION`
- 🧪 Foreground download service + progress notifications
- 🧪 Share-to-app URL intake
- 📋 Slint Android UI mount, SAF export, per-item queue UI — see ANDROID.md for the honest capability list

## Platform & release engineering

- ✅ Single version source of truth (`VERSION`) with `scripts/version.py` check/sync/bump and CI enforcement
- ✅ Release workflow refuses tags that do not match `VERSION`
- ✅ CI: fmt, clippy (`-D warnings`), tests, Linux app build, Android APK, version check
- ✅ Cross-platform desktop builds (Windows/Linux/macOS) and Inno Setup installer on every tag
- ✅ Showcase site published to GitHub Pages from `docs/`
