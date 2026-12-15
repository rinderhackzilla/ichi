//! Built-in modules (ADR-0021): free games from GamerPower and user collections.
//! Each module can be switched off in the settings; a switched-off network module requests nothing.
use crate::ipc::{IpcError, LibraryChanged};
use crate::settings::UserPreferences;
use crate::state::AppState;
use ichi_core::domain::{now_iso, CoreErrorCode};
use ichi_core::free_games::{FreeGames, Giveaway};
use ichi_core::launch::LaunchSpec;
use ichi_core::store::repo::{self, CollectionError};
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, Manager, State};
use tauri_specta::Event;

#[derive(Serialize, Type, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GiveawayDto {
    /// GamerPower's ID.
    pub id: u32,
    pub title: String,
    pub worth: Option<String>,
    pub stores: Vec<String>,
    /// ISO-8601 UTC, `None` when open-ended.
    pub ends_at: Option<String>,
}

#[derive(Serialize, Type, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FreeGamesDto {
    /// `false` = module switched off; nothing was requested.
    pub enabled: bool,
    pub items: Vec<GiveawayDto>,
}

impl GiveawayDto {
    /// `None` for IDs above `u32` (none seen so far; such an entry is left out).
    fn from_giveaway(g: Giveaway) -> Option<Self> {
        Some(Self {
            id: u32::try_from(g.id).ok()?,
            title: g.title,
            worth: g.worth,
            stores: g.stores,
            ends_at: g.ends_at,
        })
    }
}

/// Free games right now (module "Gratis-Spiele").
#[tauri::command]
#[specta::specta]
pub async fn free_games_list(app: AppHandle, state: State<'_, AppState>) -> Result<FreeGamesDto, IpcError> {
    let enabled = {
        let store = state.store.lock().map_err(|_| IpcError::internal())?;
        UserPreferences::load(&store)?.free_games
    };
    if !enabled {
        return Ok(FreeGamesDto {
            enabled: false,
            items: Vec::new(),
        });
    }
    tauri::async_runtime::spawn_blocking(move || {
        let items = app.state::<FreeGames>().list().map_err(IpcError::from)?;
        Ok(FreeGamesDto {
            enabled: true,
            items: items.into_iter().filter_map(GiveawayDto::from_giveaway).collect(),
        })
    })
    .await
    .map_err(|_| IpcError::internal())?
}

/// Opens a listed giveaway's GamerPower page in the default browser. Only IDs from the last list are known, and
/// only `https://www.gamerpower.com/…` addresses are opened.
#[tauri::command]
#[specta::specta]
pub async fn free_game_open(app: AppHandle, id: u32) -> Result<(), IpcError> {
    tauri::async_runtime::spawn_blocking(move || {
        let page = app
            .state::<FreeGames>()
            .page(u64::from(id))
            .and_then(|url| ichi_core::free_games::safe_page(&url))
            .ok_or(CoreErrorCode::NotFound)?;
        LaunchSpec::Uri(page)
            .open(&*app.state::<AppState>().launcher)
            .map_err(IpcError::from)
    })
    .await
    .map_err(|_| IpcError::internal())?
}

#[derive(Serialize, Type, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CollectionDto {
    pub id: String,
    pub name: String,
    pub game_ids: Vec<String>,
}

/// Why a name was refused; the UI shows it next to the field.
#[derive(Serialize, Type, Debug, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum CollectionProblem {
    InvalidName,
    NameTaken,
}

#[derive(Serialize, Type, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CollectionSaveDto {
    /// The collection's ID when saved.
    pub id: Option<String>,
    pub problem: Option<CollectionProblem>,
}

fn store_error(e: CollectionError) -> Result<CollectionSaveDto, IpcError> {
    match e {
        CollectionError::InvalidName => Ok(CollectionSaveDto {
            id: None,
            problem: Some(CollectionProblem::InvalidName),
        }),
        CollectionError::NameTaken => Ok(CollectionSaveDto {
            id: None,
            problem: Some(CollectionProblem::NameTaken),
        }),
        CollectionError::NotFound => Err(CoreErrorCode::NotFound.into()),
        CollectionError::Db(_) => Err(IpcError::internal()),
    }
}

fn writable(state: &AppState) -> Result<std::sync::MutexGuard<'_, ichi_core::store::Store>, IpcError> {
    let store = state.store.lock().map_err(|_| IpcError::internal())?;
    if store.read_only_reason().is_some() {
        return Err(CoreErrorCode::InvalidInput.into());
    }
    Ok(store)
}

fn changed(app: &AppHandle) {
    // The library reloads collections together with the games.
    let _ = LibraryChanged { game_ids: Vec::new() }.emit(app);
}

#[tauri::command]
#[specta::specta]
pub fn collections_list(state: State<'_, AppState>) -> Result<Vec<CollectionDto>, IpcError> {
    let store = state.store.lock().map_err(|_| IpcError::internal())?;
    Ok(repo::collections(store.conn())
        .map_err(|_| IpcError::internal())?
        .into_iter()
        .map(|c| CollectionDto {
            id: c.id,
            name: c.name,
            game_ids: c.game_ids,
        })
        .collect())
}

#[tauri::command]
#[specta::specta]
pub fn collection_create(app: AppHandle, state: State<'_, AppState>, name: String) -> Result<CollectionSaveDto, IpcError> {
    let id = uuid::Uuid::new_v4().to_string();
    let result = repo::create_collection(writable(&state)?.conn(), &id, &name, &now_iso());
    match result {
        Ok(()) => {
            changed(&app);
            Ok(CollectionSaveDto {
                id: Some(id),
                problem: None,
            })
        }
        Err(e) => store_error(e),
    }
}

#[tauri::command]
#[specta::specta]
pub fn collection_rename(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> Result<CollectionSaveDto, IpcError> {
    let result = repo::rename_collection(writable(&state)?.conn(), &id, &name);
    match result {
        Ok(()) => {
            changed(&app);
            Ok(CollectionSaveDto {
                id: Some(id),
                problem: None,
            })
        }
        Err(e) => store_error(e),
    }
}

#[tauri::command]
#[specta::specta]
pub fn collection_delete(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<(), IpcError> {
    let result = repo::delete_collection(writable(&state)?.conn(), &id);
    store_error_unit(result)?;
    changed(&app);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn collection_set_game(
    app: AppHandle,
    state: State<'_, AppState>,
    collection_id: String,
    game_id: String,
    member: bool,
) -> Result<(), IpcError> {
    let result = repo::set_collection_game(writable(&state)?.conn(), &collection_id, &game_id, member, &now_iso());
    store_error_unit(result)?;
    changed(&app);
    Ok(())
}

fn store_error_unit(result: Result<(), CollectionError>) -> Result<(), IpcError> {
    match result {
        Ok(()) => Ok(()),
        Err(CollectionError::NotFound) => Err(CoreErrorCode::NotFound.into()),
        Err(_) => Err(IpcError::internal()),
    }
}

// --- HowLongToBeat (ADR-0022): own times per game, links to the site; nothing is fetched. ---

#[derive(Serialize, Type, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GameLengthDto {
    pub game_id: String,
    pub main_minutes: Option<u32>,
    pub extra_minutes: Option<u32>,
    pub complete_minutes: Option<u32>,
    /// HowLongToBeat's game number, when the user pasted a link.
    pub hltb_id: Option<u32>,
}

/// Why times were refused; the UI shows it next to the form.
#[derive(Serialize, Type, Debug, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum GameLengthProblem {
    /// The pasted text is neither a HowLongToBeat game link nor its number.
    InvalidLink,
    /// A time is outside 1 minute to 1000 hours.
    InvalidValue,
}

#[tauri::command]
#[specta::specta]
pub fn game_lengths_list(state: State<'_, AppState>) -> Result<Vec<GameLengthDto>, IpcError> {
    let store = state.store.lock().map_err(|_| IpcError::internal())?;
    Ok(repo::game_lengths(store.conn())
        .map_err(|_| IpcError::internal())?
        .into_iter()
        .map(|l| GameLengthDto {
            game_id: l.game_id,
            main_minutes: l.main_minutes,
            extra_minutes: l.extra_minutes,
            complete_minutes: l.complete_minutes,
            hltb_id: l.hltb_id,
        })
        .collect())
}

/// Saves the user's times for a game; all empty removes them. `hltb` is a pasted link or number, empty for none.
#[tauri::command]
#[specta::specta]
pub fn game_length_set(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    main_minutes: Option<u32>,
    extra_minutes: Option<u32>,
    complete_minutes: Option<u32>,
    hltb: Option<String>,
) -> Result<Option<GameLengthProblem>, IpcError> {
    let hltb_id = match hltb.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        None => None,
        Some(text) => match ichi_core::hltb::parse_id(text) {
            Some(id) => Some(id),
            None => return Ok(Some(GameLengthProblem::InvalidLink)),
        },
    };
    let length = repo::GameLength {
        game_id,
        main_minutes,
        extra_minutes,
        complete_minutes,
        hltb_id,
    };
    if !length.is_valid() {
        return Ok(Some(GameLengthProblem::InvalidValue));
    }
    let saved = repo::set_game_length(writable(&state)?.conn(), &length, &now_iso()).map_err(|_| IpcError::internal())?;
    if !saved {
        return Err(CoreErrorCode::NotFound.into());
    }
    changed(&app);
    Ok(None)
}

/// Opens HowLongToBeat in the browser: the game's page when its number is known, otherwise a search for the title.
#[tauri::command]
#[specta::specta]
pub async fn hltb_open(app: AppHandle, hltb_id: Option<u32>, title: String) -> Result<(), IpcError> {
    if hltb_id.is_none() && title.trim().is_empty() {
        return Err(CoreErrorCode::InvalidInput.into());
    }
    let title: String = title.chars().take(200).collect();
    tauri::async_runtime::spawn_blocking(move || {
        LaunchSpec::Uri(ichi_core::hltb::page_url(hltb_id, &title))
            .open(&*app.state::<AppState>().launcher)
            .map_err(IpcError::from)
    })
    .await
    .map_err(|_| IpcError::internal())?
}

// --- Sound packs (ADR-0022): folders under `<data>\sounds`, served by `ichi-sound:`. ---

#[derive(Serialize, Type, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SoundPackDto {
    pub id: String,
    pub name: String,
    pub author: Option<String>,
    pub description: Option<String>,
    /// `move`, `select`, `back`, `open`, `launch`, `toast`, `music`.
    pub events: Vec<String>,
}

#[derive(Serialize, Type, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SoundPacksDto {
    /// The folder the user puts packs into.
    pub folder: String,
    pub packs: Vec<SoundPackDto>,
}

pub fn sounds_dir(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path().app_data_dir().ok().map(|dir| dir.join("sounds"))
}

#[tauri::command]
#[specta::specta]
pub async fn sound_packs_list(app: AppHandle) -> Result<SoundPacksDto, IpcError> {
    let dir = sounds_dir(&app).ok_or_else(IpcError::internal)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _ = std::fs::create_dir_all(&dir);
        let packs = ichi_core::sound_packs::scan(&dir)
            .into_iter()
            .map(|p| SoundPackDto {
                id: p.id,
                name: p.name,
                author: p.author,
                description: p.description,
                events: p.events.iter().map(|e| e.key().to_owned()).collect(),
            })
            .collect();
        SoundPacksDto {
            folder: dir.display().to_string(),
            packs,
        }
    })
    .await
    .map_err(|_| IpcError::internal())
}

/// Shows the sound folder in Explorer.
#[tauri::command]
#[specta::specta]
pub async fn sound_folder_open(app: AppHandle) -> Result<(), IpcError> {
    let dir = sounds_dir(&app).ok_or_else(IpcError::internal)?;
    tauri::async_runtime::spawn_blocking(move || {
        std::fs::create_dir_all(&dir).map_err(|_| IpcError::internal())?;
        let root = std::env::var_os("SystemRoot").ok_or(CoreErrorCode::LauncherNotFound)?;
        let explorer = std::path::Path::new(&root).join("explorer.exe");
        app.state::<AppState>()
            .launcher
            .open_program(&explorer, &[dir.display().to_string()])
            .map_err(IpcError::from)
    })
    .await
    .map_err(|_| IpcError::internal())?
}
