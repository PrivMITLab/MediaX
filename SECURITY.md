# SECURITY.md

## Supported versions

Only the latest release receives security fixes. The version is read from the repository-root
[`VERSION`](VERSION) file.

| Version | Supported |
| --- | --- |
| 0.1.0-alpha.8 | Yes |

## Subprocess safety

- **No shell, ever.** Every yt-dlp/FFmpeg/FFprobe invocation is built with `Command::args(...)` argument arrays. There is no `cmd /c`, no `sh -c`, no string concatenation of user input into a shell line.
- **URL validation** (`core/metadata.rs`): http/https only, no control characters/whitespace, length cap, and rejection of shell metacharacters (`` ` ``, `;`, `|`, `&`, `$`) even though no shell is involved.
- **Filename sanitization** (`storage/filesystem.rs`): forbidden characters replaced, leading dots and trailing spaces stripped, Windows reserved device names prefixed, UTF-8-safe length cap.
- **Path traversal guard**: output paths containing `..` are rejected; joined outputs must stay inside the configured download directory.
- **No silent overwrite**: FFmpeg always runs with `-n`; yt-dlp jobs get `--no-overwrites` when enabled; the app refuses to start a conversion whose output file already exists.
- **Preview player HTML**: the page title and stream/source URLs are escaped before being embedded in the player document (`player.rs`); script-tag sequences are neutralised in injected JavaScript strings.

## Dependency integrity

- Engine binaries come **only** from official distribution endpoints (`services/update.rs::BIN_SOURCES`):
  - yt-dlp: `github.com/yt-dlp/yt-dlp` releases + published `SHA2-256SUMS`
  - FFmpeg: gyan.dev / ffmpeg.org release builds
- Every downloaded engine is **SHA-256 verified** before it is moved into place.
- Updates are staged in `bin/.staging` and swapped atomically; the previous binary is retained as `.bak` for rollback. A working dependency is never silently replaced — if verification fails, the staged download is deleted and nothing changes.
- Downloads use `curl` with `--fail`; a partial or error page can never be promoted.

## Vulnerability scanning

- **CodeQL** (`.github/workflows/codeql.yml`) analyzes GitHub Actions workflows and the JavaScript/TypeScript showcase site on every push, pull request and weekly schedule.
- **OSV-Scanner** scans `Cargo.lock` against the OSV database; any advisory that cannot be fixed in MediaX itself is documented with its rationale in [`osv-scanner.toml`](osv-scanner.toml) and reviewed when upstream dependencies change.
- **Trivy** scans the repository filesystem for vulnerabilities, misconfigurations and secrets with `CRITICAL`/`HIGH` findings failing the build, and **Gitleaks** scans full history for committed secrets.
- **Dependabot** watches Cargo and GitHub Actions dependencies for security updates; bundled SQLite (`rusqlite` / `libsqlite3-sys`) is kept on a patched release.

## Native notifications

- Notifications are shown through the operating system's own daemon/API: WinRT toast on Windows, `osascript` on macOS, `notify-send` on Linux.
- Delivery runs on a short-lived detached thread; a failed or missing notification service can never block downloads or the UI.
- On Windows the app registers a per-user `AppUserModelId` under `HKCU\Software\Classes\AppUserModelId\PrivMITLab.MediaX` (`DisplayName = MediaX`) so the toast is attributed to MediaX. Nothing is written outside the current user's registry hive, and failures fall back to the default Windows toast identity.
- Notification text is built only from the video title / local output path — no URLs with credentials and no shell interpolation (Windows uses the WinRT API directly; macOS escapes the `osascript` string; Linux passes arguments as an argv array).

## Privacy

- **Local-first**: all settings, history and the media library live in SQLite on the user's device.
- **No telemetry**, no analytics, no crash reporting service.
- **No accounts**, no cloud, no forced registration.
- The only network traffic is: (a) yt-dlp fetching the media you asked it to, (b) the dependency manager fetching engine updates, (c) thumbnail fetching performed by yt-dlp itself, (d) optionally `hls.js` from jsDelivr when playing an HLS preview stream in the embedded player.

## Legal boundaries

- The app does **not** implement, enable or assist DRM circumvention, paywall bypass, or access-control evasion.
- Users are responsible for downloading only content they own or are authorized to download and for complying with the source site's terms.

## Secrets and data handling

- No hardcoded secrets, keys or tokens anywhere in the codebase or CI.
- Crash recovery: the download queue is driven by on-disk state (`.part` files + history), so a crash never corrupts finished files; incomplete temp files are cleaned on the next startup when the option is enabled.
- SQLite backups: `VACUUM INTO` snapshots are supported programmatically for consistent backups.

## Reporting

Please report security issues privately to the repository owner via GitHub Security Advisories rather than opening a public issue.
