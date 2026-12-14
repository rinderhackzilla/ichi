use crate::ipc::{LibraryChanged, ManualOverlapDetected};
use crate::sgdb::{self, Candidate, SgdbError};
use crate::state::{lock_tracker, AppState};
use ichi_core::domain::now_iso;
use ichi_core::manual::{self, Check, Error};
use ichi_core::store::{repo, Store};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, WebviewWindow};
use tauri_specta::Event;

struct Pick {
    reference: String,
    path: PathBuf,
}

impl Pick {
    fn new(path: PathBuf) -> Self {
        Self {
            reference: uuid::Uuid::new_v4().to_string(),
            path,
        }
    }

    fn summary(&self) -> PickedPath {
        PickedPath {
            pick_ref: self.reference.clone(),
            display_path: display_path(&self.path),
        }
    }
}

fn display_path(path: &std::path::Path) -> String {
    let path = path.to_string_lossy();
    if let Some(unc) = path.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else {
        path.strip_prefix(r"\\?\").unwrap_or(&path).to_owned()
    }
}

#[derive(Default)]
pub struct Picks {
    exe: Option<Pick>,
    working: Option<Pick>,
    install: Option<Pick>,
}

impl Picks {
    fn exe(&self, reference: &str) -> Result<&Pick, LocalError> {
        self.exe
            .as_ref()
            .filter(|pick| pick.reference == reference)
            .ok_or(PICK_EXPIRED)
    }

    fn folder(&self, kind: FolderKind) -> &Option<Pick> {
        match kind {
            FolderKind::WorkingDir => &self.working,
            FolderKind::InstallDir => &self.install,
        }
    }

    fn set_folder(&mut self, kind: FolderKind, pick: Pick) {
        match kind {
            FolderKind::WorkingDir => self.working = Some(pick),
            FolderKind::InstallDir => self.install = Some(pick),
        }
    }
}

#[derive(Clone, Copy, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum FolderKind {
    WorkingDir,
    InstallDir,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PickedPath {
    pub pick_ref: String,
    pub display_path: String,
}

#[derive(Serialize, Type)]
#[serde(
    tag = "state",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum TargetCheck {
    Available,
    Duplicate {
        game_id: String,
    },
    PlatformOwned {
        game_id: String,
    },
    Reactivatable {
        game_id: String,
        title: String,
        linked: bool,
    },
}

impl From<Check> for TargetCheck {
    fn from(value: Check) -> Self {
        match value {
            Check::Available => Self::Available,
            Check::Duplicate(game_id) => Self::Duplicate { game_id },
            Check::PlatformOwned(game_id) => Self::PlatformOwned { game_id },
            Check::Reactivatable {
                game_id,
                title,
                linked,
            } => Self::Reactivatable {
                game_id,
                title,
                linked,
            },
        }
    }
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PickedExe {
    pick_ref: String,
    display_path: String,
    default_folder: String,
    search_term: String,
    check: TargetCheck,
}

#[derive(Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AddInput {
    pick_ref: String,
    title: String,
    args: String,
    working_ref: Option<String>,
    install_ref: Option<String>,
    match_ref: Option<String>,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AddedGame {
    game_id: String,
    reactivated: bool,
    artwork_requested: bool,
    artwork_link_failed: bool,
}

#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LocalError {
    code: &'static str,
    game_id: Option<String>,
}

const STORAGE: LocalError = LocalError {
    code: "LOCAL_STORAGE_FAILED",
    game_id: None,
};
const PICK_EXPIRED: LocalError = LocalError {
    code: "LOCAL_PICK_EXPIRED",
    game_id: None,
};

impl From<Error> for LocalError {
    fn from(error: Error) -> Self {
        let (code, game_id) = match error {
            Error::Target => ("LOCAL_TARGET_INVALID", None),
            Error::Folder => ("LOCAL_FOLDER_INVALID", None),
            Error::Fields => ("LOCAL_FIELDS_INVALID", None),
            Error::Duplicate(id) => ("LOCAL_DUPLICATE", Some(id)),
            Error::PlatformOwned(id) => ("LOCAL_TARGET_PLATFORM_OWNED", Some(id)),
            Error::NotFound => ("LOCAL_NOT_FOUND", None),
            Error::Storage => return STORAGE,
        };
        Self { code, game_id }
    }
}

#[tauri::command]
#[specta::specta]
pub async fn local_game_pick_exe(window: WebviewWindow) -> Result<Option<PickedExe>, LocalError> {
    #[cfg(windows)]
    return tauri::async_runtime::spawn_blocking(move || {
        let Some(selected) = rfd::FileDialog::new()
            .set_parent(&window)
            .add_filter("Windows-Programm", &["exe"])
            .pick_file()
        else {
            return Ok(None);
        };
        let exe = manual::executable(&selected)?;
        let default_folder = display_path(exe.parent().ok_or(Error::Target)?);
        let search_term = manual::search_term(&exe);
        let state = window.state::<AppState>();
        let check = {
            let store = state.store.lock().map_err(|_| STORAGE)?;
            manual::check(store.conn(), &exe).map_err(|_| STORAGE)?
        };
        let pick = Pick::new(exe);
        let result = PickedExe {
            pick_ref: pick.reference.clone(),
            display_path: display_path(&selected),
            default_folder,
            search_term,
            check: check.into(),
        };
        *state.manual_picks.lock().map_err(|_| STORAGE)? = Picks {
            exe: Some(pick),
            ..Default::default()
        };
        Ok(Some(result))
    })
    .await
    .map_err(|_| STORAGE)?;

    #[cfg(not(windows))]
    {
        let _ = window;
        Err(Error::Target.into())
    }
}

#[tauri::command]
#[specta::specta]
pub async fn local_game_pick_folder(
    window: WebviewWindow,
    pick_ref: String,
    kind: FolderKind,
) -> Result<Option<PickedPath>, LocalError> {
    #[cfg(windows)]
    return tauri::async_runtime::spawn_blocking(move || {
        let state = window.state::<AppState>();
        let initial = {
            let picks = state.manual_picks.lock().map_err(|_| STORAGE)?;
            picks
                .exe(&pick_ref)?
                .path
                .parent()
                .ok_or(Error::Target)?
                .to_path_buf()
        };
        let Some(selected) = rfd::FileDialog::new()
            .set_parent(&window)
            .set_directory(initial)
            .pick_folder()
        else {
            return Ok(None);
        };
        let pick = Pick::new(manual::folder(&selected)?);
        let info = pick.summary();
        let mut picks = state.manual_picks.lock().map_err(|_| STORAGE)?;
        picks.exe(&pick_ref)?;
        picks.set_folder(kind, pick);
        Ok(Some(info))
    })
    .await
    .map_err(|_| STORAGE)?;

    #[cfg(not(windows))]
    {
        let _ = (window, pick_ref, kind);
        Err(Error::Folder.into())
    }
}

#[tauri::command]
#[specta::specta]
pub async fn local_game_search(
    app: AppHandle,
    pick_ref: String,
    term: String,
) -> Result<Vec<Candidate>, SgdbError> {
    {
        let state = app.state::<AppState>();
        let picks = state.manual_picks.lock().map_err(|_| sgdb::INVALID)?;
        picks.exe(&pick_ref).map_err(|_| sgdb::INVALID)?;
    }
    sgdb::find_for_draft(app, pick_ref, term).await
}

fn checked_folder<'a>(
    selected: &'a Option<Pick>,
    reference: Option<&str>,
) -> Result<Option<&'a std::path::Path>, LocalError> {
    reference
        .map(|reference| {
            selected
                .as_ref()
                .filter(|pick| pick.reference == reference)
                .map(|pick| pick.path.as_path())
                .ok_or(PICK_EXPIRED)
        })
        .transpose()
}

#[tauri::command]
#[specta::specta]
pub async fn local_game_add(app: AppHandle, input: AddInput) -> Result<AddedGame, LocalError> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let selected = input
            .match_ref
            .as_deref()
            .and_then(|token| sgdb::draft_match(&app.state(), &input.pick_ref, token));
        let added = {
            let mut picks = state.manual_picks.lock().map_err(|_| STORAGE)?;
            let exe = picks.exe(&input.pick_ref)?;
            let work = checked_folder(
                picks.folder(FolderKind::WorkingDir),
                input.working_ref.as_deref(),
            )?;
            let install = checked_folder(
                picks.folder(FolderKind::InstallDir),
                input.install_ref.as_deref(),
            )?;
            let mut tracker = lock_tracker(&state);
            let mut store = state.store.lock().map_err(|_| STORAGE)?;
            writable(&store)?;
            let added = manual::add(
                store.conn_mut(),
                manual::Input {
                    exe: &exe.path,
                    title: &input.title,
                    args: &input.args,
                    working_dir: work,
                    install_dir: install,
                    sgdb_id: selected,
                },
                &now_iso(),
            )?;
            tracker.mark_stale();
            *picks = Picks::default();
            added
        };
        changed(&app, &added.game_id);
        if added.artwork_requested {
            let app = app.clone();
            let id = added.game_id.clone();
            tauri::async_runtime::spawn(async move {
                let _ = sgdb::sgdb_fill_local(app, id).await;
            });
        }
        Ok(AddedGame {
            game_id: added.game_id,
            reactivated: added.reactivated,
            artwork_requested: added.artwork_requested,
            artwork_link_failed: input.match_ref.is_some() && !added.artwork_requested,
        })
    })
    .await
    .map_err(|_| STORAGE)?
}

#[tauri::command]
#[specta::specta]
pub async fn local_game_remove(app: AppHandle, game_id: String) -> Result<(), LocalError> {
    let state = app.state::<AppState>();
    {
        let mut tracker = lock_tracker(&state);
        let store = state.store.lock().map_err(|_| STORAGE)?;
        writable(&store)?;
        manual::remove(store.conn(), &game_id, &now_iso())?;
        tracker.mark_stale();
    }
    changed(&app, &game_id);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn manual_overlap_keep_both(
    app: AppHandle,
    manual_game_id: String,
    platform_game_id: String,
) -> Result<(), LocalError> {
    let state = app.state::<AppState>();
    {
        let store = state.store.lock().map_err(|_| STORAGE)?;
        writable(&store)?;
        manual::keep_both(store.conn(), &manual_game_id, &platform_game_id, &now_iso())?;
    }
    changed(&app, &manual_game_id);
    Ok(())
}

fn writable(store: &Store) -> Result<(), LocalError> {
    if store.read_only_reason().is_none() {
        Ok(())
    } else {
        Err(STORAGE)
    }
}

fn changed(app: &AppHandle, id: &str) {
    let _ = LibraryChanged {
        game_ids: vec![id.to_owned()],
    }
    .emit(app);
}

pub fn notify_overlaps(app: &AppHandle) -> Result<(), LocalError> {
    let state = app.state::<AppState>();
    let store = state.store.lock().map_err(|_| STORAGE)?;
    writable(&store)?;
    let entries = repo::library_entries(store.conn()).map_err(|_| STORAGE)?;
    let visible = entries
        .iter()
        .filter(|e| !e.hidden && e.classification == ichi_core::domain::Classification::Game)
        .map(|e| e.game_id.as_str())
        .collect();
    for pair in manual::overlaps(store.conn(), &visible).map_err(|_| STORAGE)? {
        if pair.needs_notification()
            && (ManualOverlapDetected {
                manual_game_id: pair.manual_game_id.clone(),
                platform_game_id: pair.platform_game_id.clone(),
            })
            .emit(app)
            .is_ok()
        {
            manual::mark_notified(store.conn(), &pair, &now_iso()).map_err(|_| STORAGE)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_picker_cannot_use_another_kind_or_a_raw_path() {
        let exe = Pick::new(PathBuf::from(r"C:\Games\game.exe"));
        let work = Pick::new(PathBuf::from(r"C:\Games"));
        let reference = work.reference.clone();
        let mut picks = Picks {
            exe: Some(exe),
            ..Default::default()
        };
        picks.set_folder(FolderKind::WorkingDir, work);
        assert!(picks.exe(r"C:\Games\game.exe").is_err());
        assert!(checked_folder(picks.folder(FolderKind::WorkingDir), Some(&reference)).is_ok());
        assert!(checked_folder(picks.folder(FolderKind::InstallDir), Some(&reference)).is_err());
        assert!(checked_folder(picks.folder(FolderKind::WorkingDir), Some(r"C:\Games")).is_err());
    }
}
