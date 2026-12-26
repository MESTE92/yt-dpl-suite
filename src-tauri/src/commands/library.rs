//! Befehle für „Warteschlange“ und „Abgeschlossen“. Es gehen nur IDs hin und her.

use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::app_state::AppState;
use crate::error::{AppError, AppResult};
use crate::queue::model::CompletedItem;

#[tauri::command]
pub fn pause_download(state: State<'_, AppState>, id: String) -> AppResult<()> {
    state.downloads.pause(&id)
}

/// Gilt für „Fortsetzen“ und „Wiederholen“.
#[tauri::command]
pub fn restart_download(state: State<'_, AppState>, id: String) -> AppResult<()> {
    state.downloads.restart(&id)
}

#[tauri::command]
pub fn cancel_download(state: State<'_, AppState>, id: String) -> AppResult<()> {
    state.downloads.cancel(&id)
}

#[tauri::command]
pub fn pause_all_downloads(state: State<'_, AppState>) {
    state.downloads.pause_all();
}

#[tauri::command]
pub fn resume_all_downloads(state: State<'_, AppState>) {
    state.downloads.resume_all();
}

/// Öffnet eine fertige Datei im Standardprogramm.
#[tauri::command]
pub fn play_completed(app: AppHandle, state: State<'_, AppState>, id: String) -> AppResult<()> {
    let item = find_existing_file(&state, &id)?;
    app.opener()
        .open_path(item.file_path.to_string_lossy(), None::<&str>)
        .map_err(|error| AppError::OpenFailed(error.to_string()))
}

/// Zeigt eine fertige Datei im Dateimanager.
#[tauri::command]
pub fn reveal_completed(app: AppHandle, state: State<'_, AppState>, id: String) -> AppResult<()> {
    let item = find_existing_file(&state, &id)?;
    app.opener()
        .reveal_item_in_dir(item.file_path)
        .map_err(|error| AppError::OpenFailed(error.to_string()))
}

#[tauri::command]
pub fn remove_completed(state: State<'_, AppState>, id: String) {
    state.downloads.remove_completed(&id);
}

#[tauri::command]
pub fn clear_completed(state: State<'_, AppState>) {
    state.downloads.clear_completed();
}

fn find_existing_file(state: &AppState, id: &str) -> AppResult<CompletedItem> {
    let item = state.downloads.completed_item(id)?;
    if item.file_path.is_file() {
        Ok(item)
    } else {
        Err(AppError::FileMissing)
    }
}
