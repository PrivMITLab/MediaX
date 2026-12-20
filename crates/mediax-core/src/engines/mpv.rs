//! Primary MPV playback engine integration via JSON IPC (`--input-ipc-server`).
//!
//! Avoids brittle Windows `libmpv` FFI/import-lib coupling while exposing full
//! playback controls (play/pause, seek, volume, mute, speed, subtitles, audio
//! tracks, playlist navigation, position/duration queries).

use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::PathBuf;

/// Platform-appropriate IPC endpoint for one MediaX-launched `mpv` instance.
pub fn mpv_ipc_endpoint(pid: u32) -> String {
    if cfg!(windows) {
        format!(r"\\.\pipe\mediax-mpv-{}", pid)
    } else {
        format!("/tmp/mediax-mpv-{}.sock", pid)
    }
}

/// Detect `mpv` in managed component directories, `PATH`, or common Windows locations.
pub fn find_mpv(extra_dirs: &[PathBuf]) -> Option<PathBuf> {
    let exe_name = if cfg!(windows) { "mpv.exe" } else { "mpv" };
    for dir in extra_dirs {
        let candidate = dir.join(exe_name);
        if candidate.is_file() {
            return Some(candidate);
        }
        let nested = dir.join("mpv").join(exe_name);
        if nested.is_file() {
            return Some(nested);
        }
    }
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join(exe_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    #[cfg(windows)]
    {
        for p in [
            r"C:\Program Files\mpv\mpv.exe",
            r"C:\Program Files\MPV Player\mpv.exe",
        ] {
            let path = std::path::Path::new(p);
            if path.is_file() {
                return Some(path.to_path_buf());
            }
        }
    }
    None
}

/// High-level commands sent over MPV JSON IPC.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MpvIpcCommand {
    LoadFile(String),
    SetPaused(bool),
    TogglePause,
    SeekRelative(f64),
    SeekAbsolute(f64),
    SetVolume(f64),
    SetMuted(bool),
    SetSpeed(f64),
    SetSubtitleTrack(i64),
    SetAudioTrack(i64),
    PlaylistNext,
    PlaylistPrev,
    GetPosition,
    GetDuration,
    Quit,
}

impl MpvIpcCommand {
    /// Serialize into one newline-terminated JSON IPC payload.
    pub fn to_json_line(&self) -> String {
        let value = match self {
            MpvIpcCommand::LoadFile(target) => json!({ "command": ["loadfile", target] }),
            MpvIpcCommand::SetPaused(p) => json!({ "command": ["set_property", "pause", p] }),
            MpvIpcCommand::TogglePause => json!({ "command": ["cycle", "pause"] }),
            MpvIpcCommand::SeekRelative(secs) => {
                json!({ "command": ["seek", secs, "relative"] })
            }
            MpvIpcCommand::SeekAbsolute(secs) => {
                json!({ "command": ["seek", secs, "absolute"] })
            }
            MpvIpcCommand::SetVolume(vol) => {
                json!({ "command": ["set_property", "volume", vol.clamp(0.0, 150.0)] })
            }
            MpvIpcCommand::SetMuted(m) => json!({ "command": ["set_property", "mute", m] }),
            MpvIpcCommand::SetSpeed(s) => {
                json!({ "command": ["set_property", "speed", s.clamp(0.25, 4.0)] })
            }
            MpvIpcCommand::SetSubtitleTrack(sid) => {
                json!({ "command": ["set_property", "sid", sid] })
            }
            MpvIpcCommand::SetAudioTrack(aid) => {
                json!({ "command": ["set_property", "aid", aid] })
            }
            MpvIpcCommand::PlaylistNext => json!({ "command": ["playlist-next"] }),
            MpvIpcCommand::PlaylistPrev => json!({ "command": ["playlist-prev"] }),
            MpvIpcCommand::GetPosition => json!({ "command": ["get_property", "time-pos"] }),
            MpvIpcCommand::GetDuration => json!({ "command": ["get_property", "duration"] }),
            MpvIpcCommand::Quit => json!({ "command": ["quit"] }),
        };
        format!("{}\n", value)
    }
}

/// Build safe `mpv` launch arguments (no shell string concatenation).
pub fn mpv_launch_args(ipc_endpoint: &str, media_target: &str, start_paused: bool) -> Vec<String> {
    let mut args = vec![
        format!("--input-ipc-server={}", ipc_endpoint),
        "--force-window=yes".to_string(),
        "--keep-open=yes".to_string(),
    ];
    if start_paused {
        args.push("--pause=yes".to_string());
    }
    args.push("--".to_string());
    args.push(media_target.to_string());
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_ipc_commands_cleanly() {
        let seek = MpvIpcCommand::SeekRelative(10.0).to_json_line();
        assert!(seek.contains("\"seek\""));
        assert!(seek.contains("\"relative\""));
        assert!(seek.ends_with('\n'));

        let vol = MpvIpcCommand::SetVolume(250.0).to_json_line();
        assert!(vol.contains("150.0"));

        let args = mpv_launch_args("pipe", "movie.mkv", true);
        assert!(args.contains(&"--input-ipc-server=pipe".to_string()));
        assert!(args.contains(&"--pause=yes".to_string()));
        assert!(args.contains(&"--".to_string()));
    }
}
