//! GOG WebSession connector (ADR-0015, ADR-0013 #23, spike S5). Read-only: the signed-in web library from
//! `embed.gog.com/account/getFilteredProducts`, page by page. `user/data/games` (`owned`) is not a library source,
//! because it also lists non-game IDs (S5). No account ID, e-mail or profile name is read or stored.
use crate::account_http::Http;
use crate::accounts::{
    AccountConnector, AccountError, AccountInfo, AccountSnapshot, AuthKind, SecretHandle,
    SyncScope, WebLogin,
};
use crate::domain::{CoreErrorCode as Code, Platform};
use crate::secrets::{Secret, SecretKind};
use reqwest::{header::COOKIE, Url};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::time::Duration;

const PRODUCTS: &str = "https://embed.gog.com/account/getFilteredProducts";
const PRODUCTS_PATH: &str = "/account/getFilteredProducts";
/// S5: the login dialog on `embed.gog.com` fails with `redirect_uri_mismatch`; it has to start on `www.gog.com`.
/// [A] The completion page `/on_login_success` (optionally with a locale prefix) is GOG's web login return page;
/// S5 did not record it, the first real sign-in confirms it.
const LOGIN: WebLogin = WebLogin {
    start_url: "https://www.gog.com/##openlogin",
    completion_url: "https://www.gog.com/on_login_success",
    allowed_hosts: &["www.gog.com", "login.gog.com", "embed.gog.com", "gog.com"],
    challenge_domain: None,
    cookie_origins: &[PRODUCTS],
    cookie_domains: &["gog.com"],
};
/// S5: 100 products per page; 100 pages are 10,000 games.
const MAX_PAGES: u32 = 100;

#[derive(Default)]
pub struct GogConnector {
    http: OnceLock<Result<Http, AccountError>>,
}

impl GogConnector {
    fn page(&self, cookies: &Secret, page: u32) -> Result<ProductPage, AccountError> {
        let http = self
            .http
            .get_or_init(|| Http::new(Platform::Gog, &["embed.gog.com"], Duration::from_secs(1)))
            .as_ref()
            .map_err(|error| *error)?;
        let mut url = Url::parse(PRODUCTS).expect("static GOG endpoint");
        url.query_pairs_mut()
            .append_pair("mediaType", "1")
            .append_pair("page", &page.to_string());
        // Redirects are never followed (account_http); a signed-out session is answered with one (S5).
        let (status, body) = http.get_accepting(
            url.as_str(),
            Some((&COOKIE, cookies)),
            &[301, 302, 303, 307, 308],
        )?;
        if (300..400).contains(&status) {
            return Err(Code::AuthExpired.into());
        }
        parse_products(&body)
    }
}

impl AccountConnector for GogConnector {
    fn platform(&self) -> Platform {
        Platform::Gog
    }

    fn auth_kind(&self) -> AuthKind {
        AuthKind::WebSession
    }

    fn web_login(&self) -> Option<WebLogin> {
        Some(LOGIN)
    }

    /// The first library page proves the session. No label: the profile name is not imported.
    fn verify(&self, secrets: &SecretHandle) -> Result<AccountInfo, AccountError> {
        let secret = secrets.get(SecretKind::Cookies)?;
        self.page(&cookie_header(&secret)?, 1)?;
        Ok(AccountInfo::default())
    }

    fn sync(
        &self,
        secrets: &SecretHandle,
        _scope: SyncScope,
    ) -> Result<AccountSnapshot, AccountError> {
        let secret = secrets.get(SecretKind::Cookies)?;
        let cookie = cookie_header(&secret)?;
        read_library(
            |page| self.page(&cookie, page),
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

/// Only cookies the login window captured for the products endpoint, scoped to `embed.gog.com` or `.gog.com` and
/// a matching path; nothing else of the session leaves the credential store.
fn cookie_header(secret: &Secret) -> Result<Secret, AccountError> {
    let mut scoped = Vec::new();
    for line in secret.expose().split(|b| *b == b'\n') {
        let Ok(cookie) = serde_json::from_slice::<SessionCookie<'_>>(line) else {
            continue;
        };
        let cookie_path = cookie.path.unwrap_or("/");
        if cookie.origin == PRODUCTS
            && matches!(cookie.domain, "embed.gog.com" | "gog.com")
            && (cookie_path == PRODUCTS_PATH
                || PRODUCTS_PATH.strip_prefix(cookie_path).is_some_and(|tail| {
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

#[derive(Debug, Default, PartialEq, Eq)]
struct ProductPage {
    /// (GOG product id = local `gameID`, title)
    games: Vec<(String, String)>,
    total_pages: u32,
}

/// One `getFilteredProducts` page. An HTML body (the sign-in page, S5) is `AUTH_EXPIRED`, never an empty library;
/// any other unexpected shape is `ACCOUNT_FORMAT_CHANGED`.
fn parse_products(body: &[u8]) -> Result<ProductPage, AccountError> {
    let value: Value = serde_json::from_slice(body).map_err(|_| {
        if body.iter().copied().find(|b| !b.is_ascii_whitespace()) == Some(b'<') {
            Code::AuthExpired
        } else {
            Code::AccountFormatChanged
        }
    })?;
    let products = value
        .get("products")
        .and_then(Value::as_array)
        .ok_or(Code::AccountFormatChanged)?;
    let total_pages = value
        .get("totalPages")
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or(Code::AccountFormatChanged)?;
    let mut page = ProductPage {
        total_pages,
        ..Default::default()
    };
    for product in products {
        let id = product
            .get("id")
            .and_then(Value::as_u64)
            .ok_or(Code::AccountFormatChanged)?
            .to_string();
        if !crate::adapters::gog::valid_id(&id) {
            return Err(Code::AccountFormatChanged.into());
        }
        // `mediaType=1` lists games; anything else is skipped, not guessed.
        if product.get("isGame").and_then(Value::as_bool) == Some(false) {
            continue;
        }
        let title = product
            .get("title")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .unwrap_or(&id)
            .to_owned();
        page.games.push((id, title));
    }
    Ok(page)
}

/// All pages, or an error: never a partial snapshot.
fn read_library(
    mut fetch: impl FnMut(u32) -> Result<ProductPage, AccountError>,
    check: impl Fn() -> Result<(), AccountError>,
    progress: impl Fn(u32, u32),
) -> Result<AccountSnapshot, AccountError> {
    let mut games = BTreeMap::new();
    let mut total = None;
    let mut page = 1;
    loop {
        check()?;
        let result = fetch(page)?;
        check()?;
        let pages = *total.get_or_insert(result.total_pages);
        if result.total_pages != pages || pages > MAX_PAGES {
            return Err(Code::AccountFormatChanged.into());
        }
        games.extend(result.games);
        progress(page, pages.max(page));
        if page >= pages {
            break;
        }
        page += 1;
    }
    Ok(AccountSnapshot {
        // An empty list alone does not establish that all previously owned games are gone (as for Epic).
        complete: !games.is_empty(),
        entitlements: games.into_iter().collect(),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// The S5 fixture (`tests/fixtures/gog/web.json`): real shape, synthetic IDs apart from the test game.
    fn s5_products() -> Vec<u8> {
        let web: Value =
            serde_json::from_str(include_str!("../tests/fixtures/gog/web.json")).unwrap();
        serde_json::to_vec(&web["getFilteredProducts"]).unwrap()
    }

    #[test]
    fn s5_page_becomes_entitlements_keyed_by_the_local_game_id() {
        let snapshot =
            read_library(|_| parse_products(&s5_products()), || Ok(()), |_, _| {}).unwrap();
        assert!(snapshot.complete);
        assert_eq!(
            snapshot.entitlements,
            [
                ("1000000001".to_owned(), "Synthetic Game A".to_owned()),
                ("1000000002".to_owned(), "Synthetic Game B".to_owned()),
                ("1377413834".to_owned(), "Spells & Secrets".to_owned()),
            ],
            "hidden games stay owned; the ID equals the registry gameID (S5)"
        );
        assert!(snapshot.playtime.is_empty() && snapshot.metadata.is_empty());
    }

    #[test]
    fn reads_every_page_once_and_reports_progress() {
        let progress = RefCell::new(Vec::new());
        let requested = RefCell::new(Vec::new());
        let snapshot = read_library(
            |page| {
                requested.borrow_mut().push(page);
                parse_products(
                    format!(r#"{{"page":{page},"totalPages":3,"products":[{{"id":{page},"title":"G{page}","isGame":true}}]}}"#)
                        .as_bytes(),
                )
            },
            || Ok(()),
            |done, total| progress.borrow_mut().push((done, total)),
        )
        .unwrap();
        assert_eq!(*requested.borrow(), [1, 2, 3]);
        assert_eq!(*progress.borrow(), [(1, 3), (2, 3), (3, 3)]);
        assert_eq!(snapshot.entitlements.len(), 3);
    }

    #[test]
    fn signed_out_or_changed_answers_never_count_as_a_library() {
        for (body, expected) in [
            (
                b"<!DOCTYPE html><html>GOG.COM</html>".as_slice(),
                Code::AuthExpired,
            ),
            (b"  <html>##openlogin</html>".as_slice(), Code::AuthExpired),
            (
                br#"{"owned":[1377413834]}"#.as_slice(),
                Code::AccountFormatChanged,
            ),
            (
                br#"{"products":[],"totalPages":"1"}"#.as_slice(),
                Code::AccountFormatChanged,
            ),
            (
                br#"{"products":[{"title":"No id"}],"totalPages":1}"#.as_slice(),
                Code::AccountFormatChanged,
            ),
            (
                br#"{"products":[{"id":-1}],"totalPages":1}"#.as_slice(),
                Code::AccountFormatChanged,
            ),
            (b"not json".as_slice(), Code::AccountFormatChanged),
        ] {
            assert_eq!(parse_products(body).unwrap_err().code, expected, "{body:?}");
        }
        // A page count that changes mid-sync or is implausibly large aborts without a partial snapshot.
        let changing = read_library(
            |page| {
                parse_products(
                    format!(
                        r#"{{"totalPages":{},"products":[{{"id":{page}}}]}}"#,
                        page + 1
                    )
                    .as_bytes(),
                )
            },
            || Ok(()),
            |_, _| {},
        );
        assert_eq!(
            changing.err().map(|e| e.code),
            Some(Code::AccountFormatChanged)
        );
        let huge = read_library(
            |_| parse_products(br#"{"totalPages":101,"products":[{"id":1}]}"#),
            || Ok(()),
            |_, _| {},
        );
        assert_eq!(huge.err().map(|e| e.code), Some(Code::AccountFormatChanged));
    }

    #[test]
    fn empty_library_is_not_complete_and_non_games_are_skipped() {
        let empty = read_library(
            |_| parse_products(br#"{"totalPages":0,"totalProducts":0,"products":[]}"#),
            || Ok(()),
            |_, _| {},
        )
        .unwrap();
        assert!(!empty.complete && empty.entitlements.is_empty());
        let page = parse_products(
            br#"{"totalPages":1,"products":[{"id":5,"title":"Film","isGame":false},{"id":6,"title":" "}]}"#,
        )
        .unwrap();
        assert_eq!(page.games, [("6".to_owned(), "6".to_owned())]);
    }

    #[test]
    fn only_product_endpoint_cookies_reach_the_header() {
        let line = |origin: &str, domain: &str, path: &str, name: &str| {
            format!(
                r#"{{"origin":"{origin}","domain":"{domain}","path":"{path}","name":"{name}","value":"v-{name}"}}"#
            )
        };
        let secret = Secret::new(
            [
                line(PRODUCTS, "gog.com", "/", "gog-al"),
                line(PRODUCTS, "embed.gog.com", "/account", "scoped"),
                line(PRODUCTS, "evil.example", "/", "foreign"),
                line("https://www.gog.com/", "gog.com", "/", "other-origin"),
                line(PRODUCTS, "gog.com", "/accounting", "wrong-path"),
            ]
            .join("\n")
            .into_bytes(),
        );
        let header = cookie_header(&secret).unwrap();
        assert_eq!(header.expose(), b"scoped=v-scoped; gog-al=v-gog-al");
        assert_eq!(
            cookie_header(&Secret::new(Vec::new())).unwrap_err().code,
            Code::AuthExpired
        );
    }

    #[test]
    fn login_starts_on_www_and_reads_cookies_only_for_the_products_endpoint() {
        let start = Url::parse(LOGIN.start_url).unwrap();
        assert_eq!(
            start.host_str(),
            Some("www.gog.com"),
            "S5: embed login fails"
        );
        assert_eq!(LOGIN.cookie_origins, [PRODUCTS]);
        assert!(!LOGIN
            .allowed_hosts
            .iter()
            .any(|h| h.contains("gog-statics")));
    }

    /// #23 (S5): a GOG product ID equals the registry `gameID`, so the account library joins the installed game
    /// instead of duplicating it; account-only games appear as not installed while the account is on. Switching the
    /// account off hides them again and keeps the local game (independent parts).
    #[test]
    fn account_library_joins_local_gog_games_by_game_id() {
        use crate::adapters::gog::{scan_games, RegistryGame, CLIENT_EXE};
        use crate::domain::InstallState;
        use crate::store::{account, repo, Store};
        const NOW: &str = "2026-12-14T10:00:00Z";
        let temp = tempfile::tempdir().unwrap();
        let (galaxy, game) = (
            temp.path().join("Galaxy"),
            temp.path().join("Spells & Secrets"),
        );
        std::fs::create_dir_all(&galaxy).unwrap();
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(galaxy.join(CLIENT_EXE), b"MZ").unwrap();
        let mut store = Store::open_in_memory().unwrap();
        crate::sources::add(store.conn(), Platform::Gog, Some(&galaxy), NOW).unwrap();
        let local = scan_games(&[RegistryGame {
            key: "1377413834".into(),
            values: Some(
                [
                    ("gameID", "1377413834".to_owned()),
                    ("gameName", "Spells & Secrets".to_owned()),
                    ("path", game.display().to_string()),
                ]
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v))
                .collect(),
            ),
        }]);
        let local_id = crate::library::reconcile(store.conn_mut(), Platform::Gog, &local, NOW)
            .unwrap()[0]
            .clone();
        account::connect(store.conn(), Platform::Gog, AuthKind::WebSession, None, NOW).unwrap();
        account::set_enabled(store.conn(), Platform::Gog, true).unwrap();
        let snapshot =
            read_library(|_| parse_products(&s5_products()), || Ok(()), |_, _| {}).unwrap();
        crate::library::reconcile_account(store.conn_mut(), Platform::Gog, &snapshot, NOW).unwrap();

        let gog = |store: &Store| -> Vec<repo::LibraryEntry> {
            repo::library_entries(store.conn())
                .unwrap()
                .into_iter()
                .filter(|e| e.platform == Platform::Gog)
                .collect()
        };
        let entries = gog(&store);
        assert_eq!(
            entries.len(),
            3,
            "one entry per game, no duplicate of the installed one"
        );
        let installed = entries.iter().find(|e| e.game_id == local_id).unwrap();
        assert_eq!(installed.state, InstallState::Installed);
        assert!(entries
            .iter()
            .filter(|e| e.game_id != local_id)
            .all(|e| e.state == InstallState::NotInstalled));

        account::set_enabled(store.conn(), Platform::Gog, false).unwrap();
        let entries = gog(&store);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].game_id, local_id);
        assert!(crate::sources::is_active(store.conn(), Platform::Gog).unwrap());
    }
}
