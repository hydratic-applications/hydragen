//! A runner owns each child for its entire lifetime. The foreground only closes
//! the shared context; it never acquires a child-control lock or joins a worker.
use std::io::{self, Read};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use process_wrap::std::{ChildWrapper, CommandWrap};

use super::Context;
use super::preparation::CLEANUP;

const LIMIT: usize = 1024 * 1024;
const POLL: Duration = Duration::from_millis(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Failure {
    Unavailable,
    /// A capture or child did not acknowledge cleanup. Never start another
    /// command in this lane: even escaped descendants cannot accumulate helpers.
    Abandoned,
}

// Explicitly supplied by one test; no ambient observer or release logging.
#[cfg(test)]
// Snapshot fields are intentionally consumed by derived Debug, not acceptance logic.
#[allow(dead_code)]
pub(super) mod diagnostic {
    use super::*;
    use std::sync::Mutex;

    pub const CAPACITY: usize = 64;

    #[derive(Clone, Copy, Debug)]
    pub enum Lane {
        Identity,
        Context,
        Worker,
        Parent,
    }

    #[derive(Clone, Copy, Debug)]
    pub enum Stop {
        SourceDeadline,
        Inactive,
        Reservation,
        Overflow,
    }

    #[derive(Clone, Copy, Debug)]
    pub enum CaptureState {
        Ready,
        Missing,
        Io(io::ErrorKind, Option<i32>),
        Panicked,
        Overflow,
        Unfinished,
    }

    #[derive(Clone, Copy, Debug)]
    pub enum TestOutcome {
        ContextPidTimeout,
        Completed,
    }

    #[derive(Clone, Copy, Debug)]
    pub enum Event {
        Admission,
        Stop(Stop),
        SpawnAttempt,
        SpawnResult(Result<(), (io::ErrorKind, Option<i32>)>),
        CaptureSetup(usize, CaptureState),
        ChildStatus(bool, Option<i32>),
        WaitError(io::ErrorKind, Option<i32>),
        Cleanup {
            acknowledged: bool,
            captures_finished: [Option<bool>; 2],
        },
        CaptureResult(usize, CaptureState),
        Return(Result<(), Failure>),
        IdentityPublicationCompleted,
        CallbackEntry,
        WorkerStarted,
        WorkerBodyCompleted,
        WorkerObserved {
            finished: bool,
        },
        FinalOutcome(TestOutcome),
    }

    #[derive(Clone, Copy, Debug)]
    pub struct Entry {
        pub lane: Lane,
        pub logical_elapsed: Duration,
        pub deadline_elapsed: Option<Duration>,
        pub real_elapsed: Duration,
        pub event: Event,
    }

    #[derive(Clone, Copy, Debug)]
    pub struct History {
        pub entries: [Option<Entry>; CAPACITY],
        pub len: usize,
        pub truncated: bool,
    }

    pub struct Observer {
        base: Instant,
        real_start: Instant,
        history: Mutex<History>,
        lost: AtomicBool,
        context_capture_setups: std::sync::atomic::AtomicU8,
    }

    impl Observer {
        pub fn new(base: Instant) -> Self {
            Self {
                base,
                real_start: Instant::now(),
                history: Mutex::new(History {
                    entries: [None; CAPACITY],
                    len: 0,
                    truncated: false,
                }),
                lost: AtomicBool::new(false),
                context_capture_setups: std::sync::atomic::AtomicU8::new(0),
            }
        }

        pub fn record(
            &self,
            lane: Lane,
            context: &Context,
            deadline: Option<Instant>,
            event: Event,
        ) {
            let entry = Entry {
                lane,
                logical_elapsed: context.now().saturating_duration_since(self.base),
                deadline_elapsed: deadline.map(|time| time.saturating_duration_since(self.base)),
                real_elapsed: self.real_start.elapsed(),
                event,
            };
            // Never wait for a recorder, panic on poison, or hold this lock
            // across a child operation, callback, or schema publication.
            let retained = if let Ok(mut history) = self.history.try_lock() {
                let index = history.len;
                if index < CAPACITY {
                    history.entries[index] = Some(entry);
                    history.len += 1;
                    true
                } else {
                    history.truncated = true;
                    false
                }
            } else {
                self.lost.store(true, Ordering::Relaxed);
                false
            };
            // Readiness polling must not contend with the history writer and
            // manufacture dropped evidence. Publish only retained setup events.
            if retained
                && matches!(lane, Lane::Context)
                && let Event::CaptureSetup(index @ 0..=1, CaptureState::Ready) = event
            {
                self.context_capture_setups
                    .fetch_or(1 << index, Ordering::Release);
            }
        }

        pub fn context_capture_setups_ready(&self) -> bool {
            self.context_capture_setups.load(Ordering::Acquire) == 0b11
        }

        pub fn snapshot(&self) -> Option<History> {
            self.history.try_lock().ok().map(|history| {
                let mut copy = *history;
                copy.truncated |= self.lost.load(Ordering::Relaxed);
                copy
            })
        }
    }

    pub struct Observation<'a> {
        pub observer: &'a Observer,
        pub lane: Lane,
    }

    impl Observation<'_> {
        pub fn record(&self, context: &Context, deadline: Option<Instant>, event: Event) {
            self.observer.record(self.lane, context, deadline, event);
        }
    }
}

// In non-test builds these checks are exactly the original expressions.
#[cfg(not(test))]
macro_rules! observed_check {
    ($observation:ident, $context:ident, $deadline:ident, $reason:ident, $value:expr) => {
        $value
    };
}

#[cfg(test)]
macro_rules! observed_check {
    ($observation:ident, $context:ident, $deadline:ident, $reason:ident, $value:expr) => {{
        let value = $value;
        if value {
            if let Some(observation) = $observation {
                observation.record(
                    $context,
                    $deadline,
                    diagnostic::Event::Stop(diagnostic::Stop::$reason),
                );
            }
        }
        value
    }};
}

struct Reservation(Context);
impl Drop for Reservation {
    fn drop(&mut self) {
        self.0.release_process();
    }
}

struct Capture {
    thread: JoinHandle<io::Result<Vec<u8>>>,
    overflow: Arc<AtomicBool>,
}

fn capture(reader: impl Read + Send + 'static) -> io::Result<Capture> {
    let overflow = Arc::new(AtomicBool::new(false));
    let signal = overflow.clone();
    let thread = thread::Builder::new()
        .name("author-capture".into())
        .spawn(move || {
            // Exactly LIMIT bytes plus one overflow-detection byte, never an
            // unbounded read_to_end allocation, including under simultaneous floods.
            let mut bytes = vec![0; LIMIT + 1];
            let mut count = 0;
            let mut reader = reader;
            while count < bytes.len() {
                match reader.read(&mut bytes[count..]) {
                    Ok(0) => break,
                    Ok(read) => count += read,
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) => return Err(error),
                }
            }
            if count > LIMIT {
                signal.store(true, Ordering::Release);
            }
            bytes.truncate(count);
            Ok(bytes)
        })?;
    Ok(Capture { thread, overflow })
}

pub(super) fn run(
    command: Command,
    context: &Context,
    source_deadline: Option<Instant>,
) -> Result<Vec<u8>, Failure> {
    run_with_spawn(command, context, source_deadline, |mut command| {
        command.spawn()
    })
}

fn run_with_spawn(
    command: Command,
    context: &Context,
    source_deadline: Option<Instant>,
    spawn: impl FnOnce(CommandWrap) -> io::Result<Box<dyn ChildWrapper>>,
) -> Result<Vec<u8>, Failure> {
    run_owned(
        command,
        context,
        source_deadline,
        spawn,
        capture,
        #[cfg(test)]
        None,
    )
}

#[cfg(test)]
pub(super) fn run_observed(
    command: Command,
    context: &Context,
    deadline: Option<Instant>,
    observation: &diagnostic::Observation<'_>,
) -> Result<Vec<u8>, Failure> {
    run_owned(
        command,
        context,
        deadline,
        |mut command| command.spawn(),
        capture,
        Some(observation),
    )
}

fn run_owned(
    mut command: Command,
    context: &Context,
    source_deadline: Option<Instant>,
    spawn: impl FnOnce(CommandWrap) -> io::Result<Box<dyn ChildWrapper>>,
    mut capture_reader: impl FnMut(Box<dyn Read + Send>) -> io::Result<Capture>,
    #[cfg(test)] observation: Option<&diagnostic::Observation<'_>>,
) -> Result<Vec<u8>, Failure> {
    #[cfg(test)]
    let record = |event| {
        if let Some(observation) = observation {
            observation.record(context, source_deadline, event);
        }
    };
    if observed_check!(
        observation,
        context,
        source_deadline,
        SourceDeadline,
        source_deadline.is_some_and(|deadline| context.now() >= deadline)
    ) || observed_check!(
        observation,
        context,
        source_deadline,
        Reservation,
        !context.reserve_process()
    ) {
        #[cfg(test)]
        record(diagnostic::Event::Return(Err(Failure::Unavailable)));
        return Err(Failure::Unavailable);
    }
    #[cfg(test)]
    record(diagnostic::Event::Admission);
    let _reservation = Reservation(context.clone());
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut command = CommandWrap::from(command);
    #[cfg(unix)]
    command.wrap(process_wrap::std::ProcessGroup::leader());
    #[cfg(windows)]
    command.wrap(process_wrap::std::JobObject);
    // OS spawn and every child operation are deliberately outside the state lock.
    #[cfg(test)]
    record(diagnostic::Event::SpawnAttempt);
    let mut child = spawn(command).map_err(|_error| {
        #[cfg(test)]
        {
            record(diagnostic::Event::SpawnResult(Err((
                _error.kind(),
                _error.raw_os_error(),
            ))));
            record(diagnostic::Event::Return(Err(Failure::Unavailable)));
        }
        Failure::Unavailable
    })?;
    #[cfg(test)]
    record(diagnostic::Event::SpawnResult(Ok(())));
    let mut captures = Vec::with_capacity(2);
    let mut failed = observed_check!(
        observation,
        context,
        source_deadline,
        Inactive,
        !context.active()
    ) || observed_check!(
        observation,
        context,
        source_deadline,
        SourceDeadline,
        source_deadline.is_some_and(|deadline| context.now() >= deadline)
    );
    if !failed {
        for reader in [
            child
                .stdout()
                .take()
                .map(|pipe| Box::new(pipe) as Box<dyn Read + Send>),
            child
                .stderr()
                .take()
                .map(|pipe| Box::new(pipe) as Box<dyn Read + Send>),
        ] {
            #[cfg(test)]
            let index = captures.len();
            let captured = reader.map(&mut capture_reader);
            #[cfg(test)]
            record(diagnostic::Event::CaptureSetup(
                index,
                match &captured {
                    Some(Ok(_)) => diagnostic::CaptureState::Ready,
                    Some(Err(error)) => {
                        diagnostic::CaptureState::Io(error.kind(), error.raw_os_error())
                    }
                    None => diagnostic::CaptureState::Missing,
                },
            ));
            match captured {
                Some(Ok(capture)) => captures.push(capture),
                _ => {
                    failed = true;
                    break;
                }
            }
        }
    }
    let mut status = None;
    while !failed {
        if observed_check!(
            observation,
            context,
            source_deadline,
            Inactive,
            !context.active()
        ) || observed_check!(
            observation,
            context,
            source_deadline,
            SourceDeadline,
            source_deadline.is_some_and(|deadline| context.now() >= deadline)
        ) || observed_check!(
            observation,
            context,
            source_deadline,
            Overflow,
            captures
                .iter()
                .any(|capture| capture.overflow.load(Ordering::Acquire))
        ) {
            failed = true;
            break;
        }
        // JobObject::try_wait waits for descendants as well as the root in
        // process-wrap 11. Poll its direct inner child so a successful root exit
        // still reaches the job-wide start_kill below, even with inherited pipes.
        // Keep the wrapper alive and retain its nonblocking termination path.
        #[cfg(windows)]
        let exited = child.inner_mut().try_wait();
        #[cfg(not(windows))]
        let exited = child.try_wait();
        match exited {
            Ok(Some(exited)) => {
                #[cfg(test)]
                record(diagnostic::Event::ChildStatus(
                    exited.success(),
                    exited.code(),
                ));
                status = Some(exited);
                break;
            }
            Ok(None) => thread::sleep(POLL),
            Err(_error) => {
                #[cfg(test)]
                record(diagnostic::Event::WaitError(
                    _error.kind(),
                    _error.raw_os_error(),
                ));
                failed = true;
                break;
            }
        }
    }
    // Also kill the group/job after a successful root exit. Descendants may
    // still hold inherited pipes, even though the root itself has been reaped.
    let _ = child.start_kill();
    let until = Instant::now() + CLEANUP;
    let mut cleanup_acknowledged;
    loop {
        #[cfg(windows)]
        {
            // Root exit and pipe EOF do not prove that the job is empty:
            // descendants may have closed or redirected both output handles.
            // Poll the retained wrapper after job-wide nonblocking termination.
            cleanup_acknowledged = if let Ok(Some(exited)) = child.try_wait() {
                status.get_or_insert(exited);
                true
            } else {
                false
            };
        }
        #[cfg(not(windows))]
        {
            if status.is_none() {
                status = child.try_wait().ok().flatten();
            }
            cleanup_acknowledged = status.is_some();
        }
        if cleanup_acknowledged && captures.iter().all(|capture| capture.thread.is_finished()) {
            break;
        }
        if Instant::now() >= until {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    #[cfg(test)]
    {
        if let Some(status) = status {
            record(diagnostic::Event::ChildStatus(
                status.success(),
                status.code(),
            ));
        }
        record(diagnostic::Event::Cleanup {
            acknowledged: cleanup_acknowledged,
            captures_finished: std::array::from_fn(|index| {
                captures
                    .get(index)
                    .map(|capture| capture.thread.is_finished())
            }),
        });
    }
    let mut outputs = Vec::with_capacity(2);
    let mut abandoned = !cleanup_acknowledged;
    #[cfg(test)]
    let mut capture_index = 0;
    for capture in captures {
        #[cfg(test)]
        let index = {
            let index = capture_index;
            capture_index += 1;
            index
        };
        if capture.thread.is_finished() {
            let joined = capture.thread.join();
            #[cfg(test)]
            record(diagnostic::Event::CaptureResult(
                index,
                match &joined {
                    Ok(Ok(output)) if output.len() <= LIMIT => diagnostic::CaptureState::Ready,
                    Ok(Err(error)) => {
                        diagnostic::CaptureState::Io(error.kind(), error.raw_os_error())
                    }
                    Ok(Ok(_)) => diagnostic::CaptureState::Overflow,
                    Err(_) => diagnostic::CaptureState::Panicked,
                },
            ));
            match joined {
                Ok(Ok(output)) if output.len() <= LIMIT => outputs.push(output),
                _ => failed = true,
            }
        } else {
            #[cfg(test)]
            record(diagnostic::Event::CaptureResult(
                index,
                diagnostic::CaptureState::Unfinished,
            ));
            // Detach only this lane's bounded reader; caller must abort the lane.
            abandoned = true;
        }
    }
    if !cleanup_acknowledged {
        // A root or job that has not acknowledged termination cannot be made
        // reapable by a userspace timeout. Keep ownership in this already
        // isolated lane, rather than dropping an unreaped child or spawning an
        // accumulating helper. Foreground cancel only awaits its bounded 100ms
        // acknowledgement; this lane performs no more source calls or captures.
        // Ordinary capture draining ended above at the fixed cleanup cutoff.
        drop(outputs);
        while !matches!(child.try_wait(), Ok(Some(_))) {
            thread::sleep(POLL);
        }
        #[cfg(test)]
        record(diagnostic::Event::Return(Err(Failure::Abandoned)));
        return Err(Failure::Abandoned);
    }
    if abandoned {
        #[cfg(test)]
        record(diagnostic::Event::Return(Err(Failure::Abandoned)));
        return Err(Failure::Abandoned);
    }
    if failed || !status.is_some_and(|status| status.success()) || outputs.len() != 2 {
        #[cfg(test)]
        record(diagnostic::Event::Return(Err(Failure::Unavailable)));
        return Err(Failure::Unavailable);
    }
    #[cfg(test)]
    record(diagnostic::Event::Return(Ok(())));
    Ok(outputs.remove(0))
}

#[cfg(all(test, windows))]
mod windows_tests {
    use super::*;
    use std::io::Write;
    use std::os::windows::io::{AsHandle, AsRawHandle, FromRawHandle, OwnedHandle};
    use std::path::Path;
    use std::sync::{Mutex, mpsc};
    use windows_sys::Win32::Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT};
    use windows_sys::Win32::System::JobObjects::{
        JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JobObjectBasicAccountingInformation,
        QueryInformationJobObject,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, TerminateProcess, WaitForSingleObject,
    };

    const ROLE: &str = "HYDRAGEN_PROCESS_MIGRATION_FIXTURE_ROLE";
    const DIRECTORY: &str = "HYDRAGEN_PROCESS_MIGRATION_FIXTURE_DIRECTORY";
    const STARTUP: Duration = Duration::from_secs(8);
    const COMPLETION: Duration = Duration::from_secs(2);

    fn fixture(role: &str, directory: &Path) -> Command {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "author_discovery::process::windows_tests::process_fixture",
                "--nocapture",
            ])
            .env(ROLE, role)
            .env(DIRECTORY, directory);
        command
    }

    // Invoked as an ordinary exact-filtered test in a separate process, with
    // child-only environment settings. No ignored test or shell is needed.
    #[test]
    fn process_fixture() {
        let Ok(role) = std::env::var(ROLE) else {
            return;
        };
        let directory = std::path::PathBuf::from(std::env::var_os(DIRECTORY).unwrap());
        match role.as_str() {
            "leaf" => {
                print!("leaf-ready");
                io::stdout().flush().unwrap();
                std::fs::write(directory.join("leaf-ready"), b"ready").unwrap();
                thread::sleep(Duration::from_secs(30));
            }
            "root-inherited" | "root-redirected" | "root-only" => {
                let until = Instant::now() + Duration::from_secs(20);
                if role != "root-only" {
                    let mut command = fixture("leaf", &directory);
                    if role == "root-redirected" {
                        // EOF on the root's captures cannot establish that this
                        // descendant exited: it has no inherited capture pipes.
                        command.stdout(Stdio::null()).stderr(Stdio::null());
                    }
                    let descendant = command.spawn().unwrap();
                    std::fs::write(directory.join("leaf-pid"), descendant.id().to_string())
                        .unwrap();
                    while !directory.join("leaf-ready").exists() {
                        assert!(Instant::now() < until, "descendant did not become ready");
                        thread::sleep(POLL);
                    }
                }
                std::fs::write(directory.join("root-ready"), b"ready").unwrap();
                // Readiness precedes root exit, cancellation and source expiry.
                // Startup is not charged to their measured completion budget.
                while !directory.join("exit-root").exists() {
                    assert!(Instant::now() < until, "test did not release the root");
                    thread::sleep(POLL);
                }
                print!("root-complete");
                io::stdout().flush().unwrap();
                std::process::exit(0);
            }
            _ => panic!("unexpected process fixture role"),
        }
    }

    struct ProcessGuard(OwnedHandle);

    impl ProcessGuard {
        fn open(pid: u32) -> Self {
            // SAFETY: a fixture supplies the PID. OpenProcess returns a new
            // owned handle, retained throughout the liveness assertions.
            let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, 0, pid) };
            assert!(
                !handle.is_null(),
                "OpenProcess: {}",
                io::Error::last_os_error()
            );
            Self(unsafe { OwnedHandle::from_raw_handle(handle) })
        }

        fn exited(&self) -> bool {
            // SAFETY: this owned process handle stays valid throughout the
            // nonblocking probe. No PID-based existence/reuse heuristic is used.
            match unsafe { WaitForSingleObject(self.0.as_raw_handle(), 0) } {
                WAIT_OBJECT_0 => true,
                WAIT_TIMEOUT => false,
                _ => panic!("process liveness probe: {}", io::Error::last_os_error()),
            }
        }
    }

    impl Drop for ProcessGuard {
        fn drop(&mut self) {
            // SAFETY: this is our fixture's retained process handle. Failure
            // cleanup is bounded even when an assertion unwinds.
            unsafe {
                TerminateProcess(self.0.as_raw_handle(), 1);
                WaitForSingleObject(self.0.as_raw_handle(), 2000);
            }
        }
    }

    // Withhold only the cleanup acknowledgement around a real native job.
    // Its direct inner job can still report successful root exit first.
    #[derive(Debug)]
    struct HeldAcknowledgement {
        inner: Box<dyn ChildWrapper>,
        allow: Arc<AtomicBool>,
        polled: Option<mpsc::Sender<()>>,
    }

    impl ChildWrapper for HeldAcknowledgement {
        fn inner(&self) -> &dyn ChildWrapper {
            self.inner.as_ref()
        }

        fn inner_mut(&mut self) -> &mut dyn ChildWrapper {
            self.inner.as_mut()
        }

        fn into_inner(self: Box<Self>) -> Box<dyn ChildWrapper> {
            self.inner
        }

        fn try_wait(&mut self) -> io::Result<Option<std::process::ExitStatus>> {
            if !self.allow.load(Ordering::Acquire) {
                if let Some(polled) = self.polled.take() {
                    let _ = polled.send(());
                }
                return Ok(None);
            }
            self.inner.try_wait()
        }
    }

    struct FixtureRun {
        directory: tempfile::TempDir,
        context: Context,
        clock: Arc<Mutex<Instant>>,
        job: Arc<Mutex<Option<process_wrap::std::JobObjectHandle>>>,
        result: mpsc::Receiver<Result<Vec<u8>, Failure>>,
        worker: JoinHandle<()>,
        root: Option<ProcessGuard>,
        leaf: Option<ProcessGuard>,
        acknowledgement: Option<Arc<AtomicBool>>,
        cleanup_polled: mpsc::Receiver<()>,
    }

    impl FixtureRun {
        fn start(role: &str) -> Self {
            Self::start_with_acknowledgement(role, None)
        }

        fn start_with_acknowledgement(
            role: &str,
            acknowledgement: Option<Arc<AtomicBool>>,
        ) -> Self {
            let directory = tempfile::tempdir().unwrap();
            let initial = Instant::now();
            let clock = Arc::new(Mutex::new(initial));
            let source_clock = clock.clone();
            let context =
                Context::with_clock_for_tests(Arc::new(move || *source_clock.lock().unwrap()));
            let job = Arc::new(Mutex::new(None));
            let worker_job = job.clone();
            let worker_context = context.clone();
            let command = fixture(role, directory.path());
            let (sender, result) = mpsc::channel();
            let (spawned, root_pid) = mpsc::channel();
            let (cleanup_polled, cleanup_poll) = mpsc::channel();
            let worker_acknowledgement = acknowledgement.clone();
            let worker = thread::spawn(move || {
                let result = run_with_spawn(
                    command,
                    &worker_context,
                    Some(initial + Duration::from_secs(1)),
                    |mut command| {
                        let child = command.spawn()?;
                        let job = (child.as_ref() as &dyn std::any::Any)
                            .downcast_ref::<process_wrap::std::JobObjectChild>()
                            .expect("the production runner installs a JobObject")
                            .job_handle()
                            .clone();
                        // Retain a job-wide failure-cleanup handle before
                        // publishing the PID or doing any fallible test setup.
                        *worker_job.lock().unwrap() = Some(job);
                        spawned.send(child.id()).map_err(io::Error::other)?;
                        if let Some(allow) = worker_acknowledgement {
                            Ok(Box::new(HeldAcknowledgement {
                                inner: child,
                                allow,
                                polled: Some(cleanup_polled),
                            }) as Box<dyn ChildWrapper>)
                        } else {
                            Ok(child)
                        }
                    },
                );
                let _ = sender.send(result);
            });
            let mut running = Self {
                directory,
                context,
                clock,
                job,
                result,
                worker,
                root: None,
                leaf: None,
                acknowledgement,
                cleanup_polled: cleanup_poll,
            };
            // Install the cleanup guard before any readiness assertion. Both
            // handles are opened while the root and descendant are kept alive.
            running.root = Some(ProcessGuard::open(
                root_pid
                    .recv_timeout(STARTUP)
                    .expect("fixture did not spawn"),
            ));
            let until = Instant::now() + STARTUP;
            if role != "root-only" {
                let pid = loop {
                    if let Ok(text) =
                        std::fs::read_to_string(running.directory.path().join("leaf-pid"))
                        && let Ok(pid) = text.parse()
                    {
                        break pid;
                    }
                    assert!(Instant::now() < until, "descendant PID was not published");
                    thread::sleep(POLL);
                };
                running.leaf = Some(ProcessGuard::open(pid));
            }
            while !running.directory.path().join("root-ready").exists() {
                assert!(Instant::now() < until, "fixture did not become ready");
                thread::sleep(POLL);
            }
            assert!(!running.root.as_ref().unwrap().exited());
            if let Some(leaf) = &running.leaf {
                assert!(!leaf.exited());
            }
            running
        }

        fn finish(&self) -> Result<Vec<u8>, Failure> {
            let until = Instant::now() + COMPLETION;
            let result = self
                .result
                .recv_timeout(COMPLETION)
                .expect("runner did not finish within the post-readiness budget");
            // Independently check the native job immediately: neither root
            // status nor pipe EOF can stand in for job-wide acknowledgement.
            let job = self.job.lock().unwrap();
            let job = job.as_ref().unwrap();
            let mut accounting = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
            // SAFETY: the retained job handle and correctly sized output buffer
            // remain valid throughout this synchronous, read-only query.
            let queried = unsafe {
                QueryInformationJobObject(
                    job.as_handle().as_raw_handle(),
                    JobObjectBasicAccountingInformation,
                    (&mut accounting as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
                    std::mem::size_of_val(&accounting) as u32,
                    std::ptr::null_mut(),
                )
            };
            assert_ne!(queried, 0, "job query: {}", io::Error::last_os_error());
            assert_eq!(
                accounting.ActiveProcesses, 0,
                "runner returned with an active job"
            );
            // The process-handle signal is a separate observation from job
            // accounting. Require it too, within the same completion budget;
            // never use this wait to excuse an active job at runner return.
            for process in self.root.iter().chain(self.leaf.iter()) {
                while !process.exited() {
                    assert!(Instant::now() < until, "process handle did not signal");
                    thread::sleep(Duration::from_millis(1));
                }
            }
            result
        }
    }

    impl Drop for FixtureRun {
        fn drop(&mut self) {
            self.context.close_for_tests();
            if let Some(allow) = &self.acknowledgement {
                allow.store(true, Ordering::Release);
            }
            if let Some(job) = self.job.lock().unwrap().as_ref() {
                let _ = job.terminate(1);
            }
            // Never join an unfinished worker, including during assertion
            // failure. The owned process guards and job terminate the whole
            // fixture; the subprocesses also have finite fallback lifetimes.
            let until = Instant::now() + COMPLETION;
            while !self.worker.is_finished() && Instant::now() < until {
                thread::sleep(POLL);
            }
        }
    }

    fn assert_successful_root_cleanup(role: &str, inherited: bool) {
        let running = FixtureRun::start(role);
        let start = Instant::now();
        std::fs::write(running.directory.path().join("exit-root"), b"exit").unwrap();
        let output = String::from_utf8(running.finish().unwrap()).unwrap();
        assert!(start.elapsed() < COMPLETION);
        assert!(output.contains("root-complete"));
        assert_eq!(output.contains("leaf-ready"), inherited);
        assert!(running.context.reserve_process());
        running.context.release_process();
    }

    #[test]
    fn root_exit_terminates_job_descendant_holding_both_capture_pipes() {
        assert_successful_root_cleanup("root-inherited", true);
    }

    #[test]
    fn root_exit_acknowledges_job_cleanup_when_descendant_redirects_capture_pipes() {
        assert_successful_root_cleanup("root-redirected", false);
    }

    #[test]
    fn unacknowledged_job_retains_its_lane_after_the_cleanup_cutoff() {
        let allow = Arc::new(AtomicBool::new(false));
        let running = FixtureRun::start_with_acknowledgement("root-only", Some(allow.clone()));
        std::fs::write(running.directory.path().join("exit-root"), b"exit").unwrap();
        running
            .cleanup_polled
            .recv_timeout(COMPLETION)
            .expect("cleanup did not start after successful root exit");
        assert!(matches!(
            running
                .result
                .recv_timeout(CLEANUP + Duration::from_millis(50)),
            Err(mpsc::RecvTimeoutError::Timeout)
        ));
        // The existing runner still owns one of the two permitted reservations,
        // even though its root exited successfully and both capture pipes closed.
        assert!(running.context.reserve_process());
        assert!(!running.context.reserve_process());
        running.context.release_process();
        let start = Instant::now();
        running.context.close_for_tests();
        assert!(start.elapsed() < COMPLETION, "foreground closure blocked");
        allow.store(true, Ordering::Release);
        assert_eq!(running.finish(), Err(Failure::Abandoned));
    }

    #[test]
    fn cancellation_terminates_live_root_and_descendant() {
        for role in ["root-inherited", "root-redirected"] {
            let running = FixtureRun::start(role);
            let start = Instant::now();
            running.context.close_for_tests();
            assert_eq!(running.finish(), Err(Failure::Unavailable));
            assert!(start.elapsed() < COMPLETION);
            assert!(!running.context.reserve_process());
        }
    }

    #[test]
    fn source_deadline_terminates_job_without_blocking_cleanup() {
        for role in ["root-inherited", "root-redirected"] {
            let running = FixtureRun::start(role);
            let start = Instant::now();
            // Expire only the source deadline after native startup, without
            // relying on machine speed or expiring the preparation lifetime.
            *running.clock.lock().unwrap() += Duration::from_secs(2);
            assert_eq!(running.finish(), Err(Failure::Unavailable));
            assert!(start.elapsed() < COMPLETION);
            assert!(running.context.reserve_process());
            running.context.release_process();
        }
    }
}

#[cfg(all(test, unix))]
pub(super) mod tests {
    use super::*;

    // Keep a real process-group child and all native cleanup operations. Only
    // wait reporting is injected: OS wait errors and late acknowledgements are
    // not reliably inducible without interfering with another owner's child.
    #[derive(Debug)]
    struct WaitReporting {
        inner: Box<dyn ChildWrapper>,
        fail_once: bool,
        allow: Arc<AtomicBool>,
        polled: Option<std::sync::mpsc::Sender<()>>,
    }

    impl ChildWrapper for WaitReporting {
        fn inner(&self) -> &dyn ChildWrapper {
            self.inner.as_ref()
        }

        fn inner_mut(&mut self) -> &mut dyn ChildWrapper {
            self.inner.as_mut()
        }

        fn into_inner(self: Box<Self>) -> Box<dyn ChildWrapper> {
            self.inner
        }

        fn try_wait(&mut self) -> io::Result<Option<std::process::ExitStatus>> {
            if let Some(polled) = self.polled.take() {
                polled.send(()).unwrap();
            }
            if std::mem::take(&mut self.fail_once) {
                return Err(io::Error::other("injected wait failure"));
            }
            if !self.allow.load(Ordering::Acquire) {
                return Ok(None);
            }
            self.inner.try_wait()
        }
    }

    pub(in crate::author_discovery) fn run_with_held_wait_for_tests(
        command: Command,
        context: &Context,
        deadline: Option<Instant>,
        allow: Arc<AtomicBool>,
        polled: std::sync::mpsc::Sender<()>,
    ) -> Result<Vec<u8>, Failure> {
        run_with_spawn(command, context, deadline, |mut command| {
            Ok(Box::new(WaitReporting {
                inner: command.spawn()?,
                fail_once: true,
                allow,
                polled: Some(polled),
            }))
        })
    }

    fn shell(script: &str) -> Command {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", script]);
        command
    }

    #[test]
    fn wait_failure_still_terminates_child_and_releases_both_slots() {
        let context = Context::for_tests();
        let result = run_with_spawn(
            shell("exec /bin/sleep 30"),
            &context,
            None,
            |mut command| {
                Ok(Box::new(WaitReporting {
                    inner: command.spawn()?,
                    fail_once: true,
                    allow: Arc::new(AtomicBool::new(true)),
                    polled: None,
                }))
            },
        );
        assert_eq!(result, Err(Failure::Unavailable));
        assert!(context.reserve_process());
        assert!(context.reserve_process());
        context.release_process();
        context.release_process();
    }

    #[test]
    fn unacknowledged_child_retains_reservation_until_the_same_lane_reaps_it() {
        use std::sync::mpsc;
        struct ReleaseOnDrop(Arc<AtomicBool>);
        impl Drop for ReleaseOnDrop {
            fn drop(&mut self) {
                self.0.store(true, Ordering::Release);
            }
        }
        let allow = Arc::new(AtomicBool::new(false));
        let _release = ReleaseOnDrop(allow.clone());
        let context = Context::for_tests();
        let worker_context = context.clone();
        let (polled, first_poll) = mpsc::channel();
        let (done, completion) = mpsc::channel();
        let worker_allow = allow.clone();
        let worker = thread::spawn(move || {
            let result = run_with_spawn(shell("exit 0"), &worker_context, None, |mut command| {
                Ok(Box::new(WaitReporting {
                    inner: command.spawn()?,
                    fail_once: true,
                    allow: worker_allow,
                    polled: Some(polled),
                }))
            });
            done.send(result).unwrap();
        });
        // Startup scheduling is separate from the unchanged cleanup cutoff.
        first_poll.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(
            completion.recv_timeout(CLEANUP + Duration::from_millis(50)),
            Err(mpsc::RecvTimeoutError::Timeout),
        );
        assert!(context.reserve_process());
        assert!(
            !context.reserve_process(),
            "unacknowledged child lost its reservation"
        );
        context.release_process();
        allow.store(true, Ordering::Release);
        assert_eq!(
            completion.recv_timeout(Duration::from_secs(10)).unwrap(),
            Err(Failure::Abandoned),
        );
        worker.join().unwrap();
        assert!(context.reserve_process());
        assert!(context.reserve_process());
        context.release_process();
        context.release_process();
    }

    #[test]
    fn capture_retries_interrupted_reads_but_preserves_other_io_errors() {
        struct InterruptedOnce {
            interrupted: bool,
            cursor: io::Cursor<Vec<u8>>,
        }
        impl Read for InterruptedOnce {
            fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
                if !self.interrupted {
                    self.interrupted = true;
                    return Err(io::Error::from(io::ErrorKind::Interrupted));
                }
                self.cursor.read(bytes)
            }
        }
        let captured = capture(InterruptedOnce {
            interrupted: false,
            cursor: io::Cursor::new(b"recovered".to_vec()),
        })
        .unwrap();
        assert_eq!(captured.thread.join().unwrap().unwrap(), b"recovered");
        assert!(!captured.overflow.load(Ordering::Acquire));

        struct BrokenReader;
        impl Read for BrokenReader {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "capture fixture failed",
                ))
            }
        }
        let captured = capture(BrokenReader).unwrap();
        let error = captured.thread.join().unwrap().unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
        assert_eq!(error.to_string(), "capture fixture failed");
        assert!(!captured.overflow.load(Ordering::Acquire));
    }

    #[test]
    fn refused_reservation_or_expired_source_never_spawns_or_leaks_a_slot() {
        let context = Context::for_tests();
        assert_eq!(
            run_with_spawn(shell("exit 0"), &context, Some(context.now()), |_| {
                panic!("expired source must not spawn")
            }),
            Err(Failure::Unavailable),
        );
        assert!(context.reserve_process());
        assert!(context.reserve_process());
        assert_eq!(
            run_with_spawn(shell("exit 0"), &context, None, |_| {
                panic!("full reservation pool must not spawn")
            }),
            Err(Failure::Unavailable),
        );
        context.release_process();
        context.release_process();
        context.close_for_tests();
        assert_eq!(
            run_with_spawn(shell("exit 0"), &context, None, |_| {
                panic!("closed context must not spawn")
            }),
            Err(Failure::Unavailable),
        );
    }

    #[test]
    fn capture_thread_setup_failure_stops_capture_and_releases_the_reservation() {
        for failed_capture in [1, 2] {
            let context = Context::for_tests();
            let mut calls = 0;
            let result = run_owned(
                shell("exit 0"),
                &context,
                None,
                |mut command| command.spawn(),
                |reader| {
                    calls += 1;
                    if calls == failed_capture {
                        Err(io::Error::other("injected capture thread setup failure"))
                    } else {
                        capture(reader)
                    }
                },
                None,
            );
            assert_eq!(result, Err(Failure::Unavailable));
            assert_eq!(calls, failed_capture);
            assert!(context.reserve_process());
            assert!(context.reserve_process());
            context.release_process();
            context.release_process();
        }
    }

    #[test]
    fn captures_both_streams_and_disconnects_stdin() {
        let context = Context::for_tests();
        assert_eq!(
            run(
                shell("read answer || :; printf hello; printf hidden >&2"),
                &context,
                None
            )
            .unwrap(),
            b"hello"
        );
    }

    #[test]
    fn missing_failing_and_flooding_processes_are_silent_failures() {
        let context = Context::for_tests();
        assert_eq!(
            run(
                Command::new("/nonexistent/hydragen-fake-tool"),
                &context,
                None
            ),
            Err(Failure::Unavailable)
        );
        assert_eq!(
            run(shell("printf secret >&2; exit 7"), &context, None),
            Err(Failure::Unavailable)
        );
        for script in [
            "/usr/bin/yes flood",
            "/usr/bin/yes flood >&2",
            "/usr/bin/yes out & /usr/bin/yes err >&2 & wait",
        ] {
            assert_eq!(
                run(
                    shell(script),
                    &context,
                    Some(Instant::now() + Duration::from_secs(2))
                ),
                Err(Failure::Unavailable)
            );
        }
    }

    #[test]
    fn context_original_deadline_stops_and_reaps_a_ready_native_child() {
        use super::diagnostic::{
            CaptureState, Event, Lane, Observation, Observer, Stop, TestOutcome,
        };
        use std::sync::{atomic::AtomicU64, mpsc};

        let directory = tempfile::tempdir().unwrap();
        let pid_path = directory.path().join("context-pid");
        let base = Instant::now();
        let elapsed = Arc::new(AtomicU64::new(250));
        let time = elapsed.clone();
        let context = Context::with_clock_for_tests(Arc::new(move || {
            base + Duration::from_millis(time.load(Ordering::SeqCst))
        }));
        let deadline = base + Duration::from_millis(500);
        struct CloseOnDrop(Context);
        impl Drop for CloseOnDrop {
            fn drop(&mut self) {
                self.0.close_for_tests();
            }
        }
        // An assertion failure must also stop the real child while the policy
        // clock is stationary. No additional cleanup wait or cutoff is added.
        let _cleanup = CloseOnDrop(context.clone());
        let observer = Arc::new(Observer::new(base));
        let worker_observer = observer.clone();
        let worker_context = context.clone();
        let worker_pid = pid_path.clone();
        let (done, complete) = mpsc::channel();
        // PID and both capture setups share this one original startup allowance.
        let until = Instant::now() + Duration::from_secs(2);
        let worker = thread::spawn(move || {
            worker_observer.record(Lane::Worker, &worker_context, None, Event::WorkerStarted);
            let observation = Observation {
                observer: &worker_observer,
                lane: Lane::Context,
            };
            let mut command = shell("printf '%s' \"$$\" > \"$PID\"; exec /bin/sleep 30");
            command.env("PID", worker_pid);
            let result = run_observed(command, &worker_context, Some(deadline), &observation);
            worker_observer.record(
                Lane::Worker,
                &worker_context,
                None,
                Event::WorkerBodyCompleted,
            );
            done.send(result).unwrap();
        });
        let pid = loop {
            if let Ok(text) = std::fs::read_to_string(&pid_path)
                && let Ok(pid) = text.parse::<libc::pid_t>()
                && observer.context_capture_setups_ready()
            {
                break pid;
            }
            assert!(
                Instant::now() < until,
                "context PID and capture setups were not ready; {}",
                {
                    observer.record(
                        Lane::Parent,
                        &context,
                        None,
                        Event::WorkerObserved {
                            finished: worker.is_finished(),
                        },
                    );
                    observer.record(
                        Lane::Parent,
                        &context,
                        None,
                        Event::FinalOutcome(TestOutcome::ContextPidTimeout),
                    );
                    format!("parent-runner history: {:?}", observer.snapshot())
                }
            );
            thread::yield_now();
        };
        elapsed.store(499, Ordering::SeqCst);
        assert!(complete.try_recv().is_err());
        elapsed.store(500, Ordering::SeqCst);
        let result = complete.recv_timeout(Duration::from_secs(2)).unwrap();
        observer.record(
            Lane::Parent,
            &context,
            None,
            Event::WorkerObserved {
                finished: worker.is_finished(),
            },
        );
        worker.join().unwrap();
        let history = observer.snapshot().expect("runner history unavailable");
        assert!(!history.truncated, "runner history truncated: {history:?}");
        let entries: Vec<_> = history.entries[..history.len]
            .iter()
            .map(|entry| entry.expect("missing runner history entry"))
            .collect();
        assert_eq!(result, Err(Failure::Unavailable), "{history:?}");
        let stops: Vec<_> = entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| matches!(entry.event, Event::Stop(_)))
            .collect();
        assert_eq!(stops.len(), 1, "{history:?}");
        let (stop_index, stop) = stops[0];
        assert!(matches!(stop.lane, Lane::Context), "{history:?}");
        assert!(
            matches!(stop.event, Event::Stop(Stop::SourceDeadline)),
            "{history:?}"
        );
        assert_eq!(stop.logical_elapsed, Duration::from_millis(500));
        assert_eq!(stop.deadline_elapsed, Some(Duration::from_millis(500)));
        for stream in [0, 1] {
            assert!(
                entries[..stop_index].iter().any(|entry| {
                    matches!(entry.lane, Lane::Context)
                        && entry.logical_elapsed == Duration::from_millis(250)
                        && entry.deadline_elapsed == Some(Duration::from_millis(500))
                        && matches!(
                            entry.event,
                            Event::CaptureSetup(index, CaptureState::Ready) if index == stream
                        )
                }),
                "missing capture setup for stream {stream}: {history:?}"
            );
        }
        let cleanup_index = entries
            .iter()
            .position(|entry| {
                matches!(entry.lane, Lane::Context)
                    && matches!(
                        entry.event,
                        Event::Cleanup {
                            acknowledged: true,
                            captures_finished: [Some(true), Some(true)]
                        }
                    )
            })
            .expect("missing acknowledged child/capture cleanup");
        let return_index = entries
            .iter()
            .position(|entry| {
                matches!(entry.lane, Lane::Context)
                    && matches!(entry.event, Event::Return(Err(Failure::Unavailable)))
            })
            .expect("missing unavailable runner return");
        assert!(
            stop_index < cleanup_index && cleanup_index < return_index,
            "{history:?}"
        );
        for stream in [0, 1] {
            assert!(
                entries[cleanup_index + 1..return_index]
                    .iter()
                    .any(|entry| {
                        matches!(entry.lane, Lane::Context)
                            && matches!(
                                entry.event,
                                Event::CaptureResult(index, CaptureState::Ready) if index == stream
                            )
                    }),
                "missing successful bounded capture for stream {stream}: {history:?}"
            );
        }
        let mut status = 0;
        // SAFETY: pid is the completed fixture subprocess's PID.
        assert_eq!(
            unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG) },
            -1
        );
        assert_eq!(
            io::Error::last_os_error().raw_os_error(),
            Some(libc::ECHILD)
        );
        // SAFETY: signal zero observes existence without delivering a signal.
        assert_eq!(unsafe { libc::kill(pid, 0) }, -1);
        assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
        observer.record(
            Lane::Parent,
            &context,
            None,
            Event::FinalOutcome(TestOutcome::Completed),
        );
        eprintln!("parent-runner history: {:?}", observer.snapshot());
    }

    #[test]
    fn stalled_process_is_killed_and_reaped_at_source_deadline() {
        let context = Context::for_tests();
        let start = Instant::now();
        assert_eq!(
            run(
                shell("/bin/sleep 30"),
                &context,
                Some(start + Duration::from_millis(30))
            ),
            Err(Failure::Unavailable)
        );
        assert!(start.elapsed() < Duration::from_secs(1));
        assert!(context.reserve_process());
        context.release_process();
    }

    #[test]
    fn root_exit_with_descendant_inherited_pipes_does_not_hang_capture() {
        let context = Context::for_tests();
        let start = Instant::now();
        assert_eq!(
            run(
                shell("/bin/sleep 30 & printf complete; exit 0"),
                &context,
                Some(start + Duration::from_secs(2))
            )
            .unwrap(),
            b"complete"
        );
        assert!(start.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn capture_buffer_has_a_single_detection_byte() {
        let capture = capture(io::repeat(b'x')).unwrap();
        while !capture.thread.is_finished() {
            thread::yield_now();
        }
        assert!(capture.overflow.load(Ordering::Acquire));
        assert_eq!(capture.thread.join().unwrap().unwrap().len(), LIMIT + 1);
    }

    #[test]
    fn closure_during_reserved_spawn_cannot_block_foreground_or_start_capture() {
        use std::sync::mpsc;
        let context = Context::for_tests();
        let worker_context = context.clone();
        let (reserved, reservation) = mpsc::channel();
        let (spawn, continue_spawn) = mpsc::channel();
        let (done, completion) = mpsc::channel();
        let worker = thread::spawn(move || {
            done.send(run_with_spawn(
                shell("/bin/sleep 30"),
                &worker_context,
                None,
                |mut command| {
                    reserved.send(()).unwrap();
                    continue_spawn.recv_timeout(Duration::from_secs(2)).unwrap();
                    command.spawn()
                },
            ))
            .unwrap();
        });
        reservation.recv_timeout(Duration::from_secs(2)).unwrap();
        context.close_for_tests();
        assert!(!context.reserve_process());
        spawn.send(()).unwrap();
        assert_eq!(
            completion.recv_timeout(Duration::from_secs(2)).unwrap(),
            Err(Failure::Unavailable)
        );
        while !worker.is_finished() {
            thread::yield_now();
        }
        worker.join().unwrap();
    }

    #[test]
    fn incomplete_capture_aborts_lane_after_bounded_drain_without_joining() {
        use std::sync::mpsc;
        struct HeldPipe(mpsc::Receiver<()>, mpsc::Sender<()>);
        impl Read for HeldPipe {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                self.0
                    .recv_timeout(Duration::from_secs(2))
                    .map_err(io::Error::other)?;
                self.1.send(()).unwrap();
                Ok(0)
            }
        }
        let (release, held) = mpsc::channel();
        let (finished, completion) = mpsc::channel();
        let mut held = Some(HeldPipe(held, finished));
        let mut captures = 0;
        let context = Context::for_tests();
        let start = Instant::now();
        let result = run_owned(
            shell("printf complete"),
            &context,
            None,
            |mut command| command.spawn(),
            |reader| {
                captures += 1;
                if captures == 2 {
                    capture(held.take().unwrap())
                } else {
                    capture(reader)
                }
            },
            None,
        );
        assert_eq!(result, Err(Failure::Abandoned));
        assert_eq!(captures, 2);
        assert!(start.elapsed() < Duration::from_secs(1));
        release.send(()).unwrap();
        completion.recv_timeout(Duration::from_secs(2)).unwrap();
    }

    #[test]
    fn timed_out_direct_child_is_reaped_not_left_a_zombie() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("pid");
        let context = Context::for_tests();
        let mut command = shell("printf '%s' \"$$\" > \"$PID_FILE\"; exec /bin/sleep 30");
        command.env("PID_FILE", &path);
        assert_eq!(
            run(
                command,
                &context,
                Some(Instant::now() + Duration::from_millis(100))
            ),
            Err(Failure::Unavailable)
        );
        let pid: libc::pid_t = std::fs::read_to_string(path).unwrap().parse().unwrap();
        let mut status = 0;
        // SAFETY: pid is the fixture's child PID; status is a valid writable int.
        assert_eq!(
            unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG) },
            -1
        );
        assert_eq!(
            io::Error::last_os_error().raw_os_error(),
            Some(libc::ECHILD)
        );
        // SAFETY: signal zero only probes existence; it sends no signal.
        assert_eq!(unsafe { libc::kill(pid, 0) }, -1);
        assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
    }
}
