//! Bounded parent for the existing combined command fixture. No live provider,
//! Git, desktop helper or production command is invoked. Register this module
//! from badge_install_command only in test/Unix builds.
#![cfg(all(test, unix))]

use hydragen::badges::{service, workflow};
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

const DRIVER: &str = "badge_install_command::tests::combined_terminal_driver";
const LIMIT: Duration = Duration::from_secs(10);
const CLEANUP: Duration = Duration::from_millis(500);
const CAPTURE: usize = 512 * 1024;
const QUOTED: &str = "> Opening quotation.\n";
const ORDINARY: &str = "# Example\n\nOrdinary prose.\n";
const ENFORCEMENT: &str = "Make this badge check";
const COMPLETED: &str = "Support badge setup completed";
const CANCELLED: &str = "Support badge setup cancelled.";
static TERMINAL: Mutex<()> = Mutex::new(());

fn plain(bytes: &[u8]) -> String {
    console::strip_ansi_codes(&String::from_utf8_lossy(bytes))
        .into_owned()
        .replace('\r', "")
}

// Assertions may cross native narrow-terminal continuation rows. Raw captures
// remain untouched; only comparison text drops the native frame's leading marks.
fn readable(bytes: &[u8]) -> String {
    plain(bytes)
        .lines()
        .map(|line| {
            line.trim_start_matches(|ch: char| {
                ch.is_whitespace()
                    || matches!(
                        ch,
                        '│' | '└' | '┌' | '◇' | '■' | '◆' | '✓' | '✕' | '▲' | '●' | '○'
                    )
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

struct Driver {
    _directory: tempfile::TempDir,
    root: PathBuf,
    child: Box<dyn Child + Send + Sync>,
    master: Option<Box<dyn MasterPty + Send>>,
    writer: Option<Box<dyn Write + Send>>,
    reader: Option<thread::JoinHandle<()>>,
    events: mpsc::Receiver<Vec<u8>>,
    overflow: Arc<AtomicBool>,
    capture: Vec<u8>,
    until: Instant,
}

impl Driver {
    fn new(case: &str, width: u16, colour: bool) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        assert!(fs::read_dir(&root).unwrap().next().is_none());
        let pair = native_pty_system()
            .openpty(PtySize {
                rows: 34,
                cols: width,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        let mut command = CommandBuilder::new(std::env::current_exe().unwrap());
        command.args(["--exact", DRIVER, "--ignored", "--nocapture"]);
        command.cwd(&root);
        command.env("HYDRAGEN_BADGE_COMMAND_TEST_ROOT", &root);
        command.env("HYDRAGEN_BADGE_COMMAND_TEST_CASE", case);
        command.env("CI", "0");
        command.env("TERM", "xterm-256color");
        command.env("PATH", &root);
        command.env("HOME", &root);
        if colour {
            command.env_remove("NO_COLOR");
            command.env("CLICOLOR", "1");
            command.env("CLICOLOR_FORCE", "1");
        } else {
            command.env("NO_COLOR", "1");
            command.env("CLICOLOR", "0");
            command.env_remove("CLICOLOR_FORCE");
        }
        for key in [
            "GH_TOKEN",
            "GITHUB_TOKEN",
            "GH_ENTERPRISE_TOKEN",
            "GITHUB_ENTERPRISE_TOKEN",
            "GH_HOST",
        ] {
            command.env_remove(key);
        }
        let writer = pair.master.take_writer().unwrap();
        let mut input = pair.master.try_clone_reader().unwrap();
        let (send, events) = mpsc::sync_channel(32);
        let overflow = Arc::new(AtomicBool::new(false));
        let reader_overflow = overflow.clone();
        let reader = thread::spawn(move || {
            let mut buffer = [0; 4096];
            let mut total = 0usize;
            while let Ok(count) = input.read(&mut buffer) {
                if count == 0 {
                    break;
                }
                total += count;
                if total > CAPTURE {
                    reader_overflow.store(true, Ordering::Release);
                    break;
                }
                if send.send(buffer[..count].to_vec()).is_err() {
                    break;
                }
            }
        });
        // The budget includes spawn and reserves its final part for teardown.
        let until = Instant::now() + LIMIT;
        let child = pair.slave.spawn_command(command).unwrap();
        drop(pair.slave);
        Self {
            _directory: directory,
            root,
            child,
            master: Some(pair.master),
            writer: Some(writer),
            reader: Some(reader),
            events,
            overflow,
            capture: vec![],
            until,
        }
    }

    fn path(&self) -> &Path {
        // Use the same physical root that the child received. TempDir's lexical
        // path can contain /var or another symlinked ancestor, which the offline
        // badge file reader deliberately refuses before reaching README scanning.
        &self.root
    }
    fn text(&self) -> String {
        readable(&self.capture)
    }
    fn append(&mut self, bytes: Vec<u8>) {
        assert!(
            self.capture.len() + bytes.len() <= CAPTURE,
            "combined capture limit"
        );
        self.capture.extend(bytes);
    }
    fn pump(&mut self) {
        assert!(
            !self.overflow.load(Ordering::Acquire),
            "combined reader exceeded capture limit"
        );
        assert!(
            Instant::now() < self.until - CLEANUP,
            "combined PTY deadline, cleanup reserved\n{}",
            plain(&self.capture)
        );
        if let Ok(bytes) = self.events.recv_timeout(Duration::from_millis(10)) {
            self.append(bytes);
        }
    }
    fn prompt(&mut self, label: &str) {
        while !self.text().contains(label) {
            self.pump();
            if let Some(status) = self.child.try_wait().unwrap() {
                while let Ok(bytes) = self.events.try_recv() {
                    self.append(bytes);
                }
                assert!(
                    self.text().contains(label),
                    "combined child exited {status:?} before prompt {label:?}\n{}",
                    plain(&self.capture)
                );
            }
        }
    }
    fn send_after(&mut self, prompt: &str, bytes: &[u8]) {
        self.prompt(prompt);
        // No preload/piped answers: a native prompt must already be rendered.
        self.writer.as_mut().unwrap().write_all(bytes).unwrap();
        self.writer.as_mut().unwrap().flush().unwrap();
    }
    fn finish(&mut self) {
        let status = loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                break status;
            }
            self.pump();
        };
        // Reap the actual driver and drain its final frames before assertions.
        while self
            .reader
            .as_ref()
            .is_some_and(|reader| !reader.is_finished())
        {
            self.pump();
        }
        while let Ok(bytes) = self.events.try_recv() {
            self.append(bytes);
        }
        assert!(
            !self.overflow.load(Ordering::Acquire),
            "combined reader capture overflow"
        );
        assert!(
            status.success(),
            "combined fixture assertions failed\n{}",
            plain(&self.capture)
        );
        self.reader.take().unwrap().join().unwrap();
        self.writer.take();
        self.master.take();
        assert!(
            self.path().join("command-result").is_file(),
            "missing command outcome"
        );
        assert!(
            self.path().join("command-stdout").is_file(),
            "missing command-owned stdout"
        );
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        let _ = self.child.kill();
        self.writer.take();
        self.master.take();
        while Instant::now() < self.until {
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
        // A blocked reader is not joined. Dropping events releases a blocked
        // sender; the killed driver closes the PTY slave. No child helpers exist.
    }
}

fn drive(driver: &mut Driver, case: &str) {
    match case {
        "pre-cancel" => driver.send_after("How should the badge", b"\x03"),
        "try-no" | "post-cancel" => {
            driver.send_after("How should the badge", b"\x1b[B\r");
            driver.send_after(ENFORCEMENT, if case == "try-no" { b"\r" } else { b"\x03" });
        }
        "manual-no" | "manual-post-cancel" => {
            driver.send_after("How should the badge", b"\r");
            driver.send_after("Attempt to copy", b"\r");
            driver.send_after(
                "Press Enter to check",
                if case == "manual-no" { b"\r" } else { b"\x03" },
            );
            if case == "manual-no" {
                driver.send_after("What would you like to do?", b"\r");
                driver.send_after(ENFORCEMENT, b"\r");
            }
        }
        "unguided" | "explicit-refused" => (), // No input, not even an initial Enter.
        _ => unreachable!(),
    }
    driver.finish();
}

fn verify_files(driver: &Driver, case: &str) {
    let root = driver.path();
    let expected_layer = format!(
        "name: example\nhydragen: '={}'\n",
        env!("CARGO_PKG_VERSION")
    );
    assert_eq!(
        fs::read(root.join("layer.yaml")).unwrap(),
        expected_layer.as_bytes()
    );
    let readme = fs::read_to_string(root.join("README.md")).unwrap();
    let caller_path = root.join(workflow::CALLER_PATH);
    if case == "pre-cancel" {
        assert_eq!(readme, QUOTED);
        assert!(!caller_path.exists());
        assert!(!root.join(".github").exists());
    } else {
        let caller = fs::read_to_string(&caller_path).expect("actual managed caller must remain");
        let recognized = workflow::recognize_caller(&caller).expect("recognize actual caller");
        // Match the existing child's lexical fixture, not publication evidence.
        let pin = "1".repeat(40);
        let release = workflow::ReleaseParameters::new("0.1.0", "0.1.0", &pin).unwrap();
        assert_eq!(recognized.recipe_sha(), pin.as_str());
        assert_eq!(caller, workflow::render_caller(&release));
        match case {
            "manual-no" | "manual-post-cancel" => assert_eq!(readme, QUOTED),
            "try-no" | "post-cancel" => {
                assert_ne!(readme, QUOTED);
                assert!(
                    readme.ends_with(QUOTED),
                    "original quotation bytes must remain"
                );
                assert_eq!(readme.matches(QUOTED).count(), 1);
            }
            "unguided" | "explicit-refused" => {
                assert_ne!(readme, ORDINARY);
                assert!(readme.starts_with("# Example\n"));
                assert!(readme.ends_with("Ordinary prose.\n"));
                assert_eq!(readme.matches("Ordinary prose.").count(), 1);
            }
            _ => unreachable!(),
        }
    }
    let checked = service::check(root);
    if matches!(case, "pre-cancel" | "manual-no" | "manual-post-cancel") {
        assert_exact_missing_badge(root, &checked);
    } else {
        let checked = checked
            .result
            .expect("actual installed linked badge must pass offline check");
        assert_eq!(checked.layer_name, "example");
        assert_eq!(
            checked.declaration,
            format!("={}", env!("CARGO_PKG_VERSION"))
        );
        assert_eq!(
            checked.layer_manifest_path,
            root.canonicalize().unwrap().join("layer.yaml")
        );
        assert_eq!(
            checked.readme_path,
            root.canonicalize().unwrap().join("README.md")
        );
    }
}

fn assert_exact_missing_badge(root: &Path, checked: &service::Outcome<service::Checked>) {
    assert_eq!(
        checked
            .layer_manifest_discovery
            .as_ref()
            .expect("layer discovery retained")
            .directory,
        root
    );
    match &checked.result {
        Err(service::Error::MissingBadge { readmes }) => {
            assert_eq!(readmes, &vec![root.join("README.md")]);
        }
        other => panic!(
            "expected exact MissingBadge for the original quoted README at {}, got {other:?}",
            root.display()
        ),
    }
}

#[test]
fn missing_badge_oracle_requires_physical_root_not_symlink_alias() {
    use hydragen::badges::files::{Failure, UnsafePath};
    let directory = tempfile::tempdir().unwrap();
    let physical = directory.path().canonicalize().unwrap();
    let root = physical.join("repository");
    fs::create_dir(&root).unwrap();
    fs::write(
        root.join("layer.yaml"),
        format!(
            "name: example\nhydragen: '={}'\n",
            env!("CARGO_PKG_VERSION")
        ),
    )
    .unwrap();
    fs::write(root.join("README.md"), QUOTED).unwrap();
    let alias = physical.join("repository-alias");
    std::os::unix::fs::symlink(&root, &alias).unwrap();
    let through_alias = service::check(&alias);
    match &through_alias.result {
        Err(service::Error::File {
            kind: service::SourceKind::LayerManifest,
            source,
        }) => {
            assert_eq!(source.path, alias);
            assert!(matches!(
                source.failure,
                Failure::Unsafe(UnsafePath::SymlinkOrReparsePoint)
            ));
        }
        other => panic!("expected exact symlink-path refusal before README scan, got {other:?}"),
    }
    assert_exact_missing_badge(&root, &service::check(&root));
    assert_eq!(fs::read_to_string(root.join("README.md")).unwrap(), QUOTED);
    assert!(!root.join(workflow::CALLER_PATH).exists());
}

fn verify_outcome(driver: &Driver, case: &str, colour: bool) {
    let text = driver.text();
    let stdout = fs::read(driver.path().join("command-stdout")).unwrap();
    let outcome = fs::read_to_string(driver.path().join("command-result")).unwrap();
    let success = matches!(case, "try-no" | "manual-no" | "unguided");
    assert_eq!(outcome, if success { "ok" } else { "error" });
    assert_eq!(text.matches(COMPLETED).count(), usize::from(success));
    assert_eq!(
        text.matches(CANCELLED).count(),
        usize::from(matches!(
            case,
            "pre-cancel" | "post-cancel" | "manual-post-cancel"
        ))
    );
    if case == "unguided" {
        assert_eq!(readable(&stdout), "Support badge setup completed.");
        assert_eq!(
            plain(&stdout)
                .lines()
                .filter(|line| !line.trim().is_empty())
                .count(),
            1
        );
        assert!(!text.contains("How should the badge"));
        assert!(!text.contains(ENFORCEMENT));
        assert!(!text.contains("Attempt to copy"));
    } else {
        assert!(
            stdout.is_empty(),
            "guided/error command stdout must be empty, not libtest stdout"
        );
    }
    match case {
        "pre-cancel" => {
            assert!(text.contains("Hydragen did not change any files."));
            assert!(!driver.path().join("executed").exists());
            assert!(!text.contains(ENFORCEMENT));
        }
        "try-no" => {
            assert!(text.contains(ENFORCEMENT));
            assert!(driver.path().join("executed").is_file());
            assert!(!text.contains("README insertion unverified"));
        }
        "manual-no" => {
            assert!(
                text.contains("Support badge setup completed with README insertion unverified.")
            );
            assert!(text.contains("will fail until the README badge is corrected."));
            assert!(text.contains(ENFORCEMENT));
            assert!(driver.path().join("executed").is_file());
            assert!(!text.contains("Attempting clipboard copy"));
        }
        "post-cancel" | "manual-post-cancel" => {
            assert!(text.contains("Existing layer manifest left unchanged:"));
            assert!(text.contains("Already created:"));
            assert!(text.contains("Manual README edits were not undone."));
            assert!(!text.contains("Hydragen did not change any files."));
            assert!(!text.contains("No files were changed"));
            if case == "post-cancel" {
                assert!(text.contains("Already updated:"));
                assert!(text.contains(ENFORCEMENT));
                assert!(driver.path().join("executed").is_file());
            } else {
                // Absence means followup did not return, NOT that no write took
                // place. verify_files independently proves the caller exists.
                assert!(!driver.path().join("executed").exists());
                assert!(!text.contains(ENFORCEMENT));
                assert!(!text.contains("Attempting clipboard copy"));
            }
        }
        "explicit-refused" => {
            assert!(text.contains("HTTP 403"));
            assert!(!text.contains(ENFORCEMENT));
            assert!(driver.path().join("executed").is_file());
            assert!(text.contains("Already created:"));
        }
        "unguided" => assert!(driver.path().join("executed").is_file()),
        _ => unreachable!(),
    }
    if !colour {
        let raw = String::from_utf8_lossy(&driver.capture);
        for code in ["\x1b[31m", "\x1b[32m", "\x1b[36m", "\x1b[1;36m"] {
            assert!(!raw.contains(code), "NO_COLOR must disable colour");
        }
    }
}

// Optional parent-only capture output. Never read by a release command/driver.
// Fresh directories under the explicitly approved temp folder only; no overwrite.
fn artifact_directory() -> Option<PathBuf> {
    let requested = std::env::var_os("HYDRAGEN_BADGE_COMMAND_CAPTURE_DIR")?;
    let path = PathBuf::from(requested);
    assert!(path.is_absolute() && path.file_name().is_some());
    let approved = Path::new("/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode")
        .canonicalize()
        .expect("approved capture parent");
    let parent = path
        .parent()
        .unwrap()
        .canonicalize()
        .expect("existing capture parent");
    assert!(
        parent.starts_with(&approved),
        "capture path must stay under approved temp folder"
    );
    fs::create_dir(&path).expect("capture directory must be fresh");
    Some(path.canonicalize().unwrap())
}

fn retain_frames(directory: Option<&Path>, label: &str, driver: &Driver, failed: bool) {
    let Some(directory) = directory else {
        return;
    };
    let label = if failed {
        format!("{label}-failed")
    } else {
        label.to_owned()
    };
    for (extension, bytes) in [
        ("ansi", driver.capture.clone()),
        ("txt", plain(&driver.capture).into_bytes()),
    ] {
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(directory.join(format!("{label}.{extension}")))
            .unwrap();
        output.write_all(&bytes).unwrap();
    }
    for (source, extension) in [
        ("layer.yaml", "layer.yaml"),
        ("README.md", "README.md"),
        (workflow::CALLER_PATH, "caller.yml"),
        ("command-result", "result"),
        ("command-stdout", "command-stdout"),
    ] {
        if let Ok(bytes) = fs::read(driver.path().join(source)) {
            let mut output = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(directory.join(format!("{label}.{extension}")))
                .unwrap();
            output.write_all(&bytes).unwrap();
        }
    }
}

#[test]
fn combined_command_native_matrix() {
    let _serial = TERMINAL.lock().unwrap();
    let artifacts = artifact_directory();
    for width in [88, 40] {
        for colour in [true, false] {
            for case in [
                "pre-cancel",
                "try-no",
                "manual-no",
                "post-cancel",
                "manual-post-cancel",
                "unguided",
                "explicit-refused",
            ] {
                let label = format!(
                    "{case}-{width}-{}",
                    if colour { "colour" } else { "no-colour" }
                );
                let mut driver = Driver::new(case, width, colour);
                let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    drive(&mut driver, case);
                    verify_files(&driver, case);
                    verify_outcome(&driver, case, colour);
                }));
                if let Err(error) = checked {
                    eprintln!(
                        "Combined case {label} failed; actual PTY transcript:\n{}",
                        plain(&driver.capture)
                    );
                    retain_frames(artifacts.as_deref(), &label, &driver, true);
                    std::panic::resume_unwind(error);
                }
                if matches!(case, "try-no" | "manual-no") {
                    // Eight representative raw captures if artifact output is
                    // explicitly enabled: two cases × two widths × two palettes.
                    retain_frames(artifacts.as_deref(), &label, &driver, false);
                }
            }
        }
    }
}
