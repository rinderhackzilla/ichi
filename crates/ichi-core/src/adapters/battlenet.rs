//! Battle.net adapter (ADR-0013 #40/#41, ADR-0018): read-only, offline, no login.
//!
//! The Battle.net agent registers every game it installs as a Windows Uninstall entry whose `UninstallString` calls
//! `%ProgramData%\Battle.net\Agent\Blizzard Uninstaller.exe --uid=<product uid>`; `InstallLocation` and
//! `DisplayName` give folder and title. Battle.net has no documented launch URI, so games start only through the
//! client with the fixed pattern `Battle.net.exe --exec="launch <product code>"` (ADR-0013 #41).
//!
//! The uid → product-code table follows the MIT-licensed GOG Galaxy plugin bartok765/galaxy_blizzard_plugin
//! (Copyright (c) 2019 vlad-glint, FriendsOfGalaxy, felipeparaujo, BradleyPJ, Stanzilla, piergud, bartok765);
//! the notice is kept in `docs/licenses/THIRD_PARTY.md`. Entries marked [A] are ICHI assumptions.
use super::win::{self, RegKeyValues};
use crate::domain::{
    AdapterError, Availability, Classification, CoreErrorCode, InstallState, Platform,
    PlatformAdapter, ScanListing, ScanSnapshot,
};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub const CLIENT_EXE: &str = "Battle.net.exe";
/// Older installations only had the launcher stub.
pub const CLIENT_EXE_LEGACY: &str = "Battle.net Launcher.exe";
/// The Uninstall key of the client itself.
pub const CLIENT_UNINSTALL_KEY: &str = "Battle.net";
const UNINSTALLER: &str = r"\battle.net\agent\blizzard uninstaller.exe";

/// Product uid → (`--exec="launch <code>"` code). Source: MIT plugin table, plus [A] entries.
pub const PRODUCTS: &[(&str, &str)] = &[
    ("s1", "S1"),
    ("s2", "S2"),
    ("wow", "WoW"),
    ("wow_classic", "WoW_wow_classic"),
    ("prometheus", "Pro"),
    ("w3", "W3"),
    ("hs_beta", "WTCG"),
    ("heroes", "Hero"),
    ("d3cn", "D3CN"),
    ("diablo3", "D3"),
    ("viper", "VIPR"),
    ("odin", "ODIN"),
    ("lazarus", "LAZR"),
    ("zeus", "ZEUS"),
    ("rtro", "RTRO"),
    ("wlby", "WLBY"),
    ("osi", "OSI"),
    ("fore", "FORE"),
    // [A] newer products, codes as Battle.net shows them in its own desktop shortcuts.
    ("fenris", "Fen"),
    ("auks", "AUKS"),
];

pub struct BattlenetAdapter {
    client_dir: Option<PathBuf>,
}

impl BattlenetAdapter {
    pub fn new(client_dir: Option<PathBuf>) -> Self {
        BattlenetAdapter { client_dir }
    }

    pub fn with_root(root_override: Option<PathBuf>) -> Self {
        Self::new(root_override.or_else(client_dir_from_registry))
    }
}

/// `detect_at(path)`: a Battle.net folder contains `Battle.net.exe` (or the legacy launcher stub).
pub fn detect_at(path: &Path) -> Result<PathBuf, CoreErrorCode> {
    if path.is_absolute()
        && [CLIENT_EXE, CLIENT_EXE_LEGACY]
            .iter()
            .any(|exe| path.join(exe).is_file())
    {
        Ok(path.to_path_buf())
    } else {
        Err(CoreErrorCode::SourcePathInvalid)
    }
}

fn client_dir_from_registry() -> Option<PathBuf> {
    client_dir_from(&win::uninstall_entries(&["InstallLocation"])).map(PathBuf::from)
}

/// The client folder from its own Uninstall entry.
pub fn client_dir_from(entries: &[RegKeyValues]) -> Option<String> {
    entries
        .iter()
        .find(|e| e.key.eq_ignore_ascii_case(CLIENT_UNINSTALL_KEY))
        .and_then(|e| e.get("InstallLocation"))
        .and_then(win::normalize_dir)
}

/// The client executable for a launch: only in the user's folder if one is set, otherwise from the registry.
pub fn client_exe(root_override: Option<&Path>) -> Option<PathBuf> {
    let dir = match root_override {
        Some(dir) => Some(dir.to_path_buf()),
        None => client_dir_from_registry(),
    }?;
    [CLIENT_EXE, CLIENT_EXE_LEGACY]
        .iter()
        .map(|exe| dir.join(exe))
        .find(|exe| exe.is_file())
}

impl PlatformAdapter for BattlenetAdapter {
    fn platform(&self) -> Platform {
        Platform::Battlenet
    }

    fn detect(&self) -> Availability {
        match &self.client_dir {
            Some(dir) => detect_at(dir).map_or(Availability::NotInstalled, Availability::Available),
            None => Availability::NotInstalled,
        }
    }

    fn scan(&self) -> Result<ScanSnapshot, AdapterError> {
        let entries =
            win::uninstall_entries(&["DisplayName", "InstallLocation", "UninstallString"]);
        Ok(scan_games(&entries, &|p| p.is_dir()))
    }
}

/// A product uid: lower-case letters, digits and `_`.
pub fn valid_uid(uid: &str) -> bool {
    !uid.is_empty()
        && uid.len() <= 40
        && uid
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// The launch code of a known product uid.
pub fn product_code(uid: &str) -> Option<&'static str> {
    PRODUCTS.iter().find(|(u, _)| *u == uid).map(|(_, c)| *c)
}

/// The `--uid=` value of an agent uninstall command, normalized: a known product with a locale suffix
/// (`diablo3_dede`) becomes its product uid (`diablo3`).
pub fn uid_from_uninstall(cmd: &str) -> Option<String> {
    if !cmd.to_ascii_lowercase().contains(UNINSTALLER) {
        return None;
    }
    let start = cmd.find("--uid=")? + "--uid=".len();
    let uid: String = cmd[start..]
        .trim_start_matches('"')
        .chars()
        .take_while(|c| !c.is_whitespace() && *c != '"')
        .collect::<String>()
        .to_ascii_lowercase();
    if !valid_uid(&uid) {
        return None;
    }
    if product_code(&uid).is_some() {
        return Some(uid);
    }
    match uid.rsplit_once('_') {
        Some((base, locale))
            if locale.len() == 4
                && locale.bytes().all(|b| b.is_ascii_lowercase())
                && product_code(base).is_some() =>
        {
            Some(base.to_owned())
        }
        _ => Some(uid),
    }
}

/// The pure scan rules: agent Uninstall entries → listing (external_id = product uid).
pub fn scan_games(entries: &[RegKeyValues], is_dir: &dyn Fn(&Path) -> bool) -> ScanSnapshot {
    let mut snap = ScanSnapshot::default();
    let mut seen = BTreeSet::new();
    let mut entries: Vec<&RegKeyValues> = entries.iter().collect();
    entries.sort_by(|a, b| a.key.cmp(&b.key));
    for entry in entries {
        let Some(uid) = entry.get("UninstallString").and_then(uid_from_uninstall) else {
            continue;
        };
        let Some(dir) = entry.get("InstallLocation").and_then(win::normalize_dir) else {
            snap.unreadable_ids.push(uid);
            continue;
        };
        if !seen.insert(uid.clone()) {
            continue;
        }
        let title = match entry.get("DisplayName") {
            Some(t) => t.to_owned(),
            None => {
                snap.fallback_titles.insert(uid.clone());
                win::folder_name(&dir).unwrap_or(&uid).to_owned()
            }
        };
        let install_path = PathBuf::from(&dir);
        snap.listings.push(ScanListing {
            external_id: uid,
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
    snap.listings
        .sort_by(|a, b| a.external_id.cmp(&b.external_id));
    snap
}

/// The fixed client arguments for a product (ADR-0013 #41). Unknown products get none: ICHI never guesses a code.
pub fn launch_args(uid: &str) -> Option<Vec<String>> {
    let code = product_code(uid)?;
    Some(vec![format!("--exec=launch {code}")])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(key: &str, name: &str, dir: &str, uid: &str) -> RegKeyValues {
        let cmd = format!(
            r#""C:\ProgramData\Battle.net\Agent\Blizzard Uninstaller.exe" --lang=deDE --uid={uid} --displayname="{name}""#
        );
        RegKeyValues::new(
            key,
            &[
                ("DisplayName", name),
                ("InstallLocation", dir),
                ("UninstallString", &cmd),
            ],
        )
    }

    #[test]
    fn uninstall_commands_give_product_uids() {
        let cmd = |uid: &str| {
            format!(
                r#""C:\ProgramData\Battle.net\Agent\Blizzard Uninstaller.exe" --uid={uid} --lang=enUS"#
            )
        };
        assert_eq!(uid_from_uninstall(&cmd("wow")).as_deref(), Some("wow"));
        assert_eq!(
            uid_from_uninstall(&cmd("diablo3_dede")).as_deref(),
            Some("diablo3")
        );
        assert_eq!(
            uid_from_uninstall(&cmd("newgame_x1")).as_deref(),
            Some("newgame_x1")
        );
        assert_eq!(uid_from_uninstall(&cmd("bad;uid")), None);
        assert_eq!(
            uid_from_uninstall(r#"C:\Other\uninstall.exe --uid=wow"#),
            None
        );
    }

    #[test]
    fn agent_entries_become_listings() {
        let entries = [
            game(
                "World of Warcraft",
                "World of Warcraft",
                r"C:\Program Files (x86)\World of Warcraft\",
                "wow",
            ),
            game("Diablo IV", "Diablo IV", r"D:\Games\Diablo IV", "fenris"),
            game("Broken", "Broken", r"C:\..", "s2"),
            RegKeyValues::new(
                "Battle.net",
                &[
                    ("InstallLocation", r"C:\Program Files (x86)\Battle.net"),
                    ("UninstallString", r"C:\x\Battle.net Uninstall.exe"),
                ],
            ),
        ];
        let snap = scan_games(&entries, &|p| p.to_string_lossy().starts_with("C:"));
        let got: Vec<_> = snap
            .listings
            .iter()
            .map(|l| (l.external_id.as_str(), l.title.as_str(), l.state))
            .collect();
        assert_eq!(
            got,
            [
                ("fenris", "Diablo IV", InstallState::Missing),
                ("wow", "World of Warcraft", InstallState::Installed),
            ]
        );
        assert_eq!(snap.unreadable_ids, ["s2"]);
        assert_eq!(
            client_dir_from(&entries).as_deref(),
            Some(r"C:\Program Files (x86)\Battle.net")
        );
    }

    #[test]
    fn launch_args_only_for_known_products() {
        assert_eq!(
            launch_args("wow"),
            Some(vec!["--exec=launch WoW".to_owned()])
        );
        assert_eq!(
            launch_args("prometheus"),
            Some(vec!["--exec=launch Pro".to_owned()])
        );
        assert_eq!(launch_args("unknown"), None);
    }
}
