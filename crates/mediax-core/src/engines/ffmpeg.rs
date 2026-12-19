//! FFmpeg engine: media processing command construction.
//!
//! Every builder here returns an argument array. Outputs are never
//! silently overwritten: `-n` is always passed and callers are expected
//! to have checked existence first.

use crate::error::Result;
use std::path::Path;

/// Video codec choices for transcoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoCodec {
    H264,
    H265,
    Vp9,
    /// Copy the stream without re-encoding.
    Copy,
}

impl VideoCodec {
    pub fn as_str(self) -> &'static str {
        match self {
            VideoCodec::H264 => "libx264",
            VideoCodec::H265 => "libx265",
            VideoCodec::Vp9 => "libvpx-vp9",
            VideoCodec::Copy => "copy",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            VideoCodec::H264 => "H.264 (x264)",
            VideoCodec::H265 => "H.265 (x265)",
            VideoCodec::Vp9 => "VP9",
            VideoCodec::Copy => "Copy (no re-encode)",
        }
    }
}

/// Audio codec choices for conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FfAudioCodec {
    Aac,
    Mp3,
    Flac,
    Opus,
    Pcm,
    Copy,
}

impl FfAudioCodec {
    pub fn as_str(self) -> &'static str {
        match self {
            FfAudioCodec::Aac => "aac",
            FfAudioCodec::Mp3 => "libmp3lame",
            FfAudioCodec::Flac => "flac",
            FfAudioCodec::Opus => "libopus",
            FfAudioCodec::Pcm => "pcm_s16le",
            FfAudioCodec::Copy => "copy",
        }
    }
}

/// Output quality preset mapping to CRF values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityPreset {
    Ultra,
    High,
    Medium,
    Low,
}

impl QualityPreset {
    pub fn crf(self) -> u32 {
        match self {
            QualityPreset::Ultra => 16,
            QualityPreset::High => 21,
            QualityPreset::Medium => 24,
            QualityPreset::Low => 28,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            QualityPreset::Ultra => "Ultra quality",
            QualityPreset::High => "High quality",
            QualityPreset::Medium => "Medium quality",
            QualityPreset::Low => "Low quality (small files)",
        }
    }
}

/// Target container for remux operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Container {
    Mp4,
    Mkv,
}

impl Container {
    pub fn as_str(self) -> &'static str {
        match self {
            Container::Mp4 => "mp4",
            Container::Mkv => "matroska",
        }
    }
}

/// A full FFmpeg conversion/transcode job.
#[derive(Debug, Clone, Default)]
pub struct ConversionJob {
    pub input: String,
    pub output: String,
    pub video_codec: Option<VideoCodec>,
    pub audio_codec: Option<FfAudioCodec>,
    pub quality: Option<QualityPreset>,
    /// Audio bitrate in kbit/s (ignored for `Pcm`/`Flac`/`Copy`).
    pub audio_bitrate: Option<u32>,
    /// Target resolution height; aspect ratio preserved. None = keep.
    pub target_height: Option<u32>,
    /// Target FPS. None = keep.
    pub target_fps: Option<f64>,
    /// Strip audio when true.
    pub remove_audio: bool,
}

/// FFmpeg handle.
#[derive(Debug, Clone)]
pub struct Ffmpeg {
    pub binary: std::path::PathBuf,
}

impl Ffmpeg {
    /// Detect ffmpeg on PATH or in managed directories.
    pub fn detect(extra_dirs: &[std::path::PathBuf]) -> Result<Self> {
        let names: [&str; 2] = if cfg!(windows) {
            ["ffmpeg.exe", "ffmpeg"]
        } else {
            ["ffmpeg", "ffmpeg"]
        };
        let mut dirs: Vec<std::path::PathBuf> = extra_dirs.to_vec();
        if let Ok(path) = std::env::var("PATH") {
            dirs.extend(std::env::split_paths(&path));
        }
        for dir in dirs {
            for name in names {
                let candidate = dir.join(name);
                if candidate.is_file() {
                    return Ok(Self { binary: candidate });
                }
            }
        }
        Err(crate::error::MediaxError::EngineNotFound("ffmpeg".into()))
    }

    /// Query the installed FFmpeg version (first line of `ffmpeg -version`).
    pub async fn version(&self) -> Result<String> {
        let mut cmd = tokio::process::Command::new(&self.binary);
        cmd.arg("-version").stdin(std::process::Stdio::null());
        crate::platform::hide_console_tokio(&mut cmd);
        let out = cmd.output().await?;
        if !out.status.success() {
            return Err(crate::error::MediaxError::EngineFailure {
                engine: "ffmpeg".into(),
                code: out.status.code().unwrap_or(-1),
                stderr: String::from_utf8_lossy(&out.stderr).to_string(),
            });
        }
        let text = String::from_utf8_lossy(&out.stdout);
        Ok(text.lines().next().unwrap_or("ffmpeg").trim().to_string())
    }

    /// Remux (stream copy, no re-encode) into MP4 or MKV.
    pub fn build_remux_args(input: &Path, output: &Path, container: Container) -> Vec<String> {
        vec![
            "-hide_banner".into(),
            "-nostdin".into(),
            "-n".into(),
            "-i".into(),
            input.to_string_lossy().to_string(),
            "-c".into(),
            "copy".into(),
            "-f".into(),
            container.as_str().into(),
            "-movflags".into(),
            "+faststart".into(),
            output.to_string_lossy().to_string(),
        ]
    }

    /// Build args for a full conversion job.
    pub fn build_conversion_args(job: &ConversionJob) -> Vec<String> {
        let mut a: Vec<String> = vec![
            "-hide_banner".into(),
            "-nostdin".into(),
            "-n".into(),
            "-progress".into(),
            "-".into(),
            "-i".into(),
            job.input.clone(),
        ];

        if let Some(codec) = job.video_codec {
            a.push("-c:v".into());
            a.push(codec.as_str().into());
            if codec == VideoCodec::H264 || codec == VideoCodec::H265 {
                a.push("-preset".into());
                a.push("medium".into());
                if let Some(q) = job.quality {
                    a.push("-crf".into());
                    a.push(q.crf().to_string());
                }
            }
        }
        if let Some(h) = job.target_height {
            a.push("-vf".into());
            a.push(format!("scale=-2:{}:flags=lanczos", h));
        }
        if let Some(fps) = job.target_fps {
            a.push("-r".into());
            a.push(format!("{}", fps));
        }
        if job.remove_audio {
            a.push("-an".into());
        } else if let Some(codec) = job.audio_codec {
            a.push("-c:a".into());
            a.push(codec.as_str().into());
            if let Some(br) = job.audio_bitrate {
                if !matches!(
                    codec,
                    FfAudioCodec::Flac | FfAudioCodec::Pcm | FfAudioCodec::Copy
                ) {
                    a.push("-b:a".into());
                    a.push(format!("{}k", br));
                }
            }
        }
        a.push(job.output.clone());
        a
    }

    /// Extract the audio stream into a standalone file without conversion.
    pub fn build_audio_extract_args(input: &Path, output: &Path) -> Vec<String> {
        vec![
            "-hide_banner".into(),
            "-nostdin".into(),
            "-n".into(),
            "-i".into(),
            input.to_string_lossy().to_string(),
            "-vn".into(),
            "-c:a".into(),
            "copy".into(),
            output.to_string_lossy().to_string(),
        ]
    }

    /// Extract a poster frame as PNG at `timestamp` seconds.
    pub fn build_thumbnail_args(input: &Path, output: &Path, timestamp: f64) -> Vec<String> {
        vec![
            "-hide_banner".into(),
            "-nostdin".into(),
            "-n".into(),
            "-ss".into(),
            format!("{:.2}", timestamp.max(0.0)),
            "-i".into(),
            input.to_string_lossy().to_string(),
            "-frames:v".into(),
            "1".into(),
            "-q:v".into(),
            "2".into(),
            output.to_string_lossy().to_string(),
        ]
    }

    /// Embed an SRT subtitle file into an MP4/MKV.
    pub fn build_subtitle_embed_args(
        input: &Path,
        subtitle: &Path,
        output: &Path,
        language: &str,
    ) -> Vec<String> {
        vec![
            "-hide_banner".into(),
            "-nostdin".into(),
            "-n".into(),
            "-i".into(),
            input.to_string_lossy().to_string(),
            "-i".into(),
            subtitle.to_string_lossy().to_string(),
            "-map".into(),
            "0".into(),
            "-map".into(),
            "1".into(),
            "-c".into(),
            "copy".into(),
            "-c:s".into(),
            "mov_text".into(),
            "-metadata:s:s:0".into(),
            format!("language={}", language),
            output.to_string_lossy().to_string(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn remux_args() {
        let args =
            Ffmpeg::build_remux_args(Path::new("in.webm"), Path::new("out.mp4"), Container::Mp4);
        assert_eq!(args[2], "-n");
        assert!(args.contains(&"-c".into()));
        assert!(args.contains(&"copy".into()));
        assert_eq!(*args.last().unwrap(), "out.mp4");
    }

    #[test]
    fn conversion_args_full() {
        let job = ConversionJob {
            input: "in.mkv".into(),
            output: "out.mp4".into(),
            video_codec: Some(VideoCodec::H264),
            audio_codec: Some(FfAudioCodec::Aac),
            quality: Some(QualityPreset::High),
            audio_bitrate: Some(192),
            target_height: Some(1080),
            target_fps: Some(30.0),
            remove_audio: false,
        };
        let args = Ffmpeg::build_conversion_args(&job);
        assert!(args.contains(&"libx264".into()));
        assert!(args.contains(&"-crf".into()));
        assert!(args.contains(&"21".into()));
        assert!(args.contains(&"scale=-2:1080:flags=lanczos".into()));
        assert!(args.contains(&"192k".into()));
        assert!(args.contains(&"-progress".into()));
        assert_eq!(*args.last().unwrap(), "out.mp4");
    }

    #[test]
    fn conversion_removes_audio() {
        let job = ConversionJob {
            input: "in.mkv".into(),
            output: "out.mp4".into(),
            remove_audio: true,
            ..Default::default()
        };
        let args = Ffmpeg::build_conversion_args(&job);
        assert!(args.contains(&"-an".into()));
    }

    #[test]
    fn thumbnail_args() {
        let args = Ffmpeg::build_thumbnail_args(Path::new("v.mp4"), Path::new("t.png"), 12.5);
        assert!(args.contains(&"-ss".into()));
        assert!(args.contains(&"12.50".into()));
        assert!(args.contains(&"1".into()));
    }

    #[test]
    fn subtitle_embed_args() {
        let args = Ffmpeg::build_subtitle_embed_args(
            Path::new("v.mp4"),
            Path::new("v.srt"),
            Path::new("out.mp4"),
            "en",
        );
        assert!(args.contains(&"mov_text".into()));
        assert!(args.contains(&"language=en".into()));
    }
}
