//! Direct image URL validation (SSRF protection), magic-byte detection, and safe filenames.

use crate::error::{MediaxError, Result};
use std::net::IpAddr;
use std::path::{Path, PathBuf};

/// Safety limit for direct image downloads (50 MiB).
pub const MAX_IMAGE_BYTES: u64 = 50 * 1024 * 1024;

/// Supported image formats detected by real file signatures (magic bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    Jpeg,
    Png,
    Webp,
    Gif,
    Avif,
}

impl ImageFormat {
    pub fn ext(self) -> &'static str {
        match self {
            ImageFormat::Jpeg => "jpg",
            ImageFormat::Png => "png",
            ImageFormat::Webp => "webp",
            ImageFormat::Gif => "gif",
            ImageFormat::Avif => "avif",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ImageFormat::Jpeg => "JPEG",
            ImageFormat::Png => "PNG",
            ImageFormat::Webp => "WebP",
            ImageFormat::Gif => "GIF",
            ImageFormat::Avif => "AVIF",
        }
    }
}

/// Detect real image format from leading file bytes (never trusts extension alone).
pub fn detect_image_format(bytes: &[u8]) -> Option<ImageFormat> {
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some(ImageFormat::Jpeg);
    }
    if bytes.len() >= 8 && &bytes[..8] == b"\x89PNG\r\n\x1a\n" {
        return Some(ImageFormat::Png);
    }
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some(ImageFormat::Webp);
    }
    if bytes.len() >= 6 && (&bytes[..6] == b"GIF87a" || &bytes[..6] == b"GIF89a") {
        return Some(ImageFormat::Gif);
    }
    if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
        let brand = &bytes[8..12];
        if brand == b"avif" || brand == b"avis" || brand == b"mif1" {
            return Some(ImageFormat::Avif);
        }
    }
    None
}

/// Return `true` for loopback, private, link-local, or unspecified IPs (SSRF guard).
fn is_blocked_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_multicast()
        }
        IpAddr::V6(v6) => {
            let s = v6.segments();
            v6.is_loopback()
                || v6.is_unspecified()
                || (s[0] & 0xfe00) == 0xfc00 // unique local (fc00::/7)
                || (s[0] & 0xffc0) == 0xfe80 // link-local (fe80::/10)
        }
    }
}

/// Validate a direct image URL (HTTP/HTTPS only + blocks localhost/private IPs).
pub fn validate_image_url(url: &str) -> Result<()> {
    let url = url.trim();
    crate::core::metadata::validate_url(url)?;
    let without_scheme = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .or_else(|| url.strip_prefix("HTTPS://"))
        .or_else(|| url.strip_prefix("HTTP://"))
        .ok_or_else(|| MediaxError::InvalidUrl("URL must start with http:// or https://".into()))?;
    let authority = without_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .trim();
    if authority.is_empty() {
        return Err(MediaxError::InvalidUrl("URL host is empty".into()));
    }
    // Strip optional userinfo and port.
    let host_port = authority.rsplit('@').next().unwrap_or(authority);
    let host = if host_port.starts_with('[') {
        host_port
            .trim_start_matches('[')
            .split(']')
            .next()
            .unwrap_or("")
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    let lower_host = host.to_lowercase();
    if lower_host == "localhost"
        || lower_host.ends_with(".localhost")
        || lower_host.ends_with(".local")
    {
        return Err(MediaxError::InvalidUrl(
            "Localhost/private image destinations are blocked".into(),
        ));
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        if is_blocked_ip(ip) {
            return Err(MediaxError::InvalidUrl(
                "Private or loopback IP addresses are blocked".into(),
            ));
        }
    }
    Ok(())
}

/// Sanitize a filename stem (removes traversal, separators, reserved chars).
pub fn sanitize_filename(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ' ') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.').to_string();
    if trimmed.is_empty() {
        "image".to_string()
    } else {
        trimmed.chars().take(80).collect()
    }
}

/// Produce a non-overwriting output path (`name.jpg`, `name-1.jpg`, ...).
pub fn unique_output_path(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let safe_stem = sanitize_filename(stem);
    let safe_ext = ext.trim_start_matches('.').to_lowercase();
    let candidate = dir.join(format!("{}.{}", safe_stem, safe_ext));
    if !candidate.exists() {
        return candidate;
    }
    for n in 1..=9999u32 {
        let next = dir.join(format!("{}-{}.{}", safe_stem, n, safe_ext));
        if !next.exists() {
            return next;
        }
    }
    dir.join(format!("{}-{}.{}", safe_stem, "copy", safe_ext))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_magic_bytes_and_rejects_html() {
        assert_eq!(
            detect_image_format(&[0xFF, 0xD8, 0xFF, 0xE0]),
            Some(ImageFormat::Jpeg)
        );
        assert_eq!(
            detect_image_format(b"\x89PNG\r\n\x1a\n\x00"),
            Some(ImageFormat::Png)
        );
        assert_eq!(
            detect_image_format(b"RIFF\x00\x00\x00\x00WEBP"),
            Some(ImageFormat::Webp)
        );
        assert_eq!(detect_image_format(b"GIF89a"), Some(ImageFormat::Gif));
        assert_eq!(
            detect_image_format(b"\x00\x00\x00\x1cftypavif"),
            Some(ImageFormat::Avif)
        );
        assert_eq!(detect_image_format(b"<!doctype html>"), None);
    }

    #[test]
    fn blocks_ssrf_destinations() {
        assert!(validate_image_url("http://localhost/a.png").is_err());
        assert!(validate_image_url("http://127.0.0.1:8080/a.png").is_err());
        assert!(validate_image_url("http://192.168.1.5/a.png").is_err());
        assert!(validate_image_url("http://10.0.0.1/a.png").is_err());
        assert!(validate_image_url("http://169.254.169.254/latest/meta-data").is_err());
        assert!(validate_image_url("http://[::1]/a.png").is_err());
        assert!(validate_image_url("https://example.com/photo.jpg?w=800&q=85").is_ok());
    }

    #[test]
    fn sanitizes_traversal_and_makes_unique_path() {
        assert!(!sanitize_filename("../../evil/pic").contains('/'));
        assert!(!sanitize_filename("../../evil/pic").contains(".."));
        let dir = tempfile::tempdir().unwrap();
        let first = unique_output_path(dir.path(), "cover", "png");
        std::fs::write(&first, b"x").unwrap();
        let second = unique_output_path(dir.path(), "cover", "png");
        assert_ne!(first, second);
        assert!(second.to_string_lossy().ends_with("cover-1.png"));
    }
}
