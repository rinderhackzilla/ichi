use super::{AdapterStateDto, ErrorCode};
use ichi_core::domain::{CoreErrorCode, Platform};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri_specta::Event;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum SourcePlatform {
    Steam,
    Epic,
    Gog,
    Ubisoft,
    Battlenet,
    Ea,
}

impl TryFrom<SourcePlatform> for Platform {
    type Error = CoreErrorCode;

    fn try_from(platform: SourcePlatform) -> Result<Self, Self::Error> {
        let platform = match platform {
            SourcePlatform::Steam => Self::Steam,
            SourcePlatform::Epic => Self::Epic,
            SourcePlatform::Gog => Self::Gog,
            _ => return Err(CoreErrorCode::AdapterUnavailable),
        };
        ichi_core::sources::require_supported(platform)?;
        Ok(platform)
    }
}

impl TryFrom<Platform> for SourcePlatform {
    type Error = CoreErrorCode;

    fn try_from(platform: Platform) -> Result<Self, Self::Error> {
        match platform {
            Platform::Steam => Ok(Self::Steam),
            Platform::Epic => Ok(Self::Epic),
            Platform::Gog => Ok(Self::Gog),
            Platform::Local => Err(CoreErrorCode::AdapterUnavailable),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Type)]
#[serde(rename_all = "camelCase")]
pub enum SourceMode {
    Local,
    AccountOnly,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum SourcePart {
    Local,
    Account,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum SourceRootKind {
    Detected,
    Manual,
}

#[derive(Serialize, Clone, Debug, Type)]
#[serde(rename_all = "camelCase")]
pub struct SourceDto {
    pub platform: SourcePlatform,
    pub configured: bool,
    pub local_enabled: bool,
    pub account_enabled: bool,
    pub root: Option<String>,
    pub root_source: Option<SourceRootKind>,
    pub detected_root: Option<String>,
    pub suggested: bool,
    pub adapter_state: Option<AdapterStateDto>,
    pub error_code: Option<ErrorCode>,
    pub scanning: bool,
    pub last_success_at: Option<String>,
}

#[derive(Serialize, Clone, Debug, Type)]
#[serde(rename_all = "camelCase")]
pub struct SourceSuggestionDto {
    pub platform: SourcePlatform,
    pub detected_root: String,
}

#[derive(Serialize, Clone, Debug, Type)]
#[serde(rename_all = "camelCase")]
pub struct PickedFolder {
    pub pick_ref: String,
    pub display_path: String,
    pub valid: bool,
}

#[derive(Serialize, Clone, Debug, Type, Event)]
#[tauri_specta(event_name = "source_changed")]
pub struct SourceChanged {
    pub platform: SourcePlatform,
}
