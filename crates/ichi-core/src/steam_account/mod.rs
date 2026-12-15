//! Steam Web API, Store and CDN reads. Steam credentials go only to api.steampowered.com.
mod achievements;
pub mod openid;

use crate::account_http::Http;
use crate::accounts::{
    AccountConnector, AccountError, AccountInfo, AccountSnapshot, Achievement, AuthKind, Friend,
    Metadata, Playtime, Presence, SecretHandle, SyncScope, WishlistEntry,
};
use crate::domain::{now_unix, unix_to_iso, CoreErrorCode as Code, Platform};
use crate::secrets::{Secret, SecretKind};
use reqwest::{header::HeaderName, Url};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

const API: &str = "https://api.steampowered.com";
const STORE: &str = "https://store.steampowered.com";
const CDN: &[&str] = &[
    "shared.cloudflare.steamstatic.com",
    "cdn.cloudflare.steamstatic.com",
    "shared.akamai.steamstatic.com",
    "shared.fastly.steamstatic.com",
    "cdn.akamai.steamstatic.com",
];
const DETAIL_BUDGET: Duration = Duration::from_secs(3 * 60);

fn is_api_key(secret: &Secret) -> bool {
    secret.expose().len() == 32 && secret.expose().iter().all(u8::is_ascii_hexdigit)
}

pub struct SteamConnector {
    api: OnceLock<Http>,
    public: OnceLock<Http>,
    cache: PathBuf,
}

impl SteamConnector {
    pub fn new(cache: PathBuf) -> Self {
        Self {
            api: OnceLock::new(),
            public: OnceLock::new(),
            cache,
        }
    }

    fn client<'a>(slot: &'a OnceLock<Http>, hosts: &[&str]) -> Result<&'a Http, AccountError> {
        if let Some(client) = slot.get() {
            return Ok(client);
        }
        let client = Http::new(Platform::Steam, hosts, Duration::from_secs(1))?;
        Ok(slot.get_or_init(|| client))
    }

    fn api(&self) -> Result<&Http, AccountError> {
        Self::client(&self.api, &["api.steampowered.com"])
    }

    fn public(&self) -> Result<&Http, AccountError> {
        let mut hosts = vec!["store.steampowered.com"];
        hosts.extend_from_slice(CDN);
        Self::client(&self.public, &hosts)
    }

    fn key() -> HeaderName {
        HeaderName::from_static("x-webapi-key")
    }

    fn credentials(
        s: &SecretHandle,
    ) -> Result<(std::sync::Arc<Secret>, std::sync::Arc<Secret>), AccountError> {
        let key = s.get(SecretKind::ApiKey)?;
        let id = s.get(SecretKind::AccountId)?;
        if !is_api_key(&key) {
            return Err(Code::InvalidInput.into());
        }
        if !id.expose_str().is_some_and(openid::is_steam_id) {
            return Err(Code::AuthRequired.into());
        }
        Ok((key, id))
    }

    /// Reads one owned game's stats through the official API. Missing stats are distinct
    /// from a private profile or failed request, and only transient failures are retried.
    pub fn read_achievements(
        &self,
        key: &Secret,
        steam_id: &Secret,
        app: u32,
        check: impl Fn() -> Result<(), AccountError>,
    ) -> Result<Option<Vec<Achievement>>, AccountError> {
        if app == 0 || !is_api_key(key) {
            return Err(Code::InvalidInput.into());
        }
        let id = steam_id
            .expose_str()
            .filter(|id| openid::is_steam_id(id))
            .ok_or(Code::AuthRequired)?;
        let url = format!(
            "{API}/ISteamUserStats/GetPlayerAchievements/v1/?appid={app}&steamid={id}&l=german"
        );
        let http = self.api()?;
        let key_header = Self::key();
        achievements::with_retries(
            || {
                check()?;
                let (status, body) =
                    http.get_accepting(&url, Some((&key_header, key)), &[400, 403])?;
                achievements::parse(status, &body, id)
            },
            |delay| {
                let deadline = Instant::now() + delay;
                loop {
                    check()?;
                    let left = deadline.saturating_duration_since(Instant::now());
                    if left.is_zero() {
                        return Ok(());
                    }
                    std::thread::sleep(left.min(Duration::from_millis(100)));
                }
            },
        )
    }

    fn details(&self, app: u32, secrets: &SecretHandle) -> Result<Option<Metadata>, AccountError> {
        secrets.check_running()?;
        let http = self.public()?;
        let (status, body) = http.get_accepting(
            &format!("{STORE}/api/appdetails?appids={app}&l=german"),
            None,
            &[403, 404],
        )?;
        let store = if status == 200 {
            parse_store(app, &body)?
        } else {
            None
        };
        let portal_cover = store
            .as_ref()
            .and_then(|data| data.get("header_image"))
            .and_then(Value::as_str);
        let candidates = [
            Some(format!(
                "https://{}/store_item_assets/steam/apps/{app}/library_600x900.jpg",
                CDN[0]
            )),
            portal_cover.map(str::to_owned),
        ];
        let mut cached = None;
        for url in candidates.into_iter().flatten() {
            let Ok(url) = Url::parse(&url) else {
                continue;
            };
            let Some(body) =
                http.get_public_image(url, |url| cdn_asset(url, app), || secrets.check_running())?
            else {
                continue;
            };
            if body.starts_with(&[0xff, 0xd8, 0xff]) && body.ends_with(&[0xff, 0xd9]) {
                secrets.check_running()?;
                let digest = Sha256::digest(&body);
                let fingerprint =
                    u128::from_be_bytes(digest[..16].try_into().expect("SHA-256 size"));
                let file = format!("{app}-{fingerprint:032x}.jpg");
                std::fs::create_dir_all(&self.cache).map_err(|_| Code::Internal)?;
                let target = self.cache.join(&file);
                if !target.is_file() {
                    let temporary = self.cache.join(format!("{app}.tmp"));
                    if std::fs::write(&temporary, body)
                        .and_then(|()| std::fs::rename(&temporary, target))
                        .is_err()
                    {
                        let _ = std::fs::remove_file(temporary);
                        return Err(Code::Internal.into());
                    }
                }
                cached = Some(file);
                break;
            }
        }
        let data = store.as_ref().map(|data| json!({
            "description": data.get("short_description").and_then(Value::as_str),
            "genres": data.get("genres").and_then(Value::as_array).map(|items| items.iter().filter_map(|g| g.get("description")?.as_str()).collect::<Vec<_>>()),
            "releaseDate": data.pointer("/release_date/date").and_then(Value::as_str)
        }));
        let mut metadata = serde_json::Map::new();
        if let Some(data) = data {
            metadata.insert("store".into(), data);
        }
        if let Some(cached) = cached {
            metadata.insert("steamArtworkCache".into(), cached.into());
        }
        Ok((!metadata.is_empty()).then(|| Metadata {
            external_id: app.to_string(),
            schema_version: 1,
            data: Value::Object(metadata).to_string(),
        }))
    }
}

/// ADR-0020: Steam friends with the user's own Web API key. `GetFriendList` answers 401 when the friend list is
/// private; that is reported as `ACCOUNT_PROFILE_PRIVATE`.
/// Wishlist entries, the user's order first. Entries without an app ID are skipped; dates in the future are dropped.
pub fn parse_wishlist(
    status: u16,
    body: &[u8],
    now: i64,
) -> Result<Vec<WishlistEntry>, AccountError> {
    match status {
        200 => {}
        401 | 403 => return Err(Code::AccountProfilePrivate.into()),
        _ => return Err(Code::AccountFormatChanged.into()),
    }
    let value: Value = serde_json::from_slice(body).map_err(|_| Code::AccountFormatChanged)?;
    let Some(items) = value.pointer("/response/items") else {
        // An empty or private wishlist answers `{"response":{}}`.
        return Ok(Vec::new());
    };
    let mut entries: Vec<WishlistEntry> = items
        .as_array()
        .ok_or(Code::AccountFormatChanged)?
        .iter()
        .filter_map(|item| {
            let app_id = item
                .get("appid")
                .and_then(Value::as_u64)
                .and_then(|n| u32::try_from(n).ok())
                .filter(|&n| n > 0)?;
            let priority = item
                .get("priority")
                .and_then(Value::as_u64)
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(u32::MAX);
            let added_at = item
                .get("date_added")
                .and_then(Value::as_i64)
                .filter(|&s| s > 0 && s <= now + 86_400)
                .map(unix_to_iso);
            Some(WishlistEntry {
                app_id,
                priority,
                added_at,
            })
        })
        .collect();
    entries.sort_by_key(|entry| entry.priority);
    entries.dedup_by_key(|entry| entry.app_id);
    Ok(entries)
}

pub fn parse_friend_ids(status: u16, body: &[u8]) -> Result<Vec<String>, AccountError> {
    match status {
        200 => {}
        401 | 403 => return Err(Code::AccountProfilePrivate.into()),
        _ => return Err(Code::AccountFormatChanged.into()),
    }
    let value: Value = serde_json::from_slice(body).map_err(|_| Code::AccountFormatChanged)?;
    let Some(friends) = value.pointer("/friendslist/friends") else {
        // An account without friends answers `{}`.
        return Ok(Vec::new());
    };
    Ok(friends
        .as_array()
        .ok_or(Code::AccountFormatChanged)?
        .iter()
        .filter(|f| f.get("relationship").and_then(Value::as_str) == Some("friend"))
        .filter_map(|f| f.get("steamid").and_then(Value::as_str))
        .filter(|id| openid::is_steam_id(id))
        .map(str::to_owned)
        .collect())
}

/// `GetPlayerSummaries/v2` players → friends. `personastate`: 0 offline, 1 online, 2 busy, 3 away, 4 snooze,
/// 5 looking to trade, 6 looking to play; a running game (`gameextrainfo`) wins over the state.
pub fn parse_summaries(body: &[u8]) -> Result<Vec<Friend>, AccountError> {
    let value: Value = serde_json::from_slice(body).map_err(|_| Code::AccountFormatChanged)?;
    let players = value
        .pointer("/response/players")
        .and_then(Value::as_array)
        .ok_or(Code::AccountFormatChanged)?;
    Ok(players
        .iter()
        .filter_map(|p| {
            let id = p.get("steamid")?.as_str()?;
            if !openid::is_steam_id(id) {
                return None;
            }
            let name = p.get("personaname")?.as_str()?.trim();
            let game = p
                .get("gameextrainfo")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|g| !g.is_empty())
                .map(str::to_owned);
            let state = p.get("personastate").and_then(Value::as_u64).unwrap_or(0);
            let presence = match (state, &game) {
                (_, Some(_)) => Presence::InGame,
                (0, None) => Presence::Offline,
                (2, None) => Presence::Busy,
                (3 | 4, None) => Presence::Away,
                (_, None) => Presence::Online,
            };
            let avatar = p
                .get("avatarfull")
                .or_else(|| p.get("avatarmedium"))
                .and_then(Value::as_str)
                .and_then(|a| Url::parse(a).ok())
                .filter(|u| {
                    u.scheme() == "https"
                        && u.host_str()
                            .is_some_and(|h| h.ends_with(".steamstatic.com"))
                })
                .map(|u| u.to_string());
            Some(Friend {
                platform: Platform::Steam,
                id: id.to_owned(),
                name: if name.is_empty() {
                    id.to_owned()
                } else {
                    name.to_owned()
                },
                avatar,
                presence,
                game_id: game.as_ref().and(
                    p.get("gameid")
                        .and_then(Value::as_str)
                        .filter(|g| !g.is_empty() && g.bytes().all(|b| b.is_ascii_digit()))
                        .map(str::to_owned),
                ),
                game,
                last_online_at: p
                    .get("lastlogoff")
                    .and_then(Value::as_i64)
                    .filter(|&t| t > 0)
                    .map(unix_to_iso),
            })
        })
        .collect())
}

impl AccountConnector for SteamConnector {
    fn platform(&self) -> Platform {
        Platform::Steam
    }
    fn auth_kind(&self) -> AuthKind {
        AuthKind::OpenId
    }

    fn valid_api_key(&self, secret: &Secret) -> bool {
        is_api_key(secret)
    }

    fn has_friends(&self) -> bool {
        true
    }

    fn friends(&self, secrets: &SecretHandle) -> Result<Option<Vec<Friend>>, AccountError> {
        let (key, id) = Self::credentials(secrets)?;
        let id = id.expose_str().ok_or(Code::AuthRequired)?;
        let http = self.api()?;
        let header = Self::key();
        let (status, body) = http.get_accepting(
            &format!("{API}/ISteamUser/GetFriendList/v1/?steamid={id}&relationship=friend"),
            Some((&header, &key)),
            &[401, 403],
        )?;
        let ids = parse_friend_ids(status, &body)?;
        let mut friends = Vec::with_capacity(ids.len());
        // GetPlayerSummaries takes at most 100 IDs per request.
        for chunk in ids.chunks(100) {
            secrets.check_running()?;
            let url = format!(
                "{API}/ISteamUser/GetPlayerSummaries/v2/?steamids={}",
                chunk.join(",")
            );
            friends.extend(parse_summaries(&http.get(&url, Some((&header, &key)))?)?);
        }
        Ok(Some(friends))
    }

    /// IWishlistService/GetWishlist (Web API, with the user's key). A private wishlist answers like an empty one.
    fn wishlist(&self, secrets: &SecretHandle) -> Result<Option<Vec<WishlistEntry>>, AccountError> {
        let (key, id) = Self::credentials(secrets)?;
        let id = id.expose_str().ok_or(Code::AuthRequired)?;
        let (status, body) = self.api()?.get_accepting(
            &format!("{API}/IWishlistService/GetWishlist/v1/?steamid={id}"),
            Some((&Self::key(), &key)),
            &[401, 403],
        )?;
        parse_wishlist(status, &body, now_unix()).map(Some)
    }

    fn verify(&self, secrets: &SecretHandle) -> Result<AccountInfo, AccountError> {
        let (key, id) = Self::credentials(secrets)?;
        let id = id.expose_str().ok_or(Code::AuthRequired)?;
        let url = format!("{API}/ISteamUser/GetPlayerSummaries/v2/?steamids={id}");
        let body = self.api()?.get(&url, Some((&Self::key(), &key)))?;
        let value: Value = serde_json::from_slice(&body).map_err(|_| Code::AccountFormatChanged)?;
        let players = value
            .pointer("/response/players")
            .and_then(Value::as_array)
            .ok_or(Code::AccountFormatChanged)?;
        let profile = players
            .iter()
            .find(|player| player.get("steamid").and_then(Value::as_str) == Some(id))
            .ok_or(Code::AuthRequired)?;
        Ok(AccountInfo {
            label: profile
                .get("personaname")
                .and_then(Value::as_str)
                .map(str::to_owned),
        })
    }

    fn sync(
        &self,
        secrets: &SecretHandle,
        scope: SyncScope,
    ) -> Result<AccountSnapshot, AccountError> {
        let (key, steam_id) = Self::credentials(secrets)?;
        let id = steam_id.expose_str().ok_or(Code::AuthRequired)?;
        secrets.check_running()?;
        let url = format!("{API}/IPlayerService/GetOwnedGames/v1/?steamid={id}&include_appinfo=1&include_played_free_games=1");
        let body = self.api()?.get(&url, Some((&Self::key(), &key)))?;
        let games = parse_owned(&body, now_unix())?;
        let mut snapshot = AccountSnapshot {
            complete: true,
            ..Default::default()
        };
        for (&app, game) in &games {
            let external_id = app.to_string();
            snapshot
                .entitlements
                .push((external_id.clone(), game.title.clone()));
            if let Some(minutes) = game.minutes {
                snapshot.playtime.push(Playtime {
                    external_id,
                    minutes,
                    last_played_at: game.last_played_at.clone(),
                });
            }
        }

        let pending: Vec<_> = games
            .iter()
            .filter(|(appid, _)| scope.detail_after.is_none_or(|cursor| **appid > cursor))
            .collect();
        let total = pending.len() as u32;
        let started = Instant::now();
        let mut last = scope.detail_after;
        let mut achievements_private = false;
        secrets.progress(0, total);
        for (index, (&app, game)) in pending.into_iter().enumerate() {
            if started.elapsed() >= DETAIL_BUDGET {
                snapshot.detail_after = last;
                break;
            }
            if !achievements_private
                && (game.minutes.is_some_and(|minutes| minutes > 0)
                    || game.last_played_at.is_some())
            {
                match self.read_achievements(&key, &steam_id, app, || secrets.check_running()) {
                    Ok(Some(rows)) => {
                        let id = app.to_string();
                        snapshot
                            .achievements
                            .extend(rows.into_iter().map(|row| (id.clone(), row)));
                    }
                    Ok(None) => (),
                    Err(error) if error.code == Code::AccountProfilePrivate => {
                        achievements_private = true;
                        snapshot.achievements.clear();
                        // Steam can still return valid owned games for the owner's key.
                        tracing::info!(
                            platform = "steam",
                            code = error.code.as_str(),
                            "steam achievement import unavailable"
                        );
                    }
                    Err(error) => return Err(error),
                }
            }
            snapshot.metadata.extend(self.details(app, secrets)?);
            last = Some(app);
            secrets.progress(index as u32 + 1, total);
        }
        Ok(snapshot)
    }
}

#[derive(Debug)]
struct Owned {
    title: String,
    minutes: Option<u32>,
    last_played_at: Option<String>,
}

fn timestamp(value: Option<&Value>, now: i64) -> Option<String> {
    let seconds = value?.as_i64()?;
    (seconds > 0 && seconds <= now + 86_400).then(|| unix_to_iso(seconds))
}

fn parse_owned(body: &[u8], now: i64) -> Result<BTreeMap<u32, Owned>, AccountError> {
    let bad = Code::AccountFormatChanged;
    let response: Value = serde_json::from_slice(body).map_err(|_| bad)?;
    let object = response
        .get("response")
        .and_then(Value::as_object)
        .ok_or(bad)?;
    if !object.contains_key("game_count")
        && object
            .get("games")
            .is_none_or(|games| games.as_array().is_some_and(Vec::is_empty))
    {
        return Err(Code::AccountProfilePrivate.into());
    }
    let count = object
        .get("game_count")
        .and_then(Value::as_u64)
        .ok_or(bad)?;
    let list = match object.get("games") {
        None if count == 0 => return Ok(BTreeMap::new()),
        Some(value) => value.as_array().ok_or(bad)?,
        None => return Err(bad.into()),
    };
    if list.len() as u64 != count {
        return Err(bad.into());
    }
    let mut games = BTreeMap::new();
    for game in list {
        let app = game
            .get("appid")
            .and_then(Value::as_u64)
            .and_then(|id| u32::try_from(id).ok())
            .filter(|&id| id > 0)
            .ok_or(bad)?;
        let title = game
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("Steam App {app}"));
        let minutes = game
            .get("playtime_forever")
            .map(|value| {
                value
                    .as_u64()
                    .and_then(|minutes| u32::try_from(minutes).ok())
                    .ok_or(bad)
            })
            .transpose()?;
        if games
            .insert(
                app,
                Owned {
                    title,
                    minutes,
                    last_played_at: timestamp(game.get("rtime_last_played"), now),
                },
            )
            .is_some()
        {
            return Err(bad.into());
        }
    }
    Ok(games)
}

fn parse_store(app: u32, body: &[u8]) -> Result<Option<Value>, AccountError> {
    let value: Value = serde_json::from_slice(body).map_err(|_| Code::AccountFormatChanged)?;
    let app = value
        .get(app.to_string())
        .ok_or(Code::AccountFormatChanged)?;
    match app.get("success").and_then(Value::as_bool) {
        Some(false) => Ok(None),
        Some(true) => Ok(Some(
            app.get("data")
                .filter(|value| value.is_object())
                .ok_or(Code::AccountFormatChanged)?
                .clone(),
        )),
        None => Err(Code::AccountFormatChanged.into()),
    }
}

fn cdn_asset(url: &Url, app: u32) -> bool {
    url.scheme() == "https"
        && url.host_str().is_some_and(|host| CDN.contains(&host))
        && url.port_or_known_default() == Some(443)
        && url.username().is_empty()
        && url.password().is_none()
        && url.query_pairs().all(|(key, value)| {
            key == "t" && !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
        })
        && url.fragment().is_none()
        && [
            format!("/steam/apps/{app}/"),
            format!("/store_item_assets/steam/apps/{app}/"),
        ]
        .iter()
        .any(|prefix| url.path().starts_with(prefix))
        && url.path().ends_with(".jpg")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_asset(raw: &str, app: u32) -> bool {
        Url::parse(raw).is_ok_and(|url| cdn_asset(&url, app))
    }

    #[test]
    fn owned_games_distinguish_zero_missing_private_and_partial() {
        let games = parse_owned(
            br#"{"response":{"game_count":2,"games":[
            {"appid":11,"name":"A","playtime_forever":0,"rtime_last_played":1764000000},
            {"appid":12,"name":"B"}]}}"#,
            1_800_000_000,
        )
        .unwrap();
        assert_eq!(games[&11].minutes, Some(0));
        assert_eq!(games[&12].minutes, None);
        assert_eq!(
            games[&11].last_played_at.as_deref(),
            Some("2025-11-24T16:00:00Z")
        );
        assert!(parse_owned(br#"{"response":{"game_count":0}}"#, 0)
            .unwrap()
            .is_empty());
        assert_eq!(
            parse_owned(br#"{"response":{}}"#, 0).unwrap_err().code,
            Code::AccountProfilePrivate
        );
        for invalid in [
            br#"{"response":{"game_count":2,"games":[{"appid":11}]}}"#.as_slice(),
            br#"{"response":{"game_count":2,"games":[{"appid":11},{"appid":11}]}}"#,
            br#"{"response":{"game_count":1,"games":[{"appid":11,"playtime_forever":"0"}]}}"#,
        ] {
            assert_eq!(
                parse_owned(invalid, 0).unwrap_err().code,
                Code::AccountFormatChanged
            );
        }
    }

    #[test]
    fn store_and_cdn_validation() {
        assert_eq!(
            parse_store(
                10,
                br#"{"10":{"success":true,"data":{"short_description":"Sample"}}}"#
            )
            .unwrap()
            .unwrap()["short_description"],
            "Sample"
        );
        assert!(parse_store(10, br#"{"10":{"success":false}}"#)
            .unwrap()
            .is_none());
        assert!(valid_asset("https://shared.cloudflare.steamstatic.com/store_item_assets/steam/apps/10/hash/header.jpg", 10));
        for url in [
            "https://shared.cloudflare.steamstatic.com.evil.example/store_item_assets/steam/apps/10/header.jpg",
            "https://shared.cloudflare.steamstatic.com/store_item_assets/steam/apps/100/header.jpg",
            "http://cdn.cloudflare.steamstatic.com/steam/apps/10/header.jpg",
        ] { assert!(!valid_asset(url, 10)); }
    }

    #[test]
    fn wishlist_in_the_users_order() {
        let body = br#"{"response":{"items":[
            {"appid":20,"priority":2,"date_added":1700000000},
            {"appid":10,"priority":1,"date_added":1600000000},
            {"appid":0,"priority":0},
            {"appid":30,"priority":0,"date_added":99999999999}]}}"#;
        let list = parse_wishlist(200, body, 1_800_000_000).unwrap();
        assert_eq!(list.iter().map(|e| e.app_id).collect::<Vec<_>>(), [30, 10, 20]);
        assert_eq!(list[0].added_at, None);
        assert!(list[1].added_at.as_deref().unwrap().starts_with("2020-09-13"));
        assert_eq!(parse_wishlist(200, br#"{"response":{}}"#, 0).unwrap(), []);
        assert_eq!(parse_wishlist(403, b"", 0).unwrap_err().code, Code::AccountProfilePrivate);
        assert_eq!(parse_wishlist(500, b"", 0).unwrap_err().code, Code::AccountFormatChanged);
    }

    #[test]
    fn friends_list_and_summaries() {
        let list = br#"{"friendslist":{"friends":[
            {"steamid":"76561197960287930","relationship":"friend","friend_since":1},
            {"steamid":"76561197960287931","relationship":"ignored"},
            {"steamid":"bad","relationship":"friend"}]}}"#;
        assert_eq!(parse_friend_ids(200, list).unwrap(), ["76561197960287930"]);
        assert_eq!(parse_friend_ids(200, b"{}").unwrap(), Vec::<String>::new());
        assert_eq!(
            parse_friend_ids(401, b"").unwrap_err().code,
            Code::AccountProfilePrivate
        );
        let summaries = br#"{"response":{"players":[
            {"steamid":"76561197960287930","personaname":"Gabe","personastate":1,
             "avatarfull":"https://avatars.steamstatic.com/abc_full.jpg","lastlogoff":1700000000,
             "gameextrainfo":"Half-Life 3","gameid":"999"},
            {"steamid":"76561197960287932","personaname":"Ann","personastate":3,
             "avatarfull":"http://evil.example/a.jpg"},
            {"steamid":"76561197960287933","personaname":"Off","personastate":0}]}}"#;
        let friends = parse_summaries(summaries).unwrap();
        assert_eq!(friends.len(), 3);
        assert_eq!(friends[0].presence, Presence::InGame);
        assert_eq!(friends[0].game.as_deref(), Some("Half-Life 3"));
        assert_eq!(friends[0].game_id.as_deref(), Some("999"));
        assert_eq!(
            friends[0].avatar.as_deref(),
            Some("https://avatars.steamstatic.com/abc_full.jpg")
        );
        assert_eq!(friends[1].presence, Presence::Away);
        assert_eq!(friends[1].avatar, None);
        assert_eq!(friends[2].presence, Presence::Offline);
    }
}
