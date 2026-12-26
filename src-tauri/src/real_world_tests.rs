//! Probe mit echten Programmen und echtem Video. Braucht Internet und dauert länger.
//! Start: `cargo test real_world -- --ignored --nocapture`
//! `TEST_VIDEO_LINK` ersetzt YouTube, das Anfragen aus Rechenzentren oft sperrt.

use std::process::Command;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use crate::downloader::format::{AudioPreset, DownloadFormat, VideoPreset};
use crate::downloader::link::VideoLink;
use crate::downloader::video_info::fetch_video_info;
use crate::error::FailureReason;
use crate::events::EventSink;
use crate::process::ProcessSupervisor;
use crate::queue::manager::{DownloadManager, NewDownload};
use crate::test_support::RecordingSink;
use crate::tools::installation::ToolInstallation;
use crate::tools::locate::ToolLocator;
use crate::tools::manager::{ToolManager, ToolOrigin, ToolPhase};
use crate::tools::platform::Platform;
use crate::tools::release::ReleaseSource;

/// Das erste YouTube-Video, 19 Sekunden lang.
const SHORT_VIDEO: &str = "https://www.youtube.com/watch?v=jNQXAC9IVRw";
const MISSING_VIDEO: &str = "https://www.youtube.com/watch?v=aaaaaaaaaaa";

#[test]
#[ignore = "lädt rund 150 MB aus dem Internet"]
fn real_world_empty_computer_downloads_video_and_audio() {
    let folder = tempfile::tempdir().unwrap();
    let platform = Platform::current();
    let sink = Arc::new(RecordingSink::default()) as Arc<dyn EventSink>;
    let supervisor = Arc::new(ProcessSupervisor::default());
    let started_at = Instant::now();

    // Ohne Systemordner verhält sich die App wie auf einem frischen Rechner.
    let tools = Arc::new(ToolManager::new(
        ToolLocator::new(Arc::clone(&supervisor), platform, vec![], vec![]),
        ReleaseSource::official(platform),
        ToolInstallation::open(folder.path().join("bin"), platform),
        platform,
        Arc::clone(&sink),
    ));
    tools.check_all();
    for status in tools.statuses() {
        println!("{:>6.1?} {status:?}", started_at.elapsed());
        assert_eq!(status.phase, ToolPhase::Ready);
        assert_eq!(status.origin, Some(ToolOrigin::Managed));
    }
    let toolbox = tools.wait_for_toolbox().unwrap();

    let other_link = std::env::var("TEST_VIDEO_LINK").ok();
    let link = VideoLink::parse(other_link.as_deref().unwrap_or(SHORT_VIDEO)).unwrap();
    let info = fetch_video_info(&supervisor, &toolbox, &[], &link).unwrap();
    println!("{:>6.1?} {info:?}", started_at.elapsed());
    if other_link.is_none() {
        assert_eq!(info.title, "Me at the zoo");
        let missing = VideoLink::parse(MISSING_VIDEO).unwrap();
        let failure = fetch_video_info(&supervisor, &toolbox, &[], &missing).unwrap_err();
        assert_eq!(failure.reason, FailureReason::VideoUnavailable);
    }

    let downloads = folder.path().join("Downloads äöü 100% $HOME");
    let manager = Arc::new(DownloadManager::open(
        folder.path().join("library.json"),
        Arc::clone(&supervisor),
        tools,
        sink,
        vec![],
    ));
    for format in [
        DownloadFormat::Video(VideoPreset::Best),
        DownloadFormat::Video(VideoPreset::Hd),
        DownloadFormat::Audio(AudioPreset::Mp3),
        DownloadFormat::Audio(AudioPreset::Opus),
        DownloadFormat::Audio(AudioPreset::M4a),
    ] {
        manager.enqueue(NewDownload {
            link: link.clone(),
            file_name: "Zoo 100% %(title)s $HOME 🐘".into(),
            format,
            folder: downloads.clone(),
        });
    }
    let deadline = Instant::now() + Duration::from_secs(240);
    while !manager.snapshot().queue.is_empty() {
        let snapshot = manager.snapshot();
        assert!(
            snapshot.queue.iter().all(|entry| entry.failure.is_none()),
            "{snapshot:?}"
        );
        assert!(Instant::now() < deadline, "{snapshot:?}");
        thread::sleep(Duration::from_millis(100));
    }
    let mut names = Vec::new();
    for entry in std::fs::read_dir(&downloads).unwrap() {
        let path = entry.unwrap().path();
        let probe = Command::new(
            toolbox
                .ffmpeg_folder
                .join(platform.program_file_name("ffprobe")),
        )
        .args([
            "-v",
            "error",
            "-show_entries",
            "stream=codec_name,height",
            "-of",
            "csv=p=0",
        ])
        .arg(&path)
        .output()
        .unwrap();
        let codecs = String::from_utf8_lossy(&probe.stdout).replace('\n', " ");
        println!("{:>6.1?} {path:?}: {codecs}", started_at.elapsed());
        assert!(probe.status.success() && !codecs.trim().is_empty());
        names.push(path.file_name().unwrap().to_string_lossy().into_owned());
    }
    names.sort();
    let stem = "Zoo 100% %(title)s $HOME 🐘";
    let expected = [" (2).mp4", ".m4a", ".mp3", ".mp4", ".opus"].map(|end| format!("{stem}{end}"));
    assert_eq!(names, expected);
}
