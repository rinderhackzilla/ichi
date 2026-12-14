//! Epic adapter (ADR-0006, ADR-0013 #9): read-only, offline, no login.
//! Sources: legacy `.item` manifests and the Launcher Preview installation ledger (ADR-0013 #9).
mod preview;
use super::steam::is_single_folder_name;
use crate::domain::{
    AdapterError, Availability, Classification, CoreErrorCode, InstallState, Platform,
    PlatformAdapter, ScanListing, ScanSnapshot,
};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub struct EpicAdapter {
    /// The Manifests folder; injectable so tests run on fixtures.
    manifests: Option<PathBuf>,
}

impl EpicAdapter {
    pub fn new(manifests: Option<PathBuf>) -> Self {
        EpicAdapter { manifests }
    }

    /// shortcut: `%ProgramData%` from the environment instead of the Known Folder API (ADR-0006 [A]); switch to
    /// `SHGetKnownFolderPath` if a redirected ProgramData shows up.
    pub fn from_env() -> Self {
        Self::new(preview::installed_root().or_else(|| {
            std::env::var_os("ProgramData").map(|p| {
                PathBuf::from(p)
                    .join("Epic")
                    .join("EpicGamesLauncher")
                    .join("Data")
                    .join("Manifests")
            })
        }))
    }

    pub fn with_root(root: Option<PathBuf>) -> Self {
        root.map_or_else(Self::from_env, |root| Self::new(Some(root)))
    }
}

/// Epic keeps its manifest folder separately from the launcher executable.
pub fn detect_at(path: &Path) -> Result<PathBuf, CoreErrorCode> {
    if path.is_absolute()
        && (preview::ledger_exists(path)
            || (path
                .file_name()
                .and_then(|part| part.to_str())
                .is_some_and(|part| part.eq_ignore_ascii_case("Manifests"))
                && std::fs::read_dir(path).is_ok()))
    {
        Ok(path.to_path_buf())
    } else {
        Err(CoreErrorCode::SourcePathInvalid)
    }
}

impl PlatformAdapter for EpicAdapter {
    fn platform(&self) -> Platform {
        Platform::Epic
    }

    fn detect(&self) -> Availability {
        let Some(dir) = &self.manifests else {
            return Availability::NotInstalled;
        };
        match std::fs::metadata(dir) {
            Ok(meta) if meta.is_dir() => match detect_at(dir) {
                Ok(root) => Availability::Available(root),
                Err(_) => Availability::Error(CoreErrorCode::AdapterUnavailable),
            },
            Ok(_) => Availability::NotInstalled,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                Availability::NotInstalled
            }
            Err(_) => Availability::Error(CoreErrorCode::AdapterUnavailable),
        }
    }

    fn scan(&self) -> Result<ScanSnapshot, AdapterError> {
        let dir = self.manifests.as_ref().ok_or(AdapterError {
            code: CoreErrorCode::AdapterUnavailable,
        })?;
        if detect_at(dir).is_err() {
            return Err(AdapterError {
                code: CoreErrorCode::AdapterUnavailable,
            });
        }
        if preview::ledger_exists(dir) {
            preview::scan(dir)
        } else {
            scan_dir(dir)
        }
    }
}

/// ADR-0006 Epic rules: unreadable folder → `ADAPTER_UNAVAILABLE`; readable and empty → valid empty snapshot; a
/// defective `.item` without an ID (or an unlistable entry) → `unattributed_errors`; with an ID → `unreadable_ids`.
pub fn scan_dir(dir: &Path) -> Result<ScanSnapshot, AdapterError> {
    let unreadable = AdapterError {
        code: CoreErrorCode::AdapterUnavailable,
    };
    let entries = std::fs::read_dir(dir).map_err(|_| unreadable.clone())?;
    let mut snap = ScanSnapshot::default();
    let mut files = Vec::new();
    for e in entries {
        match e {
            Ok(e) => {
                let name = e.file_name().to_string_lossy().to_lowercase();
                if name.ends_with(".item") {
                    files.push(e.path());
                }
            }
            Err(_) => snap.unattributed_errors = true,
        }
    }
    files.sort();
    for f in files {
        match std::fs::read(&f)
            .map_err(|_| None)
            .and_then(|b| parse_item(&b))
        {
            Ok((listing, exe)) => {
                let existing = snap
                    .listings
                    .iter_mut()
                    .find(|row| row.external_id == listing.external_id);
                if existing.as_ref().is_some_and(|row| {
                    row.state == InstallState::Installed || listing.state != InstallState::Installed
                }) {
                    continue;
                }
                if let Some(exe) = exe {
                    snap.launch_executables
                        .insert(listing.external_id.clone(), exe);
                } else {
                    snap.launch_executables.remove(&listing.external_id);
                }
                match existing {
                    Some(row) => *row = listing,
                    None => snap.listings.push(listing),
                }
            }
            Err(Some(id)) => {
                tracing::warn!(external_id = %id, "epic manifest rejected");
                snap.unreadable_ids.push(id);
            }
            Err(None) => {
                tracing::warn!("epic manifest without id unreadable");
                snap.unattributed_errors = true;
            }
        }
    }
    Ok(snap)
}

/// One `.item` file. `Err(Some(id))`: defective but attributable; `Err(None)`: no ID could be read.
fn parse_item(bytes: &[u8]) -> Result<(ScanListing, Option<PathBuf>), Option<String>> {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let v: Value = serde_json::from_slice(bytes).map_err(|_| None)?;
    let field = |k: &str| {
        v.get(k)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
    };
    let id_field = |key| field(key).filter(|id| valid_id(id));
    let (Some(ns), Some(cat), Some(app)) = (
        id_field("CatalogNamespace"),
        id_field("CatalogItemId"),
        id_field("AppName"),
    ) else {
        return Err(None);
    };
    let id = format!("{ns}:{cat}:{app}"); // ADR-0004 [A]
    let title = field("DisplayName").ok_or_else(|| Some(id.clone()))?;
    let location = field("InstallLocation")
        .filter(|p| valid_install_path(p))
        .ok_or_else(|| Some(id.clone()))?;
    let install_path = PathBuf::from(location.replace('/', "\\").trim_end_matches('\\'));
    let exe = field("LaunchExecutable").and_then(|exe| launch_executable(&install_path, exe));
    Ok((
        ScanListing {
            external_id: id,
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

fn launch_executable(root: &Path, exe: &str) -> Option<PathBuf> {
    let exe = exe.replace('/', "\\");
    let candidate = Path::new(&exe);
    let absolute = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else if exe.split('\\').all(is_single_folder_name) {
        root.join(candidate)
    } else {
        return None;
    };
    (valid_install_path(&absolute.to_string_lossy())
        && absolute
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
        && crate::domain::path_is_under(&absolute, root))
    .then_some(absolute)
}

pub(crate) fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

pub(crate) fn local_id(id: &str) -> Option<(&str, &str, &str)> {
    let (namespace, rest) = id.split_once(':')?;
    let (catalog, app) = rest.split_once(':')?;
    [namespace, catalog, app]
        .into_iter()
        .all(valid_id)
        .then_some((namespace, catalog, app))
}

pub fn valid_install_path(path: &str) -> bool {
    let path = path.replace('/', "\\");
    let path = path.trim_end_matches('\\');
    let mut parts = path.split('\\');
    let Some(drive) = parts.next() else {
        return false;
    };
    let drive = drive.as_bytes();
    parts.clone().count() >= 2
        && matches!(drive, [letter, b':'] if letter.is_ascii_alphabetic())
        && Path::new(path).is_absolute()
        && parts.all(is_single_folder_name)
}
