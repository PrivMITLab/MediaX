# ARCHITECTURE.md

## Goals

1. Business logic is fully separated from the GUI (`mediax-core` has **zero** UI dependencies and holds the unit-tested logic; the app crate carries a small set of UI-facing tests too).
2. External engines are subprocesses, invoked with argument arrays — never shell strings.
3. Progress comes from yt-dlp's structured `--progress-template "download:%(progress)j"` JSON output — never from terminal text scraping.
4. The GUI thread never blocks: all engine work runs on a Tokio runtime and hops back with `slint::invoke_from_event_loop`. Blocking launches (embedded player, notifications) run on dedicated threads.

## Crate map

```text
mediax-core/src/
├── models/          # serde data structures shared across layers
│   ├── video.rs         # VideoInfo, VideoFormat, SubtitleTrack, PlaylistInfo
│   ├── download.rs      # DownloadRequest, DownloadState, ProgressEvent
│   └── settings.rs      # AppSettings
├── engines/         # external process engines
│   ├── ytdlp.rs         # binary discovery, arg builders, metadata/playlist/thumbnail, stream_url, aria2c
│   ├── ffmpeg.rs        # remux/transcode/thumbnail/subtitle-embed arg builders
│   ├── ffprobe.rs       # JSON probe parsing (MediaInfo/StreamInfo)
│   └── mpv.rs           # MPV discovery, IPC endpoint, JSON IPC commands & safe launch args
├── core/            # orchestration (pure logic + async runner)
│   ├── downloader.rs    # run_download(): spawns yt-dlp, streams ProgressEvents,
│   │                    # cancellation via tokio::sync::Notify, ProcessManager
│   ├── organizer.rs     # smart per-site & media-type folder tree builder
│   ├── batch.rs         # multi-URL batch parser & deduplicator
│   ├── checksum.rs      # streaming SHA-256 verifier & duplicate scanner
│   ├── progress.rs      # JSON progress line parser (ignored for non-JSON lines)
│   ├── format_selector.rs # yt-dlp selector strings + resolution ladder
│   ├── playlist.rs      # selection plan -> per-video queue / --playlist-items argument
│   ├── metadata.rs      # URL validation, playlist heuristics
│   ├── queue.rs         # DownloadQueue: priorities, slots, retry policy
│   ├── scheduler.rs     # HH:MM schedule -> unix-ms marker consumed by the queue
│   ├── history.rs       # history facade (file existence, folders)
│   └── settings.rs      # AppSettings <-> SQLite persistence
├── storage/
│   ├── database.rs      # rusqlite (bundled SQLite): history, playlist history,
│   │                    # settings (incl. pending_queue), VACUUM-INTO backups, RFC-3339 timestamps
│   └── filesystem.rs    # filename sanitization, traversal guards, temp cleanup
├── platform/        # per-OS adapters (data dirs, download dirs, logs)
│   ├── desktop.rs       # cross-platform dispatch
│   └── windows.rs / linux.rs / macos.rs / android.rs
└── services/
    ├── update.rs        # version compare, SHA-256 verify, managed FFmpeg install, staged swap
    ├── diagnostics.rs   # dependency health report
    └── notification.rs  # NotificationSink trait (UI implements toasts)

mediax-app/
├── build.rs             # injects MEDIAX_VERSION from ../../VERSION; Windows resources
├── src/main.rs          # wiring: models → Slint callbacks, queue workers, MPV/VLC launch, tray
├── src/bridge.rs        # pure std::net loopback HTTP bridge (127.0.0.1:41923 + X-MediaX-Token)
├── src/player.rs        # preview player (WebView2 on Windows, browser elsewhere)
├── src/notifier.rs      # native OS notifications (Windows toast, macOS, Linux)
└── ui/                  # theme.slint (globals, cards, sparkline, skeletons)
                         # / screens.slint (16 screens) / main.slint (shell, nav, MediaXTray, toast)

extensions/mediax-browser/
├── manifest.json        # MV3 extension manifest (Chrome/Edge/Brave)
├── background.js        # right-click context menu + badge feedback
├── popup.html / .js     # status indicator, current tab/URL send, token show/hide
└── icons/               # 16, 32, 48, 128px MediaX icons
```

Versioning: repository-root `VERSION` → `build.rs` → `MEDIAX_VERSION` constant; `scripts/version.py` checks/syncs every pinned surface; Android Gradle reads `../VERSION` at configure time.

## Download data flow

```text
UI: New Download
   └─ on_fetch_metadata ─▶ tokio::spawn ─▶ YtDlp::metadata(url)
          │                                  (yt-dlp --dump-single-json)
          └─ VideoInfo stored in Ctx; formats/resolutions/subtitles
             synced into Slint models

UI: Watch / Preview
   └─ YtDlp::stream_url(url)  (yt-dlp -g, 45 s timeout)
          └─ player::open(PlayRequest { page_url, stream_url })
                 ├─ VLC installed: launch VLC with direct stream (all desktops)
                 ├─ Windows fallback: embedded WebView2 window (HTML5 <video> / hls.js)
                 └─ fallback: system browser via `open`

UI: Start download
   └─ DownloadRequest built (selector, output template, rate limit, …)
   └─ DownloadQueue::push (priority)  + duplicate check vs SQLite history

Queue runner (tokio loop, 400 ms tick)
   └─ queue.next_ready() when a concurrency slot is free
   └─ spawn_worker():
        run_download(engine, request, tx, cancel_token)
          ├─ yt-dlp stdout: JSON progress lines ─▶ parse_progress_line()
          │                                        └─ ProgressEvent ─▶ queue.update_progress
          │                                          └─ UI model sync (event-loop hop)
          ├─ cancel token: pause/cancel ─▶ child.kill() ─▶ Failed{"cancelled"}
          └─ exit code ─▶ Completed{path} | Failed{stderr tail}
             Completed ─▶ history row + library rescan + in-app toast
                          + native OS notification (if enabled in Settings)
```

Pause/resume reuses yt-dlp's `.part` files: pausing kills the process, resuming requeues the same request and yt-dlp continues the partial download.

## Storage

- `<data-dir>/mediax.sqlite` — tables `history`, `playlist_history`, `settings`.
- `<data-dir>/bin` — managed yt-dlp/FFmpeg binaries (dependency manager).
- `<data-dir>/thumbs` — cached video thumbnails.
- `<data-dir>/archive` — yt-dlp download archive (when enabled).
- Downloads land in the user-chosen folder and remain playable if the app is uninstalled.

Data dirs: Windows `%APPDATA%\MediaX`, Linux `~/.local/share/…`, macOS `~/Library/Application Support/…`, Android app-private external dir (JNI-exported).

## Security model (summary — full text in SECURITY.md)

- No shell interpolation anywhere; URLs and paths are validated (`validate_url`, `sanitize_filename`, traversal guard).
- Engine updates: official URLs only, SHA-256 verified, staged swap with `.bak` rollback.
- FFmpeg never overwrites (`-n`) and the app refuses to start a job whose output exists.
- Player HTML escapes titles/URLs and neutralises script-tag sequences in injected JS strings.
- No telemetry, no accounts, no network calls except engine downloads, optional `hls.js` for HLS preview, and yt-dlp's own extraction of the requested URL.

## Threading

| Thread | Work |
| --- | --- |
| Slint UI thread | callbacks, model sync, file dialogs, toasts |
| Tokio workers | yt-dlp/FFmpeg/ffprobe processes, metadata fetch, engine setup, stream URL resolution |
| Player thread (`mediax-player`) | embedded WebView2 event loop (`ControlFlow::Wait`) |
| Notification thread (`mediax-notify`) | best-effort OS notification delivery |
| Clipboard thread | 1.5 s poll (desktop only) |

Shared state (`Ctx`) uses `Arc<Mutex<…>>` around the queue, engine handles, metadata and the database. The queue itself is pure logic (`core/queue.rs`) and fully unit-tested without I/O.

## Testing

- `cargo test -p mediax-core` — engine argument builders, progress parsing, queue policy, playlist selection, format selectors, storage/filesystem rules, update verification helpers.
- `cargo test -p mediax-app` — player HTML generation/escaping and notifier smoke tests.
- CI runs `fmt`, `clippy -D warnings`, both test suites, and a Linux debug build; previews/docs are built on real release binaries via `build.yml`.
