//! Persistence (ADR-0005): rusqlite (bundled), WAL, embedded forward-only migrations in `PRAGMA user_version`,
//! `VACUUM INTO` backup before migrating a non-empty DB, read-only mode on backup failure or newer DB.
pub(crate) mod account;
pub mod repo;
pub mod settings;

use rusqlite::{Connection, OpenFlags};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub const MIGRATIONS: &[&str] = &[
    include_str!("0001_init.sql"),
    include_str!("0002_sessions.sql"),
    include_str!("0003_sources.sql"),
    include_str!("0004_accounts.sql"),
    LEGACY_EPIC_MIGRATION,
    include_str!("0006_artwork.sql"),
    include_str!("0007_onboarding.sql"),
    include_str!("0008_platforms.sql"),
    include_str!("0009_collections.sql"),
    include_str!("0010_game_length.sql"),
    include_str!("0011_drop_game_length.sql"),
];
const LEGACY_EPIC_MIGRATION: &str =
    "-- 0005: upgrade the legacy Epic test-build schema when present.";
pub const MAX_BACKUPS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadOnlyReason {
    BackupFailed,
    DbNewerVersion,
}

pub struct Store {
    conn: Connection,
    read_only: Option<ReadOnlyReason>,
}

impl Store {
    /// Open the app DB with the real migrations.
    pub fn open(db_path: &Path, backup_dir: &Path) -> rusqlite::Result<Store> {
        Self::open_with(db_path, backup_dir, MIGRATIONS)
    }

    /// Open, back up and migrate with an explicit migration list (tests add a test-only migration).
    pub fn open_with(
        db_path: &Path,
        backup_dir: &Path,
        migrations: &[&str],
    ) -> rusqlite::Result<Store> {
        let mut conn = Connection::open(db_path)?;
        conn.busy_timeout(std::time::Duration::from_millis(5000))?;
        let version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
        let latest = migrations.len() as i64;
        if version > latest {
            return Self::read_only(db_path, ReadOnlyReason::DbNewerVersion);
        }
        if version < latest {
            let tables: i64 =
                conn.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get(0))?;
            if (version > 0 || tables > 0) && backup(&conn, backup_dir, version).is_err() {
                drop(conn);
                return Self::read_only(db_path, ReadOnlyReason::BackupFailed);
            }
        }
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        migrate(&mut conn, migrations, version as usize)?;
        Ok(Store {
            conn,
            read_only: None,
        })
    }

    fn read_only(db_path: &Path, reason: ReadOnlyReason) -> rusqlite::Result<Store> {
        let conn = Connection::open_with_flags(
            db_path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI,
        )?;
        conn.busy_timeout(std::time::Duration::from_millis(5000))?;
        Ok(Store {
            conn,
            read_only: Some(reason),
        })
    }

    /// In-memory DB with the real migrations (tests).
    pub fn open_in_memory() -> rusqlite::Result<Store> {
        let mut conn = Connection::open_in_memory()?;
        migrate(&mut conn, MIGRATIONS, 0)?;
        Ok(Store {
            conn,
            read_only: None,
        })
    }

    pub fn read_only_reason(&self) -> Option<ReadOnlyReason> {
        self.read_only
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    pub fn conn_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }
}

/// Runs `migrations[from..]`, each in its own transaction, then switches foreign keys on. Foreign keys are off
/// while migrating, so a migration may rebuild a referenced table (ADR-0005 Review M1: widening the platform
/// CHECK). New violations roll back the migration; existing violations may remain.
fn migrate(conn: &mut Connection, migrations: &[&str], from: usize) -> rusqlite::Result<()> {
    conn.pragma_update(None, "foreign_keys", "OFF")?;
    for (i, sql) in migrations.iter().enumerate().skip(from) {
        let tx = conn.transaction()?;
        let before = foreign_key_violations(&tx)?;
        if *sql == LEGACY_EPIC_MIGRATION {
            migrate_legacy_epic(&tx)?;
        } else {
            tx.execute_batch(sql)?;
        }
        let violations = foreign_key_violations(&tx)?.difference(&before).count();
        if violations > 0 {
            return Err(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CONSTRAINT_FOREIGNKEY),
                Some(format!(
                    "migration {} breaks {violations} foreign keys",
                    i + 1
                )),
            ));
        }
        tx.pragma_update(None, "user_version", i as i64 + 1)?;
        tx.commit()?;
    }
    conn.pragma_update(None, "foreign_keys", "ON")
}

/// The earlier Epic test build allocated version 4 before the source and account migrations
/// were integrated. Its catalog tables are compatible. Upgrade only its known schema shape.
fn migrate_legacy_epic(conn: &Connection) -> rusqlite::Result<()> {
    let legacy: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('account_link') WHERE name = 'last_error')
             AND NOT EXISTS(SELECT 1 FROM pragma_table_info('account_link') WHERE name = 'account_enabled')
             AND NOT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'platform_source')",
        [],
        |r| r.get(0),
    )?;
    if !legacy {
        return Ok(());
    }

    conn.execute_batch("ALTER TABLE account_link RENAME TO account_link_legacy_epic;")?;
    // Both branches had a setting table. Keep its values and apply the source migration to the rest.
    let sources = MIGRATIONS[2]
        .replace(
            "CREATE TABLE setting (",
            "CREATE TABLE IF NOT EXISTS setting (",
        )
        .replace(
            "INSERT INTO setting (key, value, updated_at)",
            "INSERT OR IGNORE INTO setting (key, value, updated_at)",
        );
    conn.execute_batch(&sources)?;
    // Share the account table definition with migration 0004. Its remaining tables already exist.
    let account_table = MIGRATIONS[3]
        .split_once("\n-- Ownership from the account;")
        .ok_or(rusqlite::Error::InvalidQuery)?
        .0;
    conn.execute_batch(account_table)?;
    conn.execute_batch(
        "INSERT INTO platform_source (platform, local_enabled, added_at)
         SELECT platform, 1, connected_at FROM account_link_legacy_epic
         WHERE platform NOT IN (SELECT platform FROM platform_source);
         UPDATE platform_source SET local_enabled = 0
         WHERE EXISTS (SELECT 1 FROM setting s WHERE s.key = 'integration.' || platform_source.platform || '.local' AND s.value = '0');
         INSERT INTO account_link (platform, account_enabled, auth_kind, account_label, connected_at, last_sync_at, last_error_code)
         SELECT platform,
            COALESCE((SELECT value <> '0' FROM setting WHERE key = 'integration.' || old.platform || '.account'), 1),
            auth_kind, account_label, connected_at, last_sync_at,
            CASE WHEN platform = 'epic' AND auth_kind = 'web_session' THEN 'AUTH_EXPIRED' ELSE last_error END
         FROM account_link_legacy_epic AS old;
         DROP TABLE account_link_legacy_epic;",
    )
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct ForeignKeyViolation {
    table: String,
    row_id: i64,
    parent: String,
    key: Vec<(String, Option<String>, String)>,
}

fn foreign_key_violations(conn: &Connection) -> rusqlite::Result<BTreeSet<ForeignKeyViolation>> {
    let mut check = conn.prepare("PRAGMA foreign_key_check")?;
    let mut fk = conn.prepare(
        "SELECT \"from\", \"to\" FROM pragma_foreign_key_list(?1) WHERE id = ?2 ORDER BY seq",
    )?;
    let mut rows = check.query([])?;
    let mut result = BTreeSet::new();
    while let Some(row) = rows.next()? {
        let table: String = row.get(0)?;
        // All ICHI tables have rowids. SQLite supplies no row identity for WITHOUT ROWID, so
        // fail the migration if such a table has a violation we cannot compare safely.
        let row_id: i64 = row.get(1)?;
        let parent = row.get(2)?;
        let fk_id: i64 = row.get(3)?;
        let mut key = Vec::new();
        let columns = fk.query_map(rusqlite::params![table, fk_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
        })?;
        for column in columns {
            let (from, to) = column?;
            let column = sqlite_identifier(&from);
            let value = conn.query_row(
                &format!(
                    "SELECT typeof({column}) || ':' || hex({column}) FROM {} WHERE rowid = ?1",
                    sqlite_identifier(&table)
                ),
                [row_id],
                |r| r.get(0),
            )?;
            key.push((from, to, value));
        }
        result.insert(ForeignKeyViolation {
            table,
            row_id,
            parent,
            key,
        });
    }
    Ok(result)
}

fn sqlite_identifier(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// `VACUUM INTO <backup_dir>/ichi-v<old>-<timestamp>.db`, then keep at most `MAX_BACKUPS`.
fn backup(
    conn: &Connection,
    backup_dir: &Path,
    version: i64,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    std::fs::create_dir_all(backup_dir)?;
    let stamp: String = crate::domain::now_iso()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect();
    let mut target = backup_dir.join(format!("ichi-v{version}-{stamp}.db"));
    let partial = |t: &Path| t.with_extension("db.tmp");
    let mut n = 1;
    while target.exists() || partial(&target).exists() {
        target = backup_dir.join(format!("ichi-v{version}-{stamp}-{n}.db"));
        n += 1;
    }
    // Review R-04: write under a name the rotation ignores, so an aborted VACUUM never counts as a backup.
    let tmp = partial(&target);
    if let Err(e) = conn.execute("VACUUM INTO ?1", [tmp.to_string_lossy()]) {
        let _ = std::fs::remove_file(&tmp); // only the file this call just created; never the DB itself
        return Err(e.into());
    }
    std::fs::rename(&tmp, &target)?;
    // Review R-04: the backup is complete here; a failed rotation must not switch ICHI to read-only.
    prune_backups(backup_dir, &target);
    Ok(target)
}

/// Best effort: keeps at most `MAX_BACKUPS` including `keep`, deletes the oldest others; errors are ignored.
fn prune_backups(backup_dir: &Path, keep: &Path) {
    let Ok(dir) = std::fs::read_dir(backup_dir) else {
        return;
    };
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = dir
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.starts_with("ichi-v") && n.ends_with(".db") && e.path() != keep
        })
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    files.sort();
    let excess = (files.len() + 1).saturating_sub(MAX_BACKUPS);
    for (_, p) in files.into_iter().take(excess) {
        let _ = std::fs::remove_file(p);
    }
}
