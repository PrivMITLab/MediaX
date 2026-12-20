//! Capability-based engine abstractions for MediaX's multi-engine architecture.
//!
//! Keeps metadata, downloading, live-stream recording, gallery extraction, media
//! processing, playback, and image viewing strictly separated.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Identifier for every supported engine/provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EngineId {
    YtDlp,
    Streamlink,
    GalleryDl,
    Aria2,
    DirectHttp,
    Ffmpeg,
    Ffprobe,
    Mpv,
    Vlc,
    RustImage,
}

impl EngineId {
    pub fn as_str(self) -> &'static str {
        match self {
            EngineId::YtDlp => "yt-dlp",
            EngineId::Streamlink => "streamlink",
            EngineId::GalleryDl => "gallery-dl",
            EngineId::Aria2 => "aria2",
            EngineId::DirectHttp => "direct-http",
            EngineId::Ffmpeg => "ffmpeg",
            EngineId::Ffprobe => "ffprobe",
            EngineId::Mpv => "mpv",
            EngineId::Vlc => "vlc",
            EngineId::RustImage => "rust-image",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            EngineId::YtDlp => "yt-dlp",
            EngineId::Streamlink => "Streamlink",
            EngineId::GalleryDl => "gallery-dl",
            EngineId::Aria2 => "aria2",
            EngineId::DirectHttp => "Direct HTTP",
            EngineId::Ffmpeg => "FFmpeg",
            EngineId::Ffprobe => "FFprobe",
            EngineId::Mpv => "MPV",
            EngineId::Vlc => "VLC",
            EngineId::RustImage => "Rust Image Decoder",
        }
    }
}

/// Distinct capabilities that an engine may provide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EngineCapability {
    Metadata,
    Download,
    LiveStream,
    ImageGallery,
    DirectImage,
    MediaProcess,
    MediaProbe,
    VideoPlayback,
    AudioPlayback,
    ImageViewing,
}

/// Health classification of a provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProviderHealth {
    Ready,
    Missing,
    Outdated,
    Optional,
    Error,
}

/// Detected version metadata for an engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderVersion {
    pub installed: Option<String>,
    pub latest: Option<String>,
    pub source: String,
}

/// Runtime status snapshot for one engine inside [`super::registry::EngineRegistry`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineStatus {
    pub id: EngineId,
    pub health: ProviderHealth,
    pub path: Option<PathBuf>,
    pub version: ProviderVersion,
    pub capabilities: Vec<EngineCapability>,
    pub message: String,
}

impl EngineStatus {
    pub fn is_available(&self) -> bool {
        matches!(
            self.health,
            ProviderHealth::Ready | ProviderHealth::Outdated
        )
    }
}
