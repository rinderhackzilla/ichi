//! Domain types (ADR-0004). No serde for the UI here; IPC DTOs live in `ichi-app` (ADR-0003).
use std::path::{Path, PathBuf};

/// Platforms with a local adapter in this build. Since migration 0008 (K13) the database accepts all seven of
/// ADR-0013 (`gog`, `ubisoft`, `battlenet`, `ea` too); a variant is added together with its adapter, after its spike,
/// and the exhaustive matches show every place it must reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Platform {
    Steam,
    Epic,
    /// GOG Galaxy (S5): registry adapter, launched only through `GalaxyClient.exe`.
    Gog,
    /// Ubisoft Connect (ADR-0013 #30/#31, ADR-0018): registry adapter, launched only through `uplay://`.
    Ubisoft,
    /// EA app (ADR-0013 #50/#51, ADR-0018): Uninstall registry + `installerdata.xml`, launched only through `origin2://`.
    Ea,
    /// Battle.net (ADR-0013 #40/#41, ADR-0018): Uninstall registry, launched only through `Battle.net.exe --exec`.
    Battlenet,
    Local,
}

impl Platform {
    pub fn as_str(self) -> &'static str {
        match self {
            Platform::Steam => "steam",
            Platform::Epic => "epic",
            Platform::Gog => "gog",
            Platform::Ubisoft => "ubisoft",
            Platform::Ea => "ea",
            Platform::Battlenet => "battlenet",
            Platform::Local => "local",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "steam" => Some(Platform::Steam),
            "epic" => Some(Platform::Epic),
            "gog" => Some(Platform::Gog),
            "ubisoft" => Some(Platform::Ubisoft),
            "ea" => Some(Platform::Ea),
            "battlenet" => Some(Platform::Battlenet),
            "local" => Some(Platform::Local),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Classification {
    Game,
    Technical,
}

impl Classification {
    pub fn as_str(self) -> &'static str {
        match self {
            Classification::Game => "game",
            Classification::Technical => "technical",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "game" => Some(Classification::Game),
            "technical" => Some(Classification::Technical),
            _ => None,
        }
    }
}

/// The one place that computes the effective classification (ADR-0004): manual before automatic.
pub fn effective_classification(
    auto: Classification,
    manual: Option<Classification>,
) -> Classification {
    manual.unwrap_or(auto)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallState {
    Installed,
    NotInstalled,
    Missing,
    Removed,
}

impl InstallState {
    pub fn as_str(self) -> &'static str {
        match self {
            InstallState::Installed => "installed",
            InstallState::NotInstalled => "not_installed",
            InstallState::Missing => "missing",
            InstallState::Removed => "removed",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "installed" => Some(InstallState::Installed),
            "not_installed" => Some(InstallState::NotInstalled),
            "missing" => Some(InstallState::Missing),
            "removed" => Some(InstallState::Removed),
            _ => None,
        }
    }
}

/// Game status (ADR-0007), derived by `library::status`. `NotInstalled` occurs with account data (ADR-0015 P1,
/// ADR-0016 K7); `library::status` does not derive it yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameStatus {
    Ready,
    NotInstalled,
    Launching,
    Running,
    Error,
    Unavailable,
    Missing,
}

/// Core error codes. `ichi-app` maps them 1:1 onto the IPC `ErrorCode` (ADR-0003).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoreErrorCode {
    AdapterUnavailable,
    ScanTimeout,
    LibraryfoldersMissing,
    LibraryfoldersInvalid,
    Internal,
    InvalidInput,
    NotFound,
    LaunchTimeout,
    LauncherNotFound,
    UriHandlerFailed,
    ExeNotFound,
    SpawnFailed,
    LaunchNotSupported,
    FocusWindowFailed,
    GameBusy,
    /// ADR-0016: the folder is not a launcher folder of this platform; nothing was stored.
    SourcePathInvalid,
    /// ADR-0016: the platform is not added or its local detection is off.
    SourceNotConfigured,
    NotInstalled,
    AuthRequired,
    AuthExpired,
    AccountRateLimited,
    AccountUnreachable,
    AccountFormatChanged,
    IntegrationDisabled,
    AccountProfilePrivate,
    AuthCancelled,
    AuthTimeout,
}

impl CoreErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            CoreErrorCode::AdapterUnavailable => "ADAPTER_UNAVAILABLE",
            CoreErrorCode::ScanTimeout => "SCAN_TIMEOUT",
            CoreErrorCode::LibraryfoldersMissing => "LIBRARYFOLDERS_MISSING",
            CoreErrorCode::LibraryfoldersInvalid => "LIBRARYFOLDERS_INVALID",
            CoreErrorCode::Internal => "INTERNAL",
            CoreErrorCode::InvalidInput => "INVALID_INPUT",
            CoreErrorCode::NotFound => "NOT_FOUND",
            CoreErrorCode::LaunchTimeout => "LAUNCH_TIMEOUT",
            CoreErrorCode::LauncherNotFound => "LAUNCHER_NOT_FOUND",
            CoreErrorCode::UriHandlerFailed => "URI_HANDLER_FAILED",
            CoreErrorCode::ExeNotFound => "EXE_NOT_FOUND",
            CoreErrorCode::SpawnFailed => "SPAWN_FAILED",
            CoreErrorCode::LaunchNotSupported => "LAUNCH_NOT_SUPPORTED",
            CoreErrorCode::FocusWindowFailed => "FOCUS_WINDOW_FAILED",
            CoreErrorCode::GameBusy => "GAME_BUSY",
            CoreErrorCode::SourcePathInvalid => "SOURCE_PATH_INVALID",
            CoreErrorCode::SourceNotConfigured => "SOURCE_NOT_CONFIGURED",
            CoreErrorCode::NotInstalled => "NOT_INSTALLED",
            CoreErrorCode::AuthRequired => "AUTH_REQUIRED",
            CoreErrorCode::AuthExpired => "AUTH_EXPIRED",
            CoreErrorCode::AccountRateLimited => "ACCOUNT_RATE_LIMITED",
            CoreErrorCode::AccountUnreachable => "ACCOUNT_UNREACHABLE",
            CoreErrorCode::AccountFormatChanged => "ACCOUNT_FORMAT_CHANGED",
            CoreErrorCode::IntegrationDisabled => "INTEGRATION_DISABLED",
            CoreErrorCode::AccountProfilePrivate => "ACCOUNT_PROFILE_PRIVATE",
            CoreErrorCode::AuthCancelled => "AUTH_CANCELLED",
            CoreErrorCode::AuthTimeout => "AUTH_TIMEOUT",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        [
            CoreErrorCode::AdapterUnavailable,
            CoreErrorCode::ScanTimeout,
            CoreErrorCode::LibraryfoldersMissing,
            CoreErrorCode::LibraryfoldersInvalid,
            CoreErrorCode::Internal,
            CoreErrorCode::InvalidInput,
            CoreErrorCode::NotFound,
            CoreErrorCode::LaunchTimeout,
            CoreErrorCode::LauncherNotFound,
            CoreErrorCode::UriHandlerFailed,
            CoreErrorCode::ExeNotFound,
            CoreErrorCode::SpawnFailed,
            CoreErrorCode::LaunchNotSupported,
            CoreErrorCode::FocusWindowFailed,
            CoreErrorCode::GameBusy,
            CoreErrorCode::SourcePathInvalid,
            CoreErrorCode::SourceNotConfigured,
            CoreErrorCode::NotInstalled,
            CoreErrorCode::AuthRequired,
            CoreErrorCode::AuthExpired,
            CoreErrorCode::AccountRateLimited,
            CoreErrorCode::AccountUnreachable,
            CoreErrorCode::AccountFormatChanged,
            CoreErrorCode::IntegrationDisabled,
            CoreErrorCode::AccountProfilePrivate,
            CoreErrorCode::AuthCancelled,
            CoreErrorCode::AuthTimeout,
        ]
        .into_iter()
        .find(|c| c.as_str() == s)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Availability {
    Available(PathBuf),
    NotInstalled,
    Error(CoreErrorCode),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdapterError {
    pub code: CoreErrorCode,
}

/// One listing as the adapter sees it (ADR-0006).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanListing {
    pub external_id: String,
    pub title: String,
    pub install_path: PathBuf,
    /// `Installed` or `Missing` (install folder absent); never `Removed`.
    pub state: InstallState,
    /// Automatic classification only; the adapter never knows the manual override.
    pub classification: Classification,
    /// ISO-8601 UTC or `None` (ADR-0004 mapping).
    pub platform_last_played_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScanSnapshot {
    pub listings: Vec<ScanListing>,
    pub unavailable_roots: Vec<PathBuf>,
    pub unreadable_ids: Vec<String>,
    pub unattributed_errors: bool,
    pub local_playtime: Vec<crate::accounts::Playtime>,
    /// Validated platform-provided executables, keyed by listing ID from the source.
    pub launch_executables: std::collections::BTreeMap<String, PathBuf>,
    /// Listings without a display title in their source. Keep a known title when reconciling.
    pub fallback_titles: std::collections::BTreeSet<String>,
}

/// Read-only, offline platform adapter (ADR-0006). The launch spec is built in `launch` from adapter data.
pub trait PlatformAdapter: Send + Sync {
    fn platform(&self) -> Platform;
    fn detect(&self) -> Availability;
    fn scan(&self) -> Result<ScanSnapshot, AdapterError>;
}

/// Normalized path key for comparisons: `/` → `\`, no trailing separator, case-insensitive (ADR-0004).
pub fn path_key(p: &Path) -> String {
    let s = p.to_string_lossy().replace('/', "\\");
    let key = s.trim_end_matches('\\').to_lowercase();
    if let Some(unc) = key.strip_prefix(r"\\?\unc\") {
        format!(r"\\{unc}")
    } else {
        key.strip_prefix(r"\\?\").unwrap_or(&key).to_owned()
    }
}

/// `true` if `path` equals `root` or lies below it (normalized).
pub fn path_is_under(path: &Path, root: &Path) -> bool {
    let (p, r) = (path_key(path), path_key(root));
    p == r || p.starts_with(&(r + "\\"))
}

/// `sort_title` (ADR-0004): lowercase, without leading article, special characters and ™®©.
pub fn sort_title(title: &str) -> String {
    let cleaned: String = title
        .chars()
        .filter(|c| !matches!(c, '™' | '®' | '©'))
        .map(|c| {
            if c.is_alphanumeric() || c.is_whitespace() {
                c
            } else {
                ' '
            }
        })
        .collect::<String>()
        .to_lowercase();
    let words: Vec<&str> = cleaned.split_whitespace().collect();
    // shortcut: German and English articles only, extend when other languages show up.
    let skip = usize::from(
        words.len() > 1 && matches!(words[0], "the" | "a" | "an" | "der" | "die" | "das"),
    );
    words[skip..].join(" ")
}

/// Unix seconds → ISO-8601 UTC (`YYYY-MM-DDTHH:MM:SSZ`).
pub fn unix_to_iso(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    // Civil-from-days (Howard Hinnant), proleptic Gregorian.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn now_iso() -> String {
    unix_to_iso(now_unix())
}

/// ADR-0004: missing, 0, non-numeric or more than 24 h in the future → `None`.
pub fn map_last_played(raw: Option<&str>, now: i64) -> Option<String> {
    let secs: i64 = raw?.trim().parse().ok()?;
    (secs > 0 && secs <= now + 86_400).then(|| unix_to_iso(secs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_conversion() {
        assert_eq!(unix_to_iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(unix_to_iso(1_764_000_000), "2025-11-24T16:00:00Z");
        assert_eq!(unix_to_iso(951_782_400), "2000-02-29T00:00:00Z");
    }

    #[test]
    fn last_played_mapping() {
        let now = 1_800_000_000;
        assert_eq!(map_last_played(None, now), None);
        assert_eq!(map_last_played(Some("0"), now), None);
        assert_eq!(map_last_played(Some("abc"), now), None);
        assert_eq!(map_last_played(Some("1900000000"), now), None);
        assert_eq!(
            map_last_played(Some("1764000000"), now).as_deref(),
            Some("2025-11-24T16:00:00Z")
        );
    }

    #[test]
    fn sort_titles() {
        assert_eq!(sort_title("The Witness™"), "witness");
        assert_eq!(
            sort_title("Example™ Game: Edition® — Remastered"),
            "example game edition remastered"
        );
        assert_eq!(sort_title("Die"), "die");
        assert_eq!(sort_title("Café Déjà Vu 日本語"), "café déjà vu 日本語");
    }

    #[test]
    fn paths() {
        assert!(path_is_under(
            Path::new("D:/Lib/steamapps/common/X"),
            Path::new("d:\\lib\\")
        ));
        assert!(!path_is_under(
            Path::new("D:\\Library2\\x"),
            Path::new("D:\\Lib")
        ));
    }

    #[test]
    fn effective() {
        use Classification::*;
        assert_eq!(effective_classification(Technical, Some(Game)), Game);
        assert_eq!(effective_classification(Technical, None), Technical);
    }
}
