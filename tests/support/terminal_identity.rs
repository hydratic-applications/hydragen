use std::ffi::OsString;
use std::fs;
use std::io::{self, Read, Seek};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use portable_pty::CommandBuilder;
use serde_json::Value;
use tempfile::{TempDir, tempdir};

pub const DEFAULT_AUTHOR: &str = "Terminal fixture author";

// This directory is deliberately a sibling fixture, never inside the init target.
// Clearing the child environment is essential: removing a few known token names
// alone would still expose real credentials, Git includes, and account settings.
pub struct IdentityFixture {
    directory: TempDir,
    github_host: Option<String>,
    git_trace: bool,
}

impl IdentityFixture {
    pub fn new() -> Self {
        let fixture = Self {
            directory: tempdir().unwrap(),
            github_host: None,
            git_trace: false,
        };
        for directory in ["bin", "home", "xdg", "gh"] {
            fs::create_dir(fixture.path().join(directory)).unwrap();
        }
        fs::write(fixture.path().join("gitconfig"), "").unwrap();
        fixture.executable("git", "exit 1\n");
        fixture.executable("gh", "exit 1\n");
        fixture
    }

    pub fn path(&self) -> &Path {
        self.directory.path()
    }

    pub fn with_github_host(mut self, host: &str) -> Self {
        self.github_host = Some(host.into());
        self
    }

    pub fn with_git_trace(mut self) -> Self {
        self.git_trace = true;
        self
    }

    pub fn git_diagnostics(&self) -> String {
        // Failure evidence is bounded and contains only fixture-owned Git
        // invocations/timing, never an inherited trace file or response payload.
        [
            "git-lifecycle",
            "git-trace.json",
            "identity-pid",
            "context-pid",
            "git-rejected",
        ]
        .into_iter()
        .map(|name| {
            let result = (|| -> io::Result<String> {
                let mut text = String::new();
                fs::File::open(self.path().join(name))?
                    .take(16 * 1024)
                    .read_to_string(&mut text)?;
                Ok(text)
            })();
            format!("{name} (first 16 KiB): {result:?}")
        })
        .collect::<Vec<_>>()
        .join("\n")
    }

    fn executable(&self, name: &str, body: &str) {
        let path = self.path().join("bin").join(name);
        // Git's optional lane shares a 500 ms production deadline. Preserve its
        // complete exported-environment evidence without forking another tool
        // inside that lane. gh keeps the existing KEY=value privacy snapshot.
        let environment = if name == "git" {
            "export -p"
        } else {
            "/usr/bin/env"
        };
        fs::write(
            &path,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$*\" >>\"$HOME/../{name}-calls\"\nif [ ! -f \"$HOME/../{name}-environment\" ]; then\n  {environment} >\"$HOME/../{name}-environment\"\n  printf '%s\\n' \"$$\" >>\"$HOME/../{name}-environment-observers\"\nfi\n{body}"
            ),
        )
        .unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }

    pub fn github(&self, profile: Value, organisations: Value) {
        self.github_with_scopes(profile, organisations, Some("read:user"));
    }

    pub fn github_with_scopes(&self, profile: Value, organisations: Value, scopes: Option<&str>) {
        let header = scopes.map_or_else(String::new, |scopes| {
            format!("X-Oauth-Scopes: {scopes}\r\n")
        });
        fs::write(
            self.path().join("profile.json"),
            format!("HTTP/2.0 200 OK\r\n{header}\r\n{profile}"),
        )
        .unwrap();
        fs::write(
            self.path().join("organisations.json"),
            organisations.to_string(),
        )
        .unwrap();
        self.executable(
            "gh",
            "case \"$*\" in\n*graphql*)\n  case \"$*\" in\n  *'viewer { login email'*)\n    if [ -f \"$HOME/../reject-viewer-email\" ]; then\n      printf '%s' '{\"errors\":[{\"type\":\"INSUFFICIENT_SCOPES\"}]}'\n      exit 1\n    fi;;\n  esac\n  /bin/cat \"$HOME/../organisations.json\";;\n*user*) /bin/cat \"$HOME/../profile.json\";;\n*) exit 1;;\nesac\n",
        );
    }

    pub fn without_tools(&self) {
        for name in ["git", "gh"] {
            fs::remove_file(self.path().join("bin").join(name)).unwrap();
        }
    }

    // Setup uses a real, local Git executable outside the child's fixture-only
    // PATH. Runtime commands still pass through an instrumented read-only gate;
    // neither setup nor discovery can inherit an account, include, or transport.
    pub fn repository(&self, directory: &Path, origins: &[&str]) {
        fs::create_dir_all(self.path().join("empty-template")).unwrap();
        self.local_git(
            directory,
            &["init", "--quiet", "--template"],
            Some(&self.path().join("empty-template")),
        );
        for origin in origins {
            self.git_config(directory, "remote.origin.url", origin);
        }
        self.enable_local_git();
    }

    pub fn git_config(&self, directory: &Path, key: &str, value: &str) {
        self.local_git(directory, &["config", "--local", "--add", key, value], None);
    }

    pub fn global_git_config(&self, key: &str, value: &str) {
        self.local_git(
            self.path(),
            &["config", "--global", "--add", key, value],
            None,
        );
        self.enable_local_git();
    }

    pub fn linked_worktree(&self, directory: &Path, linked: &Path) {
        self.git_config(directory, "user.name", "Fixture commit identity");
        self.git_config(directory, "user.email", "commit@example.invalid");
        self.local_git(
            directory,
            &[
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "--quiet",
                "--allow-empty",
                "-m",
                "Fixture root",
            ],
            None,
        );
        self.local_git(
            directory,
            &["worktree", "add", "--quiet", "-b", "fixture-linked"],
            Some(linked),
        );
    }

    fn local_git(&self, directory: &Path, arguments: &[&str], last: Option<&Path>) {
        let mut command = Command::new(real_git());
        command
            .current_dir(directory)
            .args(arguments)
            .env_clear()
            .env("HOME", self.path().join("home"))
            .env("XDG_CONFIG_HOME", self.path().join("xdg"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", self.path().join("gitconfig"))
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_AUTHOR_DATE", "2000-01-01T00:00:00Z")
            .env("GIT_COMMITTER_DATE", "2000-01-01T00:00:00Z");
        if let Some(last) = last {
            command.arg(last);
        }
        let output = bounded_output(command);
        assert!(
            output.status.success(),
            "fixture Git {arguments:?}: {output:?}"
        );
    }

    fn enable_local_git(&self) {
        fs::write(
            self.path().join("git-executable"),
            real_git().as_os_str().as_encoded_bytes(),
        )
        .unwrap();
        let link = self.path().join("bin/git");
        fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(native_git_gate(), link).unwrap();
    }

    pub fn delay_git(&self, kind: &str, seconds: &str) {
        assert!(matches!(kind, "identity" | "context"));
        fs::write(
            self.path().join(format!("delay-{kind}")),
            format!("{seconds}\n"),
        )
        .unwrap();
    }

    pub fn calls(&self, tool: &str) -> String {
        assert!(matches!(tool, "git" | "gh"));
        fs::read_to_string(self.path().join(format!("{tool}-calls"))).unwrap_or_default()
    }

    pub fn assert_read_only_git(&self) {
        assert!(
            !self.path().join("git-rejected").exists(),
            "unrecognised Git command: {}",
            fs::read_to_string(self.path().join("git-rejected")).unwrap_or_default()
        );
        let calls = self.calls("git");
        // Capture real child environments once per executable, not by adding an
        // observer subprocess to every bounded Git command. Invocation logging
        // remains per command; the existing privacy assertions inspect the dump.
        for tool in ["git", "gh"] {
            let observers =
                fs::read_to_string(self.path().join(format!("{tool}-environment-observers")))
                    .unwrap_or_default();
            assert_eq!(
                observers.lines().count(),
                usize::from(!self.calls(tool).is_empty()),
                "{tool}: environment was not captured exactly once"
            );
        }
        assert!(
            calls
                .lines()
                .next()
                .is_some_and(|line| line.contains("^(author|user)")),
            "identity must precede optional context: {calls}"
        );
        for forbidden in [
            "fetch",
            "ls-remote",
            "credential",
            "checkout",
            "set-url",
            " auth ",
        ] {
            assert!(!calls.contains(forbidden), "{calls}");
        }
    }

    pub fn apply(&self, command: &mut CommandBuilder) {
        self.apply_with_profile(command, std::env::var_os("LLVM_PROFILE_FILE"));
    }

    fn apply_with_profile(&self, command: &mut CommandBuilder, profile: Option<OsString>) {
        command.env_clear();
        // Keep the instrumented child's counters without inheriting identity or
        // config. LLVM, not this fixture, interprets placeholders such as %p/%m.
        if let Some(profile) = profile {
            command.env("LLVM_PROFILE_FILE", profile);
        }
        command.env("PATH", self.path().join("bin"));
        command.env("HOME", self.path().join("home"));
        command.env("XDG_CONFIG_HOME", self.path().join("xdg"));
        command.env("GH_CONFIG_DIR", self.path().join("gh"));
        if let Some(host) = &self.github_host {
            command.env("GH_HOST", host);
        }
        command.env("GIT_CONFIG_NOSYSTEM", "1");
        command.env("GIT_CONFIG_GLOBAL", self.path().join("gitconfig"));
        // Diagnostic-only, fixture-owned tracing. Never inherit an ambient Git
        // trace target or include it in an ordinary terminal run.
        if self.git_trace || std::env::var_os("HYDRAGEN_CONTEXT_TRACE").is_some() {
            command.env("GIT_TRACE2_EVENT", self.path().join("git-trace.json"));
        }
        command.env("GIT_AUTHOR_NAME", DEFAULT_AUTHOR);
        command.env("LANG", "en_US.UTF-8");
        command.env("LC_ALL", "en_US.UTF-8");
    }
}

fn native_git_gate() -> &'static Path {
    static GATE: OnceLock<(TempDir, PathBuf)> = OnceLock::new();
    &GATE.get_or_init(|| {
        let directory = tempdir().unwrap();
        let source = directory.path().join("git_gate.rs");
        let executable = directory.path().join("git-gate");
        // Record actual environments and invocations, then exec real Git without
        // a shell or observer subprocess. No Git result is cached or substituted.
        fs::write(&source, r#"
use std::{env, fs, io::{self, Write}, path::{Path, PathBuf}, process::Command, thread, time::{Duration, SystemTime, UNIX_EPOCH}};
use std::os::unix::{ffi::OsStringExt, process::CommandExt};
fn trace(root: &Path, phase: &str, args: &[String]) -> io::Result<()> {
    if env::var_os("GIT_TRACE2_EVENT").is_some() {
        writeln!(fs::OpenOptions::new().create(true).append(true).open(root.join("git-lifecycle"))?,
            "{} {} {phase} {}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(),
            std::process::id(), args.join(" "))?;
    }
    Ok(())
}
fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args == ["--fixture-ready"] { return Ok(()); }
    let root = PathBuf::from(env::var_os("HOME").unwrap()).parent().unwrap().to_owned();
    trace(&root, "gate-start", &args)?;
    let text = args.join(" ");
    writeln!(fs::OpenOptions::new().create(true).append(true).open(root.join("git-calls"))?, "{text}")?;
    match fs::OpenOptions::new().write(true).create_new(true).open(root.join("git-environment")) {
        Ok(mut file) => {
            for (key, value) in env::vars_os() {
                file.write_all(key.as_encoded_bytes())?; file.write_all(b"=")?;
                file.write_all(value.as_encoded_bytes())?; file.write_all(b"\n")?;
            }
            writeln!(fs::OpenOptions::new().create(true).append(true).open(root.join("git-environment-observers"))?, "{}", std::process::id())?;
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    let kind = if args == ["config", "--null", "--show-scope", "--show-origin", "--includes", "--get-regexp", "^(author|user)\\.(name|email)$"] {
        "identity"
    } else if args == ["rev-parse", "--is-inside-work-tree", "--is-bare-repository", "--show-toplevel"]
        || args == ["remote", "get-url", "--all", "origin"] {
        "context"
    } else if args == ["config", "--null", "--includes", "--get-regexp", "^(remote\\.origin\\.url|url\\..*\\.insteadof)$"] {
        "config"
    } else {
        writeln!(fs::OpenOptions::new().create(true).append(true).open(root.join("git-rejected"))?, "{text}")?;
        std::process::exit(94);
    };
    if let Ok(delay) = fs::read_to_string(root.join(format!("delay-{kind}"))) {
        fs::write(root.join(format!("{kind}-pid")), format!("{}\n", std::process::id()))?;
        trace(&root, "delay-start", &args)?;
        thread::sleep(Duration::from_secs_f64(delay.trim().parse().unwrap()));
        trace(&root, "delay-finished", &args)?;
    }
    let git = std::ffi::OsString::from_vec(fs::read(root.join("git-executable"))?);
    trace(&root, "git-exec", &args)?;
    Err(Command::new(git).args(args).exec())
}
"#).unwrap();
        let mut compile = Command::new("rustc");
        compile.args(["--edition=2024", "-O"]).arg(&source).arg("-o").arg(&executable);
        let output = bounded_output(compile);
        assert!(output.status.success(), "fixture native Git gate failed to compile: {output:?}");
        // Warm the stable executable before any production deadline. The probe
        // has no fixture inputs and performs no Git or identity read.
        let mut ready = Command::new(&executable);
        ready.env_clear().arg("--fixture-ready");
        let output = bounded_output(ready);
        assert!(output.status.success(), "fixture native Git gate failed readiness: {output:?}");
        (directory, executable)
    }).1
}

fn real_git() -> &'static Path {
    static GIT: OnceLock<PathBuf> = OnceLock::new();
    GIT.get_or_init(|| {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let mut candidates = Vec::new();
        #[cfg(target_os = "macos")]
        {
            // /usr/bin/git may be a developer-tool dispatcher, not Git itself.
            // Resolve the installed executable once during fixture setup so its
            // dispatcher startup cannot consume production's shared Git budget.
            let mut lookup = Command::new("/usr/bin/xcrun");
            lookup.env_clear().args(["--find", "git"]);
            let output = bounded_output(lookup);
            if output.status.success()
                && let Ok(text) = std::str::from_utf8(&output.stdout)
                && let Some(path) = text.strip_suffix('\n')
                && !path.chars().any(char::is_control)
                && Path::new(path).is_absolute()
            {
                candidates.push(PathBuf::from(path));
            }
        }
        candidates.extend([
            PathBuf::from("/usr/bin/git"),
            PathBuf::from("/opt/homebrew/bin/git"),
        ]);
        candidates.extend(std::env::split_paths(&path).map(|directory| directory.join("git")));
        for candidate in candidates {
            let Ok(candidate) = candidate.canonicalize() else {
                continue;
            };
            if !candidate.is_file() {
                continue;
            }
            let mut command = Command::new(&candidate);
            command
                .env_clear()
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .arg("--version");
            let output = bounded_output(command);
            if output.status.success() && output.stdout.starts_with(b"git version ") {
                return candidate;
            }
        }
        panic!("context integration tests require a local Git executable");
    })
    .as_path()
}

fn bounded_output(command: Command) -> Output {
    // Like the source fixture runner, regular files avoid pipe backpressure and
    // EOF waits on inherited output descriptors. Only the direct child's status
    // is awaited; capture is read after it has been reaped.
    file_backed_output(command)
        .unwrap_or_else(|error| panic!("fixture local Git command failed: {error}"))
}

fn file_backed_output(mut command: Command) -> io::Result<Output> {
    let mut stdout = tempfile::tempfile()?;
    let mut stderr = tempfile::tempfile()?;
    let mut child = command
        .stdin(Stdio::null())
        .stdout(stdout.try_clone()?)
        .stderr(stderr.try_clone()?)
        .spawn()?;
    let status = wait_setup_child(&mut child)?;
    let capture = |file: &mut fs::File| -> io::Result<Vec<u8>> {
        // These fixed local commands produce small output. Bound even a broken
        // probe's allocation/read work rather than following an appending writer.
        const LIMIT: u64 = 1024 * 1024;
        file.rewind()?;
        let mut bytes = Vec::new();
        file.take(LIMIT + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > LIMIT {
            return Err(io::Error::other("fixture local Git output exceeded 1 MiB"));
        }
        Ok(bytes)
    };
    Ok(Output {
        status,
        stdout: capture(&mut stdout)?,
        stderr: capture(&mut stderr)?,
    })
}

fn wait_setup_child(child: &mut Child) -> io::Result<ExitStatus> {
    let deadline = Instant::now() + Duration::from_secs(5);
    let result = (|| loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        if Instant::now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "fixture local Git setup exceeded its deadline",
            ));
        }
        std::thread::sleep(Duration::from_millis(5));
    })();
    if result.is_err() {
        // Polling I/O failures take the same cleanup path as timeouts. Do not
        // unwrap before attempting both termination and direct-child reaping.
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::ffi::OsStringExt;
    use std::process::Command;
    use std::time::{Duration, Instant};

    #[test]
    fn profile_forwarding_is_verbatim_and_keeps_terminal_identity_isolated() {
        let fixture = IdentityFixture::new();
        for profile in [
            Some(OsString::from_vec(
                b"/profiles/raw-\xff-%p-%m.profraw".to_vec(),
            )),
            Some(OsString::new()),
            None,
        ] {
            let mut command = CommandBuilder::new("unused");
            command.env("GH_TOKEN", "inherited-private-token");
            command.env("GITHUB_TOKEN", "inherited-private-token");
            command.env("GH_CONFIG_DIR", "/private/gh-config");
            command.env("GIT_CONFIG_GLOBAL", "/private/git-config");
            command.env("GIT_CONFIG_COUNT", "1");
            command.env("LLVM_PROFILE_FILE", "inherited-profile-must-be-cleared");
            fixture.apply_with_profile(&mut command, profile.clone());
            assert_eq!(command.get_env("LLVM_PROFILE_FILE"), profile.as_deref());
            for key in ["GH_TOKEN", "GITHUB_TOKEN", "GIT_CONFIG_COUNT"] {
                assert_eq!(command.get_env(key), None, "{key}");
            }
            assert_eq!(
                command.get_env("GH_CONFIG_DIR"),
                Some(fixture.path().join("gh").as_os_str())
            );
            assert_eq!(
                command.get_env("GIT_CONFIG_GLOBAL"),
                Some(fixture.path().join("gitconfig").as_os_str())
            );
            assert_eq!(
                command.get_env("PATH"),
                Some(fixture.path().join("bin").as_os_str())
            );
        }
    }

    #[test]
    fn instrumented_terminal_child_writes_forwarded_profile_outside_init_target() {
        let fixture = IdentityFixture::new();
        let target = fixture.path().join("init-target");
        let profiles = fixture.path().join("profiles");
        fs::create_dir(&target).unwrap();
        fs::create_dir(&profiles).unwrap();
        let source = fixture.path().join("profile_probe.rs");
        let executable = fixture.path().join("profile-probe");
        fs::write(
            &source,
            r#"fn main() {
    assert_eq!(std::env::var_os("LLVM_PROFILE_FILE"), std::env::args_os().nth(1));
    assert!(std::env::var_os("GH_TOKEN").is_none());
    assert!(std::env::var_os("GITHUB_TOKEN").is_none());
    assert!(std::env::var_os("GIT_CONFIG_COUNT").is_none());
}"#,
        )
        .unwrap();
        let compiled = Command::new("rustc")
            .args(["-C", "instrument-coverage"])
            .arg(&source)
            .arg("-o")
            .arg(&executable)
            .output()
            .unwrap();
        assert!(compiled.status.success(), "{compiled:?}");
        let profile = profiles.join("terminal-%p-%m.profraw").into_os_string();
        let mut command = CommandBuilder::new(&executable);
        command.arg(&profile);
        command.cwd(&target);
        command.env("GH_TOKEN", "inherited-private-token");
        command.env("GITHUB_TOKEN", "inherited-private-token");
        command.env("GIT_CONFIG_COUNT", "1");
        fixture.apply_with_profile(&mut command, Some(profile.clone()));
        assert_eq!(
            command.get_env("LLVM_PROFILE_FILE"),
            Some(profile.as_os_str())
        );
        let _session = crate::TERMINAL_SESSION
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let terminal = portable_pty::native_pty_system()
            .openpty(portable_pty::PtySize::default())
            .unwrap();
        let mut child = terminal.slave.spawn_command(command).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            if Instant::now() >= deadline {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("instrumented terminal child did not exit");
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        assert!(status.success(), "{status:?}");
        let files: Vec<_> = fs::read_dir(&profiles).unwrap().collect();
        assert_eq!(files.len(), 1);
        let output = files[0].as_ref().unwrap();
        let filename = output.file_name().into_string().unwrap();
        assert!(filename.starts_with("terminal-") && filename.ends_with(".profraw"));
        assert!(!filename.contains('%'), "{filename}");
        let bytes = output.metadata().unwrap().len();
        assert!(bytes > 0);
        assert_eq!(fs::read_dir(&target).unwrap().count(), 0);
        println!(
            "Terminal forwarding proof: {bytes} profile bytes outside init target; no default profile in target"
        );
    }
}
