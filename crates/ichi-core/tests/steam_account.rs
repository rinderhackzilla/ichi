use ichi_core::accounts::{
    AccountConnector, AccountError, AccountInfo, AccountSnapshot, Accounts, Achievement, AuthKind,
    Metadata, Playtime, SecretHandle, SyncScope,
};
use ichi_core::adapters::steam::parse_local_playtime;
use ichi_core::domain::{
    Classification, CoreErrorCode as Code, InstallState, Platform, ScanListing, ScanSnapshot,
};
use ichi_core::library::{reconcile, reconcile_account};
use ichi_core::secrets::{Secret, SecretError, SecretStore, Vault};
use ichi_core::store::{repo, Store};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

const STEAM: Platform = Platform::Steam;
const NOW: &str = "2026-12-11T12:00:00Z";

fn store() -> Store {
    let store = Store::open_in_memory().unwrap();
    ichi_core::sources::add(store.conn(), STEAM, None, NOW).unwrap();
    store.conn().execute(
        "INSERT INTO account_link (platform, account_enabled, auth_kind, connected_at) VALUES ('steam', 1, 'open_id', ?1)",
        [NOW],
    ).unwrap();
    store
}

fn owned() -> AccountSnapshot {
    AccountSnapshot {
        entitlements: vec![
            ("10".into(), "Steam Title".into()),
            ("20".into(), "Online Only".into()),
        ],
        playtime: vec![Playtime {
            external_id: "10".into(),
            minutes: 0,
            last_played_at: None,
        }],
        achievements: vec![(
            "10".into(),
            Achievement {
                key: "a1".into(),
                name: "First".into(),
                description: None,
                hidden: false,
                unlocked_at: Some(NOW.into()),
                rarity: None,
            },
        )],
        metadata: vec![Metadata {
            external_id: "20".into(),
            schema_version: 1,
            data: r#"{"store":{"description":"Test"}}"#.into(),
        }],
        complete: true,
        detail_after: Some(20),
    }
}

fn local_scan() -> ScanSnapshot {
    let data = br#""UserLocalConfigStore" { "Software" { "Valve" { "Steam" { "apps" {
      "10" { "Playtime" "35" "LastPlayed" "1764000000" "Playtime2wks" "99" }
      "20" { "Playtime" "0" "LastOwner" "unrelated" }
      "30" { "LastPlayed" "1764000000" }
      "bad" { "Playtime" "100" }
    } } } } }"#;
    ScanSnapshot {
        listings: vec![ScanListing {
            external_id: "10".into(),
            title: "Local Title".into(),
            install_path: r"C:\Steam\steamapps\common\Game".into(),
            state: InstallState::Installed,
            classification: Classification::Game,
            platform_last_played_at: None,
        }],
        local_playtime: parse_local_playtime(data, 1_800_000_000),
        ..Default::default()
    }
}

#[test]
fn sync_keeps_ids_and_separates_account_local_and_ichi_playtime() {
    let mut store = store();
    reconcile_account(store.conn_mut(), STEAM, &owned(), NOW).unwrap();
    let before = repo::game_installations(store.conn(), None).unwrap();
    assert_eq!(before.len(), 2);
    for row in &before {
        assert_eq!(row.state, InstallState::NotInstalled);
        assert_eq!(ichi_core::launch::prepare(row), Err(Code::NotInstalled));
    }
    let scan = local_scan();
    assert_eq!(
        scan.local_playtime
            .iter()
            .map(|p| p.minutes)
            .collect::<Vec<_>>(),
        [35, 0]
    );
    reconcile(store.conn_mut(), STEAM, &scan, NOW).unwrap();
    let after = repo::game_installations(store.conn(), None).unwrap();
    assert_eq!(
        before
            .iter()
            .map(|r| r.game_id.as_str())
            .collect::<Vec<_>>(),
        after.iter().map(|r| r.game_id.as_str()).collect::<Vec<_>>()
    );
    let installed = after.iter().find(|r| r.external_id == "10").unwrap();
    assert_eq!(installed.state, InstallState::Installed);
    store.conn().execute(
        "INSERT INTO session (id, game_id, installation_id, started_at, ended_at, last_seen_at, origin, end_reason, pid, process_start_time)
         VALUES ('s', ?1, ?2, '2026-12-11T11:50:00Z', ?3, ?3, 'detected', 'process_exit', 1, '2026-12-11T11:50:00Z')",
        [&installed.game_id, &installed.installation_id, NOW],
    ).unwrap();

    let selected = |store: &Store| {
        repo::library_entries(store.conn())
            .unwrap()
            .into_iter()
            .find(|row| row.game_id == installed.game_id)
            .unwrap()
    };
    assert_eq!(selected(&store).platform_playtime_minutes, Some(0));
    assert_eq!(selected(&store).playtime_seconds, Some(600));
    assert_eq!(repo::library_entries(store.conn()).unwrap().len(), 2);
    store
        .conn()
        .execute("UPDATE account_link SET account_enabled = 0", [])
        .unwrap();
    assert_eq!(selected(&store).platform_playtime_minutes, Some(35));
    assert_eq!(repo::library_entries(store.conn()).unwrap().len(), 1);
    store
        .conn()
        .execute(
            "DELETE FROM platform_playtime WHERE source = 'local_file'",
            [],
        )
        .unwrap();
    assert_eq!(selected(&store).platform_playtime_minutes, None);
    assert_eq!(selected(&store).playtime_seconds, Some(600));
}

#[test]
fn partial_snapshot_and_failed_transaction_keep_existing_entitlements_and_playtime() {
    let mut store = store();
    reconcile_account(store.conn_mut(), STEAM, &owned(), NOW).unwrap();
    let partial = AccountSnapshot {
        entitlements: vec![("10".into(), "Partial".into())],
        ..Default::default()
    };
    reconcile_account(store.conn_mut(), STEAM, &partial, NOW).unwrap();
    assert_eq!(repo::library_entries(store.conn()).unwrap().len(), 2);
    assert!(repo::library_entries(store.conn())
        .unwrap()
        .iter()
        .any(|entry| entry.platform_playtime_minutes == Some(0)));
    let broken = AccountSnapshot {
        complete: true,
        entitlements: vec![("30".into(), "New Game".into())],
        metadata: vec![Metadata {
            external_id: "30".into(),
            schema_version: 1,
            data: "invalid json".into(),
        }],
        ..Default::default()
    };
    assert!(reconcile_account(store.conn_mut(), STEAM, &broken, NOW).is_err());
    assert_eq!(repo::library_entries(store.conn()).unwrap().len(), 2);
    reconcile_account(
        store.conn_mut(),
        STEAM,
        &AccountSnapshot {
            complete: true,
            ..Default::default()
        },
        NOW,
    )
    .unwrap();
    assert!(repo::library_entries(store.conn()).unwrap().is_empty());
    assert_eq!(
        repo::game_ids_for_platform(store.conn(), STEAM)
            .unwrap()
            .len(),
        2
    );
}

struct EmptyVault;
impl Vault for EmptyVault {
    fn get(&self, _: &str) -> Result<Option<Secret>, SecretError> {
        Ok(None)
    }
    fn set(&self, _: &str, _: &Secret) -> Result<(), SecretError> {
        unreachable!()
    }
    fn delete(&self, _: &str) -> Result<(), SecretError> {
        unreachable!()
    }
}

struct Worker {
    entered: mpsc::Sender<()>,
    release: Mutex<mpsc::Receiver<()>>,
}

impl AccountConnector for Worker {
    fn platform(&self) -> Platform {
        STEAM
    }
    fn auth_kind(&self) -> AuthKind {
        AuthKind::OpenId
    }
    fn verify(&self, _: &SecretHandle) -> Result<AccountInfo, AccountError> {
        unreachable!()
    }
    fn sync(&self, secret: &SecretHandle, _: SyncScope) -> Result<AccountSnapshot, AccountError> {
        self.entered.send(()).unwrap();
        self.release
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(5))
            .unwrap();
        secret.check_running()?;
        Ok(owned())
    }
}

#[test]
fn cancelling_sync_discards_result_before_sqlite_commit() {
    let tmp = tempfile::tempdir().unwrap();
    let (entered, wait) = mpsc::channel();
    let (release, proceed) = mpsc::channel();
    let service = Accounts::new(
        SecretStore::with_vault(Box::new(EmptyVault), tmp.path().join("secrets")),
        tmp.path().join("auth"),
    )
    .with_connectors(vec![Arc::new(Worker {
        entered,
        release: Mutex::new(proceed),
    })]);
    let store = Arc::new(Mutex::new(store()));
    std::thread::scope(|scope| {
        let task = scope.spawn(|| service.sync_and_store(&store, STEAM, |_, _| {}, || {}));
        wait.recv_timeout(Duration::from_secs(5)).unwrap();
        service.cancel_sync(STEAM).unwrap();
        assert_eq!(task.join().unwrap(), Err(Code::AuthCancelled.into()));
        release.send(()).unwrap();
    });
    let store = store.lock().unwrap();
    assert!(repo::library_entries(store.conn()).unwrap().is_empty());
    assert!(service
        .status(&store, STEAM)
        .unwrap()
        .last_sync_at
        .is_none());
}

#[test]
fn removing_the_source_blocks_further_requests_and_discards_the_snapshot() {
    let tmp = tempfile::tempdir().unwrap();
    let (entered, wait) = mpsc::channel();
    let (release, proceed) = mpsc::channel();
    let service = Accounts::new(
        SecretStore::with_vault(Box::new(EmptyVault), tmp.path().join("secrets")),
        tmp.path().join("auth"),
    )
    .with_connectors(vec![Arc::new(Worker {
        entered,
        release: Mutex::new(proceed),
    })]);
    let store = Arc::new(Mutex::new(store()));
    std::thread::scope(|scope| {
        let task = scope.spawn(|| service.sync_and_store(&store, STEAM, |_, _| {}, || {}));
        wait.recv_timeout(Duration::from_secs(5)).unwrap();
        ichi_core::sources::remove(store.lock().unwrap().conn(), STEAM, NOW).unwrap();
        release.send(()).unwrap();
        assert_eq!(task.join().unwrap(), Err(Code::SourceNotConfigured.into()));
    });
    let store = store.lock().unwrap();
    assert!(repo::game_ids_for_platform(store.conn(), STEAM)
        .unwrap()
        .is_empty());
}
