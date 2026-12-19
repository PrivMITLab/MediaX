# THIRD_PARTY_LICENSES.md

MediaX's own code is MIT-licensed (see [LICENSE](LICENSE)). It depends on third-party components that keep their own licenses. This file lists them and how license obligations are met.

## External engines (executed, not linked)

| Component | License | Home | Notes |
| --- | --- | --- | --- |
| yt-dlp | Unlicense | https://github.com/yt-dlp/yt-dlp | Executed as a separate process / Python library on Android. Not bundled on desktop; fetched by the dependency manager from the official releases after SHA-256 verification. |
| FFmpeg | LGPL-2.1-or-later (default builds; some builds include GPL components) | https://ffmpeg.org | Executed as a separate process. Users obtain it from official distributions; those builds' license notices apply. |
| FFprobe | Same as FFmpeg | https://ffmpeg.org | Executed as a separate process. |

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
| rfd | MIT | desktop file dialogs |
| open | MIT | opening files/folders |
| arboard | MIT/Apache-2.0 | clipboard access |
| tempfile | MIT/Apache-2.0 | test helpers |

### Slint licensing note (important)

Slint is distributed under a dual license: GPL-3.0 or a commercial/royalty-free license. This project's source is MIT, but *binaries built with the GPL Slint option* are effectively distributed under GPL-3.0 terms. Options for downstream redistributors:

1. Use this repository's sources with a royalty-free Slint license (free for qualifying open-source projects), or
2. Distribute the binaries under GPL-3.0 with full source offer (this repository provides it), or
3. Replace the GUI layer — the UI talks to `mediax-core` only through generated bindings, which is why the core crate carries no GUI dependencies.

## Android components

| Component | License |
| --- | --- |
| Chaquopy | MIT (open-source plugin); embedded CPython — Python Software Foundation License |
| yt-dlp (pip-installed into the APK) | Unlicense |
| AndroidX libraries | Apache-2.0 |
| Kotlin/JetBrains tooling | Apache-2.0 |

## Compliance summary

- MIT/Apache license texts are reproduced in the release notes of each tagged build.
- SQLite is public domain; no attribution required (we credit it anyway).
- Full machine-readable license inventory: run `cargo license` (via `cargo install cargo-license`) against `Cargo.lock` at the tagged commit.
