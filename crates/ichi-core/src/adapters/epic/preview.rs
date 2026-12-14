use super::{launch_executable, valid_id, valid_install_path};
use crate::domain::{
    AdapterError, Classification, CoreErrorCode, InstallState, ScanListing, ScanSnapshot,
};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

const LEDGER: &str = "installations.jsonl";
const MAX_BYTES: u64 = 16 * 1024 * 1024;
const UNREADABLE: AdapterError = AdapterError {
    code: CoreErrorCode::AdapterUnavailable,
};

pub(super) fn ledger_exists(root: &Path) -> bool {
    std::fs::symlink_metadata(root.join(LEDGER)).is_ok_and(|metadata| metadata.is_file())
}

#[cfg(windows)]
pub(super) fn installed_root() -> Option<PathBuf> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    let key = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Epic Games\EpicGamesLauncher")
        .ok()?;
    let root = PathBuf::from(key.get_value::<String, _>("AppDataPath").ok()?);
    (valid_install_path(&root.to_string_lossy()) && ledger_exists(&root)).then_some(root)
}

#[cfg(not(windows))]
pub(super) fn installed_root() -> Option<PathBuf> {
    None
}

pub(super) fn scan(root: &Path) -> Result<ScanSnapshot, AdapterError> {
    let mut body = String::new();
    std::fs::File::open(root.join(LEDGER))
        .map_err(|_| UNREADABLE)?
        .take(MAX_BYTES + 1)
        .read_to_string(&mut body)
        .map_err(|_| UNREADABLE)?;
    if body.len() as u64 > MAX_BYTES {
        return Err(UNREADABLE);
    }
    parse(&body)
}

#[derive(Deserialize)]
struct Header {
    version: u32,
    entries: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record<'a> {
    installation_id: &'a str,
    complete: bool,
    platform: &'a str,
    namespace: &'a str,
    item_id: &'a str,
    artifact_id: &'a str,
    dir: Option<String>,
    launch_executable: Option<String>,
}

fn parse(body: &str) -> Result<ScanSnapshot, AdapterError> {
    let mut lines = body
        .trim_start_matches('\u{feff}')
        .lines()
        .filter(|line| !line.trim().is_empty());
    let header: Header =
        serde_json::from_str(lines.next().ok_or(UNREADABLE)?).map_err(|_| UNREADABLE)?;
    if header.version != 1 {
        return Err(UNREADABLE);
    }
    let mut latest = BTreeMap::new();
    let mut count = 0;
    for line in lines {
        let record: Record<'_> = serde_json::from_str(line).map_err(|_| UNREADABLE)?;
        if !valid_id(record.installation_id) {
            return Err(UNREADABLE);
        }
        latest.insert(record.installation_id, record);
        count += 1;
    }
    if count < header.entries {
        return Err(UNREADABLE);
    }
    let mut snapshot = ScanSnapshot::default();
    for record in latest
        .into_values()
        .filter(|record| record.platform == "Windows")
    {
        let Record {
            namespace,
            item_id,
            artifact_id,
            complete,
            dir,
            launch_executable: executable,
            ..
        } = record;
        if ![namespace, item_id, artifact_id].into_iter().all(valid_id) {
            return Err(UNREADABLE);
        }
        let id = format!("{namespace}:{item_id}:{artifact_id}");
        if !complete {
            snapshot.unreadable_ids.push(id);
            continue;
        }
        let Some(dir) = dir.filter(|dir| valid_install_path(dir)) else {
            snapshot.unreadable_ids.push(id);
            continue;
        };
        let root = PathBuf::from(dir);
        let title = root
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let state = if root.is_dir() {
            InstallState::Installed
        } else {
            InstallState::Missing
        };
        let listing = ScanListing {
            external_id: id.clone(),
            title,
            install_path: root,
            state,
            classification: Classification::Game,
            platform_last_played_at: None,
        };
        if snapshot.listings.iter().any(|old| old.external_id == id) {
            return Err(UNREADABLE);
        }
        if let Some(exe) = executable
            .as_deref()
            .and_then(|exe| launch_executable(&listing.install_path, exe))
        {
            snapshot.launch_executables.insert(id.clone(), exe);
        }
        snapshot.fallback_titles.insert(id);
        snapshot.listings.push(listing);
    }
    Ok(snapshot)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn ledger_keeps_latest_install_record_and_refuses_truncation() {
        let header = r#"{"version":1,"entries":2}"#;
        let pending = r#"{"installationId":"id","complete":false,"platform":"Windows","namespace":"ns","itemId":"cat","artifactId":"app","dir":"C:\\Games\\Sample"}"#;
        let complete = pending.replace("false", "true");
        let body = format!("{header}\n{pending}\n{complete}\n");
        let scan = parse(&body).unwrap();
        assert_eq!(scan.listings[0].external_id, "ns:cat:app");
        assert!(scan.fallback_titles.contains("ns:cat:app"));
        assert!(parse(&format!("{header}\n{complete}")).is_err());
        let reverted = format!("{header}\n{complete}\n{pending}");
        assert!(parse(&reverted).unwrap().listings.is_empty());
    }
}
