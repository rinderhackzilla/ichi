//! Public Steam store reads for the store page and richer game details (PO directive 2026-12-10:
//! public website endpoints allowed). No credentials are sent. Answers are cached in memory and, when the app gives a
//! folder, on disk as well (2026-12-16): Discover asks for dozens of app pages, and Steam spaces them, so the second
//! visit (and the next start) reads them from disk instead of waiting for Steam again.
use crate::account_http::Http;
use crate::accounts::AccountError;
use crate::domain::{CoreErrorCode as Code, Platform};
use reqwest::Url;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

const STORE: &str = "https://store.steampowered.com";
const FEATURED_TTL: Duration = Duration::from_secs(30 * 60);
const DETAILS_TTL: Duration = Duration::from_secs(6 * 60 * 60);
/// On disk an app page stays fresh for a day (genres and studios do not change; prices are shown from Steam's lists
/// where they exist), a title search for a month. Older files are only a fallback when Steam cannot be reached.
const DISK_DETAILS_TTL: Duration = Duration::from_secs(24 * 60 * 60);
const DISK_SEARCH_TTL: Duration = Duration::from_secs(30 * 24 * 60 * 60);
/// Files nobody read for this long are removed when the app starts.
const DISK_KEEP: Duration = Duration::from_secs(45 * 24 * 60 * 60);

#[derive(Clone, Debug, PartialEq)]
pub struct StoreItem {
    pub app_id: u32,
    pub name: String,
    pub discount_percent: u32,
    /// Prices in the smallest currency unit, as Steam sends them.
    pub original_price: Option<u32>,
    pub final_price: Option<u32>,
    pub currency: Option<String>,
    pub image: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Featured {
    pub specials: Vec<StoreItem>,
    pub top_sellers: Vec<StoreItem>,
    pub new_releases: Vec<StoreItem>,
    pub coming_soon: Vec<StoreItem>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StoreDetails {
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
    /// `price_overview` in the smallest currency unit, so a wishlist deal can show what it saves.
    pub original_price: Option<u32>,
    pub final_price: Option<u32>,
    pub currency: Option<String>,
    pub website: Option<String>,
}

type Cache<T> = Mutex<HashMap<String, (Instant, T)>>;

#[derive(Default)]
pub struct SteamStore {
    http: OnceLock<Http>,
    featured: Cache<Featured>,
    details: Cache<Option<StoreDetails>>,
    search: Cache<Option<u32>>,
    disk: Option<PathBuf>,
}

fn language(code: &str) -> &'static str {
    if code.starts_with("en") {
        "english"
    } else {
        "german"
    }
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

impl SteamStore {
    /// A store that also keeps Steam's answers as files in `dir` (created when needed; old files are removed).
    pub fn with_disk_cache(dir: PathBuf) -> Self {
        prune(&dir, DISK_KEEP);
        Self {
            disk: Some(dir),
            ..Self::default()
        }
    }

    fn http(&self) -> Result<&Http, AccountError> {
        if let Some(http) = self.http.get() {
            return Ok(http);
        }
        let http = Http::new(
            Platform::Steam,
            &["store.steampowered.com"],
            Duration::from_millis(300),
        )?;
        Ok(self.http.get_or_init(|| http))
    }

    fn json(&self, url: &str) -> Result<Value, AccountError> {
        let body = self.http()?.get(url, None)?;
        serde_json::from_slice(&body).map_err(|_| Code::AccountFormatChanged.into())
    }

    /// `json` through the disk cache: a fresh file answers at once; when Steam fails, the last answer is used, however
    /// old, so the store pages keep working offline.
    fn json_cached(&self, url: &str, ttl: Duration) -> Result<Value, AccountError> {
        let Some(dir) = &self.disk else {
            return self.json(url);
        };
        let file = cache_file(dir, url);
        let stored = read_cached(&file, url);
        if let Some((age, value)) = &stored {
            if *age < ttl {
                return Ok(value.clone());
            }
        }
        match self.json(url) {
            Ok(value) => {
                write_cached(dir, &file, url, &value);
                Ok(value)
            }
            Err(error) => stored.map(|(_, value)| value).ok_or(error),
        }
    }

    pub fn featured(&self, lang: &str) -> Result<Featured, AccountError> {
        let l = language(lang);
        cached(&self.featured, l.into(), FEATURED_TTL, || {
            Ok(parse_featured(&self.json_cached(
                &format!("{STORE}/api/featuredcategories?l={l}"),
                FEATURED_TTL,
            )?))
        })
    }

    pub fn details(&self, app: u32, lang: &str) -> Result<Option<StoreDetails>, AccountError> {
        if app == 0 {
            return Err(Code::InvalidInput.into());
        }
        let l = language(lang);
        cached(&self.details, format!("{app}:{l}"), DETAILS_TTL, || {
            Ok(parse_details(
                app,
                &self.json_cached(
                    &format!("{STORE}/api/appdetails?appids={app}&l={l}"),
                    DISK_DETAILS_TTL,
                )?,
            ))
        })
    }

    /// Steam app whose store name equals `title` (ignoring case and punctuation); never a fuzzy guess.
    pub fn find_app(&self, title: &str) -> Result<Option<u32>, AccountError> {
        let wanted = normalize(title);
        if wanted.is_empty() {
            return Ok(None);
        }
        cached(&self.search, wanted.clone(), DETAILS_TTL, || {
            let mut url = Url::parse(&format!("{STORE}/api/storesearch/")).expect("static URL");
            url.query_pairs_mut()
                .append_pair("term", title)
                .append_pair("cc", "de")
                .append_pair("l", "english");
            Ok(parse_search(
                &self.json_cached(url.as_str(), DISK_SEARCH_TTL)?,
                &wanted,
            ))
        })
    }
}

fn cache_file(dir: &Path, url: &str) -> PathBuf {
    let hash = Sha256::digest(url.as_bytes());
    let name: String = hash[..12].iter().map(|b| format!("{b:02x}")).collect();
    dir.join(format!("{name}.json"))
}

/// The stored answer for `url` and its age; `None` when there is none, it is unreadable or belongs to another URL.
fn read_cached(file: &Path, url: &str) -> Option<(Duration, Value)> {
    let modified = std::fs::metadata(file).and_then(|m| m.modified()).ok()?;
    let age = SystemTime::now()
        .duration_since(modified)
        .unwrap_or(Duration::ZERO);
    let mut entry: Value = serde_json::from_slice(&std::fs::read(file).ok()?).ok()?;
    (entry.get("url").and_then(Value::as_str) == Some(url))
        .then(|| entry.get_mut("value").map(Value::take))
        .flatten()
        .map(|value| (age, value))
}

/// Writes through a temporary file, so a crash never leaves half an answer. Failures only cost the cache.
fn write_cached(dir: &Path, file: &Path, url: &str, value: &Value) {
    let write = || -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        let temp = file.with_extension("tmp");
        std::fs::write(
            &temp,
            serde_json::to_vec(&serde_json::json!({ "url": url, "value": value }))?,
        )?;
        std::fs::rename(&temp, file)
    };
    if let Err(error) = write() {
        tracing::debug!(%error, "steam store cache not written");
    }
}

fn prune(dir: &Path, keep: Duration) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|at| SystemTime::now().duration_since(at).ok())
            .is_some_and(|age| age >= keep);
        if old {
            let _ = std::fs::remove_file(entry.path());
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

/// Only Steam's own image hosts; the UI's CSP allows exactly these.
fn image(value: Option<&Value>) -> Option<String> {
    let url = Url::parse(value?.as_str()?).ok()?;
    let host = url.host_str()?;
    (url.scheme() == "https"
        && (host.ends_with(".steamstatic.com") || host == "steamcdn-a.akamaihd.net"))
        .then(|| url.to_string())
}

fn number(value: Option<&Value>) -> Option<u32> {
    value?.as_u64().and_then(|n| u32::try_from(n).ok())
}

fn text(value: Option<&Value>) -> Option<String> {
    Some(value?.as_str()?.trim().to_owned()).filter(|s| !s.is_empty())
}

fn strings(value: Option<&Value>, key: Option<&str>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| text(key.map_or(Some(item), |k| item.get(k))))
        .collect()
}

pub fn parse_featured(value: &Value) -> Featured {
    let list = |key: &str| {
        let mut seen = std::collections::HashSet::new();
        value
            .pointer(&format!("/{key}/items"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            // type 0 = app; bundles and packages have no app page.
            .filter(|item| item.get("type").and_then(Value::as_u64).unwrap_or(0) == 0)
            .filter_map(|item| {
                let app_id = number(item.get("id")).filter(|&id| id > 0)?;
                let name = text(item.get("name"))?;
                seen.insert(app_id).then(|| StoreItem {
                    app_id,
                    name,
                    discount_percent: number(item.get("discount_percent")).unwrap_or(0),
                    original_price: number(item.get("original_price")),
                    final_price: number(item.get("final_price")),
                    currency: text(item.get("currency")),
                    image: image(item.get("large_capsule_image"))
                        .or_else(|| image(item.get("header_image"))),
                })
            })
            .collect()
    };
    Featured {
        specials: list("specials"),
        top_sellers: list("top_sellers"),
        new_releases: list("new_releases"),
        coming_soon: list("coming_soon"),
    }
}

pub fn parse_details(app: u32, value: &Value) -> Option<StoreDetails> {
    let entry = value.get(app.to_string())?;
    if entry.get("success").and_then(Value::as_bool) != Some(true) {
        return None;
    }
    let data = entry.get("data")?;
    let price = data.get("price_overview");
    Some(StoreDetails {
        app_id: app,
        name: text(data.get("name"))?,
        short_description: text(data.get("short_description")),
        developers: strings(data.get("developers"), None),
        publishers: strings(data.get("publishers"), None),
        genres: strings(data.get("genres"), Some("description")),
        features: strings(data.get("categories"), Some("description")),
        release_date: text(data.pointer("/release_date/date")),
        coming_soon: data
            .pointer("/release_date/coming_soon")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        metacritic: number(data.pointer("/metacritic/score")),
        recommendations: number(data.pointer("/recommendations/total")),
        header_image: image(data.get("header_image")),
        background: image(data.get("background_raw")).or_else(|| image(data.get("background"))),
        screenshots: data
            .get("screenshots")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|s| image(s.get("path_full")))
            .take(8)
            .collect(),
        is_free: data
            .get("is_free")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        price: price.and_then(|p| text(p.get("final_formatted"))),
        discount_percent: price
            .and_then(|p| number(p.get("discount_percent")))
            .unwrap_or(0),
        original_price: price.and_then(|p| number(p.get("initial"))),
        final_price: price.and_then(|p| number(p.get("final"))),
        currency: price.and_then(|p| text(p.get("currency"))),
        website: text(data.get("website")).filter(|w| w.starts_with("https://")),
    })
}

fn parse_search(value: &Value, wanted: &str) -> Option<u32> {
    value
        .get("items")?
        .as_array()?
        .iter()
        .find(|item| {
            item.get("type").and_then(Value::as_str) == Some("app")
                && item
                    .get("name")
                    .and_then(Value::as_str)
                    .is_some_and(|n| normalize(n) == wanted)
        })
        .and_then(|item| number(item.get("id")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn featured_keeps_apps_once_and_only_steam_images() {
        let value = json!({
            "specials": {"items": [
                {"id": 10, "type": 0, "name": "Deal", "discount_percent": 50, "original_price": 1999, "final_price": 999, "currency": "EUR",
                 "large_capsule_image": "https://shared.akamai.steamstatic.com/a.jpg"},
                {"id": 10, "type": 0, "name": "Deal"},
                {"id": 11, "type": 1, "name": "Bundle"},
                {"id": 12, "type": 0, "name": "Bad image", "large_capsule_image": "http://evil.example/a.jpg"}
            ]}
        });
        let featured = parse_featured(&value);
        assert_eq!(featured.specials.len(), 2);
        assert_eq!(featured.specials[0].final_price, Some(999));
        assert_eq!(
            featured.specials[0].image.as_deref(),
            Some("https://shared.akamai.steamstatic.com/a.jpg")
        );
        assert_eq!(featured.specials[1].image, None);
        assert!(featured.top_sellers.is_empty());
    }

    #[test]
    fn details_need_success_and_read_the_main_fields() {
        assert_eq!(parse_details(5, &json!({"5": {"success": false}})), None);
        let value = json!({"5": {"success": true, "data": {
            "name": "Game", "short_description": "Short", "developers": ["Dev"], "publishers": ["Pub"],
            "genres": [{"description": "Action"}], "categories": [{"description": "Single-player"}],
            "release_date": {"coming_soon": false, "date": "1 Jan, 2020"}, "metacritic": {"score": 88},
            "recommendations": {"total": 1234}, "screenshots": [{"path_full": "https://cdn.akamai.steamstatic.com/s.jpg"}],
            "price_overview": {"final_formatted": "9,99€", "discount_percent": 50, "initial": 1999, "final": 999, "currency": "EUR"}, "website": "http://plain.example"
        }}});
        let details = parse_details(5, &value).expect("details");
        assert_eq!(details.genres, ["Action"]);
        assert_eq!(details.metacritic, Some(88));
        assert_eq!(details.price.as_deref(), Some("9,99€"));
        assert_eq!((details.original_price, details.final_price, details.currency.as_deref()), (Some(1999), Some(999), Some("EUR")));
        assert_eq!(details.screenshots.len(), 1);
        assert_eq!(details.website, None);
    }

    #[test]
    fn disk_cache_answers_for_its_own_url_only() {
        let dir = tempfile::tempdir().unwrap();
        let url = "https://store.steampowered.com/api/appdetails?appids=5&l=german";
        let file = cache_file(dir.path(), url);
        assert!(read_cached(&file, url).is_none());
        write_cached(dir.path(), &file, url, &json!({"5": {"success": false}}));
        let (age, value) = read_cached(&file, url).expect("stored");
        assert!(age < Duration::from_secs(60));
        assert_eq!(value, json!({"5": {"success": false}}));
        assert!(read_cached(&file, "https://store.steampowered.com/other").is_none());
        assert_ne!(cache_file(dir.path(), "a"), cache_file(dir.path(), "b"));
        // A fresh file answers without any request: the store has no HTTP client yet and Steam is never asked.
        let store = SteamStore::with_disk_cache(dir.path().to_path_buf());
        assert_eq!(store.details(5, "de").unwrap(), None);
        assert!(store.http.get().is_none());
        prune(dir.path(), Duration::ZERO);
        assert!(read_cached(&file, url).is_none());
    }

    #[test]
    fn search_matches_exact_names_only() {
        let value = json!({"items": [
            {"type": "app", "name": "Witcher 3: Wild Hunt - Blood and Wine", "id": 1},
            {"type": "app", "name": "The Witcher® 3: Wild Hunt", "id": 292030}
        ]});
        assert_eq!(
            parse_search(&value, &normalize("The Witcher 3: Wild Hunt")),
            Some(292030)
        );
        assert_eq!(parse_search(&value, &normalize("Witcher")), None);
    }
}
