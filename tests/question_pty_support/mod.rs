//! Add-question-only adaptation of interactive_init's writable split-stream PTY.
//! No terminal emulator: evidence retains fresh native frames and ANSI transcripts.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::fd::BorrowedFd;
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Mutex, MutexGuard, TryLockError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use portable_pty::{
    Child, CommandBuilder, ExitStatus, MasterPty, PtyPair, PtySize, native_pty_system,
};

const TIMEOUT: Duration = Duration::from_secs(10);
const SESSION_LIMIT: Duration = Duration::from_secs(30);
static TERMINAL: Mutex<()> = Mutex::new(());

#[derive(Default)]
pub struct Settings<'a> {
    pub narrow: bool,
    pub columns: Option<u16>,
    pub no_color: bool,
    pub ci: bool,
    /// A dedicated input tty for physical loss, or a regular file for input gating.
    pub stdin: Option<&'a Path>,
    pub require_terminals: bool,
}

enum Event {
    Data(bool, Vec<u8>),
    Closed,
}

pub fn plain(bytes: &[u8]) -> String {
    console::strip_ansi_codes(&String::from_utf8_lossy(bytes)).replace('\r', "")
}

fn close_only_writer(terminal: &dyn MasterPty) -> File {
    // portable-pty's normal writer injects newline/VEOF on Drop. A plain duplicated
    // descriptor closes without submitting the control before physical hangup.
    let raw = terminal.as_raw_fd().expect("Unix PTY master descriptor");
    // SAFETY: terminal remains borrowed throughout duplication.
    let raw = unsafe { BorrowedFd::borrow_raw(raw) };
    File::from(raw.try_clone_to_owned().unwrap())
}

fn flags(terminal: &dyn MasterPty) -> Vec<String> {
    terminal
        .get_termios()
        .expect("PTY termios observation")
        .local_flags
        .iter_names()
        .map(|(name, _)| name.to_owned())
        .collect()
}

pub struct Input {
    pub pair: PtyPair,
    pub writer: File,
}

impl Input {
    pub fn new() -> Self {
        let pair = native_pty_system()
            .openpty(PtySize {
                rows: 24,
                cols: 80,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        assert!(
            flags(pair.master.as_ref())
                .iter()
                .any(|name| name == "ICANON")
        );
        let writer = close_only_writer(pair.master.as_ref());
        Self { pair, writer }
    }
}

pub struct Session {
    _terminal: MutexGuard<'static, ()>,
    child: Box<dyn Child + Send + Sync>,
    writer: Option<File>,
    prompt: Option<Box<dyn MasterPty + Send>>,
    result: Option<PtyPair>,
    events: Receiver<Event>,
    readers: Vec<JoinHandle<()>>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    closed: usize,
    status: Option<ExitStatus>,
    limit: Instant,
    frames: Vec<(String, String)>,
    width: u16,
    finished: bool,
}

impl Session {
    pub fn spawn(directory: &Path, arguments: &[&str], settings: Settings<'_>) -> Self {
        let admission_deadline = Instant::now() + TIMEOUT;
        let terminal = loop {
            match TERMINAL.try_lock() {
                Ok(guard) => break guard,
                Err(TryLockError::Poisoned(error)) => break error.into_inner(),
                Err(TryLockError::WouldBlock) => {
                    assert!(
                        Instant::now() < admission_deadline,
                        "Timed out acquiring the question PTY mutex; drop the previous Session before starting another"
                    );
                    std::thread::yield_now();
                }
            }
        };
        let system = native_pty_system();
        let width = settings
            .columns
            .unwrap_or(if settings.narrow { 40 } else { 80 });
        let size = PtySize {
            rows: 24,
            cols: width,
            pixel_width: 0,
            pixel_height: 0,
        };
        let prompt = system.openpty(size).unwrap();
        let result = system.openpty(size).unwrap();
        let writer = close_only_writer(prompt.master.as_ref());
        let mut command = CommandBuilder::new("/bin/sh");
        command.args([
            "-c",
            "/bin/stty -icanon -echo -isig iexten min 1 time 0 || exit 97
if [ -n \"$QUESTION_INPUT\" ]; then exec 0<\"$QUESTION_INPUT\"; fi
exec 1>\"$QUESTION_RESULT_TTY\"
if [ \"$QUESTION_REQUIRE_TTYS\" = 1 ]; then
  [ -t 0 ] && [ -t 1 ] && [ -t 2 ] || exit 97
fi
exec \"$@\"",
            "question-terminal",
            env!("CARGO_BIN_EXE_hydragen"),
        ]);
        command.args(arguments);
        command.cwd(directory);
        for key in [
            "CI",
            "NO_COLOR",
            "CLICOLOR",
            "FORCE_COLOR",
            "CLICOLOR_FORCE",
            "COLUMNS",
            "QUESTION_INPUT",
            "QUESTION_REQUIRE_TTYS",
        ] {
            command.env_remove(key);
        }
        command.env("TERM", "xterm-256color");
        command.env("CLICOLOR_FORCE", "1");
        command.env("QUESTION_RESULT_TTY", result.master.tty_name().unwrap());
        command.env(
            "QUESTION_REQUIRE_TTYS",
            if settings.require_terminals { "1" } else { "0" },
        );
        if settings.no_color {
            command.env("NO_COLOR", "1");
        }
        if settings.ci {
            command.env("CI", "true");
        }
        if let Some(path) = settings.stdin {
            command.env("QUESTION_INPUT", path);
        }
        let (sender, events) = mpsc::channel();
        let readers = [
            (false, prompt.master.try_clone_reader().unwrap()),
            (true, result.master.try_clone_reader().unwrap()),
        ]
        .into_iter()
        .map(|(stdout, mut input)| {
            let sender = sender.clone();
            std::thread::spawn(move || {
                let mut bytes = [0; 4096];
                while let Ok(count) = input.read(&mut bytes) {
                    if count == 0 {
                        break;
                    }
                    if sender
                        .send(Event::Data(stdout, bytes[..count].to_vec()))
                        .is_err()
                    {
                        return;
                    }
                }
                let _ = sender.send(Event::Closed);
            })
        })
        .collect();
        let child = prompt.slave.spawn_command(command).unwrap();
        drop(prompt.slave);
        Self {
            _terminal: terminal,
            child,
            writer: Some(writer),
            prompt: Some(prompt.master),
            result: Some(result),
            events,
            readers,
            stdout: vec![],
            stderr: vec![],
            closed: 0,
            status: None,
            limit: Instant::now() + SESSION_LIMIT,
            frames: vec![],
            width,
            finished: false,
        }
    }

    fn receive(&mut self, wait: Duration) {
        match self.events.recv_timeout(wait) {
            Ok(Event::Data(true, bytes)) => self.stdout.extend(bytes),
            Ok(Event::Data(false, bytes)) => self.stderr.extend(bytes),
            Ok(Event::Closed) => self.closed += 1,
            Err(_) => {}
        }
    }

    fn observe(&mut self) {
        if self.status.is_none() {
            self.status = self.child.try_wait().unwrap();
        }
    }

    fn check_wait(&mut self, deadline: Instant, what: &str) {
        self.observe();
        assert!(
            self.status.is_none(),
            "Child exited while waiting for {what}: {:?}\n{}",
            self.status,
            plain(&self.stderr)
        );
        assert!(
            Instant::now() < deadline && Instant::now() < self.limit,
            "Timed out waiting for {what}:\n{}",
            plain(&self.stderr)
        );
    }

    pub fn frame(&mut self, since: usize, marker: &str, field: &str) -> String {
        let deadline = Instant::now() + TIMEOUT;
        let header = format!("{marker}  {field}\n");
        loop {
            let fresh = plain(&self.stderr[since..]);
            if let Some((_, body)) = fresh.rsplit_once(&header) {
                let mut frame = header.clone();
                for line in body.split_inclusive('\n') {
                    frame.push_str(line);
                    if line.starts_with("└  ") && line.ends_with('\n') {
                        self.frames.push((field.to_owned(), frame.clone()));
                        return frame;
                    }
                }
            }
            self.check_wait(deadline, &format!("fresh {marker} {field} frame"));
            self.receive(Duration::from_millis(10));
        }
    }

    fn shared_ready(&mut self) {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            self.check_wait(deadline, "shared input raw readiness");
            let active = flags(self.prompt.as_ref().unwrap().as_ref());
            let protected = ["ICANON", "ECHO", "ISIG"]
                .iter()
                .any(|name| active.iter().any(|flag| flag == name));
            assert!(
                !protected,
                "Protected stty baseline not established: {active:?}"
            );
            // As in interactive_init, console clears IEXTEN during its per-key
            // raw read and restores our protected baseline between reads.
            if !active.iter().any(|name| name == "IEXTEN") {
                return;
            }
            self.receive(Duration::from_millis(1));
        }
    }

    pub fn send(&mut self, key: &[u8]) -> usize {
        self.shared_ready();
        let since = self.stderr.len();
        let writer = self.writer.as_mut().unwrap();
        writer.write_all(key).unwrap();
        writer.flush().unwrap();
        since
    }

    pub fn edit(&mut self, field: &str, text: &str) {
        for character in text.chars() {
            let mut bytes = [0; 4];
            let since = self.send(character.encode_utf8(&mut bytes).as_bytes());
            self.frame(since, "◆", field);
        }
    }

    pub fn clear(&mut self, field: &str, characters: usize) {
        for _ in 0..characters {
            let since = self.send(b"\x7f");
            self.frame(since, "◆", field);
        }
    }

    pub fn dedicated_ready(&mut self, input: &dyn MasterPty) {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            self.check_wait(deadline, "dedicated stdin noncanonical readiness");
            if !flags(input).iter().any(|name| name == "ICANON") {
                return;
            }
            self.receive(Duration::from_millis(1));
        }
    }

    pub fn send_on(&mut self, input: &mut Input, key: &[u8]) -> usize {
        self.dedicated_ready(input.pair.master.as_ref());
        let since = self.stderr.len();
        input.writer.write_all(key).unwrap();
        input.writer.flush().unwrap();
        since
    }

    pub fn finish(&mut self) -> ExitStatus {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            self.observe();
            if let Some(status) = &self.status {
                if let Some(prompt) = self.prompt.as_ref() {
                    let restored = flags(prompt.as_ref());
                    assert!(
                        restored.iter().any(|name| name == "IEXTEN"),
                        "Console failed to restore protected terminal state: {restored:?}"
                    );
                    for name in ["ICANON", "ECHO", "ISIG"] {
                        assert!(
                            !restored.iter().any(|flag| flag == name),
                            "Unexpected restored terminal state: {restored:?}"
                        );
                    }
                }
                let status = status.clone();
                self.writer.take();
                self.prompt.take();
                self.result.take();
                if self.closed == self.readers.len() {
                    self.finished = true;
                    return status;
                }
            }
            assert!(
                Instant::now() < deadline && Instant::now() < self.limit,
                "Child/readers did not finish: {:?}, {}/{}:\n{}",
                self.status,
                self.closed,
                self.readers.len(),
                plain(&self.stderr)
            );
            self.receive(Duration::from_millis(10));
        }
    }

    pub fn assert_compact(&self) {
        for text in [plain(&self.stdout), plain(&self.stderr)] {
            assert!(!text.contains("Hydragen"), "{text}");
            for marker in ['┌', '│', '└', '◆', '◇', '⠀'] {
                assert!(!text.contains(marker), "{text}");
            }
        }
    }

    pub fn evidence(&self, label: &str) {
        if let Some(path) = std::env::var_os("HYDRAGEN_QUESTION_EVIDENCE") {
            let directory = Path::new(&path);
            fs::create_dir_all(directory).unwrap();
            for (name, bytes) in [("stdout", &self.stdout), ("stderr", &self.stderr)] {
                fs::write(directory.join(format!("{label}.{name}.ansi.txt")), bytes).unwrap();
                fs::write(
                    directory.join(format!("{label}.{name}.plain.txt")),
                    plain(bytes),
                )
                .unwrap();
            }
            let frames = self
                .frames
                .iter()
                .enumerate()
                .map(|(index, (field, frame))| {
                    format!("Frame {index}: {field} (PTY width {})\n{frame}", self.width)
                })
                .collect::<Vec<_>>()
                .join("\n");
            fs::write(directory.join(format!("{label}.frames.txt")), frames).unwrap();
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if !self.finished && self.status.is_none() {
            let _ = self.child.kill();
            let deadline = Instant::now() + Duration::from_millis(500);
            loop {
                match self.child.try_wait() {
                    Ok(Some(_)) | Err(_) => break,
                    Ok(None) if Instant::now() < deadline => std::thread::yield_now(),
                    Ok(None) => break,
                }
            }
        }
        self.writer.take();
        self.prompt.take();
        self.result.take();
        for reader in self.readers.drain(..) {
            if reader.is_finished() {
                let _ = reader.join();
            }
        }
    }
}
