//! Badge-only bounded local Git inspection. Never opens a transport.
//! Root confirmation retains its separate one-query, no-origin entry point.
#[cfg(test)]
use std::process::Stdio;
use std::{
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command, ExitStatus},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

const EXECUTION: Duration = Duration::from_millis(500);
const CLEANUP: Duration = crate::badge_process::CLEANUP;
const LIMIT: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    UnsafeMarker,
    Unavailable,
    Timeout,
    Overflow,
    Cleanup,
    Malformed,
    NotRoot,
}

pub fn confirm(directory: &Path) -> Result<(), Error> {
    check_marker(directory)?;
    let mut inspection = InspectionContext::new();
    let output = inspection.query(directory, Query::Root)?;
    if !output.status.success() {
        return Err(Error::Unavailable);
    }
    validate(directory, &output.stdout)
}

pub(crate) fn check_marker(directory: &Path) -> Result<(), Error> {
    let marker =
        std::fs::symlink_metadata(directory.join(".git")).map_err(|_| Error::UnsafeMarker)?;
    if marker.file_type().is_symlink() || !(marker.is_file() || marker.is_dir()) {
        return Err(Error::UnsafeMarker);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Query {
    Root,
    OriginConfig,
    EffectiveOrigin,
}

impl Query {
    pub(crate) fn arguments(self) -> &'static [&'static str] {
        match self {
            Self::Root => &[
                "rev-parse",
                "--is-inside-work-tree",
                "--is-bare-repository",
                "--show-toplevel",
            ],
            Self::OriginConfig => &[
                "config",
                "--null",
                "--includes",
                "--get-regexp",
                "^(remote\\.origin\\.url|url\\..*\\.insteadof)$",
            ],
            Self::EffectiveOrigin => &["remote", "get-url", "--all", "origin"],
        }
    }
}

pub(crate) fn command(directory: &Path, query: Query) -> Command {
    let mut command = Command::new("git");
    command
        .current_dir(directory)
        .args(query.arguments())
        .env("GIT_TERMINAL_PROMPT", "0");
    isolate_repository_routing(&mut command);
    command
}

/// One private-to-the-binary inspection: absolute deadline, aggregate capture
/// accounting, and at most the three ordered fixed queries. Cleanup of earlier
/// queries consumes this same interval; only the final 100 ms acknowledgement
/// may extend beyond it. Failed or unacknowledged observations poison the lane.
pub(crate) struct InspectionContext {
    deadline: Instant,
    total: Arc<AtomicUsize>,
    queries: usize,
    failed: bool,
}

impl InspectionContext {
    pub(crate) fn new() -> Self {
        Self {
            deadline: Instant::now() + EXECUTION,
            total: Arc::new(AtomicUsize::new(0)),
            queries: 0,
            failed: false,
        }
    }

    pub(crate) fn query(&mut self, directory: &Path, query: Query) -> Result<Captured, Error> {
        self.execute(query, command(directory, query))
    }

    pub(crate) fn query_cancellable(
        &mut self,
        directory: &Path,
        query: Query,
        phase: &crate::badge_interrupt::ReadOnlyHelperPhase<'_>,
    ) -> Result<Captured, CancellableInspectionError> {
        self.execute_cancellable(query, command(directory, query), phase)
    }

    #[cfg(test)]
    pub(crate) fn query_cancellable_fixture(
        &mut self,
        command: Command,
        phase: &crate::badge_interrupt::ReadOnlyHelperPhase<'_>,
    ) -> Result<Captured, CancellableInspectionError> {
        self.execute_cancellable(Query::Root, command, phase)
    }

    fn execute_cancellable(
        &mut self,
        query: Query,
        command: Command,
        phase: &crate::badge_interrupt::ReadOnlyHelperPhase<'_>,
    ) -> Result<Captured, CancellableInspectionError> {
        use CancellableInspectionError::{Cancelled, Inspection, Ownership};
        if self.failed {
            return Err(Inspection(Error::Unavailable));
        }
        if phase.cancellation_requested() {
            self.failed = true;
            return Err(Cancelled);
        }
        if Instant::now() >= self.deadline {
            self.failed = true;
            return Err(Inspection(Error::Timeout));
        }
        if [Query::Root, Query::OriginConfig, Query::EffectiveOrigin].get(self.queries)
            != Some(&query)
        {
            self.failed = true;
            return Err(Inspection(Error::Unavailable));
        }
        let owner = phase
            .register_origin(self.deadline + CLEANUP)
            .map_err(|cause| {
                self.failed = true;
                if matches!(
                    cause,
                    crate::badge_interrupt::InterruptSetupFailure::Cancelled
                ) {
                    Cancelled
                } else {
                    Ownership(cause)
                }
            })?;
        self.queries += 1;
        let result = bounded_capture_cancellable(
            command,
            self.deadline,
            self.total.clone(),
            phase.signal_token(),
            owner,
        );
        self.failed = match &result {
            Err(_) => true,
            Ok(captured) => {
                !captured.status.success()
                    && !(query == Query::OriginConfig
                        && captured.status.code() == Some(1)
                        && captured.stdout.is_empty()
                        && captured.stderr_empty)
            }
        };
        result
    }

    #[cfg(test)]
    pub(crate) fn query_fixture(
        &mut self,
        query: Query,
        command: Command,
    ) -> Result<Captured, Error> {
        self.execute(query, command)
    }

    fn execute(&mut self, query: Query, command: Command) -> Result<Captured, Error> {
        if self.failed {
            return Err(Error::Unavailable);
        }
        if Instant::now() >= self.deadline {
            self.failed = true;
            return Err(Error::Timeout);
        }
        if [Query::Root, Query::OriginConfig, Query::EffectiveOrigin].get(self.queries)
            != Some(&query)
        {
            self.failed = true;
            return Err(Error::Unavailable);
        }
        self.queries += 1;
        let result = bounded_capture(command, self.deadline, self.total.clone());
        self.failed = match &result {
            Err(_) => true,
            Ok(captured) => {
                !captured.status.success()
                    && !(query == Query::OriginConfig
                        && captured.status.code() == Some(1)
                        && captured.stdout.is_empty()
                        && captured.stderr_empty)
            }
        };
        result
    }
}

#[derive(Debug)]
pub(crate) enum CancellableInspectionError {
    Cancelled,
    Inspection(Error),
    Ownership(crate::badge_interrupt::InterruptSetupFailure),
}

fn bounded_capture_cancellable(
    command: Command,
    deadline: Instant,
    total: Arc<AtomicUsize>,
    signal: crate::badge_interrupt::SignalRequest,
    owner: crate::badge_interrupt::OriginOwner,
) -> Result<Captured, CancellableInspectionError> {
    use crate::badge_process::{self, Failure};
    use CancellableInspectionError::{Cancelled, Inspection};
    let abort = Arc::new(AtomicBool::new(false));
    let stop = abort.clone();
    let signal_worker = signal.clone();
    let (send, receive) = mpsc::sync_channel(1);
    let owner = Arc::new(owner);
    let worker_owner = owner.clone();
    thread::Builder::new()
        .name("badge-root-cancellable-owner".into())
        .spawn(move || {
            let result = badge_process::owned(
                command,
                || {
                    if stop.load(Ordering::Acquire) || signal_worker.is_requested() {
                        Some(Failure::Cancelled)
                    } else if total.load(Ordering::Acquire) > LIMIT {
                        Some(Failure::Limit)
                    } else if Instant::now() >= deadline {
                        Some(Failure::Timeout)
                    } else {
                        None
                    }
                },
                |pipe, _| capture(pipe, total.clone()),
            );
            if !matches!(&result, Err(Failure::Cleanup)) {
                worker_owner.acknowledge_runner_return();
            }
            let result = result
                .map_err(|failure| match failure {
                    Failure::Cancelled => Cancelled,
                    Failure::Timeout if total.load(Ordering::Acquire) > LIMIT => {
                        Inspection(Error::Overflow)
                    }
                    Failure::Timeout => Inspection(Error::Timeout),
                    Failure::Limit => Inspection(Error::Overflow),
                    Failure::Cleanup => Inspection(Error::Cleanup),
                    Failure::Unavailable => Inspection(Error::Unavailable),
                })
                .and_then(|completed| {
                    let mut outputs = completed.outputs;
                    if total.load(Ordering::Acquire) > LIMIT {
                        return Err(Inspection(Error::Overflow));
                    }
                    if outputs.len() != 2 {
                        return Err(Inspection(Error::Unavailable));
                    }
                    Ok(Captured {
                        status: completed.status,
                        stdout: outputs.remove(0),
                        stderr_empty: outputs[0].is_empty(),
                    })
                });
            let _ = send.send(result);
        })
        .map_err(|_| {
            // Owner thread could not exist, so no owned child could have spawned.
            owner.acknowledge_runner_return();
            Inspection(Error::Unavailable)
        })?;
    let mut stop_until = None;
    loop {
        let now = Instant::now();
        let requested = signal.is_requested();
        if requested || now >= deadline {
            abort.store(true, Ordering::Release);
            let until = *stop_until.get_or_insert_with(|| (now + CLEANUP).min(deadline + CLEANUP));
            owner.stop_cutoff(until);
        }
        let until = stop_until.unwrap_or(deadline + CLEANUP);
        if now >= until {
            owner.cleanup_uncertain();
            return Err(Inspection(Error::Cleanup));
        }
        match receive.recv_timeout(Duration::from_millis(1).min(until - now)) {
            Ok(result) => {
                let cancelled = signal.is_requested();
                if cancelled {
                    owner.stop_cutoff(Instant::now() + CLEANUP);
                }
                if !owner.acknowledged_in_time() {
                    owner.cleanup_uncertain();
                    return Err(Inspection(Error::Cleanup));
                }
                // A normal successful exit racing observed cancellation is not
                // authority to proceed to the next query.
                return if cancelled && result.is_ok() {
                    Err(Cancelled)
                } else {
                    result
                };
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                abort.store(true, Ordering::Release);
                owner.cleanup_uncertain();
                return Err(Inspection(Error::Cleanup));
            }
            Err(mpsc::RecvTimeoutError::Timeout) => (),
        }
    }
}

/// No stderr payload escapes the runner. Callers can distinguish safe empty
/// status-1 config omission without retaining or interpreting diagnostic English.
pub(crate) struct Captured {
    pub(crate) status: ExitStatus,
    pub(crate) stdout: Vec<u8>,
    pub(crate) stderr_empty: bool,
}

fn isolate_repository_routing(command: &mut Command) {
    // Preserve normal config/includes, but never borrow another repository.
    for key in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_IMPLICIT_WORK_TREE",
        "GIT_PREFIX",
        "GIT_CEILING_DIRECTORIES",
        "GIT_DISCOVERY_ACROSS_FILESYSTEM",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_SHALLOW_FILE",
        "GIT_NAMESPACE",
        "GIT_SUPER_PREFIX",
        "GIT_INTERNAL_SUPER_PREFIX",
        "GIT_QUARANTINE_PATH",
        "GIT_REPLACE_REF_BASE",
    ] {
        command.env_remove(key);
    }
}

pub(crate) fn validate(directory: &Path, output: &[u8]) -> Result<(), Error> {
    let path = output
        .strip_prefix(b"true\nfalse\n")
        .and_then(|s| s.strip_suffix(b"\n"))
        .and_then(|s| std::str::from_utf8(s).ok())
        .ok_or(Error::Malformed)?;
    if path.is_empty() || path.chars().any(char::is_control) || !Path::new(path).is_absolute() {
        return Err(Error::Malformed);
    }
    let actual = PathBuf::from(path)
        .canonicalize()
        .map_err(|_| Error::Malformed)?;
    let expected = directory.canonicalize().map_err(|_| Error::Malformed)?;
    if actual == expected {
        Ok(())
    } else {
        Err(Error::NotRoot)
    }
}

fn capture(
    mut pipe: impl Read + Send + 'static,
    total: Arc<AtomicUsize>,
) -> io::Result<thread::JoinHandle<io::Result<Vec<u8>>>> {
    thread::Builder::new()
        .name("badge-root-capture".into())
        .spawn(move || {
            let mut output = Vec::new();
            let mut buffer = [0; 4096];
            loop {
                let remaining = LIMIT.saturating_sub(total.load(Ordering::Acquire));
                let count = match pipe.read(&mut buffer[..remaining.min(4095) + 1]) {
                    Ok(0) => break,
                    Ok(count) => count,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(e),
                };
                let before = total.fetch_add(count, Ordering::AcqRel);
                if before.saturating_add(count) > LIMIT {
                    break;
                }
                output.extend_from_slice(&buffer[..count]);
            }
            Ok(output)
        })
}

// The foreground never joins a worker or calls a blocking child wait. A stuck
// spawn/OS reap retains ownership in this one isolated lane, never starts another
// process, and cannot extend the command's fixed execution + cleanup wait.
#[cfg(test)]
fn bounded(command: Command, deadline: Instant) -> Result<Vec<u8>, Error> {
    let output = bounded_capture(command, deadline, Arc::new(AtomicUsize::new(0)))?;
    if !output.status.success() {
        return Err(Error::Unavailable);
    }
    Ok(output.stdout)
}

fn bounded_capture(
    command: Command,
    deadline: Instant,
    total: Arc<AtomicUsize>,
) -> Result<Captured, Error> {
    let (send, receive) = mpsc::sync_channel(1);
    thread::Builder::new()
        .name("badge-root-owner".into())
        .spawn(move || {
            let result = owned(command, deadline, total);
            let _ = send.send(result);
        })
        .map_err(|_| Error::Unavailable)?;
    receive
        .recv_timeout(deadline.saturating_duration_since(Instant::now()) + CLEANUP)
        .unwrap_or(Err(Error::Timeout))
}

#[cfg(test)]
pub(crate) fn fixture_capture(command: Command, deadline: Instant) -> Result<Captured, Error> {
    bounded_capture(command, deadline, Arc::new(AtomicUsize::new(0)))
}

fn owned(command: Command, deadline: Instant, total: Arc<AtomicUsize>) -> Result<Captured, Error> {
    if Instant::now() >= deadline {
        return Err(Error::Timeout);
    }
    use crate::badge_process::{self, Failure};
    let completed = badge_process::owned(
        command,
        || {
            if total.load(Ordering::Acquire) > LIMIT {
                return Some(Failure::Limit);
            }
            if Instant::now() >= deadline {
                return Some(Failure::Timeout);
            }
            None
        },
        |pipe, _| capture(pipe, total.clone()),
    )
    .map_err(|failure| match failure {
        Failure::Unavailable | Failure::Cancelled => Error::Unavailable,
        Failure::Timeout if total.load(Ordering::Acquire) > LIMIT => Error::Overflow,
        Failure::Timeout => Error::Timeout,
        Failure::Limit => Error::Overflow,
        Failure::Cleanup => Error::Cleanup,
    })?;
    let mut outputs = completed.outputs;
    if total.load(Ordering::Acquire) > LIMIT {
        return Err(Error::Overflow);
    }
    if outputs.len() != 2 {
        return Err(Error::Unavailable);
    }
    let status = completed.status;
    let stdout = outputs.remove(0);
    let stderr_empty = outputs[0].is_empty();
    Ok(Captured {
        status,
        stdout,
        stderr_empty,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routing_environment_is_isolated_without_suppressing_configuration() {
        let mut command = Command::new("git");
        command
            .env("GIT_DIR", "another-repository")
            .env("GIT_CONFIG_GLOBAL", "ordinary-config")
            .env("GIT_CONFIG_COUNT", "1");
        isolate_repository_routing(&mut command);
        let environment: std::collections::BTreeMap<_, _> = command.get_envs().collect();
        assert_eq!(
            environment.get(std::ffi::OsStr::new("GIT_DIR")),
            Some(&None)
        );
        assert_eq!(
            environment.get(std::ffi::OsStr::new("GIT_CONFIG_GLOBAL")),
            Some(&Some(std::ffi::OsStr::new("ordinary-config")))
        );
        assert_eq!(
            environment.get(std::ffi::OsStr::new("GIT_CONFIG_COUNT")),
            Some(&Some(std::ffi::OsStr::new("1")))
        );
    }
    fn repository(root: &Path) {
        std::fs::create_dir_all(root.join(".git/objects")).unwrap();
        std::fs::create_dir_all(root.join(".git/refs")).unwrap();
        std::fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        std::fs::write(
            root.join(".git/config"),
            "[core]\nrepositoryformatversion = 0\nbare = false\n",
        )
        .unwrap();
    }
    #[test]
    fn ordinary_linked_nested_and_non_git_roots() {
        let ordinary = tempfile::tempdir().unwrap();
        repository(ordinary.path());
        assert_eq!(confirm(ordinary.path()), Ok(()));
        let nested = ordinary.path().join("nested");
        std::fs::create_dir(&nested).unwrap();
        assert_eq!(confirm(&nested), Err(Error::UnsafeMarker));
        let linked = tempfile::tempdir().unwrap();
        let admin = ordinary.path().join(".git/worktrees/linked");
        std::fs::create_dir_all(&admin).unwrap();
        std::fs::write(admin.join("HEAD"), "ref: refs/heads/linked\n").unwrap();
        std::fs::write(admin.join("commondir"), "../..\n").unwrap();
        std::fs::write(
            admin.join("gitdir"),
            format!("{}\n", linked.path().join(".git").display()),
        )
        .unwrap();
        std::fs::write(
            linked.path().join(".git"),
            format!("gitdir: {}\n", admin.display()),
        )
        .unwrap();
        assert_eq!(confirm(linked.path()), Ok(()));
        let invalid = tempfile::tempdir().unwrap();
        std::fs::write(invalid.path().join(".git"), "not a gitdir\n").unwrap();
        assert_eq!(confirm(invalid.path()), Err(Error::Unavailable));
    }

    // Exact-filtered fixture subprocess; environment is set on that child only.
    #[test]
    fn process_fixture() {
        let Ok(role) = std::env::var("HYDRAGEN_BADGE_ROOT_FIXTURE") else {
            return;
        };
        match role.as_str() {
            "timeout" => {
                if let Some(path) = std::env::var_os("HYDRAGEN_BADGE_ROOT_PID") {
                    std::fs::write(path, std::process::id().to_string()).unwrap();
                }
                thread::sleep(Duration::from_secs(30));
            }
            "overflow" => {
                use std::io::Write;
                io::stdout()
                    .write_all(&vec![b'a'; LIMIT / 2 + 100])
                    .unwrap();
                io::stderr()
                    .write_all(&vec![b'b'; LIMIT / 2 + 100])
                    .unwrap();
            }
            #[cfg(unix)]
            "leader-exit" | "leader-timeout" | "descendant" => descendants::fixture(&role),
            _ => panic!("unknown fixture role"),
        }
    }

    // These fixtures exercise ordinary inherited Unix process groups, not an
    // intentionally escaped descendant. Windows job-tree coverage remains a
    // separate, unverified platform obligation.
    #[cfg(unix)]
    mod descendants {
        use super::*;
        use std::io::Write;

        const DIRECTORY: &str = "HYDRAGEN_BADGE_ROOT_DESCENDANT_DIRECTORY";
        const OBSERVATION: Duration = Duration::from_secs(2);
        const FIXTURE_LIFETIME: Duration = Duration::from_secs(30);

        fn command(role: &str, directory: &Path) -> Command {
            let mut command = Command::new(std::env::current_exe().unwrap());
            command
                .args([
                    "--exact",
                    "badge_root::tests::process_fixture",
                    "--nocapture",
                ])
                .env("HYDRAGEN_BADGE_ROOT_FIXTURE", role)
                .env(DIRECTORY, directory);
            command
        }

        fn record(path: &Path) {
            std::fs::write(
                path,
                format!("{} {}\n", std::process::id(), unsafe { libc::getpgrp() }),
            )
            .unwrap();
        }

        fn identity(path: &Path) -> io::Result<(libc::pid_t, libc::pid_t)> {
            let text = std::fs::read_to_string(path)?;
            let mut fields = text.split_whitespace();
            let mut next = || {
                fields
                    .next()
                    .and_then(|text| text.parse::<libc::pid_t>().ok())
                    .filter(|pid| *pid > 1)
                    .ok_or_else(|| io::Error::other("invalid fixture process identity"))
            };
            let result = (next()?, next()?);
            if fields.next().is_some() {
                return Err(io::Error::other("extra fixture process identity fields"));
            }
            Ok(result)
        }

        pub(super) fn fixture(role: &str) {
            let directory = PathBuf::from(std::env::var_os(DIRECTORY).unwrap());
            if role == "descendant" {
                // Both writes precede readiness. The descendant retains both
                // inherited pipe handles throughout its finite sleeping lifetime.
                writeln!(io::stdout(), "badge descendant stdout ready").unwrap();
                io::stdout().flush().unwrap();
                writeln!(io::stderr(), "badge descendant stderr ready").unwrap();
                io::stderr().flush().unwrap();
                record(&directory.join("descendant"));
                thread::sleep(FIXTURE_LIFETIME);
                return;
            }
            record(&directory.join("leader"));
            let mut child_command = command("descendant", &directory);
            child_command
                .stdin(Stdio::null())
                .stdout(Stdio::inherit())
                .stderr(Stdio::inherit());
            let mut child = child_command.spawn().unwrap();
            let ready_until = Instant::now() + OBSERVATION;
            while identity(&directory.join("descendant")).is_err() {
                if Instant::now() >= ready_until {
                    // Bound this fixture's own failed-handshake cleanup too;
                    // the outer guard independently owns whole-tree cleanup.
                    let _ = child.kill();
                    let until = Instant::now() + CLEANUP;
                    while Instant::now() < until {
                        if matches!(child.try_wait(), Ok(Some(_))) {
                            break;
                        }
                        thread::sleep(Duration::from_millis(1));
                    }
                    panic!("descendant did not acknowledge readiness");
                }
                thread::sleep(Duration::from_millis(1));
            }
            std::fs::write(directory.join("leader-ready"), b"ready").unwrap();
            if role == "leader-timeout" {
                thread::sleep(FIXTURE_LIFETIME);
            }
            // A normal leader exit deliberately leaves the ready descendant and
            // both inherited capture pipes alive for the production group cleanup.
            drop(child);
        }

        fn absent(pid: libc::pid_t) -> bool {
            (unsafe { libc::kill(pid, 0) }) == -1
                && io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
        }

        fn terminated(pid: libc::pid_t, until: Instant) -> io::Result<bool> {
            if absent(pid) {
                return Ok(true);
            }
            // kill(pid, 0) alone cannot distinguish a sleeping orphan from a
            // terminated zombie. Ask the OS's ps for state, with bounded process
            // execution/capture and room reserved for its 100 ms cleanup wait.
            let execution_until = until
                .checked_sub(CLEANUP)
                .filter(|deadline| *deadline > Instant::now())
                .ok_or_else(|| io::Error::other("fixture observation deadline expired"))?
                .min(Instant::now() + EXECUTION);
            let mut command = Command::new("/bin/ps");
            command.args(["-p", &pid.to_string(), "-o", "stat="]);
            match bounded(command, execution_until) {
                Ok(output) => {
                    let text = std::str::from_utf8(&output)
                        .map_err(|_| io::Error::other("non-UTF-8 ps fixture observation"))?;
                    let mut states = text.split_whitespace();
                    let Some(state) = states.next() else {
                        return if absent(pid) {
                            Ok(true)
                        } else {
                            Err(io::Error::other("missing ps fixture process state"))
                        };
                    };
                    if states.next().is_some() {
                        return Err(io::Error::other("ambiguous ps fixture process state"));
                    }
                    Ok(state.starts_with('Z') || state.starts_with('X'))
                }
                // ps exits unsuccessfully if the process vanished between the
                // first probe and its own inspection. Confirm absence separately.
                Err(_) if absent(pid) => Ok(true),
                Err(error) => Err(io::Error::other(format!(
                    "could not observe fixture process {pid}: {error:?}"
                ))),
            }
        }

        fn observe_termination(pids: &[libc::pid_t], until: Instant) -> io::Result<()> {
            while Instant::now() < until {
                let mut all_terminated = true;
                for &pid in pids {
                    all_terminated &= terminated(pid, until)?;
                }
                if all_terminated {
                    return Ok(());
                }
                thread::sleep(Duration::from_millis(2));
            }
            Err(io::Error::other(
                "fixture processes remained live at observation cutoff",
            ))
        }

        struct CleanupGuard {
            directory: tempfile::TempDir,
            armed: bool,
        }

        impl CleanupGuard {
            fn new() -> Self {
                Self {
                    directory: tempfile::tempdir().unwrap(),
                    armed: true,
                }
            }

            fn identities(&self) -> ((libc::pid_t, libc::pid_t), (libc::pid_t, libc::pid_t)) {
                let root = self.directory.path();
                assert!(
                    root.join("leader-ready").is_file(),
                    "leader never acknowledged descendant readiness"
                );
                let leader = identity(&root.join("leader")).expect("leader identity");
                let descendant = identity(&root.join("descendant")).expect("descendant identity");
                assert_eq!(
                    leader.1, leader.0,
                    "leader must own its isolated process group"
                );
                assert_eq!(
                    descendant.1, leader.1,
                    "descendant must inherit the leader's process group"
                );
                (leader, descendant)
            }
        }

        impl Drop for CleanupGuard {
            fn drop(&mut self) {
                if !self.armed {
                    return;
                }
                // Each test installs this guard before starting the runner. Even
                // a failed assertion/handshake triggers nonblocking termination of
                // the recorded fixture group and individual fixture processes.
                let root = self.directory.path();
                let leader = identity(&root.join("leader")).ok();
                let descendant = identity(&root.join("descendant")).ok();
                if let Some((pid, group)) = leader
                    && pid == group
                {
                    unsafe {
                        libc::kill(-group, libc::SIGKILL);
                    }
                }
                let mut pids = Vec::new();
                for (pid, _) in leader.into_iter().chain(descendant) {
                    unsafe {
                        libc::kill(pid, libc::SIGKILL);
                    }
                    pids.push(pid);
                }
                let result = observe_termination(&pids, Instant::now() + OBSERVATION);
                if !thread::panicking() {
                    assert!(result.is_ok(), "bounded fixture cleanup failed: {result:?}");
                } else if let Err(error) = result {
                    eprintln!("bounded descendant-fixture cleanup failed: {error}");
                }
            }
        }

        #[test]
        fn successful_leader_exit_terminates_pipe_holding_descendant_and_drains_both_pipes() {
            let mut guard = CleanupGuard::new();
            let start = Instant::now();
            let result = bounded(
                command("leader-exit", guard.directory.path()),
                start + EXECUTION,
            );
            let elapsed = start.elapsed();
            let (leader, descendant) = guard.identities();
            assert!(
                elapsed < Duration::from_secs(2),
                "foreground wait took {elapsed:?}"
            );
            let output = result
                .expect("successful leader must finish with EOF, not incomplete capture cleanup");
            assert!(String::from_utf8_lossy(&output).contains("badge descendant stdout ready"));
            observe_termination(&[leader.0, descendant.0], Instant::now() + OBSERVATION)
                .expect("OS must independently report both fixture processes absent or terminated");
            assert!(
                absent(leader.0),
                "the direct leader must also have been reaped"
            );
            guard.armed = false;
        }

        #[test]
        fn deadline_terminates_live_leader_and_pipe_holding_descendant() {
            let mut guard = CleanupGuard::new();
            let start = Instant::now();
            let result = bounded(
                command("leader-timeout", guard.directory.path()),
                start + EXECUTION,
            );
            let elapsed = start.elapsed();
            let (leader, descendant) = guard.identities();
            assert!(
                elapsed < Duration::from_secs(2),
                "foreground wait took {elapsed:?}"
            );
            assert!(
                matches!(result, Err(Error::Timeout | Error::Cleanup)),
                "live fixture must fail at the deadline or cleanup acknowledgement bound: {result:?}"
            );
            observe_termination(&[leader.0, descendant.0], Instant::now() + OBSERVATION)
                .expect("OS must independently report deadline termination of both processes");
            assert!(
                absent(leader.0),
                "the direct leader must also have been reaped"
            );
            guard.armed = false;
        }
    }
    #[test]
    fn owned_process_timeout_and_aggregate_overflow_are_bounded() {
        for (role, expected) in [("timeout", Error::Timeout), ("overflow", Error::Overflow)] {
            let mut command = Command::new(std::env::current_exe().unwrap());
            command
                .args([
                    "--exact",
                    "badge_root::tests::process_fixture",
                    "--nocapture",
                ])
                .env("HYDRAGEN_BADGE_ROOT_FIXTURE", role);
            let start = Instant::now();
            assert_eq!(bounded(command, start + EXECUTION), Err(expected));
            assert!(start.elapsed() < Duration::from_secs(2));
        }
    }

    #[cfg(unix)]
    #[test]
    fn timeout_reaps_owned_direct_child() {
        let root = tempfile::tempdir().unwrap();
        let pid_path = root.path().join("pid");
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "badge_root::tests::process_fixture",
                "--nocapture",
            ])
            .env("HYDRAGEN_BADGE_ROOT_FIXTURE", "timeout")
            .env("HYDRAGEN_BADGE_ROOT_PID", &pid_path);
        assert_eq!(
            bounded(command, Instant::now() + EXECUTION),
            Err(Error::Timeout)
        );
        let pid: libc::pid_t = std::fs::read_to_string(pid_path).unwrap().parse().unwrap();
        assert_eq!(unsafe { libc::kill(pid, 0) }, -1);
        assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
    }
    #[test]
    fn framing_and_root_identity_fail_closed() {
        let root = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let valid = format!(
            "true\nfalse\n{}\n",
            root.path().canonicalize().unwrap().display()
        );
        assert_eq!(validate(root.path(), valid.as_bytes()), Ok(()));
        assert_eq!(
            validate(other.path(), valid.as_bytes()),
            Err(Error::NotRoot)
        );
        for invalid in [
            "true\nfalse\nrelative\n",
            "false\nfalse\n/\n",
            "true\nfalse\n/\nextra\n",
            "true\nfalse\n\"/\"\n",
        ] {
            assert_eq!(
                validate(root.path(), invalid.as_bytes()),
                Err(Error::Malformed)
            );
        }
    }
    #[test]
    fn capture_budget_is_shared_between_streams() {
        let total = Arc::new(AtomicUsize::new(0));
        let first = capture(io::Cursor::new(vec![1; LIMIT / 2]), total.clone()).unwrap();
        first.join().unwrap().unwrap();
        let second = capture(io::Cursor::new(vec![2; LIMIT / 2 + 1]), total.clone()).unwrap();
        second.join().unwrap().unwrap();
        assert!(total.load(Ordering::Acquire) > LIMIT);
    }
    #[test]
    fn missing_and_symlink_markers_refuse_before_process_start() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(confirm(root.path()), Err(Error::UnsafeMarker));
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.path(), root.path().join(".git")).unwrap();
            assert_eq!(confirm(root.path()), Err(Error::UnsafeMarker));
        }
    }
}
