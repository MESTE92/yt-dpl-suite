//! Steuert den Ablauf beim Start: suchen, laden, aktualisieren.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, TryLockError};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;

use super::Toolbox;
use super::archive::extract_programs;
use super::catalog::ToolId;
use super::installation::{InstallRecord, ToolInstallation, make_executable};
use super::locate::{FoundTool, ToolLocator};
use super::platform::Platform;
use super::release::{Release, ReleaseSource};
use super::usage_gate::UsageGate;
use super::version::compare_versions;
use crate::error::{AppError, AppResult};
use crate::events::{AppEvent, EventSink};
use crate::sync::lock;

const MAX_DOWNLOAD_BYTES: u64 = 500 * 1024 * 1024;
const TOOLBOX_WAIT_TIME: Duration = Duration::from_secs(120);
const TOOLBOX_POLL_INTERVAL: Duration = Duration::from_millis(50);

/// Grober Zustand für den Einrichtungs-Screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ToolPhase {
    Checking,
    /// Fehlt oder ist zu alt und muss erst geladen werden.
    Downloading,
    Ready,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ToolOrigin {
    Managed,
    System,
}

/// Ergebnis der Suche nach Updates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum UpdateState {
    NotChecked,
    Checking,
    UpToDate,
    /// Neu genug zum Arbeiten, aber vielleicht nicht die neueste Ausgabe.
    Sufficient,
    Downloading,
    /// Fertig geladen, wartet aber auf das Ende laufender Downloads.
    Waiting,
    Unreachable,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ToolFailure {
    NoConnection,
    InstallFailed,
}

/// Stand eines Programms, so wie ihn die Oberfläche zeigt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolStatus {
    pub tool: ToolId,
    pub phase: ToolPhase,
    pub version: Option<String>,
    pub origin: Option<ToolOrigin>,
    pub percent: Option<u8>,
    pub update_state: UpdateState,
    pub failure: Option<ToolFailure>,
}

impl ToolStatus {
    fn unchecked(tool: ToolId) -> Self {
        Self {
            tool,
            phase: ToolPhase::Checking,
            version: None,
            origin: None,
            percent: None,
            update_state: UpdateState::NotChecked,
            failure: None,
        }
    }
}

/// Ein geladenes und getestetes Programm, das noch eingesetzt werden muss.
struct PreparedTool {
    staging_folder: PathBuf,
    version: String,
    record: InstallRecord,
}

/// Verwaltet alle drei Hilfsprogramme.
pub struct ToolManager {
    pub gate: Arc<UsageGate>,
    locator: ToolLocator,
    source: ReleaseSource,
    installation: ToolInstallation,
    platform: Platform,
    events: Arc<dyn EventSink>,
    statuses: Mutex<BTreeMap<ToolId, ToolStatus>>,
    folders: Mutex<BTreeMap<ToolId, PathBuf>>,
    check_in_progress: Mutex<()>,
}

impl ToolManager {
    pub fn new(
        locator: ToolLocator,
        source: ReleaseSource,
        installation: ToolInstallation,
        platform: Platform,
        events: Arc<dyn EventSink>,
    ) -> Self {
        Self {
            gate: Arc::new(UsageGate::default()),
            locator,
            source,
            installation,
            platform,
            events,
            statuses: Mutex::new(
                ToolId::ALL
                    .map(|tool| (tool, ToolStatus::unchecked(tool)))
                    .into(),
            ),
            folders: Mutex::default(),
            check_in_progress: Mutex::new(()),
        }
    }

    pub fn statuses(&self) -> Vec<ToolStatus> {
        lock(&self.statuses).values().cloned().collect()
    }

    /// Prüft alle Programme gleichzeitig. Läuft schon eine Prüfung, passiert nichts.
    pub fn check_all(self: &Arc<Self>) {
        let _running_check = match self.check_in_progress.try_lock() {
            Ok(guard) => guard,
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => return,
        };
        thread::scope(|scope| {
            for tool in ToolId::ALL {
                scope.spawn(move || self.check_tool(tool));
            }
        });
    }

    /// Wartet auf die Prüfung beim Start und liefert dann alle Pfade.
    pub fn wait_for_toolbox(&self) -> AppResult<Toolbox> {
        let deadline = Instant::now() + TOOLBOX_WAIT_TIME;
        loop {
            if let Some(toolbox) = self.toolbox() {
                return Ok(toolbox);
            }
            let has_failed = self
                .statuses()
                .iter()
                .any(|status| status.phase == ToolPhase::Failed);
            if has_failed || Instant::now() >= deadline {
                return Err(AppError::ToolsMissing);
            }
            thread::sleep(TOOLBOX_POLL_INTERVAL);
        }
    }

    /// Lädt ein eigenes yt-dlp, wenn dem installierten die YouTube-Skripte fehlen.
    pub fn replace_system_yt_dlp(self: &Arc<Self>) -> bool {
        let _running_check = lock(&self.check_in_progress);
        let tool = ToolId::YtDlp;
        if self.status_of(tool).origin != Some(ToolOrigin::System) {
            // Eine Prüfung im Hintergrund war schneller, dann reicht ein neuer Versuch.
            return self.status_of(tool).origin == Some(ToolOrigin::Managed);
        }
        self.update_status(tool, |status| {
            status.update_state = UpdateState::Downloading
        });
        let result = self
            .find_release(tool)
            .and_then(|release| self.prepare(tool, &release, false))
            .and_then(|prepared| self.activate(tool, prepared));
        if result.is_err() {
            self.update_status(tool, |status| status.update_state = UpdateState::Failed);
        }
        result.is_ok()
    }

    /// Alle Pfade, sobald jedes Programm benutzbar ist.
    fn toolbox(&self) -> Option<Toolbox> {
        let folders = lock(&self.folders);
        let program_path = |tool: ToolId| {
            let file_name = self.platform.program_file_name(tool.programs()[0]);
            folders.get(&tool).map(|folder| folder.join(file_name))
        };
        Some(Toolbox {
            yt_dlp: program_path(ToolId::YtDlp)?,
            ffmpeg_folder: folders.get(&ToolId::Ffmpeg)?.clone(),
            deno: program_path(ToolId::Deno)?,
        })
    }

    /// Eigene Kopie vor Systemprogramm vor Neuinstallation.
    fn check_tool(self: &Arc<Self>, tool: ToolId) {
        if self.status_of(tool).update_state == UpdateState::Waiting {
            return;
        }
        self.update_status(tool, |status| {
            status.failure = None;
            if status.phase == ToolPhase::Failed {
                status.phase = ToolPhase::Checking;
            }
        });
        if let Some(own_copy) = self
            .locator
            .test_folder(tool, self.installation.bin_folder())
        {
            self.use_tool(tool, own_copy, ToolOrigin::Managed, UpdateState::Checking);
            self.update_own_copy(tool);
        } else if let Some(system_tool) = self.locator.find_on_system(tool) {
            self.check_system_tool(tool, system_tool);
        } else {
            self.install_missing(tool);
        }
    }

    /// Sucht online nach einer neueren Ausgabe und tauscht sie im Hintergrund.
    fn update_own_copy(self: &Arc<Self>, tool: ToolId) {
        let set_state = |state| self.update_status(tool, |status| status.update_state = state);
        let Ok(release) = self.find_release(tool) else {
            return set_state(UpdateState::Unreachable);
        };
        if let Some(record) = self.installation.record_of(tool) {
            if record.fingerprint == release.fingerprint() {
                return set_state(UpdateState::UpToDate);
            }
            if record.age() < tool.minimum_replace_interval() {
                return set_state(UpdateState::Sufficient);
            }
        }
        set_state(UpdateState::Downloading);
        let Ok(prepared) = self.prepare(tool, &release, false) else {
            return set_state(UpdateState::Failed);
        };
        if self.gate.is_in_use() {
            set_state(UpdateState::Waiting);
        }
        let manager = Arc::clone(self);
        self.gate
            .run_when_idle(move || match manager.activate(tool, prepared) {
                Ok(()) => manager.events.send(AppEvent::ToolUpdated(tool)),
                Err(_) => manager.update_status(tool, |status| {
                    status.update_state = UpdateState::Failed;
                }),
            });
    }

    /// Nutzt das installierte Programm. Nur ein veraltetes yt-dlp wird ersetzt.
    fn check_system_tool(self: &Arc<Self>, tool: ToolId, system_tool: FoundTool) {
        if !tool.must_be_latest() {
            return self.use_tool(
                tool,
                system_tool,
                ToolOrigin::System,
                UpdateState::Sufficient,
            );
        }
        let Ok(release) = self.find_release(tool) else {
            return self.use_tool(
                tool,
                system_tool,
                ToolOrigin::System,
                UpdateState::Unreachable,
            );
        };
        let is_current = release
            .version
            .as_deref()
            .is_none_or(|latest| compare_versions(&system_tool.version, latest).is_ge());
        if is_current {
            return self.use_tool(tool, system_tool, ToolOrigin::System, UpdateState::UpToDate);
        }
        if self.install(tool, &release).is_err() {
            // Lieber mit der alten Version weiterarbeiten als gar nicht.
            self.use_tool(tool, system_tool, ToolOrigin::System, UpdateState::Failed);
        }
    }

    fn install_missing(self: &Arc<Self>, tool: ToolId) {
        let result = self
            .find_release(tool)
            .and_then(|release| self.install(tool, &release));
        if let Err(failure) = result {
            lock(&self.folders).remove(&tool);
            self.update_status(tool, |status| {
                status.phase = ToolPhase::Failed;
                status.failure = Some(failure);
                status.percent = None;
            });
        }
    }

    /// Lädt ein Programm, während die Oberfläche den Einrichtungs-Screen zeigt.
    fn install(&self, tool: ToolId, release: &Release) -> Result<(), ToolFailure> {
        self.update_status(tool, |status| {
            status.phase = ToolPhase::Downloading;
            status.percent = Some(0);
        });
        let prepared = self.prepare(tool, release, true)?;
        self.activate(tool, prepared)
    }

    fn find_release(&self, tool: ToolId) -> Result<Release, ToolFailure> {
        self.source
            .find_latest(tool)
            .map_err(|_| ToolFailure::NoConnection)
    }

    /// Lädt, prüft die Prüfsumme, entpackt und testet. Ändert noch nichts Bestehendes.
    fn prepare(
        &self,
        tool: ToolId,
        release: &Release,
        shows_progress: bool,
    ) -> Result<PreparedTool, ToolFailure> {
        let staging_folder = self
            .installation
            .create_staging_folder()
            .map_err(|_| ToolFailure::InstallFailed)?;
        let result = self.fill_staging_folder(tool, release, &staging_folder, shows_progress);
        if result.is_err() {
            let _ = fs::remove_dir_all(&staging_folder);
        }
        result.map(|version| PreparedTool {
            staging_folder,
            version,
            record: InstallRecord::created_now(release.fingerprint()),
        })
    }

    fn fill_staging_folder(
        &self,
        tool: ToolId,
        release: &Release,
        staging_folder: &Path,
        shows_progress: bool,
    ) -> Result<String, ToolFailure> {
        let archive_path = staging_folder.join("download.tmp");
        for (index, file) in release.files.iter().enumerate() {
            let on_progress = |received: u64, total: Option<u64>| {
                if let Some(total) = total.filter(|total| shows_progress && *total > 0) {
                    let file_fraction = received as f64 / total as f64;
                    let fraction = (index as f64 + file_fraction) / release.files.len() as f64;
                    self.show_percent(tool, (fraction * 100.0).min(100.0) as u8);
                }
            };
            let sha256 = self
                .source
                .http
                .download(
                    &file.download_url,
                    &archive_path,
                    MAX_DOWNLOAD_BYTES,
                    on_progress,
                )
                .map_err(|_| ToolFailure::NoConnection)?;
            if sha256 != file.sha256 {
                return Err(ToolFailure::InstallFailed);
            }
            extract_programs(
                &archive_path,
                file.packaging,
                file.programs,
                staging_folder,
                self.platform,
            )
            .map_err(|_| ToolFailure::InstallFailed)?;
        }
        let _ = fs::remove_file(&archive_path);
        for program in tool.programs() {
            make_executable(&staging_folder.join(self.platform.program_file_name(program)))
                .map_err(|_| ToolFailure::InstallFailed)?;
        }
        self.locator
            .test_folder(tool, staging_folder)
            .map(|found| found.version)
            .ok_or(ToolFailure::InstallFailed)
    }

    /// Setzt ein getestetes Programm ein.
    fn activate(&self, tool: ToolId, prepared: PreparedTool) -> Result<(), ToolFailure> {
        self.installation
            .swap_in(tool, &prepared.staging_folder, prepared.record)
            .map_err(|_| ToolFailure::InstallFailed)?;
        let own_copy = FoundTool {
            folder: self.installation.bin_folder().to_path_buf(),
            version: prepared.version,
        };
        self.use_tool(tool, own_copy, ToolOrigin::Managed, UpdateState::UpToDate);
        Ok(())
    }

    fn use_tool(
        &self,
        tool: ToolId,
        found: FoundTool,
        origin: ToolOrigin,
        update_state: UpdateState,
    ) {
        lock(&self.folders).insert(tool, found.folder);
        self.update_status(tool, |status| {
            *status = ToolStatus {
                phase: ToolPhase::Ready,
                version: Some(found.version),
                origin: Some(origin),
                update_state,
                ..ToolStatus::unchecked(tool)
            };
        });
    }

    fn status_of(&self, tool: ToolId) -> ToolStatus {
        lock(&self.statuses)
            .get(&tool)
            .cloned()
            .unwrap_or_else(|| ToolStatus::unchecked(tool))
    }

    fn show_percent(&self, tool: ToolId, percent: u8) {
        if self.status_of(tool).percent != Some(percent) {
            self.update_status(tool, |status| status.percent = Some(percent));
        }
    }

    /// Ändert einen Status und meldet den neuen Stand.
    fn update_status(&self, tool: ToolId, change: impl FnOnce(&mut ToolStatus)) {
        let snapshot: Vec<_> = {
            let mut statuses = lock(&self.statuses);
            change(
                statuses
                    .entry(tool)
                    .or_insert_with(|| ToolStatus::unchecked(tool)),
            );
            statuses.values().cloned().collect()
        };
        self.events.send(AppEvent::ToolsChanged(snapshot));
    }
}

#[cfg(test)]
mod tests;
