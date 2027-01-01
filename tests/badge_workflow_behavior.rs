//! Local composition fixtures, not a GitHub Actions/event interpreter.
//!
//! These exercise the maintained trigger/checkout/validator contract against the
//! real offline CLI and actual local commit data. They neither execute recipe
//! shell/install steps nor establish hosted scheduling, check identity, published
//! installation, merge-queue behavior, or socket-level network isolation.

use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Output, Stdio},
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
    time::{Duration, Instant},
};

use hydragen::{
    LayerManifestFormat as Format,
    badges::{self, Style, workflow},
};
use serde_json::{Value, json};

// Lexical test inputs only: neither this SHA nor these versions establish a
// published package, recipe release, or production installation availability.
const FIXTURE_RECIPE_SHA: &str = "0123456789abcdef0123456789abcdef01234567";
const DECLARATION: &str = "=999999999999999999999999999999999.0.0";
const STALE: &str = "=1.0.0";
const PROCESS_TIME: Duration = Duration::from_secs(10);
const CLEANUP_TIME: Duration = Duration::from_secs(1);
const POLL: Duration = Duration::from_millis(5);
const OUTPUT_LIMIT: usize = 64 * 1024;
const CHECK_ARGS: [&str; 4] = ["--non-interactive", "repo", "check", "badge"];

#[derive(Clone, Copy, Debug)]
enum Event {
    PullRequest,
    Push,
    Manual,
    MergeGroup,
}

impl Event {
    const ALL: [Self; 4] = [
        Self::PullRequest,
        Self::Push,
        Self::Manual,
        Self::MergeGroup,
    ];

    fn key(self) -> &'static str {
        match self {
            Self::PullRequest => "pull_request",
            Self::Push => "push",
            Self::Manual => "workflow_dispatch",
            Self::MergeGroup => "merge_group",
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Outcome {
    Matching,
    Stale,
    Missing,
    Ambiguous,
}

impl Outcome {
    const ALL: [Self; 4] = [Self::Matching, Self::Stale, Self::Missing, Self::Ambiguous];
}

struct Contract {
    caller: Value,
}

fn yaml(source: &str) -> Value {
    assert!(
        !source.contains("@@"),
        "render workflow substitution tokens before strict YAML parsing"
    );
    let options = serde_saphyr::options! {
        strict_booleans: true,
        duplicate_keys: serde_saphyr::DuplicateKeyPolicy::Error,
        merge_keys: serde_saphyr::MergeKeyPolicy::Error,
    };
    serde_saphyr::from_str_with_options(source, options).unwrap()
}

impl Contract {
    fn maintained() -> Self {
        let parameters = workflow::ReleaseParameters::new(
            "0.1.0-fixture.1",
            "0.2.0-fixture.2",
            FIXTURE_RECIPE_SHA,
        )
        .unwrap();
        // Parse actual maintained renderings, never the unrendered templates:
        // the caller's unquoted @@REPOSITORY@@ token is not valid YAML.
        let rendered_caller = workflow::render_caller(&parameters);
        let rendered_recipe = workflow::render_recipe(&parameters);
        let caller = yaml(&rendered_caller);
        let recipe = yaml(&rendered_recipe);
        assert_eq!(
            workflow::recognize_caller(&rendered_caller)
                .unwrap()
                .recipe_sha(),
            FIXTURE_RECIPE_SHA
        );
        // Admit only the maintained narrow shape, not a generic YAML scheduler.
        let events = caller["on"].as_object().expect("caller event mapping");
        assert_eq!(events.len(), Event::ALL.len());
        let jobs = caller["jobs"].as_object().expect("caller jobs");
        assert_eq!(jobs.len(), 1);
        let caller_job = jobs["badge"].as_object().expect("caller badge job");
        assert_eq!(
            caller_job["uses"],
            format!(
                "{}/{}@{FIXTURE_RECIPE_SHA}",
                badges::DESTINATION
                    .strip_prefix("https://github.com/")
                    .unwrap(),
                workflow::RECIPE_PATH
            )
        );
        assert_eq!(caller_job["name"], workflow::CALLER_JOB_NAME);
        assert!(!caller_job.contains_key("if"));
        assert!(!caller_job.contains_key("continue-on-error"));
        assert_eq!(recipe["on"], json!({"workflow_call": null}));
        let jobs = recipe["jobs"].as_object().expect("recipe jobs");
        assert_eq!(jobs.len(), 1);
        let job = jobs["check"].as_object().expect("recipe check job");
        assert_eq!(job["name"], workflow::RECIPE_JOB_NAME);
        assert_eq!(
            format!(
                "{} / {}",
                caller_job["name"].as_str().unwrap(),
                job["name"].as_str().unwrap()
            ),
            workflow::REQUIRED_CONTEXT
        );
        assert!(!job.contains_key("if"));
        assert!(!job.contains_key("continue-on-error"));
        let steps = job["steps"].as_array().expect("recipe steps");
        assert_eq!(steps.len(), 3);
        for step in steps {
            let step = step.as_object().expect("recipe step");
            assert!(!step.contains_key("if"));
            assert!(!step.contains_key("continue-on-error"));
        }
        // This maps the fixture's explicit selected SHA to checkout input. It
        // does not derive real github.sha values from PR or merge-group payloads.
        assert_eq!(steps[1]["with"]["ref"], "${{ github.sha }}");
        assert_eq!(steps[1]["with"]["persist-credentials"], false);
        assert_eq!(steps[2]["working-directory"], "${{ github.workspace }}");
        assert_eq!(
            steps[2]["env"]["HYDRAGEN_TRUSTED_ROOT"],
            "${{ steps.install.outputs.root }}"
        );
        // Do not execute or interpret shell. A changed validator needs review,
        // rather than accidentally leaving this harness testing an old command.
        assert_eq!(
            steps[2]["run"].as_str().unwrap().trim(),
            concat!(
                "/usr/bin/env -i HOME=\"$HYDRAGEN_TRUSTED_ROOT/home\" PATH=/usr/bin:/bin \\\n",
                "  \"$HYDRAGEN_TRUSTED_ROOT/install/bin/hydragen\" --non-interactive repo check badge"
            )
        );
        Self { caller }
    }

    fn admits(&self, event: Event) {
        let events = self.caller["on"].as_object().unwrap();
        let configuration = events.get(event.key()).expect("event must be selected");
        // Non-null configuration could introduce paths, branches or types. Do
        // not pretend a changed/filtered trigger still admits these fixtures.
        assert!(configuration.is_null(), "{event:?}: filtered/changed event");
    }
}

/// Retain direct-child ownership during bounded waits and failure unwinding.
/// There is deliberately no claim about arbitrary descendant containment.
struct Running {
    child: Child,
    stop_deadline: Option<Instant>,
}

impl Running {
    fn stop(&mut self, until: Instant) -> bool {
        let until = *self.stop_deadline.get_or_insert(until);
        if matches!(self.child.try_wait(), Ok(Some(_))) {
            return true;
        }
        let _ = self.child.kill();
        loop {
            match self.child.try_wait() {
                Ok(Some(_)) => return true,
                Err(_) => return false,
                Ok(None) if Instant::now() >= until => return false,
                Ok(None) => thread::sleep(POLL),
            }
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if !self.stop(Instant::now() + CLEANUP_TIME) {
            eprintln!("workflow fixture direct-child cleanup remains unacknowledged");
        }
    }
}

fn reader(pipe: impl Read + Send + 'static) -> Receiver<io::Result<Vec<u8>>> {
    let (send, receive) = mpsc::sync_channel(1);
    thread::spawn(move || {
        // Cap retained output and close this pipe on overflow; never read an
        // unbounded stream into memory or join a blocked reader indefinitely.
        let mut bytes = Vec::new();
        let result = pipe.take((OUTPUT_LIMIT + 1) as u64).read_to_end(&mut bytes);
        let _ = send.send(result.map(|_| bytes));
    });
    receive
}

fn poll_output(
    receive: &Receiver<io::Result<Vec<u8>>>,
    output: &mut Option<Vec<u8>>,
) -> Result<(), &'static str> {
    if output.is_some() {
        return Ok(());
    }
    match receive.try_recv() {
        Ok(Ok(bytes)) if bytes.len() <= OUTPUT_LIMIT => *output = Some(bytes),
        Ok(Ok(_)) => return Err("child output exceeded 64 KiB per stream"),
        Ok(Err(_)) => return Err("child output read failed"),
        Err(TryRecvError::Disconnected) => return Err("child output reader disconnected"),
        Err(TryRecvError::Empty) => (),
    }
    Ok(())
}

fn capture(mut command: Command) -> Output {
    let mut child = Running {
        child: command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn isolated fixture child"),
        stop_deadline: None,
    };
    let stdout = reader(child.child.stdout.take().unwrap());
    let stderr = reader(child.child.stderr.take().unwrap());
    let mut out = None;
    let mut err = None;
    let mut status: Option<ExitStatus> = None;
    let deadline = Instant::now() + PROCESS_TIME;
    let failure = loop {
        if let Err(reason) = poll_output(&stdout, &mut out) {
            break reason;
        }
        if let Err(reason) = poll_output(&stderr, &mut err) {
            break reason;
        }
        if status.is_none() {
            match child.child.try_wait() {
                Ok(observed) => status = observed,
                Err(_) => break "child status observation failed",
            }
        }
        if let Some(status) = status
            && out.is_some()
            && err.is_some()
        {
            return Output {
                status,
                stdout: out.unwrap(),
                stderr: err.unwrap(),
            };
        }
        if Instant::now() >= deadline {
            break "child execution/output deadline exceeded";
        }
        thread::sleep(POLL);
    };
    let until = Instant::now() + CLEANUP_TIME;
    let reaped = child.stop(until);
    // Pipe acknowledgement shares this cleanup deadline; no unbounded joins.
    while Instant::now() < until && (out.is_none() || err.is_none()) {
        let _ = poll_output(&stdout, &mut out);
        let _ = poll_output(&stderr, &mut err);
        thread::sleep(POLL);
    }
    panic!(
        "{failure}; direct child reaped={reaped}, stdout acknowledged={}, stderr acknowledged={}",
        out.is_some(),
        err.is_some()
    );
}

fn git_executable() -> PathBuf {
    let path = std::env::var_os("PATH").expect("Git must be available for these fixtures");
    for directory in std::env::split_paths(&path) {
        let candidate = directory.join(if cfg!(windows) { "git.exe" } else { "git" });
        if candidate.is_file() {
            return candidate
                .canonicalize()
                .expect("resolve real Git executable");
        }
    }
    panic!("Git must be available for workflow behavior fixtures");
}

struct Fixture {
    _temporary: tempfile::TempDir,
    root: PathBuf,
    home: PathBuf,
    hooks: PathBuf,
    git: PathBuf,
    path: OsString,
}

impl Fixture {
    fn new() -> Self {
        let temporary = tempfile::tempdir().unwrap();
        let base = temporary.path().to_owned();
        // Unix root inspection uses physical paths. On Windows, keep tempfile's
        // ordinary drive path: canonicalize produces a \\?\ path that is unsuitable
        // for Git's HOME/config inputs, even though Rust can use it for file I/O.
        #[cfg(not(windows))]
        let base = base.canonicalize().unwrap();
        let root = base.join("repository");
        let home = base.join("home");
        let hooks = base.join("empty-hooks-and-template");
        for directory in [&root, &home, &hooks] {
            fs::create_dir(directory).unwrap();
        }
        fs::write(home.join("empty-git-config"), "").unwrap();
        let git = git_executable();
        let mut paths = vec![git.parent().unwrap().to_owned()];
        if cfg!(unix) {
            paths.extend([PathBuf::from("/usr/bin"), PathBuf::from("/bin")]);
        }
        if let Some(system_root) = std::env::var_os("SystemRoot") {
            paths.push(PathBuf::from(system_root).join("System32"));
        }
        let fixture = Self {
            _temporary: temporary,
            root,
            home,
            hooks,
            git,
            path: std::env::join_paths(paths).unwrap(),
        };
        let mut init = fixture.git_command();
        init.arg("init")
            .arg("--quiet")
            .arg("--template")
            .arg(&fixture.hooks);
        fixture.success(init);
        // Root inspection inherits these local safeguards, not user settings.
        for (key, value) in [
            ("core.hooksPath", fixture.hooks.to_str().unwrap()),
            ("core.fsmonitor", "false"),
            ("gc.auto", "0"),
            ("maintenance.auto", "false"),
        ] {
            let mut command = fixture.git_command();
            command.args(["config", "--local", key, value]);
            fixture.success(command);
        }
        fixture
    }

    fn environment(&self, command: &mut Command) {
        command
            .env_clear()
            .current_dir(&self.root)
            .env("PATH", &self.path)
            .env("HOME", &self.home)
            .env("USERPROFILE", &self.home)
            .env("XDG_CONFIG_HOME", &self.home)
            .env("TMPDIR", &self.home)
            .env("TEMP", &self.home)
            .env("TMP", &self.home)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", self.home.join("empty-git-config"))
            .env("GIT_CONFIG_SYSTEM", self.home.join("empty-git-config"))
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_AUTHOR_NAME", "Workflow fixture")
            .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
            .env("GIT_COMMITTER_NAME", "Workflow fixture")
            .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
            .env("GIT_AUTHOR_DATE", "2026-01-01T00:00:00Z")
            .env("GIT_COMMITTER_DATE", "2026-01-01T00:00:00Z")
            .env("CI", "true")
            .env("NO_COLOR", "1")
            .env("TERM", "dumb");
        // Windows process startup may need these OS-owned environment values.
        for key in ["SystemRoot", "WINDIR", "SystemDrive"] {
            if let Some(value) = std::env::var_os(key) {
                command.env(key, value);
            }
        }
    }

    fn git_command(&self) -> Command {
        let mut command = Command::new(&self.git);
        self.environment(&mut command);
        command
            .arg("-c")
            .arg(format!("core.hooksPath={}", self.hooks.display()))
            .args([
                "-c",
                "core.fsmonitor=false",
                "-c",
                "gc.auto=0",
                "-c",
                "maintenance.auto=false",
                "-c",
                "commit.gpgsign=false",
            ]);
        command
    }

    fn success(&self, command: Command) -> Vec<u8> {
        let output = capture(command);
        assert!(
            output.status.success(),
            "fixture Git failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        output.stdout
    }

    fn commit(&self, message: &str) -> String {
        let mut add = self.git_command();
        add.args(["add", "--all"]);
        self.success(add);
        let mut commit = self.git_command();
        commit.args(["commit", "--quiet", "--no-gpg-sign", "-m", message]);
        self.success(commit);
        let mut revision = self.git_command();
        revision.args(["rev-parse", "--verify", "HEAD"]);
        String::from_utf8(self.success(revision))
            .unwrap()
            .trim()
            .to_owned()
    }

    fn select_commit(&self, sha: &str) {
        let mut command = self.git_command();
        command.args(["checkout", "--quiet", "--detach", sha]);
        self.success(command);
        let mut revision = self.git_command();
        revision.args(["rev-parse", "--verify", "HEAD"]);
        assert_eq!(
            String::from_utf8(self.success(revision)).unwrap().trim(),
            sha
        );
    }

    fn write_state(&self, format: Format, outcome: Outcome) {
        let document = json!({
            "name": "workflow-fixture",
            "hydragen": DECLARATION,
            // Reporting must not traverse this missing source or ask this question.
            "dependencies": ["./never-resolve"],
            "questions": {"never_ask": {"type": "string"}}
        });
        let source = match format {
            Format::Yaml | Format::Yml => serde_saphyr::to_string(&document).unwrap(),
            Format::Toml => toml::to_string(&document).unwrap(),
            Format::Json => serde_json::to_string_pretty(&document).unwrap(),
            Format::Jsonc => format!("/* real JSONC comment */\n{document}\n"),
        };
        fs::write(self.root.join(format.filename()), source).unwrap();
        let badge = |declaration| {
            format!(
                "[![Declared Hydragen support]({})]({})",
                badges::stored_text(declaration, Style::Flat)
                    .unwrap()
                    .as_str(),
                badges::DESTINATION,
            )
        };
        let content = match outcome {
            Outcome::Matching => badge(DECLARATION),
            Outcome::Stale => badge(STALE),
            Outcome::Missing => "No badge has been inserted.".to_owned(),
            Outcome::Ambiguous => format!("{}\n\n{}", badge(DECLARATION), badge(DECLARATION)),
        };
        fs::write(
            self.root.join("README.md"),
            format!("# Fixture\n\n{content}\n"),
        )
        .unwrap();
    }

    fn check_unchanged(&self, event: Event, format: Format, outcome: Outcome) {
        let before = inventory(&self.root);
        let mut command = Command::new(env!("CARGO_BIN_EXE_hydragen"));
        self.environment(&mut command);
        command.args(CHECK_ARGS);
        checker_profile(
            &mut command,
            std::env::var_os("LLVM_PROFILE_FILE"),
            &self.home,
        );
        // No Git (including status) or other fixture mutation between inventories.
        let output = capture(command);
        let after = inventory(&self.root);
        assert!(
            before == after,
            "{event:?}/{format:?}/{outcome:?}: repository changed: {:?}",
            changed_entries(&before, &after),
        );
        assert_outcome(output, event, format, outcome);
    }
}

fn checker_profile(command: &mut Command, configured: Option<OsString>, home: &Path) {
    // env_clear must not redirect an instrumented checker to default.profraw in
    // its repository cwd. Retain the coverage collector's exact configured path;
    // without one, use a fixture-owned location outside the inspected repository.
    command.env(
        "LLVM_PROFILE_FILE",
        configured.unwrap_or_else(|| home.join("checker-%m-%p.profraw").into_os_string()),
    );
}

#[derive(Debug, PartialEq, Eq)]
enum Kind {
    Directory,
    File(Vec<u8>),
    Symlink(PathBuf),
}

#[derive(Debug, PartialEq, Eq)]
struct Entry {
    kind: Kind,
    permissions: fs::Permissions,
}

fn changed_entries(
    before: &BTreeMap<PathBuf, Entry>,
    after: &BTreeMap<PathBuf, Entry>,
) -> BTreeMap<PathBuf, &'static str> {
    let mut changes = BTreeMap::new();
    for (path, old) in before {
        match after.get(path) {
            None => {
                changes.insert(path.clone(), "removed");
            }
            Some(new) if old.kind != new.kind => {
                changes.insert(path.clone(), "kind or content changed");
            }
            Some(new) if old.permissions != new.permissions => {
                changes.insert(path.clone(), "permissions changed");
            }
            Some(_) => (),
        }
    }
    for path in after.keys() {
        if !before.contains_key(path) {
            changes.insert(path.clone(), "added");
        }
    }
    changes
}

#[test]
fn checker_profiles_keep_collector_paths_or_use_fixture_home_without_host_settings() {
    let temporary = tempfile::tempdir().unwrap();
    let repository = temporary.path().join("repository");
    let home = temporary.path().join("home");
    let configured = temporary.path().join("collector-%m-%p.profraw");
    for value in [Some(configured.clone().into_os_string()), None] {
        let mut command = Command::new("never-started");
        command.env_clear();
        checker_profile(&mut command, value.clone(), &home);
        let environment = command
            .get_envs()
            .map(|(key, value)| (key.to_owned(), value.unwrap().to_owned()))
            .collect::<BTreeMap<_, _>>();
        assert_eq!(environment.len(), 1);
        let output = &environment[std::ffi::OsStr::new("LLVM_PROFILE_FILE")];
        assert_eq!(
            output,
            &value.unwrap_or_else(|| home.join("checker-%m-%p.profraw").into_os_string()),
        );
        assert!(!Path::new(output).starts_with(&repository));
    }
}

#[test]
fn snapshot_difference_reports_git_entries_and_permissions_without_dumping_bytes() {
    let temporary = tempfile::tempdir().unwrap();
    let permissions = fs::metadata(temporary.path()).unwrap().permissions();
    let entry = |bytes: &[u8]| Entry {
        kind: Kind::File(bytes.to_owned()),
        permissions: permissions.clone(),
    };
    let before = BTreeMap::from([
        (PathBuf::from(".git/config"), entry(b"old")),
        (PathBuf::from("removed"), entry(b"data")),
    ]);
    let after = BTreeMap::from([
        (PathBuf::from(".git/config"), entry(b"new")),
        (PathBuf::from("default.profraw"), entry(b"profile")),
    ]);
    assert_eq!(
        changed_entries(&before, &after),
        BTreeMap::from([
            (PathBuf::from(".git/config"), "kind or content changed"),
            (PathBuf::from("default.profraw"), "added"),
            (PathBuf::from("removed"), "removed"),
        ]),
    );
    assert!(changed_entries(&before, &before).is_empty());
    let mut permissions_only = BTreeMap::from([
        (PathBuf::from(".git/config"), entry(b"new")),
        (PathBuf::from("default.profraw"), entry(b"profile")),
    ]);
    permissions_only
        .get_mut(Path::new(".git/config"))
        .unwrap()
        .permissions
        .set_readonly(!permissions.readonly());
    assert_eq!(
        changed_entries(&after, &permissions_only),
        BTreeMap::from([(PathBuf::from(".git/config"), "permissions changed")]),
    );
}

fn inventory(root: &Path) -> BTreeMap<PathBuf, Entry> {
    fn visit(root: &Path, relative: &Path, entries: &mut BTreeMap<PathBuf, Entry>) {
        let path = root.join(relative);
        let metadata = fs::symlink_metadata(&path).unwrap();
        let kind = if metadata.file_type().is_symlink() {
            Kind::Symlink(fs::read_link(&path).unwrap())
        } else if metadata.is_dir() {
            Kind::Directory
        } else {
            assert!(metadata.is_file(), "unexpected fixture entry: {relative:?}");
            Kind::File(fs::read(&path).unwrap())
        };
        let directory = matches!(kind, Kind::Directory);
        entries.insert(
            relative.to_owned(),
            Entry {
                kind,
                permissions: metadata.permissions(),
            },
        );
        if directory {
            for entry in fs::read_dir(path).unwrap() {
                visit(root, &relative.join(entry.unwrap().file_name()), entries);
            }
        }
    }
    // symlink_metadata/read_link never traverse a symlink target, including links
    // pointing outside the fixture. The .git directory is intentionally included.
    let mut entries = BTreeMap::new();
    visit(root, Path::new(""), &mut entries);
    entries
}

fn assert_outcome(output: Output, event: Event, format: Format, outcome: Outcome) {
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    let context = format!("{event:?}/{format:?}/{outcome:?}: stdout={stdout:?}, stderr={stderr:?}");
    assert!(
        !stdout.contains('\u{1b}') && !stderr.contains('\u{1b}'),
        "{context}"
    );
    match outcome {
        Outcome::Matching => {
            assert!(output.status.success(), "{context}");
            assert_eq!(
                stdout, "Support badge for workflow-fixture matches the layer declaration.\n",
                "{context}"
            );
            assert!(stderr.is_empty(), "{context}");
        }
        _ => {
            assert!(
                output.status.code().is_some_and(|code| code != 0),
                "{context}"
            );
            assert!(stdout.is_empty(), "{context}");
            assert!(stderr.contains("No files were changed."), "{context}");
            match outcome {
                Outcome::Stale => {
                    assert!(
                        stderr.contains("does not match the layer declaration"),
                        "{context}"
                    );
                    assert!(stderr.contains("hydragen repo refresh badge"), "{context}");
                    assert!(stderr.contains(DECLARATION), "{context}");
                }
                Outcome::Missing => {
                    assert!(
                        stderr.contains("No linked Hydragen support badge"),
                        "{context}"
                    );
                    assert!(stderr.contains("manually"), "{context}");
                }
                Outcome::Ambiguous => {
                    assert!(
                        stderr.contains("2 linked Hydragen support badges"),
                        "{context}"
                    );
                    assert!(stderr.contains("one unambiguous"), "{context}");
                }
                Outcome::Matching => unreachable!(),
            }
        }
    }
}

fn same_commit_case(contract: &Contract, event: Event, format: Format, outcome: Outcome) {
    contract.admits(event);
    let fixture = Fixture::new();
    let baseline_outcome = match outcome {
        Outcome::Matching => Outcome::Stale,
        _ => Outcome::Matching,
    };
    fixture.write_state(format, baseline_outcome);
    let baseline = fixture.commit("baseline with opposite consistency outcome");
    fixture.write_state(format, outcome);
    let selected = fixture.commit("selected event commit");
    assert_ne!(baseline, selected);
    fixture.select_commit(&baseline);
    fixture.select_commit(&selected);
    fixture.check_unchanged(event, format, outcome);
}

#[test]
fn workflow_event_fixtures_check_same_commit_badge_data() {
    let contract = Contract::maintained();
    for event in Event::ALL {
        for outcome in Outcome::ALL {
            same_commit_case(&contract, event, Format::Yaml, outcome);
        }
    }
}

#[test]
fn workflow_unrelated_file_event_fixtures_still_run_validation() {
    let contract = Contract::maintained();
    for event in Event::ALL {
        contract.admits(event);
        let fixture = Fixture::new();
        fixture.write_state(Format::Yaml, Outcome::Stale);
        let baseline = fixture.commit("stale badge baseline");
        let layer_before = fs::read(fixture.root.join("layer.yaml")).unwrap();
        let readme_before = fs::read(fixture.root.join("README.md")).unwrap();
        fs::write(
            fixture.root.join("unrelated.txt"),
            "Only this file changed.\n",
        )
        .unwrap();
        let selected = fixture.commit("unrelated file only");
        assert_ne!(baseline, selected);
        fixture.select_commit(&baseline);
        fixture.select_commit(&selected);
        assert_eq!(
            fs::read(fixture.root.join("layer.yaml")).unwrap(),
            layer_before
        );
        assert_eq!(
            fs::read(fixture.root.join("README.md")).unwrap(),
            readme_before
        );
        let mut changed = fixture.git_command();
        changed.args(["diff", "--name-only", &baseline, &selected, "--"]);
        assert_eq!(
            String::from_utf8(fixture.success(changed)).unwrap().trim(),
            "unrelated.txt"
        );
        fixture.check_unchanged(event, Format::Yaml, Outcome::Stale);
    }
}

#[test]
fn workflow_checker_format_fixtures_share_read_only_outcomes() {
    let contract = Contract::maintained();
    for format in [Format::Yml, Format::Toml, Format::Json, Format::Jsonc] {
        for outcome in Outcome::ALL {
            same_commit_case(&contract, Event::Push, format, outcome);
        }
    }
}
