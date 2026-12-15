//! Platform-independent Account Foundation (ADR-0015). Connectors own network access;
//! the lifecycle owns persistence and the credential store.
use crate::domain::{now_iso, CoreErrorCode as Code, Platform};
use crate::secrets::{Secret, SecretKind, SecretStore};
use crate::store::{account, Store};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex, MutexGuard, Weak};
use std::time::{Duration, Instant};

pub const PLATFORMS: &[Platform] = &[Platform::Steam, Platform::Epic, Platform::Gog];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthKind {
    ApiKey,
    OpenId,
    OAuthOwnClient,
    WebSession,
}

impl AuthKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ApiKey => "api_key",
            Self::OpenId => "open_id",
            Self::OAuthOwnClient => "oauth_own_client",
            Self::WebSession => "web_session",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "api_key" => Some(Self::ApiKey),
            "open_id" => Some(Self::OpenId),
            "oauth_own_client" => Some(Self::OAuthOwnClient),
            "web_session" => Some(Self::WebSession),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccountError {
    pub code: Code,
    pub retry_after_sec: Option<u32>,
}

impl From<Code> for AccountError {
    fn from(code: Code) -> Self {
        Self {
            code,
            retry_after_sec: None,
        }
    }
}

/// Trusted, connector-owned policy. UI calls never accept URLs or cookie domains.
#[derive(Clone, Copy)]
pub struct WebLogin {
    pub start_url: &'static str,
    pub allowed_hosts: &'static [&'static str],
    /// Optional domain for embedded challenges only, including its subdomains.
    pub challenge_domain: Option<&'static str>,
    pub completion_url: &'static str,
    /// Only the platform's own cookie URLs. An approved SSO or captcha host is navigation-only.
    pub cookie_origins: &'static [&'static str],
    /// Parent cookie domains explicitly approved for these URLs.
    pub cookie_domains: &'static [&'static str],
}

#[derive(Default)]
pub struct AccountInfo {
    pub label: Option<String>,
}

#[derive(Clone, Copy, Default)]
pub struct SyncScope {
    pub achievements_after: Option<i64>,
    pub detail_after: Option<u32>,
}

#[derive(Default)]
pub struct AccountSnapshot {
    pub entitlements: Vec<(String, String)>,
    pub playtime: Vec<Playtime>,
    pub achievements: Vec<(String, Achievement)>,
    pub metadata: Vec<Metadata>,
    pub complete: bool,
    pub detail_after: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Playtime {
    pub external_id: String,
    pub minutes: u32,
    pub last_played_at: Option<String>,
}

pub struct Achievement {
    pub key: String,
    pub name: String,
    pub description: Option<String>,
    pub hidden: bool,
    pub unlocked_at: Option<String>,
    pub rarity: Option<f32>,
}

pub struct Metadata {
    pub external_id: String,
    pub schema_version: u32,
    pub data: String,
}

pub enum LoginRequest {
    WebSession(WebLogin),
    OpenId,
}

type Candidate = (SecretKind, Arc<Secret>);
type Progress = Arc<dyn Fn(u32, u32) + Send + Sync>;
type RequestGate = Arc<dyn Fn() -> Result<(), Code> + Send + Sync>;

#[derive(Default)]
struct SyncPlan {
    scope: Option<SyncScope>,
    progress: Option<Progress>,
    gate: Option<RequestGate>,
}

/// Secrets of one platform, including a candidate before successful verification.
pub struct SecretHandle {
    store: Arc<SecretStore>,
    platform: Platform,
    candidate: Option<Candidate>,
    attempt: Option<Arc<Attempt>>,
    deadline: Option<Instant>,
    progress: Option<Progress>,
    gate: Option<RequestGate>,
}

impl SecretHandle {
    pub fn get(&self, kind: SecretKind) -> Result<Arc<Secret>, AccountError> {
        if let Some((candidate_kind, candidate)) = &self.candidate {
            if kind == *candidate_kind {
                return Ok(candidate.clone());
            }
        }
        self.store
            .get(self.platform, kind)
            .map_err(|_| Code::Internal)?
            .map(Arc::new)
            .ok_or_else(|| Code::AuthRequired.into())
    }
    pub fn check_running(&self) -> Result<(), AccountError> {
        if self.attempt.as_ref().is_some_and(|job| job.cancelled()) {
            return Err(Code::AuthCancelled.into());
        }
        if self
            .deadline
            .is_some_and(|deadline| Instant::now() >= deadline)
        {
            return Err(Code::AccountUnreachable.into());
        }
        if let Some(gate) = &self.gate {
            gate()?;
        }
        Ok(())
    }

    pub fn progress(&self, completed: u32, total: u32) {
        if self.check_running().is_ok() {
            if let Some(progress) = &self.progress {
                progress(completed, total);
            }
        }
    }
}

/// Online state of a friend (ADR-0020), normalized across platforms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Presence {
    InGame,
    Online,
    Away,
    Busy,
    Offline,
}

/// One friend of the connected account (ADR-0020). Read live, never stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Friend {
    pub platform: Platform,
    /// The platform's own ID (Steam: SteamID64).
    pub id: String,
    pub name: String,
    /// An HTTPS avatar on the platform's image CDN, or `None`.
    pub avatar: Option<String>,
    pub presence: Presence,
    /// The game being played, as the platform names it.
    pub game: Option<String>,
    /// The platform's game ID (Steam: app ID), to link a game of the library.
    pub game_id: Option<String>,
    /// ISO-8601 UTC of the last time the friend was online.
    pub last_online_at: Option<String>,
}

pub trait AccountConnector: Send + Sync {
    fn platform(&self) -> Platform;
    fn auth_kind(&self) -> AuthKind;
    fn valid_api_key(&self, _secret: &Secret) -> bool {
        true
    }
    fn web_login(&self) -> Option<WebLogin> {
        None
    }
    fn verify(&self, secrets: &SecretHandle) -> Result<AccountInfo, AccountError>;
    fn sync(
        &self,
        secrets: &SecretHandle,
        scope: SyncScope,
    ) -> Result<AccountSnapshot, AccountError>;
    fn revoke(&self, _secrets: &SecretHandle) -> Result<(), AccountError> {
        Ok(())
    }
    /// ADR-0020: the account's friends with their online state. `None` = this connector cannot read friends
    /// with the access the user granted (no permitted endpoint).
    /// The connector has a permitted friends endpoint (ADR-0020).
    fn has_friends(&self) -> bool {
        false
    }

    fn friends(&self, _secrets: &SecretHandle) -> Result<Option<Vec<Friend>>, AccountError> {
        Ok(None)
    }
    /// The account's wishlist, read live. `Ok(None)`: the platform has no permitted wishlist endpoint.
    fn wishlist(&self, _secrets: &SecretHandle) -> Result<Option<Vec<WishlistEntry>>, AccountError> {
        Ok(None)
    }
}

/// One game on a platform wishlist (2026-12-16, Discover). Names and prices come from the store, not from here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WishlistEntry {
    /// The platform's game ID (Steam: app ID).
    pub app_id: u32,
    /// The user's own order on the platform; 0 is the top.
    pub priority: u32,
    /// ISO-8601 UTC.
    pub added_at: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountState {
    Disconnected,
    Connecting,
    Connected,
    Syncing,
    AuthExpired,
    Error,
}

pub struct AccountStatus {
    pub api_key_configured: bool,
    pub platform: Platform,
    pub enabled: bool,
    pub state: AccountState,
    pub auth: Option<AuthKind>,
    pub label: Option<String>,
    pub last_sync_at: Option<String>,
    pub error: Option<Code>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Connecting,
    Syncing,
    SyncCancelled,
    Cancelled,
    Done,
    Other,
}

pub struct Attempt(Mutex<Phase>);

impl Attempt {
    pub fn cancelled(&self) -> bool {
        matches!(
            *self.0.lock().unwrap_or_else(|p| p.into_inner()),
            Phase::Cancelled | Phase::SyncCancelled
        )
    }
}

pub struct Accounts {
    secrets: Arc<SecretStore>,
    auth_dir: PathBuf,
    connectors: Vec<Arc<dyn AccountConnector>>,
    // A timed-out worker also holds its attempt. It keeps the platform busy until it returns.
    jobs: Mutex<HashMap<Platform, Weak<Attempt>>>,
}

impl Accounts {
    pub fn new(secrets: SecretStore, auth_dir: PathBuf) -> Self {
        Self {
            secrets: Arc::new(secrets),
            auth_dir,
            connectors: Vec::new(),
            jobs: Mutex::default(),
        }
    }

    pub fn with_connectors(mut self, connectors: Vec<Arc<dyn AccountConnector>>) -> Self {
        self.connectors = connectors;
        self
    }

    pub fn profile(&self, platform: Platform) -> PathBuf {
        self.auth_dir.join(platform.as_str())
    }

    fn connector(&self, platform: Platform) -> Option<Arc<dyn AccountConnector>> {
        self.connectors
            .iter()
            .find(|c| c.platform() == platform)
            .cloned()
    }

    fn begin(&self, platform: Platform, phase: Phase) -> Result<Arc<Attempt>, Code> {
        if !PLATFORMS.contains(&platform) {
            return Err(Code::AdapterUnavailable);
        }
        let mut jobs = self.jobs.lock().map_err(|_| Code::Internal)?;
        if jobs.get(&platform).and_then(Weak::upgrade).is_some() {
            return Err(Code::AdapterUnavailable);
        }
        let attempt = Arc::new(Attempt(Mutex::new(phase)));
        jobs.insert(platform, Arc::downgrade(&attempt));
        Ok(attempt)
    }

    fn attempt(&self, platform: Platform) -> Result<Option<Arc<Attempt>>, Code> {
        Ok(self
            .jobs
            .lock()
            .map_err(|_| Code::Internal)?
            .get(&platform)
            .and_then(Weak::upgrade))
    }

    pub fn status(&self, store: &Store, platform: Platform) -> Result<AccountStatus, Code> {
        let phase = self
            .attempt(platform)?
            .map(|job| *job.0.lock().unwrap_or_else(|p| p.into_inner()));
        let link = account::link(store.conn(), platform).map_err(|_| Code::Internal)?;
        let auth = link.as_ref().and_then(|l| l.auth);
        let error = link.as_ref().and_then(|l| l.error);
        let state = match (phase, auth, error) {
            (Some(Phase::Connecting | Phase::Cancelled), _, _) => AccountState::Connecting,
            (Some(Phase::Syncing | Phase::SyncCancelled), Some(_), _) => AccountState::Syncing,
            (_, None, _) => AccountState::Disconnected,
            (_, _, Some(Code::AuthRequired | Code::AuthExpired)) => AccountState::AuthExpired,
            (_, _, Some(_)) => AccountState::Error,
            _ => AccountState::Connected,
        };
        Ok(AccountStatus {
            api_key_configured: platform == Platform::Steam
                && self
                    .secrets
                    .get(platform, SecretKind::ApiKey)
                    .is_ok_and(|key| key.is_some()),
            platform,
            enabled: link.as_ref().is_some_and(|l| l.enabled),
            state,
            auth,
            label: link.as_ref().and_then(|l| l.label.clone()),
            last_sync_at: link.and_then(|l| l.last_sync_at),
            error,
        })
    }

    pub fn list(&self, store: &Store) -> Result<Vec<AccountStatus>, Code> {
        let mut statuses = Vec::new();
        for &platform in PLATFORMS {
            if account::configured(store.conn(), platform).map_err(|_| Code::Internal)? {
                statuses.push(self.status(store, platform)?);
            }
        }
        Ok(statuses)
    }

    pub fn cancel(&self, platform: Platform) -> Result<(), Code> {
        if let Some(job) = self.attempt(platform)? {
            let mut phase = job.0.lock().map_err(|_| Code::Internal)?;
            if *phase == Phase::Connecting {
                *phase = Phase::Cancelled;
            }
        }
        Ok(())
    }

    pub fn cancel_sync(&self, platform: Platform) -> Result<(), Code> {
        if let Some(job) = self.attempt(platform)? {
            let mut phase = job.0.lock().map_err(|_| Code::Internal)?;
            if *phase == Phase::Syncing {
                *phase = Phase::SyncCancelled;
            }
        }
        Ok(())
    }

    pub fn set_api_key(
        &self,
        store: &Mutex<Store>,
        platform: Platform,
        key: Secret,
    ) -> Result<(), Code> {
        let _attempt = self.begin(platform, Phase::Other)?;
        let store = writable(store)?;
        require_source(&store, platform)?;
        let connector = self.connector(platform).ok_or(Code::AdapterUnavailable)?;
        if key.expose().is_empty()
            || key.expose().len() > crate::secrets::CREDENTIAL_MAX_BYTES
            || !connector.valid_api_key(&key)
        {
            return Err(Code::InvalidInput);
        }
        self.secrets
            .set(platform, SecretKind::ApiKey, &key)
            .map_err(|_| Code::Internal)
    }

    pub fn set_enabled(
        &self,
        store: &Mutex<Store>,
        platform: Platform,
        enabled: bool,
    ) -> Result<(), Code> {
        let _attempt = self.begin(platform, Phase::Other)?;
        let store = writable(store)?;
        require_source(&store, platform)?;
        let link = account::link(store.conn(), platform).map_err(|_| Code::Internal)?;
        if enabled && link.as_ref().and_then(|l| l.auth).is_none() {
            return Err(Code::AuthRequired);
        }
        account::set_enabled(store.conn(), platform, enabled).map_err(|_| Code::Internal)
    }

    pub fn connect(
        &self,
        store: &Mutex<Store>,
        platform: Platform,
        login: impl FnOnce(LoginRequest, &Attempt) -> Result<Secret, AccountError>,
        mut notify: impl FnMut(Option<Code>),
    ) -> Result<(), AccountError> {
        let attempt = self.begin(platform, Phase::Connecting)?;
        let connector = self.connector(platform).ok_or(Code::AdapterUnavailable)?;
        {
            let store = writable(store)?;
            require_source(&store, platform)?;
        }
        notify(None);
        let auth = connector.auth_kind();
        let verified: Result<_, AccountError> = (|| {
            let candidate = match auth {
                AuthKind::WebSession => {
                    let policy = connector.web_login().ok_or(Code::Internal)?;
                    Some((
                        SecretKind::Cookies,
                        Arc::new(login(LoginRequest::WebSession(policy), &attempt)?),
                    ))
                }
                AuthKind::OpenId => {
                    // Confirm the API key is present before opening the identity prompt.
                    let key = self.handle(platform, None).get(SecretKind::ApiKey)?;
                    if !connector.valid_api_key(&key) {
                        return Err(Code::InvalidInput.into());
                    }
                    Some((
                        SecretKind::AccountId,
                        Arc::new(login(LoginRequest::OpenId, &attempt)?),
                    ))
                }
                _ => None,
            };
            let handle = self.handle(platform, candidate.clone());
            let info = run(attempt.clone(), Duration::from_secs(60), move || {
                connector.verify(&handle)
            })?;
            Ok((info, candidate))
        })();
        // Same lock order as status readers (store, then attempt). Commit and cancellation are exclusive.
        let result = (|| {
            let store = writable(store)?;
            let mut phase = attempt.0.lock().map_err(|_| Code::Internal)?;
            let cancelled = *phase == Phase::Cancelled;
            *phase = Phase::Done;
            if cancelled {
                return Err(Code::AuthCancelled.into());
            }
            require_source(&store, platform)?;
            let (info, candidate) = match verified {
                Ok(verified) => verified,
                Err(error) => {
                    if !matches!(error.code, Code::AuthCancelled | Code::AuthTimeout) {
                        account::set_error(store.conn(), platform, error.code)
                            .map_err(|_| Code::Internal)?;
                    }
                    return Err(error);
                }
            };
            self.save_connection(&store, platform, auth, info, candidate)
        })();
        notify(result.as_ref().err().map(|e| e.code));
        result
    }

    fn save_connection(
        &self,
        store: &Store,
        platform: Platform,
        auth: AuthKind,
        info: AccountInfo,
        candidate: Option<Candidate>,
    ) -> Result<(), AccountError> {
        let old = if let Some((kind, candidate)) = &candidate {
            let old = self
                .secrets
                .get(platform, *kind)
                .map_err(|_| Code::Internal)?;
            self.secrets
                .set(platform, *kind, candidate)
                .map_err(|_| Code::Internal)?;
            old
        } else {
            None
        };
        if account::connect(
            store.conn(),
            platform,
            auth,
            info.label.as_deref(),
            &now_iso(),
        )
        .is_err()
        {
            if let Some((kind, _)) = candidate {
                let _ = self.secrets.restore(platform, kind, old.as_ref());
            }
            return Err(Code::Internal.into());
        }
        Ok(())
    }

    fn handle(&self, platform: Platform, candidate: Option<Candidate>) -> SecretHandle {
        SecretHandle {
            store: self.secrets.clone(),
            platform,
            candidate,
            attempt: None,
            deadline: None,
            progress: None,
            gate: None,
        }
    }

    pub fn disconnect(
        &self,
        store: &Mutex<Store>,
        platform: Platform,
        remove_synced_data: bool,
    ) -> Result<(), Code> {
        let attempt = self.begin(platform, Phase::Other)?;
        let revoke = {
            let store = writable(store)?;
            let link = account::link(store.conn(), platform).map_err(|_| Code::Internal)?;
            let revoke = account::configured(store.conn(), platform).map_err(|_| Code::Internal)?
                && link.is_some_and(|l| l.enabled && l.auth.is_some());
            // An interrupted cleanup leaves the account disabled so it cannot make requests.
            account::set_enabled(store.conn(), platform, false).map_err(|_| Code::Internal)?;
            revoke
        };
        if revoke {
            if let Some(connector) = self.connector(platform) {
                let handle = self.handle(platform, None);
                let _ = run(attempt.clone(), Duration::from_secs(20), move || {
                    connector.revoke(&handle)
                });
            }
        }
        let secrets_removed = self.secrets.delete_all(platform).is_ok();
        let profile_removed = remove_profile(&self.profile(platform)).is_ok();
        let mut store = writable(store)?;
        if !secrets_removed || !profile_removed {
            account::set_error(store.conn(), platform, Code::Internal)
                .map_err(|_| Code::Internal)?;
            return Err(Code::Internal);
        }
        account::disconnect(store.conn_mut(), platform, &now_iso(), remove_synced_data)
            .map_err(|_| Code::Internal)
    }

    /// State gate shared by manual and future startup sync. Snapshot reconciliation starts with stage 1.
    pub fn require_sync(&self, store: &Store, platform: Platform) -> Result<(), Code> {
        can_sync(store, platform)
    }

    /// Runs a connector without writing its snapshot, for embedders and tests.
    pub fn sync_snapshot(
        &self,
        store: &Mutex<Store>,
        platform: Platform,
        scope: SyncScope,
    ) -> Result<AccountSnapshot, AccountError> {
        self.run_sync(
            store,
            platform,
            SyncPlan {
                scope: Some(scope),
                ..Default::default()
            },
            || {},
            |_, snapshot| Ok(snapshot),
        )
    }

    /// The worker never writes SQLite. Check cancellation and source state again before committing.
    pub fn sync_and_store(
        &self,
        store: &Arc<Mutex<Store>>,
        platform: Platform,
        progress: impl Fn(u32, u32) + Send + Sync + 'static,
        started: impl FnOnce(),
    ) -> Result<Vec<String>, AccountError> {
        let request_store = store.clone();
        let gate = move || {
            let store = request_store.lock().map_err(|_| Code::Internal)?;
            can_sync(&store, platform)
        };
        self.run_sync(
            store,
            platform,
            SyncPlan {
                scope: None,
                progress: Some(Arc::new(progress)),
                gate: Some(Arc::new(gate)),
            },
            started,
            |store, snapshot| {
                crate::library::reconcile_account(store.conn_mut(), platform, &snapshot, &now_iso())
                    .map_err(|_| Code::Internal.into())
            },
        )
    }

    fn run_sync<T>(
        &self,
        store: &Mutex<Store>,
        platform: Platform,
        plan: SyncPlan,
        started: impl FnOnce(),
        apply: impl FnOnce(&mut Store, AccountSnapshot) -> Result<T, AccountError>,
    ) -> Result<T, AccountError> {
        let attempt = self.begin(platform, Phase::Syncing)?;
        let scope = {
            let guard = writable(store)?;
            self.require_sync(&guard, platform)?;
            match plan.scope {
                Some(scope) => scope,
                None => SyncScope {
                    detail_after: account::detail_cursor(guard.conn(), platform)
                        .map_err(|_| Code::Internal)?,
                    ..Default::default()
                },
            }
        };
        let connector = self.connector(platform).ok_or(Code::AdapterUnavailable)?;
        let timeout = Duration::from_secs(5 * 60);
        let mut handle = self.handle(platform, None);
        handle.attempt = Some(attempt.clone());
        handle.deadline = Some(Instant::now() + timeout);
        handle.progress = plan.progress;
        handle.gate = plan.gate;
        started();
        let result = run(attempt.clone(), timeout, move || {
            connector.sync(&handle, scope)
        });
        let mut guard = writable(store)?;
        let mut phase = attempt.0.lock().map_err(|_| Code::Internal)?;
        let cancelled = *phase == Phase::SyncCancelled;
        *phase = Phase::Done;
        if cancelled {
            return Err(Code::AuthCancelled.into());
        }
        self.require_sync(&guard, platform)?;
        let applied = match result {
            Ok(snapshot) => apply(&mut guard, snapshot),
            Err(error) if error.code == Code::AuthTimeout => Err(Code::AccountUnreachable.into()),
            Err(error) => Err(error),
        };
        if let Err(error) = &applied {
            if error.code != Code::AuthCancelled {
                account::set_error(guard.conn(), platform, error.code)
                    .map_err(|_| Code::Internal)?;
            }
        }
        applied
    }

    /// ADR-0020: platforms whose friends can be read now (account connected, enabled, not expired).
    /// Call with the store locked, then `read_friends` without it (network).
    pub fn friend_platforms(&self, store: &Store) -> Vec<Platform> {
        PLATFORMS
            .iter()
            .copied()
            .filter(|&p| self.connector(p).is_some() && can_sync(store, p).is_ok())
            .collect()
    }

    pub fn friends_supported(&self, platform: Platform) -> bool {
        self.connector(platform).is_some_and(|c| c.has_friends())
    }

    /// Reads one platform's friends live. `Ok(None)`: the connector has no permitted friends endpoint.
    pub fn read_friends(&self, platform: Platform) -> Result<Option<Vec<Friend>>, AccountError> {
        let connector = self.connector(platform).ok_or(Code::AdapterUnavailable)?;
        connector.friends(&self.handle(platform, None))
    }

    /// Reads one platform's wishlist live. `Ok(None)`: the connector has no permitted wishlist endpoint.
    pub fn read_wishlist(
        &self,
        platform: Platform,
    ) -> Result<Option<Vec<WishlistEntry>>, AccountError> {
        let connector = self.connector(platform).ok_or(Code::AdapterUnavailable)?;
        connector.wishlist(&self.handle(platform, None))
    }

    pub fn achievements(&self, store: &Store, game_id: &str) -> Result<Vec<Achievement>, Code> {
        account::achievements(store.conn(), game_id).map_err(|_| Code::Internal)
    }
}

fn can_sync(store: &Store, platform: Platform) -> Result<(), Code> {
    if store.read_only_reason().is_some() {
        return Err(Code::AdapterUnavailable);
    }
    require_source(store, platform)?;
    let link = account::link(store.conn(), platform).map_err(|_| Code::Internal)?;
    let link = link
        .filter(|l| l.auth.is_some())
        .ok_or(Code::AuthRequired)?;
    if !link.enabled {
        return Err(Code::IntegrationDisabled);
    }
    if matches!(link.error, Some(Code::AuthRequired | Code::AuthExpired)) {
        return Err(Code::AuthExpired);
    }
    Ok(())
}

fn writable(store: &Mutex<Store>) -> Result<MutexGuard<'_, Store>, Code> {
    let store = store.lock().map_err(|_| Code::Internal)?;
    if store.read_only_reason().is_some() {
        return Err(Code::AdapterUnavailable);
    }
    Ok(store)
}

fn require_source(store: &Store, platform: Platform) -> Result<(), Code> {
    if !account::configured(store.conn(), platform).map_err(|_| Code::Internal)? {
        return Err(Code::SourceNotConfigured);
    }
    Ok(())
}

fn run<T: Send + 'static>(
    attempt: Arc<Attempt>,
    timeout: Duration,
    job: impl FnOnce() -> Result<T, AccountError> + Send + 'static,
) -> Result<T, AccountError> {
    let (tx, rx) = mpsc::sync_channel(1);
    let worker_attempt = attempt.clone();
    std::thread::Builder::new()
        .name("ichi-account".into())
        .spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
            drop(worker_attempt);
            let _ = tx.send(result.unwrap_or(Err(Code::Internal.into())));
        })
        .map_err(|_| Code::Internal)?;
    let deadline = Instant::now() + timeout;
    loop {
        if attempt.cancelled() {
            return Err(Code::AuthCancelled.into());
        }
        let left = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(left.min(Duration::from_millis(50))) {
            Ok(result) => return result,
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(Code::Internal.into()),
            Err(mpsc::RecvTimeoutError::Timeout) if Instant::now() >= deadline => {
                return Err(Code::AuthTimeout.into())
            }
            Err(mpsc::RecvTimeoutError::Timeout) => (),
        }
    }
}

fn remove_profile(path: &Path) -> std::io::Result<()> {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match std::fs::remove_dir_all(path) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) if matches!(e.raw_os_error(), Some(32 | 33)) && Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => return Err(e),
        }
    }
}
