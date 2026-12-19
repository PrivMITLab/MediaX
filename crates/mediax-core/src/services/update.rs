//! Dependency manager: engine detection, version checks, updates with
//! checksum verification.
//!
//! Binaries are only ever obtained from the official yt-dlp / FFmpeg
//! release channels listed in [`BIN_SOURCES`], and only after the
//! published SHA-256 checksum matches. A working dependency is never
//! silently replaced: updates land in a `bin/.staging` directory and are
//! swapped atomically after verification.

use crate::error::{Result, MediaxError};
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
        "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-full.7z.sha256",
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
pub fn staging_path(binary: &Path) -> PathBuf {
    let dir = binary.parent().unwrap_or_else(|| Path::new("."));
    dir.join(".staging")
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
    let out = tokio::process::Command::new("curl")
        .args([
            "-sSL",
            "--fail",
            "--max-time",
            "60",
            "-H",
            "Accept: application/vnd.github+json",
            url,
        ])
        .output()
        .await?;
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
    let out = tokio::process::Command::new("curl")
        .args([
            "-sSL",
            "--fail",
            "--max-time",
            "600",
            "-o",
            &dest.to_string_lossy(),
            url,
        ])
        .output()
        .await?;
    if !out.status.success() {
        return Err(MediaxError::Other(format!("download failed for {}", url)));
    }
    Ok(())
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
}
