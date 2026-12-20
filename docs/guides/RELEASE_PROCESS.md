# Release Process

MediaX uses **Release Please** end to end: it prepares the version/changelog PR,
and merging that PR automatically creates the Git tag and GitHub Release.
Nothing is published just because a normal commit lands on `main`.

## Release Lifecycle

1. Developer pushes changes via a PR using Conventional Commits.
2. GitHub Actions runs CI (`version-check.yml`, `ci.yml`, `security.yml`, `codeql.yml`, `dependency-review.yml`).
3. Once merged to `main`, Release Please analyzes the Conventional Commits.
4. Release Please opens or updates a release PR updating `CHANGELOG.md`, `.release-please-manifest.json` and `VERSION` (configured with `version-file: VERSION` in `release-please-config.json`).
5. A workflow step runs `python3 scripts/version.py sync` on the release PR so **every** version surface matches (`Cargo.toml`, `Cargo.lock`, installer, README badge, `SECURITY.md`, showcase site). Required checks are dispatched on the branch.
6. Maintainer reviews the proposed version and merges the release PR once checks are green.
7. Release Please **automatically** creates the `v` + `VERSION` tag and the GitHub Release (prerelease when the tag contains `-`). No manual tag push is needed.
8. The Release Please workflow dispatches `build.yml`, `android.yml` and `version-check.yml` on that tag, because GitHub suppresses tag-triggered workflows for tags created with `GITHUB_TOKEN`.
9. `build.yml` builds Windows/Linux/macOS artifacts and publishes `SHA256SUMS.txt` and `PACKAGE_SIZE_REPORT.md`; `android.yml` attaches both APKs.
10. The showcase site redeploys from `main` with the new version, changelog and docs data.

> **Manual fallback:** if automatic publication is unavailable, a maintainer can
> still push a tag manually with `git tag -a v<version> -m "MediaX v<version>"`
> and `git push origin v<version>`. The tag must equal `VERSION` exactly.
> Avoid tagging commits whose message contains `[skip ci]`: GitHub skips all
> workflows for those commits, including tag pushes, so no assets would build.

## Versioned Release Artifacts

| Platform | Filename |
|---|---|
| Windows x64 Installer | `MediaX-<version>-Windows-x64-Setup.exe` |
| Windows x64 Portable | `MediaX-<version>-Windows-x64-Portable.zip` |
| Linux x64 | `MediaX-<version>-Linux-x64.tar.gz` |
| macOS ARM64 | `MediaX-<version>-macOS-arm64.tar.gz` |
| Android ARM64 | `MediaX-<version>-Android-arm64.apk` |
| Android Debug | `MediaX-<version>-Android-debug.apk` |
| Checksums | `SHA256SUMS.txt` |

## Verifying Artifacts

```bash
sha256sum -c SHA256SUMS.txt --ignore-missing
```

```powershell
Get-FileHash .\MediaX-<version>-Windows-x64-Setup.exe -Algorithm SHA256
```

## Channels

- `feat:` commits produce the next MINOR version; `fix:` commits produce the next PATCH version.
- Prerelease tags (`-alpha.N`, `-beta.N`, `-rc.N`) are published as GitHub prereleases automatically.
- A stable release has no suffix (for example `v0.1.0`) and is published as a normal release.
- `python3 scripts/version.py bump <version>` remains the SSOT tool when a maintainer wants to choose the exact version explicitly.

## Rollback Considerations

- Never force-push or silently overwrite a published release tag.
- If a bad release ships, mark it as superseded in release notes and publish a patch fix (for example `v0.1.1`).

## Troubleshooting

- **Tag mismatch error**: verify `cat VERSION` equals the tag without the leading `v`; run `python3 scripts/version.py check`.
- **Release PR fails Version SSOT**: re-run the Release Please workflow; the sync step pushes the missing surfaces and dispatches checks.
- **Android Gradle configure error on prerelease**: ensure `android/app/build.gradle.kts` strips the prerelease suffix before parsing `major.minor.patch` for `versionCode`.
- **Release Please cannot open PRs**: enable Settings → Actions → General → *Allow GitHub Actions to create and approve pull requests*.
