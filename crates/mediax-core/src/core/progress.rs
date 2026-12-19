//! Structured progress parsing.
//!
//! yt-dlp emits one JSON object per line when invoked with
//! `--progress --newline --progress-template "download:%(progress)j"`.
//! This module parses those lines into [`ProgressEvent`]s. Any line that
//! is not a progress JSON object is ignored (never guessed at).

use crate::models::{DownloadState, ProgressEvent};
use serde::Deserialize;

/// Raw shape of a yt-dlp progress JSON object.
#[derive(Debug, Deserialize)]
struct RawProgress {
    status: Option<String>,
    filename: Option<String>,
    downloaded_bytes: Option<f64>,
    processed_bytes: Option<f64>,
    total_bytes: Option<f64>,
    total_bytes_estimate: Option<f64>,
    speed: Option<f64>,
    eta: Option<f64>,
    fragment_index: Option<u64>,
    fragment_count: Option<u64>,
}

/// Parse one output line; returns `None` for non-progress lines.
pub fn parse_progress_line(line: &str) -> Option<ProgressEvent> {
    let line = line.trim();
    if line.is_empty() || !line.starts_with('{') {
        return None;
    }
    let raw: RawProgress = match serde_json::from_str(line) {
        Ok(p) => p,
        Err(_) => return None,
    };

    let state = match raw.status.as_deref() {
        Some("finished") => DownloadState::Processing,
        Some("downloading") => DownloadState::Downloading,
        Some("error") => DownloadState::Failed,
        _ => DownloadState::Downloading,
    };

    let downloaded = raw.downloaded_bytes.or(raw.processed_bytes).unwrap_or(0.0) as u64;
    let total = raw.total_bytes.or(raw.total_bytes_estimate);
    let percent = match total {
        Some(t) if t > 0.0 => ((downloaded as f64 / t) * 100.0).clamp(0.0, 100.0),
        _ => 0.0,
    };

    Some(ProgressEvent {
        percent,
        downloaded_bytes: downloaded,
        total_bytes: total.map(|t| t as u64),
        speed: raw.speed,
        eta: raw.eta.map(|e| e as u64),
        state,
        filename: raw.filename.unwrap_or_default(),
        item_index: raw.fragment_index,
        item_count: raw.fragment_count,
        message: None,
    })
}

/// Classify a non-JSON output line into a state hint, used by the runner
/// for phase transitions (e.g. "[Merger]" means FFmpeg is merging now).
pub fn classify_line(line: &str) -> DownloadState {
    let l = line.to_lowercase();
    if l.contains("[merger]") || l.contains("[embedthumbnail]") || l.contains("[metadata]") {
        DownloadState::Processing
    } else if l.contains("error") || l.contains("unable to download") {
        DownloadState::Failed
    } else {
        DownloadState::Extracting
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_downloading_json() {
        let line = r#"{"status":"downloading","filename":"v.mp4","downloaded_bytes":1048576,"total_bytes":4194304,"speed":1048576.5,"eta":3}"#;
        let ev = parse_progress_line(line).unwrap();
        assert_eq!(ev.state, DownloadState::Downloading);
        assert_eq!(ev.downloaded_bytes, 1048576);
        assert_eq!(ev.total_bytes, Some(4194304));
        assert!((ev.percent - 25.0).abs() < 0.01);
        assert_eq!(ev.eta, Some(3));
    }

    #[test]
    fn parses_finished_json() {
        let line = r#"{"status":"finished","filename":"v.mp4","downloaded_bytes":4194304,"total_bytes":4194304}"#;
        let ev = parse_progress_line(line).unwrap();
        assert_eq!(ev.state, DownloadState::Processing);
        assert_eq!(ev.percent, 100.0);
    }

    #[test]
    fn uses_estimate_when_no_total() {
        let line = r#"{"status":"downloading","downloaded_bytes":100,"total_bytes_estimate":400}"#;
        let ev = parse_progress_line(line).unwrap();
        assert_eq!(ev.total_bytes, Some(400));
        assert!((ev.percent - 25.0).abs() < 0.01);
    }

    #[test]
    fn ignores_non_progress_lines() {
        assert!(parse_progress_line("[youtube] extracting metadata").is_none());
        assert!(parse_progress_line("").is_none());
        assert!(parse_progress_line("{broken json").is_none());
        assert!(parse_progress_line("[download] Destination: v.mp4").is_none());
    }

    #[test]
    fn classify_lines() {
        assert_eq!(
            classify_line("[Merger] Merging formats into \"v.mp4\""),
            DownloadState::Processing
        );
        assert_eq!(
            classify_line("ERROR: unable to download video data"),
            DownloadState::Failed
        );
        assert_eq!(
            classify_line("[youtube] xyz: Downloading webpage"),
            DownloadState::Extracting
        );
    }
}
