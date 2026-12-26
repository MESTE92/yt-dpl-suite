//! Führt genau einen Download aus, vom Start bis zur fertigen Datei.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use super::arguments::{WORKING_FILE_STEM, build_download_arguments};
use super::failure::{classify_failure, is_missing_youtube_scripts};
use super::file_name::move_to_free_path;
use super::format::DownloadFormat;
use super::link::VideoLink;
use super::progress::{ProgressTracker, StatusLine};
use crate::error::FailureReason;
use crate::process::{OutputLine, ProcessRequest, ProcessSupervisor, RunningProcess};
use crate::sync::lock;
use crate::tools::Toolbox;

/// Versteckter Ordner im Download-Ordner für halbfertige Dateien.
const WORKING_FOLDER_NAME: &str = ".yt-dpl-suite";
const MAX_ERROR_OUTPUT_BYTES: usize = 64 * 1024;

/// Alles, was ein Download zum Starten braucht.
#[derive(Debug, Clone)]
pub struct DownloadJob {
    pub id: String,
    pub link: VideoLink,
    pub format: DownloadFormat,
    pub folder: PathBuf,
    pub file_name: String,
    pub start_percent: f64,
}

/// Zwischenstand für die Anzeige.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DownloadProgress {
    pub percent: f64,
    pub is_finishing: bool,
}

/// So kann ein Download enden.
#[derive(Debug, PartialEq, Eq)]
pub enum DownloadOutcome {
    Completed {
        file_path: PathBuf,
        size_bytes: u64,
    },
    Failed {
        reason: FailureReason,
        needs_own_yt_dlp: bool,
    },
    Stopped,
}

/// Schalter, mit dem Pause und Abbrechen einen laufenden Download beenden.
#[derive(Default)]
pub struct DownloadControl {
    is_stop_requested: AtomicBool,
    process: Mutex<Option<Arc<RunningProcess>>>,
}

impl DownloadControl {
    /// Stoppt den Download, auch wenn yt-dlp noch gar nicht gestartet ist.
    pub fn stop(&self) {
        self.is_stop_requested.store(true, Ordering::SeqCst);
        let process = lock(&self.process).clone();
        if let Some(process) = process {
            process.stop();
        }
    }

    fn is_stop_requested(&self) -> bool {
        self.is_stop_requested.load(Ordering::SeqCst)
    }

    /// Merkt sich den Prozess und stoppt ihn sofort, falls das schon gewünscht war.
    fn attach(&self, process: &Arc<RunningProcess>) {
        *lock(&self.process) = Some(Arc::clone(process));
        if self.is_stop_requested() {
            process.stop();
        }
    }
}

/// Startet yt-dlp, meldet den Fortschritt und legt die fertige Datei ab.
pub fn run_download(
    supervisor: &ProcessSupervisor,
    toolbox: &Toolbox,
    environment: &[(OsString, OsString)],
    job: &DownloadJob,
    control: &DownloadControl,
    on_progress: impl FnMut(DownloadProgress),
) -> DownloadOutcome {
    if control.is_stop_requested() {
        return DownloadOutcome::Stopped;
    }
    let working_folder = working_folder_of(&job.folder, &job.id);
    if let Err(error) = fs::create_dir_all(&working_folder) {
        return failed(reason_for_folder_error(&error));
    }
    let request = ProcessRequest {
        program: toolbox.yt_dlp.clone(),
        arguments: build_download_arguments(toolbox, &job.link, job.format),
        working_directory: Some(working_folder.clone()),
        environment: environment.to_vec(),
    };
    let Ok(process) = supervisor.start(&request) else {
        return failed(FailureReason::ToolProblem);
    };
    control.attach(&process);

    let result = follow_process(&process, job.start_percent, on_progress);
    if control.is_stop_requested() {
        return DownloadOutcome::Stopped;
    }
    if !result.is_success {
        return DownloadOutcome::Failed {
            reason: classify_failure(&result.error_output),
            needs_own_yt_dlp: is_missing_youtube_scripts(&result.error_output),
        };
    }
    store_finished_file(job, &working_folder, result.finished_file_name.as_deref())
}

/// Löscht nur die Teildateien dieses einen Downloads.
pub fn remove_working_folder(download_folder: &Path, id: &str) {
    let _ = fs::remove_dir_all(working_folder_of(download_folder, id));
    // Klappt nur, wenn kein anderer Download den Ordner noch braucht.
    let _ = fs::remove_dir(download_folder.join(WORKING_FOLDER_NAME));
}

fn working_folder_of(download_folder: &Path, id: &str) -> PathBuf {
    download_folder.join(WORKING_FOLDER_NAME).join(id)
}

/// Ergebnis eines yt-dlp-Laufs.
#[derive(Default)]
struct ProcessResult {
    is_success: bool,
    finished_file_name: Option<String>,
    error_output: String,
}

/// Liest die Ausgabe bis zum Ende und rechnet den Fortschritt aus.
fn follow_process(
    process: &RunningProcess,
    start_percent: f64,
    mut on_progress: impl FnMut(DownloadProgress),
) -> ProcessResult {
    let mut tracker = ProgressTracker::starting_at(start_percent);
    let mut result = ProcessResult::default();
    let status = process.stream_lines(None, |line| {
        let (text, is_error_output) = match &line {
            OutputLine::Standard(text) => (text, false),
            OutputLine::Error(text) => (text, true),
            // yt-dlp schreibt hier nur kurze Zeilen, alles andere ist verdächtig.
            OutputLine::TooLong => return ControlFlow::Break(()),
        };
        // yt-dlp meldet die Nachbearbeitung über die Fehlerausgabe.
        match StatusLine::parse(text) {
            Some(status_line) => {
                let percent = tracker.update(&status_line);
                if let StatusLine::Finished(file_name) = &status_line {
                    result.finished_file_name = Some(file_name.clone());
                }
                on_progress(DownloadProgress {
                    percent,
                    is_finishing: matches!(
                        status_line,
                        StatusLine::Postprocessing | StatusLine::Finished(_)
                    ),
                });
            }
            None if is_error_output && result.error_output.len() < MAX_ERROR_OUTPUT_BYTES => {
                result.error_output.push_str(text);
                result.error_output.push('\n');
            }
            None => {}
        }
        ControlFlow::Continue(())
    });
    result.is_success = status.is_ok_and(|status| status.success());
    result
}

/// Verschiebt die fertige Datei an ihren Platz und räumt den Arbeitsordner auf.
fn store_finished_file(
    job: &DownloadJob,
    working_folder: &Path,
    finished_file_name: Option<&str>,
) -> DownloadOutcome {
    let extension = job.format.file_extension();
    let expected_file_name = format!("{WORKING_FILE_STEM}.{extension}");
    // Andere Namen oder Endungen werden nie übernommen.
    if finished_file_name != Some(expected_file_name.as_str()) {
        return failed(FailureReason::Unknown);
    }
    let source = working_folder.join(&expected_file_name);
    match move_to_free_path(&source, &job.folder, &job.file_name, extension) {
        Ok(file_path) => {
            remove_working_folder(&job.folder, &job.id);
            let size_bytes = fs::metadata(&file_path).map_or(0, |metadata| metadata.len());
            DownloadOutcome::Completed {
                file_path,
                size_bytes,
            }
        }
        Err(error) => failed(reason_for_folder_error(&error)),
    }
}

fn failed(reason: FailureReason) -> DownloadOutcome {
    DownloadOutcome::Failed {
        reason,
        needs_own_yt_dlp: false,
    }
}

/// Unterscheidet eine volle Platte von fehlenden Rechten.
fn reason_for_folder_error(error: &io::Error) -> FailureReason {
    match error.kind() {
        io::ErrorKind::StorageFull => FailureReason::DiskFull,
        _ => FailureReason::FolderNotWritable,
    }
}
