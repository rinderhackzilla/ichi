//! HTTP for account connectors (ADR-0015, ADR-0011 "Netz", ADR-0012). Every request goes through here:
//! - fixed host allowlist per connector, HTTPS only, no user info or redirects;
//! - throttling per host: minimum interval, `Retry-After` on 429, exponential backoff on failures;
//! - 20 s per request, bodies capped at `MAX_BODY`;
//! - logs only platform, host, path without query, status, duration. Never headers, query, bodies or the error
//!   text of the HTTP library (it may contain the URL).
use crate::accounts::AccountError as ConnectorError;
use crate::domain::{CoreErrorCode, Platform};
use crate::secrets::Secret;
use reqwest::blocking::Response;
use reqwest::header::{HeaderName, HeaderValue, LOCATION};
use reqwest::Url;
use std::collections::HashMap;
use std::io::Read;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
pub const MAX_BODY: u64 = 16 * 1024 * 1024;
pub const MAX_BACKOFF: Duration = Duration::from_secs(5 * 60);

/// Allowed authorities (`host` or `host:port`, lowercase) of one connector.
#[derive(Clone, Debug)]
pub struct HostPolicy {
    hosts: Vec<String>,
}

impl HostPolicy {
    pub fn new(hosts: &[&str]) -> Self {
        HostPolicy {
            hosts: hosts.iter().map(|h| h.to_ascii_lowercase()).collect(),
        }
    }

    pub fn allows(&self, url: &Url) -> bool {
        let Some(host) = url.host_str() else {
            return false;
        };
        let authority = match url.port() {
            Some(p) => format!("{host}:{p}"),
            None => host.to_owned(),
        };
        url.scheme() == "https"
            && url.username().is_empty()
            && url.password().is_none()
            && self.hosts.contains(&authority)
    }
}

/// What a finished request means for the host's throttle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feedback {
    Ok,
    /// 429; the server's `Retry-After` if given.
    RateLimited(Option<Duration>),
    /// 5xx, timeout, connection error.
    Failed,
}

#[derive(Debug)]
struct Gate {
    next: Instant,
    failures: u32,
}

/// Per-host pacing. Time is passed in, so tests need no sleeping.
#[derive(Debug)]
pub struct Throttle {
    min_interval: Duration,
    hosts: Mutex<HashMap<String, Gate>>,
}

impl Throttle {
    pub fn new(min_interval: Duration) -> Self {
        Throttle {
            min_interval,
            hosts: Mutex::new(HashMap::new()),
        }
    }

    /// Reserves the next slot of `host`; returns how long to wait before sending.
    pub fn reserve(&self, host: &str, now: Instant) -> Duration {
        let mut hosts = self.hosts.lock().unwrap_or_else(|p| p.into_inner());
        let gate = hosts.entry(host.to_owned()).or_insert(Gate {
            next: now,
            failures: 0,
        });
        let start = gate.next.max(now);
        gate.next = start + self.min_interval;
        start - now
    }

    pub fn record(&self, host: &str, feedback: Feedback, now: Instant) {
        let mut hosts = self.hosts.lock().unwrap_or_else(|p| p.into_inner());
        let gate = hosts.entry(host.to_owned()).or_insert(Gate {
            next: now,
            failures: 0,
        });
        let backoff = |failures: u32| {
            self.min_interval
                .saturating_mul(1 << failures.min(16))
                .min(MAX_BACKOFF)
        };
        match feedback {
            Feedback::Ok => gate.failures = 0,
            Feedback::RateLimited(retry) => {
                gate.failures += 1;
                gate.next = gate
                    .next
                    .max(now + retry.unwrap_or(backoff(gate.failures)).min(MAX_BACKOFF));
            }
            Feedback::Failed => {
                gate.failures += 1;
                gate.next = gate.next.max(now + backoff(gate.failures));
            }
        }
    }
}

/// The HTTP client of one connector.
pub struct Http {
    platform: Platform,
    policy: Arc<HostPolicy>,
    throttle: Throttle,
    client: reqwest::blocking::Client,
}

impl Http {
    pub fn new(
        platform: Platform,
        hosts: &[&str],
        min_interval: Duration,
    ) -> Result<Self, ConnectorError> {
        let policy = Arc::new(HostPolicy::new(hosts));
        let client = reqwest::blocking::Client::builder()
            .https_only(true)
            .no_proxy()
            .timeout(REQUEST_TIMEOUT)
            .user_agent("ICHI")
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| ConnectorError::from(CoreErrorCode::Internal))?;
        Ok(Http {
            platform,
            policy,
            throttle: Throttle::new(min_interval),
            client,
        })
    }

    /// GET with an optional secret header (e.g. `Cookie`, `Authorization`). Returns the body of a 2xx response.
    /// 401/403 → `AUTH_EXPIRED`, 429 → `ACCOUNT_RATE_LIMITED`, 5xx/network → `ACCOUNT_UNREACHABLE`, a redirect
    /// out of the allowlist or another status → `ACCOUNT_FORMAT_CHANGED`; a URL outside the allowlist is refused
    /// before any network access.
    pub fn get(
        &self,
        url: &str,
        secret_header: Option<(&HeaderName, &Secret)>,
    ) -> Result<Vec<u8>, ConnectorError> {
        body(self.send(url, secret_header, None, &[])?)
    }

    /// Like `get`, but explicit statuses in `accept` return their body for endpoint-specific classification.
    pub fn get_accepting(
        &self,
        url: &str,
        secret_header: Option<(&HeaderName, &Secret)>,
        accept: &[u16],
    ) -> Result<(u16, Vec<u8>), ConnectorError> {
        let response = self.send(url, secret_header, None, accept)?;
        Ok((response.status().as_u16(), body(response)?))
    }

    /// POST of an `application/x-www-form-urlencoded` body, same rules as `get` (OpenID verification).
    pub fn post_form(&self, url: &str, form: &[(&str, &str)]) -> Result<Vec<u8>, ConnectorError> {
        let mut enc = Url::parse("https://form.invalid/").expect("static URL");
        enc.query_pairs_mut().extend_pairs(form);
        let form = enc.query().unwrap_or("").to_owned();
        body(self.send(url, None, Some(form), &[])?)
    }

    /// Public CDN requests carry no account credentials. Every hop uses the same host throttle
    /// and must still identify an allowed asset of the same game.
    pub fn get_public_image(
        &self,
        start: Url,
        allows: impl Fn(&Url) -> bool,
        before_request: impl Fn() -> Result<(), ConnectorError>,
    ) -> Result<Option<Vec<u8>>, ConnectorError> {
        let mut current = start;
        for _ in 0..=3 {
            if !allows(&current) {
                return Ok(None);
            }
            before_request()?;
            let response = self.send(
                current.as_str(),
                None,
                None,
                &[301, 302, 303, 307, 308, 403, 404],
            )?;
            if !response.status().is_redirection() {
                return if response.status().as_u16() == 200 {
                    body(response).map(Some)
                } else {
                    Ok(None)
                };
            }
            let Some(location) = response
                .headers()
                .get(LOCATION)
                .and_then(|location| location.to_str().ok())
            else {
                return Ok(None);
            };
            let Some(next) = media_redirect(&current, location, &allows) else {
                return Ok(None);
            };
            current = next;
        }
        Ok(None)
    }

    fn send(
        &self,
        url: &str,
        secret_header: Option<(&HeaderName, &Secret)>,
        form: Option<String>,
        accept: &[u16],
    ) -> Result<Response, ConnectorError> {
        let platform = self.platform.as_str();
        let url = Url::parse(url).map_err(|_| ConnectorError::from(CoreErrorCode::Internal))?;
        let host = url.host_str().unwrap_or("").to_owned();
        let path = url.path().to_owned();
        if !self.policy.allows(&url) {
            tracing::warn!(platform, host, path, "account request blocked");
            return Err(CoreErrorCode::Internal.into());
        }
        let delay = self.throttle.reserve(&host, Instant::now());
        if delay > Duration::from_secs(2) {
            return Err(ConnectorError {
                code: CoreErrorCode::AccountRateLimited,
                retry_after_sec: Some(delay.as_secs().saturating_add(1).min(u32::MAX.into()) as u32),
            });
        }
        std::thread::sleep(delay);
        let mut request = match form {
            Some(body) => self
                .client
                .post(url)
                .header(
                    reqwest::header::CONTENT_TYPE,
                    "application/x-www-form-urlencoded",
                )
                .body(body),
            None => self.client.get(url),
        };
        if let Some((name, secret)) = secret_header {
            let mut value = HeaderValue::from_bytes(secret.expose())
                .map_err(|_| ConnectorError::from(CoreErrorCode::Internal))?;
            value.set_sensitive(true);
            request = request.header(name, value);
        }
        let started = Instant::now();
        let result = request.send();
        let ms = started.elapsed().as_millis() as u64;
        let response = match result {
            Ok(r) => r,
            Err(e) => {
                self.throttle
                    .record(&host, Feedback::Failed, Instant::now());
                // Only the kind of error; its Display may contain the URL with query.
                let kind = if e.is_timeout() {
                    "timeout"
                } else if e.is_redirect() {
                    "redirect"
                } else if e.is_connect() {
                    "connect"
                } else {
                    "other"
                };
                tracing::info!(platform, host, path, error = kind, ms, "account request");
                return Err(if e.is_redirect() {
                    CoreErrorCode::AccountFormatChanged
                } else {
                    CoreErrorCode::AccountUnreachable
                }
                .into());
            }
        };
        let status = response.status().as_u16();
        tracing::info!(platform, host, path, status, ms, "account request");
        let retry_after = response
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse::<u32>().ok());
        let (feedback, outcome) = match status {
            200..=299 => (Feedback::Ok, Ok(())),
            s if accept.contains(&s) => (Feedback::Ok, Ok(())),
            401 | 403 => (Feedback::Ok, Err(CoreErrorCode::AuthExpired)),
            429 => (
                Feedback::RateLimited(retry_after.map(|s| Duration::from_secs(s.into()))),
                Err(CoreErrorCode::AccountRateLimited),
            ),
            500..=599 => (Feedback::Failed, Err(CoreErrorCode::AccountUnreachable)),
            _ => (Feedback::Ok, Err(CoreErrorCode::AccountFormatChanged)),
        };
        self.throttle.record(&host, feedback, Instant::now());
        if let Err(code) = outcome {
            return Err(ConnectorError {
                code,
                retry_after_sec: (code == CoreErrorCode::AccountRateLimited)
                    .then_some(retry_after)
                    .flatten(),
            });
        }
        Ok(response)
    }
}

fn media_redirect(current: &Url, location: &str, allows: &impl Fn(&Url) -> bool) -> Option<Url> {
    let next = current.join(location).ok()?;
    (next != *current && allows(&next)).then_some(next)
}

fn body(response: Response) -> Result<Vec<u8>, ConnectorError> {
    let mut body = Vec::new();
    response
        .take(MAX_BODY + 1)
        .read_to_end(&mut body)
        .map_err(|_| ConnectorError::from(CoreErrorCode::AccountUnreachable))?;
    if body.len() as u64 > MAX_BODY {
        return Err(CoreErrorCode::AccountFormatChanged.into());
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_image_redirects_stay_on_the_allowed_asset() {
        let start = Url::parse("https://cdn.example/steam/apps/220/cover.jpg").unwrap();
        let allows = |url: &Url| {
            url.scheme() == "https"
                && matches!(url.host_str(), Some("cdn.example" | "cdn2.example"))
                && url.path().starts_with("/steam/apps/220/")
        };
        let approved = "https://cdn2.example/steam/apps/220/hash/cover.jpg?t=1";
        assert_eq!(
            media_redirect(&start, approved, &allows).unwrap().as_str(),
            approved
        );
        assert!(media_redirect(&start, "replacement.jpg", &allows).is_some());
        for rejected in [
            start.as_str(),
            "http://cdn.example/steam/apps/220/cover.jpg",
            "https://other.example/steam/apps/220/cover.jpg",
            "/steam/apps/221/cover.jpg",
        ] {
            assert!(media_redirect(&start, rejected, &allows).is_none());
        }
    }
}
