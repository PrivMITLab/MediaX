//! FFprobe engine: media file inspection.

use crate::error::Result;
use serde::Deserialize;
use std::path::Path;
use tokio::process::Command;

/// One media stream from ffprobe.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct StreamInfo {
    #[serde(default)]
    pub index: i64,
    /// `video`, `audio` or `subtitle`.
    #[serde(default, rename = "codec_type")]
    pub codec_type: String,
    #[serde(default, rename = "codec_name")]
    pub codec_name: Option<String>,
    #[serde(default)]
    pub width: Option<u64>,
    #[serde(default)]
    pub height: Option<u64>,
    #[serde(default, rename = "r_frame_rate")]
    pub frame_rate: Option<String>,
    #[serde(default)]
    pub channels: Option<u64>,
    #[serde(default)]
    pub sample_rate: Option<String>,
    #[serde(default)]
    pub bitrate: Option<String>,
}

impl StreamInfo {
    /// `1920x1080 @ 30fps` label for video streams.
    pub fn video_label(&self) -> String {
        let fps = self
            .frame_rate
            .as_deref()
            .and_then(parse_frame_rate)
            .map(|f| format!(" @ {:.0}fps", f))
            .unwrap_or_default();
        format!(
            "{}x{}{}",
            self.width.unwrap_or(0),
            self.height.unwrap_or(0),
            fps
        )
    }
}

/// Parsed `ffprobe -print_format json` output.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct MediaInfo {
    #[serde(default)]
    pub streams: Vec<StreamInfo>,
    #[serde(default)]
    pub format: FormatInfo,
}

/// Container-level information.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct FormatInfo {
    #[serde(default)]
    pub filename: String,
    #[serde(default)]
    pub format_name: String,
    /// Seconds, as a decimal string from ffprobe.
    #[serde(default)]
    pub duration: Option<String>,
    #[serde(default)]
    pub size: Option<String>,
    #[serde(default)]
    pub bit_rate: Option<String>,
}

impl MediaInfo {
    pub fn duration_secs(&self) -> Option<f64> {
        self.format.duration.as_deref().and_then(|d| d.parse().ok())
    }
    pub fn size_bytes(&self) -> Option<u64> {
        self.format.size.as_deref().and_then(|s| s.parse().ok())
    }
    pub fn video_streams(&self) -> Vec<&StreamInfo> {
        self.streams
            .iter()
            .filter(|s| s.codec_type == "video")
            .collect()
    }
    pub fn audio_streams(&self) -> Vec<&StreamInfo> {
        self.streams
            .iter()
            .filter(|s| s.codec_type == "audio")
            .collect()
    }
    pub fn subtitle_streams(&self) -> Vec<&StreamInfo> {
        self.streams
            .iter()
            .filter(|s| s.codec_type == "subtitle")
            .collect()
    }
}

/// Parse a rational frame rate string like `30000/1001`.
pub fn parse_frame_rate(rate: &str) -> Option<f64> {
    let mut parts = rate.splitn(2, '/');
    let num: f64 = parts.next()?.parse().ok()?;
    let den: f64 = match parts.next() {
        Some(d) => d.parse().ok()?,
        None => 1.0,
    };
    if den == 0.0 {
        return None;
    }
    Some(num / den)
}

/// Argument array for ffprobe inspection.
pub fn probe_args(path: &Path) -> Vec<String> {
    vec![
        "-v".into(),
        "error".into(),
        "-print_format".into(),
        "json".into(),
        "-show_format".into(),
        "-show_streams".into(),
        path.to_string_lossy().to_string(),
    ]
}

/// Run ffprobe against a file and parse the JSON output.
pub async fn probe(binary: &Path, path: &Path) -> Result<MediaInfo> {
    let mut cmd = Command::new(binary);
    cmd.args(probe_args(path))
        .stdin(std::process::Stdio::null());
    crate::platform::hide_console_tokio(&mut cmd);
    let out = cmd.output().await?;
    if !out.status.success() {
        return Err(crate::error::MediaxError::EngineFailure {
            engine: "ffprobe".into(),
            code: out.status.code().unwrap_or(-1),
            stderr: String::from_utf8_lossy(&out.stderr).to_string(),
        });
    }
    let info: MediaInfo = serde_json::from_slice(&out.stdout)?;
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_args_shape() {
        let args = probe_args(Path::new("/tmp/v.mp4"));
        assert_eq!(args[0], "-v");
        assert!(args.contains(&"json".into()));
        assert_eq!(*args.last().unwrap(), "/tmp/v.mp4");
    }

    #[test]
    fn parses_ffprobe_json() {
        let json = r#"{
            "streams": [
                {"index":0,"codec_type":"video","codec_name":"h264","width":1920,"height":1080,"r_frame_rate":"30000/1001"},
                {"index":1,"codec_type":"audio","codec_name":"aac","channels":2,"sample_rate":"44100"}
            ],
            "format": {"filename":"v.mp4","format_name":"mov,mp4","duration":"123.456","size":"104857600","bit_rate":"8000000"}
        }"#;
        let info: MediaInfo = serde_json::from_str(json).unwrap();
        assert_eq!(info.video_streams().len(), 1);
        assert_eq!(info.audio_streams().len(), 1);
        assert_eq!(info.duration_secs(), Some(123.456));
        assert_eq!(info.size_bytes(), Some(104857600));
        assert_eq!(info.video_streams()[0].video_label(), "1920x1080 @ 30fps");
    }

    #[test]
    fn frame_rate_parsing() {
        assert!((parse_frame_rate("30000/1001").unwrap() - 29.97).abs() < 0.01);
        assert_eq!(parse_frame_rate("30"), Some(30.0));
        assert_eq!(parse_frame_rate("0/0"), None);
    }
}
