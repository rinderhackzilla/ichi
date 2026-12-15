//! App state: one DB connection behind a mutex (ADR-0005), scan workers (ADR-0006) and the session tracker
//! (ADR-0007). Lock order: tracker before store.
use ichi_core::domain::{Platform, PlatformAdapter};
use ichi_core::launch::{Launcher, ShellLauncher};
use ichi_core::library::ScanWorker;
use ichi_core::sessions::process::SystemProcesses;
use ichi_core::sessions::window::{SystemWindows, WindowFocus};
use ichi_core::sessions::{Event, Proc, ProcessSource, Tracker, PROCESS_HINTS};
use ichi_core::sources;
use ichi_core::store::Store;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub struct AppState {
    pub store: Arc<Mutex<Store>>,
    pub launcher_art: ichi_core::artwork::launcher::LauncherArt,
    /// Test override; `None` = the adapter is built from the source configuration at each scan (ADR-0016).
    pub steam: Option<Arc<dyn PlatformAdapter>>,
    /// `scan_in_progress` (ADR-0006): reset only when the scan thread really ends.
    pub steam_worker: Arc<ScanWorker>,
    /// Set while the UI waits for a scan result: until it is applied, or until the 30 s timeout drops
    /// it. This is the DTO `scanning`; it does not include a timed-out thread that is still running (review R-01).
    pub steam_scan_pending: AtomicBool,
    epic_worker: Arc<ScanWorker>,
    epic_scan_pending: AtomicBool,
    gog_worker: Arc<ScanWorker>,
    gog_scan_pending: AtomicBool,
    ubisoft_worker: Arc<ScanWorker>,
    ubisoft_scan_pending: AtomicBool,
    ea_worker: Arc<ScanWorker>,
    ea_scan_pending: AtomicBool,
    battlenet_worker: Arc<ScanWorker>,
    battlenet_scan_pending: AtomicBool,
    pub tracker: Mutex<Tracker>,
    /// Serialize source mutations with scans, including startup, so a scan cannot apply an old configuration.
    pub source_operation: Mutex<()>,
    pub folder_picks: Mutex<crate::source_commands::FolderPicks>,
    pub manual_picks: Mutex<crate::manual_commands::Picks>,
    /// Swappable so tests never start, query or focus anything real.
    pub launcher: Box<dyn Launcher>,
    pub processes: Box<dyn ProcessSource>,
    pub windows: Box<dyn WindowFocus>,
}

impl AppState {
    pub fn new(store: Store) -> Self {
        Self::build(store, None)
    }

    #[cfg(test)]
    pub fn with_adapter(store: Store, steam: Arc<dyn PlatformAdapter>) -> Self {
        Self::build(store, Some(steam))
    }

    fn build(store: Store, steam: Option<Arc<dyn PlatformAdapter>>) -> Self {
        let pending = |platform| {
            store.read_only_reason().is_none()
                && sources::is_active(store.conn(), platform).unwrap_or(false)
        };
        let steam_scan_pending = AtomicBool::new(pending(Platform::Steam));
        let epic_scan_pending = AtomicBool::new(pending(Platform::Epic));
        let gog_scan_pending = AtomicBool::new(pending(Platform::Gog));
        let ubisoft_scan_pending = AtomicBool::new(pending(Platform::Ubisoft));
        let ea_scan_pending = AtomicBool::new(pending(Platform::Ea));
        let battlenet_scan_pending = AtomicBool::new(pending(Platform::Battlenet));
        AppState {
            store: Arc::new(Mutex::new(store)),
            launcher_art: Default::default(),
            steam,
            steam_worker: Arc::default(),
            steam_scan_pending,
            epic_worker: Arc::default(),
            epic_scan_pending,
            gog_worker: Arc::default(),
            gog_scan_pending,
            ubisoft_worker: Arc::default(),
            ubisoft_scan_pending,
            ea_worker: Arc::default(),
            ea_scan_pending,
            battlenet_worker: Arc::default(),
            battlenet_scan_pending,
            tracker: Mutex::new(Tracker::new(PROCESS_HINTS)),
            source_operation: Mutex::new(()),
            folder_picks: Mutex::default(),
            manual_picks: Mutex::default(),
            launcher: Box::new(ShellLauncher),
            processes: Box::new(SystemProcesses),
            windows: Box::new(SystemWindows),
        }
    }

    /// DTO `scanning`: a scan result is still awaited. After `SCAN_TIMEOUT` the late result is discarded
    /// (ADR-0006), so nothing is awaited any more; the worker flag only keeps blocking a parallel scan.
    pub fn scanning(&self, platform: Platform) -> bool {
        self.pending(platform).load(Ordering::SeqCst)
    }

    pub fn pending(&self, platform: Platform) -> &AtomicBool {
        match platform {
            Platform::Steam => &self.steam_scan_pending,
            Platform::Epic => &self.epic_scan_pending,
            Platform::Gog => &self.gog_scan_pending,
            Platform::Ubisoft => &self.ubisoft_scan_pending,
            Platform::Ea => &self.ea_scan_pending,
            Platform::Battlenet => &self.battlenet_scan_pending,
            Platform::Local => unreachable!("only adapter platforms use scan workers"),
        }
    }

    pub fn worker(&self, platform: Platform) -> &Arc<ScanWorker> {
        match platform {
            Platform::Steam => &self.steam_worker,
            Platform::Epic => &self.epic_worker,
            Platform::Gog => &self.gog_worker,
            Platform::Ubisoft => &self.ubisoft_worker,
            Platform::Ea => &self.ea_worker,
            Platform::Battlenet => &self.battlenet_worker,
            Platform::Local => unreachable!("only adapter platforms use scan workers"),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Push {
    AdapterStatusChanged,
    LibraryChanged(Vec<String>),
}

/// Used by startup and deferred changes. The worker always reads the latest source configuration.
pub fn run_pending_scan(
    state: &AppState,
    platform: Platform,
    timeout: Duration,
    push: impl FnMut(Push),
) {
    let _operation = state
        .source_operation
        .lock()
        .unwrap_or_else(|p| p.into_inner());
    if state.scanning(platform) {
        let _ = scan_source(state, platform, timeout, push);
    }
}

/// Caller holds source_operation and has committed a change with local scanning enabled.
pub fn scan_after_change(
    state: &AppState,
    platform: Platform,
    timeout: Duration,
    push: impl FnMut(Push),
    follow_up: impl FnOnce() + Send + 'static,
) {
    if !state.worker(platform).defer_if_running(follow_up) {
        let _ = scan_source(state, platform, timeout, push);
    }
}

/// Caller holds source_operation. Used by startup and source commands with the same status lifecycle.
pub fn scan_source(
    state: &AppState,
    platform: Platform,
    timeout: Duration,
    mut push: impl FnMut(Push),
) -> Result<(), ichi_core::domain::CoreErrorCode> {
    let worker = state.worker(platform);
    if worker.is_running() {
        return Err(ichi_core::domain::CoreErrorCode::AdapterUnavailable);
    }
    state.pending(platform).store(true, Ordering::SeqCst);
    push(Push::AdapterStatusChanged);
    // On error, refresh has already stored `error{INTERNAL}` if the DB is writable; the push below reports it.
    // SOURCE_NOT_CONFIGURED: nothing to scan, no status (A1).
    let fixed = if platform == Platform::Steam {
        state.steam.clone()
    } else {
        None
    };
    let result = sources::rescan(
        &state.store,
        platform,
        |root| fixed.or_else(|| sources::adapter(platform, root)),
        worker.clone(),
        timeout,
    );
    state.pending(platform).store(false, Ordering::SeqCst);
    push(Push::AdapterStatusChanged);
    let changed = result?;
    if !changed.is_empty() {
        // ADR-0007: the path index is stale after a scan with library_changed.
        lock_tracker(state).mark_stale();
        push(Push::LibraryChanged(changed));
    }
    Ok(())
}

pub fn lock_tracker(state: &AppState) -> std::sync::MutexGuard<'_, Tracker> {
    state.tracker.lock().unwrap_or_else(|p| p.into_inner())
}

/// One tracker poll; the snapshot is taken before the lock.
pub fn poll(state: &AppState, now: i64) -> Vec<Event> {
    let procs: Vec<Proc> = state.processes.snapshot();
    lock_tracker(state).poll(&state.store, &procs, now)
}

/// Closing ICHI (E4, ADR-0001 step 2): open sessions end with `ichi_closed`. Games keep running.
pub fn close(state: &AppState, now: i64) {
    lock_tracker(state).close_all(&state.store, now);
}
