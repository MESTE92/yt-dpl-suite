//! Sucht Programme im App-Ordner und auf dem System und testet sie.

use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use super::catalog::ToolId;
use super::platform::Platform;
use super::version::{compare_versions, parse_version_output};
use crate::process::{ProcessRequest, ProcessSupervisor};

/// Großzügig, weil Virenscanner den ersten Start stark bremsen können.
const VERSION_TIMEOUT: Duration = Duration::from_secs(90);

/// Ein funktionierendes Programm mit Ordner und Version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundTool {
    pub folder: PathBuf,
    pub version: String,
}

/// Prüft Programme, indem es ihren Versionsbefehl startet.
pub struct ToolLocator {
    supervisor: Arc<ProcessSupervisor>,
    platform: Platform,
    system_folders: Vec<PathBuf>,
    environment: Vec<(OsString, OsString)>,
}

impl ToolLocator {
    pub fn new(
        supervisor: Arc<ProcessSupervisor>,
        platform: Platform,
        system_folders: Vec<PathBuf>,
        environment: Vec<(OsString, OsString)>,
    ) -> Self {
        Self {
            supervisor,
            platform,
            system_folders,
            environment,
        }
    }

    /// Liefert die Version, wenn alle Dateien da sind und wirklich starten.
    pub fn test_folder(&self, tool: ToolId, folder: &Path) -> Option<FoundTool> {
        let mut versions = tool.programs().iter().map(|program| {
            let path = folder.join(self.platform.program_file_name(program));
            path.is_file()
                .then(|| self.read_version(tool, program, path))
                .flatten()
        });
        let version = versions.next()??;
        versions.all(|other| other.is_some()).then(|| FoundTool {
            folder: folder.to_path_buf(),
            version,
        })
    }

    /// Sucht das erste Programm auf dem System, das neu genug ist.
    pub fn find_on_system(&self, tool: ToolId) -> Option<FoundTool> {
        self.system_folders
            .iter()
            .filter_map(|folder| self.test_folder(tool, folder))
            .find(|found| {
                tool.minimum_version()
                    .is_none_or(|minimum| compare_versions(&found.version, minimum).is_ge())
            })
    }

    fn read_version(&self, tool: ToolId, program: &str, path: PathBuf) -> Option<String> {
        let request = ProcessRequest {
            program: path,
            arguments: vec![tool.version_argument().into()],
            environment: self.environment.clone(),
            ..Default::default()
        };
        let output = self.supervisor.run(&request, VERSION_TIMEOUT).ok()?;
        output
            .is_success
            .then(|| parse_version_output(tool, program, &output.standard_output))
            .flatten()
    }
}

/// Alle Ordner aus `PATH`, auf dem Mac zusätzlich die von Homebrew.
pub fn system_program_folders() -> Vec<PathBuf> {
    let search_path = env::var_os("PATH").unwrap_or_default();
    let extra_folders: &[&str] = if cfg!(target_os = "macos") {
        &["/opt/homebrew/bin", "/usr/local/bin"]
    } else {
        &[]
    };
    let mut folders = Vec::new();
    for folder in env::split_paths(&search_path).chain(extra_folders.iter().map(PathBuf::from)) {
        // Relative Einträge könnten auf fremde Dateien im aktuellen Ordner zeigen.
        if folder.is_absolute() && !folders.contains(&folder) {
            folders.push(folder);
        }
    }
    folders
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{install_fake_tool, set_fake_version};

    fn locator(system_folders: Vec<PathBuf>) -> ToolLocator {
        ToolLocator::new(
            Arc::new(ProcessSupervisor::default()),
            Platform::current(),
            system_folders,
            Vec::new(),
        )
    }

    #[test]
    fn ffmpeg_needs_both_programs() {
        let folder = tempfile::tempdir().unwrap();
        install_fake_tool(folder.path(), "ffmpeg");
        assert_eq!(
            locator(vec![]).test_folder(ToolId::Ffmpeg, folder.path()),
            None
        );
        install_fake_tool(folder.path(), "ffprobe");
        let found = locator(vec![])
            .test_folder(ToolId::Ffmpeg, folder.path())
            .unwrap();
        assert_eq!(found.version, "9.1");
    }

    #[test]
    fn outdated_deno_is_skipped_for_a_newer_one() {
        let (old_folder, new_folder) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        for folder in [&old_folder, &new_folder] {
            install_fake_tool(folder.path(), "deno");
        }
        set_fake_version(old_folder.path(), "deno", "1.46.3");
        let folders = vec![old_folder.path().into(), new_folder.path().into()];
        let found = locator(folders).find_on_system(ToolId::Deno).unwrap();
        assert_eq!(found.folder, new_folder.path());

        let only_old = locator(vec![old_folder.path().into()]);
        assert_eq!(only_old.find_on_system(ToolId::Deno), None);
    }

    #[test]
    fn files_that_do_not_start_are_ignored() {
        let folder = tempfile::tempdir().unwrap();
        let file_name = Platform::current().program_file_name("deno");
        std::fs::write(folder.path().join(file_name), "kein Programm").unwrap();
        assert_eq!(
            locator(vec![]).test_folder(ToolId::Deno, folder.path()),
            None
        );
    }

    #[test]
    fn search_folders_are_absolute() {
        assert!(
            system_program_folders()
                .iter()
                .all(|folder| folder.is_absolute())
        );
    }
}
