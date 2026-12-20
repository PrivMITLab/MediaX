# Release Process

MediaX uses **Release Please** for changelog/PR preparation and **manual tag pushes** for release publication. Releases are never published just because a commit lands on `main`.

## Release Lifecycle

1. Developer pushes changes via a PR using Conventional Commits.
2. GitHub Actions runs CI (`version-check.yml`, `ci.yml`, `security.yml`, `codeql.yml`, `dependency-review.yml`).
3. Once merged to `main`, Release Please analyzes Conventional Commits.
4. Release Please opens or updates a release PR updating `CHANGELOG.md`, `.release-please-manifest.json`, and `VERSION` (configured via `version-file` in `release-please-config.json`).
5. Maintainer reviews the proposed version (and runs `python3 scripts/version.py sync` if adjusting to a prerelease like `-beta.1` / `-rc.1`).
6. Maintainer merges the release PR once checks are green.
7. Maintainer creates and pushes the approved Git tag matching `v` + `VERSION`:
   ```bash
   git checkout main && git pull
   git tag -a v0.1.0-alpha.9 -m "MediaX v0.1.0-alpha.9"
   git push origin v0.1.0-alpha.9
   ```
8. `version-check.yml`, `build.yml`, and `android.yml` verify the tag matches `VERSION` (otherwise they fail immediately).
9. GitHub Actions builds all supported platforms on GitHub-hosted runners and generates `SHA256SUMS.txt`.
10. GitHub Release is published with generated release notes, checksums, and automatic `prerelease: true` when the tag contains `-`.

> **Important:** GitHub skips workflow runs for any commit whose message contains `[skip ci]` / `[ci skip]`, including tag pushes pointing at that commit. Make sure the tagged commit does not carry a skip marker (for example, tag a regular commit rather than a `[skip ci]` screenshot refresh commit), otherwise `build.yml` and `android.yml` will not run and no release assets will be published.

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

## Prerelease-Only Development Policy

- **Release Please** runs with `skip-github-release: true` — it keeps `CHANGELOG.md` and release PRs up to date from Conventional Commits without auto-publishing any release.
- During active development, only **prerelease** tags (`v0.1.0-alpha.N`, `-beta.N`, `-rc.N`) are pushed; GitHub Actions automatically marks them `prerelease: true`.
- When you are ready to publish your first stable release (for example `v0.0.1` or `v0.1.0`), run `python3 scripts/version.py bump <version>`, merge the change, and manually push that tag — GitHub Actions builds and publishes it with `prerelease: false`.

## Rollback Considerations

- Never force-push or silently overwrite a published release tag.
- If a bad release ships, yank/mark it as superseded in release notes and publish a patch fix (e.g. `v0.1.1` or `v0.1.0-alpha.2`).

## Troubleshooting

- **Tag mismatch error**: Verify `cat VERSION` equals the tag without the leading `v`. Run `python3 scripts/version.py check`.
- **Android Gradle configure error on prerelease**: Ensure `android/app/build.gradle.kts` strips the `-prerelease` suffix before parsing `major.minor.patch` for `versionCode`.
- **Release Please cannot open PRs**: Ensure Settings → Actions → General → *Allow GitHub Actions to create and approve pull requests* is enabled.
