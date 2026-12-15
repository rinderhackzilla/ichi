//! Launch (ADR-0007, ADR-0011): platform launchers receive a validated URI. A stored manual executable
//! starts detached with its working directory and arguments. Tests replace `Launcher`.
use crate::adapters::battlenet;
use crate::adapters::ea;
use crate::adapters::epic;
use crate::adapters::gog;
use crate::adapters::steam::is_valid_install_path;
use crate::adapters::ubisoft;
use crate::adapters::win;
use crate::domain::{Classification, CoreErrorCode, InstallState, Platform};
use crate::store::repo::InstallationRow;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchSpec {
    Uri(String),
    Local {
        exe: std::path::PathBuf,
        args: String,
        working_dir: std::path::PathBuf,
    },
    /// GOG (S5 #21, ADR-0011): `GalaxyClient.exe /command=runGame /gameId=<id> /path=<install_path>`. `client` is
    /// `None` when Galaxy was not found; opening then reports `LAUNCHER_NOT_FOUND` like a missing URI handler.
    Galaxy {
        client: Option<std::path::PathBuf>,
        game_id: String,
        install_path: std::path::PathBuf,
    },
    /// Battle.net (ADR-0013 #41, ADR-0018): `Battle.net.exe --exec="launch <code>"`. `client` is `None` when the
    /// client was not found (`LAUNCHER_NOT_FOUND`).
    Battlenet {
        client: Option<std::path::PathBuf>,
        args: Vec<String>,
    },
}

impl LaunchSpec {
    pub fn open(&self, launcher: &dyn Launcher) -> Result<(), CoreErrorCode> {
        match self {
            Self::Uri(uri) => launcher.open(uri),
            Self::Local {
                exe,
                args,
                working_dir,
            } => launcher.open_local(exe, args, working_dir),
            Self::Galaxy {
                client,
                game_id,
                install_path,
            } => {
                let client = client.as_deref().ok_or(CoreErrorCode::LauncherNotFound)?;
                let args = [
                    "/command=runGame".to_owned(),
                    format!("/gameId={game_id}"),
                    format!("/path={}", install_path.display()),
                ];
                launcher.open_program(client, &args)
            }
            Self::Battlenet { client, args } => {
                let client = client.as_deref().ok_or(CoreErrorCode::LauncherNotFound)?;
                launcher.open_program(client, args)
            }
        }
    }
}

/// `steam://rungameid/<appid>`; the appid must be plain digits.
pub fn steam_spec(appid: &str) -> Option<LaunchSpec> {
    (!appid.is_empty() && appid.len() <= 10 && appid.bytes().all(|b| b.is_ascii_digit()))
        .then(|| LaunchSpec::Uri(format!("steam://rungameid/{appid}")))
}

/// Epic launch URI (ADR-0007, ADR-0013 #10). Parts are restricted to
/// `[A-Za-z0-9_-]`, so nothing can change the URI's structure.
pub fn epic_spec(namespace: &str, catalog_id: &str, app_name: &str) -> Option<LaunchSpec> {
    [namespace, catalog_id, app_name]
        .into_iter()
        .all(epic::valid_id)
        .then(|| LaunchSpec::Uri(format!(
            "com.epicgames.launcher://apps/{namespace}%3A{catalog_id}%3A{app_name}?action=launch&silent=true"
            )))
}

/// URI scheme whitelist (ADR-0011).
pub fn allowed_schemes() -> &'static [&'static str] {
    &[
        "steam://",
        "com.epicgames.launcher://",
        "uplay://launch/",
        "origin2://game/launch?",
    ]
}

pub fn scheme_allowed(uri: &str) -> bool {
    allowed_schemes().iter().any(|s| uri.starts_with(s))
}

/// Checks before any launcher call (ADR-0007): technical entries get no spec; a missing installation or a Steam
/// `install_path` that fails the re-check is not launchable (`NOT_FOUND`, PO decision D1; the DB stays unchanged);
/// a manual game whose EXE is gone gets `EXE_NOT_FOUND`.
pub fn prepare(row: &InstallationRow) -> Result<LaunchSpec, CoreErrorCode> {
    if row.state == InstallState::NotInstalled {
        return Err(CoreErrorCode::NotInstalled);
    }
    if !row.source_active {
        return Err(CoreErrorCode::SourceNotConfigured); // ADR-0016 K5
    }
    if row.classification == Classification::Technical {
        return Err(CoreErrorCode::LaunchNotSupported);
    }
    if row.state != InstallState::Installed {
        return Err(CoreErrorCode::NotFound);
    }
    let spec = match row.platform {
        Platform::Steam => {
            if !is_valid_install_path(&row.install_path) {
                tracing::warn!(game_id = %row.game_id, "install_path rejected");
                return Err(CoreErrorCode::NotFound);
            }
            steam_spec(&row.external_id).ok_or(CoreErrorCode::Internal)?
        }
        Platform::Gog => {
            if !gog::valid_install_path(&row.install_path) {
                tracing::warn!(game_id = %row.game_id, "install_path rejected");
                return Err(CoreErrorCode::NotFound);
            }
            let install_path = std::path::Path::new(row.install_path.trim_end_matches('\\'));
            if !install_path.is_dir() {
                return Err(CoreErrorCode::NotFound);
            }
            if !gog::valid_id(&row.external_id) {
                return Err(CoreErrorCode::Internal);
            }
            // Never the game's own exe (launcher rule 2026-12-10); only Galaxy with the fixed argument pattern.
            return Ok(LaunchSpec::Galaxy {
                client: gog::client_exe(row.source_root.as_deref().map(std::path::Path::new)),
                game_id: row.external_id.clone(),
                install_path: install_path.to_path_buf(),
            });
        }
        Platform::Epic => {
            if !epic::valid_install_path(&row.install_path) {
                tracing::warn!(game_id = %row.game_id, "install_path rejected");
                return Err(CoreErrorCode::NotFound);
            }
            if !std::path::Path::new(&row.install_path).is_dir() {
                return Err(CoreErrorCode::NotFound);
            }
            let (namespace, catalog, app) =
                epic::local_id(&row.external_id).ok_or(CoreErrorCode::Internal)?;
            epic_spec(namespace, catalog, app).ok_or(CoreErrorCode::Internal)?
        }
        Platform::Ubisoft | Platform::Ea | Platform::Battlenet => {
            if !win::valid_dir(&row.install_path) {
                tracing::warn!(game_id = %row.game_id, "install_path rejected");
                return Err(CoreErrorCode::NotFound);
            }
            if !std::path::Path::new(&row.install_path).is_dir() {
                return Err(CoreErrorCode::NotFound);
            }
            match row.platform {
                Platform::Ubisoft => LaunchSpec::Uri(
                    ubisoft::launch_uri(&row.external_id).ok_or(CoreErrorCode::Internal)?,
                ),
                Platform::Ea => LaunchSpec::Uri(
                    ea::launch_uri(&row.external_id).ok_or(CoreErrorCode::Internal)?,
                ),
                _ => {
                    // Never the game's own exe (launcher rule 2026-12-10); a product without a known code is not
                    // started by guessing one.
                    let args = battlenet::launch_args(&row.external_id)
                        .ok_or(CoreErrorCode::LaunchNotSupported)?;
                    return Ok(LaunchSpec::Battlenet {
                        client: battlenet::client_exe(
                            row.source_root.as_deref().map(std::path::Path::new),
                        ),
                        args,
                    });
                }
            }
        }
        Platform::Local => {
            use std::path::Path;
            crate::manual::folder(Path::new(&row.install_path))
                .map_err(|_| CoreErrorCode::NotFound)?;
            // ADR-0007: the folder exists but the stored EXE is gone or no longer a Windows program.
            let exe = crate::manual::executable(Path::new(
                row.launch_exe
                    .as_deref()
                    .ok_or(CoreErrorCode::ExeNotFound)?,
            ))
            .map_err(|_| CoreErrorCode::ExeNotFound)?;
            let args = row.launch_args.as_deref().unwrap_or_default();
            if !crate::manual::valid_args(args) {
                return Err(CoreErrorCode::InvalidInput);
            }
            let parent = exe.parent().ok_or(CoreErrorCode::NotFound)?;
            let working_dir =
                crate::manual::folder(row.working_dir.as_deref().map_or(parent, Path::new))
                    .map_err(|_| CoreErrorCode::NotFound)?;
            return Ok(LaunchSpec::Local {
                exe,
                args: args.to_owned(),
                working_dir,
            });
        }
    };
    if !matches!(&spec, LaunchSpec::Uri(uri) if scheme_allowed(uri)) {
        return Err(CoreErrorCode::Internal);
    }
    Ok(spec)
}

/// Where a game that is owned but not installed can be installed: always the platform's own app, on that game's page
/// or install dialog (launcher rule 2026-12-10: ICHI never installs itself). `EpicStore` still needs the product's
/// store slug, which only Epic's catalog knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallTarget {
    Open(LaunchSpec),
    EpicStore { namespace: String },
}

/// URIs that open a game's page or install dialog in its launcher. Kept apart from the launch whitelist on purpose.
pub fn install_schemes() -> &'static [&'static str] {
    &[
        "steam://nav/games/details/",
        "com.epicgames.launcher://apps/",
        "com.epicgames.launcher://store/p/",
        "goggalaxy://openGameView/",
    ]
}

pub fn install_scheme_allowed(uri: &str) -> bool {
    install_schemes().iter().any(|s| uri.starts_with(s))
}

/// The launcher page for an owned game (Steam, Epic and GOG libraries come from the accounts). Other platforms only
/// list installed games, so they have no such page in ICHI.
pub fn install_target(row: &InstallationRow) -> Result<InstallTarget, CoreErrorCode> {
    if row.classification == Classification::Technical {
        return Err(CoreErrorCode::LaunchNotSupported);
    }
    let uri = match row.platform {
        Platform::Steam => {
            steam_spec(&row.external_id).ok_or(CoreErrorCode::Internal)?;
            format!("steam://nav/games/details/{}", row.external_id)
        }
        Platform::Epic => match epic::local_id(&row.external_id) {
            // Known from an earlier installation: Epic's install dialog for exactly this item.
            Some((namespace, catalog, app)) => format!(
                "com.epicgames.launcher://apps/{namespace}%3A{catalog}%3A{app}?action=install"
            ),
            None if epic::valid_id(&row.external_id) => {
                return Ok(InstallTarget::EpicStore {
                    namespace: row.external_id.clone(),
                })
            }
            None => return Err(CoreErrorCode::Internal),
        },
        Platform::Gog => {
            if !gog::valid_id(&row.external_id) {
                return Err(CoreErrorCode::Internal);
            }
            format!("goggalaxy://openGameView/{}", row.external_id)
        }
        _ => return Err(CoreErrorCode::LaunchNotSupported),
    };
    debug_assert!(install_scheme_allowed(&uri));
    Ok(InstallTarget::Open(LaunchSpec::Uri(uri)))
}

/// Epic's store page in the launcher, from a slug that Epic's catalog returned.
pub fn epic_store_spec(slug: &str) -> Option<LaunchSpec> {
    (!slug.is_empty()
        && slug.len() <= 128
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
    .then(|| LaunchSpec::Uri(format!("com.epicgames.launcher://store/p/{slug}")))
}

/// Dispatches launcher URIs and detached manual executables.
pub trait Launcher: Send + Sync {
    fn open(&self, uri: &str) -> Result<(), CoreErrorCode>;
    fn open_local(
        &self,
        _exe: &std::path::Path,
        _args: &str,
        _working_dir: &std::path::Path,
    ) -> Result<(), CoreErrorCode> {
        Err(CoreErrorCode::LaunchNotSupported)
    }
    /// A platform launcher executable with a fixed argument pattern (ADR-0011), started detached.
    fn open_program(&self, _exe: &std::path::Path, _args: &[String]) -> Result<(), CoreErrorCode> {
        Err(CoreErrorCode::LaunchNotSupported)
    }
}

/// The real launcher: checks that a handler for the scheme is registered and its exe exists, then `ShellExecuteW`.
/// No process handle is returned or kept (ADR-0001).
pub struct ShellLauncher;

#[cfg(windows)]
impl Launcher for ShellLauncher {
    fn open_program(&self, exe: &std::path::Path, args: &[String]) -> Result<(), CoreErrorCode> {
        use std::os::windows::process::CommandExt;
        use windows_sys::Win32::System::Threading::{
            CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, DETACHED_PROCESS,
        };
        if !exe.is_file() {
            return Err(CoreErrorCode::LauncherNotFound);
        }
        // Arguments are quoted by std (no shell); the handle is dropped at once (ADR-0001).
        std::process::Command::new(exe)
            .args(args)
            .current_dir(exe.parent().ok_or(CoreErrorCode::LauncherNotFound)?)
            .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_BREAKAWAY_FROM_JOB)
            .spawn()
            .map(drop)
            .map_err(|_| CoreErrorCode::UriHandlerFailed)
    }

    fn open_local(
        &self,
        exe: &std::path::Path,
        args: &str,
        working_dir: &std::path::Path,
    ) -> Result<(), CoreErrorCode> {
        use std::os::windows::process::CommandExt;
        use windows_sys::Win32::System::Threading::{
            CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, DETACHED_PROCESS,
        };
        std::process::Command::new(exe)
            // The input is a Windows command tail passed to this EXE. No shell is involved.
            .raw_arg(args)
            .current_dir(working_dir)
            .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_BREAKAWAY_FROM_JOB)
            .spawn()
            .map(drop)
            .map_err(|_| CoreErrorCode::SpawnFailed)
    }

    fn open(&self, uri: &str) -> Result<(), CoreErrorCode> {
        use windows_sys::Win32::UI::Shell::{
            AssocQueryStringW, ShellExecuteW, ASSOCF_INIT_IGNOREUNKNOWN, ASSOCF_IS_PROTOCOL,
            ASSOCSTR_EXECUTABLE,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let scheme = uri
            .split_once(':')
            .map(|(s, _)| s)
            .ok_or(CoreErrorCode::Internal)?;
        let scheme = wide(scheme);
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        // SAFETY: valid NUL-terminated input, output buffer with its length in characters.
        let hr = unsafe {
            AssocQueryStringW(
                ASSOCF_IS_PROTOCOL | ASSOCF_INIT_IGNOREUNKNOWN,
                ASSOCSTR_EXECUTABLE,
                scheme.as_ptr(),
                std::ptr::null(),
                buf.as_mut_ptr(),
                &mut len,
            )
        };
        let exe = String::from_utf16_lossy(&buf[..(len as usize).saturating_sub(1)]);
        if hr < 0 || !std::path::Path::new(&exe).is_file() {
            return Err(CoreErrorCode::LauncherNotFound);
        }
        let (verb, file) = (wide("open"), wide(uri));
        // SAFETY: valid NUL-terminated strings; null for the optional ones.
        let r = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                file.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        // ShellExecuteW: a value above 32 means success.
        if r as usize > 32 {
            Ok(())
        } else {
            Err(CoreErrorCode::UriHandlerFailed)
        }
    }
}

#[cfg(not(windows))]
impl Launcher for ShellLauncher {
    fn open(&self, _uri: &str) -> Result<(), CoreErrorCode> {
        Err(CoreErrorCode::LauncherNotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(platform: Platform, path: &str) -> InstallationRow {
        InstallationRow {
            game_id: "g".into(),
            installation_id: "i".into(),
            platform,
            external_id: "440".into(),
            install_path: path.into(),
            launch_exe: None,
            launch_args: None,
            working_dir: None,
            state: InstallState::Installed,
            classification: Classification::Game,
            source_active: true,
            source_root: None,
        }
    }

    #[test]
    fn install_target_opens_the_launcher_page_of_owned_games() {
        let owned = |platform, id: &str| InstallationRow {
            external_id: id.into(),
            state: InstallState::NotInstalled,
            install_path: String::new(),
            ..row(platform, "")
        };
        let uri = |target| match target {
            Ok(InstallTarget::Open(LaunchSpec::Uri(uri))) => uri,
            other => panic!("{other:?}"),
        };
        assert_eq!(
            uri(install_target(&owned(Platform::Steam, "440"))),
            "steam://nav/games/details/440"
        );
        assert_eq!(
            uri(install_target(&owned(Platform::Epic, "ns:cat:app"))),
            "com.epicgames.launcher://apps/ns%3Acat%3Aapp?action=install"
        );
        assert_eq!(
            install_target(&owned(Platform::Epic, "ns")),
            Ok(InstallTarget::EpicStore {
                namespace: "ns".into()
            })
        );
        assert_eq!(
            uri(install_target(&owned(Platform::Gog, "1207658924"))),
            "goggalaxy://openGameView/1207658924"
        );
        for (platform, id) in [
            (Platform::Steam, "44a"),
            (Platform::Epic, "a?b"),
            (Platform::Gog, "12/3"),
        ] {
            assert_eq!(
                install_target(&owned(platform, id)),
                Err(CoreErrorCode::Internal),
                "{id}"
            );
        }
        assert_eq!(
            install_target(&owned(Platform::Ubisoft, "123")),
            Err(CoreErrorCode::LaunchNotSupported)
        );
        assert_eq!(
            epic_store_spec("fall-guys"),
            Some(LaunchSpec::Uri(
                "com.epicgames.launcher://store/p/fall-guys".into()
            ))
        );
        for bad in ["", "Fall", "a/b", "a?b", "a b"] {
            assert_eq!(epic_store_spec(bad), None, "{bad}");
        }
        assert!(!install_scheme_allowed("steam://rungameid/440"));
        assert!(!scheme_allowed("goggalaxy://openGameView/1"));
    }

    #[test]
    fn steam_uri_only_from_digits() {
        assert_eq!(
            steam_spec("440"),
            Some(LaunchSpec::Uri("steam://rungameid/440".into()))
        );
        for bad in ["", "44a", "1/2", "1 2", "12345678901", "440?x"] {
            assert_eq!(steam_spec(bad), None, "{bad}");
        }
    }

    #[test]
    fn whitelist_contains_steam_and_epic() {
        assert!(scheme_allowed("steam://rungameid/440"));
        assert!(scheme_allowed(
            "com.epicgames.launcher://apps/a%3Ab%3Ac?action=launch"
        ));
        for bad in [
            "http://x",
            "file:///C:/x.exe",
            "C:\\x.exe",
            "STEAM://rungameid/1",
            " steam://rungameid/1",
            "steamx://1",
        ] {
            assert!(!scheme_allowed(bad), "{bad}");
        }
    }

    #[test]
    fn epic_uri_uses_validated_manifest_fields() {
        let LaunchSpec::Uri(s) = epic_spec("ns", "cat-1", "App_2").unwrap() else {
            unreachable!()
        };
        assert_eq!(
            s,
            "com.epicgames.launcher://apps/ns%3Acat-1%3AApp_2?action=launch&silent=true"
        );
        assert!(scheme_allowed(&s));
        for (a, b, c) in [
            ("", "b", "c"),
            ("a:b", "b", "c"),
            ("a", "b?x=1", "c"),
            ("a", "b", "c&d"),
        ] {
            assert_eq!(epic_spec(a, b, c), None);
        }
    }

    #[test]
    fn prepare_checks_before_any_launcher_call() {
        let ok = row(Platform::Steam, r"D:\Lib\steamapps\common\Game");
        assert_eq!(
            prepare(&ok).unwrap(),
            LaunchSpec::Uri("steam://rungameid/440".into())
        );
        let technical = InstallationRow {
            classification: Classification::Technical,
            ..ok.clone()
        };
        assert_eq!(prepare(&technical), Err(CoreErrorCode::LaunchNotSupported));
        let missing = InstallationRow {
            state: InstallState::Missing,
            ..ok.clone()
        };
        assert_eq!(prepare(&missing), Err(CoreErrorCode::NotFound));
        let inactive = InstallationRow {
            source_active: false,
            ..ok.clone()
        };
        assert_eq!(prepare(&inactive), Err(CoreErrorCode::SourceNotConfigured));
        assert_eq!(
            prepare(&row(Platform::Epic, r"relative\Epic\Game")),
            Err(CoreErrorCode::NotFound)
        );
    }

    /// QA A10b: invalid stored paths are never launchable (`NOT_FOUND`, D1).
    #[test]
    fn invalid_install_paths_are_not_launchable() {
        for p in [
            "",
            r"steamapps\common\Game",
            r"C:\",
            r"D:\Lib\steamapps\common\..",
            r"D:\Lib\steamapps\common\.",
            r"D:\Lib\..\steamapps\common\Game",
            r"D:\Games\Game",
            r"D:\Lib\steamapps\common",
            r"D:\Lib\steamapps\common\Game\Sub",
            r"D:\Lib\steamapps\common\",
            r"D:\Lib\steamapps\common\CON",
            r"D:\Lib\steamapps\common\a:b",
        ] {
            assert_eq!(
                prepare(&row(Platform::Steam, p)),
                Err(CoreErrorCode::NotFound),
                "{p}"
            );
        }
        for p in [
            r"C:\steamapps\common\Game",
            "D:/Lib/SteamApps/Common/Game",
            r"\\server\share\Lib\steamapps\common\Game",
        ] {
            assert!(prepare(&row(Platform::Steam, p)).is_ok(), "{p}");
        }
    }

    /// ADR-0018: Ubisoft, EA and Battle.net only through their launchers, after the same install-path re-check.
    #[test]
    fn new_launchers_check_paths_and_ids() {
        assert!(scheme_allowed("uplay://launch/635/0"));
        assert!(scheme_allowed("origin2://game/launch?offerIds=1035052"));
        assert!(!scheme_allowed("uplay://install/635"));
        assert!(!scheme_allowed("origin2://store/x"));
        for platform in [Platform::Ubisoft, Platform::Ea, Platform::Battlenet] {
            for p in ["", r"relative\Game", r"C:", r"C:\Games\..", r"C:\Games\CON"] {
                assert_eq!(
                    prepare(&row(platform, p)),
                    Err(CoreErrorCode::NotFound),
                    "{p}"
                );
            }
        }
    }

    #[cfg(windows)]
    #[test]
    fn new_launchers_build_their_specs() {
        let dir = std::env::temp_dir().join(format!("ichi-launch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.to_string_lossy().into_owned();
        let with = |platform, id: &str| InstallationRow {
            external_id: id.into(),
            ..row(platform, &path)
        };
        assert_eq!(
            prepare(&with(Platform::Ubisoft, "635")),
            Ok(LaunchSpec::Uri("uplay://launch/635/0".into()))
        );
        assert_eq!(
            prepare(&with(Platform::Ea, "Origin.OFR.50.0002694")),
            Ok(LaunchSpec::Uri(
                "origin2://game/launch?offerIds=Origin.OFR.50.0002694".into()
            ))
        );
        assert_eq!(
            prepare(&with(Platform::Ubisoft, "6/3")),
            Err(CoreErrorCode::Internal)
        );
        assert!(matches!(
            prepare(&with(Platform::Battlenet, "wow")),
            Ok(LaunchSpec::Battlenet { args, .. }) if args == ["--exec=launch WoW"]
        ));
        assert_eq!(
            prepare(&with(Platform::Battlenet, "unknown_game")),
            Err(CoreErrorCode::LaunchNotSupported)
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Real launcher, but with a scheme nobody registers: it stops at the association check and starts nothing.
    #[cfg(windows)]
    #[test]
    fn shell_launcher_without_handler_is_launcher_not_found() {
        assert_eq!(
            ShellLauncher.open("ichi-test-unregistered-scheme://x"),
            Err(CoreErrorCode::LauncherNotFound)
        );
    }
}
