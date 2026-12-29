//! URL validation and metadata pre-processing.

use crate::error::{MediaxError, Result};
use crate::models::VideoInfo;

/// Validate a media URL before handing it to yt-dlp.
///
/// Rules:
/// - must be http or https (yt-dlp supports other schemes, but we only
///   expose web sources in the GUI)
/// - must contain no control characters or whitespace
/// - must be at most 2048 characters
pub fn validate_url(url: &str) -> Result<()> {
    let url = url.trim();
    if url.is_empty() {
        return Err(MediaxError::InvalidUrl("URL is empty".into()));
    }
    if url.len() > 2048 {
        return Err(MediaxError::InvalidUrl(
            "URL exceeds 2048 characters".into(),
        ));
    }
    if url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(MediaxError::InvalidUrl(
            "URL contains whitespace or control characters".into(),
        ));
    }
    let lower = url.to_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return Err(MediaxError::InvalidUrl(
            "URL must start with http:// or https://".into(),
        ));
    }
    // Reject obvious shell metacharacters (never '&', which is required in
    // query strings like YouTube playlists `?list=...&playnext=1&si=...`).
    if url.contains('`') || url.contains(';') || url.contains('|') || url.contains('$') {
        return Err(MediaxError::InvalidUrl(
            "URL contains characters that are not allowed".into(),
        ));
    }
    Ok(())
}

/// Fast pre-flight check for URLs that `yt-dlp` cannot download (e.g. `.git`
/// clone URLs), so the UI returns an instant clear hint instead of hanging
/// while `yt-dlp` falls back to its generic extractor.
pub fn unsupported_url_hint(url: &str) -> Option<&'static str> {
    let lower = url.trim().to_ascii_lowercase();
    let path_only = lower
        .split_once('?')
        .map(|(p, _)| p)
        .unwrap_or(&lower)
        .split_once('#')
        .map(|(p, _)| p)
        .unwrap_or(&lower);
    if path_only.ends_with(".git") {
        return Some(
            "Git repository URL (.git) detected — MediaX downloads videos, audio, images, and direct files (like GitHub Release .zip/.exe), not git clone URLs.",
        );
    }
    None
}

/// Heuristic: does this URL likely point at a playlist?
/// yt-dlp itself decides, but this drives the "Playlist Manager" workflow.
pub fn looks_like_playlist(url: &str) -> bool {
    let u = url.to_lowercase();
    u.contains("list=") // youtube
        || u.contains("/playlist") // youtube / soundcloud
        || u.contains("playlist?") // vimeo
        || u.contains("&list=")
        || u.contains("album")
        || u.contains("/sets/")
}

/// Attach computed labels to parsed metadata so the UI has everything.
pub fn enrich(info: &mut VideoInfo) {
    if info.webpage_url.is_none() {
        info.webpage_url = Some(info.id.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_urls() {
        assert!(validate_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ").is_ok());
        assert!(validate_url(
            "https://youtube.com/playlist?list=RDV1oczq_8L0E&playnext=1&si=r9KlpnXWe8ZB9Yn3"
        )
        .is_ok());
        assert!(validate_url(
            "https://www.instagram.com/p/Dg9uedpI5xG/?img_index=4&cnvx=MWhzenk4dWwyODI2cA=="
        )
        .is_ok());
        assert!(validate_url("https://www.facebook.com/watch/?v=1234567890&ref=sharing").is_ok());
        assert!(validate_url("http://example.com/a/b?x=1").is_ok());
        assert!(validate_url("  https://example.com  ").is_ok());
    }

    #[test]
    fn rejects_invalid_urls() {
        assert!(validate_url("").is_err());
        assert!(validate_url("ftp://example.com/x").is_err());
        assert!(validate_url("https://exa mple.com/x").is_err());
        assert!(validate_url("https://example.com/x\nrm -rf /").is_err());
        assert!(validate_url("https://example.com/$(cmd)").is_err());
        assert!(validate_url("not a url").is_err());
    }

    #[test]
    fn playlist_detection() {
        assert!(looks_like_playlist(
            "https://www.youtube.com/playlist?list=PL123"
        ));
        assert!(looks_like_playlist(
            "https://www.youtube.com/watch?v=1&list=PL123"
        ));
        assert!(!looks_like_playlist("https://www.youtube.com/watch?v=1"));
    }

    #[test]
    fn flags_git_repository_urls_fast() {
        assert!(unsupported_url_hint("https://github.com/user/repo.git").is_some());
        assert!(unsupported_url_hint("https://github.com/user/repo.git?ref=main").is_some());
        assert!(unsupported_url_hint(
            "https://github.com/user/repo/releases/download/v1/app.zip"
        )
        .is_none());
        assert!(unsupported_url_hint("https://youtu.be/abc123").is_none());
    }
}
