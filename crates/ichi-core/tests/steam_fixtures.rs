//! AK1: all 11 S4 fixtures against `tests/fixtures/expected.json` (adapted for decision C), no Steam, no registry.
mod common;

use ichi_core::adapters::steam::{parse_libraryfolders, SteamAdapter};
use ichi_core::domain::{
    path_key, unix_to_iso, Availability, Classification, InstallState, PlatformAdapter,
};
use serde_json::Value;
use std::path::PathBuf;

fn libraries(steam: &std::path::Path) -> Vec<PathBuf> {
    let bytes = std::fs::read(steam.join("steamapps").join("libraryfolders.vdf")).unwrap();
    let (paths, legacy) = parse_libraryfolders(&bytes).unwrap();
    legacy
        .then(|| steam.to_path_buf())
        .into_iter()
        .chain(paths)
        .collect()
}

#[test]
fn all_s4_fixture_cases() {
    let expected: Value = serde_json::from_slice(
        &std::fs::read(common::fixtures_dir().join("expected.json")).unwrap(),
    )
    .unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let mut cases = 0;
    for (case, exp) in expected.as_object().unwrap() {
        if case.starts_with('_') {
            continue;
        }
        cases += 1;
        if let Some(parse) = exp.get("parse") {
            let file = common::fixtures_dir()
                .join("steam")
                .join(case)
                .join("libraryfolders.vdf");
            let (got, legacy) = parse_libraryfolders(&std::fs::read(file).unwrap()).unwrap();
            let want: Vec<PathBuf> = parse
                .as_array()
                .unwrap()
                .iter()
                .map(|p| PathBuf::from(p.as_str().unwrap()))
                .collect();
            assert!(!legacy, "{case}");
            assert_eq!(got, want, "{case}");
            continue;
        }
        let dir = common::materialize(case, tmp.path());
        let steam = match exp.get("registry") {
            Some(Value::Null) => None,
            Some(v) => Some(dir.join(v.as_str().unwrap())),
            None => Some(common::steam_root(&dir)),
        };
        let adapter = SteamAdapter::new(steam.clone());
        let result = &exp["result"];
        let detect = adapter.detect();
        match result["detect"].as_str().unwrap() {
            "NotInstalled" => {
                assert_eq!(detect, Availability::NotInstalled, "{case}");
                continue;
            }
            "Available" => assert!(
                matches!(detect, Availability::Available(_)),
                "{case}: {detect:?}"
            ),
            other => panic!("{case}: unknown detect {other}"),
        }
        let scan = &result["scan"];
        let got = adapter.scan();
        if let Some(code) = scan.get("error") {
            assert_eq!(
                got.unwrap_err().code.as_str(),
                code.as_str().unwrap(),
                "{case}"
            );
            continue;
        }
        let snap = got.unwrap_or_else(|e| panic!("{case}: {e:?}"));
        let steam = steam.unwrap();
        let libs = libraries(&steam);

        let mut want: Vec<&Value> = scan["listings"].as_array().unwrap().iter().collect();
        want.sort_by_key(|l| l["appid"].as_str().unwrap().to_owned());
        let mut have = snap.listings.clone();
        have.sort_by(|a, b| a.external_id.cmp(&b.external_id));
        assert_eq!(have.len(), want.len(), "{case}: {have:#?}");
        for (h, w) in have.iter().zip(want) {
            let lib = &libs[w["library"].as_u64().unwrap() as usize];
            let path = lib
                .join("steamapps")
                .join("common")
                .join(w["installdir"].as_str().unwrap());
            assert_eq!(h.external_id, w["appid"].as_str().unwrap(), "{case}");
            assert_eq!(h.title, w["name"].as_str().unwrap(), "{case}");
            assert_eq!(path_key(&h.install_path), path_key(&path), "{case}");
            let state = match w["state"].as_str().unwrap() {
                "installed" => InstallState::Installed,
                _ => InstallState::Missing,
            };
            assert_eq!(h.state, state, "{case} {}", h.external_id);
            let lp = w["lastPlayed"].as_i64().map(unix_to_iso);
            assert_eq!(h.platform_last_played_at, lp, "{case} {}", h.external_id);
            let class = Classification::parse(w["classification"].as_str().unwrap()).unwrap();
            assert_eq!(h.classification, class, "{case} {}", h.external_id);
        }

        let mut unreadable = snap.unreadable_ids.clone();
        unreadable.sort();
        let mut skipped: Vec<String> = scan["skipped"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["appid"].as_str().unwrap().to_owned())
            .collect();
        skipped.sort();
        assert_eq!(unreadable, skipped, "{case}");

        let unavailable: Vec<String> = snap.unavailable_roots.iter().map(|p| path_key(p)).collect();
        let want_unavailable: Vec<String> = scan["unavailableLibraries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| path_key(&libs[i.as_u64().unwrap() as usize]))
            .collect();
        assert_eq!(unavailable, want_unavailable, "{case}");
        assert!(!snap.unattributed_errors, "{case}");
    }
    assert_eq!(cases, 11, "all S4 fixture cases must be covered");
}

#[test]
fn fixture_crlf_and_bom_bytes_survive_checkout() {
    // Guards the `.gitattributes` rule: the CRLF/BOM case must reach the test with its exact bytes.
    let p = common::fixtures_dir()
        .join("steam/field_variants/Program Files (x86)/Steam/steamapps/appmanifest_1033.acf");
    let bytes = std::fs::read(p).unwrap();
    assert!(bytes.starts_with(b"\xEF\xBB\xBF"));
    assert_eq!(bytes.iter().filter(|b| **b == b'\r').count(), 21);
}
