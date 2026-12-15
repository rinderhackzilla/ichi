//! ADR-0007 "Konsequenzen" tracker tests with simulated snapshots, recovery (ADR-0001), GAME_BUSY (QA A10c),
//! invalid install_path (QA A10b), read-only DB (PO decision 2026-12-09). Nothing is launched: fake launcher.
use ichi_core::domain::{
    Classification, CoreErrorCode, GameStatus, InstallState, Platform, ScanListing, ScanSnapshot,
};
use ichi_core::launch::Launcher;
use ichi_core::library::{reconcile, status};
use ichi_core::sessions::{recover, Event, Origin, Proc, Tracked, Tracker, LAUNCH_TIMEOUT_SECS};
use ichi_core::store::{repo, Store, MIGRATIONS};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Steam added (ADR-0016), as after an upgrade (Q0) or the onboarding.
fn steam_store() -> Store {
    let store = Store::open_in_memory().unwrap();
    ichi_core::sources::add(store.conn(), ichi_core::domain::Platform::Steam, None, "x").unwrap();
    store
}

const LIB: &str = r"D:\Lib\steamapps\common";
const T0: i64 = 1_800_000_000;

struct FakeLauncher {
    calls: AtomicUsize,
    result: Result<(), CoreErrorCode>,
}
impl FakeLauncher {
    fn ok() -> Self {
        FakeLauncher {
            calls: AtomicUsize::new(0),
            result: Ok(()),
        }
    }
    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}
impl Launcher for FakeLauncher {
    fn open(&self, uri: &str) -> Result<(), CoreErrorCode> {
        assert!(uri.starts_with("steam://rungameid/"));
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.result
    }
}

fn listing(id: &str, folder: &str, class: Classification) -> ScanListing {
    ScanListing {
        external_id: id.into(),
        title: format!("Title {id}"),
        install_path: format!(r"{LIB}\{folder}").into(),
        state: InstallState::Installed,
        classification: class,
        platform_last_played_at: None,
    }
}

/// Games: `a` (appid 1), technical `t` (2), `b` (3) whose stored path is later made invalid.
fn seed(store: &mut Store) {
    let snap = ScanSnapshot {
        listings: vec![
            listing("1", "A", Classification::Game),
            listing("2", "T", Classification::Technical),
            listing("3", "B", Classification::Game),
        ],
        ..Default::default()
    };
    reconcile(
        store.conn_mut(),
        Platform::Steam,
        &snap,
        "2027-01-01T00:00:00Z",
    )
    .unwrap();
}

fn game(store: &Mutex<Store>, appid: &str) -> String {
    repo::listings(store.lock().unwrap().conn(), Platform::Steam)
        .unwrap()
        .into_iter()
        .find(|r| r.external_id == appid)
        .unwrap()
        .game_id
}

fn setup() -> Mutex<Store> {
    let mut s = steam_store();
    seed(&mut s);
    Mutex::new(s)
}

fn proc(pid: u32, start: i64, folder: &str, exe: &str) -> Proc {
    Proc {
        pid,
        start,
        exe: Path::new(LIB).join(folder).join(exe),
    }
}

/// (origin, ended_at, end_reason, pid, process_start_time, started_at, last_seen_at) of every session row.
type Row = (
    String,
    Option<String>,
    Option<String>,
    i64,
    String,
    String,
    String,
);
fn sessions(store: &Mutex<Store>) -> Vec<Row> {
    let s = store.lock().unwrap();
    let mut st = s
        .conn()
        .prepare("SELECT origin, ended_at, end_reason, pid, process_start_time, started_at, last_seen_at FROM session ORDER BY started_at, rowid")
        .unwrap();
    st.query_map([], |r| {
        Ok((
            r.get(0)?,
            r.get(1)?,
            r.get(2)?,
            r.get(3)?,
            r.get(4)?,
            r.get(5)?,
            r.get(6)?,
        ))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

fn iso(secs: i64) -> String {
    ichi_core::domain::unix_to_iso(secs)
}

#[test]
fn launch_timeout_then_late_start_is_ichi_launch() {
    let store = setup();
    let a = game(&store, "1");
    let l = FakeLauncher::ok();
    let mut t = Tracker::new(&[]);
    assert_eq!(t.launch(&store, &l, &a, T0), (Ok(()), true));
    assert_eq!(t.tracked(&a), Some(Tracked::Launching));
    assert!(t.poll(&store, &[], T0 + 87).is_empty());
    let ev = t.poll(&store, &[], T0 + i64::from(LAUNCH_TIMEOUT_SECS));
    assert_eq!(ev, [Event::StatusChanged(a.clone())]);
    assert_eq!(
        t.tracked(&a),
        Some(Tracked::Failed(CoreErrorCode::LaunchTimeout))
    );
    assert!(sessions(&store).is_empty());

    let ev = t.poll(&store, &[proc(50, T0 + 100, "A", "game.exe")], T0 + 120);
    assert_eq!(ev, [Event::StatusChanged(a.clone())]);
    assert_eq!(
        t.tracked(&a),
        Some(Tracked::Running {
            since: iso(T0 + 120),
            origin: Origin::IchiLaunch
        })
    );
    let rows = sessions(&store);
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (rows[0].0.as_str(), rows[0].3, rows[0].4.as_str()),
        ("ichi_launch", 50, iso(T0 + 100).as_str())
    );
}

#[test]
fn stub_handover_keeps_one_session_and_two_empty_polls_end_it() {
    let store = setup();
    let a = game(&store, "1");
    let l = FakeLauncher::ok();
    let mut t = Tracker::new(&[]);
    t.launch(&store, &l, &a, T0).0.unwrap();
    t.poll(&store, &[proc(10, T0 + 1, "A", "stub.exe")], T0 + 3);
    // Stub gone, game not yet there: one empty poll is not an end.
    assert!(t.poll(&store, &[], T0 + 6).is_empty());
    assert!(t
        .poll(&store, &[proc(11, T0 + 7, "A", r"bin\game.exe")], T0 + 9)
        .is_empty());
    assert_eq!(t.running_pids(&a), [11]);
    assert!(t.poll(&store, &[], T0 + 12).is_empty());
    let ev = t.poll(&store, &[], T0 + 15);
    assert_eq!(
        ev,
        [
            Event::StatusChanged(a.clone()),
            Event::SessionEnded {
                game_id: a.clone(),
                duration_minutes: 0
            },
            Event::LibraryChanged(vec![a.clone()]),
            Event::GameExited(a.clone()),
        ]
    );
    let rows = sessions(&store);
    assert_eq!(rows.len(), 1, "handover is one session");
    // The detecting process stays the session's process (ADR-0007, set once).
    assert_eq!((rows[0].3, rows[0].4.clone()), (10, iso(T0 + 1)));
    assert_eq!(
        (rows[0].1.clone(), rows[0].2.as_deref()),
        (Some(iso(T0 + 9)), Some("process_exit"))
    );
    assert_eq!(t.tracked(&a), None);
}

#[test]
fn two_matching_processes_keep_the_game_running() {
    let store = setup();
    let a = game(&store, "1");
    let mut t = Tracker::new(&[]);
    let both = [proc(1, T0, "A", "x.exe"), proc(2, T0, "A", "y.exe")];
    t.poll(&store, &both, T0);
    t.poll(&store, &both[1..], T0 + 3);
    t.poll(&store, &both[1..], T0 + 6);
    t.poll(&store, &both[..1], T0 + 9);
    assert!(matches!(t.tracked(&a), Some(Tracked::Running { .. })));
    assert_eq!(sessions(&store).len(), 1);
}

#[test]
fn pid_reuse_with_other_start_time_does_not_keep_the_session() {
    let store = setup();
    let a = game(&store, "1");
    let mut t = Tracker::new(&[]);
    t.poll(&store, &[proc(77, T0 - 5, "A", "game.exe")], T0);
    // Same PID, other start time, unrelated exe: not the game.
    let reused = Proc {
        pid: 77,
        start: T0 + 4,
        exe: r"C:\Other\tool.exe".into(),
    };
    t.poll(&store, std::slice::from_ref(&reused), T0 + 3);
    let ev = t.poll(&store, &[reused], T0 + 6);
    assert!(ev.contains(&Event::GameExited(a.clone())));
    let rows = sessions(&store);
    assert_eq!(
        (rows[0].3, rows[0].4.clone(), rows[0].2.as_deref()),
        (77, iso(T0 - 5), Some("process_exit"))
    );
    // Same PID, other start time, under the game's folder: a new process of the game, a new session.
    t.poll(&store, &[proc(77, T0 + 8, "A", "game.exe")], T0 + 9);
    let rows = sessions(&store);
    assert_eq!((rows.len(), rows[1].4.clone()), (2, iso(T0 + 8)));
}

#[test]
fn external_start_is_detected() {
    let store = setup();
    let a = game(&store, "1");
    let mut t = Tracker::new(&[]);
    let ev = t.poll(&store, &[proc(5, T0, "a", "GAME.EXE")], T0 + 3);
    assert_eq!(ev, [Event::StatusChanged(a.clone())]);
    assert_eq!(
        t.tracked(&a),
        Some(Tracked::Running {
            since: iso(T0 + 3),
            origin: Origin::Detected
        })
    );
    assert_eq!(sessions(&store)[0].0, "detected");
}

/// ADR-0016 K4/K5: with Steam's local detection off, its games are neither indexed nor launchable.
#[test]
fn inactive_source_is_not_indexed_and_not_launchable() {
    let store = setup();
    let a = game(&store, "1");
    ichi_core::sources::set_local_enabled(
        store.lock().unwrap().conn(),
        ichi_core::domain::Platform::Steam,
        false,
    )
    .unwrap();
    let mut t = Tracker::new(&[]);
    assert!(t
        .poll(&store, &[proc(5, T0, "a", "GAME.EXE")], T0 + 3)
        .is_empty());
    assert_eq!(t.tracked(&a), None);
    assert!(sessions(&store).is_empty());
    let launcher = FakeLauncher::ok();
    assert_eq!(
        t.launch(&store, &launcher, &a, T0 + 4),
        (Err(CoreErrorCode::SourceNotConfigured), false)
    );
    assert_eq!(launcher.calls(), 0);
}

#[test]
fn disabling_or_removing_a_source_only_finishes_known_processes() {
    for remove in [false, true] {
        let store = setup();
        let a = game(&store, "1");
        let b = game(&store, "3");
        let mut tracker = Tracker::new(&[]);
        let running = proc(5, T0, "A", "game.exe");
        tracker.poll(&store, std::slice::from_ref(&running), T0);
        {
            let store = store.lock().unwrap();
            if remove {
                ichi_core::sources::remove(store.conn(), Platform::Steam, &iso(T0 + 1)).unwrap();
            } else {
                ichi_core::sources::set_local_enabled(store.conn(), Platform::Steam, false)
                    .unwrap();
            }
        }
        tracker.mark_stale();
        let new_game = proc(6, T0 + 1, "B", "new.exe");
        let reused_pid = proc(5, T0 + 63, "A", "new.exe");
        assert!(tracker
            .poll(&store, &[running, new_game.clone()], T0 + 60)
            .is_empty());
        assert!(matches!(tracker.tracked(&a), Some(Tracked::Running { .. })));
        assert_eq!(tracker.tracked(&b), None);
        let mut events = Vec::new();
        for elapsed in [63, 66, 69] {
            events.extend(tracker.poll(
                &store,
                &[reused_pid.clone(), new_game.clone()],
                T0 + elapsed,
            ));
        }
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, Event::SessionEnded { .. }))
                .collect::<Vec<_>>(),
            [&Event::SessionEnded {
                game_id: a.clone(),
                duration_minutes: 1
            }]
        );
        assert_eq!(tracker.tracked(&a), None);
        assert_eq!(tracker.tracked(&b), None);
        let rows = sessions(&store);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].1.as_deref(), Some(iso(T0 + 60).as_str()));
    }
}

#[test]
fn all_three_end_reasons() {
    // process_exit: see stub_handover_*; here ichi_closed and recovered_crash.
    let store = setup();
    let a = game(&store, "1");
    let mut t = Tracker::new(&[]);
    t.poll(&store, &[proc(5, T0, "A", "g.exe")], T0);
    t.close_all(&store, T0 + 30);
    let rows = sessions(&store);
    assert_eq!(
        (rows[0].1.clone(), rows[0].2.as_deref()),
        (Some(iso(T0 + 30)), Some("ichi_closed"))
    );
    assert_eq!(t.tracked(&a), None);
    assert!(
        t.poll(&store, &[proc(5, T0, "A", "g.exe")], T0 + 33)
            .is_empty(),
        "no poll after close"
    );

    // A crash leaves a session open; the next start closes it at last_seen_at.
    let mut t = Tracker::new(&[]);
    t.poll(&store, &[proc(6, T0, "A", "g.exe")], T0 + 100);
    t.poll(&store, &[proc(6, T0, "A", "g.exe")], T0 + 160); // heartbeat
    drop(t);
    assert_eq!(recover(&store.lock().unwrap()).unwrap(), 1);
    let rows = sessions(&store);
    assert_eq!(
        (rows[1].1.clone(), rows[1].2.as_deref()),
        (Some(iso(T0 + 160)), Some("recovered_crash"))
    );
    // Game still running after the restart: a new detected session from the first poll.
    let mut t = Tracker::new(&[]);
    t.poll(&store, &[proc(6, T0, "A", "g.exe")], T0 + 300);
    let rows = sessions(&store);
    assert_eq!(
        (rows.len(), rows[2].0.as_str(), rows[2].1.clone()),
        (3, "detected", None)
    );
    assert_eq!(recover(&store.lock().unwrap()).unwrap(), 1);
}

#[test]
fn heartbeat_every_60_seconds() {
    let store = setup();
    let mut t = Tracker::new(&[]);
    let p = [proc(5, T0, "A", "g.exe")];
    t.poll(&store, &p, T0);
    t.poll(&store, &p, T0 + 57);
    assert_eq!(sessions(&store)[0].6, iso(T0));
    t.poll(&store, &p, T0 + 60);
    assert_eq!(sessions(&store)[0].6, iso(T0 + 60));
}

#[test]
fn technical_entry_has_no_launch_and_no_session() {
    let store = setup();
    let tech = game(&store, "2");
    let l = FakeLauncher::ok();
    let mut t = Tracker::new(&[]);
    assert_eq!(
        t.launch(&store, &l, &tech, T0),
        (Err(CoreErrorCode::LaunchNotSupported), false)
    );
    assert_eq!(l.calls(), 0);
    assert_eq!(t.tracked(&tech), None);
    assert!(t
        .poll(&store, &[proc(5, T0, "T", "redist.exe")], T0 + 3)
        .is_empty());
    assert!(sessions(&store).is_empty());
}

#[test]
fn process_hints_exclude_by_exe_name() {
    let store = setup();
    let a = game(&store, "1");
    let mut t = Tracker::new(&["CrashHandler.exe"]);
    assert!(t
        .poll(&store, &[proc(5, T0, "A", "crashhandler.exe")], T0)
        .is_empty());
    assert_eq!(t.tracked(&a), None);
    t.poll(&store, &[proc(6, T0, "A", "game.exe")], T0 + 3);
    assert!(t.tracked(&a).is_some());
}

/// QA A10c: GAME_BUSY while launching or running, no second launcher call, status unchanged; retry after error.
#[test]
fn game_busy_without_second_launcher_call_and_retry_after_error() {
    let store = setup();
    let a = game(&store, "1");
    let l = FakeLauncher::ok();
    let mut t = Tracker::new(&[]);
    t.launch(&store, &l, &a, T0).0.unwrap();
    assert_eq!(
        t.launch(&store, &l, &a, T0 + 1),
        (Err(CoreErrorCode::GameBusy), false)
    );
    assert_eq!((l.calls(), t.tracked(&a)), (1, Some(Tracked::Launching)));
    t.poll(&store, &[proc(5, T0, "A", "g.exe")], T0 + 3);
    let running = t.tracked(&a);
    assert_eq!(
        t.launch(&store, &l, &a, T0 + 4),
        (Err(CoreErrorCode::GameBusy), false)
    );
    assert_eq!((l.calls(), t.tracked(&a)), (1, running));

    let failing = FakeLauncher {
        calls: AtomicUsize::new(0),
        result: Err(CoreErrorCode::LauncherNotFound),
    };
    let mut t = Tracker::new(&[]);
    let b = game(&store, "3");
    assert_eq!(
        t.launch(&store, &failing, &b, T0),
        (Err(CoreErrorCode::LauncherNotFound), true)
    );
    assert_eq!(
        t.tracked(&b),
        Some(Tracked::Failed(CoreErrorCode::LauncherNotFound))
    );
    assert_eq!(
        t.launch(&store, &l, &b, T0 + 1),
        (Ok(()), true),
        "retry after error"
    );
    assert_eq!(
        t.launch(&store, &l, "no-such-game", T0),
        (Err(CoreErrorCode::NotFound), false)
    );
}

fn dump(store: &Mutex<Store>) -> Vec<String> {
    let s = store.lock().unwrap();
    let mut out = Vec::new();
    for table in [
        "game",
        "edition",
        "platform_listing",
        "installation",
        "session",
    ] {
        let mut st = s
            .conn()
            .prepare(&format!("SELECT * FROM {table} ORDER BY 1"))
            .unwrap();
        let n = st.column_count();
        let rows = st
            .query_map([], |r| {
                (0..n)
                    .map(|i| {
                        r.get::<_, rusqlite::types::Value>(i)
                            .map(|v| format!("{v:?}"))
                    })
                    .collect::<Result<Vec<_>, _>>()
            })
            .unwrap();
        for r in rows {
            out.push(format!("{table}: {}", r.unwrap().join("|")));
        }
    }
    out
}

/// QA A10b: a legacy row with an invalid install_path gets no index entry, no launch, no session; game_launch
/// is NOT_FOUND, the status is `missing`, the DB is unchanged.
#[test]
fn invalid_install_path_is_not_indexed_not_launchable_and_missing() {
    for bad in [
        "",
        r"steamapps\common\B",
        r"D:\",
        r"D:\Lib\steamapps\common\..",
        r"D:\Games\B",
    ] {
        let store = setup();
        let b = game(&store, "3");
        store
            .lock()
            .unwrap()
            .conn()
            .execute("UPDATE installation SET install_path = ?1 WHERE listing_id = (SELECT id FROM platform_listing WHERE external_id = '3')", [bad])
            .unwrap();
        let before = dump(&store);
        let l = FakeLauncher::ok();
        let mut t = Tracker::new(&[]);
        assert_eq!(
            t.launch(&store, &l, &b, T0),
            (Err(CoreErrorCode::NotFound), false),
            "{bad}"
        );
        assert_eq!(l.calls(), 0);
        let under = Proc {
            pid: 9,
            start: T0,
            exe: Path::new(if bad.is_empty() { r"C:\x" } else { bad }).join("game.exe"),
        };
        assert!(t.poll(&store, &[under], T0 + 3).is_empty(), "{bad}");
        assert_eq!(t.tracked(&b), None);
        let row = repo::game_installations(store.lock().unwrap().conn(), Some(&b))
            .unwrap()
            .remove(0);
        assert_eq!(
            status(
                None,
                row.state,
                ichi_core::sessions::path_ok(row.platform, &row.install_path),
                false
            ),
            GameStatus::Missing
        );
        assert_eq!(dump(&store), before, "{bad}");
    }
}

#[test]
fn stale_index_is_rebuilt_before_the_next_match() {
    let store = setup();
    let mut t = Tracker::new(&[]);
    t.poll(&store, &[], T0);
    let snap = ScanSnapshot {
        listings: vec![
            listing("1", "A", Classification::Game),
            listing("2", "T", Classification::Technical),
            listing("3", "B", Classification::Game),
            listing("4", "N", Classification::Game),
        ],
        ..Default::default()
    };
    reconcile(
        store.lock().unwrap().conn_mut(),
        Platform::Steam,
        &snap,
        "x",
    )
    .unwrap();
    let n = game(&store, "4");
    t.poll(&store, &[proc(5, T0, "N", "g.exe")], T0 + 3);
    assert_eq!(t.tracked(&n), None, "index not yet rebuilt");
    t.mark_stale();
    t.poll(&store, &[proc(5, T0, "N", "g.exe")], T0 + 6);
    assert!(t.tracked(&n).is_some());
}

/// PO decision 2026-12-09: read-only DB → launch and status in memory, no session writes, no session_ended.
#[test]
fn read_only_db_tracks_in_memory_only() {
    let tmp = tempfile::tempdir().unwrap();
    let db = tmp.path().join("ichi.db");
    let backup = tmp.path().join("b");
    {
        let mut s = Store::open_with(&db, &backup, MIGRATIONS).unwrap();
        ichi_core::sources::add(s.conn(), ichi_core::domain::Platform::Steam, None, "x").unwrap();
        seed(&mut s);
    }
    drop(
        Store::open_with(
            &db,
            &backup,
            &[MIGRATIONS, &["CREATE TABLE t (x);"]].concat(),
        )
        .unwrap(),
    );
    let store = Store::open(&db, &backup).unwrap();
    assert!(store.read_only_reason().is_some());
    assert_eq!(recover(&store).unwrap(), 0);
    let store = Mutex::new(store);
    let a = game(&store, "1");
    let before = dump(&store);
    let l = FakeLauncher::ok();
    let mut t = Tracker::new(&[]);
    assert_eq!(t.launch(&store, &l, &a, T0), (Ok(()), true));
    t.poll(&store, &[proc(5, T0, "A", "g.exe")], T0 + 3);
    assert!(matches!(
        t.tracked(&a),
        Some(Tracked::Running {
            origin: Origin::IchiLaunch,
            ..
        })
    ));
    assert_eq!(
        t.launch(&store, &l, &a, T0 + 4).0,
        Err(CoreErrorCode::GameBusy)
    );
    t.poll(&store, &[proc(5, T0, "A", "g.exe")], T0 + 70);
    t.poll(&store, &[], T0 + 73);
    let ev = t.poll(&store, &[], T0 + 76);
    assert_eq!(
        ev,
        [
            Event::StatusChanged(a.clone()),
            Event::GameExited(a.clone())
        ]
    );
    assert_eq!(dump(&store), before);
}

struct FakeWindows(AtomicUsize, bool);
impl ichi_core::sessions::window::WindowFocus for FakeWindows {
    fn focus(&self, pids: &[u32]) -> bool {
        assert_eq!(pids, [5]);
        self.0.fetch_add(1, Ordering::SeqCst);
        self.1
    }
}

/// game_focus_window: NOT_FOUND, FOCUS_WINDOW_FAILED when not running (no window call) or refused (one call).
#[test]
fn focus_window_once_and_only_when_running() {
    let store = setup();
    let a = game(&store, "1");
    let mut t = Tracker::new(&[]);
    let ok = FakeWindows(AtomicUsize::new(0), true);
    assert_eq!(
        t.focus_window(&store, &ok, "nope"),
        Err(CoreErrorCode::NotFound)
    );
    assert_eq!(
        t.focus_window(&store, &ok, &a),
        Err(CoreErrorCode::FocusWindowFailed)
    );
    assert_eq!(ok.0.load(Ordering::SeqCst), 0);
    t.poll(&store, &[proc(5, T0, "A", "g.exe")], T0);
    assert_eq!(t.focus_window(&store, &ok, &a), Ok(()));
    let refused = FakeWindows(AtomicUsize::new(0), false);
    assert_eq!(
        t.focus_window(&store, &refused, &a),
        Err(CoreErrorCode::FocusWindowFailed)
    );
    assert_eq!(refused.0.load(Ordering::SeqCst), 1, "no second attempt");
}

/// library_list data (ADR-0004): playtime is the sum of sessions, null without sessions; last session start.
#[test]
fn playtime_and_last_session_from_sessions() {
    let store = setup();
    let a = game(&store, "1");
    let entry = |id: &str| {
        repo::library_entries(store.lock().unwrap().conn())
            .unwrap()
            .into_iter()
            .find(|e| e.game_id == id)
            .unwrap()
    };
    assert_eq!(
        (entry(&a).playtime_seconds, entry(&a).last_session_at),
        (None, None)
    );
    let mut t = Tracker::new(&[]);
    let p = [proc(5, T0, "A", "g.exe")];
    t.poll(&store, &p, T0);
    t.poll(&store, &p, T0 + 125);
    t.poll(&store, &[], T0 + 128);
    let ev = t.poll(&store, &[], T0 + 131);
    assert!(ev.contains(&Event::SessionEnded {
        game_id: a.clone(),
        duration_minutes: 2
    }));
    t.poll(&store, &p, T0 + 200);
    t.poll(&store, &p, T0 + 260); // open session, counted up to last_seen_at
    let e = entry(&a);
    assert_eq!(
        (e.playtime_seconds, e.last_session_at),
        (Some(185), Some(iso(T0 + 200)))
    );
}

/// Review M1: if the path index cannot be rebuilt (DB error), the poll is skipped: no empty polls are counted,
/// so a running game does not end falsely.
#[test]
fn failed_index_rebuild_skips_the_poll() {
    let store = setup();
    let a = game(&store, "1");
    let mut t = Tracker::new(&[]);
    let p = [proc(5, T0, "A", "g.exe")];
    t.poll(&store, &p, T0);
    t.mark_stale();
    let exec = |sql: &str| store.lock().unwrap().conn().execute_batch(sql).unwrap();
    exec("ALTER TABLE installation RENAME TO installation_gone;");
    for i in 1..=3 {
        assert!(t.poll(&store, &p, T0 + 3 * i).is_empty());
    }
    assert!(matches!(t.tracked(&a), Some(Tracked::Running { .. })));
    exec("ALTER TABLE installation_gone RENAME TO installation;");
    assert!(t.poll(&store, &p, T0 + 12).is_empty());
    let rows = sessions(&store);
    assert_eq!(
        (rows.len(), rows[0].1.clone()),
        (1, None),
        "same session, still open"
    );
}

/// Review M3: the launcher runs between begin_launch and finish_launch without the tracker lock. The
/// `launching` reservation keeps GAME_BUSY for a second launch meanwhile; the outcome only touches that
/// reservation, and a non-launcher error restores the previous status.
#[test]
fn split_launch_keeps_game_busy_and_restores_on_internal_error() {
    let store = setup();
    let a = game(&store, "1");
    let mut t = Tracker::new(&[]);
    let ticket = t.begin_launch(&store, &a, T0).unwrap();
    assert_eq!(
        ticket.spec,
        ichi_core::launch::LaunchSpec::Uri("steam://rungameid/1".into())
    );
    // Launcher call pending (lock released): a second launch is refused before any launcher call.
    assert_eq!(
        t.begin_launch(&store, &a, T0 + 1).unwrap_err(),
        CoreErrorCode::GameBusy
    );
    assert_eq!(t.tracked(&a), Some(Tracked::Launching));
    assert_eq!(
        t.finish_launch(ticket, Err(CoreErrorCode::UriHandlerFailed)),
        (Err(CoreErrorCode::UriHandlerFailed), true)
    );
    assert_eq!(
        t.tracked(&a),
        Some(Tracked::Failed(CoreErrorCode::UriHandlerFailed))
    );

    // Retry after error; an internal failure restores the previous error status, no status change.
    let ticket = t.begin_launch(&store, &a, T0 + 2).unwrap();
    assert_eq!(
        t.finish_launch(ticket, Err(CoreErrorCode::Internal)),
        (Err(CoreErrorCode::Internal), false)
    );
    assert_eq!(
        t.tracked(&a),
        Some(Tracked::Failed(CoreErrorCode::UriHandlerFailed))
    );

    // The game appears while the launcher call is still pending: the result does not overwrite `running`.
    let ticket = t.begin_launch(&store, &a, T0 + 3).unwrap();
    t.poll(&store, &[proc(5, T0, "A", "g.exe")], T0 + 4);
    assert!(
        t.finish_launch(ticket, Err(CoreErrorCode::LauncherNotFound))
            .1
    );
    assert!(matches!(
        t.tracked(&a),
        Some(Tracked::Running {
            origin: Origin::IchiLaunch,
            ..
        })
    ));

    // ICHI closes while the launcher call is pending: nothing is re-reserved.
    let b = game(&store, "3");
    let ticket = t.begin_launch(&store, &b, T0 + 5).unwrap();
    t.close_all(&store, T0 + 6);
    assert_eq!(t.finish_launch(ticket, Ok(())), (Ok(()), true));
    assert_eq!(t.tracked(&b), None);
}
