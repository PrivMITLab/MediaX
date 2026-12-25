//! Download request / state / progress models.

use serde::{Deserialize, Serialize};

/// Audio container/codec choices for the Audio Studio.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AudioCodec {
    /// Keep the original audio stream without conversion.
    Original,
    Mp3,
    M4a,
    Aac,
    Wav,
    Flac,
}

impl AudioCodec {
    /// yt-dlp postprocessor `--embed-metadata`-compatible codec key.
    pub fn as_str(self) -> &'static str {
        match self {
            AudioCodec::Original => "best",
            AudioCodec::Mp3 => "mp3",
            AudioCodec::M4a => "m4a",
            AudioCodec::Aac => "aac",
            AudioCodec::Wav => "wav",
            AudioCodec::Flac => "flac",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AudioCodec::Original => "Original (no conversion)",
            AudioCodec::Mp3 => "MP3",
            AudioCodec::M4a => "M4A",
            AudioCodec::Aac => "AAC",
            AudioCodec::Wav => "WAV",
            AudioCodec::Flac => "FLAC",
        }
    }

    /// Whether conversion to this codec is lossy (shown in the Audio Studio).
    pub fn is_lossy(self) -> bool {
        matches!(self, AudioCodec::Mp3 | AudioCodec::M4a | AudioCodec::Aac)
    }
}

/// Whether a request downloads video or extracts audio.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum DownloadKind {
    Video,
    Audio,
}

/// A fully specified download job handed to the yt-dlp engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadRequest {
    pub url: String,
    pub kind: DownloadKind,
    /// Final yt-dlp format selector string (see `format_selector` module).
    pub format_selector: String,
    /// yt-dlp output template, e.g. `%(title)s [%(id)s].%(ext)s`.
    pub output_template: String,
    /// Set when `kind == Audio`.
    pub audio_codec: Option<AudioCodec>,
    /// Audio bitrate in kbit/s; `None` keeps the source bitrate.
    pub audio_bitrate: Option<u32>,
    /// Subtitle language codes to download (e.g. `["en", "hi"]`).
    pub subtitle_languages: Vec<String>,
    /// Also write automatic captions for requested languages.
    pub include_auto_subtitles: bool,
    /// Embed subtitles into the container (MP4/MKV only).
    pub embed_subtitles: bool,
    /// Embed thumbnail into the file.
    pub embed_thumbnail: bool,
    /// Write metadata tags into the file.
    pub embed_metadata: bool,
    /// Convert subtitles to this format (`srt` or `vtt`).
    pub subtitle_format: Option<String>,
    /// Rate limit string accepted by yt-dlp, e.g. `5M`.
    pub rate_limit: Option<String>,
    /// Concurrent fragment downloads (HLS/DASH).
    pub concurrent_fragments: Option<u32>,
    /// Retry count for network errors.
    pub retries: Option<u32>,
    /// Fragment retry count.
    pub fragment_retries: Option<u32>,
    /// Socket timeout in seconds.
    pub socket_timeout: Option<u64>,
    /// Extra raw arguments validated by the caller.
    pub extra_args: Vec<String>,
    /// yt-dlp `--playlist-items` argument (e.g. `1,3,5-8`). When set, the
    /// request targets a playlist instead of a single video.
    pub playlist_items: Option<String>,
    /// Display title used by the queue UI.
    pub display_title: String,
    /// Optional clip start timestamp (`HH:MM:SS` or seconds).
    #[serde(default)]
    pub clip_start: Option<String>,
    /// Optional clip end timestamp (`HH:MM:SS` or seconds).
    #[serde(default)]
    pub clip_end: Option<String>,
    /// Remove sponsor segments using yt-dlp SponsorBlock integration.
    #[serde(default)]
    pub sponsorblock_remove: bool,
    /// Split output into separate files by embedded chapters.
    #[serde(default)]
    pub split_chapters: bool,
}

impl Default for DownloadRequest {
    fn default() -> Self {
        Self {
            url: String::new(),
            kind: DownloadKind::Video,
            format_selector: String::new(),
            output_template: "%(title)s [%(id)s].%(ext)s".to_string(),
            audio_codec: None,
            audio_bitrate: None,
            subtitle_languages: Vec::new(),
            include_auto_subtitles: false,
            embed_subtitles: false,
            embed_thumbnail: false,
            embed_metadata: false,
            subtitle_format: None,
            playlist_items: None,
            rate_limit: None,
            concurrent_fragments: None,
            retries: None,
            fragment_retries: None,
            socket_timeout: None,
            extra_args: Vec::new(),
            display_title: String::new(),
            clip_start: None,
            clip_end: None,
            sponsorblock_remove: false,
            split_chapters: false,
        }
    }
}

/// Lifecycle state of one download.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum DownloadState {
    #[default]
    Queued,
    Extracting,
    Downloading,
    Processing,
    Completed,
    Failed,
    Paused,
    Cancelled,
}

impl DownloadState {
    pub fn label(self) -> &'static str {
        match self {
            DownloadState::Queued => "Queued",
            DownloadState::Extracting => "Extracting",
            DownloadState::Downloading => "Downloading",
            DownloadState::Processing => "Processing",
            DownloadState::Completed => "Completed",
            DownloadState::Failed => "Failed",
            DownloadState::Paused => "Paused",
            DownloadState::Cancelled => "Cancelled",
        }
    }

    /// States a download can move back to `Downloading` from.
    pub fn is_resumable(self) -> bool {
        matches!(self, DownloadState::Paused | DownloadState::Failed)
    }

    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            DownloadState::Completed | DownloadState::Failed | DownloadState::Cancelled
        )
    }
}

/// Structured progress event, produced from yt-dlp's JSON progress output.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProgressEvent {
    /// 0..100; only meaningful when `total_bytes` is known.
    pub percent: f64,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    /// Bytes per second.
    pub speed: Option<f64>,
    /// Estimated seconds remaining.
    pub eta: Option<u64>,
    pub state: DownloadState,
    /// Current file being written.
    pub filename: String,
    /// 1-based index within a playlist download.
    pub item_index: Option<u64>,
    /// Total playlist entries when known.
    pub item_count: Option<u64>,
    /// Human readable message for non-progress events (errors, etc.).
    pub message: Option<String>,
}

impl ProgressEvent {
    /// `12.3 MB / 45.6 MB (27%)` style label for the queue UI.
    pub fn size_label(&self) -> String {
        match self.total_bytes {
            Some(total) => format!(
                "{} / {} ({:.0}%)",
                super::video::human_size(self.downloaded_bytes),
                super::video::human_size(total),
                self.percent
            ),
            None => super::video::human_size(self.downloaded_bytes),
        }
    }

    /// `1:23` style ETA label.
    pub fn eta_label(&self) -> String {
        match self.eta {
            Some(s) => {
                if s >= 3600 {
                    format!("{}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
                } else {
                    format!("{}:{:02}", s / 60, s % 60)
                }
            }
            None => "--:--".to_string(),
        }
    }

    /// `3.4 MB/s` style speed label.
    pub fn speed_label(&self) -> String {
        match self.speed {
            Some(bps) if bps > 0.0 => {
                format!("{}/s", super::video::human_size(bps as u64))
            }
            _ => "--".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_labels() {
        let ev = ProgressEvent {
            percent: 25.0,
            downloaded_bytes: 1_048_576,
            total_bytes: Some(4 * 1_048_576),
            speed: Some(3.5 * 1_048_576.0),
            eta: Some(83),
            ..Default::default()
        };
        assert_eq!(ev.size_label(), "1.0 MB / 4.0 MB (25%)");
        assert_eq!(ev.speed_label(), "3.5 MB/s");
        assert_eq!(ev.eta_label(), "1:23");
    }

    #[test]
    fn codec_metadata() {
        assert_eq!(AudioCodec::Mp3.as_str(), "mp3");
        assert!(AudioCodec::Mp3.is_lossy());
        assert!(!AudioCodec::Flac.is_lossy());
        assert_eq!(AudioCodec::Original.as_str(), "best");
    }

    #[test]
    fn request_serializes() {
        let req = DownloadRequest {
            url: "https://example.com/v".into(),
            format_selector: "bv*+ba/b".into(),
            ..Default::default()
        };
        let s = serde_json::to_string(&req).unwrap();
        let back: DownloadRequest = serde_json::from_str(&s).unwrap();
        assert_eq!(back.format_selector, "bv*+ba/b");
    }
}
