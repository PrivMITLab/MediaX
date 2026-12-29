//! yt-dlp engine: binary discovery, argument construction, metadata
//! extraction and download execution.
//!
//! Security model: every invocation uses an argument array (`Command::arg`),
//! never a shell string, so URLs and filenames cannot inject shell syntax.

use crate::error::{MediaxError, Result};
use crate::models::{AudioCodec, DownloadKind, DownloadRequest, PlaylistInfo, VideoInfo};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::process::Command;

/// Known names of the yt-dlp binary per platform.
const BINARY_NAMES: [&str; 2] = if cfg!(windows) {
    ["yt-dlp.exe", "yt-dlp"]
} else {
    ["yt-dlp", "yt-dlp"]
};

/// Handle to a detected yt-dlp binary.
#[derive(Debug, Clone)]
pub struct YtDlp {
    pub binary: PathBuf,
}

impl YtDlp {
    /// Detect yt-dlp on PATH or in the app's managed-binaries directory.
    pub fn detect(extra_dirs: &[PathBuf]) -> Result<Self> {
        let mut dirs: Vec<PathBuf> = extra_dirs.to_vec();
        if let Ok(path) = std::env::var("PATH") {
            dirs.extend(std::env::split_paths(&path));
        }
        for dir in dirs {
            for name in BINARY_NAMES {
                let candidate = dir.join(name);
                if candidate.is_file() {
                    tracing::info!(binary = %candidate.display(), "yt-dlp detected");
                    return Ok(Self { binary: candidate });
                }
            }
        }
        Err(MediaxError::EngineNotFound("yt-dlp".to_string()))
    }

    /// Run yt-dlp and capture stdout as raw text.
    pub async fn run_text(&self, args: &[String]) -> Result<String> {
        let mut cmd = Command::new(&self.binary);
        cmd.args(args)
            .stdin(Stdio::null())
            .stderr(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true);
        crate::platform::hide_console_tokio(&mut cmd);
        let out = cmd.output().await?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr).to_string();
            return Err(MediaxError::EngineFailure {
                engine: "yt-dlp".into(),
                code: out.status.code().unwrap_or(-1),
                stderr: stderr.lines().rev().take(8).collect::<Vec<_>>().join("\n"),
            });
        }
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    }

    /// Arguments for resolving a direct playable stream URL (preview, not download).
    /// Prefers a muxed video+audio stream so VLC / HTML5 <video> gets both.
    pub fn stream_args(url: &str) -> Vec<String> {
        vec![
            "-g".into(),
            "-f".into(),
            "best[acodec!=none][vcodec!=none][height<=720][ext=mp4]/best[acodec!=none][vcodec!=none][height<=720]/best[acodec!=none][vcodec!=none]/best".into(),
            "--no-playlist".into(),
            "--no-warnings".into(),
            url.to_string(),
        ]
    }

    /// Resolve a direct playable media URL for the in-app preview player.
    /// Returns the first URL yt-dlp prints (video stream; HLS `.m3u8` for
    /// live streams). Never downloads media.
    pub async fn stream_url(&self, url: &str) -> Result<String> {
        let args = Self::stream_args(url);
        let fut = self.run_text(&args);
        let out = tokio::time::timeout(std::time::Duration::from_secs(45), fut)
            .await
            .map_err(|_| MediaxError::Other("stream URL resolution timed out".into()))??;
        let line = out
            .lines()
            .map(|l| l.trim())
            .find(|l| !l.is_empty())
            .unwrap_or("");
        if line.is_empty() {
            return Err(MediaxError::Other(
                "yt-dlp returned no playable stream URL".into(),
            ));
        }
        Ok(line.to_string())
    }

    /// Query the installed yt-dlp version string.
    pub async fn version(&self) -> Result<String> {
        let out = self.run_text(&["--version".to_string()]).await?;
        Ok(out.trim().to_string())
    }

    /// Extract single-video metadata as JSON.
    pub async fn metadata(&self, url: &str, timeout_secs: u64) -> Result<VideoInfo> {
        let args = Self::metadata_args(url, false);
        let fut = self.run_text(&args);
        let out = tokio::time::timeout(std::time::Duration::from_secs(timeout_secs), fut)
            .await
            .map_err(|_| MediaxError::Other("metadata extraction timed out".into()))??;
        let json: VideoInfo = serde_json::from_str(out.trim())?;
        Ok(json)
    }

    /// Extract flat playlist metadata (no per-video formats).
    pub async fn playlist(&self, url: &str, timeout_secs: u64) -> Result<PlaylistInfo> {
        let args = Self::metadata_args(url, true);
        let fut = self.run_text(&args);
        let out = tokio::time::timeout(std::time::Duration::from_secs(timeout_secs), fut)
            .await
            .map_err(|_| MediaxError::Other("playlist extraction timed out".into()))??;
        let json: PlaylistInfo = serde_json::from_str(out.trim())?;
        Ok(json)
    }

    /// Argument array for metadata extraction. When `flat` is true the
    /// playlist is listed without resolving each entry (fast).
    pub fn metadata_args(url: &str, flat: bool) -> Vec<String> {
        let mut args: Vec<String> = vec![
            "--dump-single-json".into(),
            "--skip-download".into(),
            "--no-warnings".into(),
            "--no-check-certificates".into(),
            "--socket-timeout".into(),
            "10".into(),
            "--extractor-retries".into(),
            "1".into(),
        ];
        if flat {
            args.push("--flat-playlist".into());
        } else {
            // Avoid accidentally resolving a full playlist when the user
            // pastes a watch URL that happens to include `&list=...`.
            args.push("--no-playlist".into());
        }
        args.push(url.to_string());
        args
    }

    /// Argument array for a full download. Composed entirely from
    /// [`DownloadRequest`]; the caller must validate `extra_args`.
    pub fn build_download_args(req: &DownloadRequest) -> Vec<String> {
        let mut a: Vec<String> = vec![
            "--progress".into(),
            "--newline".into(),
            // Structured JSON progress: one JSON object per line. This is
            // machine output, NOT terminal text scraping.
            "--progress-template".into(),
            "download:%(progress)j".into(),
            "-f".into(),
            req.format_selector.clone(),
            "-o".into(),
            req.output_template.clone(),
        ];

        if let Some(items) = &req.playlist_items {
            a.push("--yes-playlist".into());
            a.push("--playlist-items".into());
            a.push(items.clone());
        } else {
            a.push("--no-playlist".into());
        }

        match req.kind {
            DownloadKind::Video => {
                // Prefer already-merged containers; otherwise merge via FFmpeg.
                a.push("--merge-output-format".into());
                a.push("mp4".into());
            }
            DownloadKind::Audio => {
                let codec = req.audio_codec.unwrap_or(AudioCodec::Original);
                if codec != AudioCodec::Original {
                    a.push("-x".into());
                    a.push("--audio-format".into());
                    a.push(codec.as_str().to_string());
                    if let Some(br) = req.audio_bitrate {
                        a.push("--audio-quality".into());
                        a.push(format!("{}K", br));
                    }
                } else {
                    a.push("-x".into());
                }
            }
        }

        if !req.subtitle_languages.is_empty() {
            a.push("--sub-langs".into());
            a.push(req.subtitle_languages.join(","));
            if req.include_auto_subtitles {
                a.push("--write-auto-subs".into());
            } else {
                a.push("--write-subs".into());
            }
            if let Some(fmt) = &req.subtitle_format {
                a.push("--convert-subs".into());
                a.push(fmt.clone());
            }
            if req.embed_subtitles {
                a.push("--embed-subs".into());
            }
        }

        if req.embed_thumbnail {
            // Never pass --write-thumbnail alongside --embed-thumbnail:
            // --write-thumbnail forces yt-dlp to keep a separate image file
            // next to the video. Converting to jpg ensures MP4/M4A/MP3
            // cover-art embedding succeeds and cleans up the temp file.
            a.push("--embed-thumbnail".into());
            a.push("--convert-thumbnails".into());
            a.push("jpg".into());
        }
        if req.embed_metadata {
            a.push("--embed-metadata".into());
        }
        if let Some(section) =
            format_clip_section(req.clip_start.as_deref(), req.clip_end.as_deref())
        {
            a.push("--download-sections".into());
            a.push(section);
            a.push("--force-keyframes-at-cuts".into());
        }
        if req.sponsorblock_remove {
            a.push("--sponsorblock-remove".into());
            a.push("sponsor".into());
        }
        if req.split_chapters {
            a.push("--split-chapters".into());
        }
        if let Some(rl) = &req.rate_limit {
            if !rl.is_empty() {
                a.push("-r".into());
                a.push(rl.clone());
            }
        }
        if let Some(n) = req.concurrent_fragments {
            a.push("-N".into());
            a.push(n.to_string());
        }
        if let Some(n) = req.retries {
            a.push("--retries".into());
            a.push(n.to_string());
        }
        if let Some(n) = req.fragment_retries {
            a.push("--fragment-retries".into());
            a.push(n.to_string());
        }
        if let Some(t) = req.socket_timeout {
            a.push("--socket-timeout".into());
            a.push(t.to_string());
        }

        a.extend(req.extra_args.iter().cloned());
        a.push(req.url.clone());
        a
    }

    /// Download only the thumbnail of a video into `dest_base` + extension.
    /// Returns the path of the written image, when one was produced.
    pub async fn thumbnail(&self, url: &str, dest_base: &Path) -> Result<Option<PathBuf>> {
        let dir = dest_base.parent().unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(dir)?;
        let template = dest_base.to_string_lossy().to_string();
        let args: Vec<String> = vec![
            "--no-playlist".into(),
            "--skip-download".into(),
            "--write-thumbnail".into(),
            "-o".into(),
            template,
            "--no-warnings".into(),
            url.to_string(),
        ];
        let result = self.run_text(&args).await;
        if let Err(e) = result {
            tracing::warn!(error = %e, "thumbnail fetch failed");
            return Ok(None);
        }
        // yt-dlp writes `<base>.<thumbext>`; scan for it.
        let mut found = None;
        if let Ok(entries) = std::fs::read_dir(dir) {
            let stem = dest_base
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with(&stem) && name != stem {
                    found = Some(entry.path());
                    break;
                }
            }
        }
        Ok(found)
    }
}

/// Detect optional `aria2c` binary on managed dirs or PATH.
pub fn detect_aria2(extra_dirs: &[PathBuf]) -> Option<PathBuf> {
    let names: [&str; 2] = if cfg!(windows) {
        ["aria2c.exe", "aria2c"]
    } else {
        ["aria2c", "aria2c"]
    };
    let mut dirs: Vec<PathBuf> = extra_dirs.to_vec();
    if let Ok(path) = std::env::var("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    for dir in dirs {
        for name in names {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Safe argument array telling yt-dlp to use `aria2c` with `N` parallel connections.
pub fn build_aria2_args(connections: u32) -> Vec<String> {
    let n = connections.clamp(1, 16);
    vec![
        "--external-downloader".into(),
        "aria2c".into(),
        "--external-downloader-args".into(),
        format!(
            "aria2c:-x {} -s {} -k 1M --file-allocation=none --summary-interval=1",
            n, n
        ),
    ]
}

/// Validate a clip timestamp (`HH:MM:SS`, `MM:SS`, or seconds).
pub fn is_valid_timestamp(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty() || t.len() > 12 {
        return false;
    }
    t.chars().all(|c| c.is_ascii_digit() || c == ':') && t.chars().any(|c| c.is_ascii_digit())
}

/// Build a safe yt-dlp `--download-sections` value (`*start-end`).
pub fn format_clip_section(start: Option<&str>, end: Option<&str>) -> Option<String> {
    let s = start.map(str::trim).filter(|x| !x.is_empty());
    let e = end.map(str::trim).filter(|x| !x.is_empty());
    match (s, e) {
        (Some(st), Some(en)) if is_valid_timestamp(st) && is_valid_timestamp(en) => {
            Some(format!("*{}-{}", st, en))
        }
        (Some(st), None) if is_valid_timestamp(st) => Some(format!("*{}-inf", st)),
        (None, Some(en)) if is_valid_timestamp(en) => Some(format!("*0-{}", en)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_args_are_ordered() {
        let args = YtDlp::metadata_args("https://example.com/watch?v=1", false);
        assert_eq!(args[0], "--dump-single-json");
        assert_eq!(*args.last().unwrap(), "https://example.com/watch?v=1");
        assert!(args.contains(&"--no-playlist".to_string()));
        assert!(args.contains(&"--skip-download".to_string()));
        assert!(args.contains(&"--socket-timeout".to_string()));
        assert!(!args.iter().any(|a| a == "--flat-playlist"));
    }

    #[test]
    fn embed_thumbnail_does_not_keep_separate_file() {
        let req = DownloadRequest {
            url: "https://example.com/v".into(),
            format_selector: "best".into(),
            embed_thumbnail: true,
            ..Default::default()
        };
        let args = YtDlp::build_download_args(&req);
        assert!(args.contains(&"--embed-thumbnail".to_string()));
        assert!(args.contains(&"--convert-thumbnails".to_string()));
        assert!(args.contains(&"jpg".to_string()));
        assert!(!args.contains(&"--write-thumbnail".to_string()));
    }

    #[test]
    fn playlist_args_include_flat() {
        let args = YtDlp::metadata_args("https://example.com/pl", true);
        assert!(args.contains(&"--flat-playlist".to_string()));
    }

    #[test]
    fn download_args_video() {
        let req = DownloadRequest {
            url: "https://example.com/v".into(),
            kind: DownloadKind::Video,
            format_selector: "bv*+ba/b".into(),
            output_template: "%(title)s.%(ext)s".into(),
            embed_metadata: true,
            rate_limit: Some("2M".into()),
            concurrent_fragments: Some(4),
            ..Default::default()
        };
        let args = YtDlp::build_download_args(&req);
        assert!(args.contains(&"-f".to_string()));
        assert!(args.contains(&"bv*+ba/b".to_string()));
        assert!(args.contains(&"--embed-metadata".to_string()));
        assert!(args.contains(&"-r".to_string()));
        assert!(args.contains(&"-N".to_string()));
        assert!(args.contains(&"4".to_string()));
        // URL must be the LAST argument.
        assert_eq!(*args.last().unwrap(), "https://example.com/v");
    }

    #[test]
    fn download_args_audio_mp3() {
        let req = DownloadRequest {
            url: "https://example.com/v".into(),
            kind: DownloadKind::Audio,
            format_selector: "bestaudio/best".into(),
            audio_codec: Some(AudioCodec::Mp3),
            audio_bitrate: Some(320),
            ..Default::default()
        };
        let args = YtDlp::build_download_args(&req);
        let idx = args.iter().position(|a| a == "--audio-format").unwrap();
        assert_eq!(args[idx + 1], "mp3");
        let q = args.iter().position(|a| a == "--audio-quality").unwrap();
        assert_eq!(args[q + 1], "320K");
    }

    #[test]
    fn download_args_subtitles() {
        let req = DownloadRequest {
            url: "https://example.com/v".into(),
            format_selector: "best".into(),
            subtitle_languages: vec!["en".into(), "hi".into()],
            subtitle_format: Some("srt".into()),
            embed_subtitles: true,
            ..Default::default()
        };
        let args = YtDlp::build_download_args(&req);
        let i = args.iter().position(|a| a == "--sub-langs").unwrap();
        assert_eq!(args[i + 1], "en,hi");
        assert!(args.contains(&"--convert-subs".to_string()));
        assert!(args.contains(&"srt".to_string()));
        assert!(args.contains(&"--embed-subs".to_string()));
    }

    #[test]
    fn stream_args_are_bounded_and_no_playlist() {
        let args = YtDlp::stream_args("https://example.com/v");
        assert_eq!(args[0], "-g");
        assert!(args.contains(&"--no-playlist".to_string()));
        let expected = "best[acodec!=none][vcodec!=none][height<=720][ext=mp4]/best[acodec!=none][vcodec!=none][height<=720]/best[acodec!=none][vcodec!=none]/best";
        assert!(args.contains(&expected.to_string()));
        assert_eq!(*args.last().unwrap(), "https://example.com/v");
    }

    #[test]
    fn clip_sponsorblock_and_chapters_args() {
        let req = DownloadRequest {
            url: "https://example.com/v".into(),
            format_selector: "best".into(),
            clip_start: Some("00:01:00".into()),
            clip_end: Some("00:02:30".into()),
            sponsorblock_remove: true,
            split_chapters: true,
            ..Default::default()
        };
        let args = YtDlp::build_download_args(&req);
        let i = args
            .iter()
            .position(|a| a == "--download-sections")
            .unwrap();
        assert_eq!(args[i + 1], "*00:01:00-00:02:30");
        assert!(args.contains(&"--force-keyframes-at-cuts".to_string()));
        assert!(args.contains(&"--sponsorblock-remove".to_string()));
        assert!(args.contains(&"sponsor".to_string()));
        assert!(args.contains(&"--split-chapters".to_string()));
    }

    #[test]
    fn builds_safe_aria2_args() {
        let args = build_aria2_args(12);
        assert_eq!(args[0], "--external-downloader");
        assert_eq!(args[1], "aria2c");
        assert!(args[3].contains("-x 12 -s 12 -k 1M"));
        let clamped = build_aria2_args(99);
        assert!(clamped[3].contains("-x 16 -s 16"));
    }

    #[test]
    fn rejects_unsafe_clip_timestamps() {
        assert_eq!(format_clip_section(Some("00:10;rm"), Some("00:20")), None);
        assert_eq!(format_clip_section(Some(""), Some("")), None);
        assert_eq!(
            format_clip_section(Some("00:10"), None),
            Some("*00:10-inf".to_string())
        );
        assert_eq!(
            format_clip_section(None, Some("01:00")),
            Some("*0-01:00".to_string())
        );
    }

    #[test]
    fn progress_template_is_json() {
        let req = DownloadRequest {
            url: "https://example.com/v".into(),
            format_selector: "best".into(),
            ..Default::default()
        };
        let args = YtDlp::build_download_args(&req);
        let i = args
            .iter()
            .position(|a| a == "--progress-template")
            .unwrap();
        assert!(args[i + 1].starts_with("download:%(progress)j"));
    }
}
