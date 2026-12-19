//! Settings persistence: JSON snapshot of [`AppSettings`] inside SQLite.

use crate::error::Result;
use crate::models::AppSettings;
use crate::storage::database::Database;

pub const SETTINGS_KEY: &str = "app_settings";

/// Load settings, falling back to defaults when absent or corrupt.
pub fn load(db: &Database) -> AppSettings {
    match db.get_setting(SETTINGS_KEY) {
        Ok(Some(json)) => serde_json::from_str(&json).unwrap_or_default(),
        _ => AppSettings::default(),
    }
}

/// Persist settings.
pub fn save(db: &Database, settings: &AppSettings) -> Result<()> {
    db.set_setting(SETTINGS_KEY, &serde_json::to_string(settings)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_with_defaults() {
        let db = Database::open_in_memory().unwrap();
        assert_eq!(load(&db).max_concurrent, 3);
        let mut s = load(&db);
        s.max_concurrent = 7;
        s.rate_limit = "5M".into();
        save(&db, &s).unwrap();
        let again = load(&db);
        assert_eq!(again.max_concurrent, 7);
        assert_eq!(again.rate_limit, "5M");
    }
}
