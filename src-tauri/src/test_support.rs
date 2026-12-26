//! Hilfen für Tests: lokaler Webserver, Archive und ein Ersatzprogramm.

use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Cursor, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

use crate::events::{AppEvent, EventSink};
use crate::sync::lock;
use crate::tools::platform::{Architecture, OperatingSystem, Platform};

enum Reply {
    Content(Vec<u8>),
    Redirect(String),
}

/// Kleiner Webserver auf dem eigenen Rechner.
pub struct TestServer {
    address: String,
    replies: Arc<Mutex<HashMap<String, Reply>>>,
    request_count: Arc<AtomicUsize>,
}

impl TestServer {
    pub fn start<const N: usize>(files: [(&str, Vec<u8>); N]) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let server = Self {
            address: format!("http://{}", listener.local_addr().unwrap()),
            replies: Arc::default(),
            request_count: Arc::default(),
        };
        for (path, content) in files {
            server.add_file(path, content);
        }
        let replies = Arc::clone(&server.replies);
        let request_count = Arc::clone(&server.request_count);
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                request_count.fetch_add(1, Ordering::SeqCst);
                let replies = Arc::clone(&replies);
                thread::spawn(move || answer(stream, &replies));
            }
        });
        server
    }

    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.address)
    }

    pub fn add_file(&self, path: &str, content: Vec<u8>) {
        lock(&self.replies).insert(path.into(), Reply::Content(content));
    }

    pub fn add_redirect(&self, path: &str, target: &str) {
        lock(&self.replies).insert(path.into(), Reply::Redirect(target.into()));
    }

    pub fn request_count(&self) -> usize {
        self.request_count.load(Ordering::SeqCst)
    }
}

fn answer(mut stream: TcpStream, replies: &Mutex<HashMap<String, Reply>>) {
    let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
    let request_line = lines.next().and_then(Result::ok).unwrap_or_default();
    while lines
        .next()
        .and_then(Result::ok)
        .is_some_and(|line| !line.is_empty())
    {}
    let path = request_line
        .split(' ')
        .nth(1)
        .unwrap_or_default()
        .to_owned();
    let (head, body) = match lock(replies).get(&path) {
        Some(Reply::Content(content)) => ("200 OK\r\n".to_owned(), content.clone()),
        Some(Reply::Redirect(target)) => (format!("302 Found\r\nLocation: {target}\r\n"), vec![]),
        None => ("404 Not Found\r\n".to_owned(), vec![]),
    };
    let _ = write!(
        stream,
        "HTTP/1.1 {head}Content-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(&body);
}

/// Sammelt alle Ereignisse, damit Tests sie prüfen können.
#[derive(Default)]
pub struct RecordingSink {
    events: Mutex<Vec<AppEvent>>,
}

impl EventSink for RecordingSink {
    fn send(&self, event: AppEvent) {
        lock(&self.events).push(event);
    }
}

impl RecordingSink {
    pub fn all(&self) -> Vec<AppEvent> {
        lock(&self.events).clone()
    }
}

/// Packt Dateien in ein ZIP-Archiv.
pub fn zip_with(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in files {
        writer
            .start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(content).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

/// Pfad zum Ersatzprogramm aus `examples/fake_tool.rs`.
pub fn fake_tool_path() -> PathBuf {
    let file_name = Platform::current().program_file_name("fake_tool");
    let test_program = env::current_exe().unwrap();
    // Je nach Cargo-Version liegt das Testprogramm unterschiedlich tief.
    test_program
        .ancestors()
        .map(|folder| folder.join("examples").join(&file_name))
        .find(|path| path.is_file())
        .expect("Bitte zuerst bauen: cargo build --example fake_tool")
}

/// Kopiert das Ersatzprogramm unter dem Namen eines echten Programms.
pub fn install_fake_tool(folder: &Path, program: &str) {
    fs::create_dir_all(folder).unwrap();
    let target = folder.join(Platform::current().program_file_name(program));
    fs::copy(fake_tool_path(), target).unwrap();
}

/// Lässt das Ersatzprogramm eine andere Version melden.
pub fn set_fake_version(folder: &Path, program: &str, version: &str) {
    fs::write(folder.join(format!("{program}.version")), version).unwrap();
}

/// Fragt das Betriebssystem, ob ein Prozess noch läuft.
pub fn is_process_alive(process_id: &str) -> bool {
    let output = if cfg!(windows) {
        Command::new("tasklist")
            .args(["/NH", "/FO", "CSV", "/FI", &format!("PID eq {process_id}")])
            .output()
    } else {
        Command::new("ps")
            .args(["-o", "pid=", "-p", process_id])
            .output()
    };
    String::from_utf8_lossy(&output.unwrap().stdout).contains(process_id)
}

/// Wartet, bis eine Bedingung erfüllt ist, höchstens zwanzig Sekunden.
pub fn wait_until(description: &str, condition: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !condition() {
        assert!(Instant::now() < deadline, "Zeit abgelaufen: {description}");
        thread::sleep(Duration::from_millis(10));
    }
}

/// Stellt eine yt-dlp-Ausgabe für den eigenen Rechner auf den Testserver.
pub fn publish_yt_dlp(server: &TestServer, version: &str, wrong_checksum: Option<&str>) {
    let program = if cfg!(target_os = "macos") {
        let content = fs::read(fake_tool_path()).unwrap();
        zip_with(&[("yt-dlp_macos", &content), ("_internal/lib.txt", b"x")])
    } else {
        fs::read(fake_tool_path()).unwrap()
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
    server.add_redirect(
        "/yt-dlp/yt-dlp/releases/latest",
        &format!("https://github.com/yt-dlp/yt-dlp/releases/tag/{version}"),
    );
    server.add_file(
        &format!("{folder}/SHA2-256SUMS"),
        format!("{checksum}  {file_name}\n").into_bytes(),
    );
    server.add_file(&format!("{folder}/{file_name}"), program);
}

pub fn sha256_of(content: &[u8]) -> String {
    Sha256::digest(content)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
