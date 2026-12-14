//! Manual executables and overlaps with platform launch targets (ADR-0016).
use crate::domain::{path_key, sort_title, InstallState, Platform};
use crate::store::repo::{self, NewListing};
use rusqlite::{params, Connection};
use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Target,
    Folder,
    Fields,
    Duplicate(String),
    PlatformOwned(String),
    NotFound,
    Storage,
}

impl From<rusqlite::Error> for Error {
    fn from(_: rusqlite::Error) -> Self {
        Self::Storage
    }
}

pub fn executable(path: &Path) -> Result<PathBuf, Error> {
    let exe = |p: &Path| {
        p.extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
    };
    if !path.is_absolute() || !exe(path) {
        return Err(Error::Target);
    }
    let path = path.canonicalize().map_err(|_| Error::Target)?;
    if !exe(&path) || !path.is_file() {
        return Err(Error::Target);
    }
    let mut file = std::fs::File::open(&path).map_err(|_| Error::Target)?;
    let mut dos = [0; 64];
    file.read_exact(&mut dos).map_err(|_| Error::Target)?;
    if &dos[..2] != b"MZ" {
        return Err(Error::Target);
    }
    let offset = u32::from_le_bytes(dos[60..64].try_into().expect("fixed DOS header"));
    let mut pe = [0; 24];
    if offset < 64 || file.seek(SeekFrom::Start(offset.into())).is_err()
        || file.read_exact(&mut pe).is_err() || &pe[..4] != b"PE\0\0"
        || pe[23] & 0x20 != 0 // IMAGE_FILE_DLL
        || pe[22] & 0x02 == 0
    // IMAGE_FILE_EXECUTABLE_IMAGE
    {
        return Err(Error::Target);
    }
    Ok(path)
}

pub fn folder(path: &Path) -> Result<PathBuf, Error> {
    if !path.is_absolute() || !path.is_dir() {
        return Err(Error::Folder);
    }
    path.canonicalize().map_err(|_| Error::Folder)
}

pub fn valid_args(args: &str) -> bool {
    args.chars().count() <= 1024 && !args.contains(['\n', '\r', '\0'])
}

pub fn search_term(path: &Path) -> String {
    product_name(path)
        .and_then(|name| clean_title(&name).map(str::to_owned))
        .or_else(|| {
            path.file_stem()
                .and_then(|part| part.to_str())
                .and_then(clean_title)
                .map(str::to_owned)
        })
        .unwrap_or_default()
}

fn clean_title(title: &str) -> Option<&str> {
    let title = title.trim();
    (!title.is_empty() && title.chars().count() <= 160 && !title.chars().any(char::is_control))
        .then_some(title)
}

#[cfg(windows)]
fn product_name(path: &Path) -> Option<String> {
    use std::{ffi::c_void, os::windows::ffi::OsStrExt, ptr};
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
    };
    let filename: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    // SAFETY: NUL-terminated path. Version data is copied into an owned, bounded buffer.
    let size = unsafe { GetFileVersionInfoSizeW(filename.as_ptr(), ptr::null_mut()) };
    if !(1..=1 << 20).contains(&size) {
        return None;
    }
    let mut data = vec![0u8; size as usize];
    if unsafe { GetFileVersionInfoW(filename.as_ptr(), 0, size, data.as_mut_ptr().cast()) } == 0 {
        return None;
    }
    let query = |key: &str, unit_size: usize| {
        let wide: Vec<u16> = key.encode_utf16().chain([0]).collect();
        let mut value: *mut c_void = ptr::null_mut();
        let mut len = 0u32;
        // SAFETY: the buffer comes from GetFileVersionInfoW; the returned range is checked before reading.
        if unsafe { VerQueryValueW(data.as_ptr().cast(), wide.as_ptr(), &mut value, &mut len) } == 0
        {
            return None;
        }
        let start = (value as usize).checked_sub(data.as_ptr() as usize)?;
        let end = start.checked_add((len as usize).checked_mul(unit_size)?)?;
        data.get(start..end)
    };
    for pair in query(r"\VarFileInfo\Translation", 1)?
        .chunks_exact(4)
        .take(16)
    {
        let language = u16::from_le_bytes([pair[0], pair[1]]);
        let codepage = u16::from_le_bytes([pair[2], pair[3]]);
        let key = format!(r"\StringFileInfo\{language:04x}{codepage:04x}\ProductName");
        if let Some(value) = query(&key, 2) {
            let chars: Vec<_> = value
                .chunks_exact(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                .take_while(|ch| *ch != 0)
                .collect();
            if !chars.is_empty() {
                return String::from_utf16(&chars).ok();
            }
        }
    }
    None
}

#[cfg(not(windows))]
fn product_name(_: &Path) -> Option<String> {
    None
}

/// Keep Windows extended DOS paths and regular DOS paths comparable.
pub fn normalized_path(path: &Path) -> String {
    let resolved = path
        .canonicalize()
        .unwrap_or_else(|_| path.components().collect());
    path_key(&resolved)
}

#[derive(Debug, PartialEq, Eq)]
pub enum Check {
    Available,
    Duplicate(String),
    PlatformOwned(String),
    Reactivatable {
        game_id: String,
        title: String,
        linked: bool,
    },
}

pub fn check(conn: &Connection, exe: &Path) -> rusqlite::Result<Check> {
    let key = normalized_path(exe);
    let mut query = conn.prepare(
        "SELECT g.id,g.display_title,l.platform,i.state,i.launch_exe
         FROM installation i JOIN platform_listing l ON l.id=i.listing_id
         JOIN edition e ON e.id=l.edition_id JOIN game g ON g.id=e.game_id
         WHERE i.launch_exe IS NOT NULL AND e.is_default=1 AND (i.state<>'removed' OR l.platform='local')
         ORDER BY i.state='removed', l.platform<>'local', i.last_verified_at DESC, g.id",
    )?;
    let mut rows = query.query([])?;
    while let Some(row) = rows.next()? {
        let stored: String = row.get(4)?;
        if normalized_path(Path::new(&stored)) != key {
            continue;
        }
        let game_id: String = row.get(0)?;
        let platform: String = row.get(2)?;
        let state: String = row.get(3)?;
        return Ok(match (platform.as_str(), state.as_str()) {
            ("local", "removed") => {
                let linked = repo::has_table(conn, "provider_game_link")? && conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM provider_game_link WHERE game_id=?1 AND provider='steamgriddb')",
                    [&game_id], |r| r.get(0),
                )?;
                Check::Reactivatable {
                    game_id,
                    title: row.get(1)?,
                    linked,
                }
            }
            ("local", _) => Check::Duplicate(game_id),
            _ => Check::PlatformOwned(game_id),
        });
    }
    Ok(Check::Available)
}

pub struct Input<'a> {
    pub exe: &'a Path,
    pub title: &'a str,
    pub args: &'a str,
    pub working_dir: Option<&'a Path>,
    pub install_dir: Option<&'a Path>,
    pub sgdb_id: Option<u32>,
}

#[derive(Debug)]
pub struct Added {
    pub game_id: String,
    pub reactivated: bool,
    pub artwork_requested: bool,
}

pub fn add(conn: &mut Connection, input: Input<'_>, now: &str) -> Result<Added, Error> {
    let exe = executable(input.exe)?;
    let parent = exe.parent().ok_or(Error::Target)?;
    let install = folder(input.install_dir.unwrap_or(parent))?;
    let work = input.working_dir.map(folder).transpose()?;
    let title = clean_title(input.title)
        .filter(|_| valid_args(input.args))
        .ok_or(Error::Fields)?;
    let tx = conn.transaction()?;
    let sort = sort_title(title);
    let install = install.to_str().ok_or(Error::Folder)?;
    let exe = exe.to_str().ok_or(Error::Target)?;
    let working = work
        .as_deref()
        .map(|p| p.to_str().ok_or(Error::Folder))
        .transpose()?;
    let (game_id, reactivated, has_link) = match check(&tx, Path::new(exe))? {
        Check::Duplicate(id) => return Err(Error::Duplicate(id)),
        Check::PlatformOwned(id) => return Err(Error::PlatformOwned(id)),
        Check::Reactivatable {
            game_id, linked, ..
        } => (game_id, true, linked),
        Check::Available => (
            repo::insert_listing(
                &tx,
                &NewListing {
                    platform: Platform::Local,
                    external_id: &uuid::Uuid::new_v4().to_string(),
                    title,
                    sort_title: &sort,
                    classification: crate::domain::Classification::Game,
                    platform_last_played_at: None,
                    install_path: install,
                    state: InstallState::Installed,
                    now,
                },
            )?,
            false,
            false,
        ),
    };
    let listing: String = tx.query_row(
        "SELECT l.id FROM platform_listing l JOIN edition e ON e.id=l.edition_id
         WHERE e.game_id=?1 AND l.platform='local' AND e.is_default=1",
        [&game_id],
        |r| r.get(0),
    )?;
    if reactivated {
        tx.execute(
            "UPDATE game SET display_title=?2,sort_title=?3 WHERE id=?1",
            params![game_id, title, sort],
        )?;
        tx.execute(
            "UPDATE platform_listing SET title_raw=?2,last_seen_at=?3 WHERE id=?1",
            params![listing, title, now],
        )?;
    }
    tx.execute(
        "UPDATE installation SET launch_exe=?2,launch_args=NULLIF(?3,''),working_dir=?4,install_path=?5,
            state='installed',last_verified_at=?6 WHERE listing_id=?1",
        params![listing, exe, input.args, working, install, now],
    )?;
    tx.commit()?;
    let _ = crate::sources::complete_onboarding(conn, now);
    let mut artwork_requested = false;
    if !has_link {
        if let Some(id) = input.sgdb_id {
            artwork_requested = conn.execute(
                "INSERT INTO provider_game_link (game_id,provider,remote_game_id,link_source,matched_by,updated_at)
                 VALUES (?1,'steamgriddb',?2,'user','title',?3) ON CONFLICT(game_id) DO NOTHING",
                params![game_id, id.to_string(), now],
            ).unwrap_or(0) != 0; // This write is separate from the committed local installation.
        }
    }
    Ok(Added {
        game_id,
        reactivated,
        artwork_requested,
    })
}

pub fn remove(conn: &Connection, game_id: &str, now: &str) -> Result<(), Error> {
    let changed = conn.execute(
        "UPDATE installation SET state='removed',last_verified_at=?2 WHERE state<>'removed' AND listing_id IN (
         SELECT l.id FROM platform_listing l JOIN edition e ON e.id=l.edition_id
         WHERE l.platform='local' AND e.game_id=?1)",
        params![game_id, now],
    )?;
    if changed == 0 {
        return Err(Error::NotFound);
    }
    Ok(())
}

#[derive(Debug)]
pub struct Overlap {
    pub manual_game_id: String,
    pub platform_game_id: String,
    pub platform: Platform,
    manual_listing_id: String,
    platform_listing_id: String,
    notified: bool,
}

pub fn record_overlaps(
    conn: &Connection,
    platform: Platform,
    now: &str,
) -> rusqlite::Result<Vec<String>> {
    if platform == Platform::Local || !repo::has_table(conn, "manual_platform_overlap")? {
        return Ok(Vec::new());
    }
    let candidates = launch_targets(conn, platform)?;
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    let mut changed = Vec::new();
    let mut by_path: HashMap<_, Vec<_>> = HashMap::new();
    for target in candidates {
        by_path
            .entry(normalized_path(Path::new(&target.exe)))
            .or_default()
            .push(target);
    }
    for manual in launch_targets(conn, Platform::Local)? {
        if let Some(platforms) = by_path.get(&normalized_path(Path::new(&manual.exe))) {
            for other in platforms {
                if conn.execute(
                    "INSERT OR IGNORE INTO manual_platform_overlap(manual_listing_id,platform_listing_id,detected_at)
                     VALUES(?1,?2,?3)", params![manual.listing_id, other.listing_id, now],
                )? != 0 {
                    changed.push(manual.game_id.clone());
                }
            }
        }
    }
    Ok(changed)
}

struct Target {
    listing_id: String,
    game_id: String,
    exe: String,
}

fn launch_targets(conn: &Connection, platform: Platform) -> rusqlite::Result<Vec<Target>> {
    let mut statement = conn.prepare(
        "SELECT l.id,e.game_id,i.launch_exe FROM platform_listing l JOIN edition e ON e.id=l.edition_id
         JOIN installation i ON i.listing_id=l.id
         WHERE l.platform=?1 AND e.is_default=1 AND i.state<>'removed' AND i.launch_exe IS NOT NULL",
    )?;
    let rows = statement.query_map([platform.as_str()], |r| {
        Ok(Target {
            listing_id: r.get(0)?,
            game_id: r.get(1)?,
            exe: r.get(2)?,
        })
    })?;
    rows.collect()
}

pub fn overlaps(conn: &Connection, visible: &HashSet<&str>) -> rusqlite::Result<Vec<Overlap>> {
    if !repo::has_table(conn, "manual_platform_overlap")? {
        return Ok(Vec::new());
    }
    let mut st = conn.prepare(
        "SELECT em.game_id, ep.game_id, lp.platform, lm.id, lp.id, o.notified_at IS NOT NULL, im.launch_exe, ip.launch_exe
         FROM manual_platform_overlap o
         JOIN platform_listing lm ON lm.id=o.manual_listing_id JOIN edition em ON em.id=lm.edition_id
         JOIN platform_listing lp ON lp.id=o.platform_listing_id JOIN edition ep ON ep.id=lp.edition_id
         JOIN installation im ON im.listing_id=lm.id JOIN installation ip ON ip.listing_id=lp.id
         WHERE o.decision IS NULL AND lm.platform='local' AND lp.platform<>'local'
            AND im.state<>'removed' AND ip.state<>'removed' AND im.launch_exe IS NOT NULL AND ip.launch_exe IS NOT NULL
            AND EXISTS (SELECT 1 FROM platform_source src WHERE src.platform=lp.platform AND src.local_enabled=1 AND src.removed_at IS NULL)
         ORDER BY em.game_id,ep.game_id",
    )?;
    let mut rows = st.query([])?;
    let mut out = Vec::new();
    while let Some(r) = rows.next()? {
        let manual_game_id: String = r.get(0)?;
        let platform_game_id: String = r.get(1)?;
        if !visible.contains(manual_game_id.as_str())
            || !visible.contains(platform_game_id.as_str())
        {
            continue;
        }
        let Some(platform) = Platform::parse(&r.get::<_, String>(2)?) else {
            continue;
        };
        let (a, b): (String, String) = (r.get(6)?, r.get(7)?);
        if normalized_path(Path::new(&a)) == normalized_path(Path::new(&b)) {
            out.push(Overlap {
                manual_game_id,
                platform_game_id,
                platform,
                manual_listing_id: r.get(3)?,
                platform_listing_id: r.get(4)?,
                notified: r.get(5)?,
            });
        }
    }
    Ok(out)
}

pub fn mark_notified(conn: &Connection, pair: &Overlap, now: &str) -> rusqlite::Result<()> {
    if !pair.notified {
        conn.execute(
            "UPDATE manual_platform_overlap SET notified_at=?3 WHERE manual_listing_id=?1 AND platform_listing_id=?2 AND notified_at IS NULL",
            params![pair.manual_listing_id, pair.platform_listing_id, now],
        )?;
    }
    Ok(())
}

impl Overlap {
    pub fn needs_notification(&self) -> bool {
        !self.notified
    }
}

pub fn keep_both(conn: &Connection, manual: &str, platform: &str, now: &str) -> Result<(), Error> {
    let visible = HashSet::from([manual, platform]);
    let pair = overlaps(conn, &visible)?
        .into_iter()
        .find(|pair| pair.manual_game_id == manual && pair.platform_game_id == platform)
        .ok_or(Error::NotFound)?;
    conn.execute(
        "UPDATE manual_platform_overlap SET decision='keep_both',decided_at=?3 WHERE manual_listing_id=?1 AND platform_listing_id=?2",
        params![pair.manual_listing_id,pair.platform_listing_id,now],
    )?;
    Ok(())
}
