//! Parent-driven native controls, fake read-only suppliers only. The ignored
//! child driver and environment names are absent from release builds.
use super::{
    tests::{Fixture, origin, outcome, release},
    *,
};
use crate::interaction::foreground_wait::{self, Fault};
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::{
    cell::Cell,
    fs,
    io::{Read, Write},
    path::Path,
    rc::Rc,
    sync::{Mutex, mpsc},
    thread,
    time::Instant,
};

const LIMIT: Duration = Duration::from_secs(8);
const CAPTURE: usize = 512 * 1024;
static TERMINAL: Mutex<()> = Mutex::new(());

fn flags() -> String {
    // SAFETY: valid termios storage and borrowed fixture PTY input descriptor.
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
fn baseline() {
    let mut mode: libc::termios = unsafe { std::mem::zeroed() };
    assert_eq!(unsafe { libc::tcgetattr(0, &mut mode) }, 0);
    mode.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG);
    mode.c_cc[libc::VMIN] = 1;
    mode.c_cc[libc::VTIME] = 0;
    assert_eq!(unsafe { libc::tcsetattr(0, libc::TCSANOW, &mode) }, 0);
}

#[test]
#[ignore = "child-only explicit-install native input driver; bounded parent exercises it"]
fn terminal_driver() {
    let root = std::path::PathBuf::from(std::env::var_os("HYDRAGEN_BADGE_INPUT_ROOT").unwrap());
    let scenario = std::env::var("HYDRAGEN_BADGE_INPUT_CASE").unwrap();
    baseline();
    let before = flags();
    let initial = if scenario.starts_with("manual-") {
        "<!-- unclosed comment\n"
    } else if scenario.starts_with("placement-")
        || scenario.starts_with("try-")
        || scenario == "fallback-then-manual"
        || scenario == "stale"
    {
        "> Opening quotation.\n"
    } else {
        "# Repo\n\nOverview.\n"
    };
    let fixture = Fixture::new(initial);
    let owner = Rc::new(InvocationInterruptOwner::fixture());
    let starts = Cell::new(0);
    let inspections = Cell::new(0);
    let preparations = Rc::new(Cell::new(0));
    let controls = Rc::new(Cell::new(0));
    let marker = root.clone();
    let prep_count = preparations.clone();
    let control_count = controls.clone();
    let change_readme = fixture.root.join("README.md");
    let change_layer = fixture.root.join("layer.yaml");
    let hook_case = scenario.clone();
    TEST_OBSERVE.with(|slot| {
        *slot.borrow_mut() = Some(Box::new(move |action| match action {
            TestAction::WaitStarted => fs::write(marker.join("waiting"), b"1").unwrap(),
            TestAction::WaitEnter => fs::write(marker.join("enter-consumed"), b"1").unwrap(),
            TestAction::Choice(kind) => {
                control_count.set(control_count.get() + 1);
                fs::write(marker.join(format!("choice-{:?}", kind)), b"1").unwrap();
            }
            TestAction::Preparing => {
                prep_count.set(prep_count.get() + 1);
                if prep_count.get() == 2 && hook_case.starts_with("try-manual-") {
                    fs::write(&change_readme, "<!-- unclosed comment\n").unwrap();
                }
                if prep_count.get() == 2 && hook_case == "stale" {
                    fs::write(
                        &change_layer,
                        format!(
                            "name: changed\nhydragen: '={}'\n",
                            env!("CARGO_PKG_VERSION")
                        ),
                    )
                    .unwrap();
                }
            }
        }))
    });
    let mut presentation = Presentation::detect();
    if scenario == "fault-indicator" {
        presentation.basic = true;
    }
    presentation.configure();
    match scenario.as_str() {
        "fault-poll-clear" => {
            TEST_POLL.with(|slot| {
                *slot.borrow_mut() = Some(Box::new(|_| {
                    Err(io::Error::new(
                        io::ErrorKind::Interrupted,
                        "fixture primary poll failure",
                    ))
                }))
            });
            foreground_wait::inject(Fault::Clear, io::Error::other("fixture secondary clear"));
        }
        "fault-entry" => {
            foreground_wait::inject(
                Fault::Enable,
                io::Error::new(io::ErrorKind::Interrupted, "fixture primary entry"),
            );
            foreground_wait::inject(
                Fault::Restore,
                io::Error::other("fixture secondary restore"),
            );
        }
        "fault-indicator" => {
            foreground_wait::inject(
                Fault::Write,
                io::Error::new(io::ErrorKind::BrokenPipe, "fixture primary indicator"),
            );
            foreground_wait::inject(Fault::Clear, io::Error::other("fixture secondary clear"));
        }
        "fault-cancel-restore" => {
            foreground_wait::inject(Fault::Restore, io::Error::other("fixture restore"))
        }
        "fault-feedback" => TEST_OUTPUT.with(|slot| {
            *slot.borrow_mut() = Some((
                Stage::Feedback,
                io::Error::new(io::ErrorKind::BrokenPipe, "fixture cancellation feedback"),
            ))
        }),
        "fault-disclosure" => TEST_OUTPUT.with(|slot| {
            *slot.borrow_mut() = Some((
                Stage::Disclosure,
                io::Error::new(io::ErrorKind::BrokenPipe, "fixture disclosure"),
            ))
        }),
        _ => {}
    }
    let fallback = scenario.starts_with("fallback-")
        || scenario == "wait-choice-enter"
        || scenario.starts_with("choice-")
        || scenario == "fault-disclosure"
        || scenario == "ci"
        || scenario == "noninteractive";
    let pending = scenario.starts_with("wait-")
        || scenario.starts_with("fault-") && scenario != "fault-disclosure";
    let expected = outcome(true, !fallback);
    let backend_root = root.clone();
    let expired = scenario == "wait-expired";
    let interaction = ExplicitInteractionPolicy::detect(scenario == "noninteractive");
    let result = prepare_using(
        &fixture.root,
        badge_install::ExplicitRequest {
            release: &release(),
            require_check: install::RequireCheck::Omitted,
        },
        &owner,
        interaction,
        presentation,
        &InvocationOutput::detect(),
        |_, _| {
            inspections.set(inspections.get() + 1);
            Ok(origin())
        },
        |_, phase| {
            starts.set(starts.get() + 1);
            let preparation = Preparation::start_fixture_in_phase(phase, move |control| {
                if pending {
                    let until = Instant::now() + Duration::from_secs(5);
                    while !backend_root.join("release").exists()
                        && control.terminal().is_none()
                        && Instant::now() < until
                    {
                        thread::sleep(Duration::from_millis(2));
                    }
                }
                control.terminal().unwrap_or(if expired {
                    MetadataOutcome::Expired
                } else {
                    expected
                })
            })?;
            if !pending {
                let until = Instant::now() + Duration::from_secs(2);
                while !preparation.ready() {
                    assert!(Instant::now() < until);
                    thread::sleep(Duration::from_millis(1));
                }
            }
            Ok(preparation)
        },
    );
    assert_eq!(flags(), before, "exact terminal state not restored");
    assert_eq!(starts.get(), 1);
    assert_eq!(inspections.get(), 1);
    assert!(preparations.get() <= 4);
    let summary = match result {
        Ok(prepared) => {
            let parts = prepared.into_parts();
            serde_json::json!({
                "ready":true, "session":parts.session.is_some(),
                "readme":format!("{:?}",parts.used_decisions.readme),
                "fallback":format!("{:?}",parts.used_decisions.public_fallback),
                "transition":parts.used_decisions.tried_then_manual
            })
        }
        Err(failure) => serde_json::json!({
            "ready":false,"cause":format!("{:?}",failure.cause()),
            "cleanup":failure.terminal_cleanup_failed(),
            "delivery":format!("{:?}",failure.cancellation_delivery()),
            "reported":failure.is_reported_cancellation(),
            "session":failure.session.is_some(),
            "helper":format!("{:?}",failure.helper_disposition())
        }),
    };
    if scenario == "stale" {
        assert!(
            fs::read_to_string(fixture.root.join("layer.yaml"))
                .unwrap()
                .contains("changed")
        );
        assert_eq!(
            fs::read_to_string(fixture.root.join("README.md")).unwrap(),
            initial
        );
        assert!(
            !fixture
                .root
                .join(hydragen::badges::workflow::CALLER_PATH)
                .exists()
        );
    } else {
        let readme = if scenario.starts_with("try-manual-") {
            "<!-- unclosed comment\n"
        } else {
            initial
        };
        fixture.unchanged(readme);
    }
    fs::write(
        root.join("result"),
        serde_json::to_vec(&serde_json::json!({
            "result":summary,"controls":controls.get(),"preparations":preparations.get(),
            "signal":owner.signal_requested(),"restored":true
        }))
        .unwrap(),
    )
    .unwrap();
}

struct Driver {
    directory: tempfile::TempDir,
    child: Box<dyn Child + Send + Sync>,
    master: Option<Box<dyn MasterPty + Send>>,
    writer: Option<Box<dyn Write + Send>>,
    reader: Option<thread::JoinHandle<()>>,
    events: mpsc::Receiver<Vec<u8>>,
    capture: Vec<u8>,
    until: Instant,
}
impl Driver {
    fn new(case: &str, width: u16, colour: bool) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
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
            "interaction::badge_install_flow::terminal_tests::terminal_driver",
            "--ignored",
            "--nocapture",
        ]);
        command.cwd(&root);
        command.env("HYDRAGEN_BADGE_INPUT_ROOT", &root);
        command.env("HYDRAGEN_BADGE_INPUT_CASE", case);
        command.env("PATH", &root);
        command.env("HOME", &root);
        command.env("TERM", "xterm-256color");
        command.env_remove("CI");
        if case == "ci" {
            command.env("CI", "1");
        }
        if colour {
            command.env_remove("NO_COLOR");
            command.env("CLICOLOR", "1");
            command.env("CLICOLOR_FORCE", "1");
        } else {
            command.env("NO_COLOR", "1");
            command.env("CLICOLOR", "0");
            command.env_remove("CLICOLOR_FORCE");
        }
        for key in ["GH_TOKEN", "GITHUB_TOKEN", "GH_HOST"] {
            command.env_remove(key);
        }
        let writer = pair.master.take_writer().unwrap();
        let mut input = pair.master.try_clone_reader().unwrap();
        let (send, events) = mpsc::sync_channel(32);
        let reader = thread::spawn(move || {
            let mut buffer = [0; 4096];
            let mut total = 0;
            while let Ok(count) = input.read(&mut buffer) {
                if count == 0 {
                    break;
                }
                total += count;
                if total > CAPTURE || send.send(buffer[..count].to_vec()).is_err() {
                    break;
                }
            }
        });
        let child = pair.slave.spawn_command(command).unwrap();
        drop(pair.slave);
        Self {
            directory,
            child,
            master: Some(pair.master),
            writer: Some(writer),
            reader: Some(reader),
            events,
            capture: vec![],
            until: Instant::now() + LIMIT,
        }
    }
    fn path(&self) -> &Path {
        self.directory.path()
    }
    fn plain(&self) -> String {
        console::strip_ansi_codes(&String::from_utf8_lossy(&self.capture))
            .into_owned()
            .replace('\r', "")
    }
    fn pump(&mut self) {
        assert!(
            Instant::now() < self.until - Duration::from_millis(500),
            "PTY deadline\n{}",
            self.plain()
        );
        if let Ok(bytes) = self.events.recv_timeout(Duration::from_millis(10)) {
            assert!(self.capture.len() + bytes.len() <= CAPTURE);
            self.capture.extend(bytes);
        }
    }
    fn marker(&mut self, name: &str) {
        while !self.path().join(name).exists() {
            self.pump();
        }
    }
    fn text(&mut self, text: &str) {
        while !self.plain().contains(text) {
            self.pump();
        }
    }
    fn send(&mut self, bytes: &[u8]) {
        self.writer.as_mut().unwrap().write_all(bytes).unwrap();
        self.writer.as_mut().unwrap().flush().unwrap();
    }
    fn confirm(&mut self, kind: &str, yes: bool) {
        self.marker(&format!("choice-{kind}"));
        self.text(if kind == "PublicFallback" {
            "Use the stored-text"
        } else {
            "Continue with manual"
        });
        self.send(if yes { b"\x1b[D\r" } else { b"\r" });
    }
    fn placement(&mut self, attempt: bool) {
        self.marker("choice-Placement");
        self.text("How should the badge");
        self.send(if attempt { b"\x1b[B\r" } else { b"\r" });
    }
    fn finish(&mut self) -> serde_json::Value {
        self.marker("result");
        while self.child.try_wait().unwrap().is_none() {
            self.pump();
        }
        while let Ok(bytes) = self.events.try_recv() {
            self.capture.extend(bytes);
        }
        let result =
            serde_json::from_slice(&fs::read(self.path().join("result")).unwrap()).unwrap();
        self.writer.take();
        self.master.take();
        let until = Instant::now() + Duration::from_millis(200);
        while self
            .reader
            .as_ref()
            .is_some_and(|reader| !reader.is_finished())
            && Instant::now() < until
        {
            thread::sleep(Duration::from_millis(2));
        }
        if self
            .reader
            .as_ref()
            .is_some_and(thread::JoinHandle::is_finished)
        {
            self.reader.take().unwrap().join().unwrap();
        }
        result
    }
}
impl Drop for Driver {
    fn drop(&mut self) {
        let _ = self.child.kill();
        self.writer.take();
        self.master.take();
        let until = Instant::now() + Duration::from_millis(250);
        while Instant::now() < until {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                break;
            }
            thread::sleep(Duration::from_millis(2));
        }
        if self
            .reader
            .as_ref()
            .is_some_and(thread::JoinHandle::is_finished)
        {
            let _ = self.reader.take().unwrap().join();
        }
    }
}

#[test]
fn native_input_matrix() {
    let _serial = TERMINAL.lock().unwrap();
    for width in [88, 40] {
        for colour in [true, false] {
            for case in [
                "ready",
                "fallback-no",
                "fallback-yes",
                "manual-no",
                "manual-yes",
                "placement-manual",
                "placement-try",
                "try-manual-no",
                "try-manual-yes",
                "fallback-then-manual",
                "stale",
                "wait-enter",
                "wait-choice-enter",
                "wait-expired",
                "wait-escape",
                "wait-ctrlc",
                "choice-escape",
                "choice-ctrlc",
                "fault-poll-clear",
                "fault-entry",
                "fault-indicator",
                "fault-cancel-restore",
                "fault-feedback",
                "fault-disclosure",
                "ci",
                "noninteractive",
            ] {
                let mut driver = Driver::new(case, width, colour);
                match case {
                    "fallback-no" => driver.confirm("PublicFallback", false),
                    "fallback-yes" => driver.confirm("PublicFallback", true),
                    "manual-no" => driver.confirm("ManualInsertion", false),
                    "manual-yes" => driver.confirm("ManualInsertion", true),
                    "placement-manual" => driver.placement(false),
                    "placement-try" => driver.placement(true),
                    "try-manual-no" | "try-manual-yes" => {
                        driver.placement(true);
                        driver.confirm("ManualInsertion", case.ends_with("yes"));
                    }
                    "fallback-then-manual" => {
                        driver.confirm("PublicFallback", true);
                        driver.placement(false);
                    }
                    "stale" => driver.placement(true),
                    "wait-enter" | "wait-choice-enter" => {
                        driver.marker("waiting");
                        driver.send(b"\r");
                        driver.marker("enter-consumed");
                        fs::write(driver.path().join("release"), b"1").unwrap();
                        if case == "wait-choice-enter" {
                            driver.confirm("PublicFallback", false);
                        }
                    }
                    "wait-expired" => {
                        driver.marker("waiting");
                        fs::write(driver.path().join("release"), b"1").unwrap();
                    }
                    "wait-escape" | "wait-ctrlc" | "fault-cancel-restore" | "fault-feedback" => {
                        driver.marker("waiting");
                        driver.send(if case == "wait-ctrlc" {
                            b"\x03"
                        } else {
                            b"\x1b"
                        });
                    }
                    "choice-escape" | "choice-ctrlc" => {
                        driver.marker("choice-PublicFallback");
                        driver.text("Use the stored-text");
                        driver.send(if case == "choice-ctrlc" {
                            b"\x03"
                        } else {
                            b"\x1b"
                        });
                    }
                    _ => {}
                }
                let summary = driver.finish();
                assert_eq!(summary["restored"], true, "{case}/{width}/{colour}");
                assert_eq!(
                    summary["signal"], false,
                    "keys/worker stop must not set OS latch"
                );
                let result = &summary["result"];
                match case {
                    "ready" | "wait-enter" => {
                        assert_eq!(result["ready"], true);
                        assert_eq!(result["session"], false);
                        assert_eq!(summary["controls"], 0);
                    }
                    "fallback-yes"
                    | "manual-yes"
                    | "placement-manual"
                    | "placement-try"
                    | "try-manual-yes"
                    | "fallback-then-manual" => {
                        assert_eq!(result["ready"], true, "{case}: {summary}");
                        assert_eq!(result["session"], true);
                        if case == "placement-try" {
                            assert_eq!(result["readme"], "TryAddingAnyway");
                        }
                        if case == "try-manual-yes" {
                            assert_eq!(result["readme"], "ManualHandoff");
                            assert_eq!(result["transition"], true);
                            assert_eq!(summary["preparations"], 3);
                        }
                    }
                    "fallback-no" | "manual-no" | "try-manual-no" | "wait-choice-enter" => {
                        assert_eq!(result["ready"], false);
                        assert!(result["cause"].as_str().unwrap().contains("Declined"));
                        assert_eq!(result["delivery"], "NotAttempted");
                    }
                    "wait-escape" | "wait-ctrlc" | "choice-escape" | "choice-ctrlc" => {
                        assert_eq!(result["reported"], true, "{case}: {summary}");
                        assert_eq!(
                            driver
                                .plain()
                                .matches("Support badge setup cancelled.")
                                .count(),
                            1
                        );
                    }
                    "wait-expired" => {
                        assert!(
                            result["cause"]
                                .as_str()
                                .unwrap()
                                .contains("MetadataExpired")
                        );
                        assert_eq!(result["delivery"], "NotAttempted");
                    }
                    "ci" | "noninteractive" => {
                        assert!(
                            result["cause"]
                                .as_str()
                                .unwrap()
                                .contains("InteractionRequired")
                        );
                        assert_eq!(summary["controls"], 0);
                    }
                    "stale" => {
                        assert!(
                            result["cause"]
                                .as_str()
                                .unwrap()
                                .contains("ChangedObservation")
                        );
                        assert_eq!(summary["preparations"], 2);
                    }
                    _ => {
                        assert_eq!(result["ready"], false);
                        assert_eq!(result["reported"], false);
                        if case == "fault-feedback" {
                            assert_eq!(result["delivery"], "Failed");
                        }
                        if case == "fault-poll-clear"
                            || case == "fault-entry"
                            || case == "fault-indicator"
                        {
                            assert!(
                                result["cause"]
                                    .as_str()
                                    .unwrap()
                                    .contains("fixture primary")
                            );
                            assert_eq!(result["cleanup"], true);
                        }
                    }
                }
                if case == "ready" {
                    assert!(!driver.plain().contains("Finding repository metadata"));
                }
                if !colour {
                    let raw = String::from_utf8_lossy(&driver.capture);
                    for colour_code in ["\x1b[31m", "\x1b[32m", "\x1b[36m", "\x1b[1;36m"] {
                        assert!(!raw.contains(colour_code), "NO_COLOR {case}/{width}");
                    }
                }
            }
        }
    }
}
