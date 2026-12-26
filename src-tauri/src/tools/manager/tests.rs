use super::*;
use crate::process::ProcessSupervisor;
use crate::test_support::{
    RecordingSink, TestServer, fake_tool_path, install_fake_tool, set_fake_version, wait_until,
    zip_with,
};
use crate::tools::platform::{Architecture, OperatingSystem};
use sha2::{Digest, Sha256};
use tempfile::TempDir;

/// Baut einen kompletten Rechner nach: App-Ordner, Systemordner und Download-Server.
struct Workbench {
    folder: TempDir,
    server: TestServer,
    events: Arc<RecordingSink>,
}

impl Workbench {
    fn new() -> Self {
        Self {
            folder: tempfile::tempdir().unwrap(),
            server: TestServer::start([]),
            events: Arc::default(),
        }
    }

    fn bin_folder(&self) -> PathBuf {
        self.folder.path().join("bin")
    }

    fn system_folder(&self) -> PathBuf {
        self.folder.path().join("system")
    }

    /// Startet die App neu mit den vorhandenen Ordnern.
    fn start_manager(&self) -> Arc<ToolManager> {
        self.start_manager_with_server(&self.server.url(""))
    }

    fn start_manager_with_server(&self, server_url: &str) -> Arc<ToolManager> {
        let platform = Platform::current();
        let locator = ToolLocator::new(
            Arc::new(ProcessSupervisor::default()),
            platform,
            vec![self.system_folder()],
            Vec::new(),
        );
        Arc::new(ToolManager::new(
            locator,
            ReleaseSource::for_local_tests(server_url, platform),
            ToolInstallation::open(self.bin_folder(), platform),
            platform,
            Arc::clone(&self.events) as Arc<dyn EventSink>,
        ))
    }

    fn install_on_system(&self, programs: &[&str]) {
        for program in programs {
            install_fake_tool(&self.system_folder(), program);
        }
    }

    /// Veröffentlicht alle drei Programme. `edition` ändert nur die Prüfsummen.
    fn publish_all(&self, edition: &str) {
        self.publish_yt_dlp("2026.12.12", None);
        self.publish_deno(edition);
        self.publish_ffmpeg(edition);
    }

    fn publish_yt_dlp(&self, version: &str, wrong_checksum: Option<&str>) {
        let program = if cfg!(target_os = "macos") {
            let content = std::fs::read(fake_tool_path()).unwrap();
            zip_with(&[("yt-dlp_macos", &content), ("_internal/lib.txt", b"x")])
        } else {
            std::fs::read(fake_tool_path()).unwrap()
        };
        let checksum = wrong_checksum.map_or_else(|| sha256_of(&program), str::to_owned);
        let file_name = match Platform::current().system {
            OperatingSystem::Windows => "yt-dlp.exe",
            OperatingSystem::MacOs => "yt-dlp_macos.zip",
            OperatingSystem::Linux => match Platform::current().architecture {
                Architecture::X64 => "yt-dlp_linux",
                Architecture::Arm64 => "yt-dlp_linux_aarch64",
            },
        };
        let folder = format!("/yt-dlp/yt-dlp/releases/download/{version}");
        self.server.add_redirect(
            "/yt-dlp/yt-dlp/releases/latest",
            &format!("https://github.com/yt-dlp/yt-dlp/releases/tag/{version}"),
        );
        self.server.add_file(
            &format!("{folder}/SHA2-256SUMS"),
            format!("{checksum}  {file_name}\n").into_bytes(),
        );
        self.server
            .add_file(&format!("{folder}/{file_name}"), program);
    }

    fn publish_deno(&self, edition: &str) {
        let platform = Platform::current();
        let architecture = match platform.architecture {
            Architecture::X64 => "x86_64",
            Architecture::Arm64 => "aarch64",
        };
        let system = match platform.system {
            OperatingSystem::Windows => "pc-windows-msvc",
            OperatingSystem::MacOs => "apple-darwin",
            OperatingSystem::Linux => "unknown-linux-gnu",
        };
        let archive = archive_with(&["deno"], edition);
        let path =
            format!("/denoland/deno/releases/download/v2.9.10/deno-{architecture}-{system}.zip");
        self.server.add_redirect(
            "/denoland/deno/releases/latest",
            "https://github.com/denoland/deno/releases/tag/v2.9.10",
        );
        self.server.add_file(
            &format!("{path}.sha256sum"),
            sha256_of(&archive).into_bytes(),
        );
        self.server.add_file(&path, archive);
    }

    #[cfg(target_os = "macos")]
    fn publish_ffmpeg(&self, edition: &str) {
        let architecture = match Platform::current().architecture {
            Architecture::Arm64 => "arm64",
            Architecture::X64 => "amd64",
        };
        for program in ["ffmpeg", "ffprobe"] {
            let archive = archive_with(&[program], edition);
            let path = format!("/download/{program}.zip");
            self.server.add_redirect(
                &format!("/redirect/latest/macos/{architecture}/release/{program}.zip"),
                &path,
            );
            self.server
                .add_file(&format!("{path}.sha256"), sha256_of(&archive).into_bytes());
            self.server.add_file(&path, archive);
        }
    }

    #[cfg(not(target_os = "macos"))]
    fn publish_ffmpeg(&self, edition: &str) {
        let is_arm = Platform::current().architecture == Architecture::Arm64;
        let (file_name, archive) = if cfg!(windows) {
            let name = if is_arm { "winarm64" } else { "win64" };
            (
                format!("ffmpeg-master-latest-{name}-gpl.zip"),
                archive_with(&["ffmpeg", "ffprobe"], edition),
            )
        } else {
            let name = if is_arm { "linuxarm64" } else { "linux64" };
            (
                format!("ffmpeg-master-latest-{name}-gpl.tar.xz"),
                tar_xz_with(&["ffmpeg", "ffprobe"], edition),
            )
        };
        let folder = "/yt-dlp/FFmpeg-Builds/releases/download/latest";
        self.server.add_file(
            &format!("{folder}/checksums.sha256"),
            format!("{}  {file_name}\n", sha256_of(&archive)).into_bytes(),
        );
        self.server
            .add_file(&format!("{folder}/{file_name}"), archive);
    }
}

fn sha256_of(content: &[u8]) -> String {
    Sha256::digest(content)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// ZIP mit Ersatzprogrammen. Die Notiz macht jede Ausgabe einzigartig.
fn archive_with(programs: &[&str], edition: &str) -> Vec<u8> {
    let program_content = std::fs::read(fake_tool_path()).unwrap();
    let names: Vec<String> = programs
        .iter()
        .map(|program| {
            format!(
                "build/bin/{}",
                Platform::current().program_file_name(program)
            )
        })
        .collect();
    let mut files: Vec<(&str, &[u8])> = vec![("notiz.txt", edition.as_bytes())];
    files.extend(
        names
            .iter()
            .map(|name| (name.as_str(), program_content.as_slice())),
    );
    zip_with(&files)
}

#[cfg(target_os = "linux")]
fn tar_xz_with(programs: &[&str], edition: &str) -> Vec<u8> {
    use std::io::Write;
    let program_content = std::fs::read(fake_tool_path()).unwrap();
    let mut builder = tar::Builder::new(Vec::new());
    let mut append = |name: &str, content: &[u8]| {
        let mut header = tar::Header::new_gnu();
        header.set_size(content.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        builder.append_data(&mut header, name, content).unwrap();
    };
    append("notiz.txt", edition.as_bytes());
    for program in programs {
        append(&format!("build/bin/{program}"), &program_content);
    }
    let mut encoder = liblzma::write::XzEncoder::new(Vec::new(), 1);
    encoder.write_all(&builder.into_inner().unwrap()).unwrap();
    encoder.finish().unwrap()
}

#[cfg(windows)]
fn tar_xz_with(_programs: &[&str], _edition: &str) -> Vec<u8> {
    unreachable!("Windows nutzt ZIP-Archive")
}

fn updated_tools(events: &RecordingSink) -> Vec<ToolId> {
    events
        .all()
        .into_iter()
        .filter_map(|event| match event {
            AppEvent::ToolUpdated(tool) => Some(tool),
            _ => None,
        })
        .collect()
}

/// Lässt eine Installation älter wirken, als sie ist.
fn backdate_installation(workbench: &Workbench, tool: ToolId, days: u64) {
    let path = workbench.bin_folder().join("installed.json");
    let mut records: BTreeMap<ToolId, InstallRecord> = crate::storage::load_json(&path).unwrap();
    records.get_mut(&tool).unwrap().installed_at_seconds -= days * 24 * 60 * 60;
    crate::storage::save_json(&path, &records).unwrap();
}

#[test]
fn empty_computer_is_ready_after_the_first_start() {
    let workbench = Workbench::new();
    workbench.publish_all("a");
    let manager = workbench.start_manager();
    manager.check_all();

    for status in manager.statuses() {
        assert_eq!(status.phase, ToolPhase::Ready, "{status:?}");
        assert_eq!(status.origin, Some(ToolOrigin::Managed));
        assert!(status.version.is_some());
    }
    let toolbox = manager.wait_for_toolbox().unwrap();
    assert!(toolbox.yt_dlp.starts_with(workbench.bin_folder()));
    assert_eq!(toolbox.ffmpeg_folder, workbench.bin_folder());
    // Der erste Einbau ist kein Update und braucht keinen Hinweis.
    assert_eq!(updated_tools(&workbench.events), vec![]);
}

#[test]
fn installed_programs_are_used_and_never_changed() {
    let workbench = Workbench::new();
    workbench.publish_all("a");
    workbench.install_on_system(&["yt-dlp", "ffmpeg", "ffprobe", "deno"]);
    let manager = workbench.start_manager();
    manager.check_all();

    assert!(
        manager
            .statuses()
            .iter()
            .all(|status| status.origin == Some(ToolOrigin::System))
    );
    assert_eq!(
        std::fs::read_dir(workbench.system_folder())
            .unwrap()
            .count(),
        4
    );
    assert!(!workbench.bin_folder().join("installed.json").exists());
}

#[test]
fn outdated_system_yt_dlp_is_replaced_by_an_own_copy() {
    let workbench = Workbench::new();
    workbench.publish_all("a");
    workbench.install_on_system(&["yt-dlp", "ffmpeg", "ffprobe", "deno"]);
    set_fake_version(&workbench.system_folder(), "yt-dlp", "2025.01.01");
    let manager = workbench.start_manager();
    manager.check_all();

    let status = manager.status_of(ToolId::YtDlp);
    assert_eq!(status.origin, Some(ToolOrigin::Managed));
    assert_eq!(status.version.as_deref(), Some("2026.12.12"));
    assert_eq!(
        manager.status_of(ToolId::Deno).origin,
        Some(ToolOrigin::System)
    );
}

#[test]
fn offline_start_works_with_existing_programs() {
    let workbench = Workbench::new();
    workbench.install_on_system(&["yt-dlp", "ffmpeg", "ffprobe", "deno"]);
    set_fake_version(&workbench.system_folder(), "yt-dlp", "2025.01.01");
    let manager = workbench.start_manager_with_server("http://127.0.0.1:9");
    manager.check_all();

    assert!(manager.wait_for_toolbox().is_ok());
    let status = manager.status_of(ToolId::YtDlp);
    assert_eq!(status.phase, ToolPhase::Ready);
    assert_eq!(status.update_state, UpdateState::Unreachable);
}

#[test]
fn offline_start_without_programs_fails_and_can_be_repeated() {
    let workbench = Workbench::new();
    let manager = workbench.start_manager();
    manager.check_all();
    for status in manager.statuses() {
        assert_eq!(status.phase, ToolPhase::Failed);
        assert_eq!(status.failure, Some(ToolFailure::NoConnection));
    }
    assert!(matches!(
        manager.wait_for_toolbox(),
        Err(AppError::ToolsMissing)
    ));

    workbench.publish_all("a");
    manager.check_all();
    assert!(manager.wait_for_toolbox().is_ok());
}

#[test]
fn wrong_checksum_never_reaches_the_program_folder() {
    let workbench = Workbench::new();
    workbench.publish_all("a");
    workbench.publish_yt_dlp("2026.12.12", Some(&"0".repeat(64)));
    let manager = workbench.start_manager();
    manager.check_all();

    let status = manager.status_of(ToolId::YtDlp);
    assert_eq!(status.phase, ToolPhase::Failed);
    assert_eq!(status.failure, Some(ToolFailure::InstallFailed));
    let program = Platform::current().program_file_name("yt-dlp");
    assert!(!workbench.bin_folder().join(program).exists());
}

#[test]
fn wrong_checksum_during_update_keeps_the_old_version() {
    let workbench = Workbench::new();
    workbench.publish_all("a");
    workbench.start_manager().check_all();
    let record_before = ToolInstallation::open(workbench.bin_folder(), Platform::current())
        .record_of(ToolId::YtDlp);

    workbench.publish_yt_dlp("2026.12.20", Some(&"0".repeat(64)));
    let manager = workbench.start_manager();
    manager.check_all();
    let status = manager.status_of(ToolId::YtDlp);
    assert_eq!(status.phase, ToolPhase::Ready);
    assert_eq!(status.update_state, UpdateState::Failed);
    assert_eq!(manager.installation.record_of(ToolId::YtDlp), record_before);
}

#[test]
fn every_start_looks_for_updates() {
    let workbench = Workbench::new();
    workbench.publish_all("a");
    workbench.start_manager().check_all();
    workbench.publish_deno("b");
    let manager = workbench.start_manager();
    manager.check_all();
    assert_eq!(updated_tools(&workbench.events), vec![ToolId::Deno]);
    assert_eq!(
        manager.status_of(ToolId::Deno).update_state,
        UpdateState::UpToDate
    );
}

#[test]
fn ffmpeg_is_replaced_at_most_every_thirty_days() {
    let workbench = Workbench::new();
    workbench.publish_all("a");
    workbench.start_manager().check_all();
    workbench.publish_ffmpeg("b");

    backdate_installation(&workbench, ToolId::Ffmpeg, 29);
    workbench.start_manager().check_all();
    assert_eq!(updated_tools(&workbench.events), vec![]);

    backdate_installation(&workbench, ToolId::Ffmpeg, 2);
    workbench.start_manager().check_all();
    assert_eq!(updated_tools(&workbench.events), vec![ToolId::Ffmpeg]);
}

#[test]
fn update_waits_for_running_downloads() {
    let workbench = Workbench::new();
    workbench.publish_all("a");
    workbench.start_manager().check_all();
    workbench.publish_deno("b");

    let manager = workbench.start_manager();
    let running_download = manager.gate.enter();
    manager.check_all();
    assert_eq!(
        manager.status_of(ToolId::Deno).update_state,
        UpdateState::Waiting
    );
    assert_eq!(updated_tools(&workbench.events), vec![]);

    drop(running_download);
    wait_until("Austausch", || {
        updated_tools(&workbench.events) == vec![ToolId::Deno]
    });
    assert_eq!(
        manager.status_of(ToolId::Deno).update_state,
        UpdateState::UpToDate
    );
}

#[test]
fn incomplete_system_yt_dlp_can_be_replaced_on_demand() {
    let workbench = Workbench::new();
    workbench.publish_all("a");
    workbench.install_on_system(&["yt-dlp", "ffmpeg", "ffprobe", "deno"]);
    let manager = workbench.start_manager();
    manager.check_all();
    assert!(manager.replace_system_yt_dlp());
    assert_eq!(
        manager.status_of(ToolId::YtDlp).origin,
        Some(ToolOrigin::Managed)
    );
}

#[test]
fn damaged_own_copy_is_repaired() {
    let workbench = Workbench::new();
    workbench.publish_all("a");
    workbench.start_manager().check_all();
    let program = Platform::current().program_file_name("deno");
    std::fs::write(workbench.bin_folder().join(program), "kaputt").unwrap();
    let manager = workbench.start_manager();
    manager.check_all();
    assert_eq!(manager.status_of(ToolId::Deno).phase, ToolPhase::Ready);
}
