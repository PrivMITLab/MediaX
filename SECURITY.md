# SECURITY.md

## Subprocess safety

- **No shell, ever.** Every yt-dlp/FFmpeg/FFprobe invocation is built with `Command::args(...)` argument arrays. There is no `cmd /c`, no `sh -c`, no string concatenation of user input into a shell line.
- **URL validation** (`core/metadata.rs`): http/https only, no control characters/whitespace, length cap, and rejection of shell metacharacters (`` ` ``, `;`, `|`, `&`, `$`) even though no shell is involved.
- **Filename sanitization** (`storage/filesystem.rs`): forbidden characters replaced, leading dots and trailing spaces stripped, Windows reserved device names prefixed, UTF-8-safe length cap.
- **Path traversal guard**: output paths containing `..` are rejected; joined outputs must stay inside the configured download directory.
- **No silent overwrite**: FFmpeg always runs with `-n`; yt-dlp jobs get `--no-overwrites` when enabled; the app refuses to start a conversion whose output file already exists.

## Dependency integrity

- Engine binaries come **only** from official distribution endpoints (`services/update.rs::BIN_SOURCES`):
  - yt-dlp: `github.com/yt-dlp/yt-dlp` releases + published `SHA2-256SUMS`
  - FFmpeg: gyan.dev / ffmpeg.org release builds
- Every downloaded engine is **SHA-256 verified** before it is moved into place.
- Updates are staged in `bin/.staging` and swapped atomically; the previous binary is retained as `.bak` for rollback. A working dependency is never silently replaced — if verification fails, the staged download is deleted and nothing changes.
- Downloads use `curl` with `--fail`; a partial or error page can never be promoted.

## Privacy

- **Local-first**: all settings, history and the media library live in SQLite on the user's device.
- **No telemetry**, no analytics, no crash reporting service.
- **No accounts**, no cloud, no forced registration.
- The only network traffic is: (a) yt-dlp fetching the media you asked it to, (b) the dependency manager fetching engine updates, (c) thumbnail fetching performed by yt-dlp itself.

## Legal boundaries

- The app does **not** implement, enable or assist DRM circumvention, paywall bypass, or access-control evasion.
- Users are responsible for downloading only content they own or are authorized to download and for complying with the source site's terms.

## Secrets and data handling

- No hardcoded secrets, keys or tokens anywhere in the codebase or CI.
- Crash recovery: the download queue is driven by on-disk state (`.part` files + history), so a crash never corrupts finished files; incomplete temp files are cleaned on the next startup when the option is enabled.
- SQLite backups: `VACUUM INTO` snapshots are supported programmatically for consistent backups.

## Reporting

Please report security issues privately to the repository owner via GitHub Security Advisories rather than opening a public issue.
