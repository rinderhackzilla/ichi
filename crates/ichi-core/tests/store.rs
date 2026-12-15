//! AK4 / ADR-0005: migration once on an empty DB, backup before migrating a non-empty DB (test-only migration),
//! no migration without backup (read-only), downgrade protection, at most 3 backups; T2a: migration 0002 (`session`).
use ichi_core::store::{ReadOnlyReason, Store, MIGRATIONS};
use rusqlite::{Connection, OptionalExtension};
use std::path::Path;

fn version(conn: &Connection) -> i64 {
    conn.pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap()
}

fn backups(dir: &Path) -> Vec<std::path::PathBuf> {
    std::fs::read_dir(dir)
        .map(|d| d.flatten().map(|e| e.path()).collect())
        .unwrap_or_default()
}

/// B-03 (ADR-0005): a file that is not a SQLite database fails to open and stays byte for byte as it was: no
/// backup, no WAL files, no new database in its place.
#[test]
fn corrupt_db_fails_to_open_and_stays_untouched() {
    let tmp = tempfile::tempdir().unwrap();
    let db = tmp.path().join("ichi.db");
    let bak = tmp.path().join("backup");
    let garbage: Vec<u8> = (0..4096u32).map(|i| (i * 7 % 251) as u8).collect();
    std::fs::write(&db, &garbage).unwrap();
    assert!(Store::open(&db, &bak).is_err());
    assert_eq!(std::fs::read(&db).unwrap(), garbage);
    assert!(backups(&bak).is_empty());
    let mut names: Vec<_> = std::fs::read_dir(tmp.path())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["ichi.db"]);
    // Every further start behaves the same and still changes nothing.
    assert!(Store::open(&db, &bak).is_err());
    assert_eq!(std::fs::read(&db).unwrap(), garbage);
}

#[test]
fn empty_db_migrates_exactly_once_without_backup() {
    let tmp = tempfile::tempdir().unwrap();
    let (db, bak) = (tmp.path().join("ichi.db"), tmp.path().join("backup"));
    let store = Store::open(&db, &bak).unwrap();
    assert_eq!(version(store.conn()), MIGRATIONS.len() as i64);
    assert_eq!(store.read_only_reason(), None);
    drop(store);
    let store = Store::open(&db, &bak).unwrap();
    assert_eq!(version(store.conn()), MIGRATIONS.len() as i64);
    assert!(
        backups(&bak).is_empty(),
        "no backup for an empty DB or an up-to-date DB"
    );
    let journal: String = store
        .conn()
        .pragma_query_value(None, "journal_mode", |r| r.get(0))
        .unwrap();
    assert_eq!(journal, "wal");
}

const TEST_MIGRATION: &str = "CREATE TABLE test_only (x INTEGER);";

/// A version-1 DB (migration 0001 only), the starting point of the generic backup tests below.
fn open_v1(db: &Path, bak: &Path) -> Store {
    Store::open_with(db, bak, &MIGRATIONS[..1]).unwrap()
}

#[test]
fn non_empty_db_is_backed_up_before_migration() {
    let tmp = tempfile::tempdir().unwrap();
    let (db, bak) = (tmp.path().join("ichi.db"), tmp.path().join("backup"));
    let store = open_v1(&db, &bak);
    store
        .conn()
        .execute("INSERT INTO game (id, display_title, sort_title, added_at) VALUES ('g', 'T', 't', 'now')", [])
        .unwrap();
    drop(store);

    let store = Store::open_with(&db, &bak, &[MIGRATIONS[0], TEST_MIGRATION]).unwrap();
    assert_eq!(version(store.conn()), 2);
    let files = backups(&bak);
    assert_eq!(files.len(), 1);
    assert!(files[0]
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("ichi-v1-"));
    let copy = Connection::open(&files[0]).unwrap();
    assert_eq!(version(&copy), 1);
    let n: i64 = copy
        .query_row("SELECT count(*) FROM game", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 1, "backup is readable and complete (incl. WAL content)");
}

#[test]
fn failed_backup_means_no_migration_and_read_only() {
    let tmp = tempfile::tempdir().unwrap();
    let db = tmp.path().join("ichi.db");
    drop(open_v1(&db, &tmp.path().join("backup")));
    let not_a_dir = tmp.path().join("file");
    std::fs::write(&not_a_dir, b"x").unwrap();

    let store = Store::open_with(&db, &not_a_dir, &[MIGRATIONS[0], TEST_MIGRATION]).unwrap();
    assert_eq!(store.read_only_reason(), Some(ReadOnlyReason::BackupFailed));
    assert_eq!(version(store.conn()), 1, "not migrated");
    assert!(store
        .conn()
        .execute(
            "INSERT INTO game (id, display_title, sort_title, added_at) VALUES ('g','T','t','n')",
            []
        )
        .is_err());
}

#[test]
fn newer_db_opens_read_only() {
    let tmp = tempfile::tempdir().unwrap();
    let (db, bak) = (tmp.path().join("ichi.db"), tmp.path().join("backup"));
    drop(Store::open_with(&db, &bak, &[MIGRATIONS, &[TEST_MIGRATION]].concat()).unwrap());
    let store = Store::open(&db, &bak).unwrap();
    assert_eq!(
        store.read_only_reason(),
        Some(ReadOnlyReason::DbNewerVersion)
    );
    assert_eq!(version(store.conn()), MIGRATIONS.len() as i64 + 1);
}

/// Review R-04: the backup is complete when only the rotation fails (an old entry cannot be deleted; a directory
/// stands in for a locked file here), so ICHI migrates normally instead of falling back to read-only.
#[test]
fn failed_rotation_keeps_backup_and_does_not_trigger_read_only() {
    let tmp = tempfile::tempdir().unwrap();
    let (db, bak) = (tmp.path().join("ichi.db"), tmp.path().join("backup"));
    drop(open_v1(&db, &bak));
    for n in ["a", "b", "c"] {
        std::fs::create_dir_all(bak.join(format!("ichi-v0-{n}.db"))).unwrap();
    }

    let store = Store::open_with(&db, &bak, &[MIGRATIONS[0], TEST_MIGRATION]).unwrap();
    assert_eq!(store.read_only_reason(), None);
    assert_eq!(version(store.conn()), 2);
    let names: Vec<String> = backups(&bak)
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    let new: Vec<&String> = names.iter().filter(|n| n.starts_with("ichi-v1-")).collect();
    assert_eq!(new.len(), 1, "{names:?}");
    assert_eq!(version(&Connection::open(bak.join(new[0])).unwrap()), 1);
    assert!(
        names.iter().all(|n| n.ends_with(".db")),
        "no partial file left: {names:?}"
    );
}

/// Review R-04: rotation never deletes the backup it has just written, even if older files carry a newer mtime.
#[test]
fn rotation_never_deletes_the_new_backup() {
    let tmp = tempfile::tempdir().unwrap();
    let (db, bak) = (tmp.path().join("ichi.db"), tmp.path().join("backup"));
    drop(open_v1(&db, &bak));
    std::fs::create_dir_all(&bak).unwrap();
    let future = std::time::SystemTime::now() + std::time::Duration::from_secs(365 * 24 * 3600);
    for n in ["a", "b", "c"] {
        let f = std::fs::File::create(bak.join(format!("ichi-v0-{n}.db"))).unwrap();
        f.set_modified(future).unwrap();
    }

    let store = Store::open_with(&db, &bak, &[MIGRATIONS[0], TEST_MIGRATION]).unwrap();
    assert_eq!(store.read_only_reason(), None);
    let names: Vec<String> = backups(&bak)
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names.len(), 3, "{names:?}");
    assert!(names.iter().any(|n| n.starts_with("ichi-v1-")), "{names:?}");
}

#[test]
fn keeps_at_most_three_backups() {
    let tmp = tempfile::tempdir().unwrap();
    let (db, bak) = (tmp.path().join("ichi.db"), tmp.path().join("backup"));
    let extra: Vec<String> = (0..5)
        .map(|i| format!("CREATE TABLE t{i} (x INTEGER);"))
        .collect();
    let mut migrations = vec![MIGRATIONS[0]];
    drop(Store::open_with(&db, &bak, &migrations).unwrap());
    for sql in &extra {
        migrations.push(sql);
        drop(Store::open_with(&db, &bak, &migrations).unwrap());
    }
    assert_eq!(backups(&bak).len(), 3);
}

/// One game with edition, listing and installation (schema of 0001), as stored by T1.
const V1_ROWS: &str = r"
    INSERT INTO game (id, display_title, sort_title, added_at) VALUES ('g1', 'T', 't', '2026-12-01T10:00:00Z');
    INSERT INTO edition (id, game_id, name, is_default) VALUES ('e1', 'g1', 'Standard', 1);
    INSERT INTO platform_listing (id, edition_id, platform, external_id, title_raw, first_seen_at, last_seen_at)
        VALUES ('l1', 'e1', 'steam', '1001', 'T', '2026-12-01T10:00:00Z', '2026-12-01T10:00:00Z');
    INSERT INTO installation (id, listing_id, install_path, state, last_verified_at)
        VALUES ('i1', 'l1', 'C:\L\steamapps\common\T', 'installed', '2026-12-01T10:00:00Z');
    INSERT INTO adapter_status (platform, state, last_success_at, updated_at)
        VALUES ('steam', 'ok', '2026-12-01T10:00:00Z', '2026-12-01T10:00:00Z');";

const V1_TABLES: [&str; 5] = [
    "game",
    "edition",
    "platform_listing",
    "installation",
    "adapter_status",
];

fn dump(conn: &Connection, table: &str) -> Vec<String> {
    let mut stmt = conn
        .prepare(&format!("SELECT * FROM {table} ORDER BY 1"))
        .unwrap();
    let cols = stmt.column_count();
    stmt.query_map([], |r| {
        (0..cols)
            .map(|i| {
                r.get::<_, rusqlite::types::Value>(i)
                    .map(|v| format!("{v:?}"))
            })
            .collect::<rusqlite::Result<Vec<_>>>()
            .map(|v| v.join("|"))
    })
    .unwrap()
    .collect::<rusqlite::Result<Vec<_>>>()
    .unwrap()
}

fn has_table(conn: &Connection, name: &str) -> bool {
    conn.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
        [name],
        |r| r.get::<_, i64>(0),
    )
    .unwrap()
        == 1
}

/// T2a A1: an empty DB gets 0001 and 0002 (`user_version` = 2, table `session`, no `setting`), no backup.
#[test]
fn empty_db_gets_session_schema_at_version_2() {
    let tmp = tempfile::tempdir().unwrap();
    let (db, bak) = (tmp.path().join("ichi.db"), tmp.path().join("backup"));
    let store = Store::open_with(&db, &bak, &MIGRATIONS[..2]).unwrap();
    assert_eq!(version(store.conn()), 2);
    assert!(has_table(store.conn(), "session"));
    assert!(!has_table(store.conn(), "setting"));
    assert!(backups(&bak).is_empty());
}

/// T2a A1 / ADR-0005: a version-1 DB with data is backed up before 0002, keeps all data, ends at version 2; a
/// second start neither migrates nor backs up again.
#[test]
fn version_1_db_is_backed_up_and_migrated_to_2_without_data_loss() {
    let tmp = tempfile::tempdir().unwrap();
    let (db, bak) = (tmp.path().join("ichi.db"), tmp.path().join("backup"));
    let v1 = open_v1(&db, &bak);
    v1.conn().execute_batch(V1_ROWS).unwrap();
    let before: Vec<Vec<String>> = V1_TABLES.iter().map(|t| dump(v1.conn(), t)).collect();
    drop(v1);

    let store = Store::open_with(&db, &bak, &MIGRATIONS[..2]).unwrap();
    assert_eq!(store.read_only_reason(), None);
    assert_eq!(version(store.conn()), 2);
    let after: Vec<Vec<String>> = V1_TABLES.iter().map(|t| dump(store.conn(), t)).collect();
    assert_eq!(after, before, "data unchanged");
    assert!(dump(store.conn(), "session").is_empty());

    let files = backups(&bak);
    assert_eq!(files.len(), 1);
    assert!(files[0]
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("ichi-v1-"));
    let copy = Connection::open(&files[0]).unwrap();
    assert_eq!(version(&copy), 1);
    assert!(!has_table(&copy, "session"));
    let in_backup: Vec<Vec<String>> = V1_TABLES.iter().map(|t| dump(&copy, t)).collect();
    assert_eq!(in_backup, before, "backup is complete");
    drop((copy, store));

    let again = Store::open_with(&db, &bak, &MIGRATIONS[..2]).unwrap();
    assert_eq!(version(again.conn()), 2);
    assert_eq!(backups(&bak).len(), 1, "no second backup or migration");
}

/// T2a A1: CHECK constraints, RESTRICT foreign keys and both indexes of `session`.
#[test]
fn session_constraints_and_indexes() {
    let store = Store::open_in_memory().unwrap();
    let conn = store.conn();
    conn.execute_batch(V1_ROWS).unwrap();
    let insert = |id: &str, game: &str, ended: Option<&str>, origin: &str, reason: Option<&str>| {
        conn.execute(
            "INSERT INTO session (id, game_id, installation_id, started_at, ended_at, last_seen_at, origin, end_reason,
                pid, process_start_time)
             VALUES (?1, ?2, 'i1', '2026-12-09T10:00:00Z', ?3, '2026-12-09T10:05:00Z', ?4, ?5, 4242,
                '2026-12-09T09:59:58Z')",
            rusqlite::params![id, game, ended, origin, reason],
        )
    };
    let end = Some("2026-12-09T10:06:00Z");

    insert("open", "g1", None, "ichi_launch", None).unwrap();
    for (i, reason) in ["process_exit", "ichi_closed", "recovered_crash"]
        .iter()
        .enumerate()
    {
        insert(&format!("closed{i}"), "g1", end, "detected", Some(reason)).unwrap();
    }
    assert!(insert("ended_without_reason", "g1", end, "detected", None).is_err());
    assert!(insert(
        "reason_without_end",
        "g1",
        None,
        "detected",
        Some("process_exit")
    )
    .is_err());
    assert!(insert("bad_origin", "g1", None, "steam", None).is_err());
    assert!(insert("bad_reason", "g1", end, "detected", Some("killed")).is_err());
    assert!(insert("unknown_game", "nope", None, "detected", None).is_err());
    assert!(
        conn.execute("DELETE FROM game WHERE id = 'g1'", [])
            .is_err(),
        "RESTRICT"
    );
    assert!(
        conn.execute("DELETE FROM installation WHERE id = 'i1'", [])
            .is_err(),
        "RESTRICT"
    );

    let plan = |sql: &str| -> String {
        let mut stmt = conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
        stmt.query_map([], |r| r.get::<_, String>(3))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap()
            .join("; ")
    };
    let open = plan("SELECT id FROM session WHERE game_id = 'g1' AND ended_at IS NULL");
    assert!(open.contains("session_open"), "{open}");
    let history = plan("SELECT max(started_at) FROM session WHERE game_id = 'g1'");
    assert!(history.contains("session_game_started"), "{history}");
}

/// Inserts an open session with the given process identity (in-memory DB with one game and installation).
fn insert_with_process(pid: Option<i64>, start: Option<&str>) -> rusqlite::Result<usize> {
    let store = Store::open_in_memory().unwrap();
    store.conn().execute_batch(V1_ROWS).unwrap();
    store.conn().execute(
        "INSERT INTO session (id, game_id, installation_id, started_at, last_seen_at, origin, pid, process_start_time)
         VALUES ('s', 'g1', 'i1', '2026-12-09T10:00:00Z', '2026-12-09T10:00:00Z', 'detected', ?1, ?2)",
        rusqlite::params![pid, start],
    )
}

/// A session exists only for a detected process (ADR-0007): `pid` is required.
#[test]
fn session_without_pid_is_rejected() {
    assert!(insert_with_process(Some(4242), Some("2026-12-09T09:59:58Z")).is_ok());
    assert!(insert_with_process(None, Some("2026-12-09T09:59:58Z")).is_err());
}

/// A session exists only for a detected process (ADR-0007): `process_start_time` is required.
#[test]
fn session_without_process_start_time_is_rejected() {
    assert!(insert_with_process(Some(4242), Some("2026-12-09T09:59:58Z")).is_ok());
    assert!(insert_with_process(Some(4242), None).is_err());
}

// ---------- Migration 0003 (ADR-0016) ----------

/// Added to `V1_ROWS` for a version-2 DB: a finished session of g1 and a removed Steam listing with a manual
/// classification.
const V2_EXTRA: &str = r"
    INSERT INTO session (id, game_id, installation_id, started_at, ended_at, last_seen_at, origin, end_reason, pid,
        process_start_time)
        VALUES ('s1', 'g1', 'i1', '2026-12-09T10:00:00Z', '2026-12-09T11:00:00Z', '2026-12-09T11:00:00Z',
        'ichi_launch', 'process_exit', 4242, '2026-12-09T09:59:58Z');
    INSERT INTO game (id, display_title, sort_title, added_at) VALUES ('g2', 'R', 'r', '2026-12-01T10:00:00Z');
    INSERT INTO edition (id, game_id, name, is_default) VALUES ('e2', 'g2', '', 1);
    INSERT INTO platform_listing (id, edition_id, platform, external_id, title_raw, classification_override,
        first_seen_at, last_seen_at)
        VALUES ('l2', 'e2', 'steam', '1002', 'R', 'technical', '2026-12-01T10:00:00Z', '2026-12-01T10:00:00Z');
    INSERT INTO installation (id, listing_id, install_path, state, last_verified_at)
        VALUES ('i2', 'l2', 'C:\L\steamapps\common\R', 'removed', '2026-12-01T10:00:00Z');";

const V2_TABLES: [&str; 6] = [
    "game",
    "edition",
    "platform_listing",
    "installation",
    "adapter_status",
    "session",
];

#[test]
fn failed_0003_backup_keeps_the_v2_library_readable_and_unchanged() {
    use ichi_core::domain::{InstallState, Platform};
    use ichi_core::sources;
    use ichi_core::store::repo;

    let tmp = tempfile::tempdir().unwrap();
    let db = tmp.path().join("ichi.db");
    let blocked_backup_dir = tmp.path().join("blocked-backup");
    let store = Store::open_with(&db, &tmp.path().join("backup"), &MIGRATIONS[..2]).unwrap();
    store.conn().execute_batch(V1_ROWS).unwrap();
    store.conn().execute_batch(V2_EXTRA).unwrap();
    store
        .conn()
        .execute_batch(
            "UPDATE platform_listing SET classification_override = 'technical',
         platform_last_played_at = '2026-12-10T12:00:00Z' WHERE id = 'l1';",
        )
        .unwrap();
    drop(store);
    let original_db = std::fs::read(&db).unwrap();
    std::fs::write(
        &blocked_backup_dir,
        "a file cannot be used as a backup directory",
    )
    .unwrap();

    let store = Store::open(&db, &blocked_backup_dir).unwrap();
    let conn = store.conn();
    assert_eq!(store.read_only_reason(), Some(ReadOnlyReason::BackupFailed));
    assert_eq!(version(conn), 2);
    for table in ["platform_source", "manual_platform_overlap", "setting"] {
        assert!(!has_table(conn, table));
    }

    let games = repo::library_entries(conn).unwrap();
    assert_eq!(games.len(), 1);
    let game = &games[0];
    assert_eq!(game.game_id, "g1");
    assert_eq!(
        game.classification,
        ichi_core::domain::Classification::Technical
    );
    assert_eq!(game.playtime_seconds, Some(3600));
    assert_eq!(
        game.last_session_at.as_deref(),
        Some("2026-12-09T10:00:00Z")
    );
    assert_eq!(
        game.platform_last_played_at.as_deref(),
        Some("2026-12-10T12:00:00Z")
    );
    let installation = repo::game_installations(conn, Some("g1"))
        .unwrap()
        .remove(0);
    assert_eq!(
        (installation.installation_id.as_str(), installation.state),
        ("i1", InstallState::Installed)
    );
    assert!(installation.source_active);
    assert!(sources::is_active(conn, Platform::Steam).unwrap());
    let steam = sources::list(conn, &|_| None).unwrap().remove(0);
    assert!(steam.configured && steam.local_enabled);
    assert_eq!(
        steam.adapter.unwrap().last_success_at.as_deref(),
        Some("2026-12-01T10:00:00Z")
    );
    assert!(sources::suggestions(conn, &|platform| {
        assert_ne!(
            platform,
            Platform::Steam,
            "configured Steam is not a suggestion"
        );
        None
    })
    .unwrap()
    .is_empty());
    assert!(sources::onboarding_done(conn).unwrap());
    assert!(conn.execute("UPDATE game SET hidden = 1", []).is_err());
    drop(store);
    assert_eq!(std::fs::read(db).unwrap(), original_db);
}

/// `platform_source` without `added_at`.
fn sources_rows(conn: &Connection) -> Vec<(String, bool, Option<String>, Option<String>)> {
    conn.prepare("SELECT platform, local_enabled, root_override, removed_at FROM platform_source")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}

fn onboarding(conn: &Connection) -> Option<String> {
    conn.query_row(
        "SELECT value FROM setting WHERE key = 'onboarding_completed'",
        [],
        |r| r.get(0),
    )
    .optional()
    .unwrap()
}

fn fk_violations(conn: &Connection) -> i64 {
    conn.query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| {
        r.get(0)
    })
    .unwrap()
}

/// Fresh install: all migrations on an empty DB, no platform added, no onboarding flag, no backup.
#[test]
fn fresh_install_gets_0003_without_any_platform() {
    let tmp = tempfile::tempdir().unwrap();
    let (db, bak) = (tmp.path().join("ichi.db"), tmp.path().join("backup"));
    let store = Store::open(&db, &bak).unwrap();
    let conn = store.conn();
    assert_eq!(version(conn), MIGRATIONS.len() as i64);
    for t in ["platform_source", "manual_platform_overlap", "setting"] {
        assert!(has_table(conn, t), "{t}");
    }
    assert!(dump(conn, "platform_source").is_empty());
    assert_eq!(onboarding(conn), None);
    conn.query_row("SELECT working_dir FROM installation", [], |_| Ok(()))
        .optional()
        .expect("installation.working_dir exists");
    assert!(backups(&bak).is_empty());
}

#[test]
fn v3_account_migration_is_additive_and_uses_a_v3_backup() {
    let tmp = tempfile::tempdir().unwrap();
    let (db, bak) = (tmp.path().join("ichi.db"), tmp.path().join("backup"));
    let legacy = Store::open_with(&db, &bak, &MIGRATIONS[..3]).unwrap();
    legacy.conn().execute_batch(V1_ROWS).unwrap();
    legacy.conn().execute_batch(V2_EXTRA).unwrap();
    ichi_core::sources::add(legacy.conn(), ichi_core::domain::Platform::Steam, None, "t").unwrap();
    ichi_core::sources::complete_onboarding(legacy.conn(), "t").unwrap();
    let tables = [
        V2_TABLES.as_slice(),
        &["setting", "platform_source", "manual_platform_overlap"],
    ]
    .concat();
    let before: Vec<_> = tables.iter().map(|t| dump(legacy.conn(), t)).collect();
    drop(legacy);

    let upgraded = Store::open(&db, &bak).unwrap();
    let conn = upgraded.conn();
    assert_eq!(version(conn), MIGRATIONS.len() as i64);
    for table in [
        "account_link",
        "account_entitlement",
        "platform_playtime",
        "achievement",
        "listing_metadata",
    ] {
        assert!(dump(conn, table).is_empty());
    }
    assert_eq!(
        tables.iter().map(|t| dump(conn, t)).collect::<Vec<_>>(),
        before
    );
    assert_eq!(fk_violations(conn), 0);
    let files = backups(&bak);
    assert_eq!(files.len(), 1);
    assert!(files[0]
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("ichi-v3-"));
    let backup = Connection::open(&files[0]).unwrap();
    assert_eq!(version(&backup), 3);
    assert!(!has_table(&backup, "account_link"));
    assert_eq!(
        tables.iter().map(|t| dump(&backup, t)).collect::<Vec<_>>(),
        before
    );
}

/// Q0 / AK-SM7: a version-2 DB with Steam data is backed up, keeps every row and game ID, and ends with Steam
/// added (local on, detected path) and the onboarding completed. The library looks as before.
#[test]
fn version_2_db_with_steam_data_upgrades_with_steam_added() {
    let tmp = tempfile::tempdir().unwrap();
    let (db, bak) = (tmp.path().join("ichi.db"), tmp.path().join("backup"));
    let v2 = Store::open_with(&db, &bak, &MIGRATIONS[..2]).unwrap();
    v2.conn().execute_batch(V1_ROWS).unwrap();
    v2.conn().execute_batch(V2_EXTRA).unwrap();
    let before: Vec<Vec<String>> = V2_TABLES.iter().map(|t| dump(v2.conn(), t)).collect();
    drop(v2);

    let store = Store::open(&db, &bak).unwrap();
    let conn = store.conn();
    assert_eq!(
        (store.read_only_reason(), version(conn)),
        (None, MIGRATIONS.len() as i64)
    );
    let after: Vec<Vec<String>> = V2_TABLES
        .iter()
        .map(|t| match *t {
            // the new column is the only difference: `working_dir` NULL
            "installation" => dump(conn, t)
                .into_iter()
                .map(|r| r.strip_suffix("|Null").unwrap().to_owned())
                .collect(),
            _ => dump(conn, t),
        })
        .collect();
    assert_eq!(after, before, "data and IDs unchanged");
    assert_eq!(sources_rows(conn), [("steam".into(), true, None, None)]);
    assert_eq!(onboarding(conn).as_deref(), Some("1"));
    assert_eq!(fk_violations(conn), 0);

    let lib = ichi_core::store::repo::library_entries(conn).unwrap();
    assert_eq!(
        lib.iter()
            .map(|e| (e.game_id.as_str(), e.playtime_seconds))
            .collect::<Vec<_>>(),
        [("g1", Some(3600))],
        "same game, same session; the removed listing stays hidden"
    );

    let files = backups(&bak);
    assert_eq!(files.len(), 1);
    assert!(files[0]
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("ichi-v2-"));
    let copy = Connection::open(&files[0]).unwrap();
    assert_eq!(version(&copy), 2);
    assert!(!has_table(&copy, "platform_source"));
    drop((copy, store));
    let again = Store::open(&db, &bak).unwrap();
    assert_eq!(sources_rows(again.conn()).len(), 1, "no second seeding");
    assert_eq!(backups(&bak).len(), 1, "no second migration");
}

/// Existing games complete onboarding regardless of whether they have a platform listing.
#[test]
fn seeding_counts_listings_in_every_state_but_never_local() {
    let local = "UPDATE platform_listing SET platform = 'local' WHERE id = 'l1';";
    let removed = "UPDATE installation SET state = 'removed' WHERE id = 'i1';";
    for (name, sql, platforms, flag) in [
        ("only removed steam", removed, 1, Some("1")),
        ("only local", local, 0, Some("1")),
        (
            "existing game without listings",
            "DELETE FROM installation; DELETE FROM platform_listing;",
            0,
            Some("1"),
        ),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let (db, bak) = (tmp.path().join("ichi.db"), tmp.path().join("backup"));
        let v2 = Store::open_with(&db, &bak, &MIGRATIONS[..2]).unwrap();
        v2.conn().execute_batch(V1_ROWS).unwrap();
        v2.conn().execute_batch(sql).unwrap();
        drop(v2);
        let store = Store::open(&db, &bak).unwrap();
        assert_eq!(sources_rows(store.conn()).len(), platforms, "{name}");
        assert_eq!(onboarding(store.conn()).as_deref(), flag, "{name}");
    }
}

#[test]
fn onboarding_upgrade_restores_missing_steam_source_but_respects_removal() {
    for (prior_source, expected) in [("", (true, true)), ("removed", (false, false))] {
        let tmp = tempfile::tempdir().unwrap();
        let (db, bak) = (tmp.path().join("ichi.db"), tmp.path().join("backup"));
        let v6 = Store::open_with(&db, &bak, &MIGRATIONS[..6]).unwrap();
        v6.conn().execute_batch(V1_ROWS).unwrap();
        if prior_source == "removed" {
            v6.conn()
                .execute_batch(
                    "INSERT INTO platform_source (platform, local_enabled, added_at, removed_at)
                 VALUES ('steam', 0, 'added', 'removed');",
                )
                .unwrap();
        }
        drop(v6);

        let upgraded = Store::open(&db, &bak).unwrap();
        let steam = upgraded.conn().query_row(
            "SELECT removed_at IS NULL, local_enabled FROM platform_source WHERE platform = 'steam'",
            [],
            |r| Ok((r.get::<_, bool>(0)?, r.get::<_, bool>(1)?)),
        ).unwrap();
        assert_eq!(steam, expected);
        assert_eq!(onboarding(upgraded.conn()).as_deref(), Some("1"));
        assert_eq!(dump(upgraded.conn(), "game").len(), 1);
        assert_eq!(dump(upgraded.conn(), "installation").len(), 1);
    }
}

/// New tables take all six platforms (ADR-0005 M1) but no `local`; `decision` only `keep_both`; overlaps keep
/// their listings (RESTRICT).
#[test]
fn constraints_of_the_0003_tables() {
    let store = Store::open_in_memory().unwrap();
    let conn = store.conn();
    conn.execute_batch(V1_ROWS).unwrap();
    for p in ["steam", "epic", "gog", "ubisoft", "battlenet", "ea"] {
        conn.execute(
            "INSERT INTO platform_source (platform, added_at) VALUES (?1, 'n')",
            [p],
        )
        .unwrap();
    }
    for bad in ["local", "xbox"] {
        assert!(conn
            .execute(
                "INSERT INTO platform_source (platform, added_at) VALUES (?1, 'n')",
                [bad]
            )
            .is_err());
    }
    let overlap = |decision: &str| {
        conn.execute(
            "INSERT OR REPLACE INTO manual_platform_overlap (manual_listing_id, platform_listing_id, detected_at,
                decision) VALUES ('l1', 'l1', 'n', ?1)",
            [decision],
        )
    };
    assert!(overlap("merge").is_err());
    overlap("keep_both").unwrap();
    assert!(conn.execute("DELETE FROM installation", []).is_ok());
    assert!(
        conn.execute("DELETE FROM platform_listing", []).is_err(),
        "RESTRICT"
    );
}

/// Every table with rows, in a stable form (all columns, ordered by the first one).
fn dump_all(conn: &Connection) -> Vec<(String, Vec<String>)> {
    let mut stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
        .unwrap();
    let tables: Vec<String> = stmt
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    tables
        .into_iter()
        .map(|t| (t.clone(), dump(conn, &t)))
        .collect()
}

/// Rows in every table that references `platform_listing`, on top of V1/V2 (sessions, a manual override).
const PRE_K13_EXTRA: &str = r"
    INSERT INTO manual_platform_overlap (manual_listing_id, platform_listing_id, detected_at) VALUES ('l1', 'l2', 'n');
    INSERT INTO account_link (platform, account_enabled, auth_kind, account_label, connected_at)
        VALUES ('steam', 1, 'api_key', 'Player', 'n');
    INSERT INTO account_entitlement (listing_id, state, first_synced_at, last_synced_at) VALUES ('l1', 'owned', 'n', 'n');
    INSERT INTO platform_playtime (listing_id, source, minutes, synced_at) VALUES ('l1', 'local_file', 0, 'n');
    INSERT INTO platform_playtime (listing_id, source, minutes, synced_at) VALUES ('l1', 'account', 95, 'n');
    INSERT INTO achievement (listing_id, key, name, synced_at) VALUES ('l1', 'ACH_1', 'First', 'n');
    INSERT INTO listing_metadata (listing_id, source, schema_version, data, synced_at)
        VALUES ('l2', 'steam_store', 1, '{}', 'n');
    INSERT INTO adapter_status (platform, state, error_code, updated_at) VALUES ('epic', 'error', 'SCAN_TIMEOUT', 'n');";

/// K13 (ADR-0016, ADR-0005 Review M1): migration 0008 rebuilds `platform_listing` and `adapter_status` for all seven
/// platforms. A DB at the last version before it (with sessions, overrides, overlaps, account data, playtime) is
/// backed up and keeps every row, ID and reference; foreign keys hold again afterwards.
#[test]
fn k13_rebuild_keeps_every_row_and_reference() {
    // Migration 0008 is the eighth entry; later migrations only add tables.
    let pre_k13 = 7;
    let tmp = tempfile::tempdir().unwrap();
    let (db, bak) = (tmp.path().join("ichi.db"), tmp.path().join("backup"));
    let s = Store::open_with(&db, &bak, &MIGRATIONS[..pre_k13]).unwrap();
    s.conn().execute_batch(V1_ROWS).unwrap();
    s.conn().execute_batch(V2_EXTRA).unwrap();
    s.conn().execute_batch(PRE_K13_EXTRA).unwrap();
    let before = dump_all(s.conn());
    assert!(
        s.conn()
            .execute(
                "INSERT INTO adapter_status (platform, state, updated_at) VALUES ('gog', 'ok', 'n')",
                []
            )
            .is_err(),
        "the old CHECK rejects gog"
    );
    drop(s);

    let store = Store::open(&db, &bak).unwrap();
    assert!(store.read_only_reason().is_none());
    let conn = store.conn();
    assert_eq!(version(conn), MIGRATIONS.len() as i64);
    let after: Vec<_> = dump_all(conn)
        .into_iter()
        .filter(|(table, _)| before.iter().any(|(t, _)| t == table))
        .collect();
    assert_eq!(after, before, "same tables, rows, IDs and values");
    assert_eq!(fk_violations(conn), 0);
    let backups = backups(&bak);
    assert_eq!(backups.len(), 1, "backup before the rebuild");
    assert_eq!(
        version(&Connection::open(&backups[0]).unwrap()),
        pre_k13 as i64
    );
    assert!(
        has_index(conn, "platform_listing_edition"),
        "index recreated"
    );
    // References still point to the rebuilt table, and foreign keys are on again.
    assert!(conn
        .execute("DELETE FROM platform_listing WHERE id = 'l1'", [])
        .is_err());
    assert!(conn
        .execute(
            "INSERT INTO platform_listing (id, edition_id, platform, external_id, title_raw, first_seen_at, last_seen_at)
             VALUES ('lx', 'missing-edition', 'steam', '9', 'X', 'n', 'n')",
            []
        )
        .is_err());
    // Unique (platform, external_id) survives.
    assert!(conn
        .execute(
            "INSERT INTO platform_listing (id, edition_id, platform, external_id, title_raw, first_seen_at, last_seen_at)
             VALUES ('ly', 'e1', 'steam', '1001', 'T', 'n', 'n')",
            []
        )
        .is_err());
}

/// ADR-0005 Review M1: from every earlier version (with sessions and a manual override from v2 on) the upgrade to
/// the current schema keeps the library rows and game IDs unchanged and leaves no foreign key violation.
#[test]
fn k13_upgrade_from_every_earlier_version_keeps_the_library() {
    for from in 1..MIGRATIONS.len() {
        let tmp = tempfile::tempdir().unwrap();
        let (db, bak) = (tmp.path().join("ichi.db"), tmp.path().join("backup"));
        let s = Store::open_with(&db, &bak, &MIGRATIONS[..from]).unwrap();
        s.conn().execute_batch(V1_ROWS).unwrap();
        let tables: &[&str] = if from >= 2 {
            s.conn().execute_batch(V2_EXTRA).unwrap();
            &V2_TABLES
        } else {
            &V1_TABLES
        };
        // Later migrations may add columns (0003: `installation.working_dir`); compare the columns that existed.
        let columns: Vec<String> = tables.iter().map(|t| columns_of(s.conn(), t)).collect();
        let rows = |conn: &Connection| -> Vec<Vec<String>> {
            tables
                .iter()
                .zip(&columns)
                .map(|(t, c)| dump_columns(conn, t, c))
                .collect()
        };
        let before = rows(s.conn());
        drop(s);
        let store = Store::open(&db, &bak).unwrap();
        let conn = store.conn();
        assert_eq!(version(conn), MIGRATIONS.len() as i64, "from v{from}");
        let after = rows(conn);
        assert_eq!(after, before, "from v{from}");
        assert_eq!(fk_violations(conn), 0, "from v{from}");
    }
}

/// K13: after 0008 every platform of ADR-0013 is storable in both tables, unknown values stay rejected.
#[test]
fn k13_tables_accept_all_seven_platforms_only() {
    let store = Store::open_in_memory().unwrap();
    let conn = store.conn();
    conn.execute_batch(
        "INSERT INTO game (id, display_title, sort_title, added_at) VALUES ('g', 'G', 'g', 'n');
         INSERT INTO edition (id, game_id, name, is_default) VALUES ('e', 'g', '', 1);",
    )
    .unwrap();
    for platform in [
        "steam",
        "epic",
        "gog",
        "ubisoft",
        "battlenet",
        "ea",
        "local",
    ] {
        conn.execute(
            "INSERT INTO platform_listing (id, edition_id, platform, external_id, title_raw, first_seen_at, last_seen_at)
             VALUES (?1, 'e', ?1, '1', 'G', 'n', 'n')",
            [platform],
        )
        .unwrap_or_else(|e| panic!("{platform}: {e}"));
        conn.execute(
            "INSERT INTO adapter_status (platform, state, updated_at) VALUES (?1, 'ok', 'n')",
            [platform],
        )
        .unwrap_or_else(|e| panic!("{platform}: {e}"));
    }
    for table in ["platform_listing (id, edition_id, platform, external_id, title_raw, first_seen_at, last_seen_at) VALUES ('z', 'e', 'xbox', '1', 'G', 'n', 'n')",
                  "adapter_status (platform, state, updated_at) VALUES ('xbox', 'ok', 'n')"] {
        assert!(conn.execute(&format!("INSERT INTO {table}"), []).is_err(), "{table}");
    }
}

fn columns_of(conn: &Connection, table: &str) -> String {
    conn.query_row(
        "SELECT group_concat(name, ', ') FROM pragma_table_info(?1)",
        [table],
        |r| r.get(0),
    )
    .unwrap()
}

fn dump_columns(conn: &Connection, table: &str, columns: &str) -> Vec<String> {
    let mut stmt = conn
        .prepare(&format!("SELECT {columns} FROM {table} ORDER BY 1"))
        .unwrap();
    let n = stmt.column_count();
    stmt.query_map([], |r| {
        Ok((0..n)
            .map(|i| format!("{:?}", r.get::<_, rusqlite::types::Value>(i).unwrap()))
            .collect::<Vec<_>>()
            .join("|"))
    })
    .unwrap()
    .collect::<rusqlite::Result<_>>()
    .unwrap()
}

fn has_index(conn: &Connection, name: &str) -> bool {
    conn.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type = 'index' AND name = ?1",
        [name],
        |r| r.get::<_, i64>(0),
    )
    .unwrap()
        == 1
}

/// A migration that leaves broken references is rolled back: version and data stay.
#[test]
fn migration_breaking_foreign_keys_is_rolled_back() {
    let tmp = tempfile::tempdir().unwrap();
    let (db, bak) = (tmp.path().join("ichi.db"), tmp.path().join("backup"));
    let s = Store::open(&db, &bak).unwrap();
    s.conn().execute_batch(V1_ROWS).unwrap();
    drop(s);
    assert!(Store::open_with(&db, &bak, &[MIGRATIONS, &["DELETE FROM game;"]].concat()).is_err());
    let store = Store::open(&db, &bak).unwrap();
    assert_eq!(version(store.conn()), MIGRATIONS.len() as i64);
    assert_eq!(dump(store.conn(), "game").len(), 1);
}

#[test]
fn migration_preserves_existing_foreign_key_violations() {
    let tmp = tempfile::tempdir().unwrap();
    let (db, bak) = (tmp.path().join("ichi.db"), tmp.path().join("backup"));
    let store = Store::open_with(&db, &bak, &MIGRATIONS[..2]).unwrap();
    store.conn().execute_batch(V1_ROWS).unwrap();
    store
        .conn()
        .execute_batch(
            "PRAGMA foreign_keys = OFF;
         UPDATE edition SET game_id = 'missing' WHERE id = 'e1';",
        )
        .unwrap();
    drop(store);

    let upgraded = Store::open(&db, &bak).unwrap();
    assert_eq!(version(upgraded.conn()), MIGRATIONS.len() as i64);
    assert_eq!(fk_violations(upgraded.conn()), 1);
    assert_eq!(sources_rows(upgraded.conn()).len(), 1);
    assert!(upgraded
        .conn()
        .execute("DELETE FROM edition WHERE id = 'e1'", [])
        .is_err());
    drop(upgraded);

    // The total remains one and SQLite reports the same child row and FK. The
    // changed target is nevertheless a new broken reference.
    let migrations = [
        MIGRATIONS,
        &["UPDATE edition SET game_id = 'another-missing';"],
    ]
    .concat();
    assert!(Store::open_with(&db, &bak, &migrations).is_err());
    let reopened = Store::open(&db, &bak).unwrap();
    assert_eq!(version(reopened.conn()), MIGRATIONS.len() as i64);
    let target: String = reopened
        .conn()
        .query_row("SELECT game_id FROM edition WHERE id = 'e1'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(target, "missing");
}

#[test]
fn legacy_epic_v4_upgrades_and_preserves_owned_games() {
    let tmp = tempfile::tempdir().unwrap();
    let db = tmp.path().join("ichi.db");
    let backup = tmp.path().join("backup");
    let legacy = Store::open_with(&db, &backup, &MIGRATIONS[..2]).unwrap();
    let conn = legacy.conn();
    conn.execute_batch(
        "CREATE TABLE setting (key TEXT PRIMARY KEY, value TEXT NOT NULL, updated_at TEXT NOT NULL);
         CREATE TABLE account_link (platform TEXT PRIMARY KEY, auth_kind TEXT NOT NULL,
            account_label TEXT, connected_at TEXT NOT NULL, last_sync_at TEXT, last_error TEXT);
         INSERT INTO setting VALUES ('integration.epic.account', '1', '2026-12-10T00:00:00Z');
         INSERT INTO account_link VALUES ('epic', 'web_session', NULL, '2026-12-10T00:00:00Z', NULL, NULL);
         INSERT INTO game (id, display_title, sort_title, added_at) VALUES ('g1', 'Example', 'example', '2026-12-10T00:00:00Z');
         INSERT INTO edition VALUES ('e1', 'g1', '', 1);
         INSERT INTO platform_listing (id, edition_id, platform, external_id, title_raw, first_seen_at, last_seen_at)
         VALUES ('l1', 'e1', 'epic', 'example', 'Example', '2026-12-10T00:00:00Z', '2026-12-10T00:00:00Z');",
    ).unwrap();
    let (_, account_tables) = MIGRATIONS[3]
        .split_once("-- Ownership from the account;")
        .unwrap();
    conn.execute_batch(&format!("-- Ownership from the account;{account_tables}"))
        .unwrap();
    conn.execute(
        "INSERT INTO account_entitlement VALUES ('l1', 'owned', 't', 't')",
        [],
    )
    .unwrap();
    conn.pragma_update(None, "user_version", 4).unwrap();
    drop(legacy);

    let invalid_backup = tmp.path().join("backup-is-a-file");
    std::fs::write(&invalid_backup, b"").unwrap();
    let read_only = Store::open(&db, &invalid_backup).unwrap();
    assert_eq!(
        read_only.read_only_reason(),
        Some(ReadOnlyReason::BackupFailed)
    );
    assert_eq!(version(read_only.conn()), 4);
    assert_eq!(
        ichi_core::store::repo::library_entries(read_only.conn()).unwrap()[0].game_id,
        "g1"
    );
    assert_eq!(
        ichi_core::sources::list(read_only.conn(), &|_| None)
            .unwrap()
            .len(),
        ichi_core::sources::SUPPORTED.len()
    );
    drop(read_only);

    let migrated = Store::open(&db, &backup).unwrap();
    let conn = migrated.conn();
    assert_eq!(version(conn), MIGRATIONS.len() as i64);
    assert_eq!(
        ichi_core::store::repo::library_entries(conn).unwrap()[0].game_id,
        "g1"
    );
    assert_eq!(
        conn.query_row(
            "SELECT account_enabled, last_error_code FROM account_link WHERE platform='epic'",
            [],
            |r| Ok((r.get::<_, bool>(0)?, r.get::<_, String>(1)?))
        )
        .unwrap(),
        (true, "AUTH_EXPIRED".into()),
    );
    assert!(backup.read_dir().unwrap().any(|entry| entry
        .unwrap()
        .file_name()
        .to_string_lossy()
        .starts_with("ichi-v4-")));
}

/// Play history: minutes per session, open sessions up to their last sign of life, newest first, filters.
#[test]
fn play_sessions_and_hidden_flag() {
    use ichi_core::store::repo::{play_sessions, set_game_hidden};
    let store = Store::open_in_memory().unwrap();
    let conn = store.conn();
    conn.execute_batch(V1_ROWS).unwrap();
    let insert = |id: &str, start: &str, ended: Option<&str>, seen: &str| {
        conn.execute(
            "INSERT INTO session (id, game_id, installation_id, started_at, ended_at, last_seen_at, origin, end_reason,
                pid, process_start_time)
             VALUES (?1, 'g1', 'i1', ?2, ?3, ?4, 'ichi_launch', CASE WHEN ?3 IS NULL THEN NULL ELSE 'process_exit' END,
                1, ?2)",
            rusqlite::params![id, start, ended, seen],
        )
        .unwrap();
    };
    insert("old", "2026-11-01T10:00:00Z", Some("2026-11-01T11:00:00Z"), "2026-11-01T11:00:00Z");
    insert("a", "2026-12-10T20:00:00Z", Some("2026-12-10T21:30:00Z"), "2026-12-10T21:30:00Z");
    insert("open", "2026-12-12T08:00:00Z", None, "2026-12-12T08:45:00Z");

    let all = play_sessions(conn, None, "2026-12-01T00:00:00Z", 10).unwrap();
    assert_eq!(all.iter().map(|s| s.minutes).collect::<Vec<_>>(), vec![45, 90]);
    assert_eq!(all[0].ended_at, None);
    assert_eq!(play_sessions(conn, Some("g1"), "2026-01-01T00:00:00Z", 10).unwrap().len(), 3);
    assert_eq!(play_sessions(conn, Some("g1"), "2026-01-01T00:00:00Z", 1).unwrap()[0].started_at, "2026-12-12T08:00:00Z");
    assert!(play_sessions(conn, Some("nope"), "2026-01-01T00:00:00Z", 10).unwrap().is_empty());

    assert!(set_game_hidden(conn, "g1", true).unwrap());
    let hidden: bool = conn.query_row("SELECT hidden FROM game WHERE id = 'g1'", [], |r| r.get(0)).unwrap();
    assert!(hidden);
    assert!(!set_game_hidden(conn, "nope", true).unwrap());
}

#[test]
fn collections_crud_and_membership() {
    use ichi_core::store::repo::{
        collections, create_collection, delete_collection, rename_collection, set_collection_game, CollectionError,
    };
    let store = Store::open_in_memory().unwrap();
    let conn = store.conn();
    conn.execute_batch(V1_ROWS).unwrap();
    let now = "2026-12-15T00:00:00Z";
    create_collection(conn, "c1", "  Koop-Abende ", now).unwrap();
    create_collection(conn, "c2", "Backlog", now).unwrap();
    assert_eq!(create_collection(conn, "c3", "koop-abende", now), Err(CollectionError::NameTaken));
    assert_eq!(create_collection(conn, "c3", "   ", now), Err(CollectionError::InvalidName));
    assert_eq!(create_collection(conn, "c3", &"x".repeat(61), now), Err(CollectionError::InvalidName));

    set_collection_game(conn, "c1", "g1", true, now).unwrap();
    set_collection_game(conn, "c1", "g1", true, "2026-12-16T00:00:00Z").unwrap();
    assert_eq!(set_collection_game(conn, "c1", "nope", true, now), Err(CollectionError::NotFound));
    assert_eq!(set_collection_game(conn, "nope", "g1", true, now), Err(CollectionError::NotFound));
    let list = collections(conn).unwrap();
    assert_eq!(list.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), vec!["Koop-Abende", "Backlog"]);
    assert_eq!(list[0].game_ids, vec!["g1".to_owned()]);

    rename_collection(conn, "c2", "Später").unwrap();
    assert_eq!(rename_collection(conn, "c2", "KOOP-ABENDE"), Err(CollectionError::NameTaken));
    rename_collection(conn, "c1", "koop-abende").unwrap();
    assert_eq!(rename_collection(conn, "nope", "x"), Err(CollectionError::NotFound));

    set_collection_game(conn, "c1", "g1", false, now).unwrap();
    assert!(collections(conn).unwrap()[0].game_ids.is_empty());
    set_collection_game(conn, "c1", "g1", true, now).unwrap();
    delete_collection(conn, "c1").unwrap();
    assert_eq!(delete_collection(conn, "c1"), Err(CollectionError::NotFound));
    let games: i64 = conn.query_row("SELECT COUNT(*) FROM game WHERE id = 'g1'", [], |r| r.get(0)).unwrap();
    assert_eq!(games, 1);
    assert_eq!(collections(conn).unwrap().len(), 1);
}

#[test]
fn game_lengths_are_saved_validated_and_removed() {
    use ichi_core::store::repo::{game_lengths, set_game_length, GameLength};
    let store = Store::open_in_memory().unwrap();
    let conn = store.conn();
    conn.execute_batch(V1_ROWS).unwrap();
    let now = "2026-12-15T08:00:00Z";
    let length = GameLength { game_id: "g1".into(), main_minutes: Some(1800), extra_minutes: None, complete_minutes: Some(6000), hltb_id: Some(68151) };
    assert!(set_game_length(conn, &length, now).unwrap());
    assert_eq!(game_lengths(conn).unwrap(), vec![length.clone()]);
    let changed = GameLength { main_minutes: Some(1500), ..length.clone() };
    assert!(set_game_length(conn, &changed, now).unwrap());
    assert_eq!(game_lengths(conn).unwrap(), vec![changed]);
    assert!(!set_game_length(conn, &GameLength { game_id: "nope".into(), ..length.clone() }, now).unwrap());
    assert!(!set_game_length(conn, &GameLength { main_minutes: Some(0), ..length.clone() }, now).unwrap());
    assert!(!set_game_length(conn, &GameLength { extra_minutes: Some(60_001), ..length.clone() }, now).unwrap());
    // No value left: the entry goes away.
    assert!(set_game_length(conn, &GameLength { game_id: "g1".into(), ..GameLength::default() }, now).unwrap());
    assert!(game_lengths(conn).unwrap().is_empty());
}
