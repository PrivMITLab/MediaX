//! Smart folder tree organization for downloads across all yt-dlp sites.
//!
//! Resolves clean paths such as:
//! `<Downloads>/<Platform>/<Video|Audio|Images|Thumbnails|Playlists|Live|Subtitles>/`
//! with full ON/OFF control from [`AppSettings`].

use crate::core::platform_detector::platform_folder_name;
use crate::models::AppSettings;
use crate::storage::filesystem::sanitize_filename;
use std::path::{Path, PathBuf};

/// Media type subfolder used when `organize_by_type` is enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaCategory {
    Video,
    Audio,
    Images,
    Thumbnails,
    Playlists,
    Live,
    Subtitles,
    Programs,
    Compressed,
    Documents,
}

impl MediaCategory {
    pub fn folder_name(self) -> &'static str {
        match self {
            MediaCategory::Video => "Video",
            MediaCategory::Audio => "Audio",
            MediaCategory::Images => "Images",
            MediaCategory::Thumbnails => "Thumbnails",
            MediaCategory::Playlists => "Playlists",
            MediaCategory::Live => "Live",
            MediaCategory::Subtitles => "Subtitles",
            MediaCategory::Programs => "Programs",
            MediaCategory::Compressed => "Compressed",
            MediaCategory::Documents => "Documents",
        }
    }
}

/// Inputs used to resolve a safe organized destination folder.
#[derive(Debug, Clone, Default)]
pub struct FolderContext<'a> {
    pub url: &'a str,
    pub extractor: Option<&'a str>,
    pub channel: Option<&'a str>,
    pub playlist_title: Option<&'a str>,
    pub category: Option<MediaCategory>,
}

/// Current local-ish `YYYY-MM` stamp using UTC epoch seconds (no extra deps).
pub fn current_month_stamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Civil date conversion from Unix days (Howard Hinnant's algorithm).
    let z = (secs / 86_400) as i64 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{:04}-{:02}", year, m)
}

/// Resolve the destination directory under `base_dir` according to user settings.
pub fn resolve_output_dir(
    base_dir: &Path,
    settings: &AppSettings,
    ctx: &FolderContext<'_>,
) -> PathBuf {
    let mut dir = base_dir.to_path_buf();

    if settings.organize_by_platform {
        let plat = platform_folder_name(ctx.url, ctx.extractor);
        dir = dir.join(sanitize_filename(&plat));
    }

    if settings.organize_by_type {
        if let Some(cat) = ctx.category {
            dir = dir.join(cat.folder_name());
        }
    }

    if settings.organize_by_playlist {
        if let Some(pl) = ctx.playlist_title.map(str::trim).filter(|s| !s.is_empty()) {
            dir = dir.join(sanitize_filename(pl));
        }
    }

    if settings.organize_by_channel {
        if let Some(ch) = ctx.channel.map(str::trim).filter(|s| !s.is_empty()) {
            dir = dir.join(sanitize_filename(ch));
        }
    }

    if settings.organize_by_date {
        dir = dir.join(current_month_stamp());
    }

    dir
}

/// Build a readable live preview showing where future downloads will be saved.
pub fn preview_tree(base_dir: &str, settings: &AppSettings) -> String {
    let base = Path::new(if base_dir.trim().is_empty() {
        "Downloads"
    } else {
        base_dir.trim()
    });
    let yt_vid = resolve_output_dir(
        base,
        settings,
        &FolderContext {
            url: "https://youtube.com/watch?v=abc",
            extractor: Some("youtube"),
            channel: Some("Channel"),
            playlist_title: None,
            category: Some(MediaCategory::Video),
        },
    );
    let yt_aud = resolve_output_dir(
        base,
        settings,
        &FolderContext {
            url: "https://youtube.com/watch?v=abc",
            extractor: Some("youtube"),
            channel: Some("Channel"),
            playlist_title: None,
            category: Some(MediaCategory::Audio),
        },
    );
    let yt_thumb = resolve_output_dir(
        base,
        settings,
        &FolderContext {
            url: "https://youtube.com/watch?v=abc",
            extractor: Some("youtube"),
            channel: Some("Channel"),
            playlist_title: None,
            category: Some(MediaCategory::Thumbnails),
        },
    );
    let pin_img = resolve_output_dir(
        base,
        settings,
        &FolderContext {
            url: "https://pin.it/5YcxLpT7U",
            extractor: Some("pinterest"),
            channel: Some("Creator"),
            playlist_title: None,
            category: Some(MediaCategory::Images),
        },
    );
    let pl_vid = resolve_output_dir(
        base,
        settings,
        &FolderContext {
            url: "https://youtube.com/playlist?list=PL123",
            extractor: Some("youtube:tab"),
            channel: Some("Channel"),
            playlist_title: Some("My Playlist"),
            category: Some(MediaCategory::Playlists),
        },
    );
    format!(
        "Video:     {}\nAudio:     {}\nThumbnail: {}\nImage:     {}\nPlaylist:  {}",
        yt_vid.display(),
        yt_aud.display(),
        yt_thumb.display(),
        pin_img.display(),
        pl_vid.display(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn organizes_youtube_by_platform_and_type() {
        let s = AppSettings::default();
        let base = Path::new("/dl");
        let vid = resolve_output_dir(
            base,
            &s,
            &FolderContext {
                url: "https://youtu.be/abc",
                extractor: Some("youtube"),
                category: Some(MediaCategory::Video),
                ..Default::default()
            },
        );
        let aud = resolve_output_dir(
            base,
            &s,
            &FolderContext {
                url: "https://youtu.be/abc",
                extractor: Some("youtube"),
                category: Some(MediaCategory::Audio),
                ..Default::default()
            },
        );
        let thumb = resolve_output_dir(
            base,
            &s,
            &FolderContext {
                url: "https://youtu.be/abc",
                extractor: Some("youtube"),
                category: Some(MediaCategory::Thumbnails),
                ..Default::default()
            },
        );
        assert_eq!(vid, Path::new("/dl/YouTube/Video"));
        assert_eq!(aud, Path::new("/dl/YouTube/Audio"));
        assert_eq!(thumb, Path::new("/dl/YouTube/Thumbnails"));
    }

    #[test]
    fn handles_any_ytdlp_extractor_and_normalizes_suffix() {
        let s = AppSettings::default();
        let base = Path::new("/dl");
        let pl = resolve_output_dir(
            base,
            &s,
            &FolderContext {
                url: "https://youtube.com/playlist?list=1",
                extractor: Some("youtube:tab"),
                playlist_title: Some("Best: Songs*"),
                category: Some(MediaCategory::Playlists),
                ..Default::default()
            },
        );
        assert_eq!(pl, Path::new("/dl/YouTube/Playlists/Best_ Songs_"));

        let pin = resolve_output_dir(
            base,
            &s,
            &FolderContext {
                url: "https://pin.it/5YcxLpT7U",
                extractor: None,
                category: Some(MediaCategory::Images),
                ..Default::default()
            },
        );
        assert_eq!(pin, Path::new("/dl/Pinterest/Images"));

        let other = resolve_output_dir(
            base,
            &s,
            &FolderContext {
                url: "https://rumble.com/v123",
                extractor: Some("rumble"),
                category: Some(MediaCategory::Video),
                ..Default::default()
            },
        );
        assert_eq!(other, Path::new("/dl/Rumble/Video"));
    }

    #[test]
    fn flat_mode_when_all_toggles_off() {
        let s = AppSettings {
            organize_by_platform: false,
            organize_by_type: false,
            organize_by_playlist: false,
            organize_by_channel: false,
            organize_by_date: false,
            ..Default::default()
        };
        let out = resolve_output_dir(
            Path::new("/dl"),
            &s,
            &FolderContext {
                url: "https://youtube.com/watch?v=1",
                extractor: Some("youtube"),
                category: Some(MediaCategory::Video),
                ..Default::default()
            },
        );
        assert_eq!(out, Path::new("/dl"));
    }

    #[test]
    fn channel_and_date_subfolders_work() {
        let s = AppSettings {
            organize_by_channel: true,
            organize_by_date: true,
            ..Default::default()
        };
        let out = resolve_output_dir(
            Path::new("/dl"),
            &s,
            &FolderContext {
                url: "https://instagram.com/reel/1",
                extractor: Some("instagram"),
                channel: Some("Creator Name"),
                category: Some(MediaCategory::Video),
                ..Default::default()
            },
        );
        let month = current_month_stamp();
        assert_eq!(
            out,
            Path::new("/dl")
                .join("Instagram")
                .join("Video")
                .join("Creator Name")
                .join(month)
        );
    }

    #[test]
    fn preview_contains_expected_lines() {
        let p = preview_tree("Downloads", &AppSettings::default());
        assert!(p.contains("YouTube"));
        assert!(p.contains("Pinterest"));
        assert!(p.contains("Playlists"));
    }
}
