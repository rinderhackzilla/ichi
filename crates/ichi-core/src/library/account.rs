use crate::accounts::{AccountSnapshot, Playtime};
use crate::adapters::steam::TECHNICAL_APPIDS;
use crate::domain::{sort_title, Classification, InstallState, Platform};
use crate::store::repo::{self, NewListing};
use rusqlite::{params, Connection};
use std::collections::{BTreeSet, HashMap, HashSet};

/// Reconciles account data by platform and external ID. Local listings and sessions remain intact.
pub fn reconcile_account(
    conn: &mut Connection,
    platform: Platform,
    snapshot: &AccountSnapshot,
    now: &str,
) -> rusqlite::Result<Vec<String>> {
    let tx = conn.transaction()?;
    let mut keys = repo::catalog_keys(&tx, platform)?;
    let mut changed = BTreeSet::new();
    // The Epic order history identifies a namespace. A local manifest supplies
    // the same namespace together with the catalog ID and launcher app name.
    let mut epic_listings: HashMap<String, Vec<String>> = HashMap::new();
    if platform == Platform::Epic {
        for id in keys.keys() {
            if let Some((namespace, _, _)) = crate::adapters::epic::local_id(id) {
                epic_listings
                    .entry(namespace.to_owned())
                    .or_default()
                    .push(id.clone());
            }
        }
    }
    let listing_ids = |id: &str| {
        epic_listings
            .get(id)
            .cloned()
            .unwrap_or_else(|| vec![id.to_owned()])
    };
    let entitlements: Vec<_> = snapshot
        .entitlements
        .iter()
        .flat_map(|(id, title)| listing_ids(id).into_iter().map(move |id| (id, title)))
        .collect();
    let owned: HashSet<_> = entitlements.iter().map(|(id, _)| id.as_str()).collect();
    let reported: HashSet<_> = snapshot
        .playtime
        .iter()
        .map(|p| p.external_id.as_str())
        .collect();
    for (external_id, title) in &entitlements {
        let (listing, game) = match keys.get(external_id) {
            Some(ids) => ids.clone(),
            None => {
                let sort = sort_title(title);
                let (game, listing) = repo::insert_catalog_entry(
                    &tx,
                    &NewListing {
                        platform,
                        external_id,
                        title,
                        sort_title: &sort,
                        state: InstallState::NotInstalled,
                        classification: if platform == Platform::Steam
                            && TECHNICAL_APPIDS.contains(&external_id.as_str())
                        {
                            Classification::Technical
                        } else {
                            Classification::Game
                        },
                        platform_last_played_at: None,
                        install_path: "",
                        now,
                    },
                )?;
                keys.insert(external_id.clone(), (listing.clone(), game.clone()));
                (listing, game)
            }
        };
        tx.execute(
            "INSERT INTO account_entitlement (listing_id, state, first_synced_at, last_synced_at)
             VALUES (?1, 'owned', ?2, ?2)
             ON CONFLICT(listing_id) DO UPDATE SET state = 'owned', last_synced_at = ?2",
            params![listing, now],
        )?;
        if snapshot.complete
            && platform == Platform::Steam
            && !reported.contains(external_id.as_str())
        {
            tx.execute(
                "DELETE FROM platform_playtime WHERE listing_id = ?1 AND source = 'account'",
                [&listing],
            )?;
        }
        changed.insert(game);
    }
    if snapshot.complete {
        for (external_id, (listing, game)) in &keys {
            if !owned.contains(external_id.as_str()) && tx.execute(
                "UPDATE account_entitlement SET state = 'gone', last_synced_at = ?2 WHERE listing_id = ?1 AND state = 'owned'",
                params![listing, now],
            )? != 0 {
                changed.insert(game.clone());
            }
        }
    }
    for value in &snapshot.playtime {
        if let Some((listing, game)) = keys.get(&value.external_id) {
            if upsert_playtime(&tx, listing, "account", value, now)? {
                changed.insert(game.clone());
            }
        }
    }
    for (external_id, achievement) in &snapshot.achievements {
        if let Some((listing, game)) = keys.get(external_id) {
            tx.execute(
                "INSERT INTO achievement (listing_id, key, name, description, hidden, unlocked_at, rarity, synced_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(listing_id, key) DO UPDATE SET name = ?3, description = ?4, hidden = ?5,
                     unlocked_at = ?6, rarity = ?7, synced_at = ?8",
                params![listing, achievement.key, achievement.name, achievement.description,
                    achievement.hidden, achievement.unlocked_at, achievement.rarity, now],
            )?;
            changed.insert(game.clone());
        }
    }
    for data in &snapshot.metadata {
        for id in listing_ids(&data.external_id) {
            if let Some((listing, game)) = keys.get(&id) {
                tx.execute(
                    "INSERT INTO listing_metadata (listing_id, source, schema_version, data, synced_at)
                     VALUES (?1, 'account', ?2, ?3, ?4)
                     ON CONFLICT(listing_id, source) DO UPDATE
                         SET schema_version = ?2, data = json_patch(listing_metadata.data, ?3), synced_at = ?4",
                    params![listing, data.schema_version, data.data, now],
                )?;
                changed.insert(game.clone());
            }
        }
    }
    let cursor = format!("account_detail_cursor.{}", platform.as_str());
    if let Some(app) = snapshot.detail_after {
        tx.execute(
            "INSERT INTO setting (key, value, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value = ?2, updated_at = ?3",
            params![cursor, app.to_string(), now],
        )?;
    } else {
        tx.execute("DELETE FROM setting WHERE key = ?1", [cursor])?;
    }
    tx.execute(
        "UPDATE account_link SET last_sync_at = ?2, last_error_code = NULL WHERE platform = ?1",
        params![platform.as_str(), now],
    )?;
    tx.commit()?;
    Ok(changed.into_iter().collect())
}

pub(super) fn upsert_playtime(
    conn: &Connection,
    listing: &str,
    source: &str,
    value: &Playtime,
    now: &str,
) -> rusqlite::Result<bool> {
    conn.execute(
        "INSERT INTO platform_playtime (listing_id, source, minutes, last_played_at, synced_at)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(listing_id, source) DO UPDATE SET minutes = ?3, last_played_at = ?4, synced_at = ?5
         WHERE platform_playtime.minutes <> ?3 OR platform_playtime.last_played_at IS NOT ?4",
        params![listing, source, value.minutes, value.last_played_at, now],
    ).map(|changed| changed != 0)
}
