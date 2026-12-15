use crate::accounts::{Achievement, AuthKind};
use crate::domain::{CoreErrorCode, Platform};
use rusqlite::{params, Connection, OptionalExtension};

pub fn detail_cursor(conn: &Connection, platform: Platform) -> rusqlite::Result<Option<u32>> {
    let value: Option<String> = conn
        .query_row(
            "SELECT value FROM setting WHERE key = 'account_detail_cursor.' || ?1",
            [platform.as_str()],
            |row| row.get(0),
        )
        .optional()?;
    Ok(value.and_then(|value| value.parse().ok()))
}

pub struct Link {
    pub enabled: bool,
    pub auth: Option<AuthKind>,
    pub label: Option<String>,
    pub last_sync_at: Option<String>,
    pub error: Option<CoreErrorCode>,
}

pub fn configured(conn: &Connection, platform: Platform) -> rusqlite::Result<bool> {
    if !super::repo::has_table(conn, "platform_source")? {
        return Ok(false);
    }
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM platform_source WHERE platform = ?1 AND removed_at IS NULL)",
        [platform.as_str()],
        |r| r.get(0),
    )
}

pub fn link(conn: &Connection, platform: Platform) -> rusqlite::Result<Option<Link>> {
    if !super::repo::has_table(conn, "account_link")? {
        return Ok(None);
    }
    conn.query_row(
        "SELECT account_enabled, auth_kind, account_label, last_sync_at, last_error_code
         FROM account_link WHERE platform = ?1",
        [platform.as_str()],
        |r| {
            let auth: Option<String> = r.get(1)?;
            let error: Option<String> = r.get(4)?;
            Ok(Link {
                enabled: r.get(0)?,
                auth: auth.as_deref().and_then(AuthKind::parse),
                label: r.get(2)?,
                last_sync_at: r.get(3)?,
                error: error
                    .as_deref()
                    .map(|code| CoreErrorCode::parse(code).unwrap_or(CoreErrorCode::Internal)),
            })
        },
    )
    .optional()
}

pub fn connect(
    conn: &Connection,
    platform: Platform,
    auth: AuthKind,
    label: Option<&str>,
    now: &str,
) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO account_link (platform, account_enabled, auth_kind, account_label, connected_at)
         VALUES (?1, 0, ?2, ?3, ?4)
         ON CONFLICT(platform) DO UPDATE SET auth_kind = ?2,
             account_label = ?3, connected_at = ?4, disconnected_at = NULL, last_error_code = NULL,
             last_sync_at = CASE WHEN account_link.auth_kind IS NULL THEN NULL ELSE account_link.last_sync_at END",
        params![platform.as_str(), auth.as_str(), label, now],
    )?;
    Ok(())
}

pub fn set_enabled(conn: &Connection, platform: Platform, enabled: bool) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE account_link SET account_enabled = ?2 WHERE platform = ?1",
        params![platform.as_str(), enabled],
    )?;
    Ok(())
}

pub fn set_error(
    conn: &Connection,
    platform: Platform,
    code: CoreErrorCode,
) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE account_link SET last_error_code = ?2 WHERE platform = ?1 AND auth_kind IS NOT NULL",
        params![platform.as_str(), code.as_str()],
    )?;
    Ok(())
}

pub fn disconnect(
    conn: &mut Connection,
    platform: Platform,
    now: &str,
    remove_synced_data: bool,
) -> rusqlite::Result<()> {
    let tx = conn.transaction()?;
    tx.execute(
        "UPDATE account_link SET account_enabled = 0, auth_kind = NULL, account_label = NULL,
             disconnected_at = COALESCE(disconnected_at, ?2), last_error_code = NULL
         WHERE platform = ?1",
        params![platform.as_str(), now],
    )?;
    tx.execute(
        "DELETE FROM setting WHERE key = 'account_detail_cursor.' || ?1",
        [platform.as_str()],
    )?;
    if remove_synced_data {
        for sql in [
            "DELETE FROM account_entitlement WHERE listing_id IN (SELECT id FROM platform_listing WHERE platform = ?1)",
            "DELETE FROM achievement WHERE listing_id IN (SELECT id FROM platform_listing WHERE platform = ?1)",
            "DELETE FROM platform_playtime WHERE source = 'account' AND listing_id IN (SELECT id FROM platform_listing WHERE platform = ?1)",
            "DELETE FROM listing_metadata WHERE source = 'account' AND listing_id IN (SELECT id FROM platform_listing WHERE platform = ?1)",
        ] {
            tx.execute(sql, [platform.as_str()])?;
        }
    }
    tx.commit()
}

pub fn achievements(conn: &Connection, game_id: &str) -> rusqlite::Result<Vec<Achievement>> {
    if !super::repo::has_table(conn, "achievement")? {
        return Ok(Vec::new());
    }
    let mut statement = conn.prepare(
        "SELECT a.key, a.name, a.description, a.hidden, a.unlocked_at, a.rarity
         FROM achievement a
         JOIN platform_listing l ON l.id = a.listing_id
         JOIN edition e ON e.id = l.edition_id AND e.is_default = 1
         JOIN account_link al ON al.platform = l.platform AND al.account_enabled = 1
         JOIN platform_source ps ON ps.platform = l.platform AND ps.removed_at IS NULL
         WHERE e.game_id = ?1 AND NOT EXISTS (
             SELECT 1 FROM account_entitlement ae WHERE ae.listing_id = l.id AND ae.state = 'gone')
         ORDER BY a.key",
    )?;
    let rows = statement.query_map([game_id], |r| {
        Ok(Achievement {
            key: r.get(0)?,
            name: r.get(1)?,
            description: r.get(2)?,
            hidden: r.get(3)?,
            unlocked_at: r.get(4)?,
            rarity: r.get(5)?,
        })
    })?;
    rows.collect()
}
