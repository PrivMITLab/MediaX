# Changelog

All notable changes to MediaX are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
including prerelease identifiers (`-alpha.N`, `-beta.N`, `-rc.N`).

See [VERSIONING.md](docs/guides/VERSIONING.md) and [RELEASE_PROCESS.md](docs/guides/RELEASE_PROCESS.md) for the release lifecycle.

## [0.5.0](https://github.com/PrivMITLab/MediaX/compare/v0.4.0...v0.5.0) (2026-12-29)


### Features

* **android:** ✨ add live Download Queue UI, progress bars & Retry/Cancel ([#76](https://github.com/PrivMITLab/MediaX/issues/76)) ([a6e6a90](https://github.com/PrivMITLab/MediaX/commit/a6e6a902c18c6435336e535fca0cdc36f8d5ca14))
* **docs:** ✨ upgrade winter effect to rotating 6-point crystals & bokeh orbs ([#75](https://github.com/PrivMITLab/MediaX/issues/75)) ([b41d464](https://github.com/PrivMITLab/MediaX/commit/b41d4644108133bc53dd8ee712387029b95a67a5))


### Bug Fixes

* **ui:** 🐛 make TOTAL SPEED ticker live, Limit pill clickable & polish extension queue ([#77](https://github.com/PrivMITLab/MediaX/issues/77)) ([da18bdf](https://github.com/PrivMITLab/MediaX/commit/da18bdfbde4989c50de87df9501b75cc667bf16d))

## [0.4.0](https://github.com/PrivMITLab/MediaX/compare/v0.3.0...v0.4.0) (2026-12-29)


### Features

* **downloader:** ✨ add MV3 browser extension and 127.0.0.1 token bridge ([#64](https://github.com/PrivMITLab/MediaX/issues/64)) ([13c3896](https://github.com/PrivMITLab/MediaX/commit/13c38964c16ff137b793b095e4d72427aeacdaf1))
* **downloader:** ✨ parallel multi-connection HTTP engine & optional aria2c boost ([#60](https://github.com/PrivMITLab/MediaX/issues/60)) ([4246336](https://github.com/PrivMITLab/MediaX/commit/42463362155481fd15f03b6b6c443d1361b35aab))
* **downloader:** ✨ queue playlist videos individually & download direct files safely ([#56](https://github.com/PrivMITLab/MediaX/issues/56)) ([c415dde](https://github.com/PrivMITLab/MediaX/commit/c415dde55e950d84f991fae4eebd89bed4dd36cb))
* **player:** ✨ wire MPV JSON IPC ahead of VLC fallback ([#65](https://github.com/PrivMITLab/MediaX/issues/65)) ([f6f51af](https://github.com/PrivMITLab/MediaX/commit/f6f51af56679a9737f60116879557a63ed6175ed))
* **queue:** ✨ persist unfinished queue across restarts & add Folder button ([#61](https://github.com/PrivMITLab/MediaX/issues/61)) ([7cb283f](https://github.com/PrivMITLab/MediaX/commit/7cb283f4a1f275768189e9e1fb6a07c0c86e7592))
* **ui:** ✨ add Dashboard quick URL bar & Queue Pause all / Resume all ([#62](https://github.com/PrivMITLab/MediaX/issues/62)) ([b65d641](https://github.com/PrivMITLab/MediaX/commit/b65d641c2836f7668047bdcc6168cf03ba876492))
* **ui:** ✨ add system tray icon and close-to-tray support ([#63](https://github.com/PrivMITLab/MediaX/issues/63)) ([9a47ac5](https://github.com/PrivMITLab/MediaX/commit/9a47ac53e10bc2324321210366a0e60c348d2b98))
* **ui:** ✨ live speed sparkline, Queue count pills & Make smaller presets ([#54](https://github.com/PrivMITLab/MediaX/issues/54)) ([b9c1a45](https://github.com/PrivMITLab/MediaX/commit/b9c1a455a3de50d91158df931133631946a6ff2e))


### Bug Fixes

* **downloader:** 🐛 fix MV3 manifest warning and add MediaX icons ([#67](https://github.com/PrivMITLab/MediaX/issues/67)) ([f67c751](https://github.com/PrivMITLab/MediaX/commit/f67c7517dbc222c7db5286c4d0c3969391f1b623))
* **security:** 🔒 document transitive zbus 5.19 RUSTSEC-2026-0724 exception ([#59](https://github.com/PrivMITLab/MediaX/issues/59)) ([b062e64](https://github.com/PrivMITLab/MediaX/commit/b062e6423cced9623623ee0a2b6cb219840f45b4))

## [0.3.0](https://github.com/PrivMITLab/MediaX/compare/v0.2.0...v0.3.0) (2026-12-25)


### Features

* **ui:** ✨ add queue filter pills, search, duplicate detector & reduced-motion ([#49](https://github.com/PrivMITLab/MediaX/issues/49)) ([f3f2701](https://github.com/PrivMITLab/MediaX/commit/f3f27014e69a94529324bbba65bb07c13e709581))


### Bug Fixes

* **ci:** 🐛 enable official Release Please tag, release & build dispatch ([#52](https://github.com/PrivMITLab/MediaX/issues/52)) ([e37e762](https://github.com/PrivMITLab/MediaX/commit/e37e7628740f1b249eaa37f81df415b759272299))
* **ui:** 🐛 decode thumbnails by magic bytes & stop clipping metadata card buttons ([#50](https://github.com/PrivMITLab/MediaX/issues/50)) ([8179eca](https://github.com/PrivMITLab/MediaX/commit/8179ecab156ba6f5889adf78cd4248aabab45fd9))
* **ui:** 🐛 split Queue filter & action toolbar into two responsive rows ([#51](https://github.com/PrivMITLab/MediaX/issues/51)) ([eae7d17](https://github.com/PrivMITLab/MediaX/commit/eae7d17dc2784aed68e654bcbda44d2eb45a31c0))

## [0.2.0](https://github.com/PrivMITLab/MediaX/compare/v0.1.0...v0.2.0) (2026-12-25)


### Features

* **core:** ✨ smart per-site & media-type folder tree with Settings toggles ([#47](https://github.com/PrivMITLab/MediaX/issues/47)) ([49935b1](https://github.com/PrivMITLab/MediaX/commit/49935b1f222dffe2c7752c0bd7741aa21decc269))
* **site:** ✨ polish changelog, docs actions and release-driven screenshots ([95c3f48](https://github.com/PrivMITLab/MediaX/commit/95c3f48dbb5f416c87c16b02cbcc5ae273944e72))
* **ui:** ✨ shimmer skeleton, fast cached fetch, embed-thumbnail fix & showcase framing ([#46](https://github.com/PrivMITLab/MediaX/issues/46)) ([3774791](https://github.com/PrivMITLab/MediaX/commit/37747913111271e15aab48218a06853f803426e1))

## [Unreleased]

### Added
- **Showcase website audit fixes (`docs/`)**: added per-platform download cards (Windows Setup/Portable, Linux, macOS, Android), the exact Microsoft unsigned / SmartScreen / Smart App Control warning callout, SHA-256 verification commands, Changelog link, and fixed 404 versioned download URLs & `docs/guides/` links.
- **Automatic in-app update check & changelog preview**: non-blocking startup check queries GitHub Releases (respecting the `Include prereleases` toggle) and displays a banner on **Dashboard** & **Diagnostics** with release notes summary and **`Open release ↗`**.
- **Standalone local video player**: added **`▶ Play local file`** button on **Dashboard** and **Media Library** (opens native file picker and plays via **VLC** with full controls, falling back to system default).
- Documented the **prerelease-only lifecycle** (`skip-github-release: true` until manually tagging a stable release) and added the Microsoft unsigned/SmartScreen warning across `WINDOWS.md`, `INSTALLATION.md`, and `docs/index.html`.

### Fixed
- Website mobile header overlap at `375px` width, light-mode contrast for `<code>` / `.inline-link` / floating pills, and missing screenshot badge overlap (`.shot-ph` fallback).
- Broken website doc links pointing to root instead of `docs/guides/`.
- Dedicated `.github/workflows/version-check.yml` enforcing SSOT and tag matching.
- Prerelease support in `scripts/version.py`, `android/app/build.gradle.kts`, and `crates/mediax-app/build.rs`.
- Build metadata env injection (`MEDIAX_VERSION`, `MEDIAX_CHANNEL`, `MEDIAX_GIT_SHA`) and numeric Windows PE version stripping.
- SemVer prerelease comparison (`compare_semver`, `is_update_available`) and official GitHub Release URL validation (`is_official_release_url`) in `mediax-core`.
- Versioned release artifact naming across Windows, Linux, macOS, and Android workflows.
- Automatic `prerelease: true` flag on GitHub Releases when tag contains `-`.
- `VERSIONING.md` and `RELEASE_PROCESS.md`.

## [0.1.0-alpha.1] - Unreleased

Initial prerelease target for MediaX.

[Unreleased]: https://github.com/PrivMITLab/MediaX/compare/main...HEAD
