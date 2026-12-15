//! GOG adapter and launch (S5, ADR-0013 #20/#21) on the anonymized S5 registry fixture. No real registry, no Galaxy:
//! every test sets its own Galaxy folder, so the GOG Galaxy installed on a developer machine never takes part.
mod common;

use ichi_core::adapters::gog::{self, GogAdapter, RegistryGame, CLIENT_EXE};
use ichi_core::domain::{Availability, CoreErrorCode, InstallState, Platform, PlatformAdapter};
use ichi_core::launch::{self, LaunchSpec, Launcher};
use ichi_core::sessions::{Proc, Tracked, Tracker};
use ichi_core::sources;
use ichi_core::store::{repo, Store};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const ID: &str = "1377413834";
const NOW: &str = "2026-12-14T10:00:00Z";

/// The S5 registry entry, with `path`/`exe` moved below `root` (the fixture's drive does not exist here).
fn s5_game(root: Option<&Path>) -> RegistryGame {
    let reg: Value = serde_json::from_slice(
        &std::fs::read(common::fixtures_dir().join("gog").join("registry.json")).unwrap(),
    )
    .unwrap();
    let game = reg["after_galaxy"]["Games"][ID].as_object().unwrap();
    let mut values: BTreeMap<String, String> = ["gameID", "gameName", "path", "exe"]
        .iter()
        .map(|&k| (k.to_owned(), game[k].as_str().unwrap().to_owned()))
        .collect();
    if let Some(root) = root {
        let dir = root.join("Spells & Secrets");
        values.insert("path".into(), dir.display().to_string());
        values.insert(
            "exe".into(),
            dir.join("Spells & Secrets.exe").display().to_string(),
        );
    }
    RegistryGame {
        key: ID.into(),
        values: Some(values),
    }
}

fn with(game: &RegistryGame, key: &str, value: Option<&str>) -> RegistryGame {
    let mut game = game.clone();
    let values = game.values.as_mut().unwrap();
    match value {
        Some(v) => values.insert(key.into(), v.into()),
        None => values.remove(key),
    };
    game
}

#[test]
fn s5_entry_becomes_one_listing_with_gameid_title_and_path() {
    let snap = gog::scan_games(&[s5_game(None)]);
    assert_eq!(snap.listings.len(), 1);
    let l = &snap.listings[0];
    assert_eq!(l.external_id, ID);
    assert_eq!(l.title, "Spells & Secrets");
    assert_eq!(
        l.install_path,
        PathBuf::from(r"D:\GameLib\Spells & Secrets")
    );
    assert_eq!(
        l.state,
        InstallState::Missing,
        "the fixture's folder does not exist"
    );
    assert_eq!(
        snap.launch_executables.get(ID),
        Some(&PathBuf::from(
            r"D:\GameLib\Spells & Secrets\Spells & Secrets.exe"
        ))
    );
    assert!(snap.unreadable_ids.is_empty() && !snap.unattributed_errors);

    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir(tmp.path().join("Spells & Secrets")).unwrap();
    let snap = gog::scan_games(&[s5_game(Some(tmp.path()))]);
    assert_eq!(snap.listings[0].state, InstallState::Installed);
}

#[test]
fn incomplete_or_foreign_entries_are_never_guessed() {
    let game = s5_game(None);
    for (case, bad) in [
        ("no gameName", with(&game, "gameName", None)),
        ("empty gameName", with(&game, "gameName", Some("  "))),
        ("gameID differs from key", with(&game, "gameID", Some("42"))),
        ("no path", with(&game, "path", None)),
        (
            "relative path",
            with(&game, "path", Some(r"GameLib\Spells")),
        ),
        (
            "parent folder",
            with(&game, "path", Some(r"D:\GameLib\..\Other")),
        ),
        (
            "unreadable key",
            RegistryGame {
                key: ID.into(),
                values: None,
            },
        ),
    ] {
        let snap = gog::scan_games(&[bad]);
        assert!(snap.listings.is_empty(), "{case}");
        assert_eq!(snap.unreadable_ids, [ID], "{case}");
    }
    let snap = gog::scan_games(&[RegistryGame {
        key: "Galaxy".into(),
        values: Some(BTreeMap::new()),
    }]);
    assert!(snap.listings.is_empty() && snap.unreadable_ids.is_empty() && snap.unattributed_errors);
    // An exe outside the install folder is ignored; the game itself stays.
    let snap = gog::scan_games(&[with(&game, "exe", Some(r"C:\Windows\notepad.exe"))]);
    assert_eq!(snap.listings.len(), 1);
    assert!(snap.launch_executables.is_empty());
    // No GOG game installed: a valid empty snapshot.
    assert_eq!(gog::scan_games(&[]), Default::default());
}

/// A folder with a fake `GalaxyClient.exe` (never started: the tests use a recording launcher).
fn galaxy_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(CLIENT_EXE), b"MZ").unwrap();
    dir
}

#[test]
fn galaxy_folder_detection() {
    let galaxy = galaxy_dir();
    assert_eq!(
        sources::detect_at(Platform::Gog, galaxy.path()),
        Ok(galaxy.path().to_path_buf())
    );
    let empty = tempfile::tempdir().unwrap();
    assert_eq!(
        sources::detect_at(Platform::Gog, empty.path()),
        Err(CoreErrorCode::SourcePathInvalid)
    );
    assert_eq!(
        GogAdapter::new(Some(galaxy.path().to_path_buf())).detect(),
        Availability::Available(galaxy.path().to_path_buf())
    );
    assert_eq!(
        GogAdapter::new(Some(empty.path().to_path_buf())).detect(),
        Availability::NotInstalled
    );
    assert_eq!(GogAdapter::new(None).detect(), Availability::NotInstalled);
    assert_eq!(
        gog::client_exe(Some(galaxy.path())),
        Some(galaxy.path().join(CLIENT_EXE))
    );
    assert_eq!(
        gog::client_exe(Some(empty.path())),
        None,
        "a set folder is never replaced by the registry"
    );
}

#[derive(Default)]
struct Recorder(Mutex<Vec<(PathBuf, Vec<String>)>>);

impl Launcher for Recorder {
    fn open(&self, _uri: &str) -> Result<(), CoreErrorCode> {
        panic!("GOG never launches a URI");
    }
    fn open_program(&self, exe: &Path, args: &[String]) -> Result<(), CoreErrorCode> {
        self.0
            .lock()
            .unwrap()
            .push((exe.to_path_buf(), args.to_vec()));
        Ok(())
    }
}

/// A store with GOG added (Galaxy folder `galaxy`) and the S5 game installed below `games`.
fn gog_store(galaxy: &Path, games: &Path) -> (Mutex<Store>, String) {
    let mut store = Store::open_in_memory().unwrap();
    sources::add(store.conn(), Platform::Gog, Some(galaxy), NOW).unwrap();
    std::fs::create_dir_all(games.join("Spells & Secrets")).unwrap();
    let snap = gog::scan_games(&[s5_game(Some(games))]);
    let ids = ichi_core::library::reconcile(store.conn_mut(), Platform::Gog, &snap, NOW).unwrap();
    (Mutex::new(store), ids[0].clone())
}

/// S5 #21: only `GalaxyClient.exe /command=runGame /gameId=<id> /path=<path>`, never the game's exe or a URI.
#[test]
fn launch_goes_through_galaxy_with_the_fixed_arguments() {
    let (galaxy, games) = (galaxy_dir(), tempfile::tempdir().unwrap());
    let (store, game_id) = gog_store(galaxy.path(), games.path());
    let row = repo::game_installations(store.lock().unwrap().conn(), Some(&game_id))
        .unwrap()
        .remove(0);
    let install = games.path().join("Spells & Secrets");
    let spec = launch::prepare(&row).unwrap();
    assert_eq!(
        spec,
        LaunchSpec::Galaxy {
            client: Some(galaxy.path().join(CLIENT_EXE)),
            game_id: ID.into(),
            install_path: install.clone(),
        }
    );
    let recorder = Recorder::default();
    let mut tracker = Tracker::new(&[]);
    assert_eq!(tracker.launch(&store, &recorder, &game_id, 1_000).0, Ok(()));
    assert_eq!(
        *recorder.0.lock().unwrap(),
        [(
            galaxy.path().join(CLIENT_EXE),
            vec![
                "/command=runGame".to_owned(),
                format!("/gameId={ID}"),
                format!("/path={}", install.display()),
            ]
        )]
    );
    // The existing session detection finds the game's process below its install folder (S5).
    tracker.poll(
        &store,
        &[Proc {
            pid: 27904,
            start: 1_003,
            exe: install.join("Spells & Secrets.exe"),
        }],
        1_003,
    );
    assert!(matches!(
        tracker.tracked(&game_id),
        Some(Tracked::Running { .. })
    ));
}

/// Without Galaxy the launch reports `LAUNCHER_NOT_FOUND` as the launcher result: status `error`, retry allowed,
/// and no program is started.
#[test]
fn missing_galaxy_is_launcher_not_found() {
    let (galaxy, games) = (galaxy_dir(), tempfile::tempdir().unwrap());
    let (store, game_id) = gog_store(galaxy.path(), games.path());
    std::fs::remove_file(galaxy.path().join(CLIENT_EXE)).unwrap();
    let recorder = Recorder::default();
    let mut tracker = Tracker::new(&[]);
    assert_eq!(
        tracker.launch(&store, &recorder, &game_id, 1_000),
        (Err(CoreErrorCode::LauncherNotFound), true)
    );
    assert_eq!(
        tracker.tracked(&game_id),
        Some(Tracked::Failed(CoreErrorCode::LauncherNotFound))
    );
    assert!(recorder.0.lock().unwrap().is_empty());
}

#[test]
fn invalid_or_missing_install_folders_are_not_launchable() {
    let (galaxy, games) = (galaxy_dir(), tempfile::tempdir().unwrap());
    let (store, game_id) = gog_store(galaxy.path(), games.path());
    let row = repo::game_installations(store.lock().unwrap().conn(), Some(&game_id))
        .unwrap()
        .remove(0);
    let gone = repo::InstallationRow {
        install_path: games.path().join("Elsewhere").display().to_string(),
        ..row.clone()
    };
    assert_eq!(launch::prepare(&gone), Err(CoreErrorCode::NotFound));
    let escaping = repo::InstallationRow {
        install_path: format!(r"{}\..\x", games.path().display()),
        ..row.clone()
    };
    assert_eq!(launch::prepare(&escaping), Err(CoreErrorCode::NotFound));
    let bad_id = repo::InstallationRow {
        external_id: "1;calc".into(),
        ..row
    };
    assert_eq!(launch::prepare(&bad_id), Err(CoreErrorCode::Internal));
}

/// ADR-0016: GOG is switched on and off on its own; Steam and Epic keep their state, and an inactive GOG source is
/// neither launchable nor tracked.
#[test]
fn gog_source_is_independent_of_steam_and_epic() {
    let (galaxy, games) = (galaxy_dir(), tempfile::tempdir().unwrap());
    let (store, game_id) = gog_store(galaxy.path(), games.path());
    {
        let s = store.lock().unwrap();
        sources::add(s.conn(), Platform::Steam, None, NOW).unwrap();
        sources::set_local_enabled(s.conn(), Platform::Gog, false).unwrap();
        assert!(!sources::is_active(s.conn(), Platform::Gog).unwrap());
        assert!(sources::is_active(s.conn(), Platform::Steam).unwrap());
        assert!(!sources::is_active(s.conn(), Platform::Epic).unwrap());
    }
    let recorder = Recorder::default();
    let mut tracker = Tracker::new(&[]);
    assert_eq!(
        tracker.launch(&store, &recorder, &game_id, 1_000).0,
        Err(CoreErrorCode::SourceNotConfigured)
    );
    tracker.poll(
        &store,
        &[Proc {
            pid: 1,
            start: 1,
            exe: games
                .path()
                .join("Spells & Secrets")
                .join("Spells & Secrets.exe"),
        }],
        1_003,
    );
    assert_eq!(tracker.tracked(&game_id), None);
    sources::set_local_enabled(store.lock().unwrap().conn(), Platform::Gog, true).unwrap();
    assert!(sources::is_active(store.lock().unwrap().conn(), Platform::Gog).unwrap());
}
