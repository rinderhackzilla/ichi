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
/// Portrait key images of an Epic offer, best first.
const COVER_TYPES: &[&str] = &[
    "LibraryImageTall",
    "DieselGameBoxTall",
    "OfferImageTall",
    "Thumbnail",
];
/// Landscape key images (16:9 store and library art), best first.
const HERO_TYPES: &[&str] = &["DieselStoreFrontWide", "OfferImageWide", "DieselGameBox"];
/// Transparent wordmarks, best first.
const LOGO_TYPES: &[&str] = &["ProductLogo", "DieselGameBoxLogo"];
/// GOG's public product data (no account, no cookie): `images.background` is the wide store backdrop.
const GOG_PRODUCTS: &str = "https://api.gog.com/products/";
const GOG_IMAGE_HOSTS: &[&str] = &[
    "images.gog.com",
    "images-1.gog.com",
    "images-2.gog.com",
    "images-3.gog.com",
    "images-4.gog.com",
    "images.gog-statics.com",
    "images-1.gog-statics.com",
    "images-2.gog-statics.com",
    "images-3.gog-statics.com",
    "images-4.gog-statics.com",
];
const RETRY_DELAY: Duration = Duration::from_secs(5 * 60);

pub type Image = (Vec<u8>, &'static str);

/// Artwork a launcher's public catalog supplies for an owned title. Each kind is cached on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Remote {
    EpicCover,
    EpicHero,
    EpicLogo,
    GogHero,
}

impl Remote {
    pub fn platform(self) -> Platform {
        match self {
            Self::GogHero => Platform::Gog,
            _ => Platform::Epic,
        }
    }

    /// The prefix of the artwork id the library hands to the frontend (`<prefix>-<game id>`).
    pub fn id_prefix(self) -> &'static str {
        match self {
            Self::EpicCover => "epic-cover",
            Self::EpicHero => "epic-hero",
            Self::EpicLogo => "epic-logo",
            Self::GogHero => "gog-hero",
        }
    }

    pub fn from_id(id: &str) -> Option<(Self, &str)> {
        [
            Self::EpicCover,
            Self::EpicHero,
            Self::EpicLogo,
            Self::GogHero,
        ]
        .into_iter()
        .find_map(|remote| {
            let game = id.strip_prefix(remote.id_prefix())?.strip_prefix('-')?;
            Some((remote, game))
        })
    }

    /// Cache folder below the app cache. Epic portraits keep their original folder and file names.
    fn folder(self) -> &'static str {
        match self.platform() {
            Platform::Gog => "gog-art",
            _ => "epic-covers",
        }
    }

    fn file_prefix(self) -> &'static str {
        match self {
            Self::EpicCover => "",
            Self::EpicHero | Self::GogHero => "hero-",
            Self::EpicLogo => "logo-",
        }
    }

    /// Only real artwork of the expected shape is kept; a square or portrait store image never stands in for a
    /// backdrop, and a logo must be a transparent wordmark that can sit on artwork.
    fn fits(self, image: &process::Processed) -> bool {
        match self {
            Self::EpicCover => image.width < image.height,
            Self::EpicHero | Self::GogHero => image.width * 10 >= image.height * 14,
            Self::EpicLogo => image.has_alpha && image.width > image.height,
        }
    }
}

/// Sharded to deduplicate concurrent requests for the same title while bounding media work.
#[derive(Default)]
pub struct LauncherArt {
    epic: OnceLock<Option<Http>>,
    gog: OnceLock<Option<Http>>,
    recent_failures: [Mutex<HashMap<String, Instant>>; 4],
}

impl LauncherArt {
    /// `cache_root` is the app cache directory; each platform keeps its own folder below it.
    pub fn load(
        &self,
        cache_root: &Path,
        game_id: &str,
        external_id: &str,
        title: &str,
        remote: Remote,
        thumbnail: bool,
    ) -> Option<Image> {
        if !safe_component(game_id) {
            return None;
        }
        let root = cache_root.join(remote.folder());
        let prefix = remote.file_prefix();
        let original = format!("{prefix}original");
        let small = format!("{prefix}w300");
        let shard =
            game_id.bytes().fold(0u8, u8::wrapping_add) as usize % self.recent_failures.len();
        let mut failures = self.recent_failures[shard].lock().ok()?;
        if let Some(image) = read_cached(&root, game_id, if thumbnail { &small } else { &original })
        {
            return Some(image);
        }
        let key = format!("{game_id}/{}", remote.id_prefix());
        failures.retain(|_, attempted| attempted.elapsed() < RETRY_DELAY);
        if failures.contains_key(&key) {
            return None;
        }
        let image = read_cached(&root, game_id, &original)
            .and_then(|(bytes, _)| processed(bytes, remote))
            .or_else(|| self.download(remote, external_id, title));
        let Some((bytes, processed)) = image else {
            failures.insert(key, Instant::now());
            return None;
        };

        let thumb_ext = if processed.has_alpha { "png" } else { "jpg" };
        if let Ok(dir) = store_dir(&root, game_id) {
            cache_file(&dir, &original, processed.ext, &bytes);
            cache_file(&dir, &small, thumb_ext, &processed.thumb);
        }
        if thumbnail {
            Some((processed.thumb, mime(thumb_ext)?))
        } else {
            Some((bytes, mime(processed.ext)?))
        }
    }

    fn download(
        &self,
        remote: Remote,
        external_id: &str,
        title: &str,
    ) -> Option<(Vec<u8>, process::Processed)> {
        let (http, urls, allows): (_, Vec<Url>, fn(&Url) -> bool) = match remote.platform() {
            Platform::Gog => {
                let http = self.gog_http()?;
                if !crate::adapters::gog::valid_id(external_id) {
                    return None;
                }
                let response = http
                    .get(&format!("{GOG_PRODUCTS}{external_id}"), None)
                    .ok()?;
                (
                    http,
                    gog_background(&response).into_iter().collect(),
                    is_gog_image,
                )
            }
            _ => {
                let http = self.epic_http()?;
                let (namespace, item) = identity(external_id)?;
                let response = http.get(storefront_url(namespace).as_str(), None).ok()?;
                let types = match remote {
                    Remote::EpicHero => HERO_TYPES,
                    Remote::EpicLogo => LOGO_TYPES,
                    _ => COVER_TYPES,
                };
                (
                    http,
                    epic_urls(&response, namespace, item, title, types)?,
                    is_epic_image,
                )
            }
        };
        for url in urls.into_iter().take(4) {
            if let Some(image) = http
                .get_public_image(url, allows, || Ok(()))
                .ok()?
                .and_then(|bytes| processed(bytes, remote))
            {
                return Some(image);
            }
        }
        None
    }

    /// The store slug of an owned Epic title, for its page in the Epic Games app (`com.epicgames.launcher://store/p/`).
    /// Read from the same public storefront as the artwork; no account data is sent.
    pub fn epic_store_slug(&self, namespace: &str) -> Option<String> {
        if !epic::valid_id(namespace) {
            return None;
        }
        let http = self.epic_http()?;
        let mut url = Url::parse(STORE).expect("static Epic storefront URL");
        let query = format!(
            r#"{{Catalog{{searchStore(namespace:"{namespace}",country:"US",locale:"en-US",count:50){{elements{{namespace offerType productSlug catalogNs{{mappings(pageType:"productHome"){{pageSlug}}}}}}}}}}}}"#
        );
        url.query_pairs_mut().append_pair("query", &query);
        store_slug(&http.get(url.as_str(), None).ok()?, namespace)
    }

    fn epic_http(&self) -> Option<&Http> {
        self.epic
            .get_or_init(|| {
                let hosts = ["store.epicgames.com"]
                    .into_iter()
                    .chain(CDN_HOSTS.iter().copied())
                    .collect::<Vec<_>>();
                Http::new(Platform::Epic, &hosts, Duration::from_millis(300)).ok()
            })
            .as_ref()
    }

    fn gog_http(&self) -> Option<&Http> {
        self.gog
            .get_or_init(|| {
                let hosts = ["api.gog.com"]
                    .into_iter()
                    .chain(GOG_IMAGE_HOSTS.iter().copied())
                    .collect::<Vec<_>>();
                Http::new(Platform::Gog, &hosts, Duration::from_millis(300)).ok()
            })
            .as_ref()
    }
}

fn storefront_url(namespace: &str) -> Url {
    let mut url = Url::parse(STORE).expect("static Epic storefront URL");
    // The manifest namespace is validated before it enters the query. No account data is sent.
    let query = format!(
        r#"{{Catalog{{searchStore(namespace:"{namespace}",country:"US",locale:"en-US",count:50){{elements{{namespace title offerType items{{id}} keyImages{{type url}}}}}}}}}}"#
    );
    url.query_pairs_mut().append_pair("query", &query);
    url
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

fn epic_urls(
    body: &[u8],
    namespace: &str,
    item: Option<&str>,
    title: &str,
    types: &[&str],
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
        for kind in types {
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

fn processed(bytes: Vec<u8>, remote: Remote) -> Option<(Vec<u8>, process::Processed)> {
    let processed = process::process(&bytes)?;
    remote.fits(&processed).then_some((bytes, processed))
}

#[derive(Deserialize)]
struct SlugResponse {
    data: SlugData,
}

#[derive(Deserialize)]
struct SlugData {
    #[serde(rename = "Catalog")]
    catalog: SlugCatalog,
}

#[derive(Deserialize)]
struct SlugCatalog {
    #[serde(rename = "searchStore")]
    store: SlugStore,
}

#[derive(Deserialize)]
struct SlugStore {
    elements: Vec<SlugOffer>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SlugOffer {
    namespace: String,
    offer_type: Option<String>,
    product_slug: Option<String>,
    catalog_ns: Option<CatalogNs>,
}

#[derive(Deserialize)]
struct CatalogNs {
    #[serde(default)]
    mappings: Option<Vec<Mapping>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Mapping {
    page_slug: Option<String>,
}

/// The product page slug of the namespace's base game: the catalog mapping first, then the older product slug.
fn store_slug(body: &[u8], namespace: &str) -> Option<String> {
    let mut offers = serde_json::from_slice::<SlugResponse>(body)
        .ok()?
        .data
        .catalog
        .store
        .elements;
    offers.retain(|offer| offer.namespace == namespace);
    offers.sort_by_key(|offer| offer.offer_type.as_deref() != Some("BASE_GAME"));
    offers.into_iter().find_map(|offer| {
        let mapped = offer
            .catalog_ns
            .and_then(|ns| ns.mappings)
            .into_iter()
            .flatten()
            .find_map(|mapping| mapping.page_slug);
        let product = offer
            .product_slug
            .map(|slug| slug.trim_end_matches("/home").to_owned());
        [mapped, product].into_iter().flatten().find(|slug| {
            !slug.is_empty()
                && slug
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
    })
}

#[derive(Deserialize)]
struct GogProduct {
    images: Option<GogImages>,
}

#[derive(Deserialize)]
struct GogImages {
    background: Option<String>,
}

/// GOG lists its images protocol-relative (`//images-3.gog.com/<hash>.jpg`).
fn gog_background(body: &[u8]) -> Option<Url> {
    let path = serde_json::from_slice::<GogProduct>(body)
        .ok()?
        .images?
        .background?;
    let url = if path.starts_with("//") {
        Url::parse(&format!("https:{path}")).ok()?
    } else {
        Url::parse(&path).ok()?
    };
    is_gog_image(&url).then_some(url)
}

fn is_gog_image(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url
            .host_str()
            .is_some_and(|host| GOG_IMAGE_HOSTS.contains(&host))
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
        let urls = epic_urls(offers, "game", Some("edition"), "Base", COVER_TYPES).unwrap();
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
        let game = tmp.path().join("epic-covers").join("game");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("w300.jpg"), b"stored cover").unwrap();
        let covers = LauncherArt::default();
        assert_eq!(
            covers
                .load(
                    tmp.path(),
                    "game",
                    "invalid:listing",
                    "Title",
                    Remote::EpicCover,
                    true
                )
                .unwrap()
                .0,
            b"stored cover"
        );
        assert!(covers.epic.get().is_none());
    }

    #[test]
    fn epic_wide_art_and_logos_come_from_their_own_key_images() {
        let offers = br#"{"data":{"Catalog":{"searchStore":{"elements":[
          {"namespace":"game","title":"Base","offerType":"BASE_GAME","keyImages":[
            {"type":"OfferImageTall","url":"https://cdn1.epicgames.com/tall"},
            {"type":"OfferImageWide","url":"https://cdn1.epicgames.com/wide"},
            {"type":"DieselStoreFrontWide","url":"https://cdn2.epicgames.com/storefront"},
            {"type":"ProductLogo","url":"https://cdn1.epicgames.com/logo"},
            {"type":"DieselGameBox","url":"https://evil.example/box"}]}
        ]}}}}"#;
        let paths = |types| {
            epic_urls(offers, "game", None, "Base", types)
                .unwrap()
                .iter()
                .map(|url| url.path().to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(paths(HERO_TYPES), ["/storefront", "/wide"]);
        assert_eq!(paths(LOGO_TYPES), ["/logo"]);
        assert_eq!(paths(COVER_TYPES), ["/tall"]);
    }

    #[test]
    fn epic_store_slug_prefers_the_base_game_page() {
        let body = br#"{"data":{"Catalog":{"searchStore":{"elements":[
          {"namespace":"game","offerType":"DLC","productSlug":"the-game-dlc","catalogNs":{"mappings":[]}},
          {"namespace":"game","offerType":"BASE_GAME","productSlug":"the-game/home","catalogNs":{"mappings":[{"pageSlug":"the-game"}]}},
          {"namespace":"other","offerType":"BASE_GAME","productSlug":"other","catalogNs":null}
        ]}}}}"#;
        assert_eq!(store_slug(body, "game").as_deref(), Some("the-game"));
        let legacy = br#"{"data":{"Catalog":{"searchStore":{"elements":[
          {"namespace":"game","offerType":"BASE_GAME","productSlug":"old-game/home","catalogNs":{"mappings":null}}
        ]}}}}"#;
        assert_eq!(store_slug(legacy, "game").as_deref(), Some("old-game"));
        let unsafe_slug = br#"{"data":{"Catalog":{"searchStore":{"elements":[
          {"namespace":"game","offerType":"BASE_GAME","productSlug":"../x?y","catalogNs":null}
        ]}}}}"#;
        assert_eq!(store_slug(unsafe_slug, "game"), None);
    }

    #[test]
    fn gog_background_is_read_from_public_product_data() {
        let body = br#"{"id":1207658924,"images":{"background":"//images-3.gog.com/abc.jpg","logo":"//images-3.gog.com/abc_glx_logo.jpg"}}"#;
        assert_eq!(
            gog_background(body).unwrap().as_str(),
            "https://images-3.gog.com/abc.jpg"
        );
        assert!(gog_background(br#"{"images":{"background":"//evil.example/abc.jpg"}}"#).is_none());
        assert!(gog_background(br#"{"images":{}}"#).is_none());
        assert!(gog_background(b"not json").is_none());
    }

    #[test]
    fn artwork_ids_name_their_kind_and_shapes_are_checked() {
        assert_eq!(
            Remote::from_id("epic-hero-abc"),
            Some((Remote::EpicHero, "abc"))
        );
        assert_eq!(
            Remote::from_id("gog-hero-abc"),
            Some((Remote::GogHero, "abc"))
        );
        assert_eq!(
            Remote::from_id("epic-cover-abc"),
            Some((Remote::EpicCover, "abc"))
        );
        assert_eq!(Remote::from_id("epic-heroabc"), None);
        let shape = |width, height, has_alpha| process::Processed {
            width,
            height,
            dominant_color: String::new(),
            has_alpha,
            ext: "png",
            thumb: Vec::new(),
        };
        assert!(Remote::EpicHero.fits(&shape(1920, 1080, false)));
        assert!(!Remote::EpicHero.fits(&shape(1000, 1000, false)));
        assert!(!Remote::GogHero.fits(&shape(600, 900, false)));
        assert!(Remote::EpicCover.fits(&shape(600, 900, false)));
        assert!(Remote::EpicLogo.fits(&shape(800, 300, true)));
        assert!(!Remote::EpicLogo.fits(&shape(800, 300, false)));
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
