use super::{ErrorCode, IpcError, PlatformDto};
use ichi_core::accounts::{AccountError, AccountState, AccountStatus, Achievement, AuthKind};
use ichi_core::domain::CoreErrorCode;
use serde::Serialize;
use specta::Type;
use tauri_specta::Event;

#[derive(Clone, Copy, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum AccountStateDto {
    Disconnected,
    Connecting,
    Connected,
    Syncing,
    AuthExpired,
    Error,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum AuthKindDto {
    ApiKey,
    OpenId,
    #[serde(rename = "oauth_own_client")]
    OAuthOwnClient,
    WebSession,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AccountStatusDto {
    pub api_key_configured: bool,
    pub platform: PlatformDto,
    pub account_enabled: bool,
    pub state: AccountStateDto,
    pub auth_kind: Option<AuthKindDto>,
    pub account_label: Option<String>,
    pub error_code: Option<ErrorCode>,
    pub last_sync_at: Option<String>,
}

impl From<AccountStatus> for AccountStatusDto {
    fn from(status: AccountStatus) -> Self {
        Self {
            api_key_configured: status.api_key_configured,
            platform: status.platform.into(),
            account_enabled: status.enabled,
            state: match status.state {
                AccountState::Disconnected => AccountStateDto::Disconnected,
                AccountState::Connecting => AccountStateDto::Connecting,
                AccountState::Connected => AccountStateDto::Connected,
                AccountState::Syncing => AccountStateDto::Syncing,
                AccountState::AuthExpired => AccountStateDto::AuthExpired,
                AccountState::Error => AccountStateDto::Error,
            },
            auth_kind: status.auth.map(|kind| match kind {
                AuthKind::ApiKey => AuthKindDto::ApiKey,
                AuthKind::OpenId => AuthKindDto::OpenId,
                AuthKind::OAuthOwnClient => AuthKindDto::OAuthOwnClient,
                AuthKind::WebSession => AuthKindDto::WebSession,
            }),
            account_label: status.label,
            error_code: status.error.map(Into::into),
            last_sync_at: status.last_sync_at,
        }
    }
}

#[derive(Clone, Serialize, Type, Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "account_status_changed")]
pub struct AccountStatusChanged {
    pub platform: PlatformDto,
    pub state: AccountStateDto,
    pub error_code: Option<ErrorCode>,
    pub last_sync_at: Option<String>,
    pub progress: Option<AccountSyncProgress>,
}

#[derive(Clone, Copy, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AccountSyncProgress {
    pub completed: u32,
    pub total: u32,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AchievementDto {
    pub key: String,
    pub name: String,
    pub description: Option<String>,
    pub hidden: bool,
    pub unlocked_at: Option<String>,
    pub rarity: Option<f32>,
}

impl From<Achievement> for AchievementDto {
    fn from(achievement: Achievement) -> Self {
        Self {
            key: achievement.key,
            name: achievement.name,
            description: achievement.description,
            hidden: achievement.hidden,
            unlocked_at: achievement.unlocked_at,
            rarity: achievement.rarity,
        }
    }
}

impl From<AccountError> for IpcError {
    fn from(error: AccountError) -> Self {
        let mut ipc = Self::from(error.code);
        if error.code == CoreErrorCode::AccountRateLimited {
            ipc.params = error
                .retry_after_sec
                .map(|seconds| [("retryAfterSec".to_owned(), seconds.to_string())].into());
        }
        ipc
    }
}
