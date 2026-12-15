//! Session tracking (ADR-0007): polls process snapshots, maps them to games via the path index, keeps the
//! in-memory status (`launching`, `running`, `error`) and writes sessions. Only assigned processes lead to data or
//! log lines (E5, ADR-0012). Lock order: the tracker lock is held by the caller, the store lock is taken inside.
use crate::adapters::steam::is_valid_install_path;
use crate::domain::{
    path_is_under, path_key, unix_to_iso, Classification, CoreErrorCode, InstallState, Platform,
};
use crate::launch::{self, Launcher};
use crate::store::repo;
use crate::store::Store;
use rusqlite::params;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

pub mod process;
pub mod window;

pub const POLL_INTERVAL: Duration = Duration::from_secs(3);
/// Polls without a matching process before a session ends (handover from stub to game).
pub const EMPTY_POLLS_TO_END: u8 = 2;
/// Fixed in T2; "configurable" needs the settings (README T2).
pub const LAUNCH_TIMEOUT_SECS: u32 = 90;
pub const HEARTBEAT_SECS: i64 = 60;
/// `process_hints` (ADR-0007): exe file names that never count as the game. S2 delivered no entry.
pub const PROCESS_HINTS: &[&str] = &[];

/// One process of a snapshot. `exe` is used for matching in memory only and never logged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proc {
    pub pid: u32,
    /// Process start, Unix seconds.
    pub start: i64,
    pub exe: PathBuf,
}

pub trait ProcessSource: Send + Sync {
    fn snapshot(&self) -> Vec<Proc>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    IchiLaunch,
    Detected,
}

impl Origin {
    pub fn as_str(self) -> &'static str {
        match self {
            Origin::IchiLaunch => "ichi_launch",
            Origin::Detected => "detected",
        }
    }
}

/// The tracker's part of the game status (ADR-0007 priorities 1 and 2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tracked {
    Launching,
    Running { since: String, origin: Origin },
    Failed(CoreErrorCode),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    StatusChanged(String),
    /// Only for `process_exit` with a written session (RQ-LS2; read-only DB: none).
    SessionEnded {
        game_id: String,
        duration_minutes: u32,
    },
    LibraryChanged(Vec<String>),
    /// A running game's last process ended (foreground after game end).
    GameExited(String),
}

struct IndexEntry {
    game_id: String,
    installation_id: String,
    root: PathBuf,
    exe_key: Option<String>,
    exe_parent: Option<PathBuf>,
    local: bool,
}

struct Run {
    session_id: String,
    installation_id: String,
    started: i64,
    origin: Origin,
    /// `false` in read-only mode or when the insert failed: the session lives in memory only.
    persisted: bool,
    procs: Vec<(u32, i64)>,
    empty_polls: u8,
    last_seen: i64,
    last_heartbeat: i64,
}

enum Phase {
    Launching { since: i64 },
    Running(Run),
    Failed(CoreErrorCode),
}

/// A checked launch waiting for its launcher call (`Tracker::begin_launch` → `finish_launch`).
#[derive(Debug)]
pub struct LaunchTicket {
    pub spec: launch::LaunchSpec,
    game_id: String,
    /// The `error` code before this attempt, restored if the attempt fails without a launcher error.
    prev: Option<CoreErrorCode>,
}

pub struct Tracker {
    hints: Vec<String>,
    /// `None` = stale, rebuilt before the next match.
    index: Option<Vec<IndexEntry>>,
    games: HashMap<String, Phase>,
    closed: bool,
    /// Games whose rejected `install_path` was already logged in this run (warn once per game_id).
    rejected_logged: HashSet<String>,
}

fn lock(store: &Mutex<Store>) -> MutexGuard<'_, Store> {
    store.lock().unwrap_or_else(|p| p.into_inner())
}

impl Tracker {
    pub fn new(hints: &[&str]) -> Self {
        Tracker {
            hints: hints.iter().map(|h| h.to_lowercase()).collect(),
            index: None,
            games: HashMap::new(),
            closed: false,
            rejected_logged: HashSet::new(),
        }
    }

    /// After a scan with `library_changed` (ADR-0007); rebuilt before the next match.
    pub fn mark_stale(&mut self) {
        self.index = None;
    }

    pub fn tracked(&self, game_id: &str) -> Option<Tracked> {
        Some(match self.games.get(game_id)? {
            Phase::Launching { .. } => Tracked::Launching,
            Phase::Running(r) => Tracked::Running {
                since: unix_to_iso(r.started),
                origin: r.origin,
            },
            Phase::Failed(c) => Tracked::Failed(*c),
        })
    }

    /// PIDs of the running game's processes from the last poll (for `game_focus_window`).
    pub fn running_pids(&self, game_id: &str) -> Vec<u32> {
        match self.games.get(game_id) {
            Some(Phase::Running(r)) => r.procs.iter().map(|p| p.0).collect(),
            _ => Vec::new(),
        }
    }

    /// `game_focus_window` (ADR-0007): `NOT_FOUND` for an unknown game, `FOCUS_WINDOW_FAILED` if it is not
    /// running or no window could be focused. One attempt only, never retried.
    pub fn focus_window(
        &self,
        store: &Mutex<Store>,
        windows: &dyn window::WindowFocus,
        game_id: &str,
    ) -> Result<(), CoreErrorCode> {
        let known = repo::game_installations(lock(store).conn(), Some(game_id))
            .map_err(|_| CoreErrorCode::Internal)?;
        let result = if known.is_empty() {
            Err(CoreErrorCode::NotFound)
        } else {
            let pids = self.running_pids(game_id);
            if !pids.is_empty() && windows.focus(&pids) {
                Ok(())
            } else {
                Err(CoreErrorCode::FocusWindowFailed)
            }
        };
        match result {
            Ok(()) => tracing::info!(game_id, result = "ok", "focus window"),
            Err(c) => tracing::info!(game_id, result = c.as_str(), "focus window"),
        }
        result
    }

    /// `game_launch` (ADR-0007) in one go, launcher called under the caller's lock. The app splits it into
    /// `begin_launch` and `finish_launch` so the launcher runs without the tracker lock.
    pub fn launch(
        &mut self,
        store: &Mutex<Store>,
        launcher: &dyn Launcher,
        game_id: &str,
        now: i64,
    ) -> (Result<(), CoreErrorCode>, bool) {
        match self.begin_launch(store, game_id, now) {
            Ok(ticket) => {
                let opened = ticket.spec.open(launcher);
                self.finish_launch(ticket, opened)
            }
            Err(c) => (Err(c), false),
        }
    }

    /// First half of `game_launch`: all checks before the launcher call (`GAME_BUSY` while `launching`/`running`,
    /// a retry after `error` is allowed). On success the game is reserved as `launching`, so a second launch
    /// gets `GAME_BUSY` while the launcher call is still running. Errors are final and logged here.
    pub fn begin_launch(
        &mut self,
        store: &Mutex<Store>,
        game_id: &str,
        now: i64,
    ) -> Result<LaunchTicket, CoreErrorCode> {
        let row = repo::game_installations(lock(store).conn(), Some(game_id))
            .map(|rows| rows.into_iter().next());
        let platform = match &row {
            Ok(Some(r)) => r.platform.as_str(),
            _ => "unknown",
        };
        tracing::info!(game_id, platform, "launch requested");
        let spec = match row {
            Err(_) => Err(CoreErrorCode::Internal),
            Ok(None) => Err(CoreErrorCode::NotFound),
            Ok(Some(_)) if self.closed => Err(CoreErrorCode::Internal),
            Ok(Some(_))
                if matches!(
                    self.games.get(game_id),
                    Some(Phase::Launching { .. } | Phase::Running(_))
                ) =>
            {
                Err(CoreErrorCode::GameBusy)
            }
            Ok(Some(r)) => launch::prepare(&r),
        };
        let spec = spec.inspect_err(|c| {
            tracing::info!(game_id, result = c.as_str(), "launch result");
        })?;
        let prev = match self.games.get(game_id) {
            Some(Phase::Failed(c)) => Some(*c),
            _ => None,
        };
        self.games
            .insert(game_id.to_owned(), Phase::Launching { since: now });
        Ok(LaunchTicket {
            spec,
            game_id: game_id.to_owned(),
            prev,
        })
    }

    /// Second half of `game_launch`, after the launcher call. Returns the result and whether the status changed.
    pub fn finish_launch(
        &mut self,
        ticket: LaunchTicket,
        opened: Result<(), CoreErrorCode>,
    ) -> (Result<(), CoreErrorCode>, bool) {
        let game_id = ticket.game_id.as_str();
        // Only touch the reservation: a poll may have moved the game on, or ICHI may be closing.
        let reserved = matches!(self.games.get(game_id), Some(Phase::Launching { .. }));
        let changed = match opened {
            Ok(()) => true,
            Err(
                c @ (CoreErrorCode::LauncherNotFound
                | CoreErrorCode::UriHandlerFailed
                | CoreErrorCode::SpawnFailed),
            ) => {
                if reserved {
                    self.games.insert(game_id.to_owned(), Phase::Failed(c));
                }
                true
            }
            Err(_) => {
                if reserved {
                    match ticket.prev {
                        Some(c) => self.games.insert(game_id.to_owned(), Phase::Failed(c)),
                        None => self.games.remove(game_id),
                    };
                }
                false
            }
        };
        match opened {
            Ok(()) => tracing::info!(game_id, result = "ok", "launch result"),
            Err(c) => tracing::info!(game_id, result = c.as_str(), "launch result"),
        }
        (opened, changed)
    }

    /// One poll with a snapshot taken by the caller (outside the lock).
    pub fn poll(&mut self, store: &Mutex<Store>, procs: &[Proc], now: i64) -> Vec<Event> {
        if self.closed {
            return Vec::new();
        }
        if self.index.is_none() {
            // On a DB error the index stays stale and this poll is skipped entirely: no empty polls are
            // counted, so running games cannot end falsely. Retried next poll.
            match build_index(&lock(store), &mut self.rejected_logged) {
                Ok(index) => self.index = Some(index),
                Err(_) => return Vec::new(),
            }
        }
        // A rebuild can drop a disabled source or an old install path. Keep the identities
        // already assigned to open sessions, while the index controls all new assignments.
        let running_processes: HashMap<_, _> = self
            .games
            .iter()
            .filter_map(|(id, phase)| match phase {
                Phase::Running(run) => Some((id, run)),
                _ => None,
            })
            .flat_map(|(id, run)| {
                run.procs
                    .iter()
                    .map(move |&process| (process, (id, &run.installation_id)))
            })
            .collect();
        let mut matched: HashMap<String, (String, Vec<(u32, i64)>)> = HashMap::new();
        for p in procs {
            let identity = (p.pid, p.start);
            if let Some(&(game_id, installation_id)) = running_processes.get(&identity) {
                matched
                    .entry(game_id.clone())
                    .or_insert_with(|| (installation_id.clone(), Vec::new()))
                    .1
                    .push(identity);
                continue;
            }
            let name = p
                .exe
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if self.hints.contains(&name) {
                continue;
            }
            let entries = self.index.iter().flatten();
            let exe_key = path_key(&p.exe);
            let launching = |e: &IndexEntry| {
                matches!(self.games.get(&e.game_id), Some(Phase::Launching { .. }))
            };
            let exact = entries
                .clone()
                .filter(|e| e.exe_key.as_deref() == Some(exe_key.as_str()))
                .min_by_key(|e| (!launching(e), e.local));
            let Some(e) = exact.or_else(|| {
                entries
                    .filter(|e| {
                        path_is_under(&p.exe, &e.root)
                            || e.exe_parent
                                .as_ref()
                                .is_some_and(|root| path_is_under(&p.exe, root))
                    })
                    .min_by_key(|e| (!launching(e), e.local))
            }) else {
                continue; // unassigned: neither stored nor logged (E5)
            };
            matched
                .entry(e.game_id.clone())
                .or_insert_with(|| (e.installation_id.clone(), Vec::new()))
                .1
                .push(identity);
        }

        let seen: HashSet<String> = matched.keys().cloned().collect();
        let mut events = Vec::new();
        let writable = lock(store).read_only_reason().is_none();
        for (game_id, (installation_id, mut found)) in matched {
            found.sort_by_key(|&(pid, start)| (start, pid));
            match self.games.get_mut(&game_id) {
                Some(Phase::Running(run)) => {
                    for &(pid, start) in &found {
                        if !run.procs.contains(&(pid, start)) {
                            tracing::info!(game_id, pid, "process detected");
                        }
                    }
                    run.procs = found;
                    run.empty_polls = 0;
                    run.last_seen = now;
                    if run.persisted && now - run.last_heartbeat >= HEARTBEAT_SECS {
                        let ok = lock(store)
                            .conn()
                            .execute(
                                "UPDATE session SET last_seen_at = ?2 WHERE id = ?1",
                                params![run.session_id, unix_to_iso(now)],
                            )
                            .is_ok();
                        if ok {
                            run.last_heartbeat = now;
                        }
                    }
                }
                phase => {
                    let origin = match phase {
                        Some(Phase::Launching { .. })
                        | Some(Phase::Failed(CoreErrorCode::LaunchTimeout)) => Origin::IchiLaunch,
                        _ => Origin::Detected,
                    };
                    for &(pid, _) in &found {
                        tracing::info!(game_id, pid, "process detected");
                    }
                    let (pid, start) = found[0];
                    let session_id = uuid::Uuid::new_v4().to_string();
                    let persisted = writable
                        && lock(store)
                            .conn()
                            .execute(
                                "INSERT INTO session (id, game_id, installation_id, started_at, last_seen_at, origin,
                                    pid, process_start_time) VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6, ?7)",
                                params![
                                    session_id,
                                    game_id,
                                    installation_id,
                                    unix_to_iso(now),
                                    origin.as_str(),
                                    i64::from(pid),
                                    unix_to_iso(start)
                                ],
                            )
                            .is_ok();
                    if writable && !persisted {
                        tracing::warn!(
                            game_id,
                            "session insert failed, session kept in memory only"
                        );
                    }
                    tracing::info!(
                        session_id,
                        game_id,
                        origin = origin.as_str(),
                        persisted,
                        "session started"
                    );
                    self.games.insert(
                        game_id.clone(),
                        Phase::Running(Run {
                            session_id,
                            installation_id,
                            started: now,
                            origin,
                            persisted,
                            procs: found,
                            empty_polls: 0,
                            last_seen: now,
                            last_heartbeat: now,
                        }),
                    );
                    events.push(Event::StatusChanged(game_id));
                }
            }
        }

        let mut ended = Vec::new();
        for (game_id, phase) in self.games.iter_mut() {
            match phase {
                Phase::Running(run) if !seen.contains(game_id) => {
                    run.empty_polls += 1;
                    if run.empty_polls >= EMPTY_POLLS_TO_END {
                        ended.push(game_id.clone());
                    }
                }
                Phase::Launching { since } if now - *since >= i64::from(LAUNCH_TIMEOUT_SECS) => {
                    tracing::info!(game_id = %game_id, "launch timeout");
                    *phase = Phase::Failed(CoreErrorCode::LaunchTimeout);
                    events.push(Event::StatusChanged(game_id.clone()));
                }
                _ => {}
            }
        }
        for game_id in ended {
            let Some(Phase::Running(run)) = self.games.remove(&game_id) else {
                continue;
            };
            let written = end_session(store, &run, run.last_seen, "process_exit");
            events.push(Event::StatusChanged(game_id.clone()));
            if written {
                events.push(Event::SessionEnded {
                    game_id: game_id.clone(),
                    duration_minutes: u32::try_from((run.last_seen - run.started) / 60)
                        .unwrap_or(u32::MAX),
                });
                events.push(Event::LibraryChanged(vec![game_id.clone()]));
            }
            events.push(Event::GameExited(game_id));
        }
        events
    }

    /// Closing ICHI (E4): open sessions end with `ichi_closed`; game processes are left alone. No events.
    pub fn close_all(&mut self, store: &Mutex<Store>, now: i64) {
        self.closed = true;
        for (_, phase) in self.games.drain() {
            if let Phase::Running(run) = phase {
                end_session(store, &run, now, "ichi_closed");
            }
        }
    }
}

/// Writes the end of a session if it was persisted; logs it either way. Returns whether the row was written.
fn end_session(store: &Mutex<Store>, run: &Run, ended: i64, reason: &str) -> bool {
    let written = run.persisted
        && lock(store)
            .conn()
            .execute(
                "UPDATE session SET ended_at = ?2, last_seen_at = ?2, end_reason = ?3 WHERE id = ?1 AND ended_at IS NULL",
                params![run.session_id, unix_to_iso(ended), reason],
            )
            .is_ok_and(|n| n == 1);
    tracing::info!(
        session_id = %run.session_id,
        end_reason = reason,
        duration_seconds = ended - run.started,
        "session ended"
    );
    written
}

/// Re-check platform installation paths before adding them to the session index (ADR-0007).
pub fn path_ok(platform: Platform, install_path: &str) -> bool {
    match platform {
        Platform::Steam => is_valid_install_path(install_path),
        Platform::Epic => crate::adapters::epic::valid_install_path(install_path),
        Platform::Gog => crate::adapters::gog::valid_install_path(install_path),
        Platform::Ubisoft | Platform::Ea | Platform::Battlenet => {
            crate::adapters::win::valid_dir(install_path)
        }
        Platform::Local => std::path::Path::new(install_path).is_dir(),
    }
}

/// Path index: installed installations of active sources (ADR-0016 K4) with effective classification `game` and a
/// valid path only.
fn build_index(
    store: &Store,
    rejected_logged: &mut HashSet<String>,
) -> rusqlite::Result<Vec<IndexEntry>> {
    Ok(repo::game_installations(store.conn(), None)?
        .into_iter()
        .filter(|r| r.state == InstallState::Installed && r.classification == Classification::Game)
        .filter(|r| r.source_active)
        .filter(|r| {
            let ok = path_ok(r.platform, &r.install_path);
            if !ok && rejected_logged.insert(r.game_id.clone()) {
                tracing::warn!(game_id = %r.game_id, "install_path rejected");
            }
            ok
        })
        .filter_map(|r| {
            use std::path::Path;
            let root = PathBuf::from(r.install_path);
            let local = r.platform == Platform::Local;
            let exe = r.launch_exe.as_deref().map(Path::new);
            if local && !exe.is_some_and(|exe| exe.is_absolute() && exe.is_file()) {
                return None;
            }
            let exe_parent = exe
                .filter(|exe| local && !path_is_under(exe, &root))
                .and_then(Path::parent)
                .map(Path::to_path_buf);
            Some(IndexEntry {
                game_id: r.game_id,
                installation_id: r.installation_id,
                root,
                exe_key: exe.map(path_key),
                exe_parent,
                local,
            })
        })
        .collect())
}

/// Start-up recovery (ADR-0001, ADR-0007), after the DB is opened and before the window: open sessions end at
/// their `last_seen_at` with `recovered_crash`. Read-only DB: nothing is written.
pub fn recover(store: &Store) -> rusqlite::Result<usize> {
    if store.read_only_reason().is_some() {
        return Ok(0);
    }
    let n = store.conn().execute(
        "UPDATE session SET ended_at = last_seen_at, end_reason = 'recovered_crash' WHERE ended_at IS NULL",
        [],
    )?;
    tracing::info!(recovered_crash = n, "recovery");
    Ok(n)
}
