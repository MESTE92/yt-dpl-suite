//! Rust-Teil von yt-dpl-suite: Hilfsprogramme, Downloads und Einstellungen.

mod app_state;
mod commands;
mod downloader;
mod error;
mod events;
mod process;
mod queue;
#[cfg(test)]
mod real_world_tests;
mod settings;
mod storage;
mod sync;
#[cfg(test)]
mod test_support;
mod tools;

use std::sync::Arc;
use std::thread;

use tauri::{App, AppHandle, Manager, RunEvent};

use app_state::{AppFolders, AppState};
use events::TauriEventSink;

/// Startet die App und läuft, bis das Fenster geschlossen wird.
pub fn run() {
    let app = tauri::Builder::default()
        // Muss zuerst stehen: Ein zweiter Start holt nur das offene Fenster nach vorn.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            focus_main_window(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(set_up)
        .invoke_handler(tauri::generate_handler![
            commands::load_app_snapshot,
            commands::video::fetch_video_info,
            commands::video::enqueue_download,
            commands::library::pause_download,
            commands::library::restart_download,
            commands::library::cancel_download,
            commands::library::pause_all_downloads,
            commands::library::resume_all_downloads,
            commands::library::play_completed,
            commands::library::reveal_completed,
            commands::library::remove_completed,
            commands::library::clear_completed,
            commands::settings::save_settings,
            commands::settings::choose_download_folder,
            commands::tools::check_for_updates,
            commands::tools::open_tool_website,
        ])
        .build(tauri::generate_context!())
        .expect("Die App konnte nicht gestartet werden");

    app.run(|app, event| {
        if let RunEvent::Exit = event
            && let Some(state) = app.try_state::<AppState>()
        {
            state.shut_down();
        }
    });
}

/// Lädt die Daten und prüft die Hilfsprogramme im Hintergrund.
fn set_up(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let paths = app.path();
    let home = paths.home_dir()?;
    let folders = AppFolders {
        data: paths.app_local_data_dir()?,
        downloads: paths
            .download_dir()
            .unwrap_or_else(|_| home.join("Downloads")),
        home,
    };
    let events = Arc::new(TauriEventSink {
        app: app.handle().clone(),
    });
    let state = AppState::create(folders, events)?;
    let tools = Arc::clone(&state.tools);
    app.manage(state);
    thread::spawn(move || tools.check_all());
    Ok(())
}

fn focus_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}
