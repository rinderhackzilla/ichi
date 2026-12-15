//! S5 GOG spike fixtures (docs/spikes/S5-gog.md): checks the facts the later GOG adapter relies on, against the
//! anonymized measurements. No adapter, no registry, no network.
mod common;

use serde_json::Value;

fn fixture(name: &str) -> Value {
    let path = common::fixtures_dir().join("gog").join(name);
    serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_else(|| panic!("{key} missing"))
}

/// #20: the registry key is the stable `external_id` (gameID = productID = key), exe and workingDir lie under
/// `path`, an empty `launchParam` is a real value, and the install path is not bound to `DefaultPackPath`.
#[test]
fn registry_entries_identify_and_locate_the_game() {
    let reg = fixture("registry.json");
    let after = &reg["after_galaxy"];
    let games = after["Games"].as_object().unwrap();
    assert!(!games.is_empty());
    for (key, game) in games {
        assert_eq!(s(game, "gameID"), key);
        assert_eq!(s(game, "productID"), key);
        assert!(key.bytes().all(|b| b.is_ascii_digit()), "numeric id {key}");
        let path = s(game, "path");
        let exe = s(game, "exe");
        assert!(exe.starts_with(&format!("{path}\\")), "exe under path");
        assert!(
            s(game, "workingDir").starts_with(path),
            "workingDir under path"
        );
        assert_eq!(exe.rsplit('\\').next(), Some(s(game, "exeFile")));
        assert!(s(game, "launchCommand").starts_with(exe));
        assert_eq!(s(game, "launchParam"), "", "observed: present but empty");
        assert!(!path.starts_with(s(&after["root"], "DefaultPackPath").trim_end_matches('\\')));
    }
}

/// #20: `goggame-<id>.info` in the install folder names the same game and its primary play task, relative to
/// the registry `path`.
#[test]
fn info_file_matches_the_registry() {
    let game = &fixture("registry.json")["after_galaxy"]["Games"]["1377413834"];
    let info = fixture("goggame-1377413834.info");
    assert_eq!(s(&info, "gameId"), "1377413834");
    assert_eq!(s(&info, "rootGameId"), "1377413834");
    assert_eq!(s(&info, "name"), s(game, "gameName"));
    let primary: Vec<&Value> = info["playTasks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["isPrimary"] == true)
        .collect();
    assert_eq!(primary.len(), 1);
    assert_eq!(s(primary[0], "type"), "FileTask");
    assert_eq!(s(primary[0], "category"), "game");
    assert_eq!(
        format!("{}\\{}", s(game, "path"), s(primary[0], "path")),
        s(game, "exe")
    );
}

/// #21: the launcher exe comes from `GalaxyClient\paths\client` + `clientExecutable`; before Galaxy was installed
/// neither the key nor the `goggalaxy` protocol existed, which the adapter reports as `LAUNCHER_NOT_FOUND`.
#[test]
fn galaxy_client_location_and_missing_launcher() {
    let reg = fixture("registry.json");
    let client = &reg["after_galaxy"]["GalaxyClient"];
    let exe = format!(
        "{}\\{}",
        s(&client["paths"], "client"),
        s(client, "clientExecutable")
    );
    assert_eq!(exe, r"C:\Program Files\GOG Galaxy\GalaxyClient.exe");
    let protocol = s(&reg["after_galaxy"]["protocol"], "goggalaxy");
    assert!(protocol.starts_with(&format!("\"{exe}\"")));
    let before = &reg["before_galaxy"];
    assert!(before["GalaxyClient"].is_null() && before["protocol"]["goggalaxy"].is_null());
    assert!(
        before["Games"].as_object().unwrap().is_empty(),
        "uninstall leaves an empty Games key"
    );
}

/// #22: GOG rows are keyed `gog_<gameID>`; the DB holds other platforms too, so only that prefix may be read; the
/// account id is never kept (anonymized to 0 here).
#[test]
fn galaxy_db_rows_are_gog_only_and_anonymized() {
    let db = fixture("galaxy-db.json");
    let times = &db["rows"]["GameTimes"][0];
    let last = &db["rows"]["LastPlayedDates"][0];
    assert_eq!(s(times, "releaseKey"), "gog_1377413834");
    assert_eq!(s(last, "gameReleaseKey"), "gog_1377413834");
    assert!(times["minutesInGame"].as_u64().is_some());
    assert_eq!(times["userId"], 0);
    assert_eq!(last["userId"], 0);
    let stamp = s(last, "lastPlayedDate");
    assert_eq!(stamp.len(), 19, "UTC without zone: YYYY-MM-DD HH:MM:SS");
    let prefixes = db["observed"]["prefixCounts"]["GameTimes"]
        .as_object()
        .unwrap();
    assert!(prefixes.len() > 1 && prefixes.contains_key("gog_"));
}

/// #23: the game list comes from `getFilteredProducts` (all of them are in `owned`, `owned` has more IDs);
/// without a session the endpoint redirects to an HTML login instead of answering with an error status.
#[test]
fn web_library_shapes() {
    let web = fixture("web.json");
    let owned: Vec<u64> = web["userDataGames"]["owned"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_u64().unwrap())
        .collect();
    let products = web["getFilteredProducts"]["products"].as_array().unwrap();
    assert_eq!(
        web["getFilteredProducts"]["totalProducts"].as_u64(),
        Some(products.len() as u64)
    );
    for p in products {
        let id = p["id"].as_u64().unwrap();
        assert!(owned.contains(&id), "{id} in owned");
        assert!(!s(p, "title").is_empty());
        assert!(s(p, "image").starts_with("//images-1.gog-statics.com/"));
        assert!(p["isGame"].is_boolean() && p["isHidden"].is_boolean());
    }
    assert!(
        owned.len() > products.len(),
        "owned also lists non-game IDs"
    );
    assert!(products.iter().any(|p| p["id"] == 1377413834));
    let unauth = &web["unauthenticated"];
    assert_eq!(s(unauth, "result"), "redirect");
    assert_eq!(unauth["json"], false);
}

/// Anonymization guard: no real install drive, user path, e-mail address or account id in any GOG fixture.
#[test]
fn fixtures_are_anonymized() {
    let dir = common::fixtures_dir().join("gog");
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        for never in ["F:\\\\", "C:\\\\Users", "@", "51091572485880267"] {
            assert!(!text.contains(never), "{never} in {}", path.display());
        }
    }
}
