//! Startet Hilfsprogramme und beendet sie samt aller Kindprozesse.

use std::collections::HashMap;
use std::ffi::OsString;
use std::io::{self, BufRead, BufReader, Read};
use std::ops::ControlFlow;
use std::path::PathBuf;
use std::process::{ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use process_wrap::std::{ChildWrapper, CommandWrap};

use crate::sync::lock;

/// So lange darf ein Programm sich nach der Stopp-Bitte selbst beenden.
#[cfg(unix)]
const GRACEFUL_STOP_TIME: Duration = Duration::from_secs(2);
const EXIT_POLL_INTERVAL: Duration = Duration::from_millis(20);
/// Eine einzelne Zeile darf höchstens so groß werden (Schutz vor vollem Speicher).
const MAX_LINE_BYTES: u64 = 32 * 1024 * 1024;
/// Obergrenze für die gesamte Ausgabe, die `run` einsammelt.
const MAX_COLLECTED_BYTES: usize = 64 * 1024 * 1024;
/// So viele Zeilen dürfen warten, danach muss das Programm langsamer machen.
const MAX_WAITING_LINES: usize = 16;

/// Beschreibt einen Programmstart. Argumente bleiben einzeln, es gibt nie eine Shell.
#[derive(Debug, Clone, Default)]
pub struct ProcessRequest {
    pub program: PathBuf,
    pub arguments: Vec<OsString>,
    pub working_directory: Option<PathBuf>,
    pub environment: Vec<(OsString, OsString)>,
}

/// Eine Ausgabezeile, getrennt nach normaler Ausgabe und Fehlerausgabe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputLine {
    Standard(String),
    Error(String),
    /// Eine Zeile war größer als erlaubt, der Rest wird nicht gelesen.
    TooLong,
}

/// Gesammelte Ausgabe eines beendeten Programms.
#[derive(Debug)]
pub struct ProcessOutput {
    pub is_success: bool,
    pub standard_output: String,
    pub error_output: String,
}

/// Kennt alle laufenden Programme und kann sie beim Schließen der App stoppen.
#[derive(Default)]
pub struct ProcessSupervisor {
    running: Arc<Mutex<HashMap<u64, Arc<RunningProcess>>>>,
    next_id: AtomicU64,
    is_shut_down: AtomicBool,
}

/// Ein laufendes Programm mit seinen Kindprozessen.
pub struct RunningProcess {
    id: u64,
    child: Mutex<Box<dyn ChildWrapper>>,
    registry: Arc<Mutex<HashMap<u64, Arc<RunningProcess>>>>,
}

impl ProcessSupervisor {
    /// Startet ein Programm und merkt es sich bis zu seinem Ende.
    pub fn start(&self, request: &ProcessRequest) -> io::Result<Arc<RunningProcess>> {
        let mut running = lock(&self.running);
        if self.is_shut_down.load(Ordering::SeqCst) {
            return Err(io::Error::other("Die App wird gerade beendet"));
        }
        let process = Arc::new(RunningProcess {
            id: self.next_id.fetch_add(1, Ordering::Relaxed),
            child: Mutex::new(build_command(request).spawn()?),
            registry: Arc::clone(&self.running),
        });
        running.insert(process.id, Arc::clone(&process));
        Ok(process)
    }

    /// Startet ein Programm und sammelt die ganze Ausgabe ein.
    pub fn run(&self, request: &ProcessRequest, timeout: Duration) -> io::Result<ProcessOutput> {
        let process = self.start(request)?;
        let (mut standard_output, mut error_output) = (String::new(), String::new());
        let mut is_too_large = false;
        let status = process.stream_lines(Some(timeout), |line| {
            let (target, text) = match line {
                OutputLine::Standard(text) => (&mut standard_output, text),
                OutputLine::Error(text) => (&mut error_output, text),
                OutputLine::TooLong => {
                    is_too_large = true;
                    return ControlFlow::Break(());
                }
            };
            target.push_str(&text);
            target.push('\n');
            if standard_output.len() + error_output.len() > MAX_COLLECTED_BYTES {
                is_too_large = true;
                return ControlFlow::Break(());
            }
            ControlFlow::Continue(())
        })?;
        if is_too_large {
            return Err(io::Error::from(io::ErrorKind::FileTooLarge));
        }
        Ok(ProcessOutput {
            is_success: status.success(),
            standard_output,
            error_output,
        })
    }

    /// Stoppt alle Programme und verhindert neue Starts.
    pub fn shut_down(&self) {
        let processes: Vec<_> = {
            let running = lock(&self.running);
            self.is_shut_down.store(true, Ordering::SeqCst);
            running.values().cloned().collect()
        };
        thread::scope(|scope| {
            for process in &processes {
                scope.spawn(|| process.stop());
            }
        });
    }

    /// Anzahl der Programme, die gerade laufen.
    #[cfg(test)]
    pub fn running_count(&self) -> usize {
        lock(&self.running).len()
    }
}

impl RunningProcess {
    /// Meldet jede Ausgabezeile und wartet auf das Ende.
    /// Nach `timeout` oder bei `Break` wird das Programm gestoppt.
    pub fn stream_lines(
        &self,
        timeout: Option<Duration>,
        mut on_line: impl FnMut(OutputLine) -> ControlFlow<()>,
    ) -> io::Result<ExitStatus> {
        let deadline = timeout.map(|duration| Instant::now() + duration);
        let (line_sender, line_receiver) = mpsc::sync_channel(MAX_WAITING_LINES);
        {
            let mut child = lock(&self.child);
            if let Some(pipe) = child.stdout().take() {
                forward_lines(pipe, line_sender.clone(), OutputLine::Standard);
            }
            if let Some(pipe) = child.stderr().take() {
                forward_lines(pipe, line_sender, OutputLine::Error);
            }
        }
        loop {
            let remaining = deadline.map_or(Duration::from_secs(3600), |deadline| {
                deadline.saturating_duration_since(Instant::now())
            });
            // Auch bei ununterbrochener Ausgabe gilt das Zeitlimit.
            if remaining.is_zero() {
                return Err(self.stop_after_timeout());
            }
            match line_receiver.recv_timeout(remaining) {
                Ok(line) => {
                    if on_line(line).is_break() {
                        self.stop();
                        break;
                    }
                }
                Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) if deadline.is_none() => {}
                Err(RecvTimeoutError::Timeout) => return Err(self.stop_after_timeout()),
            }
        }
        self.wait_for_exit(deadline)
    }

    /// Beendet das Programm und alle Kindprozesse.
    pub fn stop(&self) {
        #[cfg(unix)]
        {
            const TERMINATE_SIGNAL: i32 = 15;
            let _ = lock(&self.child).signal(TERMINATE_SIGNAL);
            let deadline = Instant::now() + GRACEFUL_STOP_TIME;
            while Instant::now() < deadline {
                if !matches!(lock(&self.child).try_wait(), Ok(None)) {
                    break;
                }
                thread::sleep(EXIT_POLL_INTERVAL);
            }
        }
        // Erreicht auch Kindprozesse, die die Stopp-Bitte überhört haben.
        let _ = lock(&self.child).start_kill();
        let _ = self.wait_for_exit(Some(Instant::now() + Duration::from_secs(5)));
    }

    /// Wartet auf das Ende, ohne `stop` aus einem anderen Thread zu blockieren.
    fn wait_for_exit(&self, deadline: Option<Instant>) -> io::Result<ExitStatus> {
        loop {
            let exit_state = lock(&self.child).try_wait();
            match exit_state {
                Ok(None) if deadline.is_some_and(|deadline| Instant::now() >= deadline) => {
                    return Err(self.stop_after_timeout());
                }
                Ok(None) => thread::sleep(EXIT_POLL_INTERVAL),
                Ok(Some(status)) => {
                    self.unregister();
                    return Ok(status);
                }
                Err(error) => {
                    self.unregister();
                    return Err(error);
                }
            }
        }
    }

    /// Stoppt hart nach Ablauf der Zeit und liefert den passenden Fehler.
    fn stop_after_timeout(&self) -> io::Error {
        let _ = lock(&self.child).kill();
        self.unregister();
        io::Error::new(io::ErrorKind::TimedOut, "Das Programm antwortet nicht")
    }

    /// Entfernt das beendete Programm aus der Liste.
    fn unregister(&self) {
        lock(&self.registry).remove(&self.id);
    }
}

/// Baut den Startbefehl mit eigener Prozessgruppe und ohne Konsolenfenster.
fn build_command(request: &ProcessRequest) -> CommandWrap {
    let mut command = CommandWrap::with_new(&request.program, |command| {
        command
            .args(&request.arguments)
            .envs(
                request
                    .environment
                    .iter()
                    .map(|(name, value)| (name, value)),
            )
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(folder) = &request.working_directory {
            command.current_dir(folder);
        }
    });
    #[cfg(unix)]
    command.wrap(process_wrap::std::ProcessGroup::leader());
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.wrap(process_wrap::std::CreationFlags(CREATE_NO_WINDOW));
        command.wrap(process_wrap::std::JobObject);
    }
    command
}

/// Liest eine Ausgabe in einem eigenen Thread und schickt jede Zeile weiter.
fn forward_lines(
    pipe: impl Read + Send + 'static,
    sender: SyncSender<OutputLine>,
    wrap_line: fn(String) -> OutputLine,
) {
    thread::spawn(move || {
        let mut reader = BufReader::new(pipe);
        let mut buffer = Vec::new();
        loop {
            buffer.clear();
            match reader
                .by_ref()
                .take(MAX_LINE_BYTES)
                .read_until(b'\n', &mut buffer)
            {
                Ok(0) | Err(_) => break,
                Ok(count) if count as u64 == MAX_LINE_BYTES && !buffer.ends_with(b"\n") => {
                    let _ = sender.send(OutputLine::TooLong);
                    break;
                }
                Ok(_) => {
                    let line = String::from_utf8_lossy(&buffer);
                    if sender.send(wrap_line(line.trim_end().to_owned())).is_err() {
                        break;
                    }
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{fake_tool_path, is_process_alive, wait_until};

    /// Startet das Ersatzprogramm mit einem festgelegten Verhalten.
    fn fake_request(arguments: &[&str]) -> ProcessRequest {
        ProcessRequest {
            program: fake_tool_path(),
            arguments: arguments.iter().map(Into::into).collect(),
            ..Default::default()
        }
    }

    /// Startet ein Programm mit Kind und beendet danach alles auf einmal.
    fn expect_no_survivors(request: &ProcessRequest) {
        let supervisor = Arc::new(ProcessSupervisor::default());
        let process = supervisor.start(request).unwrap();
        let (id_sender, id_receiver) = mpsc::channel();
        let reader = thread::spawn(move || {
            process.stream_lines(None, |line| {
                if let OutputLine::Standard(text) = line {
                    let _ = id_sender.send(text.trim().to_owned());
                }
                ControlFlow::Continue(())
            })
        });
        let child_id = id_receiver.recv_timeout(Duration::from_secs(10)).unwrap();
        assert!(is_process_alive(&child_id));

        supervisor.shut_down();
        reader.join().unwrap().ok();
        wait_until("Ende des Kindprozesses", || !is_process_alive(&child_id));
        assert_eq!(supervisor.running_count(), 0);
    }

    #[test]
    fn collects_both_outputs_and_status() {
        let supervisor = ProcessSupervisor::default();
        let output = supervisor
            .run(
                &fake_request(&["--behave", "both-outputs"]),
                Duration::from_secs(10),
            )
            .unwrap();
        assert!(!output.is_success);
        assert_eq!(output.standard_output.trim_end(), "hallo");
        assert_eq!(output.error_output.trim_end(), "fehler");
        assert_eq!(supervisor.running_count(), 0);
    }

    #[test]
    fn arguments_are_never_interpreted_by_a_shell() {
        let supervisor = ProcessSupervisor::default();
        let text = r#"$(whoami); `id` && rm | "x" %PATH% ^& 'y'"#;
        let request = fake_request(&["--behave", "repeat-text", text]);
        let output = supervisor.run(&request, Duration::from_secs(10)).unwrap();
        assert_eq!(output.standard_output.trim_end(), text);
    }

    #[test]
    fn hanging_program_is_stopped_after_timeout() {
        let supervisor = ProcessSupervisor::default();
        let started_at = Instant::now();
        let error = supervisor
            .run(&fake_request(&["--sleep"]), Duration::from_millis(200))
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert!(started_at.elapsed() < Duration::from_secs(5));
        assert_eq!(supervisor.running_count(), 0);
    }

    #[test]
    fn constant_output_cannot_bypass_the_timeout() {
        let supervisor = ProcessSupervisor::default();
        let process = supervisor
            .start(&fake_request(&["--behave", "endless-lines"]))
            .unwrap();
        let started_at = Instant::now();
        // Der langsame Leser sorgt dafür, dass immer schon eine Zeile wartet.
        let result = process.stream_lines(Some(Duration::from_millis(200)), |_| {
            thread::sleep(Duration::from_millis(5));
            if started_at.elapsed() > Duration::from_secs(3) {
                return ControlFlow::Break(());
            }
            ControlFlow::Continue(())
        });
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);
        assert!(started_at.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn endless_output_is_stopped_before_memory_runs_out() {
        let supervisor = ProcessSupervisor::default();
        for behavior in ["endless-lines", "endless-line"] {
            let error = supervisor
                .run(
                    &fake_request(&["--behave", behavior]),
                    Duration::from_secs(60),
                )
                .map(|output| output.standard_output.len())
                .unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::FileTooLarge, "{behavior}");
        }
        assert_eq!(supervisor.running_count(), 0);
    }

    #[test]
    fn shut_down_stops_child_processes_too() {
        expect_no_survivors(&fake_request(&["--behave", "with-child"]));
    }

    /// Unter Windows gibt es keine Stopp-Bitte, dort endet alles sofort.
    #[cfg(unix)]
    #[test]
    fn children_that_ignore_the_stop_request_are_killed() {
        let script = "(trap '' TERM; while :; do sleep 0.1; done) & echo $!; wait";
        expect_no_survivors(&ProcessRequest {
            program: "/bin/sh".into(),
            arguments: vec!["-c".into(), script.into()],
            ..Default::default()
        });
    }

    #[test]
    fn nothing_can_start_after_shut_down() {
        let supervisor = ProcessSupervisor::default();
        supervisor.shut_down();
        assert!(supervisor.start(&fake_request(&["--version"])).is_err());
    }
}
