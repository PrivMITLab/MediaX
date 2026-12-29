# TROUBLESHOOTING.md

## Diagnostics first

Almost every engine problem is visible on the **Diagnostics** page: it shows yt-dlp / FFmpeg / FFprobe availability, versions, paths and a health message. Logs are written daily to `<data-dir>/logs/app.log` (open the folder from **Diagnostics → Open log folder**).

## "yt-dlp is not installed"

- Open **Diagnostics → Update engines**. The dependency manager downloads the official standalone `yt-dlp` binary for your OS, verifies its SHA-256 against yt-dlp's published `SHA2-256SUMS`, stages it in `bin/.staging` and swaps it in atomically (the previous binary is kept as `.bak` until the swap succeeds).
- Alternatively install yt-dlp system-wide; it is found via `PATH` on the next launch.

## "ffmpeg is not installed" / "FFprobe could not inspect this file"

- Open **Diagnostics → Update engines**. On desktop the dependency manager installs `ffmpeg` and `ffprobe` from the official GyanD release build, verified against the checksum published by gyan.dev.
- Alternatively install FFmpeg (<https://ffmpeg.org/download.html>) so `ffmpeg`/`ffprobe` are on `PATH`, or place both binaries in `<data-dir>/bin`.
- The Converter refuses to process a file FFprobe cannot parse — this is intentional, it never processes blind.

## Watch / Preview does not play

- **Playback uses VLC first**: **Watch / Preview** resolves a direct stream with `yt-dlp -g` and launches VLC (`--network-caching=2000`, `--http-referrer`) when VLC is installed — full native controls and no embedded-webview issues. Install [VLC](https://www.videolan.org/vlc/) for the best experience.
- **A browser opened instead of an in-app window**: VLC is not installed and WebView2 Runtime is missing (common only on Windows 10). The preview falls back to your default browser by design — install [VLC](https://www.videolan.org/vlc/) or [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) to get an in-app player.
- **Black window / playback error**: MediaX resolves a direct stream with `yt-dlp -g` and plays it in the embedded WebView2 HTML5 `<video>` player when VLC is absent; if playback fails the player reloads the source page, and **Open in browser** always works with the real `watch?v=` URL. Update yt-dlp from **Diagnostics → Update engines** — extractor changes (e.g. site format changes) are the usual cause.
- **Live streams**: HLS streams are played via `hls.js` (fetched from jsDelivr when the WebView cannot play HLS natively); the machine needs internet access to jsDelivr for that fallback.
- **Linux / macOS**: VLC is used when installed; otherwise preview intentionally opens in your default browser.
- **Preview button does nothing**: fetch metadata first — the button uses the fetched video's ID/URL and shows a toast if metadata is missing.

## No system (OS) notification

- Enable **Settings → Show notifications when downloads finish**. The in-app toast always appears; the OS notification is an additional native toast.
- **Windows**: check Settings → System → Notifications (MediaX may be listed as "MediaX" or "Windows PowerShell" if the custom app identity was unavailable) and turn off Focus Assist / Do Not Disturb. In managed/restricted environments the custom AppUserModelID may be rejected; MediaX falls back to the default Windows toast identity.
- **Linux**: install `libnotify-bin` / `notify-send`; the app ignores failures silently when no notification daemon is available.
- **macOS**: notifications from scripted apps appear under Script Editor/Notifications; check System Settings → Notifications.

## "Metadata failed: …"

- Read the toast: it contains the last lines of yt-dlp's stderr (e.g. unsupported URL, sign-in required, geo-block).
- URLs must start with `http://` or `https://`; the validation rejects control characters and shell metacharacters.
- Check your network/proxy. yt-dlp honors the usual environment variables (`HTTP_PROXY`, `HTTPS_PROXY`, …).

## Download failed / stuck at 0%

- **Failed with "HTTP Error 403"** on some sites: update yt-dlp (**Diagnostics → Update engines**) — extractors change frequently.
- **Rate limited**: set a rate limit in Settings (e.g. `5M`) and reduce fragment concurrency.
- **Stuck with no percentage**: the source did not publish a size; the progress bar stays indeterminate while size/speed/ETA still update when available.
- **"Completed" with 0 B**: MediaX checks yt-dlp's exit code and reports the real error message instead.

## Pause / resume does not continue

- Resume works by letting yt-dlp continue its `.part` file in the download directory. If the `.part` file was deleted or the temp directory cleaned, the download restarts from zero. Set "Clean temp files at startup" to off if another tool touches that folder.

## Playlist downloads

- A playlist URL (contains `list=`) can also be fetched as a single video — use the Playlists page for batch selection.
- Failed playlist items stay marked **Failed** in the queue; press Retry. Automatic retries (Settings → Auto retries) run first.

## Audio conversions

- WAV has no thumbnail embedding (container limitation) — the app skips it automatically.
- Converting to MP3/AAC/M4A re-encodes (lossy); source quality is shown in the Audio Studio so you can decide.

## Subtitles

- If a language shows under "auto", it is machine-generated by the source; availability varies per video.
- "Download subtitles only" writes files next to your other downloads using the output template.

## Windows-specific

- If the app fails to start with a DLL error, ensure the Microsoft Visual C++ 2015–2022 Redistributable (x64) is installed: <https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist>.
- **Browser / SmartScreen / Smart App Control** warning for the unsigned build: expected for unsigned binaries. Browser: **Keep → Keep anyway**; SmartScreen: **More info → Run anyway**; if Smart App Control blocks it, keep Smart App Control on and use the Portable `.zip` or wait for a signed build.
- Verify the downloaded file against `SHA256SUMS.txt` from the release page (`Get-FileHash -Algorithm SHA256` in PowerShell). A mismatch means the download was interrupted — download again.
- Engine setup needs access to GitHub / gyan.dev. Behind a proxy or strict firewall, allow those hosts or install `yt-dlp` and `ffmpeg`/`ffprobe` and put them on `PATH`.
- If a download doesn't work at all, see the **“If the download doesn't work on your PC”** section in the [README](../../README.md#-install).

## Android

- If the download engine reports unavailable, the Chaquopy runtime failed to initialize — the app shows an honest explanation instead of a dead download button (see [ANDROID.md](ANDROID.md) for what is and isn't supported yet).

## Resetting the app

- Delete the database (history/settings) — after closing the app: `<data-dir>/mediax.sqlite`.
- Downloads themselves are never stored in the app directory and are not affected.

## Browser Extension (MV3) shows "Offline" or `!` badge

- Make sure the **MediaX** desktop app is running (the loopback bridge listens on `127.0.0.1:41923` only while MediaX is open).
- Open **MediaX → Settings → Browser integration**, click **Copy token**, open the extension popup, paste the token, and click **Save token**.
- After updating extension files, click **Reload (↻)** on the extension card in `chrome://extensions` / `brave://extensions`.

## MPV player is not used automatically

- MediaX checks `mpv` in `<data-dir>/bin`, `PATH`, and `C:\Program Files\mpv\mpv.exe`.
- Check **Diagnostics** or run `mediax info` in **Terminal & Logs** to see the detected `mpv=` and `vlc=` paths.
- If `mpv` is missing, MediaX automatically falls back to **VLC**, then **WebView2** (Windows), then your system default player.
