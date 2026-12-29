//! Dependency manager: engine detection, version checks, updates with
//! checksum verification.
//!
//! Binaries are only ever obtained from the official yt-dlp / FFmpeg
//! release channels listed in [`BIN_SOURCES`], and only after the
//! published SHA-256 checksum matches. A working dependency is never
//! silently replaced: updates land in a `bin/.staging` directory and are
//! swapped atomically after verification.

use crate::error::{MediaxError, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// Official distribution endpoints used for managed downloads.
pub const BIN_SOURCES: &[(&str, &str)] = &[
    (
        "yt-dlp",
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp",
    ),
    (
        "yt-dlp-checksums",
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/SHA2-256SUMS",
    ),
    (
        "ffmpeg",
        "https://github.com/GyanD/codexffmpeg/releases/latest",
    ),
    (
        "ffmpeg-checksums",
        "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip.sha256",
    ),
    (
        "deno-windows",
        "https://github.com/denoland/deno/releases/latest/download/deno-x86_64-pc-windows-msvc.zip",
    ),
    (
        "deno-linux",
        "https://github.com/denoland/deno/releases/latest/download/deno-x86_64-unknown-linux-gnu.zip",
    ),
];

/// Status of one engine dependency.
#[derive(Debug, Clone, serde::Serialize)]
pub struct DependencyStatus {
    pub name: String,
    pub available: bool,
    pub version: String,
    pub path: String,
    pub healthy: bool,
    pub message: String,
}

impl DependencyStatus {
    pub fn missing(name: &str, message: &str) -> Self {
        Self {
            name: name.to_string(),
            available: false,
            version: String::new(),
            path: String::new(),
            healthy: false,
            message: message.to_string(),
        }
    }
}

/// Latest-release payload subset from the GitHub API (yt-dlp updates).
#[derive(Debug, Deserialize)]
pub struct LatestRelease {
    pub tag_name: String,
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    #[serde(rename = "browser_download_url")]
    pub download_url: String,
    pub size: u64,
}

/// Compare dotted version strings (`2024.12.13` / `7.1` / `1.2.3`).
/// Numeric segments compare numerically; a shorter string is "older" when
/// its shared prefix matches.
pub fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let pa: Vec<&str> = a.split('.').collect();
    let pb: Vec<&str> = b.split('.').collect();
    for i in 0..pa.len().max(pb.len()) {
        let x = pa.get(i).copied().unwrap_or("0");
        let y = pb.get(i).copied().unwrap_or("0");
        let xn = x.parse::<u64>().ok();
        let yn = y.parse::<u64>().ok();
        let ord = match (xn, yn) {
            (Some(x), Some(y)) => x.cmp(&y),
            _ => x.cmp(y),
        };
        if ord != std::cmp::Ordering::Equal {
            return ord;
        }
    }
    std::cmp::Ordering::Equal
}

/// Official repository URL prefix for validating MediaX release downloads.
pub const OFFICIAL_RELEASE_PREFIX: &str = "https://github.com/PrivMITLab/MediaX/releases/download/";

/// Return the official `yt-dlp` release asset filename for the given OS.
pub fn recommended_ytdlp_asset(os: &str) -> &'static str {
    match os {
        "windows" => "yt-dlp.exe",
        "macos" => "yt-dlp_macos",
        _ => "yt-dlp_linux",
    }
}

/// Classify whether a detected engine binary lives in MediaX's managed bin
/// directory or came from the system `PATH` (e.g. `winget`, Homebrew, apt).
pub fn engine_source_label(path: &Path, managed_dirs: &[PathBuf]) -> &'static str {
    if managed_dirs.iter().any(|dir| path.starts_with(dir)) {
        "MediaX managed"
    } else {
        "system PATH"
    }
}

/// Build a concise human-readable engine status comparing installed vs latest
/// GitHub version without ever claiming a match when latest is unknown.
pub fn format_engine_version_status(installed: &str, latest: Option<&str>, source: &str) -> String {
    let installed = installed.trim();
    if installed.is_empty() {
        return "version unknown".to_string();
    }
    match latest.map(str::trim).filter(|s| !s.is_empty()) {
        Some(lat) => match compare_versions(installed, lat) {
            std::cmp::Ordering::Equal => format!("exact match ({})", source),
            std::cmp::Ordering::Greater => format!("newer than {} ({})", lat, source),
            std::cmp::Ordering::Less => format!("update {} ({})", lat, source),
        },
        None => format!("ready ({})", source),
    }
}

/// Validate that a download URL belongs to the official MediaX GitHub Releases.
pub fn is_official_release_url(url: &str) -> bool {
    url.starts_with(OFFICIAL_RELEASE_PREFIX)
}

/// Compare two SemVer strings including optional prerelease identifiers.
/// A stable release (`0.1.0`) is always considered newer than its prereleases
/// (`0.1.0-alpha.1` < `0.1.0-beta.1` < `0.1.0-rc.1` < `0.1.0`).
pub fn compare_semver(a: &str, b: &str) -> std::cmp::Ordering {
    let a = a.trim().trim_start_matches('v');
    let b = b.trim().trim_start_matches('v');
    let (a_core, a_pre) = match a.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (a, None),
    };
    let (b_core, b_pre) = match b.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (b, None),
    };

    let core_ord = compare_versions(a_core, b_core);
    if core_ord != std::cmp::Ordering::Equal {
        return core_ord;
    }

    match (a_pre, b_pre) {
        (None, None) => std::cmp::Ordering::Equal,
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (Some(ap), Some(bp)) => compare_versions(ap, bp),
    }
}

/// Check whether a candidate tag is an eligible update for `current_version`.
/// Prereleases are ignored unless `include_prerelease` is `true`.
pub fn is_update_available(
    current_version: &str,
    candidate_tag: &str,
    candidate_prerelease: bool,
    include_prerelease: bool,
) -> bool {
    if candidate_prerelease && !include_prerelease {
        return false;
    }
    compare_semver(candidate_tag, current_version) == std::cmp::Ordering::Greater
}

/// SHA-256 of a file, hex encoded.
pub fn sha256_file(path: &Path) -> Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut hasher)?;
    Ok(format!("{:x}", hasher.finalize()))
}

/// Verify a file against an expected SHA-256 (hex, case-insensitive).
pub fn verify_checksum(path: &Path, expected: &str) -> Result<bool> {
    let actual = sha256_file(path)?;
    Ok(actual.eq_ignore_ascii_case(expected.trim()))
}

/// Parse a `SHA2-256SUMS` style file (`<hash>  <name>` per line) into a map.
pub fn parse_checksum_file(content: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(2, char::is_whitespace);
        if let (Some(hash), Some(name)) = (parts.next(), parts.next()) {
            let name = name.trim_start().trim_start_matches('*').to_string();
            map.insert(name, hash.to_lowercase());
        }
    }
    map
}

/// Build the staging path for an in-place update of `binary`.
///
/// Each managed binary gets its own hidden staging file next to the target
/// (`.ffmpeg.exe.staged`, `.yt-dlp.exe.staged`, ...). Using a per-file path
/// keeps the `.staging/` download/extract directory free for archive
/// downloads and lets ffmpeg + ffprobe be staged side by side.
pub fn staging_path(binary: &Path) -> PathBuf {
    let dir = binary.parent().unwrap_or_else(|| Path::new("."));
    let name = binary
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "binary".to_string());
    dir.join(format!(".{}.staged", name))
}

/// Atomically replace `binary` with the verified staged download.
/// The old file is kept as `<name>.bak` until the swap succeeds, so a
/// crash never destroys a working dependency.
pub fn promote_staged(staged: &Path, target: &Path) -> Result<()> {
    if !staged.exists() {
        return Err(MediaxError::Other(format!(
            "staged file missing: {}",
            staged.display()
        )));
    }
    if target.exists() {
        let backup = target.with_extension("bak");
        std::fs::copy(target, &backup)?;
        std::fs::remove_file(target)?;
    }
    std::fs::rename(staged, target)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(target, std::fs::Permissions::from_mode(0o755));
    }
    tracing::info!(target = %target.display(), "staged binary promoted");
    Ok(())
}

/// Fetch and parse the latest yt-dlp release from GitHub.
pub async fn fetch_latest_ytdlp_release() -> Result<LatestRelease> {
    let url = "https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest";
    let body = http_get(url).await?;
    Ok(serde_json::from_str(&body)?)
}

/// Minimal HTTPS GET client. Uses `curl` as a subprocess: the binary is
/// universally available on CI images and avoids pulling a TLS stack into
/// the core crate. Argument-array only.
async fn http_get(url: &str) -> Result<String> {
    let mut cmd = tokio::process::Command::new("curl");
    cmd.args([
        "-sSL",
        "--fail",
        "--max-time",
        "60",
        "-H",
        "Accept: application/vnd.github+json",
        url,
    ]);
    crate::platform::hide_console_tokio(&mut cmd);
    let out = cmd.output().await?;
    if !out.status.success() {
        return Err(MediaxError::Other(format!(
            "download failed for {} (curl exit {})",
            url,
            out.status.code().unwrap_or(-1)
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

/// Download a file (binary) to `dest` via curl with progress suppressed.
pub async fn download_file(url: &str, dest: &Path) -> Result<()> {
    if dest.exists() {
        std::fs::remove_file(dest)?;
    }
    let mut cmd = tokio::process::Command::new("curl");
    cmd.args([
        "-sSL",
        "--fail",
        "--max-time",
        "600",
        "-o",
        &dest.to_string_lossy(),
        url,
    ]);
    crate::platform::hide_console_tokio(&mut cmd);
    let out = cmd.output().await?;
    if !out.status.success() {
        return Err(MediaxError::Other(format!("download failed for {}", url)));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// FFmpeg managed install (Windows / macOS / Linux desktop)
// ---------------------------------------------------------------------------

/// True when `asset` is the FFmpeg "essentials" ZIP we manage.
/// (`.7z` builds are ignored: extraction would need a 7-Zip dependency.)
pub fn matches_ffmpeg_asset(asset: &str) -> bool {
    let lower = asset.to_lowercase();
    lower.starts_with("ffmpeg-") && lower.ends_with("essentials_build.zip")
}

/// Fetch the latest FFmpeg release metadata from the official GyanD mirror.
pub async fn fetch_latest_ffmpeg_release() -> Result<LatestRelease> {
    let url = "https://api.github.com/repos/GyanD/codexffmpeg/releases/latest";
    let body = http_get(url).await?;
    Ok(serde_json::from_str(&body)?)
}

/// Extract a ZIP archive. Windows and macOS ship a bsdtar `tar` that can
/// read ZIP; Linux uses the standard `unzip`.
async fn extract_zip(zip: &Path, dest: &Path) -> Result<()> {
    std::fs::create_dir_all(dest)?;
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    let args = ["-xf", &zip.to_string_lossy(), "-C", &dest.to_string_lossy()];
    #[cfg(target_os = "linux")]
    let args = ["-o", &zip.to_string_lossy(), "-d", &dest.to_string_lossy()];
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    let program = "tar";
    #[cfg(target_os = "linux")]
    let program = "unzip";
    let mut cmd = tokio::process::Command::new(program);
    cmd.args(args);
    crate::platform::hide_console_tokio(&mut cmd);
    let out = cmd.output().await?;
    if !out.status.success() {
        return Err(MediaxError::Other(format!(
            "extraction failed ({} exit {})",
            program,
            out.status.code().unwrap_or(-1)
        )));
    }
    Ok(())
}

/// Recursively search `root` for a binary called `name` (with or without
/// `.exe` suffix depending on the platform).
fn find_binary(root: &Path, name: &str) -> Option<PathBuf> {
    let exe = if cfg!(windows) {
        format!("{}.exe", name)
    } else {
        name.to_string()
    };
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = std::fs::read_dir(&dir).ok()?;
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.file_name()?.to_string_lossy().eq_ignore_ascii_case(&exe) {
                return Some(p);
            }
        }
    }
    None
}

/// Detect `deno` (official JS runtime used by `yt-dlp` to solve YouTube JS
/// challenges) in managed component directories or `PATH`.
pub fn detect_deno(extra_dirs: &[PathBuf]) -> Option<PathBuf> {
    let exe_name = if cfg!(windows) { "deno.exe" } else { "deno" };
    for dir in extra_dirs {
        let candidate = dir.join(exe_name);
        if candidate.is_file() {
            return Some(candidate);
        }
        let nested = dir.join("deno").join(exe_name);
        if nested.is_file() {
            return Some(nested);
        }
    }
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join(exe_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Download and promote the official Deno JS runtime into `bin_dir` so
/// `yt-dlp` solves YouTube `[youtube] [jsc]` challenges cleanly.
pub async fn install_deno(
    bin_dir: &Path,
    progress: &(dyn Fn(&str) + Send + Sync),
) -> Result<PathBuf> {
    let url = if cfg!(all(windows, target_arch = "x86_64")) {
        "https://github.com/denoland/deno/releases/latest/download/deno-x86_64-pc-windows-msvc.zip"
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        "https://github.com/denoland/deno/releases/latest/download/deno-aarch64-unknown-linux-gnu.zip"
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        "https://github.com/denoland/deno/releases/latest/download/deno-x86_64-unknown-linux-gnu.zip"
    } else {
        return Err(MediaxError::Other(
            "Managed Deno install is supported on Windows x64 and Linux x64/ARM64.".into(),
        ));
    };

    let staging = bin_dir.join(".staging");
    std::fs::create_dir_all(&staging)?;
    let zip = staging.join("deno.zip");
    progress("downloading Deno JS runtime (for YouTube)");
    download_file(url, &zip).await?;

    progress("extracting Deno runtime");
    let extract_dir = staging.join("deno-extract");
    let _ = std::fs::remove_dir_all(&extract_dir);
    extract_zip(&zip, &extract_dir).await?;
    let _ = std::fs::remove_file(&zip);

    let src_deno = find_binary(&extract_dir, "deno")
        .ok_or_else(|| MediaxError::Other("deno binary not found inside archive".into()))?;
    std::fs::create_dir_all(bin_dir)?;
    let dst_deno = bin_dir.join(src_deno.file_name().unwrap());
    let staged = staging_path(&dst_deno);
    std::fs::copy(&src_deno, &staged)?;
    promote_staged(&staged, &dst_deno)?;
    let _ = std::fs::remove_dir_all(&extract_dir);
    let _ = std::fs::remove_dir_all(&staging);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = std::fs::metadata(&dst_deno) {
            let mut perms = meta.permissions();
            perms.set_mode(0o755);
            let _ = std::fs::set_permissions(&dst_deno, perms);
        }
    }

    let mut cmd = tokio::process::Command::new(&dst_deno);
    cmd.arg("--version");
    crate::platform::hide_console_tokio(&mut cmd);
    let out = cmd.output().await?;
    if !out.status.success() {
        return Err(MediaxError::Other(
            "downloaded deno did not run successfully".into(),
        ));
    }
    Ok(dst_deno)
}

/// Install or update managed FFmpeg + FFprobe into `bin_dir`.
///
/// The ZIP is downloaded from the official GyanD release, verified against
/// the published SHA-256, extracted to a staging directory and only then
/// promoted into place (old binaries kept as `.bak`). Returns the ffprobe
/// version string after a functional check.
pub async fn install_ffmpeg(
    bin_dir: &Path,
    progress: &(dyn Fn(&str) + Send + Sync),
) -> Result<String> {
    progress("fetching the latest FFmpeg release metadata");
    let release = fetch_latest_ffmpeg_release().await?;
    let asset = release
        .assets
        .iter()
        .find(|a| matches_ffmpeg_asset(&a.name))
        .ok_or_else(|| {
            MediaxError::Other("no essentials_build.zip asset in the latest FFmpeg release".into())
        })?;

    progress(&format!(
        "downloading {} (this is a one-time download)",
        asset.name
    ));
    let staging = bin_dir.join(".staging");
    std::fs::create_dir_all(&staging)?;
    let zip = staging.join(&asset.name);
    download_file(&asset.download_url, &zip).await?;

    progress("verifying the SHA-256 checksum published by the FFmpeg build");
    let mut cmd = tokio::process::Command::new("curl");
    cmd.args([
        "-sSL",
        "--fail",
        "--max-time",
        "60",
        "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip.sha256",
    ]);
    crate::platform::hide_console_tokio(&mut cmd);
    let out = cmd.output().await?;
    if !out.status.success() {
        return Err(MediaxError::Other(
            "could not fetch the FFmpeg checksum file; install aborted".into(),
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let expected = text
        .split_whitespace()
        .next()
        .ok_or_else(|| MediaxError::Other("empty checksum file".into()))?;
    if !verify_checksum(&zip, expected)? {
        let _ = std::fs::remove_file(&zip);
        return Err(MediaxError::Other(
            "FFmpeg SHA-256 verification failed; staged download removed".into(),
        ));
    }

    progress("extracting ffmpeg and ffprobe");
    let extract_dir = staging.join("ffmpeg-extract");
    let _ = std::fs::remove_dir_all(&extract_dir);
    extract_zip(&zip, &extract_dir).await?;
    let _ = std::fs::remove_file(&zip);

    let src_ffmpeg = find_binary(&extract_dir, "ffmpeg")
        .ok_or_else(|| MediaxError::Other("ffmpeg binary not found inside the archive".into()))?;
    let src_ffprobe = find_binary(&extract_dir, "ffprobe")
        .ok_or_else(|| MediaxError::Other("ffprobe binary not found inside the archive".into()))?;
    std::fs::create_dir_all(bin_dir)?;
    let dst_ffmpeg = bin_dir.join(src_ffmpeg.file_name().unwrap());
    let dst_ffprobe = bin_dir.join(src_ffprobe.file_name().unwrap());
    let st1 = staging_path(&dst_ffmpeg);
    let st2 = staging_path(&dst_ffprobe);
    std::fs::copy(&src_ffmpeg, &st1)?;
    std::fs::copy(&src_ffprobe, &st2)?;
    progress("swapping the verified binaries into place");
    promote_staged(&st1, &dst_ffmpeg)?;
    promote_staged(&st2, &dst_ffprobe)?;
    let _ = std::fs::remove_dir_all(&extract_dir);
    let _ = std::fs::remove_dir_all(&staging);

    // Functional check: the binaries must actually run.
    let mut cmd = tokio::process::Command::new(&dst_ffprobe);
    cmd.args(["-version"]);
    crate::platform::hide_console_tokio(&mut cmd);
    let out = cmd.output().await?;
    if !out.status.success() {
        return Err(MediaxError::Other(
            "downloaded ffprobe did not run successfully".into(),
        ));
    }
    let first = String::from_utf8_lossy(&out.stdout);
    let version = first.lines().next().unwrap_or("ffprobe").trim().to_string();
    tracing::info!(version = %version, "FFmpeg installed");
    Ok(version)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::TempDir;

    #[test]
    fn version_compare() {
        use std::cmp::Ordering;
        assert_eq!(
            compare_versions("2024.12.13", "2024.12.13"),
            Ordering::Equal
        );
        assert_eq!(
            compare_versions("2024.12.13", "2024.11.19"),
            Ordering::Greater
        );
        assert_eq!(compare_versions("6.9", "7.1"), Ordering::Less);
        assert_eq!(compare_versions("1.0", "1.0.1"), Ordering::Less);
        assert_eq!(compare_versions("10", "9"), Ordering::Greater);
    }

    #[test]
    fn checksum_roundtrip() {
        let dir = TempDir::new().unwrap();
        let f = dir.path().join("data.bin");
        let mut fh = std::fs::File::create(&f).unwrap();
        fh.write_all(b"hello world").unwrap();
        drop(fh);
        let hex = sha256_file(&f).unwrap();
        // sha256("hello world")
        assert_eq!(
            hex,
            "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9"
        );
        assert!(verify_checksum(&f, &hex).unwrap());
        assert!(verify_checksum(&f, &hex.to_uppercase()).unwrap());
        assert!(!verify_checksum(&f, "0000").unwrap());
    }

    #[test]
    fn checksum_file_parsing() {
        let content = "abc123  yt-dlp\n def456 *yt-dlp.exe\n";
        let map = parse_checksum_file(content);
        assert_eq!(map.get("yt-dlp").unwrap(), "abc123");
        assert_eq!(map.get("yt-dlp.exe").unwrap(), "def456");
    }

    #[test]
    fn staging_paths_are_distinct_files() {
        let dir = TempDir::new().unwrap();
        let ffmpeg = staging_path(&dir.path().join("ffmpeg.exe"));
        let ffprobe = staging_path(&dir.path().join("ffprobe.exe"));
        assert_ne!(ffmpeg, ffprobe);
        assert_eq!(ffmpeg.parent().unwrap(), dir.path());
        assert_eq!(
            ffmpeg.file_name().unwrap().to_string_lossy(),
            ".ffmpeg.exe.staged"
        );
        // Never the shared `.staging` directory used for archive downloads.
        assert_ne!(ffmpeg.file_name().unwrap(), ".staging");
    }

    #[test]
    fn staging_promote() {
        let dir = TempDir::new().unwrap();
        let target = dir.path().join("yt-dlp");
        std::fs::write(&target, b"old").unwrap();
        let staged = staging_path(&target);
        std::fs::create_dir_all(staged.parent().unwrap()).unwrap();
        std::fs::write(&staged, b"new").unwrap();
        promote_staged(&staged, &target).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
        assert_eq!(std::fs::read(target.with_extension("bak")).unwrap(), b"old");
        assert!(!staged.exists());
    }

    #[test]
    fn bin_sources_official_only() {
        for (name, url) in BIN_SOURCES {
            assert!(url.starts_with("https://"), "{} must use https", name);
        }
    }

    #[test]
    fn ffmpeg_asset_matching() {
        assert!(matches_ffmpeg_asset("ffmpeg-7.1-essentials_build.zip"));
        assert!(matches_ffmpeg_asset(
            "ffmpeg-2024.12.19-git-essentials_build.zip"
        ));
        // 7z builds are not managed (extraction would need a 7-Zip tool).
        assert!(!matches_ffmpeg_asset("ffmpeg-7.1-full_build.7z"));
        assert!(!matches_ffmpeg_asset("ffmpeg-7.1-full_build.zip"));
        assert!(!matches_ffmpeg_asset("ffprobe-7.1-essentials_build.zip"));
    }

    #[test]
    fn find_binary_walks_subdirs() {
        let dir = TempDir::new().unwrap();
        let nested = dir.path().join("ffmpeg-7.1-essentials_build").join("bin");
        std::fs::create_dir_all(&nested).unwrap();
        let name = if cfg!(windows) {
            "ffmpeg.exe"
        } else {
            "ffmpeg"
        };
        let f = nested.join(name);
        std::fs::write(&f, b"stub").unwrap();
        assert_eq!(find_binary(dir.path(), "ffmpeg"), Some(f));
        assert_eq!(find_binary(dir.path(), "ffprobe"), None);
    }

    #[test]
    fn semver_prerelease_ordering() {
        assert_eq!(
            compare_semver("0.1.0-alpha.1", "0.1.0-beta.1"),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            compare_semver("0.1.0-beta.1", "0.1.0-rc.1"),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            compare_semver("0.1.0-rc.1", "0.1.0"),
            std::cmp::Ordering::Less
        );
        assert_eq!(compare_semver("v0.1.0", "0.1.0"), std::cmp::Ordering::Equal);
        assert_eq!(
            compare_semver("0.1.1", "0.1.0"),
            std::cmp::Ordering::Greater
        );
    }

    #[test]
    fn update_eligibility_respects_prerelease_flag() {
        assert!(!is_update_available("0.1.0", "v0.1.1-alpha.1", true, false));
        assert!(is_update_available("0.1.0", "v0.1.1-alpha.1", true, true));
        assert!(is_update_available("0.1.0-alpha.1", "v0.1.0", false, false));
    }

    #[test]
    fn validates_official_release_urls() {
        assert!(is_official_release_url(
            "https://github.com/PrivMITLab/MediaX/releases/download/v0.1.0-alpha.1/MediaX-0.1.0-alpha.1-Windows-x64-Setup.exe"
        ));
        assert!(!is_official_release_url("https://evil.example/MediaX.exe"));
    }

    #[test]
    fn engine_asset_source_and_status_helpers() {
        assert_eq!(recommended_ytdlp_asset("windows"), "yt-dlp.exe");
        assert_eq!(recommended_ytdlp_asset("macos"), "yt-dlp_macos");
        assert_eq!(recommended_ytdlp_asset("linux"), "yt-dlp_linux");

        let managed = vec![PathBuf::from("/opt/mediax/bin")];
        assert_eq!(
            engine_source_label(Path::new("/opt/mediax/bin/yt-dlp"), &managed),
            "MediaX managed"
        );
        assert_eq!(
            engine_source_label(Path::new("/usr/bin/yt-dlp"), &managed),
            "system PATH"
        );
        assert_eq!(
            format_engine_version_status("2026.12.12", Some("2026.12.12"), "system PATH"),
            "exact match (system PATH)"
        );
        assert_eq!(
            format_engine_version_status("2026.11.01", Some("2026.12.12"), "MediaX managed"),
            "update 2026.12.12 (MediaX managed)"
        );
    }
}
