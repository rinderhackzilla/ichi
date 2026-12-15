//! Test helpers: materialize S4 fixtures like `check_fixtures.py::materialize` (copy, replace `{{FIXTURE_ROOT}}`
//! in `.vdf` files with the VDF-escaped case path).
#![allow(dead_code)]
use std::path::{Path, PathBuf};

pub fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
}

pub fn materialize(case: &str, tmp: &Path) -> PathBuf {
    let dst = tmp.join(case);
    copy_dir(&fixtures_dir().join("steam").join(case), &dst);
    let token = dst
        .to_string_lossy()
        .replace('/', "\\")
        .replace('\\', "\\\\");
    replace_token(&dst, &token);
    let steam = steam_root(&dst);
    if steam.join("steamapps").is_dir() {
        std::fs::write(steam.join("steam.exe"), []).unwrap();
    }
    dst
}

pub fn steam_root(case_dir: &Path) -> PathBuf {
    case_dir.join("Program Files (x86)").join("Steam")
}

fn copy_dir(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for e in std::fs::read_dir(src).unwrap().flatten() {
        let to = dst.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &to);
        } else {
            std::fs::copy(e.path(), to).unwrap();
        }
    }
}

fn replace_token(dir: &Path, token: &str) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            replace_token(&p, token);
        } else if p.extension().is_some_and(|x| x == "vdf") {
            let data = std::fs::read(&p).unwrap();
            let text = String::from_utf8(data)
                .unwrap()
                .replace("{{FIXTURE_ROOT}}", token);
            std::fs::write(&p, text).unwrap();
        }
    }
}

pub fn write(path: &Path, content: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

pub fn manifest(appid: &str, name: &str, installdir: &str) -> String {
    format!(
        "\"AppState\"\n{{\n\t\"appid\"\t\t\"{appid}\"\n\t\"name\"\t\t\"{name}\"\n\t\"StateFlags\"\t\t\"4\"\n\t\"installdir\"\t\t\"{installdir}\"\n\t\"LastPlayed\"\t\t\"0\"\n}}\n"
    )
}
