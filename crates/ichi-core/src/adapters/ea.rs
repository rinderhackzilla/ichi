//! EA app adapter (ADR-0013 #50/#51, ADR-0018): read-only, offline, no login, no encrypted EA caches.
//!
//! The EA app registers every game it installs as a Windows Uninstall entry whose `UninstallString` points to
//! `...\EAInstaller\<game>\Cleanup.exe`. The game folder (`InstallLocation`) holds `__Installer\installerdata.xml`
//! with the game's content IDs and localized titles; the first content ID is the listing's `external_id`.
//! Games start only through the EA app: `origin2://game/launch?offerIds=<content id>`.
//!
//! The Origin GOG Galaxy plugin (FriendsOfGalaxy/galaxy-integration-origin) carries no license, so it was read as
//! a reference for the URI only (P5); nothing of it is used.
use super::win::{self, RegKeyValues};
use crate::domain::{
    AdapterError, Availability, Classification, CoreErrorCode, InstallState, Platform,
    PlatformAdapter, ScanListing, ScanSnapshot,
};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub const CLIENT_EXE: &str = "EADesktop.exe";
pub const CLIENT_KEY: &str = r"SOFTWARE\Electronic Arts\EA Desktop";
/// The manifest inside a game folder.
pub const MANIFEST: &str = r"__Installer\installerdata.xml";
/// Manifests are small; anything larger is not read (defensive limit).
const MANIFEST_LIMIT: u64 = 2 * 1024 * 1024;
/// Title locales in order of preference (Joe's UI is German).
const LOCALES: [&str; 3] = ["de_DE", "en_US", "en_GB"];

pub struct EaAdapter {
    client_dir: Option<PathBuf>,
}

impl EaAdapter {
    pub fn new(client_dir: Option<PathBuf>) -> Self {
        EaAdapter { client_dir }
    }

    pub fn with_root(root_override: Option<PathBuf>) -> Self {
        Self::new(root_override.or_else(client_dir_from_registry))
    }
}

/// `detect_at(path)`: the folder that holds `EADesktop.exe` (the user may pick it or its parent).
pub fn detect_at(path: &Path) -> Result<PathBuf, CoreErrorCode> {
    if !path.is_absolute() {
        return Err(CoreErrorCode::SourcePathInvalid);
    }
    [path.to_path_buf(), path.join("EA Desktop")]
        .into_iter()
        .find(|dir| dir.join(CLIENT_EXE).is_file())
        .ok_or(CoreErrorCode::SourcePathInvalid)
}

fn client_dir_from_registry() -> Option<PathBuf> {
    if let Some(exe) = win::machine_value(CLIENT_KEY, "DesktopAppPath") {
        let dir = Path::new(exe.trim().trim_matches('"'))
            .parent()?
            .to_string_lossy()
            .into_owned();
        if let Some(dir) = win::normalize_dir(&dir) {
            return Some(PathBuf::from(dir));
        }
    }
    let dir = win::machine_value(CLIENT_KEY, "InstallLocation")?;
    win::normalize_dir(&dir).map(PathBuf::from)
}

impl PlatformAdapter for EaAdapter {
    fn platform(&self) -> Platform {
        Platform::Ea
    }

    fn detect(&self) -> Availability {
        match &self.client_dir {
            Some(dir) => detect_at(dir).map_or(Availability::NotInstalled, Availability::Available),
            None => Availability::NotInstalled,
        }
    }

    fn scan(&self) -> Result<ScanSnapshot, AdapterError> {
        let entries = win::uninstall_entries(&[
            "DisplayName",
            "InstallLocation",
            "UninstallString",
            "Publisher",
        ]);
        Ok(scan_games(&entries, &read_manifest, &|p| p.is_dir()))
    }
}

fn read_manifest(dir: &Path) -> Option<String> {
    let path = dir.join(MANIFEST);
    let meta = std::fs::metadata(&path).ok()?;
    if !meta.is_file() || meta.len() > MANIFEST_LIMIT {
        return None;
    }
    std::fs::read_to_string(path).ok()
}

/// An EA content / offer ID as it appears in manifests (`1035052`, `Origin.OFR.50.0002694`, `SIMS4.OFF.SOLP.0x0000000000030553`).
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// Whether an Uninstall entry belongs to a game the EA app installed.
pub fn is_ea_entry(entry: &RegKeyValues) -> bool {
    let uninstall = entry
        .get("UninstallString")
        .unwrap_or_default()
        .to_ascii_lowercase();
    let publisher = entry
        .get("Publisher")
        .unwrap_or_default()
        .to_ascii_lowercase();
    uninstall.contains(r"\eainstaller\") || publisher.starts_with("electronic arts")
}

/// Content IDs and the preferred title of an `installerdata.xml`. Tolerant string scan: only `<contentID>` and
/// `<gameTitle locale="…">` (newer manifests) or `<localeInfo locale="…"><title>` (older ones) are read.
pub fn parse_manifest(xml: &str) -> (Vec<String>, Option<String>) {
    let ids = elements(xml, "contentID")
        .into_iter()
        .map(|s| xml_text(&s))
        .filter(|id| valid_id(id))
        .collect();
    let mut titles: Vec<(String, String)> = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<gameTitle") {
        let tag_end = match rest[start..].find('>') {
            Some(i) => start + i,
            None => break,
        };
        let tag = &rest[start..tag_end];
        let Some(close) = rest[tag_end..].find("</gameTitle>") else {
            break;
        };
        let text = xml_text(&rest[tag_end + 1..tag_end + close]);
        titles.push((attr(tag, "locale").unwrap_or_default(), text));
        rest = &rest[tag_end + close..];
    }
    let mut rest = xml;
    while let Some(start) = rest.find("<localeInfo") {
        let tag_end = match rest[start..].find('>') {
            Some(i) => start + i,
            None => break,
        };
        let locale = attr(&rest[start..tag_end], "locale").unwrap_or_default();
        let Some(close) = rest[tag_end..].find("</localeInfo>") else {
            break;
        };
        let block = &rest[tag_end..tag_end + close];
        if let Some(title) = elements(block, "title").into_iter().next() {
            titles.push((locale, xml_text(&title)));
        }
        rest = &rest[tag_end + close..];
    }
    titles.retain(|(_, t)| !t.is_empty());
    let title = LOCALES
        .iter()
        .find_map(|loc| titles.iter().find(|(l, _)| l.eq_ignore_ascii_case(loc)))
        .or(titles.first())
        .map(|(_, t)| t.clone());
    (ids, title)
}

fn elements(xml: &str, name: &str) -> Vec<String> {
    let (open, close) = (format!("<{name}>"), format!("</{name}>"));
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(i) = rest.find(&open) {
        let body = &rest[i + open.len()..];
        let Some(j) = body.find(&close) else { break };
        out.push(body[..j].to_owned());
        rest = &body[j + close.len()..];
    }
    out
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let needle = format!("{name}=\"");
    let i = tag.find(&needle)? + needle.len();
    let j = tag[i..].find('"')?;
    Some(tag[i..i + j].to_owned())
}

/// Text content with CDATA and the five predefined entities resolved, whitespace trimmed.
fn xml_text(raw: &str) -> String {
    let raw = raw.trim();
    let raw = raw
        .strip_prefix("<![CDATA[")
        .and_then(|r| r.strip_suffix("]]>"))
        .unwrap_or(raw);
    raw.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
        .trim()
        .to_owned()
}

/// The pure scan rules: EA Uninstall entries → manifest → listing. Entries without a readable manifest are EA
/// software that is no game (the EA app itself, tools) and are skipped without error; a manifest without a valid
/// content ID is reported under the entry's key.
pub fn scan_games(
    entries: &[RegKeyValues],
    read: &dyn Fn(&Path) -> Option<String>,
    is_dir: &dyn Fn(&Path) -> bool,
) -> ScanSnapshot {
    let mut snap = ScanSnapshot::default();
    let mut seen = BTreeSet::new();
    let mut entries: Vec<&RegKeyValues> = entries.iter().filter(|e| is_ea_entry(e)).collect();
    entries.sort_by(|a, b| a.key.cmp(&b.key));
    for entry in entries {
        let Some(dir) = entry.get("InstallLocation").and_then(win::normalize_dir) else {
            continue;
        };
        let install_path = PathBuf::from(&dir);
        let Some(xml) = read(&install_path) else {
            continue;
        };
        let (ids, title) = parse_manifest(&xml);
        let Some(id) = ids.into_iter().next() else {
            tracing::warn!("ea manifest without content id");
            snap.unattributed_errors = true;
            continue;
        };
        if !seen.insert(id.clone()) {
            continue;
        }
        let title = match title.or_else(|| entry.get("DisplayName").map(str::to_owned)) {
            Some(t) => t,
            None => {
                snap.fallback_titles.insert(id.clone());
                win::folder_name(&dir).unwrap_or(&id).to_owned()
            }
        };
        snap.listings.push(ScanListing {
            external_id: id,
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

/// `origin2://game/launch?offerIds=<id>` (ADR-0013 #51); the EA app still answers the Origin scheme.
pub fn launch_uri(id: &str) -> Option<String> {
    valid_id(id).then(|| format!("origin2://game/launch?offerIds={id}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEW: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<DiPManifest version="4.0">
  <contentIDs>
    <contentID>1035052</contentID>
    <contentID>1035053</contentID>
  </contentIDs>
  <gameTitles>
    <gameTitle locale="en_US">Battlefield™ 1</gameTitle>
    <gameTitle locale="de_DE"><![CDATA[Battlefield™ 1 (DE)]]></gameTitle>
  </gameTitles>
</DiPManifest>"#;

    const OLD: &str = r#"<game><metadata>
  <localeInfo locale="en_US"><title>Mass Effect &amp; Friends</title></localeInfo>
</metadata><contentIDs><contentID>Origin.OFR.50.0002694</contentID></contentIDs></game>"#;

    #[test]
    fn manifests_give_ids_and_the_preferred_title() {
        assert_eq!(
            parse_manifest(NEW),
            (
                vec!["1035052".to_owned(), "1035053".to_owned()],
                Some("Battlefield™ 1 (DE)".to_owned())
            )
        );
        assert_eq!(
            parse_manifest(OLD),
            (
                vec!["Origin.OFR.50.0002694".to_owned()],
                Some("Mass Effect & Friends".to_owned())
            )
        );
        assert_eq!(parse_manifest("<contentID>a b</contentID>"), (vec![], None));
    }

    #[test]
    fn only_ea_entries_with_manifests_become_listings() {
        let bf1 = RegKeyValues::new(
            "{BF1}",
            &[
                ("DisplayName", "Battlefield 1"),
                (
                    "InstallLocation",
                    r"C:\Program Files\EA Games\Battlefield 1\",
                ),
                (
                    "UninstallString",
                    r#""C:\Program Files\Common Files\EAInstaller\Battlefield 1\Cleanup.exe" uninstall_game"#,
                ),
            ],
        );
        let me = RegKeyValues::new(
            "{ME}",
            &[
                ("Publisher", "Electronic Arts, Inc."),
                ("InstallLocation", r"D:\Games\Mass Effect"),
            ],
        );
        let app = RegKeyValues::new(
            "EA Desktop",
            &[
                ("Publisher", "Electronic Arts"),
                (
                    "InstallLocation",
                    r"C:\Program Files\Electronic Arts\EA Desktop",
                ),
            ],
        );
        let other = RegKeyValues::new("Steam App 1", &[("InstallLocation", r"C:\Steam\common\x")]);
        let read = |p: &Path| match p.to_string_lossy().as_ref() {
            r"C:\Program Files\EA Games\Battlefield 1" => Some(NEW.to_owned()),
            r"D:\Games\Mass Effect" => Some(OLD.to_owned()),
            r"C:\Steam\common\x" => panic!("non-EA entry must not be read"),
            _ => None,
        };
        let snap = scan_games(&[me, bf1, app, other], &read, &|p| {
            p.to_string_lossy().starts_with("C:")
        });
        let got: Vec<_> = snap
            .listings
            .iter()
            .map(|l| (l.external_id.as_str(), l.title.as_str(), l.state))
            .collect();
        assert_eq!(
            got,
            [
                ("1035052", "Battlefield™ 1 (DE)", InstallState::Installed),
                (
                    "Origin.OFR.50.0002694",
                    "Mass Effect & Friends",
                    InstallState::Missing
                ),
            ]
        );
        assert!(!snap.unattributed_errors);
    }

    #[test]
    fn launch_uri_is_restricted() {
        assert_eq!(
            launch_uri("Origin.OFR.50.0002694").as_deref(),
            Some("origin2://game/launch?offerIds=Origin.OFR.50.0002694")
        );
        assert_eq!(launch_uri("1&autoDownload=1"), None);
        assert_eq!(launch_uri(""), None);
    }
}
