//! Storage for user-selected and derived artwork (ADR-0010, ADR-0014).
pub mod launcher;
pub mod process;

use rusqlite::{params, Connection, OptionalExtension};
use std::io::Write;
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Cover,
    Hero,
    Logo,
    Icon,
}

impl Kind {
    pub const ALL: [Self; 4] = [Self::Cover, Self::Hero, Self::Logo, Self::Icon];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cover => "cover",
            Self::Hero => "hero",
            Self::Logo => "logo",
            Self::Icon => "icon",
        }
    }

    pub fn parse(kind: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.as_str() == kind)
    }
}

#[derive(Debug)]
pub struct Active {
    pub id: String,
    pub source: String,
    pub author: Option<String>,
    pub manual: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SaveError {
    InvalidImage,
    MissingGame,
    SelectionChanged,
    Storage,
}

pub fn active(conn: &Connection, game_id: &str, kind: Kind) -> rusqlite::Result<Option<Active>> {
    if !crate::store::repo::has_table(conn, "artwork")? {
        return Ok(None);
    }
    conn.query_row(
        "SELECT id, source, author_name, is_override FROM artwork WHERE game_id=?1 AND kind=?2
         ORDER BY is_override DESC, source='steam_librarycache' DESC, created_at DESC, id LIMIT 1",
        params![game_id, kind.as_str()],
        |r| {
            Ok(Active {
                id: r.get(0)?,
                source: r.get(1)?,
                author: r.get(2)?,
                manual: r.get(3)?,
            })
        },
    )
    .optional()
}

pub struct Selection<'a> {
    pub game_id: &'a str,
    pub kind: Kind,
    pub remote_game: u32,
    pub remote_asset: u32,
    pub author: Option<&'a str>,
    /// The manual record the user saw and agreed to replace, if there was one.
    pub replace_id: Option<&'a str>,
    /// Only for an explicit fill action on a manually added game.
    pub missing_only: bool,
}

pub fn save_grid(
    store: &std::sync::Mutex<crate::store::Store>,
    root: &Path,
    choice: Selection<'_>,
    bytes: &[u8],
) -> Result<Option<String>, SaveError> {
    let image = process::process(bytes).ok_or(SaveError::InvalidImage)?;
    if !safe_component(choice.game_id) {
        return Err(SaveError::MissingGame);
    }
    let id = uuid::Uuid::new_v4().to_string();
    let filename = format!("{}-{id}.{}", choice.kind.as_str(), image.ext);
    let relative = format!("{}/{}", choice.game_id, filename);
    let thumbnail = thumb_rel(Path::new(&relative), image.has_alpha).ok_or(SaveError::Storage)?;
    let dir = store_dir(root, choice.game_id).map_err(|_| SaveError::Storage)?;
    let original = dir.join(filename);
    let thumb = dir.join(thumbnail.file_name().ok_or(SaveError::Storage)?);
    write_new(&original, bytes).map_err(|_| SaveError::Storage)?;
    if write_new(&thumb, &image.thumb).is_err() {
        let _ = std::fs::remove_file(&original);
        return Err(SaveError::Storage);
    }

    let persisted = (|| {
        let mut store = store.lock().map_err(|_| SaveError::Storage)?;
        if store.read_only_reason().is_some() {
            return Err(SaveError::Storage);
        }
        let tx = store
            .conn_mut()
            .transaction()
            .map_err(|_| SaveError::Storage)?;
        let current_link: Option<String> = tx.query_row(
            "SELECT remote_game_id FROM provider_game_link WHERE game_id=?1 AND provider='steamgriddb'",
            [choice.game_id], |r| r.get(0),
        ).optional().map_err(|_| SaveError::Storage)?;
        if current_link.as_deref() != Some(&choice.remote_game.to_string()) {
            return Err(SaveError::SelectionChanged);
        }
        let active = active(&tx, choice.game_id, choice.kind).map_err(|_| SaveError::Storage)?;
        let mut replaced = None;
        if choice.missing_only {
            if active.is_some() {
                return Ok(None);
            }
        } else {
            let manual_id = active.as_ref().filter(|a| a.manual).map(|a| a.id.as_str());
            if manual_id != choice.replace_id {
                return Err(SaveError::SelectionChanged);
            }
            if let Some(old) = manual_id {
                replaced = Some(tx.query_row(
                    "DELETE FROM artwork WHERE id=?1 AND is_override=1 RETURNING file_path,has_alpha",
                    [old], |r| Ok((r.get::<_, String>(0)?, r.get::<_, bool>(1)?)),
                ).map_err(|_| SaveError::Storage)?);
            }
        }
        let source = if choice.missing_only {
            "steamgriddb_auto"
        } else {
            "steamgriddb"
        };
        tx.execute(
            "INSERT INTO artwork (id,game_id,kind,source,is_override,file_path,width,height,dominant_color,
                has_alpha,created_at,remote_asset_id,remote_game_id,author_name)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
            params![id, choice.game_id, choice.kind.as_str(), source, !choice.missing_only, relative,
                image.width, image.height, image.dominant_color, image.has_alpha, crate::domain::now_iso(),
                choice.remote_asset.to_string(), choice.remote_game.to_string(), choice.author],
        ).map_err(|_| SaveError::Storage)?;
        tx.commit().map_err(|_| SaveError::Storage)?;
        if let Some((path, alpha)) = replaced {
            delete_unreferenced(store.conn(), root, &path, alpha);
        }
        Ok(Some(id))
    })();
    if !matches!(persisted, Ok(Some(_))) {
        let _ = std::fs::remove_file(&original);
        let _ = std::fs::remove_file(&thumb);
    }
    persisted
}

/// Remove just the confirmed SteamGridDB selection. Local files and automatic sources stay available.
pub fn remove_grid(
    store: &std::sync::Mutex<crate::store::Store>,
    root: &Path,
    game_id: &str,
    id: &str,
) -> Result<(), SaveError> {
    let store = store.lock().map_err(|_| SaveError::Storage)?;
    if store.read_only_reason().is_some() {
        return Err(SaveError::Storage);
    }
    let conn = store.conn();
    let (path, alpha): (String, bool) = conn.query_row(
        "DELETE FROM artwork WHERE id=?1 AND game_id=?2 AND source='steamgriddb' AND is_override=1
         RETURNING file_path,has_alpha",
        params![id, game_id], |r| Ok((r.get(0)?, r.get(1)?)),
    ).optional().map_err(|_| SaveError::Storage)?.ok_or(SaveError::SelectionChanged)?;
    delete_unreferenced(conn, root, &path, alpha);
    Ok(())
}

fn delete_unreferenced(conn: &Connection, root: &Path, path: &str, alpha: bool) {
    if !conn
        .query_row(
            "SELECT NOT EXISTS(SELECT 1 FROM artwork WHERE file_path=?1)",
            [path],
            |row| row.get::<_, bool>(0),
        )
        .unwrap_or(false)
    {
        return;
    }
    let path = Path::new(path);
    let thumb = thumb_rel(path, alpha);
    for relative in std::iter::once(path).chain(thumb.as_deref()) {
        if let Some(file) = served_path(root, relative) {
            let _ = std::fs::remove_file(file);
        }
    }
}

fn store_dir(root: &Path, game_id: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(root)?;
    let root = root.canonicalize()?;
    let dir = root.join(game_id);
    std::fs::create_dir_all(&dir)?;
    let dir = dir.canonicalize()?;
    if dir.parent() != Some(root.as_path()) {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    Ok(dir)
}

fn write_new(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)?;
    if let Err(error) = file.write_all(bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = std::fs::remove_file(path);
        return Err(error);
    }
    Ok(())
}

pub fn safe_component(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
}

pub fn thumb_rel(relative: &Path, alpha: bool) -> Option<PathBuf> {
    let stem = relative.file_stem()?.to_str()?;
    let ext = if alpha { "png" } else { "jpg" };
    Some(relative.with_file_name(format!("{stem}.w300.{ext}")))
}

pub fn served_path(root: &Path, relative: &Path) -> Option<PathBuf> {
    if !relative
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
    {
        return None;
    }
    let root = root.canonicalize().ok()?;
    let path = root.join(relative).canonicalize().ok()?;
    (path.starts_with(&root) && path.is_file()).then_some(path)
}
