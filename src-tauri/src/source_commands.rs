use crate::commands::adapter_status;
use crate::ipc::{
    IpcError, LibraryChanged, PickedFolder, SourceChanged, SourceDto, SourceMode, SourcePart,
    SourcePlatform, SourceRootKind, SourceSuggestionDto,
};
use crate::state::{self, lock_tracker, AppState};
use ichi_core::domain::{now_iso, CoreErrorCode, Platform};
use ichi_core::library::SCAN_TIMEOUT;
use ichi_core::sources;
use ichi_core::store::{repo, Store};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Manager, State, WebviewWindow};
use tauri_specta::Event;

/// One pending selection per platform. References are opaque, platform-bound and single-use.
#[derive(Default)]
pub struct FolderPicks(HashMap<Platform, (String, PathBuf)>);

impl FolderPicks {
    fn record(&mut self, platform: Platform, path: Option<PathBuf>) -> Option<PickedFolder> {
        self.0.remove(&platform);
        let path = path?;
        let pick_ref = uuid::Uuid::new_v4().to_string();
        let validated = sources::detect_at(platform, &path).ok();
        let valid = validated.is_some();
        if let Some(root) = validated {
            self.0.insert(platform, (pick_ref.clone(), root));
        }
        Some(PickedFolder {
            pick_ref,
            display_path: display_path(path),
            valid,
        })
    }

    fn take(
        &mut self,
        platform: Platform,
        pick_ref: Option<&str>,
    ) -> Result<Option<PathBuf>, CoreErrorCode> {
        let Some(pick_ref) = pick_ref else {
            return Ok(None);
        };
        match self.0.get(&platform) {
            Some((stored_ref, _)) if stored_ref == pick_ref => {
                Ok(self.0.remove(&platform).map(|(_, path)| path))
            }
            _ => Err(CoreErrorCode::SourcePathInvalid),
        }
    }
}

fn display_path(path: PathBuf) -> String {
    path.to_string_lossy().into_owned()
}

#[tauri::command]
#[specta::specta]
pub async fn source_list(state: State<'_, AppState>) -> Result<Vec<SourceDto>, IpcError> {
    let store = state.store.lock().map_err(|_| IpcError::internal())?;
    let read_only = store.read_only_reason().is_some();
    sources::list(store.conn(), &sources::detect_installed)?
        .into_iter()
        .map(|source| {
            let suggested = source.suggested();
            let (root, root_source) = match (&source.root_override, &source.detected_root) {
                (Some(root), _) => (Some(root.clone()), Some(SourceRootKind::Manual)),
                (None, Some(root)) => (Some(root.clone()), Some(SourceRootKind::Detected)),
                _ => (None, None),
            };
            let scanning = source.local_enabled && state.scanning(source.platform);
            let adapter = source
                .local_enabled
                .then(|| adapter_status(source.platform, source.adapter, read_only, scanning));
            Ok(SourceDto {
                platform: source.platform.try_into()?,
                configured: source.configured,
                local_enabled: source.local_enabled,
                account_enabled: source.account_enabled,
                root: root.map(display_path),
                root_source,
                detected_root: source.detected_root.map(display_path),
                suggested,
                adapter_state: adapter.as_ref().map(|s| s.state),
                error_code: adapter.as_ref().and_then(|s| s.error_code),
                scanning,
                last_success_at: adapter.and_then(|s| s.last_success_at),
            })
        })
        .collect()
}

#[tauri::command]
#[specta::specta]
pub async fn source_suggestions(
    state: State<'_, AppState>,
) -> Result<Vec<SourceSuggestionDto>, IpcError> {
    let store = state.store.lock().map_err(|_| IpcError::internal())?;
    sources::suggestions(store.conn(), &sources::detect_installed)?
        .into_iter()
        .map(|(platform, root)| {
            Ok(SourceSuggestionDto {
                platform: platform.try_into()?,
                detected_root: display_path(root),
            })
        })
        .collect()
}

#[tauri::command]
#[specta::specta]
pub async fn source_pick_folder(
    window: WebviewWindow,
    platform: SourcePlatform,
) -> Result<Option<PickedFolder>, IpcError> {
    let platform = Platform::try_from(platform)?;
    #[cfg(windows)]
    return tauri::async_runtime::spawn_blocking(move || {
        let state = window.state::<AppState>();
        let mut picks = state
            .folder_picks
            .try_lock()
            .map_err(|_| IpcError::internal())?;
        let path = rfd::FileDialog::new().set_parent(&window).pick_folder();
        Ok(picks.record(platform, path))
    })
    .await
    .map_err(|_| IpcError::internal())?;

    #[cfg(not(windows))]
    {
        let _ = (window, platform);
        Err(CoreErrorCode::AdapterUnavailable.into())
    }
}

fn take_pick(
    app: &AppHandle,
    platform: Platform,
    pick_ref: Option<&str>,
) -> Result<Option<PathBuf>, IpcError> {
    let state = app.state::<AppState>();
    let root = state
        .folder_picks
        .try_lock()
        .map_err(|_| IpcError::internal())?
        .take(platform, pick_ref)?;
    Ok(root)
}

#[tauri::command]
#[specta::specta]
pub async fn source_add(
    app: AppHandle,
    platform: SourcePlatform,
    mode: SourceMode,
    pick_ref: Option<String>,
) -> Result<(), IpcError> {
    let core_platform = Platform::try_from(platform)?;
    if mode == SourceMode::AccountOnly {
        if pick_ref.is_some() {
            return Err(CoreErrorCode::InvalidInput.into());
        }
        return change_source(app, platform, core_platform, move |store| {
            sources::add_account_source(store.conn(), core_platform, &now_iso())
        })
        .await;
    }
    let root = take_pick(&app, core_platform, pick_ref.as_deref())?;
    change_source(app, platform, core_platform, move |store| {
        sources::add(store.conn(), core_platform, root.as_deref(), &now_iso())
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn source_set_root(
    app: AppHandle,
    platform: SourcePlatform,
    pick_ref: Option<String>,
) -> Result<(), IpcError> {
    let core_platform = Platform::try_from(platform)?;
    let root = take_pick(&app, core_platform, pick_ref.as_deref())?;
    change_source(app, platform, core_platform, move |store| {
        sources::set_root(store.conn(), core_platform, root.as_deref())?;
        Ok(true)
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn source_set_enabled(
    app: AppHandle,
    platform: SourcePlatform,
    part: SourcePart,
    on: bool,
) -> Result<(), IpcError> {
    let core_platform = Platform::try_from(platform)?;
    if part == SourcePart::Account {
        return crate::account_commands::account_set_enabled(app, core_platform.into(), on).await;
    }
    change_source(app, platform, core_platform, move |store| {
        let was_active = sources::is_active(store.conn(), core_platform)?;
        sources::set_local_enabled(store.conn(), core_platform, on)?;
        Ok(was_active != on)
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn source_remove(
    app: AppHandle,
    platform: SourcePlatform,
    delete_credentials: bool,
) -> Result<(), IpcError> {
    let core_platform = Platform::try_from(platform)?;
    if delete_credentials {
        crate::account_commands::account_disconnect(app.clone(), core_platform.into(), Some(false))
            .await?;
    } else {
        let accounts = app.state::<ichi_core::accounts::Accounts>();
        accounts.cancel(core_platform)?;
        accounts.cancel_sync(core_platform)?;
    }
    change_source(app, platform, core_platform, move |store| {
        sources::remove(store.conn(), core_platform, &now_iso())?;
        Ok(true)
    })
    .await
}

async fn change_source(
    app: AppHandle,
    platform: SourcePlatform,
    core_platform: Platform,
    change: impl FnOnce(&Store) -> Result<bool, CoreErrorCode> + Send + 'static,
) -> Result<(), IpcError> {
    with_source_operation(app, move |app, state| {
        let (game_ids, active) = {
            // Same order as a tracker poll and launch. Mark stale before either can observe the change.
            let mut tracker = lock_tracker(state);
            let store = state.store.lock().map_err(|_| IpcError::internal())?;
            if store.read_only_reason().is_some() {
                return Err(CoreErrorCode::AdapterUnavailable.into());
            }
            let game_ids = repo::game_ids_for_platform(store.conn(), core_platform)
                .map_err(|_| IpcError::internal())?;
            if !change(&store)? {
                return Ok(());
            }
            tracker.mark_stale();
            let active = sources::is_active(store.conn(), core_platform)?;
            // The first source event already exposes the pending scan in source_list.
            state.pending(core_platform).store(active, Ordering::SeqCst);
            (game_ids, active)
        };
        let _ = SourceChanged { platform }.emit(app);
        let _ = LibraryChanged { game_ids }.emit(app);
        if active {
            // The change is committed. A scan failure is reported through adapter status.
            let handle = app.clone();
            state::scan_after_change(
                state,
                core_platform,
                SCAN_TIMEOUT,
                |push| crate::emit_scan_push(app, core_platform, push),
                move || {
                    let state = handle.state::<AppState>();
                    state::run_pending_scan(&state, core_platform, SCAN_TIMEOUT, |push| {
                        crate::emit_scan_push(&handle, core_platform, push);
                    });
                },
            );
        }
        Ok(())
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn source_rescan(app: AppHandle, platform: SourcePlatform) -> Result<(), IpcError> {
    let platform = Platform::try_from(platform)?;
    if app.state::<AppState>().worker(platform).is_running() {
        return Err(CoreErrorCode::AdapterUnavailable.into());
    }
    with_source_operation(app, move |app, state| {
        {
            let store = state.store.lock().map_err(|_| IpcError::internal())?;
            if store.read_only_reason().is_some() {
                return Err(CoreErrorCode::AdapterUnavailable.into());
            }
            if !sources::is_active(store.conn(), platform)? {
                return Err(CoreErrorCode::SourceNotConfigured.into());
            }
        }
        if state.scanning(platform) {
            return Err(CoreErrorCode::AdapterUnavailable.into());
        }
        state::scan_source(state, platform, SCAN_TIMEOUT, |push| {
            crate::emit_scan_push(app, platform, push);
        })?;
        Ok(())
    })
    .await
}

async fn with_source_operation(
    app: AppHandle,
    operation: impl FnOnce(&AppHandle, &AppState) -> Result<(), IpcError> + Send + 'static,
) -> Result<(), IpcError> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let _operation = state
            .source_operation
            .lock()
            .map_err(|_| IpcError::internal())?;
        operation(&app, &state)
    })
    .await
    .map_err(|_| IpcError::internal())?
}

#[tauri::command]
#[specta::specta]
pub async fn onboarding_done(state: State<'_, AppState>) -> Result<bool, IpcError> {
    let store = state.store.lock().map_err(|_| IpcError::internal())?;
    Ok(sources::onboarding_done(store.conn())?)
}

#[tauri::command]
#[specta::specta]
pub async fn onboarding_complete(state: State<'_, AppState>) -> Result<(), IpcError> {
    let store = state.store.lock().map_err(|_| IpcError::internal())?;
    if store.read_only_reason().is_some() {
        return Err(CoreErrorCode::AdapterUnavailable.into());
    }
    Ok(sources::complete_onboarding(store.conn(), &now_iso())?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_refs_are_validated_platform_bound_and_single_use() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("Steam");
        std::fs::create_dir_all(root.join("steamapps")).unwrap();
        let mut picks = FolderPicks::default();
        let invalid = picks.record(Platform::Steam, Some(root.clone())).unwrap();
        assert!(!invalid.valid);
        assert_eq!(
            picks.take(Platform::Steam, Some(&invalid.pick_ref)),
            Err(CoreErrorCode::SourcePathInvalid)
        );
        std::fs::write(root.join("steam.exe"), []).unwrap();
        let valid = picks.record(Platform::Steam, Some(root.clone())).unwrap();
        assert!(valid.valid);
        assert_eq!(
            picks.take(Platform::Steam, Some(&valid.display_path)),
            Err(CoreErrorCode::SourcePathInvalid)
        );
        assert_eq!(
            picks.take(Platform::Epic, Some(&valid.pick_ref)),
            Err(CoreErrorCode::SourcePathInvalid)
        );
        assert_eq!(
            picks.take(Platform::Steam, Some(&valid.pick_ref)),
            Ok(Some(root.clone()))
        );
        assert_eq!(
            picks.take(Platform::Steam, Some(&valid.pick_ref)),
            Err(CoreErrorCode::SourcePathInvalid)
        );
        let pending = picks.record(Platform::Steam, Some(root)).unwrap();
        assert!(picks.record(Platform::Steam, None).is_none());
        assert_eq!(
            picks.take(Platform::Steam, Some(&pending.pick_ref)),
            Err(CoreErrorCode::SourcePathInvalid)
        );
    }

    #[test]
    fn source_platforms_map_both_ways() {
        assert_eq!(
            Platform::try_from(SourcePlatform::Steam),
            Ok(Platform::Steam)
        );
        assert_eq!(Platform::try_from(SourcePlatform::Epic), Ok(Platform::Epic));
        assert_eq!(Platform::try_from(SourcePlatform::Gog), Ok(Platform::Gog));
        assert_eq!(
            SourcePlatform::try_from(Platform::Gog),
            Ok(SourcePlatform::Gog)
        );
        // ADR-0018: Ubisoft, Battle.net and EA have local adapters now.
        for (source, platform) in [
            (SourcePlatform::Ubisoft, Platform::Ubisoft),
            (SourcePlatform::Battlenet, Platform::Battlenet),
            (SourcePlatform::Ea, Platform::Ea),
        ] {
            assert_eq!(Platform::try_from(source), Ok(platform));
            assert_eq!(SourcePlatform::try_from(platform), Ok(source));
        }
    }
}
