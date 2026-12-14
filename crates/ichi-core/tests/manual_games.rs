use ichi_core::domain::{Classification, InstallState, Platform, ScanListing, ScanSnapshot};
use ichi_core::launch::{LaunchSpec, Launcher};
use ichi_core::manual::{self, Check, Error, Input};
use ichi_core::sessions::{Proc, Tracked, Tracker};
use ichi_core::store::{repo, Store};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const NOW: &str = "2026-12-12T10:00:00Z";
const LATER: &str = "2026-12-12T10:10:00Z";

fn fixture(path: &Path) {
    let mut bytes = vec![0u8; 88];
    bytes[..2].copy_from_slice(b"MZ");
    bytes[60..64].copy_from_slice(&64u32.to_le_bytes());
    bytes[64..68].copy_from_slice(b"PE\0\0");
    bytes[86] = 2;
    std::fs::write(path, bytes).unwrap();
}

fn input(exe: &Path) -> Input<'_> {
    Input {
        exe,
        title: "Testspiel",
        args: "",
        working_dir: None,
        install_dir: None,
        sgdb_id: None,
    }
}

#[test]
fn corrupt_files_folders_and_multiple_installs_are_rejected() {
    let mut store = Store::open_in_memory().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let wrong = dir.path().join("Game.bat");
    fixture(&wrong);
    assert_eq!(manual::executable(&wrong), Err(Error::Target));
    let invalid = dir.path().join("Bad.exe");
    std::fs::write(&invalid, b"MZ some text").unwrap();
    assert_eq!(manual::executable(&invalid), Err(Error::Target));
    let game = dir.path().join("Game.EXE");
    fixture(&game);
    assert_eq!(
        manual::add(
            store.conn_mut(),
            Input {
                args: "first\nsecond",
                ..input(&game)
            },
            NOW
        )
        .unwrap_err(),
        Error::Fields
    );
    assert_eq!(
        manual::add(
            store.conn_mut(),
            Input {
                install_dir: Some(&invalid),
                ..input(&game)
            },
            NOW
        )
        .unwrap_err(),
        Error::Folder
    );
    assert!(repo::library_entries(store.conn()).unwrap().is_empty());
    let id = manual::add(store.conn_mut(), input(&game), NOW)
        .unwrap()
        .game_id;
    assert_eq!(
        manual::add(store.conn_mut(), input(&game), NOW).unwrap_err(),
        Error::Duplicate(id)
    );
    assert_eq!(repo::library_entries(store.conn()).unwrap().len(), 1);
}

#[test]
fn restoring_a_removed_executable_keeps_its_identity_and_related_data() {
    let mut store = Store::open_in_memory().unwrap();
    let root = tempfile::tempdir().unwrap();
    let exe = root.path().join("game.exe");
    fixture(&exe);
    let first = manual::add(
        store.conn_mut(),
        Input {
            sgdb_id: Some(42),
            ..input(&exe)
        },
        NOW,
    )
    .unwrap();
    assert!(first.artwork_requested);
    let id = first.game_id;
    let row = repo::game_installations(store.conn(), Some(&id))
        .unwrap()
        .remove(0);
    let conn = store.conn();
    conn.execute("UPDATE game SET favorite=1 WHERE id=?1", [&id])
        .unwrap();
    conn.execute(
        "INSERT INTO session VALUES ('session',?1,?2,?3,?4,?4,'detected','process_exit',9,?3)",
        rusqlite::params![id, row.installation_id, NOW, LATER],
    )
    .unwrap();
    conn.execute("INSERT INTO artwork (id,game_id,kind,source,is_override,file_path,width,height,dominant_color,has_alpha,created_at)
        VALUES ('cover',?1,'cover','user_file',1,'x.png',1,1,'#000000',0,?2)", rusqlite::params![id,NOW]).unwrap();
    manual::remove(conn, &id, LATER).unwrap();
    assert!(repo::library_entries(conn).unwrap().is_empty());
    assert!(matches!(
        manual::check(conn, &exe).unwrap(),
        Check::Reactivatable { linked: true, .. }
    ));
    let restored = manual::add(
        store.conn_mut(),
        Input {
            sgdb_id: Some(99),
            args: "-windowed",
            title: "Neuer Titel",
            ..input(&exe)
        },
        LATER,
    )
    .unwrap();
    assert_eq!(restored.game_id, id);
    assert!(restored.reactivated && !restored.artwork_requested);
    let conn = store.conn();
    let list = repo::library_entries(conn).unwrap();
    assert_eq!(list[0].display_title, "Neuer Titel");
    assert_eq!(list[0].playtime_seconds, Some(600));
    assert_eq!(list[0].cover_id.as_deref(), Some("cover"));
    let install = repo::game_installations(conn, Some(&id)).unwrap().remove(0);
    assert_eq!(install.installation_id, row.installation_id);
    assert_eq!(install.launch_args.as_deref(), Some("-windowed"));
    assert!(conn
        .query_row("SELECT favorite FROM game WHERE id=?1", [&id], |r| r
            .get::<_, bool>(0))
        .unwrap());
    assert_eq!(
        conn.query_row(
            "SELECT remote_game_id FROM provider_game_link WHERE game_id=?1",
            [&id],
            |r| r.get::<_, String>(0)
        )
        .unwrap(),
        "42"
    );
    assert!(exe.is_file());
}

#[test]
fn provider_write_failure_does_not_prevent_game_creation() {
    let mut store = Store::open_in_memory().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("Standalone.exe");
    fixture(&exe);
    store
        .conn()
        .execute_batch(
            "CREATE TRIGGER broken_provider BEFORE INSERT ON provider_game_link
        BEGIN SELECT RAISE(ROLLBACK,'fixture failure'); END;",
        )
        .unwrap();
    let result = manual::add(
        store.conn_mut(),
        Input {
            sgdb_id: Some(13),
            ..input(&exe)
        },
        NOW,
    )
    .unwrap();
    assert!(!result.artwork_requested);
    assert_eq!(
        repo::library_entries(store.conn()).unwrap()[0].game_id,
        result.game_id
    );
}

#[test]
fn a_later_platform_scan_keeps_both_and_remembers_the_decision_for_that_pair() {
    let mut store = Store::open_in_memory().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("game.exe");
    fixture(&exe);
    let manual_id = manual::add(store.conn_mut(), input(&exe), NOW)
        .unwrap()
        .game_id;
    ichi_core::sources::add(store.conn(), Platform::Epic, None, NOW).unwrap();
    let ids = ichi_core::library::reconcile(
        store.conn_mut(),
        Platform::Epic,
        &ScanSnapshot {
            listings: vec![ScanListing {
                external_id: "ns:cat:app".into(),
                title: "Epic game".into(),
                install_path: dir.path().into(),
                state: InstallState::Installed,
                classification: Classification::Game,
                platform_last_played_at: None,
            }],
            launch_executables: [("ns:cat:app".into(), exe.clone())].into(),
            ..Default::default()
        },
        LATER,
    )
    .unwrap();
    assert!(ids.contains(&manual_id));
    let platform_id = ids.into_iter().find(|id| id != &manual_id).unwrap();
    let visible = HashSet::from([manual_id.as_str(), platform_id.as_str()]);
    let conn = store.conn();
    assert_eq!(repo::library_entries(conn).unwrap().len(), 2);
    let pair = manual::overlaps(conn, &visible).unwrap().remove(0);
    assert_eq!(pair.platform_game_id, platform_id);
    assert!(pair.needs_notification());
    manual::mark_notified(conn, &pair, LATER).unwrap();
    assert!(!manual::overlaps(conn, &visible).unwrap()[0].needs_notification());
    manual::keep_both(conn, &manual_id, &platform_id, LATER).unwrap();
    assert!(manual::record_overlaps(conn, Platform::Epic, LATER)
        .unwrap()
        .is_empty());
    assert!(manual::overlaps(conn, &visible).unwrap().is_empty());
    manual::remove(conn, &manual_id, LATER).unwrap();
    assert_eq!(
        manual::check(conn, &exe).unwrap(),
        Check::PlatformOwned(platform_id)
    );
    let editor = dir.path().join("editor.exe");
    fixture(&editor);
    assert_eq!(manual::check(conn, &editor).unwrap(), Check::Available);
}

#[derive(Default)]
struct LauncherStub(Mutex<Vec<LaunchSpec>>);

impl Launcher for LauncherStub {
    fn open(&self, uri: &str) -> Result<(), ichi_core::domain::CoreErrorCode> {
        self.0.lock().unwrap().push(LaunchSpec::Uri(uri.to_owned()));
        Ok(())
    }

    fn open_local(
        &self,
        exe: &Path,
        args: &str,
        working_dir: &Path,
    ) -> Result<(), ichi_core::domain::CoreErrorCode> {
        self.0.lock().unwrap().push(LaunchSpec::Local {
            exe: exe.into(),
            args: args.into(),
            working_dir: working_dir.into(),
        });
        Ok(())
    }
}

#[test]
fn local_launch_preserves_arguments_and_tracks_a_process_outside_the_install_dir() {
    let mut store = Store::open_in_memory().unwrap();
    let root = tempfile::tempdir().unwrap();
    let bin = root.path().join("bin");
    let data = root.path().join("data");
    std::fs::create_dir(&bin).unwrap();
    std::fs::create_dir(&data).unwrap();
    let exe = bin.join("game.exe");
    fixture(&exe);
    let id = manual::add(
        store.conn_mut(),
        Input {
            args: r#"--name "Player One" --literal &"#,
            working_dir: Some(&data),
            install_dir: Some(&data),
            ..input(&exe)
        },
        NOW,
    )
    .unwrap()
    .game_id;
    let store = Mutex::new(store);
    let stub = LauncherStub::default();
    let mut tracker = Tracker::new(&[]);
    let t = 1_700_000_000;
    assert_eq!(tracker.launch(&store, &stub, &id, t), (Ok(()), true));
    assert_eq!(
        *stub.0.lock().unwrap(),
        [LaunchSpec::Local {
            exe: exe.canonicalize().unwrap(),
            args: r#"--name "Player One" --literal &"#.into(),
            working_dir: data.canonicalize().unwrap(),
        }]
    );
    tracker.poll(
        &store,
        &[Proc {
            pid: 7,
            start: t + 1,
            exe: PathBuf::from(&exe),
        }],
        t + 2,
    );
    assert!(matches!(
        tracker.tracked(&id),
        Some(Tracked::Running { .. })
    ));
    std::fs::remove_file(exe).unwrap();
    let guard = store.lock().unwrap();
    let row = repo::game_installations(guard.conn(), Some(&id))
        .unwrap()
        .remove(0);
    assert_eq!(
        ichi_core::launch::prepare(&row),
        Err(ichi_core::domain::CoreErrorCode::ExeNotFound)
    );
}
