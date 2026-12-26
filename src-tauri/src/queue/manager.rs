//! Startet Downloads aus der Warteschlange, höchstens zwei gleichzeitig.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use uuid::Uuid;

use super::model::{CompletedItem, DownloadStatus, Library, LibrarySnapshot, QueueItem};
use crate::downloader::file_name::sanitize_file_name;
use crate::downloader::format::DownloadFormat;
use crate::downloader::link::VideoLink;
use crate::downloader::runner::{
    DownloadControl, DownloadJob, DownloadOutcome, DownloadProgress, remove_working_folder,
    run_download,
};
use crate::error::{AppError, AppResult, FailureReason};
use crate::events::{AppEvent, EventSink, ProgressEvent};
use crate::process::ProcessSupervisor;
use crate::storage::{load_json, save_json};
use crate::sync::lock;
use crate::tools::manager::ToolManager;

pub const MAX_PARALLEL_DOWNLOADS: usize = 2;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(200);

/// Angaben für einen neuen Download.
#[derive(Debug, Clone)]
pub struct NewDownload {
    pub link: VideoLink,
    pub file_name: String,
    pub format: DownloadFormat,
    pub folder: PathBuf,
}

/// Listen und laufende Downloads. Beide stehen unter derselben Sperre.
#[derive(Default)]
struct ManagerState {
    library: Library,
    running: HashMap<String, Arc<DownloadControl>>,
}

/// Verwaltet die Warteschlange vom Einreihen bis zur fertigen Datei.
pub struct DownloadManager {
    state: Mutex<ManagerState>,
    file_path: PathBuf,
    supervisor: Arc<ProcessSupervisor>,
    tools: Arc<ToolManager>,
    events: Arc<dyn EventSink>,
    environment: Vec<(OsString, OsString)>,
    is_shut_down: AtomicBool,
}

impl DownloadManager {
    /// Lädt die gespeicherten Listen. Unterbrochene Downloads sind danach pausiert.
    pub fn open(
        file_path: PathBuf,
        supervisor: Arc<ProcessSupervisor>,
        tools: Arc<ToolManager>,
        events: Arc<dyn EventSink>,
        environment: Vec<(OsString, OsString)>,
    ) -> Self {
        let mut library: Library = load_json(&file_path).unwrap_or_default();
        library.pause_interrupted();
        Self {
            state: Mutex::new(ManagerState {
                library,
                running: HashMap::new(),
            }),
            file_path,
            supervisor,
            tools,
            events,
            environment,
            is_shut_down: AtomicBool::new(false),
        }
    }

    pub fn snapshot(&self) -> LibrarySnapshot {
        lock(&self.state).library.snapshot()
    }

    /// Reiht einen Download ein und liefert den bereinigten Titel.
    pub fn enqueue(self: &Arc<Self>, download: NewDownload) -> String {
        let item = QueueItem {
            id: Uuid::new_v4().to_string(),
            link: download.link,
            file_name: sanitize_file_name(&download.file_name),
            format: download.format,
            folder: download.folder,
            status: DownloadStatus::Waiting,
            percent: 0.0,
            is_finishing: false,
            failure: None,
        };
        let title = item.title();
        lock(&self.state).library.queue.push(item);
        self.start_waiting_downloads();
        title
    }

    pub fn pause(self: &Arc<Self>, id: &str) -> AppResult<()> {
        let control = {
            let mut state = lock(&self.state);
            state.library.pause(id)?;
            state.running.get(id).cloned()
        };
        self.publish();
        self.stop_in_background(control);
        Ok(())
    }

    /// Setzt einen pausierten Download fort oder wiederholt einen fehlgeschlagenen.
    pub fn restart(self: &Arc<Self>, id: &str) -> AppResult<()> {
        lock(&self.state).library.restart(id)?;
        self.start_waiting_downloads();
        Ok(())
    }

    /// Entfernt den Download und seine Teildateien.
    pub fn cancel(self: &Arc<Self>, id: &str) -> AppResult<()> {
        let (item, control) = {
            let mut state = lock(&self.state);
            (state.library.remove(id)?, state.running.get(id).cloned())
        };
        self.publish();
        match control {
            // Der Download-Thread räumt selbst auf, sobald yt-dlp beendet ist.
            Some(control) => self.stop_in_background(Some(control)),
            None => remove_working_folder(&item.folder, &item.id),
        }
        Ok(())
    }

    pub fn pause_all(self: &Arc<Self>) {
        let controls: Vec<_> = {
            let mut state = lock(&self.state);
            state.library.pause_interrupted();
            state.running.values().cloned().collect()
        };
        self.publish();
        for control in controls {
            self.stop_in_background(Some(control));
        }
    }

    /// Setzt alle pausierten Downloads fort. Fehlgeschlagene bleiben stehen.
    pub fn resume_all(self: &Arc<Self>) {
        for item in &mut lock(&self.state).library.queue {
            if item.status == DownloadStatus::Paused {
                item.status = DownloadStatus::Waiting;
            }
        }
        self.start_waiting_downloads();
    }

    pub fn completed_item(&self, id: &str) -> AppResult<CompletedItem> {
        lock(&self.state)
            .library
            .completed
            .iter()
            .find(|item| item.id == id)
            .cloned()
            .ok_or(AppError::EntryNotFound)
    }

    /// Entfernt nur den Listeneintrag, nie die Datei.
    pub fn remove_completed(&self, id: &str) {
        lock(&self.state)
            .library
            .completed
            .retain(|item| item.id != id);
        self.publish();
    }

    /// Leert die Liste, die Dateien bleiben.
    pub fn clear_completed(&self) {
        lock(&self.state).library.completed.clear();
        self.publish();
    }

    /// Hält beim Schließen alles an und speichert den Stand.
    pub fn shut_down(&self) {
        self.is_shut_down.store(true, Ordering::SeqCst);
        let controls: Vec<_> = {
            let mut state = lock(&self.state);
            state.library.pause_interrupted();
            state.running.values().cloned().collect()
        };
        self.save();
        thread::scope(|scope| {
            for control in &controls {
                scope.spawn(|| control.stop());
            }
        });
    }

    /// Füllt freie Plätze mit wartenden Downloads.
    fn start_waiting_downloads(self: &Arc<Self>) {
        let mut jobs = Vec::new();
        {
            let mut state = lock(&self.state);
            let ManagerState { library, running } = &mut *state;
            for item in &mut library.queue {
                let is_blocked = item.status != DownloadStatus::Waiting
                    // Nach einer kurzen Pause läuft der alte Prozess evtl. noch aus.
                    || running.contains_key(&item.id)
                    || running.len() >= MAX_PARALLEL_DOWNLOADS
                    || self.is_shut_down.load(Ordering::SeqCst);
                if is_blocked {
                    continue;
                }
                item.status = DownloadStatus::Downloading;
                let control = Arc::new(DownloadControl::default());
                running.insert(item.id.clone(), Arc::clone(&control));
                let job = DownloadJob {
                    id: item.id.clone(),
                    link: item.link.clone(),
                    format: item.format,
                    folder: item.folder.clone(),
                    file_name: item.file_name.clone(),
                    start_percent: item.percent,
                };
                jobs.push((job, control));
            }
        }
        self.publish();
        for (job, control) in jobs {
            let manager = Arc::clone(self);
            thread::spawn(move || manager.run_job(&job, &control));
        }
    }

    /// Läuft in einem eigenen Thread und begleitet einen Download bis zum Ende.
    fn run_job(self: &Arc<Self>, job: &DownloadJob, control: &DownloadControl) {
        let mut outcome = self.download_once(job, control);
        if let DownloadOutcome::Failed {
            needs_own_yt_dlp: true,
            ..
        } = outcome
        {
            // Ein zweiter Versuch lohnt sich nur mit dem eigenen yt-dlp.
            if self.tools.replace_system_yt_dlp() {
                outcome = self.download_once(job, control);
            }
        }
        self.finish_job(job, outcome);
        self.start_waiting_downloads();
    }

    fn download_once(&self, job: &DownloadJob, control: &DownloadControl) -> DownloadOutcome {
        // Die Marke verhindert, dass Programme währenddessen ausgetauscht werden.
        let _usage = self.tools.gate.enter();
        let Ok(toolbox) = self.tools.wait_for_toolbox() else {
            return DownloadOutcome::Failed {
                reason: FailureReason::ToolProblem,
                needs_own_yt_dlp: false,
            };
        };
        let mut last_sent_at: Option<Instant> = None;
        let mut was_finishing = false;
        run_download(
            &self.supervisor,
            &toolbox,
            &self.environment,
            job,
            control,
            |progress| {
                let is_due =
                    last_sent_at.is_none_or(|sent_at| sent_at.elapsed() >= PROGRESS_INTERVAL);
                if is_due || progress.is_finishing != was_finishing {
                    last_sent_at = Some(Instant::now());
                    was_finishing = progress.is_finishing;
                    self.report_progress(&job.id, progress);
                }
            },
        )
    }

    fn report_progress(&self, id: &str, progress: DownloadProgress) {
        {
            let mut state = lock(&self.state);
            let Ok(item) = state.library.find(id) else {
                return;
            };
            item.percent = progress.percent;
            if item.status != DownloadStatus::Downloading {
                return;
            }
            item.is_finishing = progress.is_finishing;
        }
        self.events
            .send(AppEvent::DownloadProgressed(ProgressEvent {
                id: id.to_owned(),
                percent: progress.percent,
                is_finishing: progress.is_finishing,
            }));
    }

    /// Trägt das Ergebnis ein. Abgebrochene Downloads sind dann schon entfernt.
    fn finish_job(&self, job: &DownloadJob, outcome: DownloadOutcome) {
        let mut finished_title = None;
        let was_cancelled = {
            let mut state = lock(&self.state);
            state.running.remove(&job.id);
            let was_cancelled = state.library.find(&job.id).is_err();
            match outcome {
                DownloadOutcome::Completed {
                    file_path,
                    size_bytes,
                } => finished_title = state.library.complete(&job.id, file_path, size_bytes).ok(),
                DownloadOutcome::Failed { reason, .. } => {
                    if let Ok(item) = state.library.find(&job.id)
                        && item.status == DownloadStatus::Downloading
                    {
                        item.status = DownloadStatus::Failed;
                        item.is_finishing = false;
                        item.failure = Some(reason);
                    }
                }
                DownloadOutcome::Stopped => {}
            }
            was_cancelled
        };
        if was_cancelled {
            remove_working_folder(&job.folder, &job.id);
        }
        self.publish();
        if let Some(title) = finished_title {
            self.events.send(AppEvent::DownloadFinished { title });
        }
    }

    /// Das Beenden kann Sekunden dauern, die Oberfläche soll nicht warten.
    fn stop_in_background(&self, control: Option<Arc<DownloadControl>>) {
        if let Some(control) = control {
            thread::spawn(move || control.stop());
        }
    }

    /// Speichert die Listen und meldet sie an die Oberfläche.
    fn publish(&self) {
        self.save();
        self.events.send(AppEvent::LibraryChanged(self.snapshot()));
    }

    fn save(&self) {
        // Die Sperre bleibt beim Schreiben bestehen, damit kein älterer Stand gewinnt.
        let state = lock(&self.state);
        if let Err(error) = save_json(&self.file_path, &state.library) {
            eprintln!("Liste konnte nicht gespeichert werden: {error}");
        }
    }
}

#[cfg(test)]
mod tests;
