//! Private invocation-lifetime OS-interrupt ownership. Never reads a terminal.
//! No production caller registers this adapter yet. All attempted registrations
//! retain callback state until process exit; unregister is NOT restoration.
use crate::badge_enforcement::{
    Control, EnforcementRuntimeEnrollment, EnforcementRuntimeStopObservation,
    EnforcementRuntimeStopState,
};
use crate::badge_provider::{Cancellation, LookupStopObservation, LookupStopState};
use std::{
    io,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

#[derive(Clone, Copy, Debug)]
pub(crate) enum InterruptBaseline {
    UnixApplicationOwnedDefault,
    WindowsApplicationOwnedStartup,
    Unverified,
}

#[derive(Debug)]
pub(crate) enum InterruptSetupFailure {
    UnsupportedBaseline,
    Ignored,
    Custom,
    Blocked,
    Registration(io::Error),
    AlreadyAttempted,
    Busy,
    Poisoned,
    Cancelled,
}

struct Signals {
    inactive_default: Arc<AtomicBool>,
    requested: Arc<AtomicBool>,
}
impl Signals {
    fn new() -> Self {
        Self {
            inactive_default: Arc::new(AtomicBool::new(true)),
            requested: Arc::new(AtomicBool::new(false)),
        }
    }

    // Windows callback semantics, also tested without a console. This is
    // delegation on inactive/subsequent events, NOT guaranteed termination.
    fn console_event(&self, event: u32) -> bool {
        matches!(event, 0 | 1)
            && !self.inactive_default.load(Ordering::SeqCst)
            && !self.requested.swap(true, Ordering::SeqCst)
    }
}

// Set BEFORE the first registration attempt. Even an API that installs an action
// then reports an error cannot leave a dangling state reference.
static SIGNALS: OnceLock<Arc<Signals>> = OnceLock::new();

#[derive(Default)]
struct InvocationState {
    active: bool,
    poisoned: bool,
}

pub(crate) struct InvocationInterruptOwner {
    signals: Arc<Signals>,
    state: Mutex<InvocationState>,
}

#[derive(Clone)]
pub(crate) struct SignalRequest {
    requested: Arc<AtomicBool>,
}
impl SignalRequest {
    pub(crate) fn is_requested(&self) -> bool {
        self.requested.load(Ordering::SeqCst)
    }
}

impl InvocationInterruptOwner {
    #[cfg(test)]
    pub(crate) fn fixture() -> Self {
        Self {
            signals: Arc::new(Signals::new()),
            state: Mutex::new(InvocationState::default()),
        }
    }

    #[cfg(test)]
    pub(crate) fn fixture_request_signal(&self) {
        self.signals.requested.store(true, Ordering::SeqCst);
    }

    /// The caller additionally owns startup: no unknown threads, mask changes or
    /// concurrent signal-handler registration. OS inspection cannot prove that.
    pub(crate) fn register(baseline: InterruptBaseline) -> Result<Self, InterruptSetupFailure> {
        if SIGNALS.get().is_some() {
            return Err(InterruptSetupFailure::AlreadyAttempted);
        }
        platform_baseline(baseline)?;
        let signals = Arc::new(Signals::new());
        SIGNALS
            .set(signals.clone())
            .map_err(|_| InterruptSetupFailure::AlreadyAttempted)?;
        register_platform(&signals)?;
        Ok(Self {
            signals,
            state: Mutex::new(InvocationState::default()),
        })
    }

    pub(crate) fn signal_requested(&self) -> bool {
        self.signals.requested.load(Ordering::SeqCst)
    }

    pub(crate) fn begin_read_only_helpers(
        &self,
    ) -> Result<ReadOnlyHelperPhase<'_>, InterruptSetupFailure> {
        let mut state = self.state.lock().unwrap();
        if state.poisoned {
            return Err(InterruptSetupFailure::Poisoned);
        }
        if state.active {
            return Err(InterruptSetupFailure::Busy);
        }
        if self.signal_requested() {
            return Err(InterruptSetupFailure::Cancelled);
        }
        state.active = true;
        self.signals.inactive_default.store(false, Ordering::SeqCst);
        Ok(ReadOnlyHelperPhase {
            owner: self,
            work: Arc::new(Mutex::new(PhaseWork::default())),
            identity: Arc::new(()),
            purpose: ReadOnlyPurpose::General,
            finished: false,
        })
    }

    pub(crate) fn begin_enforcement(&self) -> Result<EnforcementPhase<'_>, InterruptSetupFailure> {
        let mut state = self.state.lock().unwrap();
        if state.poisoned {
            return Err(InterruptSetupFailure::Poisoned);
        }
        if state.active {
            return Err(InterruptSetupFailure::Busy);
        }
        if self.signal_requested() {
            return Err(InterruptSetupFailure::Cancelled);
        }
        state.active = true;
        self.signals.inactive_default.store(false, Ordering::SeqCst);
        Ok(EnforcementPhase {
            owner: self,
            identity: Arc::new(()),
            origin: ReadOnlyHelperPhase {
                owner: self,
                work: Arc::new(Mutex::new(PhaseWork::default())),
                identity: Arc::new(()),
                purpose: ReadOnlyPurpose::EnforcementOriginOnly,
                finished: false,
            },
            origin_sealed: None,
            runtime: None,
            stopped: None,
            invalid: false,
            finished: false,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReadOnlyPurpose {
    General,
    EnforcementOriginOnly,
}

#[derive(Default)]
struct PhaseWork {
    closed: bool,
    uncertain: bool,
    origins: Vec<OriginState>,
    lookups: Vec<Cancellation>,
}

struct OriginState {
    acknowledged_at: Option<std::time::Instant>,
    cutoff: std::time::Instant,
    missed: bool,
}

impl OriginState {
    fn record_acknowledgement(&mut self, at: std::time::Instant) {
        self.acknowledged_at.get_or_insert(at);
        self.check_cutoff();
    }

    fn check_cutoff(&mut self) {
        if self.acknowledged_at.is_some_and(|at| at > self.cutoff) {
            self.missed = true;
        }
    }

    fn acknowledged_in_time(&self) -> bool {
        !self.missed && self.acknowledged_at.is_some_and(|at| at <= self.cutoff)
    }
}

pub(crate) struct ReadOnlyHelperPhase<'a> {
    owner: &'a InvocationInterruptOwner,
    work: Arc<Mutex<PhaseWork>>,
    identity: Arc<()>,
    purpose: ReadOnlyPurpose,
    finished: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InterruptDisposition {
    Ready,
    Cancelled,
    Uncertain,
    ForeignEvidence,
}

/// Cannot be constructed from a bool, metadata outcome, worker completion or
/// another phase. Fields/issuance are private to this ownership boundary.
pub(crate) struct HelperStopObservation {
    phase: Arc<Mutex<PhaseWork>>,
    disposition: InterruptDisposition,
}

/// Registered before each local owner can start. Only the local runner holds the
/// returned ticket; dropping it without acknowledgement leaves the lane pending.
pub(crate) struct OriginOwner {
    phase: Arc<Mutex<PhaseWork>>,
    index: usize,
}

impl OriginOwner {
    pub(crate) fn acknowledge_runner_return(&self) {
        let mut phase = self.phase.lock().unwrap();
        phase.origins[self.index].record_acknowledgement(std::time::Instant::now());
    }

    /// Cancellation can tighten the pre-spawn maximum, never extend it. Check
    /// an ACK already recorded before this foreground observation as well.
    pub(crate) fn stop_cutoff(&self, until: std::time::Instant) {
        let mut phase = self.phase.lock().unwrap();
        let state = &mut phase.origins[self.index];
        state.cutoff = state.cutoff.min(until);
        state.check_cutoff();
    }
    pub(crate) fn acknowledged_in_time(&self) -> bool {
        self.phase.lock().unwrap().origins[self.index].acknowledged_in_time()
    }
    #[cfg(test)]
    fn acknowledge_fixture_at(&self, at: std::time::Instant) {
        self.phase.lock().unwrap().origins[self.index].record_acknowledgement(at);
    }
    pub(crate) fn cleanup_uncertain(&self) {
        self.phase.lock().unwrap().origins[self.index].missed = true;
    }
}

impl ReadOnlyHelperPhase<'_> {
    pub(crate) fn cancellation_requested(&self) -> bool {
        self.owner.signal_requested()
    }
    pub(crate) fn signal_token(&self) -> SignalRequest {
        SignalRequest {
            requested: self.owner.signals.requested.clone(),
        }
    }

    pub(crate) fn register_lookup(
        &self,
        control: &Cancellation,
    ) -> Result<(), InterruptSetupFailure> {
        if self.purpose == ReadOnlyPurpose::EnforcementOriginOnly {
            // This lane is never eligible for metadata, even before any origin
            // query. Enforce the restriction, rather than trust the supplier.
            return Err(InterruptSetupFailure::Poisoned);
        }
        let mut work = self.work.lock().unwrap();
        if work.closed || work.uncertain {
            return Err(InterruptSetupFailure::Poisoned);
        }
        if self.cancellation_requested() {
            return Err(InterruptSetupFailure::Cancelled);
        }
        if !work.lookups.is_empty() {
            return Err(InterruptSetupFailure::Busy);
        }
        if !control.claim_phase(&self.identity) {
            return Err(InterruptSetupFailure::Poisoned);
        }
        work.lookups.push(control.clone());
        Ok(())
    }

    pub(crate) fn register_origin(
        &self,
        max_cutoff: std::time::Instant,
    ) -> Result<OriginOwner, InterruptSetupFailure> {
        let mut work = self.work.lock().unwrap();
        if work.closed || work.uncertain {
            return Err(InterruptSetupFailure::Poisoned);
        }
        if self.cancellation_requested() {
            return Err(InterruptSetupFailure::Cancelled);
        }
        if work.origins.len() == 3 {
            return Err(InterruptSetupFailure::Busy);
        }
        let index = work.origins.len();
        work.origins.push(OriginState {
            acknowledged_at: None,
            cutoff: max_cutoff,
            missed: false,
        });
        Ok(OriginOwner {
            phase: self.work.clone(),
            index,
        })
    }

    pub(crate) fn retain_lookup_stop(
        &self,
        observation: &LookupStopObservation,
    ) -> Result<(), InterruptDisposition> {
        let mut work = self.work.lock().unwrap();
        if !work
            .lookups
            .iter()
            .any(|control| observation.belongs_to(control))
        {
            work.uncertain = true;
            return Err(InterruptDisposition::ForeignEvidence);
        }
        if observation.state() != LookupStopState::Acknowledged {
            work.uncertain = true;
        }
        Ok(())
    }

    /// Close phase dispatch, then inspect ALL registered work. Lookup cutoffs
    /// are owned by preparation: this call cannot grant a new cleanup allowance.
    pub(crate) fn stop_observation(&self) -> HelperStopObservation {
        let mut work = self.work.lock().unwrap();
        work.closed = true;
        if work
            .origins
            .iter()
            .any(|state| !state.acknowledged_in_time())
            || work.lookups.iter().any(|control| {
                control
                    .existing_stop_observation()
                    .is_none_or(|observation| observation.state() != LookupStopState::Acknowledged)
            })
        {
            work.uncertain = true;
        }
        let disposition = if work.uncertain {
            InterruptDisposition::Uncertain
        } else if self.cancellation_requested() {
            InterruptDisposition::Cancelled
        } else {
            InterruptDisposition::Ready
        };
        HelperStopObservation {
            phase: self.work.clone(),
            disposition,
        }
    }

    pub(crate) fn finish_after_stop(
        mut self,
        stopped: HelperStopObservation,
    ) -> InterruptDisposition {
        if self.purpose == ReadOnlyPurpose::EnforcementOriginOnly {
            // Only the enclosing enforcement phase may seal this sub-lane;
            // ordinary completion must not deactivate the outer reservation.
            return InterruptDisposition::ForeignEvidence;
        }
        if !Arc::ptr_eq(&self.work, &stopped.phase) {
            // Drop poisons this phase; foreign evidence cannot close it.
            return InterruptDisposition::ForeignEvidence;
        }
        let fresh = self.stop_observation();
        let disposition = if fresh.disposition == InterruptDisposition::Uncertain
            || stopped.disposition == InterruptDisposition::Uncertain
        {
            InterruptDisposition::Uncertain
        } else if self.cancellation_requested() {
            InterruptDisposition::Cancelled
        } else {
            fresh.disposition
        };
        let mut state = self.owner.state.lock().unwrap();
        if disposition == InterruptDisposition::Uncertain {
            state.poisoned = true;
            // Leave cooperative ownership active for unresolved work.
        } else {
            self.owner
                .signals
                .inactive_default
                .store(true, Ordering::SeqCst);
            state.active = false;
        }
        self.finished = true;
        disposition
    }
}

impl Drop for ReadOnlyHelperPhase<'_> {
    fn drop(&mut self) {
        if !self.finished {
            // No fabricated inactive/success transition on unwinding/abandonment.
            self.owner.state.lock().unwrap().poisoned = true;
        }
    }
}

/// Exclusive invocation reservation for the initial origin read and the later
/// enforcement runtime. This owns no mutation intent and registers no OS action.
pub(crate) struct EnforcementPhase<'inv> {
    owner: &'inv InvocationInterruptOwner,
    identity: Arc<()>,
    origin: ReadOnlyHelperPhase<'inv>,
    origin_sealed: Option<InterruptDisposition>,
    runtime: Option<EnforcementRuntimeEnrollment>,
    stopped: Option<InterruptDisposition>,
    invalid: bool,
    finished: bool,
}

/// Issued only after checking this phase's real origin/runtime evidence. An
/// outcome, bool, or another phase's observation cannot construct this receipt.
pub(crate) struct EnforcementStopObservation {
    phase: Arc<()>,
    disposition: InterruptDisposition,
}

impl std::fmt::Debug for EnforcementStopObservation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EnforcementStopObservation")
            .field("disposition", &self.disposition)
            .finish_non_exhaustive()
    }
}

impl EnforcementPhase<'_> {
    pub(crate) fn cancellation_requested(&self) -> bool {
        self.owner.signal_requested()
    }

    pub(crate) fn enroll_runtime(
        &mut self,
        control: &Control,
    ) -> Result<EnforcementRuntimeEnrollment, InterruptSetupFailure> {
        if self.invalid || self.stopped.is_some() || self.origin_sealed.is_some() {
            return Err(InterruptSetupFailure::Poisoned);
        }
        if self.runtime.is_some() {
            return Err(InterruptSetupFailure::Busy);
        }
        let work = control.enroll_for_phase(self.identity.clone(), self.origin.signal_token())?;
        self.runtime = Some(work.clone());
        Ok(work)
    }

    pub(crate) fn origin_reader(&self) -> Result<&ReadOnlyHelperPhase<'_>, InterruptSetupFailure> {
        if self.invalid
            || self.stopped.is_some()
            || self.origin_sealed.is_some()
            || self.runtime.is_none()
        {
            return Err(InterruptSetupFailure::Poisoned);
        }
        if self.cancellation_requested() {
            return Err(InterruptSetupFailure::Cancelled);
        }
        Ok(&self.origin)
    }

    pub(crate) fn seal_origin(&mut self, stopped: HelperStopObservation) -> InterruptDisposition {
        if self.stopped.is_some()
            || self.origin_sealed.is_some()
            || !Arc::ptr_eq(&self.origin.work, &stopped.phase)
        {
            self.invalid = true;
            return InterruptDisposition::ForeignEvidence;
        }
        let fresh = self.origin.stop_observation();
        let disposition = if fresh.disposition == InterruptDisposition::Uncertain
            || stopped.disposition == InterruptDisposition::Uncertain
        {
            InterruptDisposition::Uncertain
        } else if self.cancellation_requested() {
            InterruptDisposition::Cancelled
        } else {
            fresh.disposition
        };
        self.origin_sealed = Some(disposition);
        self.origin.finished = true;
        // No owner state or inactive-default flag changes here. The runtime
        // remains under this same exclusive cooperative reservation.
        disposition
    }

    pub(crate) fn stop_observation(
        &mut self,
        runtime: Option<&EnforcementRuntimeStopObservation>,
    ) -> EnforcementStopObservation {
        if self.stopped.is_none() {
            // Before origin was requested (including omitted intent or failed
            // readiness), the actual empty lane can prove that no query started.
            // A partially used lane instead retains all its registered work.
            if self.origin_sealed.is_none() {
                let stop = self.origin.stop_observation();
                self.seal_origin(stop);
            }
            let runtime_state = match (&self.runtime, runtime) {
                (None, None) => EnforcementRuntimeStopState::Acknowledged,
                (Some(work), Some(stop))
                    if stop.belongs_to_phase(&self.identity) && work.accepts(stop) =>
                {
                    stop.state()
                }
                _ => {
                    self.invalid = true;
                    if let Some(work) = &self.runtime {
                        work.abandon();
                    }
                    EnforcementRuntimeStopState::Uncertain
                }
            };
            self.stopped = Some(if self.invalid {
                InterruptDisposition::ForeignEvidence
            } else if self.origin_sealed == Some(InterruptDisposition::Uncertain)
                || runtime_state == EnforcementRuntimeStopState::Uncertain
            {
                InterruptDisposition::Uncertain
            } else if self.cancellation_requested()
                || self.origin_sealed == Some(InterruptDisposition::Cancelled)
            {
                InterruptDisposition::Cancelled
            } else {
                InterruptDisposition::Ready
            });
        }
        EnforcementStopObservation {
            phase: self.identity.clone(),
            disposition: self.stopped.unwrap(),
        }
    }

    pub(crate) fn finish_after_stop(
        mut self,
        stopped: EnforcementStopObservation,
    ) -> InterruptDisposition {
        if !Arc::ptr_eq(&self.identity, &stopped.phase) {
            // Drop poisons and retains cooperative handling. Foreign proof
            // cannot release this phase's reservation.
            return InterruptDisposition::ForeignEvidence;
        }
        let fresh_origin = self.origin.stop_observation();
        let runtime_uncertain = self.runtime.as_ref().is_some_and(|work| {
            work.stop_observation().state() != EnforcementRuntimeStopState::Acknowledged
        });
        let disposition =
            if self.invalid || stopped.disposition == InterruptDisposition::ForeignEvidence {
                InterruptDisposition::ForeignEvidence
            } else if self.stopped.is_none()
                || fresh_origin.disposition == InterruptDisposition::Uncertain
                || runtime_uncertain
                || stopped.disposition == InterruptDisposition::Uncertain
                || self.stopped == Some(InterruptDisposition::Uncertain)
            {
                InterruptDisposition::Uncertain
            } else if self.cancellation_requested()
                || stopped.disposition == InterruptDisposition::Cancelled
            {
                InterruptDisposition::Cancelled
            } else {
                InterruptDisposition::Ready
            };
        let mut owner = self.owner.state.lock().unwrap();
        if matches!(
            disposition,
            InterruptDisposition::Ready | InterruptDisposition::Cancelled
        ) {
            self.owner
                .signals
                .inactive_default
                .store(true, Ordering::SeqCst);
            owner.active = false;
        } else {
            owner.poisoned = true;
            if let Some(work) = &self.runtime {
                work.abandon();
            }
        }
        self.finished = true;
        self.origin.finished = true;
        disposition
    }
}

impl Drop for EnforcementPhase<'_> {
    fn drop(&mut self) {
        if !self.finished {
            if let Some(work) = &self.runtime {
                work.abandon();
            }
            // Closing is not acknowledgement. The installed finite owner
            // cutoffs remain responsible for any still-running work.
            let _ = self.origin.stop_observation();
            self.owner.state.lock().unwrap().poisoned = true;
        }
    }
}

#[cfg(unix)]
fn platform_baseline(baseline: InterruptBaseline) -> Result<(), InterruptSetupFailure> {
    if !matches!(baseline, InterruptBaseline::UnixApplicationOwnedDefault) {
        return Err(InterruptSetupFailure::UnsupportedBaseline);
    }
    // SAFETY: read-only disposition and calling-thread mask queries with valid
    // storage. No custom Unix handler or mask/disposition mutation is installed.
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        if libc::sigaction(libc::SIGINT, std::ptr::null(), &mut action) != 0 {
            return Err(InterruptSetupFailure::Registration(
                io::Error::last_os_error(),
            ));
        }
        if action.sa_sigaction == libc::SIG_IGN {
            return Err(InterruptSetupFailure::Ignored);
        }
        if action.sa_sigaction != libc::SIG_DFL {
            return Err(InterruptSetupFailure::Custom);
        }
        let mut mask: libc::sigset_t = std::mem::zeroed();
        let error = libc::pthread_sigmask(libc::SIG_SETMASK, std::ptr::null(), &mut mask);
        if error != 0 {
            return Err(InterruptSetupFailure::Registration(
                io::Error::from_raw_os_error(error),
            ));
        }
        if libc::sigismember(&mask, libc::SIGINT) != 0 {
            return Err(InterruptSetupFailure::Blocked);
        }
    }
    Ok(())
}

#[cfg(windows)]
fn platform_baseline(baseline: InterruptBaseline) -> Result<(), InterruptSetupFailure> {
    if matches!(baseline, InterruptBaseline::WindowsApplicationOwnedStartup) {
        Ok(())
    } else {
        Err(InterruptSetupFailure::UnsupportedBaseline)
    }
}

#[cfg(unix)]
fn register_platform(signals: &Signals) -> Result<(), InterruptSetupFailure> {
    use signal_hook::{consts::SIGINT, flag};
    // Ordered evaluations, NOT an atomic signal-delivery counter. On any error
    // SIGNALS and all attempted action captures remain alive until shutdown.
    flag::register_conditional_default(SIGINT, signals.inactive_default.clone())
        .map_err(InterruptSetupFailure::Registration)?;
    #[cfg(test)]
    registration_fault(1)?;
    flag::register_conditional_default(SIGINT, signals.requested.clone())
        .map_err(InterruptSetupFailure::Registration)?;
    #[cfg(test)]
    registration_fault(2)?;
    flag::register(SIGINT, signals.requested.clone())
        .map_err(InterruptSetupFailure::Registration)?;
    #[cfg(test)]
    registration_fault(3)?;
    Ok(())
}

#[cfg(all(test, unix))]
thread_local! {
    static FAIL_AFTER: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(all(test, unix))]
fn registration_fault(step: usize) -> Result<(), InterruptSetupFailure> {
    if FAIL_AFTER.with(|fault| fault.get() == step) {
        // Model uncertain registration: an action was installed, then its
        // registration attempt reports failure. State must still be retained.
        Err(InterruptSetupFailure::Registration(io::Error::other(
            "fixture registration error",
        )))
    } else {
        Ok(())
    }
}

#[cfg(windows)]
fn register_platform(_: &Signals) -> Result<(), InterruptSetupFailure> {
    use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;
    // SAFETY: callback uses only process-lifetime SIGNALS and atomics. No console
    // attachment or inherited-ignore attribute is queried or changed.
    if unsafe { SetConsoleCtrlHandler(Some(console_handler), 1) } == 0 {
        Err(InterruptSetupFailure::Registration(
            io::Error::last_os_error(),
        ))
    } else {
        Ok(())
    }
}

#[cfg(windows)]
unsafe extern "system" fn console_handler(event: u32) -> i32 {
    i32::from(
        SIGNALS
            .get()
            .is_some_and(|state| state.console_event(event)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owner() -> InvocationInterruptOwner {
        InvocationInterruptOwner {
            signals: Arc::new(Signals::new()),
            state: Mutex::new(InvocationState::default()),
        }
    }

    fn finish_enforcement(
        mut phase: EnforcementPhase<'_>,
        work: &EnforcementRuntimeEnrollment,
    ) -> InterruptDisposition {
        work.close_dispatch();
        let runtime = work.stop_observation();
        let stop = phase.stop_observation(Some(&runtime));
        phase.finish_after_stop(stop)
    }

    #[test]
    fn enforcement_and_read_only_phases_share_one_exclusive_invocation_reservation() {
        let owner = InvocationInterruptOwner::fixture();
        let read = owner.begin_read_only_helpers().unwrap();
        assert!(matches!(
            owner.begin_enforcement(),
            Err(InterruptSetupFailure::Busy)
        ));
        let stop = read.stop_observation();
        assert_eq!(read.finish_after_stop(stop), InterruptDisposition::Ready);
        let mut enforcement = owner.begin_enforcement().unwrap();
        assert!(matches!(
            owner.begin_read_only_helpers(),
            Err(InterruptSetupFailure::Busy)
        ));
        assert!(matches!(
            owner.begin_enforcement(),
            Err(InterruptSetupFailure::Busy)
        ));
        let stop = enforcement.stop_observation(None);
        assert_eq!(
            enforcement.finish_after_stop(stop),
            InterruptDisposition::Ready
        );
    }

    #[test]
    fn enforcement_origin_reader_rejects_metadata_enrollment_without_claiming_the_lookup() {
        let owner = InvocationInterruptOwner::fixture();
        let mut phase = owner.begin_enforcement().unwrap();
        assert!(phase.origin_reader().is_err());
        let work = phase.enroll_runtime(&Control::new()).unwrap();
        let lookup = Cancellation::new();
        let reader = phase.origin_reader().unwrap();
        assert!(matches!(
            reader.register_lookup(&lookup),
            Err(InterruptSetupFailure::Poisoned)
        ));
        assert!(reader.work.lock().unwrap().lookups.is_empty());
        let origin = reader.stop_observation();
        assert_eq!(phase.seal_origin(origin), InterruptDisposition::Ready);
        assert_eq!(
            finish_enforcement(phase, &work),
            InterruptDisposition::Ready
        );
    }

    #[test]
    fn origin_sealing_forbids_more_reads_without_deactivating_outer_enforcement() {
        let owner = InvocationInterruptOwner::fixture();
        let mut phase = owner.begin_enforcement().unwrap();
        let control = Control::new();
        let work = phase.enroll_runtime(&control).unwrap();
        let reader = phase.origin_reader().unwrap();
        let query = reader
            .register_origin(std::time::Instant::now() + std::time::Duration::from_secs(1))
            .unwrap();
        query.acknowledge_runner_return();
        let stopped = reader.stop_observation();
        assert_eq!(phase.seal_origin(stopped), InterruptDisposition::Ready);
        assert!(phase.origin_reader().is_err());
        assert!(owner.state.lock().unwrap().active);
        assert!(!owner.signals.inactive_default.load(Ordering::SeqCst));
        assert!(matches!(
            owner.begin_read_only_helpers(),
            Err(InterruptSetupFailure::Busy)
        ));
        assert_eq!(
            finish_enforcement(phase, &work),
            InterruptDisposition::Ready
        );
        assert!(!owner.state.lock().unwrap().active);
        assert!(owner.signals.inactive_default.load(Ordering::SeqCst));
    }

    #[test]
    fn a_control_cannot_be_reused_by_another_enforcement_phase_after_clean_completion() {
        let owner = InvocationInterruptOwner::fixture();
        let control = Control::new();
        let mut first = owner.begin_enforcement().unwrap();
        let work = first.enroll_runtime(&control).unwrap();
        assert!(matches!(
            first.enroll_runtime(&Control::new()),
            Err(InterruptSetupFailure::Busy)
        ));
        assert_eq!(
            finish_enforcement(first, &work),
            InterruptDisposition::Ready
        );
        let mut second = owner.begin_enforcement().unwrap();
        assert!(matches!(
            second.enroll_runtime(&control),
            Err(InterruptSetupFailure::Busy)
        ));
        let unused = second.stop_observation(None);
        assert_eq!(
            second.finish_after_stop(unused),
            InterruptDisposition::Ready
        );
    }

    #[test]
    fn a_foreign_origin_stop_cannot_seal_enforcement_or_release_its_owner() {
        let a = InvocationInterruptOwner::fixture();
        let b = InvocationInterruptOwner::fixture();
        let mut phase = a.begin_enforcement().unwrap();
        let work = phase.enroll_runtime(&Control::new()).unwrap();
        let foreign = b.begin_read_only_helpers().unwrap();
        assert_eq!(
            phase.seal_origin(foreign.stop_observation()),
            InterruptDisposition::ForeignEvidence
        );
        assert_eq!(
            finish_enforcement(phase, &work),
            InterruptDisposition::ForeignEvidence
        );
        assert!(matches!(
            a.begin_enforcement(),
            Err(InterruptSetupFailure::Poisoned)
        ));
        let stop = foreign.stop_observation();
        assert_eq!(foreign.finish_after_stop(stop), InterruptDisposition::Ready);
    }

    #[test]
    fn foreign_runtime_stop_cannot_substitute_for_the_enrolled_phase_and_control() {
        let a = InvocationInterruptOwner::fixture();
        let b = InvocationInterruptOwner::fixture();
        let mut first = a.begin_enforcement().unwrap();
        let mut second = b.begin_enforcement().unwrap();
        let own = first.enroll_runtime(&Control::new()).unwrap();
        let foreign = second.enroll_runtime(&Control::new()).unwrap();
        foreign.close_dispatch();
        let foreign_stop = foreign.stop_observation();
        let bad = first.stop_observation(Some(&foreign_stop));
        assert_eq!(
            first.finish_after_stop(bad),
            InterruptDisposition::ForeignEvidence
        );
        assert!(matches!(
            a.begin_read_only_helpers(),
            Err(InterruptSetupFailure::Poisoned)
        ));
        assert_eq!(
            own.stop_observation().state(),
            EnforcementRuntimeStopState::Uncertain
        );
        let stop = second.stop_observation(Some(&foreign_stop));
        assert_eq!(second.finish_after_stop(stop), InterruptDisposition::Ready);
    }

    #[test]
    fn foreign_enforcement_completion_receipt_cannot_release_another_phase() {
        let a = InvocationInterruptOwner::fixture();
        let b = InvocationInterruptOwner::fixture();
        let mut first = a.begin_enforcement().unwrap();
        let mut second = b.begin_enforcement().unwrap();
        let first_stop = first.stop_observation(None);
        let second_stop = second.stop_observation(None);
        assert_eq!(
            first.finish_after_stop(second_stop),
            InterruptDisposition::ForeignEvidence
        );
        assert_eq!(
            second.finish_after_stop(first_stop),
            InterruptDisposition::ForeignEvidence
        );
        assert!(matches!(
            a.begin_enforcement(),
            Err(InterruptSetupFailure::Poisoned)
        ));
        assert!(matches!(
            b.begin_enforcement(),
            Err(InterruptSetupFailure::Poisoned)
        ));
    }

    #[test]
    fn missing_runtime_stop_after_enrollment_is_not_zero_work_proof() {
        let owner = InvocationInterruptOwner::fixture();
        let mut phase = owner.begin_enforcement().unwrap();
        let work = phase.enroll_runtime(&Control::new()).unwrap();
        let stop = phase.stop_observation(None);
        assert_eq!(
            phase.finish_after_stop(stop),
            InterruptDisposition::ForeignEvidence
        );
        assert_eq!(
            work.stop_observation().state(),
            EnforcementRuntimeStopState::Uncertain
        );
        assert!(matches!(
            owner.begin_enforcement(),
            Err(InterruptSetupFailure::Poisoned)
        ));
    }

    #[test]
    fn abandoned_enforcement_poison_is_not_erased_by_no_requests_or_finished_runtime() {
        for finish_runtime in [false, true] {
            let owner = InvocationInterruptOwner::fixture();
            let mut phase = owner.begin_enforcement().unwrap();
            let work = phase.enroll_runtime(&Control::new()).unwrap();
            if finish_runtime {
                work.close_dispatch();
                let runtime = work.stop_observation();
                let _unconsumed = phase.stop_observation(Some(&runtime));
            }
            drop(phase);
            assert!(matches!(
                owner.begin_read_only_helpers(),
                Err(InterruptSetupFailure::Poisoned)
            ));
            assert!(!owner.signals.inactive_default.load(Ordering::SeqCst));
        }
    }

    #[test]
    fn unacknowledged_origin_prevents_clean_enforcement_finish_and_stays_uncertain() {
        let owner = InvocationInterruptOwner::fixture();
        let mut phase = owner.begin_enforcement().unwrap();
        let work = phase.enroll_runtime(&Control::new()).unwrap();
        let reader = phase.origin_reader().unwrap();
        let ticket = reader
            .register_origin(std::time::Instant::now() + std::time::Duration::from_secs(1))
            .unwrap();
        let stop = reader.stop_observation();
        assert_eq!(phase.seal_origin(stop), InterruptDisposition::Uncertain);
        ticket.acknowledge_runner_return();
        assert_eq!(
            finish_enforcement(phase, &work),
            InterruptDisposition::Uncertain
        );
        assert!(matches!(
            owner.begin_enforcement(),
            Err(InterruptSetupFailure::Poisoned)
        ));
    }

    #[test]
    fn os_signal_after_stop_proof_is_retained_at_enforcement_completion() {
        let owner = InvocationInterruptOwner::fixture();
        let mut phase = owner.begin_enforcement().unwrap();
        let stop = phase.stop_observation(None);
        owner.fixture_request_signal();
        assert_eq!(
            phase.finish_after_stop(stop),
            InterruptDisposition::Cancelled
        );
        assert!(owner.signal_requested());
        assert!(owner.signals.inactive_default.load(Ordering::SeqCst));
        assert!(matches!(
            owner.begin_enforcement(),
            Err(InterruptSetupFailure::Cancelled)
        ));
    }

    #[test]
    fn an_uncertain_runtime_prevents_reuse_even_when_the_os_signal_latch_is_also_set() {
        let owner = InvocationInterruptOwner::fixture();
        let mut phase = owner.begin_enforcement().unwrap();
        let work = phase.enroll_runtime(&Control::new()).unwrap();
        work.abandon();
        owner.fixture_request_signal();
        assert_eq!(
            finish_enforcement(phase, &work),
            InterruptDisposition::Uncertain
        );
        assert!(owner.signal_requested());
        assert!(!owner.signals.inactive_default.load(Ordering::SeqCst));
        assert!(matches!(
            owner.begin_enforcement(),
            Err(InterruptSetupFailure::Poisoned)
        ));
    }

    #[test]
    fn windows_logical_first_active_only_other_events_delegate() {
        let signals = Signals::new();
        assert!(!signals.console_event(0));
        signals.inactive_default.store(false, Ordering::SeqCst);
        assert!(!signals.console_event(2));
        assert!(signals.console_event(1));
        assert!(!signals.console_event(0));
        assert!(signals.requested.load(Ordering::SeqCst));
    }

    #[test]
    fn abandoned_phase_poison_cannot_reactivate() {
        let owner = owner();
        drop(owner.begin_read_only_helpers().unwrap());
        assert!(matches!(
            owner.begin_read_only_helpers(),
            Err(InterruptSetupFailure::Poisoned)
        ));
        assert!(!owner.signals.inactive_default.load(Ordering::SeqCst));
    }

    #[test]
    fn pending_lane_and_late_ack_cannot_erase_uncertainty() {
        let owner = owner();
        let phase = owner.begin_read_only_helpers().unwrap();
        let lane = phase
            .register_origin(std::time::Instant::now() + std::time::Duration::from_secs(1))
            .unwrap();
        let evidence = phase.stop_observation();
        lane.acknowledge_runner_return();
        assert_eq!(
            phase.finish_after_stop(evidence),
            InterruptDisposition::Uncertain
        );
        assert!(matches!(
            owner.begin_read_only_helpers(),
            Err(InterruptSetupFailure::Poisoned)
        ));
    }

    #[test]
    fn actual_ack_permits_finish_not_os_latch_reset() {
        let owner = owner();
        let phase = owner.begin_read_only_helpers().unwrap();
        let lane = phase
            .register_origin(std::time::Instant::now() + std::time::Duration::from_secs(1))
            .unwrap();
        lane.acknowledge_runner_return();
        owner.signals.requested.store(true, Ordering::SeqCst);
        let evidence = phase.stop_observation();
        assert_eq!(
            phase.finish_after_stop(evidence),
            InterruptDisposition::Cancelled
        );
        assert!(owner.signal_requested());
        assert!(owner.signals.inactive_default.load(Ordering::SeqCst));
    }

    #[test]
    fn foreign_phase_evidence_refuses_and_poisons() {
        let a = owner();
        let b = owner();
        let phase_a = a.begin_read_only_helpers().unwrap();
        let phase_b = b.begin_read_only_helpers().unwrap();
        assert_eq!(
            phase_a.finish_after_stop(phase_b.stop_observation()),
            InterruptDisposition::ForeignEvidence
        );
        assert!(matches!(
            a.begin_read_only_helpers(),
            Err(InterruptSetupFailure::Poisoned)
        ));
    }

    #[test]
    fn foreign_lookup_evidence_poison_cannot_close_registered_lookup() {
        let owner = owner();
        let phase = owner.begin_read_only_helpers().unwrap();
        let own = Cancellation::new();
        phase.register_lookup(&own).unwrap();
        let foreign = Cancellation::new();
        foreign.close_dispatch();
        assert_eq!(
            phase.retain_lookup_stop(&foreign.stop_observation(std::time::Instant::now())),
            Err(InterruptDisposition::ForeignEvidence)
        );
        let evidence = phase.stop_observation();
        assert_eq!(
            phase.finish_after_stop(evidence),
            InterruptDisposition::Uncertain
        );
    }

    #[test]
    fn unknown_baseline_refuses_before_registration() {
        assert!(matches!(
            platform_baseline(InterruptBaseline::Unverified),
            Err(InterruptSetupFailure::UnsupportedBaseline)
        ));
    }

    #[test]
    fn lookup_cannot_be_reenrolled_into_another_phase() {
        let a = owner();
        let b = owner();
        let phase_a = a.begin_read_only_helpers().unwrap();
        let phase_b = b.begin_read_only_helpers().unwrap();
        let lookup = Cancellation::new();
        phase_a.register_lookup(&lookup).unwrap();
        assert!(matches!(
            phase_b.register_lookup(&lookup),
            Err(InterruptSetupFailure::Poisoned)
        ));
    }

    #[test]
    fn phase_has_only_three_local_queries_and_one_lookup() {
        let owner = owner();
        let phase = owner.begin_read_only_helpers().unwrap();
        let cutoff = std::time::Instant::now() + std::time::Duration::from_secs(1);
        for _ in 0..3 {
            let _ = phase.register_origin(cutoff).unwrap();
        }
        assert!(matches!(
            phase.register_origin(cutoff),
            Err(InterruptSetupFailure::Busy)
        ));
        phase.register_lookup(&Cancellation::new()).unwrap();
        assert!(matches!(
            phase.register_lookup(&Cancellation::new()),
            Err(InterruptSetupFailure::Busy)
        ));
    }

    #[test]
    fn cancellation_before_local_query_spawns_no_owner() {
        let owner = owner();
        let phase = owner.begin_read_only_helpers().unwrap();
        owner.signals.requested.store(true, Ordering::SeqCst);
        let result = crate::badge_root::InspectionContext::new()
            .query_cancellable_fixture(std::process::Command::new("must-not-be-started"), &phase);
        assert!(matches!(
            result,
            Err(crate::badge_root::CancellableInspectionError::Cancelled)
        ));
        assert!(phase.work.lock().unwrap().origins.is_empty());
        let evidence = phase.stop_observation();
        assert_eq!(
            phase.finish_after_stop(evidence),
            InterruptDisposition::Cancelled
        );
    }

    #[test]
    fn first_origin_observation_after_cutoff_rejects_already_recorded_late_ack() {
        use std::time::{Duration, Instant};
        let owner = owner();
        let phase = owner.begin_read_only_helpers().unwrap();
        let cutoff = Instant::now() - Duration::from_secs(1);
        let acknowledged_at = cutoff + Duration::from_millis(1);
        // No foreground stop/cutoff observation happens before the late ACK.
        let lane = phase.register_origin(cutoff).unwrap();
        lane.acknowledge_fixture_at(acknowledged_at);
        assert!(Instant::now() > cutoff);
        assert!(!lane.acknowledged_in_time());
        let evidence = phase.stop_observation();
        assert_eq!(evidence.disposition, InterruptDisposition::Uncertain);
        assert_eq!(
            phase.finish_after_stop(evidence),
            InterruptDisposition::Uncertain
        );
        assert!(matches!(
            owner.begin_read_only_helpers(),
            Err(InterruptSetupFailure::Poisoned)
        ));
    }

    #[test]
    fn tightening_origin_cutoff_checks_recorded_ack_and_cannot_extend_or_clear_uncertainty() {
        use std::time::{Duration, Instant};
        let owner = owner();
        let phase = owner.begin_read_only_helpers().unwrap();
        let acknowledged_at = Instant::now();
        let maximum = acknowledged_at + Duration::from_secs(1);
        let lane = phase.register_origin(maximum).unwrap();
        lane.acknowledge_fixture_at(acknowledged_at);
        assert!(lane.acknowledged_in_time());
        let tightened = acknowledged_at - Duration::from_millis(1);
        lane.stop_cutoff(tightened);
        assert!(!lane.acknowledged_in_time());
        // A later foreground pass cannot renew the allowance or erase its miss.
        lane.stop_cutoff(maximum + Duration::from_secs(1));
        {
            let work = phase.work.lock().unwrap();
            assert_eq!(work.origins[0].cutoff, tightened);
            assert_eq!(work.origins[0].acknowledged_at, Some(acknowledged_at));
            assert!(work.origins[0].missed);
        }
        let evidence = phase.stop_observation();
        assert_eq!(
            phase.finish_after_stop(evidence),
            InterruptDisposition::Uncertain
        );
        assert!(matches!(
            owner.begin_read_only_helpers(),
            Err(InterruptSetupFailure::Poisoned)
        ));
    }
}

#[cfg(all(test, unix))]
mod signal_tests {
    use super::*;
    use std::{
        fs,
        path::Path,
        process::{Child, Command, Stdio},
        thread,
        time::{Duration, Instant},
    };

    const DRIVER: &str = "badge_interrupt::signal_tests::signal_driver";
    const FAKE: &str = "badge_interrupt::signal_tests::fake_owned_helper";
    const LIMIT: Duration = Duration::from_secs(6);

    #[test]
    #[ignore = "child-only fake owned helper, never a release helper"]
    fn fake_owned_helper() {
        let marker = std::env::var_os("HYDRAGEN_INTERRUPT_FIXTURE_MARKER").unwrap();
        fs::write(marker, b"started").unwrap();
        // Cooperative orphan cleanup if a failed parent fixture is force-killed.
        let parent = unsafe { libc::getppid() };
        let until = Instant::now() + Duration::from_secs(5);
        while Instant::now() < until && unsafe { libc::getppid() } == parent {
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    #[ignore = "child-only isolated normal SIGINT driver, parent bounded"]
    fn signal_driver() {
        let scenario = std::env::var("HYDRAGEN_INTERRUPT_FIXTURE_CASE").unwrap();
        let root =
            std::path::PathBuf::from(std::env::var_os("HYDRAGEN_INTERRUPT_FIXTURE_ROOT").unwrap());
        if scenario == "ignored" {
            // SAFETY: isolated child fixture only; no production policy mutation.
            unsafe {
                libc::signal(libc::SIGINT, libc::SIG_IGN);
            }
            assert!(matches!(
                InvocationInterruptOwner::register(InterruptBaseline::UnixApplicationOwnedDefault),
                Err(InterruptSetupFailure::Ignored)
            ));
            let mut action: libc::sigaction = unsafe { std::mem::zeroed() };
            assert_eq!(
                unsafe { libc::sigaction(libc::SIGINT, std::ptr::null(), &mut action) },
                0
            );
            assert_eq!(action.sa_sigaction, libc::SIG_IGN);
            fs::write(root.join("result"), b"refused").unwrap();
            return;
        }
        if scenario == "custom" {
            let flag = Arc::new(AtomicBool::new(false));
            signal_hook::flag::register(libc::SIGINT, flag).unwrap();
            assert!(matches!(
                InvocationInterruptOwner::register(InterruptBaseline::UnixApplicationOwnedDefault),
                Err(InterruptSetupFailure::Custom)
            ));
            fs::write(root.join("result"), b"refused").unwrap();
            return;
        }
        if scenario == "blocked" {
            // SAFETY: isolated fixture changes only its own thread mask.
            unsafe {
                let mut mask: libc::sigset_t = std::mem::zeroed();
                libc::sigemptyset(&mut mask);
                libc::sigaddset(&mut mask, libc::SIGINT);
                assert_eq!(
                    libc::pthread_sigmask(libc::SIG_BLOCK, &mask, std::ptr::null_mut()),
                    0
                );
            }
            assert!(matches!(
                InvocationInterruptOwner::register(InterruptBaseline::UnixApplicationOwnedDefault),
                Err(InterruptSetupFailure::Blocked)
            ));
            fs::write(root.join("result"), b"refused").unwrap();
            return;
        }
        if scenario == "unknown" {
            assert!(matches!(
                InvocationInterruptOwner::register(InterruptBaseline::Unverified),
                Err(InterruptSetupFailure::UnsupportedBaseline)
            ));
            fs::write(root.join("result"), b"refused").unwrap();
            return;
        }
        if let Some(step) = scenario.strip_prefix("partial-") {
            FAIL_AFTER.with(|fault| fault.set(step.parse().unwrap()));
            assert!(matches!(
                InvocationInterruptOwner::register(InterruptBaseline::UnixApplicationOwnedDefault),
                Err(InterruptSetupFailure::Registration(_))
            ));
            assert!(
                SIGNALS
                    .get()
                    .unwrap()
                    .inactive_default
                    .load(Ordering::SeqCst)
            );
            assert!(matches!(
                InvocationInterruptOwner::register(InterruptBaseline::UnixApplicationOwnedDefault),
                Err(InterruptSetupFailure::AlreadyAttempted)
            ));
            fs::write(root.join("ready"), b"1").unwrap();
            thread::sleep(LIMIT);
            panic!("inactive partial registration swallowed SIGINT");
        }
        let owner =
            InvocationInterruptOwner::register(InterruptBaseline::UnixApplicationOwnedDefault)
                .unwrap();
        let phase = owner.begin_read_only_helpers().unwrap();
        if scenario == "forced" {
            fs::write(root.join("ready"), b"1").unwrap();
            let until = Instant::now() + LIMIT;
            while !owner.signal_requested() {
                assert!(Instant::now() < until);
                thread::sleep(Duration::from_millis(2));
            }
            fs::write(root.join("requested"), b"1").unwrap();
            thread::sleep(LIMIT);
            panic!("later handler evaluation did not emulate default");
        }
        if scenario == "inactive" {
            let stop = phase.stop_observation();
            assert_eq!(phase.finish_after_stop(stop), InterruptDisposition::Ready);
            fs::write(root.join("ready"), b"1").unwrap();
            thread::sleep(LIMIT);
            panic!("inactive owner swallowed SIGINT after prepared return");
        }
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", FAKE, "--ignored", "--nocapture"])
            .env(
                "HYDRAGEN_INTERRUPT_FIXTURE_MARKER",
                root.join("helper-started"),
            );
        if scenario == "origin" {
            let result = crate::badge_root::InspectionContext::new()
                .query_cancellable_fixture(command, &phase);
            assert!(matches!(
                result,
                Err(crate::badge_root::CancellableInspectionError::Cancelled)
            ));
        } else {
            assert_eq!(scenario, "metadata");
            let preparation = crate::badge_preparation::Preparation::start_fixture_in_phase(
                &phase,
                move |control| crate::badge_provider::fixture_lookup(command, &control),
            )
            .unwrap();
            preparation.begin_foreground_wait();
            let until = Instant::now() + LIMIT;
            while !owner.signal_requested() {
                assert!(Instant::now() < until);
                let _ = preparation.wait_for_change();
            }
            assert_eq!(
                preparation.cancel(),
                crate::badge_provider::MetadataOutcome::Cancelled
            );
            let stopped = preparation.stop_observation().unwrap();
            assert_eq!(stopped.state(), LookupStopState::Acknowledged);
            phase.retain_lookup_stop(&stopped).unwrap();
        }
        let stop = phase.stop_observation();
        assert_eq!(
            phase.finish_after_stop(stop),
            InterruptDisposition::Cancelled
        );
        fs::write(root.join("result"), b"cancelled-and-stopped").unwrap();
    }

    struct Driver {
        child: Child,
        root: tempfile::TempDir,
    }
    impl Drop for Driver {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let until = Instant::now() + Duration::from_secs(1);
            while Instant::now() < until {
                if matches!(self.child.try_wait(), Ok(Some(_))) {
                    break;
                }
                thread::sleep(Duration::from_millis(2));
            }
        }
    }
    fn wait_marker(child: &mut Child, path: &Path) {
        let until = Instant::now() + LIMIT;
        while !path.exists() {
            assert!(Instant::now() < until, "fixture marker timed out");
            assert!(
                child.try_wait().unwrap().is_none(),
                "driver exited before marker"
            );
            thread::sleep(Duration::from_millis(2));
        }
    }
    fn run(scenario: &str, signal_marker: Option<&str>, terminated: bool) {
        let root = tempfile::tempdir().unwrap();
        let child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", DRIVER, "--ignored", "--nocapture"])
            .env("HYDRAGEN_INTERRUPT_FIXTURE_CASE", scenario)
            .env("HYDRAGEN_INTERRUPT_FIXTURE_ROOT", root.path())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut driver = Driver { child, root };
        if let Some(marker) = signal_marker {
            let path = driver.root.path().join(marker);
            wait_marker(&mut driver.child, &path);
            // SAFETY: sends normal SIGINT only to this owned fixture driver.
            assert_eq!(
                unsafe { libc::kill(driver.child.id() as libc::pid_t, libc::SIGINT) },
                0
            );
            if scenario == "forced" {
                wait_marker(&mut driver.child, &driver.root.path().join("requested"));
                assert_eq!(
                    unsafe { libc::kill(driver.child.id() as libc::pid_t, libc::SIGINT) },
                    0
                );
            }
        }
        let until = Instant::now() + LIMIT;
        let status = loop {
            if let Some(status) = driver.child.try_wait().unwrap() {
                break status;
            }
            assert!(Instant::now() < until, "driver failed to exit");
            thread::sleep(Duration::from_millis(2));
        };
        if terminated {
            use std::os::unix::process::ExitStatusExt;
            assert!(matches!(
                status.signal(),
                Some(libc::SIGINT | libc::SIGABRT)
            ));
        } else {
            assert!(status.success());
            assert!(driver.root.path().join("result").exists());
        }
    }

    #[test]
    fn real_sigint_cancels_origin_fake_helper() {
        run("origin", Some("helper-started"), false);
    }
    #[test]
    fn real_sigint_cancels_metadata_fake_helper() {
        run("metadata", Some("helper-started"), false);
    }
    #[test]
    fn inactive_after_return_keeps_default_emulation() {
        run("inactive", Some("ready"), true);
    }
    #[test]
    fn later_handler_evaluation_observing_request_emulates_default() {
        run("forced", Some("ready"), true);
    }
    #[test]
    fn partial_registration_retains_attempted_state_and_default_action() {
        for step in 1..=3 {
            run(&format!("partial-{step}"), Some("ready"), true);
        }
    }
    #[test]
    fn unsupported_initial_policies_refuse_without_helper() {
        for scenario in ["ignored", "custom", "blocked", "unknown"] {
            run(scenario, None, false);
        }
    }
}
