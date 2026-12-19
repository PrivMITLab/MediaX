//! macOS platform adapter.

use crate::error::{Result, MediaxError};
use std::path::PathBuf;

/// `~/Library/Application Support/MediaX`.
pub fn app_data_dir() -> Result<PathBuf> {
    let home = std::env::var("HOME").map_err(|_| MediaxError::Other("HOME not set".into()))?;
    Ok(PathBuf::from(home).join("Library/Application Support/MediaX"))
}

pub fn default_download_dir() -> Result<PathBuf> {
    let home = std::env::var("HOME").map_err(|_| MediaxError::Other("HOME not set".into()))?;
    Ok(PathBuf::from(home).join("Movies/MediaX"))
}

pub fn log_dir() -> Result<PathBuf> {
    Ok(app_data_dir()?.join("logs"))
}
