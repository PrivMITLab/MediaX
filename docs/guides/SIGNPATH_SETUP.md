# Windows Code Signing Setup (SignPath Foundation OSS)

This guide explains how to enable free open-source Windows Authenticode signing for **MediaX** release builds using **SignPath Foundation**, removing the Windows SmartScreen *"Windows protected your PC"* warning for users.

## Current CI Status

`.github/workflows/build.yml` already includes an **optional, guarded** SignPath signing step using `signpath/github-action-submit-signing-request@v3`.

- While `SIGNPATH_API_TOKEN` and `SIGNPATH_ORG_ID` are unset, normal unsigned release builds continue to succeed without failing.
- Once both secrets are configured, every tagged release (`v*`) on `PrivMITLab/MediaX` automatically submits the Windows build artifact (`mediax-windows-latest`) for signing.

## Maintainer Setup Checklist

1. **Confirm OSS eligibility**
   - Public GitHub repository (`PrivMITLab/MediaX`)
   - Approved OSI license (MIT)
   - Reproducible builds hosted on GitHub Actions (`windows-latest`)
   - Clear code-signing policy notice in repository documentation

2. **Apply at SignPath Foundation**
   - Visit https://signpath.io/ and submit an open-source application for **MediaX**.
   - Link the `PrivMITLab/MediaX` GitHub repository and install the SignPath GitHub App.

3. **Create SignPath project & policy**
   - Project slug: `mediax`
   - Signing policy slug: `release-signing`
   - Artifact configuration: match `MediaX-*-Windows-x64-Setup.exe` and `MediaX-*-Windows-x64-Portable.zip` (inside `mediax-windows-latest`).
   - Require approval from repository maintainers before signing production releases.

4. **Add GitHub Repository Secrets**
   Go to **Settings → Secrets and variables → Actions → New repository secret**:
   - `SIGNPATH_API_TOKEN` — API token from your SignPath CI user
   - `SIGNPATH_ORG_ID` — Organization UUID from SignPath

5. **Test on a release tag**
   - Trigger a release PR via Release Please (or push a test pre-release tag like `v0.x.y-alpha.1`).
   - Confirm the `Sign Windows artifacts (SignPath OSS, optional)` step runs and uploads `mediax-windows-signed`.
   - Verify the downloaded installer signature in PowerShell:
     ```powershell
     Get-AuthenticodeSignature .\MediaX-*-Windows-x64-Setup.exe | Format-List
     ```

## Security Notes

- Never commit `SIGNPATH_API_TOKEN` or certificates to the repository.
- Only `refs/tags/v*` builds on `PrivMITLab/MediaX` are allowed to invoke the signing step — forks and pull requests never have access to signing secrets.
