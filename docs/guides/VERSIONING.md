# Versioning Policy

MediaX follows [Semantic Versioning 2.0.0](https://semver.org/) with full prerelease support.

## Version Format

```text
MAJOR.MINOR.PATCH[-PRERELEASE]
```

| Version | Meaning |
|---|---|
| `0.1.0-alpha.1` | Early testing / CI validation prerelease |
| `0.1.0-beta.1` | Feature-complete prerelease for wider testing |
| `0.1.0-rc.1` | Release candidate awaiting final sign-off |
| `0.1.0` | First stable early-development release |
| `0.1.1` | Backward-compatible bug fixes (`fix:`) |
| `0.2.0` | Backward-compatible new features (`feat:`) |
| `1.0.0` | First major stable public release |
| `2.0.0` | Breaking changes (`feat!:` / `BREAKING CHANGE:`) |

## Release Channels

- **alpha** (`-alpha.N`): experimental builds, may change rapidly.
- **beta** (`-beta.N`): feature-complete preview builds.
- **rc** (`-rc.N`): release candidates; only critical fixes before promoting to stable.
- **stable** (no suffix): recommended for all users.

On GitHub Releases, any tag containing `-` (for example `v0.1.0-alpha.1`) is automatically marked `prerelease: true`.

## Single Source of Truth

The repository-root `VERSION` file and `[workspace.package] version` in `Cargo.toml` are kept strictly synchronized via `scripts/version.py`:

```bash
python3 scripts/version.py check
python3 scripts/version.py bump 0.1.0-beta.1
```

Synchronized surfaces:
- `VERSION`
- `Cargo.toml` (`[workspace.package] version`)
- `Cargo.lock` (`mediax-core`, `mediax-app`)
- `.release-please-manifest.json`
- `packaging/windows/MediaX.iss` (`#define MyAppVersion`)
- `android/app/build.gradle.kts` (`versionName` read dynamically; `versionCode = major*10000 + minor*100 + patch`, prerelease suffix stripped)
- `crates/mediax-app/build.rs` (`MEDIAX_VERSION`, `MEDIAX_CHANNEL`, `MEDIAX_GIT_SHA`, numeric Windows PE `FileVersion`/`ProductVersion` with prerelease stripped)
- `README.md` release badge
- `SECURITY.md` supported-versions row
- `docs/version.js` and `docs/index.html` markers

## Conventional Commits → Version Bumps

| Commit Prefix | Impact |
|---|---|
| `fix:` | Patch (`0.1.0` → `0.1.1`) |
| `feat:` | Minor (`0.1.0` → `0.2.0`) |
| `feat!:` / `BREAKING CHANGE:` | Major (`1.0.0` → `2.0.0`) |
| `docs:`, `ci:`, `chore:`, `refactor:`, `test:`, `style:` | No bump by default |

## Enforcement

- **Local**: `lefthook.yml` enforces `scripts/version.py check` and Conventional Commits.
- **CI**: `.github/workflows/version-check.yml` and `.github/workflows/ci.yml` fail immediately if any surface drifts or if a pushed tag does not match `v` + `VERSION`.
