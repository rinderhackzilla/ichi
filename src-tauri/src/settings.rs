//! User preferences share the existing settings table. Secrets remain in their respective vaults.
use crate::ipc::{IpcError, PlatformDto};
use crate::state::AppState;
use ichi_core::domain::CoreErrorCode;
use ichi_core::store::{settings, Store};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use specta::Type;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State, WebviewWindow, Window, WindowEvent};
use tauri_specta::Event;

const KEY: &str = "user_preferences";
const MAX_CONTINUE_PLAYING: u8 = 12;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    #[default]
    De,
    En,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum StartupMode {
    #[default]
    Windowed,
    Fullscreen,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum MinimizeBehavior {
    #[default]
    KeepMode,
    Windowed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum LibraryView {
    #[default]
    Grid,
    List,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum LibrarySort {
    #[default]
    Name,
    LastPlayed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum CoverSize {
    Compact,
    #[default]
    Comfortable,
}

/// ADR-0017: background of the whole app.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    /// Neutral dark grey layers (tvOS-like), the default.
    #[default]
    Graphite,
    /// ICHI's earlier deep indigo.
    Midnight,
    /// True black for OLED screens.
    Black,
    /// Graphite with slow colour fields behind the content.
    Aurora,
    /// ADR-0021: the Catppuccin Mocha palette (MIT), idea from the CSS Loader themes.
    Catppuccin,
    /// ADR-0021: the Rosé Pine palette (MIT).
    RosePine,
}

/// ADR-0017: the one accent colour (focus ring, buttons, progress).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Accent {
    #[default]
    Blue,
    Amber,
    Green,
    Pink,
}

/// ADR-0017: text and control size, mainly for the fullscreen mode on a TV.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum TextScale {
    #[default]
    Normal,
    Large,
    Larger,
}

/// ADR-0021 style patch (idea from CSS Loader patches): how round corners are drawn everywhere.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Corners {
    #[default]
    Standard,
    Square,
    Round,
}

/// ADR-0021 module "Game suggestions" (idea from the Decky plugin SuggestMe): what "Surprise me" picks from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SuggestMode {
    /// Installed games, long-unplayed ones weighted higher (the behaviour before ADR-0021).
    #[default]
    Mixed,
    /// Installed games never or barely played.
    Backlog,
    /// Installed games not played for 30 days or more.
    Forgotten,
    /// Any installed game, all equally likely.
    Random,
}

/// ADR-0022: one section of a page and whether it shows.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PageSection {
    pub id: String,
    pub visible: bool,
}

/// ADR-0022: order and visibility of the sections on the modular pages. Empty = the built-in order; sections a page
/// knows but the list lacks are added by the UI in their default place, unknown IDs are skipped there.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase", default)]
pub struct PageLayouts {
    pub start: Vec<PageSection>,
    pub home: Vec<PageSection>,
    pub game: Vec<PageSection>,
}

const MAX_SECTIONS: usize = 32;
/// Built-in sound packs synthesised by the UI; folder packs use their folder name.
const BUILTIN_SOUND_PACKS: [&str; 2] = ["builtin:ichi", "builtin:retro"];

impl PageLayouts {
    fn is_valid(&self) -> bool {
        [&self.start, &self.home, &self.game]
            .into_iter()
            .all(|sections| {
                sections.len() <= MAX_SECTIONS
                    && sections.iter().enumerate().all(|(i, section)| {
                        !section.id.is_empty()
                            && section.id.len() <= 40
                            && section.id.bytes().all(|b| b.is_ascii_alphanumeric())
                            && !sections[..i].iter().any(|other| other.id == section.id)
                    })
            })
    }
}

/// Which page the desktop mode opens on (the fullscreen mode always opens on Home).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum StartView {
    /// The desktop Start page (shelves and hero).
    #[default]
    Home,
    Library,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UserPreferences {
    pub language: Language,
    pub startup_mode: StartupMode,
    pub minimize_behavior: MinimizeBehavior,
    pub library_view: LibraryView,
    pub library_sort: LibrarySort,
    pub default_platforms: Vec<PlatformDto>,
    pub installed_only: bool,
    pub favorites_only: bool,
    pub show_technical_components: bool,
    pub show_hidden: bool,
    pub continue_playing: bool,
    pub continue_playing_limit: u8,
    pub cover_size: CoverSize,
    /// ADR-0019: current players and best prices on game pages (public APIs, no account data).
    pub market_data: bool,
    pub theme: Theme,
    pub accent: Accent,
    /// Opaque surfaces instead of glass (also for slow GPUs).
    pub reduce_transparency: bool,
    /// No animations, also when Windows does not ask for it.
    pub reduce_motion: bool,
    pub text_scale: TextScale,
    pub start_view: StartView,
    /// ADR-0020: a short notice when a friend comes online or starts a game.
    pub friend_alerts: bool,
    /// The Store page in the navigation (ADR-0017); off hides it everywhere.
    pub show_store: bool,
    /// ADR-0021 module: currently free games from GamerPower on the Start pages.
    pub free_games: bool,
    /// ADR-0021 module: short synthesized sounds for navigation in the fullscreen mode.
    pub ui_sounds: bool,
    pub suggest_mode: SuggestMode,
    /// ADR-0021 module: a shelf per collection on the Start pages.
    pub collection_shelves: bool,
    pub corners: Corners,
    /// ADR-0021 style patch: focused covers glow in the accent colour.
    pub cover_glow: bool,
    /// ADR-0022: the sound pack for the fullscreen sounds, a built-in one or a folder in `<data>\sounds`.
    pub sound_pack: String,
    /// Volume of the navigation sounds, 0–100.
    pub ui_volume: u8,
    /// ADR-0022: the pack's menu music in the fullscreen mode, paused while a game runs.
    pub menu_music: bool,
    pub music_volume: u8,
    pub page_layouts: PageLayouts,
    /// The platform's logo on every cover, so the version is clear at a glance.
    pub platform_badges: bool,
}

// New online modules stay off until the user turns them on (owner approval 2026-12-15).
impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            language: Language::default(),
            startup_mode: StartupMode::default(),
            minimize_behavior: MinimizeBehavior::default(),
            library_view: LibraryView::default(),
            library_sort: LibrarySort::default(),
            default_platforms: Vec::new(),
            installed_only: false,
            favorites_only: false,
            show_technical_components: false,
            show_hidden: false,
            continue_playing: true,
            continue_playing_limit: MAX_CONTINUE_PLAYING,
            cover_size: CoverSize::default(),
            market_data: false,
            theme: Theme::default(),
            accent: Accent::default(),
            reduce_transparency: false,
            reduce_motion: false,
            text_scale: TextScale::default(),
            start_view: StartView::default(),
            friend_alerts: false,
            show_store: true,
            free_games: false,
            ui_sounds: false,
            suggest_mode: SuggestMode::default(),
            collection_shelves: true,
            corners: Corners::default(),
            cover_glow: false,
            sound_pack: BUILTIN_SOUND_PACKS[0].to_owned(),
            ui_volume: 60,
            menu_music: false,
            music_volume: 40,
            page_layouts: PageLayouts::default(),
            platform_badges: true,
        }
    }
}

impl UserPreferences {
    pub fn starts_fullscreen(&self, store: &Store) -> bool {
        self.startup_mode == StartupMode::Fullscreen
            && ichi_core::sources::onboarding_done(store.conn()).unwrap_or(false)
    }

    pub fn load(store: &Store) -> Result<Self, IpcError> {
        let Some(raw) = settings::read(store, KEY)? else {
            return Ok(Self::default());
        };
        let mut stored: Map<String, Value> =
            serde_json::from_str(&raw).map_err(|_| IpcError::internal())?;
        // `short` belonged to the removed HowLongToBeat module (2026-12-15); it falls back to the default mode.
        if stored.get("suggestMode").and_then(Value::as_str) == Some("short") {
            stored.remove("suggestMode");
        }
        let Value::Object(mut fields) =
            serde_json::to_value(Self::default()).map_err(|_| IpcError::internal())?
        else {
            return Err(IpcError::internal());
        };
        fields.extend(stored);
        let preferences: Self =
            serde_json::from_value(Value::Object(fields)).map_err(|_| IpcError::internal())?;
        preferences.validate()?;
        Ok(preferences)
    }

    fn validate(&self) -> Result<(), CoreErrorCode> {
        if !(1..=MAX_CONTINUE_PLAYING).contains(&self.continue_playing_limit)
            || self
                .default_platforms
                .iter()
                .enumerate()
                .any(|(i, platform)| self.default_platforms[..i].contains(platform))
            || self.ui_volume > 100
            || self.music_volume > 100
            || !(BUILTIN_SOUND_PACKS.contains(&self.sound_pack.as_str())
                || self.sound_pack == ichi_core::sound_packs::STEAM_PACK
                || ichi_core::sound_packs::safe_id(&self.sound_pack))
            || !self.page_layouts.is_valid()
        {
            return Err(CoreErrorCode::InvalidInput);
        }
        Ok(())
    }

    fn save(&self, store: &Store) -> Result<(), IpcError> {
        self.validate()?;
        let value = serde_json::to_string(self).map_err(|_| IpcError::internal())?;
        Ok(settings::write(store, KEY, &value)?)
    }
}

#[derive(Serialize, Deserialize, Debug, Type)]
#[serde(rename_all = "camelCase")]
pub struct SettingsDto {
    preferences: UserPreferences,
    version: String,
    fullscreen: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Type, Event)]
#[tauri_specta(event_name = "window_mode_changed")]
pub struct WindowModeChanged {
    fullscreen: bool,
}

/// Kept in memory so native window events never wait for the database connection.
#[derive(Clone, Copy)]
pub struct WindowBehavior {
    minimize: MinimizeBehavior,
}

impl From<&UserPreferences> for WindowBehavior {
    fn from(preferences: &UserPreferences) -> Self {
        Self {
            minimize: preferences.minimize_behavior,
        }
    }
}

#[tauri::command]
#[specta::specta]
pub async fn settings_get(
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> Result<SettingsDto, IpcError> {
    let fullscreen = window.is_fullscreen().map_err(|_| IpcError::internal())?;
    let store = state.store.lock().map_err(|_| IpcError::internal())?;
    Ok(SettingsDto {
        preferences: UserPreferences::load(&store)?,
        version: window.package_info().version.to_string(),
        fullscreen,
    })
}

#[tauri::command]
#[specta::specta]
pub async fn settings_set(
    state: State<'_, AppState>,
    behavior: State<'_, Mutex<WindowBehavior>>,
    preferences: UserPreferences,
) -> Result<(), IpcError> {
    let store = state.store.lock().map_err(|_| IpcError::internal())?;
    preferences.save(&store)?;
    *behavior.lock().unwrap_or_else(|error| error.into_inner()) =
        WindowBehavior::from(&preferences);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn window_set_fullscreen(
    window: WebviewWindow,
    fullscreen: bool,
) -> Result<(), IpcError> {
    set_fullscreen(&window.as_ref().window(), fullscreen).map_err(|_| IpcError::internal())
}

#[tauri::command]
#[specta::specta]
pub fn app_quit(app: AppHandle) {
    app.exit(0);
}

fn set_fullscreen(window: &Window, fullscreen: bool) -> tauri::Result<()> {
    window.set_fullscreen(fullscreen)?;
    let _ = WindowModeChanged { fullscreen }.emit_to(window.app_handle(), window.label());
    Ok(())
}

pub fn handle_window_event(window: &Window, event: &WindowEvent) {
    if window.label() != "main"
        || !matches!(
            event,
            WindowEvent::CloseRequested { .. } | WindowEvent::Resized(_)
        )
    {
        return;
    }
    // E4 (ADR-0001): closing the window always quits ICHI, also with auth windows open.
    if let WindowEvent::CloseRequested { api, .. } = event {
        api.prevent_close();
        window.app_handle().exit(0);
        return;
    }
    let Some(behavior) = window.try_state::<Mutex<WindowBehavior>>() else {
        return;
    };
    let Ok(behavior) = behavior.lock().map(|behavior| *behavior) else {
        return;
    };
    match event {
        WindowEvent::Resized(_)
            if behavior.minimize == MinimizeBehavior::Windowed
                && window.is_minimized().unwrap_or(false)
                && window.is_fullscreen().unwrap_or(false) =>
        {
            // Leaving Windows fullscreen restores the saved placement. Keep the requested minimization.
            let _ = set_fullscreen(window, false).and_then(|()| window.minimize());
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ichi_core::store::MIGRATIONS;

    #[test]
    fn settings_round_trip_and_leave_other_settings_intact() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("ichi.db");
        let backup = dir.path().join("backup");
        let store = Store::open(&db, &backup).unwrap();
        assert_eq!(
            UserPreferences::load(&store).unwrap(),
            UserPreferences::default()
        );
        let preferences = UserPreferences {
            language: Language::En,
            startup_mode: StartupMode::Fullscreen,
            minimize_behavior: MinimizeBehavior::Windowed,
            library_view: LibraryView::List,
            library_sort: LibrarySort::LastPlayed,
            default_platforms: vec![PlatformDto::Local],
            installed_only: true,
            favorites_only: true,
            show_technical_components: true,
            show_hidden: true,
            continue_playing: false,
            continue_playing_limit: 4,
            cover_size: CoverSize::Compact,
            market_data: false,
            theme: Theme::RosePine,
            accent: Accent::Amber,
            reduce_transparency: true,
            reduce_motion: true,
            text_scale: TextScale::Larger,
            start_view: StartView::Library,
            friend_alerts: false,
            show_store: false,
            free_games: false,
            ui_sounds: true,
            suggest_mode: SuggestMode::Forgotten,
            collection_shelves: false,
            corners: Corners::Round,
            cover_glow: true,
            sound_pack: "Deck Classic".into(),
            ui_volume: 20,
            menu_music: true,
            music_volume: 75,
            page_layouts: PageLayouts {
                start: vec![PageSection {
                    id: "freeGames".into(),
                    visible: false,
                }],
                home: Vec::new(),
                game: vec![PageSection {
                    id: "market".into(),
                    visible: false,
                }],
            },
            platform_badges: false,
        };
        assert!(!preferences.starts_fullscreen(&store));
        ichi_core::sources::complete_onboarding(store.conn(), "now").unwrap();
        preferences.save(&store).unwrap();
        drop(store);
        let store = Store::open(&db, &backup).unwrap();
        let actual = UserPreferences::load(&store).unwrap();
        assert_eq!(actual, preferences);
        assert!(actual.starts_fullscreen(&store));
        assert!(ichi_core::sources::onboarding_done(store.conn()).unwrap());
    }

    #[test]
    fn missing_fields_get_defaults_and_invalid_changes_leave_values_intact() {
        let store = Store::open_in_memory().unwrap();
        // A removed option from an older build (E4: closing always quits) is ignored, not an error.
        settings::write(
            &store,
            KEY,
            // So are the HowLongToBeat switch and its suggestion mode (removed 2026-12-15).
            r#"{"language":"en","closeBehavior":"minimize","howLongToBeat":true,"suggestMode":"short"}"#,
        )
        .unwrap();
        let expected = UserPreferences {
            language: Language::En,
            ..UserPreferences::default()
        };
        assert_eq!(UserPreferences::load(&store).unwrap(), expected);
        let invalid = UserPreferences {
            continue_playing_limit: 0,
            ..expected.clone()
        };
        assert!(invalid.save(&store).is_err());
        let invalid = UserPreferences {
            default_platforms: vec![PlatformDto::Epic, PlatformDto::Epic],
            ..expected.clone()
        };
        assert!(invalid.save(&store).is_err());
        for invalid in [
            UserPreferences {
                ui_volume: 101,
                ..expected.clone()
            },
            UserPreferences {
                sound_pack: "../x".into(),
                ..expected.clone()
            },
            UserPreferences {
                sound_pack: String::new(),
                ..expected.clone()
            },
            UserPreferences {
                page_layouts: PageLayouts {
                    home: vec![
                        PageSection {
                            id: "hero".into(),
                            visible: true,
                        },
                        PageSection {
                            id: "hero".into(),
                            visible: false,
                        },
                    ],
                    ..PageLayouts::default()
                },
                ..expected.clone()
            },
            UserPreferences {
                page_layouts: PageLayouts {
                    game: vec![PageSection {
                        id: "a b".into(),
                        visible: true,
                    }],
                    ..PageLayouts::default()
                },
                ..expected.clone()
            },
        ] {
            assert!(invalid.save(&store).is_err());
        }
        assert_eq!(UserPreferences::load(&store).unwrap(), expected);
    }

    #[test]
    fn read_only_pre_settings_database_uses_defaults_and_rejects_writes() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("ichi.db");
        let blocked_backup_dir = dir.path().join("backup");
        drop(Store::open_with(&db, &blocked_backup_dir, &MIGRATIONS[..2]).unwrap());
        std::fs::write(&blocked_backup_dir, b"blocked").unwrap();
        let store = Store::open(&db, &blocked_backup_dir).unwrap();
        assert!(store.read_only_reason().is_some());
        assert_eq!(
            UserPreferences::load(&store).unwrap(),
            UserPreferences::default()
        );
        assert!(UserPreferences::default().save(&store).is_err());
    }
}
