//! Android platform adapter.
//!
//! On Android the GUI is a Slint Activity inside the Gradle app
//! (`android/` project) and downloads run through a dedicated adapter:
//!
//! - yt-dlp is executed through the Chaquopy-embedded CPython runtime
//!   (see `android/app/src/main/java/.../PythonBridge.kt`); the Rust core
//!   receives parsed progress over a JNI callback and a PID-based cancel.
//! - FFmpeg runs from a bundled per-ABI static binary in `jniLibs`.
//!
//! Storage uses app-private external storage plus SAF pickers for the
//! user-visible save location. This module only exposes the pieces the
//! Rust core needs; the JVM side provides the real directories.

use crate::error::{MediaxError, Result};
use std::path::PathBuf;

/// App-private external files dir, provided by the JVM side via JNI and
/// exported as an environment variable by the Android runtime glue.
pub fn app_data_dir() -> Result<PathBuf> {
    std::env::var("MEDIAX_ANDROID_DATA_DIR")
        .map(PathBuf::from)
        .map_err(|_| {
            MediaxError::Other(
                "MEDIAX_ANDROID_DATA_DIR not set; the Android runtime glue must export it".into(),
            )
        })
}

/// User-chosen SAF tree or app-private downloads dir.
pub fn default_download_dir() -> Result<PathBuf> {
    std::env::var("MEDIAX_ANDROID_DOWNLOAD_DIR")
        .map(PathBuf::from)
        .map_err(|_| {
            MediaxError::Other(
                "MEDIAX_ANDROID_DOWNLOAD_DIR not set; falling back to SAF selection".into(),
            )
        })
}

pub fn log_dir() -> Result<PathBuf> {
    Ok(app_data_dir()?.join("logs"))
}

/// Features that are intentionally unavailable on Android. The UI must
/// disable them and show the reason.
pub const ANDROID_UNAVAILABLE_FEATURES: [&str; 3] = [
    // yt-dlp --console-title has no console; harmless but pointless.
    "console-title",
    // Desktop shell integration (Start menu / open containing folder via explorer).
    "shell-integration",
    // Registering file associations.
    "file-associations",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn android_feature_list_is_stable() {
        assert_eq!(ANDROID_UNAVAILABLE_FEATURES.len(), 3);
    }
}
