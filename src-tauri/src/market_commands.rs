//! Market data on game pages (ADR-0019): Steam's current player count and CheapShark's best prices.
//! Public, keyless endpoints only; switched off with the `marketData` preference.
use crate::ipc::IpcError;
use crate::settings::UserPreferences;
use crate::state::AppState;
use ichi_core::domain::{CoreErrorCode, Platform};
use ichi_core::market::{Deal, Market, MarketInfo, Prices};
use ichi_core::steam_store::SteamStore;
use ichi_core::store::repo;
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, Manager, State};

#[derive(Serialize, Type, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DealDto {
    pub store: String,
    pub deal_id: String,
    pub price_cents: u32,
    pub retail_cents: u32,
    pub savings_percent: u32,
}

#[derive(Serialize, Type, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PricesDto {
    pub title: String,
    pub deals: Vec<DealDto>,
    pub historic_low_cents: Option<u32>,
    /// ISO-8601 UTC.
    pub historic_low_at: Option<String>,
    pub currency: String,
}

#[derive(Serialize, Type, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MarketInfoDto {
    /// `false` = switched off in the settings; nothing was requested.
    pub enabled: bool,
    pub steam_app_id: Option<u32>,
    pub current_players: Option<u32>,
    pub prices: Option<PricesDto>,
}

impl From<Deal> for DealDto {
    fn from(d: Deal) -> Self {
        Self {
            store: d.store,
            deal_id: d.deal_id,
            price_cents: d.price_cents,
            retail_cents: d.retail_cents,
            savings_percent: d.savings_percent,
        }
    }
}

impl From<Prices> for PricesDto {
    fn from(p: Prices) -> Self {
        Self {
            title: p.title,
            deals: p.deals.into_iter().map(Into::into).collect(),
            historic_low_cents: p.historic_low_cents,
            historic_low_at: p.historic_low_at.map(ichi_core::domain::unix_to_iso),
            currency: p.currency.to_owned(),
        }
    }
}

fn dto(enabled: bool, steam_app_id: Option<u32>, info: MarketInfo) -> MarketInfoDto {
    MarketInfoDto {
        enabled,
        steam_app_id,
        current_players: info.current_players,
        prices: info.prices.map(Into::into),
    }
}

/// Market data of a library game (its Steam listing, otherwise an exact Steam title match for the player count)
/// or of a Steam store app.
#[tauri::command]
#[specta::specta]
pub async fn market_info(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: Option<String>,
    app_id: Option<u32>,
) -> Result<MarketInfoDto, IpcError> {
    let (enabled, steam, title) = {
        let store = state.store.lock().map_err(|_| IpcError::internal())?;
        let enabled = UserPreferences::load(&store)?.market_data;
        match (app_id, game_id) {
            (Some(app), _) => (enabled, Some(app), String::new()),
            (None, Some(game_id)) => {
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
                    .map(|e| e.display_title)
                    .ok_or(CoreErrorCode::NotFound)?;
                (enabled, steam, title)
            }
            (None, None) => return Err(CoreErrorCode::InvalidInput.into()),
        }
    };
    if !enabled {
        return Ok(dto(false, steam, MarketInfo::default()));
    }
    tauri::async_runtime::spawn_blocking(move || {
        let steam = steam.or_else(|| app.state::<SteamStore>().find_app(&title).ok().flatten());
        let info = app.state::<Market>().info(steam, &title);
        Ok(dto(true, steam, info))
    })
    .await
    .map_err(|_| IpcError::internal())?
}

/// Opens a CheapShark deal (its redirect to the store) in the default browser; only valid deal IDs.
#[tauri::command]
#[specta::specta]
pub async fn market_deal_open(app: AppHandle, deal_id: String) -> Result<(), IpcError> {
    let url = ichi_core::market::deal_url(&deal_id).ok_or(CoreErrorCode::InvalidInput)?;
    tauri::async_runtime::spawn_blocking(move || {
        ichi_core::launch::LaunchSpec::Uri(url)
            .open(&*app.state::<AppState>().launcher)
            .map_err(IpcError::from)
    })
    .await
    .map_err(|_| IpcError::internal())?
}
