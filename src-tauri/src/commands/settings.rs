//! Befehle für die Einstellungen.

use std::path::PathBuf;

use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use super::run_in_background;
use crate::app_state::AppState;
use crate::error::AppResult;
use crate::settings::Settings;

#[tauri::command]
pub fn save_settings(state: State<'_, AppState>, settings: Settings) -> AppResult<()> {
    state.settings.save(settings)
}

/// Öffnet den Systemdialog. Nur hier gewählte Ordner dürfen gespeichert werden.
#[tauri::command]
pub async fn choose_download_folder(app: AppHandle) -> AppResult<Option<PathBuf>> {
    run_in_background(move || {
        let state = app.state::<AppState>();
        let current_folder = state.settings.current().download_folder;
        let mut dialog = app.dialog().file();
        // Der Standardordner entsteht erst beim ersten Download.
        if let Some(existing) = current_folder.ancestors().find(|folder| folder.is_dir()) {
            dialog = dialog.set_directory(existing);
        }
        let chosen_folder = dialog
            .blocking_pick_folder()
            .and_then(|folder| folder.into_path().ok());
        if let Some(folder) = &chosen_folder {
            state.settings.approve_folder(folder);
        }
        Ok(chosen_folder)
    })
    .await
}
