use super::*;
use crate::downloader::format::{AudioPreset, VideoPreset};
use crate::test_support::{
    RecordingSink, TestServer, install_fake_tool, publish_yt_dlp, wait_until,
};
use crate::tools::installation::ToolInstallation;
use crate::tools::locate::ToolLocator;
use crate::tools::platform::Platform;
use crate::tools::release::ReleaseSource;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

/// App mit Ersatzprogrammen und eigenem Download-Ordner.
struct TestApp {
    folder: TempDir,
    events: Arc<RecordingSink>,
    supervisor: Arc<ProcessSupervisor>,
    manager: Arc<DownloadManager>,
}

impl TestApp {
    fn start() -> Self {
        let folder = tempfile::tempdir().unwrap();
        for program in ["yt-dlp", "ffmpeg", "ffprobe", "deno"] {
            install_fake_tool(&folder.path().join("system"), program);
        }
        Self::start_in(folder)
    }

    /// Port 9 ist nicht erreichbar, die meisten Tests brauchen kein Netz.
    fn start_in(folder: TempDir) -> Self {
        Self::start_with_server(folder, "http://127.0.0.1:9")
    }

    fn start_with_server(folder: TempDir, server_url: &str) -> Self {
        let platform = Platform::current();
        let events = Arc::new(RecordingSink::default());
        let sink = Arc::clone(&events) as Arc<dyn EventSink>;
        let supervisor = Arc::new(ProcessSupervisor::default());
        let locator = ToolLocator::new(
            Arc::clone(&supervisor),
            platform,
            vec![folder.path().join("system")],
            vec![],
        );
        let tools = Arc::new(ToolManager::new(
            locator,
            ReleaseSource::for_local_tests(server_url, platform),
            ToolInstallation::open(folder.path().join("bin"), platform),
            platform,
            Arc::clone(&sink),
        ));
        tools.check_all();
        let manager = Arc::new(DownloadManager::open(
            folder.path().join("library.json"),
            Arc::clone(&supervisor),
            tools,
            sink,
            vec![],
        ));
        Self {
            folder,
            events,
            supervisor,
            manager,
        }
    }

    /// Beendet die App und startet sie mit denselben Daten neu.
    fn restart(self) -> Self {
        self.manager.shut_down();
        self.supervisor.shut_down();
        Self::start_in(self.folder)
    }

    fn downloads(&self) -> PathBuf {
        self.folder.path().join("Downloads")
    }

    /// Reiht einen Download ein. Der Link steuert das Ersatzprogramm.
    fn enqueue(&self, behavior: &str, file_name: &str) -> String {
        self.manager.enqueue(NewDownload {
            link: VideoLink::parse(&format!("https://example.com/{behavior}")).unwrap(),
            file_name: file_name.into(),
            format: DownloadFormat::Audio(AudioPreset::Mp3),
            folder: self.downloads(),
        });
        self.manager.snapshot().queue.last().unwrap().id.clone()
    }

    fn status_of(&self, id: &str) -> Option<DownloadStatus> {
        let snapshot = self.manager.snapshot();
        snapshot
            .queue
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| entry.status)
    }

    fn percent_of(&self, id: &str) -> f64 {
        let snapshot = self.manager.snapshot();
        snapshot
            .queue
            .iter()
            .find(|entry| entry.id == id)
            .map_or(0.0, |entry| entry.percent)
    }

    fn working_folder(&self, id: &str) -> PathBuf {
        self.downloads().join(".yt-dpl-suite").join(id)
    }

    fn wait_for_progress(&self, id: &str) {
        wait_until("Fortschritt", || self.percent_of(id) >= 3.0);
    }
}

fn file_names(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(folder)
        .map(|entries| {
            entries
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

#[test]
fn finished_download_lands_in_the_chosen_folder() {
    let app = TestApp::start();
    let id = app.enqueue("normal", "Größe: 100% 🎵");
    wait_until("Fertigstellung", || {
        !app.manager.snapshot().completed.is_empty()
    });

    assert_eq!(file_names(&app.downloads()), vec!["Größe 100% 🎵.mp3"]);
    let completed = &app.manager.snapshot().completed[0];
    assert_eq!(
        (completed.id.as_str(), completed.size_bytes),
        (id.as_str(), 100)
    );
    wait_until("Meldung", || {
        app.events.all().contains(&AppEvent::DownloadFinished {
            title: "Größe 100% 🎵.mp3".into(),
        })
    });
}

#[test]
fn video_download_uses_mp4() {
    let app = TestApp::start();
    app.manager.enqueue(NewDownload {
        link: VideoLink::parse("https://example.com/video").unwrap(),
        file_name: "Film".into(),
        format: DownloadFormat::Video(VideoPreset::Best),
        folder: app.downloads(),
    });
    wait_until("Fertigstellung", || {
        file_names(&app.downloads()) == ["Film.mp4"]
    });
}

#[test]
fn same_name_twice_keeps_both_files() {
    let app = TestApp::start();
    app.enqueue("normal", "Lied");
    app.enqueue("normal", "Lied");
    wait_until("beide Dateien", || {
        app.manager.snapshot().completed.len() == 2
    });
    assert_eq!(
        file_names(&app.downloads()),
        vec!["Lied (2).mp3", "Lied.mp3"]
    );
}

#[test]
fn at_most_two_downloads_run_at_once() {
    let app = TestApp::start();
    let ids: Vec<_> = (0..4)
        .map(|number| app.enqueue("slow", &number.to_string()))
        .collect();
    app.wait_for_progress(&ids[1]);
    let statuses: Vec<_> = ids.iter().map(|id| app.status_of(id).unwrap()).collect();
    use DownloadStatus::{Downloading, Waiting};
    assert_eq!(statuses, vec![Downloading, Downloading, Waiting, Waiting]);

    app.manager.cancel(&ids[0]).unwrap();
    wait_until("Nachrücken", || {
        app.status_of(&ids[2]) == Some(Downloading)
    });
    assert_eq!(app.status_of(&ids[3]), Some(Waiting));
}

#[test]
fn paused_download_continues_where_it_stopped() {
    let app = TestApp::start();
    let id = app.enqueue("slow", "Lied");
    app.wait_for_progress(&id);
    app.manager.pause(&id).unwrap();
    assert_eq!(app.status_of(&id), Some(DownloadStatus::Paused));
    wait_until("Prozessende", || app.supervisor.running_count() == 0);
    let percent_at_pause = app.percent_of(&id);
    let part_size = fs::metadata(app.working_folder(&id).join("media.part"))
        .unwrap()
        .len();
    assert!(part_size > 0);

    app.manager.restart(&id).unwrap();
    wait_until("Fortsetzung", || {
        app.working_folder(&id).join("resumed.txt").exists()
    });
    let resumed_at: u64 = fs::read_to_string(app.working_folder(&id).join("resumed.txt"))
        .unwrap_or_default()
        .parse()
        .unwrap_or(part_size);
    assert_eq!(resumed_at, part_size);
    assert!(app.percent_of(&id) >= percent_at_pause);
}

#[test]
fn quick_pause_and_resume_does_not_start_twice() {
    let app = TestApp::start();
    let id = app.enqueue("slow", "Lied");
    app.wait_for_progress(&id);
    for _ in 0..5 {
        app.manager.pause(&id).unwrap();
        app.manager.restart(&id).unwrap();
    }
    wait_until("Neustart", || {
        app.status_of(&id) == Some(DownloadStatus::Downloading)
    });
    thread::sleep(Duration::from_millis(500));
    assert!(app.supervisor.running_count() <= 1);
    assert_eq!(app.manager.snapshot().queue.len(), 1);
}

#[test]
fn cancel_removes_only_its_own_partial_files() {
    let app = TestApp::start();
    fs::create_dir_all(app.downloads()).unwrap();
    fs::write(app.downloads().join("Urlaub.mp4"), "wichtig").unwrap();
    let (first, second) = (app.enqueue("slow", "Eins"), app.enqueue("slow", "Zwei"));
    app.wait_for_progress(&first);
    app.wait_for_progress(&second);

    app.manager.cancel(&first).unwrap();
    wait_until("Aufräumen", || !app.working_folder(&first).exists());
    assert!(app.working_folder(&second).join("media.part").exists());
    assert_eq!(app.status_of(&first), None);

    app.manager.cancel(&second).unwrap();
    wait_until("alles aufgeräumt", || {
        file_names(&app.downloads()) == ["Urlaub.mp4"]
    });
}

#[test]
fn cancelling_a_paused_download_cleans_up() {
    let app = TestApp::start();
    let id = app.enqueue("slow", "Lied");
    app.wait_for_progress(&id);
    app.manager.pause(&id).unwrap();
    wait_until("Prozessende", || {
        lock(&app.manager.state).running.is_empty()
    });
    app.manager.cancel(&id).unwrap();
    assert!(file_names(&app.downloads()).is_empty());
}

#[test]
fn failed_download_can_be_repeated() {
    let app = TestApp::start();
    let id = app.enqueue("breaks", "Lied");
    wait_until("Fehler", || {
        app.status_of(&id) == Some(DownloadStatus::Failed)
    });
    let entry = app.manager.snapshot().queue[0].clone();
    assert_eq!(entry.failure, Some(FailureReason::ConnectionLost));

    app.manager.restart(&id).unwrap();
    wait_until("Fertigstellung", || {
        file_names(&app.downloads()) == ["Lied.mp3"]
    });
}

#[test]
fn incomplete_yt_dlp_is_replaced_and_the_download_repeated() {
    let folder = tempfile::tempdir().unwrap();
    for program in ["yt-dlp", "ffmpeg", "ffprobe", "deno"] {
        install_fake_tool(&folder.path().join("system"), program);
    }
    let server = TestServer::start([]);
    publish_yt_dlp(&server, "2026.12.12", None);
    let app = TestApp::start_with_server(folder, &server.url(""));
    app.enqueue("missing-scripts", "Trotzdem da");
    wait_until("Fertig", || app.manager.snapshot().completed.len() == 1);
    assert_eq!(file_names(&app.downloads()), ["Trotzdem da.mp3"]);
}

#[test]
fn incomplete_yt_dlp_without_internet_ends_as_failed() {
    let app = TestApp::start();
    let id = app.enqueue("missing-scripts", "Nicht da");
    wait_until("Fehler", || {
        app.status_of(&id) == Some(DownloadStatus::Failed)
    });
}

#[test]
fn unavailable_video_is_reported() {
    let app = TestApp::start();
    let id = app.enqueue("unavailable", "Lied");
    wait_until("Fehler", || {
        app.status_of(&id) == Some(DownloadStatus::Failed)
    });
    let failure = app.manager.snapshot().queue[0].failure;
    assert_eq!(failure, Some(FailureReason::VideoUnavailable));
}

#[test]
fn unexpected_file_types_are_never_stored() {
    let app = TestApp::start();
    let id = app.enqueue("wrong-extension", "Lied");
    wait_until("Fehler", || {
        app.status_of(&id) == Some(DownloadStatus::Failed)
    });
    assert_eq!(file_names(&app.downloads()), vec![".yt-dpl-suite"]);
}

#[test]
fn pause_all_and_resume_all_leave_failed_downloads_alone() {
    let app = TestApp::start();
    let failed = app.enqueue("unavailable", "Kaputt");
    wait_until("Fehler", || {
        app.status_of(&failed) == Some(DownloadStatus::Failed)
    });
    let ids: Vec<_> = (0..3)
        .map(|number| app.enqueue("slow", &number.to_string()))
        .collect();
    app.wait_for_progress(&ids[0]);

    app.manager.pause_all();
    assert!(
        ids.iter()
            .all(|id| app.status_of(id) == Some(DownloadStatus::Paused))
    );
    wait_until("Prozessende", || app.supervisor.running_count() == 0);
    app.manager.resume_all();
    wait_until("Neustart", || {
        app.supervisor.running_count() == MAX_PARALLEL_DOWNLOADS
    });
    assert_eq!(app.status_of(&failed), Some(DownloadStatus::Failed));
}

#[test]
fn restart_keeps_lists_and_pauses_open_downloads() {
    let app = TestApp::start();
    app.enqueue("normal", "Fertig");
    wait_until("Fertigstellung", || {
        app.manager.snapshot().completed.len() == 1
    });
    let ids: Vec<_> = (0..3)
        .map(|number| app.enqueue("slow", &number.to_string()))
        .collect();
    app.wait_for_progress(&ids[0]);

    let app = app.restart();
    let snapshot = app.manager.snapshot();
    assert_eq!(snapshot.completed.len(), 1);
    assert_eq!(snapshot.queue.len(), 3);
    assert!(
        ids.iter()
            .all(|id| app.status_of(id) == Some(DownloadStatus::Paused))
    );
    assert!(app.percent_of(&ids[0]) > 0.0);

    app.manager.restart(&ids[0]).unwrap();
    wait_until("Fortsetzung", || {
        app.working_folder(&ids[0]).join("resumed.txt").exists()
    });
}

#[cfg(unix)]
#[test]
fn closing_the_app_leaves_no_process_behind() {
    let app = TestApp::start();
    let id = app.enqueue("slow-with-child", "Lied");
    let child_file = app.working_folder(&id).join("child.pid");
    wait_until("Kindprozess", || {
        fs::read_to_string(&child_file).is_ok_and(|content| !content.is_empty())
    });
    let child_id = fs::read_to_string(&child_file).unwrap();
    let is_alive = || {
        std::process::Command::new("/bin/kill")
            .args(["-0", &child_id])
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap()
            .success()
    };
    assert!(is_alive());
    app.manager.shut_down();
    app.supervisor.shut_down();
    wait_until("Ende des Kindprozesses", || !is_alive());
    assert_eq!(app.supervisor.running_count(), 0);
}

#[test]
fn clearing_the_list_never_deletes_files() {
    let app = TestApp::start();
    app.enqueue("normal", "Eins");
    app.enqueue("normal", "Zwei");
    wait_until("Fertigstellung", || {
        app.manager.snapshot().completed.len() == 2
    });
    let first_id = app.manager.snapshot().completed[0].id.clone();
    app.manager.remove_completed(&first_id);
    assert_eq!(app.manager.snapshot().completed.len(), 1);
    app.manager.clear_completed();
    assert!(app.manager.snapshot().completed.is_empty());
    assert_eq!(file_names(&app.downloads()), vec!["Eins.mp3", "Zwei.mp3"]);
}

#[test]
fn unwritable_folder_is_explained() {
    let app = TestApp::start();
    // Eine Datei an der Stelle des Ordners verhindert das Anlegen.
    fs::write(app.downloads(), "Datei statt Ordner").unwrap();
    let id = app.enqueue("normal", "Lied");
    wait_until("Fehler", || {
        app.status_of(&id) == Some(DownloadStatus::Failed)
    });
    let failure = app.manager.snapshot().queue[0].failure;
    assert_eq!(failure, Some(FailureReason::FolderNotWritable));
}
