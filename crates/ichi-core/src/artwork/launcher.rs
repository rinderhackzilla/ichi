//! Launcher artwork that can be resolved on demand without writing library rows.
use super::{process, safe_component, served_path, store_dir, write_new};
use crate::{account_http::Http, adapters::epic, domain::Platform};
use reqwest::Url;
use serde::Deserialize;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const STORE: &str = "https://store.epicgames.com/graphql";
const CDN_HOSTS: &[&str] = &[
    "cdn1.epicgames.com",
    "cdn2.epicgames.com",
    "cdn1.unrealengine.com",
    "cdn2.unrealengine.com",
];
const IMAGE_TYPES: &[&str] = &[
    "LibraryImageTall",
    "DieselGameBoxTall",
    "OfferImageTall",
    "Thumbnail",
];
const RETRY_DELAY: Duration = Duration::from_secs(5 * 60);

pub type Image = (Vec<u8>, &'static str);

/// Sharded to deduplicate concurrent requests for the same title while bounding media work.
#[derive(Default)]
pub struct EpicCovers {
    http: OnceLock<Option<Http>>,
    recent_failures: [Mutex<HashMap<String, Instant>>; 4],
}

impl EpicCovers {
    pub fn load(
        &self,
        root: &Path,
        game_id: &str,
        external_id: &str,
        title: &str,
        thumbnail: bool,
    ) -> Option<Image> {
        if !safe_component(game_id) {
            return None;
        }
        let shard =
            game_id.bytes().fold(0u8, u8::wrapping_add) as usize % self.recent_failures.len();
        let mut failures = self.recent_failures[shard].lock().ok()?;
        let variant = if thumbnail { "w300" } else { "original" };
        if let Some(image) = read_cached(root, game_id, variant) {
            return Some(image);
        }
        failures.retain(|_, attempted| attempted.elapsed() < RETRY_DELAY);
        if failures.contains_key(game_id) {
            return None;
        }
        let image = read_cached(root, game_id, "original")
            .and_then(|(bytes, _)| process_cover(bytes))
            .or_else(|| self.download(external_id, title));
        let Some((bytes, processed)) = image else {
            failures.insert(game_id.to_owned(), Instant::now());
            return None;
        };

        let thumb_ext = if processed.has_alpha { "png" } else { "jpg" };
        if let Ok(dir) = store_dir(root, game_id) {
            cache_file(&dir, "original", processed.ext, &bytes);
            cache_file(&dir, "w300", thumb_ext, &processed.thumb);
        }
        if thumbnail {
            Some((processed.thumb, mime(thumb_ext)?))
        } else {
            Some((bytes, mime(processed.ext)?))
        }
    }

    fn download(&self, external_id: &str, title: &str) -> Option<(Vec<u8>, process::Processed)> {
        let (namespace, item) = identity(external_id)?;
        let http = self
            .http
            .get_or_init(|| {
                let hosts = ["store.epicgames.com"]
                    .into_iter()
                    .chain(CDN_HOSTS.iter().copied())
                    .collect::<Vec<_>>();
                Http::new(Platform::Epic, &hosts, Duration::from_millis(300)).ok()
            })
            .as_ref()?;
        let mut url = Url::parse(STORE).expect("static Epic storefront URL");
        // The manifest namespace is validated before it enters the query. No account data is sent.
        let query = format!(
            r#"{{Catalog{{searchStore(namespace:"{namespace}",country:"US",locale:"en-US",count:50){{elements{{namespace title offerType items{{id}} keyImages{{type url}}}}}}}}}}"#
        );
        url.query_pairs_mut().append_pair("query", &query);
        let response = http.get(url.as_str(), None).ok()?;
        for url in portrait_urls(&response, namespace, item, title)?
            .into_iter()
            .take(4)
        {
            if let Some(image) = http
                .get_public_image(url, is_epic_image, || Ok(()))
                .ok()?
                .and_then(process_cover)
            {
                return Some(image);
            }
        }
        None
    }
}

fn identity(external_id: &str) -> Option<(&str, Option<&str>)> {
    epic::local_id(external_id)
        .map(|(namespace, item, _)| (namespace, Some(item)))
        .or_else(|| epic::valid_id(external_id).then_some((external_id, None)))
}

#[derive(Deserialize)]
struct SearchResponse {
    data: SearchData,
}

#[derive(Deserialize)]
struct SearchData {
    #[serde(rename = "Catalog")]
    catalog: SearchCatalog,
}

#[derive(Deserialize)]
struct SearchCatalog {
    #[serde(rename = "searchStore")]
    store: SearchStore,
}

#[derive(Deserialize)]
struct SearchStore {
    elements: Vec<Offer>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Offer {
    namespace: String,
    title: String,
    offer_type: Option<String>,
    #[serde(default)]
    items: Vec<Item>,
    #[serde(default)]
    key_images: Vec<KeyImage>,
}

#[derive(Deserialize)]
struct Item {
    id: String,
}

#[derive(Deserialize)]
struct KeyImage {
    #[serde(rename = "type")]
    kind: String,
    url: String,
}

fn portrait_urls(
    body: &[u8],
    namespace: &str,
    item: Option<&str>,
    title: &str,
) -> Option<Vec<Url>> {
    let mut offers = serde_json::from_slice::<SearchResponse>(body)
        .ok()?
        .data
        .catalog
        .store
        .elements;
    let rank = |offer: &Offer| {
        if item.is_some_and(|id| offer.items.iter().any(|entry| entry.id == id)) {
            0
        } else if offer.title.trim().eq_ignore_ascii_case(title.trim()) && !title.is_empty() {
            1
        } else if matches!(offer.offer_type.as_deref(), Some("BASE_GAME")) {
            2
        } else {
            3
        }
    };
    offers.retain(|offer| offer.namespace == namespace && rank(offer) < 3);
    offers.sort_by_key(rank);
    let mut urls = Vec::new();
    for offer in offers {
        for kind in IMAGE_TYPES {
            urls.extend(
                offer
                    .key_images
                    .iter()
                    .filter(|image| image.kind == *kind)
                    .filter_map(|image| Url::parse(&image.url).ok())
                    .filter(is_epic_image),
            );
        }
    }
    urls.dedup();
    Some(urls)
}

fn is_epic_image(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.host_str().is_some_and(|host| CDN_HOSTS.contains(&host))
}

fn process_cover(bytes: Vec<u8>) -> Option<(Vec<u8>, process::Processed)> {
    let processed = process::process(&bytes)?;
    (processed.width < processed.height).then_some((bytes, processed))
}

fn mime(ext: &str) -> Option<&'static str> {
    match ext {
        "jpg" => Some("image/jpeg"),
        "png" => Some("image/png"),
        "webp" => Some("image/webp"),
        _ => None,
    }
}

fn read_image(root: &Path, relative: &Path) -> Option<Image> {
    let path = served_path(root, relative)?;
    let mime = mime(relative.extension()?.to_str()?)?;
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(process::MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (!bytes.is_empty() && bytes.len() <= process::MAX_BYTES).then_some((bytes, mime))
}

fn read_cached(root: &Path, game_id: &str, variant: &str) -> Option<Image> {
    ["jpg", "png", "webp"]
        .into_iter()
        .find_map(|ext| read_image(root, &Path::new(game_id).join(format!("{variant}.{ext}"))))
}

fn cache_file(dir: &Path, variant: &str, ext: &str, bytes: &[u8]) {
    let path = dir.join(format!("{variant}.{ext}"));
    if path.exists() {
        return;
    }
    let tmp = dir.join(format!("{}.tmp", uuid::Uuid::new_v4()));
    if write_new(&tmp, bytes).is_ok() && std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(tmp);
    }
}

/// Steam has shipped both flat and content-hash layouts within each app's library cache.
pub fn steam_artwork(steam_root: &Path, app_id: &str, kind: super::Kind) -> Option<Image> {
    app_id.parse::<u32>().ok()?;
    let name = match kind {
        super::Kind::Logo => "logo.png",
        super::Kind::Hero => "library_hero.jpg",
        _ => return None,
    };
    let root = steam_root.join("appcache").join("librarycache");
    let app = Path::new(app_id);
    if let Some(image) = read_image(&root, &app.join(name)) {
        return Some(image);
    }
    let mut candidates: Vec<(Option<std::time::SystemTime>, PathBuf)> =
        std::fs::read_dir(root.join(app))
            .ok()?
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let hash = entry.file_name();
                let hash = hash.to_str()?;
                if hash.len() != 40 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                    return None;
                }
                let relative = app.join(hash).join(name);
                let modified = served_path(&root, &relative)?
                    .metadata()
                    .ok()?
                    .modified()
                    .ok();
                Some((modified, relative))
            })
            .collect();
    candidates.sort_by(|a, b| b.cmp(a));
    candidates
        .into_iter()
        .find_map(|(_, relative)| read_image(&root, &relative))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_portrait_of_exact_epic_item_and_checks_cdn_hosts() {
        let offers = br#"{"data":{"Catalog":{"searchStore":{"elements":[
          {"namespace":"game","title":"Base","offerType":"BASE_GAME","keyImages":[
            {"type":"OfferImageTall","url":"https://cdn1.epicgames.com/base"}]},
          {"namespace":"game","title":"Edition","items":[{"id":"edition"}],"keyImages":[
            {"type":"OfferImageWide","url":"https://cdn1.epicgames.com/wide"},
            {"type":"LibraryImageTall","url":"https://cdn1.epicgames.com.invalid/counterfeit"},
            {"type":"DieselGameBoxTall","url":"https://cdn1.epicgames.com/portrait"}]},
          {"namespace":"unrelated","title":"Base","offerType":"BASE_GAME","items":[{"id":"edition"}],"keyImages":[
            {"type":"OfferImageTall","url":"https://cdn1.epicgames.com/unrelated"}]}
        ]}}}}"#;
        let urls = portrait_urls(offers, "game", Some("edition"), "Base").unwrap();
        assert_eq!(
            urls.iter().map(Url::path).collect::<Vec<_>>(),
            ["/portrait", "/base"]
        );
        assert_eq!(
            identity("game:edition:app"),
            Some(("game", Some("edition")))
        );
        assert_eq!(identity("game"), Some(("game", None)));
        assert_eq!(identity("other:invalid"), None);
    }

    #[test]
    fn reads_epic_cover_from_cache_without_contacting_store() {
        let tmp = tempfile::tempdir().unwrap();
        let game = tmp.path().join("game");
        std::fs::create_dir(&game).unwrap();
        std::fs::write(game.join("w300.jpg"), b"stored cover").unwrap();
        let covers = EpicCovers::default();
        assert_eq!(
            covers
                .load(tmp.path(), "game", "invalid:listing", "Title", true)
                .unwrap()
                .0,
            b"stored cover"
        );
        assert!(covers.http.get().is_none());
    }

    #[test]
    fn reads_steam_logos_and_backdrops_from_both_cache_layouts() {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("appcache/librarycache/440");
        let hash = app.join("0123456789abcdef0123456789abcdef01234567");
        std::fs::create_dir_all(&hash).unwrap();
        std::fs::write(app.join("logo.png"), b"cached wordmark").unwrap();
        std::fs::write(hash.join("library_hero.jpg"), b"cached backdrop").unwrap();

        assert_eq!(
            steam_artwork(root.path(), "440", super::super::Kind::Logo)
                .unwrap()
                .0,
            b"cached wordmark"
        );
        assert_eq!(
            steam_artwork(root.path(), "440", super::super::Kind::Hero)
                .unwrap()
                .0,
            b"cached backdrop"
        );
        assert!(steam_artwork(root.path(), "../440", super::super::Kind::Logo).is_none());
    }
}
