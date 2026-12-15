use crate::ipc::{
    AccountStatusChanged, AccountStatusDto, AccountSyncProgress, AchievementDto, IpcError,
    LibraryChanged, PlatformDto,
};
use crate::state::AppState;
use ichi_core::accounts::{Accounts, LoginRequest, PLATFORMS};
use ichi_core::domain::{CoreErrorCode as Code, Platform};
use ichi_core::secrets::Secret;
use ichi_core::store::repo;
use tauri::{AppHandle, Manager, State};
use tauri_specta::Event;

fn account_platform(platform: PlatformDto) -> Result<Platform, IpcError> {
    match platform {
        PlatformDto::Steam => Ok(Platform::Steam),
        PlatformDto::Epic => Ok(Platform::Epic),
        PlatformDto::Gog => Ok(Platform::Gog),
        // ADR-0018: the new launchers are local sources only; no account connector yet.
        PlatformDto::Ubisoft | PlatformDto::Ea | PlatformDto::Battlenet | PlatformDto::Local => {
            Err(Code::AdapterUnavailable.into())
        }
    }
}

#[tauri::command]
#[specta::specta]
pub async fn account_status_list(
    state: State<'_, AppState>,
    accounts: State<'_, Accounts>,
) -> Result<Vec<AccountStatusDto>, IpcError> {
    let store = state.store.lock().map_err(|_| IpcError::internal())?;
    Ok(accounts.list(&store)?.into_iter().map(Into::into).collect())
}

#[tauri::command]
#[specta::specta]
pub async fn account_set_api_key(
    app: AppHandle,
    platform: PlatformDto,
    key: String,
) -> Result<(), IpcError> {
    let secret = Secret::new(key.into_bytes());
    let platform = account_platform(platform)?;
    blocking(app, move |_, state, accounts| {
        Ok(accounts.set_api_key(&state.store, platform, secret)?)
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn account_connect(app: AppHandle, platform: PlatformDto) -> Result<(), IpcError> {
    let platform = account_platform(platform)?;
    blocking(app, move |app, state, accounts| {
        accounts.connect(
            &state.store,
            platform,
            |request, attempt| match request {
                LoginRequest::WebSession(policy) => crate::auth_window::sign_in(
                    app,
                    platform,
                    accounts.profile(platform),
                    policy,
                    attempt,
                ),
                LoginRequest::OpenId => {
                    crate::auth_window::open_id(app, accounts.profile(platform), attempt)
                }
            },
            |error| emit_status(app, state, accounts, platform, error),
        )?;
        emit_library(app, state, platform);
        Ok(())
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn account_connect_cancel(
    accounts: State<'_, Accounts>,
    platform: PlatformDto,
) -> Result<(), IpcError> {
    Ok(accounts.cancel(account_platform(platform)?)?)
}

#[tauri::command]
#[specta::specta]
pub async fn account_set_enabled(
    app: AppHandle,
    platform: PlatformDto,
    on: bool,
) -> Result<(), IpcError> {
    let platform = account_platform(platform)?;
    blocking(app, move |app, state, accounts| {
        accounts.set_enabled(&state.store, platform, on)?;
        emit_status(app, state, accounts, platform, None);
        emit_library(app, state, platform);
        Ok(())
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn account_disconnect(
    app: AppHandle,
    platform: PlatformDto,
    remove_synced_data: Option<bool>,
) -> Result<(), IpcError> {
    let platform = account_platform(platform)?;
    blocking(app, move |app, state, accounts| {
        disconnect(
            app,
            state,
            accounts,
            platform,
            remove_synced_data.unwrap_or(false),
        )
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn account_disconnect_all(app: AppHandle) -> Result<(), IpcError> {
    blocking(app, |app, state, accounts| {
        let mut result = Ok(());
        for &platform in PLATFORMS {
            let disconnected = disconnect(app, state, accounts, platform, false);
            result = result.and(disconnected);
        }
        result
    })
    .await
}

fn disconnect(
    app: &AppHandle,
    state: &AppState,
    accounts: &Accounts,
    platform: Platform,
    remove_synced_data: bool,
) -> Result<(), IpcError> {
    let result = accounts.disconnect(&state.store, platform, remove_synced_data);
    // A failed cleanup may already have disabled the account. Refresh both views.
    emit_status(
        app,
        state,
        accounts,
        platform,
        result.as_ref().err().copied(),
    );
    emit_library(app, state, platform);
    Ok(result?)
}

#[tauri::command]
#[specta::specta]
pub async fn account_sync(app: AppHandle, platform: Option<PlatformDto>) -> Result<(), IpcError> {
    blocking(app, move |app, state, accounts| {
        if let Some(platform) = platform {
            return sync(app, state, accounts, account_platform(platform)?);
        }
        let platforms = {
            let store = state.store.lock().map_err(|_| IpcError::internal())?;
            accounts
                .list(&store)?
                .into_iter()
                .filter(|status| status.enabled)
                .map(|status| status.platform)
                .collect::<Vec<_>>()
        };
        let mut result = Ok(());
        for platform in platforms {
            let next = sync(app, state, accounts, platform);
            result = result.and(next);
        }
        result
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn account_sync_cancel(
    accounts: State<'_, Accounts>,
    platform: PlatformDto,
) -> Result<(), IpcError> {
    Ok(accounts.cancel_sync(account_platform(platform)?)?)
}

fn sync(
    app: &AppHandle,
    state: &AppState,
    accounts: &Accounts,
    platform: Platform,
) -> Result<(), IpcError> {
    let events = app.clone();
    let result = accounts.sync_and_store(
        &state.store,
        platform,
        move |completed, total| {
            let state = events.state::<AppState>();
            let accounts = events.state::<Accounts>();
            emit_account_status(
                &events,
                &state,
                &accounts,
                platform,
                None,
                Some(AccountSyncProgress { completed, total }),
            );
        },
        || emit_status(app, state, accounts, platform, None),
    );
    emit_status(
        app,
        state,
        accounts,
        platform,
        result.as_ref().err().map(|error| error.code),
    );
    let game_ids = result?;
    if !game_ids.is_empty() {
        let _ = LibraryChanged { game_ids }.emit(app);
    }
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn game_achievements(
    state: State<'_, AppState>,
    accounts: State<'_, Accounts>,
    game_id: String,
) -> Result<Vec<AchievementDto>, IpcError> {
    let store = state.store.lock().map_err(|_| IpcError::internal())?;
    Ok(accounts
        .achievements(&store, &game_id)?
        .into_iter()
        .map(Into::into)
        .collect())
}

async fn blocking(
    app: AppHandle,
    action: impl FnOnce(&AppHandle, &AppState, &Accounts) -> Result<(), IpcError> + Send + 'static,
) -> Result<(), IpcError> {
    tauri::async_runtime::spawn_blocking(move || {
        action(&app, &app.state::<AppState>(), &app.state::<Accounts>())
    })
    .await
    .map_err(|_| IpcError::internal())?
}

fn emit_status(
    app: &AppHandle,
    state: &AppState,
    accounts: &Accounts,
    platform: Platform,
    error: Option<Code>,
) {
    emit_account_status(app, state, accounts, platform, error, None);
}

fn emit_account_status(
    app: &AppHandle,
    state: &AppState,
    accounts: &Accounts,
    platform: Platform,
    error: Option<Code>,
    progress: Option<AccountSyncProgress>,
) {
    let Ok(store) = state.store.lock() else {
        return;
    };
    let Ok(status) = accounts.status(&store, platform) else {
        return;
    };
    let status = AccountStatusDto::from(status);
    let _ = AccountStatusChanged {
        platform: status.platform,
        state: status.state,
        error_code: error.map(Into::into).or(status.error_code),
        last_sync_at: status.last_sync_at,
        progress,
    }
    .emit_to(app, "main");
}

fn emit_library(app: &AppHandle, state: &AppState, platform: Platform) {
    let Ok(store) = state.store.lock() else {
        return;
    };
    let Ok(game_ids) = repo::game_ids_for_platform(store.conn(), platform) else {
        return;
    };
    let _ = LibraryChanged { game_ids }.emit(app);
}
