//! IPC contract (ADR-0003). DTOs are mapped from core types; no 64-bit integers, `Option<T>` → `T | null`,
//! commands/events snake_case, fields camelCase. Generated into `frontend/src/shared/ipc/generated/`.
use ichi_core::domain::{CoreErrorCode, GameStatus, InstallState, Platform};
use ichi_core::sessions::Origin;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::HashMap;
use tauri_specta::Event;

mod accounts;
mod sources;
pub use accounts::*;
pub use sources::*;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum PlatformDto {
    Steam,
    Epic,
    Gog,
    Ubisoft,
    Ea,
    Battlenet,
    Local,
}

impl From<Platform> for PlatformDto {
    fn from(p: Platform) -> Self {
        match p {
            Platform::Steam => PlatformDto::Steam,
            Platform::Epic => PlatformDto::Epic,
            Platform::Gog => PlatformDto::Gog,
            Platform::Ubisoft => PlatformDto::Ubisoft,
            Platform::Ea => PlatformDto::Ea,
            Platform::Battlenet => PlatformDto::Battlenet,
            Platform::Local => PlatformDto::Local,
        }
    }
}

/// `removed` never reaches the UI (`library_list` omits it).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum InstallStateDto {
    Installed,
    Missing,
    #[serde(rename = "notInstalled")]
    NotInstalled,
}

impl InstallStateDto {
    pub fn from_core(s: InstallState) -> Option<Self> {
        match s {
            InstallState::Installed => Some(InstallStateDto::Installed),
            InstallState::Missing => Some(InstallStateDto::Missing),
            InstallState::NotInstalled => Some(InstallStateDto::NotInstalled),
            InstallState::Removed => None,
        }
    }
}

/// One library entry. `isTechnical` is the effective classification (ADR-0004); visibility is decided by the
/// UI selector in `frontend/src/shared/library/`, never here.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Type)]
#[serde(rename_all = "camelCase")]
pub struct GameDto {
    pub game_id: String,
    pub display_title: String,
    pub sort_title: String,
    pub platform: PlatformDto,
    pub install_state: InstallStateDto,
    pub is_technical: bool,
    pub hidden: bool,
    /// ISO-8601 UTC: when ICHI first stored the game; `library_list` is ordered by it, newest first.
    pub added_at: String,
    /// ISO-8601 UTC: the later of `platform_last_played_at` and the latest session start (ADR-0004).
    pub last_played_at: Option<String>,
    /// Same values as `game_status_changed` (ADR-0007).
    pub status: GameStatusDto,
    pub running_since: Option<String>,
    pub origin: Option<SessionOriginDto>,
    pub error_code: Option<ErrorCode>,
    pub error_params: Option<ErrorParamsDto>,
    /// One displayed value, from the platform if available or from ICHI sessions (ADR-0004).
    pub playtime_minutes: Option<u32>,
    pub playtime_source: Option<PlaytimeSourceDto>,
    pub playtime_platform: Option<PlatformDto>,
    /// Stored cover ID for the ichi-img thumbnail URL, when available.
    pub cover_id: Option<String>,
    pub hero_id: Option<String>,
    /// Effective game wordmark, served through ichi-img like the cover and backdrop.
    pub logo_id: Option<String>,
    pub favorite: bool,
    pub manual_overlaps: Vec<ManualOverlapDto>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Type)]
#[serde(rename_all = "camelCase")]
pub struct ManualOverlapDto {
    pub platform_game_id: String,
    pub platform: PlatformDto,
}

#[derive(Serialize, Deserialize, Clone, Debug, Type, Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "manual_overlap_detected")]
pub struct ManualOverlapDetected {
    pub manual_game_id: String,
    pub platform_game_id: String,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum PlaytimeSourceDto {
    Platform,
    Ichi,
}

/// ADR-0007 game status. `notInstalled` does not occur in the MVP.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Type)]
#[serde(rename_all = "camelCase")]
pub enum GameStatusDto {
    Ready,
    NotInstalled,
    Launching,
    Running,
    Error,
    Unavailable,
    Missing,
}

impl From<GameStatus> for GameStatusDto {
    fn from(s: GameStatus) -> Self {
        match s {
            GameStatus::Ready => GameStatusDto::Ready,
            GameStatus::NotInstalled => GameStatusDto::NotInstalled,
            GameStatus::Launching => GameStatusDto::Launching,
            GameStatus::Running => GameStatusDto::Running,
            GameStatus::Error => GameStatusDto::Error,
            GameStatus::Unavailable => GameStatusDto::Unavailable,
            GameStatus::Missing => GameStatusDto::Missing,
        }
    }
}

/// Session origin, set only while `running` (CD RQ-LS1).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum SessionOriginDto {
    IchiLaunch,
    Detected,
}

impl From<Origin> for SessionOriginDto {
    fn from(o: Origin) -> Self {
        match o {
            Origin::IchiLaunch => SessionOriginDto::IchiLaunch,
            Origin::Detected => SessionOriginDto::Detected,
        }
    }
}

/// Parameters of a status error; only `LAUNCH_TIMEOUT` has one (RQ-LS5).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Type)]
#[serde(rename_all = "camelCase")]
pub struct ErrorParamsDto {
    pub timeout_seconds: u32,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum AdapterStateDto {
    Ok,
    NotInstalled,
    Error,
}

/// ADR-0006 status DTO. `errorCode` is set only when `state` is `error`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Type)]
#[serde(rename_all = "camelCase")]
pub struct AdapterStatusDto {
    pub platform: PlatformDto,
    pub state: AdapterStateDto,
    pub error_code: Option<ErrorCode>,
    pub scanning: bool,
    pub last_success_at: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DbReadOnlyReason {
    BackupFailed,
    DbNewerVersion,
}

/// ADR-0005 read-only mode; only relevant at start, therefore no event.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppStatusDto {
    pub db_read_only: bool,
    pub db_read_only_reason: Option<DbReadOnlyReason>,
}

/// Stable error codes, no texts (ADR-0003). Only codes T1/T2 can produce; every new code needs a catalog entry.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    NotFound,
    InvalidInput,
    Internal,
    AdapterUnavailable,
    ScanTimeout,
    LibraryfoldersMissing,
    LibraryfoldersInvalid,
    LaunchTimeout,
    LauncherNotFound,
    UriHandlerFailed,
    ExeNotFound,
    SpawnFailed,
    LaunchNotSupported,
    FocusWindowFailed,
    GameBusy,
    SourcePathInvalid,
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

impl From<CoreErrorCode> for ErrorCode {
    fn from(c: CoreErrorCode) -> Self {
        match c {
            CoreErrorCode::AdapterUnavailable => ErrorCode::AdapterUnavailable,
            CoreErrorCode::ScanTimeout => ErrorCode::ScanTimeout,
            CoreErrorCode::LibraryfoldersMissing => ErrorCode::LibraryfoldersMissing,
            CoreErrorCode::LibraryfoldersInvalid => ErrorCode::LibraryfoldersInvalid,
            CoreErrorCode::Internal => ErrorCode::Internal,
            CoreErrorCode::InvalidInput => ErrorCode::InvalidInput,
            CoreErrorCode::NotFound => ErrorCode::NotFound,
            CoreErrorCode::LaunchTimeout => ErrorCode::LaunchTimeout,
            CoreErrorCode::LauncherNotFound => ErrorCode::LauncherNotFound,
            CoreErrorCode::UriHandlerFailed => ErrorCode::UriHandlerFailed,
            CoreErrorCode::ExeNotFound => ErrorCode::ExeNotFound,
            CoreErrorCode::SpawnFailed => ErrorCode::SpawnFailed,
            CoreErrorCode::LaunchNotSupported => ErrorCode::LaunchNotSupported,
            CoreErrorCode::FocusWindowFailed => ErrorCode::FocusWindowFailed,
            CoreErrorCode::GameBusy => ErrorCode::GameBusy,
            CoreErrorCode::SourcePathInvalid => ErrorCode::SourcePathInvalid,
            CoreErrorCode::SourceNotConfigured => ErrorCode::SourceNotConfigured,
            CoreErrorCode::NotInstalled => ErrorCode::NotInstalled,
            CoreErrorCode::AuthRequired => ErrorCode::AuthRequired,
            CoreErrorCode::AuthExpired => ErrorCode::AuthExpired,
            CoreErrorCode::AccountRateLimited => ErrorCode::AccountRateLimited,
            CoreErrorCode::AccountUnreachable => ErrorCode::AccountUnreachable,
            CoreErrorCode::AccountFormatChanged => ErrorCode::AccountFormatChanged,
            CoreErrorCode::IntegrationDisabled => ErrorCode::IntegrationDisabled,
            CoreErrorCode::AccountProfilePrivate => ErrorCode::AccountProfilePrivate,
            CoreErrorCode::AuthCancelled => ErrorCode::AuthCancelled,
            CoreErrorCode::AuthTimeout => ErrorCode::AuthTimeout,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Type)]
#[serde(rename_all = "camelCase")]
pub struct IpcError {
    pub code: ErrorCode,
    pub params: Option<HashMap<String, String>>,
}

impl IpcError {
    pub fn internal() -> Self {
        Self::from(CoreErrorCode::Internal)
    }
}

impl From<CoreErrorCode> for IpcError {
    fn from(c: CoreErrorCode) -> Self {
        IpcError {
            code: c.into(),
            params: None,
        }
    }
}

/// Library entries changed (IDs only; the UI refetches via `library_list`).
#[derive(Serialize, Deserialize, Clone, Debug, Type, Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "library_changed")]
pub struct LibraryChanged {
    pub game_ids: Vec<String>,
}

/// Adapter status changed (scan started/finished, error); the UI refetches via `adapter_status_list`.
#[derive(Serialize, Deserialize, Clone, Debug, Type, Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "adapter_status_changed")]
pub struct AdapterStatusChanged {
    pub platform: PlatformDto,
}

/// Status of one game changed (ADR-0007); same values as in `library_list`.
#[derive(Serialize, Deserialize, Clone, Debug, Type, Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "game_status_changed")]
pub struct GameStatusChanged {
    pub game_id: String,
    pub status: GameStatusDto,
    pub running_since: Option<String>,
    pub origin: Option<SessionOriginDto>,
    pub error_code: Option<ErrorCode>,
    pub error_params: Option<ErrorParamsDto>,
}

impl From<&GameDto> for GameStatusChanged {
    fn from(g: &GameDto) -> Self {
        GameStatusChanged {
            game_id: g.game_id.clone(),
            status: g.status,
            running_since: g.running_since.clone(),
            origin: g.origin,
            error_code: g.error_code,
            error_params: g.error_params,
        }
    }
}

/// A session ended by process exit (only `process_exit`, both origins; RQ-LS2). `library_changed` follows.
#[derive(Serialize, Deserialize, Clone, Debug, Type, Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "session_ended")]
pub struct SessionEnded {
    pub game_id: String,
    pub duration_minutes: u32,
}
