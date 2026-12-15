//! Non-secret application settings share the table created by the source migration.
use super::{repo, Store};
use crate::domain::{now_iso, CoreErrorCode};
use rusqlite::OptionalExtension;

pub fn read(store: &Store, key: &str) -> Result<Option<String>, CoreErrorCode> {
    let conn = store.conn();
    // A DB opened read-only after a failed migration may predate the settings table.
    if !repo::has_table(conn, "setting").map_err(internal)? {
        return Ok(None);
    }
    conn.query_row("SELECT value FROM setting WHERE key = ?1", [key], |r| {
        r.get(0)
    })
    .optional()
    .map_err(internal)
}

pub fn write(store: &Store, key: &str, value: &str) -> Result<(), CoreErrorCode> {
    if store.read_only_reason().is_some() {
        return Err(CoreErrorCode::Internal);
    }
    store
        .conn()
        .execute(
            "INSERT INTO setting (key, value, updated_at) VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at
         WHERE setting.value <> excluded.value",
            (key, value, now_iso()),
        )
        .map_err(internal)?;
    Ok(())
}

fn internal(error: rusqlite::Error) -> CoreErrorCode {
    tracing::warn!(%error, "settings store access failed");
    CoreErrorCode::Internal
}
