//! Application settings model, persisted in SQLite.

use serde::{Deserialize, Serialize};

fn default_true() -> bool {
    true
}

fn default_http_connections() -> u32 {
    8
}

/// User-configurable application settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    /// Directory where finished downloads are stored.
    pub download_dir: String,
    /// Temporary directory for in-progress files (`.part` etc.).
    pub temp_dir: String,
    /// Maximum simultaneous active downloads.
    pub max_concurrent: u32,
    /// yt-dlp fragment concurrency.
    pub fragment_concurrency: u32,
    /// Automatic retry count for failed downloads.
    pub auto_retries: u32,
    /// Rate limit string (e.g. `5M`), empty = unlimited.
    pub rate_limit: String,
    /// Scheduling: start downloads after this local `HH:MM` time; empty = immediate.
    pub schedule_time: String,
    /// Keep a download archive file so re-downloads are skipped.
    pub use_download_archive: bool,
    /// Dark theme when true, light theme when false.
    pub dark_theme: bool,
    /// Delete incomplete temporary files at startup.
    pub cleanup_temp: bool,
    /// Desktop notifications when downloads finish.
    pub notifications: bool,
    /// yt-dlp output template.
    pub output_template: String,
    /// Preferred subtitle languages, comma separated (`en,hi`).
    pub subtitle_languages: String,
    /// Write subtitles as SRT when possible.
    pub prefer_srt: bool,
    /// Organize downloads into per-site folders (YouTube/, Instagram/, Pinterest/, ...).
    #[serde(default = "default_true")]
    pub organize_by_platform: bool,
    /// Organize downloads into media-type subfolders (Video/, Audio/, Images/, Thumbnails/, ...).
    #[serde(default = "default_true")]
    pub organize_by_type: bool,
    /// Create a subfolder named after each playlist inside `Playlists/`.
    #[serde(default = "default_true")]
    pub organize_by_playlist: bool,
    /// Optional subfolder named after the channel/uploader.
    #[serde(default)]
    pub organize_by_channel: bool,
    /// Optional `YYYY-MM/` subfolder by download month.
    #[serde(default)]
    pub organize_by_date: bool,
    /// Disable shimmer/transition animations for low-resource or accessibility mode.
    #[serde(default)]
    pub reduced_motion: bool,
    /// Parallel byte-range connections for direct HTTP/HTTPS downloads (1..=16).
    #[serde(default = "default_http_connections")]
    pub http_connections: u32,
    /// Use `aria2c` as yt-dlp external multi-connection downloader when installed.
    #[serde(default = "default_true")]
    pub use_aria2: bool,
    /// Hide the main window to the system tray when closing while downloads are active.
    #[serde(default)]
    pub minimize_to_tray: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            download_dir: String::new(), // resolved at runtime per platform
            temp_dir: String::new(),
            max_concurrent: 3,
            fragment_concurrency: 4,
            auto_retries: 3,
            rate_limit: String::new(),
            schedule_time: String::new(),
            use_download_archive: false,
            dark_theme: true,
            cleanup_temp: true,
            notifications: true,
            output_template: "%(title)s [%(id)s].%(ext)s".to_string(),
            subtitle_languages: "en".to_string(),
            prefer_srt: true,
            organize_by_platform: true,
            organize_by_type: true,
            organize_by_playlist: true,
            organize_by_channel: false,
            organize_by_date: false,
            reduced_motion: false,
            http_connections: default_http_connections(),
            use_aria2: true,
            minimize_to_tray: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let s = AppSettings::default();
        let json = serde_json::to_string(&s).unwrap();
        let back: AppSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.max_concurrent, 3);
        assert!(back.dark_theme);
        assert!(back.organize_by_platform);
        assert!(back.organize_by_type);
        assert!(back.organize_by_playlist);
        assert!(!back.organize_by_channel);
        assert!(!back.organize_by_date);
        assert!(!back.minimize_to_tray);
    }

    #[test]
    fn legacy_settings_json_gets_defaults() {
        let old = r#"{
            "download_dir": "/dl",
            "temp_dir": "",
            "max_concurrent": 2,
            "fragment_concurrency": 4,
            "auto_retries": 3,
            "rate_limit": "",
            "schedule_time": "",
            "use_download_archive": false,
            "dark_theme": true,
            "cleanup_temp": true,
            "notifications": true,
            "output_template": "%(title)s.%(ext)s",
            "subtitle_languages": "en",
            "prefer_srt": true
        }"#;
        let back: AppSettings = serde_json::from_str(old).unwrap();
        assert_eq!(back.download_dir, "/dl");
        assert!(back.organize_by_platform);
        assert!(back.organize_by_type);
        assert!(back.organize_by_playlist);
        assert!(!back.organize_by_channel);
        assert!(!back.organize_by_date);
        assert!(!back.minimize_to_tray);
    }
}
