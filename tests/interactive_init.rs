#![cfg(unix)]

use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use hydragen::LayerManifestFormat;
use portable_pty::{
    Child, CommandBuilder, ExitStatus, MasterPty, PtyPair, PtySize, native_pty_system,
};
use serde_json::{Value, json};
mod diagnostic_body_support;
mod support;
use support::tempdir;

#[path = "support/terminal_identity.rs"]
mod terminal_identity;
use terminal_identity::{DEFAULT_AUTHOR, IdentityFixture};

const TIMEOUT: Duration = Duration::from_secs(10);
const UPPERCASE_NAME_GUIDANCE: &str = "Name contains uppercase letters. Use lowercase letters.";
const NON_ASCII_NAME_GUIDANCE: &str =
    "Name contains non-ASCII characters. Replace them with lowercase ASCII letters or digits.";
// Bound terminal allocation independently of the test runner's thread count.
// Some macOS environments reject overlapping openpty calls.
static TERMINAL_SESSION: Mutex<()> = Mutex::new(());

enum Event {
    Data(bool, Vec<u8>),
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputMode {
    Canonical,
    Noncanonical,
}

fn input_mode(input: &dyn MasterPty) -> Option<InputMode> {
    input.get_termios().map(|settings| {
        // Use the flag's supported name instead of platform-specific bit values
        // or a direct dependency on portable-pty's termios implementation.
        if settings
            .local_flags
            .iter_names()
            .any(|(name, _)| name == "ICANON")
        {
            InputMode::Canonical
        } else {
            InputMode::Noncanonical
        }
    })
}

fn noncanonical_input_ready(
    mode: Option<InputMode>,
    child_status: Option<&ExitStatus>,
    before_deadline: bool,
) -> Result<bool, String> {
    let mode = mode.ok_or_else(|| {
        "Could not observe dedicated input PTY termios: get_termios returned None".to_owned()
    })?;
    if let Some(status) = child_status {
        return Err(format!(
            "Terminal child exited before dedicated input PTY readiness: {status:?}"
        ));
    }
    if !before_deadline {
        return Err(format!(
            "Timed out waiting for dedicated input PTY to become noncanonical; last mode: {mode:?}"
        ));
    }
    Ok(mode == InputMode::Noncanonical)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SharedInputMode {
    Protected,
    ConsoleRaw,
}

fn shared_input_mode_from_flags(
    supports_iexten: bool,
    active_flags: &[&str],
) -> Result<SharedInputMode, String> {
    if !supports_iexten {
        return Err("Shared input PTY does not expose the required named IEXTEN flag".into());
    }
    if active_flags
        .iter()
        .any(|name| matches!(*name, "ICANON" | "ECHO" | "ISIG"))
    {
        return Err(format!(
            "Shared input PTY protected baseline was not established: {active_flags:?}"
        ));
    }
    Ok(if active_flags.contains(&"IEXTEN") {
        SharedInputMode::Protected
    } else {
        SharedInputMode::ConsoleRaw
    })
}

fn shared_input_mode(input: &dyn MasterPty) -> Result<SharedInputMode, String> {
    let settings = input.get_termios().ok_or_else(|| {
        "Could not observe shared input PTY termios: get_termios returned None".to_owned()
    })?;
    let known = settings.local_flags | settings.local_flags.complement();
    let supports_iexten = known.iter_names().any(|(name, _)| name == "IEXTEN");
    let active = settings
        .local_flags
        .iter_names()
        .map(|(name, _)| name)
        .collect::<Vec<_>>();
    shared_input_mode_from_flags(supports_iexten, &active)
}

fn shared_input_ready(
    mode: Result<SharedInputMode, String>,
    child_status: Option<&ExitStatus>,
    before_deadline: bool,
) -> Result<bool, String> {
    let mode = mode?;
    if let Some(status) = child_status {
        return Err(format!(
            "Terminal child exited before shared input PTY readiness: {status:?}"
        ));
    }
    if !before_deadline {
        return Err(format!(
            "Timed out waiting for console raw input on shared PTY; last mode: {mode:?}"
        ));
    }
    Ok(mode == SharedInputMode::ConsoleRaw)
}

#[test]
fn shared_input_readiness_distinguishes_protected_baseline_from_console_raw() {
    let protected = shared_input_mode_from_flags(true, &["IEXTEN"]).unwrap();
    let raw = shared_input_mode_from_flags(true, &[]).unwrap();
    assert_eq!(protected, SharedInputMode::Protected);
    assert_eq!(raw, SharedInputMode::ConsoleRaw);
    assert_eq!(shared_input_ready(Ok(protected), None, true), Ok(false));
    assert_eq!(shared_input_ready(Ok(raw), None, true), Ok(true));
    assert!(
        shared_input_mode_from_flags(false, &[])
            .unwrap_err()
            .contains("IEXTEN")
    );
    for flag in ["ICANON", "ECHO", "ISIG"] {
        assert!(
            shared_input_mode_from_flags(true, &["IEXTEN", flag])
                .unwrap_err()
                .contains("baseline")
        );
    }
}

#[test]
fn shared_input_readiness_rejects_missing_state_exit_and_expiry_before_ready() {
    assert_eq!(
        shared_input_ready(Err("missing termios".into()), None, true),
        Err("missing termios".into())
    );
    let status = ExitStatus::with_exit_code(0);
    for mode in [SharedInputMode::Protected, SharedInputMode::ConsoleRaw] {
        assert!(
            shared_input_ready(Ok(mode), Some(&status), true)
                .unwrap_err()
                .contains("child exited")
        );
        assert!(
            shared_input_ready(Ok(mode), None, false)
                .unwrap_err()
                .contains("Timed out")
        );
    }
}

#[test]
fn noncanonical_input_readiness_distinguishes_pending_ready_and_expired_states() {
    assert_eq!(
        noncanonical_input_ready(Some(InputMode::Canonical), None, true),
        Ok(false)
    );
    assert_eq!(
        noncanonical_input_ready(Some(InputMode::Noncanonical), None, true),
        Ok(true)
    );
    for mode in [InputMode::Canonical, InputMode::Noncanonical] {
        let error = noncanonical_input_ready(Some(mode), None, false).unwrap_err();
        assert!(
            error.contains("Timed out waiting for dedicated input PTY"),
            "{error}"
        );
        assert!(error.contains(&format!("last mode: {mode:?}")), "{error}");
    }
}

#[test]
fn noncanonical_input_readiness_rejects_missing_termios_and_exited_children() {
    let error = noncanonical_input_ready(None, None, true).unwrap_err();
    assert!(
        error.contains("Could not observe dedicated input PTY termios"),
        "{error}"
    );
    assert!(error.contains("get_termios returned None"), "{error}");

    let status = ExitStatus::with_exit_code(1);
    for mode in [InputMode::Canonical, InputMode::Noncanonical] {
        let error = noncanonical_input_ready(Some(mode), Some(&status), true).unwrap_err();
        assert!(
            error.contains("Terminal child exited before dedicated input PTY readiness"),
            "{error}"
        );
        assert!(error.contains(&format!("{status:?}")), "{error}");
    }
}

struct TerminalSettings {
    cols: u16,
    rows: u16,
    colour: Option<bool>,
    term: &'static str,
    no_color: Option<&'static str>,
    clicolor: Option<&'static str>,
    identity: Option<IdentityFixture>,
    baseline_probe: bool,
}

impl Default for TerminalSettings {
    fn default() -> Self {
        Self {
            cols: 120,
            rows: 24,
            colour: Some(true),
            term: "xterm-256color",
            no_color: None,
            clicolor: None,
            identity: None,
            baseline_probe: false,
        }
    }
}

// Keep stdout and stderr on distinct terminals so stream assertions exercise
// actual cliclack output rather than relying on a combined terminal transcript.
struct Session {
    opening_gap: bool,
    identity: IdentityFixture,
    _terminal_session: MutexGuard<'static, ()>,
    child: Box<dyn Child + Send + Sync>,
    writer: Option<Box<dyn Write + Send>>,
    prompt_terminal: Option<Box<dyn portable_pty::MasterPty + Send>>,
    stdout_terminal: Option<PtyPair>,
    events: Receiver<Event>,
    readers: Vec<JoinHandle<()>>,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    closed: usize,
    finished: bool,
    cols: usize,
    rows: usize,
    spawned_at: std::time::SystemTime,
}

impl Session {
    fn new(directory: &Path, arguments: &[&str], ci: Option<&str>) -> Self {
        Self::spawn(directory, arguments, ci, None)
    }

    fn spawn(
        directory: &Path,
        arguments: &[&str],
        ci: Option<&str>,
        redirect: Option<(&str, &Path)>,
    ) -> Self {
        Self::with_settings(
            directory,
            arguments,
            ci,
            redirect,
            TerminalSettings::default(),
        )
    }

    fn with_settings(
        directory: &Path,
        arguments: &[&str],
        ci: Option<&str>,
        redirect: Option<(&str, &Path)>,
        settings: TerminalSettings,
    ) -> Self {
        let terminal_session = TERMINAL_SESSION
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        Self::spawn_with_lock(
            directory,
            arguments,
            ci,
            redirect,
            terminal_session,
            settings,
        )
    }

    fn spawn_with_lock(
        directory: &Path,
        arguments: &[&str],
        ci: Option<&str>,
        redirect: Option<(&str, &Path)>,
        terminal_session: MutexGuard<'static, ()>,
        settings: TerminalSettings,
    ) -> Self {
        let system = native_pty_system();
        let size = PtySize {
            rows: settings.rows,
            cols: settings.cols,
            pixel_width: 0,
            pixel_height: 0,
        };
        let terminal = system.openpty(size).unwrap();
        let stdout_terminal = system.openpty(size).unwrap();
        let mut command = CommandBuilder::new("/bin/sh");
        let identity = settings.identity.unwrap_or_else(IdentityFixture::new);
        identity.apply(&mut command);
        // console restores the previous input mode between key reads. Preserve
        // queued Backspace/Ctrl-C without changing output newline handling. Use
        // the system utility explicitly: PATH contains only fixture executables.
        // Run before redirection so a dedicated stdin PTY stays canonical until
        // console actually selects it for input. IEXTEN distinguishes the
        // protected baseline from console's per-read raw mode.
        command.args([
            "-c",
            "/bin/stty -icanon -echo -isig iexten min 1 time 0 || exit
if [ \"$BASELINE_PROBE\" = 1 ]; then
  printf 'PTY protected baseline established\\n' >&2
  IFS= read -r baseline_ack || exit
fi
case \"$REDIRECT\" in
stdin) exec \"$@\" </dev/null >\"$RESULT_TTY\";;
stdin-eof) exec \"$@\" <\"$CAPTURE\" >\"$RESULT_TTY\";;
stdout) exec \"$@\" >\"$CAPTURE\";;
stderr) exec \"$@\" >\"$RESULT_TTY\" 2>\"$CAPTURE\";;
*) exec \"$@\" >\"$RESULT_TTY\";;
esac",
            "terminal-test",
            env!("CARGO_BIN_EXE_hydragen"),
        ]);
        command.args(arguments);
        command.cwd(directory);
        command.env("TERM", settings.term);
        command.env("RESULT_TTY", stdout_terminal.master.tty_name().unwrap());
        command.env_remove("CI");
        command.env_remove("REDIRECT");
        command.env(
            "BASELINE_PROBE",
            if settings.baseline_probe { "1" } else { "0" },
        );
        command.env_remove("COLUMNS");
        command.env_remove("CLICOLOR_FORCE");
        command.env_remove("NO_COLOR");
        command.env_remove("CLICOLOR");
        if let Some(colour) = settings.colour {
            command.env_remove("CLICOLOR_FORCE");
            command.env_remove("NO_COLOR");
            command.env_remove("CLICOLOR");
            if colour {
                command.env("CLICOLOR_FORCE", "1");
            } else {
                command.env("NO_COLOR", "1");
                command.env("CLICOLOR", "0");
            }
        }
        if let Some(value) = settings.no_color {
            command.env("NO_COLOR", value);
        }
        if let Some(value) = settings.clicolor {
            command.env("CLICOLOR", value);
        }
        if let Some(ci) = ci {
            command.env("CI", ci);
        }
        if let Some((stream, capture)) = redirect {
            command.env("REDIRECT", stream);
            command.env("CAPTURE", capture);
        }
        let writer = Some(terminal.master.take_writer().unwrap());
        let (sender, events) = mpsc::channel();
        let readers = [
            (false, terminal.master.try_clone_reader().unwrap()),
            (true, stdout_terminal.master.try_clone_reader().unwrap()),
        ]
        .into_iter()
        .map(|(stdout, mut reader)| {
            let sender = sender.clone();
            std::thread::spawn(move || {
                let mut buffer = [0; 4096];
                while let Ok(count) = reader.read(&mut buffer) {
                    if count == 0 {
                        break;
                    }
                    if sender
                        .send(Event::Data(stdout, buffer[..count].to_vec()))
                        .is_err()
                    {
                        return;
                    }
                }
                let _ = sender.send(Event::Closed);
            })
        })
        .collect();
        let spawned_at = std::time::SystemTime::now();
        let child = terminal.slave.spawn_command(command).unwrap();
        drop(terminal.slave);
        Self {
            opening_gap: redirect.is_none()
                && ci.is_none_or(|value| {
                    value.is_empty() || value == "0" || value.eq_ignore_ascii_case("false")
                }),
            identity,
            _terminal_session: terminal_session,
            child,
            writer,
            prompt_terminal: Some(terminal.master),
            stdout_terminal: Some(stdout_terminal),
            events,
            readers,
            stdout: Vec::new(),
            stderr: Vec::new(),
            closed: 0,
            finished: false,
            cols: usize::from(size.cols),
            rows: usize::from(size.rows),
            spawned_at,
        }
    }

    fn receive(&mut self, wait: Duration) {
        match self.events.recv_timeout(wait) {
            Ok(Event::Data(true, data)) => self.stdout.extend(data),
            Ok(Event::Data(false, data)) => self.stderr.extend(data),
            Ok(Event::Closed) => self.closed += 1,
            Err(_) => {}
        }
    }

    fn wait_for(&mut self, message: &str) {
        if message.starts_with("Description (optional") {
            self.skip_unresolved_contacts();
        }
        let deadline = Instant::now() + TIMEOUT;
        while !visible_text(&self.stderr).contains(message) {
            assert!(
                Instant::now() < deadline,
                "Timed out waiting for {message:?}: {}",
                String::from_utf8_lossy(&self.stderr)
            );
            self.receive(Duration::from_millis(10));
        }
    }

    // Existing name-only scenarios explicitly omit new optional contact steps.
    // Observe complete fresh frames after each key, never reuse a historical label.
    fn skip_unresolved_contacts(&mut self) {
        let deadline = Instant::now() + TIMEOUT;
        let mut checkpoint = 0;
        loop {
            let fresh = visible_text(&self.stderr[checkpoint..]).replace('\r', "");
            if let Some((_, frame)) = fresh.rsplit_once("◆  ") {
                let field = frame.lines().next().unwrap_or("");
                if field == "Description (optional)" {
                    return;
                }
                if matches!(field, "Author email (optional)" | "Author URL (optional)")
                    && frame.lines().any(|line| line == "└  ")
                {
                    checkpoint = self.stderr.len();
                    if frame.contains("│  ● ") && focused_author(frame).0 != "Skip" {
                        self.send(b"\x1b[B");
                    } else {
                        self.send(b"\r");
                    }
                    continue;
                }
            }
            assert!(
                Instant::now() < deadline,
                "waiting to omit contacts: {}",
                visible_text(&self.stderr)
            );
            self.receive(Duration::from_millis(10));
        }
    }

    fn send(&mut self, input: &[u8]) {
        let writer = self.writer.as_mut().unwrap();
        writer.write_all(input).unwrap();
        writer.flush().unwrap();
    }

    /// A complete frame is observable before console enters its next raw read.
    /// IEXTEN distinguishes console's raw setup from our protected between-read
    /// baseline. This does not claim that a read syscall is already blocked.
    /// Used only with the normal shared stdin/stderr PTY, not redirected input.
    fn send_key_when_reading(&mut self, input: &[u8]) -> usize {
        assert_eq!(std::str::from_utf8(input).unwrap().chars().count(), 1);
        self.wait_for_shared_input();
        let checkpoint = self.stderr.len();
        self.send(input);
        checkpoint
    }

    fn wait_for_shared_input(&mut self) {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let mode = shared_input_mode(self.prompt_terminal.as_ref().unwrap().as_ref());
            let status = self
                .child
                .try_wait()
                .expect("Could not observe terminal child status");
            match shared_input_ready(mode, status.as_ref(), Instant::now() < deadline) {
                Ok(true) => return,
                Ok(false) => self.receive(Duration::from_millis(1)),
                Err(error) => panic!("{error}; stderr: {}", visible_text(&self.stderr)),
            }
        }
    }

    /// The input-loss fixture redirects stdin to a DIFFERENT PTY. Observe and
    /// write that input terminal, never the still-open prompt terminal.
    fn send_key_on_input(
        &mut self,
        terminal: &dyn portable_pty::MasterPty,
        writer: &mut dyn Write,
        input: &[u8],
    ) -> usize {
        assert_eq!(std::str::from_utf8(input).unwrap().chars().count(), 1);
        self.wait_for_noncanonical_input(terminal);
        let checkpoint = self.stderr.len();
        writer.write_all(input).unwrap();
        writer.flush().unwrap();
        checkpoint
    }

    fn prepare_selector_on_input(
        &mut self,
        terminal: &dyn portable_pty::MasterPty,
        writer: &mut dyn Write,
    ) {
        self.wait_for_frame_since(0, "◆", "Name", "");
        self.answer_text_on_input(terminal, writer, "Name", "example", "Author (optional)");
        self.custom_author_on_input(terminal, writer);
        for (field, answer, next) in [
            ("Author (optional)", "Team", "Author email (optional)"),
            ("Author email (optional)", "", "Author URL (optional)"),
            ("Author URL (optional)", "", "Description (optional)"),
            (
                "Description (optional)",
                "Description",
                "Layer manifest format",
            ),
        ] {
            self.answer_text_on_input(terminal, writer, field, answer, next);
        }
    }

    fn answer_text_on_input(
        &mut self,
        terminal: &dyn portable_pty::MasterPty,
        writer: &mut dyn Write,
        field: &str,
        answer: &str,
        next: &str,
    ) {
        for character in answer.chars() {
            let mut bytes = [0; 4];
            let checkpoint = self.send_key_on_input(
                terminal,
                writer,
                character.encode_utf8(&mut bytes).as_bytes(),
            );
            self.wait_for_frame_since(checkpoint, "◆", field, "");
        }
        let checkpoint = self.send_key_on_input(terminal, writer, b"\r");
        self.wait_for_frame_since(checkpoint, "◆", next, "");
    }

    fn custom_author_on_input(
        &mut self,
        terminal: &dyn portable_pty::MasterPty,
        writer: &mut dyn Write,
    ) {
        let mut frame = self.author_frame();
        for _ in 0..128 {
            let (selected, candidate) = focused_author(&frame);
            self.wait_for_noncanonical_input(terminal);
            let checkpoint = self.stderr.len();
            if selected == "Enter another author" && !candidate {
                writer.write_all(b"\r").unwrap();
                writer.flush().unwrap();
                self.wait_for_frame_since(checkpoint, "◆", "Author (optional)", "");
                let frame = visible_text(&self.stderr[checkpoint..]);
                assert!(!frame.contains('●'), "{frame}");
                return;
            }
            writer.write_all(b"\x1b[B").unwrap();
            writer.flush().unwrap();
            frame = self.author_frame_since(checkpoint);
        }
        panic!("Could not select custom Author on dedicated input PTY: {frame}");
    }

    /// Require a fresh, complete frame, not a label/correction retained anywhere
    /// in transcript history. The footer newline acknowledges the whole redraw.
    fn wait_for_frame_since(&mut self, checkpoint: usize, marker: &str, field: &str, footer: &str) {
        let deadline = Instant::now() + TIMEOUT;
        let header = format!("{marker}  {field}\n");
        let footer_prefix = format!("└  {footer}");
        loop {
            let fresh = visible_text(&self.stderr[checkpoint..]).replace('\r', "");
            if let Some((_, frame)) = fresh.rsplit_once(&header)
                && frame.split_inclusive('\n').any(|line| {
                    line.ends_with('\n')
                        && if footer.is_empty() {
                            line == "└  \n"
                        } else {
                            line.starts_with(&footer_prefix)
                        }
                })
            {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "Timed out waiting for fresh {marker} {field} frame after byte {checkpoint}: {}",
                visible_text(&self.stderr)
            );
            self.receive(Duration::from_millis(10));
        }
    }

    fn edit_text(&mut self, field: &str, text: &str) {
        for character in text.chars() {
            let mut bytes = [0; 4];
            let checkpoint =
                self.send_key_when_reading(character.encode_utf8(&mut bytes).as_bytes());
            self.wait_for_frame_since(checkpoint, "◆", field, "");
        }
    }

    fn wait_for_noncanonical_input(&mut self, input: &dyn MasterPty) {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let mode = input_mode(input);
            let status = self.child.try_wait().expect(
                "Could not observe terminal child status while waiting for dedicated input PTY readiness",
            );
            match noncanonical_input_ready(mode, status.as_ref(), Instant::now() < deadline) {
                Ok(true) => return,
                Ok(false) => self.receive(
                    Duration::from_millis(10)
                        .min(deadline.saturating_duration_since(Instant::now())),
                ),
                Err(error) => panic!(
                    "{error}; closed readers: {}/{}; stderr: {}; stdout: {}",
                    self.closed,
                    self.readers.len(),
                    String::from_utf8_lossy(&self.stderr),
                    String::from_utf8_lossy(&self.stdout)
                ),
            }
        }
    }

    fn author_frame_since(&mut self, offset: usize) -> String {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let text = visible_text(&self.stderr[offset..]);
            if let Some((_, frame)) = text.rsplit_once("Author (optional)")
                && frame.lines().any(|line| line.trim_start().starts_with('└'))
            {
                return frame.to_owned();
            }
            assert!(
                Instant::now() < deadline,
                "Timed out waiting for a complete Author frame: {}",
                String::from_utf8_lossy(&self.stderr)
            );
            self.receive(Duration::from_millis(10));
        }
    }

    fn author_frame(&mut self) -> String {
        self.author_frame_since(0)
    }

    fn contact_frame_since(&mut self, checkpoint: usize, field: &str) -> String {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let text = visible_text(&self.stderr[checkpoint..]).replace('\r', "");
            if let Some((_, frame)) = text.rsplit_once(&format!("◆  {field}\n"))
                // Native scrolling adds ↑/↓ to the footer. Observe a complete
                // fresh frame without requiring the no-scroll footer spelling.
                && frame.lines().any(|line| line.starts_with("└  "))
            {
                return frame.to_owned();
            }
            assert!(
                Instant::now() < deadline,
                "Timed out waiting for fresh {field}: {text}"
            );
            self.receive(Duration::from_millis(10));
        }
    }

    fn focus_contact(&mut self, field: &str, label: &str) -> String {
        let mut frame = self.contact_frame_since(0, field);
        let mut upwards = false;
        for _ in 0..64 {
            if focused_author(&frame).0 == label {
                return frame;
            }
            if focused_author(&frame) == ("Skip", false) {
                upwards = true;
            }
            let checkpoint = self.stderr.len();
            self.send(if upwards { b"\x1b[A" } else { b"\x1b[B" });
            frame = self.contact_frame_since(checkpoint, field);
        }
        panic!("Could not select {field} {label}: {frame}");
    }

    fn focus_author(&mut self, label: &str, action: bool) -> String {
        let mut frame = self.author_frame();
        let mut upwards = false;
        for _ in 0..128 {
            let (selected, candidate) = focused_author(&frame);
            // Actions have no source hint. A candidate literally named Skip or
            // Enter another author has a hint and is a different typed value.
            if selected == label && candidate != action {
                return frame;
            }
            // Native selection stops at the last row rather than wrapping. Once
            // Skip is reached, search upwards through the same frozen choices.
            if selected == "Skip" && !candidate {
                upwards = true;
            }
            let offset = self.stderr.len();
            self.send(if upwards { b"\x1b[A" } else { b"\x1b[B" });
            frame = self.author_frame_since(offset);
        }
        panic!("Could not select author {label:?}: {frame}");
    }

    fn choose_author(&mut self, label: &str, action: bool) {
        self.focus_author(label, action);
        self.send(b"\r");
    }

    fn screen(&self) -> String {
        TerminalScreen::render(&self.stderr, self.cols, self.rows)
    }

    fn custom_author(&mut self) {
        self.choose_author("Enter another author", true);
        // The action is followed by another Author prompt, never editable
        // prefilling. Wait for its complete frame before sending text.
        let offset = self.stderr.len();
        let frame = self.author_frame_since(offset);
        assert!(!frame.contains('●'), "{frame}");
        assert!(!frame.contains(DEFAULT_AUTHOR), "{frame}");
    }

    fn skip_author(&mut self) {
        self.choose_author("Skip", true);
        self.wait_for("Description (optional");
    }

    fn choose_format(&mut self, directory: &Path, format: LayerManifestFormat) {
        self.wait_for("Layer manifest format");
        self.wait_for("jsonc");
        assert_no_layer_manifests(directory);
        for _ in 0..LayerManifestFormat::ALL
            .iter()
            .position(|item| *item == format)
            .unwrap()
        {
            self.send(b"\x1b[B");
        }
        self.send(b"\r");
    }

    fn finish(&mut self) -> ExitStatus {
        let deadline = Instant::now() + TIMEOUT;
        let mut status = None;
        loop {
            if status.is_none() {
                status = self.child.try_wait().unwrap();
            }
            if let Some(status) = &status {
                self.writer.take();
                self.prompt_terminal.take();
                self.stdout_terminal.take();
                if self.closed == self.readers.len() {
                    self.finished = true;
                    return status.clone();
                }
            }
            assert!(
                Instant::now() < deadline,
                "Terminal child did not finish (child status: {status:?}, closed readers: {}/{}): {}",
                self.closed,
                self.readers.len(),
                String::from_utf8_lossy(&self.stderr)
            );
            self.receive(Duration::from_millis(10));
        }
    }

    fn assert_no_prompts(&self) {
        let stderr = visible_text(&self.stderr);
        self.assert_no_header();
        assert!(!stderr.contains("Author (optional"), "{stderr}");
        assert!(!stderr.contains("Layer manifest format"), "{stderr}");
        for frame in ['┌', '│', '└', '◇', '◆'] {
            assert!(!stderr.contains(frame), "{stderr}");
        }
    }

    fn assert_no_header(&self) {
        for output in [&self.stderr, &self.stdout] {
            let text = visible_text(output);
            assert!(!text.contains("Hydragen"), "{text}");
            assert!(!text.lines().any(|line| line.trim() == "INIT"), "{text}");
            assert!(
                !text.chars().any(|c| ('\u{2800}'..='\u{28ff}').contains(&c)),
                "{text}"
            );
        }
    }

    fn assert_plain(&self) {
        let stderr = String::from_utf8_lossy(&self.stderr);
        assert!(!self.stderr.contains(&b'\x1b'), "{stderr}");
        assert!(!self.stdout.contains(&b'\x1b'));
        for output in [&self.stderr, &self.stdout] {
            let text = visible_text(output);
            for icon in ['✓', '▲', '✕'] {
                assert!(!text.contains(icon), "{text}");
            }
        }
    }

    fn assert_guided_success(&self, directory: &Path, format: LayerManifestFormat) {
        assert!(
            self.stdout.is_empty(),
            "{:?}",
            String::from_utf8_lossy(&self.stdout)
        );
        let text = visible_text(&self.stderr);
        let completion = format!(
            "Layer initialised, layer manifest created at: {}",
            format.filename()
        );
        assert_eq!(text.matches(&completion).count(), 1, "{text}");
        assert_eq!(text.matches("Layer initialised").count(), 1, "{text}");
        let completion_line = text
            .lines()
            .find(|line| line.contains(&completion))
            .unwrap();
        assert!(
            !completion_line.contains(&directory.display().to_string()),
            "{completion_line}"
        );
        assert!(!text.contains("Initialised layer:"), "{text}");
    }

    fn context_diagnostics(&self) -> String {
        format!(
            "Terminal child spawn: {:?}; diagnostic capture: {:?}\n\
             Git calls: {}\nGitHub calls: {}\n{}",
            self.spawned_at,
            std::time::SystemTime::now(),
            self.identity.calls("git"),
            self.identity.calls("gh"),
            self.identity.git_diagnostics(),
        )
    }

    fn evidence(&self, label: &str) {
        if let Some(directory) = std::env::var_os("HYDRAGEN_OPERATION_EVIDENCE") {
            fs::create_dir_all(&directory).unwrap();
            if std::env::var_os("HYDRAGEN_CONTEXT_TRACE").is_some() {
                let mut times = vec![
                    (
                        "terminal-child-spawn",
                        self.spawned_at
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_nanos()
                            .to_string(),
                    ),
                    (
                        "evidence-capture",
                        std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_nanos()
                            .to_string(),
                    ),
                ];
                for name in [
                    "git-trace.json",
                    "git-lifecycle",
                    "git-calls",
                    "gh-calls",
                    "git-environment",
                    "identity-pid",
                    "context-pid",
                ] {
                    if let Ok(bytes) = fs::read(self.identity.path().join(name)) {
                        let modified = fs::metadata(self.identity.path().join(name))
                            .unwrap()
                            .modified()
                            .unwrap()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_nanos()
                            .to_string();
                        times.push((name, modified));
                        fs::write(Path::new(&directory).join(format!("{label}.{name}")), bytes)
                            .unwrap();
                    }
                }
                fs::write(
                    Path::new(&directory).join(format!("{label}.fixture-times.json")),
                    serde_json::to_vec_pretty(&times).unwrap(),
                )
                .unwrap();
            }
            for (stream, bytes) in [("stdout", &self.stdout), ("stderr", &self.stderr)] {
                let base = Path::new(&directory).join(format!("{label}.{stream}"));
                fs::write(base.with_extension(format!("{stream}.ansi.txt")), bytes).unwrap();
                fs::write(
                    base.with_extension(format!("{stream}.plain.txt")),
                    visible_text(bytes).replace('\r', ""),
                )
                .unwrap();
            }
            fs::write(
                Path::new(&directory).join(format!("{label}.screen.txt")),
                self.screen(),
            )
            .unwrap();
        }
    }

    fn assert_compact_success(&self, format: LayerManifestFormat, styled: bool) {
        self.assert_no_prompts();
        assert!(self.stderr.is_empty());
        let expected = format!(
            "Layer initialised, layer manifest created at: {}\r\n",
            format.filename()
        );
        let text = visible_text(&self.stdout);
        let expected = if styled {
            format!("✓ {expected}")
        } else {
            expected
        };
        assert_eq!(
            text,
            format!("{}{expected}", if self.opening_gap { "\r\n" } else { "" })
        );
        if styled {
            assert_style(&self.stdout, "✓", |style| style.foreground == Some(32));
            assert_style(
                &self.stdout,
                "Layer initialised, layer manifest created at:",
                |style| style.foreground == Some(32),
            );
            assert_style(&self.stdout, format.filename(), |style| {
                style.bold && style.foreground == Some(32)
            });
        } else {
            self.assert_plain();
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if !self.finished {
            let _ = self.child.kill();
            let deadline = Instant::now() + Duration::from_millis(500);
            while Instant::now() < deadline {
                if !matches!(self.child.try_wait(), Ok(None)) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        }
        self.writer.take();
        self.prompt_terminal.take();
        self.stdout_terminal.take();
        for reader in self.readers.drain(..) {
            // A descendant retaining the PTY must not hang the test runner.
            if reader.is_finished() {
                let _ = reader.join();
            }
        }
    }
}

// A physical hangup must not use the library writer's synthetic EOT-on-drop.
fn close_only_pty_writer(terminal: &dyn portable_pty::MasterPty) -> fs::File {
    use std::os::fd::BorrowedFd;
    // portable-pty's take_writer() sends newline + VEOF in its Drop. That can
    // submit a selector BEFORE the master hangs up. A plain duplicated File
    // closes without injecting any input. The original master remains owned by
    // the caller throughout this immediate duplication.
    let descriptor = terminal.as_raw_fd().expect("Unix PTY master descriptor");
    // SAFETY: terminal owns descriptor and stays borrowed until dup completes.
    let descriptor = unsafe { BorrowedFd::borrow_raw(descriptor) };
    fs::File::from(descriptor.try_clone_to_owned().unwrap())
}

// Match visible text even when cliclack styles parts of labels or defaults.
fn visible_text(bytes: &[u8]) -> String {
    console::strip_ansi_codes(&String::from_utf8_lossy(bytes)).into_owned()
}

// Focused candidates have a renderer-owned source summary; raw names, including
// leading emoji or parentheses, are never stripped or interpreted as decoration.
fn focused_author(frame: &str) -> (&str, bool) {
    let item = frame
        .lines()
        .find_map(|line| line.strip_prefix("│  ● "))
        .expect("Author must be a native selector");
    // The final parenthesised suffix is renderer-owned; parentheses in the
    // original name are retained. Actions have no source suffix.
    match item.rsplit_once(" (") {
        Some((name, hint)) if hint.ends_with(')') => (name, true),
        _ => (item, false),
    }
}

fn author_detail(frame: &str) -> String {
    frame
        .lines()
        .find_map(|line| line.strip_prefix("│  ● "))
        .and_then(|line| line.rsplit_once(" ("))
        .and_then(|(_, hint)| hint.strip_suffix(')'))
        .unwrap_or_default()
        .to_owned()
}

fn author_rows(frame: &str) -> Vec<&str> {
    frame
        .lines()
        .filter_map(|line| {
            line.strip_prefix("│  ● ")
                .or_else(|| line.strip_prefix("│  ○ "))
        })
        .collect()
}

fn author_screen(screen: &str) -> &str {
    selector_screen(screen, "Author (optional)")
}

fn selector_screen<'a>(screen: &'a str, field: &str) -> &'a str {
    // Compare the picker and its physical wrapping, not older prompt history:
    // native redraw can scroll that history at a short viewport's top edge.
    screen
        .split_once(&format!("◆  {field}"))
        .expect("visible picker")
        .1
        .trim_end_matches('\n')
}

// These screen fixtures have no parentheses in their names. Exclude the prompt's
// own "(optional)" when counting inline source suffixes in the visible viewport.
fn inline_source_count(screen: &str) -> usize {
    screen
        .lines()
        .filter(|line| !line.starts_with("◆  Author (optional)"))
        .map(|line| line.matches(" (").count())
        .sum()
}

// A deliberately small terminal screen for the controls emitted by console's
// prompt redraws. Unlike stripping ANSI, it applies erasure/cursor movement and
// viewport scrolling, so old hints in the byte history cannot satisfy assertions.
struct TerminalScreen {
    cells: Vec<Vec<String>>,
    row: usize,
    col: usize,
    cols: usize,
}

impl TerminalScreen {
    fn render(bytes: &[u8], cols: usize, rows: usize) -> String {
        let mut screen = Self {
            cells: vec![vec![String::new(); cols]; rows],
            row: 0,
            col: 0,
            cols,
        };
        let raw = String::from_utf8_lossy(bytes);
        let mut chars = raw.chars().peekable();
        while let Some(character) = chars.next() {
            match character {
                '\x1b' if chars.peek() == Some(&'[') => {
                    chars.next();
                    let mut parameters = String::new();
                    for control in chars.by_ref() {
                        if ('@'..='~').contains(&control) {
                            screen.control(control, &parameters);
                            break;
                        }
                        parameters.push(control);
                    }
                }
                '\r' => screen.col = 0,
                '\n' => screen.newline(),
                '\x08' => screen.col = screen.col.saturating_sub(1),
                character if !character.is_control() => {
                    // Measure variation selectors with their base glyph, so an
                    // emoji such as the pencil occupies its full display width.
                    let mut glyph = character.to_string();
                    while let Some(next) = chars.peek()
                        && !next.is_control()
                        && console::measure_text_width(&next.to_string()) == 0
                    {
                        glyph.push(chars.next().unwrap());
                    }
                    screen.write(&glyph);
                }
                _ => {}
            }
        }
        screen
            .cells
            .iter()
            .map(|line| {
                line.iter()
                    .map(|cell| match cell.as_str() {
                        "" => " ",
                        "\0" => "",
                        cell => cell,
                    })
                    .collect::<String>()
                    .trim_end()
                    .to_owned()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn newline(&mut self) {
        self.row += 1;
        if self.row == self.cells.len() {
            self.cells.remove(0);
            self.cells.push(vec![String::new(); self.cols]);
            self.row -= 1;
        }
    }

    fn write(&mut self, glyph: &str) {
        let width = console::measure_text_width(glyph);
        if width == 0 {
            if self.col > 0 {
                self.cells[self.row][self.col.min(self.cols) - 1].push_str(glyph);
            }
            return;
        }
        if self.col + width > self.cols {
            self.col = 0;
            self.newline();
        }
        self.cells[self.row][self.col] = glyph.to_owned();
        for col in self.col + 1..self.col + width {
            // A wide character's continuation is not another printable space.
            self.cells[self.row][col] = "\0".into();
        }
        self.col += width;
    }

    fn control(&mut self, control: char, parameters: &str) {
        let count = parameters.parse::<usize>().unwrap_or(1).max(1);
        match control {
            'A' => self.row = self.row.saturating_sub(count),
            'B' => self.row = (self.row + count).min(self.cells.len() - 1),
            'C' => self.col = (self.col + count).min(self.cols - 1),
            'D' => self.col = self.col.saturating_sub(count),
            'G' => self.col = (count - 1).min(self.cols - 1),
            'K' => {
                let range = match parameters {
                    "1" => 0..(self.col + 1).min(self.cols),
                    "2" => 0..self.cols,
                    _ => self.col.min(self.cols)..self.cols,
                };
                for col in range {
                    self.cells[self.row][col].clear();
                }
            }
            'J' if parameters == "2" => {
                for line in &mut self.cells {
                    for cell in line {
                        cell.clear();
                    }
                }
            }
            'm' | 'h' | 'l' => {} // Style and cursor visibility do not change cells.
            _ => panic!("Unsupported terminal control: CSI {parameters}{control}"),
        }
    }
}

#[test]
fn terminal_screen_applies_redraw_erasure_wrapping_and_wide_columns() {
    assert_eq!(
        TerminalScreen::render(b"old hint\r\x1b[2Knew", 10, 2),
        "new\n"
    );
    assert_eq!(
        TerminalScreen::render("配置abc\r\nlast\x1b[1A\r\x1b[2Kshort".as_bytes(), 8, 2)
            .replace('\0', ""),
        "short\nlast"
    );
    assert_eq!(TerminalScreen::render(b"123456789", 4, 2), "5678\n9");
    assert_eq!(console::measure_text_width("✏️"), 2);
    assert_eq!(
        TerminalScreen::render("abc✏️x".as_bytes(), 4, 2),
        "abc\n✏️x"
    );
}

#[derive(Clone, Copy, Debug, Default)]
struct TextStyle {
    foreground: Option<u16>,
    bold: bool,
    dim: bool,
    italic: bool,
}

// Inspect accepted SGR byte spans, not terminal pixels. Cursor movement used by
// cliclack's editor is deliberately independent from colour/style eligibility.
fn styled_characters(bytes: &[u8]) -> Vec<(char, TextStyle)> {
    let raw = String::from_utf8_lossy(bytes);
    let mut chars = raw.chars().peekable();
    let mut style = TextStyle::default();
    let mut result = Vec::new();
    while let Some(character) = chars.next() {
        if character == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            let mut parameters = String::new();
            for control in chars.by_ref() {
                if ('@'..='~').contains(&control) {
                    if control == 'm' {
                        for code in parameters
                            .split(';')
                            .map(|code| code.parse::<u16>().unwrap_or(0))
                        {
                            match code {
                                0 => style = TextStyle::default(),
                                1 => style.bold = true,
                                2 => style.dim = true,
                                3 => style.italic = true,
                                22 => {
                                    style.bold = false;
                                    style.dim = false;
                                }
                                23 => style.italic = false,
                                30..=37 | 90..=97 => style.foreground = Some(code),
                                39 => style.foreground = None,
                                _ => {}
                            }
                        }
                    }
                    break;
                }
                parameters.push(control);
            }
        } else {
            result.push((character, style));
        }
    }
    result
}

fn assert_style(bytes: &[u8], text: &str, matches: impl Fn(TextStyle) -> bool) {
    let characters = styled_characters(bytes);
    let needle: Vec<_> = text.chars().collect();
    let matching: Vec<_> = characters
        .windows(needle.len())
        .filter(|window| window.iter().map(|(c, _)| *c).eq(needle.iter().copied()))
        .collect();
    assert!(
        !matching.is_empty(),
        "Missing {text:?}: {}",
        String::from_utf8_lossy(bytes)
    );
    for window in matching {
        assert!(
            window.iter().all(|(_, style)| matches(*style)),
            "Incorrect style for {text:?}: {window:?}"
        );
    }
}

fn assert_no_sgr(bytes: &[u8]) {
    assert!(
        styled_characters(bytes).iter().all(|(_, style)| {
            style.foreground.is_none() && !style.bold && !style.dim && !style.italic
        }),
        "{}",
        String::from_utf8_lossy(bytes)
    );
    let raw = String::from_utf8_lossy(bytes);
    assert!(
        !raw.split("\x1b[").skip(1).any(|part| part
            .find('m')
            .is_some_and(|end| { part[..end].chars().all(|c| c.is_ascii_digit() || c == ';') })),
        "{raw}"
    );
}

fn selector_summary(transcript: &str) -> &str {
    // The subsequent completion legitimately names layer.<extension>; only the
    // completed selector line must keep its extension-only choice label.
    transcript
        .rsplit_once("Layer manifest format")
        .unwrap()
        .1
        .lines()
        .find(|line| {
            line.split_whitespace().any(|word| {
                LayerManifestFormat::ALL
                    .iter()
                    .any(|format| word == format.extension())
            })
        })
        .unwrap()
}

fn author_summary(transcript: &str) -> &str {
    let boundary = [
        "Author email (optional)",
        "Author URL (optional)",
        "Description (optional)",
    ]
    .iter()
    .filter_map(|field| transcript.find(field))
    .min()
    .unwrap();
    transcript[..boundary]
        .rsplit_once("Author (optional)")
        .unwrap()
        .1
}

fn github_fixture(organisations: Value) -> IdentityFixture {
    let fixture = IdentityFixture::new();
    fixture.github(
        json!({"name": "Fixture GitHub person", "login": "fixture-person"}),
        json!({"data": {"viewer": {
            "login": "fixture-person",
            "organizations": {
                "nodes": organisations,
                "pageInfo": {"hasNextPage": false, "endCursor": null}
            }
        }}}),
    );
    fixture
}

fn finish_after_author(session: &mut Session, directory: &Path) {
    session.wait_for("Description (optional");
    assert_no_layer_manifests(directory);
    session.send(b"\r");
    session.choose_format(directory, LayerManifestFormat::Yaml);
    assert!(session.finish().success());
    session.assert_guided_success(directory, LayerManifestFormat::Yaml);
}

fn contextual_identity(host: &str, scopes: Option<&str>) -> IdentityFixture {
    let identity = IdentityFixture::new().with_github_host(host);
    identity.github_with_scopes(
        json!({"name":"Fixture GitHub person","login":"fixture-person","email":"private-rest@example.invalid"}),
        json!({"data":{"viewer":{"login":"fixture-person","organizations":{
            "nodes":[
                {"name":"Context organisation","login":"context-org","email":"team@example.invalid","websiteUrl":"https://team.example.invalid","url":format!("https://{host}/context-org")},
                {"name":"Z unrelated organisation","login":"unrelated-org"}
            ],
            "pageInfo":{"hasNextPage":false,"endCursor":null}
        }}}}),
        scopes,
    );
    identity
}

fn assert_context_request_boundary(identity: &IdentityFixture, host: &str) {
    let calls = identity.calls("gh");
    assert_eq!(calls.lines().count(), 2, "{calls}");
    assert!(
        calls
            .lines()
            .all(|line| line.starts_with(&format!("api --hostname {host} "))),
        "{calls}"
    );
    assert!(
        calls.contains("user --include") && calls.contains("graphql"),
        "{calls}"
    );
    for forbidden in ["auth ", "repos/", "orgs/", "user/emails"] {
        assert!(!calls.contains(forbidden), "{calls}");
    }
    identity.assert_read_only_git();
}

#[test]
fn contextual_organisation_rows_and_contacts_stay_stable_at_review_widths() {
    let host = "context-abcdefghijklmnopqrstuvwxyz.enterprise.example";
    for cols in [40, 60, 80] {
        for (term, colour) in [
            ("xterm-256color", true),
            ("xterm-256color", false),
            ("dumb", false),
        ] {
            let directory = tempdir().unwrap();
            let identity = contextual_identity(host, Some("read:user")).with_git_trace();
            let remote = format!("git@{host}:context-org/repository-path-not-for-display.git");
            identity.repository(directory.path(), &[&remote]);
            identity.git_config(directory.path(), "author.name", DEFAULT_AUTHOR);
            identity.git_config(directory.path(), "author.email", "operator@example.invalid");
            identity.git_config(directory.path(), "user.name", "Context organisation");
            identity.git_config(directory.path(), "user.email", "first@example.invalid");
            identity.git_config(directory.path(), "user.email", "second@example.invalid");
            let config = fs::read(directory.path().join(".git/config")).unwrap();
            let mut session = Session::with_settings(
                directory.path(),
                &["init"],
                None,
                None,
                TerminalSettings {
                    cols,
                    rows: 40,
                    term,
                    colour: Some(colour),
                    identity: Some(identity),
                    ..Default::default()
                },
            );
            session.wait_for("Name");
            let layer_name = directory.path().file_name().unwrap().to_str().unwrap();
            session.wait_for(layer_name);
            session.send(b"\r");
            let initial = session.author_frame();
            session.evidence(&format!("context-author-active-{cols}-{term}-{colour}"));
            let detail = format!("Git, GitHub organisation on {host}, GitHub remote on {host}");
            assert_eq!(
                focused_author(&initial),
                ("Context organisation", true),
                "{cols} columns, {term}, colour {colour}: {initial}\nGit calls: {}\nGitHub calls: {}\nTerminal child spawn: {:?}\n{}",
                session.identity.calls("git"),
                session.identity.calls("gh"),
                session.spawned_at,
                session.identity.git_diagnostics(),
            );
            assert_eq!(author_detail(&initial), detail);
            let rows = author_rows(&initial);
            assert!(
                rows[0].starts_with("Context organisation") && rows[1].starts_with(DEFAULT_AUTHOR),
                "{initial}"
            );
            let initial_screen = author_screen(&session.screen()).replace('●', "○");
            assert!(
                initial_screen
                    .split_whitespace()
                    .collect::<String>()
                    .contains(&detail.split_whitespace().collect::<String>()),
                "wrapped context source is missing: {initial_screen}"
            );
            // The native picker shows at most seven logical rows. Compare
            // physical wrapping while the visible rows are the same, then
            // navigate the remaining alternatives/actions through scrolling.
            let moved = session.focus_author(DEFAULT_AUTHOR, false);
            assert_eq!(author_rows(&moved), rows);
            assert_eq!(
                author_screen(&session.screen()).replace('●', "○"),
                initial_screen
            );
            let moved = session.focus_author("Context organisation", false);
            assert_eq!(author_rows(&moved), rows);
            assert_eq!(
                author_screen(&session.screen()).replace('●', "○"),
                initial_screen
            );
            for (label, action) in [
                (DEFAULT_AUTHOR, false),
                ("Fixture GitHub person", false),
                ("Z unrelated organisation", false),
                ("Enter another author", true),
                ("Skip", true),
                ("Context organisation", false),
            ] {
                let frame = session.focus_author(label, action);
                assert_eq!(focused_author(&frame), (label, !action), "{frame}");
                for row in author_rows(&frame) {
                    if let Some(previous) = rows.iter().find(|previous| {
                        previous
                            .split_once(" (")
                            .map_or(**previous, |(name, _)| name)
                            == row.split_once(" (").map_or(row, |(name, _)| name)
                    }) {
                        assert_eq!(
                            row, *previous,
                            "source text changed during native scrolling: {frame}"
                        );
                    }
                }
                if action {
                    assert_eq!(author_detail(&frame), "");
                }
            }
            if colour {
                assert_style(&session.stderr, " (Git, GitHub organisation", |style| {
                    style.dim && !style.bold && style.foreground.is_none()
                });
            }
            assert_no_layer_manifests(directory.path());
            let checkpoint = session.stderr.len();
            session.send(b"\r");
            let email = session.contact_frame_since(checkpoint, "Author email (optional)");
            assert_eq!(
                author_rows(&email),
                [
                    "second@example.invalid (Git)",
                    "first@example.invalid (Git)",
                    &format!("team@example.invalid (GitHub organisation on {host})"),
                    "Enter another email",
                    "Skip"
                ]
            );
            for forbidden in [
                "GitHub remote",
                "operator@example.invalid",
                "private-rest@example.invalid",
                "repository-path-not-for-display",
            ] {
                assert!(!email.contains(forbidden), "{email}");
            }
            let initial_email =
                selector_screen(&session.screen(), "Author email (optional)").replace('●', "○");
            for label in [
                "first@example.invalid",
                "team@example.invalid",
                "Enter another email",
                "Skip",
            ] {
                let frame = session.focus_contact("Author email (optional)", label);
                assert_eq!(author_rows(&frame), author_rows(&email));
                assert_eq!(
                    selector_screen(&session.screen(), "Author email (optional)").replace('●', "○"),
                    initial_email
                );
            }
            // Neither omitting email nor entering an unrelated custom address
            // may filter the organisation's URL evidence.
            let checkpoint = if cols == 60 {
                session.focus_contact("Author email (optional)", "Enter another email");
                let checkpoint = session.stderr.len();
                session.send(b"\r");
                let custom = session.contact_frame_since(checkpoint, "Author email (optional)");
                assert!(
                    !custom.contains('●') && !custom.contains("@example.invalid"),
                    "{custom}"
                );
                let checkpoint = session.stderr.len();
                session.send(b"custom@example.invalid\r");
                checkpoint
            } else {
                let checkpoint = session.stderr.len();
                session.send(b"\r");
                checkpoint
            };
            let url = session.contact_frame_since(checkpoint, "Author URL (optional)");
            assert_eq!(
                author_rows(&url),
                [
                    format!("https://team.example.invalid (GitHub organisation on {host})"),
                    format!("https://{host}/context-org (GitHub organisation on {host})"),
                    "Enter another URL".into(),
                    "Skip".into()
                ]
            );
            assert!(
                !url.contains("GitHub remote") && !url.contains("repository-path-not-for-display"),
                "{url}"
            );
            session.evidence(&format!("context-url-active-{cols}-{term}-{colour}"));
            let checkpoint = session.stderr.len();
            session.send(b"\r");
            session.wait_for_frame_since(checkpoint, "◆", "Description (optional)", "");
            finish_after_author(&mut session, directory.path());
            let mut expected = json!({"name":layer_name,"author":{"name":"Context organisation","url":"https://team.example.invalid"}});
            if cols == 60 {
                expected["author"]["email"] = json!("custom@example.invalid");
            }
            assert_eq!(layer_manifest(directory.path()), expected);
            assert_eq!(
                fs::read(directory.path().join(".git/config")).unwrap(),
                config
            );
            let text = visible_text(&session.stderr);
            for forbidden in [
                remote.as_str(),
                "repository-path-not-for-display",
                "private-rest@example.invalid",
            ] {
                assert!(!text.contains(forbidden), "{text}");
            }
            let summary = author_summary(&text);
            assert!(
                summary.contains("Context organisation") && !summary.contains("GitHub"),
                "{summary}"
            );
            let format = text.rsplit_once("◆  Layer manifest format").unwrap().1;
            assert!(
                !format.contains("GitHub") && format.contains("yaml"),
                "{format}"
            );
            if !colour {
                assert_no_sgr(&session.stderr);
            }
            assert_context_request_boundary(&session.identity, host);
            session.evidence(&format!("context-complete-{cols}-{term}-{colour}"));
        }
    }
}

#[test]
fn contextual_ranking_preserves_declared_individual_and_team_order_and_other_selection() {
    for cols in [40, 60, 80] {
        for declared in [
            "Declared individual",
            "Declared team",
            "Context organisation",
        ] {
            let directory = tempdir().unwrap();
            let identity = contextual_identity("github.com", Some("read:user"));
            identity.repository(
                directory.path(),
                &["https://github.com/context-org/private-repository-canary.git"],
            );
            let package = json!({"name":"not-the-layer-name","author":{"name":declared,"email":"declared@example.invalid"}}).to_string();
            fs::write(directory.path().join("package.json"), &package).unwrap();
            fs::write(
                directory.path().join("Cargo.toml"),
                "[package]\nauthors = ['Second declared author', 'Third declared author']\n",
            )
            .unwrap();
            let mut session = Session::with_settings(
                directory.path(),
                &["init"],
                None,
                None,
                TerminalSettings {
                    cols,
                    rows: 32,
                    identity: Some(identity),
                    ..Default::default()
                },
            );
            session.wait_for("Name");
            session.send(b"\r");
            let initial = session.author_frame();
            session.evidence(&format!("context-declared-active-{cols}-{declared}"));
            assert_eq!(focused_author(&initial), (declared, true), "{initial}");
            let rows = author_rows(&initial);
            assert!(
                rows[0].starts_with(declared)
                    && rows[1].starts_with("Second declared author")
                    && rows[2].starts_with("Third declared author"),
                "{initial}"
            );
            let organisation = session.focus_author("Context organisation", false);
            session.evidence(&format!("context-declared-organisation-{cols}-{declared}"));
            assert_eq!(
                organisation.matches("Context organisation (").count(),
                1,
                "{organisation}"
            );
            assert!(
                author_detail(&organisation).ends_with("GitHub organisation, GitHub remote"),
                "{organisation}"
            );
            if declared != "Context organisation" {
                assert!(rows[3].starts_with("Context organisation"), "{initial}");
            }
            // A promoted default never prevents choosing an unrelated identity.
            session.choose_author(DEFAULT_AUTHOR, false);
            finish_after_author(&mut session, directory.path());
            let layer_name = directory.path().file_name().unwrap().to_str().unwrap();
            assert_eq!(
                layer_manifest(directory.path()),
                json!({"name":layer_name,"author":{"name":DEFAULT_AUTHOR}})
            );
            assert_eq!(
                fs::read_to_string(directory.path().join("package.json")).unwrap(),
                package
            );
            assert_context_request_boundary(&session.identity, "github.com");
            session.evidence(&format!("context-declared-{cols}-{declared}"));
        }
    }
}

#[test]
fn context_promotion_survives_missing_or_insufficient_optional_viewer_email_scope() {
    for scopes in [None, Some("admin:public_key, gist, read:org, repo")] {
        let directory = tempdir().unwrap();
        let identity = contextual_identity("github.com", scopes);
        identity.repository(
            directory.path(),
            &["git@github.com:context-org/scope-regression.git"],
        );
        fs::write(identity.path().join("reject-viewer-email"), "").unwrap();
        let mut session = Session::with_settings(
            directory.path(),
            &["init"],
            None,
            None,
            TerminalSettings {
                identity: Some(identity),
                ..Default::default()
            },
        );
        session.wait_for("Name");
        session.send(b"example\r");
        let frame = session.author_frame();
        session.evidence(if scopes.is_some() {
            "context-scope-active-insufficient"
        } else {
            "context-scope-active-missing"
        });
        assert_eq!(
            focused_author(&frame),
            ("Context organisation", true),
            "{frame}\nScopes: {scopes:?}\nGit calls: {}\nGitHub calls: {}",
            session.identity.calls("git"),
            session.identity.calls("gh")
        );
        assert_eq!(author_detail(&frame), "GitHub organisation, GitHub remote");
        let checkpoint = session.stderr.len();
        session.send(b"\r");
        let email = session.contact_frame_since(checkpoint, "Author email (optional)");
        assert!(
            email.contains("team@example.invalid (GitHub organisation)"),
            "{email}"
        );
        assert!(
            !email.contains("private-rest@example.invalid") && !email.contains("GitHub remote")
        );
        let checkpoint = session.stderr.len();
        session.send(b"\r");
        session.contact_frame_since(checkpoint, "Author URL (optional)");
        session.focus_contact("Author URL (optional)", "Skip");
        let checkpoint = session.stderr.len();
        session.send(b"\r");
        session.wait_for_frame_since(checkpoint, "◆", "Description (optional)", "");
        finish_after_author(&mut session, directory.path());
        assert_eq!(
            layer_manifest(directory.path()),
            json!({"name":"example","author":{"name":"Context organisation","email":"team@example.invalid"}})
        );
        assert_context_request_boundary(&session.identity, "github.com");
        assert!(
            !session
                .identity
                .calls("gh")
                .contains("viewer { login email")
        );
        session.evidence(if scopes.is_some() {
            "context-promotion-insufficient-email-scope"
        } else {
            "context-promotion-missing-email-scope"
        });
    }
}

#[test]
fn unsupported_ambiguous_unmatched_and_personal_fork_context_stays_neutral() {
    for origins in [
        vec![],
        vec!["git@github.com:fixture-person/personal-fork.git"],
        vec![
            "https://github.com/context-org/one.git",
            "https://github.com/context-org/two.git",
        ],
        vec!["https://github.com/nonmember-org/repository.git"],
        vec!["git@ssh-alias:context-org/repository.git"],
        vec!["https://different.example/context-org/repository.git"],
        vec!["https://credential-user:credential-password@github.com/context-org/repository.git"],
        vec!["https://github.com/context-org/repository.git?secret-query-canary"],
        vec!["https://github.com/context-org/../repository.git"],
        vec!["https://github.com/context-org/repo%2fsitory.git"],
        vec!["ext::sh -c 'touch executed-remote-canary'"],
        vec!["https://github.com/context-org/one.git\nhttps://github.com/context-org/two.git"],
    ] {
        let directory = tempdir().unwrap();
        let identity = contextual_identity("github.com", Some("read:user"));
        identity.repository(directory.path(), &origins);
        identity.git_config(
            directory.path(),
            "remote.upstream.url",
            "https://github.com/context-org/upstream-not-for-display.git",
        );
        identity.git_config(
            directory.path(),
            "remote.origin.pushurl",
            "https://github.com/context-org/push-only-not-for-display.git",
        );
        let mut session = Session::with_settings(
            directory.path(),
            &["init"],
            None,
            None,
            TerminalSettings {
                identity: Some(identity),
                ..Default::default()
            },
        );
        session.wait_for("Name");
        session.send(b"example\r");
        let frame = session.author_frame();
        assert_eq!(
            focused_author(&frame),
            (DEFAULT_AUTHOR, true),
            "{origins:?}: {frame}"
        );
        let organisation = session.focus_author("Context organisation", false);
        assert_eq!(
            author_detail(&organisation),
            "GitHub organisation",
            "{origins:?}: {organisation}"
        );
        session.skip_author();
        finish_after_author(&mut session, directory.path());
        assert_eq!(layer_manifest(directory.path()), json!({"name":"example"}));
        let text = visible_text(&session.stderr);
        for forbidden in [
            "GitHub remote",
            "Warning:",
            "credential-user",
            "credential-password",
            "secret-query-canary",
            "upstream-not-for-display",
            "push-only-not-for-display",
            "executed-remote-canary",
        ] {
            assert!(!text.contains(forbidden), "{origins:?}: {text}");
        }
        assert!(!directory.path().join("executed-remote-canary").exists());
        assert_context_request_boundary(&session.identity, "github.com");
    }
}

#[test]
fn effective_origin_equivalence_linked_roots_and_global_nonrepository_context_use_real_git() {
    for mode in [
        "effective-url",
        "equivalent-urls",
        "linked-worktree",
        "global-only",
        "no-gh",
    ] {
        let directory = tempdir().unwrap();
        let identity = contextual_identity("github.com", Some("read:user"));
        let linked = directory.path().join("linked-root");
        let target: &Path = if mode == "linked-worktree" {
            &linked
        } else {
            directory.path()
        };
        match mode {
            "global-only" => identity.global_git_config(
                "remote.origin.url",
                "https://github.com/context-org/global-not-for-display.git",
            ),
            "effective-url" => {
                identity.repository(
                    directory.path(),
                    &["context-shortcut:context-org/effective-repository.git"],
                );
                identity
                    .global_git_config("url.https://github.com/.insteadOf", "context-shortcut:");
            }
            "equivalent-urls" => identity.repository(
                directory.path(),
                &[
                    "https://GITHUB.com/CONTEXT-ORG/equivalent.git",
                    "git@github.com:context-org/equivalent.git",
                    "ssh://git@github.com/context-org/equivalent",
                ],
            ),
            _ => identity.repository(
                directory.path(),
                &["https://github.com/context-org/context-repository.git"],
            ),
        }
        if mode == "linked-worktree" {
            identity.linked_worktree(directory.path(), &linked);
        }
        if mode == "no-gh" {
            fs::remove_file(identity.path().join("bin/gh")).unwrap();
        }
        let mut session = Session::with_settings(
            target,
            &["init"],
            None,
            None,
            TerminalSettings {
                identity: Some(identity),
                ..Default::default()
            },
        );
        session.wait_for("Name");
        session.send(b"example\r");
        let frame = session.author_frame();
        let promoted = !matches!(mode, "global-only" | "no-gh");
        session.evidence(&format!("context-origin-{mode}"));
        assert_eq!(
            focused_author(&frame),
            (
                if promoted {
                    "Context organisation"
                } else {
                    DEFAULT_AUTHOR
                },
                true
            ),
            "{mode}: {frame}\nGit calls: {}\nGitHub calls: {}",
            session.identity.calls("git"),
            session.identity.calls("gh")
        );
        assert_eq!(frame.contains("GitHub remote"), promoted, "{mode}: {frame}");
        session.skip_author();
        finish_after_author(&mut session, target);
        assert_eq!(layer_manifest(target), json!({"name":"example"}));
        session.identity.assert_read_only_git();
        if mode != "no-gh" {
            assert_context_request_boundary(&session.identity, "github.com");
        } else {
            assert_eq!(session.identity.calls("gh"), "");
        }
    }
}

#[test]
fn contextual_custom_author_does_not_recover_group_contacts_and_cancellation_stays_safe() {
    for cancel in [false, true] {
        let directory = tempdir().unwrap();
        let identity = contextual_identity("github.com", Some("read:user"));
        identity.repository(
            directory.path(),
            &["https://github.com/context-org/custom-repository.git"],
        );
        let mut session = Session::with_settings(
            directory.path(),
            &["init"],
            None,
            None,
            TerminalSettings {
                identity: Some(identity),
                ..Default::default()
            },
        );
        session.wait_for("Name");
        session.send(b"example\r");
        session.author_frame();
        if cancel {
            session.send(b"\x1b");
            assert!(!session.finish().success());
            assert_no_layer_manifests(directory.path());
            let text = visible_text(&session.stderr);
            assert_eq!(text.matches("No files were changed").count(), 1, "{text}");
            assert!(!session.screen().contains("GitHub remote"));
        } else {
            session.custom_author();
            let checkpoint = session.stderr.len();
            session.send(b"Context organisation\r");
            let email = session.contact_frame_since(checkpoint, "Author email (optional)");
            assert!(
                !email.contains('●') && !email.contains("team@example.invalid"),
                "{email}"
            );
            let checkpoint = session.stderr.len();
            session.send(b"\r");
            let url = session.contact_frame_since(checkpoint, "Author URL (optional)");
            assert!(!url.contains('●') && !url.contains("https://"), "{url}");
            let checkpoint = session.stderr.len();
            session.send(b"\r");
            session.wait_for_frame_since(checkpoint, "◆", "Description (optional)", "");
            finish_after_author(&mut session, directory.path());
            assert_eq!(
                layer_manifest(directory.path()),
                json!({"name":"example","author":{"name":"Context organisation"}})
            );
        }
        assert_context_request_boundary(&session.identity, "github.com");
    }
}

#[test]
fn slow_context_keeps_name_early_freezes_fallback_and_cleans_up_on_timeout_or_cancel() {
    for cancel in [false, true] {
        let directory = tempdir().unwrap();
        let identity = contextual_identity("github.com", Some("read:user")).with_git_trace();
        identity.repository(
            directory.path(),
            &["https://github.com/context-org/slow-repository.git"],
        );
        identity.delay_git("identity", "0.15");
        identity.delay_git("context", "3");
        // Exclude waiting for another test's PTY session from this invocation's
        // first-prompt latency, matching the required-name timing test below.
        let terminal_session = TERMINAL_SESSION
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let started = Instant::now();
        let mut session = Session::spawn_with_lock(
            directory.path(),
            &["init"],
            None,
            None,
            terminal_session,
            TerminalSettings {
                identity: Some(identity),
                ..Default::default()
            },
        );
        session.wait_for_frame_since(0, "◆", "Name", "");
        assert!(
            started.elapsed() < Duration::from_secs(1),
            "Name waited for optional context: fixture-to-prompt {:?}, child-spawn-to-prompt {:?}",
            started.elapsed(),
            session.spawned_at.elapsed(),
        );
        let pid_path = session.identity.path().join("context-pid");
        let deadline = Instant::now() + Duration::from_secs(1);
        while !pid_path.exists() {
            if Instant::now() >= deadline {
                session.evidence("context-slow-startup-failed");
                panic!(
                    "optional context never started; cancel={cancel}\n{}",
                    session.context_diagnostics(),
                );
            }
            session.receive(Duration::from_millis(5));
        }
        if cancel {
            session.send(b"\x03");
            assert!(!session.finish().success());
            assert_no_layer_manifests(directory.path());
        } else {
            let needed = Instant::now();
            session.send(b"example\r");
            let initial = session.author_frame();
            let author_wait = needed.elapsed();
            assert!(
                author_wait < Duration::from_secs(1),
                "context introduced a new wait budget: Author wait {author_wait:?}; \
                 cancel={cancel}; frame: {initial}\n{}",
                session.context_diagnostics(),
            );
            assert_eq!(
                focused_author(&initial),
                (DEFAULT_AUTHOR, true),
                "{initial}"
            );
            assert!(!initial.contains("GitHub remote"), "{initial}");
            // A timed-out child cannot later move the frozen list or focus.
            let frozen = author_screen(&session.screen()).to_owned();
            let until = Instant::now() + Duration::from_millis(600);
            while Instant::now() < until {
                session.receive(Duration::from_millis(10));
            }
            assert_eq!(author_screen(&session.screen()), frozen);
            session.skip_author();
            finish_after_author(&mut session, directory.path());
        }
        let pid: i32 = fs::read_to_string(pid_path)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(1);
        loop {
            // SAFETY: signal zero only observes this fixture-owned child PID.
            if unsafe { libc::kill(pid, 0) } == -1 {
                assert_eq!(
                    std::io::Error::last_os_error().raw_os_error(),
                    Some(libc::ESRCH)
                );
                break;
            }
            assert!(
                Instant::now() < deadline,
                "context child {pid} survived cancellation/timeout"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        session.identity.assert_read_only_git();
        let text = visible_text(&session.stderr);
        assert!(
            !text.contains("Warning:") && !text.contains("slow-repository"),
            "{text}"
        );
        session.evidence(if cancel {
            "context-background-cancel"
        } else {
            "context-background-timeout"
        });
    }
}

#[test]
fn promoted_context_keeps_long_membership_lists_and_plain_actions_navigable() {
    for cols in [40, 60, 80] {
        let directory = tempdir().unwrap();
        let mut organisations = vec![json!({"name":"Context organisation","login":"context-org"})];
        organisations.extend((0..32).map(|index| json!({"name":format!("Z organisation {index:02}"),"login":format!("org-{index:02}")})));
        let identity = github_fixture(json!(organisations)).with_git_trace();
        identity.repository(
            directory.path(),
            &["git@github.com:context-org/scroll-repository.git"],
        );
        let mut session = Session::with_settings(
            directory.path(),
            &["init"],
            None,
            None,
            TerminalSettings {
                cols,
                rows: 12,
                identity: Some(identity),
                ..Default::default()
            },
        );
        session.wait_for("Name");
        session.send(b"example\r");
        let initial = session.author_frame();
        assert_eq!(
            focused_author(&initial),
            ("Context organisation", true),
            "{cols} columns; frame: {initial}\n{}",
            session.context_diagnostics(),
        );
        assert_eq!(
            author_detail(&initial),
            "GitHub organisation, GitHub remote"
        );
        for index in 0..32 {
            let label = format!("Z organisation {index:02}");
            let frame = session.focus_author(&label, false);
            assert_eq!(focused_author(&frame), (label.as_str(), true), "{frame}");
            assert_eq!(author_detail(&frame), "GitHub organisation");
        }
        for label in ["Enter another author", "Skip"] {
            let frame = session.focus_author(label, true);
            assert_eq!(focused_author(&frame), (label, false));
            assert_eq!(author_detail(&frame), "");
        }
        session.choose_author("Z organisation 31", false);
        finish_after_author(&mut session, directory.path());
        assert_eq!(
            layer_manifest(directory.path()),
            json!({"name":"example","author":{"name":"Z organisation 31"}})
        );
        assert_context_request_boundary(&session.identity, "github.com");
        session.evidence(&format!("context-native-scrolling-{cols}"));
    }
}

#[test]
fn terminal_excluded_routes_do_not_inspect_context_after_static_repository_preflight() {
    for route in [
        "name",
        "author",
        "format",
        "short-name",
        "short-author",
        "short-description",
        "short-format",
        "non-interactive",
        "ci",
        "stdin",
        "stdout",
        "stderr",
        "help",
        "version",
        "usage",
        "occupied",
        "unavailable-default",
        "unavailable-default-ci",
        "unavailable-default-stdin",
        "unavailable-default-stdout",
        "unavailable-default-stderr",
    ] {
        let sandbox = tempdir().unwrap();
        let unavailable = route.starts_with("unavailable-default");
        let directory = sandbox.path().join(if unavailable {
            "東京-project"
        } else {
            "valid-layer"
        });
        fs::create_dir(&directory).unwrap();
        let identity = contextual_identity("github.com", Some("read:user"));
        identity.repository(
            &directory,
            &["https://github.com/context-org/excluded-repository.git"],
        );
        let config = fs::read(directory.join(".git/config")).unwrap();
        if route == "occupied" {
            fs::write(directory.join("layer.yaml"), "keep occupied bytes\n").unwrap();
        }
        let capture = sandbox.path().join("capture");
        let arguments: &[&str] = match route {
            "name" => &["init", "--name", "explicit"],
            "author" => &["init", "--author", "Explicit author"],
            "format" => &["init", "--format", "yaml"],
            "short-name" => &["init", "-n", "explicit"],
            "short-author" => &["init", "-a", "Explicit author"],
            "short-description" => &["init", "-d", "Explicit description"],
            "short-format" => &["init", "-f", "yaml"],
            "non-interactive" => &["init", "--non-interactive"],
            "help" => &["init", "--help"],
            "version" => &["--version"],
            "usage" => &["init", "--unknown"],
            "unavailable-default" => &["init", "--non-interactive"],
            _ => &["init"],
        };
        let redirected = route
            .rsplit('-')
            .next()
            .filter(|stream| matches!(*stream, "stdin" | "stdout" | "stderr"));
        let mut session = Session::with_settings(
            &directory,
            arguments,
            (route == "ci" || route == "unavailable-default-ci").then_some("true"),
            redirected.map(|stream| (stream, capture.as_path())),
            TerminalSettings {
                identity: Some(identity),
                ..Default::default()
            },
        );
        assert_eq!(
            session.finish().success(),
            !matches!(route, "usage" | "occupied") && !unavailable,
            "{route}"
        );
        session.assert_no_prompts();
        assert_eq!(
            session.identity.calls("git"),
            "",
            "{route}: Git context/identity ran on an excluded route"
        );
        assert_eq!(
            session.identity.calls("gh"),
            "",
            "{route}: GitHub ran on an excluded route"
        );
        assert_eq!(fs::read(directory.join(".git/config")).unwrap(), config);
        if unavailable {
            assert_no_layer_manifests(&directory);
            let error = if redirected == Some("stderr") {
                fs::read(&capture).unwrap()
            } else {
                session.stderr.clone()
            };
            let text = visible_text(&error);
            assert!(text.contains("--name"), "{route}: {text}");
            assert!(!text.contains("Warning:"), "{route}: {text}");
        } else if matches!(route, "usage" | "help" | "version") {
            assert_no_layer_manifests(&directory);
        } else if route == "occupied" {
            assert_eq!(
                fs::read_to_string(directory.join("layer.yaml")).unwrap(),
                "keep occupied bytes\n"
            );
        } else {
            let value = layer_manifest(&directory);
            assert_eq!(
                value["name"],
                if matches!(route, "name" | "short-name") {
                    "explicit"
                } else {
                    "valid-layer"
                }
            );
            if matches!(route, "author" | "short-author") {
                assert_eq!(value["author"], json!({"name":"Explicit author"}));
            } else {
                assert!(value.get("author").is_none(), "{value}");
            }
            if route == "short-description" {
                assert_eq!(value["description"], "Explicit description");
            } else {
                assert!(value.get("description").is_none(), "{value}");
            }
        }
        session.evidence(&format!("context-excluded-{route}"));
    }
}

#[test]
fn compact_identity_summaries_keep_medium_width_picker_rows_short() {
    for cols in [40, 60, 80] {
        let directory = tempdir().unwrap();
        let identity = IdentityFixture::new();
        identity.github(
            json!({"name": DEFAULT_AUTHOR, "login": "account-login-not-for-display"}),
            json!({"data": {"viewer": {
                "login": "account-login-not-for-display",
                "organizations": {
                    "nodes": [{"name": "Example organisation", "login": "organisation-login-not-for-display"}],
                    "pageInfo": {"hasNextPage": false, "endCursor": null}
                }
            }}}),
        );
        let mut session = Session::with_settings(
            directory.path(),
            &["init"],
            None,
            None,
            TerminalSettings {
                cols,
                rows: 16,
                identity: Some(identity),
                ..Default::default()
            },
        );
        session.wait_for("Name");
        session.send(b"example\r");
        let frame = session.author_frame();
        assert_eq!(focused_author(&frame), (DEFAULT_AUTHOR, true));
        assert_eq!(author_detail(&frame), "Git, GitHub");
        let selected = frame
            .lines()
            .find(|line| line.starts_with("│  ● "))
            .unwrap();
        assert_eq!(selected, format!("│  ● {DEFAULT_AUTHOR} (Git, GitHub)"));
        if cols >= 60 {
            assert!(console::measure_text_width(selected) <= usize::from(cols));
            assert!(session.screen().lines().any(|line| line == selected));
        }
        for detail in [
            "account-login-not-for-display",
            "organisation-login-not-for-display",
            "GIT_AUTHOR_NAME",
            "👤",
            "🏢",
            "✏️",
            "⏭",
        ] {
            assert!(!frame.contains(detail), "{frame}");
        }
        session.evidence(&format!("concise-author-{cols}"));
        let initial_screen = author_screen(&session.screen()).replace('●', "○");
        for name in [
            "Example organisation",
            "Enter another author",
            DEFAULT_AUTHOR,
        ] {
            let moved = session.focus_author(name, name == "Enter another author");
            assert_eq!(author_rows(&frame), author_rows(&moved));
            assert_eq!(
                author_screen(&session.screen()).replace('●', "○"),
                initial_screen
            );
        }
        session.evidence(&format!("stable-author-{cols}"));
        session.send(b"\r");
        finish_after_author(&mut session, directory.path());
        assert_eq!(
            layer_manifest(directory.path()),
            json!({"name": "example", "author": {"name": DEFAULT_AUTHOR}})
        );
    }
}

fn layer_manifest(directory: &Path) -> Value {
    layer_manifest_in_format(directory, LayerManifestFormat::Yaml)
}

// Decode independently of Hydragen's loader so matching reader/writer bugs cannot
// hide malformed output or a format field accidentally stored as metadata.
fn layer_manifest_in_format(directory: &Path, format: LayerManifestFormat) -> Value {
    let text = fs::read_to_string(directory.join(format.filename())).unwrap();
    assert!(text.ends_with('\n'));
    let document = match format {
        LayerManifestFormat::Yaml | LayerManifestFormat::Yml => {
            serde_saphyr::from_str(&text).unwrap()
        }
        LayerManifestFormat::Toml => {
            let table: toml::Table = toml::from_str(&text).unwrap();
            serde_json::to_value(table).unwrap()
        }
        LayerManifestFormat::Json | LayerManifestFormat::Jsonc => {
            serde_json::from_str(&text).unwrap()
        }
    };
    hydragen::layer_manifest::schema::validate(&document).unwrap();
    document
}

fn assert_no_layer_manifests(directory: &Path) {
    for format in LayerManifestFormat::ALL {
        assert!(
            fs::symlink_metadata(directory.join(format.filename())).is_err(),
            "{} appeared early",
            format.filename()
        );
    }
}

fn assert_only_files(directory: &Path, expected: &[&str]) {
    let mut actual: Vec<_> = fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    actual.sort();
    let mut expected = expected.to_vec();
    expected.sort();
    assert_eq!(actual, expected);
}

fn assert_occupied_feedback(stderr: &[u8]) {
    let text = visible_text(stderr);
    assert!(
        text.contains("This directory already has a layer manifest ("),
        "{text}"
    );
    let refusal = text.split_once("Error: ").unwrap().1;
    diagnostic_body_support::assert_compact(&format!("Error: {}", refusal.replace('\r', "")));
    assert_eq!(refusal.lines().count(), 3, "{text}");
    assert!(refusal.lines().nth(1).unwrap().trim().is_empty(), "{text}");
    let advice = refusal.lines().nth(2).unwrap().trim();
    assert_eq!(
        advice,
        "Initialisation creates a new layer manifest; it won’t overwrite an existing one."
    );
    for unsafe_advice in ["delete", "remove", "--force"] {
        assert!(!advice.contains(unsafe_advice), "{text}");
    }
}

#[test]
fn guided_introduction_is_one_useful_sentence_without_branding() {
    for (cols, term) in [
        (120, "xterm-256color"),
        (40, "xterm-256color"),
        (120, "dumb"),
    ] {
        let directory = tempdir().unwrap();
        let mut session = Session::with_settings(
            directory.path(),
            &["init"],
            None,
            None,
            TerminalSettings {
                cols,
                term,
                ..Default::default()
            },
        );
        session.wait_for("Name");
        let opening = visible_text(&session.stderr).replace('\r', "");
        assert!(
            opening.starts_with("\n●  Initialise a layer\n")
                || opening.starts_with("\n•  Initialise a layer\n"),
            "Exactly one leading blank line before the native introduction: {opening:?}"
        );
        assert!(session.stdout.is_empty());
        assert!(!opening.contains("Hydragen"), "{opening}");
        assert!(!opening.contains(env!("CARGO_PKG_VERSION")), "{opening}");
        assert!(!opening.contains("INIT"), "{opening}");
        assert!(opening.contains("Initialise a layer"), "{opening}");
        assert!(
            !opening
                .chars()
                .any(|c| ('\u{2800}'..='\u{28ff}').contains(&c)),
            "{opening}"
        );
        assert_style(&session.stderr, "Initialise a layer", |style| {
            !style.bold && !style.dim && style.foreground.is_none()
        });
        assert_style(&session.stderr, "Name", |style| {
            style.bold == (term != "dumb")
        });
        session.send(b"example\r");
        session.skip_author();
        session.wait_for("Description (optional");
        session.send(b"\r");
        session.choose_format(directory.path(), LayerManifestFormat::Yaml);
        assert!(session.finish().success());
        session.assert_guided_success(directory.path(), LayerManifestFormat::Yaml);
        let text = visible_text(&session.stderr);
        assert!(!text.contains("Hydragen"), "{text}");
        assert_eq!(text.matches("Initialise a layer").count(), 1, "{text}");
        assert_eq!(layer_manifest(directory.path()), json!({"name": "example"}));
        assert_only_files(directory.path(), &["layer.yaml"]);
    }
}

#[test]
fn explicit_colour_disables_beat_force_without_disabling_guided_questions() {
    for settings in [
        TerminalSettings {
            no_color: Some("1"),
            ..Default::default()
        },
        TerminalSettings {
            clicolor: Some("0"),
            ..Default::default()
        },
    ] {
        let directory = tempdir().unwrap();
        let mut session = Session::with_settings(directory.path(), &["init"], None, None, settings);
        session.wait_for("Name");
        let opening = visible_text(&session.stderr).replace('\r', "");
        assert!(
            opening.starts_with("\n●  Initialise a layer\n")
                || opening.starts_with("\n•  Initialise a layer\n"),
            "Exactly one leading blank line before the plain introduction: {opening:?}"
        );
        session.send(b" \r");
        session.wait_for("Enter a non-blank name.");
        assert_no_layer_manifests(directory.path());
        session.send(b"\x7fexample\r");
        session.skip_author();
        session.wait_for("Description (optional");
        session.send(b"\r");
        session.choose_format(directory.path(), LayerManifestFormat::Jsonc);
        assert!(session.finish().success());
        session.assert_guided_success(directory.path(), LayerManifestFormat::Jsonc);
        assert_no_sgr(&session.stderr);
        assert_eq!(
            layer_manifest_in_format(directory.path(), LayerManifestFormat::Jsonc),
            json!({"name": "example"})
        );
        assert_only_files(directory.path(), &["layer.jsonc"]);
    }
}

#[test]
fn compact_terminal_statuses_obey_disable_preferences_even_with_forced_colour() {
    for (settings, styled) in [
        (TerminalSettings::default(), true),
        (
            TerminalSettings {
                no_color: Some(""),
                ..Default::default()
            },
            true,
        ),
        (
            TerminalSettings {
                no_color: Some("1"),
                ..Default::default()
            },
            false,
        ),
        (
            TerminalSettings {
                clicolor: Some("0"),
                ..Default::default()
            },
            false,
        ),
        (
            TerminalSettings {
                term: "dumb",
                ..Default::default()
            },
            false,
        ),
    ] {
        let directory = tempdir().unwrap();
        let mut session = Session::with_settings(
            directory.path(),
            &["--non-interactive", "init"],
            None,
            None,
            settings,
        );
        assert!(session.finish().success());
        session.assert_compact_success(LayerManifestFormat::Yaml, styled);
        assert_eq!(
            layer_manifest(directory.path()),
            json!({"name": directory.path().file_name().unwrap().to_str().unwrap()})
        );
        assert_only_files(directory.path(), &["layer.yaml"]);
    }
}

#[test]
fn colour_disabled_cancellation_is_reported_once_without_success_or_writes() {
    for settings in [
        TerminalSettings {
            no_color: Some("1"),
            ..Default::default()
        },
        TerminalSettings {
            clicolor: Some("0"),
            ..Default::default()
        },
    ] {
        let directory = tempdir().unwrap();
        let mut session = Session::with_settings(directory.path(), &["init"], None, None, settings);
        session.wait_for("Name");
        session.send(b"\x1b");
        assert!(!session.finish().success());
        let text = visible_text(&session.stderr);
        assert_eq!(text.matches("cancelled").count(), 1, "{text}");
        assert_eq!(
            text.to_lowercase().matches("no files were changed").count(),
            1,
            "{text}"
        );
        assert!(!text.contains("Error:"), "{text}");
        assert!(!text.contains("Layer initialised"), "{text}");
        assert!(session.stdout.is_empty());
        assert_no_sgr(&session.stderr);
        assert_no_layer_manifests(directory.path());
        assert_only_files(directory.path(), &[]);
    }
}

#[test]
fn warning_and_error_headlines_are_styled_only_in_eligible_terminals() {
    for (ci, redirect, no_color, clicolor, term, styled) in [
        (None, None, None, None, "xterm-256color", true),
        (Some("true"), None, None, None, "xterm-256color", false),
        (None, Some("stdin"), None, None, "xterm-256color", false),
        (None, Some("stdout"), None, None, "xterm-256color", false),
        (None, Some("stderr"), None, None, "xterm-256color", false),
        (None, None, Some("1"), None, "xterm-256color", false),
        (None, None, None, Some("0"), "xterm-256color", false),
        (None, None, None, None, "dumb", false),
    ] {
        let directory = tempdir().unwrap();
        fs::write(directory.path().join("layer.yaml"), "keep yaml").unwrap();
        fs::write(directory.path().join("layer.json"), "keep json").unwrap();
        let capture_directory = tempdir().unwrap();
        let capture = capture_directory.path().join("output");
        let mut session = Session::with_settings(
            directory.path(),
            &["init"],
            ci,
            redirect.map(|stream| (stream, capture.as_path())),
            TerminalSettings {
                no_color,
                clicolor,
                term,
                ..Default::default()
            },
        );
        assert!(!session.finish().success());
        session.assert_no_prompts();
        assert!(session.stdout.is_empty());
        let diagnostics = if redirect == Some("stderr") {
            fs::read(&capture).unwrap()
        } else {
            session.stderr.clone()
        };
        let text = visible_text(&diagnostics);
        assert_eq!(text.matches("Warning:").count(), 1, "{text}");
        assert_eq!(text.matches("Error:").count(), 1, "{text}");
        assert!(text.find("Warning:").unwrap() < text.find("Error:").unwrap());
        assert_occupied_feedback(&diagnostics);
        if styled {
            assert_style(&diagnostics, "▲ Warning:", |style| {
                style.foreground == Some(33)
            });
            assert_style(&diagnostics, "✕ Error:", |style| {
                style.foreground == Some(31)
            });
            assert_style(&diagnostics, "layer.yaml takes priority", |style| {
                style.foreground.is_none() && !style.dim
            });
            assert_style(&diagnostics, "Layer manifests are not merged", |style| {
                style.foreground.is_none() && !style.dim
            });
            assert_style(
                &diagnostics,
                "Initialisation creates a new layer manifest; it won’t overwrite an existing one.",
                |style| style.foreground.is_none() && !style.dim,
            );
        } else {
            session.assert_plain();
            assert!(!diagnostics.contains(&b'\x1b'), "{text}");
            for icon in ['▲', '✕'] {
                assert!(!text.contains(icon), "{text}");
            }
        }
        assert_eq!(
            fs::read_to_string(directory.path().join("layer.yaml")).unwrap(),
            "keep yaml"
        );
        assert_eq!(
            fs::read_to_string(directory.path().join("layer.json")).unwrap(),
            "keep json"
        );
        assert_only_files(directory.path(), &["layer.yaml", "layer.json"]);
    }
}

#[test]
fn help_adapts_to_terminal_width_and_style_without_prompts_or_writes() {
    for cols in [40, 80, 100, 160] {
        for init in [false, true] {
            for flag in ["-h", "--help"] {
                for colour in [false, true] {
                    let directory = tempdir().unwrap();
                    let arguments = if init { vec!["init", flag] } else { vec![flag] };
                    let mut session = Session::with_settings(
                        directory.path(),
                        &arguments,
                        None,
                        None,
                        TerminalSettings {
                            cols,
                            colour: Some(colour),
                            ..Default::default()
                        },
                    );
                    assert!(session.finish().success());
                    session.evidence(&format!(
                        "short-flags-help-{cols}-{}-{}-{colour}",
                        if init { "init" } else { "root" },
                        if flag == "-h" { "short" } else { "long" }
                    ));
                    session.assert_no_header();
                    assert!(session.stderr.is_empty());
                    assert_eq!(session.stdout.contains(&b'\x1b'), colour);
                    let help = visible_text(&session.stdout);
                    assert!(help.contains("Usage:"));
                    for line in help.lines() {
                        assert!(
                            line.trim()
                                == "https://github.com/hydratic-applications/hydragen#readme"
                                || console::measure_text_width(line) <= usize::from(cols.min(100)),
                            "{cols} columns: {line:?}"
                        );
                    }
                    if init {
                        for pair in [
                            "-n, --name <NAME>\r\n",
                            "-a, --author <AUTHOR>\r\n",
                            "-d, --description <DESCRIPTION>\r\n",
                            "-f, --format <FORMAT>\r\n",
                        ] {
                            assert!(help.contains(pair), "{help}");
                        }
                        assert!(help.contains("hydragen init --name shared-rules\r\n"));
                        assert!(help.contains("--author \"Example team\" \\\r\n"));
                        let prose = help.split_whitespace().collect::<Vec<_>>().join(" ");
                        assert!(
                            prose.contains(
                                "Any input flag: flag-only input; no follow-up questions."
                            )
                        );
                        assert!(prose.contains(
                            "Input flags are --name, --author, --author-email, --author-url, --description and --format."
                        ));
                        assert!(prose.contains("Format defaults to yaml (layer.yaml)."));
                        for expected in [
                            "Guided Author offers project-declared authors first; other suggestions can come from Git, local accounts and optional GitHub lookups",
                            "with grouped source hints",
                            "Choose a name, Enter another author, or Skip",
                            "With no suggestions or after Enter another author, use an empty optional input; empty text and Skip omit author",
                            "Optional GitHub requests use only existing gh authentication, never login or extra permissions",
                            "Offline use and use without gh are supported",
                            "Flag-only input performs no author discovery",
                        ] {
                            assert!(prose.contains(expected), "{help}");
                        }
                        assert!(prose.contains("yaml, yml, toml, json, jsonc"));
                        assert!(help.contains("hydragen init --format json\r\n"));
                    }
                    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
                }
            }
        }
    }
}

#[test]
fn terminal_version_stays_plain_and_argument_errors_use_shared_style_without_writes() {
    for cols in [40, 80] {
        for (case, (arguments, success)) in [
            (vec!["--version"], true),
            (vec!["-V"], true),
            (vec!["-v"], false),
            (vec![], false),
            (vec!["init", "--bogus"], false),
            (vec!["init", "--name"], false),
            (vec!["init", "-n"], false),
            (vec!["init", "-a"], false),
            (vec!["init", "-d"], false),
            (vec!["init", "-f"], false),
            (vec!["init", "-f", "invalid"], false),
        ]
        .into_iter()
        .enumerate()
        {
            let directory = tempdir().unwrap();
            let mut session = Session::with_settings(
                directory.path(),
                &arguments,
                None,
                None,
                TerminalSettings {
                    cols,
                    colour: Some(true),
                    ..Default::default()
                },
            );
            let status = session.finish();
            session.evidence(&format!("short-flags-parser-{cols}-{case}"));
            assert_eq!(status.success(), success);
            session.assert_no_header();
            assert!(!session.stdout.contains(&b'\x1b'));
            if success {
                assert!(session.stderr.is_empty());
                assert_eq!(
                    visible_text(&session.stdout),
                    format!("\r\n{}\r\n", env!("CARGO_PKG_VERSION"))
                );
            } else {
                assert_eq!(status.exit_code(), 2);
                assert!(session.stdout.is_empty());
                let stderr = String::from_utf8_lossy(&session.stderr);
                assert!(stderr.contains("\x1b[31m"), "{stderr:?}");
                assert!(visible_text(&session.stderr).starts_with("\r\n✕ Error:"));
                let mut syntax = false;
                for line in stderr.lines().skip(2) {
                    let plain = console::strip_ansi_codes(line);
                    if plain.trim_start().starts_with("Usage:") {
                        syntax = true;
                    }
                    if plain.trim().is_empty() {
                        syntax = false;
                    }
                    if plain.trim_start().starts_with("Example:") {
                        assert!(line.contains("\x1b[1m\x1b[36mExample:"), "{line:?}");
                        assert!(!line.contains("\x1b[31m"), "{line:?}");
                        continue;
                    }
                    if syntax {
                        assert!(!line.contains("\x1b[31m"), "{line:?}");
                    } else {
                        assert!(!line.contains('\x1b'), "{line:?}");
                    }
                }
                assert!(visible_text(&session.stderr).contains("help"));
            }
            assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
        }
    }
}

#[test]
fn guided_input_and_single_completion_use_stderr_without_a_stdout_result() {
    let directory = tempdir().unwrap();
    let mut session = Session::new(directory.path(), &["init"], None);
    session.wait_for("Name");
    let guidance = "Enter accepts the current selection or default; empty optional text skips.";
    assert!(!visible_text(&session.stderr).contains(guidance));
    session.send(b"@example/.config\r");
    session.custom_author();
    session.send("  Example team 配置 🦀  \r".as_bytes());
    session.wait_for("Description (optional");
    session.send(b"Description\r");
    session.choose_format(directory.path(), LayerManifestFormat::Yaml);
    assert!(session.finish().success());
    assert_eq!(
        layer_manifest(directory.path()),
        json!({"name": "@example/.config", "author": {"name": "  Example team 配置 🦀  "}, "description": "Description"})
    );
    session.assert_guided_success(directory.path(), LayerManifestFormat::Yaml);
    let transcript = visible_text(&session.stderr);
    assert!(!transcript.contains(guidance));
    assert!(!transcript.contains("Answer each required question."));
    assert!(transcript.contains("Author (optional)"));
    assert!(transcript.contains("Description (optional)"));
    assert!(transcript.contains("Layer manifest format"));
    assert!(!transcript.contains("Enter to skip"));
}

#[test]
fn guided_name_shows_the_directory_default_and_enter_accepts_it() {
    let parent = tempdir().unwrap();
    let directory = parent.path().join("my-project.v2_config");
    fs::create_dir(&directory).unwrap();
    let default_name = "my-project.v2-config";
    let mut session = Session::new(&directory, &["init"], None);
    session.wait_for("Name");
    session.wait_for(default_name);
    session.send(b"\r");
    session.skip_author();
    session.wait_for("Description (optional");
    session.send(b"\r");
    session.choose_format(&directory, LayerManifestFormat::Yaml);
    assert!(session.finish().success());
    assert_eq!(layer_manifest(&directory), json!({"name": default_name}));
}

#[test]
fn guided_directory_suggestions_are_validated_defaults_in_every_format() {
    for (index, (directory_name, expected)) in [
        ("HT001", "ht001"),
        ("MyProject", "myproject"),
        ("my project", "my-project"),
        (" My__ Project ", "my-project"),
        ("_project", "-project"),
        ("123", "123"),
        ("Café", "cafe"),
        ("Cafe\u{301}", "cafe"),
        ("Crème_Brûlée", "creme-brulee"),
        ("São Paulo", "sao-paulo"),
    ]
    .into_iter()
    .enumerate()
    {
        let parent = tempdir().unwrap();
        let directory = parent.path().join(directory_name);
        fs::create_dir(&directory).unwrap();
        let mut session = Session::with_settings(
            &directory,
            &["init"],
            None,
            None,
            TerminalSettings {
                cols: if index % 4 == 1 { 40 } else { 120 },
                term: if index % 4 == 2 {
                    "dumb"
                } else {
                    "xterm-256color"
                },
                colour: Some(index % 4 < 2),
                ..Default::default()
            },
        );
        session.wait_for_frame_since(0, "◆", "Name", "");
        let frame = visible_text(&session.stderr);
        let name = frame.rsplit_once("◆  Name").unwrap().1;
        assert!(name.contains(expected), "{name}");
        assert!(
            !name.contains(&parent.path().display().to_string()),
            "{name}"
        );
        assert!(
            !frame.contains("Warning:") && !frame.contains("Error:"),
            "{frame}"
        );
        assert_no_layer_manifests(&directory);
        session.send_key_when_reading(b"\r");
        session.skip_author();
        session.send(b"\r");
        let format = LayerManifestFormat::ALL[index % LayerManifestFormat::ALL.len()];
        session.choose_format(&directory, format);
        assert!(session.finish().success());
        assert_eq!(
            layer_manifest_in_format(&directory, format),
            json!({"name": expected})
        );
        session.assert_guided_success(&directory, format);
        assert_only_files(&directory, &[format.filename()]);
        assert!(directory.is_dir(), "directory spelling changed");
        if index % 4 >= 2 {
            assert_no_sgr(&session.stderr);
        }
        session.evidence(&format!("name-suggestion-{index}-{}", format.extension()));
    }
}

fn assert_empty_required_name(session: &Session) {
    let text = visible_text(&session.stderr).replace('\r', "");
    let frame = text.rsplit_once("◆  Name\n").unwrap().1;
    let input = frame.split_once("└").unwrap().0;
    assert!(
        input.lines().all(|line| line.trim() == "│"),
        "Name must have no fabricated placeholder or prefilled answer: {frame}"
    );
    for forbidden in ["Warning:", "Error:", "--name", "Finding author suggestions"] {
        assert!(!text.contains(forbidden), "{text}");
    }
    assert!(session.stdout.is_empty());
}

fn name_rejection_since(session: &mut Session, checkpoint: usize) -> String {
    let deadline = Instant::now() + TIMEOUT;
    loop {
        let text = visible_text(&session.stderr[checkpoint..]).replace('\r', "");
        if let Some((_, frame)) = text.rsplit_once("✕  Name\n")
            && frame.split_inclusive('\n').any(|line| {
                line.starts_with("└  ") && !line.trim_end().eq("└") && line.ends_with('\n')
            })
        {
            return text;
        }
        assert!(
            Instant::now() < deadline,
            "No complete Name rejection: {text}"
        );
        session.receive(Duration::from_millis(10));
    }
}

#[test]
fn uncertain_directory_names_open_empty_required_name_without_warnings_or_fabricated_defaults() {
    for directory_name in [
        "   ",
        "配置",
        ".project",
        "東京-project",
        "straße",
        "___",
        "\u{301}project",
        "project\u{fe0f}",
        "1\u{301}",
        "project\tname",
    ] {
        let parent = tempdir().unwrap();
        let directory = parent.path().join(directory_name);
        fs::create_dir(&directory).unwrap();
        let mut session = Session::new(&directory, &["init"], None);
        session.wait_for_frame_since(0, "◆", "Name", "");
        assert_empty_required_name(&session);
        assert_no_layer_manifests(&directory);
        session.send_key_when_reading(b"\x1b");
        assert!(!session.finish().success());
        let text = visible_text(&session.stderr);
        assert_eq!(text.matches("cancelled").count(), 1, "{text}");
        assert!(!text.contains("Author (optional)") && !text.contains("Layer initialised"));
        assert!(session.stdout.is_empty());
        assert_only_files(&directory, &[]);
        // The explicit override remains exact even when derivation is unavailable.
        drop(session);
        let mut session = Session::new(&directory, &["init", "--name", "@scope/.config"], None);
        assert!(session.finish().success());
        session.assert_compact_success(LayerManifestFormat::Yaml, true);
        assert_eq!(
            layer_manifest(&directory),
            json!({"name": "@scope/.config"})
        );
        assert_only_files(&directory, &["layer.yaml"]);
    }
}

#[test]
fn required_name_empty_retry_is_editable_in_ordinary_narrow_basic_and_colour_off_terminals() {
    for (label, cols, term, colour) in [
        ("ordinary", 120, "xterm-256color", true),
        ("narrow", 40, "xterm-256color", true),
        ("basic", 80, "dumb", false),
        ("colour-off", 80, "xterm-256color", false),
    ] {
        for cancel in [false, true] {
            let parent = tempdir().unwrap();
            let directory = parent.path().join("東京-project");
            fs::create_dir(&directory).unwrap();
            let mut session = Session::with_settings(
                &directory,
                &["init"],
                None,
                None,
                TerminalSettings {
                    cols,
                    term,
                    colour: Some(colour),
                    ..Default::default()
                },
            );
            session.wait_for_frame_since(0, "◆", "Name", "");
            assert_empty_required_name(&session);
            let checkpoint = session.send_key_when_reading(b"\r");
            let rejection = name_rejection_since(&mut session, checkpoint);
            assert!(rejection.to_lowercase().contains("name"), "{rejection}");
            assert!(
                rejection.to_lowercase().contains("non-blank")
                    || rejection.to_lowercase().contains("required"),
                "{rejection}"
            );
            assert!(!rejection.contains("--name") && !rejection.contains("Author (optional)"));
            assert_no_layer_manifests(&directory);
            // Explicit uppercase/accented input is rejected, never converted as
            // directory suggestion input would be. The editor retains each answer.
            for (invalid, guidance) in [
                ("HT001", UPPERCASE_NAME_GUIDANCE),
                ("café", NON_ASCII_NAME_GUIDANCE),
            ] {
                session.edit_text("Name", invalid);
                let checkpoint = session.send_key_when_reading(b"\r");
                session.wait_for_frame_since(checkpoint, "✕", "Name", guidance);
                let rejection = visible_text(&session.stderr[checkpoint..]);
                assert!(rejection.contains(guidance), "{rejection}");
                if invalid == "HT001" {
                    for unrelated in ["214", "@scope", "digits", "underscore", "dot"] {
                        assert!(!rejection.contains(unrelated), "{rejection}");
                    }
                }
                assert_no_layer_manifests(&directory);
                session.edit_text("Name", &"\x7f".repeat(invalid.chars().count()));
            }
            if cancel {
                session.send_key_when_reading(b"\x03");
                assert!(!session.finish().success());
                let text = visible_text(&session.stderr);
                assert_eq!(text.matches("cancelled").count(), 1, "{text}");
                assert_eq!(text.matches("No files were changed.").count(), 1, "{text}");
                assert!(!text.contains("Error:") && !text.contains("Layer initialised"));
                assert_only_files(&directory, &[]);
            } else {
                session.edit_text("Name", "@scope/my_config");
                session.send_key_when_reading(b"\r");
                session.skip_author();
                finish_after_author(&mut session, &directory);
                assert_eq!(
                    layer_manifest(&directory),
                    json!({"name": "@scope/my_config"})
                );
                assert_only_files(&directory, &["layer.yaml"]);
            }
            assert!(session.stdout.is_empty());
            if !colour {
                assert_no_sgr(&session.stderr);
            }
            session.evidence(&format!("required-name-{label}-cancel-{cancel}"));
        }
    }
}

fn assert_owned_source_reaped(pid: i32) {
    let deadline = Instant::now() + Duration::from_secs(1);
    loop {
        // SAFETY: signal zero observes only the PID recorded by our source fixture.
        if unsafe { libc::kill(pid, 0) } == -1 {
            assert_eq!(
                std::io::Error::last_os_error().raw_os_error(),
                Some(libc::ESRCH)
            );
            return;
        }
        assert!(
            Instant::now() < deadline,
            "owned discovery child {pid} survived"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn no_default_name_retries_keep_one_preparation_attempt_and_cleanup_at_original_deadlines() {
    for route in [
        "cancel-name",
        "author-timeout",
        "cancel-wait-escape",
        "cancel-wait-ctrl-c",
        "lifetime",
    ] {
        let parent = tempdir().unwrap();
        let directory = parent.path().join("東京-project");
        fs::create_dir(&directory).unwrap();
        let identity = IdentityFixture::new();
        // Keep the existing fixture-only PATH and replace only its fake gh.
        // exec gives production a single owned PID to terminate/reap, not a
        // shell with an unowned sleeping descendant. No identity/network tool runs.
        fs::write(
            identity.path().join("bin/gh"),
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$HOME/../gh-calls\"\nprintf '%s\\n' \"$$\" > \"$HOME/../pending-gh-pid\"\nexec /bin/sleep 30\n",
        )
        .unwrap();
        // Other tests may own the shared terminal. Harness contention is not
        // process startup or part of this invocation's preparation lifetime.
        let terminal_session = TERMINAL_SESSION
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let started = Instant::now();
        let mut session = Session::spawn_with_lock(
            &directory,
            &["init"],
            None,
            None,
            terminal_session,
            TerminalSettings {
                identity: Some(identity),
                ..Default::default()
            },
        );
        session.wait_for_frame_since(0, "◆", "Name", "");
        let first_prompt_elapsed = started.elapsed();
        let child_spawn_elapsed = session.spawned_at.elapsed();
        if first_prompt_elapsed >= Duration::from_secs(1) {
            session.evidence(&format!("required-name-slow-first-prompt-{route}"));
        }
        assert!(
            first_prompt_elapsed < Duration::from_secs(1),
            "optional discovery delayed the first useful prompt ({route}): fixture-to-prompt {:?}, child-spawn-to-prompt {:?}",
            first_prompt_elapsed,
            child_spawn_elapsed
        );
        assert_empty_required_name(&session);
        let pid_path = session.identity.path().join("pending-gh-pid");
        let source_start_deadline = Instant::now() + Duration::from_secs(1);
        let pid: i32 = loop {
            match fs::read_to_string(&pid_path) {
                Ok(value) if !value.trim().is_empty() => break value.trim().parse().unwrap(),
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => panic!("could not read fake gh PID: {error}"),
            }
            assert!(
                Instant::now() < source_start_deadline,
                "fake gh did not publish its PID"
            );
            session.receive(Duration::from_millis(5));
        };
        for retry in 0..2 {
            if retry > 0 {
                // A repeated Enter on the same rejected empty value need not
                // redraw an identical frame. Exercise an actual editor change
                // before requiring fresh feedback for the second submission.
                session.edit_text("Name", "a\x7f");
            }
            let checkpoint = session.send_key_when_reading(b"\r");
            let rejection = name_rejection_since(&mut session, checkpoint);
            assert!(!rejection.contains("--name") && !rejection.contains("Author (optional)"));
            assert_no_layer_manifests(&directory);
        }
        session.edit_text("Name", "HT001");
        let checkpoint = session.send_key_when_reading(b"\r");
        session.wait_for_frame_since(checkpoint, "✕", "Name", UPPERCASE_NAME_GUIDANCE);
        assert!(!visible_text(&session.stderr).contains("Finding author suggestions"));
        assert_eq!(session.identity.calls("gh").lines().count(), 1, "{route}");
        // Git's independent 500 ms budget may expire before a process starts.
        // If it starts, retries must not launch a second identity operation.
        assert!(
            session.identity.calls("git").lines().count() <= 1,
            "{route}"
        );

        if route == "cancel-name" {
            session.send_key_when_reading(b"\x03");
            assert!(!session.finish().success());
        } else {
            if route == "lifetime" {
                // The 15-second preparation lifetime starts before Name, not
                // after these retries or only when Author eventually needs it.
                let late_retry = started + Duration::from_secs(12);
                while Instant::now() < late_retry {
                    session.receive(Duration::from_millis(10));
                }
                // SAFETY: signal zero only observes our fixture-owned PID.
                assert_eq!(
                    unsafe { libc::kill(pid, 0) },
                    0,
                    "preparation expired before the original lifetime"
                );
                session.edit_text("Name", "\x7f\x7f\x7f\x7f\x7fHT001");
                let checkpoint = session.send_key_when_reading(b"\r");
                session.wait_for_frame_since(checkpoint, "✕", "Name", UPPERCASE_NAME_GUIDANCE);
                let deadline = started + Duration::from_millis(16_500);
                while Instant::now() < deadline {
                    // SAFETY: read-only observation of our fixture-owned PID.
                    if unsafe { libc::kill(pid, 0) } == -1 {
                        break;
                    }
                    session.receive(Duration::from_millis(10));
                }
                assert_owned_source_reaped(pid);
                assert!(
                    started.elapsed() >= Duration::from_secs(14),
                    "Name retries prematurely exhausted the preparation lifetime"
                );
                assert!(!visible_text(&session.stderr).contains("Finding author suggestions"));
                assert_no_layer_manifests(&directory);
            }
            session.edit_text("Name", "\x7f\x7f\x7f\x7f\x7fmy_project");
            let needed = Instant::now();
            let checkpoint = session.send_key_when_reading(b"\r");
            if route.starts_with("cancel-wait-") {
                session.wait_for("Finding author suggestions");
                session.send(if route == "cancel-wait-escape" {
                    b"\x1b"
                } else {
                    b"\x03"
                });
                assert!(!session.finish().success());
                assert!(!visible_text(&session.stderr).contains("Author (optional)"));
            } else {
                let frame = session.author_frame_since(checkpoint);
                assert_eq!(focused_author(&frame), (DEFAULT_AUTHOR, true), "{frame}");
                assert!(
                    needed.elapsed() < Duration::from_secs(2),
                    "Author exceeded its existing residual-wait bound"
                );
                let text = visible_text(&session.stderr);
                if route == "lifetime" {
                    assert!(
                        needed.elapsed() < Duration::from_millis(750),
                        "expired preparation caused a fresh wait"
                    );
                    assert!(!text.contains("Finding author suggestions"), "{text}");
                } else {
                    assert!(text.contains("Finding author suggestions"), "{text}");
                    assert!(
                        needed.elapsed() >= Duration::from_secs(1),
                        "Name retries consumed the additional Author allowance"
                    );
                }
                assert_owned_source_reaped(pid);
                let frozen = author_screen(&session.screen()).to_owned();
                let until = Instant::now() + Duration::from_millis(100);
                while Instant::now() < until {
                    session.receive(Duration::from_millis(5));
                }
                assert_eq!(author_screen(&session.screen()), frozen);
                session.skip_author();
                finish_after_author(&mut session, &directory);
                assert_eq!(layer_manifest(&directory), json!({"name": "my_project"}));
                assert_only_files(&directory, &["layer.yaml"]);
            }
        }
        assert_owned_source_reaped(pid);
        let text = visible_text(&session.stderr);
        assert!(
            !text.contains("Warning:") && !text.contains("Error:"),
            "{text}"
        );
        if route.starts_with("cancel") {
            assert_eq!(text.matches("cancelled").count(), 1, "{text}");
            assert_eq!(text.matches("No files were changed.").count(), 1, "{text}");
            assert!(!text.contains("Layer initialised"), "{text}");
            assert_only_files(&directory, &[]);
        }
        assert_eq!(session.identity.calls("gh").lines().count(), 1, "{route}");
        assert!(
            session.identity.calls("git").lines().count() <= 1,
            "{route}"
        );
        assert!(session.stdout.is_empty());
        session.evidence(&format!("required-name-preparation-{route}"));
    }
}

#[test]
fn invalid_guided_name_rules_explain_correction_and_retry_before_any_write() {
    for (invalid, guidance) in [
        ("Shared-config", UPPERCASE_NAME_GUIDANCE),
        (
            "two words",
            "Name contains spaces. Replace spaces with hyphens or underscores.",
        ),
        (
            ".config",
            "Unscoped names cannot start with a dot or underscore. Choose a different first character.",
        ),
        ("@Scope/config", UPPERCASE_NAME_GUIDANCE),
        ("配置", NON_ASCII_NAME_GUIDANCE),
    ] {
        let directory = tempdir().unwrap();
        let mut session = Session::new(directory.path(), &["init"], None);
        session.wait_for("Name");
        let checkpoint = session.stderr.len();
        session.send(format!("{invalid}\r").as_bytes());
        session.wait_for_frame_since(checkpoint, "✕", "Name", guidance);
        let transcript = visible_text(&session.stderr);
        assert!(transcript.contains(guidance), "{transcript}");
        if invalid == "Shared-config" {
            assert!(transcript.contains("lowercase"), "{transcript}");
            for unrelated in ["214", "@scope", "digits", "underscore"] {
                assert!(!transcript.contains(unrelated), "{transcript}");
            }
        }
        assert!(!transcript.contains("non-blank"), "{transcript}");
        assert!(!transcript.contains("--name"), "{transcript}");
        assert!(!transcript.contains("Author (optional"), "{transcript}");
        assert_style(&session.stderr, "✕", |style| style.foreground == Some(31));
        assert_no_layer_manifests(directory.path());
        // The editor keeps rejected input. Clear exactly its characters, not bytes.
        session
            .send(format!("{}@scope/_config\r", "\x7f".repeat(invalid.chars().count())).as_bytes());
        session.skip_author();
        session.wait_for("Description (optional");
        session.send(b"\r");
        session.choose_format(directory.path(), LayerManifestFormat::Yaml);
        assert!(session.finish().success());
        session.assert_guided_success(directory.path(), LayerManifestFormat::Yaml);
        assert_eq!(
            layer_manifest(directory.path()),
            json!({"name": "@scope/_config"})
        );
        assert_only_files(directory.path(), &["layer.yaml"]);
    }
}

#[test]
fn invalid_guided_name_can_be_cancelled_without_any_file_changes() {
    for key in [b"\x1b".as_slice(), b"\x03"] {
        let directory = tempdir().unwrap();
        let mut session = Session::new(directory.path(), &["init"], None);
        session.wait_for("Name");
        let checkpoint = session.stderr.len();
        session.send(b"Shared-config\r");
        session.wait_for_frame_since(checkpoint, "✕", "Name", UPPERCASE_NAME_GUIDANCE);
        assert_no_layer_manifests(directory.path());
        session.send(key);
        assert!(!session.finish().success());
        let text = visible_text(&session.stderr);
        assert_eq!(text.matches("cancelled").count(), 1, "{text}");
        assert_eq!(
            text.to_lowercase().matches("no files were changed").count(),
            1,
            "{text}"
        );
        assert!(!text.contains("Error:"), "{text}");
        assert!(!text.contains("Layer initialised"), "{text}");
        assert!(session.stdout.is_empty());
        assert_only_files(directory.path(), &[]);
    }
}

#[test]
fn optional_fields_can_be_skipped_independently() {
    for (author, description, expected) in [
        ("", "", json!({"name": "example"})),
        (
            "Team",
            "",
            json!({"name": "example", "author": {"name": "Team"}}),
        ),
        (
            "Skipped",
            "",
            json!({"name": "example", "author": {"name": "Skipped"}}),
        ),
        (
            "Team",
            "Layer",
            json!({"name": "example", "author": {"name": "Team"}, "description": "Layer"}),
        ),
        (
            "",
            "Layer",
            json!({"name": "example", "description": "Layer"}),
        ),
    ] {
        let directory = tempdir().unwrap();
        let mut session = Session::new(directory.path(), &["init"], None);
        session.wait_for("Name");
        session.send(b"example\r");
        session.custom_author();
        assert!(!visible_text(&session.stderr).contains("Skipped"));
        session.send(format!("{author}\r").as_bytes());
        session.wait_for("Description (optional");
        if author.is_empty() {
            assert!(visible_text(&session.stderr).contains("Skipped"));
        }
        session.send(format!("{description}\r").as_bytes());
        session.choose_format(directory.path(), LayerManifestFormat::Yaml);
        assert!(session.finish().success());
        assert_eq!(layer_manifest(directory.path()), expected);
        if description.is_empty() {
            assert!(visible_text(&session.stderr).contains("Skipped"));
        }
        if !author.is_empty() && !description.is_empty() {
            assert!(!author_summary(&visible_text(&session.stderr)).contains("Skipped"));
            assert!(visible_text(&session.stderr).contains("Author email (optional)"));
            assert!(visible_text(&session.stderr).contains("Author URL (optional)"));
        }
        let transcript = visible_text(&session.stderr);
        session.assert_guided_success(directory.path(), LayerManifestFormat::Yaml);
        if author.is_empty() || description.is_empty() {
            // A user can also type the literal metadata value "Skipped". Only
            // submitted empty answers get this treatment, not that ordinary text.
            let characters = styled_characters(&session.stderr);
            assert!(characters.windows("Skipped".len()).any(|window| {
                window.iter().map(|(c, _)| *c).eq("Skipped".chars())
                    && window.iter().all(|(_, style)| style.dim && style.italic)
            }));
        }
        let format_summary = selector_summary(&transcript);
        assert!(format_summary.contains("yaml"), "{format_summary}");
        assert!(!format_summary.contains("layer."), "{format_summary}");
        assert!(!format_summary.contains("Skipped"), "{format_summary}");
    }
}

#[test]
fn project_author_and_declared_organisation_are_default_without_changing_layer_name() {
    for author in ["Project author", "Fixture organisation"] {
        let directory = tempdir().unwrap();
        let package = json!({"name": "not-the-layer-name", "author": {"name": author}}).to_string();
        fs::write(directory.path().join("package.json"), &package).unwrap();
        let mut session = Session::with_settings(
            directory.path(),
            &["init"],
            None,
            None,
            TerminalSettings {
                identity: Some(github_fixture(json!([
                    {"name": "Fixture organisation", "login": "fixture-org"}
                ]))),
                ..Default::default()
            },
        );
        let layer_name = directory.path().file_name().unwrap().to_str().unwrap();
        session.wait_for("Name");
        session.wait_for(layer_name);
        session.send(b"\r");
        let frame = session.author_frame();
        assert!(
            focused_author(&frame) == (author, true)
                && author_detail(&frame).starts_with("project metadata"),
            "{frame}"
        );
        assert!(frame.contains(DEFAULT_AUTHOR), "{frame}");
        session.send(b"\r");
        session.wait_for("Description (optional");
        let transcript = visible_text(&session.stderr);
        let summary = author_summary(&transcript);
        assert!(summary.contains(author), "{summary}");
        for hint in ["package.json", "GitHub", "GIT_AUTHOR_NAME", "fixture-org"] {
            assert!(!summary.contains(hint), "{summary}");
        }
        finish_after_author(&mut session, directory.path());
        assert_eq!(
            layer_manifest(directory.path()),
            json!({"name": layer_name, "author": {"name": author}})
        );
        assert_eq!(
            fs::read_to_string(directory.path().join("package.json")).unwrap(),
            package
        );
        assert_only_files(directory.path(), &["package.json", "layer.yaml"]);
    }
}

#[test]
fn project_sources_are_grouped_once_with_all_hints_before_identity_alternatives() {
    let directory = tempdir().unwrap();
    let files = [
        (
            "package.json",
            json!({"author": {"name": format!("  {DEFAULT_AUTHOR}  ")}}).to_string(),
        ),
        (
            "Cargo.toml",
            format!(
                "[package]\nauthors = [\"{DEFAULT_AUTHOR}\", \"Cargo alternative\", \"Cargo alternative\"]\n"
            ),
        ),
        (
            "pyproject.toml",
            format!(
                "[project]\nauthors = [{{name = \"{DEFAULT_AUTHOR}\"}}, {{name = \"Python alternative\"}}]\n"
            ),
        ),
    ];
    for (filename, contents) in &files {
        fs::write(directory.path().join(filename), contents).unwrap();
    }
    let mut session = Session::new(directory.path(), &["init"], None);
    session.wait_for("Name");
    session.send(b"example\r");
    let frame = session.author_frame();
    assert_eq!(frame.matches(DEFAULT_AUTHOR).count(), 1, "{frame}");
    let grouped = author_detail(&frame);
    for hint in ["project metadata", "Git"] {
        assert_eq!(grouped.matches(hint).count(), 1, "{grouped}");
    }
    let first = frame.find(DEFAULT_AUTHOR).unwrap();
    let cargo = frame.find("Cargo alternative").unwrap();
    let python = frame.find("Python alternative").unwrap();
    assert!(first < cargo && cargo < python, "{frame}");
    assert_eq!(frame.matches("Cargo alternative").count(), 1, "{frame}");
    assert_eq!(grouped, "project metadata, Git");
    assert!(
        frame.contains(&format!("{DEFAULT_AUTHOR} ({grouped})")),
        "{frame}"
    );
    let cargo_frame = session.focus_author("Cargo alternative", false);
    assert_eq!(author_detail(&cargo_frame), "project metadata");
    let python_frame = session.focus_author("Python alternative", false);
    assert_eq!(author_detail(&python_frame), "project metadata");
    session.choose_author("Python alternative", false);
    finish_after_author(&mut session, directory.path());
    assert_eq!(
        layer_manifest(directory.path()),
        json!({"name": "example", "author": {"name": "Python alternative"}})
    );
    for (filename, contents) in &files {
        assert_eq!(
            fs::read_to_string(directory.path().join(filename)).unwrap(),
            *contents
        );
    }
    assert_only_files(
        directory.path(),
        &["package.json", "Cargo.toml", "pyproject.toml", "layer.yaml"],
    );
}

#[test]
fn organisations_remain_selectable_without_optional_github_email_permissions() {
    for scopes in [None, Some("admin:public_key, gist, read:org, repo")] {
        let directory = tempdir().unwrap();
        let identity = IdentityFixture::new();
        identity.github_with_scopes(
            json!({"name":"Fixture GitHub person","login":"fixture-person","email":"private@example.invalid"}),
            json!({"data":{"viewer":{"login":"fixture-person","organizations":{
                "nodes":[{"name":"Fixture organisation","login":"fixture-org","email":"public-team@example.invalid","websiteUrl":"https://team.invalid","url":"https://github.com/fixture-org"}],
                "pageInfo":{"hasNextPage":false}
            }}}}),
            scopes,
        );
        fs::write(identity.path().join("reject-viewer-email"), "").unwrap();
        let mut session = Session::with_settings(
            directory.path(),
            &["init"],
            None,
            None,
            TerminalSettings {
                identity: Some(identity),
                ..Default::default()
            },
        );
        session.wait_for("Name");
        session.send(b"example\r");
        let frame = session.author_frame();
        assert_eq!(focused_author(&frame), (DEFAULT_AUTHOR, true));
        let organisation = session.focus_author("Fixture organisation", false);
        assert_eq!(author_detail(&organisation), "GitHub organisation");
        let checkpoint = session.stderr.len();
        session.send(b"\r");
        let email = session.contact_frame_since(checkpoint, "Author email (optional)");
        assert!(
            email.contains("public-team@example.invalid (GitHub organisation)"),
            "{email}"
        );
        assert!(!email.contains("private@example.invalid"));
        let checkpoint = session.stderr.len();
        session.send(b"\r");
        let url = session.contact_frame_since(checkpoint, "Author URL (optional)");
        assert!(
            url.contains("https://team.invalid (GitHub organisation)"),
            "{url}"
        );
        session.send(b"\r");
        finish_after_author(&mut session, directory.path());
        assert_eq!(
            layer_manifest(directory.path()),
            json!({"name":"example","author":{
                "name":"Fixture organisation","email":"public-team@example.invalid","url":"https://team.invalid"
            }})
        );
        let calls = fs::read_to_string(session.identity.path().join("gh-calls")).unwrap();
        assert_eq!(calls.lines().count(), 2, "{calls}");
        assert!(calls.contains("user --include"));
        assert!(!calls.contains("viewer { login email"));
        assert!(!calls.contains("auth "));
        session.evidence("organisations-without-email-scope");
    }
}

#[test]
fn github_organisation_can_be_selected_without_storing_membership_or_leaking_credentials() {
    let directory = tempdir().unwrap();
    let mut session = Session::with_settings(
        directory.path(),
        &["init"],
        None,
        None,
        TerminalSettings {
            identity: Some(github_fixture(json!([
                {"name": "Fixture organisation", "login": "fixture-org"}
            ]))),
            ..Default::default()
        },
    );
    session.wait_for("Name");
    session.send(b"example\r");
    let frame = session.author_frame();
    assert_eq!(focused_author(&frame), (DEFAULT_AUTHOR, true));
    assert_eq!(author_detail(&frame), "Git");
    let profile = session.focus_author("Fixture GitHub person", false);
    assert_eq!(author_detail(&profile), "GitHub");
    let organisation = session.focus_author("Fixture organisation", false);
    assert_eq!(author_detail(&organisation), "GitHub organisation");
    assert!(
        organisation.contains("● Fixture organisation (GitHub organisation)"),
        "{organisation}"
    );
    session.choose_author("Fixture organisation", false);
    session.wait_for("Description (optional");
    let text = visible_text(&session.stderr);
    let summary = author_summary(&text);
    assert!(summary.contains("Fixture organisation"), "{summary}");
    assert!(
        !summary.contains("fixture-org") && !summary.contains("GitHub"),
        "{summary}"
    );
    finish_after_author(&mut session, directory.path());
    assert_eq!(
        layer_manifest(directory.path()),
        json!({"name": "example", "author": {"name": "Fixture organisation"}})
    );
    let root = session.identity.path();
    let environment = fs::read_to_string(root.join("gh-environment")).unwrap();
    for (key, value) in [
        ("HOME", root.join("home")),
        ("XDG_CONFIG_HOME", root.join("xdg")),
        ("GH_CONFIG_DIR", root.join("gh")),
        ("GIT_CONFIG_GLOBAL", root.join("gitconfig")),
        ("PATH", root.join("bin")),
    ] {
        assert!(
            environment
                .lines()
                .any(|line| line == format!("{key}={}", value.display())),
            "{environment}"
        );
    }
    for line in environment.lines() {
        let key = line.split_once('=').unwrap().0;
        assert!(
            !key.contains("TOKEN") && !key.contains("PASSWORD") && !key.contains("SECRET"),
            "Unexpected credential variable: {key}"
        );
        assert!(!matches!(
            key,
            "GIT_CONFIG_COUNT"
                | "GIT_CONFIG_SYSTEM"
                | "GIT_AUTHOR_EMAIL"
                | "GIT_COMMITTER_NAME"
                | "GIT_COMMITTER_EMAIL"
                | "USER"
                | "LOGNAME"
        ));
    }
    let calls = fs::read_to_string(root.join("gh-calls")).unwrap();
    assert_eq!(calls.lines().count(), 2, "{calls}");
    assert!(
        calls
            .lines()
            .all(|line| line.starts_with("api --hostname github.com ")),
        "{calls}"
    );
    assert!(
        !calls.contains("auth login") && !calls.contains("auth refresh"),
        "{calls}"
    );
    assert_only_files(directory.path(), &["layer.yaml"]);
}

#[test]
fn long_author_lists_scroll_natively_without_dropping_declared_names() {
    for cols in [40, 80] {
        let directory = tempdir().unwrap();
        let names: Vec<_> = (0..36)
            .map(|index| format!("Project author {index:02}"))
            .collect();
        let cargo = format!(
            "[package]\nauthors = {}\n",
            serde_json::to_string(&names).unwrap()
        );
        fs::write(directory.path().join("Cargo.toml"), &cargo).unwrap();
        let mut session = Session::with_settings(
            directory.path(),
            &["init"],
            None,
            None,
            TerminalSettings {
                rows: 16,
                cols,
                ..Default::default()
            },
        );
        session.wait_for("Name");
        session.send(b"example\r");
        let frame = session.author_frame();
        assert_eq!(focused_author(&frame), ("Project author 00", true));
        assert_eq!(author_detail(&frame), "project metadata");
        assert!(session.screen().contains("Project author 00"));
        assert_eq!(inline_source_count(&frame), 7);
        assert_eq!(
            session
                .screen()
                .split_whitespace()
                .collect::<String>()
                .matches("projectmetadata")
                .count(),
            7
        );
        assert!(
            !frame.contains("Project author 35"),
            "Expected a scroll window, not every row: {frame}"
        );
        for name in ["Project author 18", "Project author 35"] {
            let frame = session.focus_author(name, false);
            assert_eq!(focused_author(&frame), (name, true));
            assert_eq!(author_detail(&frame), "project metadata");
            assert!(session.screen().contains(name), "{}", session.screen());
            assert_eq!(inline_source_count(&frame), 7);
            assert_eq!(
                session
                    .screen()
                    .split_whitespace()
                    .collect::<String>()
                    .matches("projectmetadata")
                    .count(),
                7
            );
        }
        session.choose_author("Project author 35", false);
        finish_after_author(&mut session, directory.path());
        let transcript = visible_text(&session.stderr);
        for name in names {
            assert!(transcript.contains(&name), "Missing {name}: {transcript}");
        }
        assert_eq!(
            layer_manifest(directory.path()),
            json!({"name": "example", "author": {"name": "Project author 35"}})
        );
        assert_eq!(
            fs::read_to_string(directory.path().join("Cargo.toml")).unwrap(),
            cargo
        );
        assert_only_files(directory.path(), &["Cargo.toml", "layer.yaml"]);
    }
}

#[test]
fn candidate_names_that_match_actions_remain_literal_author_metadata() {
    for name in [
        "Skip",
        "Enter another author",
        "👤 Literal ◇ name",
        "✎  Enter another author",
        "✏️ Enter another author",
        "Team (tools)",
        "Team (GitHub profile)",
        "Team · identity",
        "Team - project",
    ] {
        let directory = tempdir().unwrap();
        let package = json!({"author": {"name": name}}).to_string();
        fs::write(directory.path().join("package.json"), &package).unwrap();
        let mut session = Session::new(directory.path(), &["init"], None);
        session.wait_for("Name");
        session.send(b"example\r");
        let frame = session.author_frame();
        assert!(
            focused_author(&frame) == (name, true) && author_detail(&frame) == "project metadata",
            "{frame}"
        );
        session.choose_author(name, false);
        session.wait_for("Description (optional");
        let text = visible_text(&session.stderr);
        let summary = author_summary(&text);
        assert!(summary.contains(name), "{summary}");
        assert!(
            !summary.contains("Skipped") && !summary.contains("package.json"),
            "{summary}"
        );
        finish_after_author(&mut session, directory.path());
        assert_eq!(
            layer_manifest(directory.path()),
            json!({"name": "example", "author": {"name": name}})
        );
        assert_only_files(directory.path(), &["package.json", "layer.yaml"]);
    }
}

#[test]
fn direct_skip_is_one_author_question_even_with_action_like_candidate_names() {
    let directory = tempdir().unwrap();
    fs::write(
        directory.path().join("Cargo.toml"),
        "[package]\nauthors = [\"Skip\", \"Enter another author\"]\n",
    )
    .unwrap();
    let mut session = Session::new(directory.path(), &["init"], None);
    session.wait_for("Name");
    session.send(b"example\r");
    session.skip_author();
    let text = visible_text(&session.stderr);
    assert_eq!(
        text.lines()
            .filter(|line| line.contains('◇') && line.contains("Author (optional)"))
            .count(),
        1,
        "{text}"
    );
    let summary = author_summary(&text);
    assert!(summary.contains("Skipped"), "{summary}");
    assert!(
        !summary.contains("Enter another author") && !summary.contains("Cargo.toml"),
        "{summary}"
    );
    finish_after_author(&mut session, directory.path());
    assert_eq!(layer_manifest(directory.path()), json!({"name": "example"}));
    assert_only_files(directory.path(), &["Cargo.toml", "layer.yaml"]);
}

#[test]
fn author_choices_and_hints_remain_meaningful_without_colour_or_on_basic_terminals() {
    for settings in [
        TerminalSettings {
            no_color: Some("1"),
            ..Default::default()
        },
        TerminalSettings {
            term: "dumb",
            colour: Some(false),
            ..Default::default()
        },
    ] {
        let directory = tempdir().unwrap();
        let mut session = Session::with_settings(directory.path(), &["init"], None, None, settings);
        session.wait_for("Name");
        session.send(b"example\r");
        let frame = session.author_frame();
        for label in [DEFAULT_AUTHOR, "Git", "Enter another author", "Skip"] {
            assert!(frame.contains(label), "{frame}");
        }
        assert!(
            frame.contains(&format!("● {DEFAULT_AUTHOR} (Git)")),
            "{frame}"
        );
        assert!(frame.contains("○ Enter another author"), "{frame}");
        assert!(frame.contains("○ Skip"), "{frame}");
        assert_eq!(author_detail(&frame), "Git");
        let alternate = session.focus_author("Enter another author", true);
        assert!(
            alternate.contains(&format!("{DEFAULT_AUTHOR} (Git)")),
            "{alternate}"
        );
        assert_eq!(author_rows(&frame), author_rows(&alternate));
        session.focus_author(DEFAULT_AUTHOR, false);
        session.send(b"\r");
        finish_after_author(&mut session, directory.path());
        assert_no_sgr(&session.stderr);
        assert_eq!(
            layer_manifest(directory.path()),
            json!({"name": "example", "author": {"name": DEFAULT_AUTHOR}})
        );
        assert_only_files(directory.path(), &["layer.yaml"]);
    }
}

#[test]
fn focused_summaries_collapse_repeated_project_sources_without_losing_grouped_names() {
    for (count, expected) in [
        (1, "Git"),
        (2, "project metadata, Git"),
        (3, "project metadata, Git"),
        (4, "project metadata, Git"),
    ] {
        let directory = tempdir().unwrap();
        if count >= 2 {
            fs::write(
                directory.path().join("package.json"),
                json!({"author": DEFAULT_AUTHOR}).to_string(),
            )
            .unwrap();
        }
        if count >= 3 {
            fs::write(
                directory.path().join("Cargo.toml"),
                format!("[package]\nauthors = [\"{DEFAULT_AUTHOR}\", \"{DEFAULT_AUTHOR}\"]\n"),
            )
            .unwrap();
        }
        if count >= 4 {
            fs::write(
                directory.path().join("pyproject.toml"),
                format!("[project]\nauthors = [{{name = \"{DEFAULT_AUTHOR}\"}}]\n"),
            )
            .unwrap();
        }
        let mut session = Session::new(directory.path(), &["init"], None);
        session.wait_for("Name");
        session.send(b"example\r");
        let frame = session.author_frame();
        assert_eq!(focused_author(&frame), (DEFAULT_AUTHOR, true));
        assert_eq!(frame.matches(DEFAULT_AUTHOR).count(), 1, "{frame}");
        assert_eq!(author_detail(&frame), expected);
        assert_eq!(
            frame.matches(&format!(" ({expected})")).count(),
            1,
            "{frame}"
        );
        // Even the full grouped list is one logical row, not a separate detail
        // line. The terminal may wrap that row naturally at its right margin.
        assert!(!frame.contains("│       "), "{frame}");
        session.send(b"\r");
        finish_after_author(&mut session, directory.path());
        assert_eq!(
            layer_manifest(directory.path()),
            json!({"name": "example", "author": {"name": DEFAULT_AUTHOR}})
        );
    }
}

#[test]
fn equal_project_identity_profile_and_memberships_keep_the_same_compact_summary_on_focus() {
    let directory = tempdir().unwrap();
    fs::write(
        directory.path().join("package.json"),
        json!({"author": DEFAULT_AUTHOR}).to_string(),
    )
    .unwrap();
    let identity = IdentityFixture::new();
    identity.github(
        json!({"name": DEFAULT_AUTHOR, "login": "same-profile"}),
        json!({"data": {"viewer": {"login": "same-profile", "organizations": {
            "nodes": [
                {"name": DEFAULT_AUTHOR, "login": "first-org"},
                {"name": DEFAULT_AUTHOR, "login": "second-org"}
            ],
            "pageInfo": {"hasNextPage": false, "endCursor": null}
        }}}}),
    );
    let mut session = Session::with_settings(
        directory.path(),
        &["init"],
        None,
        None,
        TerminalSettings {
            identity: Some(identity),
            ..Default::default()
        },
    );
    session.wait_for("Name");
    session.send(b"example\r");
    let frame = session.author_frame();
    assert_eq!(focused_author(&frame), (DEFAULT_AUTHOR, true));
    assert_eq!(frame.matches(DEFAULT_AUTHOR).count(), 1, "{frame}");
    assert!(frame.contains(&format!("● {DEFAULT_AUTHOR}")), "{frame}");
    let selected = frame
        .lines()
        .find(|line| line.starts_with("│  ● "))
        .unwrap();
    assert!(
        !selected.contains('👤') && !selected.contains('🏢'),
        "{selected}"
    );
    assert_eq!(
        author_detail(&frame),
        "project metadata, Git, GitHub, GitHub organisation"
    );
    let alternate = session.focus_author("Enter another author", true);
    assert!(
        alternate.contains(&format!(
            "{DEFAULT_AUTHOR} (project metadata, Git, GitHub, GitHub organisation)"
        )),
        "{alternate}"
    );
    assert_eq!(author_rows(&frame), author_rows(&alternate));
    session.focus_author(DEFAULT_AUTHOR, false);
    session.send(b"\r");
    finish_after_author(&mut session, directory.path());
    let transcript = visible_text(&session.stderr);
    let summary = author_summary(&transcript);
    assert!(
        summary.contains(&format!("│  {DEFAULT_AUTHOR}\r\n")),
        "{summary}"
    );
    for decoration in [
        "◈",
        "package.json",
        "GIT_AUTHOR_NAME",
        "same-profile",
        "first-org",
        "second-org",
    ] {
        assert!(!summary.contains(decoration), "{summary}");
    }
    assert_eq!(
        layer_manifest(directory.path()),
        json!({"name": "example", "author": {"name": DEFAULT_AUTHOR}})
    );
}

#[test]
fn unicode_and_basic_summaries_stay_visible_without_guessing_project_entity_types() {
    for term in ["xterm-256color", "dumb"] {
        let directory = tempdir().unwrap();
        fs::write(
            directory.path().join("package.json"),
            json!({"author": "A company-like project name"}).to_string(),
        )
        .unwrap();
        let identity = github_fixture(json!([
            {"name": DEFAULT_AUTHOR, "login": "same-name-org"},
            {"name": "Membership-only name", "login": "only-org"}
        ]));
        let mut session = Session::with_settings(
            directory.path(),
            &["init"],
            None,
            None,
            TerminalSettings {
                term,
                no_color: Some("1"),
                identity: Some(identity),
                ..Default::default()
            },
        );
        session.wait_for("Name");
        session.send(b"example\r");
        let initial = session.author_frame();
        for (name, summary) in [
            (DEFAULT_AUTHOR, "Git, GitHub organisation"),
            ("Fixture GitHub person", "GitHub"),
            ("Membership-only name", "GitHub organisation"),
        ] {
            assert!(
                initial.contains(&format!("{name} ({summary})")),
                "{initial}"
            );
        }
        for (name, action, expected_detail) in [
            ("A company-like project name", false, "project metadata"),
            (DEFAULT_AUTHOR, false, "Git, GitHub organisation"),
            ("Fixture GitHub person", false, "GitHub"),
            ("Membership-only name", false, "GitHub organisation"),
            ("Enter another author", true, ""),
            ("Skip", true, ""),
        ] {
            let frame = session.focus_author(name, action);
            assert_eq!(focused_author(&frame), (name, !action));
            assert!(frame.contains(&format!("│  ● {name}")), "{frame}");
            let selected = frame
                .lines()
                .find(|line| line.starts_with("│  ● "))
                .unwrap();
            assert_eq!(
                console::measure_text_width(selected.split_once(name).unwrap().0),
                5
            );
            assert_eq!(author_detail(&frame), expected_detail);
            if !action {
                assert_eq!(author_rows(&initial), author_rows(&frame));
            }
            if name == DEFAULT_AUTHOR {
                assert!(
                    frame.contains("A company-like project name (project metadata)"),
                    "{frame}"
                );
            }
        }
        session.send(b"\r");
        finish_after_author(&mut session, directory.path());
        assert_no_sgr(&session.stderr);
        assert_eq!(layer_manifest(directory.path()), json!({"name": "example"}));
    }
}

#[test]
fn narrow_source_summaries_keep_text_and_wrapping_fixed_until_submission() {
    for cols in [40, 60, 80] {
        let directory = tempdir().unwrap();
        // A wide label and a retained Enterprise host exercise display-column wrapping,
        // not byte/character counts. No network or real account is consulted.
        let profile_name = "配置 Profile 🦀";
        let login = "profile-login-not-for-display";
        let host = "longtoken-abcdefghijklmnopqrstuvwxyz-abcdefghijklmnopqrstuvwxyz.example";
        let identity = IdentityFixture::new().with_github_host(host);
        identity.github(
            json!({"name": profile_name, "login": login}),
            json!({"data": {"viewer": {"login": login, "organizations": {
                "nodes": [{"name": "Short organisation", "login": "short-org"}],
                "pageInfo": {"hasNextPage": false, "endCursor": null}
            }}}}),
        );
        let mut session = Session::with_settings(
            directory.path(),
            &["init"],
            None,
            None,
            TerminalSettings {
                cols,
                rows: 16,
                identity: Some(identity),
                ..Default::default()
            },
        );
        session.wait_for("Name");
        session.send(b"example\r");
        let initial = session.author_frame();
        let initial_screen = author_screen(&session.screen()).replace('●', "○");
        let frame = session.focus_author(profile_name, false);
        assert_eq!(focused_author(&frame), (profile_name, true));
        assert_style(&session.stderr, " (GitHub on", |style| {
            style.dim && !style.bold && style.foreground.is_none()
        });
        let detail = author_detail(&frame);
        // The concise summary is not shortened or split by the renderer, even when the
        // terminal must wrap the row across several physical lines.
        assert_eq!(detail, format!("GitHub on {host}"));
        assert!(!frame.contains(login), "{frame}");
        let selected = frame.lines().find(|line| line.contains('●')).unwrap();
        let name_column = console::measure_text_width(selected.split_once(profile_name).unwrap().0);
        assert_eq!(name_column, 5);
        assert_eq!(selected, format!("│  ● {profile_name} ({detail})"));
        assert!(console::measure_text_width(selected) > usize::from(cols));
        assert!(!frame.contains("│       "), "{frame}");
        let screen = session.screen();
        assert!(screen.contains(profile_name), "{screen}");
        assert_eq!(author_rows(&initial), author_rows(&frame));
        assert_eq!(author_screen(&screen).replace('●', "○"), initial_screen);
        assert!(
            screen
                .split_whitespace()
                .collect::<String>()
                .contains(&detail.split_whitespace().collect::<String>()),
            "wrapped source text is missing: {screen}"
        );
        assert!(
            !screen.contains("GIT_AUTHOR_NAME"),
            "old detail survived: {screen}"
        );
        let organisation = session.focus_author("Short organisation", false);
        assert_eq!(
            author_detail(&organisation),
            format!("GitHub organisation on {host}")
        );
        assert_eq!(author_rows(&initial), author_rows(&organisation));
        let short = session.focus_author(DEFAULT_AUTHOR, false);
        assert_eq!(author_detail(&short), "Git");
        let screen = session.screen();
        assert_eq!(author_rows(&initial), author_rows(&short));
        assert_eq!(author_screen(&screen).replace('●', "○"), initial_screen);
        for action in ["Enter another author", "Skip"] {
            let frame = session.focus_author(action, true);
            assert_eq!(focused_author(&frame), (action, false));
            assert!(author_detail(&frame).is_empty(), "{frame}");
            assert_eq!(author_rows(&initial), author_rows(&frame));
            assert_eq!(
                author_screen(&session.screen()).replace('●', "○"),
                initial_screen
            );
        }
        session.choose_author(DEFAULT_AUTHOR, false);
        session.wait_for("Description (optional)");
        let screen = session.screen();
        assert!(
            !screen.contains(" (Git)")
                && !screen.contains(" (GitHub")
                && !screen.contains("longtoken")
                && !screen.contains("short-org"),
            "submitted answer retained sources: {screen}"
        );
        let transcript = visible_text(&session.stderr);
        let summary = author_summary(&transcript);
        assert!(
            summary.contains(&format!("│  {DEFAULT_AUTHOR}\r\n")),
            "{summary}"
        );
        for glyph in [
            "👤",
            "🏢",
            "◈",
            "✏️",
            "⏭",
            " (Git)",
            " · identity",
            " · organisation",
        ] {
            assert!(!summary.contains(glyph), "{summary}");
        }
        finish_after_author(&mut session, directory.path());
        assert_eq!(
            layer_manifest(directory.path()),
            json!({"name": "example", "author": {"name": DEFAULT_AUTHOR}})
        );
    }
}

#[test]
fn contact_sources_wrap_and_clear_independently_with_scoped_themes_in_real_terminals() {
    for cols in [40, 60, 80] {
        for (term, colour) in [
            ("xterm-256color", true),
            ("xterm-256color", false),
            ("dumb", false),
        ] {
            let directory = tempdir().unwrap();
            let email = "work@example.com";
            let website =
                "https://example.com/long-shared-author-contact/website-with-an-explicit-scheme";
            let login = "contact-longtoken-abcdefghijklmnopqrstuvwxyz-ABCDEFGHIJKLMNOPQRSTUVWXYZ";
            let host = "longtoken-abcdefghijklmnopqrstuvwxyz-abcdefghijklmnopqrstuvwxyz.example";
            fs::write(
                directory.path().join("package.json"),
                json!({"author":{"name":DEFAULT_AUTHOR,"email":email,"url":website}}).to_string(),
            )
            .unwrap();
            fs::write(
                directory.path().join("Cargo.toml"),
                format!("[package]\nauthors = ['{DEFAULT_AUTHOR} <alternate@example.com>']\n"),
            )
            .unwrap();
            fs::write(
                directory.path().join("pyproject.toml"),
                format!(
                    "[project]\nauthors = [{{name = '{DEFAULT_AUTHOR}', email = '{email}'}}]\n"
                ),
            )
            .unwrap();
            let identity = IdentityFixture::new().with_github_host(host);
            identity.github(
                json!({"name":DEFAULT_AUTHOR,"login":login,"blog":website,"html_url":format!("https://{host}/{login}")}),
                json!({"data":{"viewer":{"login":login,"email":email,"organizations":{"nodes":[],"pageInfo":{"hasNextPage":false,"endCursor":null}}}}}),
            );
            let mut session = Session::with_settings(
                directory.path(),
                &["init"],
                None,
                None,
                TerminalSettings {
                    cols,
                    rows: 24,
                    term,
                    colour: Some(colour),
                    identity: Some(identity),
                    ..Default::default()
                },
            );
            session.wait_for_frame_since(0, "◆", "Name", "");
            session.send(b"example\r");
            session.author_frame();
            let checkpoint = session.stderr.len();
            session.send(b"\r");
            let email_frame = session.contact_frame_since(checkpoint, "Author email (optional)");
            let hint = format!("project metadata, GitHub on {host}");
            assert!(
                email_frame.contains(&format!("{email} ({hint})")),
                "{email_frame}"
            );
            assert!(
                console::measure_text_width(
                    email_frame.lines().find(|line| line.contains('●')).unwrap()
                ) > usize::from(cols)
            );
            let screen = session.screen();
            let initial_email_screen =
                selector_screen(&screen, "Author email (optional)").replace('●', "○");
            session.evidence(&format!(
                "author-contact-email-active-{cols}-{term}-{colour}"
            ));
            assert!(
                screen
                    .split_whitespace()
                    .collect::<String>()
                    .contains(&hint.split_whitespace().collect::<String>()),
                "wrapped contact summary missing: {screen}"
            );
            assert!(email_frame.contains("○ alternate@example.com (project metadata)"));
            for hidden in [
                "author.email",
                "package.authors",
                login,
                " (Git,",
                "👤",
                "◇   ",
                "✏️",
                "⏭",
            ] {
                assert!(!email_frame.contains(hidden), "{email_frame}");
            }
            if colour {
                assert_style(
                    &session.stderr[checkpoint..],
                    " (project metadata",
                    |style| style.dim && !style.bold && style.foreground.is_none(),
                );
            }
            assert_no_layer_manifests(directory.path());
            for label in ["alternate@example.com", "Enter another email", "Skip"] {
                let moved = session.focus_contact("Author email (optional)", label);
                assert_eq!(author_rows(&email_frame), author_rows(&moved));
                assert_eq!(
                    selector_screen(&session.screen(), "Author email (optional)").replace('●', "○"),
                    initial_email_screen
                );
                if label.contains("another") || label == "Skip" {
                    assert_eq!(author_detail(&moved), "");
                    assert!(moved.contains(&format!("│  ● {label}\n")));
                }
            }
            let checkpoint = session.stderr.len();
            session.send(b"\r");
            let url_frame = session.contact_frame_since(checkpoint, "Author URL (optional)");
            assert!(url_frame.contains(website), "{url_frame}");
            assert!(url_frame.contains(&format!("https://{host}/{login} (GitHub on {host})")));
            assert!(url_frame.contains(&format!("{website} ({hint})")));
            assert!(!url_frame.contains("authors email"));
            let screen = session.screen();
            let initial_url_screen =
                selector_screen(&screen, "Author URL (optional)").replace('●', "○");
            session.evidence(&format!("author-contact-url-active-{cols}-{term}-{colour}"));
            assert!(
                screen
                    .split_whitespace()
                    .collect::<String>()
                    .contains(&website.split_whitespace().collect::<String>()),
                "{screen}"
            );
            for label in [
                format!("https://{host}/{login}"),
                "Enter another URL".into(),
            ] {
                let moved = session.focus_contact("Author URL (optional)", &label);
                assert_eq!(author_rows(&url_frame), author_rows(&moved));
                assert_eq!(
                    selector_screen(&session.screen(), "Author URL (optional)").replace('●', "○"),
                    initial_url_screen
                );
            }
            let checkpoint = session.stderr.len();
            session.send(b"\r");
            let custom = session.contact_frame_since(checkpoint, "Author URL (optional)");
            assert!(
                !custom.contains('●') && !custom.contains("https://"),
                "{custom}"
            );
            let screen = session.screen();
            assert!(
                !screen.contains("GitHub on") && !screen.contains("longtoken"),
                "{screen}"
            );
            session.send(b"mailto:custom@example.com\r");
            session.wait_for_frame_since(checkpoint, "◆", "Description (optional)", "");
            assert_no_layer_manifests(directory.path());
            let screen = session.screen();
            assert!(
                !screen.contains(" (GitHub") && !screen.contains("author.url"),
                "completed source leak: {screen}"
            );
            session.send(b"\r");
            session.choose_format(directory.path(), LayerManifestFormat::Yaml);
            assert!(session.finish().success());
            assert_eq!(
                layer_manifest(directory.path()),
                json!({"name":"example","author":{"name":DEFAULT_AUTHOR,"url":"mailto:custom@example.com"}})
            );
            let text = visible_text(&session.stderr);
            let format = text.rsplit_once("◆  Layer manifest format").unwrap().1;
            assert!(
                !format.contains("👤")
                    && !format.contains("Enter another URL")
                    && !format.contains("GitHub profile")
            );
            if !colour {
                assert_no_sgr(&session.stderr);
            }
            session.evidence(&format!("author-contact-stable-{cols}-{term}-{colour}"));
        }
    }
}

#[test]
fn contact_lists_scroll_natively_with_stable_summaries_and_plain_actions() {
    for cols in [40, 60, 80] {
        let directory = tempdir().unwrap();
        let authors = (0..16)
            .map(|index| format!("'{DEFAULT_AUTHOR} <contact-{index:02}@example.com>'"))
            .collect::<Vec<_>>()
            .join(", ");
        fs::write(
            directory.path().join("Cargo.toml"),
            format!("[package]\nauthors = [{authors}]\n"),
        )
        .unwrap();
        let identity = IdentityFixture::new();
        let nodes = (0..16)
            .map(|index| {
                json!({
                    "name": DEFAULT_AUTHOR, "login": format!("org-{index:02}"),
                    "url": format!("https://example.com/{index:02}")
                })
            })
            .collect::<Vec<_>>();
        identity.github(
            json!({"name":"Other profile", "login":"other"}),
            json!({
                "data":{"viewer":{"login":"other","organizations":{
                    "nodes":nodes,"pageInfo":{"hasNextPage":false,"endCursor":null}
                }}}
            }),
        );
        let mut session = Session::with_settings(
            directory.path(),
            &["init"],
            None,
            None,
            TerminalSettings {
                cols,
                identity: Some(identity),
                ..Default::default()
            },
        );
        session.wait_for_frame_since(0, "◆", "Name", "");
        session.send(b"example\r");
        session.author_frame();
        let checkpoint = session.stderr.len();
        session.send(b"\r");
        let initial = session.contact_frame_since(checkpoint, "Author email (optional)");
        assert!(author_rows(&initial).len() <= 7, "{initial}");
        assert!(!initial.contains("contact-15@"), "{initial}");
        let last = session.focus_contact("Author email (optional)", "contact-15@example.com");
        assert!(
            last.contains("● contact-15@example.com (project metadata)"),
            "{last}"
        );
        assert!(session.screen().contains("contact-15@example.com"));
        assert!(author_rows(&last).len() <= 7);
        for action in ["Enter another email", "Skip"] {
            let frame = session.focus_contact("Author email (optional)", action);
            assert!(frame.contains(&format!("│  ● {action}\n")), "{frame}");
            assert!(frame.contains("contact-15@example.com (project metadata)"));
        }
        session.focus_contact("Author email (optional)", "contact-15@example.com");
        let checkpoint = session.stderr.len();
        session.send(b"\r");
        let initial = session.contact_frame_since(checkpoint, "Author URL (optional)");
        assert!(author_rows(&initial).len() <= 7);
        let last = session.focus_contact("Author URL (optional)", "https://example.com/15");
        assert!(
            last.contains("● https://example.com/15 (GitHub organisation)"),
            "{last}"
        );
        assert!(session.screen().contains("https://example.com/15"));
        assert!(author_rows(&last).len() <= 7);
        for action in ["Enter another URL", "Skip"] {
            let frame = session.focus_contact("Author URL (optional)", action);
            assert!(frame.contains(&format!("│  ● {action}\n")), "{frame}");
            assert!(frame.contains("https://example.com/15 (GitHub organisation)"));
        }
        session.focus_contact("Author URL (optional)", "https://example.com/15");
        let checkpoint = session.stderr.len();
        session.send(b"\r");
        session.wait_for_frame_since(checkpoint, "◆", "Description (optional)", "");
        let screen = session.screen();
        assert!(
            !screen.contains(" (project metadata)") && !screen.contains(" (GitHub organisation)"),
            "{screen}"
        );
        finish_after_author(&mut session, directory.path());
        assert_eq!(
            layer_manifest(directory.path()),
            json!({"name":"example","author":{
                "name":DEFAULT_AUTHOR,"email":"contact-15@example.com","url":"https://example.com/15"
            }})
        );
        session.evidence(&format!("author-contact-scroll-{cols}"));
    }
}

#[test]
fn contact_candidate_punctuation_and_action_words_stay_literal_in_real_terminals() {
    for cols in [40, 60, 80] {
        let directory = tempdir().unwrap();
        let name = "Skip (literal)";
        let email = "Skip@example.com";
        let url = "https://example.com/Enter_another_URL(Skip)";
        fs::write(
            directory.path().join("package.json"),
            json!({"author":{
                "name":name,"email":email,"url":url
            }})
            .to_string(),
        )
        .unwrap();
        let mut session = Session::with_settings(
            directory.path(),
            &["init"],
            None,
            None,
            TerminalSettings {
                cols,
                ..Default::default()
            },
        );
        session.wait_for_frame_since(0, "◆", "Name", "");
        session.send(b"example\r");
        let author = session.author_frame();
        assert_eq!(focused_author(&author), (name, true));
        let checkpoint = session.stderr.len();
        session.send(b"\r");
        let email_frame = session.contact_frame_since(checkpoint, "Author email (optional)");
        assert_eq!(focused_author(&email_frame), (email, true));
        let checkpoint = session.stderr.len();
        session.send(b"\r");
        let url_frame = session.contact_frame_since(checkpoint, "Author URL (optional)");
        assert_eq!(focused_author(&url_frame), (url, true));
        let checkpoint = session.stderr.len();
        session.send(b"\r");
        session.wait_for_frame_since(checkpoint, "◆", "Description (optional)", "");
        let text = visible_text(&session.stderr[checkpoint..]);
        assert!(text.contains(&format!("│  {url}\r\n")), "{text}");
        assert!(!text.contains("project metadata"));
        finish_after_author(&mut session, directory.path());
        assert_eq!(
            layer_manifest(directory.path()),
            json!({"name":"example","author":{
                "name":name,"email":email,"url":url
            }})
        );
    }
}

#[test]
fn contact_cancellation_clears_wrapped_selector_decoration_and_creates_nothing() {
    for (cols, key) in [
        (40, b"\x1b".as_slice()),
        (60, b"\x03".as_slice()),
        (80, b"\x03".as_slice()),
    ] {
        for field in ["Author email (optional)", "Author URL (optional)"] {
            let directory = tempdir().unwrap();
            fs::write(directory.path().join("package.json"),json!({"author":{"name":DEFAULT_AUTHOR,"email":"long-contact-for-cancellation@example.com","url":"https://example.com/long-contact-for-cancellation"}}).to_string()).unwrap();
            let mut session = Session::with_settings(
                directory.path(),
                &["init"],
                None,
                None,
                TerminalSettings {
                    cols,
                    rows: 16,
                    ..Default::default()
                },
            );
            session.wait_for_frame_since(0, "◆", "Name", "");
            session.send(b"example\r");
            session.author_frame();
            let checkpoint = session.stderr.len();
            session.send(b"\r");
            session.contact_frame_since(checkpoint, "Author email (optional)");
            if field == "Author URL (optional)" {
                let checkpoint = session.stderr.len();
                session.send(b"\r");
                session.contact_frame_since(checkpoint, field);
            }
            assert_no_layer_manifests(directory.path());
            session.wait_for_shared_input();
            session.send(key);
            assert!(!session.finish().success());
            assert!(session.stdout.is_empty());
            let screen = session.screen();
            for stale in [
                " (project metadata)",
                "author.email)",
                "author.url)",
                "✏️",
                "⏭",
            ] {
                assert!(!screen.contains(stale), "stale {stale}: {screen}");
            }
            let text = visible_text(&session.stderr);
            assert_eq!(
                text.matches("Layer initialisation cancelled. No files were changed.")
                    .count(),
                1
            );
            assert!(!text.contains("Description (optional)"));
            assert_no_layer_manifests(directory.path());
        }
    }
}

#[test]
fn author_cancellation_clears_all_source_summaries_from_the_visible_frame() {
    for (cols, key) in [(40, b"\x1b".as_slice()), (80, b"\x03".as_slice())] {
        let directory = tempdir().unwrap();
        let mut session = Session::with_settings(
            directory.path(),
            &["init"],
            None,
            None,
            TerminalSettings {
                cols,
                rows: 16,
                ..Default::default()
            },
        );
        session.wait_for("Name");
        session.send(b"example\r");
        let frame = session.author_frame();
        assert_eq!(author_detail(&frame), "Git");
        session.send(key);
        assert!(!session.finish().success());
        let screen = session.screen();
        assert!(
            !screen.contains(" (Git)")
                && !screen.contains(" · identity")
                && !screen.contains(" · organisation"),
            "{screen}"
        );
        for glyph in ["👤", "🏢", "◈", "✏️", "⏭"] {
            assert!(!screen.contains(glyph), "{screen}");
        }
        let transcript = visible_text(&session.stderr);
        assert_eq!(
            transcript
                .matches("Layer initialisation cancelled. No files were changed.")
                .count(),
            1,
            "{transcript}"
        );
        assert!(session.stdout.is_empty());
        assert_no_layer_manifests(directory.path());
    }
}

#[test]
fn missing_git_and_gh_still_allow_empty_custom_author_without_restoring_suggestions() {
    let directory = tempdir().unwrap();
    let fixture = IdentityFixture::new();
    fixture.without_tools();
    let mut session = Session::with_settings(
        directory.path(),
        &["init"],
        None,
        None,
        TerminalSettings {
            identity: Some(fixture),
            ..Default::default()
        },
    );
    session.wait_for("Name");
    session.send(b"example\r");
    session.custom_author();
    session.send(b"\r");
    session.wait_for("Description (optional");
    let text = visible_text(&session.stderr);
    assert!(author_summary(&text).contains("Skipped"), "{text}");
    assert!(
        !text.contains("Warning:") && !text.contains("Error:"),
        "{text}"
    );
    finish_after_author(&mut session, directory.path());
    assert_eq!(layer_manifest(directory.path()), json!({"name": "example"}));
    assert_only_files(directory.path(), &["layer.yaml"]);
}

#[test]
fn cancelling_custom_author_input_reports_once_and_creates_nothing() {
    for key in [b"\x1b".as_slice(), b"\x03"] {
        let directory = tempdir().unwrap();
        let mut session = Session::new(directory.path(), &["init"], None);
        session.wait_for("Name");
        session.send(b"example\r");
        session.custom_author();
        session.send(b"unsubmitted author");
        session.send(key);
        assert!(!session.finish().success());
        let text = visible_text(&session.stderr);
        assert_eq!(text.matches("cancelled").count(), 1, "{text}");
        assert_eq!(
            text.to_lowercase().matches("no files were changed").count(),
            1,
            "{text}"
        );
        assert!(
            !text.contains("Error:")
                && !text.contains("Description (optional")
                && !text.contains("Layer initialised"),
            "{text}"
        );
        assert!(session.stdout.is_empty());
        assert_no_layer_manifests(directory.path());
        assert_only_files(directory.path(), &[]);
    }
}

#[test]
fn invalid_answers_can_be_corrected_without_creating_files_early() {
    for colour in [false, true] {
        for supply_author in [false, true] {
            let directory = tempdir().unwrap();
            let mut session = Session::with_settings(
                directory.path(),
                &["init"],
                None,
                None,
                TerminalSettings {
                    colour: Some(colour),
                    ..Default::default()
                },
            );
            session.wait_for("Name");
            session.send(b" \r");
            session.wait_for("Enter a non-blank name.");
            assert_style(&session.stderr, "✕", |style| {
                !colour || style.foreground == Some(31)
            });
            assert!(!visible_text(&session.stderr).contains('▲'));
            if colour {
                assert_style(&session.stderr, "Enter a non-blank name.", |style| {
                    style.foreground == Some(31)
                });
                let characters = styled_characters(&session.stderr);
                let error = characters.iter().rposition(|(c, _)| *c == '✕').unwrap();
                assert!(characters[error..].iter().any(|(c, style)| {
                    matches!(c, '│' | '└') && style.foreground == Some(31)
                }));
            }
            assert_no_layer_manifests(directory.path());
            session.send(b"\x7f@example/_config\r");
            session.custom_author();
            session.send(b" \r");
            session
                .wait_for("Enter a non-blank author, or clear the field and press Enter to skip.");
            assert_no_layer_manifests(directory.path());
            if supply_author {
                session.send("\x7f  Team 配置  \r".as_bytes());
            } else {
                session.send(b"\x7f\r");
            }
            session.wait_for("Description (optional");
            if !supply_author {
                assert!(visible_text(&session.stderr).contains("Skipped"));
            }
            session.send(b" \r");
            session.wait_for(
                "Enter a non-blank description, or clear the field and press Enter to skip.",
            );
            assert_no_layer_manifests(directory.path());
            if supply_author {
                session.send(b"\x7f\r");
            } else {
                session.send("\x7f  Description 配置  \r".as_bytes());
            }
            session.choose_format(directory.path(), LayerManifestFormat::Yaml);
            assert!(session.finish().success());
            let expected = if supply_author {
                json!({"name": "@example/_config", "author": {"name": "  Team 配置  "}})
            } else {
                json!({"name": "@example/_config", "description": "  Description 配置  "})
            };
            assert_eq!(layer_manifest(directory.path()), expected);
            assert_only_files(directory.path(), &["layer.yaml"]);
            let transcript = visible_text(&session.stderr);
            assert!(!transcript.contains("--name"));
            assert!(!transcript.contains("--author"));
            assert!(!transcript.contains("--description"));
            assert!(transcript.contains("Skipped"));
            session.assert_guided_success(directory.path(), LayerManifestFormat::Yaml);
            let raw = String::from_utf8_lossy(&session.stderr);
            let has_style = raw.split("\x1b[").skip(1).any(|part| {
                part.find('m')
                    .is_some_and(|end| part[..end].chars().all(|c| c.is_ascii_digit() || c == ';'))
            });
            assert_eq!(has_style, colour);
        }
    }
}

#[test]
fn unicode_schema_answers_reject_next_line_whitespace_and_accept_bom_without_normalizing() {
    let directory = tempdir().unwrap();
    let mut session = Session::new(directory.path(), &["init"], None);
    session.wait_for("Name");
    session.send("\u{85}\r".as_bytes());
    session.wait_for("Enter a non-blank name.");
    assert_no_layer_manifests(directory.path());
    session.send(b"\x7fexample\r");
    session.custom_author();
    session.send("\u{85}\r".as_bytes());
    session.wait_for("Enter a non-blank author, or clear the field and press Enter to skip.");
    assert_no_layer_manifests(directory.path());
    session.send("\x7f\u{feff}\r".as_bytes());
    session.wait_for("Description (optional");
    session.send("\u{85}visible 配置 🦀\u{2003}\r".as_bytes());
    session.choose_format(directory.path(), LayerManifestFormat::Jsonc);
    assert!(session.finish().success());
    assert_eq!(
        layer_manifest_in_format(directory.path(), LayerManifestFormat::Jsonc),
        json!({"name": "example", "author": {"name": "\u{feff}"}, "description": "\u{85}visible 配置 🦀\u{2003}"})
    );
    assert_only_files(directory.path(), &["layer.jsonc"]);
    session.assert_guided_success(directory.path(), LayerManifestFormat::Jsonc);
}

#[test]
fn every_guided_format_choice_uses_a_fixed_filename_and_independent_content() {
    for format in LayerManifestFormat::ALL {
        let directory = tempdir().unwrap();
        let mut session = Session::new(directory.path(), &["init"], None);
        session.wait_for("Name");
        assert_no_layer_manifests(directory.path());
        session.send(b"shared-agent-rules\r");
        session.custom_author();
        assert_no_layer_manifests(directory.path());
        session.send("  Équipe 🦀  \r".as_bytes());
        session.wait_for("Description (optional");
        assert_no_layer_manifests(directory.path());
        session.send(b"2026-10-16\r");
        session.wait_for("jsonc");
        let transcript = visible_text(&session.stderr);
        let choices = transcript.split_once("Layer manifest format").unwrap().1;
        assert!(!choices.contains("layer."), "{choices}");
        let raw = String::from_utf8_lossy(&session.stderr);
        let menu = raw
            .rsplit_once("Layer manifest format")
            .unwrap()
            .1
            .as_bytes();
        assert_style(menu, "yaml", |style| style.foreground == Some(36));
        for other in ["yml", "toml", "json", "jsonc"] {
            assert_style(menu, other, |style| style.foreground != Some(36));
        }
        let mut previous = 0;
        for choice in LayerManifestFormat::ALL {
            assert!(
                choices
                    .lines()
                    .any(|line| line.split_whitespace().last() == Some(choice.extension())),
                "{choices}"
            );
            let position = choices.find(choice.extension()).unwrap();
            assert!(position >= previous, "{choices}");
            previous = position;
        }
        session.choose_format(directory.path(), format);
        assert!(session.finish().success());
        assert_eq!(
            layer_manifest_in_format(directory.path(), format),
            json!({
                "name": "shared-agent-rules", "author": {"name": "  Équipe 🦀  "}, "description": "2026-10-16"
            })
        );
        assert_only_files(directory.path(), &[format.filename()]);
        session.assert_guided_success(directory.path(), format);
        let transcript = visible_text(&session.stderr);
        assert!(!author_summary(&transcript).contains("Skipped"));
        let summary = selector_summary(&transcript);
        assert!(summary.contains(format.extension()), "{summary}");
        assert!(!summary.contains("layer."), "{summary}");
    }
}

#[test]
fn format_only_flags_never_prompt_in_a_terminal() {
    for format in LayerManifestFormat::ALL {
        let directory = tempdir().unwrap();
        let mut session = Session::new(
            directory.path(),
            &["init", "--format", format.extension()],
            None,
        );
        assert!(session.finish().success());
        session.assert_compact_success(format, true);
        assert_eq!(
            layer_manifest_in_format(directory.path(), format),
            json!({
                "name": directory.path().file_name().unwrap().to_str().unwrap()
            })
        );
        assert_only_files(directory.path(), &[format.filename()]);
    }
}

#[test]
fn metadata_flags_never_start_a_guided_session_in_a_terminal() {
    for arguments in [
        vec!["init", "--author", "Team"],
        vec![
            "init",
            "--author",
            "Team",
            "--author-email",
            "team@example.com",
        ],
        vec![
            "init",
            "--author",
            "Team",
            "--author-url",
            "https://team.example",
        ],
        vec![
            "init",
            "--author",
            "Team <team@example.com> (https://team.example)",
            "--author-email",
            "team@example.com",
            "--author-url",
            "https://team.example",
        ],
        vec!["init", "--description", "Layer"],
        vec!["init", "--name", "example"],
        vec!["init", "--name", "example", "--author", "Team"],
        vec![
            "init",
            "--name",
            "example",
            "--author",
            "Team",
            "--description",
            "Layer",
        ],
    ] {
        let directory = tempdir().unwrap();
        let mut session = Session::new(directory.path(), &arguments, None);
        assert!(session.finish().success());
        session.assert_compact_success(LayerManifestFormat::Yaml, true);
        let expected_name = if arguments.contains(&"--name") {
            "example"
        } else {
            directory.path().file_name().unwrap().to_str().unwrap()
        };
        assert_eq!(layer_manifest(directory.path())["name"], expected_name);
        assert_eq!(
            layer_manifest(directory.path()).get("author").is_some(),
            arguments.contains(&"--author")
        );
        assert_eq!(
            layer_manifest(directory.path())
                .get("description")
                .is_some(),
            arguments.contains(&"--description")
        );
    }
}

#[test]
fn author_component_and_conflict_errors_are_compact_clear_and_truthful_in_terminals() {
    for cols in [40, 80, 100] {
        for colour in [false, true] {
            for (case, (arguments, facts)) in [
                (
                    vec!["init", "--author", "Alex <bad>"],
                    vec!["Invalid value for '--author'.", "/author/email", "email"],
                ),
                (
                    vec!["init", "--author", "Alex", "--author-url", "relative/path"],
                    vec!["Invalid value for '--author-url'.", "/author/url", "uri"],
                ),
                (
                    vec![
                        "init",
                        "--author",
                        "Alex <a@example.com>",
                        "--author-email",
                        "b@example.com",
                    ],
                    vec![
                        "Conflicting values in '--author' and '--author-email'.",
                        "author.email",
                        "same contact",
                    ],
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let directory = tempdir().unwrap();
                let mut session = Session::with_settings(
                    directory.path(),
                    &arguments,
                    None,
                    None,
                    TerminalSettings {
                        cols,
                        colour: Some(colour),
                        ..Default::default()
                    },
                );
                assert!(!session.finish().success());
                assert!(session.stdout.is_empty());
                let text = visible_text(&session.stderr).replace('\r', "");
                for fact in facts {
                    assert!(text.contains(fact), "{text}");
                }
                assert_eq!(text.matches("No files were changed.").count(), 1);
                assert!(
                    !text.contains("Finding author suggestions")
                        && !text.contains("Author (optional)")
                );
                diagnostic_body_support::assert_compact(&text);
                if colour {
                    assert_style(&session.stderr, "Error:", |style| {
                        style.foreground == Some(31)
                    });
                } else {
                    assert_no_sgr(&session.stderr);
                }
                assert_no_layer_manifests(directory.path());
                session.evidence(&format!("author-contact-diagnostic-{case}-{cols}-{colour}"));
            }
        }
    }
}

#[test]
fn invalid_flags_error_instead_of_asking_for_replacements() {
    for arguments in [
        vec!["init", "--author", " "],
        vec!["init", "--author-email", "a@example.com"],
        vec!["init", "--author-url", "https://example.com"],
        vec!["init", "--author", "Team", "--author-email", "invalid"],
        vec!["init", "--author", "Team", "--author-url", "relative/path"],
        vec!["init", "--name", ""],
        vec!["init", "--name", "Shared-config"],
        vec!["init", "--name", "two words"],
        vec!["init", "--name", "example", "--author", " "],
        vec!["init", "--format", "invalid"],
        vec!["init", "--format"],
    ] {
        let directory = tempdir().unwrap();
        let mut session = Session::new(directory.path(), &arguments, None);
        let status = session.finish();
        assert_eq!(
            status.exit_code(),
            if arguments.contains(&"--format")
                || (!arguments.contains(&"--author")
                    && (arguments.contains(&"--author-email")
                        || arguments.contains(&"--author-url")))
            {
                2
            } else {
                1
            }
        );
        session.assert_no_prompts();
        assert!(session.stdout.is_empty());
        assert_style(&session.stderr, "✕ Error:", |style| {
            style.foreground == Some(31)
        });
        assert_no_layer_manifests(directory.path());
        assert_only_files(directory.path(), &[]);
    }
}

#[test]
fn explicit_override_and_ci_use_defaults_without_prompts_in_terminals() {
    for (arguments, ci) in [
        (vec!["--non-interactive", "init"], None),
        (vec!["init", "--non-interactive"], None),
        (vec!["init"], Some("true")),
        (vec!["init"], Some("1")),
        (vec!["--non-interactive", "init", "--format", "toml"], None),
        (vec!["init", "--format", "jsonc", "--non-interactive"], None),
        (vec!["init", "--format", "json"], Some("true")),
    ] {
        let directory = tempdir().unwrap();
        let mut session = Session::new(directory.path(), &arguments, ci);
        assert!(session.finish().success());
        session.assert_no_prompts();
        assert!(session.stderr.is_empty());
        let format = arguments
            .iter()
            .position(|argument| *argument == "--format")
            .map(|index| {
                LayerManifestFormat::ALL
                    .into_iter()
                    .find(|format| format.extension() == arguments[index + 1])
                    .unwrap()
            })
            .unwrap_or_default();
        assert_eq!(
            layer_manifest_in_format(directory.path(), format),
            json!({"name": directory.path().file_name().unwrap().to_str().unwrap()})
        );
        assert_only_files(directory.path(), &[format.filename()]);
        session.assert_compact_success(format, ci.is_none());
    }
}

#[test]
fn escape_and_ctrl_c_cancel_before_or_after_metadata_and_at_format() {
    for key in [b"\x1b".as_slice(), b"\x03"] {
        for answered in 0..=3 {
            let directory = tempdir().unwrap();
            let mut session = Session::new(directory.path(), &["init"], None);
            session.wait_for("Name");
            if answered >= 1 {
                session.send(b"example\r");
                session.author_frame();
            }
            if answered >= 2 {
                session.custom_author();
                session.send(b"Team\r");
                session.wait_for("Description (optional");
            }
            if answered == 3 {
                session.send(b"Description\r");
                session.wait_for("Layer manifest format");
                session.wait_for("jsonc");
            }
            assert_no_layer_manifests(directory.path());
            session.send(key);
            assert!(!session.finish().success());
            let text = visible_text(&session.stderr);
            assert!(
                text.contains("Layer initialisation cancelled. No files were changed."),
                "{text}"
            );
            assert_eq!(text.matches("cancelled").count(), 1, "{text}");
            assert_eq!(
                text.to_lowercase().matches("no files were changed").count(),
                1,
                "{text}"
            );
            assert!(!text.contains("Error:"), "{text}");
            assert!(!text.contains("Layer initialised"), "{text}");
            assert_style(&session.stderr, "■", |style| style.foreground == Some(31));
            assert!(session.stdout.is_empty());
            assert_no_layer_manifests(directory.path());
            assert_only_files(directory.path(), &[]);
        }
    }
}

#[test]
fn every_occupied_layer_manifest_path_is_reported_before_any_questions() {
    use std::os::unix::fs::symlink;

    for (format, kind) in LayerManifestFormat::ALL
        .into_iter()
        .flat_map(|format| ["file", "directory", "symlink", "dangling"].map(|kind| (format, kind)))
    {
        let directory = tempdir().unwrap();
        let path = directory.path().join(format.filename());
        let target = directory.path().join("target");
        if kind == "file" {
            fs::write(&path, "not valid layer manifest content").unwrap();
        } else if kind == "directory" {
            fs::create_dir(&path).unwrap();
            fs::write(path.join("keep"), "keep").unwrap();
        } else {
            if kind == "symlink" {
                fs::write(&target, "keep").unwrap();
            }
            symlink(&target, &path).unwrap();
        }
        let mut session = Session::new(directory.path(), &["init"], None);
        assert!(!session.finish().success());
        session.assert_no_prompts();
        assert!(session.stdout.is_empty());
        assert_occupied_feedback(&session.stderr);
        assert!(String::from_utf8_lossy(&session.stderr).contains(format.filename()));
        assert!(visible_text(&session.stderr).contains(&format!(
            "Error: This directory already has a layer manifest ({}).",
            format.filename()
        )));
        assert!(!visible_text(&session.stderr).contains(&directory.path().display().to_string()));
        assert!(!visible_text(&session.stderr).contains("Warning:"));
        if kind == "file" {
            assert_eq!(
                fs::read_to_string(&path).unwrap(),
                "not valid layer manifest content"
            );
        } else if kind == "directory" {
            assert_eq!(fs::read_to_string(path.join("keep")).unwrap(), "keep");
        } else {
            assert_eq!(fs::read_link(&path).unwrap(), target);
            if kind == "symlink" {
                assert_eq!(fs::read_to_string(&target).unwrap(), "keep");
            } else {
                assert!(!target.exists());
            }
        }
        let expected = if kind == "symlink" {
            vec![format.filename(), "target"]
        } else {
            vec![format.filename()]
        };
        assert_only_files(directory.path(), &expected);
    }
}

#[test]
fn initial_duplicates_warn_once_before_refusal_without_questions() {
    let directory = tempdir().unwrap();
    for format in LayerManifestFormat::ALL {
        fs::write(
            directory.path().join(format.filename()),
            "not valid content",
        )
        .unwrap();
    }
    let mut session = Session::new(directory.path(), &["init"], None);
    assert!(!session.finish().success());
    session.assert_no_prompts();
    assert!(session.stdout.is_empty());
    let stderr = visible_text(&session.stderr);
    assert_eq!(stderr.matches("Warning:").count(), 1, "{stderr}");
    assert!(stderr.find("Warning:").unwrap() < stderr.find("Error:").unwrap());
    assert!(stderr.contains("layer.yaml takes priority"), "{stderr}");
    for format in LayerManifestFormat::ALL {
        assert!(stderr.contains(format.filename()), "{stderr}");
        assert_eq!(
            fs::read_to_string(directory.path().join(format.filename())).unwrap(),
            "not valid content"
        );
    }
    assert_only_files(
        directory.path(),
        &LayerManifestFormat::ALL.map(|format| format.filename()),
    );
}

#[test]
fn repository_location_errors_happen_before_questions() {
    let directory = tempdir().unwrap();
    fs::create_dir(directory.path().join(".git")).unwrap();
    let nested = directory.path().join("nested");
    fs::create_dir(&nested).unwrap();
    let mut session = Session::new(&nested, &["init"], None);
    assert!(!session.finish().success());
    session.assert_no_prompts();
    assert!(String::from_utf8_lossy(&session.stderr).contains("repository root"));
    assert_no_layer_manifests(&nested);
}

#[test]
fn the_exact_default_target_created_during_questions_is_not_overwritten() {
    let directory = tempdir().unwrap();
    let mut session = Session::new(directory.path(), &["init"], None);
    session.wait_for("Name");
    fs::write(directory.path().join("layer.yaml"), "another process").unwrap();
    session.send(b"example\r");
    session.skip_author();
    session.wait_for("Description (optional");
    session.send(b"\r");
    session.wait_for("Layer manifest format");
    session.wait_for("jsonc");
    session.send(b"\r");
    assert!(!session.finish().success());
    assert!(session.stdout.is_empty());
    assert_occupied_feedback(&session.stderr);
    assert_eq!(
        fs::read_to_string(directory.path().join("layer.yaml")).unwrap(),
        "another process"
    );
    assert!(visible_text(&session.stderr).contains("already has a layer manifest"));
    assert_only_files(directory.path(), &["layer.yaml"]);
}

#[test]
fn alternate_formats_appearing_during_questions_allow_creation_in_both_priority_directions() {
    for (appeared, chosen, governing) in [
        (
            LayerManifestFormat::Json,
            LayerManifestFormat::Yaml,
            LayerManifestFormat::Yaml,
        ),
        (
            LayerManifestFormat::Yaml,
            LayerManifestFormat::Jsonc,
            LayerManifestFormat::Yaml,
        ),
    ] {
        let directory = tempdir().unwrap();
        let mut session = Session::new(directory.path(), &["init"], None);
        session.wait_for("Name");
        assert_no_layer_manifests(directory.path());
        fs::write(
            directory.path().join(appeared.filename()),
            "another process",
        )
        .unwrap();
        session.send(b"example\r");
        session.skip_author();
        session.wait_for("Description (optional");
        session.send(b"\r");
        session.wait_for("Layer manifest format");
        session.wait_for("jsonc");
        // The output is chosen only after the competing path has appeared.
        for _ in 0..LayerManifestFormat::ALL
            .iter()
            .position(|format| *format == chosen)
            .unwrap()
        {
            session.send(b"\x1b[B");
        }
        assert!(fs::symlink_metadata(directory.path().join(chosen.filename())).is_err());
        session.send(b"\r");
        assert!(session.finish().success());
        assert_eq!(
            layer_manifest_in_format(directory.path(), chosen),
            json!({"name": "example"})
        );
        assert_eq!(
            fs::read_to_string(directory.path().join(appeared.filename())).unwrap(),
            "another process"
        );
        let stderr = visible_text(&session.stderr);
        assert_eq!(stderr.matches("Warning:").count(), 1, "{stderr}");
        assert!(
            stderr.contains(&format!("{} takes priority", governing.filename())),
            "{stderr}"
        );
        assert!(stderr.contains(appeared.filename()));
        assert!(stderr.contains(chosen.filename()));
        session.assert_guided_success(directory.path(), chosen);
        assert_only_files(directory.path(), &[appeared.filename(), chosen.filename()]);
    }
}

#[test]
fn redirecting_any_single_stream_disables_guided_input() {
    for (stream, format) in ["stdin", "stdout", "stderr"]
        .into_iter()
        .flat_map(|stream| {
            [LayerManifestFormat::Yaml, LayerManifestFormat::Jsonc].map(|format| (stream, format))
        })
    {
        let directory = tempdir().unwrap();
        let capture_directory = tempdir().unwrap();
        let capture = capture_directory.path().join("output");
        let arguments = if format == LayerManifestFormat::Yaml {
            vec!["init"]
        } else {
            vec!["init", "--format", format.extension()]
        };
        let mut session =
            Session::spawn(directory.path(), &arguments, None, Some((stream, &capture)));
        assert!(session.finish().success());
        session.assert_no_prompts();
        session.assert_plain();
        assert!(session.stderr.is_empty());
        let result = if stream == "stdout" {
            fs::read(&capture).unwrap()
        } else {
            session.stdout.clone()
        };
        assert_eq!(
            String::from_utf8_lossy(&result).replace("\r\n", "\n"),
            format!(
                "Layer initialised, layer manifest created at: {}\n",
                format.filename()
            )
        );
        if stream == "stderr" {
            assert!(fs::read(&capture).unwrap().is_empty());
        }
        assert_eq!(
            layer_manifest_in_format(directory.path(), format),
            json!({"name": directory.path().file_name().unwrap().to_str().unwrap()})
        );
        assert_only_files(directory.path(), &[format.filename()]);
    }
}

#[test]
fn absolute_stty_preamble_preserves_queued_keys_with_fixture_only_path() {
    for cancel in [false, true] {
        let directory = tempdir().unwrap();
        let mut session = Session::new(directory.path(), &["init"], None);
        assert!(!session.identity.path().join("bin/stty").exists());
        assert!(Path::new("/bin/stty").is_file());
        session.wait_for("Name");
        // Queue editing keys together, rather than timing each byte to a read.
        session.send(b"temp\x7f\x7f\x7f\x7fexample\r");
        session.custom_author();
        if cancel {
            session.send(b"queued\x7f\x03");
            assert!(!session.finish().success());
            let text = visible_text(&session.stderr);
            assert_eq!(text.matches("cancelled").count(), 1, "{text}");
            assert_eq!(
                text.to_lowercase().matches("no files were changed").count(),
                1,
                "{text}"
            );
            assert!(!text.contains("Error:") && !text.contains("Description (optional"));
            assert!(session.stdout.is_empty());
            assert_no_layer_manifests(directory.path());
            assert_only_files(directory.path(), &[]);
        } else {
            session.send(b"temp\x7f\x7f\x7f\x7fChosen author\r");
            finish_after_author(&mut session, directory.path());
            assert_eq!(
                layer_manifest(directory.path()),
                json!({"name": "example", "author": {"name": "Chosen author"}})
            );
            assert_only_files(directory.path(), &["layer.yaml"]);
        }
    }
}

#[test]
fn losing_terminal_input_reports_failure_without_creating_a_layer_manifest() {
    for (stop_at, cols, colour) in ["name", "author-selector", "author-text", "format"]
        .into_iter()
        .flat_map(|stop_at| {
            [40, 80, 100, 120]
                .into_iter()
                .flat_map(move |cols| [false, true].map(move |colour| (stop_at, cols, colour)))
        })
    {
        let directory = tempdir().unwrap();
        let terminal_session = TERMINAL_SESSION
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let input = native_pty_system()
            .openpty(PtySize {
                rows: 24,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        assert_eq!(
            input_mode(input.master.as_ref()),
            Some(InputMode::Canonical),
            "Dedicated input PTY must have a canonical baseline before child spawn"
        );
        let input_path = input.master.tty_name().unwrap();
        let mut input_writer = close_only_pty_writer(input.master.as_ref());
        let mut session = Session::spawn_with_lock(
            directory.path(),
            &["init"],
            None,
            Some(("stdin-eof", &input_path)),
            terminal_session,
            TerminalSettings {
                cols,
                colour: Some(colour),
                ..TerminalSettings::default()
            },
        );
        let mut input_trace = Vec::new();
        input_trace.push(format!(
            "stdin PTY={input_path:?}, master fd={:?}; prompt PTY={:?}, master fd={:?}",
            input.master.as_raw_fd(),
            session.prompt_terminal.as_ref().unwrap().tty_name(),
            session.prompt_terminal.as_ref().unwrap().as_raw_fd()
        ));
        session.wait_for_frame_since(0, "◆", "Name", "");
        input_trace.push(format!(
            "Name observed: stdin={:?}; prompt={:?}",
            input.master.get_termios().map(|mode| mode.local_flags),
            session
                .prompt_terminal
                .as_ref()
                .unwrap()
                .get_termios()
                .map(|mode| mode.local_flags)
        ));
        if stop_at == "format" {
            session.prepare_selector_on_input(input.master.as_ref(), &mut input_writer);
        } else if stop_at != "name" {
            session.answer_text_on_input(
                input.master.as_ref(),
                &mut input_writer,
                "Name",
                "example",
                "Author (optional)",
            );
            if stop_at == "author-text" {
                session.custom_author_on_input(input.master.as_ref(), &mut input_writer);
            }
        }
        assert_no_layer_manifests(directory.path());
        // Frames are flushed before console selects its input. With no answer
        // bytes left queued, this PTY's canonical-to-noncanonical transition
        // proves stdin has been selected, not that a read syscall is blocked.
        session.wait_for_noncanonical_input(input.master.as_ref());
        input_trace.push(format!(
            "Before hangup: stdin={:?}; prompt={:?}",
            input.master.get_termios().map(|mode| mode.local_flags),
            session
                .prompt_terminal
                .as_ref()
                .unwrap()
                .get_termios()
                .map(|mode| mode.local_flags)
        ));
        // Closing every master handle disconnects stdin while stderr remains usable.
        // This after-selection loss does not test /dev/tty fallback before input
        // selection. The close-only writer sends neither Enter nor Ctrl-D.
        drop(input_writer);
        drop(input);
        let status = session.finish();
        if let Some(evidence) = std::env::var_os("HYDRAGEN_OPERATION_EVIDENCE") {
            fs::create_dir_all(&evidence).unwrap();
            fs::write(
                Path::new(&evidence).join(format!(
                    "input-loss-{stop_at}-colour-{colour}-{cols}.trace.txt"
                )),
                input_trace.join("\n"),
            )
            .unwrap();
        }
        if status.success() {
            let files = LayerManifestFormat::ALL
                .into_iter()
                .filter_map(|format| {
                    let path = directory.path().join(format.filename());
                    fs::read(&path).ok().map(|bytes| (format.filename(), bytes))
                })
                .collect::<Vec<_>>();
            session.evidence(&format!(
                "input-loss-UNEXPECTED-SUCCESS-{stop_at}-colour-{colour}-{cols}"
            ));
            if let Some(evidence) = std::env::var_os("HYDRAGEN_OPERATION_EVIDENCE") {
                for (filename, bytes) in &files {
                    fs::write(
                        Path::new(&evidence).join(format!(
                            "unexpected-{stop_at}-colour-{colour}-{cols}.{filename}"
                        )),
                        bytes,
                    )
                    .unwrap();
                }
            }
            panic!(
                "Unexpected input-loss success: stop_at={stop_at}, cols={cols}, colour={colour}; files={files:?}; trace={input_trace:#?}; stderr={}",
                visible_text(&session.stderr)
            );
        }
        assert!(
            String::from_utf8_lossy(&session.stderr)
                .contains("Could not collect initialisation input")
        );
        let text = visible_text(&session.stderr);
        assert_eq!(text.matches("Error:").count(), 1, "{text}");
        assert!(!text.contains("cancelled"), "{text}");
        assert!(!text.contains("Layer initialised"), "{text}");
        if colour {
            assert_style(&session.stderr, "✕ Error:", |style| {
                style.foreground == Some(31)
            });
        } else {
            assert_no_sgr(&session.stderr);
        }
        let error = text.find("Error: ").unwrap();
        diagnostic_body_support::assert_compact(&text[error..].replace('\r', ""));
        assert_eq!(text.matches("No files were changed.").count(), 1, "{text}");
        assert!(session.stdout.is_empty());
        assert_no_layer_manifests(directory.path());
        assert_only_files(directory.path(), &[]);
        session.evidence(&format!(
            "phase3-guided-input-loss-{stop_at}-{}-{cols}",
            if colour { "styled" } else { "plain" }
        ));
    }
}

#[test]
fn shared_input_baseline_is_nonvacuous_before_console_enters_raw_mode() {
    let directory = tempdir().unwrap();
    let mut session = Session::with_settings(
        directory.path(),
        &["init"],
        None,
        None,
        TerminalSettings {
            baseline_probe: true,
            ..Default::default()
        },
    );
    // The shell pauses before exec: no console call can have established this
    // state. Its explicit line acknowledgement releases the real CLI afterward.
    session.wait_for("PTY protected baseline established");
    assert_eq!(
        shared_input_mode(session.prompt_terminal.as_ref().unwrap().as_ref()).unwrap(),
        SharedInputMode::Protected
    );
    let checkpoint = session.stderr.len();
    session.send(b"\n");
    session.wait_for_frame_since(checkpoint, "◆", "Name", "");
    session.wait_for_shared_input();
    assert_eq!(
        shared_input_mode(session.prompt_terminal.as_ref().unwrap().as_ref()).unwrap(),
        SharedInputMode::ConsoleRaw
    );
    session.send_key_when_reading(b"\x03");
    assert!(!session.finish().success());
    assert!(
        visible_text(&session.stderr)
            .contains("Layer initialisation cancelled. No files were changed.")
    );
    assert!(session.stdout.is_empty());
    assert_no_layer_manifests(directory.path());
}

#[test]
fn guided_rejection_retry_completion_and_cancellation_keep_their_interaction_at_review_widths() {
    for cols in [40, 80, 100, 120] {
        for colour in [false, true] {
            for cancelled in [false, true] {
                let directory = tempdir().unwrap();
                let mut session = Session::with_settings(
                    directory.path(),
                    &["init"],
                    None,
                    None,
                    TerminalSettings {
                        cols,
                        colour: Some(colour),
                        ..Default::default()
                    },
                );
                session.wait_for_frame_since(0, "◆", "Name", "");
                session.edit_text("Name", "Bad");
                let checkpoint = session.send_key_when_reading(b"\r");
                session.wait_for_frame_since(checkpoint, "✕", "Name", UPPERCASE_NAME_GUIDANCE);
                assert_no_layer_manifests(directory.path());
                assert!(!visible_text(&session.stderr).contains("--name"));
                session.edit_text("Name", "\x7f\x7f\x7fexample");
                let checkpoint = session.send_key_when_reading(b"\r");
                session.wait_for_frame_since(checkpoint, "◆", "Author (optional)", "");
                session.custom_author();
                session.edit_text("Author (optional)", " ");
                let checkpoint = session.send_key_when_reading(b"\r");
                session.wait_for_frame_since(
                    checkpoint,
                    "✕",
                    "Author (optional)",
                    "Enter a non-blank author, or clear the field and press Enter to skip.",
                );
                assert_no_layer_manifests(directory.path());
                session.edit_text("Author (optional)", "\x7f");
                let checkpoint = session.send_key_when_reading(b"\r");
                session.wait_for_frame_since(checkpoint, "◆", "Description (optional)", "");
                assert!(visible_text(&session.stderr[checkpoint..]).contains("Skipped"));
                session.edit_text("Description (optional)", " ");
                let checkpoint = session.send_key_when_reading(b"\r");
                session.wait_for_frame_since(
                    checkpoint,
                    "✕",
                    "Description (optional)",
                    "Enter a non-blank description, or clear the field and press Enter to skip.",
                );
                assert_no_layer_manifests(directory.path());
                if cancelled {
                    session.send_key_when_reading(b"\x1b");
                    assert!(!session.finish().success());
                    let text = visible_text(&session.stderr);
                    assert_eq!(text.matches("cancelled").count(), 1, "{text}");
                    assert_eq!(
                        text.to_lowercase().matches("no files were changed").count(),
                        1,
                        "{text}"
                    );
                    assert!(!text.contains("Error:"));
                    assert!(!text.contains("Layer initialised"));
                    assert_only_files(directory.path(), &[]);
                } else {
                    session.edit_text("Description (optional)", "\x7f  配置 \\literal  ");
                    let checkpoint = session.send_key_when_reading(b"\r");
                    session.wait_for_frame_since(checkpoint, "◆", "Layer manifest format", "");
                    assert_no_layer_manifests(directory.path());
                    session.send_key_when_reading(b"\r");
                    assert!(session.finish().success());
                    session.assert_guided_success(directory.path(), LayerManifestFormat::Yaml);
                    assert_eq!(
                        layer_manifest(directory.path()),
                        json!({"name":"example", "description":"  配置 \\literal  "})
                    );
                    assert_only_files(directory.path(), &["layer.yaml"]);
                }
                assert!(session.stdout.is_empty());
                if !colour {
                    assert_no_sgr(&session.stderr);
                }
                session.evidence(&format!(
                    "phase3-guided-retry-{}-{}-{cols}",
                    if cancelled { "cancelled" } else { "completed" },
                    if colour { "styled" } else { "plain" }
                ));
            }
        }
    }
}

#[test]
fn library_writer_drop_injects_submit_and_is_not_a_terminal_hangup() {
    let directory = tempdir().unwrap();
    let terminal_session = TERMINAL_SESSION
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let input = native_pty_system()
        .openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })
        .unwrap();
    let input_path = input.master.tty_name().unwrap();
    let mut writer = input.master.take_writer().unwrap();
    let mut session = Session::spawn_with_lock(
        directory.path(),
        &["init"],
        None,
        Some(("stdin-eof", &input_path)),
        terminal_session,
        TerminalSettings {
            cols: 80,
            colour: Some(false),
            ..Default::default()
        },
    );
    session.prepare_selector_on_input(input.master.as_ref(), &mut writer);
    assert_no_layer_manifests(directory.path());
    // Deliberately leave BOTH original master and slave open: this is not HUP.
    drop(writer);
    assert!(
        session.finish().success(),
        "{}",
        visible_text(&session.stderr)
    );
    let document = layer_manifest(directory.path());
    assert_eq!(
        document,
        json!({"name":"example", "author":{"name":"Team"}, "description":"Description"})
    );
    session.evidence("portable-writer-drop-submit-without-hangup");
    if let Some(evidence) = std::env::var_os("HYDRAGEN_OPERATION_EVIDENCE") {
        fs::write(
            Path::new(&evidence).join("portable-writer-drop-created-metadata.json"),
            serde_json::to_vec_pretty(&document).unwrap(),
        )
        .unwrap();
    }
    eprintln!(
        "PROVEN: portable writer drop alone submitted YAML and created {document}; original input master still open: {:?}",
        input.master.get_termios().map(|mode| mode.local_flags)
    );
    // Release the extra PTY before Session releases the allocation mutex.
    drop(input);
}
