//! Delivery of stored artwork, launcher artwork and SteamGridDB previews (ADR-0010).
use crate::state::AppState;
use ichi_core::adapters::steam::SteamAdapter;
use ichi_core::artwork::{
    launcher, process::MAX_BYTES, safe_component, served_path, thumb_rel, Kind,
};
use ichi_core::domain::{Availability, Classification, InstallState, Platform, PlatformAdapter};
use ichi_core::store::{repo, Store};
use rusqlite::OptionalExtension;
use std::io::Read;
use std::path::Path;
use std::sync::Mutex;
use tauri::http::{header, Response, StatusCode};
use tauri::{Manager, UriSchemeContext, UriSchemeResponder, Wry};

pub fn handle(
    ctx: UriSchemeContext<'_, Wry>,
    request: tauri::http::Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    if ctx.webview_label() != "main" || request.method() != tauri::http::Method::GET {
        responder.respond(not_found());
        return;
    }
    let app = ctx.app_handle().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let path = request.uri().path();
        if let Some(token) = path.strip_prefix("/preview/") {
            let image = safe_component(token)
                .then(|| app.state::<crate::sgdb::Sgdb>().preview(token))
                .flatten();
            responder
                .respond(image.map_or_else(not_found, |(bytes, mime)| image_response(bytes, mime)));
            return;
        }
        let state = app.state::<AppState>();
        let cache_dir = app.path().app_cache_dir().ok();
        if let Some(artwork) = LauncherArtwork::from_path(path) {
            let image = launcher_image(&state, cache_dir.as_deref(), artwork);
            responder
                .respond(image.map_or_else(not_found, |(bytes, mime)| image_response(bytes, mime)));
        } else {
            responder.respond(respond(
                &state.store,
                app.path().app_data_dir().ok().as_deref(),
                cache_dir.as_deref(),
                path,
            ));
        }
    });
}

struct LauncherArtwork<'a> {
    game_id: &'a str,
    source: Source,
    thumbnail: bool,
}

/// Steam artwork is read from the local library cache; Epic and GOG come from their public catalogs.
#[derive(Clone, Copy)]
enum Source {
    Steam(Kind),
    Remote(launcher::Remote),
}

impl Source {
    fn platform(self) -> Platform {
        match self {
            Self::Steam(_) => Platform::Steam,
            Self::Remote(remote) => remote.platform(),
        }
    }
}

impl<'a> LauncherArtwork<'a> {
    fn from_path(path: &'a str) -> Option<Self> {
        let (id, variant) = path.strip_prefix('/')?.split_once('/')?;
        let thumbnail = match variant {
            "w300" => true,
            "original" => false,
            _ => return None,
        };
        let (game_id, source) = if let Some((remote, id)) = launcher::Remote::from_id(id) {
            (id, Source::Remote(remote))
        } else if let Some(id) = id.strip_prefix("steam-hero-") {
            (id, Source::Steam(Kind::Hero))
        } else {
            (id.strip_prefix("steam-logo-")?, Source::Steam(Kind::Logo))
        };
        safe_component(game_id).then_some(Self {
            game_id,
            source,
            thumbnail,
        })
    }
}

fn launcher_image(
    state: &AppState,
    cache_dir: Option<&Path>,
    artwork: LauncherArtwork<'_>,
) -> Option<launcher::Image> {
    let (row, title) = {
        let store = state.store.lock().ok()?;
        let conn = store.conn();
        let row = repo::game_installations(conn, Some(artwork.game_id))
            .ok()?
            .into_iter()
            .find(|row| {
                row.platform == artwork.source.platform()
                    && row.classification != Classification::Technical
                    && row.state != InstallState::Removed
            })?;
        let title: Option<String> = conn
            .query_row(
                "SELECT display_title FROM game WHERE id = ?1",
                [artwork.game_id],
                |r| r.get(0),
            )
            .optional()
            .ok()?;
        (row, title?)
    };
    match artwork.source {
        Source::Remote(remote) => state.launcher_art.load(
            cache_dir?,
            artwork.game_id,
            &row.external_id,
            &title,
            remote,
            artwork.thumbnail,
        ),
        Source::Steam(kind) => {
            let Availability::Available(root) =
                SteamAdapter::with_root(row.source_root.map(Into::into)).detect()
            else {
                return None;
            };
            launcher::steam_artwork(&root, &row.external_id, kind)
        }
    }
}

fn respond(
    store: &Mutex<Store>,
    data_dir: Option<&Path>,
    cache_dir: Option<&Path>,
    request_path: &str,
) -> Response<Vec<u8>> {
    let image = (|| {
        let (id, variant) = request_path.strip_prefix('/')?.split_once('/')?;
        if !safe_component(id) {
            return None;
        }
        let cover = repo::artwork_file(store.lock().ok()?.conn(), id).ok()??;
        let root = if cover.is_override {
            data_dir
        } else {
            cache_dir
        }?
        .join("artwork");
        let relative = Path::new(&cover.relative_path);
        let relative = match variant {
            "w300" => thumb_rel(relative, cover.has_alpha)?,
            "original" => relative.to_path_buf(),
            _ => return None,
        };
        let mime = match relative
            .extension()?
            .to_str()?
            .to_ascii_lowercase()
            .as_str()
        {
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "webp" => "image/webp",
            _ => return None,
        };
        let path = served_path(&root, &relative)?;
        let mut bytes = Vec::new();
        std::fs::File::open(path)
            .ok()?
            .take(MAX_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .ok()?;
        (bytes.len() <= MAX_BYTES).then_some((bytes, mime))
    })();
    match image {
        Some((bytes, mime)) => image_response(bytes, mime),
        None => not_found(),
    }
}

fn image_response(bytes: Vec<u8>, mime: &'static str) -> Response<Vec<u8>> {
    Response::builder()
        .header(header::CONTENT_TYPE, mime)
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::CACHE_CONTROL, "no-store")
        .body(bytes)
        .expect("static response headers")
}
fn not_found() -> Response<Vec<u8>> {
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .body(Vec::new())
        .expect("static response status")
}

#[cfg(test)]
mod tests {
    use super::*;
    use ichi_core::domain::{Classification, InstallState, Platform, ScanListing, ScanSnapshot};

    #[test]
    fn library_exposes_stored_cover_and_protocol_reads_only_its_thumbnail() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let cache = tmp.path().join("cache");
        let mut store = Store::open_in_memory().unwrap();
        ichi_core::sources::add(store.conn(), Platform::Steam, None, "now").unwrap();
        let snapshot = ScanSnapshot {
            listings: vec![ScanListing {
                external_id: "10".into(),
                title: "Test game".into(),
                install_path: tmp.path().join("game"),
                state: InstallState::Installed,
                classification: Classification::Game,
                platform_last_played_at: None,
            }],
            ..Default::default()
        };
        let ids =
            ichi_core::library::reconcile(store.conn_mut(), Platform::Steam, &snapshot, "now")
                .unwrap();
        let game_id = &ids[0];
        let state = AppState::new(store);
        assert!(crate::commands::game_dtos(&state, None).unwrap()[0]
            .cover_id
            .is_none());
        assert_eq!(
            respond(&state.store, Some(&data), Some(&cache), "/known/w300").status(),
            StatusCode::NOT_FOUND
        );
        {
            let store = state.store.lock().unwrap();
            let conn = store.conn();
            conn.execute(
                "INSERT INTO artwork (id,game_id,kind,source,is_override,file_path,has_alpha,width,height,dominant_color,created_at) VALUES
                 ('known', ?1, 'cover', 'steam_librarycache', 0, 'game/cover-known.png', 0, 1, 1, '#000000','now'),
                 ('hero', ?1, 'hero', 'steam_librarycache', 0, 'game/cover-known.png', 0, 1, 1, '#000000','now'),
                 ('logo', ?1, 'logo', 'steamgriddb', 1, 'game/cover-known.png', 0, 1, 1, '#000000','now'),
                 ('outside', ?1, 'cover', 'steamgriddb_auto', 0, '../outside.png', 0, 1, 1, '#000000','now')",
                [game_id],
            )
            .unwrap();
        }
        let dto = &crate::commands::game_dtos(&state, None).unwrap()[0];
        assert_eq!(dto.cover_id.as_deref(), Some("known"));
        assert_eq!(dto.hero_id.as_deref(), Some("hero"));
        assert_eq!(dto.logo_id.as_deref(), Some("logo"));
        assert!(!dto.favorite);
        assert!(
            repo::set_game_favorite(state.store.lock().unwrap().conn(), game_id, true).unwrap()
        );
        assert!(crate::commands::game_dtos(&state, None).unwrap()[0].favorite);
        assert!(
            repo::set_game_favorite(state.store.lock().unwrap().conn(), game_id, false).unwrap()
        );
        assert!(!crate::commands::game_dtos(&state, None).unwrap()[0].favorite);

        let folder = cache.join("artwork/game");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("cover-known.w300.jpg"), b"stored JPEG bytes").unwrap();
        std::fs::write(cache.join("outside.w300.jpg"), b"not artwork").unwrap();
        let load = |url| respond(&state.store, Some(&data), Some(&cache), url);
        let response = load("/known/w300");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CONTENT_TYPE], "image/jpeg");
        assert_eq!(response.body(), b"stored JPEG bytes");
        for url in [
            "/missing/w300",
            "/outside/w300",
            "/known/original",
            "/../w300",
        ] {
            assert_eq!(load(url).status(), StatusCode::NOT_FOUND, "{url}");
        }
        assert_eq!(load("/hero/w300").body(), b"stored JPEG bytes");

        // An existing manual cover uses the data directory and keeps its alpha channel.
        state.store.lock().unwrap().conn().execute(
            "INSERT INTO artwork (id,game_id,kind,source,is_override,file_path,has_alpha,width,height,dominant_color,created_at)
             VALUES ('manual', ?1, 'cover', 'user_file', 1, 'game/cover-manual.png', 1, 1, 1, '#000000','now')",
            [game_id],
        ).unwrap();
        assert_eq!(
            crate::commands::game_dtos(&state, None).unwrap()[0]
                .cover_id
                .as_deref(),
            Some("manual")
        );
        assert_eq!(load("/manual/w300").status(), StatusCode::NOT_FOUND);
        let folder = data.join("artwork/game");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("cover-manual.w300.png"), b"stored PNG bytes").unwrap();
        let response = load("/manual/w300");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CONTENT_TYPE], "image/png");
        assert_eq!(response.body(), b"stored PNG bytes");
    }

    #[test]
    fn serves_cached_epic_portrait_from_the_library_cover_id() {
        let tmp = tempfile::tempdir().unwrap();
        let mut store = Store::open_in_memory().unwrap();
        ichi_core::sources::add(store.conn(), Platform::Epic, None, "now").unwrap();
        let snapshot = ScanSnapshot {
            listings: vec![ScanListing {
                external_id: "namespace:item:app".into(),
                title: "Test game".into(),
                install_path: tmp.path().join("game"),
                state: InstallState::Installed,
                classification: Classification::Game,
                platform_last_played_at: None,
            }],
            ..Default::default()
        };
        let ids = ichi_core::library::reconcile(store.conn_mut(), Platform::Epic, &snapshot, "now")
            .unwrap();
        let state = AppState::new(store);
        let folder = tmp.path().join("epic-covers").join(&ids[0]);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("w300.jpg"), b"stored Epic cover").unwrap();

        let cover_id = crate::commands::game_dtos(&state, None).unwrap()[0]
            .cover_id
            .clone()
            .unwrap();
        let request_path = format!("/{cover_id}/w300");
        let artwork = LauncherArtwork::from_path(&request_path).unwrap();
        let (bytes, mime) = launcher_image(&state, Some(tmp.path()), artwork).unwrap();
        assert_eq!(bytes, b"stored Epic cover");
        assert_eq!(mime, "image/jpeg");
        assert!(LauncherArtwork::from_path("/epic-cover-../w300").is_none());
    }
}
