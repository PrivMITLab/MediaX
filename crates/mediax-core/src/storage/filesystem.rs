//! Filesystem helpers: safe path handling and temp cleanup.

use crate::error::{MediaxError, Result};
use std::path::{Path, PathBuf};

/// Characters not allowed in output filenames on any supported platform.
const FORBIDDEN: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

/// Sanitize a user-visible title into a safe filename component.
pub fn sanitize_filename(name: &str) -> String {
    let mut out: String = name
        .chars()
        .map(|c| if FORBIDDEN.contains(&c) { '_' } else { c })
        .filter(|c| !c.is_control())
        .collect();
    // Trim leading dots and trailing spaces/dots (Windows restrictions).
    while out.starts_with('.') {
        out.remove(0);
    }
    while out.ends_with(' ') || out.ends_with('.') {
        out.pop();
    }
    // Windows reserved device names.
    let reserved = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    let stem = out.split('.').next().unwrap_or("").to_uppercase();
    if reserved.contains(&stem.as_str()) {
        out = format!("file_{}", out);
    }
    if out.is_empty() {
        out = "untitled".to_string();
    }
    // Cap length conservatively (255 bytes UTF-8 upper bound for ext4; NTFS
    // path limits make shorter safer).
    if out.len() > 180 {
        let mut cut = 180;
        while !out.is_char_boundary(cut) {
            cut -= 1;
        }
        out.truncate(cut);
    }
    out
}

/// Validate that a relative name stays inside `base` (no traversal),
/// returning the joined absolute path.
pub fn validate_output_path(base: &Path, relative: &str) -> Result<PathBuf> {
    if relative.contains("..") {
        return Err(MediaxError::InvalidPath(format!(
            "path traversal rejected: {}",
            relative
        )));
    }
    let abs = base.join(sanitize_filename(relative));
    let canonical_base = base.canonicalize().unwrap_or_else(|_| base.to_path_buf());
    // The joined path cannot escape the base because it contains no `..`
    // and no absolute component, but double-check.
    if abs.is_absolute() && !abs.starts_with(&canonical_base) && base.is_absolute() {
        return Err(MediaxError::InvalidPath(format!(
            "path escapes download directory: {}",
            relative
        )));
    }
    Ok(abs)
}

/// Guard before any FFmpeg/yt-dlp output: refuse to silently overwrite.
pub fn ensure_output_free(path: &Path) -> Result<()> {
    if path.exists() {
        return Err(MediaxError::OutputExists(
            path.to_string_lossy().to_string(),
        ));
    }
    Ok(())
}

/// Remove yt-dlp temporary artifacts (`.part`, `.ytdl`, `.part-Frag*`)
/// under `dir`. Returns the number of files removed.
pub fn cleanup_temp_files(dir: &Path) -> u64 {
    let mut removed = 0;
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let is_temp = name.ends_with(".part")
            || name.ends_with(".ytdl")
            || name.contains(".part-Frag")
            || name.ends_with(".tmp");
        if is_temp {
            if entry.path().is_dir() {
                let _ = std::fs::remove_dir_all(entry.path());
            } else {
                let _ = std::fs::remove_file(entry.path());
            }
            removed += 1;
            tracing::debug!(file = %name, "removed stale temp file");
        }
    }
    removed
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn sanitizes_filenames() {
        assert_eq!(sanitize_filename("My: Video? *bad*"), "My_ Video_ _bad_");
        assert_eq!(sanitize_filename("..hidden"), "hidden");
        assert_eq!(sanitize_filename(""), "untitled");
        assert_eq!(sanitize_filename("CON"), "file_CON");
        assert_eq!(sanitize_filename("normal.mp4"), "normal.mp4");
        assert_eq!(sanitize_filename("ends."), "ends");
    }

    #[test]
    fn rejects_traversal() {
        let base = Path::new("/tmp/downloads");
        assert!(validate_output_path(base, "../evil").is_err());
        assert!(validate_output_path(base, "a/../../evil").is_err());
        assert!(validate_output_path(base, "ok_name.mp4").is_ok());
    }

    #[test]
    fn output_exists_guard() {
        let dir = TempDir::new().unwrap();
        let f = dir.path().join("x.mp4");
        std::fs::write(&f, b"x").unwrap();
        assert!(ensure_output_free(&f).is_err());
        assert!(ensure_output_free(&dir.path().join("missing.mp4")).is_ok());
    }

    #[test]
    fn cleans_temp_files() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("v.mp4.part"), b"x").unwrap();
        std::fs::write(dir.path().join("v.mp4.part-Frag1"), b"x").unwrap();
        std::fs::write(dir.path().join("v.ytdl"), b"x").unwrap();
        std::fs::write(dir.path().join("done.mp4"), b"x").unwrap();
        assert_eq!(cleanup_temp_files(dir.path()), 3);
        assert!(dir.path().join("done.mp4").exists());
        assert_eq!(cleanup_temp_files(dir.path()), 0);
    }
}
