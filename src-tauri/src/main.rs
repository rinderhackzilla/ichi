#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod account_commands;
mod auth_window;
mod commands;
mod cover;
mod friends_commands;
mod ipc;
mod logging;
mod manual_commands;
mod market_commands;
mod module_commands;
mod settings;
mod sgdb;
mod sound;
mod source_commands;
mod state;
mod store_commands;

use ichi_core::accounts::Accounts;
use ichi_core::library;
use ichi_core::secrets::SecretStore;
use ichi_core::sessions;
use ichi_core::store::Store;
use state::AppState;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{Manager, UserAttentionType};
use tauri_specta::{collect_commands, collect_events, Event};

fn specta_builder() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            commands::library_list,
            commands::adapter_status_list,
            commands::app_status,
            commands::game_launch,
            commands::game_set_favorite,
            commands::game_set_hidden,
            commands::play_history,
            commands::game_focus_window,
            commands::game_open_install_page,
            settings::settings_get,
            settings::settings_set,
            settings::window_set_fullscreen,
            settings::app_quit,
            source_commands::source_list,
            source_commands::source_suggestions,
            source_commands::source_pick_folder,
            source_commands::source_add,
            source_commands::source_set_root,
            source_commands::source_set_enabled,
            source_commands::source_remove,
            source_commands::source_rescan,
            source_commands::onboarding_done,
            source_commands::onboarding_complete,
            account_commands::account_status_list,
            account_commands::account_set_api_key,
            account_commands::account_connect,
            account_commands::account_connect_cancel,
            account_commands::account_set_enabled,
            account_commands::account_disconnect,
            account_commands::account_disconnect_all,
            account_commands::account_sync,
            account_commands::account_sync_cancel,
            account_commands::game_achievements,
            sgdb::sgdb_status,
            sgdb::sgdb_set_enabled,
            sgdb::sgdb_key_set,
            sgdb::sgdb_key_clear,
            sgdb::sgdb_artwork,
            sgdb::sgdb_find,
            sgdb::sgdb_confirm_link,
            sgdb::sgdb_list_assets,
            sgdb::sgdb_select,
            sgdb::sgdb_remove_selection,
            sgdb::sgdb_fill_local,
            manual_commands::local_game_pick_exe,
            manual_commands::local_game_pick_folder,
            manual_commands::local_game_search,
            manual_commands::local_game_add,
            manual_commands::local_game_remove,
            manual_commands::manual_overlap_keep_both,
            store_commands::steam_store_featured,
            store_commands::steam_store_details,
            store_commands::steam_store_open,
            store_commands::steam_wishlist,
            market_commands::market_info,
            market_commands::market_deal_open,
            module_commands::free_games_list,
            module_commands::free_game_open,
            module_commands::collections_list,
            module_commands::collection_create,
            module_commands::collection_rename,
            module_commands::collection_delete,
            module_commands::collection_set_game,
            module_commands::sound_packs_list,
            module_commands::sound_folder_open,
            friends_commands::friends_list,
            friends_commands::steam_privacy_open
        ])
        .events(collect_events![
            ipc::LibraryChanged,
            ipc::AdapterStatusChanged,
            ipc::GameStatusChanged,
            ipc::SessionEnded,
            ipc::SourceChanged,
            ipc::AccountStatusChanged,
            ipc::ManualOverlapDetected,
            settings::WindowModeChanged
        ])
        .error_handling(tauri_specta::ErrorHandlingMode::Result)
}

/// Second start (ADR-0001, PV decision M1): bring the window forward; if Windows refuses, flash the taskbar.
fn focus_existing_instance(app: &tauri::AppHandle) {
    let Some(w) = app.get_webview_window("main") else {
        return;
    };
    let _ = w.show();
    bring_to_front(w, |_| {});
}

/// Restores ICHI if minimized and calls plain `SetForegroundWindow` once; if ICHI is not in front after 500 ms,
/// `request_user_attention` flashes the taskbar. Tauri's own focus call is deliberately not used: when Windows
/// refuses, tao falls back to a simulated Alt key press, which ADR-0001 and ADR-0007 forbid.
fn bring_to_front(w: tauri::WebviewWindow, report: impl FnOnce(bool) + Send + 'static) {
    #[cfg(windows)]
    if let Ok(hwnd) = w.hwnd() {
        ichi_core::sessions::window::bring_to_front(hwnd.0 as isize);
    }
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(500));
        let focused = w.is_focused().unwrap_or(false);
        if !focused {
            let _ = w.request_user_attention(Some(UserAttentionType::Informational));
        }
        report(focused);
    });
}

/// Start-up scan off the UI thread (ADR-0006: isolated, 30 s timeout); pushes status and changes (ADR-0003).
fn spawn_startup_scan(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        let state = app.state::<AppState>();
        for &platform in ichi_core::sources::SUPPORTED {
            state::run_pending_scan(&state, platform, library::SCAN_TIMEOUT, |push| {
                emit_scan_push(&app, platform, push);
            });
        }
    });
}

fn emit_scan_push(
    app: &tauri::AppHandle,
    platform: ichi_core::domain::Platform,
    push: state::Push,
) {
    let _ = match push {
        state::Push::AdapterStatusChanged => ipc::AdapterStatusChanged {
            platform: platform.into(),
        }
        .emit(app),
        state::Push::LibraryChanged(game_ids) => {
            let result = ipc::LibraryChanged { game_ids }.emit(app);
            let _ = manual_commands::notify_overlaps(app);
            result
        }
    };
}

/// Session polling (ADR-0007), a background task after the window (ADR-0001 step 6): first poll at once, so a
/// game that is already running gets its `detected` session right away; then every 3 s.
fn spawn_session_poll(app: tauri::AppHandle) {
    std::thread::spawn(move || loop {
        let state = app.state::<AppState>();
        for event in state::poll(&state, ichi_core::domain::now_unix()) {
            match event {
                sessions::Event::StatusChanged(id) => commands::emit_status(&app, &state, &id),
                sessions::Event::SessionEnded {
                    game_id,
                    duration_minutes,
                } => {
                    let _ = ipc::SessionEnded {
                        game_id,
                        duration_minutes,
                    }
                    .emit(&app);
                }
                sessions::Event::LibraryChanged(game_ids) => {
                    let _ = ipc::LibraryChanged { game_ids }.emit(&app);
                }
                sessions::Event::GameExited(_) => foreground_after_game_end(&app),
            }
        }
        std::thread::sleep(sessions::POLL_INTERVAL);
    });
}

/// Foreground after game end (ADR-0007, O-T2-4): always try, without a setting; no bypass of the foreground lock.
fn foreground_after_game_end(app: &tauri::AppHandle) {
    let Some(w) = app.get_webview_window("main") else {
        return;
    };
    bring_to_front(w, |focused| {
        let result = if focused { "focused" } else { "taskbar_hint" };
        tracing::info!(result, "foreground after game end");
    });
}

fn main() {
    let builder = specta_builder();
    tauri::Builder::default()
        // Must be the first plugin (ADR-0001).
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            focus_existing_instance(app)
        }))
        .invoke_handler(builder.invoke_handler())
        .on_window_event(settings::handle_window_event)
        .register_asynchronous_uri_scheme_protocol("ichi-img", cover::handle)
        .register_asynchronous_uri_scheme_protocol("ichi-sound", sound::handle)
        .setup(move |app| {
            builder.mount_events(app);
            // Start step 2 (ADR-0001). Logs are diagnostics only: a failure must not stop ICHI.
            if let Ok(log_dir) = app.path().app_log_dir() {
                let _ = logging::init(&log_dir);
            }
            let dir = app.path().app_data_dir()?;
            let opened = std::fs::create_dir_all(&dir)
                .map_err(|e| e.to_string())
                .and_then(|()| {
                    Store::open(&dir.join("ichi.db"), &dir.join("backup"))
                        .map_err(|e| e.to_string())
                });
            let store = match opened {
                Ok(store) => store,
                Err(error) => store_unavailable(&dir, app.path().app_log_dir().ok(), &error),
            };
            // Start step 4 (ADR-0001), before the window. On failure the sessions stay open for the next start.
            let _ = sessions::recover(&store);
            let preferences = settings::UserPreferences::load(&store).unwrap_or_default();
            let fullscreen = preferences.starts_fullscreen(&store);
            app.manage(Mutex::new(settings::WindowBehavior::from(&preferences)));
            app.manage(AppState::new(store));
            let cache = app
                .path()
                .app_cache_dir()
                .unwrap_or_else(|_| dir.join("cache"));
            app.manage(ichi_core::steam_store::SteamStore::with_disk_cache(
                cache.join("steam-store"),
            ));
            app.manage(ichi_core::market::Market::default());
            app.manage(ichi_core::free_games::FreeGames::default());
            app.manage(sgdb::Sgdb::new(SecretStore::system(dir.join("secrets"))));
            app.manage(
                Accounts::new(SecretStore::system(dir.join("secrets")), dir.join("auth"))
                    .with_connectors(vec![
                        std::sync::Arc::new(ichi_core::steam_account::SteamConnector::new(
                            cache.join("steam-account-artwork"),
                        )),
                        std::sync::Arc::new(ichi_core::epic_account::EpicConnector::default()),
                        std::sync::Arc::new(ichi_core::gog_account::GogConnector::default()),
                    ]),
            );
            // The window is created only after the state exists, so no command can run before it (create: false).
            let mut config = app
                .config()
                .app
                .windows
                .first()
                .ok_or("window config missing")?
                .clone();
            // tao forces a window created in fullscreen to the front with a simulated key press (ADR-0001
            // forbids it), so a fullscreen start is built windowed and hidden, then switched and shown.
            config.visible = config.visible && !fullscreen;
            let window =
                tauri::WebviewWindowBuilder::from_config(app.handle(), &config)?.build()?;
            if fullscreen {
                let _ = window.set_fullscreen(true);
                window.show()?;
            }
            spawn_startup_scan(app.handle().clone());
            spawn_session_poll(app.handle().clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building ICHI")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                close_sessions(app);
            }
        });
}

/// B-03 (ADR-0005): the database cannot be opened or migrated. ICHI says so and quits; the database is never
/// deleted, recreated or replaced, also not from a backup. Restoring stays an explicit user action.
fn store_unavailable(
    data_dir: &std::path::Path,
    log_dir: Option<std::path::PathBuf>,
    error: &str,
) -> ! {
    // SQLite and IO messages carry no paths here (ADR-0012); the paths are only shown to the user below.
    tracing::error!(
        error,
        "database could not be opened, ICHI quits without changing it"
    );
    let text = store_unavailable_text(data_dir, log_dir.as_deref());
    #[cfg(windows)]
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("ICHI")
        .set_description(text)
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
    #[cfg(not(windows))]
    eprintln!("{text}");
    std::process::exit(1);
}

fn store_unavailable_text(data_dir: &std::path::Path, log_dir: Option<&std::path::Path>) -> String {
    let data = data_dir.display();
    let backup = data_dir.join("backup");
    let log = log_dir.map_or_else(String::new, |dir| {
        format!(
            "\n\nDetails stehen im Protokoll / Details are in the log:\n{}",
            dir.display()
        )
    });
    format!(
        "ICHI kann seine Datenbank nicht öffnen und wird beendet. Deine Daten wurden nicht verändert, \
         gelöscht oder ersetzt.\n\nICHI cannot open its database and will close. Your data was not changed, \
         deleted or replaced.\n\nDaten / Data:\n{data}\n\nSicherungen / Backups:\n{}{log}",
        backup.display()
    )
}

/// Closing (E4, ADR-0001): `ichi_closed` for open sessions within the 2 s timeout; no intervention in games.
fn close_sessions(app: &tauri::AppHandle) {
    let app = app.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        if let Some(state) = app.try_state::<AppState>() {
            state::close(&state, ichi_core::domain::now_unix());
        }
        let _ = tx.send(());
    });
    let _ = rx.recv_timeout(Duration::from_secs(2));
}

#[cfg(test)]
mod tests {
    /// B-03: the notice says that nothing was changed and where data, backups and logs are, in DE and EN.
    #[test]
    fn store_unavailable_text_names_data_backups_and_log() {
        let data = std::path::Path::new(r"C:\Data\com.ichi.gaminghub");
        let text = super::store_unavailable_text(data, Some(std::path::Path::new(r"C:\Logs\ichi")));
        for want in [
            "nicht verändert, gelöscht oder ersetzt",
            "not changed, deleted or replaced",
            r"C:\Data\com.ichi.gaminghub",
            r"C:\Data\com.ichi.gaminghub\backup",
            r"C:\Logs\ichi",
        ] {
            assert!(text.contains(want), "missing {want}: {text}");
        }
        assert!(!super::store_unavailable_text(data, None).contains("log:"));
    }

    #[test]
    fn account_auth_windows_cannot_access_app_or_plugin_commands() {
        use tauri::ipc::Origin;
        let mut ctx: tauri::Context<tauri::Wry> = tauri::generate_context!();
        let acl = ctx.runtime_authority_mut();
        let mut commands: Vec<_> =
            include_str!("../../frontend/src/shared/ipc/generated/bindings.ts")
                .split("TAURI_INVOKE(\"")
                .skip(1)
                .map(|s| s.split_once('"').unwrap().0)
                .collect();
        assert!(commands.contains(&"account_set_api_key"));
        commands.extend([
            "plugin:event|emit",
            "plugin:event|listen",
            "plugin:app|version",
        ]);
        let remote = Origin::Remote {
            url: "https://login.example.com/".parse().unwrap(),
        };
        for command in commands {
            assert!(
                acl.resolve_access(command, "main", "main", &Origin::Local)
                    .is_some(),
                "{command}"
            );
            for label in ["auth-steam", "auth-epic", "auth-gog"] {
                for origin in [&Origin::Local, &remote] {
                    assert!(
                        acl.resolve_access(command, label, label, origin).is_none(),
                        "{command} in {label}"
                    );
                }
            }
        }
    }

    /// The only way the TS bindings are produced (ADR-0003): headless, deterministic, checked by AK6.
    #[test]
    fn export_bindings() {
        super::specta_builder()
            .export(
                specta_typescript::Typescript::default(),
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../frontend/src/shared/ipc/generated/bindings.ts"
                ),
            )
            .expect("export of IPC bindings failed");
    }
}
