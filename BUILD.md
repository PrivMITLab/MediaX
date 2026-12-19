# BUILD.md

How to build MediaX from source.

## Prerequisites (desktop)

1. **Rust** 1.75+ — <https://rustup.rs>
2. **Slint system libraries** (Linux only):

   ```bash
   # Debian/Ubuntu
   sudo apt-get install -y libxkbcommon-dev libwayland-dev \
     libxkbcommon-x11-dev libxcb1-dev libxcb-render0-dev \
     libxcb-shape0-dev libxcb-xfixes0-dev libfontconfig1-dev
   # Fedora
   sudo dnf install libxkbcommon-devel wayland-devel \
     libxkbcommon-x11-devel libxcb-devel fontconfig-devel
   ```

3. **yt-dlp and FFmpeg at runtime** — not needed to *build*, only to download. The app's dependency manager fetches them automatically into the app data dir, or install them system-wide:
   - yt-dlp: <https://github.com/yt-dlp/yt-dlp#installation>
   - FFmpeg: <https://ffmpeg.org/download.html>

## Build

```bash
git clone https://github.com/PrivMITLab/MediaX
cd MediaX

# Run the tests (78 unit tests, no GUI needed)
cargo test -p mediax-core

# Build the desktop app
cargo build --release -p mediax-app

# Run it
./target/release/MediaX
```

First launch: open **Diagnostics → Check dependencies**. The dependency manager detects yt-dlp/FFmpeg on PATH or in `<data-dir>/bin`; if missing, use **Update engines** to download yt-dlp from its official GitHub releases with SHA-256 verification.

## Workspace layout

```text
crates/mediax-core      # business logic: engines, queue, storage (no GUI deps)
crates/mediax-app       # Slint UI + tokio wiring (the executable)
android/                # Gradle project (Chaquopy + yt-dlp, Phase 8)
packaging/windows/      # Inno Setup installer script
.github/workflows/      # CI, desktop builds, Android APK, releases
```

## Windows installer

The installer is built automatically in CI (see `.github/workflows/build.yml`) using Inno Setup 6. To build it locally:

1. Install [Inno Setup 6](https://jrsoftware.org/isinfo.php).
2. `cargo build --release -p mediax-app`
3. Copy `target/release/MediaX.exe` to `dist/MediaX-Portable.exe`.
4. `iscc packaging/windows/MediaX.iss`

Result: `packaging/windows/Output/MediaX-Setup.exe`.

## Android

Requires Android Studio (or command-line Android SDK 34 + JDK 17):

```bash
cd android
gradle assembleDebug
```

The build embeds CPython 3.11 and pip-installs yt-dlp via Chaquopy. See [ANDROID.md](ANDROID.md) for the integration status and remaining steps.

## CI

Every push runs: `cargo fmt --check`, clippy (`-D warnings`), unit tests, and a Linux debug build of the app. Tagged `v*` releases build Windows/Linux/macOS binaries + the Inno Setup installer + Android APKs, generate SHA256SUMS and publish a GitHub release. Nothing is published unless build and tests pass.
