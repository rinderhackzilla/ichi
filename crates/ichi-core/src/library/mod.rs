//! Library: the only place that writes adapter data into the DB (ADR-0006), with the rule
//! "Abwesenheit belegt" (ADR-0004), plus the isolated scan run with timeout (ADR-0006, B4).
use crate::domain::{
    now_iso, path_is_under, sort_title, Availability, CoreErrorCode, GameStatus, InstallState,
    Platform, PlatformAdapter, ScanSnapshot,
};
use crate::sessions::Tracked;
use crate::store::repo::{self, AdapterState, NewListing};
use crate::store::Store;
use rusqlite::Connection;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

pub const SCAN_TIMEOUT: Duration = Duration::from_secs(30);
mod account;
pub use account::reconcile_account;

/// Apply a successful snapshot. Returns the IDs of games whose visible data changed.
pub fn reconcile(
    conn: &mut Connection,
    platform: Platform,
    snap: &ScanSnapshot,
    now: &str,
) -> rusqlite::Result<Vec<String>> {
    let tx = conn.transaction()?;
    let existing = repo::listings(&tx, platform)?;
    let mut catalog = repo::catalog_keys(&tx, platform)?;
    let by_id: HashMap<&str, &repo::ListingRow> = existing
        .iter()
        .map(|r| (r.external_id.as_str(), r))
        .collect();
    let mut changed = Vec::new();
    let mut seen = HashSet::new();

    for l in &snap.listings {
        if !seen.insert(l.external_id.as_str()) {
            continue; // adapters deliver unique IDs; a duplicate must never fail the whole scan
        }
        let path = l.install_path.to_string_lossy();
        let previous_title =
            if platform == Platform::Epic && snap.fallback_titles.contains(&l.external_id) {
                let id = catalog.get(&l.external_id).or_else(|| {
                    crate::adapters::epic::local_id(&l.external_id)
                        .and_then(|(namespace, _, _)| catalog.get(namespace))
                });
                id.map(|(_, game)| {
                    tx.query_row(
                        "SELECT display_title FROM game WHERE id = ?1",
                        [game],
                        |r| r.get::<_, String>(0),
                    )
                })
                .transpose()?
            } else {
                None
            };
        let title = previous_title.as_deref().unwrap_or(&l.title);
        let sort = sort_title(title);
        let n = NewListing {
            platform,
            external_id: &l.external_id,
            title,
            sort_title: &sort,
            classification: l.classification,
            platform_last_played_at: l.platform_last_played_at.as_deref(),
            install_path: &path,
            state: l.state,
            now,
        };
        match by_id.get(l.external_id.as_str()) {
            None => {
                if platform == Platform::Epic && !catalog.contains_key(&l.external_id) {
                    if let Some((namespace, _, _)) = crate::adapters::epic::local_id(&l.external_id)
                    {
                        if let Some(ids) = catalog.remove(namespace) {
                            // Promote the account-only listing without changing the game, listing,
                            // metadata, or entitlement IDs. The manifest supplies the launch ID.
                            tx.execute(
                                "UPDATE platform_listing SET external_id = ?1 WHERE id = ?2",
                                rusqlite::params![l.external_id, ids.0],
                            )?;
                            catalog.insert(l.external_id.clone(), ids);
                        }
                    }
                }
                if let Some((listing, game)) = catalog.get(&l.external_id) {
                    repo::update_listing_metadata(&tx, listing, game, &n)?;
                    repo::insert_installation(&tx, listing, &n)?;
                    changed.push(game.clone());
                } else {
                    changed.push(repo::insert_listing(&tx, &n)?);
                }
            }
            Some(row) => {
                let differs = row.title_raw != title
                    || row.state != l.state
                    || row.classification != l.classification
                    || row.platform_last_played_at != l.platform_last_played_at
                    || row.install_path != path;
                repo::update_seen_listing(&tx, row, &n)?;
                if differs {
                    changed.push(row.game_id.clone());
                }
            }
        }
        if platform == Platform::Epic
            || (platform != Platform::Local && snap.launch_executables.contains_key(&l.external_id))
        {
            let exe = snap
                .launch_executables
                .get(&l.external_id)
                .map(|p| p.to_string_lossy());
            if tx.execute(
                "UPDATE installation SET launch_exe = ?1
                 WHERE launch_exe IS NOT ?1 AND listing_id = (
                     SELECT id FROM platform_listing WHERE platform = ?3 AND external_id = ?2
                 )",
                rusqlite::params![exe.as_deref(), l.external_id, platform.as_str()],
            )? != 0
            {
                if let Some(row) = by_id.get(l.external_id.as_str()) {
                    changed.push(row.game_id.clone());
                }
            }
        }
    }

    let unreadable: HashSet<&str> = snap.unreadable_ids.iter().map(String::as_str).collect();
    for row in existing
        .iter()
        .filter(|r| !seen.contains(r.external_id.as_str()) && r.state != InstallState::Removed)
    {
        if unreadable.contains(row.external_id.as_str()) {
            continue; // defective or incomplete manifest: no change
        }
        let target = if snap
            .unavailable_roots
            .iter()
            .any(|root| path_is_under(Path::new(&row.install_path), root))
        {
            InstallState::Missing
        } else if snap.unattributed_errors {
            continue; // a defective file without ID could be this listing: no `removed` in this scan
        } else {
            InstallState::Removed
        };
        if target != row.state {
            repo::set_installation_state(&tx, &row.installation_id, target, now)?;
            changed.push(row.game_id.clone());
        }
    }
    if !snap.local_playtime.is_empty() {
        let catalog = repo::catalog_keys(&tx, platform)?;
        for value in &snap.local_playtime {
            if let Some((listing, game)) = catalog.get(&value.external_id) {
                if account::upsert_playtime(&tx, listing, "local_file", value, now)? {
                    changed.push(game.clone());
                }
            }
        }
    }
    changed.extend(crate::manual::record_overlaps(&tx, platform, now)?);
    tx.commit()?;
    let mut reported = HashSet::new();
    changed.retain(|id| reported.insert(id.clone()));
    Ok(changed)
}

#[derive(Debug, PartialEq, Eq)]
pub enum ScanOutcome {
    Snapshot(ScanSnapshot),
    NotInstalled,
    Failed(CoreErrorCode),
    /// A previous scan of this adapter is still running (e.g. after a timeout); nothing changes.
    Skipped,
}

#[derive(Default)]
pub struct ScanWorker {
    state: Mutex<ScanWorkerState>,
}

#[derive(Default)]
struct ScanWorkerState {
    running: bool,
    deferred: Option<Box<dyn FnOnce() + Send>>,
}

impl ScanWorker {
    pub fn is_running(&self) -> bool {
        self.state.lock().unwrap_or_else(|p| p.into_inner()).running
    }

    /// Coalesce follow-up requests while a worker is still running. If idle, the caller can scan now.
    pub fn defer_if_running(&self, follow_up: impl FnOnce() + Send + 'static) -> bool {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        if state.running {
            state.deferred = Some(Box::new(follow_up));
        }
        state.running
    }

    fn start(&self) -> bool {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        !std::mem::replace(&mut state.running, true)
    }

    fn finish(&self) -> Option<Box<dyn FnOnce() + Send>> {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        state.running = false;
        state.deferred.take()
    }
}

/// `detect` + `scan` on a worker thread, awaited with `timeout`. A timeout does not abort the thread; its late
/// result is dropped, and the worker stays busy until its scan finishes.
pub fn run_scan(
    adapter: Arc<dyn PlatformAdapter>,
    worker: Arc<ScanWorker>,
    timeout: Duration,
) -> ScanOutcome {
    if !worker.start() {
        return ScanOutcome::Skipped;
    }
    let (tx, rx) = mpsc::channel();
    let active_worker = worker.clone();
    let spawned = std::thread::Builder::new()
        .name("ichi-scan".into())
        .spawn(move || {
            let r =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match adapter.detect() {
                    Availability::Available(_) => match adapter.scan() {
                        Ok(s) => ScanOutcome::Snapshot(s),
                        Err(e) => ScanOutcome::Failed(e.code),
                    },
                    Availability::NotInstalled => ScanOutcome::NotInstalled,
                    Availability::Error(c) => ScanOutcome::Failed(c),
                }));
            let follow_up = active_worker.finish();
            let _ = tx.send(r.unwrap_or(ScanOutcome::Failed(CoreErrorCode::Internal)));
            if let Some(follow_up) = follow_up {
                follow_up();
            }
        });
    if spawned.is_err() {
        if let Some(follow_up) = worker.finish() {
            follow_up();
        }
        return ScanOutcome::Failed(CoreErrorCode::Internal);
    }
    match rx.recv_timeout(timeout) {
        Ok(o) => o,
        Err(mpsc::RecvTimeoutError::Timeout) => ScanOutcome::Failed(CoreErrorCode::ScanTimeout),
        Err(mpsc::RecvTimeoutError::Disconnected) => ScanOutcome::Failed(CoreErrorCode::Internal),
    }
}

/// Persist a scan outcome. Only a snapshot touches installations; every failure leaves them unchanged.
/// Returns changed game IDs and whether the adapter status was written.
pub fn apply_outcome(
    store: &mut Store,
    platform: Platform,
    outcome: &ScanOutcome,
) -> rusqlite::Result<(Vec<String>, bool)> {
    if store.read_only_reason().is_some() {
        return Ok((Vec::new(), false));
    }
    let now = now_iso();
    let (changed, state) = match outcome {
        ScanOutcome::Snapshot(s) => (
            reconcile(store.conn_mut(), platform, s, &now)?,
            AdapterState::Ok,
        ),
        ScanOutcome::NotInstalled => (Vec::new(), AdapterState::NotInstalled),
        ScanOutcome::Failed(c) => (Vec::new(), AdapterState::Error(*c)),
        ScanOutcome::Skipped => return Ok((Vec::new(), false)),
    };
    repo::set_adapter_status(store.conn(), platform, state, &now)?;
    Ok((changed, true))
}

/// One full refresh of an adapter: no scan at all in read-only mode (ADR-0005); the store lock is not held
/// while the adapter runs. `None` means a previous worker still owns the scan slot.
pub fn refresh(
    store: &Mutex<Store>,
    adapter: Arc<dyn PlatformAdapter>,
    worker: Arc<ScanWorker>,
    timeout: Duration,
) -> rusqlite::Result<Option<Vec<String>>> {
    let platform = adapter.platform();
    if store
        .lock()
        .map(|s| s.read_only_reason().is_some())
        .unwrap_or(true)
    {
        return Ok(Some(Vec::new()));
    }
    let outcome = run_scan(adapter, worker, timeout);
    if matches!(outcome, ScanOutcome::Skipped) {
        return Ok(None);
    }
    let mut guard = store
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    apply_outcome(&mut guard, platform, &outcome)
        .map(|(changed, _)| Some(changed))
        .inspect_err(|_| {
            // QA B-02: a failed save must not leave the old or no status; record it if the DB is still writable.
            let error = AdapterState::Error(CoreErrorCode::Internal);
            let _ = repo::set_adapter_status(guard.conn(), platform, error, &now_iso());
        })
}

/// Game status (ADR-0007), priority top to bottom: tracker (`launching`/`running`), in-memory `error`, `missing`
/// (installation state or a stored path that fails the re-check), `unavailable` (adapter), `ready`.
pub fn status(
    tracked: Option<&Tracked>,
    state: InstallState,
    path_ok: bool,
    adapter_unavailable: bool,
) -> GameStatus {
    match tracked {
        Some(Tracked::Launching) => GameStatus::Launching,
        Some(Tracked::Running { .. }) => GameStatus::Running,
        Some(Tracked::Failed(_)) => GameStatus::Error,
        None if state == InstallState::NotInstalled => GameStatus::NotInstalled,
        None if state != InstallState::Installed || !path_ok => GameStatus::Missing,
        None if adapter_unavailable => GameStatus::Unavailable,
        None => GameStatus::Ready,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sessions::Origin;

    #[test]
    fn status_priorities() {
        use InstallState::*;
        let running = Tracked::Running {
            since: "x".into(),
            origin: Origin::Detected,
        };
        let failed = Tracked::Failed(CoreErrorCode::LaunchTimeout);
        assert_eq!(
            status(Some(&Tracked::Launching), Missing, false, true),
            GameStatus::Launching
        );
        assert_eq!(
            status(Some(&running), Installed, true, true),
            GameStatus::Running
        );
        assert_eq!(
            status(Some(&failed), Missing, true, true),
            GameStatus::Error
        );
        assert_eq!(status(None, Missing, true, true), GameStatus::Missing);
        assert_eq!(status(None, Installed, false, false), GameStatus::Missing);
        assert_eq!(status(None, Installed, true, true), GameStatus::Unavailable);
        assert_eq!(status(None, Installed, true, false), GameStatus::Ready);
    }
}
