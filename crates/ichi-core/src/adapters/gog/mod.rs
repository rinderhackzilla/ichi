//! GOG adapter (ADR-0006, ADR-0013 #20/#21, spike S5): read-only registry, offline, no login.
//! Games come from `HKLM\SOFTWARE\WOW6432Node\GOG.com\Games\<id>`; they start only through GOG Galaxy
//! (`GalaxyClient.exe /command=runGame`, see `launch`). The registry `exe` is kept for the session index and is
//! never started (launcher rule 2026-12-10).
use super::steam::is_single_folder_name;
use crate::domain::{
    AdapterError, Availability, Classification, CoreErrorCode, InstallState, Platform,
    PlatformAdapter, ScanListing, ScanSnapshot,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub mod playtime;

/// The Galaxy executable name (`GalaxyClient\clientExecutable`, S5).
pub const CLIENT_EXE: &str = "GalaxyClient.exe";

/// One `Games\<key>` registry key with its string values. `None` values = the key could not be read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegistryGame {
    pub key: String,
    pub values: Option<BTreeMap<String, String>>,
}

pub struct GogAdapter {
    /// The GOG Galaxy folder (`root_override` or the registry); `None` = Galaxy not found.
    client_dir: Option<PathBuf>,
    /// Galaxy's `galaxy-2.0.db` for the optional playtime (#22); `None` = not read.
    galaxy_db: Option<PathBuf>,
}

impl GogAdapter {
    pub fn new(client_dir: Option<PathBuf>) -> Self {
        GogAdapter {
            client_dir,
            galaxy_db: None,
        }
    }

    /// ADR-0016: the user's Galaxy folder, otherwise the one from the registry; playtime from Galaxy's database.
    pub fn with_root(root_override: Option<PathBuf>) -> Self {
        Self {
            galaxy_db: playtime::default_db(),
            ..Self::new(root_override.or_else(registry::client_dir))
        }
    }

    /// Test hook: a specific Galaxy database.
    pub fn with_galaxy_db(mut self, db: PathBuf) -> Self {
        self.galaxy_db = Some(db);
        self
    }
}

/// `detect_at(path)`: a GOG Galaxy folder contains `GalaxyClient.exe`.
pub fn detect_at(path: &Path) -> Result<PathBuf, CoreErrorCode> {
    if path.is_absolute() && path.join(CLIENT_EXE).is_file() {
        Ok(path.to_path_buf())
    } else {
        Err(CoreErrorCode::SourcePathInvalid)
    }
}

/// The Galaxy executable for a launch: only in the user's folder if one is set, otherwise from the registry.
pub fn client_exe(root_override: Option<&Path>) -> Option<PathBuf> {
    let dir = match root_override {
        Some(dir) => Some(dir.to_path_buf()),
        None => registry::client_dir(),
    }?;
    let exe = dir.join(CLIENT_EXE);
    exe.is_file().then_some(exe)
}

impl PlatformAdapter for GogAdapter {
    fn platform(&self) -> Platform {
        Platform::Gog
    }

    fn detect(&self) -> Availability {
        match &self.client_dir {
            Some(dir) => detect_at(dir).map_or(Availability::NotInstalled, Availability::Available),
            None => Availability::NotInstalled,
        }
    }

    fn scan(&self) -> Result<ScanSnapshot, AdapterError> {
        let snapshot = scan_games(&registry::games()?);
        Ok(match &self.galaxy_db {
            Some(db) => with_playtime(snapshot, playtime::read(db, &std::env::temp_dir())),
            None => snapshot,
        })
    }
}

/// #22: Galaxy playtime and last-played date for the games of this scan only (ADR-0004 platform values). An explicit
/// 0 minutes is a platform value; games without a Galaxy row keep ICHI's own time.
pub fn with_playtime(
    mut snapshot: ScanSnapshot,
    playtime: Vec<crate::accounts::Playtime>,
) -> ScanSnapshot {
    let known: std::collections::HashSet<String> = snapshot
        .listings
        .iter()
        .map(|l| l.external_id.clone())
        .collect();
    let playtime: Vec<_> = playtime
        .into_iter()
        .filter(|p| known.contains(&p.external_id))
        .collect();
    for listing in &mut snapshot.listings {
        if let Some(p) = playtime
            .iter()
            .find(|p| p.external_id == listing.external_id)
        {
            listing.platform_last_played_at = p.last_played_at.clone();
        }
    }
    snapshot.local_playtime = playtime;
    snapshot
}

/// S5 #20 rules. Key = `gameID` = `external_id` (digits only), title `gameName`, install path `path`; folder present →
/// `installed`, otherwise `missing`. A key that cannot be read, or whose `gameID`, `gameName` or `path` is missing or
/// invalid, goes to `unreadable_ids` (its listing stays unchanged); a key that is no GOG ID → `unattributed_errors`.
pub fn scan_games(games: &[RegistryGame]) -> ScanSnapshot {
    let mut snap = ScanSnapshot::default();
    let mut games: Vec<&RegistryGame> = games.iter().collect();
    games.sort_by(|a, b| a.key.cmp(&b.key));
    for game in games {
        if !valid_id(&game.key) {
            tracing::warn!("gog registry key without game id skipped");
            snap.unattributed_errors = true;
            continue;
        }
        match parse_game(game) {
            Some((listing, exe)) => {
                if let Some(exe) = exe {
                    snap.launch_executables
                        .insert(listing.external_id.clone(), exe);
                }
                snap.listings.push(listing);
            }
            None => {
                tracing::warn!(external_id = %game.key, "gog registry entry rejected");
                snap.unreadable_ids.push(game.key.clone());
            }
        }
    }
    snap
}

fn parse_game(game: &RegistryGame) -> Option<(ScanListing, Option<PathBuf>)> {
    let values = game.values.as_ref()?;
    let field = |k: &str| values.get(k).map(|v| v.trim()).filter(|v| !v.is_empty());
    (field("gameID")? == game.key).then_some(())?;
    let title = field("gameName")?;
    let path = field("path").filter(|p| valid_install_path(p))?;
    let install_path = PathBuf::from(path.trim_end_matches('\\'));
    let exe = field("exe").map(PathBuf::from).filter(|exe| {
        exe.extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
            && valid_install_path(&exe.to_string_lossy())
            && crate::domain::path_is_under(exe, &install_path)
    });
    Some((
        ScanListing {
            external_id: game.key.clone(),
            title: title.to_owned(),
            state: if install_path.is_dir() {
                InstallState::Installed
            } else {
                InstallState::Missing
            },
            install_path,
            classification: Classification::Game,
            platform_last_played_at: None,
        },
        exe,
    ))
}

/// A GOG game ID (S5: decimal digits, e.g. `1377413834`).
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 20 && id.bytes().all(|b| b.is_ascii_digit())
}

/// Install path re-check (ADR-0007) for GOG: absolute with drive letter, at least one folder, every part one plain
/// folder name (no `..`). Unlike Steam, GOG folders may lie anywhere (S5: not bound to `DefaultPackPath`).
pub fn valid_install_path(path: &str) -> bool {
    let path = path.trim_end_matches('\\');
    let mut parts = path.split('\\');
    let Some(drive) = parts.next() else {
        return false;
    };
    matches!(drive.as_bytes(), [letter, b':'] if letter.is_ascii_alphabetic())
        && parts.clone().count() >= 1
        && parts.all(is_single_folder_name)
        && Path::new(path).is_absolute()
}

/// Read-only registry access (32-bit view `WOW6432Node`, S5).
mod registry {
    use super::RegistryGame;
    #[cfg(windows)]
    use super::{valid_install_path, CLIENT_EXE};
    use crate::domain::AdapterError;
    use std::path::PathBuf;

    #[cfg(windows)]
    const GOG: &str = r"SOFTWARE\WOW6432Node\GOG.com";
    /// The string values the adapter reads; nothing else of the key is kept.
    #[cfg(windows)]
    const FIELDS: [&str; 4] = ["gameID", "gameName", "path", "exe"];

    #[cfg(windows)]
    pub(super) fn client_dir() -> Option<PathBuf> {
        use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};
        let client = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(format!(r"{GOG}\GalaxyClient"))
            .ok()?;
        let exe: String = client.get_value("clientExecutable").ok()?;
        if !exe.eq_ignore_ascii_case(CLIENT_EXE) {
            return None;
        }
        let dir: String = client.open_subkey("paths").ok()?.get_value("client").ok()?;
        valid_install_path(&dir).then(|| PathBuf::from(dir.trim_end_matches('\\')))
    }

    /// No `Games` key = no GOG game installed (empty list). Any other failure makes the scan fail.
    #[cfg(windows)]
    pub(super) fn games() -> Result<Vec<RegistryGame>, AdapterError> {
        use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};
        let unavailable = AdapterError {
            code: crate::domain::CoreErrorCode::AdapterUnavailable,
        };
        let games = match RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(format!(r"{GOG}\Games")) {
            Ok(key) => key,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(unavailable),
        };
        let mut result = Vec::new();
        for key in games.enum_keys() {
            let key = key.map_err(|_| unavailable.clone())?;
            let values = games.open_subkey(&key).ok().map(|game| {
                FIELDS
                    .iter()
                    .filter_map(|&name| {
                        game.get_value::<String, _>(name)
                            .ok()
                            .map(|v| (name.to_owned(), v))
                    })
                    .collect()
            });
            result.push(RegistryGame { key, values });
        }
        Ok(result)
    }

    #[cfg(not(windows))]
    pub(super) fn client_dir() -> Option<PathBuf> {
        None
    }

    #[cfg(not(windows))]
    pub(super) fn games() -> Result<Vec<RegistryGame>, AdapterError> {
        Ok(Vec::new())
    }
}
