use ichi_core::artwork::{self, Kind, SaveError, Selection};
use ichi_core::store::{Store, MIGRATIONS};
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use rusqlite::Connection;
use std::io::Cursor;
use std::sync::Mutex;

const GAME: &str = "game";
const INSERT_GAME: &str =
    "INSERT INTO game(id,display_title,sort_title,added_at) VALUES ('game','Game','game','now')";
const INSERT_LINK: &str =
    "INSERT INTO provider_game_link VALUES ('game','steamgriddb','42','user','title','now')";
const INSERT_LOCAL_FILE: &str = "INSERT INTO artwork
    (id,game_id,kind,source,is_override,file_path,width,height,dominant_color,has_alpha,created_at)
    VALUES ('user','game','cover','user_file',1,'game/manual.png',1,1,'#ffffff',1,'now')";

fn png() -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(RgbaImage::from_pixel(16, 16, Rgba([255, 0, 0, 120])))
        .write_to(&mut bytes, ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

fn choice(kind: Kind) -> Selection<'static> {
    Selection {
        game_id: GAME,
        kind,
        remote_game: 42,
        remote_asset: 8,
        author: Some("Artist"),
        replace_id: None,
        missing_only: false,
    }
}

fn store() -> Mutex<Store> {
    let store = Store::open_in_memory().unwrap();
    store.conn().execute(INSERT_GAME, []).unwrap();
    store.conn().execute(INSERT_LINK, []).unwrap();
    Mutex::new(store)
}

fn active(store: &Mutex<Store>, kind: Kind) -> Option<artwork::Active> {
    artwork::active(store.lock().unwrap().conn(), GAME, kind).unwrap()
}

#[test]
fn confirmed_replacement_preserves_priority_and_false_or_stale_picks_cannot_change_it() {
    let store = store();
    store
        .lock()
        .unwrap()
        .conn()
        .execute(INSERT_LOCAL_FILE, [])
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let local = dir.path().join("game");
    std::fs::create_dir(&local).unwrap();
    let manual = local.join("manual.png");
    std::fs::write(&manual, b"existing artwork").unwrap();
    let bytes = png();

    assert_eq!(
        artwork::save_grid(
            &store,
            dir.path(),
            Selection {
                missing_only: true,
                ..choice(Kind::Cover)
            },
            &bytes
        ),
        Ok(None)
    );
    assert_eq!(
        artwork::save_grid(&store, dir.path(), choice(Kind::Cover), &bytes),
        Err(SaveError::SelectionChanged)
    );
    assert_eq!(
        artwork::save_grid(
            &store,
            dir.path(),
            Selection {
                remote_game: 5,
                replace_id: Some("user"),
                ..choice(Kind::Cover)
            },
            &bytes
        ),
        Err(SaveError::SelectionChanged)
    );
    assert_eq!(active(&store, Kind::Cover).unwrap().id, "user");
    assert_eq!(std::fs::read(&manual).unwrap(), b"existing artwork");
    assert_eq!(local.read_dir().unwrap().count(), 1);
    let id = artwork::save_grid(
        &store,
        dir.path(),
        Selection {
            replace_id: Some("user"),
            ..choice(Kind::Cover)
        },
        &bytes,
    )
    .unwrap()
    .unwrap();
    assert_eq!(active(&store, Kind::Cover).unwrap().id, id);
    assert!(!manual.exists());
    assert_eq!(local.read_dir().unwrap().count(), 2);
    artwork::remove_grid(&store, dir.path(), GAME, &id).unwrap();
    assert!(active(&store, Kind::Cover).is_none());
    assert_eq!(local.read_dir().unwrap().count(), 0);
}

#[test]
fn all_kinds_are_written_and_invalid_images_do_not_change_catalog_or_links() {
    let store = store();
    let dir = tempfile::tempdir().unwrap();
    let bytes = png();
    for kind in Kind::ALL {
        let id = artwork::save_grid(&store, dir.path(), choice(kind), &bytes)
            .unwrap()
            .unwrap();
        let active = active(&store, kind).unwrap();
        assert_eq!(active.id, id);
        assert_eq!(active.author.as_deref(), Some("Artist"));
        assert_eq!(
            artwork::save_grid(
                &store,
                dir.path(),
                Selection {
                    replace_id: Some(&id),
                    ..choice(kind)
                },
                b"bad"
            ),
            Err(SaveError::InvalidImage),
        );
    }
    let paths = dir.path().join(GAME);
    assert_eq!(paths.read_dir().unwrap().count(), 8);
    let store = store.lock().unwrap();
    for table in [
        "game",
        "provider_game_link",
        "account_link",
        "account_entitlement",
        "platform_playtime",
    ] {
        let count: u32 = store
            .conn()
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            count,
            u32::from(matches!(table, "game" | "provider_game_link"))
        );
    }
}

#[test]
fn migration_keeps_legacy_cover_link_and_steam_and_epic_accounts() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ichi.db");
    let backup = dir.path().join("backup");
    let before_art = &MIGRATIONS[..5];
    let store = Store::open_with(&path, &backup, before_art).unwrap();
    let conn = store.conn();
    conn.execute_batch(MIGRATIONS[5]).unwrap();
    conn.execute(INSERT_GAME, []).unwrap();
    conn.execute(INSERT_LINK, []).unwrap();
    conn.execute(INSERT_LOCAL_FILE, []).unwrap();
    conn.execute(
        "INSERT INTO account_link(platform,account_enabled,auth_kind,connected_at)
                  VALUES ('steam',1,'api_key','soon'), ('epic',1,'web_session','soon')",
        [],
    )
    .unwrap();
    drop(store);

    let upgraded = Store::open(&path, &backup).unwrap();
    let conn: &Connection = upgraded.conn();
    assert_eq!(
        artwork::active(conn, GAME, Kind::Cover)
            .unwrap()
            .unwrap()
            .id,
        "user"
    );
    assert_eq!(
        conn.query_row(
            "SELECT remote_game_id FROM provider_game_link WHERE game_id='game'",
            [],
            |r| r.get::<_, String>(0)
        )
        .unwrap(),
        "42"
    );
    assert_eq!(conn.query_row("SELECT group_concat(auth_kind, ',') FROM (SELECT auth_kind FROM account_link ORDER BY platform)", [], |r| r.get::<_, String>(0)).unwrap(), "web_session,api_key");
    assert!(backup.read_dir().unwrap().any(|entry| entry
        .unwrap()
        .file_name()
        .to_string_lossy()
        .starts_with("ichi-v5-")));
}
