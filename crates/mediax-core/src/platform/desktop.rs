//! Cross-platform dispatch for the platform adapters.
//!
//! Each `*_os()` function selects the OS-specific implementation. Android
//! exposes its own API (see `android.rs`) and is not routed through here.

use crate::error::{MediaxError, Result};
use std::path::PathBuf;

#[cfg(target_os = "windows")]
pub use crate::platform::windows as native;

#[cfg(target_os = "linux")]
pub use crate::platform::linux as native;

#[cfg(target_os = "macos")]
pub use crate::platform::macos as native;

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
pub use crate::platform::fallback as native;

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
mod fallback {
    use crate::error::{MediaxError, Result};
    use std::path::PathBuf;

    pub fn app_data_dir() -> Result<PathBuf> {
        Err(MediaxError::Other(
            "no platform adapter for this OS; use the Android adapter directly".into(),
        ))
    }

    pub fn default_download_dir() -> Result<PathBuf> {
        app_data_dir()
    }

    pub fn log_dir() -> Result<PathBuf> {
        app_data_dir()
    }
}

/// Per-user application data directory (current platform).
pub fn app_data_dir() -> Result<PathBuf> {
    native::app_data_dir()
}

/// Default download directory (e.g. the user's Videos folder).
pub fn default_download_dir() -> Result<PathBuf> {
    native::default_download_dir()
}

/// Directory for application log files.
pub fn log_dir() -> Result<PathBuf> {
    native::log_dir()
}

/// Human readable platform identifier for diagnostics.
pub fn platform_name() -> &'static str {
    std::env::consts::OS
}

/// Verify all required directories exist, creating them if needed.
pub fn ensure_app_dirs() -> Result<(PathBuf, PathBuf, PathBuf)> {
    let data = app_data_dir()?;
    let logs = log_dir()?;
    let bins = data.join("bin");
    for d in [&data, &logs, &bins] {
        std::fs::create_dir_all(d)?;
    }
    Ok((data, bins, logs))
}

/// Argument to reject on Android where a desktop feature is unavailable.
pub fn desktop_only_error(feature: &str) -> MediaxError {
    MediaxError::Other(format!(
        "{} is not available on this platform (desktop only)",
        feature
    ))
}

/// Locate an installed VLC player. Windows checks the standard install
/// locations; Unix checks well-known paths. Used as the preferred playback
/// backend for library and queue items.
pub fn find_vlc() -> Option<PathBuf> {
    if cfg!(target_os = "windows") {
        for var in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
            if let Ok(base) = std::env::var(var) {
                let cand = PathBuf::from(base)
                    .join("VideoLAN")
                    .join("VLC")
                    .join("vlc.exe");
                if cand.exists() {
                    return Some(cand);
                }
            }
        }
        None
    } else {
        for p in [
            "/usr/bin/vlc",
            "/usr/local/bin/vlc",
            "/snap/bin/vlc",
            "/app/bin/vlc",
        ] {
            let cand = PathBuf::from(p);
            if cand.exists() {
                return Some(cand);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_name_non_empty() {
        assert!(!platform_name().is_empty());
    }

    #[test]
    fn desktop_only_error_message() {
        let e = desktop_only_error("global hotkeys");
        assert!(e.to_string().contains("global hotkeys"));
    }
}
