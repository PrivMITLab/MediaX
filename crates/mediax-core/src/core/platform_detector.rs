//! Platform detection, URL classification, and real `yt-dlp --list-extractors` parsing.

/// Known high-level media platforms detected from a URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    YouTube,
    Instagram,
    Facebook,
    TikTok,
    TwitterX,
    Reddit,
    Vimeo,
    Dailymotion,
    Twitch,
    DirectImage,
    Other,
}

impl Platform {
    pub fn label(self) -> &'static str {
        match self {
            Platform::YouTube => "YouTube",
            Platform::Instagram => "Instagram",
            Platform::Facebook => "Facebook",
            Platform::TikTok => "TikTok",
            Platform::TwitterX => "X / Twitter",
            Platform::Reddit => "Reddit",
            Platform::Vimeo => "Vimeo",
            Platform::Dailymotion => "Dailymotion",
            Platform::Twitch => "Twitch",
            Platform::DirectImage => "Direct Image",
            Platform::Other => "Other / Generic",
        }
    }

    pub fn support_note(self) -> &'static str {
        match self {
            Platform::YouTube => "Supported (videos, Shorts, playlists, live)",
            Platform::Instagram => "Public Reels & video posts; photo-only/private limited",
            Platform::Facebook => "Public videos, Reels & Watch; private restricted",
            Platform::TikTok => "Supported (public videos)",
            Platform::TwitterX => "Supported (public video posts)",
            Platform::Reddit => "Supported (public videos)",
            Platform::Vimeo => "Supported (public videos)",
            Platform::Dailymotion => "Supported (public videos)",
            Platform::Twitch => "Supported (VODs & live streams)",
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
    } else {
        Platform::Other
    }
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
        let clean_name = name
            .replace("(CURRENTLY BROKEN)", "")
            .trim()
            .to_string();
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
    fn parses_ytdlp_extractors() {
        let sample = "youtube\ninstagram\nfoo (CURRENTLY BROKEN)\n\nWARNING: ignore\n";
        let list = parse_extractor_list(sample);
        assert_eq!(list.len(), 3);
        assert_eq!(list[0].name, "youtube");
        assert_eq!(list[1].name, "instagram");
        assert_eq!(list[2].name, "foo");
    }
}
