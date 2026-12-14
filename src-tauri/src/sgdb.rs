use crate::ipc::LibraryChanged;
use crate::state::AppState;
use ichi_core::artwork::{self, Kind};
use ichi_core::providers::steamgriddb::{Asset, Error, Game, Provider};
use ichi_core::secrets::{Secret, SecretStore};
use ichi_core::store::Store;
use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use specta::Type;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};
use tauri_specta::Event;

const TOKEN_AGE: Duration = Duration::from_secs(15 * 60);
const MAX_TOKENS: usize = 96;

#[derive(Clone, Copy, Serialize, Type)]
pub struct SgdbError {
    code: &'static str,
}

impl From<Error> for SgdbError {
    fn from(error: Error) -> Self {
        Self {
            code: error.as_str(),
        }
    }
}

impl From<artwork::SaveError> for SgdbError {
    fn from(error: artwork::SaveError) -> Self {
        Self {
            code: match error {
                artwork::SaveError::InvalidImage => "invalid_image",
                artwork::SaveError::MissingGame => "missing_game",
                artwork::SaveError::SelectionChanged => "selection_changed",
                artwork::SaveError::Storage => "storage",
            },
        }
    }
}

const STORAGE: SgdbError = SgdbError { code: "storage" };
pub(crate) const INVALID: SgdbError = SgdbError {
    code: "invalid_selection",
};
const CHANGED: SgdbError = SgdbError {
    code: "selection_changed",
};

struct Ticket<T> {
    game_id: String,
    at: Instant,
    value: T,
}

fn issue<T>(tickets: &mut HashMap<String, Ticket<T>>, game_id: &str, value: T) -> String {
    tickets.retain(|_, ticket| ticket.at.elapsed() < TOKEN_AGE);
    if tickets.len() >= MAX_TOKENS {
        if let Some(oldest) = tickets
            .iter()
            .min_by_key(|(_, ticket)| ticket.at)
            .map(|(key, _)| key.clone())
        {
            tickets.remove(&oldest);
        }
    }
    let token = uuid::Uuid::new_v4().to_string();
    tickets.insert(
        token.clone(),
        Ticket {
            game_id: game_id.into(),
            at: Instant::now(),
            value,
        },
    );
    token
}

fn ticket<'a, T>(
    tickets: &'a HashMap<String, Ticket<T>>,
    token: &str,
    game_id: &str,
) -> Result<&'a T, SgdbError> {
    tickets
        .get(token)
        .filter(|ticket| ticket.game_id == game_id && ticket.at.elapsed() < TOKEN_AGE)
        .map(|ticket| &ticket.value)
        .ok_or(INVALID)
}

struct Session {
    provider: Provider,
    matches: HashMap<String, Ticket<(u32, &'static str)>>,
    assets: HashMap<String, Ticket<(u32, Kind, Asset)>>,
}

pub struct Sgdb {
    session: Mutex<Session>,
    previews: Mutex<HashMap<String, Ticket<Preview>>>,
}

struct Preview {
    bytes: Vec<u8>,
    mime: &'static str,
}

impl Sgdb {
    pub fn new(vault: SecretStore) -> Self {
        Self {
            session: Mutex::new(Session {
                provider: Provider::new(vault),
                matches: HashMap::new(),
                assets: HashMap::new(),
            }),
            previews: Mutex::default(),
        }
    }

    pub fn preview(&self, token: &str) -> Option<(Vec<u8>, &'static str)> {
        let previews = self.previews.lock().ok()?;
        let ticket = previews
            .get(token)
            .filter(|ticket| ticket.at.elapsed() < TOKEN_AGE)?;
        Some((ticket.value.bytes.clone(), ticket.value.mime))
    }

    fn clear(&self, session: &mut Session) -> Result<(), SgdbError> {
        session.matches.clear();
        session.assets.clear();
        self.previews.lock().map_err(|_| STORAGE)?.clear();
        Ok(())
    }
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    enabled: bool,
    key_configured: bool,
    status: &'static str,
    retry_after_sec: Option<u32>,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    match_ref: String,
    name: String,
    verified: bool,
    platform_match: bool,
    preview_ref: Option<String>,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PreviewDto {
    asset_ref: String,
    author: Option<String>,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AssetPage {
    assets: Vec<PreviewDto>,
    page: u32,
    total: u32,
    has_more: bool,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ArtworkType {
    kind: &'static str,
    artwork_id: Option<String>,
    source: Option<String>,
    author: Option<String>,
    manual: bool,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ArtworkState {
    remote_game_id: Option<u32>,
    assets: Vec<ArtworkType>,
}

// Keep the app's single SQLite lock out of network operations and image decoding.
async fn run<T: Send + 'static>(
    app: AppHandle,
    operation: impl FnOnce(&AppHandle, &AppState, &Sgdb) -> Result<T, SgdbError> + Send + 'static,
) -> Result<T, SgdbError> {
    tauri::async_runtime::spawn_blocking(move || {
        operation(&app, &app.state::<AppState>(), &app.state::<Sgdb>())
    })
    .await
    .map_err(|_| STORAGE)?
}

fn enabled(store: &Store) -> Result<bool, SgdbError> {
    if !enabled_table(store, "provider_status")? {
        return Ok(false);
    }
    store.conn().query_row(
        "SELECT EXISTS(SELECT 1 FROM provider_status WHERE provider='steamgriddb' AND state<>'disabled')",
        [], |r| r.get(0),
    ).map_err(|_| STORAGE)
}

fn require_enabled(state: &AppState) -> Result<(), SgdbError> {
    if enabled(&*state.store.lock().map_err(|_| STORAGE)?)? {
        Ok(())
    } else {
        Err(Error::Disabled.into())
    }
}

fn link(store: &Store, game_id: &str) -> Result<Option<u32>, SgdbError> {
    if !enabled_table(store, "provider_game_link")? {
        return Ok(None);
    }
    let stored: Option<String> = store.conn().query_row(
        "SELECT remote_game_id FROM provider_game_link WHERE game_id=?1 AND provider='steamgriddb'",
        [game_id], |r| r.get(0),
    ).optional().map_err(|_| STORAGE)?;
    stored
        .map(|id| id.parse::<u32>().ok().filter(|id| *id != 0).ok_or(INVALID))
        .transpose()
}

fn enabled_table(store: &Store, name: &str) -> Result<bool, SgdbError> {
    store
        .conn()
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1)",
            [name],
            |r| r.get(0),
        )
        .map_err(|_| STORAGE)
}

#[tauri::command]
#[specta::specta]
pub async fn sgdb_status(app: AppHandle) -> Result<Status, SgdbError> {
    run(app, |_, state, sgdb| {
        let session = sgdb.session.lock().map_err(|_| STORAGE)?;
        let enabled = enabled(&*state.store.lock().map_err(|_| STORAGE)?)?;
        let key_configured = session.provider.key_configured()?;
        let status = match (enabled, key_configured, session.provider.status()) {
            (false, _, _) => "disabled",
            (_, false, _) => "no_key",
            (_, _, None) => "unchecked",
            (_, _, Some(Ok(()))) => "ok",
            (_, _, Some(Err(error))) => error.as_str(),
        };
        Ok(Status {
            enabled,
            key_configured,
            status,
            retry_after_sec: session.provider.retry_after(),
        })
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn sgdb_set_enabled(app: AppHandle, on: bool) -> Result<(), SgdbError> {
    run(app, move |_, state, sgdb| {
        let mut session = sgdb.session.lock().map_err(|_| STORAGE)?;
        let store = state.store.lock().map_err(|_| STORAGE)?;
        if store.read_only_reason().is_some() {
            return Err(STORAGE);
        }
        store.conn().execute(
            "INSERT INTO provider_status (provider,state,updated_at) VALUES ('steamgriddb',?1,?2)
             ON CONFLICT(provider) DO UPDATE SET state=?1,updated_at=?2,error_code=NULL",
            params![if on { "unchecked" } else { "disabled" }, ichi_core::domain::now_iso()],
        ).map_err(|_| STORAGE)?;
        if !on {
            sgdb.clear(&mut session)?;
        }
        Ok(())
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn sgdb_key_set(app: AppHandle, key: String) -> Result<(), SgdbError> {
    let key = Secret::new(key.into_bytes());
    run(app, move |_, state, sgdb| {
        let mut session = sgdb.session.lock().map_err(|_| STORAGE)?;
        require_enabled(state)?;
        sgdb.clear(&mut session)?;
        Ok(session.provider.set_key(key)?)
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn sgdb_key_clear(app: AppHandle) -> Result<(), SgdbError> {
    run(app, |_, _, sgdb| {
        let mut session = sgdb.session.lock().map_err(|_| STORAGE)?;
        session.provider.clear_key()?;
        sgdb.clear(&mut session)
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn sgdb_artwork(app: AppHandle, game_id: String) -> Result<ArtworkState, SgdbError> {
    run(app, move |_, state, _| {
        let store = state.store.lock().map_err(|_| STORAGE)?;
        let remote_game_id = link(&store, &game_id)?;
        let assets = Kind::ALL
            .into_iter()
            .map(|kind| {
                let active = artwork::active(store.conn(), &game_id, kind).map_err(|_| STORAGE)?;
                Ok(ArtworkType {
                    kind: kind.as_str(),
                    manual: active.as_ref().is_some_and(|a| a.manual),
                    artwork_id: active.as_ref().map(|a| a.id.clone()),
                    source: active.as_ref().map(|a| a.source.clone()),
                    author: active.and_then(|a| a.author),
                })
            })
            .collect::<Result<_, SgdbError>>()?;
        Ok(ArtworkState {
            remote_game_id,
            assets,
        })
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn sgdb_find(
    app: AppHandle,
    game_id: String,
    term: Option<String>,
) -> Result<Vec<Candidate>, SgdbError> {
    run(app, move |_, state, sgdb| {
        let mut session = sgdb.session.lock().map_err(|_| STORAGE)?;
        require_enabled(state)?;
        let (title, steam_id): (String, Option<String>) = {
            let store = state.store.lock().map_err(|_| STORAGE)?;
            store.conn().query_row(
                "SELECT g.display_title, (SELECT l.external_id FROM edition e JOIN platform_listing l ON l.edition_id=e.id
                   WHERE e.game_id=g.id AND e.is_default=1 AND l.platform='steam' LIMIT 1) FROM game g WHERE g.id=?1",
                [&game_id], |r| Ok((r.get(0)?, r.get(1)?)),
            ).optional().map_err(|_| STORAGE)?.ok_or(INVALID)?
        };
        // Epic's SteamGridDB ID mapping is unverified. Use its library title.
        let exact = match (term.is_none(), steam_id.and_then(|id| id.parse::<u32>().ok())) {
            (true, Some(app_id)) => session.provider.lookup_steam(app_id)?,
            _ => None,
        };
        let (games, matched_by): (Vec<Game>, _) = if let Some(game) = exact {
            (vec![game], "platform_id")
        } else {
            (session.provider.search(term.as_deref().unwrap_or(&title))?, "title")
        };
        session.matches.retain(|_, old| old.game_id != game_id);
        Ok(games.into_iter().filter(|game| game.id != 0).take(12).map(|game| {
            let match_ref = issue(&mut session.matches, &game_id, (game.id, matched_by));
            Candidate { match_ref, name: game.name, verified: game.verified, platform_match: matched_by == "platform_id", preview_ref: None }
        }).collect())
    }).await
}

pub async fn find_for_draft(
    app: AppHandle,
    pick_ref: String,
    term: String,
) -> Result<Vec<Candidate>, SgdbError> {
    run(app, move |_, state, sgdb| {
        let scope = format!("draft:{pick_ref}");
        let mut session = sgdb.session.lock().map_err(|_| STORAGE)?;
        require_enabled(state)?;
        let games = session.provider.search(&term)?;
        session.matches.retain(|_, old| old.game_id != scope);
        let mut candidates = Vec::new();
        let mut previews_available = true;
        for game in games.into_iter().filter(|game| game.id != 0).take(6) {
            let match_ref = issue(&mut session.matches, &scope, (game.id, "title"));
            let image = if previews_available {
                match draft_thumbnail(&mut session.provider, game.id) {
                    Ok(image) => image,
                    Err(_) => {
                        // Keep the search results if previews fail or SteamGridDB throttles the request.
                        previews_available = false;
                        None
                    }
                }
            } else {
                None
            };
            let preview_ref = if let Some(image) = image {
                let mut previews = sgdb.previews.lock().map_err(|_| STORAGE)?;
                Some(issue(
                    &mut previews,
                    &scope,
                    Preview {
                        bytes: image.thumb,
                        mime: if image.has_alpha {
                            "image/png"
                        } else {
                            "image/jpeg"
                        },
                    },
                ))
            } else {
                None
            };
            candidates.push(Candidate {
                match_ref,
                name: game.name,
                verified: game.verified,
                platform_match: false,
                preview_ref,
            });
        }
        Ok(candidates)
    })
    .await
}

fn draft_thumbnail(
    provider: &mut Provider,
    id: u32,
) -> Result<Option<artwork::process::Processed>, Error> {
    let Some(asset) = provider
        .list(id, Kind::Cover, 0)?
        .and_then(|page| page.data.into_iter().next())
    else {
        return Ok(None);
    };
    match provider.download(&asset, true) {
        Ok(bytes) => Ok(artwork::process::process(&bytes)),
        Err(Error::InvalidResponse) => Ok(None),
        Err(error) => Err(error),
    }
}

pub fn draft_match(sgdb: &Sgdb, pick_ref: &str, match_ref: &str) -> Option<u32> {
    let session = sgdb.session.try_lock().ok()?;
    let (id, _) = ticket(&session.matches, match_ref, &format!("draft:{pick_ref}")).ok()?;
    Some(*id)
}

#[tauri::command]
#[specta::specta]
pub async fn sgdb_confirm_link(
    app: AppHandle,
    game_id: String,
    match_ref: String,
    previous: Option<u32>,
) -> Result<(), SgdbError> {
    run(app, move |_, state, sgdb| {
        let mut session = sgdb.session.lock().map_err(|_| STORAGE)?;
        require_enabled(state)?;
        let &(remote, matched_by) = ticket(&session.matches, &match_ref, &game_id)?;
        let store = state.store.lock().map_err(|_| STORAGE)?;
        if store.read_only_reason().is_some() { return Err(STORAGE); }
        if link(&store, &game_id)? != previous { return Err(CHANGED); }
        if previous != Some(remote) {
            store.conn().execute(
                "INSERT INTO provider_game_link (game_id,provider,remote_game_id,link_source,matched_by,updated_at)
                 VALUES (?1,'steamgriddb',?2,'user',?3,?4)
                 ON CONFLICT(game_id) DO UPDATE SET remote_game_id=?2,link_source='user',matched_by=?3,updated_at=?4",
                params![game_id, remote.to_string(), matched_by, ichi_core::domain::now_iso()],
            ).map_err(|_| STORAGE)?;
        }
        session.matches.remove(&match_ref);
        session.assets.retain(|_, asset| asset.game_id != game_id);
        Ok(())
    }).await
}

#[tauri::command]
#[specta::specta]
pub async fn sgdb_list_assets(
    app: AppHandle,
    game_id: String,
    kind: String,
    page: u32,
) -> Result<AssetPage, SgdbError> {
    let kind = Kind::parse(&kind).ok_or(INVALID)?;
    run(app, move |_, state, sgdb| {
        let mut session = sgdb.session.lock().map_err(|_| STORAGE)?;
        require_enabled(state)?;
        let remote = link(&*state.store.lock().map_err(|_| STORAGE)?, &game_id)?.ok_or(INVALID)?;
        let mut result = AssetPage {
            assets: Vec::new(),
            page,
            total: 0,
            has_more: false,
        };
        if let Some(page) = session.provider.list(remote, kind, page)? {
            result.total = page.total;
            result.has_more = page.has_more();
            for asset in page.data {
                let bytes = match session.provider.download(&asset, true) {
                    Ok(bytes) => bytes,
                    Err(Error::InvalidResponse) => continue,
                    Err(error) => return Err(error.into()),
                };
                let Some(image) = artwork::process::process(&bytes) else {
                    continue;
                };
                let author = asset.author().map(str::to_owned);
                let asset_ref = issue(&mut session.assets, &game_id, (remote, kind, asset));
                let mut previews = sgdb.previews.lock().map_err(|_| STORAGE)?;
                previews.retain(|token, preview| {
                    preview.game_id.starts_with("draft:") || session.assets.contains_key(token)
                });
                previews.insert(
                    asset_ref.clone(),
                    Ticket {
                        game_id: game_id.clone(),
                        at: Instant::now(),
                        value: Preview {
                            bytes: image.thumb,
                            mime: if image.has_alpha {
                                "image/png"
                            } else {
                                "image/jpeg"
                            },
                        },
                    },
                );
                result.assets.push(PreviewDto { asset_ref, author });
            }
        }
        Ok(result)
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn sgdb_select(
    app: AppHandle,
    game_id: String,
    asset_ref: String,
    replace_id: Option<String>,
) -> Result<(), SgdbError> {
    run(app, move |app, state, sgdb| {
        let mut session = sgdb.session.lock().map_err(|_| STORAGE)?;
        require_enabled(state)?;
        let (remote_game, kind, asset) = ticket(&session.assets, &asset_ref, &game_id)?.clone();
        let bytes = session.provider.download(&asset, false)?;
        let dir = app
            .path()
            .app_data_dir()
            .map_err(|_| STORAGE)?
            .join("artwork");
        artwork::save_grid(
            &state.store,
            &dir,
            artwork::Selection {
                game_id: &game_id,
                kind,
                remote_game,
                remote_asset: asset.id,
                author: asset.author(),
                replace_id: replace_id.as_deref(),
                missing_only: false,
            },
            &bytes,
        )?;
        let _ = LibraryChanged {
            game_ids: vec![game_id],
        }
        .emit(app);
        Ok(())
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn sgdb_remove_selection(
    app: AppHandle,
    game_id: String,
    artwork_id: String,
) -> Result<(), SgdbError> {
    run(app, move |app, state, _| {
        let dir = app
            .path()
            .app_data_dir()
            .map_err(|_| STORAGE)?
            .join("artwork");
        artwork::remove_grid(&state.store, &dir, &game_id, &artwork_id)?;
        let _ = LibraryChanged {
            game_ids: vec![game_id],
        }
        .emit(app);
        Ok(())
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn sgdb_fill_local(app: AppHandle, game_id: String) -> Result<u32, SgdbError> {
    run(app, move |app, state, sgdb| {
        let mut session = sgdb.session.lock().map_err(|_| STORAGE)?;
        require_enabled(state)?;
        let (remote_game, missing) = {
            let store = state.store.lock().map_err(|_| STORAGE)?;
            let local: bool = store.conn().query_row(
                "SELECT EXISTS(SELECT 1 FROM platform_listing l JOIN edition e ON e.id=l.edition_id
                 WHERE e.game_id=?1 AND e.is_default=1 AND l.platform='local')",
                [&game_id], |r| r.get(0),
            ).map_err(|_| STORAGE)?;
            if !local {
                return Err(INVALID);
            }
            let remote = link(&store, &game_id)?.ok_or(INVALID)?;
            let mut missing = Vec::new();
            for kind in Kind::ALL {
                if artwork::active(store.conn(), &game_id, kind)
                    .map_err(|_| STORAGE)?
                    .is_none()
                {
                    missing.push(kind);
                }
            }
            (remote, missing)
        };
        let dir = app
            .path()
            .app_cache_dir()
            .map_err(|_| STORAGE)?
            .join("artwork");
        let mut added = 0;
        for kind in missing {
            let Some(asset) = session
                .provider
                .list(remote_game, kind, 0)?
                .and_then(|page| page.data.into_iter().next())
            else {
                continue;
            };
            let bytes = match session.provider.download(&asset, false) {
                Ok(bytes) => bytes,
                Err(Error::InvalidResponse) => continue,
                Err(error) => return Err(error.into()),
            };
            match artwork::save_grid(
                &state.store,
                &dir,
                artwork::Selection {
                    game_id: &game_id,
                    kind,
                    remote_game,
                    remote_asset: asset.id,
                    author: asset.author(),
                    replace_id: None,
                    missing_only: true,
                },
                &bytes,
            ) {
                Ok(Some(_)) => {
                    added += 1;
                    let _ = LibraryChanged {
                        game_ids: vec![game_id.clone()],
                    }
                    .emit(app);
                }
                Ok(None) | Err(artwork::SaveError::InvalidImage) => (),
                Err(error) => return Err(error.into()),
            }
        }
        Ok(added)
    })
    .await
}
