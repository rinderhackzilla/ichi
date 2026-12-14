//! Connector-owned authentication WebView. The main capability grants no access to this window.
use ichi_core::accounts::{AccountError, Attempt, WebLogin};
use ichi_core::domain::{CoreErrorCode as Code, Platform};
use ichi_core::secrets::Secret;
use std::path::PathBuf;
use tauri::AppHandle;
#[cfg(any(windows, test))]
use tauri::Url;

#[cfg(any(windows, test))]
fn label(platform: Platform) -> String {
    format!("auth-{}", platform.as_str())
}

#[cfg(any(windows, test))]
fn allowed(url: &Url, hosts: &[&str]) -> bool {
    safe_https(url) && url.host_str().is_some_and(|host| hosts.contains(&host))
}

#[cfg(any(windows, test))]
fn safe_https(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port_or_known_default() == Some(443)
        && url.username().is_empty()
        && url.password().is_none()
}

#[cfg(any(windows, test))]
fn matches_domain(host: &str, domain: &str) -> bool {
    host == domain || host.strip_suffix(domain).is_some_and(|p| p.ends_with('.'))
}

#[cfg(any(windows, test))]
fn allowed_frame(url: &Url, hosts: &[&str], challenge_domain: Option<&str>) -> bool {
    allowed(url, hosts)
        || (safe_https(url)
            && challenge_domain.is_some_and(|domain| {
                url.host_str()
                    .is_some_and(|host| matches_domain(host, domain))
            }))
}

#[cfg(any(windows, test))]
fn login_complete(platform: Platform, url: &Url, policy: WebLogin, completion: &Url) -> bool {
    if !allowed(url, policy.allowed_hosts) {
        return false;
    }
    if url.origin() == completion.origin()
        && url.path() == completion.path()
        && completion
            .query()
            .is_none_or(|query| url.query() == Some(query))
    {
        return true;
    }
    if platform == Platform::Gog {
        // GOG can prefix its login return page with a locale (`/de/on_login_success`).
        let mut parts = url.path().trim_start_matches('/').split('/');
        let first = parts.next().unwrap_or_default();
        let page = if first.len() == 2 && first.bytes().all(|b| b.is_ascii_alphabetic()) {
            parts.next().unwrap_or_default()
        } else {
            first
        };
        return url.host_str() == Some("www.gog.com")
            && page == "on_login_success"
            && parts.next().is_none();
    }
    if platform != Platform::Epic
        || !matches!(
            url.host_str(),
            Some("www.epicgames.com" | "accounts.epicgames.com")
        )
    {
        return false;
    }
    // Epic can switch the account site host or add a locale on the final redirect.
    let path = url.path().trim_start_matches('/');
    let mut parts = path.split('/');
    let first = parts.next().unwrap_or_default();
    let section = if first.split_once('-').is_some_and(|(lang, region)| {
        lang.len() == 2
            && region.len() == 2
            && lang
                .bytes()
                .chain(region.bytes())
                .all(|b| b.is_ascii_alphabetic())
    }) || (first.len() == 2 && first.bytes().all(|b| b.is_ascii_alphabetic()))
    {
        parts.next().unwrap_or_default()
    } else {
        first
    };
    section == "account"
}

#[cfg(not(windows))]
pub fn sign_in(
    _: &AppHandle,
    _: Platform,
    _: PathBuf,
    _: WebLogin,
    _: &Attempt,
) -> Result<Secret, AccountError> {
    Err(Code::AdapterUnavailable.into())
}

#[cfg(not(windows))]
pub fn open_id(_: &AppHandle, _: PathBuf, _: &Attempt) -> Result<Secret, AccountError> {
    Err(Code::AdapterUnavailable.into())
}

#[cfg(windows)]
pub use windows_auth::{open_id, sign_in};

#[cfg(windows)]
mod windows_auth {
    use super::*;
    use serde::Serialize;
    use std::sync::mpsc::{self, Receiver};
    use std::time::{Duration, Instant};
    use tauri::webview::{NewWindowResponse, PageLoadEvent};
    use tauri::{WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2, ICoreWebView2Controller4, ICoreWebView2PermissionRequestedEventArgs3,
        ICoreWebView2Settings3, ICoreWebView2Settings4, ICoreWebView2_18,
        COREWEBVIEW2_PERMISSION_STATE_DENY,
    };
    use webview2_com::{
        take_pwstr, CallDevToolsProtocolMethodCompletedHandler,
        LaunchingExternalUriSchemeEventHandler, NavigationStartingEventHandler,
        PermissionRequestedEventHandler,
    };
    use windows_core::{w, Interface, PWSTR};
    use zeroize::Zeroizing;

    enum LoginEvent {
        Finished,
        Closed,
    }

    fn builder(
        app: &AppHandle,
        platform: Platform,
        profile: PathBuf,
    ) -> WebviewWindowBuilder<'_, tauri::Wry, AppHandle> {
        let blank = Url::parse("about:blank").expect("static URL");
        WebviewWindowBuilder::new(app, label(platform), WebviewUrl::External(blank))
            .title("ICHI")
            .visible(false)
            .data_directory(profile)
            .devtools(false)
            .on_new_window(|_, _| NewWindowResponse::Deny)
            .on_download(|_, _| false)
    }

    pub fn open_id(
        app: &AppHandle,
        profile: PathBuf,
        attempt: &Attempt,
    ) -> Result<Secret, AccountError> {
        use ichi_core::steam_account::openid::{matches_callback, OpenId, HOSTS};
        let login = OpenId::new();
        let expected = login.callback().clone();
        let (send, receive) = mpsc::sync_channel(1);
        let callback = send.clone();
        let window = builder(app, Platform::Steam, profile)
            .on_navigation(move |url| {
                if matches_callback(&expected, url) {
                    // This is an IPC-free browser callback. Never issue the loopback HTTP request.
                    let _ = callback.try_send(Some(url.clone()));
                    return false;
                }
                allowed(url, HOSTS)
            })
            .build()
            .map_err(|_| Code::Internal)?;
        window.on_window_event(move |event| {
            if matches!(event, WindowEvent::Destroyed) {
                let _ = send.try_send(None);
            }
        });
        let response = (|| {
            protect_window(&window, HOSTS, None, attempt)?;
            window
                .navigate(login.url().clone())
                .map_err(|_| Code::Internal)?;
            window.show().map_err(|_| Code::Internal)?;
            wait(&receive, attempt, Duration::from_secs(5 * 60))?.ok_or(Code::AuthCancelled)
        })();
        let _ = window.destroy();
        if attempt.cancelled() {
            return Err(Code::AuthCancelled.into());
        }
        login.confirm(&response?)
    }

    /// Called off the main thread. The remote URL is only loaded after the native guards acknowledge setup.
    pub fn sign_in(
        app: &AppHandle,
        platform: Platform,
        profile: PathBuf,
        policy: WebLogin,
        attempt: &Attempt,
    ) -> Result<Secret, AccountError> {
        let parse = |value| {
            Url::parse(value)
                .ok()
                .filter(|url| allowed(url, policy.allowed_hosts))
                .ok_or(Code::Internal)
        };
        let start = parse(policy.start_url)?;
        let completion = parse(policy.completion_url)?;
        let origins = policy
            .cookie_origins
            .iter()
            .map(|origin| parse(origin))
            .collect::<Result<Vec<_>, _>>()?;
        if origins.is_empty() || start == completion {
            return Err(Code::Internal.into());
        }
        let (send, receive) = mpsc::channel();
        let finished = send.clone();
        let destination = completion.clone();
        let intercept = send.clone();
        let on_navigation = move |url: &Url| {
            if login_complete(platform, url, policy, &destination) {
                let _ = intercept.send(LoginEvent::Finished);
                return false;
            }
            allowed(url, policy.allowed_hosts)
        };
        let page_destination = completion.clone();
        let window = builder(app, platform, profile)
            .on_navigation(on_navigation)
            .on_page_load(move |_, page| {
                let url = page.url();
                if page.event() == PageLoadEvent::Finished
                    && login_complete(platform, url, policy, &page_destination)
                {
                    let _ = finished.send(LoginEvent::Finished);
                }
            })
            .build()
            .map_err(|_| Code::Internal)?;
        window.on_window_event(move |event| {
            if matches!(event, WindowEvent::Destroyed) {
                let _ = send.send(LoginEvent::Closed);
            }
        });

        let result = (|| {
            protect_window(
                &window,
                policy.allowed_hosts,
                policy.challenge_domain,
                attempt,
            )?;
            window.navigate(start).map_err(|_| Code::Internal)?;
            window.show().map_err(|_| Code::Internal)?;
            let deadline = Instant::now() + Duration::from_secs(10 * 60);
            loop {
                if attempt.cancelled() {
                    return Err(Code::AuthCancelled);
                }
                match receive.recv_timeout(Duration::from_millis(250)) {
                    Ok(LoginEvent::Finished) => break,
                    Ok(LoginEvent::Closed) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                        return Err(Code::AuthCancelled)
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        if Instant::now() >= deadline {
                            return Err(Code::AuthTimeout);
                        }
                        // Web applications can update the URL without a full page-load event.
                        if window
                            .url()
                            .is_ok_and(|url| login_complete(platform, &url, policy, &completion))
                        {
                            break;
                        }
                    }
                }
            }
            cookies(&window, origins, policy.cookie_domains)
        })();
        let destroyed = window.destroy();
        if destroyed.is_err() && result.is_ok() {
            return Err(Code::Internal.into());
        }
        result.map_err(Into::into)
    }

    fn wait<T>(receiver: &Receiver<T>, attempt: &Attempt, timeout: Duration) -> Result<T, Code> {
        let deadline = Instant::now() + timeout;
        loop {
            if attempt.cancelled() {
                return Err(Code::AuthCancelled);
            }
            let left = deadline.saturating_duration_since(Instant::now());
            match receiver.recv_timeout(left.min(Duration::from_millis(50))) {
                Ok(event) => return Ok(event),
                Err(mpsc::RecvTimeoutError::Disconnected) => return Err(Code::AuthCancelled),
                Err(mpsc::RecvTimeoutError::Timeout) if Instant::now() >= deadline => {
                    return Err(Code::AuthTimeout)
                }
                Err(mpsc::RecvTimeoutError::Timeout) => (),
            }
        }
    }

    fn protect_window(
        window: &WebviewWindow,
        hosts: &'static [&'static str],
        challenge_domain: Option<&'static str>,
        attempt: &Attempt,
    ) -> Result<(), Code> {
        let (send, receive) = mpsc::channel();
        window
            .with_webview(move |webview| {
                let done = send.clone();
                // SAFETY: this callback runs on the WebView2 UI thread. COM interfaces and handlers stay there.
                let result = unsafe {
                    let controller = webview.controller();
                    controller
                        .cast::<ICoreWebView2Controller4>()
                        .and_then(|v| v.SetAllowExternalDrop(false))
                        .and_then(|()| controller.CoreWebView2())
                        .and_then(|view| install_guards(&view, hosts, challenge_domain, done))
                };
                if result.is_err() {
                    let _ = send.send(Err(Code::Internal));
                }
            })
            .map_err(|_| Code::Internal)?;
        wait(&receive, attempt, Duration::from_secs(10))?
    }

    // Called on the WebView2 UI thread before the first remote navigation.
    unsafe fn install_guards(
        view: &ICoreWebView2,
        hosts: &'static [&'static str],
        challenge_domain: Option<&'static str>,
        ready: mpsc::Sender<Result<(), Code>>,
    ) -> windows_core::Result<()> {
        let settings = view.Settings()?;
        settings.SetIsWebMessageEnabled(false)?;
        settings.SetAreDefaultContextMenusEnabled(false)?;
        settings
            .cast::<ICoreWebView2Settings3>()?
            .SetAreBrowserAcceleratorKeysEnabled(false)?;
        let autofill = settings.cast::<ICoreWebView2Settings4>()?;
        autofill.SetIsPasswordAutosaveEnabled(false)?;
        autofill.SetIsGeneralAutofillEnabled(false)?;

        let permissions = PermissionRequestedEventHandler::create(Box::new(|_, args| {
            if let Some(args) = args {
                args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?;
                args.cast::<ICoreWebView2PermissionRequestedEventArgs3>()?
                    .SetSavesInProfile(false)?;
            }
            Ok(())
        }));
        let mut token = 0;
        view.add_PermissionRequested(&permissions, &mut token)?;
        let frames = NavigationStartingEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let mut uri = PWSTR::null();
                args.Uri(&mut uri)?;
                if !Url::parse(&take_pwstr(uri))
                    .is_ok_and(|url| allowed_frame(&url, hosts, challenge_domain))
                {
                    args.SetCancel(true)?;
                }
            }
            Ok(())
        }));
        view.add_FrameNavigationStarting(&frames, &mut token)?;
        let external = LaunchingExternalUriSchemeEventHandler::create(Box::new(|_, args| {
            if let Some(args) = args {
                args.SetCancel(true)?;
            }
            Ok(())
        }));
        view.cast::<ICoreWebView2_18>()?
            .add_LaunchingExternalUriScheme(&external, &mut token)?;
        let file_chooser =
            CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |result, _| {
                let _ = ready.send(result.map_err(|_| Code::Internal));
                Ok(())
            }));
        // Intercept HTML file inputs at the browser level without scripts in the page.
        view.CallDevToolsProtocolMethod(
            w!("Page.setInterceptFileChooserDialog"),
            w!("{\"enabled\":true}"),
            &file_chooser,
        )
    }

    #[derive(Serialize)]
    struct SessionCookie<'a> {
        origin: &'a str,
        domain: &'a str,
        path: Option<&'a str>,
        name: &'a str,
        value: &'a str,
    }

    fn cookies(
        window: &WebviewWindow,
        origins: Vec<Url>,
        parent_domains: &[&str],
    ) -> Result<Secret, Code> {
        // NDJSON retains each cookie's scope. The serialized plaintext is wiped on any error.
        let mut bytes = Zeroizing::new(Vec::new());
        for origin in origins {
            let host = origin.host_str().ok_or(Code::Internal)?;
            for cookie in window
                .cookies_for_url(origin.clone())
                .map_err(|_| Code::Internal)?
            {
                let domain = cookie.domain().unwrap_or(host).trim_start_matches('.');
                if host.eq_ignore_ascii_case(domain)
                    || (parent_domains.contains(&domain) && matches_domain(host, domain))
                {
                    let cookie = SessionCookie {
                        origin: origin.as_str(),
                        domain,
                        path: cookie.path(),
                        name: cookie.name(),
                        value: cookie.value(),
                    };
                    serde_json::to_writer(&mut *bytes, &cookie).map_err(|_| Code::Internal)?;
                    bytes.push(b'\n');
                }
            }
        }
        if bytes.is_empty() {
            return Err(Code::AuthRequired);
        }
        Ok(Secret::new(std::mem::take(&mut *bytes)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epic_account_overview_redirect_finishes_login() {
        use ichi_core::accounts::AccountConnector;
        let policy = ichi_core::epic_account::EpicConnector::default()
            .web_login()
            .unwrap();
        let completion = Url::parse(policy.completion_url).unwrap();
        for path in [
            "https://www.epicgames.com/account/personal",
            "https://www.epicgames.com/de/account",
            "https://accounts.epicgames.com/de-DE/account/overview/",
        ] {
            let url = Url::parse(path).unwrap();
            assert!(
                login_complete(Platform::Epic, &url, policy, &completion),
                "{path}"
            );
        }
        for path in [
            "https://www.epicgames.com/id/login",
            "https://www.epicgames.com/accounting",
            "https://epicgames.com/account/personal",
            "https://epicgames.com.example.org/account/personal",
        ] {
            let url = Url::parse(path).unwrap();
            assert!(
                !login_complete(Platform::Epic, &url, policy, &completion),
                "{path}"
            );
        }
    }

    /// S5/#23: the GOG login finishes on `www.gog.com/on_login_success`, also with a locale or query; the start page,
    /// the embed host and look-alike paths never finish it.
    #[test]
    fn gog_login_success_page_finishes_login() {
        use ichi_core::accounts::AccountConnector;
        let policy = ichi_core::gog_account::GogConnector::default()
            .web_login()
            .unwrap();
        let completion = Url::parse(policy.completion_url).unwrap();
        for (url, done) in [
            ("https://www.gog.com/on_login_success?origin=/", true),
            ("https://www.gog.com/de/on_login_success", true),
            ("https://www.gog.com/##openlogin", false),
            ("https://www.gog.com/de/", false),
            ("https://embed.gog.com/on_login_success", false),
            ("https://www.gog.com/de/on_login_success/x", false),
            ("https://login.gog.com/auth", false),
        ] {
            let url = Url::parse(url).unwrap();
            assert_eq!(
                login_complete(Platform::Gog, &url, policy, &completion),
                done,
                "{url}"
            );
        }
        assert_eq!(label(Platform::Gog), "auth-gog");
    }

    #[test]
    fn navigation_requires_https_and_an_exact_approved_host() {
        let hosts = ["login.example.com"];
        assert!(allowed(
            &Url::parse("https://login.example.com/login").unwrap(),
            &hosts
        ));
        for url in [
            "http://login.example.com/",
            "https://login.example.com.invalid/",
            "https://login.example.com:8443/",
            "https://user@login.example.com/",
            "https://login.example.com@invalid.example/",
            "http://tauri.localhost/",
            "file:///C:/test",
            "about:blank",
        ] {
            assert!(!allowed(&Url::parse(url).unwrap(), &hosts), "{url}");
        }
        assert_eq!(label(Platform::Steam), "auth-steam");
    }

    #[test]
    fn epic_challenges_are_allowed_only_in_https_frames() {
        let hosts = ["www.epicgames.com"];
        let challenge_domain = Some("hcaptcha.com");
        let challenge = Url::parse("https://newassets.hcaptcha.com/frame.html").unwrap();
        assert!(allowed_frame(&challenge, &hosts, challenge_domain));
        assert!(!allowed(&challenge, &hosts));
        assert!(!allowed_frame(&challenge, &hosts, None));
        for bad in [
            "https://evil-hcaptcha.com/",
            "https://hcaptcha.com.example.org/",
            "http://hcaptcha.com/",
            "https://hcaptcha.com:8443/",
        ] {
            assert!(!allowed_frame(
                &Url::parse(bad).unwrap(),
                &hosts,
                challenge_domain
            ));
        }
    }
}
