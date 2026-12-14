//! Logging (ADR-0012, E2): `tracing` into a daily rotated file in `app_log_dir`, at most 7 files, level fixed
//! at `info`. Only the events listed in the T2 spec are logged; never process lists, unassigned processes, exe
//! paths, URIs or titles (ADR-0007, E5).
use std::path::Path;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::filter::LevelFilter;

pub const MAX_LOG_FILES: usize = 7;

/// The file subscriber; `init` installs it globally, tests use it scoped (`tracing::subscriber::with_default`).
pub fn subscriber(
    dir: &Path,
) -> Result<impl tracing::Subscriber + Send + Sync, Box<dyn std::error::Error>> {
    let appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("ichi")
        .filename_suffix("log")
        .max_log_files(MAX_LOG_FILES)
        .build(dir)?;
    Ok(tracing_subscriber::fmt()
        .with_writer(appender)
        .with_ansi(false)
        .with_target(false)
        .with_max_level(LevelFilter::INFO)
        .finish())
}

/// Start step 2 (ADR-0001): before the DB is opened.
pub fn init(dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    tracing::subscriber::set_global_default(subscriber(dir)?)?;
    Ok(())
}

#[cfg(test)]
pub fn read_logs(dir: &Path) -> String {
    let mut all = String::new();
    for e in std::fs::read_dir(dir).unwrap() {
        all += &std::fs::read_to_string(e.unwrap().path()).unwrap();
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs `f` with the file subscriber of `dir`. tracing caches per callsite whether anyone listens, so a
    /// callsite first hit by a parallel test without a subscriber could stay disabled. A global subscriber that
    /// answers "sometimes" for every callsite keeps that check dynamic; it never logs anything itself.
    fn with_log(dir: &Path, f: impl FnOnce()) {
        use tracing_subscriber::layer::SubscriberExt;
        static GLOBAL: std::sync::Once = std::sync::Once::new();
        GLOBAL.call_once(|| {
            let silent = tracing_subscriber::registry()
                .with(tracing_subscriber::filter::dynamic_filter_fn(|_, _| false));
            tracing::subscriber::set_global_default(silent).unwrap();
        });
        tracing::subscriber::with_default(subscriber(dir).unwrap(), f);
    }

    #[test]
    fn writes_info_with_fields_and_drops_debug() {
        let tmp = tempfile::tempdir().unwrap();
        with_log(tmp.path(), || {
            tracing::info!(game_id = "g1", platform = "steam", "launch requested");
            tracing::debug!(secret = "never", "debug line");
        });
        let files: Vec<_> = std::fs::read_dir(tmp.path()).unwrap().collect();
        assert_eq!(files.len(), 1);
        let name = files[0]
            .as_ref()
            .unwrap()
            .file_name()
            .into_string()
            .unwrap();
        assert!(
            name.starts_with("ichi.") && name.ends_with(".log"),
            "{name}"
        );
        let log = read_logs(tmp.path());
        assert!(
            log.contains("INFO") && log.contains("launch requested"),
            "{log}"
        );
        assert!(
            log.contains("game_id=\"g1\"") && log.contains("platform=\"steam\""),
            "{log}"
        );
        assert!(
            !log.contains("never") && !log.contains("debug line"),
            "{log}"
        );
    }

    struct OkLauncher;
    impl ichi_core::launch::Launcher for OkLauncher {
        fn open(&self, _uri: &str) -> Result<(), ichi_core::domain::CoreErrorCode> {
            Ok(())
        }
    }

    /// E2 / ADR-0012: with a simulated snapshot, an unassigned process never reaches the log file; neither do exe
    /// paths, install paths, URIs or titles. The assigned process is logged with gameId and pid only.
    #[test]
    fn unassigned_process_and_paths_never_reach_the_log_file() {
        use ichi_core::domain::*;
        use ichi_core::sessions::{recover, Proc, Tracker};
        use ichi_core::store::Store;
        let tmp = tempfile::tempdir().unwrap();
        let mut store = Store::open_in_memory().unwrap();
        ichi_core::sources::add(store.conn(), Platform::Steam, None, "x").unwrap();
        let snap = ScanSnapshot {
            listings: vec![ScanListing {
                external_id: "440".into(),
                title: "Secret Title".into(),
                install_path: r"D:\Lib\steamapps\common\GameDir".into(),
                state: InstallState::Installed,
                classification: Classification::Game,
                platform_last_played_at: None,
            }],
            ..Default::default()
        };
        let game_id = ichi_core::library::reconcile(store.conn_mut(), Platform::Steam, &snap, "x")
            .unwrap()[0]
            .clone();
        let store = std::sync::Mutex::new(store);
        let t0 = 1_800_000_000;
        let procs = [
            Proc {
                pid: 987_654,
                start: t0,
                exe: r"C:\Private\unassigned-tool.exe".into(),
            },
            Proc {
                pid: 31_337,
                start: t0,
                exe: r"D:\Lib\steamapps\common\GameDir\bin\game.exe".into(),
            },
        ];
        with_log(tmp.path(), || {
            let mut t = Tracker::new(&[]);
            t.launch(&store, &OkLauncher, &game_id, t0).0.unwrap();
            t.poll(&store, &procs, t0 + 3);
            t.poll(&store, &procs[..1], t0 + 6);
            t.poll(&store, &procs[..1], t0 + 9);
            recover(&store.lock().unwrap()).unwrap();
        });
        let log = read_logs(tmp.path());
        for want in [
            "launch requested",
            "launch result",
            "process detected",
            "pid=31337",
            "session started",
            "session ended",
            "end_reason=\"process_exit\"",
            "recovered_crash=0",
            &format!("game_id=\"{game_id}\""),
        ] {
            assert!(log.contains(want), "missing {want}: {log}");
        }
        for never in [
            "pid=987654",
            "unassigned-tool",
            "Private",
            "GameDir",
            "game.exe",
            ".exe",
            "steam://",
            "rungameid",
            "Secret Title",
            "\\",
        ] {
            assert!(!log.contains(never), "{never} in log: {log}");
        }
    }

    /// Review M2: a failed session INSERT is logged as `warn` without paths, and the session is not logged as
    /// persisted.
    #[test]
    fn failed_session_insert_is_logged_and_not_persisted() {
        use ichi_core::domain::*;
        use ichi_core::sessions::{Proc, Tracker};
        use ichi_core::store::Store;
        let tmp = tempfile::tempdir().unwrap();
        let mut store = Store::open_in_memory().unwrap();
        ichi_core::sources::add(store.conn(), Platform::Steam, None, "x").unwrap();
        let snap = ScanSnapshot {
            listings: vec![ScanListing {
                external_id: "440".into(),
                title: "T".into(),
                install_path: r"D:\Lib\steamapps\common\GameDir".into(),
                state: InstallState::Installed,
                classification: Classification::Game,
                platform_last_played_at: None,
            }],
            ..Default::default()
        };
        ichi_core::library::reconcile(store.conn_mut(), Platform::Steam, &snap, "x").unwrap();
        store
            .conn()
            .execute_batch("CREATE TRIGGER no_session BEFORE INSERT ON session BEGIN SELECT RAISE(ABORT, 'disk full'); END;")
            .unwrap();
        let store = std::sync::Mutex::new(store);
        let p = Proc {
            pid: 7,
            start: 1,
            exe: r"D:\Lib\steamapps\common\GameDir\g.exe".into(),
        };
        with_log(tmp.path(), || {
            Tracker::new(&[]).poll(&store, &[p], 1_800_000_000);
        });
        let log = read_logs(tmp.path());
        assert!(
            log.contains("WARN") && log.contains("session insert failed"),
            "{log}"
        );
        assert!(log.contains("persisted=false"), "{log}");
        assert!(!log.contains("GameDir") && !log.contains("\\"), "{log}");
    }

    /// Review M4: a rejected install_path is logged once per game and run, not on every index rebuild.
    #[test]
    fn rejected_install_path_is_logged_once_per_game() {
        use ichi_core::domain::*;
        use ichi_core::sessions::Tracker;
        use ichi_core::store::Store;
        let tmp = tempfile::tempdir().unwrap();
        let mut store = Store::open_in_memory().unwrap();
        ichi_core::sources::add(store.conn(), Platform::Steam, None, "x").unwrap();
        let snap = ScanSnapshot {
            listings: vec![ScanListing {
                external_id: "440".into(),
                title: "T".into(),
                install_path: r"D:\Lib\steamapps\common\GameDir".into(),
                state: InstallState::Installed,
                classification: Classification::Game,
                platform_last_played_at: None,
            }],
            ..Default::default()
        };
        ichi_core::library::reconcile(store.conn_mut(), Platform::Steam, &snap, "x").unwrap();
        store
            .conn()
            .execute_batch(r"UPDATE installation SET install_path = 'D:\Games\GameDir';")
            .unwrap();
        let store = std::sync::Mutex::new(store);
        with_log(tmp.path(), || {
            let mut t = Tracker::new(&[]);
            for i in 0..3 {
                t.mark_stale();
                t.poll(&store, &[], 1_800_000_000 + i);
            }
        });
        let log = read_logs(tmp.path());
        assert_eq!(log.matches("install_path rejected").count(), 1, "{log}");
        assert!(!log.contains("GameDir"), "{log}");
    }

    /// T2 logging: `game_launch` with a rejected Epic `install_path` is a `warn` with gameId, without the path.
    #[test]
    fn rejected_epic_install_path_is_logged_at_launch() {
        use ichi_core::domain::*;
        use ichi_core::store::repo::InstallationRow;
        let tmp = tempfile::tempdir().unwrap();
        let row = InstallationRow {
            game_id: "g-epic".into(),
            installation_id: "i".into(),
            platform: Platform::Epic,
            external_id: "ns:cat:app".into(),
            install_path: r"relative\EpicDir".into(),
            launch_exe: None,
            launch_args: None,
            working_dir: None,
            state: InstallState::Installed,
            classification: Classification::Game,
            source_active: true,
            source_root: None,
        };
        with_log(tmp.path(), || {
            assert_eq!(
                ichi_core::launch::prepare(&row),
                Err(CoreErrorCode::NotFound)
            );
        });
        let log = read_logs(tmp.path());
        assert!(
            log.contains("WARN") && log.contains("install_path rejected"),
            "{log}"
        );
        assert!(log.contains("game_id=g-epic"), "{log}");
        assert!(!log.contains("EpicDir") && !log.contains("\\"), "{log}");
    }
}
