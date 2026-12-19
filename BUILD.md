# BUILD.md

How to build MediaX from source.

## Prerequisites (desktop)

1. **Rust 1.89+ (stable)** — <https://rustup.rs>
   (Windows notifications use `notify-rust`, whose current release requires Rust 1.89.)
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

3. **Windows only**: nothing extra to build — the MSVC toolchain is enough.
   At runtime the embedded preview uses **WebView2** (preinstalled on Windows 11; optional on Windows 10) and the app needs the **VC++ 2015–2022 x64 redistributable** (usually already present).
4. **yt-dlp and FFmpeg at runtime** — not needed to *build*, only to download. On first launch the app's dependency manager downloads the official binaries into the app data dir, verifies their SHA-256 checksums and activates them. If you prefer, install them system-wide and they will be detected on `PATH`:
   - yt-dlp: <https://github.com/yt-dlp/yt-dlp#installation>
   - FFmpeg: <https://ffmpeg.org/download.html>

## Build

```bash
git clone https://github.com/PrivMITLab/MediaX
cd MediaX

# Run the unit tests (no GUI needed)
cargo test -p mediax-core
cargo test -p mediax-app          # player/notifier tests

# Build the desktop app
cargo build --release -p mediax-app

# Run it
./target/release/MediaX           # Windows: target\release\MediaX.exe
```

First launch performs the one-time engine setup automatically. You can also open **Diagnostics → Update engines** at any time; the dependency manager detects yt-dlp/FFmpeg on `PATH` or in `<data-dir>\bin`, and installs or updates missing engines with SHA-256 verification.

## Version single source of truth

The project version lives in the repository-root [`VERSION`](VERSION) file. Do not edit version literals by hand anywhere else:

```bash
python3 scripts/version.py show        # print current version
python3 scripts/version.py check       # verify every pinned surface matches VERSION
python3 scripts/version.py bump 0.1.4  # update VERSION and sync all surfaces
```

- `crates/mediax-app/build.rs` reads `VERSION` and injects `MEDIAX_VERSION` at compile time (window title, About, diagnostics). On Windows it also sets the executable's `ProductVersion` / `FileVersion`.
- `android/app/build.gradle.kts` reads `../VERSION` at configure time; `versionCode = major×10000 + minor×100 + patch`.
- `scripts/version.py` keeps in sync: `Cargo.toml`, `Cargo.lock`, `packaging/windows/MediaX.iss`, the README release badge, the `SECURITY.md` supported-versions table, `docs/version.js` and every `version` marker in `docs/index.html`.
- CI runs `python3 scripts/version.py check` in every workflow; the release job additionally refuses to publish a tag that differs from `VERSION`.

## Workspace layout

```text
crates/mediax-core      # business logic: engines, queue, storage (no GUI deps)
crates/mediax-app       # Slint UI + tokio wiring (the executable)
android/                # Gradle project (Chaquopy + yt-dlp, Phase 8)
packaging/windows/      # Inno Setup installer script
scripts/                # version.py (SSOT), make_icons.py (branding assets)
docs/                   # GitHub Pages showcase site + screenshots
.github/workflows/      # CI, desktop builds, Android APK, Pages
```

## Windows installer

The installer is built automatically in CI (see `.github/workflows/build.yml`) using Inno Setup 6. To build it locally:

1. Install [Inno Setup 6](https://jrsoftware.org/isinfo.php).
2. `cargo build --release -p mediax-app`
3. Copy `target/release/MediaX.exe` to `dist/MediaX-Portable.exe` (the `.iss` reads `dist\MediaX-Portable.exe`).
4. `iscc packaging/windows/MediaX.iss`

Result: `packaging/windows/Output/MediaX-Setup.exe`.

## Android

Requires Android Studio (or command-line Android SDK 34 + JDK 17 + Python 3.12):

```bash
cd android
./gradlew assembleDebug      # MediaX-Android-debug.apk
./gradlew assembleRelease    # MediaX-Android-arm64.apk (debug-signed until release keys are configured)
```

The build embeds CPython 3.11 and pip-installs yt-dlp via Chaquopy. The version comes from the root `VERSION` file. See [ANDROID.md](ANDROID.md) for the integration status and remaining steps.

## CI

Every push runs (`ci.yml`): `scripts/version.py check`, `cargo fmt --check`, clippy (`-D warnings`) for core and app, all unit tests, and a Linux debug build of the app. `android.yml` builds the Android APKs. Tagged `v*` releases (`build.yml`, `android.yml`) build Windows/Linux/macOS binaries + the Inno Setup installer + Android APKs, generate `SHA256SUMS.txt` and publish a GitHub release — only when the tag matches `VERSION`, the build passes and tests pass. `pages.yml` deploys `docs/` to GitHub Pages.
