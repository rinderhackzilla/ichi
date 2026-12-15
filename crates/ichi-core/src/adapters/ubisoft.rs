//! Ubisoft Connect adapter (ADR-0013 #30/#31, ADR-0018): read-only registry, offline, no login.
//!
//! Installed games: `HKLM\SOFTWARE\WOW6432Node\Ubisoft\Launcher\Installs\<launch id>` → `InstallDir`
//! (forward slashes). Titles come from the launcher's own Uninstall entry `Uplay Install <launch id>` →
//! `DisplayName`, otherwise the install folder's name. Games start only through `uplay://launch/<id>/0`.
//!
//! The registry layout and the launch URI follow the MIT-licensed GOG Galaxy plugin
//! FriendsOfGalaxy/galaxy-integration-uplay (Copyright (c) 2019 FriendsOfGalaxy); no code was copied, the
//! notice is kept in `docs/licenses/THIRD_PARTY.md`.
use super::win::{self, RegKeyValues};
use crate::domain::{
    AdapterError, Availability, Classification, CoreErrorCode, InstallState, Platform,
    PlatformAdapter, ScanListing, ScanSnapshot,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The launcher key (32-bit view).
pub const LAUNCHER_KEY: &str = r"SOFTWARE\WOW6432Node\Ubisoft\Launcher";
/// Client executables, newest name first (`UbisoftConnect.exe` since 2020, `upc.exe` before).
pub const CLIENT_EXES: [&str; 2] = ["UbisoftConnect.exe", "upc.exe"];
/// Prefix of the launcher's own Uninstall keys.
pub const UNINSTALL_PREFIX: &str = "Uplay Install ";

pub struct UbisoftAdapter {
    client_dir: Option<PathBuf>,
}

impl UbisoftAdapter {
    pub fn new(client_dir: Option<PathBuf>) -> Self {
        UbisoftAdapter { client_dir }
    }

    /// ADR-0016: the user's folder, otherwise the one from the registry.
    pub fn with_root(root_override: Option<PathBuf>) -> Self {
        Self::new(root_override.or_else(client_dir_from_registry))
    }
}

/// `detect_at(path)`: an Ubisoft Connect folder contains one of the client executables.
pub fn detect_at(path: &Path) -> Result<PathBuf, CoreErrorCode> {
    if path.is_absolute() && CLIENT_EXES.iter().any(|exe| path.join(exe).is_file()) {
        Ok(path.to_path_buf())
    } else {
        Err(CoreErrorCode::SourcePathInvalid)
    }
}

fn client_dir_from_registry() -> Option<PathBuf> {
    let dir = win::machine_value(LAUNCHER_KEY, "InstallDir")?;
    win::normalize_dir(&dir).map(PathBuf::from)
}

impl PlatformAdapter for UbisoftAdapter {
    fn platform(&self) -> Platform {
        Platform::Ubisoft
    }

    fn detect(&self) -> Availability {
        match &self.client_dir {
            Some(dir) => detect_at(dir).map_or(Availability::NotInstalled, Availability::Available),
            None => Availability::NotInstalled,
        }
    }

    fn scan(&self) -> Result<ScanSnapshot, AdapterError> {
        let installs = win::machine_subkeys(&format!(r"{LAUNCHER_KEY}\Installs"), &["InstallDir"]);
        let uninstall = win::uninstall_entries(&["DisplayName"]);
        Ok(scan_games(&installs, &uninstall, &|p| p.is_dir()))
    }
}

/// A Ubisoft launch ID: decimal digits (e.g. `635` for Far Cry 5).
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 10 && id.bytes().all(|b| b.is_ascii_digit())
}

/// The pure scan rules. `installs` are the `Installs\<id>` keys, `uninstall` all Uninstall entries (only
/// `Uplay Install <id>` ones are used for titles), `is_dir` answers whether a folder exists.
pub fn scan_games(
    installs: &[RegKeyValues],
    uninstall: &[RegKeyValues],
    is_dir: &dyn Fn(&Path) -> bool,
) -> ScanSnapshot {
    let titles: BTreeMap<&str, &str> = uninstall
        .iter()
        .filter_map(|e| Some((e.key.strip_prefix(UNINSTALL_PREFIX)?, e.get("DisplayName")?)))
        .collect();
    let mut snap = ScanSnapshot::default();
    let mut installs: Vec<&RegKeyValues> = installs.iter().collect();
    installs.sort_by(|a, b| a.key.cmp(&b.key));
    for install in installs {
        if !valid_id(&install.key) {
            snap.unattributed_errors = true;
            tracing::warn!("ubisoft install key without launch id skipped");
            continue;
        }
        let Some(dir) = install.get("InstallDir").and_then(win::normalize_dir) else {
            // Ubisoft keeps an empty key while a game is being installed: not an error, just not there yet.
            if install.get("InstallDir").is_some() {
                snap.unreadable_ids.push(install.key.clone());
            }
            continue;
        };
        let (title, fallback) = match titles.get(install.key.as_str()) {
            Some(t) => ((*t).to_owned(), false),
            None => (
                win::folder_name(&dir).unwrap_or(&install.key).to_owned(),
                true,
            ),
        };
        if fallback {
            snap.fallback_titles.insert(install.key.clone());
        }
        let install_path = PathBuf::from(&dir);
        snap.listings.push(ScanListing {
            external_id: install.key.clone(),
            title,
            state: if is_dir(&install_path) {
                InstallState::Installed
            } else {
                InstallState::Missing
            },
            install_path,
            classification: Classification::Game,
            platform_last_played_at: None,
        });
    }
    snap
}

/// `uplay://launch/<id>/0` (ADR-0013 #31); the ID is digits only.
pub fn launch_uri(id: &str) -> Option<String> {
    valid_id(id).then(|| format!("uplay://launch/{id}/0"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn install(id: &str, dir: &str) -> RegKeyValues {
        RegKeyValues::new(id, &[("InstallDir", dir)])
    }

    #[test]
    fn installs_become_listings_with_launcher_titles() {
        let installs = [
            install(
                "635",
                "C:/Program Files (x86)/Ubisoft/Ubisoft Game Launcher/games/Far Cry 5/",
            ),
            install("4311", "D:/Games/Anno 1800/"),
            install("5595", ""),      // being installed
            install("abc", "C:/x/y"), // no launch id
            install("720", "C:/../Windows"),
        ];
        let uninstall = [
            RegKeyValues::new("Uplay Install 635", &[("DisplayName", "Far Cry® 5")]),
            RegKeyValues::new("Steam App 1", &[("DisplayName", "Other")]),
        ];
        let snap = scan_games(&installs, &uninstall, &|p| {
            p.to_string_lossy().ends_with("Far Cry 5")
        });
        let got: Vec<_> = snap
            .listings
            .iter()
            .map(|l| (l.external_id.as_str(), l.title.as_str(), l.state))
            .collect();
        assert_eq!(
            got,
            [
                ("4311", "Anno 1800", InstallState::Missing),
                ("635", "Far Cry® 5", InstallState::Installed),
            ]
        );
        assert_eq!(
            snap.listings[1].install_path,
            PathBuf::from(r"C:\Program Files (x86)\Ubisoft\Ubisoft Game Launcher\games\Far Cry 5")
        );
        assert!(snap.fallback_titles.contains("4311"));
        assert_eq!(snap.unreadable_ids, ["720"]);
        assert!(snap.unattributed_errors);
    }

    #[test]
    fn launch_uri_accepts_digits_only() {
        assert_eq!(launch_uri("635").as_deref(), Some("uplay://launch/635/0"));
        assert_eq!(launch_uri("635/../x"), None);
        assert_eq!(launch_uri(""), None);
    }
}
