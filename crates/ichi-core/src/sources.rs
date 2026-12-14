//! Source management (ADR-0016): which platforms the user added, local detection on/off, the launcher path.
//! Detection only suggests and never writes configuration (A2). Nothing here deletes listings, installations,
//! sessions or files; an inactive source is only not scanned, shown, indexed or launched (A8).
use crate::adapters::battlenet::{self, BattlenetAdapter};
use crate::adapters::ea::{self, EaAdapter};
use crate::adapters::epic::{self, EpicAdapter};
use crate::adapters::gog::{self, GogAdapter};
use crate::adapters::steam::{self, SteamAdapter};
use crate::adapters::ubisoft::{self, UbisoftAdapter};
use crate::domain::{Availability, CoreErrorCode, Platform, PlatformAdapter};
use crate::library::{self, ScanWorker};
use crate::store::repo::{self, AdapterStatusRow};
use crate::store::Store;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Platforms with an adapter in this build, in E3 order. Manual games (`local`) are no source and always active.
pub const SUPPORTED: &[Platform] = &[
    Platform::Steam,
    Platform::Epic,
    Platform::Gog,
    Platform::Ubisoft,
    Platform::Ea,
    Platform::Battlenet,
];

pub fn require_supported(platform: Platform) -> Result<(), CoreErrorCode> {
    if SUPPORTED.contains(&platform) {
        Ok(())
    } else {
        Err(CoreErrorCode::AdapterUnavailable)
    }
}

/// One platform as `source_list` needs it (ADR-0016 RQ-SM4); grouping and game counts are derived by the UI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceInfo {
    pub platform: Platform,
    /// Added and not removed.
    pub configured: bool,
    pub local_enabled: bool,
    pub account_enabled: bool,
    /// User path; `None` = the detected path is used.
    pub root_override: Option<PathBuf>,
    /// For "use detected folder" and suggestions.
    pub detected_root: Option<PathBuf>,
    /// Only for configured platforms (A1).
    pub adapter: Option<AdapterStatusRow>,
}

impl SourceInfo {
    /// Detected, not added (A2).
    pub fn suggested(&self) -> bool {
        !self.configured && self.detected_root.is_some()
    }
}

/// Installed launcher found by the platform's own detection (registry for Steam). No network, no game scan.
pub fn detect_installed(platform: Platform) -> Option<PathBuf> {
    match adapter(platform, None)?.detect() {
        Availability::Available(root) => Some(root),
        _ => None,
    }
}

/// `detect_at(path)`: the normalized launcher root, or `SOURCE_PATH_INVALID`.
pub fn detect_at(platform: Platform, path: &Path) -> Result<PathBuf, CoreErrorCode> {
    require_supported(platform)?;
    match platform {
        Platform::Steam => steam::detect_at(path).ok_or(CoreErrorCode::SourcePathInvalid),
        Platform::Epic => epic::detect_at(path),
        Platform::Gog => gog::detect_at(path),
        Platform::Ubisoft => ubisoft::detect_at(path),
        Platform::Ea => ea::detect_at(path),
        Platform::Battlenet => battlenet::detect_at(path),
        Platform::Local => Err(CoreErrorCode::AdapterUnavailable),
    }
}

/// The adapter for a source: `root_override`, otherwise the detected path.
pub fn adapter(
    platform: Platform,
    root_override: Option<PathBuf>,
) -> Option<Arc<dyn PlatformAdapter>> {
    match platform {
        Platform::Steam => Some(Arc::new(SteamAdapter::with_root(root_override))),
        Platform::Epic => Some(Arc::new(EpicAdapter::with_root(root_override))),
        Platform::Gog => Some(Arc::new(GogAdapter::with_root(root_override))),
        Platform::Ubisoft => Some(Arc::new(UbisoftAdapter::with_root(root_override))),
        Platform::Ea => Some(Arc::new(EaAdapter::with_root(root_override))),
        Platform::Battlenet => Some(Arc::new(BattlenetAdapter::with_root(root_override))),
        Platform::Local => None,
    }
}

struct Row {
    local_enabled: bool,
    root_override: Option<String>,
}

/// The configured (not removed) row of a platform.
fn configured(conn: &Connection, platform: Platform) -> Result<Option<Row>, CoreErrorCode> {
    if !repo::has_table(conn, "platform_source").map_err(internal)? {
        // Reflect the same existing listings as migration 0003 would, without persisting sources.
        let exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM platform_listing WHERE platform = ?1 AND platform <> 'local')",
                [platform.as_str()],
                |r| r.get(0),
            )
            .map_err(internal)?;
        return Ok(exists.then_some(Row {
            local_enabled: true,
            root_override: None,
        }));
    }
    conn.query_row(
        "SELECT local_enabled, root_override FROM platform_source WHERE platform = ?1 AND removed_at IS NULL",
        [platform.as_str()],
        |r| {
            Ok(Row {
                local_enabled: r.get(0)?,
                root_override: r.get(1)?,
            })
        },
    )
    .optional()
    .map_err(internal)
}

/// Every platform of the build with its configuration, detected path and (only if configured) adapter status.
pub fn list(
    conn: &Connection,
    detect: &dyn Fn(Platform) -> Option<PathBuf>,
) -> Result<Vec<SourceInfo>, CoreErrorCode> {
    SUPPORTED
        .iter()
        .map(|&platform| {
            let row = configured(conn, platform)?;
            let account_enabled = row.is_some()
                && repo::has_table(conn, "platform_source").map_err(internal)?
                && crate::store::account::link(conn, platform)
                    .map_err(internal)?
                    .is_some_and(|link| link.enabled);
            Ok(SourceInfo {
                platform,
                account_enabled,
                configured: row.is_some(),
                local_enabled: row.as_ref().is_some_and(|r| r.local_enabled),
                root_override: row
                    .as_ref()
                    .and_then(|r| r.root_override.clone().map(PathBuf::from)),
                detected_root: detect(platform),
                adapter: match row {
                    Some(r) if r.local_enabled => {
                        repo::adapter_status(conn, platform).map_err(internal)?
                    }
                    _ => None,
                },
            })
        })
        .collect()
}

/// `source_suggestions()`: detected platforms that are not configured. Writes nothing.
pub fn suggestions(
    conn: &Connection,
    detect: &dyn Fn(Platform) -> Option<PathBuf>,
) -> Result<Vec<(Platform, PathBuf)>, CoreErrorCode> {
    let mut result = Vec::new();
    for &platform in SUPPORTED {
        if configured(conn, platform)?.is_none() {
            if let Some(root) = detect(platform) {
                result.push((platform, root));
            }
        }
    }
    Ok(result)
}

/// `source_add(platform, 'local', root?)`: adds the platform with local detection on. A given folder must pass
/// `detect_at`, otherwise nothing is stored. Adding a removed platform again revives its row; its listings come
/// back with the same game IDs on the next scan. Returns false if already configured, leaving all settings intact.
pub fn add(
    conn: &Connection,
    platform: Platform,
    root: Option<&Path>,
    now: &str,
) -> Result<bool, CoreErrorCode> {
    add_source(conn, platform, root, true, now)
}

pub fn add_account_source(
    conn: &Connection,
    platform: Platform,
    now: &str,
) -> Result<bool, CoreErrorCode> {
    add_source(conn, platform, None, false, now)
}

fn add_source(
    conn: &Connection,
    platform: Platform,
    root: Option<&Path>,
    local_enabled: bool,
    now: &str,
) -> Result<bool, CoreErrorCode> {
    require_supported(platform)?;
    if configured(conn, platform)?.is_some() {
        return Ok(false);
    }
    let root = root.map(|p| detect_at(platform, p)).transpose()?;
    let tx = conn.unchecked_transaction().map_err(internal)?;
    let changed = tx.execute(
        "INSERT INTO platform_source (platform, local_enabled, root_override, added_at) VALUES (?1, ?4, ?2, ?3)
         ON CONFLICT(platform) DO UPDATE SET local_enabled = ?4, root_override = ?2,
            added_at = ?3, removed_at = NULL WHERE platform_source.removed_at IS NOT NULL",
        params![platform.as_str(), root.map(|p| p.to_string_lossy().into_owned()), now, local_enabled],
    )
    .map_err(internal)? != 0;
    if changed {
        // A retained connection from a previously removed source stays paused until explicitly enabled.
        if repo::has_table(&tx, "account_link").map_err(internal)? {
            crate::store::account::set_enabled(&tx, platform, false).map_err(internal)?;
        }
        complete_onboarding(&tx, now)?;
    }
    tx.commit().map_err(internal)?;
    Ok(changed)
}

/// `source_remove`: soft delete (`removed_at`, local off). No data is deleted. Credentials come with ADR-0015.
pub fn remove(conn: &Connection, platform: Platform, now: &str) -> Result<(), CoreErrorCode> {
    let tx = conn.unchecked_transaction().map_err(internal)?;
    update(
        &tx,
        platform,
        "UPDATE platform_source SET removed_at = ?2, local_enabled = 0 WHERE platform = ?1 AND removed_at IS NULL",
        &now,
    )?;
    if repo::has_table(&tx, "account_link").map_err(internal)? {
        crate::store::account::set_enabled(&tx, platform, false).map_err(internal)?;
    }
    tx.commit().map_err(internal)
}

/// `source_set_enabled(platform, 'local', on)`. Off: no scan any more, listings keep their state (ADR-0004: no
/// scan, no change).
pub fn set_local_enabled(
    conn: &Connection,
    platform: Platform,
    on: bool,
) -> Result<(), CoreErrorCode> {
    update(
        conn,
        platform,
        "UPDATE platform_source SET local_enabled = ?2 WHERE platform = ?1 AND removed_at IS NULL",
        &on,
    )
}

/// `source_set_root(platform, root?)`: `None` = use the detected folder again.
pub fn set_root(
    conn: &Connection,
    platform: Platform,
    root: Option<&Path>,
) -> Result<(), CoreErrorCode> {
    let root = root.map(|p| detect_at(platform, p)).transpose()?;
    update(
        conn,
        platform,
        "UPDATE platform_source SET root_override = ?2 WHERE platform = ?1 AND removed_at IS NULL",
        &root.map(|p| p.to_string_lossy().into_owned()),
    )
}

fn update(
    conn: &Connection,
    platform: Platform,
    sql: &str,
    value: &dyn rusqlite::ToSql,
) -> Result<(), CoreErrorCode> {
    require_supported(platform)?;
    match conn.execute(sql, params![platform.as_str(), value]) {
        Ok(0) => Err(CoreErrorCode::SourceNotConfigured),
        Ok(_) => Ok(()),
        Err(e) => Err(internal(e)),
    }
}

/// `source_rescan(platform)` and the start-up scan: scans only an added platform with local detection on, with
/// the adapter built from its configuration (`adapter_for(root_override)`). Returns the changed game IDs.
pub fn rescan(
    store: &Mutex<Store>,
    platform: Platform,
    adapter_for: impl FnOnce(Option<PathBuf>) -> Option<Arc<dyn PlatformAdapter>>,
    worker: Arc<ScanWorker>,
    timeout: Duration,
) -> Result<Vec<String>, CoreErrorCode> {
    require_supported(platform)?;
    let row = {
        let s = store.lock().unwrap_or_else(|p| p.into_inner());
        if s.read_only_reason().is_some() {
            return Err(CoreErrorCode::AdapterUnavailable);
        }
        configured(s.conn(), platform)?
    };
    let root = match row {
        Some(r) if r.local_enabled => r.root_override.map(PathBuf::from),
        _ => return Err(CoreErrorCode::SourceNotConfigured),
    };
    let adapter = adapter_for(root).ok_or(CoreErrorCode::AdapterUnavailable)?;
    library::refresh(store, adapter, worker, timeout)
        .map_err(internal)?
        .ok_or(CoreErrorCode::AdapterUnavailable)
}

/// Added with local detection on.
pub fn is_active(conn: &Connection, platform: Platform) -> Result<bool, CoreErrorCode> {
    Ok(configured(conn, platform)?.is_some_and(|r| r.local_enabled))
}

pub fn onboarding_done(conn: &Connection) -> Result<bool, CoreErrorCode> {
    for (table, sql) in [
        ("setting", "SELECT EXISTS(SELECT 1 FROM setting WHERE key = 'onboarding_completed' AND value = '1')"),
        ("game", "SELECT EXISTS(SELECT 1 FROM game)"),
        ("platform_source", "SELECT EXISTS(SELECT 1 FROM platform_source)"),
    ] {
        if repo::has_table(conn, table).map_err(internal)?
            && conn.query_row(sql, [], |r| r.get::<_, bool>(0)).map_err(internal)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn complete_onboarding(conn: &Connection, now: &str) -> Result<(), CoreErrorCode> {
    conn.execute(
        "INSERT INTO setting (key, value, updated_at) VALUES ('onboarding_completed', '1', ?1)
         ON CONFLICT(key) DO UPDATE SET value = '1', updated_at = ?1 WHERE setting.value <> '1'",
        [now],
    )
    .map(|_| ())
    .map_err(internal)
}

fn internal(e: rusqlite::Error) -> CoreErrorCode {
    tracing::warn!(error = %e, "source store access failed");
    CoreErrorCode::Internal
}
