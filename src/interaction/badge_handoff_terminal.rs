//! Parent-driven native PTYs. This driver and its environment protocol exist only
//! in unit-test builds; no production fixture selector or clipboard helper exists.
use super::tests::{CopyScript, ScriptedCopyBackend, fixture, observation};
use super::*;
use crate::interaction::foreground_wait::{self, Fault};
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::{
    cell::RefCell,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Mutex, mpsc},
    thread,
    time::Instant,
};

const LIMIT: Duration = Duration::from_secs(8);
const CAPTURE: usize = 512 * 1024;
static TERMINAL: Mutex<()> = Mutex::new(());

fn flags() -> String {
    // SAFETY: valid output storage for the process's borrowed stdin descriptor.
    let mut mode: libc::termios = unsafe { std::mem::zeroed() };
    assert_eq!(unsafe { libc::tcgetattr(0, &mut mode) }, 0);
    format!(
        "{:?}",
        (
            mode.c_iflag,
            mode.c_oflag,
            mode.c_cflag,
            mode.c_lflag,
            mode.c_cc
        )
    )
}

fn prepare_terminal() {
    // Match the established author-driver baseline without spawning stty or a
    // shell. Keys are sent only after this baseline and the UI are ready.
    let mut mode: libc::termios = unsafe { std::mem::zeroed() };
    assert_eq!(unsafe { libc::tcgetattr(0, &mut mode) }, 0);
    mode.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG);
    mode.c_cc[libc::VMIN] = 1;
    mode.c_cc[libc::VTIME] = 0;
    assert_eq!(unsafe { libc::tcsetattr(0, libc::TCSANOW, &mode) }, 0);
}

#[test]
#[ignore = "child-only parent-driven native badge handoff terminal driver"]
fn terminal_driver() {
    let root = PathBuf::from(std::env::var_os("HYDRAGEN_HANDOFF_TEST_ROOT").expect("test root"));
    let scenario = std::env::var("HYDRAGEN_HANDOFF_TEST_CASE").expect("test case");
    prepare_terminal();
    let before = flags();
    let installed = fixture(&root, false);
    let original_ledger = installed.ledger.clone();
    let snippet = installed
        .manual_handoff_view()
        .unwrap()
        .snippet()
        .to_owned();
    fs::write(root.join("snippet"), &snippet).unwrap();
    let layer = fs::read(root.join("layer.yaml")).unwrap();
    let caller_path = root.join(hydragen::badges::workflow::CALLER_PATH);
    let caller = fs::read(&caller_path).unwrap();
    let mut presentation = crate::presentation::Presentation::detect();
    if scenario == "fault-indicator" {
        presentation.basic = true;
    }
    presentation.configure();
    let invocation = crate::presentation::InvocationOutput::detect();
    let mut session = GuidedSession::install_with(presentation, &invocation);
    let marker_root = root.clone();
    let mut control_counts = [0; 3];
    TEST_CONTROL.with(|slot| {
        *slot.borrow_mut() = Some(Box::new(move |action| {
            let (index, name) = match action {
                TerminalAction::CopyChoice => (0, "copy"),
                TerminalAction::EditInput => (1, "edit"),
                TerminalAction::RetryChoice => (2, "retry"),
                _ => return,
            };
            control_counts[index] += 1;
            fs::write(
                marker_root.join(format!("control-{name}-{}", control_counts[index])),
                b"1",
            )
            .unwrap();
        }))
    });
    let script = Rc::new(RefCell::new(CopyScript::default()));
    {
        let mut value = script.borrow_mut();
        if scenario == "retry" {
            value.begin_error = Some(CopyFailure::HelperUnavailable);
        } else {
            value.polls.push_back(observation(
                CopyState::AttemptedUnverified,
                CleanupState::NotRequested,
            ));
        }
        if scenario == "continue" {
            value.polls.push_back(observation(
                CopyState::LeaseExpired,
                if presentation.decorated {
                    CleanupState::Acknowledged
                } else {
                    CleanupState::Uncertain
                },
            ));
        }
        if scenario == "wait-enter"
            || scenario.contains("startup")
            || scenario.starts_with("fault-wait")
            || matches!(
                scenario.as_str(),
                "fault-entry" | "fault-indicator" | "fault-cancel-restore"
            )
        {
            value.hold_until = Some(root.join("release-copy"));
        }
        if scenario == "wait-enter" {
            value.uncertain_stop = true;
        }
    }
    if scenario == "wait-enter" {
        let marker = root.join("ordinary-enter-consumed");
        TEST_EVENT.with(|slot| {
            *slot.borrow_mut() = Some(Box::new(move |event| {
                if matches!(event, Event::Key(key) if key.code == KeyCode::Enter) {
                    fs::write(&marker, b"1").unwrap();
                }
            }))
        });
    }
    match scenario.as_str() {
        "fault-disclosure" => TEST_OUTPUT.with(|slot| {
            *slot.borrow_mut() = Some((
                TerminalAction::Disclosure,
                io::Error::new(io::ErrorKind::BrokenPipe, "fixture disclosure output"),
            ))
        }),
        "fault-cancel-feedback" => TEST_OUTPUT.with(|slot| {
            *slot.borrow_mut() = Some((
                TerminalAction::Feedback,
                io::Error::new(io::ErrorKind::BrokenPipe, "fixture cancellation output"),
            ))
        }),
        "fault-wait-restore" | "fault-wait-clear" => {
            TEST_POLL.with(|slot| {
                *slot.borrow_mut() = Some(Box::new(|_| {
                    Err(io::Error::new(
                        io::ErrorKind::Interrupted,
                        "fixture primary poll interruption",
                    ))
                }))
            });
            foreground_wait::inject(
                if scenario.ends_with("restore") {
                    Fault::Restore
                } else {
                    Fault::Clear
                },
                io::Error::other("fixture secondary cleanup"),
            );
        }
        "fault-entry" => {
            foreground_wait::inject(
                Fault::Enable,
                io::Error::new(io::ErrorKind::Interrupted, "fixture primary raw entry"),
            );
            foreground_wait::inject(
                Fault::Restore,
                io::Error::other("fixture secondary restoration"),
            );
        }
        "fault-indicator" => {
            foreground_wait::inject(
                Fault::Write,
                io::Error::new(io::ErrorKind::BrokenPipe, "fixture primary indicator write"),
            );
            foreground_wait::inject(
                Fault::Clear,
                io::Error::other("fixture secondary indicator clear"),
            );
        }
        "fault-cancel-restore" => foreground_wait::inject(
            Fault::Restore,
            io::Error::other("fixture restoration after cancellation"),
        ),
        _ => (),
    }
    let mut checks = 0;
    let result = run_with(
        installed,
        &mut session,
        ScriptedCopyBackend(script.clone()),
        |request| {
            checks += 1;
            fs::write(root.join("checks"), checks.to_string()).unwrap();
            if scenario == "fault-warning" {
                TEST_OUTPUT.with(|slot| {
                    *slot.borrow_mut() = Some((
                        TerminalAction::Feedback,
                        io::Error::new(io::ErrorKind::BrokenPipe, "fixture warning output"),
                    ))
                });
            }
            let prior = fs::read(root.join("README.md")).unwrap();
            let result = install::verify_manual(request);
            assert_eq!(
                fs::read(root.join("README.md")).unwrap(),
                prior,
                "verification wrote manual content"
            );
            result
        },
    );
    assert_eq!(
        flags(),
        before,
        "handoff did not restore exact terminal settings"
    );
    assert_eq!(fs::read(root.join("layer.yaml")).unwrap(), layer);
    assert_eq!(fs::read(caller_path).unwrap(), caller);
    let (state, outcome, cause, delivered, reported, clear, restore, feedback) = match &result {
        Ok(completion) => (
            completion.state(),
            format!("{:?}", completion.disposition()),
            String::new(),
            "NotAttempted".into(),
            false,
            false,
            false,
            false,
        ),
        Err(failure) => {
            if matches!(
                scenario.as_str(),
                "fault-wait-restore" | "fault-wait-clear" | "fault-entry" | "fault-indicator"
            ) {
                let HandoffCause::Terminal(issue) = failure.cause() else {
                    panic!("lost constructor/wait primary: {failure:?}")
                };
                assert!(issue.source.to_string().contains("fixture primary"));
                assert!(!failure.is_reported_cancellation());
            }
            (
                failure.state(),
                "Failed".into(),
                format!("{:?}", failure.cause()),
                format!("{:?}", failure.cancellation_delivery()),
                failure.is_reported_cancellation(),
                failure.cleanup().indicator_clear.is_some(),
                failure.cleanup().terminal_restore.is_some(),
                failure.cleanup().cancellation_feedback.is_some(),
            )
        }
    };
    assert_eq!(state.installed().ledger, original_ledger);
    let script = script.borrow();
    assert!(script.closed, "every exit must explicitly close");
    assert!(!script.stops.is_empty(), "every exit must explicitly stop");
    assert!(script.payloads.iter().all(|value| *value == snippet));
    if script.begins > 0 && script.begin_error.is_none() {
        assert!(
            state.final_copy().is_some(),
            "close(None) erased final copy evidence"
        );
    }
    fs::write(
        root.join("result"),
        serde_json::to_vec(&serde_json::json!({
            "outcome": outcome, "cause": cause, "delivery": delivered, "reported": reported,
            "clear": clear, "restore": restore, "feedback": feedback,
            "begins": script.begins, "checks": checks, "closed": script.closed,
            "latest": format!("{:?}", state.latest_verification()),
            "copy": format!("{:?}", state.final_copy()),
            "restored": true
        }))
        .unwrap(),
    )
    .unwrap();
}

struct Driver {
    root: tempfile::TempDir,
    child: Box<dyn Child + Send + Sync>,
    master: Option<Box<dyn MasterPty + Send>>,
    writer: Option<Box<dyn Write + Send>>,
    events: mpsc::Receiver<Vec<u8>>,
    reader: Option<thread::JoinHandle<()>>,
    text: Vec<u8>,
    until: Instant,
}

impl Driver {
    fn new(case: &str, width: u16, colour: bool) -> Self {
        let root = tempfile::tempdir().unwrap();
        let physical = root.path().canonicalize().unwrap();
        let pair = native_pty_system()
            .openpty(PtySize {
                rows: 34,
                cols: width,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        let mut command = CommandBuilder::new(std::env::current_exe().unwrap());
        command.args([
            "--exact",
            "interaction::badge_handoff::terminal_tests::terminal_driver",
            "--ignored",
            "--nocapture",
        ]);
        command.cwd(&physical);
        command.env("HYDRAGEN_HANDOFF_TEST_ROOT", &physical);
        command.env("HYDRAGEN_HANDOFF_TEST_CASE", case);
        command.env("TERM", "xterm-256color");
        command.env("PATH", &physical);
        command.env("HOME", &physical);
        command.env_remove("CI");
        if colour {
            command.env_remove("NO_COLOR");
            command.env("CLICOLOR", "1");
            command.env("CLICOLOR_FORCE", "1");
        } else {
            command.env("NO_COLOR", "1");
            command.env("CLICOLOR", "0");
            command.env_remove("CLICOLOR_FORCE");
        }
        for name in ["GH_TOKEN", "GITHUB_TOKEN", "GH_HOST"] {
            command.env_remove(name);
        }
        let writer = pair.master.take_writer().unwrap();
        let mut input = pair.master.try_clone_reader().unwrap();
        let (send, events) = mpsc::sync_channel(32);
        let reader = thread::spawn(move || {
            let mut bytes = [0; 4096];
            let mut total = 0;
            while let Ok(count) = input.read(&mut bytes) {
                if count == 0 {
                    break;
                }
                total += count;
                if total > CAPTURE || send.send(bytes[..count].to_vec()).is_err() {
                    break;
                }
            }
        });
        let until = Instant::now() + LIMIT;
        let child = pair.slave.spawn_command(command).unwrap();
        drop(pair.slave);
        Self {
            root,
            child,
            master: Some(pair.master),
            writer: Some(writer),
            events,
            reader: Some(reader),
            text: vec![],
            until,
        }
    }
    fn path(&self) -> &Path {
        self.root.path()
    }
    fn plain(&self) -> String {
        console::strip_ansi_codes(&String::from_utf8_lossy(&self.text))
            .into_owned()
            .replace('\r', "")
    }
    fn pump(&mut self) {
        assert!(
            Instant::now() < self.until - Duration::from_millis(500),
            "absolute PTY work deadline (cleanup reserved)\n{}",
            self.plain()
        );
        if let Ok(bytes) = self.events.recv_timeout(Duration::from_millis(10)) {
            assert!(self.text.len() + bytes.len() <= CAPTURE);
            self.text.extend(bytes);
        }
    }
    fn wait(&mut self, text: &str) {
        while !self.plain().contains(text) {
            self.pump();
        }
    }
    fn wait_file(&mut self, name: &str) {
        while !self.path().join(name).exists() {
            self.pump();
        }
    }
    fn send(&mut self, bytes: &[u8]) {
        self.writer.as_mut().unwrap().write_all(bytes).unwrap();
        self.writer.as_mut().unwrap().flush().unwrap();
    }
    fn copy_yes(&mut self) {
        self.wait_file("control-copy-1");
        self.wait("Attempt to copy the snippet");
        self.send(b"\x1b[D\r");
    }
    fn copy_no(&mut self) {
        self.wait_file("control-copy-1");
        self.wait("Attempt to copy the snippet");
        self.send(b"\r");
    }
    fn edit(&mut self, correct: bool) {
        self.wait_file("control-edit-1");
        self.wait("Press Enter to check the README");
        let text = if correct {
            format!(
                "# Human edit\n\n## Later section\n\n{}\n",
                fs::read_to_string(self.path().join("snippet")).unwrap()
            )
        } else {
            "# Human edit\n\nNo badge yet.\n".into()
        };
        fs::write(self.path().join("README.md"), text).unwrap();
        self.send(b"\r");
    }
    fn finish(mut self, colour: bool) -> (serde_json::Value, String) {
        let status = loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                break status;
            }
            self.pump();
        };
        while !self.reader.as_ref().unwrap().is_finished() {
            self.pump();
        }
        while let Ok(bytes) = self.events.try_recv() {
            assert!(self.text.len() + bytes.len() <= CAPTURE);
            self.text.extend(bytes);
        }
        assert!(status.success(), "child failure\n{}", self.plain());
        let result: serde_json::Value =
            serde_json::from_slice(&fs::read(self.path().join("result")).unwrap()).unwrap();
        assert_eq!(result["restored"], true);
        assert_eq!(result["closed"], true);
        let plain = self.plain();
        assert!(
            !plain.contains("│  Skipped"),
            "README check submission was misleadingly rendered as omission\n{plain}"
        );
        assert_eq!(
            plain.matches("│  Check requested\n").count(),
            result["checks"].as_u64().unwrap() as usize,
            "each submitted README check must have its native completed action row\n{plain}"
        );
        assert!(!plain.contains("No files were changed"));
        assert!(!plain.contains("Copied"));
        if !colour {
            assert!(!has_sgr(&self.text), "NO_COLOR retained styling\n{plain}");
        } else if plain.contains("Attempt to copy the snippet") {
            assert!(
                has_sgr(&self.text),
                "styled native controls lost their hierarchy"
            );
        }
        self.writer.take();
        self.master.take();
        // Join only a finished reader; Drop never introduces an unbounded wait.
        if self
            .reader
            .as_ref()
            .is_some_and(|reader| reader.is_finished())
        {
            self.reader.take().unwrap().join().unwrap();
        }
        (result, plain)
    }
}

fn has_sgr(bytes: &[u8]) -> bool {
    bytes.windows(2).enumerate().any(|(at, pair)| {
        pair == b"\x1b["
            && bytes[at + 2..]
                .iter()
                .find(|byte| !byte.is_ascii_digit() && **byte != b';')
                == Some(&b'm')
    })
}

impl Drop for Driver {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
            let until = (Instant::now() + Duration::from_millis(500)).min(self.until);
            while Instant::now() < until {
                if self.child.try_wait().ok().flatten().is_some() {
                    break;
                }
                thread::sleep(Duration::from_millis(2));
            }
        }
        self.writer.take();
        self.master.take();
        if self
            .reader
            .as_ref()
            .is_some_and(|reader| reader.is_finished())
        {
            let _ = self.reader.take().unwrap().join();
        }
    }
}

#[test]
fn native_handoff_frames_cancellation_and_faults_56_bounded_scenarios() {
    let _serial = TERMINAL.lock().unwrap_or_else(|error| error.into_inner());
    let mut cases = 0;
    for width in [88, 40] {
        for colour in [true, false] {
            // 16 normal native flows. Copy No and Continue are accepted by Enter.
            for case in ["verified", "continue", "retry", "wait-enter"] {
                let mut driver = Driver::new(case, width, colour);
                if case == "verified" {
                    driver.copy_no();
                    driver.edit(true);
                } else if case == "continue" {
                    driver.copy_yes();
                    driver.edit(false);
                    driver.wait("What would you like to do?");
                    driver.send(b"\r");
                } else if case == "retry" {
                    driver.copy_yes();
                    driver.edit(false);
                    driver.wait("What would you like to do?");
                    driver.send(b"\x1b[B\x1b[B\r");
                    driver.wait_file("control-retry-2");
                    driver.send(b"\x1b[B\r");
                    driver.wait_file("control-edit-2");
                    fs::write(
                        driver.path().join("README.md"),
                        format!(
                            "# Edited\n\n{}\n",
                            fs::read_to_string(driver.path().join("snippet")).unwrap()
                        ),
                    )
                    .unwrap();
                    driver.send(b"\r");
                } else {
                    driver.copy_yes();
                    driver.wait("Attempting clipboard copy");
                    driver.send(b"\r");
                    driver.wait_file("ordinary-enter-consumed");
                    assert!(
                        !driver.path().join("checks").exists(),
                        "wait Enter triggered verification"
                    );
                    fs::write(driver.path().join("release-copy"), b"1").unwrap();
                    driver.edit(true);
                }
                let (result, transcript) = driver.finish(colour);
                assert!(transcript.contains("Add this linked Hydragen support badge"));
                assert_eq!(
                    result["outcome"],
                    if case == "continue" {
                        "ContinuedUnverified"
                    } else {
                        "Verified"
                    }
                );
                assert_eq!(
                    result["begins"],
                    if case == "verified" {
                        0
                    } else if case == "retry" {
                        2
                    } else {
                        1
                    }
                );
                if case == "wait-enter" {
                    assert!(result["copy"].as_str().unwrap().contains("Uncertain"));
                    assert!(result["latest"].as_str().unwrap().contains("Verified"));
                }
                if case == "continue" && !colour {
                    assert!(transcript.contains("Further clipboard attempts are unavailable"));
                    assert!(!transcript.contains("Attempt clipboard copy again"));
                }
                cases += 1;
            }
            // 32 native cancellations across all four controls/wait boundaries.
            for stage in ["choice", "startup", "edit", "selector"] {
                for key in [b"\x03".as_slice(), b"\x1b".as_slice()] {
                    let mut driver = Driver::new(&format!("cancel-{stage}"), width, colour);
                    match stage {
                        "choice" => driver.wait("Attempt to copy the snippet"),
                        "startup" => {
                            driver.copy_yes();
                            driver.wait("Attempting clipboard copy");
                        }
                        "edit" => {
                            driver.copy_no();
                            driver.wait("Press Enter to check the README");
                        }
                        "selector" => {
                            driver.copy_no();
                            driver.edit(false);
                            driver.wait("What would you like to do?");
                        }
                        _ => unreachable!(),
                    }
                    driver.send(key);
                    let (result, transcript) = driver.finish(colour);
                    assert_eq!(result["delivery"], "Delivered");
                    assert_eq!(result["reported"], true);
                    assert!(result["cause"].as_str().unwrap().contains("Cancelled"));
                    assert_eq!(
                        transcript.matches("Support badge setup cancelled.").count(),
                        1
                    );
                    assert!(transcript.contains("Manual README edits were not undone."));
                    cases += 1;
                }
            }
        }
    }
    // Eight post-write output/constructor/cleanup failure cases, alternating widths
    // and colour. Constructor failures preserve primary causes inside entry.
    for (index, case) in [
        "fault-disclosure",
        "fault-warning",
        "fault-cancel-feedback",
        "fault-wait-restore",
        "fault-wait-clear",
        "fault-entry",
        "fault-indicator",
        "fault-cancel-restore",
    ]
    .iter()
    .enumerate()
    {
        let colour = index % 2 == 0;
        let mut driver = Driver::new(case, if colour { 88 } else { 40 }, colour);
        match *case {
            "fault-disclosure" => (),
            "fault-warning" => {
                driver.copy_no();
                driver.edit(false);
            }
            "fault-cancel-feedback" => {
                driver.copy_no();
                driver.wait("Press Enter to check the README");
                driver.send(b"\x03");
            }
            "fault-cancel-restore" => {
                driver.copy_yes();
                driver.wait("Attempting clipboard copy");
                driver.send(b"\x03");
            }
            _ => driver.copy_yes(),
        }
        let (result, _) = driver.finish(colour);
        assert_eq!(result["outcome"], "Failed");
        assert_eq!(result["reported"], false);
        match *case {
            "fault-cancel-feedback" => {
                assert_eq!(result["delivery"], "Failed");
                assert_eq!(result["feedback"], true);
            }
            "fault-cancel-restore" => {
                assert_eq!(result["delivery"], "Delivered");
                assert_eq!(result["restore"], true);
            }
            "fault-wait-restore" | "fault-entry" => assert_eq!(result["restore"], true),
            "fault-wait-clear" | "fault-indicator" => assert_eq!(result["clear"], true),
            _ => (),
        }
        cases += 1;
    }
    assert_eq!(cases, 56);
}
