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
}
