//! Free games module (ADR-0021): games that are free to keep right now on Steam, Epic, GOG, itch.io and other
//! PC stores, from GamerPower's public, keyless API (idea from the Decky plugin "Free Loader", BSD-3-Clause; no
//! code taken). GamerPower asks for attribution with a link, which the Start page shows.
//!
//! Nothing about the user is sent: one GET without parameters of theirs. The list is cached in memory for an hour;
//! the module can be switched off in the settings (`freeGames`), then nothing here is called. A giveaway is opened
//! only through its GamerPower page, and only when that address is on gamerpower.com.
use crate::account_http::Http;
use crate::accounts::AccountError;
use crate::domain::{CoreErrorCode as Code, Platform};
use reqwest::Url;
use serde_json::Value;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const API: &str = "https://www.gamerpower.com/api/giveaways?platform=pc&type=game";
const HOST: &str = "www.gamerpower.com";
const TTL: Duration = Duration::from_secs(60 * 60);
/// Giveaways kept per list; GamerPower orders by date, newest first.
const MAX_ITEMS: usize = 24;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Giveaway {
    pub id: u64,
    pub title: String,
    /// Normal price as GamerPower writes it (`"$19.99"`), `None` when unknown.
    pub worth: Option<String>,
    /// Store names, e.g. `["Steam"]`, `["Epic Games Store"]`; the generic `PC` is dropped.
    pub stores: Vec<String>,
    /// End of the offer as ISO-8601 UTC, `None` when open-ended or unknown.
    pub ends_at: Option<String>,
    /// GamerPower's page of the giveaway (always on `www.gamerpower.com`).
    pub url: String,
}

#[derive(Default)]
pub struct FreeGames {
    http: OnceLock<Http>,
    cache: Mutex<Option<(Instant, Vec<Giveaway>)>>,
}

impl FreeGames {
    fn http(&self) -> Result<&Http, AccountError> {
        if let Some(http) = self.http.get() {
            return Ok(http);
        }
        // `Platform` only labels the request log. GamerPower allows 10 requests per second; ICHI makes one an hour.
        let http = Http::new(Platform::Steam, &[HOST], Duration::from_secs(2))?;
        Ok(self.http.get_or_init(|| http))
    }

    /// Current giveaways, from the cache when it is younger than an hour.
    pub fn list(&self) -> Result<Vec<Giveaway>, AccountError> {
        let lock = || self.cache.lock().unwrap_or_else(|p| p.into_inner());
        if let Some((at, items)) = lock().as_ref() {
            if at.elapsed() < TTL {
                return Ok(items.clone());
            }
        }
        let body = self.http()?.get(API, None)?;
        let value: Value = serde_json::from_slice(&body)
            .map_err(|_| AccountError::from(Code::AccountFormatChanged))?;
        let items = parse(&value);
        *lock() = Some((Instant::now(), items.clone()));
        Ok(items)
    }

    /// The GamerPower page of a cached giveaway, for opening in the browser.
    pub fn page(&self, id: u64) -> Option<String> {
        let lock = self.cache.lock().unwrap_or_else(|p| p.into_inner());
        lock.as_ref()?
            .1
            .iter()
            .find(|g| g.id == id)
            .map(|g| g.url.clone())
    }
}

/// `https://www.gamerpower.com/…` only; anything else is dropped.
pub fn safe_page(url: &str) -> Option<String> {
    let parsed = Url::parse(url).ok()?;
    (parsed.scheme() == "https"
        && parsed.host_str() == Some(HOST)
        && parsed.port().is_none()
        && parsed.username().is_empty()
        && parsed.password().is_none())
    .then(|| parsed.to_string())
}

/// `"2026-12-21 23:59:00"` (GamerPower, treated as UTC) → `"2026-12-21T23:59:00Z"`; `"N/A"` → `None`.
fn iso(value: &str) -> Option<String> {
    let (date, time) = value.trim().split_once(' ')?;
    let ok = date.len() == 10
        && time.len() == 8
        && date.bytes().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        })
        && time.bytes().enumerate().all(|(i, b)| {
            if i == 2 || i == 5 {
                b == b':'
            } else {
                b.is_ascii_digit()
            }
        });
    ok.then(|| format!("{date}T{time}Z"))
}

/// The JSON array of `/api/giveaways`; entries that are not active, have no title or no GamerPower page are left out.
pub fn parse(value: &Value) -> Vec<Giveaway> {
    let text = |g: &Value, key: &str| {
        g.get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("")
            .to_owned()
    };
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter(|g| {
            g.get("status")
                .and_then(Value::as_str)
                .is_none_or(|s| s.eq_ignore_ascii_case("active"))
        })
        .filter_map(|g| {
            let id = g.get("id").and_then(Value::as_u64)?;
            let title = text(g, "title");
            let url = safe_page(&text(g, "gamerpower_url"))?;
            if title.is_empty() {
                return None;
            }
            let worth =
                Some(text(g, "worth")).filter(|w| !w.is_empty() && !w.eq_ignore_ascii_case("n/a"));
            let stores = text(g, "platforms")
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("pc"))
                .map(str::to_owned)
                .collect();
            Some(Giveaway {
                id,
                title,
                worth,
                stores,
                ends_at: iso(&text(g, "end_date")),
                url,
            })
        })
        .take(MAX_ITEMS)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_active_giveaways_and_drops_unsafe_pages() {
        let value = json!([
            {"id": 3001, "title": "Hollow Pines (Epic Games) Giveaway", "worth": "$19.99", "platforms": "PC, Epic Games Store",
             "end_date": "2026-12-21 16:00:00", "status": "Active", "gamerpower_url": "https://www.gamerpower.com/hollow-pines-epic-games-giveaway"},
            {"id": 3002, "title": "Tidebound", "worth": "N/A", "platforms": "PC, Steam", "end_date": "N/A",
             "status": "Active", "gamerpower_url": "https://www.gamerpower.com/tidebound"},
            {"id": 3003, "title": "Elsewhere", "platforms": "PC", "status": "Active", "gamerpower_url": "https://evil.example/x"},
            {"id": 3004, "title": "Over", "platforms": "PC, GOG", "status": "Expired", "gamerpower_url": "https://www.gamerpower.com/over"},
            {"id": 3005, "title": "", "status": "Active", "gamerpower_url": "https://www.gamerpower.com/empty"},
            {"title": "No id", "status": "Active", "gamerpower_url": "https://www.gamerpower.com/no-id"}
        ]);
        let items = parse(&value);
        assert_eq!(items.len(), 2);
        assert_eq!(
            items[0],
            Giveaway {
                id: 3001,
                title: "Hollow Pines (Epic Games) Giveaway".into(),
                worth: Some("$19.99".into()),
                stores: vec!["Epic Games Store".into()],
                ends_at: Some("2026-12-21T16:00:00Z".into()),
                url: "https://www.gamerpower.com/hollow-pines-epic-games-giveaway".into(),
            }
        );
        assert_eq!(items[1].worth, None);
        assert_eq!(items[1].ends_at, None);
        assert_eq!(items[1].stores, vec!["Steam".to_owned()]);
    }

    #[test]
    fn only_gamerpower_pages_are_safe() {
        assert!(safe_page("https://www.gamerpower.com/a").is_some());
        for bad in [
            "http://www.gamerpower.com/a",
            "https://gamerpower.com.evil.example/a",
            "https://user@www.gamerpower.com/a",
            "https://www.gamerpower.com:8443/a",
            "steam://run/1",
            "",
        ] {
            assert!(safe_page(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn non_array_and_bad_dates_are_handled() {
        assert!(parse(&json!({"status": 0})).is_empty());
        assert_eq!(iso("2026-12-21"), None);
        assert_eq!(iso("21.12.2026 10:00:00"), None);
    }
}
