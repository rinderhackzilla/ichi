//! App commands (ADR-0003): `Result<T, IpcError>`, no texts. Mapping core → DTO happens here.
use crate::ipc::{
    AdapterStateDto, AdapterStatusDto, AppStatusDto, DbReadOnlyReason, ErrorCode, ErrorParamsDto,
    GameDto, GameStatusChanged, InstallStateDto, IpcError, LibraryChanged, ManualOverlapDto,
    PlatformDto, PlaytimeSourceDto,
};
use crate::state::{lock_tracker, AppState};
use ichi_core::domain::{now_unix, Classification, CoreErrorCode, Platform};
use ichi_core::library;
use ichi_core::sessions::{path_ok, Tracked, LAUNCH_TIMEOUT_SECS};
use ichi_core::store::repo::{self, AdapterState, AdapterStatusRow};
use ichi_core::store::ReadOnlyReason;
use tauri::{Manager, State};
use tauri_specta::Event;

/// All non-removed library entries, including technical and hidden ones (ADR-0004), with the status (ADR-0007).
#[tauri::command]
#[specta::specta]
pub async fn library_list(state: State<'_, AppState>) -> Result<Vec<GameDto>, IpcError> {
    game_dtos(&state, None)
}

#[tauri::command]
#[specta::specta]
pub async fn game_set_favorite(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    favorite: bool,
) -> Result<(), IpcError> {
    {
        let store = state.store.lock().map_err(|_| IpcError::internal())?;
        if store.read_only_reason().is_some() {
            return Err(CoreErrorCode::InvalidInput.into());
        }
        if !repo::set_game_favorite(store.conn(), &game_id, favorite)
            .map_err(|_| IpcError::internal())?
        {
            return Err(CoreErrorCode::NotFound.into());
        }
    }
    let _ = LibraryChanged {
        game_ids: vec![game_id],
    }
    .emit(&app);
    Ok(())
}

/// Hides a game in the library or shows it again; it keeps its playtime and sessions.
#[tauri::command]
#[specta::specta]
pub async fn game_set_hidden(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    hidden: bool,
) -> Result<(), IpcError> {
    {
        let store = state.store.lock().map_err(|_| IpcError::internal())?;
        if store.read_only_reason().is_some() {
            return Err(CoreErrorCode::InvalidInput.into());
        }
        if !repo::set_game_hidden(store.conn(), &game_id, hidden)
            .map_err(|_| IpcError::internal())?
        {
            return Err(CoreErrorCode::NotFound.into());
        }
    }
    let _ = LibraryChanged {
        game_ids: vec![game_id],
    }
    .emit(&app);
    Ok(())
}

/// One ICHI play session (ADR-0007 sessions) for the play history.
#[derive(serde::Serialize, serde::Deserialize, Debug, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PlaySessionDto {
    pub game_id: String,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub minutes: u32,
}

/// Days of play history the frontend may ask for, and the most sessions one answer holds.
const MAX_HISTORY_DAYS: u32 = 366;
const MAX_HISTORY_SESSIONS: u32 = 2000;

/// ICHI play sessions of the last `days` days (one game or all), newest first. Read-only, also in read-only mode.
#[tauri::command]
#[specta::specta]
pub async fn play_history(
    state: State<'_, AppState>,
    game_id: Option<String>,
    days: u32,
) -> Result<Vec<PlaySessionDto>, IpcError> {
    if days == 0 || days > MAX_HISTORY_DAYS {
        return Err(CoreErrorCode::InvalidInput.into());
    }
    let since = ichi_core::domain::unix_to_iso(now_unix() - i64::from(days) * 86_400);
    let store = state.store.lock().map_err(|_| IpcError::internal())?;
    let sessions = repo::play_sessions(
        store.conn(),
        game_id.as_deref(),
        &since,
        MAX_HISTORY_SESSIONS,
    )
    .map_err(|_| IpcError::internal())?;
    Ok(sessions
        .into_iter()
        .map(|s| PlaySessionDto {
            game_id: s.game_id,
            started_at: s.started_at,
            ended_at: s.ended_at,
            minutes: u32::try_from(s.minutes).unwrap_or(u32::MAX),
        })
        .collect())
}

/// Library entries (all, or only `only`). Lock order: tracker before store.
pub fn game_dtos(state: &AppState, only: Option<&str>) -> Result<Vec<GameDto>, IpcError> {
    let tracker = lock_tracker(state);
    let store = state.store.lock().map_err(|_| IpcError::internal())?;
    let entries = repo::library_entries(store.conn()).map_err(|_| IpcError::internal())?;
    let visible = entries
        .iter()
        .filter(|entry| !entry.hidden && entry.classification == Classification::Game)
        .map(|entry| entry.game_id.as_str())
        .collect();
    let mut overlaps = std::collections::HashMap::<_, Vec<_>>::new();
    for pair in
        ichi_core::manual::overlaps(store.conn(), &visible).map_err(|_| IpcError::internal())?
    {
        overlaps
            .entry(pair.manual_game_id)
            .or_default()
            .push(ManualOverlapDto {
                platform_game_id: pair.platform_game_id,
                platform: pair.platform.into(),
            });
    }
    let mut unavailable = Vec::new();
    for &platform in ichi_core::sources::SUPPORTED {
        let adapter =
            repo::adapter_status(store.conn(), platform).map_err(|_| IpcError::internal())?;
        if adapter.map_or(store.read_only_reason().is_some(), |row| {
            row.state != AdapterState::Ok
        }) {
            unavailable.push(platform);
        }
    }
    Ok(entries
        .into_iter()
        .filter(|e| only.is_none_or(|id| id == e.game_id))
        .filter_map(|e| {
            let manual_overlaps = overlaps.remove(&e.game_id).unwrap_or_default();
            let tracked = tracker.tracked(&e.game_id);
            let path_valid = path_ok(e.platform, &e.install_path)
                && (e.platform != Platform::Local
                    || e.launch_exe
                        .as_deref()
                        .is_some_and(|path| std::path::Path::new(path).is_file()));
            let status = library::status(
                tracked.as_ref(),
                e.state,
                path_valid,
                unavailable.contains(&e.platform),
            );
            let (running_since, origin) = match &tracked {
                Some(Tracked::Running { since, origin }) => {
                    (Some(since.clone()), Some((*origin).into()))
                }
                _ => (None, None),
            };
            let error_code = match tracked {
                Some(Tracked::Failed(c)) => Some(c),
                _ => None,
            };
            let (playtime_minutes, playtime_source, playtime_platform) = displayed_playtime(
                e.platform_playtime_minutes
                    .filter(|_| e.platform != Platform::Local)
                    .map(|m| (e.platform, m)),
                e.playtime_seconds,
            );
            let media = |platform, prefix| {
                (e.platform == platform && e.classification != Classification::Technical)
                    .then(|| format!("{prefix}-{}", e.game_id))
            };
            let cover_id = e
                .cover_id
                .clone()
                .or_else(|| media(Platform::Epic, "epic-cover"));
            // Wide backdrops and wordmarks from the launcher itself (Steam's library cache, Epic's and GOG's public
            // catalogs). Ubisoft, EA and Battle.net offer none; there only SteamGridDB or the cover remain.
            let hero_id = e.hero_id.clone().or_else(|| {
                media(Platform::Steam, "steam-hero")
                    .or_else(|| media(Platform::Epic, "epic-hero"))
                    .or_else(|| media(Platform::Gog, "gog-hero"))
            });
            let logo_id = e.logo_id.clone().or_else(|| {
                media(Platform::Steam, "steam-logo").or_else(|| media(Platform::Epic, "epic-logo"))
            });
            Some(GameDto {
                install_state: InstallStateDto::from_core(e.state)?,
                last_played_at: e.platform_last_played_at.max(e.last_session_at),
                added_at: e.added_at,
                game_id: e.game_id,
                display_title: e.display_title,
                sort_title: e.sort_title,
                platform: e.platform.into(),
                is_technical: e.classification == Classification::Technical,
                hidden: e.hidden,
                status: status.into(),
                running_since,
                origin,
                error_code: error_code.map(Into::into),
                error_params: (error_code == Some(CoreErrorCode::LaunchTimeout)).then_some(
                    ErrorParamsDto {
                        timeout_seconds: LAUNCH_TIMEOUT_SECS,
                    },
                ),
                playtime_minutes,
                playtime_source,
                playtime_platform,
                cover_id,
                hero_id,
                logo_id,
                favorite: e.favorite,
                manual_overlaps,
            })
        })
        .collect())
}

fn displayed_playtime(
    platform_minutes: Option<(Platform, i64)>,
    ichi_seconds: Option<i64>,
) -> (Option<u32>, Option<PlaytimeSourceDto>, Option<PlatformDto>) {
    if let Some((platform, minutes)) = platform_minutes.filter(|&(_, m)| m >= 0) {
        return (
            Some(u32::try_from(minutes).unwrap_or(u32::MAX)),
            Some(PlaytimeSourceDto::Platform),
            Some(platform.into()),
        );
    }
    (
        ichi_seconds.map(|s| u32::try_from(s.max(0) / 60).unwrap_or(u32::MAX)),
        ichi_seconds.map(|_| PlaytimeSourceDto::Ichi),
        None,
    )
}

/// Pushes the current status of one game (ADR-0007).
pub fn emit_status(app: &tauri::AppHandle, state: &AppState, game_id: &str) {
    if let Ok(dtos) = game_dtos(state, Some(game_id)) {
        for g in &dtos {
            let _ = GameStatusChanged::from(g).emit(app);
        }
    }
}

/// Starts a platform game via its launcher or a manual game via its executable (ADR-0007). Progress comes as
/// `game_status_changed`. `GAME_BUSY` while launching or running, without a second launcher call.
#[tauri::command]
#[specta::specta]
pub async fn game_launch(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<(), IpcError> {
    let ticket = lock_tracker(&state).begin_launch(&state.store, &game_id, now_unix())?;
    // Review M3: the launcher call (registry lookup, ShellExecuteW) runs on a blocking thread without the
    // tracker lock; the `launching` reservation from begin_launch keeps GAME_BUSY for a second launch.
    let spec = ticket.spec.clone();
    let handle = app.clone();
    let opened = tauri::async_runtime::spawn_blocking(move || {
        spec.open(&*handle.state::<AppState>().launcher)
    })
    .await
    .unwrap_or(Err(CoreErrorCode::Internal));
    let (result, changed) = lock_tracker(&state).finish_launch(ticket, opened);
    if changed {
        emit_status(&app, &state, &game_id);
    }
    result.map_err(IpcError::from)
}

/// "In … installieren" for an owned game that is not installed: opens the game's page or install dialog in its own
/// launcher (Steam, Epic Games, GOG Galaxy). ICHI never installs anything itself. `LAUNCHER_NOT_FOUND` when the
/// launcher's link type is not registered, `LAUNCH_NOT_SUPPORTED` for platforms without such a page.
#[tauri::command]
#[specta::specta]
pub async fn game_open_install_page(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<(), IpcError> {
    use ichi_core::domain::InstallState;
    use ichi_core::launch::{
        epic_store_spec, install_scheme_allowed, install_target, InstallTarget, LaunchSpec,
    };
    let row = {
        let store = state.store.lock().map_err(|_| IpcError::internal())?;
        repo::game_installations(store.conn(), Some(&game_id))
            .map_err(|_| IpcError::internal())?
            .into_iter()
            .find(|row| row.state == InstallState::NotInstalled)
            .ok_or(CoreErrorCode::NotFound)?
    };
    let target = install_target(&row)?;
    // The Epic slug lookup and ShellExecuteW run on a blocking thread, like a launch.
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let spec = match target {
            InstallTarget::Open(spec) => spec,
            InstallTarget::EpicStore { namespace } => state
                .launcher_art
                .epic_store_slug(&namespace)
                .as_deref()
                .and_then(epic_store_spec)
                .ok_or(CoreErrorCode::LaunchNotSupported)?,
        };
        if !matches!(&spec, LaunchSpec::Uri(uri) if install_scheme_allowed(uri)) {
            return Err(CoreErrorCode::Internal);
        }
        spec.open(&*state.launcher)
    })
    .await
    .unwrap_or(Err(CoreErrorCode::Internal))
    .map_err(IpcError::from)
}

/// "Zum Spiel wechseln" (ADR-0007): one attempt; `FOCUS_WINDOW_FAILED` also when the game is not running.
#[tauri::command]
#[specta::specta]
pub async fn game_focus_window(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<(), IpcError> {
    lock_tracker(&state)
        .focus_window(&state.store, &*state.windows, &game_id)
        .map_err(IpcError::from)
}

/// Status per compiled-in adapter (ADR-0006). Before the first scan: `ok` with `scanning` true;
/// read-only DB: the last stored status, or `error` with `ADAPTER_UNAVAILABLE` if none was ever stored. A failed
/// save is reported as `error` with `INTERNAL`; `ok` with `scanning` false always has a `lastSuccessAt`. A platform
/// that is not added (or has local detection off) has no status at all (ADR-0016 A1).
#[tauri::command]
#[specta::specta]
pub async fn adapter_status_list(
    state: State<'_, AppState>,
) -> Result<Vec<AdapterStatusDto>, IpcError> {
    let store = state.store.lock().map_err(|_| IpcError::internal())?;
    let mut statuses = Vec::new();
    for &platform in ichi_core::sources::SUPPORTED {
        if ichi_core::sources::is_active(store.conn(), platform)? {
            statuses.push(adapter_status(
                platform,
                repo::adapter_status(store.conn(), platform).map_err(|_| IpcError::internal())?,
                store.read_only_reason().is_some(),
                state.scanning(platform),
            ));
        }
    }
    Ok(statuses)
}

#[cfg(test)]
pub fn steam_status(state: &AppState) -> Result<AdapterStatusDto, IpcError> {
    let store = state.store.lock().map_err(|_| IpcError::internal())?;
    let row =
        repo::adapter_status(store.conn(), Platform::Steam).map_err(|_| IpcError::internal())?;
    Ok(adapter_status(
        Platform::Steam,
        row,
        store.read_only_reason().is_some(),
        state.scanning(Platform::Steam),
    ))
}

pub fn adapter_status(
    platform: Platform,
    row: Option<AdapterStatusRow>,
    read_only: bool,
    scanning: bool,
) -> AdapterStatusDto {
    let (st, code) = match row.as_ref().map(|r| r.state) {
        // Read-only mode never scans: without a stored status the adapter is reported as unavailable.
        None if read_only => (AdapterStateDto::Error, Some(ErrorCode::AdapterUnavailable)),
        // Before the first scan: ok + scanning. No status after a finished scan means even saving the error
        // failed (QA B-02): report INTERNAL, never "ok, not scanning, no last success".
        None if !scanning => (AdapterStateDto::Error, Some(ErrorCode::Internal)),
        None | Some(AdapterState::Ok) => (AdapterStateDto::Ok, None),
        Some(AdapterState::NotInstalled) => (AdapterStateDto::NotInstalled, None),
        Some(AdapterState::Error(c)) => (AdapterStateDto::Error, Some(c.into())),
    };
    AdapterStatusDto {
        platform: platform.into(),
        state: st,
        error_code: code,
        scanning,
        last_success_at: row.and_then(|r| r.last_success_at),
    }
}

/// Database mode (ADR-0005 read-only mode); read once at start.
#[tauri::command]
#[specta::specta]
pub async fn app_status(state: State<'_, AppState>) -> Result<AppStatusDto, IpcError> {
    let store = state.store.lock().map_err(|_| IpcError::internal())?;
    let reason = store.read_only_reason().map(|r| match r {
        ReadOnlyReason::BackupFailed => DbReadOnlyReason::BackupFailed,
        ReadOnlyReason::DbNewerVersion => DbReadOnlyReason::DbNewerVersion,
    });
    Ok(AppStatusDto {
        db_read_only: reason.is_some(),
        db_read_only_reason: reason,
    })
}

#[cfg(test)]
mod tests {
    use super::steam_status;
    use crate::ipc::{AdapterStateDto, ErrorCode};
    use crate::state::{run_pending_scan, AppState, Push};
    use ichi_core::domain::*;
    use ichi_core::store::Store;
    use std::sync::Arc;
    use std::time::Duration;

    #[test]
    fn playtime_dto_keeps_platform_zero_and_falls_back_to_ichi() {
        use crate::ipc::{PlatformDto, PlaytimeSourceDto};

        assert_eq!(
            super::displayed_playtime(Some((Platform::Steam, 0)), Some(600)),
            (
                Some(0),
                Some(PlaytimeSourceDto::Platform),
                Some(PlatformDto::Steam)
            )
        );
        assert_eq!(
            super::displayed_playtime(None, Some(600)),
            (Some(10), Some(PlaytimeSourceDto::Ichi), None)
        );
        assert_eq!(super::displayed_playtime(None, None), (None, None, None));
    }

    /// `library_list`: newest `game.added_at` first; stored platform playtime (ADR-0015 schema) wins over ICHI
    /// sessions, an explicit 0 stays a platform value, and without a platform row the sessions are the fallback.
    #[test]
    fn library_list_orders_by_added_and_prefers_stored_platform_playtime() {
        use crate::ipc::{PlatformDto, PlaytimeSourceDto};
        let mut store = steam_store();
        let game = |id: &str, title: &str| ScanSnapshot {
            listings: vec![ScanListing {
                external_id: id.into(),
                title: title.into(),
                install_path: format!(r"C:\L\steamapps\common\{title}").into(),
                state: InstallState::Installed,
                classification: Classification::Game,
                platform_last_played_at: None,
            }],
            ..Default::default()
        };
        let mut ids = Vec::new();
        for (id, title, at) in [
            ("1", "Alpha", "2026-12-01T10:00:00Z"),
            ("2", "Beta", "2026-12-03T10:00:00Z"),
            ("3", "Gamma", "2026-12-02T10:00:00Z"),
        ] {
            let mut snap = ichi_core::store::repo::listings(store.conn(), Platform::Steam)
                .unwrap()
                .into_iter()
                .map(|r| game(&r.external_id, &r.title_raw).listings.remove(0))
                .collect::<Vec<_>>();
            snap.extend(game(id, title).listings);
            let snap = ScanSnapshot {
                listings: snap,
                ..Default::default()
            };
            ids.extend(
                ichi_core::library::reconcile(store.conn_mut(), Platform::Steam, &snap, at)
                    .unwrap(),
            );
        }
        let (alpha, beta, gamma) = (&ids[0], &ids[1], &ids[2]);
        store
            .conn()
            .execute_batch(&format!(
                "INSERT INTO account_link (platform, account_enabled, auth_kind, connected_at) VALUES ('steam', 1, 'api_key', 'x');
                 INSERT INTO platform_playtime SELECT id, 'local_file', 0, NULL, 'x' FROM platform_listing
                     WHERE external_id = '1';
                 INSERT INTO platform_playtime SELECT id, 'local_file', 50, NULL, 'x' FROM platform_listing
                     WHERE external_id = '2';
                 INSERT INTO platform_playtime SELECT id, 'account', 120, NULL, 'x' FROM platform_listing
                     WHERE external_id = '2';
                 INSERT INTO session (id, game_id, installation_id, started_at, ended_at, last_seen_at, origin,
                     end_reason, pid, process_start_time)
                     SELECT 's' || g, g, i.id, '2026-12-09T10:00:00Z', '2026-12-09T10:30:00Z',
                         '2026-12-09T10:30:00Z', 'detected', 'process_exit', 1, '2026-12-09T09:59:00Z'
                     FROM (SELECT '{alpha}' AS g UNION SELECT '{gamma}') JOIN edition e ON e.game_id = g
                     JOIN platform_listing l ON l.edition_id = e.id JOIN installation i ON i.listing_id = l.id;"
            ))
            .unwrap();
        let state = AppState::with_adapter(store, Arc::new(Fake(Ok(one_game()))));
        let dtos = super::game_dtos(&state, None).unwrap();
        let rows: Vec<_> = dtos
            .iter()
            .map(|g| {
                (
                    g.game_id.clone(),
                    g.added_at.as_str(),
                    g.playtime_minutes,
                    g.playtime_source,
                    g.playtime_platform,
                )
            })
            .collect();
        let steam = (Some(PlaytimeSourceDto::Platform), Some(PlatformDto::Steam));
        assert_eq!(
            rows,
            [
                (
                    beta.clone(),
                    "2026-12-03T10:00:00Z",
                    Some(120),
                    steam.0,
                    steam.1
                ),
                (
                    gamma.clone(),
                    "2026-12-02T10:00:00Z",
                    Some(30),
                    Some(PlaytimeSourceDto::Ichi),
                    None
                ),
                (
                    alpha.clone(),
                    "2026-12-01T10:00:00Z",
                    Some(0),
                    steam.0,
                    steam.1
                ),
            ]
        );
    }

    struct Fake(Result<ScanSnapshot, CoreErrorCode>);
    impl PlatformAdapter for Fake {
        fn platform(&self) -> Platform {
            Platform::Steam
        }
        fn detect(&self) -> Availability {
            Availability::Available("x".into())
        }
        fn scan(&self) -> Result<ScanSnapshot, AdapterError> {
            self.0.clone().map_err(|code| AdapterError { code })
        }
    }

    /// Steam added (ADR-0016), as after an upgrade (Q0) or the onboarding.
    fn steam_store() -> Store {
        let store = Store::open_in_memory().unwrap();
        ichi_core::sources::add(store.conn(), Platform::Steam, None, "x").unwrap();
        store
    }

    /// ADR-0016 A1/K1: a platform that is not added is not scanned and gets no status.
    #[test]
    fn startup_scan_skips_a_platform_that_is_not_added() {
        let state = AppState::with_adapter(
            Store::open_in_memory().unwrap(),
            Arc::new(Fake(Ok(one_game()))),
        );
        let mut pushes = Vec::new();
        run_pending_scan(&state, Platform::Steam, Duration::from_secs(5), |p| {
            pushes.push(p)
        });
        assert!(pushes.is_empty());
        assert!(!state.scanning(Platform::Steam));
        let store = state.store.lock().unwrap();
        assert_eq!(
            ichi_core::store::repo::adapter_status(store.conn(), Platform::Steam).unwrap(),
            None
        );
        assert!(!ichi_core::sources::is_active(store.conn(), Platform::Steam).unwrap());
    }

    fn one_game() -> ScanSnapshot {
        ScanSnapshot {
            listings: vec![ScanListing {
                external_id: "1".into(),
                title: "Game".into(),
                install_path: r"C:\L\steamapps\common\G".into(),
                state: InstallState::Installed,
                classification: Classification::Game,
                platform_last_played_at: None,
            }],
            ..Default::default()
        }
    }

    #[cfg(windows)]
    #[test]
    fn unavailable_steam_does_not_disable_epic_launch() {
        use super::{game_dtos, repo, AdapterState, PlatformDto};

        let mut store = steam_store();
        ichi_core::sources::add(store.conn(), Platform::Epic, None, "now").unwrap();
        let steam = one_game();
        let mut epic = one_game();
        epic.listings[0].install_path = r"C:\Epic\Game".into();
        ichi_core::library::reconcile(store.conn_mut(), Platform::Steam, &steam, "now").unwrap();
        ichi_core::library::reconcile(store.conn_mut(), Platform::Epic, &epic, "now").unwrap();
        repo::set_adapter_status(
            store.conn(),
            Platform::Steam,
            AdapterState::NotInstalled,
            "now",
        )
        .unwrap();
        repo::set_adapter_status(store.conn(), Platform::Epic, AdapterState::Ok, "now").unwrap();
        let state = AppState::new(store);
        let games = game_dtos(&state, None).unwrap();
        let status = |platform| {
            games
                .iter()
                .find(|g| g.platform == platform)
                .unwrap()
                .status
        };
        assert_eq!(
            status(PlatformDto::Steam),
            crate::ipc::GameStatusDto::Unavailable
        );
        assert_eq!(status(PlatformDto::Epic), crate::ipc::GameStatusDto::Ready);
    }

    /// T1b requirement: scanning = true while the start-up scan runs, then lastSuccessAt or error + code,
    /// each followed by a status push; library push only when games changed.
    #[test]
    fn startup_scan_status_sequence() {
        for (result, want_state, want_code) in [
            (Ok(one_game()), AdapterStateDto::Ok, None),
            (
                Err(CoreErrorCode::LibraryfoldersMissing),
                AdapterStateDto::Error,
                Some(ErrorCode::LibraryfoldersMissing),
            ),
        ] {
            let ok = result.is_ok();
            let state = AppState::with_adapter(steam_store(), Arc::new(Fake(result)));
            let before = steam_status(&state).unwrap();
            assert!(before.scanning, "loading indicator before the first scan");
            let mut seen = Vec::new();
            run_pending_scan(&state, Platform::Steam, Duration::from_secs(5), |p| {
                let s = steam_status(&state).unwrap();
                seen.push((
                    p,
                    s.scanning,
                    s.state,
                    s.error_code,
                    s.last_success_at.is_some(),
                ));
            });
            assert!(seen[0].1, "first push while scanning");
            let (_, scanning, st, code, success) = &seen[1];
            assert_eq!(
                (*scanning, *st, *code, *success),
                (false, want_state, want_code, ok)
            );
            assert_eq!(seen[0].0, Push::AdapterStatusChanged);
            assert_eq!(seen[1].0, Push::AdapterStatusChanged);
            assert_eq!(seen.len(), if ok { 3 } else { 2 });
        }
    }

    #[test]
    fn read_only_store_never_scans_and_is_not_scanning() {
        let tmp = tempfile::tempdir().unwrap();
        let db = tmp.path().join("ichi.db");
        drop(
            Store::open_with(
                &db,
                &tmp.path().join("b"),
                &[ichi_core::store::MIGRATIONS, &["CREATE TABLE t (x);"]].concat(),
            )
            .unwrap(),
        );
        let store = Store::open(&db, &tmp.path().join("b")).unwrap();
        let state = AppState::with_adapter(store, Arc::new(Fake(Ok(one_game()))));
        let st = steam_status(&state).unwrap();
        assert_eq!(
            (st.scanning, st.state, st.error_code),
            (
                false,
                AdapterStateDto::Error,
                Some(ErrorCode::AdapterUnavailable)
            )
        );
        let mut pushes = Vec::new();
        run_pending_scan(&state, Platform::Steam, Duration::from_secs(5), |p| {
            pushes.push(p)
        });
        assert!(pushes.is_empty(), "no scan in read-only mode");
        assert!(
            ichi_core::store::repo::library_entries(state.store.lock().unwrap().conn())
                .unwrap()
                .is_empty()
        );
    }

    fn failing_store(trigger_tables: &[&str]) -> Store {
        let store = steam_store();
        for t in trigger_tables {
            store
                .conn()
                .execute_batch(&format!(
                    "CREATE TRIGGER fail_{t} BEFORE INSERT ON {t} BEGIN SELECT RAISE(ABORT, 'disk full'); END;"
                ))
                .unwrap();
        }
        store
    }

    /// QA B-02: every scenario ends in a state the UI can tell apart; never ok + not scanning + no last success.
    #[test]
    fn status_after_startup_scan_is_never_ok_idle_without_success() {
        let scenarios: Vec<(&str, AppState, AdapterStateDto, Option<ErrorCode>)> = vec![
            (
                "success",
                AppState::with_adapter(steam_store(), Arc::new(Fake(Ok(one_game())))),
                AdapterStateDto::Ok,
                None,
            ),
            (
                "adapter error",
                AppState::with_adapter(
                    steam_store(),
                    Arc::new(Fake(Err(CoreErrorCode::LibraryfoldersInvalid))),
                ),
                AdapterStateDto::Error,
                Some(ErrorCode::LibraryfoldersInvalid),
            ),
            (
                "save fails, error stored",
                AppState::with_adapter(failing_store(&["game"]), Arc::new(Fake(Ok(one_game())))),
                AdapterStateDto::Error,
                Some(ErrorCode::Internal),
            ),
            (
                "save and status write fail",
                AppState::with_adapter(
                    failing_store(&["game", "adapter_status"]),
                    Arc::new(Fake(Ok(one_game()))),
                ),
                AdapterStateDto::Error,
                Some(ErrorCode::Internal),
            ),
        ];
        for (name, state, want_state, want_code) in scenarios {
            let mut pushes = Vec::new();
            run_pending_scan(&state, Platform::Steam, Duration::from_secs(5), |p| {
                pushes.push(p)
            });
            assert_eq!(
                pushes[..2],
                [Push::AdapterStatusChanged, Push::AdapterStatusChanged],
                "{name}"
            );
            let s = steam_status(&state).unwrap();
            assert_eq!(
                (s.state, s.error_code, s.scanning),
                (want_state, want_code, false),
                "{name}"
            );
            assert!(
                !(s.state == AdapterStateDto::Ok && s.last_success_at.is_none()),
                "{name}"
            );
        }
    }

    struct Hanging(Arc<std::sync::atomic::AtomicBool>);
    impl PlatformAdapter for Hanging {
        fn platform(&self) -> Platform {
            Platform::Steam
        }
        fn detect(&self) -> Availability {
            Availability::Available("x".into())
        }
        fn scan(&self) -> Result<ScanSnapshot, AdapterError> {
            while !self.0.load(std::sync::atomic::Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(one_game())
        }
    }

    /// Review R-01: after SCAN_TIMEOUT the UI gets error + SCAN_TIMEOUT + scanning=false with a push; the late
    /// result of the still running thread is discarded (ADR-0006) and changes neither status nor library.
    #[test]
    fn scan_timeout_is_reported_and_late_result_discarded() {
        let release = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let state = AppState::with_adapter(steam_store(), Arc::new(Hanging(release.clone())));
        let mut pushes = Vec::new();
        run_pending_scan(&state, Platform::Steam, Duration::from_millis(30), |p| {
            pushes.push(p)
        });
        assert_eq!(
            pushes,
            [Push::AdapterStatusChanged, Push::AdapterStatusChanged]
        );
        let s = steam_status(&state).unwrap();
        assert_eq!(
            (s.state, s.error_code, s.scanning),
            (AdapterStateDto::Error, Some(ErrorCode::ScanTimeout), false)
        );
        assert!(
            state.steam_worker.is_running(),
            "thread still runs, no parallel scan"
        );

        release.store(true, std::sync::atomic::Ordering::SeqCst);
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while state.steam_worker.is_running() && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(!state.steam_worker.is_running());
        let s = steam_status(&state).unwrap();
        assert_eq!(
            (s.state, s.error_code, s.scanning),
            (AdapterStateDto::Error, Some(ErrorCode::ScanTimeout), false)
        );
        let entries =
            ichi_core::store::repo::library_entries(state.store.lock().unwrap().conn()).unwrap();
        assert!(entries.is_empty(), "late result discarded");
    }

    #[test]
    fn a_timed_out_worker_rejects_rescan_and_then_scans_the_latest_changed_path() {
        use crate::state::{run_pending_scan, scan_after_change, scan_source};
        use ichi_core::{library, sources};
        use std::path::Path;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::mpsc;

        fn steam_root(root: &Path, app_id: u32) {
            let apps = root.join("steamapps");
            std::fs::create_dir_all(apps.join("common").join("New Game")).unwrap();
            std::fs::write(root.join("steam.exe"), []).unwrap();
            let path = root.to_string_lossy().replace('\\', "\\\\");
            std::fs::write(
                apps.join("libraryfolders.vdf"),
                format!(r#""libraryfolders" {{ "0" "{path}" }}"#),
            )
            .unwrap();
            std::fs::write(
                apps.join(format!("appmanifest_{app_id}.acf")),
                format!(
                    r#""AppState" {{ "appid" "{app_id}" "name" "New Game" "installdir" "New Game" "StateFlags" "4" }}"#
                ),
            )
            .unwrap();
        }

        let state = Arc::new(AppState::new(steam_store()));
        let release = Arc::new(AtomicBool::new(false));
        assert_eq!(
            library::run_scan(
                Arc::new(Hanging(release.clone())),
                state.steam_worker.clone(),
                Duration::ZERO,
            ),
            library::ScanOutcome::Failed(CoreErrorCode::ScanTimeout)
        );
        {
            let _operation = state.source_operation.lock().unwrap();
            assert_eq!(
                scan_source(&state, Platform::Steam, Duration::ZERO, |_| panic!(
                    "no scan event"
                )),
                Err(CoreErrorCode::AdapterUnavailable)
            );
            assert_eq!(
                sources::rescan(
                    &state.store,
                    Platform::Steam,
                    |_| Some(Arc::new(Fake(Ok(one_game())))),
                    state.steam_worker.clone(),
                    Duration::ZERO,
                ),
                Err(CoreErrorCode::AdapterUnavailable)
            );
        }

        let tmp = tempfile::tempdir().unwrap();
        let (done, completed) = mpsc::channel();
        for app_id in [101, 102] {
            let root = tmp.path().join(app_id.to_string());
            steam_root(&root, app_id);
            let _operation = state.source_operation.lock().unwrap();
            sources::set_root(
                state.store.lock().unwrap().conn(),
                Platform::Steam,
                Some(&root),
            )
            .unwrap();
            state.steam_scan_pending.store(true, Ordering::SeqCst);
            let deferred_state = state.clone();
            let done = done.clone();
            scan_after_change(
                &state,
                Platform::Steam,
                Duration::from_secs(5),
                |_| panic!("worker is still running"),
                move || {
                    let mut pushes = Vec::new();
                    run_pending_scan(
                        &deferred_state,
                        Platform::Steam,
                        Duration::from_secs(5),
                        |push| pushes.push(push),
                    );
                    done.send((app_id, pushes)).unwrap();
                },
            );
        }
        drop(done);
        assert!(completed.try_recv().is_err());
        release.store(true, Ordering::SeqCst);
        let (app_id, pushes) = completed.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(app_id, 102, "only the latest request runs");
        assert!(
            matches!(pushes.as_slice(), [Push::AdapterStatusChanged, Push::AdapterStatusChanged, Push::LibraryChanged(ids)] if ids.len() == 1)
        );
        assert!(!state.scanning(Platform::Steam));
        let store = state.store.lock().unwrap();
        let rows = ichi_core::store::repo::listings(store.conn(), Platform::Steam).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].external_id, "102");
    }

    struct OkLauncher;
    impl ichi_core::launch::Launcher for OkLauncher {
        fn open(&self, _uri: &str) -> Result<(), CoreErrorCode> {
            Ok(())
        }
    }

    /// library_list carries the status fields of ADR-0007: launching, then error with LAUNCH_TIMEOUT and
    /// errorParams {timeoutSeconds: 90}, then running (late start, origin ichi_launch); playtime null before.
    #[test]
    fn library_list_status_fields() {
        use crate::ipc::{ErrorParamsDto, GameStatusDto, SessionOriginDto};
        use ichi_core::sessions::Proc;
        let mut store = steam_store();
        let id = ichi_core::library::reconcile(store.conn_mut(), Platform::Steam, &one_game(), "x")
            .unwrap()[0]
            .clone();
        let mut state = AppState::with_adapter(store, Arc::new(Fake(Ok(one_game()))));
        state.launcher = Box::new(OkLauncher);
        let dto = |s: &AppState| super::game_dtos(s, Some(&id)).unwrap().remove(0);
        assert_eq!(
            (dto(&state).status, dto(&state).playtime_minutes),
            (GameStatusDto::Ready, None)
        );
        let t0 = 1_800_000_000;
        let (r, changed) =
            crate::state::lock_tracker(&state).launch(&state.store, &*state.launcher, &id, t0);
        assert_eq!((r, changed), (Ok(()), true));
        assert_eq!(dto(&state).status, GameStatusDto::Launching);
        crate::state::lock_tracker(&state).poll(&state.store, &[], t0 + 90);
        let d = dto(&state);
        assert_eq!(
            (d.status, d.error_code, d.error_params),
            (
                GameStatusDto::Error,
                Some(ErrorCode::LaunchTimeout),
                Some(ErrorParamsDto {
                    timeout_seconds: 90
                })
            )
        );
        let p = Proc {
            pid: 1,
            start: t0,
            exe: r"C:\L\steamapps\common\G\g.exe".into(),
        };
        crate::state::lock_tracker(&state).poll(&state.store, &[p], t0 + 93);
        let d = dto(&state);
        assert_eq!(
            (d.status, d.origin, d.error_code, d.running_since.is_some()),
            (
                GameStatusDto::Running,
                Some(SessionOriginDto::IchiLaunch),
                None,
                true
            )
        );
        assert_eq!(d.last_played_at.as_deref(), Some("2027-01-15T08:01:33Z"));
    }
}
