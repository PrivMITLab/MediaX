//! Live stream status detection and safe recording CLI argument construction.

/// Live broadcast status reported by `yt-dlp` metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveStatus {
    Live,
    Upcoming,
    Offline,
    Unknown,
}

impl LiveStatus {
    pub fn label(self) -> &'static str {
        match self {
            LiveStatus::Live => "Live",
            LiveStatus::Upcoming => "Upcoming",
            LiveStatus::Offline => "Offline / VOD",
            LiveStatus::Unknown => "Unknown",
        }
    }
}

/// Classify live status from `yt-dlp` JSON `is_live` and `live_status` fields.
pub fn classify_live_status(is_live: Option<bool>, live_status: Option<&str>) -> LiveStatus {
    if is_live == Some(true) {
        return LiveStatus::Live;
    }
    match live_status.map(|s| s.trim().to_lowercase()).as_deref() {
        Some("is_live") => LiveStatus::Live,
        Some("is_upcoming") => LiveStatus::Upcoming,
        Some("was_live") | Some("not_live") | Some("post_live") => LiveStatus::Offline,
        _ if is_live == Some(false) => LiveStatus::Offline,
        _ => LiveStatus::Unknown,
    }
}

/// Build safe `yt-dlp` argument array for recording a live stream.
/// Uses MPEG-TS for HLS recovery on network interruption and never fabricates ETA.
pub fn live_record_args(
    url: &str,
    output_template: &str,
    audio_only: bool,
    max_height: Option<u32>,
    container: &str,
) -> Vec<String> {
    let mut args = vec![
        "--no-playlist".to_string(),
        "--newline".to_string(),
        "--hls-use-mpegts".to_string(),
        "--retries".to_string(),
        "infinite".to_string(),
        "--fragment-retries".to_string(),
        "infinite".to_string(),
    ];
    if audio_only {
        args.push("-f".to_string());
        args.push("bestaudio/best".to_string());
        args.push("-x".to_string());
    } else {
        let fmt = match max_height {
            Some(h) => format!("best[height<={h}]/best"),
            None => "best".to_string(),
        };
        args.push("-f".to_string());
        args.push(fmt);
        let ext = match container.trim().to_lowercase().as_str() {
            "mkv" => "mkv",
            "ts" => "ts",
            _ => "mp4",
        };
        args.push("--merge-output-format".to_string());
        args.push(ext.to_string());
    }
    args.push("-o".to_string());
    args.push(output_template.to_string());
    args.push(url.to_string());
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_live_statuses() {
        assert_eq!(classify_live_status(Some(true), None), LiveStatus::Live);
        assert_eq!(
            classify_live_status(Some(false), Some("is_upcoming")),
            LiveStatus::Upcoming
        );
        assert_eq!(
            classify_live_status(Some(false), Some("was_live")),
            LiveStatus::Offline
        );
        assert_eq!(classify_live_status(None, None), LiveStatus::Unknown);
    }

    #[test]
    fn builds_safe_live_record_args() {
        let args = live_record_args(
            "https://www.youtube.com/watch?v=live123",
            "out/%(title)s.%(ext)s",
            false,
            Some(720),
            "mkv",
        );
        assert!(args.contains(&"--hls-use-mpegts".to_string()));
        assert!(args.contains(&"--no-playlist".to_string()));
        assert!(args.contains(&"best[height<=720]/best".to_string()));
        assert!(args.contains(&"mkv".to_string()));
    }
}
