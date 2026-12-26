//! Befehle, die die Oberfläche aufrufen darf. Mehr Zugriff bekommt sie nicht.

pub mod library;
pub mod settings;
pub mod tools;
pub mod video;

use std::path::PathBuf;

use serde::Serialize;
use tauri::State;

use crate::app_state::AppState;
use crate::error::{AppError, AppResult};
use crate::queue::model::LibrarySnapshot;
use crate::settings::Settings;
use crate::tools::manager::ToolStatus;

/// Alles, was die Oberfläche beim Start braucht.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSnapshot {
    settings: Settings,
    default_settings: Settings,
    library: LibrarySnapshot,
    tools: Vec<ToolStatus>,
    home_folder: PathBuf,
}

/// Liefert den kompletten Anfangszustand.
#[tauri::command]
pub fn load_app_snapshot(state: State<'_, AppState>) -> AppSnapshot {
    AppSnapshot {
        settings: state.settings.current(),
        default_settings: state.default_settings.clone(),
        library: state.downloads.snapshot(),
        tools: state.tools.statuses(),
        home_folder: state.home_folder.clone(),
    }
}

/// Führt langsame Arbeit neben der Oberfläche aus, damit das Fenster nicht hängt.
async fn run_in_background<T: Send + 'static>(
    work: impl FnOnce() -> AppResult<T> + Send + 'static,
) -> AppResult<T> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| AppError::OpenFailed(error.to_string()))?
}
