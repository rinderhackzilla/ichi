//! Sound packs for the fullscreen mode (ADR-0022), modelled on the Decky plugin Audio Loader (MIT; no code taken).
//!
//! A pack is a folder in `<app data>\sounds` with a `pack.json`. ICHI reads two layouts:
//! - ICHI's own: `{"name": …, "author": …, "sounds": {"move": "tick.wav", …}, "music": "loop.ogg"}`
//! - Audio Loader's: `{"name": …, "mappings": {"deck_ui_navigation.wav": ["a.wav"]}, "music": true}` with the Steam
//!   Deck file names (`deck_ui_navigation.wav`, …, `menu_music.mp3`) in the folder or in `mappings`.
//!
//! Only plain file names inside the pack folder are served, only audio types, and only up to a size limit, so a
//! `pack.json` cannot point ICHI at other files.
use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};

/// The moments ICHI plays a sound for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SoundEvent {
    Move,
    Select,
    Back,
    Open,
    Launch,
    Toast,
    Music,
}

impl SoundEvent {
    pub const ALL: [SoundEvent; 7] = [
        Self::Move,
        Self::Select,
        Self::Back,
        Self::Open,
        Self::Launch,
        Self::Toast,
        Self::Music,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Move => "move",
            Self::Select => "select",
            Self::Back => "back",
            Self::Open => "open",
            Self::Launch => "launch",
            Self::Toast => "toast",
            Self::Music => "music",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|event| event.key() == key)
    }

    /// Audio Loader / Steam Deck file names for this moment, best match first.
    fn deck_names(self) -> &'static [&'static str] {
        match self {
            Self::Move => &["deck_ui_navigation.wav"],
            Self::Select => &["deck_ui_default_activation.wav"],
            Self::Back => &["deck_ui_out_of_game_detail.wav", "deck_ui_hide_modal.wav"],
            Self::Open => &["deck_ui_into_game_detail.wav", "deck_ui_show_modal.wav"],
            Self::Launch => &["deck_ui_launch_game.wav"],
            Self::Toast => &["deck_ui_toast.wav"],
            Self::Music => &["menu_music.mp3"],
        }
    }

    fn max_bytes(self) -> u64 {
        if self == Self::Music {
            40 * 1024 * 1024
        } else {
            4 * 1024 * 1024
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoundPack {
    /// The folder name; the pack's ID in settings.
    pub id: String,
    pub name: String,
    pub author: Option<String>,
    pub description: Option<String>,
    /// Moments the pack has a sound for.
    pub events: Vec<SoundEvent>,
}

const MAX_PACKS: usize = 64;

/// Pack ID for Steam's own Steam Deck UI sounds (`<steam>\steamui\sounds`), the files Audio Loader replaces.
/// They are read in place and never copied or bundled. `:` keeps it apart from folder IDs (`safe_id`).
pub const STEAM_PACK: &str = "steam:deck";

/// A regular, non-empty file within the moment's size limit (no links).
fn usable(path: PathBuf, event: SoundEvent) -> Option<PathBuf> {
    let meta = std::fs::symlink_metadata(&path).ok()?;
    (meta.is_file() && meta.len() > 0 && meta.len() <= event.max_bytes()).then_some(path)
}

/// Steam's Deck sound for one moment, from the folder `<steam>\steamui\sounds`.
pub fn resolve_steam(sounds: &Path, event: SoundEvent) -> Option<PathBuf> {
    event
        .deck_names()
        .iter()
        .find_map(|name| usable(sounds.join(name), event))
}

/// The Steam Deck pack when the Steam installation has its UI sounds.
pub fn steam_pack(sounds: &Path) -> Option<SoundPack> {
    let events: Vec<SoundEvent> = SoundEvent::ALL
        .into_iter()
        .filter(|event| resolve_steam(sounds, *event).is_some())
        .collect();
    (!events.is_empty()).then(|| SoundPack {
        id: STEAM_PACK.to_owned(),
        name: "Steam Deck".to_owned(),
        author: Some("Valve".to_owned()),
        description: Some(sounds.display().to_string()),
        events,
    })
}
const MAX_PACK_JSON: u64 = 256 * 1024;

/// A folder name that is safe as a pack ID: no path separators, no `..`, printable, at most 80 characters.
pub fn safe_id(id: &str) -> bool {
    !id.is_empty()
        && id.chars().count() <= 80
        && id != "."
        && id != ".."
        && !id.chars().any(|c| {
            c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
        })
}

/// A plain audio file name (no folders) with an allowed extension.
fn safe_file(name: &str) -> bool {
    safe_id(name) && mime(Path::new(name)).is_some()
}

/// The MIME type for an allowed audio file.
pub fn mime(path: &Path) -> Option<&'static str> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "wav" => Some("audio/wav"),
        "ogg" | "oga" => Some("audio/ogg"),
        "opus" => Some("audio/ogg"),
        "mp3" => Some("audio/mpeg"),
        "flac" => Some("audio/flac"),
        "m4a" => Some("audio/mp4"),
        _ => None,
    }
}

fn read_manifest(dir: &Path) -> Option<Value> {
    let path = dir.join("pack.json");
    let meta = std::fs::symlink_metadata(&path).ok()?;
    if !meta.is_file() || meta.len() > MAX_PACK_JSON {
        return None;
    }
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

fn text(manifest: &Value, key: &str, max: usize) -> Option<String> {
    let value = manifest.get(key)?.as_str()?.trim();
    (!value.is_empty()).then(|| {
        value
            .chars()
            .filter(|c| !c.is_control())
            .take(max)
            .collect()
    })
}

/// File names a manifest names for one moment, in order of preference.
fn candidates(manifest: &Value, event: SoundEvent) -> Vec<String> {
    let mut names = Vec::new();
    fn push(names: &mut Vec<String>, value: Option<&Value>) {
        match value {
            Some(Value::String(name)) => names.push(name.clone()),
            Some(Value::Array(list)) => {
                names.extend(list.iter().filter_map(|v| v.as_str().map(str::to_owned)))
            }
            _ => {}
        }
    }
    if let Some(sounds) = manifest.get("sounds").and_then(Value::as_object) {
        // ICHI layout
        if event == SoundEvent::Music {
            push(&mut names, manifest.get("music").filter(|v| v.is_string()));
        } else {
            push(&mut names, sounds.get(event.key()));
        }
    } else {
        // Audio Loader layout: `mappings` first, then the Deck file names themselves.
        let ignored: Vec<&str> = manifest
            .get("ignore")
            .and_then(Value::as_array)
            .map(|l| l.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let mappings = manifest.get("mappings").and_then(Value::as_object);
        for deck in event.deck_names() {
            if ignored.contains(deck) {
                continue;
            }
            push(&mut names, mappings.and_then(|m| m.get(*deck)));
            names.push((*deck).to_owned());
        }
        if event == SoundEvent::Music {
            push(&mut names, manifest.get("music").filter(|v| v.is_string()));
        }
    }
    names.retain(|name| safe_file(name));
    names
}

/// The audio file for one moment of a pack, after every check; `None` when the pack has none.
pub fn resolve(root: &Path, pack_id: &str, event: SoundEvent) -> Option<PathBuf> {
    if !safe_id(pack_id) {
        return None;
    }
    let dir = root.join(pack_id);
    // A linked folder is not a pack: everything served stays inside the sounds folder.
    if !std::fs::symlink_metadata(&dir).ok()?.is_dir() {
        return None;
    }
    let manifest = read_manifest(&dir)?;
    candidates(&manifest, event)
        .into_iter()
        .find_map(|name| usable(dir.join(name), event))
}

/// All packs in `root` (folders with a readable `pack.json`), sorted by name.
pub fn scan(root: &Path) -> Vec<SoundPack> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut packs: Vec<SoundPack> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|id| safe_id(id))
        .take(MAX_PACKS)
        .filter_map(|id| {
            let manifest = read_manifest(&root.join(&id))?;
            let events: Vec<SoundEvent> = SoundEvent::ALL
                .into_iter()
                .filter(|event| resolve(root, &id, *event).is_some())
                .collect();
            Some(SoundPack {
                name: text(&manifest, "name", 60).unwrap_or_else(|| id.clone()),
                author: text(&manifest, "author", 60),
                description: text(&manifest, "description", 200),
                events,
                id,
            })
        })
        .collect();
    packs.sort_by_key(|pack| pack.name.to_lowercase());
    packs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack(root: &Path, id: &str, manifest: &str, files: &[(&str, usize)]) {
        let dir = root.join(id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("pack.json"), manifest).unwrap();
        for (name, size) in files {
            std::fs::write(dir.join(name), vec![1u8; *size]).unwrap();
        }
    }

    #[test]
    fn reads_ichi_and_audio_loader_packs() {
        let root = tempfile::tempdir().unwrap();
        pack(
            root.path(),
            "clean",
            r#"{"name":"Clean","author":"Joe","sounds":{"move":"tick.wav","select":"ok.ogg"},"music":"loop.mp3"}"#,
            &[("tick.wav", 10), ("ok.ogg", 10), ("loop.mp3", 10)],
        );
        pack(
            root.path(),
            "deck",
            r#"{"name":"Deck Pack","mappings":{"deck_ui_default_activation.wav":["click.wav"]},"ignore":["deck_ui_toast.wav"]}"#,
            &[
                ("deck_ui_navigation.wav", 10),
                ("click.wav", 10),
                ("deck_ui_hide_modal.wav", 10),
                ("deck_ui_toast.wav", 10),
            ],
        );
        pack(
            root.path(),
            "music",
            r#"{"name":"Lounge","music":true}"#,
            &[("menu_music.mp3", 10)],
        );
        std::fs::create_dir_all(root.path().join("no-manifest")).unwrap();

        let packs = scan(root.path());
        assert_eq!(
            packs.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
            ["clean", "deck", "music"]
        );
        assert_eq!(
            packs[0].events,
            [SoundEvent::Move, SoundEvent::Select, SoundEvent::Music]
        );
        assert_eq!(packs[0].author.as_deref(), Some("Joe"));
        assert_eq!(
            packs[1].events,
            [SoundEvent::Move, SoundEvent::Select, SoundEvent::Back]
        );
        assert_eq!(packs[2].events, [SoundEvent::Music]);
        assert_eq!(
            resolve(root.path(), "deck", SoundEvent::Select)
                .unwrap()
                .file_name()
                .unwrap(),
            "click.wav"
        );
    }

    #[test]
    fn never_serves_files_outside_the_pack_or_of_other_types() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("secret.wav"), [1u8; 10]).unwrap();
        pack(
            root.path(),
            "evil",
            r#"{"name":"Evil","sounds":{"move":"../secret.wav","select":"C:\\Windows\\win.ini","back":"notes.txt","open":"big.wav"}}"#,
            &[("notes.txt", 10), ("big.wav", 5 * 1024 * 1024)],
        );
        for event in SoundEvent::ALL {
            assert_eq!(resolve(root.path(), "evil", event), None, "{event:?}");
        }
        assert_eq!(resolve(root.path(), "..", SoundEvent::Move), None);
        assert_eq!(resolve(root.path(), "evil/../evil", SoundEvent::Move), None);
        assert!(!safe_id("a\\b") && !safe_id("..") && safe_id("Lo-Fi Pack (v2)"));
    }

    #[test]
    fn steam_pack_reads_the_deck_files_in_place() {
        let sounds = tempfile::tempdir().unwrap();
        assert_eq!(steam_pack(sounds.path()), None);
        std::fs::write(sounds.path().join("deck_ui_navigation.wav"), [1u8; 8]).unwrap();
        std::fs::write(sounds.path().join("deck_ui_hide_modal.wav"), [1u8; 8]).unwrap();
        std::fs::write(sounds.path().join("deck_ui_toast.wav"), []).unwrap();
        let pack = steam_pack(sounds.path()).expect("pack");
        assert_eq!(pack.id, STEAM_PACK);
        assert_eq!(pack.events, [SoundEvent::Move, SoundEvent::Back]);
        assert_eq!(
            resolve_steam(sounds.path(), SoundEvent::Back),
            Some(sounds.path().join("deck_ui_hide_modal.wav"))
        );
        assert!(!safe_id(STEAM_PACK));
    }
}
