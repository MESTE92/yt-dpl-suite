//! Einträge der Listen und ihre erlaubten Zustandswechsel, ganz ohne Prozesse.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::downloader::format::DownloadFormat;
use crate::downloader::link::VideoLink;
use crate::error::{AppError, AppResult, FailureReason};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DownloadStatus {
    Waiting,
    Downloading,
    Paused,
    Failed,
}

/// Ein Download, der noch nicht fertig ist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueItem {
    pub id: String,
    pub link: VideoLink,
    pub file_name: String,
    pub format: DownloadFormat,
    pub folder: PathBuf,
    pub status: DownloadStatus,
    pub percent: f64,
    pub is_finishing: bool,
    pub failure: Option<FailureReason>,
}

impl QueueItem {
    /// Dateiname mit Endung, so wie er in der Liste steht.
    pub fn title(&self) -> String {
        format!("{}.{}", self.file_name, self.format.file_extension())
    }

    fn change_status(&mut self, status: DownloadStatus) {
        self.status = status;
        self.is_finishing = false;
        self.failure = None;
    }
}

/// Ein fertiger Download in der Liste „Abgeschlossen“.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompletedItem {
    pub id: String,
    pub title: String,
    pub format: DownloadFormat,
    pub size_bytes: u64,
    pub file_path: PathBuf,
}

/// Beide Listen, so wie sie gespeichert werden.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Library {
    pub queue: Vec<QueueItem>,
    pub completed: Vec<CompletedItem>,
}

/// Eintrag der Warteschlange für die Oberfläche, ohne Link und Pfade.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueEntry {
    pub id: String,
    pub title: String,
    pub format: DownloadFormat,
    pub status: DownloadStatus,
    pub percent: f64,
    pub is_finishing: bool,
    pub failure: Option<FailureReason>,
}

/// Fertiger Eintrag für die Oberfläche.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompletedEntry {
    pub id: String,
    pub title: String,
    pub format: DownloadFormat,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LibrarySnapshot {
    pub queue: Vec<QueueEntry>,
    pub completed: Vec<CompletedEntry>,
}

impl Library {
    /// Nach einem Neustart läuft nichts mehr, also gilt alles Offene als pausiert.
    pub fn pause_interrupted(&mut self) {
        for item in &mut self.queue {
            if matches!(
                item.status,
                DownloadStatus::Waiting | DownloadStatus::Downloading
            ) {
                item.change_status(DownloadStatus::Paused);
            }
        }
    }

    pub fn find(&mut self, id: &str) -> AppResult<&mut QueueItem> {
        self.queue
            .iter_mut()
            .find(|item| item.id == id)
            .ok_or(AppError::EntryNotFound)
    }

    /// Pausiert nur, was läuft oder wartet.
    pub fn pause(&mut self, id: &str) -> AppResult<()> {
        let item = self.find(id)?;
        if matches!(
            item.status,
            DownloadStatus::Waiting | DownloadStatus::Downloading
        ) {
            item.change_status(DownloadStatus::Paused);
        }
        Ok(())
    }

    /// Reiht einen pausierten oder fehlgeschlagenen Download wieder ein.
    pub fn restart(&mut self, id: &str) -> AppResult<()> {
        let item = self.find(id)?;
        if matches!(item.status, DownloadStatus::Paused | DownloadStatus::Failed) {
            item.change_status(DownloadStatus::Waiting);
        }
        Ok(())
    }

    pub fn remove(&mut self, id: &str) -> AppResult<QueueItem> {
        let index = self
            .queue
            .iter()
            .position(|item| item.id == id)
            .ok_or(AppError::EntryNotFound)?;
        Ok(self.queue.remove(index))
    }

    /// Verschiebt einen Download nach „Abgeschlossen“, der neueste steht oben.
    pub fn complete(&mut self, id: &str, file_path: PathBuf, size_bytes: u64) -> AppResult<String> {
        let item = self.remove(id)?;
        // Bei einem Namenskonflikt trägt die Datei eine Nummer.
        let title = file_path
            .file_name()
            .map_or_else(|| item.title(), |name| name.to_string_lossy().into_owned());
        self.completed.insert(
            0,
            CompletedItem {
                id: item.id,
                title: title.clone(),
                format: item.format,
                size_bytes,
                file_path,
            },
        );
        Ok(title)
    }

    pub fn snapshot(&self) -> LibrarySnapshot {
        LibrarySnapshot {
            queue: self
                .queue
                .iter()
                .map(|item| QueueEntry {
                    id: item.id.clone(),
                    title: item.title(),
                    format: item.format,
                    status: item.status,
                    percent: item.percent,
                    is_finishing: item.is_finishing,
                    failure: item.failure,
                })
                .collect(),
            completed: self
                .completed
                .iter()
                .map(|item| CompletedEntry {
                    id: item.id.clone(),
                    title: item.title.clone(),
                    format: item.format,
                    size_bytes: item.size_bytes,
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::downloader::format::AudioPreset;

    fn item(id: &str, status: DownloadStatus) -> QueueItem {
        QueueItem {
            id: id.into(),
            link: VideoLink::parse("https://example.com/v").unwrap(),
            file_name: "Lied".into(),
            format: DownloadFormat::Audio(AudioPreset::Mp3),
            folder: "/musik".into(),
            status,
            percent: 40.0,
            is_finishing: false,
            failure: None,
        }
    }

    fn library(statuses: &[DownloadStatus]) -> Library {
        Library {
            queue: statuses
                .iter()
                .enumerate()
                .map(|(index, status)| item(&index.to_string(), *status))
                .collect(),
            completed: vec![],
        }
    }

    #[test]
    fn interrupted_downloads_are_paused_after_a_restart() {
        use DownloadStatus::*;
        let mut library = library(&[Downloading, Waiting, Failed, Paused]);
        library.pause_interrupted();
        let statuses: Vec<_> = library.queue.iter().map(|item| item.status).collect();
        assert_eq!(statuses, vec![Paused, Paused, Failed, Paused]);
        assert_eq!(library.queue[0].percent, 40.0);
    }

    #[test]
    fn failed_download_cannot_be_paused_but_restarted() {
        let mut library = library(&[DownloadStatus::Failed]);
        library.queue[0].failure = Some(FailureReason::ConnectionLost);
        library.pause("0").unwrap();
        assert_eq!(library.queue[0].status, DownloadStatus::Failed);
        library.restart("0").unwrap();
        assert_eq!(library.queue[0].status, DownloadStatus::Waiting);
        assert_eq!(library.queue[0].failure, None);
    }

    #[test]
    fn completed_downloads_show_the_real_file_name() {
        let mut library = library(&[DownloadStatus::Downloading, DownloadStatus::Downloading]);
        library.complete("0", "/musik/Lied.mp3".into(), 5).unwrap();
        library
            .complete("1", "/musik/Lied (2).mp3".into(), 5)
            .unwrap();
        let titles: Vec<_> = library
            .completed
            .iter()
            .map(|item| item.title.as_str())
            .collect();
        assert_eq!(titles, vec!["Lied (2).mp3", "Lied.mp3"]);
        assert!(library.queue.is_empty());
    }

    #[test]
    fn unknown_ids_are_reported() {
        let mut library = library(&[]);
        assert!(matches!(library.pause("x"), Err(AppError::EntryNotFound)));
        assert!(matches!(library.remove("x"), Err(AppError::EntryNotFound)));
    }

    #[test]
    fn interface_never_sees_links_or_paths() {
        let mut library = library(&[DownloadStatus::Paused, DownloadStatus::Paused]);
        library.complete("0", "/musik/Lied.mp3".into(), 5).unwrap();
        let json = serde_json::to_string(&library.snapshot()).unwrap();
        assert!(!json.contains("example.com"));
        assert!(!json.contains("/musik"));
    }
}
