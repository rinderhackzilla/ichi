//! Combined friends list (ADR-0020): every connected account whose connector has a permitted friends
//! endpoint is read live; the others are listed with their state so the UI can say why they are missing.
use crate::ipc::{IpcError, PlatformDto};
use crate::state::AppState;
use ichi_core::accounts::{Accounts, Friend, Presence};
use ichi_core::domain::{CoreErrorCode, Platform};
use ichi_core::launch::LaunchSpec;
use ichi_core::store::repo;
use serde::Serialize;
use specta::Type;
use std::collections::HashMap;
use tauri::{AppHandle, Manager, State};

/// Platforms shown in the friends view, in the order of the sources page.
const FRIEND_VIEW_PLATFORMS: [Platform; 6] = [
    Platform::Steam,
    Platform::Epic,
    Platform::Gog,
    Platform::Ubisoft,
    Platform::Ea,
    Platform::Battlenet,
];

#[derive(Serialize, Type, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PresenceDto {
    InGame,
    Online,
    Away,
    Busy,
    Offline,
}

impl From<Presence> for PresenceDto {
    fn from(p: Presence) -> Self {
        match p {
            Presence::InGame => Self::InGame,
            Presence::Online => Self::Online,
            Presence::Away => Self::Away,
            Presence::Busy => Self::Busy,
            Presence::Offline => Self::Offline,
        }
    }
}

#[derive(Serialize, Type, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FriendDto {
    pub platform: PlatformDto,
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub presence: PresenceDto,
    pub game: Option<String>,
    /// The friend's running game is in the user's library: its ICHI game id.
    pub library_game_id: Option<String>,
    /// ISO-8601 UTC.
    pub last_online_at: Option<String>,
}

#[derive(Serialize, Type, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum FriendSourceState {
    /// Read successfully.
    Ok,
    /// Friends are supported, but the account is not connected (or the library is read-only).
    NotConnected,
    /// No permitted way to read this platform's friends yet (ADR-0020).
    Unsupported,
    /// Reading failed; see `error`.
    Failed,
}

#[derive(Serialize, Type, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FriendSourceDto {
    pub platform: PlatformDto,
    pub state: FriendSourceState,
    pub count: u32,
    pub error: Option<IpcError>,
}

#[derive(Serialize, Type, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FriendsDto {
    /// Sorted: in game, online, away, busy, offline; then by name.
    pub friends: Vec<FriendDto>,
    pub sources: Vec<FriendSourceDto>,
}

fn rank(p: Presence) -> u8 {
    match p {
        Presence::InGame => 0,
        Presence::Online => 1,
        Presence::Away => 2,
        Presence::Busy => 3,
        Presence::Offline => 4,
    }
}

/// Merges the per-platform results into the combined, sorted list.
fn combine(
    results: Vec<(Platform, FriendSourceState, Result<Vec<Friend>, IpcError>)>,
    library: &HashMap<(Platform, String), String>,
) -> FriendsDto {
    let mut friends = Vec::new();
    let mut sources = Vec::new();
    for (platform, state, result) in results {
        let (state, count, error) = match result {
            Ok(list) => {
                let count = list.len() as u32;
                friends.extend(list);
                (state, count, None)
            }
            Err(error) => (FriendSourceState::Failed, 0, Some(error)),
        };
        sources.push(FriendSourceDto {
            platform: platform.into(),
            state,
            count,
            error,
        });
    }
    friends.sort_by(|a, b| {
        rank(a.presence)
            .cmp(&rank(b.presence))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.id.cmp(&b.id))
    });
    FriendsDto {
        friends: friends
            .into_iter()
            .map(|f| FriendDto {
                library_game_id: f
                    .game_id
                    .as_ref()
                    .and_then(|g| library.get(&(f.platform, g.clone())).cloned()),
                platform: f.platform.into(),
                id: f.id,
                name: f.name,
                avatar: f.avatar,
                presence: f.presence.into(),
                game: f.game,
                last_online_at: f.last_online_at,
            })
            .collect(),
        sources,
    }
}

#[tauri::command]
#[specta::specta]
pub async fn friends_list(
    app: AppHandle,
    state: State<'_, AppState>,
    accounts: State<'_, Accounts>,
) -> Result<FriendsDto, IpcError> {
    let (connected, library) = {
        let store = state.store.lock().map_err(|_| IpcError::internal())?;
        let connected = accounts.friend_platforms(&store);
        let library: HashMap<(Platform, String), String> =
            repo::game_installations(store.conn(), None)
                .map_err(|_| IpcError::from(CoreErrorCode::Internal))?
                .into_iter()
                .map(|r| ((r.platform, r.external_id), r.game_id))
                .collect();
        (connected, library)
    };
    tauri::async_runtime::spawn_blocking(move || {
        let accounts = app.state::<Accounts>();
        let results = FRIEND_VIEW_PLATFORMS
            .iter()
            .map(|&platform| {
                if !accounts.friends_supported(platform) {
                    (platform, FriendSourceState::Unsupported, Ok(Vec::new()))
                } else if !connected.contains(&platform) {
                    (platform, FriendSourceState::NotConnected, Ok(Vec::new()))
                } else {
                    match accounts.read_friends(platform) {
                        Ok(Some(list)) => (platform, FriendSourceState::Ok, Ok(list)),
                        Ok(None) => (platform, FriendSourceState::Unsupported, Ok(Vec::new())),
                        Err(error) => (platform, FriendSourceState::Failed, Err(error.into())),
                    }
                }
            })
            .collect();
        Ok(combine(results, &library))
    })
    .await
    .map_err(|_| IpcError::internal())?
}

/// Fixed target: the privacy page of the signed-in Steam profile, opened in the Steam client. A private
/// friends list (`ACCOUNT_PROFILE_PRIVATE`) is only changed there by the user; ICHI passes no data along.
pub const STEAM_PRIVACY_URI: &str = "steam://openurl/https://steamcommunity.com/my/edit/settings";

/// Opens Steam's privacy settings so the user can make their friends list visible (2026-12-16).
#[tauri::command]
#[specta::specta]
pub async fn steam_privacy_open(app: AppHandle) -> Result<(), IpcError> {
    tauri::async_runtime::spawn_blocking(move || {
        LaunchSpec::Uri(STEAM_PRIVACY_URI.to_owned())
            .open(&*app.state::<AppState>().launcher)
            .map_err(IpcError::from)
    })
    .await
    .map_err(|_| IpcError::internal())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steam_privacy_uri_is_on_the_scheme_whitelist() {
        assert!(ichi_core::launch::scheme_allowed(STEAM_PRIVACY_URI));
    }

    fn friend(name: &str, presence: Presence, game_id: Option<&str>) -> Friend {
        Friend {
            platform: Platform::Steam,
            id: name.to_owned(),
            name: name.to_owned(),
            avatar: None,
            presence,
            game: game_id.map(|_| "Spiel".to_owned()),
            game_id: game_id.map(str::to_owned),
            last_online_at: None,
        }
    }

    #[test]
    fn combines_sorts_and_links_library_games() {
        let library = HashMap::from([((Platform::Steam, "10".to_owned()), "g1".to_owned())]);
        let dto = combine(
            vec![
                (
                    Platform::Steam,
                    FriendSourceState::Ok,
                    Ok(vec![
                        friend("zoe", Presence::Offline, None),
                        friend("Bea", Presence::Online, None),
                        friend("anna", Presence::InGame, Some("10")),
                        friend("al", Presence::Online, None),
                    ]),
                ),
                (Platform::Epic, FriendSourceState::Unsupported, Ok(vec![])),
                (
                    Platform::Gog,
                    FriendSourceState::Ok,
                    Err(CoreErrorCode::AccountProfilePrivate.into()),
                ),
            ],
            &library,
        );
        let names: Vec<_> = dto.friends.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["anna", "al", "Bea", "zoe"]);
        assert_eq!(dto.friends[0].library_game_id.as_deref(), Some("g1"));
        assert_eq!(dto.sources[0].count, 4);
        assert_eq!(dto.sources[1].state, FriendSourceState::Unsupported);
        assert_eq!(dto.sources[2].state, FriendSourceState::Failed);
        assert!(dto.sources[2].error.is_some());
    }
}
