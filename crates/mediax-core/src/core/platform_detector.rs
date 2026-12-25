//! Platform detection, URL classification, and real `yt-dlp --list-extractors` parsing.

/// Known high-level media platforms detected from a URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    YouTube,
    Instagram,
    Facebook,
    Pinterest,
    TikTok,
    TwitterX,
    Reddit,
    Vimeo,
    Dailymotion,
    Twitch,
    SoundCloud,
    DirectImage,
    Other,
}

impl Platform {
    pub fn label(self) -> &'static str {
        match self {
            Platform::YouTube => "YouTube",
            Platform::Instagram => "Instagram",
            Platform::Facebook => "Facebook",
            Platform::Pinterest => "Pinterest",
            Platform::TikTok => "TikTok",
            Platform::TwitterX => "X / Twitter",
            Platform::Reddit => "Reddit",
            Platform::Vimeo => "Vimeo",
            Platform::Dailymotion => "Dailymotion",
            Platform::Twitch => "Twitch",
            Platform::SoundCloud => "SoundCloud",
            Platform::DirectImage => "Direct Image",
            Platform::Other => "Other / Generic",
        }
    }

    pub fn folder_name(self) -> &'static str {
        match self {
            Platform::YouTube => "YouTube",
            Platform::Instagram => "Instagram",
            Platform::Facebook => "Facebook",
            Platform::Pinterest => "Pinterest",
            Platform::TikTok => "TikTok",
            Platform::TwitterX => "X",
            Platform::Reddit => "Reddit",
            Platform::Vimeo => "Vimeo",
            Platform::Dailymotion => "Dailymotion",
            Platform::Twitch => "Twitch",
            Platform::SoundCloud => "SoundCloud",
            Platform::DirectImage => "Direct",
            Platform::Other => "Other",
        }
    }

    pub fn support_note(self) -> &'static str {
        match self {
            Platform::YouTube => "Supported (videos, Shorts, playlists, live)",
            Platform::Instagram => "Public Reels & video posts; photo-only/private limited",
            Platform::Facebook => "Public videos, Reels & Watch; private restricted",
            Platform::Pinterest => "Public video pins & thumbnails via yt-dlp",
            Platform::TikTok => "Supported (public videos)",
            Platform::TwitterX => "Supported (public video posts)",
            Platform::Reddit => "Supported (public videos)",
            Platform::Vimeo => "Supported (public videos)",
            Platform::Dailymotion => "Supported (public videos)",
            Platform::Twitch => "Supported (VODs & live streams)",
            Platform::SoundCloud => "Supported (public tracks & sets)",
            Platform::DirectImage => "Use Image Downloader (magic-byte verified)",
            Platform::Other => "Checked by installed yt-dlp extractors",
        }
    }
}

/// Rough content classification from URL shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UrlContentKind {
    Video,
    Playlist,
    ReelOrShort,
    Image,
    LiveStream,
    Unknown,
}

impl UrlContentKind {
    pub fn label(self) -> &'static str {
        match self {
            UrlContentKind::Video => "video",
            UrlContentKind::Playlist => "playlist",
            UrlContentKind::ReelOrShort => "reel / short",
            UrlContentKind::Image => "image",
            UrlContentKind::LiveStream => "live stream",
            UrlContentKind::Unknown => "media",
        }
    }
}

/// One extractor name returned by `yt-dlp --list-extractors`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractorEntry {
    pub name: String,
    pub note: String,
}

/// True when a URL path ends with a direct image extension.
pub fn looks_like_direct_image(url: &str) -> bool {
    let base = url.split(['?', '#']).next().unwrap_or(url).to_lowercase();
    [".jpg", ".jpeg", ".png", ".webp", ".gif", ".avif"]
        .iter()
        .any(|ext| base.ends_with(ext))
}

/// True when a URL points directly to a downloadable binary/archive/document
/// file (e.g. GitHub Release `.zip`, `.exe`, `.apk`, `.tar.gz`, `.pdf`).
pub fn looks_like_direct_file(url: &str) -> bool {
    let base = url.split(['?', '#']).next().unwrap_or(url).to_lowercase();
    [
        ".zip",
        ".7z",
        ".rar",
        ".tar.gz",
        ".tgz",
        ".tar.xz",
        ".gz",
        ".bz2",
        ".exe",
        ".msi",
        ".apk",
        ".dmg",
        ".deb",
        ".rpm",
        ".appimage",
        ".iso",
        ".pdf",
        ".doc",
        ".docx",
        ".xlsx",
        ".pptx",
    ]
    .iter()
    .any(|ext| base.ends_with(ext))
}

/// Extract a clean filename from a direct file URL.
pub fn filename_from_url(url: &str) -> String {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let raw = path.rsplit('/').next().unwrap_or("download.bin").trim();
    if raw.is_empty() {
        "download.bin".to_string()
    } else {
        crate::storage::filesystem::sanitize_filename(raw)
    }
}

/// Detect platform from a URL string.
pub fn detect_platform(url: &str) -> Platform {
    let u = url.trim().to_lowercase();
    if looks_like_direct_image(&u) {
        return Platform::DirectImage;
    }
    if u.contains("youtube.com") || u.contains("youtu.be") {
        Platform::YouTube
    } else if u.contains("instagram.com") {
        Platform::Instagram
    } else if u.contains("facebook.com") || u.contains("fb.watch") {
        Platform::Facebook
    } else if u.contains("pinterest.") || u.contains("pin.it") {
        Platform::Pinterest
    } else if u.contains("tiktok.com") {
        Platform::TikTok
    } else if u.contains("twitter.com") || u.contains("x.com") {
        Platform::TwitterX
    } else if u.contains("reddit.com") || u.contains("redd.it") {
        Platform::Reddit
    } else if u.contains("vimeo.com") {
        Platform::Vimeo
    } else if u.contains("dailymotion.com") || u.contains("dai.ly") {
        Platform::Dailymotion
    } else if u.contains("twitch.tv") {
        Platform::Twitch
    } else if u.contains("soundcloud.com") {
        Platform::SoundCloud
    } else {
        Platform::Other
    }
}

/// Normalize a yt-dlp extractor key or URL into a clean, safe folder name.
/// Works automatically across all 1,000+ yt-dlp supported sites.
pub fn platform_folder_name(url: &str, extractor: Option<&str>) -> String {
    if let Some(ext) = extractor {
        let base = ext
            .trim()
            .split(':')
            .next()
            .unwrap_or("")
            .trim()
            .to_lowercase();
        if !base.is_empty() && base != "generic" {
            let mapped = match base.as_str() {
                "youtube" | "youtubetab" | "youtubeplaylist" | "youtubeshorts" | "youtubelive" => {
                    "YouTube"
                }
                "instagram" | "instagramstory" | "instagramuser" => "Instagram",
                "facebook" | "facebookreel" => "Facebook",
                "pinterest" | "pinterestcollection" => "Pinterest",
                "tiktok" | "tiktokuser" => "TikTok",
                "twitter" | "x" => "X",
                "reddit" | "redditr" => "Reddit",
                "vimeo" => "Vimeo",
                "dailymotion" => "Dailymotion",
                "twitch" => "Twitch",
                "soundcloud" => "SoundCloud",
                "bilibili" => "Bilibili",
                _ => {
                    let mut chars = base.chars();
                    let titled = match chars.next() {
                        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                        None => "Other".to_string(),
                    };
                    return crate::storage::filesystem::sanitize_filename(&titled);
                }
            };
            return mapped.to_string();
        }
    }

    let p = detect_platform(url);
    if p != Platform::Other {
        return p.folder_name().to_string();
    }

    // Fallback to clean host name for unknown URLs (e.g. `example.com` -> `example`).
    if let Some(rest) = url
        .trim()
        .strip_prefix("https://")
        .or_else(|| url.trim().strip_prefix("http://"))
    {
        let host = rest.split('/').next().unwrap_or("");
        let host = host.strip_prefix("www.").unwrap_or(host);
        let name = host.split('.').next().unwrap_or("").trim();
        if !name.is_empty() {
            let mut chars = name.chars();
            if let Some(first) = chars.next() {
                let titled = first.to_uppercase().collect::<String>() + chars.as_str();
                return crate::storage::filesystem::sanitize_filename(&titled);
            }
        }
    }
    "Other".to_string()
}

/// Classify expected content type from a URL.
pub fn classify_url(url: &str) -> UrlContentKind {
    let u = url.trim().to_lowercase();
    if looks_like_direct_image(&u) || u.contains("img_index=") {
        return UrlContentKind::Image;
    }
    if u.contains("list=") || u.contains("/playlist") || u.contains("/sets/") {
        return UrlContentKind::Playlist;
    }
    if u.contains("/reel/") || u.contains("/reels/") || u.contains("/shorts/") {
        return UrlContentKind::ReelOrShort;
    }
    if u.contains("/live") || u.contains("twitch.tv/") && !u.contains("/videos/") {
        return UrlContentKind::LiveStream;
    }
    if u.starts_with("http://") || u.starts_with("https://") {
        UrlContentKind::Video
    } else {
        UrlContentKind::Unknown
    }
}

/// Parse `yt-dlp --list-extractors` stdout into clean, sorted entries.
pub fn parse_extractor_list(output: &str) -> Vec<ExtractorEntry> {
    let mut entries = Vec::new();
    for line in output.lines() {
        let name = line.trim();
        if name.is_empty() || name.starts_with("WARNING:") || name.starts_with("ERROR:") {
            continue;
        }
        let lower = name.to_lowercase();
        let note = if lower.contains("currently broken") {
            "currently broken".to_string()
        } else if lower.contains("search") {
            "search".to_string()
        } else if lower.contains("live") {
            "live".to_string()
        } else {
            "extractor".to_string()
        };
        let clean_name = name.replace("(CURRENTLY BROKEN)", "").trim().to_string();
        if !clean_name.is_empty() {
            entries.push(ExtractorEntry {
                name: clean_name,
                note,
            });
        }
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_major_platforms() {
        assert_eq!(
            detect_platform("https://youtu.be/V1oczq_8L0E"),
            Platform::YouTube
        );
        assert_eq!(
            detect_platform("https://www.instagram.com/reel/abc123/"),
            Platform::Instagram
        );
        assert_eq!(
            detect_platform("https://www.facebook.com/watch/?v=123&ref=sharing"),
            Platform::Facebook
        );
        assert_eq!(
            detect_platform("https://www.tiktok.com/@u/video/1"),
            Platform::TikTok
        );
        assert_eq!(
            detect_platform("https://x.com/user/status/1"),
            Platform::TwitterX
        );
        assert_eq!(
            detect_platform("https://example.com/photo.webp?w=800"),
            Platform::DirectImage
        );
    }

    #[test]
    fn classifies_content_kinds() {
        assert_eq!(
            classify_url("https://youtube.com/playlist?list=RD1&playnext=1"),
            UrlContentKind::Playlist
        );
        assert_eq!(
            classify_url("https://www.instagram.com/reel/abc/"),
            UrlContentKind::ReelOrShort
        );
        assert_eq!(
            classify_url("https://www.instagram.com/p/abc/?img_index=4"),
            UrlContentKind::Image
        );
        assert_eq!(
            classify_url("https://cdn.example.com/pic.png"),
            UrlContentKind::Image
        );
    }

    #[test]
    fn detects_direct_file_urls() {
        assert!(looks_like_direct_file(
            "https://github.com/pencil2d/pencil/releases/download/v0.7.2/pencil2d-win64-v0.7.2.zip"
        ));
        assert!(looks_like_direct_file("https://example.com/app.exe?v=1"));
        assert!(looks_like_direct_file("https://example.com/file.tar.gz"));
        assert!(!looks_like_direct_file("https://youtu.be/abc123"));
        assert_eq!(
            filename_from_url(
                "https://github.com/pencil2d/pencil/releases/download/v0.7.2/pencil2d-win64-v0.7.2.zip"
            ),
            "pencil2d-win64-v0.7.2.zip"
        );
    }

    #[test]
    fn parses_ytdlp_extractors() {
        let sample = "youtube\ninstagram\nfoo (CURRENTLY BROKEN)\n\nWARNING: ignore\n";
        let list = parse_extractor_list(sample);
        assert_eq!(list.len(), 3);
        assert_eq!(list[0].name, "youtube");
        assert_eq!(list[1].name, "instagram");
        assert_eq!(list[2].name, "foo");
    }
}
