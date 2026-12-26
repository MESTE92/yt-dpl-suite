//! Baut alle Teile zusammen, die während der Laufzeit gebraucht werden.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::events::EventSink;
use crate::process::ProcessSupervisor;
use crate::queue::manager::DownloadManager;
use crate::settings::{Settings, SettingsStore};
use crate::tools::installation::ToolInstallation;
use crate::tools::locate::{ToolLocator, system_program_folders};
use crate::tools::manager::ToolManager;
use crate::tools::platform::Platform;
use crate::tools::release::ReleaseSource;

/// Ordner, die das Betriebssystem der App zuweist.
pub struct AppFolders {
    pub data: PathBuf,
    pub downloads: PathBuf,
    pub home: PathBuf,
}

/// Gemeinsamer Zustand für alle Befehle der Oberfläche.
pub struct AppState {
    pub supervisor: Arc<ProcessSupervisor>,
    pub settings: SettingsStore,
    pub default_settings: Settings,
    pub tools: Arc<ToolManager>,
    pub downloads: Arc<DownloadManager>,
    pub environment: Vec<(OsString, OsString)>,
    pub home_folder: PathBuf,
}

impl AppState {
    /// Lädt gespeicherte Daten und bereitet die Dienste vor.
    pub fn create(folders: AppFolders, events: Arc<dyn EventSink>) -> io::Result<Self> {
        let default_settings = Settings::defaults(
            folders.downloads.join("yt-dpl-suite"),
            sys_locale::get_locale().as_deref(),
        );
        let environment = prepare_temporary_folder(&folders.data.join("temp"))?;
        let platform = Platform::current();
        let supervisor = Arc::new(ProcessSupervisor::default());
        let locator = ToolLocator::new(
            Arc::clone(&supervisor),
            platform,
            system_program_folders(),
            environment.clone(),
        );
        let tools = Arc::new(ToolManager::new(
            locator,
            ReleaseSource::official(platform),
            ToolInstallation::open(folders.data.join("bin"), platform),
            platform,
            Arc::clone(&events),
        ));
        let downloads = Arc::new(DownloadManager::open(
            folders.data.join("library.json"),
            Arc::clone(&supervisor),
            Arc::clone(&tools),
            events,
            environment.clone(),
        ));
        Ok(Self {
            settings: SettingsStore::open(
                folders.data.join("settings.json"),
                default_settings.clone(),
            ),
            supervisor,
            default_settings,
            tools,
            downloads,
            environment,
            home_folder: folders.home,
        })
    }

    /// Stoppt beim Schließen alle Downloads und Programme.
    pub fn shut_down(&self) {
        self.downloads.shut_down();
        self.supervisor.shut_down();
    }
}

/// yt-dlp entpackt sich in einen Temp-Ordner. Ein eigener lässt sich sicher leeren.
fn prepare_temporary_folder(folder: &Path) -> io::Result<Vec<(OsString, OsString)>> {
    let _ = fs::remove_dir_all(folder);
    fs::create_dir_all(folder)?;
    Ok(["TMPDIR", "TEMP", "TMP"]
        .map(|name| (name.into(), folder.into()))
        .into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::RecordingSink;

    #[test]
    fn temporary_leftovers_are_removed_on_start() {
        let folder = tempfile::tempdir().unwrap();
        let leftover = folder.path().join("temp").join("_MEI123");
        fs::create_dir_all(&leftover).unwrap();
        let state = AppState::create(
            AppFolders {
                data: folder.path().into(),
                downloads: folder.path().join("Downloads"),
                home: folder.path().into(),
            },
            Arc::new(RecordingSink::default()),
        )
        .unwrap();
        assert!(!leftover.exists());
        assert_eq!(state.environment[0].1, folder.path().join("temp"));
        let expected_folder = folder.path().join("Downloads").join("yt-dpl-suite");
        assert_eq!(state.settings.current().download_folder, expected_folder);
    }
}
