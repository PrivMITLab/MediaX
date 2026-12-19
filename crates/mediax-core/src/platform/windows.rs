//! Windows platform adapter (Windows 10 / 11, x64).

use crate::error::{Result, MediaxError};
use std::path::PathBuf;

/// `%APPDATA%\MediaX` (falls back to `%LOCALAPPDATA%`).
pub fn app_data_dir() -> Result<PathBuf> {
    let base = std::env::var("APPDATA")
        .or_else(|_| std::env::var("LOCALAPPDATA"))
        .map_err(|_| MediaxError::Other("APPDATA not set; not running in a user session".into()))?;
    Ok(PathBuf::from(base).join("MediaX"))
}

/// `Videos\MediaX` under the user profile.
pub fn default_download_dir() -> Result<PathBuf> {
    let profile =
        std::env::var("USERPROFILE").map_err(|_| MediaxError::Other("USERPROFILE not set".into()))?;
    Ok(PathBuf::from(profile)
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
    fn paths_are_absolute() {
        if std::env::var("APPDATA").is_ok() {
            assert!(app_data_dir().unwrap().is_absolute());
            assert!(log_dir().unwrap().ends_with("logs"));
        }
    }
}
