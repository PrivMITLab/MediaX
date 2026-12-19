//! Application settings model, persisted in SQLite.

use serde::{Deserialize, Serialize};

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
    }
}
