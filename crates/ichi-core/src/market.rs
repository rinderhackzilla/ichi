//! Market data for a game (ADR-0019): how many people play it on Steam right now and where it is cheapest.
//!
//! - Current players: Steam's official, keyless Web API `ISteamUserStats/GetNumberOfCurrentPlayers` (the same
//!   number SteamDB shows as "playing now"). SteamDB itself has no public API and forbids scraping, so ICHI asks
//!   Steam directly.
//! - Best price and historic low: CheapShark's public, keyless API (prices in US dollars, PC key stores incl.
//!   Steam, GOG, Epic, Ubisoft, EA, Humble, Fanatical …). Only the game's Steam app ID or its exact title is sent.
//!
//! No credentials, no account data. Results are cached in memory only; the feature can be switched off in the
//! settings (`marketData`), then nothing here is called.
use crate::account_http::Http;
use crate::accounts::AccountError;
use crate::domain::{CoreErrorCode as Code, Platform};
use reqwest::Url;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const STEAM_API: &str = "https://api.steampowered.com";
const CHEAPSHARK: &str = "https://www.cheapshark.com/api/1.0";
const PLAYERS_TTL: Duration = Duration::from_secs(5 * 60);
const DEALS_TTL: Duration = Duration::from_secs(3 * 60 * 60);
const STORES_TTL: Duration = Duration::from_secs(24 * 60 * 60);
/// Deals shown per game, cheapest first.
const MAX_DEALS: usize = 5;

/// One offer of a store, prices in US cents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deal {
    pub store: String,
    /// CheapShark's deal ID; the link to the store goes through `deal_url`.
    pub deal_id: String,
    pub price_cents: u32,
    pub retail_cents: u32,
    pub savings_percent: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Prices {
    /// CheapShark's title for the matched game (to show what was matched).
    pub title: String,
    /// Cheapest first, at most `MAX_DEALS`.
    pub deals: Vec<Deal>,
    pub historic_low_cents: Option<u32>,
    /// Unix seconds of the historic low.
    pub historic_low_at: Option<i64>,
    pub currency: &'static str,
}

/// What the game details panel shows. `None` parts were not found or not available.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MarketInfo {
    pub current_players: Option<u32>,
    pub prices: Option<Prices>,
}

type Cache<T> = Mutex<HashMap<String, (Instant, T)>>;

#[derive(Default)]
pub struct Market {
    steam: OnceLock<Http>,
    cheapshark: OnceLock<Http>,
    players: Cache<Option<u32>>,
    prices: Cache<Option<Prices>>,
    stores: Cache<HashMap<String, String>>,
}

fn cached<T: Clone>(
    cache: &Cache<T>,
    key: String,
    ttl: Duration,
    load: impl FnOnce() -> Result<T, AccountError>,
) -> Result<T, AccountError> {
    let lock = || cache.lock().unwrap_or_else(|p| p.into_inner());
    if let Some((at, value)) = lock().get(&key) {
        if at.elapsed() < ttl {
            return Ok(value.clone());
        }
    }
    let value = load()?;
    lock().insert(key, (Instant::now(), value.clone()));
    Ok(value)
}

fn client<'a>(
    cell: &'a OnceLock<Http>,
    host: &str,
    interval: Duration,
) -> Result<&'a Http, AccountError> {
    if let Some(http) = cell.get() {
        return Ok(http);
    }
    // `Platform` only labels the request log; CheapShark is no platform of its own.
    let http = Http::new(Platform::Steam, &[host], interval)?;
    Ok(cell.get_or_init(|| http))
}

impl Market {
    fn json(&self, http: &Http, url: &str) -> Result<Value, AccountError> {
        let body = http.get(url, None)?;
        serde_json::from_slice(&body).map_err(|_| Code::AccountFormatChanged.into())
    }

    /// Players in game right now on Steam (keyless official API).
    pub fn current_players(&self, app_id: u32) -> Result<Option<u32>, AccountError> {
        if app_id == 0 {
            return Err(Code::InvalidInput.into());
        }
        cached(&self.players, app_id.to_string(), PLAYERS_TTL, || {
            let http = client(
                &self.steam,
                "api.steampowered.com",
                Duration::from_millis(300),
            )?;
            let url =
                format!("{STEAM_API}/ISteamUserStats/GetNumberOfCurrentPlayers/v1/?appid={app_id}");
            Ok(parse_players(&self.json(http, &url)?))
        })
    }

    fn cheapshark(&self) -> Result<&Http, AccountError> {
        // CheapShark asks clients to stay well below its rate limit: one request per second at most.
        client(
            &self.cheapshark,
            "www.cheapshark.com",
            Duration::from_secs(1),
        )
    }

    fn store_names(&self) -> Result<HashMap<String, String>, AccountError> {
        cached(&self.stores, String::new(), STORES_TTL, || {
            Ok(parse_stores(&self.json(
                self.cheapshark()?,
                &format!("{CHEAPSHARK}/stores"),
            )?))
        })
    }

    /// Best current prices and the historic low, by Steam app ID when there is one, otherwise by exact title.
    pub fn prices(
        &self,
        steam_app: Option<u32>,
        title: &str,
    ) -> Result<Option<Prices>, AccountError> {
        let key = match steam_app {
            Some(app) => format!("app:{app}"),
            None => format!("title:{}", normalize(title)),
        };
        if steam_app.is_none() && normalize(title).is_empty() {
            return Ok(None);
        }
        cached(&self.prices, key, DEALS_TTL, || {
            let http = self.cheapshark()?;
            let mut url = Url::parse(&format!("{CHEAPSHARK}/games")).expect("static URL");
            match steam_app {
                Some(app) => {
                    url.query_pairs_mut()
                        .append_pair("steamAppID", &app.to_string());
                }
                None => {
                    url.query_pairs_mut()
                        .append_pair("title", title)
                        .append_pair("limit", "20");
                }
            }
            let Some(game_id) = pick_game(&self.json(http, url.as_str())?, steam_app, title) else {
                return Ok(None);
            };
            let mut url = Url::parse(&format!("{CHEAPSHARK}/games")).expect("static URL");
            url.query_pairs_mut().append_pair("id", &game_id);
            let game = self.json(http, url.as_str())?;
            let stores = self.store_names().unwrap_or_default();
            Ok(Some(parse_game(&game, &stores)))
        })
    }

    pub fn info(&self, steam_app: Option<u32>, title: &str) -> MarketInfo {
        // Each half fails on its own: a missing player count must not hide prices and the other way round.
        let current_players = steam_app
            .and_then(|app| self.current_players(app).ok())
            .flatten();
        let prices = self.prices(steam_app, title).ok().flatten();
        MarketInfo {
            current_players,
            prices,
        }
    }
}

fn normalize(title: &str) -> String {
    title
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// `{"response":{"player_count":1234,"result":1}}`; `result` other than 1 = unknown app.
pub fn parse_players(value: &Value) -> Option<u32> {
    let response = value.get("response")?;
    if response.get("result").and_then(Value::as_u64) != Some(1) {
        return None;
    }
    response
        .get("player_count")?
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
}

/// `[{storeID, storeName, isActive}]` → active stores by ID.
pub fn parse_stores(value: &Value) -> HashMap<String, String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter(|s| s.get("isActive").and_then(Value::as_u64).unwrap_or(1) == 1)
        .filter_map(|s| {
            Some((
                s.get("storeID")?.as_str()?.to_owned(),
                s.get("storeName")?.as_str()?.trim().to_owned(),
            ))
        })
        .collect()
}

/// The CheapShark game ID: the entry with the Steam app ID, otherwise the one whose title matches exactly
/// (ignoring case and punctuation). Never a fuzzy guess.
pub fn pick_game(value: &Value, steam_app: Option<u32>, title: &str) -> Option<String> {
    let games = value.as_array()?;
    let id = |g: &Value| -> Option<String> {
        let id = g.get("gameID")?.as_str()?;
        (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_owned())
    };
    if let Some(app) = steam_app {
        let app = app.to_string();
        if let Some(g) = games
            .iter()
            .find(|g| g.get("steamAppID").and_then(Value::as_str) == Some(app.as_str()))
        {
            return id(g);
        }
    }
    let wanted = normalize(title);
    games
        .iter()
        .find(|g| {
            g.get("external")
                .and_then(Value::as_str)
                .is_some_and(|t| normalize(t) == wanted)
        })
        .and_then(id)
}

/// Dollar strings like `"9.99"` → cents.
fn cents(value: Option<&Value>) -> Option<u32> {
    let s = value?.as_str()?.trim();
    let (whole, frac) = s.split_once('.').unwrap_or((s, "0"));
    let whole: u32 = whole.parse().ok()?;
    let frac: String = frac.chars().chain("00".chars()).take(2).collect();
    whole.checked_mul(100)?.checked_add(frac.parse().ok()?)
}

/// CheapShark deal IDs are URL-encoded base64: letters, digits and `%`.
fn valid_deal_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 200 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'%')
}

/// CheapShark's redirect to the store's offer (the link form its API asks clients to use).
pub fn deal_url(deal_id: &str) -> Option<String> {
    valid_deal_id(deal_id).then(|| format!("https://www.cheapshark.com/redirect?dealID={deal_id}"))
}

pub fn parse_game(value: &Value, stores: &HashMap<String, String>) -> Prices {
    let mut deals: Vec<Deal> = value
        .get("deals")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|d| {
            let store_id = d.get("storeID")?.as_str()?;
            let deal_id = d.get("dealID")?.as_str().filter(|id| valid_deal_id(id))?;
            let price_cents = cents(d.get("price"))?;
            let retail_cents = cents(d.get("retailPrice")).unwrap_or(price_cents);
            let savings_percent = d
                .get("savings")
                .and_then(Value::as_str)
                .and_then(|s| s.parse::<f64>().ok())
                .map_or(0, |s| s.clamp(0.0, 100.0).round() as u32);
            Some(Deal {
                store: stores
                    .get(store_id)
                    .cloned()
                    .unwrap_or_else(|| format!("Store {store_id}")),
                deal_id: deal_id.to_owned(),
                price_cents,
                retail_cents,
                savings_percent,
            })
        })
        .collect();
    deals.sort_by(|a, b| {
        a.price_cents
            .cmp(&b.price_cents)
            .then(a.store.cmp(&b.store))
    });
    let mut seen = std::collections::HashSet::new();
    deals.retain(|d| seen.insert(d.store.clone()));
    deals.truncate(MAX_DEALS);
    let low = value.get("cheapestPriceEver");
    Prices {
        title: value
            .pointer("/info/title")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        deals,
        historic_low_cents: low.and_then(|l| cents(l.get("price"))),
        historic_low_at: low.and_then(|l| l.get("date")).and_then(Value::as_i64),
        currency: "USD",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn player_count_needs_result_one() {
        assert_eq!(
            parse_players(&json!({"response": {"player_count": 812345, "result": 1}})),
            Some(812345)
        );
        assert_eq!(parse_players(&json!({"response": {"result": 42}})), None);
        assert_eq!(parse_players(&json!({})), None);
    }

    #[test]
    fn game_is_picked_by_app_id_then_exact_title() {
        let list = json!([
            {"gameID": "612", "steamAppID": "10", "external": "Counter-Strike"},
            {"gameID": "613", "steamAppID": null, "external": "The Witcher 3: Wild Hunt"},
            {"gameID": "x1", "steamAppID": "11", "external": "Bad"}
        ]);
        assert_eq!(pick_game(&list, Some(10), ""), Some("612".into()));
        assert_eq!(
            pick_game(&list, None, "the witcher 3 wild hunt"),
            Some("613".into())
        );
        assert_eq!(pick_game(&list, None, "Witcher"), None);
        assert_eq!(pick_game(&list, Some(11), "Bad"), None);
    }

    #[test]
    fn deals_are_sorted_named_and_capped() {
        let stores = parse_stores(&json!([
            {"storeID": "1", "storeName": "Steam", "isActive": 1},
            {"storeID": "7", "storeName": "GOG", "isActive": 1},
            {"storeID": "9", "storeName": "Old", "isActive": 0}
        ]));
        assert_eq!(stores.len(), 2);
        let game = json!({
            "info": {"title": "Hades"},
            "cheapestPriceEver": {"price": "9.99", "date": 1700000000},
            "deals": [
                {"storeID": "1", "dealID": "a1", "price": "24.99", "retailPrice": "24.99", "savings": "0.000000"},
                {"storeID": "7", "dealID": "g%3D", "price": "12.4", "retailPrice": "24.99", "savings": "50.38"},
                {"storeID": "7", "dealID": "g2", "price": "13.00", "retailPrice": "24.99", "savings": "48"},
                {"storeID": "1", "dealID": "x/../y", "price": "1.00"},
                {"storeID": "23", "price": "bad"}
            ]
        });
        let prices = parse_game(&game, &stores);
        assert_eq!(prices.title, "Hades");
        assert_eq!(
            deal_url("g%3D").as_deref(),
            Some("https://www.cheapshark.com/redirect?dealID=g%3D")
        );
        assert_eq!(deal_url("x/../y"), None);
        assert_eq!(prices.historic_low_cents, Some(999));
        assert_eq!(prices.historic_low_at, Some(1_700_000_000));
        assert_eq!(
            prices.deals,
            [
                Deal {
                    store: "GOG".into(),
                    deal_id: "g%3D".into(),
                    price_cents: 1240,
                    retail_cents: 2499,
                    savings_percent: 50
                },
                Deal {
                    store: "Steam".into(),
                    deal_id: "a1".into(),
                    price_cents: 2499,
                    retail_cents: 2499,
                    savings_percent: 0
                },
            ]
        );
    }

    #[test]
    fn cents_parse_dollar_strings() {
        assert_eq!(cents(Some(&json!("0.99"))), Some(99));
        assert_eq!(cents(Some(&json!("15"))), Some(1500));
        assert_eq!(cents(Some(&json!("1.5"))), Some(150));
        assert_eq!(cents(Some(&json!("-1"))), None);
    }
}
