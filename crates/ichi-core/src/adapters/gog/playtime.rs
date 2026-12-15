//! GOG playtime from GOG Galaxy's `galaxy-2.0.db` (ADR-0013 #22, spike S5). Optional: a missing, locked, too large
//! or incompatible database means "no GOG playtime", never a scan error.
//!
//! Galaxy's database is never opened. It is copied (with its WAL) into a fresh folder below `scratch` that is removed
//! on every path, also on errors and panics. Only `GameTimes` and `LastPlayedDates` rows keyed `gog_<id>` are read;
//! the same database holds Steam, Epic, PSN, Xbox and other platforms' rows (S5), which are never selected. The GOG
//! `userId` (an account ID) never leaves SQLite: the query only counts distinct users per game.
use crate::accounts::Playtime;
use rusqlite::Connection;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// `galaxy-2.0.db` was 17 MB plus a 5 MB WAL in S5; far larger files are not copied.
const MAX_BYTES: u64 = 512 * 1024 * 1024;

/// One query: per GOG game the minutes and last-played date of the only Galaxy user, or `users > 1`.
const QUERY: &str = "
    SELECT substr(t.releaseKey, 5), MAX(t.minutesInGame), COUNT(DISTINCT t.userId),
           (SELECT MAX(d.lastPlayedDate) FROM LastPlayedDates d WHERE d.gameReleaseKey = t.releaseKey),
           (SELECT COUNT(DISTINCT d.userId) FROM LastPlayedDates d WHERE d.gameReleaseKey = t.releaseKey)
    FROM GameTimes t
    WHERE t.releaseKey LIKE 'gog\\_%' ESCAPE '\\'
    GROUP BY t.releaseKey";

/// `%ProgramData%\GOG.com\Galaxy\storage\galaxy-2.0.db` (S5).
/// shortcut: `%ProgramData%` from the environment instead of the Known Folder API, like the Epic adapter; switch to
/// `SHGetKnownFolderPath` if a redirected ProgramData shows up.
pub fn default_db() -> Option<PathBuf> {
    std::env::var_os("ProgramData").map(|dir| {
        PathBuf::from(dir)
            .join("GOG.com")
            .join("Galaxy")
            .join("storage")
            .join("galaxy-2.0.db")
    })
}

/// Removes the copy folder however `read` ends.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// GOG playtime by game ID. Empty when the database is unavailable or not as S5 describes it.
pub fn read(db: &Path, scratch: &Path) -> Vec<Playtime> {
    match try_read(db, scratch) {
        Ok(playtime) => playtime,
        Err(reason) => {
            // No path, no SQL error text (it could quote values): only the reason.
            tracing::info!(reason, "gog playtime unavailable");
            Vec::new()
        }
    }
}

fn try_read(db: &Path, scratch: &Path) -> Result<Vec<Playtime>, &'static str> {
    let size = std::fs::metadata(db).map_err(|_| "missing")?.len();
    if size > MAX_BYTES {
        return Err("too large");
    }
    let dir = Scratch(scratch.join(format!("ichi-gog-{}", uuid::Uuid::new_v4())));
    std::fs::create_dir_all(&dir.0).map_err(|_| "no scratch folder")?;
    let copy = dir.0.join("galaxy.db");
    std::fs::copy(db, &copy).map_err(|_| "locked")?;
    let wal = with_suffix(db, "-wal");
    if wal.is_file() {
        std::fs::copy(&wal, with_suffix(&copy, "-wal")).map_err(|_| "locked")?;
    }
    // The copy is ICHI's own; opening it writable lets SQLite apply the copied WAL. Galaxy's files stay untouched.
    let conn = Connection::open(&copy).map_err(|_| "unreadable")?;
    let result = query(&conn).map_err(|_| "incompatible");
    drop(conn);
    result
}

fn query(conn: &Connection) -> rusqlite::Result<Vec<Playtime>> {
    let mut stmt = conn.prepare(QUERY)?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, Option<i64>>(1)?,
            r.get::<_, i64>(2)?,
            r.get::<_, Option<String>>(3)?,
            r.get::<_, i64>(4)?,
        ))
    })?;
    let mut playtime = BTreeMap::new();
    for row in rows {
        let (id, minutes, users, last_played, last_users) = row?;
        // Several Galaxy users on this PC: whose time it is stays unknown, so ICHI's own time applies.
        if users != 1 || last_users > 1 || !super::valid_id(&id) {
            continue;
        }
        let Some(minutes) = minutes.and_then(|m| u32::try_from(m).ok()) else {
            continue;
        };
        playtime.insert(
            id.clone(),
            Playtime {
                external_id: id,
                minutes,
                last_played_at: last_played.as_deref().and_then(iso_utc),
            },
        );
    }
    Ok(playtime.into_values().collect())
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// S5: `lastPlayedDate` is UTC without zone, `YYYY-MM-DD HH:MM:SS` → ISO-8601 UTC; anything else is dropped.
fn iso_utc(value: &str) -> Option<String> {
    let b = value.as_bytes();
    let digits = |range: std::ops::Range<usize>| b[range].iter().all(u8::is_ascii_digit);
    (b.len() == 19
        && digits(0..4)
        && b[4] == b'-'
        && digits(5..7)
        && b[7] == b'-'
        && digits(8..10)
        && b[10] == b' '
        && digits(11..13)
        && b[13] == b':'
        && digits(14..16)
        && b[16] == b':'
        && digits(17..19))
    .then(|| format!("{}T{}Z", &value[..10], &value[11..]))
}
