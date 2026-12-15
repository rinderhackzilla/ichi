use ichi_core::accounts::{
    AccountConnector, AccountError, AccountInfo, AccountSnapshot, AccountState, Accounts, AuthKind,
    SecretHandle, SyncScope,
};
use ichi_core::domain::{CoreErrorCode as Code, Platform};
use ichi_core::secrets::{Secret, SecretError, SecretKind, SecretStore, Vault};
use ichi_core::store::{repo, Store, MIGRATIONS};
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

const STEAM: Platform = Platform::Steam;
const KEY: &str = "synthetic-credential";

#[derive(Clone, Default)]
struct TestVault(Arc<Mutex<HashMap<String, Secret>>>);

impl Vault for TestVault {
    fn get(&self, target: &str) -> Result<Option<Secret>, SecretError> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .get(target)
            .map(|secret| Secret::new(secret.expose().to_vec())))
    }
    fn set(&self, target: &str, secret: &Secret) -> Result<(), SecretError> {
        self.0
            .lock()
            .unwrap()
            .insert(target.to_owned(), Secret::new(secret.expose().to_vec()));
        Ok(())
    }
    fn delete(&self, target: &str) -> Result<(), SecretError> {
        self.0.lock().unwrap().remove(target);
        Ok(())
    }
}

#[derive(Default)]
struct Fake {
    sync: AtomicUsize,
    revoke: AtomicUsize,
    pending: Option<(mpsc::Sender<()>, Mutex<mpsc::Receiver<()>>)>,
}

impl AccountConnector for Fake {
    fn platform(&self) -> Platform {
        STEAM
    }
    fn auth_kind(&self) -> AuthKind {
        AuthKind::ApiKey
    }
    fn verify(&self, secrets: &SecretHandle) -> Result<AccountInfo, AccountError> {
        if let Some((started, wait)) = &self.pending {
            let _ = started.send(());
            wait.lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(10))
                .unwrap();
        }
        if secrets.get(SecretKind::ApiKey)?.expose_str() != Some(KEY) {
            return Err(Code::AuthExpired.into());
        }
        Ok(AccountInfo {
            label: Some("Lokaler Testname".into()),
        })
    }
    fn sync(&self, _: &SecretHandle, _: SyncScope) -> Result<AccountSnapshot, AccountError> {
        self.sync.fetch_add(1, Ordering::SeqCst);
        Err(AccountError {
            code: Code::AccountRateLimited,
            retry_after_sec: Some(60),
        })
    }
    fn revoke(&self, _: &SecretHandle) -> Result<(), AccountError> {
        self.revoke.fetch_add(1, Ordering::SeqCst);
        Err(Code::AccountUnreachable.into())
    }
}

fn accounts(dir: &Path, vault: TestVault, fake: Arc<Fake>) -> Accounts {
    Accounts::new(
        SecretStore::with_vault(Box::new(vault), dir.join("secrets")),
        dir.join("auth"),
    )
    .with_connectors(vec![fake])
}

fn add_steam(store: &Store) {
    ichi_core::sources::add(store.conn(), STEAM, None, "t").unwrap();
}

fn connect(accounts: &Accounts, store: &Mutex<Store>) {
    accounts
        .set_api_key(store, STEAM, Secret::from(KEY))
        .unwrap();
    let mut states = Vec::new();
    accounts
        .connect(
            store,
            STEAM,
            |_, _| unreachable!(),
            |_| {
                states.push(
                    accounts
                        .status(&store.lock().unwrap(), STEAM)
                        .unwrap()
                        .state,
                );
            },
        )
        .unwrap();
    assert_eq!(states, [AccountState::Connecting, AccountState::Connected]);
    assert!(
        !accounts
            .status(&store.lock().unwrap(), STEAM)
            .unwrap()
            .enabled
    );
    accounts.set_enabled(store, STEAM, true).unwrap();
}

fn seed(store: &Store) {
    store.conn().execute_batch(
        "INSERT INTO game (id, display_title, sort_title, added_at) VALUES ('g', 'Game', 'game', 't');
         INSERT INTO edition (id, game_id, name, is_default) VALUES ('e', 'g', '', 1);
         INSERT INTO platform_listing (id, edition_id, platform, external_id, title_raw, first_seen_at, last_seen_at)
             VALUES ('l', 'e', 'steam', '1', 'Game', 't', 't'), ('other', 'e', 'epic', '1', 'Other', 't', 't');
         INSERT INTO installation (id, listing_id, install_path, state, last_verified_at)
             VALUES ('i', 'l', '', 'installed', 't');
         INSERT INTO session (id, game_id, installation_id, started_at, ended_at, last_seen_at, origin, end_reason, pid, process_start_time)
             VALUES ('s', 'g', 'i', '2026-12-10T12:00:00Z', '2026-12-10T12:10:00Z', '2026-12-10T12:10:00Z',
                     'detected', 'process_exit', 1, '2026-12-10T12:00:00Z');
         INSERT INTO account_entitlement VALUES ('l', 'owned', 't', 't'), ('other', 'owned', 't', 't');
         INSERT INTO platform_playtime VALUES ('l', 'account', 0, NULL, 't'), ('l', 'local_file', 16, NULL, 't'),
             ('other', 'account', 30, NULL, 't');
         INSERT INTO achievement (listing_id, key, name, synced_at) VALUES ('l', 'key', 'Achievement', 't'),
             ('other', 'other-key', 'Other', 't');
         INSERT INTO listing_metadata VALUES ('l', 'account', 1, '{}', 't'), ('l', 'local_file', 1, '{}', 't'),
             ('other', 'account', 1, '{}', 't');",
    ).unwrap();
}

#[test]
fn connection_and_disabled_state_survive_reopening_the_database() {
    let tmp = tempfile::tempdir().unwrap();
    let db = tmp.path().join("ichi.db");
    let backup = tmp.path().join("backup");
    let store = Store::open(&db, &backup).unwrap();
    add_steam(&store);
    let store = Mutex::new(store);
    let vault = TestVault::default();
    let fake = Arc::new(Fake::default());
    let service = accounts(tmp.path(), vault.clone(), fake.clone());
    connect(&service, &store);
    seed(&store.lock().unwrap());
    assert_eq!(
        repo::library_entries(store.lock().unwrap().conn()).unwrap()[0].platform_playtime_minutes,
        Some(0)
    );
    service.set_enabled(&store, STEAM, false).unwrap();
    drop((service, store));

    let store = Mutex::new(Store::open(&db, &backup).unwrap());
    let service = accounts(tmp.path(), vault.clone(), fake.clone());
    let status = service.list(&store.lock().unwrap()).unwrap().remove(0);
    assert_eq!(status.state, AccountState::Connected);
    assert_eq!(status.label.as_deref(), Some("Lokaler Testname"));
    assert!(!status.enabled);
    assert!(
        matches!(service.sync_snapshot(&store, STEAM, SyncScope::default()), Err(e) if e.code == Code::IntegrationDisabled)
    );
    service
        .connect(&store, STEAM, |_, _| unreachable!(), |_| {})
        .unwrap();
    assert!(
        !service
            .status(&store.lock().unwrap(), STEAM)
            .unwrap()
            .enabled
    );
    assert_eq!(fake.sync.load(Ordering::SeqCst), 0);
    assert!(vault
        .get(&SecretStore::target(STEAM, SecretKind::ApiKey))
        .unwrap()
        .is_some());
    {
        let store = store.lock().unwrap();
        let game = repo::library_entries(store.conn()).unwrap().remove(0);
        assert_eq!(game.platform_playtime_minutes, Some(16));
        assert_eq!(game.playtime_seconds, Some(600));
        assert!(service.achievements(&store, "g").unwrap().is_empty());
    }
    service.set_enabled(&store, STEAM, true).unwrap();
    assert!(
        matches!(service.sync_snapshot(&store, STEAM, SyncScope::default()), Err(e) if e.retry_after_sec == Some(60))
    );
    let store = store.into_inner().unwrap();
    let status = service.status(&store, STEAM).unwrap();
    assert_eq!(
        (status.state, status.error),
        (AccountState::Error, Some(Code::AccountRateLimited))
    );
    drop(store);
    assert!(!std::fs::read(db)
        .unwrap()
        .windows(KEY.len())
        .any(|bytes| bytes == KEY.as_bytes()));
}

#[test]
fn removing_and_readding_a_source_keeps_its_account_and_library_data_paused() {
    use ichi_core::sources;

    let tmp = tempfile::tempdir().unwrap();
    let store = Store::open_in_memory().unwrap();
    add_steam(&store);
    let store = Mutex::new(store);
    let vault = TestVault::default();
    let fake = Arc::new(Fake::default());
    let service = accounts(tmp.path(), vault.clone(), fake.clone());
    connect(&service, &store);

    {
        let store = store.lock().unwrap();
        seed(&store);
        sources::set_local_enabled(store.conn(), STEAM, false).unwrap();
        assert!(service.status(&store, STEAM).unwrap().enabled);
        sources::remove(store.conn(), STEAM, "removed").unwrap();
        assert!(!service.status(&store, STEAM).unwrap().enabled);
        sources::add_account_source(store.conn(), STEAM, "readded").unwrap();
        let status = service.status(&store, STEAM).unwrap();
        assert_eq!(status.state, AccountState::Connected);
        assert!(!status.enabled);
        assert!(!sources::is_active(store.conn(), STEAM).unwrap());
        for (table, count) in [
            ("game", 1),
            ("account_entitlement", 2),
            ("platform_playtime", 3),
            ("achievement", 2),
            ("session", 1),
        ] {
            assert_eq!(
                store
                    .conn()
                    .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r
                        .get::<_, i64>(0))
                    .unwrap(),
                count
            );
        }
    }
    assert_eq!(fake.sync.load(Ordering::SeqCst), 0);
    assert!(vault
        .get(&SecretStore::target(STEAM, SecretKind::ApiKey))
        .unwrap()
        .is_some());
}

#[test]
fn disconnect_keeps_synced_data_by_default_and_purges_only_the_requested_account() {
    let tmp = tempfile::tempdir().unwrap();
    let store = Store::open_in_memory().unwrap();
    add_steam(&store);
    seed(&store);
    let store = Mutex::new(store);
    let vault = TestVault::default();
    let fake = Arc::new(Fake::default());
    let service = accounts(tmp.path(), vault.clone(), fake.clone());
    connect(&service, &store);
    let profile = service.profile(STEAM);
    std::fs::create_dir_all(&profile).unwrap();
    std::fs::write(profile.join("test-profile-data"), "synthetic").unwrap();
    service.disconnect(&store, STEAM, false).unwrap();
    assert!(!profile.exists());
    assert!(vault
        .get(&SecretStore::target(STEAM, SecretKind::ApiKey))
        .unwrap()
        .is_none());
    assert_eq!(
        fake.revoke.load(Ordering::SeqCst),
        1,
        "failed revoke does not prevent local cleanup"
    );
    {
        let store = store.lock().unwrap();
        let status = service.status(&store, STEAM).unwrap();
        assert_eq!(
            (status.state, status.auth, status.enabled, status.label),
            (AccountState::Disconnected, None, false, None)
        );
        let timestamp: String = store
            .conn()
            .query_row("SELECT disconnected_at FROM account_link", [], |r| r.get(0))
            .unwrap();
        assert!(!timestamp.is_empty());
        let count: i64 = store
            .conn()
            .query_row("SELECT count(*) FROM account_entitlement", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 2);
    }

    service.disconnect(&store, STEAM, true).unwrap();
    let store = store.lock().unwrap();
    for (table, count) in [
        ("account_entitlement", 1),
        ("achievement", 1),
        ("platform_playtime", 2),
        ("listing_metadata", 2),
        ("session", 1),
        ("platform_listing", 2),
        ("game", 1),
    ] {
        let rows: i64 = store
            .conn()
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap();
        assert_eq!(rows, count, "{table}");
    }
    let game = repo::library_entries(store.conn()).unwrap().remove(0);
    assert_eq!(game.playtime_seconds, Some(600));
    assert_eq!(game.platform_playtime_minutes, Some(16));
}

#[test]
fn verification_failure_and_read_only_mode_do_not_create_links_or_delete_credentials() {
    let tmp = tempfile::tempdir().unwrap();
    let store = Store::open_in_memory().unwrap();
    add_steam(&store);
    let store = Mutex::new(store);
    let vault = TestVault::default();
    let service = accounts(tmp.path(), vault.clone(), Arc::new(Fake::default()));
    assert_eq!(
        service.connect(&store, STEAM, |_, _| unreachable!(), |_| {}),
        Err(Code::AuthRequired.into())
    );
    service
        .set_api_key(&store, STEAM, Secret::from("invalid"))
        .unwrap();
    assert_eq!(
        service.connect(&store, STEAM, |_, _| unreachable!(), |_| {}),
        Err(Code::AuthExpired.into())
    );
    let status = service.status(&store.lock().unwrap(), STEAM).unwrap();
    assert_eq!(status.state, AccountState::Disconnected);

    let db = tmp.path().join("ichi.db");
    let backup_file = tmp.path().join("blocked-backup");
    std::fs::write(&backup_file, "file").unwrap();
    drop(Store::open_with(&db, &tmp.path().join("backup"), &MIGRATIONS[..3]).unwrap());
    let readonly = Mutex::new(Store::open(&db, &backup_file).unwrap());
    assert_eq!(
        service.disconnect(&readonly, STEAM, true),
        Err(Code::AdapterUnavailable)
    );
    assert!(vault
        .get(&SecretStore::target(STEAM, SecretKind::ApiKey))
        .unwrap()
        .is_some());
}

#[test]
fn cancellation_discards_late_verification() {
    let tmp = tempfile::tempdir().unwrap();
    let store = Store::open_in_memory().unwrap();
    add_steam(&store);
    let store = Mutex::new(store);
    let (started, wait_started) = mpsc::channel();
    let (release, wait_release) = mpsc::channel();
    let fake = Arc::new(Fake {
        pending: Some((started, Mutex::new(wait_release))),
        ..Default::default()
    });
    let service = accounts(tmp.path(), TestVault::default(), fake);
    service
        .set_api_key(&store, STEAM, Secret::from(KEY))
        .unwrap();
    std::thread::scope(|scope| {
        let connecting =
            scope.spawn(|| service.connect(&store, STEAM, |_, _| unreachable!(), |_| {}));
        wait_started.recv_timeout(Duration::from_secs(5)).unwrap();
        service.cancel(STEAM).unwrap();
        assert_eq!(connecting.join().unwrap(), Err(Code::AuthCancelled.into()));
        assert_eq!(
            service.disconnect(&store, STEAM, false),
            Err(Code::AdapterUnavailable)
        );
        release.send(()).unwrap();
    });
    assert_eq!(
        service.status(&store.lock().unwrap(), STEAM).unwrap().state,
        AccountState::Disconnected
    );
}

#[test]
fn failed_profile_cleanup_leaves_the_link_disabled_and_the_purge_retryable() {
    let tmp = tempfile::tempdir().unwrap();
    let store = Store::open_in_memory().unwrap();
    add_steam(&store);
    seed(&store);
    let store = Mutex::new(store);
    let service = accounts(tmp.path(), TestVault::default(), Arc::new(Fake::default()));
    connect(&service, &store);
    let profile = service.profile(STEAM);
    std::fs::create_dir(profile.parent().unwrap()).unwrap();
    std::fs::write(&profile, "a file cannot be removed as an auth directory").unwrap();
    assert_eq!(service.disconnect(&store, STEAM, true), Err(Code::Internal));
    {
        let store = store.lock().unwrap();
        let status = service.status(&store, STEAM).unwrap();
        assert_eq!(
            (status.state, status.enabled, status.auth),
            (AccountState::Error, false, Some(AuthKind::ApiKey))
        );
        let count: i64 = store
            .conn()
            .query_row("SELECT count(*) FROM account_entitlement", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 2);
    }
    std::fs::remove_file(profile).unwrap();
    service.disconnect(&store, STEAM, true).unwrap();
    let store = store.lock().unwrap();
    assert_eq!(
        service.status(&store, STEAM).unwrap().state,
        AccountState::Disconnected
    );
    let count: i64 = store
        .conn()
        .query_row("SELECT count(*) FROM account_entitlement", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 1);
}

#[cfg(windows)]
#[test]
fn windows_dpapi_blobs_are_encrypted_replaceable_and_platform_bound() {
    let tmp = tempfile::tempdir().unwrap();
    let secrets = SecretStore::with_vault(Box::new(TestVault::default()), tmp.path().to_path_buf());
    let cookie = Secret::from(KEY);
    assert_eq!(format!("{cookie:?}"), "Secret(<redacted>)");
    secrets.set(STEAM, SecretKind::Cookies, &cookie).unwrap();
    let steam_path = tmp.path().join("steam.bin");
    let data = std::fs::read(&steam_path).unwrap();
    assert!(!data.windows(KEY.len()).any(|bytes| bytes == KEY.as_bytes()));
    std::fs::copy(&steam_path, tmp.path().join("epic.bin")).unwrap();
    assert!(secrets.get(Platform::Epic, SecretKind::Cookies).is_err());
    secrets
        .set(STEAM, SecretKind::Cookies, &Secret::from("replacement"))
        .unwrap();
    assert_eq!(
        secrets
            .get(STEAM, SecretKind::Cookies)
            .unwrap()
            .unwrap()
            .expose_str(),
        Some("replacement")
    );
    secrets.delete_all(STEAM).unwrap();
    assert!(!steam_path.exists());
    assert!(tmp.path().join("epic.bin").exists());
}

#[cfg(windows)]
#[test]
fn a_web_session_replaces_credentials_only_after_verification() {
    struct Web;
    impl AccountConnector for Web {
        fn platform(&self) -> Platform {
            STEAM
        }
        fn auth_kind(&self) -> AuthKind {
            AuthKind::WebSession
        }
        fn web_login(&self) -> Option<ichi_core::accounts::WebLogin> {
            Some(ichi_core::accounts::WebLogin {
                start_url: "https://login.example.com/start",
                allowed_hosts: &["login.example.com"],
                challenge_domain: None,
                completion_url: "https://login.example.com/done",
                cookie_origins: &["https://login.example.com/"],
                cookie_domains: &[],
            })
        }
        fn verify(&self, secrets: &SecretHandle) -> Result<AccountInfo, AccountError> {
            if secrets.get(SecretKind::Cookies)?.expose_str() == Some("verified cookie") {
                Ok(AccountInfo::default())
            } else {
                Err(Code::AuthExpired.into())
            }
        }
        fn sync(&self, _: &SecretHandle, _: SyncScope) -> Result<AccountSnapshot, AccountError> {
            unreachable!()
        }
    }

    let tmp = tempfile::tempdir().unwrap();
    let vault = TestVault::default();
    let dir = tmp.path().join("secrets");
    let secrets = SecretStore::with_vault(Box::new(vault.clone()), dir.clone());
    let service =
        Accounts::new(secrets, tmp.path().join("auth")).with_connectors(vec![Arc::new(Web)]);
    let store = Store::open_in_memory().unwrap();
    add_steam(&store);
    let store = Mutex::new(store);
    service
        .connect(
            &store,
            STEAM,
            |_, _| Ok(Secret::from("verified cookie")),
            |_| {},
        )
        .unwrap();
    let blob = dir.join("steam.bin");
    let original = std::fs::read(&blob).unwrap();
    for (candidate, error) in [
        (Ok(Secret::from("invalid replacement")), Code::AuthExpired),
        (Err(Code::AuthTimeout.into()), Code::AuthTimeout),
    ] {
        assert_eq!(
            service.connect(&store, STEAM, |_, _| candidate, |_| {}),
            Err(error.into())
        );
        assert_eq!(std::fs::read(&blob).unwrap(), original);
    }
    let secrets = SecretStore::with_vault(Box::new(vault), dir);
    assert_eq!(
        secrets
            .get(STEAM, SecretKind::Cookies)
            .unwrap()
            .unwrap()
            .expose_str(),
        Some("verified cookie")
    );
}
