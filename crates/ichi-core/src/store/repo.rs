//! Queries per aggregate. Functions take `&Connection` so `library::reconcile` can run them in one transaction.
use crate::domain::{
    effective_classification, Classification, CoreErrorCode, InstallState, Platform,
};
use rusqlite::{params, Connection, OptionalExtension};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListingRow {
    pub listing_id: String,
    pub game_id: String,
    pub installation_id: String,
    pub external_id: String,
    pub title_raw: String,
    pub classification: Classification,
    pub classification_override: Option<Classification>,
    pub platform_last_played_at: Option<String>,
    pub install_path: String,
    pub state: InstallState,
}

const LISTING_SELECT: &str =
    "SELECT l.id, e.game_id, i.id, l.external_id, l.title_raw, l.classification,
        l.classification_override, l.platform_last_played_at, i.install_path, i.state
    FROM platform_listing l
    JOIN edition e ON e.id = l.edition_id
    JOIN installation i ON i.listing_id = l.id";

fn listing_row(r: &rusqlite::Row) -> rusqlite::Result<ListingRow> {
    let class: String = r.get(5)?;
    let over: Option<String> = r.get(6)?;
    let state: String = r.get(9)?;
    Ok(ListingRow {
        listing_id: r.get(0)?,
        game_id: r.get(1)?,
        installation_id: r.get(2)?,
        external_id: r.get(3)?,
        title_raw: r.get(4)?,
        classification: Classification::parse(&class).unwrap_or(Classification::Game),
        classification_override: over.as_deref().and_then(Classification::parse),
        platform_last_played_at: r.get(7)?,
        install_path: r.get(8)?,
        state: InstallState::parse(&state).unwrap_or(InstallState::Missing),
    })
}

/// All listings of a platform (one installation each in the MVP), including removed ones.
pub fn listings(conn: &Connection, platform: Platform) -> rusqlite::Result<Vec<ListingRow>> {
    let mut st = conn.prepare(&format!(
        "{LISTING_SELECT} WHERE l.platform = ?1 ORDER BY l.external_id"
    ))?;
    let rows = st.query_map([platform.as_str()], listing_row)?;
    rows.collect()
}

pub struct NewListing<'a> {
    pub platform: Platform,
    pub external_id: &'a str,
    pub title: &'a str,
    pub sort_title: &'a str,
    pub classification: Classification,
    pub platform_last_played_at: Option<&'a str>,
    pub install_path: &'a str,
    pub state: InstallState,
    pub now: &'a str,
}

/// New game + default edition + listing + installation (E1: 1 listing = 1 game). Returns the game id.
pub fn insert_listing(conn: &Connection, n: &NewListing) -> rusqlite::Result<String> {
    let (game, listing) = insert_catalog_entry(conn, n)?;
    insert_installation(conn, &listing, n)?;
    Ok(game)
}

pub(crate) fn insert_catalog_entry(
    conn: &Connection,
    n: &NewListing<'_>,
) -> rusqlite::Result<(String, String)> {
    let (game, edition, listing) = (uuid(), uuid(), uuid());
    conn.execute(
        "INSERT INTO game (id, display_title, sort_title, added_at) VALUES (?1, ?2, ?3, ?4)",
        params![game, n.title, n.sort_title, n.now],
    )?;
    conn.execute(
        "INSERT INTO edition (id, game_id, name, is_default) VALUES (?1, ?2, '', 1)",
        params![edition, game],
    )?;
    conn.execute(
        "INSERT INTO platform_listing (id, edition_id, platform, external_id, title_raw, classification,
            platform_last_played_at, first_seen_at, last_seen_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)",
        params![
            listing,
            edition,
            n.platform.as_str(),
            n.external_id,
            n.title,
            n.classification.as_str(),
            n.platform_last_played_at,
            n.now
        ],
    )?;
    Ok((game, listing))
}

pub(crate) fn insert_installation(
    conn: &Connection,
    listing: &str,
    n: &NewListing<'_>,
) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO installation (id, listing_id, install_path, state, last_verified_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![uuid(), listing, n.install_path, n.state.as_str(), n.now],
    )?;
    Ok(())
}

/// Refresh a seen listing. Writes only the automatic `classification`, never `classification_override` (O-TC3).
pub fn update_seen_listing(
    conn: &Connection,
    row: &ListingRow,
    n: &NewListing,
) -> rusqlite::Result<()> {
    update_listing_metadata(conn, &row.listing_id, &row.game_id, n)?;
    conn.execute(
        "UPDATE installation SET install_path = ?2, state = ?3, last_verified_at = ?4 WHERE id = ?1",
        params![row.installation_id, n.install_path, n.state.as_str(), n.now],
    )?;
    Ok(())
}

pub(crate) fn update_listing_metadata(
    conn: &Connection,
    listing: &str,
    game: &str,
    n: &NewListing<'_>,
) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE platform_listing SET title_raw = ?2, classification = ?3, platform_last_played_at = ?4, last_seen_at = ?5
         WHERE id = ?1",
        params![listing, n.title, n.classification.as_str(), n.platform_last_played_at, n.now],
    )?;
    conn.execute(
        "UPDATE game SET display_title = ?2, sort_title = ?3 WHERE id = ?1",
        params![game, n.title, n.sort_title],
    )?;
    Ok(())
}

pub fn set_installation_state(
    conn: &Connection,
    installation_id: &str,
    state: InstallState,
    now: &str,
) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE installation SET state = ?2, last_verified_at = ?3 WHERE id = ?1",
        params![installation_id, state.as_str(), now],
    )?;
    Ok(())
}

/// ADR-0016: a listing belongs to an active source: manual games always, platforms only while added with local
/// detection on. Inactive data stays stored, it is only not shown, indexed or launched (A8).
const SOURCE_ACTIVE: &str = "(l.platform = 'local' OR EXISTS (SELECT 1 FROM platform_source ps
    WHERE ps.platform = l.platform AND ps.removed_at IS NULL AND ps.local_enabled = 1))";

pub(crate) fn has_table(conn: &Connection, name: &str) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = ?1)",
        [name],
        |r| r.get(0),
    )
}

fn source_active_clause(conn: &Connection) -> rusqlite::Result<&'static str> {
    // A failed migration backup can leave the app reading the pre-source library.
    Ok(if has_table(conn, "platform_source")? {
        SOURCE_ACTIVE
    } else {
        "1"
    })
}

fn account_owns_clause(conn: &Connection) -> rusqlite::Result<&'static str> {
    Ok(if !has_table(conn, "account_entitlement")? {
        "0"
    } else if has_table(conn, "platform_source")? {
        "EXISTS (SELECT 1 FROM account_entitlement ae
         JOIN account_link al ON al.platform = l.platform AND al.account_enabled = 1
         JOIN platform_source ps ON ps.platform = l.platform AND ps.removed_at IS NULL
         WHERE ae.listing_id = l.id AND ae.state = 'owned')"
    } else {
        // The legacy Epic DB can open read-only if its migration backup fails.
        "EXISTS (SELECT 1 FROM account_entitlement ae JOIN account_link al ON al.platform = l.platform
         WHERE ae.listing_id = l.id AND ae.state = 'owned'
           AND NOT EXISTS (SELECT 1 FROM setting s WHERE s.key = 'integration.' || l.platform || '.account' AND s.value = '0'))"
    })
}

pub(crate) fn catalog_keys(
    conn: &Connection,
    platform: Platform,
) -> rusqlite::Result<std::collections::HashMap<String, (String, String)>> {
    let mut statement = conn.prepare(
        "SELECT l.external_id, l.id, e.game_id FROM platform_listing l JOIN edition e ON e.id = l.edition_id WHERE l.platform = ?1"
    )?;
    let rows = statement.query_map([platform.as_str()], |row| {
        Ok((row.get(0)?, (row.get(1)?, row.get(2)?)))
    })?;
    rows.collect()
}

pub fn game_ids_for_platform(
    conn: &Connection,
    platform: Platform,
) -> rusqlite::Result<Vec<String>> {
    let mut ids: Vec<_> = catalog_keys(conn, platform)?
        .into_values()
        .map(|(_, game)| game)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    Ok(ids)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryEntry {
    pub game_id: String,
    pub display_title: String,
    pub sort_title: String,
    pub platform: Platform,
    pub state: InstallState,
    /// Effective classification (manual before automatic), computed by the domain function.
    pub classification: Classification,
    pub hidden: bool,
    pub platform_last_played_at: Option<String>,
    pub install_path: String,
    /// Sum of session durations (open ones up to `last_seen_at`); `None` without sessions (ADR-0004).
    pub playtime_seconds: Option<i64>,
    /// Latest `session.started_at`.
    pub last_session_at: Option<String>,
    /// `game.added_at`: when ICHI first stored the game (ADR-0004).
    pub added_at: String,
    /// Stored platform playtime (ADR-0015 `platform_playtime`, account before local file); `Some(0)` is a real
    /// value. Never added to `playtime_seconds`.
    pub platform_playtime_minutes: Option<i64>,
    pub cover_id: Option<String>,
    pub hero_id: Option<String>,
    pub logo_id: Option<String>,
    pub favorite: bool,
    pub launch_exe: Option<String>,
}

pub fn set_game_favorite(
    conn: &Connection,
    game_id: &str,
    favorite: bool,
) -> rusqlite::Result<bool> {
    conn.execute(
        "UPDATE game SET favorite = ?2 WHERE id = ?1",
        params![game_id, favorite],
    )
    .map(|count| count > 0)
}

/// A user collection (ADR-0021) with its games, in the order they were added.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Collection {
    pub id: String,
    pub name: String,
    pub game_ids: Vec<String>,
}

/// Why a collection change was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum CollectionError {
    /// Empty or longer than 60 characters after trimming.
    InvalidName,
    /// Another collection has this name (case-insensitive).
    NameTaken,
    NotFound,
    Db(String),
}

impl From<rusqlite::Error> for CollectionError {
    fn from(e: rusqlite::Error) -> Self {
        CollectionError::Db(e.to_string())
    }
}

/// Collection names: trimmed, 1–60 characters.
pub fn collection_name(name: &str) -> Result<String, CollectionError> {
    let name = name.trim();
    let count = name.chars().count();
    if count == 0 || count > 60 || name.chars().any(char::is_control) {
        return Err(CollectionError::InvalidName);
    }
    Ok(name.to_owned())
}

fn name_taken(conn: &Connection, name: &str, except: Option<&str>) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM collection WHERE name = ?1 COLLATE NOCASE AND (?2 IS NULL OR id <> ?2))",
        params![name, except],
        |r| r.get(0),
    )
}

/// All collections in display order with their games.
pub fn collections(conn: &Connection) -> rusqlite::Result<Vec<Collection>> {
    let mut list: Vec<Collection> = conn
        .prepare("SELECT id, name FROM collection ORDER BY position, created_at, name")?
        .query_map([], |r| {
            Ok(Collection {
                id: r.get(0)?,
                name: r.get(1)?,
                game_ids: Vec::new(),
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut members = conn.prepare(
        "SELECT game_id FROM collection_game WHERE collection_id = ?1 ORDER BY added_at, game_id",
    )?;
    for c in &mut list {
        c.game_ids = members
            .query_map([&c.id], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
    }
    Ok(list)
}

/// Creates a collection at the end of the list.
pub fn create_collection(conn: &Connection, id: &str, name: &str, now: &str) -> Result<(), CollectionError> {
    let name = collection_name(name)?;
    if name_taken(conn, &name, None)? {
        return Err(CollectionError::NameTaken);
    }
    conn.execute(
        "INSERT INTO collection (id, name, position, created_at)
         VALUES (?1, ?2, (SELECT COALESCE(MAX(position), -1) + 1 FROM collection), ?3)",
        params![id, name, now],
    )?;
    Ok(())
}

pub fn rename_collection(conn: &Connection, id: &str, name: &str) -> Result<(), CollectionError> {
    let name = collection_name(name)?;
    if name_taken(conn, &name, Some(id))? {
        return Err(CollectionError::NameTaken);
    }
    match conn.execute("UPDATE collection SET name = ?2 WHERE id = ?1", params![id, name])? {
        0 => Err(CollectionError::NotFound),
        _ => Ok(()),
    }
}

/// Deletes the collection; its games stay in the library.
pub fn delete_collection(conn: &Connection, id: &str) -> Result<(), CollectionError> {
    conn.execute("DELETE FROM collection_game WHERE collection_id = ?1", [id])?;
    match conn.execute("DELETE FROM collection WHERE id = ?1", [id])? {
        0 => Err(CollectionError::NotFound),
        _ => Ok(()),
    }
}

/// Adds the game to the collection or removes it; adding twice keeps the first date.
pub fn set_collection_game(
    conn: &Connection,
    collection_id: &str,
    game_id: &str,
    member: bool,
    now: &str,
) -> Result<(), CollectionError> {
    let exists = |sql: &str, id: &str| -> rusqlite::Result<bool> { conn.query_row(sql, [id], |r| r.get(0)) };
    if !exists("SELECT EXISTS(SELECT 1 FROM collection WHERE id = ?1)", collection_id)?
        || !exists("SELECT EXISTS(SELECT 1 FROM game WHERE id = ?1)", game_id)?
    {
        return Err(CollectionError::NotFound);
    }
    if member {
        conn.execute(
            "INSERT OR IGNORE INTO collection_game (collection_id, game_id, added_at) VALUES (?1, ?2, ?3)",
            params![collection_id, game_id, now],
        )?;
    } else {
        conn.execute(
            "DELETE FROM collection_game WHERE collection_id = ?1 AND game_id = ?2",
            params![collection_id, game_id],
        )?;
    }
    Ok(())
}

/// How long a game takes (ADR-0022), as the user noted it; every value is optional.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GameLength {
    pub game_id: String,
    pub main_minutes: Option<u32>,
    pub extra_minutes: Option<u32>,
    pub complete_minutes: Option<u32>,
    pub hltb_id: Option<u32>,
}

pub const MAX_LENGTH_MINUTES: u32 = 60_000;

impl GameLength {
    /// Every value in range; an entry without any value is a deletion.
    pub fn is_valid(&self) -> bool {
        let minutes = |v: Option<u32>| v.is_none_or(|m| (1..=MAX_LENGTH_MINUTES).contains(&m));
        minutes(self.main_minutes)
            && minutes(self.extra_minutes)
            && minutes(self.complete_minutes)
            && self.hltb_id.is_none_or(|id| (1..=99_999_999).contains(&id))
    }

    fn is_empty(&self) -> bool {
        self.main_minutes.is_none() && self.extra_minutes.is_none() && self.complete_minutes.is_none() && self.hltb_id.is_none()
    }
}

/// All noted game lengths.
pub fn game_lengths(conn: &Connection) -> rusqlite::Result<Vec<GameLength>> {
    let mut statement = conn.prepare(
        "SELECT game_id, main_minutes, extra_minutes, complete_minutes, hltb_id FROM game_length ORDER BY game_id",
    )?;
    let rows = statement.query_map([], |r| {
        Ok(GameLength {
            game_id: r.get(0)?,
            main_minutes: r.get(1)?,
            extra_minutes: r.get(2)?,
            complete_minutes: r.get(3)?,
            hltb_id: r.get(4)?,
        })
    })?;
    rows.collect()
}

/// Saves (or, without any value, removes) a game's length. `Ok(false)`: no such game or a value out of range.
pub fn set_game_length(conn: &Connection, length: &GameLength, now: &str) -> rusqlite::Result<bool> {
    let exists: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM game WHERE id = ?1)", [&length.game_id], |r| r.get(0))?;
    if !exists || !length.is_valid() {
        return Ok(false);
    }
    if length.is_empty() {
        conn.execute("DELETE FROM game_length WHERE game_id = ?1", [&length.game_id])?;
    } else {
        conn.execute(
            "INSERT INTO game_length (game_id, main_minutes, extra_minutes, complete_minutes, hltb_id, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(game_id) DO UPDATE SET main_minutes = ?2, extra_minutes = ?3, complete_minutes = ?4,
                 hltb_id = ?5, updated_at = ?6",
            params![length.game_id, length.main_minutes, length.extra_minutes, length.complete_minutes, length.hltb_id, now],
        )?;
    }
    Ok(true)
}

/// Hides a game from the library (it stays in the database with its playtime); `false` shows it again.
pub fn set_game_hidden(conn: &Connection, game_id: &str, hidden: bool) -> rusqlite::Result<bool> {
    conn.execute(
        "UPDATE game SET hidden = ?2 WHERE id = ?1",
        params![game_id, hidden],
    )
    .map(|count| count > 0)
}

/// One ICHI play session for the history views. An open session counts up to its last sign of life.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaySession {
    pub game_id: String,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub minutes: i64,
}

/// Sessions started at or after `since` (ISO-8601 UTC), newest first, optionally of one game, at most `limit`.
pub fn play_sessions(
    conn: &Connection,
    game_id: Option<&str>,
    since: &str,
    limit: u32,
) -> rusqlite::Result<Vec<PlaySession>> {
    let mut stmt = conn.prepare(
        "SELECT game_id, started_at, ended_at,
                CAST(MAX(0, ROUND((julianday(COALESCE(ended_at, last_seen_at)) - julianday(started_at)) * 1440)) AS INTEGER)
           FROM session
          WHERE started_at >= ?1 AND (?2 IS NULL OR game_id = ?2)
          ORDER BY started_at DESC
          LIMIT ?3",
    )?;
    let rows = stmt.query_map(params![since, game_id, limit], |r| {
        Ok(PlaySession {
            game_id: r.get(0)?,
            started_at: r.get(1)?,
            ended_at: r.get(2)?,
            minutes: r.get(3)?,
        })
    })?;
    rows.collect()
}

/// Every non-removed entry of an active source, technical and hidden ones included (ADR-0004); the UI selector
/// filters.
pub fn library_entries(conn: &Connection) -> rusqlite::Result<Vec<LibraryEntry>> {
    let active = source_active_clause(conn)?;
    let owns = account_owns_clause(conn)?;
    let installed = format!(
        "CASE WHEN {active} AND i.state <> 'removed' THEN i.state ELSE 'not_installed' END"
    );
    let (playtime, sessions) = if has_table(conn, "session")? {
        ("s.secs, s.last_start",
         "LEFT JOIN (SELECT game_id, MAX(started_at) AS last_start,
                SUM(strftime('%s', COALESCE(ended_at, last_seen_at)) - strftime('%s', started_at)) AS secs
             FROM session GROUP BY game_id) s ON s.game_id = g.id")
    } else {
        ("NULL, NULL", "")
    };
    let account_enabled = if has_table(conn, "platform_source")? {
        "al.account_enabled = 1"
    } else {
        "NOT EXISTS (SELECT 1 FROM setting s WHERE s.key = 'integration.' || l.platform || '.account' AND s.value = '0')"
    };
    let playtime_join;
    let (platform_minutes, platform_last_played, platform_playtime) = if has_table(
        conn,
        "platform_playtime",
    )? {
        playtime_join = format!("LEFT JOIN platform_playtime pt ON pt.listing_id = l.id AND pt.source = (
             SELECT p2.source FROM platform_playtime p2 WHERE p2.listing_id = l.id
             AND (p2.source = 'local_file' OR EXISTS (
                 SELECT 1 FROM account_link al WHERE al.platform = l.platform AND {account_enabled}
                 AND NOT EXISTS (SELECT 1 FROM account_entitlement ae WHERE ae.listing_id = l.id AND ae.state = 'gone')))
             ORDER BY p2.source = 'account' DESC LIMIT 1)");
        (
            "pt.minutes",
            "CASE WHEN pt.last_played_at > l.platform_last_played_at
                       OR l.platform_last_played_at IS NULL THEN pt.last_played_at
                  ELSE l.platform_last_played_at END",
            playtime_join.as_str(),
        )
    } else {
        ("NULL", "l.platform_last_played_at", "")
    };
    let artwork_exists = has_table(conn, "artwork")?;
    let artwork_id = |kind: crate::artwork::Kind| {
        if !artwork_exists {
            return "NULL".to_owned();
        }
        let kind = kind.as_str();
        // Both subqueries match the existing manual and automatic partial indexes.
        format!("COALESCE(
            (SELECT a.id FROM artwork a WHERE a.game_id = g.id AND a.kind = '{kind}' AND a.is_override = 1 LIMIT 1),
            (SELECT a.id FROM artwork a WHERE a.game_id = g.id AND a.kind = '{kind}' AND a.is_override = 0
             ORDER BY (a.source = 'steam_librarycache') DESC, a.created_at DESC, a.id LIMIT 1))")
    };
    let cover_id = artwork_id(crate::artwork::Kind::Cover);
    let hero_id = artwork_id(crate::artwork::Kind::Hero);
    let logo_id = artwork_id(crate::artwork::Kind::Logo);
    // "Alle Spiele": most recently added first (creative-foundation.md); title and id make the order stable.
    let mut st = conn.prepare(&format!(
        "SELECT g.id, g.display_title, g.sort_title, l.platform, {installed}, l.classification, l.classification_override,
                g.hidden, {platform_last_played}, COALESCE(i.install_path, ''), {playtime}, g.added_at, {platform_minutes}, {cover_id}, i.launch_exe, {hero_id}, g.favorite, {logo_id}
         FROM game g
         JOIN edition e ON e.game_id = g.id AND e.is_default = 1
         JOIN platform_listing l ON l.edition_id = e.id
         LEFT JOIN installation i ON i.listing_id = l.id
         {sessions}
         {platform_playtime}
         WHERE (i.state <> 'removed' AND {active}) OR {owns}
         ORDER BY g.added_at DESC, g.sort_title, g.id"
    ))?;
    let rows = st.query_map([], |r| {
        let platform: String = r.get(3)?;
        let state: String = r.get(4)?;
        let auto: String = r.get(5)?;
        let manual: Option<String> = r.get(6)?;
        Ok(LibraryEntry {
            game_id: r.get(0)?,
            display_title: r.get(1)?,
            sort_title: r.get(2)?,
            platform: Platform::parse(&platform).unwrap_or(Platform::Local),
            state: InstallState::parse(&state).unwrap_or(InstallState::Missing),
            classification: effective_classification(
                Classification::parse(&auto).unwrap_or(Classification::Game),
                manual.as_deref().and_then(Classification::parse),
            ),
            hidden: r.get(7)?,
            platform_last_played_at: r.get(8)?,
            install_path: r.get(9)?,
            playtime_seconds: r.get(10)?,
            last_session_at: r.get(11)?,
            added_at: r.get(12)?,
            platform_playtime_minutes: r.get(13)?,
            cover_id: r.get(14)?,
            launch_exe: r.get(15)?,
            hero_id: r.get(16)?,
            favorite: r.get(17)?,
            logo_id: r.get(18)?,
        })
    })?;
    rows.collect()
}

/// A stored artwork location. The path is never exposed over IPC.
pub struct ArtworkFile {
    pub relative_path: String,
    pub is_override: bool,
    pub has_alpha: bool,
}

pub fn artwork_file(conn: &Connection, id: &str) -> rusqlite::Result<Option<ArtworkFile>> {
    if !has_table(conn, "artwork")? {
        return Ok(None);
    }
    conn.query_row(
        "SELECT file_path, is_override, has_alpha FROM artwork WHERE id = ?1",
        [id],
        |row| {
            Ok(ArtworkFile {
                relative_path: row.get(0)?,
                is_override: row.get(1)?,
                has_alpha: row.get(2)?,
            })
        },
    )
    .optional()
}

/// One installation of a game's default edition, as launch and the tracker's path index need it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallationRow {
    pub game_id: String,
    pub installation_id: String,
    pub platform: Platform,
    pub external_id: String,
    pub install_path: String,
    pub launch_exe: Option<String>,
    pub launch_args: Option<String>,
    pub working_dir: Option<String>,
    pub state: InstallState,
    /// Effective classification (manual before automatic).
    pub classification: Classification,
    /// The listing's source is active (ADR-0016); otherwise not indexed and not launchable.
    pub source_active: bool,
    /// The source's `root_override` (ADR-0016), e.g. the user's GOG Galaxy folder for the launch.
    pub source_root: Option<String>,
}

/// All installations (removed ones included), or only those of `game_id`.
pub fn game_installations(
    conn: &Connection,
    game_id: Option<&str>,
) -> rusqlite::Result<Vec<InstallationRow>> {
    let active = source_active_clause(conn)?;
    let owns = account_owns_clause(conn)?;
    let (working_dir, source_root) = if has_table(conn, "platform_source")? {
        (
            "i.working_dir",
            "(SELECT ps.root_override FROM platform_source ps WHERE ps.platform = l.platform AND ps.removed_at IS NULL)",
        )
    } else {
        ("NULL", "NULL")
    };
    let mut st = conn.prepare(&format!(
        "SELECT g.id, COALESCE(i.id, ''), l.platform, l.external_id, COALESCE(i.install_path, ''),
                CASE WHEN {owns} AND (i.id IS NULL OR i.state = 'removed') THEN 'not_installed' ELSE i.state END, l.classification,
                l.classification_override, {active}, i.launch_exe, i.launch_args, {working_dir}, {source_root}
         FROM game g
         JOIN edition e ON e.game_id = g.id AND e.is_default = 1
         JOIN platform_listing l ON l.edition_id = e.id
         LEFT JOIN installation i ON i.listing_id = l.id
         WHERE (?1 IS NULL OR g.id = ?1) AND (i.id IS NOT NULL OR {owns})
         ORDER BY g.id"
    ))?;
    let rows = st.query_map([game_id], |r| {
        let platform: String = r.get(2)?;
        let state: String = r.get(5)?;
        let auto: String = r.get(6)?;
        let manual: Option<String> = r.get(7)?;
        Ok(InstallationRow {
            game_id: r.get(0)?,
            installation_id: r.get(1)?,
            platform: Platform::parse(&platform).unwrap_or(Platform::Local),
            external_id: r.get(3)?,
            install_path: r.get(4)?,
            state: InstallState::parse(&state).unwrap_or(InstallState::Missing),
            classification: effective_classification(
                Classification::parse(&auto).unwrap_or(Classification::Game),
                manual.as_deref().and_then(Classification::parse),
            ),
            source_active: r.get(8)?,
            launch_exe: r.get(9)?,
            launch_args: r.get(10)?,
            working_dir: r.get(11)?,
            source_root: r.get(12)?,
        })
    })?;
    rows.collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdapterState {
    Ok,
    NotInstalled,
    Error(CoreErrorCode),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdapterStatusRow {
    pub platform: Platform,
    pub state: AdapterState,
    pub last_success_at: Option<String>,
}

/// Upsert; `last_success_at` advances only on `Ok` and is kept otherwise.
pub fn set_adapter_status(
    conn: &Connection,
    platform: Platform,
    state: AdapterState,
    now: &str,
) -> rusqlite::Result<()> {
    let (s, code) = match state {
        AdapterState::Ok => ("ok", None),
        AdapterState::NotInstalled => ("not_installed", None),
        AdapterState::Error(c) => ("error", Some(c.as_str())),
    };
    let success = matches!(state, AdapterState::Ok).then_some(now);
    conn.execute(
        "INSERT INTO adapter_status (platform, state, error_code, last_success_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(platform) DO UPDATE SET state = ?2, error_code = ?3,
            last_success_at = COALESCE(?4, last_success_at), updated_at = ?5",
        params![platform.as_str(), s, code, success, now],
    )?;
    Ok(())
}

pub fn adapter_status(
    conn: &Connection,
    platform: Platform,
) -> rusqlite::Result<Option<AdapterStatusRow>> {
    conn.query_row(
        "SELECT state, error_code, last_success_at FROM adapter_status WHERE platform = ?1",
        [platform.as_str()],
        |r| {
            let s: String = r.get(0)?;
            let code: Option<String> = r.get(1)?;
            let state = match s.as_str() {
                "ok" => AdapterState::Ok,
                "not_installed" => AdapterState::NotInstalled,
                _ => AdapterState::Error(
                    code.as_deref()
                        .and_then(CoreErrorCode::parse)
                        .unwrap_or(CoreErrorCode::Internal),
                ),
            };
            Ok(AdapterStatusRow {
                platform,
                state,
                last_success_at: r.get(2)?,
            })
        },
    )
    .optional()
}

fn uuid() -> String {
    uuid::Uuid::new_v4().to_string()
}
