//! Shared, read-only Windows helpers for the launcher adapters of ADR-0018 (Ubisoft, EA app, Battle.net).
//! Everything that interprets data is a pure function, so the rules are tested on every OS; only the
//! registry readers are `cfg(windows)` and return nothing elsewhere.
use super::steam::is_single_folder_name;
use std::collections::BTreeMap;

/// One registry key with the string values that were asked for. Values that are missing or not strings are absent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegKeyValues {
    pub key: String,
    pub values: BTreeMap<String, String>,
}

impl RegKeyValues {
    pub fn new(key: &str, values: &[(&str, &str)]) -> Self {
        RegKeyValues {
            key: key.to_owned(),
            values: values
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
        }
    }

    /// A trimmed, non-empty value. Registry value names are case-insensitive on Windows.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.values
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.trim())
            .filter(|v| !v.is_empty())
    }
}

/// A Windows directory as launchers write it: forward slashes become backslashes, quotes and trailing
/// separators go. `None` when it is not a plain absolute drive path (ADR-0007 re-check).
pub fn normalize_dir(raw: &str) -> Option<String> {
    let path = raw.trim().trim_matches('"').replace('/', "\\");
    let path = path.trim_end_matches('\\').to_owned();
    valid_dir(&path).then_some(path)
}

/// Install path re-check (ADR-0007) for the ADR-0018 launchers: `X:\` plus at least one plain folder name, never
/// `..`, device names or reserved characters. Purely syntactic, so it behaves the same on every OS.
pub fn valid_dir(path: &str) -> bool {
    let path = path.trim_end_matches('\\');
    let mut parts = path.split('\\');
    let Some(drive) = parts.next() else {
        return false;
    };
    matches!(drive.as_bytes(), [letter, b':'] if letter.is_ascii_alphabetic())
        && parts.clone().count() >= 1
        && parts.all(|p| is_single_folder_name(p) && p != "." && p != "..")
}

/// The last folder name of a valid directory, used as a fallback title.
pub fn folder_name(dir: &str) -> Option<&str> {
    dir.trim_end_matches('\\')
        .rsplit('\\')
        .next()
        .filter(|s| !s.is_empty())
}

/// `true` when `path` (a valid directory) lies under `root` (case-insensitive, Windows rules).
pub fn dir_is_under(path: &str, root: &str) -> bool {
    let path = path.trim_end_matches('\\').to_ascii_lowercase();
    let root = root.trim_end_matches('\\').to_ascii_lowercase();
    path.len() > root.len() && path.starts_with(&root) && path.as_bytes()[root.len()] == b'\\'
}

/// All `...\CurrentVersion\Uninstall\<key>` entries of the machine (64-bit and 32-bit view) and the current user,
/// with only the listed string values. Read-only; a key that cannot be opened is skipped.
#[cfg(windows)]
pub fn uninstall_entries(fields: &[&str]) -> Vec<RegKeyValues> {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    const ROOTS: [&str; 2] = [
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    ];
    let mut out = Vec::new();
    for hive in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
        for root in ROOTS {
            out.extend(subkeys_of(winreg::RegKey::predef(hive), root, fields));
        }
    }
    out
}

#[cfg(not(windows))]
pub fn uninstall_entries(_fields: &[&str]) -> Vec<RegKeyValues> {
    Vec::new()
}

/// The subkeys of `HKLM\<path>` with the listed string values.
#[cfg(windows)]
pub fn machine_subkeys(path: &str, fields: &[&str]) -> Vec<RegKeyValues> {
    subkeys_of(
        winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE),
        path,
        fields,
    )
}

#[cfg(not(windows))]
pub fn machine_subkeys(_path: &str, _fields: &[&str]) -> Vec<RegKeyValues> {
    Vec::new()
}

#[cfg(windows)]
fn subkeys_of(hive: winreg::RegKey, path: &str, fields: &[&str]) -> Vec<RegKeyValues> {
    let Ok(parent) = hive.open_subkey(path) else {
        return Vec::new();
    };
    parent
        .enum_keys()
        .filter_map(Result::ok)
        .filter_map(|key| {
            let sub = parent.open_subkey(&key).ok()?;
            Some(RegKeyValues {
                values: fields
                    .iter()
                    .filter_map(|&f| {
                        sub.get_value::<String, _>(f)
                            .ok()
                            .map(|v| (f.to_owned(), v))
                    })
                    .collect(),
                key,
            })
        })
        .collect()
}

/// One string value of `HKLM\<path>`.
#[cfg(windows)]
pub fn machine_value(path: &str, name: &str) -> Option<String> {
    winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE)
        .open_subkey(path)
        .ok()?
        .get_value::<String, _>(name)
        .ok()
}

#[cfg(not(windows))]
pub fn machine_value(_path: &str, _name: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directories_are_normalized_and_checked() {
        assert_eq!(
            normalize_dir("C:/Program Files (x86)/Ubisoft/games/Far Cry 5/").as_deref(),
            Some(r"C:\Program Files (x86)\Ubisoft\games\Far Cry 5")
        );
        assert_eq!(
            normalize_dir(r#""D:\Games\EA\Battlefield 2042\""#).as_deref(),
            Some(r"D:\Games\EA\Battlefield 2042")
        );
        for bad in [
            r"C:\",
            r"C:\..\Windows",
            r"\\server\share\game",
            r"games\x",
            r"C:\a\CON",
            r"C:\a?b",
            "",
        ] {
            assert_eq!(normalize_dir(bad), None, "{bad}");
        }
    }

    #[test]
    fn folder_name_and_nesting() {
        assert_eq!(folder_name(r"C:\Games\Anno 1800"), Some("Anno 1800"));
        assert!(dir_is_under(r"C:\Games\Anno\bin", r"c:\games\anno"));
        assert!(!dir_is_under(r"C:\Games\Anno2", r"C:\Games\Anno"));
        assert!(!dir_is_under(r"C:\Games\Anno", r"C:\Games\Anno"));
    }

    #[test]
    fn values_are_case_insensitive_and_trimmed() {
        let k = RegKeyValues::new("x", &[("DisplayName", "  Anno  "), ("Empty", " ")]);
        assert_eq!(k.get("displayname"), Some("Anno"));
        assert_eq!(k.get("Empty"), None);
    }
}
