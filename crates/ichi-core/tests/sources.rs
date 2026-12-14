//! ADR-0016 source management: suggestions only from detection, add with optional user folder (validated),
//! enable/disable and remove without deleting data, rescan only for active sources with the configured root.
mod common;

use ichi_core::domain::*;
use ichi_core::launch;
use ichi_core::library::ScanWorker;
use ichi_core::sources::{self, SourceInfo};
use ichi_core::store::repo::{self, AdapterState};
use ichi_core::store::Store;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const NOW: &str = "2026-12-10T12:00:00Z";

fn detected(platform: Platform) -> Option<PathBuf> {
    (platform == Platform::Steam).then(|| PathBuf::from(r"C:\Steam"))
}

fn nothing(_: Platform) -> Option<PathBuf> {
    None
}

fn steam(conn: &rusqlite::Connection) -> SourceInfo {
    sources::list(conn, &detected).unwrap().remove(0)
}

struct Fake {
    snap: ScanSnapshot,
    calls: AtomicUsize,
}

impl PlatformAdapter for Fake {
    fn platform(&self) -> Platform {
        Platform::Steam
    }
    fn detect(&self) -> Availability {
        Availability::Available("x".into())
    }
    fn scan(&self) -> Result<ScanSnapshot, AdapterError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(self.snap.clone())
    }
}

fn two_games() -> ScanSnapshot {
    let l = |id: &str, title: &str| ScanListing {
        external_id: id.into(),
        title: title.into(),
        install_path: format!(r"C:\L\steamapps\common\{title}").into(),
        state: InstallState::Installed,
        classification: Classification::Game,
        platform_last_played_at: None,
    };
    ScanSnapshot {
        listings: vec![l("10", "Alpha"), l("20", "Beta")],
        ..Default::default()
    }
}

fn rescan(store: &Mutex<Store>, fake: &Arc<Fake>) -> Result<Vec<String>, CoreErrorCode> {
    let a: Arc<dyn PlatformAdapter> = fake.clone();
    sources::rescan(
        store,
        Platform::Steam,
        |_| Some(a),
        Arc::new(ScanWorker::default()),
        Duration::from_secs(5),
    )
}

fn visible(store: &Mutex<Store>) -> Vec<String> {
    repo::library_entries(store.lock().unwrap().conn())
        .unwrap()
        .into_iter()
        .map(|e| e.game_id)
        .collect()
}

fn count(store: &Mutex<Store>, table: &str) -> i64 {
    store
        .lock()
        .unwrap()
        .conn()
        .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}

/// A2: detection suggests, never configures; after adding, the platform is no suggestion any more and has no
/// status before its first scan. Unsupported platforms cannot be added.
#[test]
fn detection_only_suggests_and_add_configures() {
    let store = Store::open_in_memory().unwrap();
    let conn = store.conn();
    assert_eq!(
        sources::suggestions(conn, &detected).unwrap(),
        [(Platform::Steam, PathBuf::from(r"C:\Steam"))]
    );
    assert!(sources::suggestions(conn, &nothing).unwrap().is_empty());
    let s = steam(conn);
    assert!(s.suggested() && !s.configured && !s.local_enabled && s.adapter.is_none());
    assert!(
        !sources::is_active(conn, Platform::Steam).unwrap(),
        "listing wrote nothing"
    );

    sources::add(conn, Platform::Steam, None, NOW).unwrap();
    let s = steam(conn);
    assert!(s.configured && s.local_enabled && !s.suggested());
    assert_eq!((s.root_override, s.adapter), (None, None));
    assert!(sources::suggestions(conn, &detected).unwrap().is_empty());

    assert_eq!(
        sources::add(conn, Platform::Local, None, NOW),
        Err(CoreErrorCode::AdapterUnavailable),
        "no adapter in this build"
    );
}

/// SM4: an invalid folder stores nothing; a valid one is stored normalized; `None` returns to the detected path.
#[test]
fn user_folder_is_validated() {
    let tmp = tempfile::tempdir().unwrap();
    let store = Store::open_in_memory().unwrap();
    let conn = store.conn();
    let not_steam = tmp.path().join("Games");
    std::fs::create_dir_all(&not_steam).unwrap();
    for bad in [not_steam.as_path(), &tmp.path().join("nope")] {
        assert_eq!(
            sources::add(conn, Platform::Steam, Some(bad), NOW),
            Err(CoreErrorCode::SourcePathInvalid)
        );
    }
    assert!(!steam(conn).configured, "nothing stored");

    let root = tmp.path().join("Steam");
    std::fs::create_dir_all(root.join("steamapps")).unwrap();
    assert_eq!(
        sources::detect_at(Platform::Steam, &root),
        Err(CoreErrorCode::SourcePathInvalid),
        "a library folder is insufficient"
    );
    std::fs::write(root.join("steam.exe"), []).unwrap();
    let relative_root = tempfile::tempdir_in(".").unwrap();
    let relative = Path::new(relative_root.path().file_name().unwrap());
    std::fs::create_dir(relative.join("steamapps")).unwrap();
    std::fs::write(relative.join("steam.exe"), []).unwrap();
    assert_eq!(
        sources::detect_at(Platform::Steam, relative),
        Err(CoreErrorCode::SourcePathInvalid)
    );
    let with_slash = PathBuf::from(format!("{}/", root.to_string_lossy()));
    sources::add(conn, Platform::Steam, Some(&with_slash), NOW).unwrap();
    let stored = steam(conn).root_override.unwrap();
    assert_eq!(path_key(&stored), path_key(&root));
    assert!(!stored.to_string_lossy().ends_with(['\\', '/']));

    assert_eq!(
        sources::set_root(conn, Platform::Steam, Some(&not_steam)),
        Err(CoreErrorCode::SourcePathInvalid)
    );
    assert_eq!(steam(conn).root_override, Some(stored), "unchanged");
    sources::set_root(conn, Platform::Steam, None).unwrap();
    assert_eq!(steam(conn).root_override, None);
}

#[test]
fn repeated_add_preserves_the_configured_path_and_switch() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("Steam");
    std::fs::create_dir_all(root.join("steamapps")).unwrap();
    std::fs::write(root.join("steam.exe"), []).unwrap();
    let store = Store::open_in_memory().unwrap();
    let conn = store.conn();
    assert!(sources::add(conn, Platform::Steam, Some(&root), NOW).unwrap());
    assert!(!sources::add(conn, Platform::Steam, None, "later").unwrap());
    assert!(steam(conn).local_enabled);
    assert_eq!(steam(conn).root_override, Some(root.clone()));
    sources::set_local_enabled(conn, Platform::Steam, false).unwrap();
    assert!(!sources::add(conn, Platform::Steam, None, "later").unwrap());
    assert!(!steam(conn).local_enabled);
    assert_eq!(steam(conn).root_override, Some(root));
}

#[test]
fn onboarding_is_persistent_and_idempotent() {
    let tmp = tempfile::tempdir().unwrap();
    let db = tmp.path().join("ichi.db");
    let bak = tmp.path().join("backup");
    let store = Store::open(&db, &bak).unwrap();
    assert!(!sources::onboarding_done(store.conn()).unwrap());
    sources::complete_onboarding(store.conn(), NOW).unwrap();
    drop(store);
    let store = Store::open(&db, &bak).unwrap();
    assert!(sources::onboarding_done(store.conn()).unwrap());
    sources::complete_onboarding(store.conn(), "later").unwrap();
    let stamp: String = store
        .conn()
        .query_row("SELECT updated_at FROM setting", [], |r| r.get(0))
        .unwrap();
    assert_eq!(stamp, NOW);
}

/// A8 / SM5: local off → no scan, hidden, not launchable, not indexed, no data deleted and no state change;
/// on again → the same games are back.
#[test]
fn disabling_keeps_data_and_blocks_scan_launch_and_index() {
    let store = Store::open_in_memory().unwrap();
    sources::add(store.conn(), Platform::Steam, None, NOW).unwrap();
    let store = Mutex::new(store);
    let fake = Arc::new(Fake {
        snap: two_games(),
        calls: AtomicUsize::new(0),
    });
    let ids = rescan(&store, &fake).unwrap();
    assert_eq!(ids.len(), 2);
    let status = repo::adapter_status(store.lock().unwrap().conn(), Platform::Steam).unwrap();

    sources::set_local_enabled(store.lock().unwrap().conn(), Platform::Steam, false).unwrap();
    assert_eq!(
        rescan(&store, &fake),
        Err(CoreErrorCode::SourceNotConfigured)
    );
    assert_eq!(fake.calls.load(Ordering::SeqCst), 1, "no scan while off");
    assert!(visible(&store).is_empty());
    assert_eq!(count(&store, "platform_listing"), 2, "nothing deleted");
    let rows = repo::game_installations(store.lock().unwrap().conn(), None).unwrap();
    assert!(rows
        .iter()
        .all(|r| !r.source_active && r.state == InstallState::Installed));
    assert_eq!(
        launch::prepare(&rows[0]),
        Err(CoreErrorCode::SourceNotConfigured)
    );
    assert_eq!(
        repo::adapter_status(store.lock().unwrap().conn(), Platform::Steam).unwrap(),
        status,
        "status untouched"
    );

    sources::set_local_enabled(store.lock().unwrap().conn(), Platform::Steam, true).unwrap();
    let mut back = visible(&store);
    back.sort();
    let mut ids = ids;
    ids.sort();
    assert_eq!(back, ids, "same game IDs");
}

/// A8 / Q4: removing is a soft delete; listings, installations and sessions stay; adding again brings the same
/// games back. Operations on a removed platform report `SOURCE_NOT_CONFIGURED`.
#[test]
fn removing_and_adding_again_keeps_games_and_sessions() {
    let store = Store::open_in_memory().unwrap();
    sources::add(store.conn(), Platform::Steam, None, NOW).unwrap();
    let store = Mutex::new(store);
    let fake = Arc::new(Fake {
        snap: two_games(),
        calls: AtomicUsize::new(0),
    });
    rescan(&store, &fake).unwrap();
    let before = visible(&store);
    {
        let s = store.lock().unwrap();
        let inst = &repo::game_installations(s.conn(), Some(&before[0])).unwrap()[0];
        s.conn()
            .execute(
                "INSERT INTO session (id, game_id, installation_id, started_at, ended_at, last_seen_at, origin,
                    end_reason, pid, process_start_time)
                 VALUES ('s', ?1, ?2, '2026-12-09T10:00:00Z', '2026-12-09T11:00:00Z', '2026-12-09T11:00:00Z',
                    'detected', 'process_exit', 1, '2026-12-09T09:59:00Z')",
                [&inst.game_id, &inst.installation_id],
            )
            .unwrap();
        sources::remove(s.conn(), Platform::Steam, NOW).unwrap();
        let info = steam(s.conn());
        assert!(!info.configured && !info.local_enabled && info.adapter.is_none());
        for r in [
            sources::remove(s.conn(), Platform::Steam, NOW),
            sources::set_local_enabled(s.conn(), Platform::Steam, true),
            sources::set_root(s.conn(), Platform::Steam, None),
        ] {
            assert_eq!(r, Err(CoreErrorCode::SourceNotConfigured));
        }
    }
    assert!(visible(&store).is_empty());
    assert_eq!(
        rescan(&store, &fake),
        Err(CoreErrorCode::SourceNotConfigured)
    );
    for (t, n) in [
        ("game", 2),
        ("platform_listing", 2),
        ("installation", 2),
        ("session", 1),
    ] {
        assert_eq!(count(&store, t), n, "{t} kept");
    }

    sources::add(store.lock().unwrap().conn(), Platform::Steam, None, NOW).unwrap();
    assert_eq!(visible(&store), before, "same game IDs");
    assert!(rescan(&store, &fake).unwrap().is_empty(), "nothing new");
    let lib = repo::library_entries(store.lock().unwrap().conn()).unwrap();
    assert_eq!(
        lib.iter().filter_map(|e| e.playtime_seconds).sum::<i64>(),
        3600
    );
}

/// K3 / K10: rescan builds the real Steam adapter from `root_override` and scans that folder.
#[test]
fn rescan_uses_the_configured_root() {
    let tmp = tempfile::tempdir().unwrap();
    let root = common::steam_root(&common::materialize("normal", tmp.path()));
    std::fs::write(root.join("steam.exe"), []).unwrap();
    let store = Store::open_in_memory().unwrap();
    sources::add(store.conn(), Platform::Steam, Some(&root), NOW).unwrap();
    let store = Mutex::new(store);
    let mut seen: Option<PathBuf> = None;
    let changed = sources::rescan(
        &store,
        Platform::Steam,
        |r| {
            seen = r.clone();
            sources::adapter(Platform::Steam, r)
        },
        Arc::new(ScanWorker::default()),
        Duration::from_secs(10),
    )
    .unwrap();
    assert_eq!(seen.as_deref().map(path_key), Some(path_key(&root)));
    assert!(!changed.is_empty());
    let s = store.lock().unwrap();
    let status = repo::adapter_status(s.conn(), Platform::Steam)
        .unwrap()
        .unwrap();
    assert!(status.last_success_at.is_some());
    assert!(sources::list(s.conn(), &|_| None::<PathBuf>).unwrap()[0]
        .adapter
        .is_some());
}

#[test]
fn rescan_marks_a_stale_steam_root_unavailable_without_changing_the_library() {
    let tmp = tempfile::tempdir().unwrap();
    let root = common::steam_root(&common::materialize("normal", tmp.path()));
    let store = Mutex::new(Store::open_in_memory().unwrap());
    sources::add(
        store.lock().unwrap().conn(),
        Platform::Steam,
        Some(&root),
        NOW,
    )
    .unwrap();
    let worker = Arc::new(ScanWorker::default());
    let scan = || {
        sources::rescan(
            &store,
            Platform::Steam,
            |root| sources::adapter(Platform::Steam, root),
            worker.clone(),
            Duration::from_secs(5),
        )
    };
    assert!(!scan().unwrap().is_empty());
    let before = repo::listings(store.lock().unwrap().conn(), Platform::Steam).unwrap();
    std::fs::remove_file(root.join("steam.exe")).unwrap();
    assert_eq!(
        sources::detect_at(Platform::Steam, &root),
        Err(CoreErrorCode::SourcePathInvalid)
    );
    assert_eq!(
        ichi_core::adapters::steam::scan_root(&root, 0)
            .unwrap_err()
            .code,
        CoreErrorCode::AdapterUnavailable
    );
    assert!(scan().unwrap().is_empty());
    let store = store.lock().unwrap();
    assert_eq!(
        repo::adapter_status(store.conn(), Platform::Steam)
            .unwrap()
            .unwrap()
            .state,
        AdapterState::NotInstalled
    );
    assert_eq!(
        repo::listings(store.conn(), Platform::Steam).unwrap(),
        before
    );
}
