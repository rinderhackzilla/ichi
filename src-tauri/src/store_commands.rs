//! Steam store page and store details for game pages (public endpoints, no credentials).
use crate::ipc::IpcError;
use crate::settings::Language;
use crate::state::AppState;
use ichi_core::accounts::Accounts;
use ichi_core::domain::{CoreErrorCode, Platform};
use ichi_core::launch::LaunchSpec;
use ichi_core::steam_store::{Featured, SteamStore, StoreDetails, StoreItem};
use ichi_core::store::repo;
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, Manager, State};

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StoreItemDto {
    pub app_id: u32,
    pub name: String,
    pub discount_percent: u32,
    pub original_price: Option<u32>,
    pub final_price: Option<u32>,
    pub currency: Option<String>,
    pub image: Option<String>,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StoreFeaturedDto {
    pub specials: Vec<StoreItemDto>,
    pub top_sellers: Vec<StoreItemDto>,
    pub new_releases: Vec<StoreItemDto>,
    pub coming_soon: Vec<StoreItemDto>,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StoreDetailsDto {
    pub app_id: u32,
    pub name: String,
    pub short_description: Option<String>,
    pub developers: Vec<String>,
    pub publishers: Vec<String>,
    pub genres: Vec<String>,
    pub features: Vec<String>,
    pub release_date: Option<String>,
    pub coming_soon: bool,
    pub metacritic: Option<u32>,
    pub recommendations: Option<u32>,
    pub header_image: Option<String>,
    pub background: Option<String>,
    pub screenshots: Vec<String>,
    pub is_free: bool,
    pub price: Option<String>,
    pub discount_percent: u32,
    pub original_price: Option<u32>,
    pub final_price: Option<u32>,
    pub currency: Option<String>,
    pub website: Option<String>,
}

impl From<StoreItem> for StoreItemDto {
    fn from(i: StoreItem) -> Self {
        Self {
            app_id: i.app_id,
            name: i.name,
            discount_percent: i.discount_percent,
            original_price: i.original_price,
            final_price: i.final_price,
            currency: i.currency,
            image: i.image,
        }
    }
}

impl From<StoreDetails> for StoreDetailsDto {
    fn from(d: StoreDetails) -> Self {
        Self {
            app_id: d.app_id,
            name: d.name,
            short_description: d.short_description,
            developers: d.developers,
            publishers: d.publishers,
            genres: d.genres,
            features: d.features,
            release_date: d.release_date,
            coming_soon: d.coming_soon,
            metacritic: d.metacritic,
            recommendations: d.recommendations,
            header_image: d.header_image,
            background: d.background,
            screenshots: d.screenshots,
            is_free: d.is_free,
            price: d.price,
            discount_percent: d.discount_percent,
            original_price: d.original_price,
            final_price: d.final_price,
            currency: d.currency,
            website: d.website,
        }
    }
}

fn lang(language: Language) -> &'static str {
    match language {
        Language::De => "de",
        Language::En => "en",
    }
}

async fn blocking<T: Send + 'static>(
    app: AppHandle,
    run: impl FnOnce(&SteamStore) -> Result<T, IpcError> + Send + 'static,
) -> Result<T, IpcError> {
    tauri::async_runtime::spawn_blocking(move || run(&app.state::<SteamStore>()))
        .await
        .map_err(|_| IpcError::internal())?
}

#[tauri::command]
#[specta::specta]
pub async fn steam_store_featured(
    app: AppHandle,
    language: Language,
) -> Result<StoreFeaturedDto, IpcError> {
    blocking(app, move |store| {
        let Featured {
            specials,
            top_sellers,
            new_releases,
            coming_soon,
        } = store.featured(lang(language))?;
        let map = |items: Vec<StoreItem>| items.into_iter().map(Into::into).collect();
        Ok(StoreFeaturedDto {
            specials: map(specials),
            top_sellers: map(top_sellers),
            new_releases: map(new_releases),
            coming_soon: map(coming_soon),
        })
    })
    .await
}

/// Store details of a library game (its Steam listing, else an exact title match) or of a store app.
#[tauri::command]
#[specta::specta]
pub async fn steam_store_details(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: Option<String>,
    app_id: Option<u32>,
    language: Language,
) -> Result<Option<StoreDetailsDto>, IpcError> {
    let lookup = match (app_id, game_id) {
        (Some(app), _) => Ok(app),
        (None, Some(game_id)) => {
            let store = state.store.lock().map_err(|_| IpcError::internal())?;
            let rows = repo::game_installations(store.conn(), Some(&game_id))
                .map_err(|_| IpcError::internal())?;
            let steam = rows
                .iter()
                .find(|r| r.platform == Platform::Steam)
                .and_then(|r| r.external_id.parse::<u32>().ok());
            let title = repo::library_entries(store.conn())
                .map_err(|_| IpcError::internal())?
                .into_iter()
                .find(|e| e.game_id == game_id)
                .map(|e| e.display_title);
            match (steam, title) {
                (Some(app), _) => Ok(app),
                (None, Some(title)) => Err(title),
                (None, None) => return Ok(None),
            }
        }
        (None, None) => return Err(CoreErrorCode::InvalidInput.into()),
    };
    blocking(app, move |store| {
        let app = match lookup {
            Ok(app) => app,
            Err(title) => match store.find_app(&title)? {
                Some(app) => app,
                None => return Ok(None),
            },
        };
        Ok(store.details(app, lang(language))?.map(Into::into))
    })
    .await
}

/// Opens the app's page in the Steam client (`steam://store/<appid>`, ADR-0011 scheme list).
#[tauri::command]
#[specta::specta]
pub async fn steam_store_open(app: AppHandle, app_id: u32) -> Result<(), IpcError> {
    tauri::async_runtime::spawn_blocking(move || {
        LaunchSpec::Uri(format!("steam://store/{app_id}"))
            .open(&*app.state::<AppState>().launcher)
            .map_err(IpcError::from)
    })
    .await
    .map_err(|_| IpcError::internal())?
}

#[derive(Serialize, Type, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WishlistEntryDto {
    pub app_id: u32,
    /// The user's own order on Steam; 0 is the top.
    pub priority: u32,
    /// ISO-8601 UTC.
    pub added_at: Option<String>,
}

/// The wishlist of the connected Steam account (Web API, with the user's key; 2026-12-16). `None`: no Steam
/// account is connected (or the library is read-only). A private wishlist reads as empty; Steam does not tell them apart.
#[tauri::command]
#[specta::specta]
pub async fn steam_wishlist(
    app: AppHandle,
    state: State<'_, AppState>,
    accounts: State<'_, Accounts>,
) -> Result<Option<Vec<WishlistEntryDto>>, IpcError> {
    let connected = {
        let store = state.store.lock().map_err(|_| IpcError::internal())?;
        accounts.friend_platforms(&store).contains(&Platform::Steam)
    };
    if !connected {
        return Ok(None);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let list = app.state::<Accounts>().read_wishlist(Platform::Steam)?;
        Ok(list.map(|entries| {
            entries
                .into_iter()
                .map(|e| WishlistEntryDto {
                    app_id: e.app_id,
                    priority: e.priority,
                    added_at: e.added_at,
                })
                .collect()
        }))
    })
    .await
    .map_err(|_| IpcError::internal())?
}
