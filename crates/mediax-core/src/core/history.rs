//! History facade combining the database with filesystem helpers
//! (open-location checks, re-download support).

pub use crate::storage::database::{Database, HistoryEntry, HistoryOrder};

/// Actions the UI can perform on a history entry.
#[derive(Debug, Clone, PartialEq)]
pub enum HistoryAction {
    OpenFile,
    OpenFolder,
    CopyUrl,
    ReDownload,
    Delete,
}

/// Resolve the folder that contains a history entry's file.
pub fn parent_folder(entry: &HistoryEntry) -> Option<String> {
    let path = std::path::Path::new(&entry.file_path);
    if entry.file_path.is_empty() || !path.exists() {
        return None;
    }
    path.parent().map(|p| p.to_string_lossy().to_string())
}

/// Verify the file of an entry still exists (used to gray out "open").
pub fn file_exists(entry: &HistoryEntry) -> bool {
    !entry.file_path.is_empty() && std::path::Path::new(&entry.file_path).exists()
}

/// Try to locate a history entry's file, falling back to the download
/// directory. Old entries recorded broken/relative paths; if the file with
/// the same name now lives in the configured download folder, it is
/// considered found (and the resolved absolute path is returned).
pub fn resolve_file(entry: &HistoryEntry, download_dir: &str) -> Option<String> {
    if entry.file_path.is_empty() {
        return None;
    }
    let p = std::path::Path::new(&entry.file_path);
    if p.exists() {
        return Some(entry.file_path.clone());
    }
    let name = p.file_name()?.to_string_lossy().to_string();
    if name.is_empty() || download_dir.is_empty() {
        return None;
    }
    let cand = std::path::Path::new(download_dir).join(&name);
    if cand.exists() {
        Some(cand.to_string_lossy().to_string())
    } else {
        None
    }
}

/// Readable local date-time label for history rows ("19 Dec 2026, 09:31 AM").
/// Accepts the RFC-3339 timestamps stored in SQLite; falls back to the raw
/// string when parsing fails.
pub fn friendly_date(rfc3339: &str) -> String {
    use chrono::{DateTime, Local};
    match DateTime::parse_from_rfc3339(rfc3339) {
        Ok(dt) => {
            let local: DateTime<Local> = dt.with_timezone(&Local);
            local.format("%d %b %Y, %I:%M %p").to_string()
        }
        Err(_) => rfc3339.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_files_report_absent() {
        let e = HistoryEntry {
            file_path: "/definitely/not/here.mp4".into(),
            ..Default::default()
        };
        assert!(!file_exists(&e));
        assert!(parent_folder(&e).is_none());
    }

    #[test]
    fn resolve_file_falls_back_to_download_dir() {
        let dir = tempfile::tempdir().expect("tmp");
        let name = "Video [abc].mp4";
        std::fs::write(dir.path().join(name), b"x").expect("write");
        let e = HistoryEntry {
            // Broken relative path (old bug) — only the file name matters.
            file_path: format!("some/broken/location/{}", name),
            ..Default::default()
        };
        let resolved = resolve_file(&e, dir.path().to_str().unwrap());
        assert!(resolved.is_some());
        assert!(resolved.unwrap().ends_with(name));
        // Truly missing stays missing.
        let e2 = HistoryEntry {
            file_path: "no/such/other.mp4".into(),
            ..Default::default()
        };
        assert!(resolve_file(&e2, dir.path().to_str().unwrap()).is_none());
    }

    #[test]
    fn friendly_date_formats_locally() {
        let s = friendly_date("2026-12-19T04:31:48Z");
        // Format is "DD Mon YYYY, HH:MM AM/PM" in the machine's local time.
        assert_eq!(s.len(), 21, "got: {}", s);
        assert!(s.ends_with(" AM") || s.ends_with(" PM"), "got: {}", s);
        assert!(s.contains("Dec 2026"), "got: {}", s);
        assert!(friendly_date("not-a-date").contains("not-a-date"));
    }
}
