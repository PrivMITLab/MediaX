# THIRD_PARTY_LICENSES.md

MediaX's own code is MIT-licensed (see [LICENSE](../../LICENSE)). It depends on third-party components that keep their own licenses. This file lists them and how license obligations are met.

## External engines (executed, not linked)

| Component | License | Home | Notes |
| --- | --- | --- | --- |
| yt-dlp | Unlicense | https://github.com/yt-dlp/yt-dlp | Executed as a separate process / Python library on Android. Not bundled on desktop; fetched by the dependency manager from the official releases after SHA-256 verification. |
| FFmpeg | LGPL-2.1-or-later (default builds; some builds include GPL components) | https://ffmpeg.org | Executed as a separate process. On desktop, `ffmpeg` + `ffprobe` are fetched by the dependency manager from the official GyanD `ffmpeg-release-essentials` builds (https://github.com/GyanD/codexffmpeg) after verifying the SHA-256 checksum published by gyan.dev; those builds' license notices apply. |
| FFprobe | Same as FFmpeg | https://ffmpeg.org | Executed as a separate process. |
| MPV (optional) | GPL-2.0-or-later / LGPL-2.1-or-later | https://github.com/mpv-player/mpv | Optional primary playback engine launched via JSON IPC (`--input-ipc-server`) when installed. Not bundled. |
| VLC (optional) | GPL-2.0-or-later / LGPL-2.1-or-later | https://www.videolan.org/vlc/ | Optional external player fallback for Watch / Preview direct streams and local playback when installed. Not bundled. |
| aria2 (optional) | GPL-2.0-or-later | https://github.com/aria2/aria2 | Optional opt-in external multi-connection downloader (`use_aria2`, default off; skipped on YouTube). Not bundled. |

Because these are executed as external programs (not linked), the LGPL/GPL obligations of FFmpeg apply to those binaries themselves, not to this application. This application does not modify or statically link FFmpeg. Users must comply with the source sites' terms and applicable copyright law; the app does not circumvent DRM or access controls.

## Rust crates (compiled in)

The dependency tree is resolved by `cargo`; the exact versions per release are recorded in `Cargo.lock`. Main dependencies and licenses:

| Crate | License | Used for |
| --- | --- | --- |
| slint, slint-build, i-slint-* | GPL-3.0 / Royalty-free Slint license (dual) | GUI framework. **Note:** the Slint GPL option makes the whole application GPL; to distribute under MIT-only terms, obtain a royalty-free Slint license (https://slint.dev) or switch the feature set accordingly. See the note below. |
| tokio | MIT | async runtime |
| serde, serde_json | MIT/Apache-2.0 | JSON |
| thiserror | MIT/Apache-2.0 | errors |
| rusqlite (+ bundled SQLite) | MIT / Public-domain SQLite | history & settings storage |
| sha2 (RustCrypto) | MIT/Apache-2.0 | checksum verification |
| tracing, tracing-subscriber, tracing-appender | MIT | logging |
| chrono | MIT/Apache-2.0 | local timestamps & scheduling |
| rfd | MIT | desktop file dialogs |
| open | MIT | opening files/folders/URLs |
| arboard | MIT/Apache-2.0 | clipboard access |
| image | MIT/Apache-2.0 | thumbnail decoding (jpg/png/webp) |
| wry (with webview2-com, windows-sys, …) | MIT/Apache-2.0 | embedded WebView2 player window (Windows) |
| tao | MIT/Apache-2.0 | player window event loop (Windows) |
| notify-rust | MIT/Apache-2.0 | native notifications (Windows backend; macOS/Linux use OS commands directly) |
| tauri-winrt-notification (via notify-rust) | MIT/Apache-2.0 | Windows toast API |
| tempfile | MIT/Apache-2.0 | test helpers |
| winresource | MIT | Windows executable resources (icon, version info) |

### Slint licensing note (important)

Slint is distributed under a dual license: GPL-3.0 or a commercial/royalty-free license. This project's source is MIT, but *binaries built with the GPL Slint option* are effectively distributed under GPL-3.0 terms. Options for downstream redistributors:

1. Use this repository's sources with a royalty-free Slint license (free for qualifying open-source projects), or
2. Distribute the binaries under GPL-3.0 with full source offer (this repository provides it), or
3. Replace the GUI layer — the UI talks to `mediax-core` only through generated bindings, which is why the core crate carries no GUI dependencies.

## Android components

| Component | License | Home |
| --- | --- | --- |
| Chaquopy | MIT (open-source plugin); embedded CPython — Python Software Foundation License | https://chaquo.com/chaquopy/ · https://www.python.org |
| yt-dlp (pip-installed into the APK) | Unlicense | https://github.com/yt-dlp/yt-dlp |
| AndroidX (core-ktx, appcompat, lifecycle-service, documentfile) | Apache-2.0 | https://developer.android.com/jetpack/androidx |
| Kotlin/JetBrains tooling &amp; Gradle | Apache-2.0 | https://kotlinlang.org · https://gradle.org |

## Tools & services

| Component | License / terms | Home |
| --- | --- | --- |
| Inno Setup | Freeware (modified BSD-style) | https://jrsoftware.org/isinfo.php |
| hls.js (loaded from jsDelivr at runtime for HLS preview only) | Apache-2.0 | https://github.com/video-dev/hls.js |
| Microsoft Edge WebView2 Runtime (system component) | Microsoft terms | https://developer.microsoft.com/microsoft-edge/webview2/ |
| GitHub Actions | GitHub terms | https://github.com/features/actions |
| SignPath Foundation (optional) | Free OSS code-signing program | https://signpath.io/ |

## Compliance summary

- MIT/Apache license texts are reproduced in the release notes of each tagged build.
- SQLite is public domain; no attribution required (we credit it anyway).
- Full machine-readable license inventory: run `cargo license` (via `cargo install cargo-license`) against `Cargo.lock` at the tagged commit.
