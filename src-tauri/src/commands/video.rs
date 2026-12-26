//! Befehle für die Seite „Download“.

use serde::Deserialize;
use tauri::{AppHandle, Manager, State};

use super::run_in_background;
use crate::app_state::AppState;
use crate::downloader::format::DownloadFormat;
use crate::downloader::link::VideoLink;
use crate::downloader::video_info::{self, VideoInfo};
use crate::error::{AppError, AppResult};
use crate::queue::manager::NewDownload;

/// Angaben der Oberfläche. Den Zielordner bestimmt immer der Rust-Teil.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DownloadRequest {
    link: String,
    file_name: String,
    format: DownloadFormat,
}

/// Prüft den Link und lädt die Daten für die Vorschau.
#[tauri::command]
pub async fn fetch_video_info(app: AppHandle, link: String) -> AppResult<VideoInfo> {
    let link = VideoLink::parse(&link)?;
    run_in_background(move || load_info(&app.state::<AppState>(), &link)).await
}

/// Reiht einen Download ein und liefert den Titel für den Hinweis.
#[tauri::command]
pub fn enqueue_download(state: State<'_, AppState>, request: DownloadRequest) -> AppResult<String> {
    Ok(state.downloads.enqueue(NewDownload {
        link: VideoLink::parse(&request.link)?,
        file_name: request.file_name,
        format: request.format,
        folder: state.settings.current().download_folder,
    }))
}

/// Versucht es bei fehlenden YouTube-Skripten einmal mit dem eigenen yt-dlp.
fn load_info(state: &AppState, link: &VideoLink) -> AppResult<VideoInfo> {
    let fetch_once = || -> AppResult<_> {
        let _usage = state.tools.gate.enter();
        let toolbox = state.tools.wait_for_toolbox()?;
        Ok(video_info::fetch_video_info(
            &state.supervisor,
            &toolbox,
            &state.environment,
            link,
        ))
    };
    match fetch_once()? {
        Err(failure) if failure.needs_own_yt_dlp && state.tools.replace_system_yt_dlp() => {
            fetch_once()?
        }
        result => result,
    }
    .map_err(|failure| AppError::Failure(failure.reason))
}
