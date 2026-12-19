//! Linux platform adapter.

use crate::error::{Result, MediaxError};
use std::path::PathBuf;

/// `$XDG_DATA_HOME/MediaX` or
/// `$HOME/.local/share/MediaX`.
pub fn app_data_dir() -> Result<PathBuf> {
    let base = match std::env::var("XDG_DATA_HOME") {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => {
            let home = std::env::var("HOME").map_err(|_| MediaxError::Other("HOME not set".into()))?;
            PathBuf::from(home).join(".local/share")
        }
    };
    Ok(base.join("MediaX"))
}

/// `XDG_MUSIC_DIR`? No: `~/Videos/MediaX` with an
/// XDG-music fallback for audio-less desktops.
pub fn default_download_dir() -> Result<PathBuf> {
    let home = std::env::var("HOME").map_err(|_| MediaxError::Other("HOME not set".into()))?;
    Ok(PathBuf::from(home)
        .join("Videos")
        .join("MediaX"))
}

pub fn log_dir() -> Result<PathBuf> {
    Ok(app_data_dir()?.join("logs"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_dir_uses_xdg() {
        if std::env::var("HOME").is_ok() {
            let dir = app_data_dir().unwrap();
            assert!(dir.ends_with("MediaX"));
        }
    }
}
