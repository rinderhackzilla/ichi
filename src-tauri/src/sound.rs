//! Delivery of sound-pack files to the main window (ADR-0022): `ichi-sound://localhost/<pack>/<moment>`.
//! Only files that `sound_packs::resolve` accepts are read: inside `<data>\sounds`, no links, allowed types and sizes.
use ichi_core::sound_packs::{mime, resolve, resolve_steam, SoundEvent, STEAM_PACK};
use tauri::http::{header, Response, StatusCode};
use tauri::{UriSchemeContext, UriSchemeResponder, Wry};

pub fn handle(
    ctx: UriSchemeContext<'_, Wry>,
    request: tauri::http::Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    if ctx.webview_label() != "main" || request.method() != tauri::http::Method::GET {
        responder.respond(not_found());
        return;
    }
    let Some(root) = crate::module_commands::sounds_dir(ctx.app_handle()) else {
        responder.respond(not_found());
        return;
    };
    let path = request.uri().path().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        let file = parse(&path).and_then(|(pack, event)| match pack.as_str() {
            STEAM_PACK => resolve_steam(&crate::module_commands::steam_sounds_dir()?, event),
            _ => resolve(&root, &pack, event),
        });
        let response = file
            .and_then(|file| Some((std::fs::read(&file).ok()?, mime(&file)?)))
            .map_or_else(not_found, |(bytes, mime)| {
                Response::builder()
                    .header(header::CONTENT_TYPE, mime)
                    .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
                    .header(header::CACHE_CONTROL, "no-store")
                    .body(bytes)
                    .expect("static response headers")
            });
        responder.respond(response);
    });
}

/// `/<percent-encoded pack>/<moment>` → (pack, moment).
fn parse(path: &str) -> Option<(String, SoundEvent)> {
    let (pack, event) = path.strip_prefix('/')?.split_once('/')?;
    Some((decode(pack)?, SoundEvent::from_key(event)?))
}

fn decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = input.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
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

    #[test]
    fn paths_name_a_pack_and_a_moment() {
        assert_eq!(
            parse("/Deck%20Classic/move"),
            Some(("Deck Classic".into(), SoundEvent::Move))
        );
        assert_eq!(
            parse("/r%C3%A9tro/music"),
            Some(("rétro".into(), SoundEvent::Music))
        );
        assert_eq!(parse("/pack/unknown"), None);
        assert_eq!(parse("/pack"), None);
        assert_eq!(parse("/bad%2/move"), None);
        // Decoded traversal never passes `resolve`'s ID check.
        assert!(!ichi_core::sound_packs::safe_id(
            &decode("..%2F..").unwrap()
        ));
    }
}
