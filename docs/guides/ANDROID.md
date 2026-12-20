# ANDROID.md

Target: Android 11+ (API 30), `arm64-v8a` and `armeabi-v7a`.

## Strategy (and why)

yt-dlp is a Python program. A Windows `yt-dlp.exe` cannot run on Android. This project uses the **Chaquopy** route, the standard way to run real CPython inside an Android app:

- `android/app/build.gradle.kts` embeds **CPython 3.11** and pip-installs **yt-dlp** into the APK at build time. The app version is read from the repository-root `VERSION` file (`versionCode = major×10000 + minor×100 + patch`, e.g. `0.1.0-alpha.1` → `100`); no version literal lives in Gradle.
- `PythonBridge.kt` calls yt-dlp **as a library** through the Chaquopy runtime — no shell, no network to a helper server.
- `assets/python/mediax_runner.py` is the thin runner that redirects yt-dlp stdout to a Kotlin callback, emitting the **same structured `%(progress)j` JSON protocol** the Rust desktop core parses, so the progress pipeline is identical on both platforms.
- `DownloadService.kt` is a foreground service (`dataSync` type) that keeps downloads running with progress notifications.
- FFmpeg on Android: ffmpeg-kit was discontinued upstream (April 2025), so this project does not depend on it. The plan is a bundled per-ABI static `ffmpeg` binary shipped in `jniLibs` (as `libffmpeg.so`), executed by the service. The service resolves its path per ABI (`bundledFfmpegPath()`).
- Share-to-app: the manifest declares `ACTION_SEND text/plain`, and `MainActivity` starts a download for shared URLs.

## What works in the Phase-8 scaffold

- Gradle project builds `MediaX-Android-debug.apk` (CI: `android.yml`).
- Engine health check (`PythonBridge.healthy()`).
- Metadata extraction via yt-dlp-in-Python.
- One-at-a-time foreground downloads with percentage notifications.
- Cancel via `ACTION_CANCEL`.
- Share-URL intake from other apps.

## What is not done yet (honest list)

The following are scaffolded but need device testing and more work before they can be claimed as working:

1. **Slint Android UI mount.** The `.slint` sources are shared with desktop, but mounting them on Android requires the `slint-android` crate and a Gradle/Rust glue build. Until then `MainActivity` is a placeholder shell; all interaction runs through the service + notifications.
2. **Queue UI on Android.** The Rust `DownloadQueue` logic is platform-independent and reused, but the Android service currently runs one download at a time; the multi-item queue screen is pending.
3. **SAF export.** Downloads go to the public `Downloads/MediaX` folder. Storage Access Framework pickers for custom save locations are declared as a dependency but not wired yet.
4. **FFmpeg post-processing on Android.** The per-ABI static ffmpeg binaries must be produced (e.g. via BtbN-style static builds or an own NDK build) and dropped into `jniLibs/`; the execution path exists but is untested until those binaries exist.
5. **Process-level cancel semantics.** Chaquopy runs Python on a JVM thread; cancellation currently relies on the runner loop checking a flag, not a hard kill. Robust hard-cancel is on the Phase-8 list.
6. **Background queue persistence.** Queue state survives process death only via yt-dlp's `.part` resume, not a persisted Android queue database yet.

## Building

```bash
cd android
./gradlew assembleDebug      # MediaX-Android-debug.apk
./gradlew assembleRelease    # debug-signed until release keys are configured
```

CI builds both APKs on every push (`android.yml`) and attaches them to `v*` releases as `MediaX-<version>-Android-debug.apk` and `MediaX-<version>-Android-arm64.apk` (~25.3 MB and ~27.0 MB). The workflow also verifies the version SSOT before building and requires Python 3.12 (Chaquopy `buildPython` must be ≤ 3.13) and JDK 17.

## Feature disabling policy

Features that cannot work on Android are disabled, not faked: the desktop shell-integration and console-title features are listed in `platform/android.rs` (`ANDROID_UNAVAILABLE_FEATURES`), and the app must show an explanation instead of a dead button.
