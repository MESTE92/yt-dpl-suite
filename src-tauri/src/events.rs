//! Nachrichten, die der Rust-Teil von sich aus an die Oberfläche schickt.

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::queue::model::LibrarySnapshot;
use crate::tools::catalog::ToolId;
use crate::tools::manager::ToolStatus;

/// Fortschritt eines einzelnen Downloads.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressEvent {
    pub id: String,
    pub percent: f64,
    pub is_finishing: bool,
}

/// Alle Ereignisse, auf die die Oberfläche reagieren kann.
#[derive(Debug, Clone, PartialEq)]
pub enum AppEvent {
    ToolsChanged(Vec<ToolStatus>),
    ToolUpdated(ToolId),
    LibraryChanged(LibrarySnapshot),
    DownloadProgressed(ProgressEvent),
    DownloadFinished { title: String },
}

/// Empfänger für Ereignisse. In Tests steht hier ein einfacher Sammler.
pub trait EventSink: Send + Sync {
    fn send(&self, event: AppEvent);
}

/// Schickt Ereignisse über Tauri an das Fenster.
pub struct TauriEventSink {
    pub app: AppHandle,
}

impl EventSink for TauriEventSink {
    fn send(&self, event: AppEvent) {
        // Ein geschlossenes Fenster ist hier kein Fehler.
        let _ = match event {
            AppEvent::ToolsChanged(statuses) => self.app.emit("tools-changed", statuses),
            AppEvent::ToolUpdated(tool) => self.app.emit("tool-updated", tool),
            AppEvent::LibraryChanged(snapshot) => self.app.emit("library-changed", snapshot),
            AppEvent::DownloadProgressed(progress) => {
                self.app.emit("download-progressed", progress)
            }
            AppEvent::DownloadFinished { title } => self.app.emit("download-finished", title),
        };
    }
}
