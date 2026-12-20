//! Lazy engine registry and deterministic URL router.
//!
//! Never spawns every bundled executable at startup; providers are probed on
//! demand and routed strictly by URL type and available capabilities.

use crate::core::platform_detector::{classify_url, looks_like_direct_image, UrlContentKind};
use crate::engines::traits::{EngineCapability, EngineId, EngineStatus, ProviderHealth};
use std::collections::HashMap;

/// Routing decision produced by [`EngineRouter`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteDecision {
    pub primary: EngineId,
    pub fallback: Option<EngineId>,
    pub capability: EngineCapability,
    pub reason: String,
}

/// In-memory registry of detected engine statuses.
#[derive(Debug, Default)]
pub struct EngineRegistry {
    entries: HashMap<EngineId, EngineStatus>,
}

impl EngineRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, status: EngineStatus) {
        self.entries.insert(status.id, status);
    }

    pub fn get(&self, id: EngineId) -> Option<&EngineStatus> {
        self.entries.get(&id)
    }

    pub fn is_available(&self, id: EngineId) -> bool {
        self.entries
            .get(&id)
            .map(EngineStatus::is_available)
            .unwrap_or(false)
    }

    pub fn all(&self) -> Vec<&EngineStatus> {
        let mut out: Vec<&EngineStatus> = self.entries.values().collect();
        out.sort_by_key(|s| s.id.as_str());
        out
    }

    /// Return the best available playback engine (`MPV` primary, `VLC` fallback).
    pub fn preferred_player(&self) -> Option<EngineId> {
        if self.is_available(EngineId::Mpv) {
            Some(EngineId::Mpv)
        } else if self.is_available(EngineId::Vlc) {
            Some(EngineId::Vlc)
        } else {
            None
        }
    }

    /// True when both FFmpeg and FFprobe are ready as a compatible pair.
    pub fn ffmpeg_pair_ready(&self) -> bool {
        self.is_available(EngineId::Ffmpeg) && self.is_available(EngineId::Ffprobe)
    }
}

/// Deterministic URL router choosing the right engine for each job.
pub struct EngineRouter;

impl EngineRouter {
    pub fn route_url(url: &str, registry: &EngineRegistry) -> RouteDecision {
        let trimmed = url.trim();
        let lower = trimmed.to_lowercase();

        if looks_like_direct_image(&lower) {
            let fallback = if registry.is_available(EngineId::GalleryDl) {
                Some(EngineId::GalleryDl)
            } else {
                None
            };
            return RouteDecision {
                primary: EngineId::DirectHttp,
                fallback,
                capability: EngineCapability::DirectImage,
                reason: "Direct image URL routed to magic-byte-verified HTTP downloader".into(),
            };
        }

        if classify_url(&lower) == UrlContentKind::LiveStream {
            if registry.is_available(EngineId::Streamlink) {
                return RouteDecision {
                    primary: EngineId::Streamlink,
                    fallback: Some(EngineId::YtDlp),
                    capability: EngineCapability::LiveStream,
                    reason: "Live stream routed to Streamlink with yt-dlp fallback".into(),
                };
            }
            return RouteDecision {
                primary: EngineId::YtDlp,
                fallback: None,
                capability: EngineCapability::LiveStream,
                reason: "Live stream routed to yt-dlp (MPEG-TS mode)".into(),
            };
        }

        if lower.contains("instagram.com/p/") && lower.contains("img_index=") {
            if registry.is_available(EngineId::GalleryDl) {
                return RouteDecision {
                    primary: EngineId::GalleryDl,
                    fallback: Some(EngineId::YtDlp),
                    capability: EngineCapability::ImageGallery,
                    reason: "Image post routed to gallery-dl with yt-dlp fallback".into(),
                };
            }
            return RouteDecision {
                primary: EngineId::YtDlp,
                fallback: None,
                capability: EngineCapability::ImageGallery,
                reason: "gallery-dl not installed; using yt-dlp (video/reel extraction only)"
                    .into(),
            };
        }

        let is_direct_file = [".mp4", ".mkv", ".webm", ".mp3", ".m4a", ".wav", ".flac"]
            .iter()
            .any(|ext| {
                lower
                    .split(['?', '#'])
                    .next()
                    .unwrap_or(&lower)
                    .ends_with(ext)
            });
        if is_direct_file {
            if registry.is_available(EngineId::Aria2) {
                return RouteDecision {
                    primary: EngineId::Aria2,
                    fallback: Some(EngineId::DirectHttp),
                    capability: EngineCapability::Download,
                    reason: "Direct media URL routed to optional aria2 with HTTP fallback".into(),
                };
            }
            return RouteDecision {
                primary: EngineId::DirectHttp,
                fallback: Some(EngineId::YtDlp),
                capability: EngineCapability::Download,
                reason: "Direct media URL routed to streaming HTTP downloader".into(),
            };
        }

        RouteDecision {
            primary: EngineId::YtDlp,
            fallback: None,
            capability: EngineCapability::Download,
            reason: "Supported web media URL routed to yt-dlp".into(),
        }
    }

    pub fn missing_status(id: EngineId, message: &str) -> EngineStatus {
        EngineStatus {
            id,
            health: ProviderHealth::Missing,
            path: None,
            version: crate::engines::traits::ProviderVersion {
                installed: None,
                latest: None,
                source: "none".into(),
            },
            capabilities: Vec::new(),
            message: message.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engines::traits::ProviderVersion;

    fn ready(id: EngineId) -> EngineStatus {
        EngineStatus {
            id,
            health: ProviderHealth::Ready,
            path: Some(std::path::PathBuf::from(id.as_str())),
            version: ProviderVersion {
                installed: Some("1.0".into()),
                latest: None,
                source: "test".into(),
            },
            capabilities: Vec::new(),
            message: "ready".into(),
        }
    }

    #[test]
    fn routes_direct_images_live_and_galleries() {
        let mut reg = EngineRegistry::new();
        reg.register(ready(EngineId::YtDlp));
        reg.register(ready(EngineId::Streamlink));
        reg.register(ready(EngineId::GalleryDl));
        reg.register(ready(EngineId::Aria2));

        let img = EngineRouter::route_url("https://cdn.example.com/pic.png?w=1200", &reg);
        assert_eq!(img.primary, EngineId::DirectHttp);

        let live = EngineRouter::route_url("https://www.twitch.tv/somechannel", &reg);
        assert_eq!(live.primary, EngineId::Streamlink);
        assert_eq!(live.fallback, Some(EngineId::YtDlp));

        let ig = EngineRouter::route_url("https://www.instagram.com/p/abc/?img_index=2", &reg);
        assert_eq!(ig.primary, EngineId::GalleryDl);

        let file = EngineRouter::route_url("https://cdn.example.com/video.mp4", &reg);
        assert_eq!(file.primary, EngineId::Aria2);

        let yt = EngineRouter::route_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ", &reg);
        assert_eq!(yt.primary, EngineId::YtDlp);
    }

    #[test]
    fn player_preference_prefers_mpv_then_vlc() {
        let mut reg = EngineRegistry::new();
        assert_eq!(reg.preferred_player(), None);
        reg.register(ready(EngineId::Vlc));
        assert_eq!(reg.preferred_player(), Some(EngineId::Vlc));
        reg.register(ready(EngineId::Mpv));
        assert_eq!(reg.preferred_player(), Some(EngineId::Mpv));
    }
}
