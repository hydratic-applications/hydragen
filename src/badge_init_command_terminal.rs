//! Unregistered Unix test parent for the fixed guided-init child protocol.
//! Mirrors the explicit command's bounded PTY harness; no production interface,
//! live Git/provider/clipboard/API work or availability switch is introduced.
#![cfg(all(test, unix))]

use hydragen::{
    LayerManifestFormat,
    badges::{service, workflow},
    compatibility, layer_manifest,
};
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

const DRIVER: &str = "badge_install_command::init::tests::combined_terminal_driver";
const INSTALL: &str = "Install the Hydragen badge in your README?";
const FORMAT: &str = "Layer manifest format";
const ENFORCEMENT: &str = "Make this badge check";
const INITIAL_README: &str = "# Example\n\nOrdinary prose.\n";
const COMPLETED: &str = "Layer initialised, layer manifest created at: layer.yaml";
const INIT_CANCELLED: &str = "Layer initialisation cancelled.";
const BADGE_CANCELLED: &str = "Support badge setup cancelled.";
const LIMIT: Duration = Duration::from_secs(10);
const CLEANUP: Duration = Duration::from_millis(500);
const CAPTURE: usize = 512 * 1024;
static TERMINAL: Mutex<()> = Mutex::new(());

fn plain(bytes: &[u8]) -> String {
    console::strip_ansi_codes(&String::from_utf8_lossy(bytes))
        .into_owned()
        .replace('\r', "")
}

// Comparison only: remove native frame prefixes across narrow continuation
// rows. Saved raw bytes and plain native frames are never reconstructed.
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
        command.env("HYDRAGEN_BADGE_INIT_COMMAND_TEST_ROOT", &root);
        command.env("HYDRAGEN_BADGE_INIT_COMMAND_TEST_CASE", case);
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
        // Match the physical root handed to the child; never feed TempDir's
        // possible /var alias to the strict no-symlink filesystem checker.
        &self.root
    }
    fn text(&self) -> String {
        readable(&self.capture)
    }
    fn append(&mut self, bytes: Vec<u8>) {
        assert!(
            self.capture.len() + bytes.len() <= CAPTURE,
            "init capture limit"
        );
        self.capture.extend(bytes);
    }
    fn pump(&mut self) {
        assert!(
            !self.overflow.load(Ordering::Acquire),
            "init reader capture overflow"
        );
        assert!(
            Instant::now() < self.until - CLEANUP,
            "init PTY deadline, cleanup reserved\n{}",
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
                    "init child exited {status:?} before prompt {label:?}\n{}",
                    plain(&self.capture)
                );
            }
        }
    }
    fn send_after(&mut self, label: &str, bytes: &[u8]) {
        self.prompt(label);
        // Wait for actual native rendering; never preload/pipeline answers.
        self.writer.as_mut().unwrap().write_all(bytes).unwrap();
        self.writer.as_mut().unwrap().flush().unwrap();
    }
    fn finish(&mut self, case: &str) {
        let status = loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                break status;
            }
            self.pump();
        };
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
            "init reader capture overflow"
        );
        assert!(
            status.success(),
            "init child assertions failed\n{}",
            plain(&self.capture)
        );
        self.reader.take().unwrap().join().unwrap();
        self.writer.take();
        self.master.take();
        // This stderr marker follows the child's termios/cancellation assertions
        // and stdout-descriptor restoration; it is not itself file-state proof.
        assert!(
            self.text()
                .contains(&format!("INIT_COMMAND_CHILD_DONE:{case}"))
        );
        assert!(self.path().join("init-command-result").is_file());
        assert!(self.path().join("init-command-stdout").is_file());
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
        // Never join a blocked reader. Dropping events releases a blocked
        // sender; terminating this fixture closes its slave. No child helpers.
    }
}

fn drive(driver: &mut Driver, case: &str) {
    match case {
        "decline-format" => {
            driver.send_after(INSTALL, b"\r"); // Actual default No.
            driver.send_after(FORMAT, b"\r"); // Actual default yaml.
        }
        "stored-no" | "post-cancel" => {
            driver.send_after(INSTALL, b"\x1b[D\r");
            driver.send_after(FORMAT, b"\r");
            driver.send_after(
                ENFORCEMENT,
                if case == "stored-no" { b"\r" } else { b"\x03" },
            );
        }
        "pre-cancel" => driver.send_after(INSTALL, b"\x03"),
        _ => unreachable!(),
    }
    driver.finish(case);
}

fn read_artifact(root: &Path, name: &str) -> String {
    fs::read_to_string(root.join(name)).unwrap_or_else(|error| panic!("{name}: {error}"))
}

fn verify_layer_manifest(root: &Path) -> String {
    for format in LayerManifestFormat::ALL {
        if format != LayerManifestFormat::Yaml {
            assert!(
                !root.join(format.filename()).exists(),
                "only selected yaml may be created"
            );
        }
    }
    let discovery = layer_manifest::discover(root).unwrap();
    assert_eq!(
        discovery.selected().unwrap().format,
        LayerManifestFormat::Yaml
    );
    let loaded = discovery
        .load()
        .expect("actual init layer must pass operational/schema checks");
    assert_eq!(loaded.path, root.canonicalize().unwrap().join("layer.yaml"));
    assert_eq!(loaded.metadata.name, "example-layer");
    let generated = compatibility::init_requirement().unwrap();
    assert_eq!(loaded.compatibility, generated);
    assert_eq!(loaded.document["hydragen"], generated);
    // Derive the complete expected declaration/configuration from the maintained
    // generator, not a duplicated =0.1.0 acceptance/default rule. Optional fixture
    // metadata is schema-validated and retained rather than invented here.
    assert_eq!(
        loaded.document,
        layer_manifest::init_document(&loaded.metadata).unwrap()
    );
    assert_eq!(
        fs::read(root.join("layer.yaml")).unwrap(),
        layer_manifest::encode_metadata(&loaded.metadata, LayerManifestFormat::Yaml).unwrap()
    );
    generated.to_owned()
}

fn verify_files(driver: &Driver, case: &str) {
    let root = driver.path();
    assert_eq!(
        root,
        root.canonicalize().unwrap(),
        "parent and child share the physical fixture root"
    );
    let readme = fs::read_to_string(root.join("README.md")).unwrap();
    let caller_path = root.join(workflow::CALLER_PATH);
    if case == "pre-cancel" {
        for format in LayerManifestFormat::ALL {
            assert!(
                !root.join(format.filename()).exists(),
                "pre-create cancellation wrote a layer"
            );
        }
        assert_eq!(readme, INITIAL_README);
        assert!(!caller_path.exists());
        assert!(!root.join(".github").exists());
        return;
    }
    let declaration = verify_layer_manifest(root);
    if case == "decline-format" {
        assert_eq!(readme, INITIAL_README);
        assert!(!caller_path.exists());
        assert!(!root.join(".github").exists());
        assert!(matches!(
            service::check(root).result,
            Err(service::Error::MissingBadge { .. })
        ));
    } else {
        assert_ne!(readme, INITIAL_README);
        assert!(readme.starts_with("# Example\n"));
        assert!(readme.ends_with("Ordinary prose.\n"));
        assert_eq!(readme.matches("Ordinary prose.").count(), 1);
        let caller = fs::read_to_string(caller_path).expect("actual managed caller retained");
        let recognized =
            workflow::recognize_caller(&caller).expect("actual dedicated read-only caller");
        // Retain the actual recognized lexical fixture pin; this is neither
        // publication evidence nor permission to fabricate a production pin.
        let release = workflow::ReleaseParameters::new(
            env!("CARGO_PKG_VERSION"),
            env!("CARGO_PKG_VERSION"),
            recognized.recipe_sha(),
        )
        .unwrap();
        assert_eq!(caller, workflow::render_caller(&release));
        let checked = service::check(root)
            .result
            .expect("actual stored-text badge must be current");
        assert_eq!(checked.layer_name, "example-layer");
        assert_eq!(checked.declaration, declaration);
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

fn verify_outcome(driver: &Driver, case: &str, colour: bool) {
    let root = driver.path();
    let text = driver.text();
    let success = matches!(case, "decline-format" | "stored-no");
    assert_eq!(
        read_artifact(root, "init-command-result"),
        if success { "ok" } else { "error" }
    );
    assert!(
        fs::read(root.join("init-command-stdout"))
            .unwrap()
            .is_empty(),
        "guided init command-owned stdout must be strictly empty, not libtest output"
    );
    // This counter is specified to increment only inside the actual fixture
    // preparation supplier. It is not inferred from a marker or no-op constructor.
    assert_eq!(
        read_artifact(root, "init-provider-starts"),
        if matches!(case, "decline-format" | "pre-cancel") {
            "0"
        } else {
            "1"
        }
    );
    if case == "pre-cancel" {
        assert!(!root.join("init-command-observed").exists());
        assert!(!root.join("init-command-executed").exists());
    } else {
        assert_eq!(read_artifact(root, "init-command-observed"), "1");
        if case == "decline-format" {
            assert!(!root.join("init-command-executed").exists());
        } else {
            assert_eq!(read_artifact(root, "init-command-executed"), "1");
        }
    }
    // Actual filesystem checks above are independent of these stage markers.
    assert_eq!(text.matches(COMPLETED).count(), usize::from(success));
    assert_eq!(
        text.matches(INIT_CANCELLED).count(),
        usize::from(case == "pre-cancel")
    );
    assert_eq!(
        text.matches(BADGE_CANCELLED).count(),
        usize::from(case == "post-cancel")
    );
    assert!(
        !text.contains("Support badge setup completed"),
        "init must not acquire the explicit command's separate successful outro"
    );
    assert!(
        !text.contains("Attempt to copy"),
        "automatic init fixture must not enter handoff"
    );
    assert!(!text.contains("Attempting clipboard copy"));
    match case {
        "decline-format" => {
            assert!(text.contains(FORMAT));
            assert!(!text.contains(ENFORCEMENT));
        }
        "stored-no" => {
            assert!(text.contains(ENFORCEMENT));
            assert!(!text.contains("Layer initialisation cancelled"));
            assert!(!text.contains("Required check configured on GitHub"));
        }
        "pre-cancel" => {
            assert!(!text.contains(FORMAT));
            assert!(!text.contains(ENFORCEMENT));
            assert!(text.contains("No files were changed.") || text.contains("No files changed."));
        }
        "post-cancel" => {
            assert!(text.contains(ENFORCEMENT));
            assert!(text.contains("Layer manifest already created:"));
            assert!(text.contains("Already created:"));
            assert!(text.contains("Already updated:"));
            assert!(text.contains("Manual README edits were not undone."));
            assert!(!text.contains("No files were changed"));
            assert!(!text.contains("No files changed"));
            assert!(!text.contains("Hydragen did not change any files."));
        }
        _ => unreachable!(),
    }
    if !colour {
        let raw = String::from_utf8_lossy(&driver.capture);
        for code in ["\x1b[31m", "\x1b[32m", "\x1b[36m", "\x1b[1;36m"] {
            assert!(!raw.contains(code), "NO_COLOR must disable colour");
        }
    }
}

// Parent-only, test-only capture option. The child/release code never reads it.
fn artifact_directory() -> Option<PathBuf> {
    let requested = std::env::var_os("HYDRAGEN_BADGE_INIT_COMMAND_CAPTURE_DIR")?;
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
        "capture directory outside approved temporary folder"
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
        ("init-command-result", "result"),
        ("init-command-stdout", "command-stdout"),
        ("init-provider-starts", "provider-starts"),
        ("init-command-observed", "observed"),
        ("init-command-executed", "executed"),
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
fn native_init_command_matrix() {
    let _serial = TERMINAL.lock().unwrap();
    let artifacts = artifact_directory();
    for width in [88, 40] {
        for colour in [true, false] {
            for case in ["decline-format", "stored-no", "pre-cancel", "post-cancel"] {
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
                        "Init case {label} failed; actual PTY transcript:\n{}",
                        plain(&driver.capture)
                    );
                    retain_frames(artifacts.as_deref(), &label, &driver, true);
                    std::panic::resume_unwind(error);
                }
                if matches!(case, "decline-format" | "stored-no") {
                    // Eight representative raw captures when explicitly enabled.
                    retain_frames(artifacts.as_deref(), &label, &driver, false);
                }
            }
        }
    }
}
