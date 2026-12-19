//! yt-dlp format selector strings.
//!
//! Selector grammar reference: https://github.com/yt-dlp/yt-dlp#format-selection
//! All strings here target formats the user actually asked for and fall
//! back gracefully when the requested quality is unavailable.

use crate::models::VideoInfo;

/// Standard resolution ladder, ascending.
pub const RESOLUTION_LADDER: [u32; 9] = [144, 240, 360, 480, 720, 1080, 1440, 2160, 4320];

/// Best available video + audio, capped at `max_height` when given.
pub fn best_video_audio(max_height: Option<u32>) -> String {
    match max_height {
        Some(h) => format!(
            "bestvideo[height<={h}]+bestaudio/best[height<={h}]/best",
            h = h
        ),
        None => "bestvideo*+bestaudio/best".to_string(),
    }
}

/// Single combined format (no merge needed).
pub fn best_combined(max_height: Option<u32>) -> String {
    match max_height {
        Some(h) => format!("best[height<={h}]/best"),
        None => "best".to_string(),
    }
}

/// Best video-only stream, for manual video+audio selection.
pub fn best_video_only(max_height: Option<u32>) -> String {
    match max_height {
        Some(h) => format!("bestvideo[height<={h}]/bestvideo"),
        None => "bestvideo".to_string(),
    }
}

/// Best audio-only stream.
pub fn best_audio_only() -> String {
    "bestaudio/best".to_string()
}

/// Select a specific format id directly.
pub fn by_format_id(id: &str) -> String {
    id.to_string()
}

/// Manual combination: `id1+id2` (video + audio) to be merged by FFmpeg.
pub fn manual_merge(video_id: &str, audio_id: Option<&str>) -> String {
    match audio_id {
        Some(a) => format!("{}+{}", video_id, a),
        None => video_id.to_string(),
    }
}

/// Resolutions actually present in the parsed metadata, descending.
/// Only qualities that exist at the source are returned; the UI must not
/// offer unavailable options.
pub fn available_resolutions(info: &VideoInfo) -> Vec<u32> {
    let mut heights: Vec<u32> = info
        .formats
        .iter()
        .filter_map(|f| f.height)
        .filter(|h| *h > 0)
        .map(|h| nearest_ladder(h as u32))
        .collect();
    heights.sort_unstable();
    heights.dedup();
    heights.reverse();
    heights
}

/// Map an arbitrary height to the closest standard ladder value.
pub fn nearest_ladder(height: u32) -> u32 {
    let mut best = RESOLUTION_LADDER[0];
    let mut best_diff = u32::MAX;
    for r in RESOLUTION_LADDER {
        let diff = r.abs_diff(height);
        if diff < best_diff {
            best_diff = diff;
            best = r;
        }
    }
    best
}

/// `1080p` label; above 2160 returns e.g. `4320p (8K)`.
pub fn resolution_label(height: u32) -> String {
    match height {
        2160 => "2160p (4K)".to_string(),
        4320 => "4320p (8K)".to_string(),
        h => format!("{}p", h),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{VideoFormat, VideoInfo};

    fn info_with_heights(heights: &[u64]) -> VideoInfo {
        VideoInfo {
            formats: heights
                .iter()
                .map(|h| VideoFormat {
                    format_id: format!("f{}", h),
                    vcodec: Some("avc1".into()),
                    acodec: Some("none".into()),
                    height: Some(*h),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn selector_strings() {
        assert_eq!(
            best_video_audio(Some(1080)),
            "bestvideo[height<=1080]+bestaudio/best[height<=1080]/best"
        );
        assert_eq!(best_video_audio(None), "bestvideo*+bestaudio/best");
        assert_eq!(best_combined(None), "best");
        assert_eq!(best_combined(Some(720)), "best[height<=720]/best");
        assert_eq!(
            best_video_only(Some(1440)),
            "bestvideo[height<=1440]/bestvideo"
        );
        assert_eq!(best_audio_only(), "bestaudio/best");
        assert_eq!(by_format_id("137+140"), "137+140");
        assert_eq!(manual_merge("137", Some("140")), "137+140");
        assert_eq!(manual_merge("137", None), "137");
    }

    #[test]
    fn available_resolutions_descending_and_laddered() {
        let info = info_with_heights(&[360, 720, 1080, 1078, 250, 4320]);
        let res = available_resolutions(&info);
        assert_eq!(res, vec![4320, 1080, 720, 360, 240]);
    }

    #[test]
    fn ladder_mapping() {
        assert_eq!(nearest_ladder(1080), 1080);
        assert_eq!(nearest_ladder(1078), 1080);
        assert_eq!(nearest_ladder(250), 240);
        assert_eq!(nearest_ladder(9999), 4320);
    }

    #[test]
    fn labels() {
        assert_eq!(resolution_label(1080), "1080p");
        assert_eq!(resolution_label(2160), "2160p (4K)");
        assert_eq!(resolution_label(4320), "4320p (8K)");
    }
}
