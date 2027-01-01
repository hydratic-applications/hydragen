//! Private explicit-copy backend. Construction and presentation do no work.
//!
//! Installed platform helpers are trusted not to deliberately escape their
//! process group/job. Limits bound our input, admitted output and foreground
//! waiting, not helper heap use or an uninterruptible OS operation. An isolated
//! owner retains a child whose cleanup cannot be acknowledged in time.
//! On Unix, exit observation leaves the leader unreaped until the final
//! destructive group-signal attempt. Its unreaped child slot, not a saved numeric
//! PGID alone, anchors identity. Pipe cleanup and reaping follow that attempt;
//! cleanup separately observes group disappearance. No signal follows reaping.
//!
//! Delivery is always unverified: neither a successful exit nor a live Linux
//! owner proves clipboard contents. A Linux clipboard may disappear when its
//! finite lease ends. There is no readback, restoration, OSC 52 or auto-install.
use process_wrap::std::CommandWrap;
use std::{
    io::{self, Read, Write},
    process::{Command, Stdio},
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const INPUT: usize = 128 * 1024;
const OUTPUT: usize = 16 * 1024;
const INITIAL: Duration = Duration::from_secs(2);
const LEASE: Duration = Duration::from_secs(120);
const CLEANUP: Duration = Duration::from_millis(100);
const POLL: Duration = Duration::from_millis(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Backend {
    Mac,
    Windows,
    Wayland,
    X11,
}

impl Backend {
    fn resident(self) -> bool {
        matches!(self, Self::Wayland | Self::X11)
    }
}

/// Session indications are hints, not desktop access or clipboard proof.
/// SSH alone neither enables nor disables an otherwise plausible route.
#[derive(Clone, Copy)]
pub(crate) struct ClipboardContext {
    backend: Result<Backend, CopyFailure>,
}

impl ClipboardContext {
    /// Reads environment indications only; never probes helpers or a desktop.
    pub(crate) fn current() -> Self {
        #[cfg(target_os = "macos")]
        let backend = Ok(Backend::Mac);
        #[cfg(windows)]
        let backend = Ok(Backend::Windows);
        #[cfg(target_os = "linux")]
        let backend = linux_backend(
            std::env::var_os("WAYLAND_DISPLAY").is_some_and(|value| !value.is_empty()),
            std::env::var_os("DISPLAY").is_some_and(|value| !value.is_empty()),
        );
        #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
        let backend = Err(CopyFailure::UnsupportedPlatform);
        Self { backend }
    }
}

fn linux_backend(wayland: bool, x11: bool) -> Result<Backend, CopyFailure> {
    match (wayland, x11) {
        (true, _) => Ok(Backend::Wayland),
        (false, true) => Ok(Backend::X11),
        _ => Err(CopyFailure::NoDisplayRoute),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CopyFailure {
    PayloadLimit,
    EmbeddedNul,
    UnsupportedPlatform,
    NoDisplayRoute,
    SystemExecutableUnavailable,
    HelperUnavailable,
    OwnerUnavailable,
    Stdin,
    Capture,
    OutputLimit,
    InitialTimeout,
    HelperFailed,
    Process,
    LeaderAnchorUnavailable,
    ActiveAttempt,
    CleanupPending,
    CleanupUncertain,
    SessionClosed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StopReason {
    Retry,
    HandoffExit,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CopyState {
    Starting,
    AttemptedUnverified,
    Failed(CopyFailure),
    Stopped(StopReason),
    /// A resident helper exited; success still does not prove clipboard access.
    HelperExited {
        success: bool,
    },
    LeaseExpired,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CleanupState {
    NotRequested,
    Pending,
    Acknowledged,
    /// Sticky even if the retained owner eventually completes cleanup.
    Uncertain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CopyObservation {
    pub(crate) state: CopyState,
    pub(crate) cleanup: CleanupState,
}

#[derive(Clone, Copy)]
struct Bounds {
    initial: Duration,
    lease: Duration,
    cleanup: Duration,
}

impl Default for Bounds {
    fn default() -> Self {
        Self {
            initial: INITIAL,
            lease: LEASE,
            cleanup: CLEANUP,
        }
    }
}

struct State {
    outcome: CopyState,
    cleanup_until: Option<Instant>,
    cleanup: CleanupState,
    finished: bool,
    #[cfg(test)]
    evidence: LifecycleEvidence,
}

/// Fixture diagnostics only. No payload, helper output or production telemetry.
/// These facts separate acknowledged completion from eventual owned cleanup.
#[cfg(test)]
#[derive(Clone, Debug, Default)]
struct LifecycleEvidence {
    spawned: bool,
    group_id: Option<u32>,
    readers_started: usize,
    readers_joined: usize,
    writer_started: bool,
    writer_joined: bool,
    kill_requested: bool,
    kill_syscall_issued: bool,
    leader_exit_observed_before_signal: bool,
    anchor_held_at_signal: bool,
    anchor_error_kind: Option<io::ErrorKind>,
    anchor_error_raw: Option<i32>,
    anchor_events: Vec<AnchorEvent>,
    group_present_before_signal: Option<bool>,
    signal_request_accepted: bool,
    kill_error_kind: Option<io::ErrorKind>,
    kill_error_raw: Option<i32>,
    group_absent: bool,
    group_probe_error_kind: Option<io::ErrorKind>,
    group_probe_error_raw: Option<i32>,
    leader_reaped: bool,
    cleanup_requested_at: Option<Instant>,
    cleanup_until: Option<Instant>,
    uncertain_at: Option<Instant>,
    last_deadline_check: Option<Instant>,
    finished_at: Option<Instant>,
    group_snapshots: Vec<GroupSnapshot>,
}

/// Only this writer's owned handle was dropped, not proof of EOF or of the
/// absence of other descriptors. Stored once with try_lock, never awaited.
#[cfg(test)]
#[derive(Clone, Debug)]
struct WriterHandleDropped {
    at: Instant,
    bytes_written: usize,
    error: Option<(io::ErrorKind, Option<i32>)>,
}

#[cfg(test)]
#[derive(Debug)]
enum DiagnosticValue<T> {
    Captured(T),
    Busy,
    Poisoned,
}

#[cfg(test)]
fn diagnostic_value<T>(slot: &Mutex<T>, capture: impl FnOnce(&T) -> T) -> DiagnosticValue<T> {
    match slot.try_lock() {
        Ok(value) => DiagnosticValue::Captured(capture(&value)),
        Err(std::sync::TryLockError::WouldBlock) => DiagnosticValue::Busy,
        Err(std::sync::TryLockError::Poisoned(_)) => DiagnosticValue::Poisoned,
    }
}

/// Read-only fixture diagnostics, never cleanup authority. A numeric group may
/// have been reused after anchor release; snapshots record what was observed,
/// not proof that every observed member belongs to the original group.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SnapshotPoint {
    FixtureReady = 0,
    CooperativeReap = 1,
    CleanupDeadline = 2,
    FixtureDeadline = 3,
}

#[cfg(test)]
#[derive(Clone, Debug, PartialEq, Eq)]
enum SnapshotStatus {
    Pending,
    Complete,
    EmptyOrUnavailable,
    Partial,
    Truncated,
    WorkLimit,
    Unsupported,
    Failed {
        kind: io::ErrorKind,
        raw: Option<i32>,
    },
}

#[cfg(test)]
#[derive(Clone, Debug)]
struct GroupMember {
    pid: u32,
    parent: u32,
    group: u32,
    native_state: u32,
    zombie: bool,
    /// Kernel comm only, never argv, environment, executable path or cwd.
    comm: String,
    start_seconds: u64,
    start_microseconds: u64,
}

#[cfg(test)]
#[derive(Clone, Debug)]
struct GroupSnapshot {
    point: SnapshotPoint,
    requested_at: Instant,
    observed_at: Option<Instant>,
    completed_at: Option<Instant>,
    group: u32,
    status: SnapshotStatus,
    members: Vec<GroupMember>,
    unresolved_pids: Vec<u32>,
}

#[cfg(test)]
impl GroupSnapshot {
    fn pending(point: SnapshotPoint, group: u32) -> Self {
        Self {
            point,
            requested_at: Instant::now(),
            observed_at: None,
            completed_at: None,
            group,
            status: SnapshotStatus::Pending,
            members: Vec::new(),
            unresolved_pids: Vec::new(),
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
fn collect_group_snapshot(mut snapshot: GroupSnapshot) -> GroupSnapshot {
    // SDK sys/proc_info.h: PROC_PGRP_ONLY = 2. Query only the known fixture group.
    // At most 64 records, one overflow sentinel, and 25 ms of admitted work.
    // Native calls run in a separate diagnostic lane: no foreground join or
    // promise that the kernel itself always returns within that time.
    const MEMBERS: usize = 64;
    const PROC_PGRP_ONLY: u32 = 2;
    let until = Instant::now() + Duration::from_millis(25);
    let mut pids = [0 as libc::pid_t; MEMBERS + 1];
    // SAFETY: the buffer is writable for its supplied byte capacity. This API
    // only enumerates IDs; it sends no signals and reads no process arguments.
    let bytes = unsafe {
        libc::proc_listpids(
            PROC_PGRP_ONLY,
            snapshot.group,
            pids.as_mut_ptr().cast(),
            std::mem::size_of_val(&pids) as libc::c_int,
        )
    };
    snapshot.observed_at = Some(Instant::now());
    if bytes < 0 {
        let error = io::Error::last_os_error();
        snapshot.status = SnapshotStatus::Failed {
            kind: error.kind(),
            raw: error.raw_os_error(),
        };
        return snapshot;
    }
    if bytes == 0 {
        // A zero-row diagnostic is not an authoritative absence observation.
        snapshot.status = SnapshotStatus::EmptyOrUnavailable;
        return snapshot;
    }
    let bytes = bytes as usize;
    if bytes > std::mem::size_of_val(&pids) || bytes % std::mem::size_of::<libc::pid_t>() != 0 {
        snapshot.status = SnapshotStatus::Partial;
        return snapshot;
    }
    let count = bytes / std::mem::size_of::<libc::pid_t>();
    snapshot.status = if count > MEMBERS {
        SnapshotStatus::Truncated
    } else {
        SnapshotStatus::Complete
    };
    for pid in pids.into_iter().take(count.min(MEMBERS)) {
        if Instant::now() >= until {
            snapshot.status = SnapshotStatus::WorkLimit;
            break;
        }
        if pid <= 0 {
            snapshot.status = SnapshotStatus::Partial;
            continue;
        }
        // SAFETY: a zeroed C output record is valid and its full capacity is
        // supplied to proc_pidinfo. Only bounded kernel status/comm is retained.
        let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
        let size = std::mem::size_of_val(&info) as libc::c_int;
        // SAFETY: info remains writable for the complete size of the C record.
        let got = unsafe {
            libc::proc_pidinfo(
                pid,
                libc::PROC_PIDTBSDINFO,
                0,
                (&mut info as *mut libc::proc_bsdinfo).cast(),
                size,
            )
        };
        if got != size {
            snapshot.unresolved_pids.push(pid as u32);
            if snapshot.status == SnapshotStatus::Complete {
                snapshot.status = SnapshotStatus::Partial;
            }
            continue;
        }
        let comm: Vec<u8> = info
            .pbi_comm
            .iter()
            .take_while(|byte| **byte != 0)
            .map(|byte| *byte as u8)
            .collect();
        if info.pbi_pgid != snapshot.group || info.pbi_pid != pid as u32 {
            // Enumeration/detail queries are not one atomic observation.
            snapshot.status = SnapshotStatus::Partial;
        }
        snapshot.members.push(GroupMember {
            pid: info.pbi_pid,
            parent: info.pbi_ppid,
            group: info.pbi_pgid,
            native_state: info.pbi_status,
            zombie: info.pbi_status == libc::SZOMB,
            comm: String::from_utf8_lossy(&comm).into_owned(),
            start_seconds: info.pbi_start_tvsec,
            start_microseconds: info.pbi_start_tvusec,
        });
    }
    snapshot
}

#[cfg(all(test, not(target_os = "macos")))]
fn collect_group_snapshot(mut snapshot: GroupSnapshot) -> GroupSnapshot {
    // Do not substitute an unbounded/global ps command or inspect argv.
    snapshot.status = SnapshotStatus::Unsupported;
    snapshot.observed_at = Some(Instant::now());
    snapshot
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AnchorEvent {
    ExitObserved,
    FinalSignal,
    Reaped,
    Lost,
}

/// A numeric group ID supports non-destructive absence observations. Destructive
/// use additionally requires the live/unreaped leader anchor below.
#[cfg(unix)]
#[derive(Clone, Copy)]
struct OwnedGroup {
    id: u32,
}

#[cfg(unix)]
impl OwnedGroup {
    fn signal(self, signal: libc::c_int) -> io::Result<()> {
        let id = libc::pid_t::try_from(self.id)
            .ok()
            .filter(|id| *id > 0)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid owned group ID"))?;
        // SAFETY: the ID is positive. SIGKILL is issued only through UnixLeader's
        // anchored final-signal gate; all later calls use signal zero.
        if unsafe { libc::killpg(id, signal) } == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }

    fn absent(self) -> io::Result<bool> {
        match self.signal(0) {
            Ok(()) => Ok(false),
            Err(error) if error.raw_os_error() == Some(libc::ESRCH) => Ok(true),
            Err(error) => Err(error),
        }
    }
}

#[cfg(unix)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AnchorPhase {
    Held,
    Signalling,
    SignalFinished,
    Released,
    Lost,
}

/// The isolated owner is the exclusive reaper of this child. WNOWAIT preserves
/// its slot even after exit, preventing PID/PGID reuse before the last killpg.
/// ECHILD or another unprovable observation fails closed, never as a guessed ID.
#[cfg(unix)]
struct UnixLeader {
    group: OwnedGroup,
    phase: AnchorPhase,
    exit_observed: Option<bool>,
    reaped: Option<std::process::ExitStatus>,
}

#[cfg(unix)]
impl UnixLeader {
    fn new(id: u32) -> Self {
        Self {
            group: OwnedGroup { id },
            phase: AnchorPhase::Held,
            exit_observed: None,
            reaped: None,
        }
    }

    fn observe(&mut self) -> io::Result<Option<bool>> {
        self.observe_with(observe_unreaped)
    }

    fn observe_with(
        &mut self,
        inspect: impl FnOnce(u32) -> io::Result<Option<bool>>,
    ) -> io::Result<Option<bool>> {
        if self.phase != AnchorPhase::Held {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        match inspect(self.group.id) {
            Ok(exit) => {
                if exit.is_some() {
                    self.exit_observed = exit;
                }
                Ok(exit)
            }
            Err(error) => {
                if error.kind() != io::ErrorKind::Interrupted {
                    self.phase = AnchorPhase::Lost;
                }
                Err(error)
            }
        }
    }

    fn final_signal(
        &mut self,
        send: impl FnOnce(OwnedGroup) -> io::Result<()>,
    ) -> io::Result<io::Result<()>> {
        self.final_signal_with(observe_unreaped, send)
    }

    fn final_signal_with(
        &mut self,
        inspect: impl FnOnce(u32) -> io::Result<Option<bool>>,
        send: impl FnOnce(OwnedGroup) -> io::Result<()>,
    ) -> io::Result<io::Result<()>> {
        if self.phase != AnchorPhase::Held {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        // Revalidate without releasing the child slot. No PID-existence probe
        // can substitute for this own-child observation.
        if let Err(error) = self.observe_with(inspect) {
            self.phase = AnchorPhase::Lost;
            return Err(error);
        }
        self.phase = AnchorPhase::Signalling;
        let result = send(self.group);
        // Even a failed final request cannot be retried after releasing identity.
        self.phase = AnchorPhase::SignalFinished;
        Ok(result)
    }

    fn reap(
        &mut self,
        child: &mut dyn process_wrap::std::ChildWrapper,
    ) -> io::Result<Option<std::process::ExitStatus>> {
        self.reap_with(|| child.inner_mut().try_wait())
    }

    fn reap_with(
        &mut self,
        reap: impl FnOnce() -> io::Result<Option<std::process::ExitStatus>>,
    ) -> io::Result<Option<std::process::ExitStatus>> {
        match self.phase {
            AnchorPhase::Released => return Ok(self.reaped),
            AnchorPhase::SignalFinished => (),
            _ => return Err(io::ErrorKind::InvalidInput.into()),
        }
        match reap() {
            Ok(status) => {
                if status.is_some() {
                    self.reaped = status;
                    self.phase = AnchorPhase::Released;
                }
                Ok(status)
            }
            Err(error) => {
                if error.kind() != io::ErrorKind::Interrupted {
                    self.phase = AnchorPhase::Lost;
                }
                Err(error)
            }
        }
    }
}

#[cfg(unix)]
fn observe_unreaped(id: u32) -> io::Result<Option<bool>> {
    let pid = libc::pid_t::try_from(id)
        .ok()
        .filter(|pid| *pid > 0)
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    // SAFETY: siginfo_t is a C output record; zero initialization also supplies
    // the required no-event sentinel when WNOHANG finds no exited child.
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    // SAFETY: info is writable and P_PID names only this owner's child. WNOWAIT
    // explicitly prevents this observation from releasing its identity anchor.
    if unsafe {
        libc::waitid(
            libc::P_PID,
            pid as libc::id_t,
            &mut info,
            libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
        )
    } != 0
    {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: waitid initialized the child-event fields (or the zero sentinel).
    let observed = unsafe { info.si_pid() };
    if observed == 0 {
        return Ok(None);
    }
    if observed != pid {
        return Err(io::ErrorKind::InvalidData.into());
    }
    match info.si_code {
        libc::CLD_EXITED => {
            // SAFETY: the record is an exit event for the selected child.
            Ok(Some(unsafe { info.si_status() } == 0))
        }
        libc::CLD_KILLED | libc::CLD_DUMPED => Ok(Some(false)),
        _ => Err(io::ErrorKind::InvalidData.into()),
    }
}

#[cfg(unix)]
fn nonblocking(pipe: &impl std::os::fd::AsRawFd) -> io::Result<()> {
    let descriptor = pipe.as_raw_fd();
    // SAFETY: the borrowed pipe keeps its descriptor live during both calls.
    let flags = unsafe { libc::fcntl(descriptor, libc::F_GETFL) };
    if flags == -1 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: F_SETFL changes flags, not descriptor ownership or lifetime.
    if unsafe { libc::fcntl(descriptor, libc::F_SETFL, flags | libc::O_NONBLOCK) } == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

struct Shared {
    state: Mutex<State>,
    changed: Condvar,
    started: Instant,
    bounds: Bounds,
    resident: bool,
    poisoned: Arc<AtomicBool>,
    output: AtomicUsize,
    overflow: AtomicBool,
    #[cfg(test)]
    hold_cleanup: AtomicBool,
    #[cfg(test)]
    fail_termination: AtomicBool,
    #[cfg(test)]
    writer_handle_dropped: Mutex<Option<WriterHandleDropped>>,
    #[cfg(all(test, unix))]
    snapshots_requested: std::sync::atomic::AtomicU8,
}

impl Shared {
    fn new(resident: bool, bounds: Bounds, poisoned: Arc<AtomicBool>) -> Self {
        Self {
            state: Mutex::new(State {
                outcome: CopyState::Starting,
                cleanup_until: None,
                cleanup: CleanupState::NotRequested,
                finished: false,
                #[cfg(test)]
                evidence: LifecycleEvidence::default(),
            }),
            changed: Condvar::new(),
            started: Instant::now(),
            bounds,
            resident,
            poisoned,
            output: AtomicUsize::new(0),
            overflow: AtomicBool::new(false),
            #[cfg(test)]
            hold_cleanup: AtomicBool::new(false),
            #[cfg(test)]
            fail_termination: AtomicBool::new(false),
            #[cfg(test)]
            writer_handle_dropped: Mutex::new(None),
            #[cfg(all(test, unix))]
            snapshots_requested: std::sync::atomic::AtomicU8::new(0),
        }
    }

    /// Caller holds the state lock. All termination paths share this cutoff.
    fn finish_locked(&self, state: &mut State, outcome: CopyState) {
        if state.cleanup_until.is_none() {
            let starting = state.outcome == CopyState::Starting;
            state.outcome = outcome;
            let now = Instant::now();
            let until = now + self.bounds.cleanup;
            state.cleanup_until = Some(
                if starting || matches!(outcome, CopyState::Failed(CopyFailure::InitialTimeout)) {
                    until.min(self.started + self.bounds.initial)
                } else {
                    until
                },
            );
            state.cleanup = CleanupState::Pending;
            #[cfg(test)]
            {
                state.evidence.cleanup_requested_at = Some(now);
                state.evidence.cleanup_until = state.cleanup_until;
            }
            self.changed.notify_all();
        }
    }

    fn finish(&self, outcome: CopyState) {
        let mut state = self.state.lock().unwrap();
        // A one-shot leader may have exited successfully before its final pipe
        // read fails. Do not leave that real capture failure as delivery success;
        // the original cleanup cutoff still applies.
        if matches!(outcome, CopyState::Failed(CopyFailure::Capture))
            && state.outcome == CopyState::AttemptedUnverified
            && !state.finished
        {
            state.outcome = outcome;
        }
        self.finish_locked(&mut state, outcome);
    }

    fn refresh_locked(&self, state: &mut State) {
        let now = Instant::now();
        #[cfg(test)]
        {
            state.evidence.last_deadline_check = Some(now);
        }
        if self.overflow.load(Ordering::Acquire) {
            // Real output overflow is retained even if another failure won a race.
            if !state.finished {
                let outcome = CopyState::Failed(CopyFailure::OutputLimit);
                self.finish_locked(state, outcome);
                state.outcome = outcome;
            }
        } else if state.cleanup_until.is_none() {
            if matches!(state.outcome, CopyState::Starting)
                && now >= self.started + self.bounds.initial - self.bounds.cleanup
            {
                self.finish_locked(state, CopyState::Failed(CopyFailure::InitialTimeout));
            } else if self.resident && now >= self.started + self.bounds.lease {
                self.finish_locked(state, CopyState::LeaseExpired);
            }
        }
        if state.cleanup == CleanupState::Pending
            && state.cleanup_until.is_some_and(|until| now >= until)
        {
            state.cleanup = CleanupState::Uncertain;
            #[cfg(test)]
            {
                state.evidence.uncertain_at = Some(now);
            }
            self.poisoned.store(true, Ordering::Release);
            self.changed.notify_all();
        }
    }

    fn observe(&self) -> CopyObservation {
        let mut state = self.state.lock().unwrap();
        self.refresh_locked(&mut state);
        CopyObservation {
            state: state.outcome,
            cleanup: state.cleanup,
        }
    }

    fn stopping(&self) -> bool {
        let mut state = self.state.lock().unwrap();
        self.refresh_locked(&mut state);
        state.cleanup_until.is_some()
    }

    fn attempted(&self) {
        let mut state = self.state.lock().unwrap();
        self.refresh_locked(&mut state);
        if state.cleanup_until.is_none() {
            state.outcome = CopyState::AttemptedUnverified;
            self.changed.notify_all();
        }
    }

    fn acknowledge(&self) {
        let mut state = self.state.lock().unwrap();
        self.refresh_locked(&mut state);
        state.finished = true;
        #[cfg(test)]
        {
            // The exact deadline decision instant, not a later diagnostic write
            // that could itself be descheduled across the cutoff.
            state.evidence.finished_at = state.evidence.last_deadline_check;
        }
        if state.cleanup != CleanupState::Uncertain {
            state.cleanup = CleanupState::Acknowledged;
        }
        self.changed.notify_all();
    }

    #[cfg(unix)]
    fn quarantine_anchor(&self, error: &io::Error) {
        let mut state = self.state.lock().unwrap();
        self.refresh_locked(&mut state);
        let outcome = if state.outcome == CopyState::Failed(CopyFailure::OutputLimit) {
            state.outcome
        } else {
            CopyState::Failed(CopyFailure::LeaderAnchorUnavailable)
        };
        self.finish_locked(&mut state, outcome);
        state.outcome = outcome;
        state.cleanup = CleanupState::Uncertain;
        self.poisoned.store(true, Ordering::Release);
        #[cfg(test)]
        {
            if state.evidence.anchor_error_kind.is_none() {
                state.evidence.anchor_error_kind = Some(error.kind());
                state.evidence.anchor_error_raw = error.raw_os_error();
            }
            state.evidence.uncertain_at.get_or_insert_with(Instant::now);
            if !state.evidence.anchor_events.contains(&AnchorEvent::Lost) {
                state.evidence.anchor_events.push(AnchorEvent::Lost);
            }
        }
        #[cfg(not(test))]
        let _ = error;
        self.changed.notify_all();
    }

    #[cfg(test)]
    fn record(&self, update: impl FnOnce(&mut LifecycleEvidence)) {
        update(&mut self.state.lock().unwrap().evidence);
    }

    #[cfg(test)]
    fn evidence(&self) -> LifecycleEvidence {
        self.state.lock().unwrap().evidence.clone()
    }

    #[cfg(all(test, unix))]
    fn request_group_snapshot(self: &Arc<Self>, point: SnapshotPoint) {
        let bit = 1 << point as u8;
        if self.snapshots_requested.fetch_or(bit, Ordering::AcqRel) & bit != 0 {
            return;
        }
        let pending = {
            let mut state = self.state.lock().unwrap();
            let Some(group) = state.evidence.group_id else {
                return;
            };
            let snapshot = GroupSnapshot::pending(point, group);
            state.evidence.group_snapshots.push(snapshot.clone());
            snapshot
        };
        let shared = self.clone();
        // At most four diagnostic lanes per attempt, never joined by the owner
        // or foreground. A stalled native query stays visibly Pending.
        let result = thread::Builder::new()
            .name("clipboard-fixture-group-state".into())
            .spawn(move || {
                let mut snapshot = collect_group_snapshot(pending);
                snapshot.completed_at = Some(Instant::now());
                shared.record(|evidence| {
                    if let Some(slot) = evidence
                        .group_snapshots
                        .iter_mut()
                        .find(|slot| slot.point == point)
                    {
                        *slot = snapshot;
                    }
                });
            });
        if let Err(error) = result {
            self.record(|evidence| {
                if let Some(slot) = evidence
                    .group_snapshots
                    .iter_mut()
                    .find(|slot| slot.point == point)
                {
                    slot.status = SnapshotStatus::Failed {
                        kind: error.kind(),
                        raw: error.raw_os_error(),
                    };
                }
            });
        }
    }

    fn stop(&self, reason: StopReason) -> CopyObservation {
        let mut state = self.state.lock().unwrap();
        self.refresh_locked(&mut state);
        self.finish_locked(&mut state, CopyState::Stopped(reason));
        loop {
            self.refresh_locked(&mut state);
            if state.cleanup != CleanupState::Pending {
                return CopyObservation {
                    state: state.outcome,
                    cleanup: state.cleanup,
                };
            }
            let until = state.cleanup_until.expect("pending cleanup has a cutoff");
            let (observed, _) = self
                .changed
                .wait_timeout(state, until.saturating_duration_since(Instant::now()))
                .unwrap();
            state = observed;
        }
    }
}

/// One invocation's clipboard ownership. It never carries payloads or outcomes
/// into persisted installation state.
pub(crate) struct ClipboardSession {
    context: ClipboardContext,
    active: Option<Arc<Shared>>,
    poisoned: Arc<AtomicBool>,
    closed: bool,
}

impl ClipboardSession {
    pub(crate) fn new(context: ClipboardContext) -> Self {
        Self {
            context,
            active: None,
            poisoned: Arc::new(AtomicBool::new(false)),
            closed: false,
        }
    }

    /// Call only for an affirmative user copy action, never for presentation.
    /// This starts an isolated owner and returns without waiting on helper I/O.
    pub(crate) fn begin_explicit_copy(
        &mut self,
        snippet: &str,
    ) -> Result<CopyAttempt, CopyFailure> {
        let started = Instant::now();
        self.check_request(snippet)?;
        let backend = self.context.backend?;
        // Even trusted system-path resolution belongs to the isolated lane and
        // its initial deadline, not an unbounded foreground system call.
        self.start_with(
            move || platform_command(backend),
            backend.resident(),
            snippet,
            Bounds::default(),
            started,
        )
    }

    fn check_request(&self, snippet: &str) -> Result<(), CopyFailure> {
        if self.closed {
            return Err(CopyFailure::SessionClosed);
        }
        if self.poisoned.load(Ordering::Acquire) {
            return Err(CopyFailure::CleanupUncertain);
        }
        if snippet.len() > INPUT {
            return Err(CopyFailure::PayloadLimit);
        }
        if snippet.contains('\0') {
            return Err(CopyFailure::EmbeddedNul);
        }
        if let Some(active) = &self.active {
            match active.observe().cleanup {
                CleanupState::NotRequested => return Err(CopyFailure::ActiveAttempt),
                CleanupState::Pending => return Err(CopyFailure::CleanupPending),
                CleanupState::Uncertain => return Err(CopyFailure::CleanupUncertain),
                CleanupState::Acknowledged => (),
            }
        }
        Ok(())
    }

    #[cfg(test)]
    fn start(
        &mut self,
        command: Command,
        resident: bool,
        snippet: &str,
        bounds: Bounds,
    ) -> Result<CopyAttempt, CopyFailure> {
        self.start_with(
            move || Ok(command),
            resident,
            snippet,
            bounds,
            Instant::now(),
        )
    }

    fn start_with(
        &mut self,
        command: impl FnOnce() -> Result<Command, CopyFailure> + Send + 'static,
        resident: bool,
        snippet: &str,
        bounds: Bounds,
        started: Instant,
    ) -> Result<CopyAttempt, CopyFailure> {
        self.check_request(snippet)?;
        let mut state = Shared::new(resident, bounds, self.poisoned.clone());
        state.started = started;
        let shared = Arc::new(state);
        let owner = shared.clone();
        let payload = snippet.as_bytes().to_vec();
        thread::Builder::new()
            .name("badge-clipboard-owner".into())
            .spawn(move || own(command, payload, owner))
            .map_err(|_| CopyFailure::OwnerUnavailable)?;
        self.active = Some(shared.clone());
        Ok(CopyAttempt { shared })
    }

    /// Idempotent. Closing without a copy request never starts any work.
    pub(crate) fn close(&mut self) -> Option<CopyObservation> {
        self.closed = true;
        self.active
            .as_ref()
            .map(|active| active.stop(StopReason::HandoffExit))
    }
}

impl Drop for ClipboardSession {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

pub(crate) struct CopyAttempt {
    shared: Arc<Shared>,
}

impl CopyAttempt {
    /// Non-blocking snapshot. Polling never renews startup, lease or cleanup.
    pub(crate) fn poll(&self) -> CopyObservation {
        self.shared.observe()
    }

    pub(crate) fn stop(&self, reason: StopReason) -> CopyObservation {
        self.shared.stop(reason)
    }
}

impl Drop for CopyAttempt {
    fn drop(&mut self) {
        let _ = self.stop(StopReason::HandoffExit);
    }
}

// Literal code only: no payload appears in PowerShell arguments or source. Read
// raw bytes rather than pipeline lines, decode strict UTF-8, and pass the exact
// string to an STA clipboard API. The extra byte independently detects overflow.
const WINDOWS_SCRIPT: &str = r#"$ErrorActionPreference = 'Stop'
try {
  $inputStream = [Console]::OpenStandardInput()
  $buffer = New-Object byte[] 131073
  $count = 0
  while ($count -lt $buffer.Length) {
    $read = $inputStream.Read($buffer, $count, $buffer.Length - $count)
    if ($read -eq 0) { break }
    $count += $read
  }
  if ($count -gt 131072) { exit 1 }
  $utf8 = New-Object System.Text.UTF8Encoding($false, $true)
  $text = $utf8.GetString($buffer, 0, $count)
  if ($text.IndexOf([char]0) -ge 0) { exit 1 }
  Add-Type -AssemblyName System.Windows.Forms
  [System.Windows.Forms.Clipboard]::SetText($text)
  exit 0
} catch { exit 1 }
"#;

fn configure_command(backend: Backend, executable: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut command = Command::new(executable);
    match backend {
        Backend::Mac => {
            command
                .env("LC_ALL", "en_US.UTF-8")
                .env("LANG", "en_US.UTF-8");
        }
        Backend::Windows => {
            command.args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-STA",
                "-Command",
                WINDOWS_SCRIPT,
            ]);
        }
        Backend::Wayland => {
            command.args(["--foreground", "--type", "text/plain;charset=utf-8"]);
        }
        Backend::X11 => {
            command.args(["-selection", "clipboard", "-in", "-quiet"]);
        }
    }
    command
}

fn platform_command(backend: Backend) -> Result<Command, CopyFailure> {
    match backend {
        Backend::Mac => Ok(configure_command(backend, "/usr/bin/pbcopy")),
        Backend::Wayland => Ok(configure_command(backend, "wl-copy")),
        Backend::X11 => Ok(configure_command(backend, "xclip")),
        Backend::Windows => {
            #[cfg(windows)]
            {
                Ok(configure_command(backend, windows_powershell()?))
            }
            #[cfg(not(windows))]
            {
                Err(CopyFailure::UnsupportedPlatform)
            }
        }
    }
}

#[cfg(windows)]
fn windows_powershell() -> Result<std::path::PathBuf, CopyFailure> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    // Resolve through Windows, not PATH, COMSPEC or caller-controlled SystemRoot.
    // This existing kernel32 API needs no new windows-sys feature.
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetSystemDirectoryW(buffer: *mut u16, size: u32) -> u32;
    }
    let mut buffer = [0u16; 32768];
    // SAFETY: buffer is writable for the full supplied number of UTF-16 units.
    let count = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    if count == 0 || count >= buffer.len() {
        return Err(CopyFailure::SystemExecutableUnavailable);
    }
    let mut path = std::path::PathBuf::from(OsString::from_wide(&buffer[..count]));
    if !path.is_absolute() {
        return Err(CopyFailure::SystemExecutableUnavailable);
    }
    path.push("WindowsPowerShell");
    path.push("v1.0");
    path.push("powershell.exe");
    Ok(path)
}

fn capture(
    mut pipe: impl Read + Send + 'static,
    shared: Arc<Shared>,
) -> io::Result<JoinHandle<io::Result<()>>> {
    thread::Builder::new()
        .name("badge-clipboard-capture".into())
        .spawn(move || {
            let mut buffer = [0u8; 4096];
            loop {
                let count = match pipe.read(&mut buffer) {
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                        if shared.stopping() {
                            // Close our reader rather than wait indefinitely for
                            // EOF from an inherited writer. Group disappearance
                            // is proved independently, never inferred from EOF.
                            return Ok(());
                        }
                        thread::sleep(POLL);
                        continue;
                    }
                    Err(error) => {
                        shared.finish(CopyState::Failed(CopyFailure::Capture));
                        return Err(error);
                    }
                    Ok(count) => count,
                };
                if count == 0 {
                    return Ok(());
                }
                // Saturate at the overflow sentinel; never retain helper output.
                let previous = shared
                    .output
                    .fetch_update(Ordering::AcqRel, Ordering::Acquire, |total| {
                        Some(total.saturating_add(count).min(OUTPUT + 1))
                    })
                    .unwrap();
                if previous.saturating_add(count) > OUTPUT {
                    shared.overflow.store(true, Ordering::Release);
                    shared.finish(CopyState::Failed(CopyFailure::OutputLimit));
                    return Ok(());
                }
            }
        })
}

#[cfg(unix)]
fn capture_pipe(
    pipe: impl Read + std::os::fd::AsRawFd + Send + 'static,
    shared: Arc<Shared>,
) -> io::Result<JoinHandle<io::Result<()>>> {
    nonblocking(&pipe)?;
    capture(pipe, shared)
}

#[cfg(not(unix))]
fn capture_pipe(
    pipe: impl Read + Send + 'static,
    shared: Arc<Shared>,
) -> io::Result<JoinHandle<io::Result<()>>> {
    capture(pipe, shared)
}

#[cfg(not(test))]
fn write_payload(
    mut pipe: std::process::ChildStdin,
    payload: &[u8],
    shared: &Shared,
) -> io::Result<()> {
    #[cfg(unix)]
    nonblocking(&pipe)?;
    let mut offset = 0;
    while offset < payload.len() {
        if shared.stopping() {
            return Err(io::ErrorKind::Interrupted.into());
        }
        match pipe.write(&payload[offset..]) {
            Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(count) => offset += count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => (),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => thread::sleep(POLL),
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

#[cfg(test)]
fn write_payload(
    mut pipe: std::process::ChildStdin,
    payload: &[u8],
    shared: &Shared,
) -> io::Result<()> {
    // Mirror the production write loop, retaining its result without retaining
    // the handle. No diagnostic lock is held during writes or actual drop.
    let mut offset = 0;
    let result: io::Result<()> = (|| {
        #[cfg(unix)]
        nonblocking(&pipe)?;
        while offset < payload.len() {
            if shared.stopping() {
                return Err(io::ErrorKind::Interrupted.into());
            }
            match pipe.write(&payload[offset..]) {
                Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                Ok(count) => offset += count,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => (),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => thread::sleep(POLL),
                Err(error) => return Err(error),
            }
        }
        Ok(())
    })();
    drop(pipe);
    let event = WriterHandleDropped {
        at: Instant::now(),
        bytes_written: offset,
        error: result
            .as_ref()
            .err()
            .map(|error| (error.kind(), error.raw_os_error())),
    };
    if let Ok(mut slot) = shared.writer_handle_dropped.try_lock() {
        if slot.is_none() {
            *slot = Some(event);
        }
    }
    result
}

/// No terminal access. This lane owns the child and every I/O thread until they
/// finish, including after the foreground's cleanup acknowledgement has expired.
fn own(
    command: impl FnOnce() -> Result<Command, CopyFailure>,
    payload: Vec<u8>,
    shared: Arc<Shared>,
) {
    if shared.stopping() {
        shared.acknowledge();
        return;
    }
    let mut command = match command() {
        Ok(command) => command,
        Err(failure) => {
            shared.finish(CopyState::Failed(failure));
            shared.acknowledge();
            return;
        }
    };
    if shared.stopping() {
        shared.acknowledge();
        return;
    }
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut wrapped = CommandWrap::from(command);
    #[cfg(unix)]
    wrapped.wrap(process_wrap::std::ProcessGroup::leader());
    #[cfg(windows)]
    wrapped.wrap(process_wrap::std::JobObject);
    let mut child = match wrapped.spawn() {
        Ok(child) => child,
        Err(_) => {
            shared.finish(CopyState::Failed(CopyFailure::HelperUnavailable));
            shared.acknowledge();
            return;
        }
    };
    #[cfg(unix)]
    let mut anchor = UnixLeader::new(child.id());
    #[cfg(unix)]
    let group = anchor.group;
    #[cfg(test)]
    shared.record(|evidence| {
        evidence.spawned = true;
        #[cfg(unix)]
        {
            evidence.group_id = Some(group.id);
        }
    });
    let mut readers = Vec::new();
    let mut writer = None;
    if let Some(pipe) = child.stdout().take() {
        match capture_pipe(pipe, shared.clone()) {
            Ok(handle) => {
                readers.push(handle);
                #[cfg(test)]
                shared.record(|evidence| evidence.readers_started += 1);
            }
            Err(_) => shared.finish(CopyState::Failed(CopyFailure::Capture)),
        }
    } else {
        shared.finish(CopyState::Failed(CopyFailure::Capture));
    }
    if let Some(pipe) = child.stderr().take() {
        match capture_pipe(pipe, shared.clone()) {
            Ok(handle) => {
                readers.push(handle);
                #[cfg(test)]
                shared.record(|evidence| evidence.readers_started += 1);
            }
            Err(_) => shared.finish(CopyState::Failed(CopyFailure::Capture)),
        }
    } else {
        shared.finish(CopyState::Failed(CopyFailure::Capture));
    }
    if !shared.stopping() {
        if let Some(pipe) = child.stdin().take() {
            let control = shared.clone();
            match thread::Builder::new()
                .name("badge-clipboard-stdin".into())
                .spawn(move || write_payload(pipe, &payload, &control))
            {
                Ok(handle) => {
                    writer = Some(handle);
                    #[cfg(test)]
                    shared.record(|evidence| evidence.writer_started = true);
                }
                Err(_) => shared.finish(CopyState::Failed(CopyFailure::Stdin)),
            }
        } else {
            shared.finish(CopyState::Failed(CopyFailure::Stdin));
        }
    }
    // Closing an unclaimed stdin is important on setup failure.
    drop(child.stdin().take());
    let mut delivered = false;
    #[cfg(not(unix))]
    let mut leader = None;
    while !shared.stopping() {
        if writer.as_ref().is_some_and(JoinHandle::is_finished) {
            let result = writer.take().expect("finished writer").join();
            #[cfg(test)]
            shared.record(|evidence| evidence.writer_joined = true);
            match result {
                Ok(Ok(())) => delivered = true,
                _ => shared.finish(CopyState::Failed(CopyFailure::Stdin)),
            }
        }
        // Unix observation must not reap: the child slot anchors the group until
        // its final destructive signal. Windows keeps its stable job handle.
        #[cfg(unix)]
        let observation = anchor.observe();
        #[cfg(not(unix))]
        let observation = child
            .inner_mut()
            .try_wait()
            .map(|status| status.map(|status| status.success()));
        match observation {
            Ok(Some(success)) => {
                #[cfg(not(unix))]
                {
                    leader = Some(success);
                }
                #[cfg(test)]
                shared.record(|evidence| {
                    #[cfg(unix)]
                    if !evidence.anchor_events.contains(&AnchorEvent::ExitObserved) {
                        evidence.anchor_events.push(AnchorEvent::ExitObserved);
                    }
                    #[cfg(not(unix))]
                    {
                        evidence.leader_reaped = true;
                    }
                });
                if shared.resident {
                    shared.finish(CopyState::HelperExited { success });
                } else if !success {
                    shared.finish(CopyState::Failed(CopyFailure::HelperFailed));
                } else if delivered {
                    shared.attempted();
                    shared.finish(CopyState::AttemptedUnverified);
                }
            }
            Ok(None) => {
                if shared.resident && delivered {
                    shared.attempted();
                }
            }
            #[cfg(unix)]
            Err(error) if error.kind() == io::ErrorKind::Interrupted => (),
            Err(error) => {
                #[cfg(unix)]
                shared.quarantine_anchor(&error);
                #[cfg(not(unix))]
                {
                    let _ = error;
                    shared.finish(CopyState::Failed(CopyFailure::Process));
                }
            }
        }
        if readers.iter().any(|reader| reader.is_finished()) {
            // Join finished readers only; an EOF during residence is not proof
            // of failure, but a capture I/O failure must not be hidden.
            let mut index = 0;
            while index < readers.len() {
                if readers[index].is_finished() {
                    let result = readers.swap_remove(index).join();
                    #[cfg(test)]
                    shared.record(|evidence| evidence.readers_joined += 1);
                    if !matches!(result, Ok(Ok(()))) {
                        shared.finish(CopyState::Failed(CopyFailure::Capture));
                    }
                } else {
                    index += 1;
                }
            }
        }
        if !shared.stopping() {
            thread::sleep(POLL);
        }
    }
    // Even a successful one-shot leader may leave descendants holding pipes.
    // Signal the whole owned group/job before draining and acknowledging.
    #[cfg(all(test, unix))]
    let group_present_before_signal = if anchor.phase == AnchorPhase::Held {
        group.absent().ok().map(|absent| !absent)
    } else {
        None
    };
    #[cfg(test)]
    let injected_failure = shared.fail_termination.swap(false, Ordering::AcqRel);
    #[cfg(not(test))]
    let injected_failure = false;
    #[cfg(unix)]
    let kill = match anchor.final_signal(|group| {
        #[cfg(test)]
        shared.record(|evidence| {
            evidence.anchor_held_at_signal = true;
            evidence.anchor_events.push(AnchorEvent::FinalSignal);
        });
        if injected_failure {
            Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "fixture termination refusal",
            ))
        } else {
            group.signal(libc::SIGKILL)
        }
    }) {
        Ok(result) => result,
        Err(error) => {
            shared.quarantine_anchor(&error);
            Err(error)
        }
    };
    #[cfg(not(unix))]
    let kill = if injected_failure {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "fixture termination refusal",
        ))
    } else {
        child.start_kill()
    };
    #[cfg(all(windows, not(test)))]
    let _ = &kill; // Job-wide completion, not this request result, proves cleanup.
    #[cfg(unix)]
    let mut group_absent = false;
    #[cfg(test)]
    shared.record(|evidence| {
        evidence.kill_requested = true;
        #[cfg(unix)]
        {
            evidence.kill_syscall_issued =
                !injected_failure && anchor.phase == AnchorPhase::SignalFinished;
            evidence.leader_exit_observed_before_signal = anchor.exit_observed.is_some();
        }
        #[cfg(not(unix))]
        {
            evidence.kill_syscall_issued = !injected_failure;
            evidence.leader_exit_observed_before_signal = leader.is_some();
        }
        #[cfg(unix)]
        {
            evidence.group_present_before_signal = group_present_before_signal;
        }
        evidence.signal_request_accepted = kill.is_ok();
        evidence.kill_error_kind = kill.as_ref().err().map(io::Error::kind);
        evidence.kill_error_raw = kill.as_ref().err().and_then(io::Error::raw_os_error);
    });
    #[cfg(unix)]
    let mut reaped = false;
    #[cfg(not(unix))]
    let mut reaped = leader.is_some();
    loop {
        #[cfg(windows)]
        {
            // Unlike the direct-leader poll, this checks the entire job.
            reaped = matches!(child.try_wait(), Ok(Some(_)));
        }
        #[cfg(unix)]
        if !reaped && anchor.phase != AnchorPhase::Lost {
            match anchor.reap(child.as_mut()) {
                Ok(status) => reaped = status.is_some(),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => (),
                Err(error) => shared.quarantine_anchor(&error),
            }
        }
        #[cfg(not(any(unix, windows)))]
        if !reaped {
            reaped = matches!(child.inner_mut().try_wait(), Ok(Some(_)));
        }
        #[cfg(test)]
        if reaped {
            shared.record(|evidence| {
                if !evidence.leader_reaped {
                    evidence.anchor_events.push(AnchorEvent::Reaped);
                }
                evidence.leader_reaped = true;
            });
        }
        #[cfg(unix)]
        if reaped && !group_absent && anchor.phase != AnchorPhase::Lost {
            // Non-destructive only: a reused number may conservatively delay
            // absence, but can never authorise another signal after release.
            match group.absent() {
                Ok(absent) => group_absent = absent,
                Err(error) => {
                    #[cfg(test)]
                    shared.record(|evidence| {
                        evidence.group_probe_error_kind = Some(error.kind());
                        evidence.group_probe_error_raw = error.raw_os_error();
                    });
                    #[cfg(not(test))]
                    let _ = error;
                }
            }
        }
        #[cfg(unix)]
        let containment_finished = group_absent;
        #[cfg(windows)]
        let containment_finished = reaped;
        #[cfg(not(any(unix, windows)))]
        let containment_finished = reaped && kill.is_ok();
        #[cfg(all(test, unix))]
        shared.record(|evidence| evidence.group_absent = group_absent);

        // Join each ready lane independently. A live inherited writer must not
        // conceal that the other capture already completed. Unix lanes close
        // cooperatively on stop instead of requiring every inherited FD to EOF.
        if writer.as_ref().is_some_and(JoinHandle::is_finished) {
            let _ = writer.take().expect("finished cleanup writer").join();
            #[cfg(test)]
            shared.record(|evidence| evidence.writer_joined = true);
        }
        let mut index = 0;
        while index < readers.len() {
            if readers[index].is_finished() {
                let result = readers.swap_remove(index).join();
                #[cfg(test)]
                shared.record(|evidence| evidence.readers_joined += 1);
                if !matches!(result, Ok(Ok(()))) {
                    shared.finish(CopyState::Failed(CopyFailure::Capture));
                }
            } else {
                index += 1;
            }
        }
        let io_finished = writer.is_none() && readers.is_empty();
        #[cfg(test)]
        let held = shared.hold_cleanup.load(Ordering::Acquire);
        #[cfg(not(test))]
        let held = false;
        #[cfg(unix)]
        if anchor.phase == AnchorPhase::Lost && io_finished {
            // Identity cannot be reconstructed from a numeric PGID. Retain the
            // child wrapper/ownership record without any further kill or reap.
            // Foreground already received typed uncertainty and session poison.
            loop {
                thread::park();
            }
        }
        if reaped && containment_finished && io_finished && !held {
            // Absence/job completion can recover from an earlier failed kill.
            // Conversely, an accepted kill alone never proves group absence.
            // Sticky Uncertain and session poisoning survive a late completion.
            shared.acknowledge();
            return;
        }
        #[cfg(all(test, unix))]
        {
            let observed = shared.observe();
            if observed.cleanup == CleanupState::Uncertain
                && !group_absent
                && anchor.phase == AnchorPhase::Released
            {
                shared.request_group_snapshot(SnapshotPoint::CleanupDeadline);
            }
        }
        #[cfg(not(all(test, unix)))]
        let _ = shared.observe();
        thread::sleep(POLL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context(backend: Backend) -> ClipboardContext {
        ClipboardContext {
            backend: Ok(backend),
        }
    }

    #[test]
    fn construction_close_and_drop_are_inert() {
        let mut session = ClipboardSession::new(context(Backend::Mac));
        assert!(session.active.is_none());
        assert_eq!(session.close(), None);
        assert_eq!(session.close(), None);
        assert_eq!(
            session.begin_explicit_copy("text").err(),
            Some(CopyFailure::SessionClosed)
        );
    }

    #[test]
    fn payload_limits_are_utf8_bytes_and_nul_is_refused_before_commands() {
        let session = ClipboardSession::new(context(Backend::Mac));
        assert!(session.check_request(&"a".repeat(INPUT)).is_ok());
        assert!(session.check_request(&"é".repeat(INPUT / 2)).is_ok());
        assert_eq!(
            session.check_request(&"é".repeat(INPUT / 2 + 1)),
            Err(CopyFailure::PayloadLimit)
        );
        assert_eq!(session.check_request("a\0b"), Err(CopyFailure::EmbeddedNul));
        assert!(session.active.is_none());
    }

    #[test]
    fn linux_route_is_deterministic_without_ssh_inference() {
        assert_eq!(linux_backend(true, true), Ok(Backend::Wayland));
        assert_eq!(linux_backend(true, false), Ok(Backend::Wayland));
        assert_eq!(linux_backend(false, true), Ok(Backend::X11));
        assert_eq!(
            linux_backend(false, false),
            Err(CopyFailure::NoDisplayRoute)
        );
    }

    #[test]
    fn unavailable_context_starts_nothing() {
        let mut session = ClipboardSession::new(ClipboardContext {
            backend: Err(CopyFailure::NoDisplayRoute),
        });
        assert_eq!(
            session.begin_explicit_copy("x").err(),
            Some(CopyFailure::NoDisplayRoute)
        );
        assert!(session.active.is_none());
    }

    fn arguments(command: &Command) -> Vec<String> {
        command
            .get_args()
            .map(|value| value.to_str().unwrap().to_owned())
            .collect()
    }

    #[test]
    fn native_command_policies_have_no_background_or_interpolated_payload() {
        let mac = configure_command(Backend::Mac, "/usr/bin/pbcopy");
        assert!(arguments(&mac).is_empty());
        let env: Vec<_> = mac.get_envs().collect();
        assert!(env.iter().any(|(key, value)| {
            *key == "LC_ALL" && *value == Some(std::ffi::OsStr::new("en_US.UTF-8"))
        }));
        assert_eq!(
            arguments(&configure_command(Backend::Wayland, "wl-copy")),
            ["--foreground", "--type", "text/plain;charset=utf-8"]
        );
        assert_eq!(
            arguments(&configure_command(Backend::X11, "xclip")),
            ["-selection", "clipboard", "-in", "-quiet"]
        );
        let windows = arguments(&configure_command(Backend::Windows, "fixture.exe"));
        assert_eq!(
            &windows[..5],
            [
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-STA",
                "-Command"
            ]
        );
        assert_eq!(windows[5], WINDOWS_SCRIPT);
        assert!(WINDOWS_SCRIPT.contains("OpenStandardInput"));
        assert!(WINDOWS_SCRIPT.contains("UTF8Encoding($false, $true)"));
        assert!(!WINDOWS_SCRIPT.contains("Get-Content"));
        assert!(!windows.iter().any(|arg| arg == "-ExecutionPolicy"));
    }

    #[test]
    fn cleanup_timeout_is_sticky_and_poison_blocks_retry() {
        let mut session = ClipboardSession::new(context(Backend::X11));
        let shared = Arc::new(Shared::new(
            true,
            Bounds {
                cleanup: Duration::from_millis(5),
                ..Bounds::default()
            },
            session.poisoned.clone(),
        ));
        session.active = Some(shared.clone());
        let first = shared.stop(StopReason::Retry);
        assert_eq!(first.cleanup, CleanupState::Uncertain);
        let until = shared.state.lock().unwrap().cleanup_until;
        shared.acknowledge();
        assert_eq!(shared.observe().cleanup, CleanupState::Uncertain);
        assert_eq!(
            session.check_request("new"),
            Err(CopyFailure::CleanupUncertain)
        );
        assert_eq!(session.close().unwrap().cleanup, CleanupState::Uncertain);
        assert_eq!(shared.state.lock().unwrap().cleanup_until, until);
    }

    #[test]
    fn real_capture_failure_after_delivery_keeps_the_original_cleanup_cutoff() {
        let shared = Shared::new(true, Bounds::default(), Arc::new(AtomicBool::new(false)));
        shared.attempted();
        shared.finish(CopyState::AttemptedUnverified);
        let until = shared.state.lock().unwrap().cleanup_until;
        shared.finish(CopyState::Failed(CopyFailure::Capture));
        shared.acknowledge();
        assert_eq!(
            shared.observe(),
            CopyObservation {
                state: CopyState::Failed(CopyFailure::Capture),
                cleanup: CleanupState::Acknowledged,
            }
        );
        assert_eq!(shared.state.lock().unwrap().cleanup_until, until);
    }

    #[test]
    fn combined_capture_boundary_accepts_exact_limit_and_rejects_one_more_byte() {
        let shared = Arc::new(Shared::new(
            true,
            Bounds::default(),
            Arc::new(AtomicBool::new(false)),
        ));
        capture(io::Cursor::new(vec![b'x'; OUTPUT / 2]), shared.clone())
            .unwrap()
            .join()
            .unwrap()
            .unwrap();
        capture(io::Cursor::new(vec![b'y'; OUTPUT / 2]), shared.clone())
            .unwrap()
            .join()
            .unwrap()
            .unwrap();
        assert_eq!(shared.output.load(Ordering::Acquire), OUTPUT);
        assert!(!shared.overflow.load(Ordering::Acquire));
        capture(io::Cursor::new(vec![b'z']), shared.clone())
            .unwrap()
            .join()
            .unwrap()
            .unwrap();
        assert_eq!(
            shared.observe().state,
            CopyState::Failed(CopyFailure::OutputLimit)
        );
    }

    #[test]
    fn initial_resolution_is_owned_and_expiry_prevents_a_late_spawn() {
        use std::sync::mpsc;
        let mut session = ClipboardSession::new(context(Backend::Mac));
        let (entered_send, entered) = mpsc::sync_channel(1);
        let (release, released) = mpsc::sync_channel(1);
        let attempt = session
            .start_with(
                move || {
                    entered_send.send(()).unwrap();
                    let _ = released.recv_timeout(Duration::from_secs(2));
                    // This command must never spawn after resolution expires.
                    Ok(Command::new("clipboard-fixture-must-not-spawn"))
                },
                false,
                "text",
                Bounds {
                    initial: Duration::from_millis(200),
                    cleanup: Duration::from_millis(30),
                    ..Bounds::default()
                },
                Instant::now(),
            )
            .unwrap();
        entered.recv_timeout(Duration::from_secs(1)).unwrap();
        assert_eq!(attempt.poll().state, CopyState::Starting);
        thread::sleep(Duration::from_millis(220));
        let observed = attempt.poll();
        assert_eq!(
            observed.state,
            CopyState::Failed(CopyFailure::InitialTimeout)
        );
        assert_eq!(observed.cleanup, CleanupState::Uncertain);
        release.send(()).unwrap();
        let until = Instant::now() + Duration::from_secs(1);
        while !attempt.shared.state.lock().unwrap().finished {
            assert!(Instant::now() < until);
            thread::sleep(POLL);
        }
        assert_eq!(attempt.poll().state, observed.state);
        assert_eq!(
            session.check_request("retry"),
            Err(CopyFailure::CleanupUncertain)
        );
    }

    #[cfg(unix)]
    mod fixtures {
        use super::*;
        use std::path::Path;

        const RESIDENT_TEST: &str =
            "badge_clipboard::tests::fixtures::output_limit_remains_active_during_resident_lease";
        const CHILD_MODE: &str = "HYDRAGEN_TEST_CLIPBOARD_RESIDENT_CHILD";
        const CHILD_GATE: &str = "HYDRAGEN_TEST_CLIPBOARD_RESIDENT_GATE";
        const FORK_REPRO: &str = "HYDRAGEN_TEST_CLIPBOARD_FORK_REPRO";

        /// Re-execute only this exact test as a literal fake helper. The ordinary
        /// output mode has one process, no shell, head, sleep or forked orphans.
        /// This is test-only; no production command override is introduced.
        fn resident_fixture(session: &mut ClipboardSession, gate: &Path) -> CopyAttempt {
            // Output-only: a deliberately held child must instead belong to the
            // cooperative actor, never a backend with automatic drop/lease kills.
            session
                .start(
                    resident_command(gate, "output"),
                    true,
                    "text",
                    Bounds::default(),
                )
                .unwrap()
        }

        fn resident_command(gate: &Path, mode: &str) -> Command {
            let mut command = Command::new(std::env::current_exe().unwrap());
            command
                .args(["--exact", RESIDENT_TEST, "--nocapture", "--quiet"])
                .env(CHILD_MODE, mode)
                .env(CHILD_GATE, gate);
            command
        }

        /// Runs only inside the isolated fake helper. On a handled helper panic,
        /// reap its deliberate child before the helper is allowed to exit.
        struct HeldFixtureChild {
            pid: libc::pid_t,
            reaped: bool,
        }

        impl HeldFixtureChild {
            fn reap(&mut self) -> bool {
                if self.reaped {
                    return true;
                }
                loop {
                    let mut status = 0;
                    // SAFETY: this fixture exclusively owns this fork child,
                    // whose only child-side instruction is _exit(0).
                    let result = unsafe { libc::waitpid(self.pid, &mut status, 0) };
                    if result == self.pid {
                        self.reaped = true;
                        return true;
                    }
                    let error = io::Error::last_os_error();
                    if error.kind() == io::ErrorKind::Interrupted {
                        continue;
                    }
                    if error.raw_os_error() == Some(libc::ECHILD) {
                        self.reaped = true;
                        return false;
                    }
                    // Unknown reaping state: do not exit and orphan the child.
                    // The test foreground has a separate finite deadline; its
                    // isolated owner retains this helper and its fixture paths.
                    loop {
                        thread::park();
                    }
                }
            }
        }

        impl Drop for HeldFixtureChild {
            fn drop(&mut self) {
                let _ = self.reap();
            }
        }

        fn resident_child(mode: &str, gate: &Path) {
            let until = Instant::now() + Duration::from_secs(4);
            let mut input = Vec::new();
            io::stdin()
                .take((INPUT + 1) as u64)
                .read_to_end(&mut input)
                .unwrap();
            assert!(input.len() <= INPUT);
            match mode {
                "output" | "aggregate-output" => {
                    while !gate.exists() {
                        assert!(
                            Instant::now() < until,
                            "fixture output gate was not released"
                        );
                        thread::sleep(POLL);
                    }
                    if mode == "aggregate-output" {
                        // Each stream stays below OUTPUT; only their combined
                        // capture crosses it. Termination may interrupt stderr,
                        // so the parent asserts overflow, not all 20,000 bytes.
                        io::stdout().write_all(&[b'x'; 10000]).unwrap();
                        io::stdout().flush().unwrap();
                        io::stderr().write_all(&[b'x'; 10000]).unwrap();
                        io::stderr().flush().unwrap();
                    } else {
                        io::stdout().write_all(&[b'x'; 17000]).unwrap();
                        io::stdout().flush().unwrap();
                    }
                }
                "held-zombie" => {
                    // Deliberate contained descendant, solely to validate
                    // read-only zombie/reaper diagnostics before normal cleanup.
                    // SAFETY: the fork child calls only async-signal-safe _exit;
                    // it executes no Rust allocation, locking or destructor.
                    let pid = unsafe { libc::fork() };
                    if pid == 0 {
                        unsafe { libc::_exit(0) };
                    }
                    assert!(pid > 0);
                    let mut child = HeldFixtureChild { pid, reaped: false };
                    while observe_unreaped(pid as u32).unwrap().is_none() {
                        assert!(Instant::now() < until, "fixture child did not exit");
                        thread::sleep(POLL);
                    }
                    std::fs::write(gate.with_extension("child"), pid.to_string()).unwrap();
                    std::fs::write(gate.with_extension("ready"), b"ready").unwrap();
                    while !gate.exists() && Instant::now() < until {
                        thread::sleep(POLL);
                    }
                    assert!(child.reap(), "fixture child was not reaped by its owner");
                    std::fs::write(gate.with_extension("reaped"), b"reaped").unwrap();
                    // This actor exits cooperatively only after its owner saw
                    // the waitpid acknowledgement. It has no backend auto-kill.
                    while !gate.with_extension("finish").exists() && Instant::now() < until {
                        thread::sleep(POLL);
                    }
                    return;
                }
                _ => panic!("unknown private clipboard fixture mode"),
            }
            // Stay resident until the backend's guarded signal. A short fixture
            // backstop is independent of (and does not extend) the parent's
            // single absolute four-second assertion deadline.
            while Instant::now() < until {
                thread::sleep(POLL);
            }
        }

        #[cfg(target_os = "macos")]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        enum ReaperEvent {
            ReapPublished,
            ReapAcknowledged,
            FinishPublished,
            ParentReaped,
        }

        #[cfg(target_os = "macos")]
        #[derive(Clone, Debug, Default)]
        struct ReaperState {
            group: Option<u32>,
            reap_requested: bool,
            finish_requested: bool,
            acknowledged: bool,
            finished: bool,
            success: bool,
            error: Option<io::ErrorKind>,
            events: Vec<ReaperEvent>,
        }

        /// Collector-only actor, deliberately NOT a ClipboardSession. No path in
        /// this owner sends a signal. Directory and process remain owned by its
        /// isolated lane if cooperative cleanup misses the foreground deadline.
        #[cfg(target_os = "macos")]
        struct CooperativeReaper {
            state: Arc<Mutex<ReaperState>>,
            gate: std::path::PathBuf,
            until: Instant,
        }

        #[cfg(target_os = "macos")]
        impl CooperativeReaper {
            fn start(until: Instant) -> Self {
                let directory = tempfile::tempdir().unwrap();
                let gate = directory.path().join("reap");
                let state = Arc::new(Mutex::new(ReaperState::default()));
                let mut command = resident_command(&gate, "held-zombie");
                command
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null());
                let owner_state = state.clone();
                let owner_gate = gate.clone();
                // Failure to create this lane starts no child. After a successful
                // spawn, the lane—not a foreground Drop—owns the complete actor.
                thread::Builder::new()
                    .name("clipboard-cooperative-reaper".into())
                    .spawn(move || Self::own(command, owner_state, directory, owner_gate))
                    .unwrap();
                Self { state, gate, until }
            }

            fn read(state: &Mutex<ReaperState>) -> ReaperState {
                state
                    .lock()
                    .unwrap_or_else(|error| error.into_inner())
                    .clone()
            }

            fn update(state: &Mutex<ReaperState>, change: impl FnOnce(&mut ReaperState)) {
                change(&mut state.lock().unwrap_or_else(|error| error.into_inner()));
            }

            fn wait(
                &self,
                until: Instant,
                ready: impl Fn(&ReaperState) -> bool,
            ) -> Result<ReaperState, ReaperState> {
                loop {
                    let state = Self::read(&self.state);
                    if ready(&state) && Instant::now() < until {
                        return Ok(state);
                    }
                    if state.finished || Instant::now() >= until {
                        return Err(state);
                    }
                    thread::sleep(POLL.min(until.saturating_duration_since(Instant::now())));
                }
            }

            fn request_reap(&self) {
                Self::update(&self.state, |state| state.reap_requested = true);
            }

            fn finish(&self) -> Result<ReaperState, ReaperState> {
                Self::update(&self.state, |state| {
                    state.reap_requested = true;
                    state.finish_requested = true;
                });
                self.wait(self.until, |state| state.acknowledged && state.finished)
            }

            fn snapshot(&self, point: SnapshotPoint, until: Instant) -> GroupSnapshot {
                let group = self
                    .wait(until, |state| state.group.is_some())
                    .unwrap()
                    .group
                    .unwrap();
                let pending = GroupSnapshot::pending(point, group);
                let (send, receive) = std::sync::mpsc::sync_channel(1);
                thread::Builder::new()
                    .name("cooperative-reaper-snapshot".into())
                    .spawn(move || {
                        let mut snapshot = collect_group_snapshot(pending);
                        snapshot.completed_at = Some(Instant::now());
                        let _ = send.send(snapshot);
                    })
                    .unwrap();
                receive
                    .recv_timeout(until.saturating_duration_since(Instant::now()))
                    .expect("snapshot exceeded its reserved fixture work deadline")
            }

            fn own(
                command: Command,
                state: Arc<Mutex<ReaperState>>,
                directory: tempfile::TempDir,
                gate: std::path::PathBuf,
            ) {
                let mut wrapped = CommandWrap::from(command);
                wrapped.wrap(process_wrap::std::ProcessGroup::leader());
                let mut child = match wrapped.spawn() {
                    Ok(child) => child,
                    Err(error) => {
                        Self::update(&state, |state| {
                            state.finished = true;
                            state.error = Some(error.kind());
                        });
                        return;
                    }
                };
                Self::update(&state, |state| state.group = Some(child.id()));
                let mut reap_published = false;
                let mut finish_published = false;
                loop {
                    let request = Self::read(&state);
                    if request.reap_requested && !reap_published {
                        if let Err(error) = std::fs::write(&gate, b"reap") {
                            Self::update(&state, |state| state.error = Some(error.kind()));
                        } else {
                            Self::update(&state, |state| {
                                state.events.push(ReaperEvent::ReapPublished)
                            });
                        }
                        reap_published = true;
                    }
                    if !request.acknowledged && gate.with_extension("reaped").exists() {
                        Self::update(&state, |state| {
                            state.acknowledged = true;
                            state.events.push(ReaperEvent::ReapAcknowledged);
                        });
                    }
                    let observed = Self::read(&state);
                    // The only parent-exit request is a cooperative marker,
                    // published strictly after actual waitpid acknowledgement.
                    if observed.finish_requested && observed.acknowledged && !finish_published {
                        if let Err(error) = std::fs::write(gate.with_extension("finish"), b"finish")
                        {
                            Self::update(&state, |state| state.error = Some(error.kind()));
                        } else {
                            Self::update(&state, |state| {
                                state.events.push(ReaperEvent::FinishPublished)
                            });
                        }
                        finish_published = true;
                    }
                    match child.inner_mut().try_wait() {
                        Ok(Some(status)) => {
                            if !Self::read(&state).acknowledged
                                && gate.with_extension("reaped").exists()
                            {
                                Self::update(&state, |state| {
                                    state.acknowledged = true;
                                    state.events.push(ReaperEvent::ReapAcknowledged);
                                });
                            }
                            Self::update(&state, |state| {
                                state.finished = true;
                                state.success = status.success();
                                state.events.push(ReaperEvent::ParentReaped);
                            });
                            loop {
                                if Self::read(&state).acknowledged
                                    || gate.with_extension("reaped").exists()
                                {
                                    Self::update(&state, |state| {
                                        if !state.acknowledged {
                                            state.acknowledged = true;
                                            state.events.push(ReaperEvent::ReapAcknowledged);
                                        }
                                    });
                                    // Paths disappear only after acknowledged
                                    // child reaping and natural parent completion.
                                    drop(directory);
                                    return;
                                }
                                // Retain both records and paths while the
                                // acknowledgement remains unavailable. No kill,
                                // forget, detached child or foreground join.
                                thread::sleep(Duration::from_millis(5));
                            }
                        }
                        Err(error) if error.kind() == io::ErrorKind::Interrupted => (),
                        Err(error) => {
                            Self::update(&state, |state| state.error = Some(error.kind()));
                        }
                        Ok(None) => (),
                    }
                    thread::sleep(POLL);
                }
            }
        }

        #[cfg(target_os = "macos")]
        impl Drop for CooperativeReaper {
            fn drop(&mut self) {
                // Shared absolute deadline, no joins, no signals. On timeout
                // the isolated lane still owns both process and directory.
                let _ = self.finish();
            }
        }

        fn snapshot_until(
            attempt: &CopyAttempt,
            point: SnapshotPoint,
            until: Instant,
        ) -> GroupSnapshot {
            attempt.shared.request_group_snapshot(point);
            wait_until(attempt, until, |_| {
                attempt
                    .shared
                    .evidence()
                    .group_snapshots
                    .iter()
                    .any(|snapshot| {
                        snapshot.point == point && snapshot.status != SnapshotStatus::Pending
                    })
            });
            attempt
                .shared
                .evidence()
                .group_snapshots
                .into_iter()
                .find(|snapshot| snapshot.point == point)
                .unwrap()
        }

        struct CleanupHold<'a>(&'a Shared);

        impl<'a> CleanupHold<'a> {
            fn new(shared: &'a Shared) -> Self {
                shared.hold_cleanup.store(true, Ordering::Release);
                Self(shared)
            }

            fn release(&self) {
                self.0.hold_cleanup.store(false, Ordering::Release);
            }
        }

        impl Drop for CleanupHold<'_> {
            fn drop(&mut self) {
                // A failed fixture assertion must not strand its owner at the
                // deliberately held acknowledgement gate.
                self.release();
            }
        }

        // Private command seam: only fixture commands reach this entry. Production
        // callers cannot replace executables or supply scripts/arguments.
        fn fixture(
            session: &mut ClipboardSession,
            script: &str,
            path: Option<&Path>,
            payload: &str,
            resident: bool,
            bounds: Bounds,
        ) -> CopyAttempt {
            let mut command = Command::new("/bin/sh");
            command.args(["-c", script, "clipboard-fixture"]);
            if let Some(path) = path {
                command.arg(path);
            }
            session.start(command, resident, payload, bounds).unwrap()
        }

        fn wait(
            attempt: &CopyAttempt,
            predicate: impl Fn(CopyObservation) -> bool,
        ) -> CopyObservation {
            wait_until(attempt, Instant::now() + Duration::from_secs(4), predicate)
        }

        fn wait_until(
            attempt: &CopyAttempt,
            until: Instant,
            predicate: impl Fn(CopyObservation) -> bool,
        ) -> CopyObservation {
            wait_until_reporting(attempt, until, predicate, || ())
        }

        fn wait_until_reporting<D: std::fmt::Debug>(
            attempt: &CopyAttempt,
            until: Instant,
            predicate: impl Fn(CopyObservation) -> bool,
            diagnostic: impl Fn() -> D,
        ) -> CopyObservation {
            loop {
                let observed = attempt.poll();
                let ready = predicate(observed);
                if !ready
                    && until.saturating_duration_since(Instant::now()) <= Duration::from_millis(50)
                {
                    attempt
                        .shared
                        .request_group_snapshot(SnapshotPoint::FixtureDeadline);
                }
                assert!(
                    Instant::now() < until,
                    "{observed:?}; lifecycle: {:?}; readiness: {:?}",
                    attempt.shared.evidence(),
                    diagnostic()
                );
                if ready {
                    return observed;
                }
                thread::sleep(POLL);
            }
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        enum ReadinessPhase {
            LeftReady,
            RightReady,
        }

        #[derive(Clone, Copy, Debug)]
        enum ReadyFileCheck {
            NotEvaluated,
            Checked {
                started_at: Instant,
                completed_at: Instant,
                result: Result<bool, (io::ErrorKind, Option<i32>)>,
            },
        }

        #[derive(Clone, Copy, Debug)]
        struct ReadinessEvaluation {
            phase: ReadinessPhase,
            observed_at: Instant,
            observation: CopyObservation,
            attempted: bool,
            file: ReadyFileCheck,
            ready: bool,
            completed_at: Instant,
        }

        #[derive(Debug)]
        enum EvaluationStatus {
            NotEvaluated,
            Evaluated(ReadinessEvaluation),
        }

        #[derive(Debug)]
        struct AttemptReadinessDiagnostic {
            phase: ReadinessPhase,
            ready_path: std::path::PathBuf,
            current_iteration: EvaluationStatus,
            last_evaluation: EvaluationStatus,
            observation_and_lifecycle: DiagnosticValue<(CopyObservation, LifecycleEvidence)>,
            writer_handle_dropped: DiagnosticValue<Option<WriterHandleDropped>>,
        }

        #[derive(Debug)]
        struct PairReadinessDiagnostic {
            fixture_script: &'static str,
            waiting_for: ReadinessPhase,
            common_deadline: Instant,
            reported_at: Instant,
            left: AttemptReadinessDiagnostic,
            right: AttemptReadinessDiagnostic,
        }

        fn attempt_readiness_diagnostic(
            attempt: &CopyAttempt,
            phase: ReadinessPhase,
            waiting_for: ReadinessPhase,
            path: &Path,
            evaluation: &std::cell::Cell<Option<ReadinessEvaluation>>,
        ) -> AttemptReadinessDiagnostic {
            let observation_and_lifecycle = match attempt.shared.state.try_lock() {
                Ok(state) => DiagnosticValue::Captured((
                    CopyObservation {
                        state: state.outcome,
                        cleanup: state.cleanup,
                    },
                    state.evidence.clone(),
                )),
                Err(std::sync::TryLockError::WouldBlock) => DiagnosticValue::Busy,
                Err(std::sync::TryLockError::Poisoned(_)) => DiagnosticValue::Poisoned,
            };
            let last_evaluation = evaluation
                .get()
                .map_or(EvaluationStatus::NotEvaluated, EvaluationStatus::Evaluated);
            let current_iteration = if phase == waiting_for {
                evaluation
                    .get()
                    .map_or(EvaluationStatus::NotEvaluated, EvaluationStatus::Evaluated)
            } else {
                EvaluationStatus::NotEvaluated
            };
            AttemptReadinessDiagnostic {
                phase,
                ready_path: path.to_path_buf(),
                current_iteration,
                last_evaluation,
                observation_and_lifecycle,
                writer_handle_dropped: diagnostic_value(
                    &attempt.shared.writer_handle_dropped,
                    Clone::clone,
                ),
            }
        }

        fn evaluate_readiness(
            phase: ReadinessPhase,
            observation: CopyObservation,
            path: &Path,
            slot: &std::cell::Cell<Option<ReadinessEvaluation>>,
        ) -> bool {
            let observed_at = Instant::now();
            let attempted = observation.state == CopyState::AttemptedUnverified;
            // Match exists(): follow symlinks, turn every metadata error into
            // false, and preserve && short-circuiting. Inspect exactly once.
            let file = if attempted {
                let started_at = Instant::now();
                let result = std::fs::metadata(path)
                    .map(|_| true)
                    .map_err(|error| (error.kind(), error.raw_os_error()));
                ReadyFileCheck::Checked {
                    started_at,
                    completed_at: Instant::now(),
                    result,
                }
            } else {
                ReadyFileCheck::NotEvaluated
            };
            let ready = attempted
                && matches!(
                    &file,
                    ReadyFileCheck::Checked {
                        result: Ok(true),
                        ..
                    }
                );
            slot.set(Some(ReadinessEvaluation {
                phase,
                observed_at,
                observation,
                attempted,
                file,
                ready,
                completed_at: Instant::now(),
            }));
            ready
        }

        /// The 100 ms acknowledgement is a production deadline, not a universal
        /// OS/scheduler guarantee. Independently require eventual owned cleanup:
        /// a typed Uncertain result alone must not let a leaked fixture pass.
        fn assert_owned_cleanup(
            session: &ClipboardSession,
            attempt: &CopyAttempt,
            until: Instant,
            expected: CopyState,
        ) -> CopyObservation {
            let terminal = wait_until(attempt, until, |observed| {
                matches!(
                    observed.cleanup,
                    CleanupState::Acknowledged | CleanupState::Uncertain
                )
            });
            assert_eq!(terminal.state, expected);
            let original_cutoff = attempt.shared.state.lock().unwrap().cleanup_until;
            wait_until(attempt, until, |_| {
                attempt.shared.state.lock().unwrap().finished
            });
            let final_observation = attempt.poll();
            let evidence = attempt.shared.evidence();
            assert_eq!(final_observation, terminal, "{evidence:?}");
            assert!(evidence.spawned, "{evidence:?}");
            assert!(evidence.kill_requested, "{evidence:?}");
            // Sending SIGKILL is only a request. Successful cleanup requires the
            // independent stored-group absence observation, including recovery
            // when a prior signal request failed.
            assert!(evidence.anchor_held_at_signal, "{evidence:?}");
            let signal = evidence
                .anchor_events
                .iter()
                .position(|event| *event == AnchorEvent::FinalSignal)
                .expect("final signal under an unreaped anchor");
            let reap = evidence
                .anchor_events
                .iter()
                .position(|event| *event == AnchorEvent::Reaped)
                .expect("reaping after the final signal");
            assert!(signal < reap, "{evidence:?}");
            assert!(evidence.group_absent, "{evidence:?}");
            assert!(evidence.leader_reaped, "{evidence:?}");
            assert!(
                evidence.writer_started && evidence.writer_joined,
                "{evidence:?}"
            );
            assert_eq!(evidence.readers_started, 2, "{evidence:?}");
            assert_eq!(evidence.readers_joined, 2, "{evidence:?}");
            assert_eq!(evidence.cleanup_until, original_cutoff, "{evidence:?}");
            let requested = evidence.cleanup_requested_at.expect("cleanup requested");
            let cutoff = original_cutoff.expect("one cleanup cutoff");
            let finished = evidence
                .finished_at
                .expect("actual owned cleanup completed");
            assert!(cutoff <= requested + CLEANUP, "{evidence:?}");
            match terminal.cleanup {
                CleanupState::Uncertain => {
                    let expired = evidence.uncertain_at.expect("recorded deadline expiry");
                    assert!(expired >= cutoff, "{evidence:?}");
                    assert!(finished >= expired, "{evidence:?}");
                    assert!(session.poisoned.load(Ordering::Acquire));
                    assert_eq!(
                        session.check_request("retry"),
                        Err(CopyFailure::CleanupUncertain)
                    );
                }
                CleanupState::Acknowledged => {
                    assert!(evidence.uncertain_at.is_none(), "{evidence:?}");
                    assert!(finished < cutoff, "{evidence:?}");
                    assert!(!session.poisoned.load(Ordering::Acquire));
                    assert_eq!(session.check_request("retry"), Ok(()));
                }
                _ => unreachable!("wait required a terminal cleanup observation"),
            }
            assert_eq!(attempt.stop(StopReason::Retry), terminal, "{evidence:?}");
            assert_eq!(
                attempt.shared.state.lock().unwrap().cleanup_until,
                original_cutoff,
                "{evidence:?}"
            );
            assert!(Instant::now() < until, "{evidence:?}");
            terminal
        }

        fn assert_output_cleanup(
            session: &ClipboardSession,
            attempt: &CopyAttempt,
            until: Instant,
        ) {
            assert_owned_cleanup(
                session,
                attempt,
                until,
                CopyState::Failed(CopyFailure::OutputLimit),
            );
            assert_eq!(attempt.shared.output.load(Ordering::Acquire), OUTPUT + 1);
            assert!(Instant::now() < until, "{:?}", attempt.shared.evidence());
        }

        #[test]
        fn fixture_receives_exact_utf8_whitespace_and_no_appended_newline() {
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("received");
            let payload = "  café 🐙\r\n'$()`;\ntrailing  ";
            let mut session = ClipboardSession::new(context(Backend::Mac));
            let attempt = fixture(
                &mut session,
                "cat > \"$1\"",
                Some(&path),
                payload,
                false,
                Bounds::default(),
            );
            let result = wait(&attempt, |value| {
                value.cleanup == CleanupState::Acknowledged
            });
            assert_eq!(result.state, CopyState::AttemptedUnverified);
            assert_eq!(std::fs::read(path).unwrap(), payload.as_bytes());
        }

        #[test]
        fn maximum_payload_is_delivered_without_truncation() {
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("received");
            let payload = "é".repeat(INPUT / 2);
            let mut session = ClipboardSession::new(context(Backend::Mac));
            let attempt = fixture(
                &mut session,
                "cat > \"$1\"",
                Some(&path),
                &payload,
                false,
                Bounds::default(),
            );
            assert_eq!(
                wait(&attempt, |v| v.cleanup == CleanupState::Acknowledged).state,
                CopyState::AttemptedUnverified
            );
            assert_eq!(std::fs::read(path).unwrap(), payload.as_bytes());
        }

        #[test]
        fn blocked_stdin_times_out_within_initial_budget_and_reaps_writer() {
            let mut session = ClipboardSession::new(context(Backend::Mac));
            let attempt = fixture(
                &mut session,
                "sleep 30",
                None,
                &"x".repeat(INPUT),
                false,
                Bounds {
                    initial: Duration::from_millis(400),
                    ..Bounds::default()
                },
            );
            let result = wait(&attempt, |v| v.cleanup == CleanupState::Acknowledged);
            assert_eq!(result.state, CopyState::Failed(CopyFailure::InitialTimeout));
            assert!(attempt.shared.started.elapsed() < Duration::from_secs(2));
        }

        #[test]
        fn cancellation_while_starting_closes_blocked_stdin_and_is_idempotent() {
            let mut session = ClipboardSession::new(context(Backend::Mac));
            let attempt = fixture(
                &mut session,
                "sleep 30",
                None,
                &"x".repeat(INPUT),
                false,
                Bounds::default(),
            );
            assert_eq!(attempt.poll().state, CopyState::Starting);
            let observed = attempt.stop(StopReason::Cancelled);
            assert_eq!(
                observed,
                CopyObservation {
                    state: CopyState::Stopped(StopReason::Cancelled),
                    cleanup: CleanupState::Acknowledged,
                }
            );
            let until = attempt.shared.state.lock().unwrap().cleanup_until;
            assert_eq!(attempt.stop(StopReason::Retry), observed);
            assert_eq!(session.close(), Some(observed));
            assert_eq!(attempt.shared.state.lock().unwrap().cleanup_until, until);
        }

        #[test]
        fn nonzero_one_shot_exit_never_reports_delivery_success() {
            let mut session = ClipboardSession::new(context(Backend::Mac));
            let attempt = fixture(
                &mut session,
                "cat >/dev/null; exit 7",
                None,
                "text",
                false,
                Bounds::default(),
            );
            assert_eq!(
                wait(&attempt, |v| v.cleanup == CleanupState::Acknowledged).state,
                CopyState::Failed(CopyFailure::HelperFailed)
            );
        }

        #[test]
        fn resident_early_exit_is_observable_even_when_exit_was_zero() {
            let mut session = ClipboardSession::new(context(Backend::X11));
            let attempt = fixture(
                &mut session,
                "cat >/dev/null",
                None,
                "text",
                true,
                Bounds::default(),
            );
            assert_eq!(
                wait(&attempt, |v| v.cleanup == CleanupState::Acknowledged).state,
                CopyState::HelperExited { success: true }
            );
        }

        #[test]
        fn successful_stdin_and_live_owner_are_only_attempted_unverified() {
            let mut session = ClipboardSession::new(context(Backend::X11));
            let attempt = fixture(
                &mut session,
                "cat >/dev/null; sleep 30",
                None,
                "text",
                true,
                Bounds::default(),
            );
            let result = wait(&attempt, |v| v.state == CopyState::AttemptedUnverified);
            assert_eq!(result.cleanup, CleanupState::NotRequested);
            assert_eq!(
                session.check_request("again"),
                Err(CopyFailure::ActiveAttempt)
            );
            assert_eq!(
                attempt.stop(StopReason::Cancelled),
                CopyObservation {
                    state: CopyState::Stopped(StopReason::Cancelled),
                    cleanup: CleanupState::Acknowledged,
                }
            );
        }

        #[test]
        fn lease_expires_without_polling_and_poll_does_not_renew_it() {
            let mut session = ClipboardSession::new(context(Backend::X11));
            let attempt = fixture(
                &mut session,
                "cat >/dev/null; sleep 30",
                None,
                "text",
                true,
                Bounds {
                    lease: Duration::from_millis(150),
                    ..Bounds::default()
                },
            );
            wait(&attempt, |v| v.state == CopyState::AttemptedUnverified);
            thread::sleep(Duration::from_millis(250));
            assert_eq!(
                wait(&attempt, |v| v.cleanup == CleanupState::Acknowledged).state,
                CopyState::LeaseExpired
            );
            assert_eq!(attempt.poll().state, CopyState::LeaseExpired);
        }

        #[test]
        fn aggregate_output_limit_covers_both_streams() {
            let until = Instant::now() + Duration::from_secs(4);
            let mut session = ClipboardSession::new(context(Backend::Mac));
            let attempt = fixture(
                &mut session,
                "cat >/dev/null; head -c 10000 /dev/zero; head -c 10000 /dev/zero >&2",
                None,
                "text",
                false,
                Bounds::default(),
            );
            assert_output_cleanup(&session, &attempt, until);
        }

        #[test]
        fn aggregate_output_limit_retains_priority_and_poison_after_late_owned_cleanup() {
            let until = Instant::now() + Duration::from_secs(4);
            let directory = tempfile::tempdir().unwrap();
            let gate = directory.path().join("release");
            let mut session = ClipboardSession::new(context(Backend::X11));
            // Default to one directly re-executed fake child: descendants are
            // incidental to this priority/poison oracle. Preserve the exact old
            // shell topology under the explicit reproduction opt-in, with the
            // same strict cleanup assertions below. Its survival remains unknown;
            // the direct-child fixture is not a general containment correction.
            let fork_repro = std::env::var_os(FORK_REPRO).is_some_and(|value| value == "1");
            let attempt = if fork_repro {
                fixture(
                    &mut session,
                    "cat >/dev/null; while [ ! -f \"$1\" ]; do sleep 0.01; done; head -c 10000 /dev/zero; head -c 10000 /dev/zero >&2; sleep 30",
                    Some(&gate),
                    "text",
                    true,
                    Bounds::default(),
                )
            } else {
                session
                    .start(
                        resident_command(&gate, "aggregate-output"),
                        true,
                        "text",
                        Bounds::default(),
                    )
                    .unwrap()
            };
            // Gate output separately from stdin delivery. Force the real output
            // capture/termination path to miss acknowledgement, not a fabricated
            // public result or a larger production cleanup allowance.
            let hold = CleanupHold::new(&attempt.shared);
            wait_until(&attempt, until, |value| {
                value.state == CopyState::AttemptedUnverified
            });
            std::fs::write(gate, b"go").unwrap();
            let expired = wait_until(&attempt, until, |value| {
                value.cleanup == CleanupState::Uncertain
            });
            assert_eq!(expired.state, CopyState::Failed(CopyFailure::OutputLimit));
            assert!(!attempt.shared.state.lock().unwrap().finished);
            let cutoff = attempt.shared.state.lock().unwrap().cleanup_until;
            assert_eq!(attempt.stop(StopReason::Cancelled), expired);
            assert_eq!(
                session.check_request("retry"),
                Err(CopyFailure::CleanupUncertain)
            );
            hold.release();
            // Late termination/reaping and both joined capture threads are
            // required independently of the sticky foreground uncertainty.
            assert_output_cleanup(&session, &attempt, until);
            assert_eq!(session.close(), Some(expired));
            assert_eq!(attempt.shared.state.lock().unwrap().cleanup_until, cutoff);
            assert!(Instant::now() < until, "{:?}", attempt.shared.evidence());
        }

        #[test]
        fn output_limit_remains_active_during_resident_lease() {
            if let Some(mode) = std::env::var_os(CHILD_MODE) {
                let gate = std::env::var_os(CHILD_GATE).expect("private fixture gate");
                resident_child(
                    mode.to_str().expect("literal fixture mode"),
                    Path::new(&gate),
                );
                return;
            }
            let until = Instant::now() + Duration::from_secs(4);
            let directory = tempfile::tempdir().unwrap();
            let gate = directory.path().join("release");
            let mut session = ClipboardSession::new(context(Backend::X11));
            // Preserve the exact former shell topology as an explicit diagnostic
            // mode, not the default output-lifetime fixture. It retains all
            // containment/deadline assertions and records live group evidence.
            let fork_repro = std::env::var_os(FORK_REPRO).is_some_and(|value| value == "1");
            let attempt = if fork_repro {
                fixture(
                    &mut session,
                    "cat >/dev/null; while [ ! -f \"$1\" ]; do sleep 0.01; done; head -c 17000 /dev/zero; sleep 30",
                    Some(&gate),
                    "text",
                    true,
                    Bounds::default(),
                )
            } else {
                resident_fixture(&mut session, &gate)
            };
            wait_until(&attempt, until, |v| {
                v.state == CopyState::AttemptedUnverified
            });
            let snapshot = snapshot_until(&attempt, SnapshotPoint::FixtureReady, until);
            #[cfg(target_os = "macos")]
            if !fork_repro {
                assert_eq!(snapshot.status, SnapshotStatus::Complete, "{snapshot:?}");
                assert_eq!(snapshot.members.len(), 1, "{snapshot:?}");
                assert_eq!(snapshot.members[0].pid, snapshot.group, "{snapshot:?}");
                assert!(!snapshot.members[0].zombie, "{snapshot:?}");
            }
            #[cfg(not(target_os = "macos"))]
            let _ = snapshot;
            assert!(attempt.shared.output.load(Ordering::Acquire) <= OUTPUT);
            assert_eq!(attempt.poll().cleanup, CleanupState::NotRequested);
            std::fs::write(gate, b"go").unwrap();
            assert_output_cleanup(&session, &attempt, until);
        }

        #[cfg(target_os = "macos")]
        #[test]
        fn group_diagnostics_preserve_an_unresolved_held_child_until_cooperative_reap() {
            let until = Instant::now() + Duration::from_secs(4);
            // Keep one second of the SAME deadline for cooperative cleanup,
            // including unwinding before any explicit acknowledgement.
            let work_until = until - Duration::from_secs(1);
            let actor = CooperativeReaper::start(until);
            let ready = actor
                .wait(work_until, |state| {
                    state.group.is_some() && actor.gate.with_extension("ready").exists()
                })
                .expect("cooperative fixture did not become ready");
            let child: u32 = std::fs::read_to_string(actor.gate.with_extension("child"))
                .unwrap()
                .parse()
                .unwrap();
            let held = actor.snapshot(SnapshotPoint::FixtureReady, work_until);
            actor.request_reap();
            actor
                .wait(work_until, |state| state.acknowledged)
                .expect("helper did not acknowledge its actual waitpid");
            let reaped = actor.snapshot(SnapshotPoint::CooperativeReap, work_until);
            let completed = actor
                .finish()
                .expect("cooperative cleanup did not complete before the shared deadline");

            // Semantic checks run only after actual child acknowledgement AND
            // natural parent completion. Earlier failures are protected by the
            // actor's owning Drop, not a best-effort file-writing guard.
            assert!(
                completed.acknowledged && completed.finished && completed.success,
                "{completed:?}"
            );
            assert!(completed.error.is_none(), "{completed:?}");
            assert_ne!(child, held.group);
            assert_eq!(Some(held.group), ready.group, "{held:?}");
            assert!(
                held.members.iter().any(|member| {
                    member.pid == held.group
                        && member.parent == std::process::id()
                        && member.group == held.group
                        && !member.zombie
                }),
                "{held:?}"
            );
            // The fixture's PID/ready markers follow WNOWAIT exit observation;
            // they identify the held child independently of this diagnostic.
            // libproc can enumerate that PID yet refuse its BSD detail record.
            // Preserve that exact uncertainty, never infer zombie or absence.
            match &held.status {
                SnapshotStatus::Complete => {
                    assert!(held.unresolved_pids.is_empty(), "{held:?}");
                    assert_eq!(held.members.len(), 2, "{held:?}");
                    assert!(
                        held.members.iter().any(|member| {
                            member.pid == child
                                && member.parent == held.group
                                && member.group == held.group
                                && member.zombie
                        }),
                        "{held:?}"
                    );
                }
                SnapshotStatus::Partial => {
                    assert_eq!(held.members.len(), 1, "{held:?}");
                    assert_eq!(held.unresolved_pids, [child], "{held:?}");
                    assert!(
                        !held.members.iter().any(|member| member.pid == child),
                        "{held:?}"
                    );
                }
                _ => panic!("unexpected diagnostic incompleteness: {held:?}"),
            }
            assert_eq!(reaped.status, SnapshotStatus::Complete, "{reaped:?}");
            assert!(reaped.unresolved_pids.is_empty(), "{reaped:?}");
            assert!(
                !reaped.members.iter().any(|member| member.pid == child),
                "{reaped:?}"
            );
            assert_eq!(reaped.members.len(), 1, "{reaped:?}");
            assert_eq!(reaped.members[0].pid, reaped.group, "{reaped:?}");
            assert_eq!(reaped.members[0].parent, std::process::id(), "{reaped:?}");
            assert_eq!(reaped.members[0].group, reaped.group, "{reaped:?}");
            assert!(!reaped.members[0].zombie, "{reaped:?}");
            assert_eq!(
                completed.events,
                [
                    ReaperEvent::ReapPublished,
                    ReaperEvent::ReapAcknowledged,
                    ReaperEvent::FinishPublished,
                    ReaperEvent::ParentReaped,
                ],
                "{completed:?}"
            );
            assert!(Instant::now() < until);
        }

        #[cfg(target_os = "macos")]
        #[test]
        fn cooperative_diagnostic_guard_waits_for_reap_ack_before_parent_exit_on_unwind() {
            let until = Instant::now() + Duration::from_secs(4);
            let work_until = until - Duration::from_secs(1);
            let actor = CooperativeReaper::start(until);
            actor
                .wait(work_until, |state| {
                    state.group.is_some() && actor.gate.with_extension("ready").exists()
                })
                .expect("fixture did not hold its exited child");
            let receipt = actor.state.clone();
            let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
                let _owner = actor;
                // Deliberately fail BEFORE requesting child reaping, as the
                // original Complete-vs-Partial assertion did.
                panic!("injected diagnostic assertion failure while child is held");
            }));
            assert!(failure.is_err());
            let completed = CooperativeReaper::read(&receipt);
            assert!(
                completed.acknowledged && completed.finished && completed.success,
                "{completed:?}"
            );
            assert!(completed.error.is_none(), "{completed:?}");
            assert_eq!(
                completed.events,
                [
                    ReaperEvent::ReapPublished,
                    ReaperEvent::ReapAcknowledged,
                    ReaperEvent::FinishPublished,
                    ReaperEvent::ParentReaped,
                ],
                "{completed:?}"
            );
            assert!(Instant::now() < until);
        }

        #[test]
        fn exited_leader_descendant_pipes_are_terminated_before_acknowledgement() {
            let until = Instant::now() + Duration::from_secs(4);
            let mut session = ClipboardSession::new(context(Backend::Mac));
            let attempt = fixture(
                &mut session,
                "cat >/dev/null; sleep 30 & exit 0",
                None,
                "text",
                false,
                Bounds::default(),
            );
            assert_owned_cleanup(&session, &attempt, until, CopyState::AttemptedUnverified);
            let evidence = attempt.shared.evidence();
            assert!(evidence.leader_exit_observed_before_signal, "{evidence:?}");
            assert!(evidence.anchor_held_at_signal, "{evidence:?}");
            assert_eq!(
                evidence.anchor_events,
                [
                    AnchorEvent::ExitObserved,
                    AnchorEvent::FinalSignal,
                    AnchorEvent::Reaped,
                ],
                "{evidence:?}"
            );
            assert!(evidence.kill_syscall_issued, "{evidence:?}");
            assert_eq!(
                evidence.group_present_before_signal,
                Some(true),
                "{evidence:?}"
            );
            assert!(evidence.group_absent, "{evidence:?}");
            assert!(Instant::now() < until, "{evidence:?}");
        }

        #[test]
        fn unix_anchor_orders_observation_final_signal_and_reap_without_pid_reuse() {
            use std::{cell::RefCell, os::unix::process::ExitStatusExt};
            for signal_fails in [false, true] {
                let mut anchor = UnixLeader::new(12345);
                let events = RefCell::new(Vec::new());
                // No OS calls in this ordering regression. The private syscall
                // seams prove refusal before release, not an actual PID race.
                assert!(
                    anchor
                        .reap_with(|| { panic!("must not reap while the identity anchor is held") })
                        .is_err()
                );
                let mut in_flight = UnixLeader::new(12345);
                in_flight.phase = AnchorPhase::Signalling;
                assert!(
                    in_flight
                        .reap_with(|| panic!("must not reap during the final signal call"))
                        .is_err()
                );
                assert_eq!(
                    anchor
                        .observe_with(|_| {
                            events.borrow_mut().push("exit observed, unreaped");
                            Ok(Some(true))
                        })
                        .unwrap(),
                    Some(true)
                );
                assert_eq!(anchor.phase, AnchorPhase::Held);
                let signal = anchor
                    .final_signal_with(
                        |_| {
                            events.borrow_mut().push("anchor revalidated, unreaped");
                            Ok(Some(true))
                        },
                        |_| {
                            events.borrow_mut().push("final destructive attempt");
                            if signal_fails {
                                Err(io::ErrorKind::InvalidInput.into())
                            } else {
                                Ok(())
                            }
                        },
                    )
                    .unwrap();
                assert_eq!(signal.is_err(), signal_fails);
                assert_eq!(anchor.phase, AnchorPhase::SignalFinished);
                anchor
                    .reap_with(|| {
                        events.borrow_mut().push("reap");
                        Ok(Some(std::process::ExitStatus::from_raw(0)))
                    })
                    .unwrap();
                assert_eq!(anchor.phase, AnchorPhase::Released);
                assert!(
                    anchor
                        .final_signal_with(
                            |_| panic!("no numeric-PID revalidation after release"),
                            |_| panic!("no destructive signal after release"),
                        )
                        .is_err()
                );
                assert!(
                    anchor
                        .reap_with(|| panic!("cached reap must not wait on a reused PID"))
                        .unwrap()
                        .is_some()
                );
                assert_eq!(
                    *events.borrow(),
                    [
                        "exit observed, unreaped",
                        "anchor revalidated, unreaped",
                        "final destructive attempt",
                        "reap",
                    ]
                );
            }
        }

        #[test]
        fn unprovable_unix_anchor_refuses_signalling_and_poisons_without_a_new_deadline() {
            use std::cell::Cell;
            for code in [libc::ECHILD, libc::EINVAL, libc::EINTR] {
                let mut anchor = UnixLeader::new(12345);
                let signals = Cell::new(0);
                let error = anchor
                    .final_signal_with(
                        |_| Err(io::Error::from_raw_os_error(code)),
                        |_| {
                            signals.set(signals.get() + 1);
                            Ok(())
                        },
                    )
                    .unwrap_err();
                assert_eq!(error.raw_os_error(), Some(code));
                assert_eq!(anchor.phase, AnchorPhase::Lost);
                assert_eq!(signals.get(), 0);
                assert!(
                    anchor
                        .reap_with(|| panic!("lost identity must not be reaped by numeric PID"))
                        .is_err()
                );
                assert!(
                    anchor
                        .final_signal_with(
                            |_| panic!("do not reconstruct a lost identity from PID existence"),
                            |_| panic!("do not signal a potentially reused group"),
                        )
                        .is_err()
                );

                let mut session = ClipboardSession::new(context(Backend::X11));
                let shared = Arc::new(Shared::new(
                    true,
                    Bounds::default(),
                    session.poisoned.clone(),
                ));
                session.active = Some(shared.clone());
                shared.finish(CopyState::Stopped(StopReason::Retry));
                let cutoff = shared.state.lock().unwrap().cleanup_until;
                shared.quarantine_anchor(&error);
                assert_eq!(
                    shared.observe(),
                    CopyObservation {
                        state: CopyState::Failed(CopyFailure::LeaderAnchorUnavailable),
                        cleanup: CleanupState::Uncertain,
                    }
                );
                assert!(session.poisoned.load(Ordering::Acquire));
                assert_eq!(
                    session.check_request("retry"),
                    Err(CopyFailure::CleanupUncertain)
                );
                assert_eq!(shared.evidence().anchor_error_raw, Some(code));
                shared.stop(StopReason::Cancelled);
                assert_eq!(shared.state.lock().unwrap().cleanup_until, cutoff);
                assert_eq!(session.close().unwrap().cleanup, CleanupState::Uncertain);

                // Resource failure remains the primary outcome if already known.
                let output = Shared::new(true, Bounds::default(), Arc::new(AtomicBool::new(false)));
                output.overflow.store(true, Ordering::Release);
                output.quarantine_anchor(&error);
                assert_eq!(
                    output.observe().state,
                    CopyState::Failed(CopyFailure::OutputLimit)
                );
                assert_eq!(output.observe().cleanup, CleanupState::Uncertain);
            }

            // Losing the anchor during the active loop is also permanent;
            // final_signal must not even invoke its supplied observer afterward.
            let mut anchor = UnixLeader::new(12345);
            assert!(
                anchor
                    .observe_with(|_| Err(io::Error::from_raw_os_error(libc::ECHILD)))
                    .is_err()
            );
            assert!(
                anchor
                    .final_signal_with(
                        |_| panic!("already-lost anchor must not be reconsidered"),
                        |_| panic!("already-lost anchor must not be signalled"),
                    )
                    .is_err()
            );
        }

        #[test]
        fn retry_after_acknowledged_cleanup_and_old_handle_cannot_stop_new_attempt() {
            let until = Instant::now() + Duration::from_secs(4);
            // Supply an already acknowledged, resource-free retirement (the
            // legitimate state after cancellation before a child was started).
            // This tests the retry precondition without pretending that kernel
            // cleanup must always beat a 100 ms scheduler window.
            let mut session = ClipboardSession::new(context(Backend::X11));
            let first = CopyAttempt {
                shared: Arc::new(Shared::new(
                    true,
                    Bounds::default(),
                    session.poisoned.clone(),
                )),
            };
            {
                let mut state = first.shared.state.lock().unwrap();
                state.outcome = CopyState::Stopped(StopReason::Retry);
                state.cleanup_until = Some(Instant::now());
                state.cleanup = CleanupState::Acknowledged;
                state.finished = true;
            }
            session.active = Some(first.shared.clone());
            let retired = first.shared.clone();
            let cutoff = retired.state.lock().unwrap().cleanup_until;
            assert_eq!(session.check_request("two"), Ok(()));
            let directory = tempfile::tempdir().unwrap();
            let ready = directory.path().join("ready");
            let second = fixture(
                &mut session,
                "cat >/dev/null; printf ready > \"$1\"; exec sleep 30",
                Some(&ready),
                "two",
                true,
                Bounds::default(),
            );
            drop(first);
            wait_until(&second, until, |observed| {
                observed.state == CopyState::AttemptedUnverified && ready.exists()
            });
            assert_eq!(retired.observe().cleanup, CleanupState::Acknowledged);
            assert_eq!(retired.state.lock().unwrap().cleanup_until, cutoff);
            assert_eq!(
                session.check_request("third"),
                Err(CopyFailure::ActiveAttempt)
            );
            second.stop(StopReason::HandoffExit);
            let completed = assert_owned_cleanup(
                &session,
                &second,
                until,
                CopyState::Stopped(StopReason::HandoffExit),
            );
            assert_eq!(session.close(), Some(completed));
            assert!(Instant::now() < until, "{:?}", second.shared.evidence());
        }

        #[test]
        fn actual_owned_group_cleanup_does_not_terminate_another_attempt() {
            let until = Instant::now() + Duration::from_secs(4);
            let directory = tempfile::tempdir().unwrap();
            let left_ready = directory.path().join("left-ready");
            let right_ready = directory.path().join("right-ready");
            let mut left_session = ClipboardSession::new(context(Backend::X11));
            let mut right_session = ClipboardSession::new(context(Backend::X11));
            // exec removes an unnecessary shell descendant. Both helpers have a
            // known direct leader; actual group IDs and absence are inspected.
            let left = fixture(
                &mut left_session,
                "cat >/dev/null; printf ready > \"$1\"; exec sleep 30",
                Some(&left_ready),
                "left",
                true,
                Bounds::default(),
            );
            let right = fixture(
                &mut right_session,
                "cat >/dev/null; printf ready > \"$1\"; exec sleep 30",
                Some(&right_ready),
                "right",
                true,
                Bounds::default(),
            );
            // One latest evaluation per side; no event queue or predicate
            // reevaluation for reporting. None means this side has not run yet.
            let left_evaluation = std::cell::Cell::new(None);
            let right_evaluation = std::cell::Cell::new(None);
            let report = |waiting_for| PairReadinessDiagnostic {
                fixture_script: "cat-devnull-ready-file-exec-sleep30-v1",
                waiting_for,
                common_deadline: until,
                reported_at: Instant::now(),
                left: attempt_readiness_diagnostic(
                    &left,
                    ReadinessPhase::LeftReady,
                    waiting_for,
                    &left_ready,
                    &left_evaluation,
                ),
                right: attempt_readiness_diagnostic(
                    &right,
                    ReadinessPhase::RightReady,
                    waiting_for,
                    &right_ready,
                    &right_evaluation,
                ),
            };
            wait_until_reporting(
                &left,
                until,
                |v| evaluate_readiness(ReadinessPhase::LeftReady, v, &left_ready, &left_evaluation),
                || report(ReadinessPhase::LeftReady),
            );
            wait_until_reporting(
                &right,
                until,
                |v| {
                    evaluate_readiness(
                        ReadinessPhase::RightReady,
                        v,
                        &right_ready,
                        &right_evaluation,
                    )
                },
                || report(ReadinessPhase::RightReady),
            );
            let left_group = OwnedGroup {
                id: left.shared.evidence().group_id.unwrap(),
            };
            let right_group = OwnedGroup {
                id: right.shared.evidence().group_id.unwrap(),
            };
            assert_ne!(left_group.id, right_group.id);
            // SAFETY: these IDs came from this fixture's own live child handles.
            assert_eq!(
                unsafe { libc::getpgid(left_group.id as libc::pid_t) },
                left_group.id as libc::pid_t
            );
            // SAFETY: same owned-live-child condition as above.
            assert_eq!(
                unsafe { libc::getpgid(right_group.id as libc::pid_t) },
                right_group.id as libc::pid_t
            );
            assert_eq!(left_group.absent().unwrap(), false);
            assert_eq!(right_group.absent().unwrap(), false);
            left.stop(StopReason::Retry);
            assert_owned_cleanup(
                &left_session,
                &left,
                until,
                CopyState::Stopped(StopReason::Retry),
            );
            assert_eq!(right.poll().state, CopyState::AttemptedUnverified);
            assert!(!right.shared.state.lock().unwrap().finished);
            assert_eq!(right_group.absent().unwrap(), false);
            right.stop(StopReason::HandoffExit);
            assert_owned_cleanup(
                &right_session,
                &right,
                until,
                CopyState::Stopped(StopReason::HandoffExit),
            );
        }

        #[test]
        fn failed_signal_can_recover_after_cooperative_group_exit_without_clearing_poison() {
            let until = Instant::now() + Duration::from_secs(4);
            let directory = tempfile::tempdir().unwrap();
            let exit_gate = directory.path().join("exit");
            let mut session = ClipboardSession::new(context(Backend::X11));
            let attempt = fixture(
                &mut session,
                "cat >/dev/null; while [ ! -f \"$1\" ]; do sleep 0.01; done",
                Some(&exit_gate),
                "text",
                true,
                Bounds::default(),
            );
            wait_until(&attempt, until, |v| {
                v.state == CopyState::AttemptedUnverified
            });
            attempt
                .shared
                .fail_termination
                .store(true, Ordering::Release);
            let observed = attempt.stop(StopReason::Retry);
            assert_eq!(observed.cleanup, CleanupState::Uncertain);
            let evidence = attempt.shared.evidence();
            assert!(!evidence.signal_request_accepted, "{evidence:?}");
            assert!(!evidence.kill_syscall_issued, "{evidence:?}");
            assert_eq!(evidence.kill_error_kind, Some(io::ErrorKind::InvalidInput));
            assert_eq!(evidence.kill_error_raw, None);
            assert!(!evidence.group_absent, "{evidence:?}");
            assert!(evidence.finished_at.is_none(), "{evidence:?}");
            // The group cooperates and exits after the failed request. Actual
            // absence, reaping and joined I/O must now release the retained owner;
            // the old permanent quarantine would fail this bounded assertion.
            std::fs::write(exit_gate, b"exit").unwrap();
            assert_owned_cleanup(
                &session,
                &attempt,
                until,
                CopyState::Stopped(StopReason::Retry),
            );
            assert_eq!(attempt.poll().cleanup, CleanupState::Uncertain);
            assert_eq!(
                session.check_request("new"),
                Err(CopyFailure::CleanupUncertain)
            );
            assert!(Instant::now() < until, "{:?}", attempt.shared.evidence());
        }

        #[test]
        fn stopped_capture_closes_its_reader_without_waiting_for_an_inherited_writer() {
            let until = Instant::now() + Duration::from_secs(4);
            let (reader, mut inherited_writer) = std::os::unix::net::UnixStream::pair().unwrap();
            let shared = Arc::new(Shared::new(
                true,
                Bounds::default(),
                Arc::new(AtomicBool::new(false)),
            ));
            let capture = capture_pipe(reader, shared.clone()).unwrap();
            shared.finish(CopyState::Stopped(StopReason::Cancelled));
            while !capture.is_finished() {
                assert!(Instant::now() < until, "{:?}", shared.evidence());
                thread::sleep(POLL);
            }
            capture.join().unwrap().unwrap();
            // The writer deliberately remains open. The capture must have
            // closed its own descriptor on cancellation, not waited for EOF.
            assert!(inherited_writer.write_all(b"x").is_err());
        }

        #[test]
        fn held_cleanup_retains_owner_and_poison_survives_late_acknowledgement() {
            let deadline = Instant::now() + Duration::from_secs(4);
            let mut session = ClipboardSession::new(context(Backend::X11));
            let attempt = fixture(
                &mut session,
                "cat >/dev/null; sleep 30",
                None,
                "text",
                true,
                Bounds {
                    cleanup: Duration::from_millis(20),
                    ..Bounds::default()
                },
            );
            let hold = CleanupHold::new(&attempt.shared);
            wait_until(&attempt, deadline, |v| {
                v.state == CopyState::AttemptedUnverified
            });
            let stopped = attempt.stop(StopReason::Retry);
            assert_eq!(stopped.cleanup, CleanupState::Uncertain);
            let until = attempt.shared.state.lock().unwrap().cleanup_until;
            assert!(!attempt.shared.state.lock().unwrap().finished);
            assert_eq!(
                session.check_request("again"),
                Err(CopyFailure::CleanupUncertain)
            );
            hold.release();
            while !attempt.shared.state.lock().unwrap().finished {
                assert!(Instant::now() < deadline);
                thread::sleep(POLL);
            }
            assert_eq!(attempt.poll().cleanup, CleanupState::Uncertain);
            assert_eq!(
                attempt.stop(StopReason::Cancelled).cleanup,
                CleanupState::Uncertain
            );
            assert_eq!(attempt.shared.state.lock().unwrap().cleanup_until, until);
            assert_eq!(session.close().unwrap().cleanup, CleanupState::Uncertain);
            assert!(Instant::now() < deadline, "{:?}", attempt.shared.evidence());
        }

        #[test]
        fn missing_fixture_executable_is_typed_without_fallback() {
            let directory = tempfile::tempdir().unwrap();
            let mut session = ClipboardSession::new(context(Backend::Mac));
            let attempt = session
                .start(
                    Command::new(directory.path().join("not-installed")),
                    false,
                    "text",
                    Bounds::default(),
                )
                .unwrap();
            assert_eq!(
                wait(&attempt, |v| v.cleanup == CleanupState::Acknowledged).state,
                CopyState::Failed(CopyFailure::HelperUnavailable)
            );
        }
    }
}
