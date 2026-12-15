//! AK2/AK3 and ADR-0004: idempotence, "Abwesenheit belegt", failed scans change nothing, classification invariant,
//! query rule, timeout isolation.
mod common;

use common::{manifest, materialize, steam_root, write};
use ichi_core::adapters::steam::SteamAdapter;
use ichi_core::domain::{
    AdapterError, Availability, Classification, CoreErrorCode, InstallState, Platform,
    PlatformAdapter, ScanSnapshot,
};
use ichi_core::library::{apply_outcome, refresh, run_scan, ScanOutcome, ScanWorker};
use ichi_core::store::repo::{self, AdapterState};
use ichi_core::store::Store;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Steam added (ADR-0016), as after an upgrade (Q0) or the onboarding.
fn steam_store() -> Store {
    let store = Store::open_in_memory().unwrap();
    ichi_core::sources::add(store.conn(), ichi_core::domain::Platform::Steam, None, "x").unwrap();
    store
}

fn scan_into(store: &mut Store, steam: &Path) -> Vec<String> {
    let adapter: Arc<dyn PlatformAdapter> = Arc::new(SteamAdapter::new(Some(steam.to_path_buf())));
    let outcome = run_scan(
        adapter,
        Arc::new(ScanWorker::default()),
        Duration::from_secs(30),
    );
    apply_outcome(store, Platform::Steam, &outcome).unwrap().0
}

fn row(store: &Store, appid: &str) -> repo::ListingRow {
    repo::listings(store.conn(), Platform::Steam)
        .unwrap()
        .into_iter()
        .find(|r| r.external_id == appid)
        .unwrap()
}

fn counts(store: &Store) -> Vec<i64> {
    ["game", "edition", "platform_listing", "installation"]
        .iter()
        .map(|t| {
            store
                .conn()
                .query_row(&format!("SELECT count(*) FROM {t}"), [], |r| r.get(0))
                .unwrap()
        })
        .collect()
}

#[test]
fn second_scan_creates_no_records_and_keeps_ids() {
    let tmp = tempfile::tempdir().unwrap();
    let steam = steam_root(&materialize("two_libraries", tmp.path()));
    let mut store = steam_store();
    assert_eq!(scan_into(&mut store, &steam).len(), 3);
    let before = (
        counts(&store),
        repo::listings(store.conn(), Platform::Steam).unwrap(),
    );
    assert_eq!(scan_into(&mut store, &steam), Vec::<String>::new());
    let after = (
        counts(&store),
        repo::listings(store.conn(), Platform::Steam).unwrap(),
    );
    assert_eq!(before, after);
    assert_eq!(before.0, vec![3, 3, 3, 3]);
}

#[test]
fn unreachable_library_makes_missing_and_returns() {
    let tmp = tempfile::tempdir().unwrap();
    let case = materialize("stale_library", tmp.path());
    let steam = steam_root(&case);
    let lib = case.join("Unplugged Drive").join("SteamLibrary");
    write(
        &lib.join("steamapps").join("appmanifest_2001.acf"),
        &manifest("2001", "Plugged Game", "Plugged"),
    );
    std::fs::create_dir_all(lib.join("steamapps").join("common").join("Plugged")).unwrap();
    let mut store = steam_store();
    scan_into(&mut store, &steam);
    let id = row(&store, "2001").game_id;
    assert_eq!(row(&store, "2001").state, InstallState::Installed);

    std::fs::rename(&lib, case.join("unplugged-away")).unwrap();
    assert_eq!(scan_into(&mut store, &steam), vec![id.clone()]);
    assert_eq!(row(&store, "2001").state, InstallState::Missing);
    assert_eq!(row(&store, "1001").state, InstallState::Installed);

    std::fs::rename(case.join("unplugged-away"), &lib).unwrap();
    scan_into(&mut store, &steam);
    assert_eq!(row(&store, "2001").state, InstallState::Installed);
    assert_eq!(row(&store, "2001").game_id, id);
}

#[test]
fn defective_manifest_changes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let case = materialize("broken_acf", tmp.path());
    let steam = steam_root(&case);
    let acf = steam.join("steamapps").join("appmanifest_1010.acf");
    let broken = std::fs::read(&acf).unwrap();
    write(&acf, &manifest("1010", "Truncated Later", "Truncated"));
    std::fs::create_dir_all(steam.join("steamapps").join("common").join("Truncated")).unwrap();
    let mut store = steam_store();
    scan_into(&mut store, &steam);
    let before = row(&store, "1010");
    assert_eq!(before.state, InstallState::Installed);

    std::fs::write(&acf, broken).unwrap();
    assert_eq!(scan_into(&mut store, &steam), Vec::<String>::new());
    assert_eq!(row(&store, "1010"), before);
}

/// Review R-03: an `installdir` that leaves `steamapps\common` never becomes an `install_path`; the manifest is
/// treated as defective (no new listing, an existing listing keeps its row unchanged).
#[test]
fn installdir_outside_common_is_defective_and_changes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let steam = steam_root(&materialize("broken_acf", tmp.path()));
    let apps = steam.join("steamapps");
    let acf = apps.join("appmanifest_1010.acf");
    std::fs::create_dir_all(steam.join("outside")).unwrap(); // the old code reported this as `installed`

    for bad in [
        r"..\\..\\outside",
        r"C:\\Windows",
        "..",
        r"a\\b",
        "a:b",
        "NUL",
    ] {
        write(&acf, &manifest("1010", "Escape", bad));
        let snap = ichi_core::adapters::steam::scan_root(&steam, 0).unwrap();
        assert!(
            snap.listings.iter().all(|l| l.external_id != "1010"),
            "{bad}"
        );
        assert!(snap.unreadable_ids.iter().any(|id| id == "1010"), "{bad}");
    }

    write(&acf, &manifest("1010", "Escape", "Truncated"));
    std::fs::create_dir_all(apps.join("common").join("Truncated")).unwrap();
    let mut store = steam_store();
    scan_into(&mut store, &steam);
    let before = row(&store, "1010");
    write(&acf, &manifest("1010", "Escape", r"..\\..\\outside"));
    assert_eq!(scan_into(&mut store, &steam), Vec::<String>::new());
    assert_eq!(row(&store, "1010"), before);
}

#[test]
fn reachable_library_without_manifest_removes_and_reinstall_keeps_game_id() {
    let tmp = tempfile::tempdir().unwrap();
    let steam = steam_root(&materialize("normal", tmp.path()));
    let mut store = steam_store();
    scan_into(&mut store, &steam);
    let id = row(&store, "1002").game_id;
    let acf = steam.join("steamapps").join("appmanifest_1002.acf");
    let content = std::fs::read(&acf).unwrap();

    std::fs::remove_file(&acf).unwrap();
    assert_eq!(scan_into(&mut store, &steam), vec![id.clone()]);
    assert_eq!(row(&store, "1002").state, InstallState::Removed);
    let listed = repo::library_entries(store.conn()).unwrap();
    assert!(
        listed.iter().all(|e| e.game_id != id),
        "removed entries are not listed"
    );
    assert_eq!(counts(&store), vec![2, 2, 2, 2], "never hard-deleted");

    std::fs::write(&acf, content).unwrap();
    scan_into(&mut store, &steam);
    assert_eq!(row(&store, "1002").state, InstallState::Installed);
    assert_eq!(row(&store, "1002").game_id, id);
}

#[test]
fn failed_scan_and_not_installed_change_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let steam = steam_root(&materialize("normal", tmp.path()));
    let mut store = steam_store();
    scan_into(&mut store, &steam);
    let before = repo::listings(store.conn(), Platform::Steam).unwrap();
    let ok = repo::adapter_status(store.conn(), Platform::Steam)
        .unwrap()
        .unwrap();
    assert_eq!(ok.state, AdapterState::Ok);

    std::fs::remove_file(steam.join("steamapps").join("libraryfolders.vdf")).unwrap();
    assert_eq!(scan_into(&mut store, &steam), Vec::<String>::new());
    assert_eq!(
        repo::listings(store.conn(), Platform::Steam).unwrap(),
        before
    );
    let err = repo::adapter_status(store.conn(), Platform::Steam)
        .unwrap()
        .unwrap();
    assert_eq!(
        err.state,
        AdapterState::Error(CoreErrorCode::LibraryfoldersMissing)
    );
    assert_eq!(
        err.last_success_at, ok.last_success_at,
        "last success is kept"
    );

    std::fs::write(
        steam.join("steamapps").join("libraryfolders.vdf"),
        "\"libraryfolders\" {",
    )
    .unwrap();
    scan_into(&mut store, &steam);
    assert_eq!(
        repo::listings(store.conn(), Platform::Steam).unwrap(),
        before
    );
    let err = repo::adapter_status(store.conn(), Platform::Steam)
        .unwrap()
        .unwrap();
    assert_eq!(
        err.state,
        AdapterState::Error(CoreErrorCode::LibraryfoldersInvalid)
    );

    let none: Arc<dyn PlatformAdapter> = Arc::new(SteamAdapter::new(None));
    let outcome = run_scan(
        none,
        Arc::new(ScanWorker::default()),
        Duration::from_secs(30),
    );
    assert_eq!(outcome, ScanOutcome::NotInstalled);
    apply_outcome(&mut store, Platform::Steam, &outcome).unwrap();
    assert_eq!(
        repo::listings(store.conn(), Platform::Steam).unwrap(),
        before
    );
    let st = repo::adapter_status(store.conn(), Platform::Steam)
        .unwrap()
        .unwrap();
    assert_eq!(st.state, AdapterState::NotInstalled);
}

#[test]
fn scan_never_overwrites_manual_classification() {
    let tmp = tempfile::tempdir().unwrap();
    let steam = steam_root(&materialize("field_variants", tmp.path()));
    let mut store = steam_store();
    scan_into(&mut store, &steam);
    let tool = row(&store, "228980");
    assert_eq!(tool.classification, Classification::Technical);
    assert_eq!(tool.platform_last_played_at, None, "LastPlayed 0 → null");

    let set = |store: &Store, appid: &str, v: &str| {
        store
            .conn()
            .execute(
                "UPDATE platform_listing SET classification_override = ?2 WHERE platform = 'steam' AND external_id = ?1",
                [appid, v],
            )
            .unwrap();
    };
    set(&store, "228980", "game");
    set(&store, "1033", "technical");
    scan_into(&mut store, &steam);

    let tool = row(&store, "228980");
    assert_eq!(
        (tool.classification, tool.classification_override),
        (Classification::Technical, Some(Classification::Game))
    );
    let game = row(&store, "1033");
    assert_eq!(
        (game.classification, game.classification_override),
        (Classification::Game, Some(Classification::Technical))
    );
    assert_eq!(row(&store, "1032").classification_override, None);

    let entries = repo::library_entries(store.conn()).unwrap();
    let eff = |id: &str| {
        entries
            .iter()
            .find(|e| e.game_id == row(&store, id).game_id)
            .unwrap()
            .classification
    };
    assert_eq!(eff("228980"), Classification::Game);
    assert_eq!(eff("1033"), Classification::Technical);
    assert_eq!(eff("1032"), Classification::Game);
}

#[test]
fn library_entries_include_technical_hidden_and_missing() {
    let tmp = tempfile::tempdir().unwrap();
    let steam = steam_root(&materialize("field_variants", tmp.path()));
    let mut store = steam_store();
    scan_into(&mut store, &steam);
    let hidden_id = row(&store, "1032").game_id;
    store
        .conn()
        .execute("UPDATE game SET hidden = 1 WHERE id = ?1", [&hidden_id])
        .unwrap();

    let entries = repo::library_entries(store.conn()).unwrap();
    assert_eq!(entries.len(), 4);
    let tool = entries
        .iter()
        .find(|e| e.game_id == row(&store, "228980").game_id)
        .unwrap();
    assert_eq!(tool.classification, Classification::Technical);
    assert!(
        entries
            .iter()
            .find(|e| e.game_id == hidden_id)
            .unwrap()
            .hidden
    );
    let missing = entries
        .iter()
        .find(|e| e.game_id == row(&store, "1034").game_id)
        .unwrap();
    assert_eq!(missing.state, InstallState::Missing);
    let lp = entries
        .iter()
        .find(|e| e.game_id == row(&store, "1033").game_id)
        .unwrap();
    assert_eq!(
        lp.platform_last_played_at.as_deref(),
        Some("2025-11-26T23:33:20Z")
    );
}

struct SlowAdapter(Duration);
impl PlatformAdapter for SlowAdapter {
    fn platform(&self) -> Platform {
        Platform::Steam
    }
    fn detect(&self) -> Availability {
        Availability::Available("x".into())
    }
    fn scan(&self) -> Result<ScanSnapshot, AdapterError> {
        std::thread::sleep(self.0);
        Ok(ScanSnapshot::default())
    }
}

struct PanicAdapter;
impl PlatformAdapter for PanicAdapter {
    fn platform(&self) -> Platform {
        Platform::Steam
    }
    fn detect(&self) -> Availability {
        panic!("adapter bug")
    }
    fn scan(&self) -> Result<ScanSnapshot, AdapterError> {
        unreachable!()
    }
}

#[test]
fn timeout_does_not_abort_and_blocks_parallel_scan() {
    let flag = Arc::new(ScanWorker::default());
    let slow: Arc<dyn PlatformAdapter> = Arc::new(SlowAdapter(Duration::from_millis(400)));
    assert_eq!(
        run_scan(slow.clone(), flag.clone(), Duration::from_millis(50)),
        ScanOutcome::Failed(CoreErrorCode::ScanTimeout)
    );
    assert!(flag.is_running(), "thread still running");
    assert_eq!(
        run_scan(slow.clone(), flag.clone(), Duration::from_millis(50)),
        ScanOutcome::Skipped
    );
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while flag.is_running() && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(matches!(
        run_scan(slow, flag, Duration::from_secs(5)),
        ScanOutcome::Snapshot(_)
    ));
}

#[test]
fn timeout_and_panic_leave_library_unchanged() {
    let tmp = tempfile::tempdir().unwrap();
    let steam = steam_root(&materialize("normal", tmp.path()));
    let mut store = steam_store();
    scan_into(&mut store, &steam);
    let before = repo::listings(store.conn(), Platform::Steam).unwrap();
    let store = Mutex::new(store);

    let slow: Arc<dyn PlatformAdapter> = Arc::new(SlowAdapter(Duration::from_millis(300)));
    assert_eq!(
        refresh(
            &store,
            slow,
            Arc::new(ScanWorker::default()),
            Duration::from_millis(20)
        )
        .unwrap(),
        Some(Vec::new())
    );
    let st = repo::adapter_status(store.lock().unwrap().conn(), Platform::Steam)
        .unwrap()
        .unwrap();
    assert_eq!(st.state, AdapterState::Error(CoreErrorCode::ScanTimeout));

    let boom: Arc<dyn PlatformAdapter> = Arc::new(PanicAdapter);
    refresh(
        &store,
        boom,
        Arc::new(ScanWorker::default()),
        Duration::from_secs(5),
    )
    .unwrap();
    let guard = store.lock().unwrap();
    let st = repo::adapter_status(guard.conn(), Platform::Steam)
        .unwrap()
        .unwrap();
    assert_eq!(st.state, AdapterState::Error(CoreErrorCode::Internal));
    assert_eq!(
        repo::listings(guard.conn(), Platform::Steam).unwrap(),
        before
    );
}

/// QA B-01: the same appid in two listed libraries (reproduction: `two_libraries` + `appmanifest_1001.acf` in the
/// second library). One listing per appid: existing install folder first, otherwise library order.
#[test]
fn duplicate_appid_in_two_libraries_yields_one_listing() {
    // (install dir in library 0, install dir in library 1, expected winning library)
    for (dir0, dir1, winner) in [
        (true, false, 0),
        (false, true, 1),
        (true, true, 0),
        (false, false, 0),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let case = materialize("two_libraries", tmp.path());
        let steam = steam_root(&case);
        let libs = [steam.clone(), case.join("Other Drive").join("SteamLibrary")];
        write(
            &libs[1].join("steamapps").join("appmanifest_1001.acf"),
            &manifest("1001", "Example Game One", "Example Game One"),
        );
        for (lib, present) in libs.iter().zip([dir0, dir1]) {
            let dir = lib
                .join("steamapps")
                .join("common")
                .join("Example Game One");
            if present {
                std::fs::create_dir_all(&dir).unwrap();
            } else if dir.exists() {
                std::fs::remove_dir_all(&dir).unwrap();
            }
        }
        let label = format!("dir0={dir0} dir1={dir1}");
        let want_path = libs[winner]
            .join("steamapps")
            .join("common")
            .join("Example Game One");
        let want_state = if dir0 || dir1 {
            InstallState::Installed
        } else {
            InstallState::Missing
        };

        let snap = SteamAdapter::new(Some(steam.clone())).scan().unwrap();
        let ones: Vec<_> = snap
            .listings
            .iter()
            .filter(|l| l.external_id == "1001")
            .collect();
        assert_eq!(ones.len(), 1, "{label}");
        assert_eq!(
            ichi_core::domain::path_key(&ones[0].install_path),
            ichi_core::domain::path_key(&want_path),
            "{label}"
        );
        assert_eq!(ones[0].state, want_state, "{label}");

        // Empty DB, twice (reproduction from the QA report), then the same with an existing record.
        let store = Mutex::new(steam_store());
        for _ in 0..2 {
            let adapter: Arc<dyn PlatformAdapter> =
                Arc::new(SteamAdapter::new(Some(steam.clone())));
            refresh(
                &store,
                adapter,
                Arc::new(ScanWorker::default()),
                Duration::from_secs(30),
            )
            .unwrap();
        }
        let guard = store.lock().unwrap();
        assert_eq!(counts(&guard), vec![3, 3, 3, 3], "{label}");
        assert_eq!(row(&guard, "1001").state, want_state, "{label}");
        let st = repo::adapter_status(guard.conn(), Platform::Steam)
            .unwrap()
            .unwrap();
        assert_eq!(st.state, AdapterState::Ok, "{label}");
    }
}

#[test]
fn duplicate_appid_with_existing_record_keeps_game_id() {
    let tmp = tempfile::tempdir().unwrap();
    let case = materialize("two_libraries", tmp.path());
    let steam = steam_root(&case);
    let mut store = steam_store();
    scan_into(&mut store, &steam);
    let before = row(&store, "1001");

    // Game moved to library 1: the old manifest stays behind in library 0 without its folder.
    let lib1 = case.join("Other Drive").join("SteamLibrary");
    write(
        &lib1.join("steamapps").join("appmanifest_1001.acf"),
        &manifest("1001", "Example Game One", "Example Game One"),
    );
    std::fs::create_dir_all(
        lib1.join("steamapps")
            .join("common")
            .join("Example Game One"),
    )
    .unwrap();
    std::fs::remove_dir_all(
        steam
            .join("steamapps")
            .join("common")
            .join("Example Game One"),
    )
    .unwrap();

    assert_eq!(scan_into(&mut store, &steam), vec![before.game_id.clone()]);
    let after = row(&store, "1001");
    assert_eq!(after.game_id, before.game_id);
    assert_eq!(after.state, InstallState::Installed);
    assert!(ichi_core::domain::path_is_under(
        Path::new(&after.install_path),
        &lib1
    ));
    assert_eq!(counts(&store), vec![3, 3, 3, 3]);
}

/// Defence in depth: a snapshot with a duplicate ID (from any adapter) must not fail the scan.
#[test]
fn reconcile_ignores_duplicate_ids_in_snapshot() {
    let mut store = steam_store();
    let l = ichi_core::domain::ScanListing {
        external_id: "7".into(),
        title: "Seven".into(),
        install_path: r"C:\L\steamapps\common\Seven".into(),
        state: InstallState::Installed,
        classification: Classification::Game,
        platform_last_played_at: None,
    };
    let snap = ScanSnapshot {
        listings: vec![l.clone(), l],
        ..Default::default()
    };
    let changed =
        ichi_core::library::reconcile(store.conn_mut(), Platform::Steam, &snap, "now").unwrap();
    assert_eq!(changed.len(), 1);
    assert_eq!(counts(&store), vec![1, 1, 1, 1]);
}

/// QA B-02: a failed save stores `error{INTERNAL}` (DB still writable) and changes no installation.
#[test]
fn failed_save_records_internal_error() {
    let tmp = tempfile::tempdir().unwrap();
    let steam = steam_root(&materialize("normal", tmp.path()));
    let mut store = steam_store();
    scan_into(&mut store, &steam);
    let ok = repo::adapter_status(store.conn(), Platform::Steam)
        .unwrap()
        .unwrap();
    // Make reconcile fail inside its transaction: every installation update is rejected.
    store
        .conn()
        .execute_batch("CREATE TRIGGER no_update BEFORE UPDATE ON installation BEGIN SELECT RAISE(ABORT, 'disk full'); END;")
        .unwrap();
    let before = repo::listings(store.conn(), Platform::Steam).unwrap();
    let store = Mutex::new(store);
    let adapter: Arc<dyn PlatformAdapter> = Arc::new(SteamAdapter::new(Some(steam)));
    assert!(refresh(
        &store,
        adapter,
        Arc::new(ScanWorker::default()),
        Duration::from_secs(30)
    )
    .is_err());
    let guard = store.lock().unwrap();
    let st = repo::adapter_status(guard.conn(), Platform::Steam)
        .unwrap()
        .unwrap();
    assert_eq!(st.state, AdapterState::Error(CoreErrorCode::Internal));
    assert_eq!(st.last_success_at, ok.last_success_at);
    assert_eq!(
        repo::listings(guard.conn(), Platform::Steam).unwrap(),
        before
    );
}

/// Review R-02: an I/O error while listing a library proves no absence: no `removed` in that scan.
#[test]
fn listing_error_never_removes() {
    use ichi_core::adapters::steam::manifest_ids;
    use std::ffi::OsString;
    let entries = vec![
        Ok(OsString::from("appmanifest_20.acf")),
        Err(std::io::Error::other("network drive went away")),
        Ok(OsString::from("libraryfolders.vdf")),
        Ok(OsString::from("appmanifest_3.acf")),
    ];
    assert_eq!(
        manifest_ids(entries.into_iter()),
        (vec!["20".to_owned(), "3".to_owned()], true)
    );
    let ok = vec![Ok(OsString::from("appmanifest_1.acf"))];
    assert_eq!(manifest_ids(ok.into_iter()), (vec!["1".to_owned()], false));

    // A snapshot with that flag: the absent listing stays, an unreachable library still gives `missing`.
    let tmp = tempfile::tempdir().unwrap();
    let steam = steam_root(&materialize("two_libraries", tmp.path()));
    let mut store = steam_store();
    scan_into(&mut store, &steam);
    let lib1 = row(&store, "1003").install_path;
    let lib1_root = Path::new(&lib1)
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let mut snap = SteamAdapter::new(Some(steam.clone())).scan().unwrap();
    snap.listings
        .retain(|l| l.external_id != "1001" && l.external_id != "1003" && l.external_id != "1004");
    snap.unavailable_roots.push(lib1_root);
    snap.unattributed_errors = true;
    ichi_core::library::reconcile(store.conn_mut(), Platform::Steam, &snap, "now").unwrap();
    assert_eq!(
        row(&store, "1001").state,
        InstallState::Installed,
        "absence not proven: unchanged"
    );
    assert_eq!(row(&store, "1003").state, InstallState::Missing);
    assert_eq!(row(&store, "1004").state, InstallState::Missing);
}
