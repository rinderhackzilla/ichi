//! GOG playtime from `galaxy-2.0.db` (ADR-0013 #22, S5) on a database built from the S5 fixture. Galaxy's files are
//! never written, the copy never outlives the read, and only `gog_` rows of a single Galaxy user count.
mod common;

use ichi_core::accounts::Playtime;
use ichi_core::adapters::gog::{self, playtime, RegistryGame};
use ichi_core::domain::{InstallState, Platform};
use ichi_core::store::{repo, Store};
use rusqlite::Connection;
use serde_json::Value;
use std::path::Path;

const ID: &str = "1377413834";
const NOW: &str = "2026-12-14T10:00:00Z";
/// A real-looking GOG account ID; it must never show up in ICHI's results.
const USER: i64 = 46_000_000_000_000_001;

/// A Galaxy-like database from the S5 fixture plus rows S5 saw from other platforms. It stays in WAL mode with the
/// rows not yet checkpointed (Galaxy running), so the copy must carry the WAL. The returned connection keeps it so.
fn galaxy_db(dir: &Path) -> (std::path::PathBuf, Connection) {
    let fixture: Value = serde_json::from_slice(
        &std::fs::read(common::fixtures_dir().join("gog").join("galaxy-db.json")).unwrap(),
    )
    .unwrap();
    let path = dir.join("galaxy-2.0.db");
    let conn = Connection::open(&path).unwrap();
    conn.pragma_update(None, "journal_mode", "WAL").unwrap();
    conn.pragma_update(None, "wal_autocheckpoint", 0).unwrap();
    let columns = |table: &str| {
        fixture["tables"][table]["columns"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(name, kind)| format!("{name} {}", kind.as_str().unwrap()))
            .collect::<Vec<_>>()
            .join(", ")
    };
    conn.execute_batch(&format!(
        "CREATE TABLE GameTimes ({}); CREATE TABLE LastPlayedDates ({});
         CREATE TABLE Users (id INT64, email TEXT);",
        columns("GameTimes"),
        columns("LastPlayedDates")
    ))
    .unwrap();
    let time = &fixture["rows"]["GameTimes"][0];
    let last = &fixture["rows"]["LastPlayedDates"][0];
    let insert = |sql: &str, key: &str, value: &dyn rusqlite::ToSql, user: i64| {
        conn.execute(sql, rusqlite::params![user, key, value])
            .unwrap();
    };
    let times = "INSERT INTO GameTimes (userId, releaseKey, minutesInGame) VALUES (?1, ?2, ?3)";
    let dates =
        "INSERT INTO LastPlayedDates (userId, gameReleaseKey, lastPlayedDate) VALUES (?1, ?2, ?3)";
    // S5 rows (userId anonymized to 0 in the fixture, a real-looking ID here).
    insert(
        times,
        time["releaseKey"].as_str().unwrap(),
        &time["minutesInGame"].as_i64(),
        USER,
    );
    insert(
        dates,
        last["gameReleaseKey"].as_str().unwrap(),
        &last["lastPlayedDate"].as_str(),
        USER,
    );
    // Other platforms in the same tables (S5 prefix counts): never imported, even for a matching number.
    for key in [
        format!("steam_{ID}"),
        "epic_fn".into(),
        "psn_1".into(),
        "xboxone_1".into(),
        "uplay_1".into(),
        "origin_1".into(),
    ] {
        insert(times, &key, &999, USER);
        insert(dates, &key, &"2026-12-01 10:00:00", USER);
    }
    // An explicit 0 minutes, a game of two Galaxy users, a broken date and a non-numeric GOG key.
    insert(times, "gog_1000000001", &0, USER);
    insert(times, "gog_1000000002", &30, USER);
    insert(times, "gog_1000000002", &40, USER + 1);
    insert(times, "gog_1000000003", &5, USER);
    insert(dates, "gog_1000000003", &"14.12.2026", USER);
    insert(times, "gog_abc", &7, USER);
    conn.execute(
        "INSERT INTO Users VALUES (?1, 'someone@example.com')",
        [USER],
    )
    .unwrap();
    (path, conn)
}

fn files(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut all: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            (
                e.file_name().into_string().unwrap(),
                std::fs::read(e.path()).unwrap(),
            )
        })
        .collect();
    all.sort();
    all
}

#[test]
fn only_gog_rows_of_one_user_become_playtime() {
    let (galaxy, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (db, _galaxy_running) = galaxy_db(galaxy.path());
    let result = playtime::read(&db, scratch.path());
    let p = |id: &str, minutes: u32, last: Option<&str>| Playtime {
        external_id: id.into(),
        minutes,
        last_played_at: last.map(Into::into),
    };
    assert_eq!(
        result,
        [
            p("1000000001", 0, None),
            p("1000000003", 5, None),
            p(ID, 1, Some("2026-12-14T09:04:50Z")),
        ],
        "S5 row with its UTC date; explicit 0 kept; two-user game, foreign platforms and non-GOG IDs dropped"
    );
    assert!(!format!("{result:?}").contains(&USER.to_string()));
}

#[test]
fn galaxy_files_stay_untouched_and_the_copy_is_removed() {
    let (galaxy, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (db, _galaxy_running) = galaxy_db(galaxy.path());
    let before = files(galaxy.path());
    assert!(
        before.iter().any(|(name, _)| name.ends_with("-wal")),
        "rows still in the WAL"
    );
    assert_eq!(playtime::read(&db, scratch.path()).len(), 3);
    assert_eq!(files(galaxy.path()), before);
    assert!(
        files(scratch.path()).is_empty(),
        "copy removed after reading"
    );
}

#[test]
fn missing_or_incompatible_database_is_just_no_playtime() {
    let scratch = tempfile::tempdir().unwrap();
    let missing = scratch.path().join("nope").join("galaxy-2.0.db");
    assert!(playtime::read(&missing, scratch.path()).is_empty());

    let other = tempfile::tempdir().unwrap();
    let changed = other.path().join("galaxy-2.0.db");
    Connection::open(&changed)
        .unwrap()
        .execute_batch("CREATE TABLE GameTimes (releaseKey TEXT, minutes INTEGER);")
        .unwrap();
    assert!(playtime::read(&changed, scratch.path()).is_empty());

    let garbage = other.path().join("garbage.db");
    std::fs::write(&garbage, b"not a database").unwrap();
    assert!(playtime::read(&garbage, scratch.path()).is_empty());
    assert!(
        files(scratch.path()).is_empty(),
        "no copy left after failures"
    );
}

/// The adapter attaches playtime only to games of the same scan; reconcile stores it as the platform value
/// (`local_file`) next to the listing's last-played date, without touching ICHI's own sessions.
#[test]
fn playtime_reaches_the_library_as_platform_value() {
    let (galaxy, scratch, games) = (
        tempfile::tempdir().unwrap(),
        tempfile::tempdir().unwrap(),
        tempfile::tempdir().unwrap(),
    );
    let (db, _galaxy_running) = galaxy_db(galaxy.path());
    let folder = games.path().join("Spells & Secrets");
    std::fs::create_dir(&folder).unwrap();
    let registry = RegistryGame {
        key: ID.into(),
        values: Some(
            [
                ("gameID", ID.to_owned()),
                ("gameName", "Spells & Secrets".to_owned()),
                ("path", folder.display().to_string()),
            ]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect(),
        ),
    };
    let snapshot = gog::with_playtime(
        gog::scan_games(&[registry]),
        playtime::read(&db, scratch.path()),
    );
    assert_eq!(snapshot.local_playtime.len(), 1, "only games of this scan");
    assert_eq!(
        snapshot.listings[0].platform_last_played_at.as_deref(),
        Some("2026-12-14T09:04:50Z")
    );

    let mut store = Store::open_in_memory().unwrap();
    ichi_core::sources::add(store.conn(), Platform::Gog, None, NOW).unwrap();
    let game_id = ichi_core::library::reconcile(store.conn_mut(), Platform::Gog, &snapshot, NOW)
        .unwrap()[0]
        .clone();
    let entry = repo::library_entries(store.conn())
        .unwrap()
        .into_iter()
        .find(|e| e.game_id == game_id)
        .unwrap();
    assert_eq!(entry.state, InstallState::Installed);
    assert_eq!(entry.platform_playtime_minutes, Some(1));
    assert_eq!(
        entry.platform_last_played_at.as_deref(),
        Some("2026-12-14T09:04:50Z")
    );
    assert_eq!(
        entry.playtime_seconds, None,
        "no ICHI session invented or changed"
    );
}
