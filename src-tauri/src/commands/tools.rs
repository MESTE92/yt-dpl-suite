//! Befehle für die Hilfsprogramme.

use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

use super::run_in_background;
use crate::app_state::AppState;
use crate::error::{AppError, AppResult};
use crate::tools::catalog::ToolId;

/// Startet dieselbe Prüfung wie beim Öffnen der App.
#[tauri::command]
pub async fn check_for_updates(app: AppHandle) -> AppResult<()> {
    run_in_background(move || {
        app.state::<AppState>().tools.check_all();
        Ok(())
    })
    .await
}

/// Öffnet die fest hinterlegte Projektseite im Browser.
#[tauri::command]
pub fn open_tool_website(app: AppHandle, tool: ToolId) -> AppResult<()> {
    app.opener()
        .open_url(tool.website(), None::<&str>)
        .map_err(|error| AppError::OpenFailed(error.to_string()))
}
