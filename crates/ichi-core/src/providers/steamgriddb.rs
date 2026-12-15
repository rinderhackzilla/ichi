//! User-initiated SteamGridDB API and CDN reads (ADR-0014).
use crate::account_http::HostPolicy;
use crate::artwork::{process, Kind};
use crate::secrets::{Secret, SecretStore};
use reqwest::blocking::Client;
use reqwest::{header, StatusCode, Url};
use serde::Deserialize;
use std::io::Read;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

const API: &str = "www.steamgriddb.com";
const CDN: &[&str] = &["cdn.steamgriddb.com", "cdn2.steamgriddb.com"];
const PAGE_SIZE: u32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Disabled,
    NoKey,
    InvalidKey,
    Offline,
    RateLimited,
    InvalidResponse,
    Unavailable,
}

impl Error {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::NoKey => "no_key",
            Self::InvalidKey => "invalid_key",
            Self::Offline => "offline",
            Self::RateLimited => "rate_limited",
            Self::InvalidResponse => "invalid_response",
            Self::Unavailable => "unavailable",
        }
    }
}

#[derive(Clone, Deserialize)]
pub struct Game {
    pub id: u32,
    pub name: String,
    pub verified: bool,
}

#[derive(Clone, Deserialize)]
pub struct Asset {
    pub id: u32,
    url: String,
    thumb: String,
    author: Option<Author>,
}

#[derive(Clone, Deserialize)]
struct Author {
    name: String,
}

impl Asset {
    pub fn author(&self) -> Option<&str> {
        self.author.as_ref().map(|author| author.name.as_str())
    }
}

#[derive(Deserialize)]
struct Envelope<T> {
    success: bool,
    data: T,
}

#[derive(Deserialize)]
pub struct Page {
    pub data: Vec<Asset>,
    pub total: u32,
    pub page: u32,
    limit: u32,
}

impl Page {
    pub fn has_more(&self) -> bool {
        (self.page + 1).saturating_mul(self.limit) < self.total
    }
}

#[derive(Deserialize)]
struct ArtworkEnvelope {
    success: bool,
    #[serde(flatten)]
    page: Page,
}

fn parse_page(bytes: &[u8], page: u32) -> Result<Page, Error> {
    let response: ArtworkEnvelope =
        serde_json::from_slice(bytes).map_err(|_| Error::InvalidResponse)?;
    if !response.success
        || response.page.page != page
        || response.page.limit == 0
        || response.page.data.len() > PAGE_SIZE as usize
    {
        return Err(Error::InvalidResponse);
    }
    Ok(response.page)
}

pub struct Provider {
    vault: SecretStore,
    client: Option<Client>,
    next_request: Instant,
    blocked_until: Option<Instant>,
    failures: u32,
    status: Option<Result<(), Error>>,
}

impl Provider {
    pub fn new(vault: SecretStore) -> Self {
        Self {
            vault,
            client: None,
            next_request: Instant::now(),
            blocked_until: None,
            failures: 0,
            status: None,
        }
    }

    pub fn key_configured(&self) -> Result<bool, Error> {
        Ok(self
            .vault
            .steamgriddb_key()
            .map_err(|_| Error::Unavailable)?
            .is_some())
    }

    pub fn status(&self) -> Option<Result<(), Error>> {
        self.status
    }

    pub fn retry_after(&self) -> Option<u32> {
        self.blocked_until
            .and_then(|until| until.checked_duration_since(Instant::now()))
            .map(|wait| (wait.as_secs() + 1) as u32)
    }

    pub fn set_key(&mut self, key: Secret) -> Result<(), Error> {
        if !valid_key(&key) {
            return Err(Error::InvalidKey);
        }
        self.vault
            .set_steamgriddb_key(&key)
            .map_err(|_| Error::Unavailable)?;
        self.status = None;
        self.validate_key()
    }

    pub fn clear_key(&mut self) -> Result<(), Error> {
        self.vault
            .clear_steamgriddb_key()
            .map_err(|_| Error::Unavailable)?;
        self.status = None;
        Ok(())
    }

    pub fn validate_key(&mut self) -> Result<(), Error> {
        self.lookup_steam(620).map(|_| ())
    }

    pub fn lookup_steam(&mut self, app_id: u32) -> Result<Option<Game>, Error> {
        self.api(&["games", "steam", &app_id.to_string()], &[])
    }

    pub fn search(&mut self, title: &str) -> Result<Vec<Game>, Error> {
        let title = title.trim();
        if title.is_empty() || title.len() > 240 || title.chars().any(char::is_control) {
            return Ok(Vec::new());
        }
        Ok(self
            .api(&["search", "autocomplete", title], &[])?
            .unwrap_or_default())
    }

    pub fn list(&mut self, game_id: u32, kind: Kind, page: u32) -> Result<Option<Page>, Error> {
        if page > 1000 {
            return Err(Error::InvalidResponse);
        }
        let mut query = vec![
            ("page", page.to_string()),
            ("limit", PAGE_SIZE.to_string()),
            ("nsfw", "false".into()),
            ("humor", "false".into()),
            ("epilepsy", "false".into()),
            ("types", "static".into()),
            (
                "mimes",
                (match kind {
                    Kind::Icon => "image/png",
                    Kind::Logo => "image/png,image/webp",
                    _ => "image/png,image/jpeg,image/webp",
                })
                .into(),
            ),
        ];
        let endpoint = match kind {
            Kind::Cover => {
                query.push(("dimensions", "600x900,342x482,660x930".into()));
                "grids"
            }
            Kind::Hero => "heroes",
            Kind::Logo => "logos",
            Kind::Icon => "icons",
        };
        let url = api_url(&[endpoint, "game", &game_id.to_string()], &query);
        let Some(body) = self.api_bytes(url)? else {
            return Ok(None);
        };
        let result = parse_page(&body, page).map(Some);
        self.status = Some(result.as_ref().map(|_| ()).map_err(|e| *e));
        result
    }

    pub fn download(&mut self, asset: &Asset, thumbnail: bool) -> Result<Vec<u8>, Error> {
        let url = Url::parse(if thumbnail { &asset.thumb } else { &asset.url })
            .map_err(|_| Error::InvalidResponse)?;
        if !HostPolicy::new(CDN).allows(&url) {
            return Err(Error::InvalidResponse);
        }
        let limit = if thumbnail {
            2 << 20
        } else {
            process::MAX_BYTES
        };
        let result = self.request(url, None, limit, Duration::from_secs(30));
        if let Err(error @ (Error::RateLimited | Error::Offline)) = result {
            self.status = Some(Err(error));
        }
        result?.ok_or(Error::InvalidResponse)
    }

    fn api<T: serde::de::DeserializeOwned>(
        &mut self,
        path: &[&str],
        query: &[(&str, String)],
    ) -> Result<Option<T>, Error> {
        let result = self
            .api_bytes(api_url(path, query))?
            .map(|body| {
                let envelope: Envelope<T> =
                    serde_json::from_slice(&body).map_err(|_| Error::InvalidResponse)?;
                envelope
                    .success
                    .then_some(envelope.data)
                    .ok_or(Error::InvalidResponse)
            })
            .transpose();
        self.status = Some(result.as_ref().map(|_| ()).map_err(|e| *e));
        result
    }

    fn api_bytes(&mut self, url: Url) -> Result<Option<Vec<u8>>, Error> {
        let result = (|| {
            let key = self
                .vault
                .steamgriddb_key()
                .map_err(|_| Error::Unavailable)?
                .ok_or(Error::NoKey)?;
            if !valid_key(&key) || self.status == Some(Err(Error::InvalidKey)) {
                return Err(Error::InvalidKey);
            }
            let mut auth = Zeroizing::new(b"Bearer ".to_vec());
            auth.extend_from_slice(key.expose());
            let mut auth = header::HeaderValue::from_bytes(&auth).map_err(|_| Error::InvalidKey)?;
            auth.set_sensitive(true);
            self.request(url, Some(auth), 2 << 20, Duration::from_secs(15))
        })();
        self.status = Some(result.as_ref().map(|_| ()).map_err(|e| *e));
        result
    }

    fn request(
        &mut self,
        url: Url,
        authorization: Option<header::HeaderValue>,
        limit: usize,
        timeout: Duration,
    ) -> Result<Option<Vec<u8>>, Error> {
        if self.retry_after().is_some() {
            return Err(Error::RateLimited);
        }
        if self.client.is_none() {
            self.client = Some(
                Client::builder()
                    .https_only(true)
                    .no_proxy()
                    .redirect(reqwest::redirect::Policy::none())
                    .connect_timeout(Duration::from_secs(5))
                    .user_agent("ICHI")
                    .build()
                    .map_err(|_| Error::Unavailable)?,
            );
        }
        if let Some(wait) = self.next_request.checked_duration_since(Instant::now()) {
            std::thread::sleep(wait);
        }
        self.next_request = Instant::now() + Duration::from_secs(1);
        let mut request = self
            .client
            .as_ref()
            .ok_or(Error::Unavailable)?
            .get(url)
            .timeout(timeout);
        let api = authorization.is_some();
        if let Some(auth) = authorization {
            request = request.header(header::AUTHORIZATION, auth);
        }
        // Never log a request, response body, raw URL, or reqwest error.
        let response = request.send().map_err(|_| Error::Offline)?;
        match response_has_body(response.status(), api) {
            Ok(false) => return Ok(None),
            Err(Error::RateLimited) => {
                self.failures = self.failures.saturating_add(1);
                let retry = response
                    .headers()
                    .get(header::RETRY_AFTER)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(1 << self.failures.min(8))
                    .min(86_400);
                self.blocked_until = Some(Instant::now() + Duration::from_secs(retry.max(1)));
                return Err(Error::RateLimited);
            }
            Ok(true) => (),
            Err(error) => return Err(error),
        }
        self.failures = 0;
        let mut bytes = Vec::new();
        response
            .take(limit as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| Error::Offline)?;
        if bytes.len() > limit {
            return Err(Error::InvalidResponse);
        }
        Ok(Some(bytes))
    }
}

fn response_has_body(status: StatusCode, api: bool) -> Result<bool, Error> {
    match status {
        StatusCode::OK => Ok(true),
        StatusCode::NOT_FOUND => Ok(false),
        StatusCode::UNAUTHORIZED if api => Err(Error::InvalidKey),
        StatusCode::TOO_MANY_REQUESTS => Err(Error::RateLimited),
        status if status.is_server_error() => Err(Error::Offline),
        _ => Err(Error::InvalidResponse),
    }
}

fn valid_key(key: &Secret) -> bool {
    !key.expose().is_empty()
        && key.expose().len() <= 256
        && key
            .expose()
            .iter()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
}

fn api_url(path: &[&str], query: &[(&str, String)]) -> Url {
    let mut url = Url::parse(&format!("https://{API}/api/v2/")).expect("static provider origin");
    url.path_segments_mut()
        .expect("HTTPS origin")
        .pop_if_empty()
        .extend(path);
    if !query.is_empty() {
        url.query_pairs_mut().extend_pairs(query);
    }
    url
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secrets::{SecretError, Vault};
    use std::sync::{Arc, Mutex};

    #[test]
    fn query_terms_cannot_change_host_or_path_structure() {
        let url = api_url(&["search", "autocomplete", "x/y?key=z #ü"], &[]);
        assert_eq!(url.host_str(), Some(API));
        assert!(url.query().is_none());
        assert_eq!(
            url.path(),
            "/api/v2/search/autocomplete/x%2Fy%3Fkey=z%20%23%C3%BC"
        );
    }

    #[test]
    fn api_fixture_reads_author_and_pagination() {
        let bytes = br#"{"success":true,"page":0,"limit":6,"total":12,"data":[
          {"id":5,"url":"https://cdn2.steamgriddb.com/grid/a.png",
           "thumb":"https://cdn2.steamgriddb.com/thumb/a.png","author":{"name":"Artist"}}
        ]}"#;
        let page = parse_page(bytes, 0).unwrap();
        assert!(page.has_more());
        assert_eq!(page.data[0].author(), Some("Artist"));
        assert!(parse_page(bytes, 1).is_err());
        assert!(parse_page(br#"{"success":false,"data":[]}"#, 0).is_err());
        let policy = HostPolicy::new(CDN);
        assert!(policy.allows(&Url::parse(&page.data[0].url).unwrap()));
        for bad in [
            "https://cdn2.steamgriddb.com.evil.example/a",
            "http://cdn2.steamgriddb.com/a",
            "https://user@cdn2.steamgriddb.com/a",
        ] {
            assert!(!policy.allows(&Url::parse(bad).unwrap()));
        }
    }

    #[test]
    fn errors_and_redirects_do_not_produce_asset_bodies() {
        assert_eq!(
            response_has_body(StatusCode::UNAUTHORIZED, true),
            Err(Error::InvalidKey)
        );
        assert_eq!(
            response_has_body(StatusCode::UNAUTHORIZED, false),
            Err(Error::InvalidResponse)
        );
        assert_eq!(
            response_has_body(StatusCode::TOO_MANY_REQUESTS, true),
            Err(Error::RateLimited)
        );
        assert_eq!(
            response_has_body(StatusCode::FOUND, true),
            Err(Error::InvalidResponse)
        );
        assert_eq!(
            response_has_body(StatusCode::GATEWAY_TIMEOUT, true),
            Err(Error::Offline)
        );
        assert_eq!(response_has_body(StatusCode::NOT_FOUND, true), Ok(false));
    }

    #[derive(Default, Clone)]
    struct VaultFixture(Arc<Mutex<Option<Secret>>>);

    impl Vault for VaultFixture {
        fn get(&self, target: &str) -> Result<Option<Secret>, SecretError> {
            assert_eq!(target, "ichi/steamgriddb/key");
            Ok(self
                .0
                .lock()
                .unwrap()
                .as_ref()
                .map(|value| Secret::new(value.expose().to_vec())))
        }
        fn set(&self, target: &str, value: &Secret) -> Result<(), SecretError> {
            assert_eq!(target, "ichi/steamgriddb/key");
            *self.0.lock().unwrap() = Some(Secret::new(value.expose().to_vec()));
            Ok(())
        }
        fn delete(&self, target: &str) -> Result<(), SecretError> {
            assert_eq!(target, "ichi/steamgriddb/key");
            *self.0.lock().unwrap() = None;
            Ok(())
        }
    }

    #[test]
    fn key_gate_and_backoff_do_not_start_network_requests() {
        let tmp = tempfile::tempdir().unwrap();
        let vault = VaultFixture::default();
        let mut provider = Provider::new(SecretStore::with_vault(
            Box::new(vault.clone()),
            tmp.path().join("private"),
        ));
        assert_eq!(provider.validate_key(), Err(Error::NoKey));
        assert_eq!(
            provider.set_key(Secret::from("invalid\r\nheader")),
            Err(Error::InvalidKey)
        );
        assert!(vault.0.lock().unwrap().is_none());
        provider.blocked_until = Some(Instant::now() + Duration::from_secs(30));
        assert_eq!(
            provider.set_key(Secret::from("synthetic-key")),
            Err(Error::RateLimited)
        );
        assert!(provider.client.is_none());
        assert!(provider.key_configured().unwrap());
        assert!(provider.retry_after().is_some());
        provider.clear_key().unwrap();
        assert!(!provider.key_configured().unwrap());
        assert!(!tmp.path().join("private").exists());
    }
}
