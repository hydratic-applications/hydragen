//! Controlled PTYs exercise the production collector with injected source lanes.
//! This module, including its environment protocol, does not exist in release builds.
use super::*;
use crate::author_discovery::{ContactField, ContactInput, ProjectFile, Source, Status, testing};
use portable_pty::{Child, CommandBuilder, ExitStatus, PtySize, native_pty_system};
use std::fs;
use std::io::{Read, Write};
use std::sync::MutexGuard;
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use tempfile::TempDir;

// Include only fixture implementation, not integration tests or their PTY lock.
#[allow(dead_code)]
#[path = "../../tests/support/terminal_identity_fixture.rs"]
mod terminal_identity;
use terminal_identity::{DEFAULT_AUTHOR, IdentityFixture};

const TIMEOUT: Duration = Duration::from_secs(6);
const PIPELINE_CLEANUP: Duration = Duration::from_secs(1);
static TERMINAL: Mutex<()> = Mutex::new(());

// Only an ignored test in the binary unit executable reads this protocol. The
// release main function cannot select these sources, clocks, or output files.
#[test]
#[ignore = "child-only controlled author terminal driver"]
fn terminal_driver() {
    let root = std::env::var_os("HYDRAGEN_AUTHOR_DRIVER_ROOT").expect("driver root");
    let root = std::path::PathBuf::from(root);
    let scenario = std::env::var("HYDRAGEN_AUTHOR_DRIVER_CASE").expect("driver case");
    if scenario.starts_with("pipeline-") {
        pipeline_driver(&root, &scenario);
        return;
    }
    let clock_root = root.clone();
    let clock = Arc::new(move || {
        let offset = fs::read_to_string(clock_root.join("clock"))
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(0);
        Instant::now() + Duration::from_millis(offset)
    });
    let source_root = root.clone();
    let source_case = scenario.clone();
    let (process_done, process_finished) = mpsc::channel();
    let local: testing::Lane = Box::new(move |publisher| {
        fs::write(source_root.join("started"), b"1").unwrap();
        match source_case.as_str() {
            "empty" => {}
            "custom" => {
                publisher.publish("Fixture author", false)?;
            }
            "contacts-one" | "contacts-multi" | "contacts-literal" => {
                let name = if source_case == "contacts-literal" {
                    "Fixture <literal@example.com> (https://literal.example)"
                } else {
                    "Fixture author"
                };
                publisher.publish_contacts(
                    name,
                    Source::Project {
                        file: ProjectFile::PackageJson,
                        index: 0,
                    },
                    &[
                        ContactInput {
                            field: ContactField::Email,
                            value: "work@example.com",
                        },
                        ContactInput {
                            field: ContactField::Url,
                            value: "https://work.example",
                        },
                    ],
                )?;
                if source_case == "contacts-multi" {
                    publisher.publish_contacts(
                        name,
                        Source::GithubProfile {
                            host: "github.com".into(),
                            login: "fixture".into(),
                        },
                        &[
                            ContactInput {
                                field: ContactField::Email,
                                value: "personal@example.com",
                            },
                            ContactInput {
                                field: ContactField::Website,
                                value: "https://personal.example",
                            },
                            ContactInput {
                                field: ContactField::ProfileUrl,
                                value: "https://github.com/fixture",
                            },
                        ],
                    )?;
                    publisher.publish_contacts(
                        "Other author",
                        Source::Project {
                            file: ProjectFile::PackageJson,
                            index: 1,
                        },
                        &[
                            ContactInput {
                                field: ContactField::Email,
                                value: "other@example.com",
                            },
                            ContactInput {
                                field: ContactField::Url,
                                value: "https://other.example",
                            },
                        ],
                    )?;
                }
            }
            "contacts-many" => {
                for index in 0..16 {
                    publisher.publish_contacts(
                        "Fixture author",
                        Source::Project {
                            file: ProjectFile::PackageJson,
                            index,
                        },
                        &[
                            ContactInput {
                                field: ContactField::Email,
                                value: &format!("contact-{index:02}@example.com"),
                            },
                            ContactInput {
                                field: ContactField::Url,
                                value: &format!("https://example.com/{index:02}"),
                            },
                        ],
                    )?;
                }
            }
            "late-contacts" => {
                publisher.publish_contacts(
                    "Fixture author",
                    Source::GithubProfile {
                        host: "github.com".into(),
                        login: "fixture".into(),
                    },
                    &[ContactInput {
                        field: ContactField::ProfileUrl,
                        value: "https://github.com/fixture",
                    }],
                )?;
                fs::write(source_root.join("ready-to-wait"), "1").unwrap();
                let until = Instant::now() + TIMEOUT;
                while !source_root.join("release").exists() && Instant::now() < until {
                    thread::sleep(Duration::from_millis(2));
                }
                let accepted = publisher.enrich_github_profile(
                    "github.com",
                    "fixture",
                    &[
                        ContactInput {
                            field: ContactField::Email,
                            value: "late@example.com",
                        },
                        ContactInput {
                            field: ContactField::Website,
                            value: "https://late.example",
                        },
                    ],
                )?;
                fs::write(
                    source_root.join("published"),
                    if accepted { "yes" } else { "no" },
                )
                .unwrap();
            }
            "membership" => {
                publisher.publish("Membership organisation", true)?;
            }
            "many-memberships" => {
                for index in 0..20 {
                    publisher.publish(&format!("Membership {index:02}"), true)?;
                }
            }
            "fatal" => {
                return Err(schema::Error::Setup {
                    message: "injected author failure".into(),
                    detail: None,
                });
            }
            "process" | "wait-error" | "wait-interrupted" | "wait-write-error"
            | "wait-enable-error" => {
                let mut command = std::process::Command::new("/bin/sh");
                command
                    .args([
                        "-c",
                        "printf '%s' $$ > \"$1\"; exec /bin/sleep 60",
                        "source-child",
                    ])
                    .arg(source_root.join("pid"));
                publisher.run(command);
                fs::write(
                    source_root.join("closed-after-process"),
                    if publisher.active() { "no" } else { "yes" },
                )
                .unwrap();
                fs::write(source_root.join("process-finished"), b"1").unwrap();
                process_done.send(()).unwrap();
            }
            "pending" | "pending-raw" | "late" | "during-name" => {
                if source_case == "late" {
                    publisher.publish("Early author", false)?;
                }
                fs::write(source_root.join("ready-to-wait"), b"1").unwrap();
                let until = Instant::now() + TIMEOUT;
                while !source_root.join("release").exists()
                    && (publisher.active() || source_case == "late")
                    && Instant::now() < until
                {
                    thread::sleep(Duration::from_millis(2));
                }
                // Deliberately attempt publication even after closure to exercise
                // the real handle's cutoff, not just a cooperative fixture.
                let accepted = publisher.publish("Late author", false)?;
                fs::write(
                    source_root.join("published"),
                    if accepted { "yes" } else { "no" },
                )
                .unwrap();
            }
            other => panic!("unknown controlled source {other}"),
        }
        Ok(())
    });
    let preparation = testing::start(clock, [local, Box::new(|_| Ok(()))]).unwrap();
    if matches!(
        scenario.as_str(),
        "empty"
            | "custom"
            | "membership"
            | "many-memberships"
            | "fatal"
            | "contacts-one"
            | "contacts-multi"
            | "contacts-literal"
            | "contacts-many"
    ) {
        // These fixtures specifically enter Name with already-ready results.
        // The pending fixtures below never wait before calling the collector.
        let until = Instant::now() + TIMEOUT;
        while preparation.status() == Status::Pending {
            assert!(Instant::now() < until);
            thread::yield_now();
        }
    }
    let presentation = Presentation::detect();
    presentation.configure();
    let session = GuidedSession::install(presentation);
    let _poll = matches!(scenario.as_str(), "wait-error" | "wait-interrupted").then(|| {
        let error_root = root.clone();
        let interrupted = scenario == "wait-interrupted";
        author_wait::inject_poll_for_tests(Box::new(move |timeout| {
            if error_root.join("fail-poll").exists() {
                return Err(if interrupted {
                    io::ErrorKind::Interrupted.into()
                } else {
                    io::Error::from_raw_os_error(libc::EIO)
                });
            }
            crossterm::event::poll(timeout)
        }))
    });
    let mut expected_terminal_error = None;
    let _terminal_operations = match scenario.as_str() {
        "wait-write-error" => {
            let path = root.join("read-only-wait-output");
            fs::write(&path, "unchanged").unwrap();
            let error = fs::File::open(path)
                .unwrap()
                .write_all(b"Finding author suggestions")
                .unwrap_err();
            expected_terminal_error = Some((error.kind(), error.raw_os_error(), error.to_string()));
            Some(author_wait::inject_terminal_operations_for_tests(
                Some(error),
                None,
            ))
        }
        "wait-enable-error" => {
            let message = "injected raw-enable failure after mode change";
            expected_terminal_error = Some((io::ErrorKind::Interrupted, None, message.to_owned()));
            Some(author_wait::inject_terminal_operations_for_tests(
                None,
                Some(Box::new(move || {
                    // Model an enable failure after partial application. The
                    // production guard must restore the actual prior termios.
                    crossterm::terminal::enable_raw_mode()?;
                    Err(io::Error::new(io::ErrorKind::Interrupted, message))
                })),
            ))
        }
        _ => None,
    };
    if scenario == "pending-raw" {
        crossterm::terminal::enable_raw_mode().unwrap();
    }
    let before = terminal_flags();
    let result = collect_init_input(Some("directory-default"), &session, &preparation);
    let after = terminal_flags();
    if let Some((kind, code, message)) = expected_terminal_error {
        let error = result.as_ref().err().expect("terminal operation must fail");
        let context = error
            .get_ref()
            .unwrap()
            .downcast_ref::<CliIoError>()
            .unwrap();
        let CliIoError::Input { source } = context else {
            panic!("expected an input failure with its original terminal cause")
        };
        assert_eq!(source.kind(), kind);
        assert_eq!(source.raw_os_error(), code);
        assert_eq!(source.to_string(), message);
        assert!(!session.cancelled.load(Ordering::Relaxed));
        assert!(!crossterm::terminal::is_raw_mode_enabled().unwrap());
        assert_eq!(before, after, "failed operation did not restore termios");
    }
    if scenario == "pending-raw" {
        assert!(crossterm::terminal::is_raw_mode_enabled().unwrap());
        crossterm::terminal::disable_raw_mode().unwrap();
    }
    fs::write(
        root.join("terminal-settings"),
        format!("before: {before:?}\nafter: {after:?}"),
    )
    .unwrap();
    fs::write(
        root.join("restored"),
        if before == after { "yes" } else { "no" },
    )
    .unwrap();
    drop(preparation);
    if matches!(
        scenario.as_str(),
        "process" | "wait-error" | "wait-interrupted" | "wait-write-error" | "wait-enable-error"
    ) {
        // The runner releases its process reservation before fixture-only marker
        // writes. Acknowledge those writes before exiting the test process, rather
        // than race them against process::exit. Production cleanup is unchanged.
        process_finished
            .recv_timeout(Duration::from_secs(1))
            .expect("fixture process cleanup acknowledgement");
    }
    match result {
        Ok(input) => fs::write(
            root.join("result"),
            serde_json::to_vec(&serde_json::json!({
                "name": input.metadata.name, "author": input.metadata.author,
                "description": input.metadata.description, "format": input.format.extension(),
            }))
            .unwrap(),
        )
        .unwrap(),
        Err(error) => {
            fs::write(
                root.join("error"),
                serde_json::to_vec(&serde_json::json!({
                    "reported": is_reported_cancellation(&error), "message": error.to_string(),
                }))
                .unwrap(),
            )
            .unwrap();
            if !is_reported_cancellation(&error) {
                writeln!(
                    io::stderr().lock(),
                    "{}",
                    presentation.diagnostic(
                        crate::presentation::Severity::Error,
                        &crate::diagnostics::error_message(&error),
                    )
                )
                .unwrap();
            }
            drop(session);
            // Match the production failure outcome without a second libtest panic
            // printing the cancellation text again.
            std::process::exit(21);
        }
    }
}

/// Known-ready setup is deliberately inside run_in's guarded start closure.
/// The real collector/clock variant tests wiring, not first-prompt performance.
fn pipeline_driver(root: &Path, scenario: &str) {
    use clap::Parser;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::time::{SystemTime, UNIX_EPOCH};

    let absolute = UNIX_EPOCH
        + Duration::from_nanos(
            std::env::var("HYDRAGEN_AUTHOR_DRIVER_UNTIL")
                .unwrap()
                .parse()
                .unwrap(),
        );
    let deadline = Instant::now()
        + absolute
            .duration_since(SystemTime::now())
            .unwrap_or_default();
    let work_until = deadline - PIPELINE_CLEANUP;
    let probe = RefCell::new(None);
    // stdout is a file only to separate libtest's own output. Supply the
    // reviewed terminal presentation explicitly for this controlled PTY;
    // release-executable tests still own actual stream/mode detection.
    let basic = std::env::var("TERM").as_deref() == Ok("dumb");
    let presentation = Presentation {
        basic,
        decorated: !basic
            && std::env::var("CLICOLOR").as_deref() == Ok("1")
            && std::env::var_os("NO_COLOR").is_none(),
    };
    presentation.configure();
    let before = terminal_flags();
    io::stdout().flush().unwrap();
    let stdout_before = fs::metadata(root.join("stdout")).unwrap().len();
    // Catch outside the scope that owns Preparation, including setup assertions:
    // its ordinary Drop closes publication and cancels reserved processes first.
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        crate::run_in(
            crate::Cli::try_parse_from(["hydragen", "init"]).unwrap(),
            root,
            presentation,
            |flags, non_interactive| {
                assert!(!flags && !non_interactive);
                Mode::Guided
            },
            |directory| {
                assert!(Instant::now() < work_until, "pipeline setup watchdog");
                let now = Instant::now();
                let clock: testing::Clock = Arc::new(move || now);
                let preparation = if scenario.starts_with("pipeline-real-") {
                    testing::start_real(directory, clock)?
                } else if scenario.starts_with("pipeline-setup-") {
                    let marker = root.join("pipeline-source-started");
                    let control = root.join("pipeline-source-control");
                    testing::start(
                        clock,
                        [
                            Box::new(move |publisher| {
                                let mut command = std::process::Command::new("/bin/sh");
                                command
                                    .args([
                                        "-c",
                                        // The temporary RDWR descriptor makes
                                        // acquisition safe even if the parent
                                        // closed before spawn. Close its writer
                                        // before publishing the complete PID.
                                        "exec 3<>\"$2\"; exec 4<\"$2\"; exec 3>&-; printf '%s\\n' $$ > \"$1\"; read -r release <&4",
                                        "pipeline-source",
                                    ])
                                    .arg(marker)
                                    .arg(control);
                                publisher.run(command);
                                Ok(())
                            }),
                            Box::new(|_| Ok(())),
                        ],
                    )?
                } else {
                    let unicode = scenario == "pipeline-unicode";
                    testing::start(
                        clock,
                        [
                            Box::new(move |publisher| publish_pipeline(publisher, unicode)),
                            Box::new(|_| Ok(())),
                        ],
                    )?
                };
                // Save BEFORE any readiness/scenario assertion can unwind.
                *probe.borrow_mut() = Some(testing::completion_probe(&preparation));
                loop {
                    let source_ready = !scenario.starts_with("pipeline-setup-")
                        || pipeline_source_pid(root)?.is_some();
                    if source_ready {
                        if scenario == "pipeline-setup-error" {
                            return Err(io::Error::other("injected ready-setup error"));
                        }
                        assert_ne!(
                            scenario, "pipeline-setup-panic",
                            "injected ready-setup panic"
                        );
                    }
                    if preparation.status() != Status::Pending && source_ready {
                        break;
                    }
                    if Instant::now() >= work_until {
                        return Err(io::Error::new(
                            io::ErrorKind::TimedOut,
                            "known-ready source setup exceeded the shared driver watchdog",
                        ));
                    }
                    thread::yield_now();
                }
                if scenario == "pipeline-setup-control-eof" {
                    return Err(io::Error::other("injected control-EOF setup exit"));
                }
                if scenario == "pipeline-setup-control-preclosed" {
                    return Err(io::Error::other("injected preclosed-control setup exit"));
                }
                assert_eq!(preparation.status(), Status::Ready);
                if scenario.starts_with("pipeline-real-") {
                    let calls = fs::read_to_string(
                        std::env::var_os("HYDRAGEN_AUTHOR_DRIVER_GIT_CALLS").unwrap(),
                    )?;
                    assert_git_milestones(
                        &calls,
                        scenario != "pipeline-real-neutral-early-refusal",
                    );
                }
                let choices = testing::ready_choices(&preparation)?;
                assert_pipeline_evidence(&choices, scenario);
                assert!(Instant::now() < work_until, "ready evidence watchdog");
                Ok(preparation)
            },
            collect_init_input,
        )
        .map_err(|error| error.to_string())
    }));
    let primary = match outcome {
        Ok(Ok(())) => None,
        Ok(Err(error)) => Some(error),
        Err(panic) => Some(
            panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| panic.downcast_ref::<&str>().map(|text| (*text).into()))
                .unwrap_or_else(|| "pipeline panicked with a non-string payload".into()),
        ),
    };
    let after = terminal_flags();
    fs::write(
        root.join("terminal-settings"),
        format!("before: {before:?}\nafter: {after:?}"),
    )
    .unwrap();
    fs::write(
        root.join("restored"),
        if before == after { "yes" } else { "no" },
    )
    .unwrap();

    let cleanup = probe.borrow().as_ref().map(|probe| {
        loop {
            let state = probe.state();
            if (state.closed && state.completed_lanes == 2 && state.reserved_processes == 0)
                || Instant::now() >= deadline
            {
                break state;
            }
            thread::yield_now();
        }
    });
    let acknowledged = cleanup.is_some_and(|state| {
        state.closed && state.completed_lanes == 2 && state.reserved_processes == 0
    });
    fs::write(
        root.join("cleanup"),
        serde_json::to_vec(&serde_json::json!({
            "acknowledged": acknowledged,
            "closed": cleanup.map(|state| state.closed),
            "completed_lanes": cleanup.map(|state| state.completed_lanes),
            "reserved_processes": cleanup.map(|state| state.reserved_processes),
            "fatal": cleanup.map(|state| state.fatal),
        }))
        .unwrap(),
    )
    .unwrap();
    io::stdout().flush().unwrap();
    let stdout_added = fs::metadata(root.join("stdout")).unwrap().len() - stdout_before;
    if primary.is_some() || !acknowledged || stdout_added != 0 {
        // Do not replace the primary setup/interaction error with cleanup status.
        let message = format!(
            "primary: {primary:?}; cleanup: {cleanup:?}; stdout bytes added: {stdout_added}"
        );
        fs::write(root.join("pipeline-error"), &message).unwrap();
        eprintln!("{message}");
        std::process::exit(21);
    }
    fs::write(root.join("pipeline-result"), b"ok").unwrap();
}

fn publish_pipeline(
    publisher: &testing::Publisher<'_>,
    unicode: bool,
) -> Result<(), schema::Error> {
    let publish = |name: &str, source| {
        assert!(publisher.publish_contacts(name, source, &[])?);
        Ok::<_, schema::Error>(())
    };
    if unicode {
        publish(
            "A company-like project name",
            Source::Project {
                file: ProjectFile::PackageJson,
                index: 0,
            },
        )?;
    }
    publish(DEFAULT_AUTHOR, Source::GitAuthorEnvironment)?;
    publish(
        "Fixture GitHub person",
        Source::GithubProfile {
            host: "github.com".into(),
            login: "fixture-person".into(),
        },
    )?;
    if unicode {
        for (name, login) in [
            (DEFAULT_AUTHOR, "same-name-org"),
            ("Membership-only name", "only-org"),
        ] {
            publish(
                name,
                Source::GithubOrganization {
                    host: "github.com".into(),
                    login: login.into(),
                },
            )?;
        }
    } else {
        publish(
            "Context organisation",
            Source::GithubOrganization {
                host: "github.com".into(),
                login: "context-org".into(),
            },
        )?;
        for index in 0..32 {
            publish(
                &format!("Z organisation {index:02}"),
                Source::GithubOrganization {
                    host: "github.com".into(),
                    login: format!("org-{index:02}"),
                },
            )?;
        }
        assert!(publisher.corroborate_origin("github.com", "context-org"));
    }
    Ok(())
}

fn assert_pipeline_evidence(choices: &[Choice], scenario: &str) {
    let choice = |name: &str| {
        choices
            .iter()
            .find(|choice| choice.name == name)
            .unwrap_or_else(|| panic!("missing required ready author {name:?}: {choices:?}"))
    };
    let git = choice(DEFAULT_AUTHOR);
    assert!(git.eligible);
    let profile = choice("Fixture GitHub person");
    assert!(profile.eligible);
    assert_eq!(profile.summary, "GitHub");
    assert_eq!(profile.hint, "GitHub profile fixture-person");
    if scenario == "pipeline-unicode" {
        assert_eq!(choices.len(), 4);
        assert_eq!(choices[0].name, "A company-like project name");
        assert_eq!(choices[0].summary, "project metadata");
        assert_eq!(git.summary, "Git and GitHub organisation");
        assert_eq!(git.records.len(), 2);
        assert!(git.hint.contains("GIT_AUTHOR_NAME"));
        assert!(git.hint.contains("GitHub organisation same-name-org"));
        assert_eq!(
            choice("Membership-only name").summary,
            "GitHub organisation"
        );
        assert!(!choice("Membership-only name").eligible);
        return;
    }
    let neutral = scenario.starts_with("pipeline-real-neutral-");
    let organisation = choice("Context organisation");
    assert_eq!(organisation.eligible, !neutral);
    assert_eq!(
        organisation.summary,
        if neutral {
            "GitHub organisation"
        } else {
            "GitHub organisation and GitHub remote"
        }
    );
    assert_eq!(git.hint, "GIT_AUTHOR_NAME");
    assert_eq!(organisation.records.len(), 1);
    assert_eq!(
        organisation.hint,
        if neutral {
            "GitHub organisation context-org"
        } else {
            "GitHub organisation context-org and GitHub origin association"
        }
    );
    assert_eq!(
        choices[0].name,
        if neutral {
            DEFAULT_AUTHOR
        } else {
            "Context organisation"
        }
    );
    let memberships: Vec<_> = choices
        .iter()
        .filter(|choice| choice.kind == crate::author_discovery::AuthorProvenanceKind::Organisation)
        .collect();
    assert_eq!(memberships.len(), if neutral { 2 } else { 33 });
    for other in memberships {
        if other.name != "Context organisation" {
            assert!(!other.eligible);
            assert_eq!(other.summary, "GitHub organisation");
        }
    }
    if neutral {
        choice("Z unrelated organisation");
        assert!(
            choices
                .iter()
                .all(|choice| !choice.summary.contains("GitHub remote"))
        );
        assert_eq!(git.summary, "Git");
    } else {
        for index in 0..32 {
            choice(&format!("Z organisation {index:02}"));
        }
    }
}

fn terminal_flags() -> (
    libc::tcflag_t,
    libc::tcflag_t,
    libc::tcflag_t,
    libc::tcflag_t,
    Vec<libc::cc_t>,
) {
    let mut settings = std::mem::MaybeUninit::<libc::termios>::uninit();
    // SAFETY: stdin is the fixture's live PTY; tcgetattr initializes the output
    // on success and we check that result before reading it.
    assert_eq!(
        unsafe { libc::tcgetattr(libc::STDIN_FILENO, settings.as_mut_ptr()) },
        0
    );
    let settings = unsafe { settings.assume_init() };
    (
        settings.c_iflag,
        settings.c_oflag,
        settings.c_cflag,
        // macOS marks queued input for reprocessing when console restores
        // canonical mode. PENDIN is kernel queue bookkeeping, not a changed
        // terminal setting; compare all configurable mode bits and controls.
        settings.c_lflag & !libc::PENDIN,
        settings.c_cc.to_vec(),
    )
}

enum Event {
    Data(Vec<u8>),
    Closed,
}

struct TerminalDriver {
    _lock: MutexGuard<'static, ()>,
    root: TempDir,
    child: Box<dyn Child + Send + Sync>,
    master: Box<dyn portable_pty::MasterPty + Send>,
    writer: Option<Box<dyn Write + Send>>,
    events: Receiver<Event>,
    reader: Option<JoinHandle<()>>,
    output: Vec<u8>,
    closed: bool,
    exited: bool,
    // Only complete-init fixtures have a single whole-driver wall-clock bound.
    // Existing latency/cancellation fixtures retain their original timing.
    pipeline_deadline: Option<Instant>,
    identity: Option<IdentityFixture>,
    // Only new held-source fixtures use this capability. No inherited writer,
    // PID signal or process-group guess is needed to release their builtin read.
    source_control: Option<fs::File>,
    pipeline_cancelled: bool,
    pipeline_forced: bool,
}

impl TerminalDriver {
    fn new(scenario: &str) -> Self {
        Self::with_term(scenario, "xterm-256color")
    }

    fn with_term(scenario: &str, term: &str) -> Self {
        Self::spawn(
            scenario,
            term,
            110,
            24,
            false,
            tempfile::tempdir().unwrap(),
            None,
        )
    }

    fn pipeline(
        scenario: &str,
        term: &str,
        cols: u16,
        rows: u16,
        origins: Option<&[&str]>,
    ) -> Self {
        let root = tempfile::tempdir().unwrap();
        let identity = origins.map(|origins| {
            let identity = pipeline_identity(scenario.starts_with("pipeline-real-neutral-"));
            identity.repository(root.path(), origins);
            if scenario.starts_with("pipeline-real-neutral-") {
                identity.git_config(
                    root.path(),
                    "remote.upstream.url",
                    "https://github.com/context-org/upstream-not-for-display.git",
                );
                identity.git_config(
                    root.path(),
                    "remote.origin.pushurl",
                    "https://github.com/context-org/push-only-not-for-display.git",
                );
            }
            identity
        });
        Self::spawn(
            scenario,
            term,
            cols,
            rows,
            scenario != "pipeline-unicode",
            root,
            identity,
        )
    }

    fn spawn(
        scenario: &str,
        term: &str,
        cols: u16,
        rows: u16,
        colour: bool,
        root: TempDir,
        identity: Option<IdentityFixture>,
    ) -> Self {
        let lock = TERMINAL.lock().unwrap_or_else(|error| error.into_inner());
        let mut source_control = scenario.starts_with("pipeline-setup-").then(|| {
            use std::os::unix::fs::OpenOptionsExt;
            let path = root.path().join("pipeline-source-control");
            let native = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
            // SAFETY: this new FIFO is confined to the owned temporary directory.
            assert_eq!(unsafe { libc::mkfifo(native.as_ptr(), 0o600) }, 0);
            fs::OpenOptions::new()
                .read(true)
                .write(true)
                .custom_flags(libc::O_CLOEXEC)
                .open(path)
                .unwrap()
        });
        if scenario == "pipeline-setup-control-preclosed" {
            // Deliberately close BEFORE outer spawn/source acquisition, not only
            // after the source has acknowledged its read-only descriptor.
            source_control.take();
        }
        let pair = native_pty_system()
            .openpty(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        let mut command = CommandBuilder::new("/bin/sh");
        if let Some(identity) = &identity {
            identity.apply(&mut command);
            command.env(
                "HYDRAGEN_AUTHOR_DRIVER_GIT_CALLS",
                identity.path().join("git-calls"),
            );
        }
        // Preserve queued editor/cancellation keys between console reads without
        // changing output newline handling. PATH contains no system utilities;
        // run absolute stty before stdout is redirected and before the driver
        // snapshots the exact terminal settings it must later restore.
        command.args([
            "-c",
            "/bin/stty -icanon -echo -isig min 1 time 0 || exit\nexec \"$@\" >\"$DRIVER_STDOUT\"",
            "author-driver",
        ]);
        command.arg(std::env::current_exe().unwrap());
        command.args([
            "--exact",
            "interaction::author_tests::terminal_driver",
            "--ignored",
            "--nocapture",
        ]);
        command.cwd(root.path());
        command.env("HYDRAGEN_AUTHOR_DRIVER_ROOT", root.path());
        command.env("HYDRAGEN_AUTHOR_DRIVER_CASE", scenario);
        command.env("DRIVER_STDOUT", root.path().join("stdout"));
        command.env("TERM", term);
        if colour {
            command.env_remove("NO_COLOR");
            command.env("CLICOLOR", "1");
            command.env("CLICOLOR_FORCE", "1");
        } else {
            command.env("NO_COLOR", "1");
            command.env("CLICOLOR", "0");
            command.env_remove("CLICOLOR_FORCE");
        }
        command.env_remove("CI");
        // Typed fixtures reach no real collectors. Real fixtures clear the whole
        // environment using the same isolation as release-executable tests.
        if identity.is_none() {
            command.env("HOME", root.path());
            command.env("PATH", root.path());
        }
        for name in [
            "GH_TOKEN",
            "GITHUB_TOKEN",
            "GH_ENTERPRISE_TOKEN",
            "GITHUB_ENTERPRISE_TOKEN",
            "GH_HOST",
        ] {
            command.env_remove(name);
        }
        let writer = pair.master.take_writer().unwrap();
        let mut reader = pair.master.try_clone_reader().unwrap();
        let (send, events) = mpsc::channel();
        let reader_thread = thread::spawn(move || {
            let mut bytes = [0; 4096];
            while let Ok(count) = reader.read(&mut bytes) {
                if count == 0 {
                    break;
                }
                if send.send(Event::Data(bytes[..count].to_vec())).is_err() {
                    return;
                }
            }
            let _ = send.send(Event::Closed);
        });
        // Fixture repository/gate construction is setup, before this one bound.
        // Share its absolute end with the child; readiness never resets it.
        let pipeline_deadline = scenario.starts_with("pipeline-").then(|| {
            use std::time::{SystemTime, UNIX_EPOCH};
            command.env(
                "HYDRAGEN_AUTHOR_DRIVER_UNTIL",
                (SystemTime::now() + TIMEOUT)
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
                    .to_string(),
            );
            Instant::now() + TIMEOUT
        });
        let child = pair.slave.spawn_command(command).unwrap();
        drop(pair.slave);
        Self {
            _lock: lock,
            root,
            child,
            master: pair.master,
            writer: Some(writer),
            events,
            reader: Some(reader_thread),
            output: Vec::new(),
            closed: false,
            exited: false,
            pipeline_deadline,
            identity,
            source_control,
            pipeline_cancelled: false,
            pipeline_forced: false,
        }
    }

    fn work_until(&self) -> Instant {
        self.pipeline_deadline
            .map_or_else(|| Instant::now() + TIMEOUT, |end| end - PIPELINE_CLEANUP)
    }

    fn receive(&mut self) {
        match self.events.recv_timeout(Duration::from_millis(10)) {
            Ok(Event::Data(bytes)) => self.output.extend(bytes),
            Ok(Event::Closed) => self.closed = true,
            Err(_) => {}
        }
    }

    fn text(&self) -> String {
        console::strip_ansi_codes(&String::from_utf8_lossy(&self.output)).replace('\r', "")
    }

    fn wait(&mut self, text: &str) {
        let until = self.work_until();
        while !self.text().contains(text) {
            assert!(
                Instant::now() < until,
                "waiting for {text:?}: {}",
                self.text()
            );
            self.receive();
        }
    }

    fn file(&mut self, name: &str) -> String {
        let until = self.work_until();
        loop {
            if let Ok(value) = fs::read_to_string(self.root.path().join(name))
                && !value.is_empty()
            {
                return value;
            }
            assert!(
                Instant::now() < until,
                "waiting for file {name}: {}",
                self.text()
            );
            self.receive();
        }
    }

    fn signal(&self, name: &str, value: &str) {
        let staging = self.root.path().join(format!("{name}.tmp"));
        fs::write(&staging, value).unwrap();
        fs::rename(staging, self.root.path().join(name)).unwrap();
    }

    fn send(&mut self, bytes: &[u8]) {
        let writer = self.writer.as_mut().unwrap();
        writer.write_all(bytes).unwrap();
        writer.flush().unwrap();
    }

    fn enter_name(&mut self) {
        self.wait("directory-default");
        assert!(!self.text().contains("Finding author suggestions"));
        self.send(b"\r");
    }

    fn custom(&mut self) {
        self.wait("Enter another author");
        self.send(b"\x1b[B");
        self.wait("● Enter another author");
        let offset = self.output.len();
        self.send(b"\r");
        self.wait_text_author(offset);
    }

    fn wait_text_author(&mut self, offset: usize) {
        let until = Instant::now() + TIMEOUT;
        while !console::strip_ansi_codes(&String::from_utf8_lossy(&self.output[offset..]))
            .replace('\r', "")
            .contains("◆  Author (optional)\n│   \n")
        {
            assert!(
                Instant::now() < until,
                "waiting for fresh Author text prompt: {}",
                self.text()
            );
            self.receive();
        }
    }

    fn frame_since(&mut self, offset: usize, field: &str) -> String {
        let until = self.work_until();
        loop {
            let fresh = console::strip_ansi_codes(&String::from_utf8_lossy(&self.output[offset..]))
                .replace('\r', "");
            if let Some((_, frame)) = fresh.rsplit_once(&format!("◆  {field} (optional)\n"))
                && frame.lines().any(|line| line.starts_with("└  "))
            {
                return frame.into();
            }
            assert!(Instant::now() < until, "fresh {field}: {}", self.text());
            self.receive();
        }
    }

    fn submit_to(&mut self, answer: &[u8], next: &str) -> String {
        let offset = self.output.len();
        self.send(answer);
        self.frame_since(offset, next)
    }

    fn contact_action(&mut self, field: &str, label: &str) -> usize {
        let mut frame = self.frame_since(0, field);
        for _ in 0..32 {
            let selected = frame
                .lines()
                .find(|line| line.starts_with("│  ● "))
                .expect("contact selector");
            if selected == format!("│  ● {label}") {
                let offset = self.output.len();
                self.send(b"\r");
                return offset;
            }
            let offset = self.output.len();
            self.send(b"\x1b[B");
            frame = self.frame_since(offset, field);
        }
        panic!("missing {label}: {frame}");
    }

    fn author_frame(&mut self) -> String {
        self.frame_since(0, "Author")
    }

    fn focus_author(&mut self, label: &str, action: bool) -> String {
        let mut frame = self.author_frame();
        let mut upwards = false;
        for _ in 0..128 {
            let (selected, candidate) = focused_author(&frame);
            if selected == label && candidate != action {
                return frame;
            }
            if selected == "Skip" && !candidate {
                upwards = true;
            }
            let offset = self.output.len();
            self.send(if upwards { b"\x1b[A" } else { b"\x1b[B" });
            frame = self.frame_since(offset, "Author");
        }
        panic!("Could not select author {label:?}: {frame}");
    }

    fn no_layer_manifests(&self) {
        for format in LayerManifestFormat::ALL {
            assert!(
                fs::symlink_metadata(self.root.path().join(format.filename())).is_err(),
                "premature layer manifest: {}",
                format.filename()
            );
        }
    }

    fn pipeline_name(&mut self) -> String {
        self.wait("Name");
        self.no_layer_manifests();
        self.send(b"example\r");
        self.author_frame()
    }

    fn finish_pipeline(&mut self) -> serde_json::Value {
        self.omit_contacts();
        self.no_layer_manifests();
        self.send(b"\r");
        self.wait("Layer manifest format");
        self.wait("jsonc");
        self.no_layer_manifests();
        self.send(b"\r");
        let status = self.finish();
        let error = fs::read_to_string(self.root.path().join("pipeline-error")).unwrap_or_default();
        assert!(!self.pipeline_forced, "forced outer termination: {error}");
        assert!(status.success(), "{status:?}: {error}\n{}", self.text());
        assert_eq!(self.file("pipeline-result"), "ok");
        let cleanup: serde_json::Value = serde_json::from_str(&self.file("cleanup")).unwrap();
        assert_eq!(
            cleanup,
            serde_json::json!({
                "acknowledged": true, "closed": true, "completed_lanes": 2,
                "reserved_processes": 0, "fatal": false,
            })
        );
        let text = self.text();
        let completion = "Layer initialised, layer manifest created at: layer.yaml";
        assert_eq!(text.matches(completion).count(), 1, "{text}");
        assert_eq!(text.matches("Layer initialised").count(), 1, "{text}");
        let line = text.lines().find(|line| line.contains(completion)).unwrap();
        assert!(
            !line.contains(&self.root.path().display().to_string()),
            "{line}"
        );
        assert!(!text.contains("Initialised layer:"), "{text}");
        // Decode independently, not with the production layer manifest loader.
        let bytes = fs::read_to_string(self.root.path().join("layer.yaml")).unwrap();
        assert!(bytes.ends_with('\n'));
        let document = serde_saphyr::from_str(&bytes).unwrap();
        schema::validate(&document).unwrap();
        document
    }

    fn finish(&mut self) -> ExitStatus {
        let until = self
            .pipeline_deadline
            .unwrap_or_else(|| Instant::now() + TIMEOUT);
        let status = loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                break status;
            }
            if let Some(deadline) = self.pipeline_deadline {
                if Instant::now() >= deadline - PIPELINE_CLEANUP {
                    self.request_pipeline_cancel();
                }
                if Instant::now() >= deadline - PIPELINE_CLEANUP / 2 {
                    self.force_pipeline_exit();
                }
            }
            assert!(
                Instant::now() < until,
                "driver exit timeout: {}",
                self.text()
            );
            self.receive();
        };
        self.exited = true;
        self.writer.take();
        while !self.closed && Instant::now() < until {
            self.receive();
        }
        if self.reader.as_ref().is_some_and(JoinHandle::is_finished) {
            self.reader.take().unwrap().join().unwrap();
        }
        assert!(
            !self.pipeline_forced,
            "driver exit stalled past the shared work cutoff; forced outer termination is not cleanup acknowledgement: {}",
            self.text()
        );
        assert_eq!(
            self.file("restored"),
            "yes",
            "terminal modes changed: {}",
            self.file("terminal-settings")
        );
        if self.pipeline_deadline.is_none() {
            for format in LayerManifestFormat::ALL {
                assert!(!self.root.path().join(format.filename()).exists());
            }
        }
        status
    }

    fn request_pipeline_cancel(&mut self) {
        if !self.pipeline_cancelled {
            self.pipeline_cancelled = true;
            if let Some(writer) = &mut self.writer
                && let Err(error) = writer.write_all(b"\x03").and_then(|()| writer.flush())
            {
                eprintln!("pipeline cancellation input failed: {error}");
            }
        }
    }

    fn force_pipeline_exit(&mut self) {
        if !self.pipeline_forced {
            self.pipeline_forced = true;
            // Release the new fixture's source even if the outer owner cannot
            // unwind. Closing a capability cannot target a reused PID/group.
            self.source_control.take();
            // Called only while this owned child has NOT been reaped. Reserve
            // the remaining half-second for direct-child reaping/observation.
            if let Err(error) = self.child.kill() {
                eprintln!("pipeline forced outer termination failed: {error}");
            }
        }
    }

    fn assert_source_disappeared(&mut self, pid: i32) {
        let deadline = self.pipeline_deadline.expect("pipeline deadline");
        loop {
            // Observation only: never use signal 0 to infer signalling authority.
            if fixture_source_gone(pid).unwrap() {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "fixture source {pid} survived cleanup"
            );
            self.receive();
        }
    }

    fn source_pid(&mut self) -> i32 {
        let until = self.work_until();
        loop {
            if let Some(pid) = pipeline_source_pid(self.root.path()).unwrap() {
                return pid;
            }
            assert!(
                Instant::now() < until,
                "waiting for a complete source PID record"
            );
            self.receive();
        }
    }

    fn complete(&mut self) -> serde_json::Value {
        self.omit_contacts();
        self.send(b"\r");
        self.wait("jsonc");
        self.send(b"\r");
        assert!(self.finish().success(), "{}", self.text());
        serde_json::from_str(&self.file("result")).unwrap()
    }

    fn omit_contacts(&mut self) {
        let until = self.work_until();
        let mut offset = 0;
        loop {
            let fresh = console::strip_ansi_codes(&String::from_utf8_lossy(&self.output[offset..]))
                .replace('\r', "");
            if let Some((_, frame)) = fresh.rsplit_once("◆  ") {
                let field = frame.lines().next().unwrap_or("");
                if field == "Description (optional)" {
                    return;
                }
                if matches!(field, "Author email (optional)" | "Author URL (optional)")
                    && frame.lines().any(|line| line == "└  ")
                {
                    offset = self.output.len();
                    let selected = frame.lines().find(|line| line.starts_with("│  ● "));
                    self.send(if selected.is_some_and(|line| line != "│  ● Skip") {
                        b"\x1b[B"
                    } else {
                        b"\r"
                    });
                    continue;
                }
            }
            assert!(Instant::now() < until, "contact omission: {}", self.text());
            self.receive();
        }
    }

    fn cancellation(&mut self, key: &[u8]) {
        // The preamble's baseline preserves Ctrl-C even between console reads.
        // Check the expected input flags; this does not prove a read is blocked.
        let until = Instant::now() + TIMEOUT;
        loop {
            let mut settings = std::mem::MaybeUninit::<libc::termios>::uninit();
            let fd = self.master.as_raw_fd().unwrap();
            assert_eq!(unsafe { libc::tcgetattr(fd, settings.as_mut_ptr()) }, 0);
            let settings = unsafe { settings.assume_init() };
            if settings.c_lflag & (libc::ICANON | libc::ISIG) == 0 {
                break;
            }
            assert!(
                Instant::now() < until,
                "terminal never acquired key-preserving input flags"
            );
            self.receive();
        }
        self.send(key);
        assert!(!self.finish().success());
        assert!(!self.root.path().join("result").exists());
        let error: serde_json::Value = serde_json::from_str(&self.file("error")).unwrap();
        assert_eq!(error["reported"], true, "{error}");
        assert_eq!(
            self.text()
                .matches("Layer initialisation cancelled. No files were changed.")
                .count(),
            1,
            "{}",
            self.text()
        );
        assert!(!self.text().contains("Description"));
    }
}

impl Drop for TerminalDriver {
    fn drop(&mut self) {
        if let Some(deadline) = self.pipeline_deadline {
            if !self.exited {
                // Give the real collector stack its normal cancellation/drop
                // path inside the RESERVED part of the original six seconds.
                self.request_pipeline_cancel();
                while Instant::now() < deadline {
                    if self.child.try_wait().ok().flatten().is_some() {
                        self.exited = true;
                        break;
                    }
                    if Instant::now() >= deadline - PIPELINE_CLEANUP / 2 {
                        self.force_pipeline_exit();
                    }
                    self.receive();
                }
                if !self.exited {
                    eprintln!(
                        "pipeline outer child did not acknowledge reaping before its deadline"
                    );
                }
            }
            self.source_control.take();
            // EOF is the failure guard, not acknowledgement. Observe whether
            // the held source actually disappeared within the SAME deadline.
            if self.root.path().join("pipeline-source-control").exists() {
                loop {
                    match pipeline_source_pid(self.root.path()) {
                        Ok(Some(pid)) => {
                            while matches!(fixture_source_gone(pid), Ok(false))
                                && Instant::now() < deadline
                            {
                                self.receive();
                            }
                            if !matches!(fixture_source_gone(pid), Ok(true)) {
                                eprintln!(
                                    "pipeline fixture source {pid} disappearance not acknowledged"
                                );
                            }
                            break;
                        }
                        Ok(None) if Instant::now() < deadline => self.receive(),
                        Ok(None) => {
                            eprintln!("pipeline fixture source PID record remained incomplete");
                            break;
                        }
                        Err(error) => {
                            eprintln!("pipeline fixture source PID record failed: {error}");
                            break;
                        }
                    }
                }
            }
            self.writer.take();
            if self.reader.as_ref().is_some_and(JoinHandle::is_finished) {
                let _ = self.reader.take().unwrap().join();
            }
            let acknowledgement = fs::read_to_string(self.root.path().join("cleanup"));
            if self.pipeline_forced
                || !acknowledgement.as_ref().ok().is_some_and(|text| {
                    serde_json::from_str::<serde_json::Value>(text)
                        .ok()
                        .is_some_and(|state| state["acknowledged"] == true)
                })
            {
                // Preserve the unwinding assertion and separately expose missing
                // acknowledgement; killing the outer child is not cleanup proof.
                eprintln!(
                    "pipeline cleanup not acknowledged (forced outer termination: {}): {acknowledgement:?}",
                    self.pipeline_forced
                );
            }
            return;
        }
        if !self.exited {
            let _ = self.child.kill();
            let until = Instant::now() + Duration::from_secs(1);
            while Instant::now() < until {
                if self.child.try_wait().ok().flatten().is_some() {
                    break;
                }
                thread::sleep(Duration::from_millis(5));
            }
        }
        // A failed assertion must not strand the fixture's fake source process.
        if !self.root.path().join("process-finished").exists()
            && let Ok(pid) = fs::read_to_string(self.root.path().join("pid"))
            && let Ok(pid) = pid.parse::<i32>()
        {
            unsafe {
                libc::kill(pid, libc::SIGKILL);
            }
        }
        self.writer.take();
        if self.reader.as_ref().is_some_and(JoinHandle::is_finished) {
            let _ = self.reader.take().unwrap().join();
        }
    }
}

fn focused_author(frame: &str) -> (&str, bool) {
    let item = frame
        .lines()
        .find_map(|line| line.strip_prefix("│  ● "))
        .expect("Author must be a native selector");
    match item.rsplit_once(" (") {
        Some((name, hint)) if hint.ends_with(')') => (name, true),
        _ => (item, false),
    }
}

/// The newline is the publication boundary. A positive digit prefix without it
/// is still pending, never a PID that either side may treat as acknowledged.
fn pipeline_source_pid(root: &Path) -> io::Result<Option<i32>> {
    let file = match fs::File::open(root.join("pipeline-source-started")) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut bytes = Vec::new();
    file.take(33).read_to_end(&mut bytes)?;
    let malformed = || io::Error::other("source PID record must be a positive integer and newline");
    if bytes.len() > 32 {
        return Err(io::Error::other("source PID record exceeded 32 bytes"));
    }
    let Some(digits) = bytes.strip_suffix(b"\n") else {
        return if bytes.contains(&b'\n') {
            Err(malformed())
        } else {
            Ok(None)
        };
    };
    if !matches!(digits.first(), Some(b'1'..=b'9')) || !digits.iter().all(u8::is_ascii_digit) {
        return Err(malformed());
    }
    let pid = std::str::from_utf8(digits)
        .map_err(|_| malformed())?
        .parse::<i32>()
        .map_err(|_| malformed())?;
    Ok(Some(pid))
}

#[test]
fn pipeline_source_pid_requires_a_complete_bounded_positive_record() {
    let root = tempfile::tempdir().unwrap();
    let marker = root.path().join("pipeline-source-started");
    assert_eq!(pipeline_source_pid(root.path()).unwrap(), None);
    for partial in ["", "1", "12", "123"] {
        fs::write(&marker, partial).unwrap();
        assert_eq!(pipeline_source_pid(root.path()).unwrap(), None);
    }
    fs::write(&marker, "123\n").unwrap();
    assert_eq!(pipeline_source_pid(root.path()).unwrap(), Some(123));
    for malformed in [
        "\n",
        "0\n",
        "-1\n",
        "+1\n",
        "01\n",
        "1 \n",
        "1\n2",
        "1\n2\n",
        "2147483648\n",
    ] {
        fs::write(&marker, malformed).unwrap();
        assert!(pipeline_source_pid(root.path()).is_err(), "{malformed:?}");
    }
    fs::write(&marker, "1".repeat(33)).unwrap();
    assert!(pipeline_source_pid(root.path()).is_err());
}

fn fixture_source_gone(pid: i32) -> io::Result<bool> {
    if pid <= 0 {
        return Err(io::Error::other("fixture source PID must be positive"));
    }
    // Used ONLY for observation; ownership comes from the FIFO/child handles.
    if unsafe { libc::kill(pid, 0) } == 0 {
        return Ok(false);
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() == Some(libc::ESRCH) {
        Ok(true)
    } else {
        Err(error)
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

fn pipeline_identity(neutral: bool) -> IdentityFixture {
    use serde_json::json;
    let identity = IdentityFixture::new().with_github_host("github.com");
    let organisations = if neutral {
        json!([
            {"name":"Context organisation","login":"context-org","email":"team@example.invalid",
             "websiteUrl":"https://team.example.invalid","url":"https://github.com/context-org"},
            {"name":"Z unrelated organisation","login":"unrelated-org"}
        ])
    } else {
        let mut organisations = vec![json!({"name":"Context organisation","login":"context-org"})];
        organisations.extend((0..32).map(|index| {
            json!({"name":format!("Z organisation {index:02}"),"login":format!("org-{index:02}")})
        }));
        json!(organisations)
    };
    let mut profile = json!({"name":"Fixture GitHub person","login":"fixture-person"});
    if neutral {
        profile["email"] = json!("private-rest@example.invalid");
    }
    identity.github(
        profile,
        json!({"data":{"viewer":{"login":"fixture-person","organizations":{
            "nodes":organisations,"pageInfo":{"hasNextPage":false,"endCursor":null}
        }}}}),
    );
    identity
}

fn assert_context_request_boundary(identity: &IdentityFixture) {
    let calls = identity.calls("gh");
    assert_eq!(calls.lines().count(), 2, "{calls}");
    assert!(
        calls
            .lines()
            .all(|line| line.starts_with("api --hostname github.com ")),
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

fn assert_git_milestones(calls: &str, effective_origin: bool) {
    let mut expected = vec![
        r"config --null --show-scope --show-origin --includes --get-regexp ^(author|user)\.(name|email)$",
        "rev-parse --is-inside-work-tree --is-bare-repository --show-toplevel",
        r"config --null --includes --get-regexp ^(remote\.origin\.url|url\..*\.insteadof)$",
    ];
    if effective_origin {
        expected.push("remote get-url --all origin");
    }
    // Equality proves execution, exact-once ordering and no extra probes. The
    // fixed argument log contains no raw URL/config response or private payload.
    assert_eq!(calls.lines().collect::<Vec<_>>(), expected, "{calls}");
}

#[test]
fn ready_unicode_and_basic_summaries_keep_exact_rows_and_persist_skip() {
    for term in ["xterm-256color", "dumb"] {
        let mut driver = TerminalDriver::pipeline("pipeline-unicode", term, 120, 24, None);
        let initial = driver.pipeline_name();
        for (name, summary) in [
            (DEFAULT_AUTHOR, "Git and GitHub organisation"),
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
            (DEFAULT_AUTHOR, false, "Git and GitHub organisation"),
            ("Fixture GitHub person", false, "GitHub"),
            ("Membership-only name", false, "GitHub organisation"),
            ("Enter another author", true, ""),
            ("Skip", true, ""),
        ] {
            let frame = driver.focus_author(name, action);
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
        driver.send(b"\r");
        assert_eq!(
            driver.finish_pipeline(),
            serde_json::json!({"hydragen":"=0.1.0","name":"example"})
        );
        // Reject EVERY SGR sequence, not merely colour on selected rows. This
        // also rules out all foreground/bold/dim/italic spans checked previously.
        let raw = String::from_utf8_lossy(&driver.output);
        assert!(
            !raw.split("\x1b[").skip(1).any(|part| part
                .find('m')
                .is_some_and(|end| part[..end].chars().all(|c| c.is_ascii_digit() || c == ';'))),
            "{raw}"
        );
    }
}

#[test]
fn ready_promoted_memberships_keep_all_widths_actions_and_persist_last_author() {
    for cols in [40, 60, 80] {
        let mut driver =
            TerminalDriver::pipeline("pipeline-promoted", "xterm-256color", cols, 12, None);
        let initial = driver.pipeline_name();
        assert_eq!(focused_author(&initial), ("Context organisation", true));
        assert_eq!(
            author_detail(&initial),
            "GitHub organisation and GitHub remote"
        );
        for index in 0..32 {
            let label = format!("Z organisation {index:02}");
            let frame = driver.focus_author(&label, false);
            assert_eq!(focused_author(&frame), (label.as_str(), true), "{frame}");
            assert_eq!(author_detail(&frame), "GitHub organisation");
        }
        for label in ["Enter another author", "Skip"] {
            let frame = driver.focus_author(label, true);
            assert_eq!(focused_author(&frame), (label, false));
            assert_eq!(author_detail(&frame), "");
        }
        driver.focus_author("Z organisation 31", false);
        driver.send(b"\r");
        assert_eq!(
            driver.finish_pipeline(),
            serde_json::json!({
                "hydragen":"=0.1.0","name":"example","author":{"name":"Z organisation 31"}
            })
        );
    }
}

#[test]
fn ready_real_neutral_origins_preserve_all_twelve_boundaries_and_written_skip() {
    for (origins, effective_origin) in [
        (vec![], false),
        (
            vec!["git@github.com:fixture-person/personal-fork.git"],
            true,
        ),
        (
            vec![
                "https://github.com/context-org/one.git",
                "https://github.com/context-org/two.git",
            ],
            true,
        ),
        (
            vec!["https://github.com/nonmember-org/repository.git"],
            true,
        ),
        (vec!["git@ssh-alias:context-org/repository.git"], true),
        (
            vec!["https://different.example/context-org/repository.git"],
            true,
        ),
        (
            vec![
                "https://credential-user:credential-password@github.com/context-org/repository.git",
            ],
            false,
        ),
        (
            vec!["https://github.com/context-org/repository.git?secret-query-canary"],
            false,
        ),
        (
            vec!["https://github.com/context-org/../repository.git"],
            false,
        ),
        (
            vec!["https://github.com/context-org/repo%2fsitory.git"],
            false,
        ),
        (vec!["ext::sh -c 'touch executed-remote-canary'"], false),
        (
            vec!["https://github.com/context-org/one.git\nhttps://github.com/context-org/two.git"],
            false,
        ),
    ] {
        let mut driver = TerminalDriver::pipeline(
            if effective_origin {
                "pipeline-real-neutral-effective-origin"
            } else {
                "pipeline-real-neutral-early-refusal"
            },
            "xterm-256color",
            120,
            24,
            Some(&origins),
        );
        let initial = driver.pipeline_name();
        assert_eq!(
            focused_author(&initial),
            (DEFAULT_AUTHOR, true),
            "{origins:?}: {initial}"
        );
        let organisation = driver.focus_author("Context organisation", false);
        assert_eq!(
            author_detail(&organisation),
            "GitHub organisation",
            "{origins:?}: {organisation}"
        );
        driver.focus_author("Skip", true);
        driver.send(b"\r");
        assert_eq!(
            driver.finish_pipeline(),
            serde_json::json!({"hydragen":"=0.1.0","name":"example"})
        );
        let text = driver.text();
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
        assert!(!driver.root.path().join("executed-remote-canary").exists());
        assert_context_request_boundary(driver.identity.as_ref().unwrap());
    }
}

#[test]
fn ready_real_collectors_promote_from_thirty_three_memberships_and_write_selected_author() {
    let mut driver = TerminalDriver::pipeline(
        "pipeline-real-promoted",
        "xterm-256color",
        80,
        12,
        Some(&["git@github.com:context-org/scroll-repository.git"]),
    );
    let initial = driver.pipeline_name();
    assert_eq!(focused_author(&initial), ("Context organisation", true));
    assert_eq!(
        author_detail(&initial),
        "GitHub organisation and GitHub remote"
    );
    let selected = driver.focus_author("Z organisation 31", false);
    assert_eq!(focused_author(&selected), ("Z organisation 31", true));
    assert_eq!(author_detail(&selected), "GitHub organisation");
    driver.send(b"\r");
    assert_eq!(
        driver.finish_pipeline(),
        serde_json::json!({
            "hydragen":"=0.1.0","name":"example","author":{"name":"Z organisation 31"}
        })
    );
    assert_context_request_boundary(driver.identity.as_ref().unwrap());
}

#[test]
fn ready_pipeline_setup_failures_preserve_primary_error_and_acknowledge_owned_cleanup() {
    for (scenario, primary) in [
        ("pipeline-setup-error", "injected ready-setup error"),
        ("pipeline-setup-panic", "injected ready-setup panic"),
        (
            "pipeline-setup-watchdog",
            "known-ready source setup exceeded the shared driver watchdog",
        ),
        (
            "pipeline-setup-control-eof",
            "injected control-EOF setup exit",
        ),
        (
            "pipeline-setup-control-preclosed",
            "injected preclosed-control setup exit",
        ),
    ] {
        let mut driver = TerminalDriver::pipeline(scenario, "xterm-256color", 120, 24, None);
        if scenario == "pipeline-setup-control-preclosed" {
            assert!(driver.source_control.is_none());
        }
        let pid = driver.source_pid();
        if scenario == "pipeline-setup-control-eof" {
            // Proves the writer was close-on-exec: EOF releases builtin read
            // while the outer child is still alive, without another worker.
            assert!(driver.child.try_wait().unwrap().is_none());
            driver.source_control.take();
        }
        assert!(!driver.finish().success());
        assert!(
            !driver.pipeline_forced,
            "setup did not exit through Preparation::Drop"
        );
        assert!(Instant::now() < driver.pipeline_deadline.unwrap());
        let error = driver.file("pipeline-error");
        assert!(error.contains(primary), "{error}");
        let cleanup: serde_json::Value = serde_json::from_str(&driver.file("cleanup")).unwrap();
        assert_eq!(
            cleanup,
            serde_json::json!({
                "acknowledged": true, "closed": true, "completed_lanes": 2,
                "reserved_processes": 0, "fatal": false,
            })
        );
        // Keep the parent writer OPEN for normal error/panic/watchdog cases so
        // the failure guard cannot conceal a missing production source cleanup.
        assert_eq!(
            driver.source_control.is_some(),
            !matches!(
                scenario,
                "pipeline-setup-control-eof" | "pipeline-setup-control-preclosed"
            )
        );
        driver.assert_source_disappeared(pid);
        driver.no_layer_manifests();
        assert!(!driver.root.path().join("pipeline-result").exists());
    }
}

#[test]
fn dropping_an_unfinished_driver_reaps_its_child_and_kills_only_an_unfinished_source() {
    use std::os::unix::process::ExitStatusExt;

    struct ObservedSource(std::process::Child);
    impl Drop for ObservedSource {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let until = Instant::now() + Duration::from_secs(1);
            while Instant::now() < until {
                if self.0.try_wait().ok().flatten().is_some() {
                    break;
                }
                thread::sleep(Duration::from_millis(5));
            }
        }
    }

    for finished_marker in [false, true] {
        let mut driver = TerminalDriver::new("pending");
        driver.wait("directory-default");
        let driver_pid = driver.child.process_id().unwrap() as libc::pid_t;
        assert!(driver.child.try_wait().unwrap().is_none());
        // Own this real source outside the PTY child so its exit status remains
        // independently observable after the driver's destructor has run.
        let mut source = ObservedSource(
            std::process::Command::new("/bin/sleep")
                .arg("60")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .unwrap(),
        );
        assert!(source.0.try_wait().unwrap().is_none());
        driver.signal("pid", &source.0.id().to_string());
        if finished_marker {
            driver.signal("process-finished", "1");
        }
        assert!(!driver.exited);
        for format in LayerManifestFormat::ALL {
            assert!(!driver.root.path().join(format.filename()).exists());
        }
        let started = Instant::now();
        drop(driver);
        assert!(started.elapsed() < Duration::from_secs(2));
        // Driver Drop owns and reaps this PID; do not infer cleanup merely from
        // its markers, a mocked kill, or the disappearance of its temp directory.
        assert_eq!(unsafe { libc::kill(driver_pid, 0) }, -1);
        assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
        if finished_marker {
            assert!(
                source.0.try_wait().unwrap().is_none(),
                "a completed source marker must prevent fallback killing"
            );
        } else {
            let until = Instant::now() + Duration::from_secs(1);
            let status = loop {
                if let Some(status) = source.0.try_wait().unwrap() {
                    break status;
                }
                assert!(
                    Instant::now() < until,
                    "unfinished source survived driver Drop"
                );
                thread::sleep(Duration::from_millis(5));
            };
            assert_eq!(status.signal(), Some(libc::SIGKILL));
        }
    }
}

#[test]
fn absolute_stty_preamble_preserves_queued_keys_without_path_utilities() {
    for cancel in [false, true] {
        let mut driver = TerminalDriver::new("custom");
        assert!(!driver.root.path().join("stty").exists());
        assert!(std::path::Path::new("/bin/stty").is_file());
        driver.wait("directory-default");
        driver.send(b"temp\x7f\x7f\x7f\x7fqueued-name\r");
        driver.custom();
        if cancel {
            // Include queued text/editor input before Ctrl-C, exercising the
            // restored baseline between reads rather than only the next key.
            driver.cancellation(b"queued\x7f\x03");
        } else {
            driver.send(b"temp\x7f\x7f\x7f\x7fQueued author\r");
            let result = driver.complete();
            assert_eq!(result["name"], "queued-name");
            assert_eq!(
                result["author"],
                serde_json::json!({"name": "Queued author"})
            );
        }
    }
}

#[test]
fn skipping_suggested_contacts_keeps_the_author_without_accepting_inferred_contacts() {
    let mut driver = TerminalDriver::new("contacts-one");
    driver.enter_name();
    driver.wait("Fixture author");
    driver.send(b"\r");
    let result = driver.complete();
    assert_eq!(
        result["author"],
        serde_json::json!({"name": "Fixture author"})
    );
    assert!(driver.text().contains("work@example.com"));
    assert!(driver.text().contains("https://work.example"));
    assert!(driver.text().contains("Skipped"));
}

#[test]
fn shorthand_bypasses_only_captured_fields_and_preserves_the_original_author_answer() {
    for scenario in ["empty", "custom"] {
        for (answer, email, url) in [
            ("Alex", None, None),
            ("Alex <alex@example.com>", Some("alex@example.com"), None),
            (
                "Alex (mailto:alex@example.com)",
                None,
                Some("mailto:alex@example.com"),
            ),
            (
                "Alex <alex@example.com> (https://alex.example)",
                Some("alex@example.com"),
                Some("https://alex.example"),
            ),
        ] {
            let mut driver = TerminalDriver::new(scenario);
            driver.enter_name();
            if scenario == "custom" {
                driver.custom();
            } else {
                driver.frame_since(0, "Author");
            }
            let offset = driver.output.len();
            driver.send(format!("{answer}\r").as_bytes());
            if email.is_none() {
                let frame = driver.frame_since(offset, "Author email");
                assert!(!frame.contains('●') && !frame.contains("Enter another email"));
                driver.send(b"\r");
            }
            if url.is_none() {
                let frame = driver.frame_since(offset, "Author URL");
                assert!(!frame.contains('●') && !frame.contains("Enter another URL"));
                driver.send(b"\r");
            }
            driver.wait("Description (optional)");
            let summary =
                console::strip_ansi_codes(&String::from_utf8_lossy(&driver.output[offset..]))
                    .replace('\r', "");
            assert!(summary.contains(&format!("│  {answer}\n")), "{summary}");
            assert_eq!(summary.contains("Author email (optional)"), email.is_none());
            assert_eq!(summary.contains("Author URL (optional)"), url.is_none());
            let result = driver.complete();
            let mut expected = serde_json::json!({"name":"Alex"});
            if let Some(value) = email {
                expected["email"] = value.into();
            }
            if let Some(value) = url {
                expected["url"] = value.into();
            }
            assert_eq!(result["author"], expected);
            assert!(!driver.text().contains("Finding author suggestions"));
        }
    }
}

#[test]
fn author_omission_bypasses_both_contact_steps_without_synthetic_summaries() {
    for scenario in ["empty", "custom", "contacts-one"] {
        let mut driver = TerminalDriver::new(scenario);
        driver.enter_name();
        if scenario == "custom" {
            driver.custom();
        } else if scenario == "contacts-one" {
            driver.wait("Enter another author");
            driver.send(b"\x1b[B\x1b[B");
            driver.wait("● Skip");
        } else {
            driver.frame_since(0, "Author");
        }
        let offset = driver.output.len();
        driver.send(b"\r");
        driver.frame_since(offset, "Description");
        assert!(
            !driver.text().contains("Author email (optional)")
                && !driver.text().contains("Author URL (optional)")
        );
        assert!(driver.complete()["author"].is_null());
    }
}

#[test]
fn selected_contacts_are_independent_and_use_only_the_selected_groups_actual_sources() {
    for email_action in ["accept", "Skip", "Enter another email", "custom-empty"] {
        let mut driver = TerminalDriver::new("contacts-multi");
        driver.enter_name();
        driver.wait("Enter another author");
        let email = driver.submit_to(b"\r", "Author email");
        assert!(
            email.contains("● work@example.com (project metadata)"),
            "{email}"
        );
        assert!(email.contains("personal@example.com"));
        assert!(email.contains("○ personal@example.com (GitHub)"), "{email}");
        assert!(!email.contains("other@example.com"));
        assert!(!email.contains("GitHub profile fixture email"));
        let offset = driver.output.len();
        if email_action == "accept" {
            driver.send(b"\r");
        } else {
            let custom_offset = driver.contact_action(
                "Author email",
                if email_action == "custom-empty" {
                    "Enter another email"
                } else {
                    email_action
                },
            );
            if matches!(email_action, "Enter another email" | "custom-empty") {
                let custom = driver.frame_since(custom_offset, "Author email");
                assert!(!custom.contains('●'), "{custom}");
                driver.send(if email_action == "custom-empty" {
                    b"\r"
                } else {
                    b"custom@example.com\r"
                });
            }
        }
        let url = driver.frame_since(offset, "Author URL");
        for value in [
            "https://work.example",
            "https://personal.example",
            "https://github.com/fixture",
        ] {
            assert!(url.contains(value), "{url}");
        }
        assert!(!url.contains("https://other.example"));
        assert!(!url.contains("Finding author suggestions"));
        let first = driver.output.len();
        driver.send(b"\x1b[B");
        let focused = driver.frame_since(first, "Author URL");
        assert!(
            focused.contains("https://personal.example (GitHub)"),
            "{focused}"
        );
        let offset = driver.output.len();
        driver.send(b"\r");
        driver.frame_since(offset, "Description");
        let result = driver.complete();
        let mut expected =
            serde_json::json!({"name":"Fixture author", "url":"https://personal.example"});
        match email_action {
            "accept" => expected["email"] = "work@example.com".into(),
            "Enter another email" => expected["email"] = "custom@example.com".into(),
            _ => {}
        }
        assert_eq!(result["author"], expected);
    }
}

#[test]
fn one_contact_still_requires_selection_and_selected_name_labels_are_never_shorthand() {
    for scenario in ["contacts-one", "contacts-literal"] {
        let mut driver = TerminalDriver::new(scenario);
        driver.enter_name();
        driver.wait("Enter another author");
        let email = driver.submit_to(b"\r", "Author email");
        for value in ["work@example.com", "Enter another email", "Skip"] {
            assert!(email.contains(value));
        }
        let url = driver.submit_to(b"\r", "Author URL");
        for value in ["https://work.example", "Enter another URL", "Skip"] {
            assert!(url.contains(value));
        }
        driver.submit_to(b"\r", "Description");
        let result = driver.complete();
        assert_eq!(result["author"]["email"], "work@example.com");
        assert_eq!(result["author"]["url"], "https://work.example");
        assert_eq!(
            result["author"]["name"],
            if scenario == "contacts-literal" {
                "Fixture <literal@example.com> (https://literal.example)"
            } else {
                "Fixture author"
            }
        );
        assert!(!driver.text().contains("Finding author suggestions"));
    }
}

#[test]
fn custom_equal_name_never_recovers_suggestions_and_contact_fields_can_retry_clear_or_cancel() {
    for field in ["Author email", "Author URL"] {
        for cancel in [None, Some(b"\x1b".as_slice()), Some(b"\x03".as_slice())] {
            let mut driver = TerminalDriver::new("contacts-one");
            driver.enter_name();
            driver.custom();
            let email = driver.submit_to(b"Fixture author\r", "Author email");
            assert!(!email.contains("work@example.com") && !email.contains('●'));
            if field == "Author URL" {
                driver.submit_to(b"\r", "Author URL");
            }
            if let Some(key) = cancel {
                driver.cancellation(key);
                continue;
            }
            driver.send(b" \r");
            driver.wait("clear the field and press Enter to skip");
            let offset = driver.output.len();
            driver.send(b"\x7fnot-valid\r");
            let until = Instant::now() + TIMEOUT;
            while !console::strip_ansi_codes(&String::from_utf8_lossy(&driver.output[offset..]))
                .contains("Enter a valid")
            {
                assert!(Instant::now() < until, "{}", driver.text());
                driver.receive();
            }
            assert!(!driver.text().contains("--author"));
            driver.send(b"\x7f\x7f\x7f\x7f\x7f\x7f\x7f\x7f\x7f\r");
            if field == "Author email" {
                driver.frame_since(offset, "Author URL");
                driver.send(b"\r");
            }
            driver.frame_since(offset, "Description");
            assert_eq!(
                driver.complete()["author"],
                serde_json::json!({"name":"Fixture author"})
            );
        }
    }
}

#[test]
fn contact_selectors_and_custom_contact_inputs_cancel_without_files_or_theme_leaks() {
    for field in ["Author email", "Author URL"] {
        for custom in [false, true] {
            for key in [b"\x1b".as_slice(), b"\x03".as_slice()] {
                let mut driver = TerminalDriver::new("contacts-one");
                driver.enter_name();
                driver.wait("Enter another author");
                driver.submit_to(b"\r", "Author email");
                if field == "Author URL" {
                    driver.submit_to(b"\r", "Author URL");
                }
                if custom {
                    let offset = driver.contact_action(
                        field,
                        if field == "Author email" {
                            "Enter another email"
                        } else {
                            "Enter another URL"
                        },
                    );
                    let frame = driver.frame_since(offset, field);
                    assert!(!frame.contains('●') && !frame.contains("package.json"));
                }
                driver.cancellation(key);
            }
        }
    }
}

#[test]
fn late_contacts_freeze_with_names_without_contact_step_wait_or_spinner() {
    let mut driver = TerminalDriver::new("late-contacts");
    driver.wait("directory-default");
    driver.file("ready-to-wait");
    driver.signal("clock", "15000");
    driver.send(b"\r");
    driver.wait("Enter another author");
    driver.signal("release", "1");
    assert_eq!(driver.file("published"), "no");
    let offset = driver.output.len();
    let before = Instant::now();
    let email = driver.submit_to(b"\r", "Author email");
    assert!(before.elapsed() < Duration::from_millis(800));
    assert!(!email.contains('●') && !email.contains("late@example.com"));
    let before = Instant::now();
    let url = driver.submit_to(b"\r", "Author URL");
    assert!(before.elapsed() < Duration::from_millis(800));
    assert!(url.contains("https://github.com/fixture") && !url.contains("https://late.example"));
    driver.submit_to(b"\r", "Description");
    assert!(
        !String::from_utf8_lossy(&driver.output[offset..]).contains("Finding author suggestions")
    );
    assert_eq!(
        driver.complete()["author"],
        serde_json::json!({"name":"Fixture author", "url":"https://github.com/fixture"})
    );
}

#[test]
fn invalid_captured_contacts_retry_author_without_silent_literal_fallback_or_duplicate_rows() {
    for (answer, component) in [
        ("Alex <bad>", "author email"),
        ("Alex (https://bad host)", "author URL"),
    ] {
        let mut driver = TerminalDriver::new("empty");
        driver.enter_name();
        driver.frame_since(0, "Author");
        driver.send(format!("{answer}\r").as_bytes());
        driver.wait(&format!("Enter a valid {component}"));
        assert!(
            driver
                .text()
                .contains("clear the field and press Enter to skip")
        );
        assert!(!driver.text().contains("Description") && !driver.text().contains("--author"));
        driver.send(&vec![0x7f; answer.len()]);
        let offset = driver.output.len();
        driver.send(b"Alex <alex@example.com> (https://alex.example)\r");
        driver.frame_since(offset, "Description");
        let fresh = String::from_utf8_lossy(&driver.output[offset..]);
        assert!(
            !fresh.contains("Author email (optional)") && !fresh.contains("Author URL (optional)")
        );
        assert_eq!(
            driver.complete()["author"],
            serde_json::json!({"name":"Alex", "email":"alex@example.com", "url":"https://alex.example"})
        );
    }
}

#[test]
fn long_contact_lists_scroll_natively_and_keep_last_candidates_and_actions() {
    let mut driver = TerminalDriver::new("contacts-many");
    driver.enter_name();
    driver.wait("Enter another author");
    driver.submit_to(b"\r", "Author email");
    let selected =
        driver.contact_action("Author email", "contact-15@example.com (project metadata)");
    let url = driver.frame_since(selected, "Author URL");
    assert!(url.contains("https://example.com/00"));
    let selected = driver.contact_action("Author URL", "https://example.com/15 (project metadata)");
    driver.frame_since(selected, "Description");
    assert_eq!(
        driver.complete()["author"],
        serde_json::json!({"name":"Fixture author", "email":"contact-15@example.com", "url":"https://example.com/15"})
    );
}

#[test]
fn shared_optional_author_text_handles_values_empty_retry_clear_and_cancel() {
    for scenario in ["empty", "custom"] {
        for answer in [Some("  Custom author 🦀  "), None] {
            let mut driver = TerminalDriver::new(scenario);
            driver.enter_name();
            if scenario == "custom" {
                driver.custom();
            } else {
                driver.wait("Author (optional)");
                assert!(!driver.text().contains("Enter another author"));
            }
            if let Some(value) = answer {
                driver.send(value.as_bytes());
            }
            driver.send(b"\r");
            let result = driver.complete();
            assert_eq!(
                result["author"],
                answer.map_or(
                    serde_json::Value::Null,
                    |value| serde_json::json!({"name": value})
                )
            );
            assert_eq!(result["name"], "directory-default");
            assert!(!driver.text().contains("Finding author suggestions"));
        }
        let mut driver = TerminalDriver::new(scenario);
        driver.enter_name();
        if scenario == "custom" {
            driver.custom();
        } else {
            driver.wait("Author (optional)");
        }
        driver.send(b"   \r");
        driver.wait("clear the field and press Enter to skip");
        driver.send(b"\x7f\x7f\x7f\r");
        assert!(driver.complete()["author"].is_null());
        assert!(driver.text().contains("Skipped"));
        drop(driver);
        for key in [b"\x1b".as_slice(), b"\x03".as_slice()] {
            let mut driver = TerminalDriver::new(scenario);
            driver.enter_name();
            if scenario == "custom" {
                driver.custom();
            } else {
                driver.wait("Author (optional)");
            }
            driver.cancellation(key);
        }
    }
}

#[test]
fn membership_only_defaults_to_empty_custom_input() {
    let mut driver = TerminalDriver::new("membership");
    driver.enter_name();
    driver.wait("Membership organisation");
    driver.wait("● Enter another author");
    let offset = driver.output.len();
    driver.send(b"\r");
    // The action's submitted frame is suppressed; the next Author is text.
    driver.wait_text_author(offset);
    driver.send(b"\r");
    assert!(driver.complete()["author"].is_null());
}

#[test]
fn long_membership_only_selector_visibly_selects_custom_and_enter_opens_empty_input() {
    let mut driver = TerminalDriver::new("many-memberships");
    driver.enter_name();
    // Regression: cliclack 0.5.6 puts this initial cursor below its viewport.
    // Keep the visibility assertion as well as the returned-value check.
    let initial = driver.frame_since(0, "Author");
    let initially_visible = initial.contains("│  ● Enter another author\n");
    let offset = driver.output.len();
    driver.send(b"\r");
    driver.wait_text_author(offset);
    driver.send(b"\r");
    let result = driver.complete();
    assert!(result["author"].is_null());
    assert!(
        initially_visible,
        "initial custom selection was not visible; empty Author input still returned {result}; transcript:\n{}",
        driver.text()
    );
}

#[test]
fn moving_up_from_long_membership_custom_visibly_selects_and_summarises_the_name() {
    let mut driver = TerminalDriver::new("many-memberships");
    driver.enter_name();
    let initial = driver.frame_since(0, "Author");
    assert!(initial.contains("│  ● Enter another author\n"), "{initial}");
    let offset = driver.output.len();
    // Queue both native keys: the selector must render the Up-selected name
    // before reading Enter, even when both keys are already available.
    driver.send(b"\x1b[A\r");
    let result = driver.complete();
    assert_eq!(result["author"]["name"], "Membership 19");
    let transcript = console::strip_ansi_codes(&String::from_utf8_lossy(&driver.output[offset..]))
        .replace('\r', "");
    let submit = transcript.find("◇  Author (optional)");
    let description = transcript
        .find("◆  Description")
        .expect("next Description prompt");
    let visible = transcript[..submit.unwrap_or(description)].contains("● Membership 19");
    let summary =
        submit.is_some_and(|submit| transcript[submit..description].contains("│  Membership 19\n"));
    assert!(
        visible && summary,
        "Up-selected name visible: {visible}; submitted name visible: {summary}; accepted result: {result}; transcript:\n{transcript}"
    );
}

#[test]
fn long_membership_lists_without_colour_preserve_all_names_actions_and_cancellation() {
    for term in ["xterm-256color", "dumb"] {
        let mut driver = TerminalDriver::with_term("many-memberships", term);
        driver.enter_name();
        let initial = driver.frame_since(0, "Author");
        assert!(initial.contains("│  ● Enter another author\n"), "{initial}");
        for index in (0..20).rev() {
            let offset = driver.output.len();
            driver.send(b"\x1b[A");
            let frame = driver.frame_since(offset, "Author");
            assert!(
                frame.contains(&format!(
                    "│  ● Membership {index:02} (GitHub organisation)\n"
                )),
                "{frame}"
            );
        }
        for index in 1..20 {
            let offset = driver.output.len();
            driver.send(b"\x1b[B");
            let frame = driver.frame_since(offset, "Author");
            assert!(
                frame.contains(&format!(
                    "│  ● Membership {index:02} (GitHub organisation)\n"
                )),
                "{frame}"
            );
        }
        for action in ["Enter another author", "Skip"] {
            let offset = driver.output.len();
            driver.send(b"\x1b[B");
            let frame = driver.frame_since(offset, "Author");
            assert!(frame.contains(&format!("│  ● {action}\n")), "{frame}");
        }
        driver.submit_to(b"\r", "Description");
        assert!(driver.complete()["author"].is_null());
        assert!(!driver.text().contains("Author email"));
        assert!(!driver.text().contains("Author URL"));
        assert!(driver.text().contains("Skipped"));
        drop(driver);

        for key in [b"\x1b".as_slice(), b"\x03".as_slice()] {
            let mut driver = TerminalDriver::with_term("many-memberships", term);
            driver.enter_name();
            let initial = driver.frame_since(0, "Author");
            assert!(initial.contains("│  ● Enter another author\n"), "{initial}");
            driver.cancellation(key);
        }
    }
}

#[test]
fn delayed_sources_leave_name_responsive_and_ready_results_need_no_wait() {
    let mut driver = TerminalDriver::new("during-name");
    let before_name = Instant::now();
    driver.wait("directory-default");
    assert!(
        before_name.elapsed() < Duration::from_millis(800),
        "optional sources delayed the first prompt"
    );
    driver.file("started");
    assert!(!driver.root.path().join("published").exists());
    driver.send(b"   \r");
    driver.wait("Enter a non-blank name.");
    assert!(!driver.text().contains("Finding author suggestions"));
    driver.signal("release", "1");
    assert_eq!(driver.file("published"), "yes");
    driver.send(b"\x7f\x7f\x7fresponsive-name\r");
    driver.wait("Late author");
    assert!(!driver.text().contains("Finding author suggestions"));
    driver.send(b"\r");
    let result = driver.complete();
    assert_eq!(result["name"], "responsive-name");
    assert_eq!(result["author"]["name"], "Late author");
}

#[test]
fn fast_name_gets_fresh_author_wait_and_late_results_are_frozen() {
    let mut driver = TerminalDriver::new("late");
    driver.wait("directory-default");
    driver.file("ready-to-wait");
    // Advance only the background clock. Author must still get a fresh 1.5s.
    driver.signal("clock", "3000");
    let before = Instant::now();
    driver.send(b"\r");
    driver.wait("Finding author suggestions…");
    driver.wait("Enter another author");
    let elapsed = before.elapsed();
    assert!(
        elapsed >= Duration::from_millis(1400),
        "visible wait too short: {elapsed:?}"
    );
    assert!(
        elapsed < Duration::from_millis(2300),
        "visible wait too long: {elapsed:?}"
    );
    driver.signal("release", "1");
    assert_eq!(driver.file("published"), "no");
    assert!(!driver.text().contains("Late author"));
    driver.send(b"\r");
    assert_eq!(driver.complete()["author"]["name"], "Early author");
    assert!(!driver.text().contains("Warning"));
}

#[test]
fn preparation_expired_during_name_has_no_new_wait_or_spinner() {
    let mut driver = TerminalDriver::new("late");
    driver.wait("directory-default");
    driver.file("ready-to-wait");
    driver.signal("clock", "15000");
    let before = Instant::now();
    driver.send(b"\r");
    driver.wait("Enter another author");
    assert!(before.elapsed() < Duration::from_millis(800));
    assert!(!driver.text().contains("Finding author suggestions"));
    driver.signal("release", "1");
    assert_eq!(driver.file("published"), "no");
    driver.send(b"\r");
    assert_eq!(driver.complete()["author"]["name"], "Early author");
}

#[test]
fn name_and_wait_cancellation_close_and_reap_actual_preparation_children() {
    for at_wait in [false, true] {
        for key in [b"\x1b".as_slice(), b"\x03".as_slice()] {
            let mut driver = TerminalDriver::new("process");
            driver.wait("directory-default");
            let pid: i32 = driver.file("pid").parse().unwrap();
            if at_wait {
                driver.send(b"\r");
                driver.wait("Finding author suggestions…");
            }
            driver.cancellation(key);
            assert!(!driver.text().contains("Author (optional)"));
            assert_eq!(driver.file("process-finished"), "1");
            // The source runner, not the outer harness's Drop fallback, reaped it.
            assert_eq!(unsafe { libc::kill(pid, 0) }, -1, "source process survived");
        }
    }
}

#[test]
fn completing_a_pending_source_clears_wait_before_the_next_prompt() {
    let mut driver = TerminalDriver::new("pending");
    driver.enter_name();
    driver.wait("Finding author suggestions…");
    let before = Instant::now();
    driver.signal("release", "1");
    driver.wait("Enter another author");
    assert!(
        before.elapsed() < Duration::from_millis(800),
        "ready results were artificially delayed"
    );
    assert_eq!(driver.file("published"), "yes");
    driver.send(b"\r");
    assert_eq!(driver.complete()["author"]["name"], "Late author");
    let text = driver.text();
    let author = text.find("◆  Author (optional)").unwrap();
    assert!(!text[author..].contains("Finding author suggestions"));
    assert!(!text.contains("Warning"));
}

#[test]
fn waiting_inside_existing_raw_mode_preserves_its_owner_and_accepts_ready_results() {
    let mut driver = TerminalDriver::new("pending-raw");
    driver.enter_name();
    driver.wait("Finding author suggestions…");
    driver.signal("release", "1");
    driver.wait("Enter another author");
    assert_eq!(driver.file("published"), "yes");
    driver.send(b"\r");
    let result = driver.complete();
    assert_eq!(result["author"]["name"], "Late author");
    assert!(!driver.text().contains("Warning"));
    // finish() also compares all configurable termios fields before and after
    // collection. The child separately checks crossterm still owns raw mode.
}

#[test]
fn cancellation_inside_existing_raw_mode_preserves_its_owner_without_opening_author() {
    for key in [b"\x1b".as_slice(), b"\x03".as_slice()] {
        let mut driver = TerminalDriver::new("pending-raw");
        driver.enter_name();
        driver.wait("Finding author suggestions…");
        driver.cancellation(key);
        assert!(!driver.text().contains("Author (optional)"));
    }
}

#[test]
fn visible_wait_timeout_cleans_up_the_child_while_author_remains_usable() {
    let mut driver = TerminalDriver::new("process");
    driver.wait("directory-default");
    let pid: i32 = driver.file("pid").parse().unwrap();
    driver.send(b"\r");
    driver.wait("Finding author suggestions…");
    driver.wait("Author (optional)");
    assert_eq!(driver.file("process-finished"), "1");
    assert_eq!(unsafe { libc::kill(pid, 0) }, -1);
    assert!(!driver.text().contains("Enter another author"));
    driver.send(b"Still usable\r");
    assert_eq!(driver.complete()["author"]["name"], "Still usable");
}

#[test]
fn poll_failure_during_real_terminal_wait_clears_restores_and_cleans_up_without_cancelling() {
    for (scenario, term) in [
        ("wait-error", "xterm-256color"),
        ("wait-interrupted", "dumb"),
    ] {
        let mut driver = TerminalDriver::with_term(scenario, term);
        driver.wait("directory-default");
        let pid: i32 = driver.file("pid").parse().unwrap();
        driver.send(b"\r");
        driver.wait("Finding author suggestions…");
        let before_failure = Instant::now();
        driver.signal("fail-poll", "1");
        assert!(!driver.finish().success());
        assert!(
            before_failure.elapsed() < Duration::from_millis(800),
            "wait failure waited for the suggestion deadline"
        );
        let error: serde_json::Value = serde_json::from_str(&driver.file("error")).unwrap();
        assert_eq!(error["reported"], false, "{error}");
        assert!(
            error["message"]
                .as_str()
                .unwrap()
                .contains("Could not collect initialisation input")
        );
        assert_eq!(driver.file("closed-after-process"), "yes");
        assert_eq!(driver.file("process-finished"), "1");
        assert_eq!(
            unsafe { libc::kill(pid, 0) },
            -1,
            "source process survived poll failure"
        );
        assert!(!driver.root.path().join("result").exists());
        let text = driver.text();
        assert!(
            text.contains("Error: Could not collect initialisation input"),
            "{text}"
        );
        assert_eq!(text.matches("Error:").count(), 1, "{text}");
        assert!(text.contains("No files were changed."));
        assert!(!text.contains("Layer initialisation cancelled"));
        assert!(!text.contains("Author (optional)"));
        assert!(!text.contains("Description"));
        let raw = String::from_utf8_lossy(&driver.output);
        let indicator_end =
            raw.rfind("Finding author suggestions…").unwrap() + "Finding author suggestions…".len();
        let error_start = raw[indicator_end..].find("Error:").unwrap() + indicator_end;
        assert!(
            raw[indicator_end..error_start].contains("\x1b[2K"),
            "indicator was not cleared before the error: {raw:?}"
        );
    }
}

#[test]
fn wait_write_and_partial_raw_enable_failures_restore_and_reap_without_cancellation() {
    for (scenario, term) in [
        ("wait-write-error", "dumb"),
        ("wait-enable-error", "xterm-256color"),
    ] {
        let mut driver = TerminalDriver::with_term(scenario, term);
        driver.wait("directory-default");
        let pid: i32 = driver.file("pid").parse().unwrap();
        let before_failure = Instant::now();
        driver.send(b"\r");
        assert!(!driver.finish().success());
        assert!(
            before_failure.elapsed() < Duration::from_secs(2),
            "terminal failure did not exit promptly"
        );
        let error: serde_json::Value = serde_json::from_str(&driver.file("error")).unwrap();
        assert_eq!(error["reported"], false, "{error}");
        assert_eq!(driver.file("closed-after-process"), "yes");
        assert_eq!(driver.file("process-finished"), "1");
        assert_eq!(unsafe { libc::kill(pid, 0) }, -1);
        assert!(!driver.root.path().join("result").exists());
        if scenario == "wait-write-error" {
            assert_eq!(driver.file("read-only-wait-output"), "unchanged");
        } else {
            assert!(
                error["message"]
                    .as_str()
                    .unwrap()
                    .contains("injected raw-enable failure after mode change")
            );
        }
        let text = driver.text();
        assert!(
            text.contains("Error: Could not collect initialisation input"),
            "{text}"
        );
        assert_eq!(text.matches("Error:").count(), 1, "{text}");
        assert_eq!(text.matches("No files were changed.").count(), 1, "{text}");
        assert!(!text.contains("Layer initialisation cancelled"));
        assert!(!text.contains("Author (optional)"));
        assert!(!text.contains("Description"));
        // The child checks the typed cause and exact termios restoration;
        // finish() independently checks its recorded restoration result.
    }
}

#[test]
fn wait_without_colour_and_basic_terminal_keeps_meaning_and_cancellation() {
    for term in ["xterm-256color", "dumb"] {
        let mut driver = TerminalDriver::with_term("pending", term);
        driver.enter_name();
        driver.wait("Finding author suggestions…");
        driver.cancellation(b"\x1b");
        assert!(!String::from_utf8_lossy(&driver.output).contains("\x1b[36m"));
    }
}

#[test]
fn fatal_preparation_does_not_become_an_empty_author_prompt() {
    let mut driver = TerminalDriver::new("fatal");
    driver.enter_name();
    assert!(!driver.finish().success());
    let error: serde_json::Value = serde_json::from_str(&driver.file("error")).unwrap();
    assert_eq!(error["reported"], false);
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("injected author failure")
    );
    assert!(!driver.text().contains("Author (optional)"));
    assert!(!driver.text().contains("Finding author suggestions"));
}
