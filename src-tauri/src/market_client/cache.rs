use std::fs;
use std::path::Path;
use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension};
use serde::de::DeserializeOwned;
use serde::Serialize;

use super::MarketError;

const INIT_SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS cache_entries (
    cache_key TEXT PRIMARY KEY,
    payload_json TEXT NOT NULL,
    fetched_at_unix INTEGER NOT NULL
);
"#;

pub struct MarketCache {
    conn: Mutex<Connection>,
}

impl MarketCache {
    pub fn open(path: &Path) -> Result<Self, MarketError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|err| MarketError::Cache(format!("failed to create cache dir: {err}")))?;
        }
        let conn = Connection::open(path)
            .map_err(|err| MarketError::Cache(format!("failed to open sqlite cache: {err}")))?;
        Self::init(conn)
    }

    pub fn open_in_memory() -> Result<Self, MarketError> {
        let conn = Connection::open_in_memory()
            .map_err(|err| MarketError::Cache(format!("failed to open memory cache: {err}")))?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> Result<Self, MarketError> {
        conn.execute_batch(INIT_SCHEMA_SQL).map_err(|err| {
            MarketError::Cache(format!("failed to initialize cache schema: {err}"))
        })?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Reads a cached entry and returns `Some((value, is_stale))` when present.
    pub fn get<T: DeserializeOwned>(
        &self,
        key: &str,
        now_unix: u64,
        ttl_seconds: u64,
    ) -> Result<Option<(T, bool)>, MarketError> {
        let guard = self
            .conn
            .lock()
            .map_err(|_| MarketError::Cache("cache mutex poisoned".to_string()))?;

        let row: Option<(String, i64)> = guard
            .query_row(
                "SELECT payload_json, fetched_at_unix FROM cache_entries WHERE cache_key = ?1",
                params![key],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|err| MarketError::Cache(format!("cache read failed: {err}")))?;

        let Some((payload_json, fetched_at_raw)) = row else {
            return Ok(None);
        };

        let fetched_at = fetched_at_raw.max(0) as u64;
        let age = now_unix.saturating_sub(fetched_at);
        let is_stale = age >= ttl_seconds;

        let value = serde_json::from_str::<T>(&payload_json)
            .map_err(|err| MarketError::Decode(format!("cached entry decode failed: {err}")))?;

        Ok(Some((value, is_stale)))
    }

    pub fn set<T: Serialize>(
        &self,
        key: &str,
        value: &T,
        now_unix: u64,
    ) -> Result<(), MarketError> {
        let payload_json = serde_json::to_string(value)
            .map_err(|err| MarketError::Cache(format!("cache encode failed: {err}")))?;

        let guard = self
            .conn
            .lock()
            .map_err(|_| MarketError::Cache("cache mutex poisoned".to_string()))?;

        guard
            .execute(
                "INSERT INTO cache_entries (cache_key, payload_json, fetched_at_unix)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(cache_key) DO UPDATE SET
                   payload_json = excluded.payload_json,
                   fetched_at_unix = excluded.fetched_at_unix",
                params![key, payload_json, now_unix as i64],
            )
            .map_err(|err| MarketError::Cache(format!("cache write failed: {err}")))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_returns_fresh_then_stale_after_ttl_and_overwrites() {
        let cache = MarketCache::open_in_memory().expect("open memory cache");

        let empty: Option<(Vec<String>, bool)> = cache.get("leagues", 1000, 60).expect("get empty");
        assert!(empty.is_none());

        cache
            .set("leagues", &vec!["Standard".to_string()], 1000)
            .expect("set leagues");

        let (fresh, stale) = cache
            .get::<Vec<String>>("leagues", 1059, 60)
            .expect("get fresh")
            .expect("must exist");
        assert_eq!(fresh, vec!["Standard".to_string()]);
        assert!(!stale);

        let (expired, stale_after) = cache
            .get::<Vec<String>>("leagues", 1060, 60)
            .expect("get expired")
            .expect("must exist");
        assert_eq!(expired, vec!["Standard".to_string()]);
        assert!(stale_after);

        cache
            .set("leagues", &vec!["Hardcore".to_string()], 1070)
            .expect("overwrite leagues");

        let (updated, stale_updated) = cache
            .get::<Vec<String>>("leagues", 1080, 60)
            .expect("get updated")
            .expect("must exist");
        assert_eq!(updated, vec!["Hardcore".to_string()]);
        assert!(!stale_updated);
    }
}
