//! Verwaltet die eigenen Kopien im App-Ordner und tauscht sie sicher aus.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::catalog::ToolId;
use super::platform::Platform;
use crate::storage::{load_json, save_json};
use crate::sync::lock;

const STAGING_FOLDER_NAME: &str = ".staging";
const BACKUP_SUFFIX: &str = ".old";

/// Merkt sich, welche Ausgabe wann installiert wurde.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallRecord {
    pub fingerprint: String,
    pub installed_at_seconds: u64,
}

impl InstallRecord {
    pub fn created_now(fingerprint: String) -> Self {
        Self {
            fingerprint,
            installed_at_seconds: seconds_since_epoch(),
        }
    }

    /// Alter der Installation. Eine verstellte Uhr zählt als „gerade eben“.
    pub fn age(&self) -> Duration {
        Duration::from_secs(seconds_since_epoch().saturating_sub(self.installed_at_seconds))
    }
}

/// Der `bin`-Ordner der App.
pub struct ToolInstallation {
    bin_folder: PathBuf,
    platform: Platform,
    records: Mutex<BTreeMap<ToolId, InstallRecord>>,
}

impl ToolInstallation {
    /// Öffnet den Ordner und räumt Reste eines abgebrochenen Austauschs auf.
    pub fn open(bin_folder: PathBuf, platform: Platform) -> Self {
        let records = load_json(&bin_folder.join("installed.json")).unwrap_or_default();
        let installation = Self {
            bin_folder,
            platform,
            records: Mutex::new(records),
        };
        installation.recover_interrupted_swap();
        installation
    }

    pub fn bin_folder(&self) -> &Path {
        &self.bin_folder
    }

    pub fn record_of(&self, tool: ToolId) -> Option<InstallRecord> {
        lock(&self.records).get(&tool).cloned()
    }

    /// Legt einen leeren Ordner zum Laden und Testen an.
    pub fn create_staging_folder(&self) -> io::Result<PathBuf> {
        let folder = self
            .bin_folder
            .join(STAGING_FOLDER_NAME)
            .join(Uuid::new_v4().to_string());
        fs::create_dir_all(&folder)?;
        Ok(folder)
    }

    /// Ersetzt die alten Dateien. Klappt ein Schritt nicht, kommen alle alten zurück.
    pub fn swap_in(
        &self,
        tool: ToolId,
        staging_folder: &Path,
        record: InstallRecord,
    ) -> io::Result<()> {
        let mut records = lock(&self.records);
        let mut swapped: Vec<PathBuf> = Vec::new();
        for file_name in self.parts_to_swap(tool, staging_folder) {
            let target = self.bin_folder.join(&file_name);
            let swap_result = replace_with_backup(&staging_folder.join(&file_name), &target);
            if let Err(error) = swap_result {
                swapped.iter().for_each(|path| restore_backup(path));
                return Err(error);
            }
            swapped.push(target);
        }
        for target in &swapped {
            remove_any(&backup_path(target));
        }
        let _ = fs::remove_dir_all(staging_folder);
        records.insert(tool, record);
        save_json(&self.bin_folder.join("installed.json"), &*records)
    }

    /// Alle Programmdateien und, falls mitgeliefert, der Zusatzordner.
    fn parts_to_swap(&self, tool: ToolId, staging_folder: &Path) -> Vec<String> {
        let companion_folder = tool
            .companion_folder()
            .filter(|folder| staging_folder.join(folder).is_dir())
            .map(str::to_owned);
        tool.programs()
            .iter()
            .map(|program| self.platform.program_file_name(program))
            .chain(companion_folder)
            .collect()
    }

    /// Stellt nach einem Absturz die gesicherten Dateien wieder her.
    fn recover_interrupted_swap(&self) {
        let _ = fs::remove_dir_all(self.bin_folder.join(STAGING_FOLDER_NAME));
        let program_names = ToolId::ALL
            .iter()
            .flat_map(|tool| tool.programs())
            .map(|program| self.platform.program_file_name(program));
        let companion_folders = ToolId::ALL
            .iter()
            .filter_map(|tool| tool.companion_folder().map(str::to_owned));
        for name in program_names.chain(companion_folders) {
            let target = self.bin_folder.join(name);
            if backup_path(&target).exists() {
                restore_backup(&target);
            }
        }
    }
}

/// Macht eine Datei unter macOS und Linux ausführbar.
pub fn make_executable(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    }
    #[cfg(not(unix))]
    fs::metadata(path)?;
    Ok(())
}

fn replace_with_backup(source: &Path, target: &Path) -> io::Result<()> {
    if target.exists() {
        fs::rename(target, backup_path(target))?;
    }
    fs::rename(source, target).inspect_err(|_| restore_backup(target))
}

/// Holt die alte Datei zurück. Gab es keine, verschwindet die neue.
fn restore_backup(target: &Path) {
    remove_any(target);
    let _ = fs::rename(backup_path(target), target);
}

/// Löscht eine Datei oder einen Ordner, falls vorhanden.
fn remove_any(path: &Path) {
    let _ = if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
}

fn backup_path(target: &Path) -> PathBuf {
    let mut path = target.as_os_str().to_owned();
    path.push(BACKUP_SUFFIX);
    path.into()
}

fn seconds_since_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_programs(folder: &Path, programs: &[&str], content: &str) {
        for program in programs {
            let file_name = Platform::current().program_file_name(program);
            fs::write(folder.join(file_name), content).unwrap();
        }
    }

    fn read_program(folder: &Path, program: &str) -> String {
        fs::read_to_string(folder.join(Platform::current().program_file_name(program))).unwrap()
    }

    fn open(folder: &Path) -> ToolInstallation {
        ToolInstallation::open(folder.to_path_buf(), Platform::current())
    }

    #[test]
    fn swap_replaces_files_and_remembers_the_release() {
        let folder = tempfile::tempdir().unwrap();
        write_programs(folder.path(), &["ffmpeg", "ffprobe"], "alt");
        let installation = open(folder.path());
        let staging = installation.create_staging_folder().unwrap();
        write_programs(&staging, &["ffmpeg", "ffprobe"], "neu");
        let record = InstallRecord::created_now("abc".into());
        installation
            .swap_in(ToolId::Ffmpeg, &staging, record.clone())
            .unwrap();

        assert_eq!(read_program(folder.path(), "ffmpeg"), "neu");
        assert_eq!(read_program(folder.path(), "ffprobe"), "neu");
        assert!(!staging.exists());
        assert_eq!(open(folder.path()).record_of(ToolId::Ffmpeg), Some(record));
    }

    #[test]
    fn failed_swap_restores_every_old_file() {
        let folder = tempfile::tempdir().unwrap();
        write_programs(folder.path(), &["ffmpeg", "ffprobe"], "alt");
        let installation = open(folder.path());
        let staging = installation.create_staging_folder().unwrap();
        // ffprobe fehlt absichtlich, der zweite Schritt scheitert also.
        write_programs(&staging, &["ffmpeg"], "neu");
        let record = InstallRecord::created_now("abc".into());
        assert!(
            installation
                .swap_in(ToolId::Ffmpeg, &staging, record)
                .is_err()
        );

        assert_eq!(read_program(folder.path(), "ffmpeg"), "alt");
        assert_eq!(read_program(folder.path(), "ffprobe"), "alt");
        assert_eq!(installation.record_of(ToolId::Ffmpeg), None);
    }

    #[test]
    fn companion_folder_is_swapped_and_restored_too() {
        let folder = tempfile::tempdir().unwrap();
        let installation = open(folder.path());
        let library = folder.path().join("_internal").join("lib.so");
        let install = |content: &str, is_complete: bool| {
            let staging = installation.create_staging_folder().unwrap();
            fs::create_dir(staging.join("_internal")).unwrap();
            fs::write(staging.join("_internal").join("lib.so"), content).unwrap();
            if is_complete {
                write_programs(&staging, &["yt-dlp"], content);
            }
            let record = InstallRecord::created_now(content.into());
            installation.swap_in(ToolId::YtDlp, &staging, record)
        };
        install("alt", true).unwrap();
        install("neu", true).unwrap();
        assert_eq!(fs::read_to_string(&library).unwrap(), "neu");
        assert!(!folder.path().join("_internal.old").exists());

        assert!(install("kaputt", false).is_err());
        assert_eq!(fs::read_to_string(&library).unwrap(), "neu");
        assert_eq!(read_program(folder.path(), "yt-dlp"), "neu");
    }

    #[test]
    fn crash_during_swap_is_repaired_on_next_start() {
        let folder = tempfile::tempdir().unwrap();
        let target = folder
            .path()
            .join(Platform::current().program_file_name("deno"));
        fs::write(backup_path(&target), "alt").unwrap();
        fs::create_dir_all(folder.path().join(STAGING_FOLDER_NAME).join("rest")).unwrap();
        open(folder.path());
        assert_eq!(fs::read_to_string(&target).unwrap(), "alt");
        assert!(!folder.path().join(STAGING_FOLDER_NAME).exists());
    }

    #[test]
    fn age_survives_a_clock_in_the_future() {
        let record = InstallRecord {
            fingerprint: String::new(),
            installed_at_seconds: u64::MAX,
        };
        assert_eq!(record.age(), Duration::ZERO);
    }
}
