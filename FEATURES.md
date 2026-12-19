# FEATURES.md

Complete feature matrix for v0.1.0. ✅ = implemented and exercised by the UI; 🧪 = implemented in `mediax-core` with tests but not yet surfaced as a dedicated screen; 📋 = planned, see the linked phase notes.

## URL management

- ✅ Single URL download (New Download)
- ✅ Multiple URL input (queue several requests)
- ✅ Playlist URL support (Playlist Manager)
- ✅ Clipboard URL detection (desktop poller, 1.5 s)
- ✅ URL validation (scheme, control chars, length, metacharacters)
- ✅ Metadata extraction before downloading (`--dump-single-json`)
- ✅ Thumbnail preview (fetched via yt-dlp, cached in the data dir)
- ✅ Title, uploader/channel, duration, description display
- ✅ Extractor information shown (`source: <extractor>`)
- ✅ Clear error messages for unsupported URLs (toast with yt-dlp's stderr tail)

## Video download

- ✅ Best available video+audio (`bestvideo*+bestaudio/best`)
- ✅ Best combined format (fallback chain)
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
- ✅ Percentage, speed, ETA, downloaded size, total size
- ✅ Pause / resume (process kill + `.part` continuation)
- ✅ Cancel
- ✅ Retry failed (automatic 3 attempts, then manual retry)
- ✅ Queue priority (low/normal/high)
- ✅ Automatic retry configuration
- ✅ Download scheduling (HH:MM start time, queue markers)
- ✅ Notifications on completion (toasts; Android: FGS notification)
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
- ✅ Toast notifications
- ✅ Keyboard shortcuts (Ctrl+1..9/0 pages, Ctrl+B theme)
- ✅ Touch-friendly widgets (Slint std widgets)
- 📋 Bottom navigation shell on Android (same .slint sources; see ANDROID.md)

Screens: Dashboard, New Download, Format Explorer, Download Queue, Playlists, Audio Studio, FFmpeg Converter, Media Library, History, Settings, Advanced, Diagnostics — all twelve exist and are wired to real backend callbacks.

## Dependency manager

- ✅ Detect yt-dlp / FFmpeg / FFprobe versions and paths
- ✅ Engine availability + health status
- ✅ Platform compatibility report
- ✅ Update yt-dlp from official releases with SHA-256 verification
- ✅ Repair flow (staging directory, rollback via `.bak`)
- 📋 FFmpeg self-update (FFmpeg publishes per-build checksums; wired after the managed-FFmpeg downloader ships) — see WINDOWS.md

## Android (Phase 8)

- 🧪 Buildable Gradle project with Chaquopy (CPython 3.11 + yt-dlp)
- 🧪 Foreground download service + progress notifications
- 🧪 Share-to-app URL intake
- 📋 Slint Android UI mount, SAF export, per-item queue UI — see ANDROID.md for the honest capability list
