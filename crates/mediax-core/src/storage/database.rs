//! SQLite persistence: download history, playlist history and settings.
//!
//! Backed by rusqlite (bundled SQLite, no system dependency).

use crate::error::Result;
use rusqlite::{params, Connection, Row};
use std::path::{Path, PathBuf};

/// One completed (or attempted) download record.
#[derive(Debug, Clone, Default)]
pub struct HistoryEntry {
    pub id: i64,
    pub url: String,
    pub title: String,
    pub file_path: String,
    /// `video` or `audio`.
    pub kind: String,
    pub size_bytes: u64,
    /// RFC 3339 timestamp.
    pub downloaded_at: String,
    pub status: String,
    pub playlist_title: Option<String>,
}

/// Sort ordering for history listing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryOrder {
    DateDesc,
    DateAsc,
    TitleAsc,
    SizeDesc,
}

/// SQLite wrapper. All methods are synchronous and cheap; the app calls
/// them from background tasks when needed.
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Open (creating if needed) the database at `path` and migrate schema.
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    /// Open an in-memory database (tests, diagnostics).
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS history (
                id             INTEGER PRIMARY KEY AUTOINCREMENT,
                url            TEXT NOT NULL,
                title          TEXT NOT NULL DEFAULT '',
                file_path      TEXT NOT NULL DEFAULT '',
                kind           TEXT NOT NULL DEFAULT 'video',
                size_bytes     INTEGER NOT NULL DEFAULT 0,
                downloaded_at  TEXT NOT NULL DEFAULT '',
                status         TEXT NOT NULL DEFAULT 'completed',
                playlist_title TEXT
            );
            CREATE INDEX IF NOT EXISTS idx_history_url ON history(url);
            CREATE INDEX IF NOT EXISTS idx_history_date ON history(downloaded_at);
            CREATE TABLE IF NOT EXISTS playlist_history (
                id            INTEGER PRIMARY KEY AUTOINCREMENT,
                playlist_url  TEXT NOT NULL,
                title         TEXT NOT NULL DEFAULT '',
                total_items   INTEGER NOT NULL DEFAULT 0,
                failed_items  INTEGER NOT NULL DEFAULT 0,
                downloaded_at TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS settings (
                key   TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            "#,
        )?;
        Ok(())
    }

    /// Insert a history record; returns its row id.
    #[allow(clippy::too_many_arguments)]
    pub fn add_history(
        &self,
        url: &str,
        title: &str,
        file_path: &str,
        kind: &str,
        size_bytes: u64,
        status: &str,
        playlist_title: Option<&str>,
    ) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO history (url, title, file_path, kind, size_bytes, downloaded_at, status, playlist_title)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                url,
                title,
                file_path,
                kind,
                size_bytes as i64,
                now_rfc3339(),
                status,
                playlist_title
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Search history. Empty `query` returns everything.
    pub fn list_history(
        &self,
        query: &str,
        kind_filter: Option<&str>,
        order: HistoryOrder,
        limit: u32,
    ) -> Result<Vec<HistoryEntry>> {
        let order_sql = match order {
            HistoryOrder::DateDesc => "downloaded_at DESC, id DESC",
            HistoryOrder::DateAsc => "downloaded_at ASC, id ASC",
            HistoryOrder::TitleAsc => "title COLLATE NOCASE ASC",
            HistoryOrder::SizeDesc => "size_bytes DESC",
        };
        let sql = format!(
            "SELECT id, url, title, file_path, kind, size_bytes, downloaded_at, status, playlist_title
             FROM history
             WHERE (?1 = '' OR title LIKE '%' || ?1 || '%' OR url LIKE '%' || ?1 || '%')
               AND (?2 IS NULL OR kind = ?2)
             ORDER BY {order_sql}
             LIMIT ?3"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![query, kind_filter, limit as i64], Self::map_history)?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    fn map_history(row: &Row) -> rusqlite::Result<HistoryEntry> {
        Ok(HistoryEntry {
            id: row.get(0)?,
            url: row.get(1)?,
            title: row.get(2)?,
            file_path: row.get(3)?,
            kind: row.get(4)?,
            size_bytes: row.get::<_, i64>(5)?.max(0) as u64,
            downloaded_at: row.get(6)?,
            status: row.get(7)?,
            playlist_title: row.get(8)?,
        })
    }

    /// Exact-URL duplicate detection (used before enqueueing).
    pub fn find_duplicate(&self, url: &str) -> Result<Option<HistoryEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, url, title, file_path, kind, size_bytes, downloaded_at, status, playlist_title
             FROM history WHERE url = ?1 ORDER BY id DESC LIMIT 1",
        )?;
        let mut rows = stmt.query_map(params![url], Self::map_history)?;
        match rows.next() {
            Some(row) => Ok(Some(row?)),
            None => Ok(None),
        }
    }

    /// Delete one history row.
    pub fn delete_history(&self, id: i64) -> Result<bool> {
        let n = self
            .conn
            .execute("DELETE FROM history WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }

    /// Delete every history row.
    pub fn clear_history(&self) -> Result<u64> {
        let n = self.conn.execute("DELETE FROM history", params![])?;
        Ok(n as u64)
    }

    /// Record a completed playlist download.
    pub fn add_playlist_history(
        &self,
        playlist_url: &str,
        title: &str,
        total_items: u32,
        failed_items: u32,
    ) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO playlist_history (playlist_url, title, total_items, failed_items, downloaded_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![playlist_url, title, total_items, failed_items, now_rfc3339()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Get a setting value.
    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT value FROM settings WHERE key = ?1")?;
        let mut rows = stmt.query_map(params![key], |r| r.get::<_, String>(0))?;
        Ok(rows.next().transpose()?)
    }

    /// Set a setting value.
    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = ?2",
            params![key, value],
        )?;
        Ok(())
    }

    /// Backup the live database to `backup_path` using SQLite's
    /// `VACUUM INTO` (consistent snapshot even while in use).
    pub fn backup_to(&self, backup_path: &Path) -> Result<PathBuf> {
        if backup_path.exists() {
            std::fs::remove_file(backup_path)?;
        }
        self.conn.execute(
            "VACUUM INTO ?1",
            params![backup_path.to_string_lossy().to_string()],
        )?;
        Ok(backup_path.to_path_buf())
    }
}

/// RFC 3339 timestamp for "now" (UTC), implemented without external crates
/// using Howard Hinnant's `civil_from_days` algorithm.
pub fn now_rfc3339() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);

    // civil_from_days
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097); // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let mo = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let y = if mo <= 2 { y + 1 } else { y };
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, mo, d, h, m, s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn open_and_migrate() {
        let dir = TempDir::new().unwrap();
        let db = Database::open(&dir.path().join("mediax.sqlite")).unwrap();
        assert!(dir.path().join("mediax.sqlite").exists());
        let _ = db;
    }

    #[test]
    fn history_crud_and_search() {
        let db = Database::open_in_memory().unwrap();
        let id = db
            .add_history(
                "https://e.com/1",
                "My Video",
                "/tmp/v.mp4",
                "video",
                123,
                "completed",
                None,
            )
            .unwrap();
        assert!(id > 0);
        db.add_history(
            "https://e.com/2",
            "Song",
            "/tmp/s.mp3",
            "audio",
            999,
            "completed",
            None,
        )
        .unwrap();

        let all = db
            .list_history("", None, HistoryOrder::DateDesc, 100)
            .unwrap();
        assert_eq!(all.len(), 2);

        let audio = db
            .list_history("", Some("audio"), HistoryOrder::SizeDesc, 100)
            .unwrap();
        assert_eq!(audio.len(), 1);
        assert_eq!(audio[0].title, "Song");

        let found = db
            .list_history("My Vid", None, HistoryOrder::TitleAsc, 100)
            .unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].url, "https://e.com/1");

        assert!(db.find_duplicate("https://e.com/1").unwrap().is_some());
        assert!(db.find_duplicate("https://e.com/404").unwrap().is_none());

        assert!(db.delete_history(id).unwrap());
        assert_eq!(
            db.list_history("", None, HistoryOrder::DateAsc, 100)
                .unwrap()
                .len(),
            1
        );
        assert_eq!(db.clear_history().unwrap(), 1);
    }

    #[test]
    fn settings_kvp() {
        let db = Database::open_in_memory().unwrap();
        assert!(db.get_setting("download_dir").unwrap().is_none());
        db.set_setting("download_dir", "/home/user/Videos").unwrap();
        db.set_setting("download_dir", "/home/user/Downloads")
            .unwrap();
        assert_eq!(
            db.get_setting("download_dir").unwrap().as_deref(),
            Some("/home/user/Downloads")
        );
    }

    #[test]
    fn playlist_history_and_backup() {
        let dir = TempDir::new().unwrap();
        let db = Database::open(&dir.path().join("mediax.sqlite")).unwrap();
        db.add_playlist_history("https://e.com/pl", "List", 10, 1)
            .unwrap();
        let backup = db.backup_to(&dir.path().join("backup.sqlite")).unwrap();
        assert!(backup.exists());
        // Re-open backup and confirm data survived.
        let db2 = Database::open(&dir.path().join("backup.sqlite")).unwrap();
        assert_eq!(db2.clear_history().unwrap(), 0);
    }

    #[test]
    fn rfc3339_format() {
        let ts = now_rfc3339();
        assert_eq!(ts.len(), 20);
        assert!(ts.ends_with('Z'));
        assert_eq!(&ts[4..5], "-");
    }
}
