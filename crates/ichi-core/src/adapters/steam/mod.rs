//! Steam adapter (ADR-0006 "Steam-Adapter nach S4"): read-only, offline, own VDF parser, no `steamlocate`.
//! Sources: ADR-0013 #1–#4. From localconfig.vdf retain only per-app Playtime and LastPlayed.
pub mod vdf;

use crate::domain::{
    map_last_played, now_unix, path_key, AdapterError, Availability, Classification, CoreErrorCode,
    InstallState, Platform, PlatformAdapter, ScanListing, ScanSnapshot,
};
use std::path::{Path, PathBuf};

/// Known technical components (ADR-0004 O-TC4: explicit IDs only, never name patterns). Extend by review.
pub const TECHNICAL_APPIDS: &[&str] = &["228980"];

const MANIFEST_KEYS: &[&str] = &["appid", "name", "installdir", "stateflags", "lastplayed"];
const STATE_FULLY_INSTALLED: u32 = 4;

pub struct SteamAdapter {
    /// `SteamPath` as read from the registry; injectable so tests run without the registry.
    steam_path: Option<PathBuf>,
    read_active_user: bool,
}

impl SteamAdapter {
    pub fn new(steam_path: Option<PathBuf>) -> Self {
        SteamAdapter {
            steam_path,
            read_active_user: false,
        }
    }

    /// Reads `HKCU\Software\Valve\Steam\SteamPath` (read-only).
    pub fn from_registry() -> Self {
        Self::with_root(None)
    }

    /// ADR-0016: the user's `root_override`, otherwise the path from the registry.
    pub fn with_root(root_override: Option<PathBuf>) -> Self {
        Self {
            steam_path: root_override.or_else(read_steam_path_from_registry),
            read_active_user: true,
        }
    }
}

#[cfg(windows)]
fn read_steam_path_from_registry() -> Option<PathBuf> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    let key = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Valve\\Steam")
        .ok()?;
    let v: String = key.get_value("SteamPath").ok()?;
    (!v.trim().is_empty()).then(|| PathBuf::from(v))
}

#[cfg(windows)]
fn active_user() -> Option<u32> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Valve\\Steam\\ActiveProcess")
        .ok()?
        .get_value::<u32, _>("ActiveUser")
        .ok()
        .filter(|&id| id != 0)
}

#[cfg(not(windows))]
fn active_user() -> Option<u32> {
    None
}

#[cfg(not(windows))]
fn read_steam_path_from_registry() -> Option<PathBuf> {
    None
}

impl PlatformAdapter for SteamAdapter {
    fn platform(&self) -> Platform {
        Platform::Steam
    }

    fn detect(&self) -> Availability {
        match self.steam_path.as_deref().and_then(detect_at) {
            Some(root) => Availability::Available(root),
            None => Availability::NotInstalled,
        }
    }

    fn scan(&self) -> Result<ScanSnapshot, AdapterError> {
        let root = self.steam_path.as_deref().ok_or(AdapterError {
            code: CoreErrorCode::AdapterUnavailable,
        })?;
        let now = now_unix();
        let mut snapshot = scan_root(root, now)?;
        if self.read_active_user {
            if let Some(user) = active_user() {
                snapshot.local_playtime = read_local_playtime(root, user, now);
            }
        }
        Ok(snapshot)
    }
}

const LOCALCONFIG_LIMIT: usize = 32 * 1024 * 1024;

pub fn read_local_playtime(root: &Path, user: u32, now: i64) -> Vec<crate::accounts::Playtime> {
    use std::io::Read;
    if user == 0 {
        return Vec::new();
    }
    let path = root
        .join("userdata")
        .join(user.to_string())
        .join("config")
        .join("localconfig.vdf");
    let Ok(file) = std::fs::File::open(path) else {
        return Vec::new();
    };
    let mut bytes = Vec::new();
    if file
        .take(LOCALCONFIG_LIMIT as u64 + 1)
        .read_to_end(&mut bytes)
        .is_err()
    {
        return Vec::new();
    }
    parse_local_playtime(&bytes, now)
}

pub fn parse_local_playtime(bytes: &[u8], now: i64) -> Vec<crate::accounts::Playtime> {
    let Ok(config) = vdf::parse_limited(
        bytes,
        &|key| matches!(key, "playtime" | "lastplayed"),
        LOCALCONFIG_LIMIT,
    ) else {
        return Vec::new();
    };
    let apps = config
        .obj("userlocalconfigstore")
        .and_then(|o| o.obj("software"))
        .and_then(|o| o.obj("valve"))
        .and_then(|o| o.obj("steam"))
        .and_then(|o| o.obj("apps"));
    let Some(apps) = apps else {
        return Vec::new();
    };
    let mut playtime = std::collections::BTreeMap::new();
    for (id, value) in &apps.0 {
        let vdf::Value::Obj(app) = value else {
            continue;
        };
        let Ok(id) = id.parse::<u32>() else {
            continue;
        };
        let Some(minutes) = app
            .str("playtime")
            .and_then(|raw| raw.trim().parse::<u32>().ok())
        else {
            continue;
        };
        if id > 0 {
            playtime.insert(
                id,
                crate::accounts::Playtime {
                    external_id: id.to_string(),
                    minutes,
                    last_played_at: map_last_played(app.str("lastplayed"), now),
                },
            );
        }
    }
    playtime.into_values().collect()
}

/// A library folder alone is insufficient. The selected root must contain the Steam client.
pub fn detect_at(path: &Path) -> Option<PathBuf> {
    if !path.is_absolute() {
        return None;
    }
    let root = path.components().collect::<PathBuf>();
    (root.join("steam.exe").is_file() && root.join("steamapps").is_dir()).then_some(root)
}

/// Library paths from `libraryfolders.vdf`. Legacy format (string values) implies the Steam root.
pub fn parse_libraryfolders(bytes: &[u8]) -> Result<(Vec<PathBuf>, bool), vdf::ParseError> {
    let is_index = |k: &str| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit());
    let root = vdf::parse(bytes, &|k| k == "path" || is_index(k))?;
    let lf = root.obj("libraryfolders").ok_or(vdf::ParseError)?;
    let entries: Vec<&vdf::Value> =
        lf.0.iter()
            .filter(|(k, _)| is_index(k))
            .map(|(_, v)| v)
            .collect();
    let legacy = entries.iter().any(|v| matches!(v, vdf::Value::Str(_)));
    let mut paths = Vec::new();
    for v in entries {
        let p = match v {
            vdf::Value::Str(s) => s.as_str(),
            vdf::Value::Obj(o) => o.str("path").ok_or(vdf::ParseError)?,
        };
        if p.trim().is_empty() {
            return Err(vdf::ParseError);
        }
        paths.push(PathBuf::from(p.replace('/', "\\")));
    }
    // shortcut: a file without any library entry counts as invalid (safe: no state change); a legacy file with
    // only the implicit root would hit this too, revisit if that pre-2021 case shows up in practice.
    if paths.is_empty() {
        return Err(vdf::ParseError);
    }
    Ok((paths, legacy))
}

pub fn scan_root(root: &Path, now: i64) -> Result<ScanSnapshot, AdapterError> {
    let root = detect_at(root).ok_or(AdapterError {
        code: CoreErrorCode::AdapterUnavailable,
    })?;
    let lf_path = root.join("steamapps").join("libraryfolders.vdf");
    let bytes = match std::fs::read(&lf_path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(AdapterError {
                code: CoreErrorCode::LibraryfoldersMissing,
            })
        }
        Err(_) => {
            return Err(AdapterError {
                code: CoreErrorCode::LibraryfoldersInvalid,
            })
        }
    };
    let (listed, legacy) = parse_libraryfolders(&bytes).map_err(|_| AdapterError {
        code: CoreErrorCode::LibraryfoldersInvalid,
    })?;
    let mut libraries: Vec<PathBuf> = Vec::new();
    for lib in legacy.then(|| root.to_path_buf()).into_iter().chain(listed) {
        if !libraries.iter().any(|l| path_key(l) == path_key(&lib)) {
            libraries.push(lib);
        }
    }

    let mut snap = ScanSnapshot::default();
    for lib in libraries {
        let apps = lib.join("steamapps");
        let Ok(dir) = std::fs::read_dir(&apps) else {
            snap.unavailable_roots.push(lib);
            continue;
        };
        let (ids, listing_error) = manifest_ids(dir.map(|e| e.map(|e| e.file_name())));
        // Review R-02: an unreadable directory entry could be any manifest, so no absence is proven in this scan.
        snap.unattributed_errors |= listing_error;
        for id in ids {
            match read_manifest(&apps, &id, now) {
                Some(listing) => push_unique(&mut snap.listings, listing),
                None => snap.unreadable_ids.push(id),
            }
        }
    }
    Ok(snap)
}

/// Sorted appids of `appmanifest_<digits>.acf` entries, and whether listing the directory hit an I/O error.
pub fn manifest_ids(
    entries: impl Iterator<Item = std::io::Result<std::ffi::OsString>>,
) -> (Vec<String>, bool) {
    let mut error = false;
    let mut ids: Vec<String> = entries
        .filter_map(|e| {
            let Ok(name) = e else {
                error = true;
                return None;
            };
            let name = name.into_string().ok()?;
            let id = name.strip_prefix("appmanifest_")?.strip_suffix(".acf")?;
            (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_owned())
        })
        .collect();
    ids.sort();
    (ids, error)
}

/// One listing per appid (ADR-0004, 1 listing = 1 game; rule set by the coordinator for QA B-01): a copy whose
/// install folder exists beats one without; otherwise the first library in `libraryfolders.vdf` order wins.
fn push_unique(listings: &mut Vec<ScanListing>, listing: ScanListing) {
    match listings
        .iter_mut()
        .find(|l| l.external_id == listing.external_id)
    {
        None => listings.push(listing),
        Some(kept)
            if kept.state != InstallState::Installed
                && listing.state == InstallState::Installed =>
        {
            *kept = listing
        }
        Some(_) => {}
    }
}

/// `None` = defective or not fully installed (→ `unreadable_ids`, ADR-0006).
fn read_manifest(apps: &Path, id: &str, now: i64) -> Option<ScanListing> {
    let bytes = std::fs::read(apps.join(format!("appmanifest_{id}.acf"))).ok()?;
    let root = vdf::parse(&bytes, &|k| MANIFEST_KEYS.contains(&k)).ok()?;
    let st = root.obj("appstate")?;
    let (appid, name, installdir) = (st.str("appid")?, st.str("name")?, st.str("installdir")?);
    // Review R-03: `install_path` is later opened and watched, so `installdir` must stay inside `common`.
    if appid != id || name.trim().is_empty() || !is_single_folder_name(installdir) {
        return None;
    }
    let flags: u32 = st.str("stateflags")?.trim().parse().ok()?;
    if flags & STATE_FULLY_INSTALLED == 0 {
        return None;
    }
    let install_path = apps.join("common").join(installdir);
    Some(ScanListing {
        external_id: id.to_owned(),
        title: name.to_owned(),
        state: if install_path.is_dir() {
            InstallState::Installed
        } else {
            InstallState::Missing
        },
        install_path,
        classification: if TECHNICAL_APPIDS.contains(&id) {
            Classification::Technical
        } else {
            Classification::Game
        },
        platform_last_played_at: map_last_played(st.str("lastplayed"), now),
    })
}

/// Re-check of a stored Steam `install_path` before indexing or launching (ADR-0007, review T2 A1): absolute,
/// directly below `<library>\steamapps\common`, last part a single folder name (R-03), no `.`/`..` parts.
pub fn is_valid_install_path(p: &str) -> bool {
    let s = p.replace('/', "\\");
    let parts: Vec<&str> = s.split('\\').collect();
    let n = parts.len();
    Path::new(&s).is_absolute()
        && n >= 4
        && is_single_folder_name(parts[n - 1])
        && parts[n - 2].eq_ignore_ascii_case("common")
        && parts[n - 3].eq_ignore_ascii_case("steamapps")
        && !parts[..n - 3]
            .iter()
            .any(|c| matches!(c.trim_end(), "." | ".."))
}

/// Exactly one plain Windows folder name: no separator, drive, stream (`:`), wildcard or control character, not
/// `.`/`..` (also after Windows drops trailing dots and spaces) and no reserved device name.
pub(super) fn is_single_folder_name(s: &str) -> bool {
    let core = s.trim_end_matches(['.', ' ']);
    let stem = core
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.as_bytes()[3].is_ascii_digit());
    !core.trim().is_empty()
        && !device
        && !s.chars().any(|c| {
            c.is_control() || matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
        })
}

#[cfg(test)]
mod tests {
    use super::is_single_folder_name;

    #[test]
    fn installdir_must_be_a_single_folder_name() {
        for ok in [
            "Half-Life",
            "Game 2",
            "Sid Meier's Civilization V",
            "a.b",
            "Spiel ä",
            " x",
            "COM",
            "CONSOLE",
        ] {
            assert!(is_single_folder_name(ok), "{ok:?}");
        }
        for bad in [
            "",
            " ",
            ".",
            "..",
            "...",
            ".. ",
            "../x",
            "..\\..",
            "a\\b",
            "a/b",
            r"C:\Windows",
            "C:",
            "C:x",
            r"\\srv\s",
            r"\x",
            "/x",
            "a:stream",
            "a*",
            "a?",
            "a|b",
            "a\u{0}b",
            "a\tb",
            "nul",
            "CON",
            "con.txt",
            "COM1",
            "lpt9.dat",
        ] {
            assert!(!is_single_folder_name(bad), "{bad:?}");
        }
    }
}
