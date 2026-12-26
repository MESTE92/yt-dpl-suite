//! Ersatz für yt-dlp, ffmpeg, ffprobe und Deno in den automatischen Tests.
//! Der Dateiname bestimmt die Rolle, der Link das Verhalten.

use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::process::{Command, exit};
use std::thread::sleep;
use std::time::Duration;

const TOTAL_BYTES: u64 = 100;

fn main() {
    let program_path = env::current_exe().expect("eigener Pfad");
    let role = program_path
        .file_stem()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let arguments: Vec<String> = env::args().skip(1).collect();
    let has = |option: &str| arguments.iter().any(|argument| argument == option);

    if has("--version") || has("-version") {
        return print_version(&program_path, &role);
    }
    if has("--sleep") {
        return sleep(Duration::from_secs(60));
    }
    let link = arguments.last().cloned().unwrap_or_default();
    // Nur die Kopie im Ordner „system“ ist unvollständig, die eigene der App nicht.
    let is_system_copy = program_path
        .parent()
        .is_some_and(|it| it.ends_with("system"));
    if link.contains("missing-scripts") && is_system_copy {
        eprintln!("WARNING: challenge solver script (deno) were skipped.");
        eprintln!("ERROR: [youtube] x: Requested format is not available");
        exit(1);
    }
    if link.contains("unavailable") {
        eprintln!("ERROR: [youtube] x: This video is unavailable");
        exit(1);
    }
    if has("-J") {
        println!(
            r#"{{"title": "Größe 100% / Test", "channel": "Kanal", "duration": 61, "thumbnail": "https://img.example/a.jpg"}}"#
        );
        return;
    }
    download(&link, &extension_from(&arguments));
}

/// Meldet die Version aus einer Datei daneben oder einen festen Standard.
fn print_version(program_path: &Path, role: &str) {
    let version = fs::read_to_string(program_path.with_file_name(format!("{role}.version"))).ok();
    match role {
        "ffmpeg" | "ffprobe" => println!(
            "{role} version {} Copyright",
            version.unwrap_or("9.1".into())
        ),
        "deno" => println!("deno {} (stable)", version.unwrap_or("2.9.10".into())),
        _ => println!("{}", version.unwrap_or("2026.12.12".into())),
    }
}

fn extension_from(arguments: &[String]) -> String {
    arguments
        .windows(2)
        .find(|pair| pair[0] == "--audio-format")
        .map_or("mp4".into(), |pair| pair[1].clone())
}

/// Lädt zum Schein 100 Bytes und setzt bei einer vorhandenen Teildatei fort.
#[allow(clippy::zombie_processes, reason = "der Test prüft genau dieses Kind")]
fn download(link: &str, extension: &str) {
    if link.contains("with-child") {
        let child = Command::new(env::current_exe().expect("eigener Pfad"))
            .arg("--sleep")
            .spawn()
            .expect("Kindprozess");
        fs::write("child.pid", child.id().to_string()).expect("Kindnummer");
    }
    let step_time = Duration::from_millis(if link.contains("slow") { 100 } else { 1 });
    let mut part_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("media.part")
        .expect("Teildatei");
    let already_loaded = part_file.metadata().map_or(0, |metadata| metadata.len());
    if already_loaded > 0 {
        fs::write("resumed.txt", already_loaded.to_string()).expect("Merker");
    }
    println!("@@PASSES|[]");
    for loaded in (already_loaded + 1)..=TOTAL_BYTES {
        part_file.write_all(b"x").expect("Schreiben");
        println!("@@PROGRESS|downloading|{loaded}|{TOTAL_BYTES}|NA|1");
        if link.contains("breaks") && loaded == 40 && already_loaded == 0 {
            eprintln!("ERROR: unable to download video data: Connection reset by peer");
            exit(1);
        }
        sleep(step_time);
    }
    drop(part_file);
    eprintln!("@@POSTPROCESS|started");
    let file_name = if link.contains("wrong-extension") {
        "media.exe".to_owned()
    } else {
        format!("media.{extension}")
    };
    fs::rename("media.part", &file_name).expect("Umbenennen");
    println!("@@FINISHED|{file_name}");
}
