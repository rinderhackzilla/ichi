//! Epic WebSession connector (ADR-0015 stage 2, ADR-0013 #25).
//! The order history format and account host were verified in the Epic connector live test.
use crate::account_http::Http;
use crate::accounts::{
    AccountConnector, AccountError, AccountInfo, AccountSnapshot, AuthKind, Metadata, SecretHandle,
    SyncScope, WebLogin,
};
use crate::domain::{CoreErrorCode as Code, Platform};
use crate::secrets::{Secret, SecretKind};
use reqwest::{header::COOKIE, Url};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::OnceLock;
use std::time::Duration;

const ORDER_HISTORY: &str = "https://accounts.epicgames.com/account/v2/payment/ajaxGetOrderHistory";
const LOGIN: WebLogin = WebLogin {
    start_url: "https://www.epicgames.com/id/login?redirectUrl=https%3A%2F%2Fwww.epicgames.com%2Faccount%2Fpersonal",
    completion_url: "https://www.epicgames.com/account/personal",
    allowed_hosts: &["www.epicgames.com", "accounts.epicgames.com", "epicgames.com"],
    // Epic lists hCaptcha for its login service. It is allowed only as an embedded frame.
    challenge_domain: Some("hcaptcha.com"),
    cookie_origins: &[ORDER_HISTORY],
    cookie_domains: &["epicgames.com"],
};
const MAX_PAGES: u32 = 1000;

#[derive(Default)]
pub struct EpicConnector {
    http: OnceLock<Result<Http, AccountError>>,
}

impl EpicConnector {
    fn page(&self, cookies: &Secret, token: Option<&str>) -> Result<OrderPage, AccountError> {
        let http = self
            .http
            .get_or_init(|| {
                Http::new(
                    Platform::Epic,
                    &["accounts.epicgames.com"],
                    Duration::from_secs(1),
                )
            })
            .as_ref()
            .map_err(|error| *error)?;
        let mut url = Url::parse(ORDER_HISTORY).expect("static Epic endpoint");
        url.query_pairs_mut().extend_pairs([
            ("sortDir", "DESC"),
            ("sortBy", "DATE"),
            ("locale", "de-DE"),
        ]);
        if let Some(token) = token {
            url.query_pairs_mut().append_pair("nextPageToken", token);
        }
        let (status, body) = http.get_accepting(
            url.as_str(),
            Some((&COOKIE, cookies)),
            &[301, 302, 303, 307, 308],
        )?;
        if (300..400).contains(&status) {
            return Err(Code::AuthExpired.into());
        }
        parse_order_page(&body)
    }
}

impl AccountConnector for EpicConnector {
    fn platform(&self) -> Platform {
        Platform::Epic
    }

    fn auth_kind(&self) -> AuthKind {
        AuthKind::WebSession
    }

    fn web_login(&self) -> Option<WebLogin> {
        Some(LOGIN)
    }

    fn verify(&self, secrets: &SecretHandle) -> Result<AccountInfo, AccountError> {
        // The signed-in account page determines completion. Its order history verifies the session.
        // The history contains no verified profile label. Payment fields are never imported.
        let secret = secrets.get(SecretKind::Cookies)?;
        self.page(&cookie_header(&secret)?, None)?;
        Ok(AccountInfo::default())
    }

    fn sync(
        &self,
        secrets: &SecretHandle,
        _scope: SyncScope,
    ) -> Result<AccountSnapshot, AccountError> {
        let secret = secrets.get(SecretKind::Cookies)?;
        let cookie = cookie_header(&secret)?;
        read_history(
            |token| self.page(&cookie, token),
            || secrets.check_running(),
            |completed, total| secrets.progress(completed, total),
        )
    }
}

#[derive(Deserialize)]
struct SessionCookie<'a> {
    origin: &'a str,
    domain: &'a str,
    path: Option<&'a str>,
    name: &'a str,
    value: &'a str,
}

fn cookie_header(secret: &Secret) -> Result<Secret, AccountError> {
    let path = "/account/v2/payment/ajaxGetOrderHistory";
    let mut scoped = Vec::new();
    for line in secret.expose().split(|b| *b == b'\n') {
        let Ok(cookie) = serde_json::from_slice::<SessionCookie<'_>>(line) else {
            continue;
        };
        let cookie_path = cookie.path.unwrap_or("/");
        if cookie.origin == ORDER_HISTORY
            && matches!(cookie.domain, "accounts.epicgames.com" | "epicgames.com")
            && (cookie_path == path
                || path.strip_prefix(cookie_path).is_some_and(|tail| {
                    cookie_path.starts_with('/')
                        && (cookie_path.ends_with('/') || tail.starts_with('/'))
                }))
            && !cookie.name.is_empty()
            && cookie
                .name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
            && cookie
                .value
                .bytes()
                .all(|b| matches!(b, 0x21 | 0x23..=0x2b | 0x2d..=0x3a | 0x3c..=0x5b | 0x5d..=0x7e))
        {
            scoped.push((cookie_path.len(), cookie.name, cookie.value));
        }
    }
    scoped.sort_by_key(|(length, _, _)| std::cmp::Reverse(*length));
    if scoped.is_empty() {
        return Err(Code::AuthExpired.into());
    }
    let mut header = Vec::new();
    for (_, name, value) in scoped {
        if !header.is_empty() {
            header.extend_from_slice(b"; ");
        }
        header.extend_from_slice(name.as_bytes());
        header.push(b'=');
        header.extend_from_slice(value.as_bytes());
    }
    Ok(Secret::new(header))
}

#[derive(Default)]
struct OrderPage {
    items: Vec<(String, String, String)>,
    next: Option<String>,
}

fn parse_order_page(body: &[u8]) -> Result<OrderPage, AccountError> {
    let value: Value = serde_json::from_slice(body).map_err(|_| {
        if body.iter().copied().find(|b| !b.is_ascii_whitespace()) == Some(b'<') {
            Code::AuthExpired
        } else {
            Code::AccountFormatChanged
        }
    })?;
    let orders = value
        .get("orders")
        .and_then(Value::as_array)
        .ok_or(Code::AccountFormatChanged)?;
    let next = match value.get("nextPageToken") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if s.is_empty() => None,
        Some(Value::String(s)) if s.len() <= 8192 => Some(s.clone()),
        _ => return Err(Code::AccountFormatChanged.into()),
    };
    let mut page = OrderPage {
        next,
        ..Default::default()
    };
    for order in orders {
        let status = order.get("orderStatus").or_else(|| order.get("status"));
        let status = match status {
            None | Some(Value::Null) => String::new(),
            Some(Value::String(status)) => status.to_ascii_uppercase(),
            _ => return Err(Code::AccountFormatChanged.into()),
        };
        if ["REFUND", "CANCEL", "REVOKE", "CHARGEBACK"]
            .iter()
            .any(|status_part| status.contains(status_part))
        {
            continue;
        }
        let items = order
            .get("items")
            .and_then(Value::as_array)
            .ok_or(Code::AccountFormatChanged)?;
        for item in items {
            if !item.is_object() {
                return Err(Code::AccountFormatChanged.into());
            }
            let field = |key| item.get(key).and_then(Value::as_str).unwrap_or("").trim();
            let namespace = field("namespace");
            if crate::adapters::epic::valid_id(namespace) {
                page.items.push((
                    namespace.to_owned(),
                    field("offerId").to_owned(),
                    field("description").to_owned(),
                ));
            }
        }
    }
    Ok(page)
}

fn read_history(
    mut fetch: impl FnMut(Option<&str>) -> Result<OrderPage, AccountError>,
    check: impl Fn() -> Result<(), AccountError>,
    progress: impl Fn(u32, u32),
) -> Result<AccountSnapshot, AccountError> {
    let mut games = BTreeMap::<String, (String, BTreeSet<String>)>::new();
    let mut tokens = HashSet::new();
    let mut token = None;
    for completed in 1..=MAX_PAGES {
        check()?;
        let page = fetch(token.as_deref())?;
        check()?;
        // Pages are newest first. The oldest title is usually the base game.
        for (namespace, offer, title) in page.items {
            let (name, offers) = games.entry(namespace).or_default();
            if !title.is_empty() {
                *name = title;
            }
            if crate::adapters::epic::valid_id(&offer) {
                offers.insert(offer);
            }
        }
        progress(completed, if page.next.is_none() { completed } else { 0 });
        match page.next {
            Some(next) if tokens.insert(next.clone()) => token = Some(next),
            Some(_) => return Err(Code::AccountFormatChanged.into()),
            None => {
                let mut snapshot = AccountSnapshot {
                    // An empty history alone does not establish that all previously owned games are gone.
                    complete: !games.is_empty(),
                    ..Default::default()
                };
                for (id, (title, offers)) in games {
                    snapshot.metadata.push(Metadata {
                        external_id: id.clone(),
                        schema_version: 1,
                        data: json!({ "offerIds": offers }).to_string(),
                    });
                    snapshot
                        .entitlements
                        .push((id.clone(), if title.is_empty() { id } else { title }));
                }
                return Ok(snapshot);
            }
        }
    }
    Err(Code::AccountFormatChanged.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    const NOW: &str = "2026-12-11T00:00:00Z";
    const FIRST: &[u8] = br#"{"orders":[
        {"items":[{"namespace":"game","offerId":"dlc","description":"An add-on"}]},
        {"orderStatus":"REFUNDED","items":[{"namespace":"refunded","description":"Ignore"}]},
        {"orderStatus":"CANCELED","items":[{"namespace":"cancelled","description":"Ignore"}]}
    ],"nextPageToken":"a+/="}"#;
    const LAST: &[u8] = br#"{"orders":[
        {"items":[{"namespace":"game","offerId":"base","description":"The Game"}]},
        {"items":[{"namespace":"other-game","offerId":"gift","description":"The Game"}]}
    ]}"#;

    #[test]
    fn history_reads_all_pages_and_deduplicates_namespaces_not_titles() {
        let progress = RefCell::new(Vec::new());
        let result = read_history(
            |token| {
                parse_order_page(if let Some(token) = token {
                    assert_eq!(token, "a+/=");
                    LAST
                } else {
                    FIRST
                })
            },
            || Ok(()),
            |completed, total| progress.borrow_mut().push((completed, total)),
        )
        .unwrap();
        assert!(result.complete);
        assert_eq!(
            result.entitlements,
            [
                ("game".into(), "The Game".into()),
                ("other-game".into(), "The Game".into()),
            ]
        );
        assert_eq!(result.metadata[0].data, r#"{"offerIds":["base","dlc"]}"#);
        assert_eq!(*progress.borrow(), [(1, 0), (2, 2)]);
        assert!(result.playtime.is_empty() && result.achievements.is_empty());
    }

    #[test]
    fn rejected_history_never_returns_a_partial_snapshot() {
        for (invalid, expected) in [
            (b"<html>Sign in</html>".as_slice(), Code::AuthExpired),
            (
                br#"{"orders":[],"nextPageToken":123}"#.as_slice(),
                Code::AccountFormatChanged,
            ),
            (br#"{"history":[]}"#.as_slice(), Code::AccountFormatChanged),
            (br#"{"orders":[{}]}"#.as_slice(), Code::AccountFormatChanged),
            (FIRST, Code::AccountFormatChanged),
        ] {
            let result = read_history(
                |token| parse_order_page(if token.is_none() { FIRST } else { invalid }),
                || Ok(()),
                |_, _| {},
            );
            assert_eq!(result.err().unwrap().code, expected);
        }
        let cancelled = Cell::new(false);
        let result = read_history(
            |token| {
                if token.is_some() {
                    cancelled.set(true);
                }
                parse_order_page(if token.is_none() { FIRST } else { LAST })
            },
            || {
                if cancelled.get() {
                    Err(Code::AuthCancelled.into())
                } else {
                    Ok(())
                }
            },
            |_, _| {},
        );
        assert_eq!(result.err().unwrap().code, Code::AuthCancelled);
    }

    #[test]
    fn empty_history_does_not_prove_all_purchases_are_gone() {
        let snap = read_history(
            |_| parse_order_page(br#"{"orders":[],"nextPageToken":null}"#),
            || Ok(()),
            |_, _| {},
        )
        .unwrap();
        assert!(!snap.complete && snap.entitlements.is_empty());
    }

    #[test]
    fn session_cookie_header_is_scoped_to_the_order_endpoint() {
        let record = |origin, domain, path, name, value| {
            json!({
                "origin": origin, "domain": domain, "path": path, "name": name, "value": value,
            })
            .to_string()
        };
        let lines = [
            record(ORDER_HISTORY, "epicgames.com", "/", "session", "sample"),
            record(
                ORDER_HISTORY,
                "accounts.epicgames.com",
                "/account",
                "section",
                "test==",
            ),
            record(
                ORDER_HISTORY,
                "accounts.epicgames.com",
                "/acc",
                "wrong-path",
                "test",
            ),
            record(
                ORDER_HISTORY,
                "epicgames.com.evil.example",
                "/",
                "other-domain",
                "test",
            ),
            record(
                "https://www.epicgames.com/",
                "epicgames.com",
                "/",
                "other-origin",
                "test",
            ),
            record(ORDER_HISTORY, "epicgames.com", "/", "bad=name", "test"),
            record(
                ORDER_HISTORY,
                "epicgames.com",
                "/",
                "bad-value",
                "invalid; test",
            ),
        ];
        let header = cookie_header(&Secret::new(lines.join("\n").into_bytes())).unwrap();
        assert_eq!(header.expose_str(), Some("section=test==; session=sample"));
    }

    #[cfg(windows)]
    #[test]
    fn manifest_and_account_share_identity_in_both_sync_orders() {
        use crate::domain::{InstallState, PlatformAdapter};
        use crate::store::{account, repo, Store};

        for local_first in [true, false] {
            let mut store = Store::open_in_memory().unwrap();
            let temp = tempfile::tempdir().unwrap();
            let manifests = temp.path().join("Manifests");
            let game = temp.path().join("Game");
            std::fs::create_dir(&manifests).unwrap();
            std::fs::create_dir(&game).unwrap();
            std::fs::write(
                manifests.join("game.item"),
                json!({
                    "CatalogNamespace":"game","CatalogItemId":"catalog","AppName":"app",
                    "DisplayName":"Local Game","InstallLocation":game,
                    "LaunchExecutable":"bin/Game.exe",
                })
                .to_string(),
            )
            .unwrap();

            crate::sources::add_account_source(store.conn(), Platform::Epic, NOW).unwrap();
            account::connect(
                store.conn(),
                Platform::Epic,
                AuthKind::WebSession,
                None,
                NOW,
            )
            .unwrap();
            account::set_enabled(store.conn(), Platform::Epic, true).unwrap();
            assert!(!crate::sources::is_active(store.conn(), Platform::Epic).unwrap());
            let adapter = crate::adapters::epic::EpicAdapter::new(Some(manifests));
            let scan = adapter.scan().unwrap();
            let mut first_id = None;
            if local_first {
                crate::sources::set_local_enabled(store.conn(), Platform::Epic, true).unwrap();
                crate::library::reconcile(store.conn_mut(), Platform::Epic, &scan, NOW).unwrap();
                first_id = Some(
                    repo::library_entries(store.conn()).unwrap()[0]
                        .game_id
                        .clone(),
                );
            }
            let snapshot = read_history(|_| parse_order_page(LAST), || Ok(()), |_, _| {}).unwrap();
            crate::library::reconcile_account(store.conn_mut(), Platform::Epic, &snapshot, NOW)
                .unwrap();
            let synced = repo::library_entries(store.conn()).unwrap();
            assert_eq!(synced.len(), 2);
            let key = if local_first {
                "game:catalog:app"
            } else {
                "game"
            };
            let game_id = &repo::catalog_keys(store.conn(), Platform::Epic).unwrap()[key].1;
            let played = synced.iter().find(|row| &row.game_id == game_id).unwrap();
            if let Some(id) = first_id {
                assert_eq!(game_id, &id);
            }
            if !local_first {
                assert_eq!(played.state, InstallState::NotInstalled);
                crate::sources::set_local_enabled(store.conn(), Platform::Epic, true).unwrap();
                crate::library::reconcile(store.conn_mut(), Platform::Epic, &scan, NOW).unwrap();
            }
            let installed = repo::game_installations(store.conn(), Some(&played.game_id)).unwrap();
            assert_eq!(installed.len(), 1);
            assert_eq!(installed[0].external_id, "game:catalog:app");
            assert_eq!(
                installed[0].launch_exe.as_deref(),
                game.join("bin").join("Game.exe").to_str()
            );
            assert_eq!(
                crate::launch::prepare(&installed[0]).unwrap(),
                crate::launch::LaunchSpec::Uri(
                    "com.epicgames.launcher://apps/game%3Acatalog%3Aapp?action=launch&silent=true"
                        .into()
                )
            );
            assert_eq!(repo::library_entries(store.conn()).unwrap().len(), 2);
            crate::library::reconcile_account(store.conn_mut(), Platform::Epic, &snapshot, NOW)
                .unwrap();
            assert_eq!(repo::library_entries(store.conn()).unwrap().len(), 2);
        }
    }

    #[test]
    fn pagination_stops_at_the_page_limit() {
        let requests = Cell::new(0);
        let result = read_history(
            |_| {
                requests.set(requests.get() + 1);
                Ok(OrderPage {
                    next: Some(requests.get().to_string()),
                    ..Default::default()
                })
            },
            || Ok(()),
            |_, _| {},
        );
        assert_eq!(result.err().unwrap().code, Code::AccountFormatChanged);
        assert_eq!(requests.get(), MAX_PAGES);
    }
}
