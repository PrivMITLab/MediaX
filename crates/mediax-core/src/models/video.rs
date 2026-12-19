//! Video / playlist metadata models mirroring yt-dlp JSON output.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// One media format as reported by yt-dlp.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct VideoFormat {
    #[serde(default)]
    pub format_id: String,
    #[serde(default)]
    pub ext: String,
    #[serde(default)]
    pub format_note: Option<String>,
    /// Video codec (e.g. `avc1.640028`) or `none` for audio-only formats.
    #[serde(default)]
    pub vcodec: Option<String>,
    /// Audio codec (e.g. `mp4a.40.2`) or `none` for video-only formats.
    #[serde(default)]
    pub acodec: Option<String>,
    #[serde(default)]
    pub height: Option<u64>,
    #[serde(default)]
    pub width: Option<u64>,
    #[serde(default)]
    pub fps: Option<f64>,
    /// Average bitrate in kbit/s.
    #[serde(default)]
    pub tbr: Option<f64>,
    /// Audio bitrate in kbit/s.
    #[serde(default)]
    pub abr: Option<f64>,
    #[serde(default)]
    pub filesize: Option<u64>,
    #[serde(default, rename = "filesize_approx")]
    pub filesize_approx: Option<u64>,
    /// `SDR` or `HDR10+` / `HDR10` / `HLG` when the source supports HDR.
    #[serde(default)]
    pub dynamic_range: Option<String>,
    #[serde(default)]
    pub protocol: Option<String>,
}

impl VideoFormat {
    /// True when this format carries a video stream.
    pub fn has_video(&self) -> bool {
        matches!(&self.vcodec, Some(c) if c != "none" && !c.is_empty())
    }

    /// True when this format carries an audio stream.
    pub fn has_audio(&self) -> bool {
        matches!(&self.acodec, Some(c) if c != "none" && !c.is_empty())
    }

    /// Best available file size estimate: exact size first, then approximate.
    pub fn size_estimate(&self) -> Option<u64> {
        self.filesize.or(self.filesize_approx)
    }

    /// Human readable size string, e.g. `12.3 MB`.
    pub fn size_label(&self) -> String {
        match self.size_estimate() {
            Some(bytes) => human_size(bytes),
            None => "unknown".to_string(),
        }
    }

    /// Short label such as `1080p` or `audio`.
    pub fn quality_label(&self) -> String {
        if self.has_video() {
            match self.height {
                Some(h) => format!("{}p", h),
                None => "video".to_string(),
            }
        } else if self.has_audio() {
            match self.abr {
                Some(a) => format!("{}k", a as u64),
                None => "audio".to_string(),
            }
        } else {
            "unknown".to_string()
        }
    }
}

/// A single subtitle track (manual or automatic).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SubtitleTrack {
    /// ISO language code as reported by the source (e.g. `en`, `hi`).
    pub language: String,
    /// Container of the track, e.g. `vtt`, `srt`.
    pub ext: String,
    /// Direct URL of the subtitle file.
    pub url: String,
    /// True when this is an auto-generated (ASR) caption.
    pub automatic: bool,
    /// Human readable track name when provided by the source.
    pub name: String,
}

/// Full metadata for one video, deserialized from `yt-dlp --dump-single-json`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VideoInfo {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub uploader: Option<String>,
    #[serde(default)]
    pub channel: Option<String>,
    /// Duration in seconds.
    #[serde(default)]
    pub duration: Option<f64>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub thumbnail: Option<String>,
    #[serde(default)]
    pub webpage_url: Option<String>,
    /// Name of the extractor that handled the URL (e.g. `youtube`).
    #[serde(default)]
    pub extractor_key: Option<String>,
    #[serde(default)]
    pub formats: Vec<VideoFormat>,
    #[serde(default)]
    pub subtitles: HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub automatic_captions: HashMap<String, serde_json::Value>,
    /// yt-dlp entry type: `video` or `playlist`.
    #[serde(default, rename = "_type")]
    pub kind: Option<String>,
}

impl VideoInfo {
    /// All formats carrying a video stream, highest resolution first.
    pub fn video_formats(&self) -> Vec<&VideoFormat> {
        let mut v: Vec<&VideoFormat> = self.formats.iter().filter(|f| f.has_video()).collect();
        v.sort_by_key(|f| std::cmp::Reverse(f.height.unwrap_or(0)));
        v
    }

    /// All formats carrying audio only, highest bitrate first.
    pub fn audio_formats(&self) -> Vec<&VideoFormat> {
        let mut v: Vec<&VideoFormat> = self
            .formats
            .iter()
            .filter(|f| f.has_audio() && !f.has_video())
            .collect();
        v.sort_by_key(|f| std::cmp::Reverse(f.abr.unwrap_or(f.tbr.unwrap_or(0.0)) as u64));
        v
    }

    /// Subtitle tracks, manual first then automatic.
    pub fn subtitle_tracks(&self) -> Vec<SubtitleTrack> {
        let mut out = parse_subtitle_map(&self.subtitles, false);
        out.extend(parse_subtitle_map(&self.automatic_captions, true));
        out
    }

    /// `1:23:45` style duration label.
    pub fn duration_label(&self) -> String {
        match self.duration {
            Some(d) if d > 0.0 => format_duration(d as u64),
            _ => "live/unknown".to_string(),
        }
    }

    /// Channel or uploader name, whichever exists.
    pub fn channel_label(&self) -> String {
        self.channel
            .clone()
            .or_else(|| self.uploader.clone())
            .unwrap_or_else(|| "unknown".to_string())
    }
}

/// Playlist metadata from `yt-dlp --flat-playlist --dump-single-json`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlaylistInfo {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub uploader: Option<String>,
    #[serde(default)]
    pub thumbnail: Option<String>,
    #[serde(default)]
    pub webpage_url: Option<String>,
    #[serde(default)]
    pub entries: Vec<PlaylistEntry>,
}

/// One entry of a flat playlist listing.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlaylistEntry {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub duration: Option<f64>,
    #[serde(default)]
    pub webpage_url: Option<String>,
    #[serde(default)]
    pub thumbnail: Option<String>,
}

fn parse_subtitle_map(
    map: &HashMap<String, serde_json::Value>,
    automatic: bool,
) -> Vec<SubtitleTrack> {
    let mut out = Vec::new();
    for (lang, variants) in map {
        if let Some(list) = variants.as_array() {
            for v in list {
                let ext = v
                    .get("ext")
                    .and_then(|e| e.as_str())
                    .unwrap_or("")
                    .to_string();
                let url = v
                    .get("url")
                    .and_then(|u| u.as_str())
                    .unwrap_or("")
                    .to_string();
                let name = v
                    .get("name")
                    .and_then(|n| n.as_str())
                    .unwrap_or("")
                    .to_string();
                if !url.is_empty() {
                    out.push(SubtitleTrack {
                        language: lang.clone(),
                        ext,
                        url,
                        automatic,
                        name,
                    });
                }
            }
        }
    }
    out
}

/// `1.2 MB` / `876 KB` style human readable size.
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    if bytes == 0 {
        return "0 B".to_string();
    }
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[0])
    } else {
        format!("{:.1} {}", value, UNITS[unit])
    }
}

/// `1:02:03` or `12:34` style duration label.
pub fn format_duration(seconds: u64) -> String {
    let h = seconds / 3600;
    let m = (seconds % 3600) / 60;
    let s = seconds % 60;
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, s)
    } else {
        format!("{}:{:02}", m, s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimal_ytdlp_json() {
        let json = r#"{
            "id": "abc123",
            "title": "Sample Video",
            "_type": "video",
            "duration": 125.4,
            "formats": [
                {"format_id": "18", "ext": "mp4", "vcodec": "avc1", "acodec": "mp4a", "height": 360, "filesize_approx": 10485760},
                {"format_id": "140", "ext": "m4a", "vcodec": "none", "acodec": "mp4a", "abr": 128}
            ],
            "subtitles": {"en": [{"ext": "vtt", "url": "https://example.com/en.vtt", "name": "English"}]}
        }"#;
        let info: VideoInfo = serde_json::from_str(json).unwrap();
        assert_eq!(info.title, "Sample Video");
        assert_eq!(info.video_formats().len(), 1);
        assert_eq!(info.audio_formats().len(), 1);
        let subs = info.subtitle_tracks();
        assert_eq!(subs.len(), 1);
        assert!(!subs[0].automatic);
        assert_eq!(info.duration_label(), "2:05");
    }

    #[test]
    fn parses_automatic_captions() {
        let json = r#"{
            "automatic_captions": {"hi": [{"ext": "vtt", "url": "https://example.com/hi.vtt"}]}
        }"#;
        let info: VideoInfo = serde_json::from_str(json).unwrap();
        let subs = info.subtitle_tracks();
        assert_eq!(subs.len(), 1);
        assert!(subs[0].automatic);
        assert_eq!(subs[0].language, "hi");
    }

    #[test]
    fn size_labels() {
        let f = VideoFormat {
            filesize_approx: Some(15 * 1024 * 1024),
            ..Default::default()
        };
        assert_eq!(f.size_label(), "15.0 MB");
        assert_eq!(human_size(512), "512 B");
    }

    #[test]
    fn duration_format() {
        assert_eq!(format_duration(3723), "1:02:03");
        assert_eq!(format_duration(754), "12:34");
    }

    #[test]
    fn quality_labels() {
        let v = VideoFormat {
            vcodec: Some("avc1".into()),
            height: Some(1080),
            ..Default::default()
        };
        assert_eq!(v.quality_label(), "1080p");
        let a = VideoFormat {
            acodec: Some("mp4a".into()),
            vcodec: Some("none".into()),
            abr: Some(128.0),
            ..Default::default()
        };
        assert_eq!(a.quality_label(), "128k");
    }
}
