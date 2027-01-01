//! Enforcement-specific request ownership evidence. Not a signal owner, transport,
//! semantic success result, or authority to mutate a repository.
use super::{DISPATCHES, Dispatch, EnforcementFailure, RepositoryKey, Request};
use crate::badge_interrupt::SignalRequest;
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EnforcementRuntimeStopState {
    Acknowledged,
    Uncertain,
}

#[derive(Clone)]
pub(crate) struct EnforcementRuntimeEnrollment {
    work: Arc<Mutex<Work>>,
    signal: Option<SignalRequest>,
}

struct Work {
    phase: Arc<()>,
    control: Arc<()>,
    phase_deadline: Instant,
    key: Option<RepositoryKey>,
    invocation: Option<u64>,
    dispatch_closed: bool,
    uncertain: bool,
    frozen: Option<EnforcementRuntimeStopState>,
    requests: [Option<RequestRecord>; DISPATCHES],
    count: usize,
}

#[derive(Debug, PartialEq, Eq)]
struct RequestIdentity {
    invocation: u64,
    sequence: usize,
    key: RepositoryKey,
    request: Request,
    started: Instant,
    deadline: Instant,
}

struct RequestRecord {
    identity: Arc<RequestIdentity>,
    cutoff: Instant,
    acknowledged_at: Option<Instant>,
    missed: bool,
    stop_requested: Arc<AtomicBool>,
}

impl RequestRecord {
    fn check_cutoff(&mut self, now: Instant) {
        if self
            .acknowledged_at
            .map_or(now >= self.cutoff, |at| at > self.cutoff)
        {
            self.missed = true;
        }
    }
}

/// Frozen phase/control/runtime-bound proof. It cannot be constructed from a
/// response, worker completion, bool, or another enrollment's observation.
pub(crate) struct EnforcementRuntimeStopObservation {
    work: Arc<Mutex<Work>>,
    phase: Arc<()>,
    control: Arc<()>,
    state: EnforcementRuntimeStopState,
}

impl EnforcementRuntimeStopObservation {
    pub(crate) fn state(&self) -> EnforcementRuntimeStopState {
        self.state
    }

    pub(crate) fn belongs_to_phase(&self, phase: &Arc<()>) -> bool {
        Arc::ptr_eq(&self.phase, phase)
    }
}

impl std::fmt::Debug for EnforcementRuntimeStopObservation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EnforcementRuntimeStopObservation")
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

impl EnforcementRuntimeEnrollment {
    #[cfg(test)]
    pub(super) fn fixture_for_control(control: &super::Control) -> Self {
        let work = Self::from_parts(
            Arc::new(()),
            control.identity.clone(),
            None,
            control.deadline,
        );
        let mut slot = control.enrollment.lock().unwrap();
        assert!(slot.is_none(), "fixture must not rebind a used control");
        *slot = Some(work.clone());
        work
    }

    pub(super) fn new(
        phase: Arc<()>,
        control: Arc<()>,
        signal: SignalRequest,
        phase_deadline: Instant,
    ) -> Self {
        Self::from_parts(phase, control, Some(signal), phase_deadline)
    }

    fn from_parts(
        phase: Arc<()>,
        control: Arc<()>,
        signal: Option<SignalRequest>,
        phase_deadline: Instant,
    ) -> Self {
        Self {
            work: Arc::new(Mutex::new(Work {
                phase,
                control,
                phase_deadline,
                key: None,
                invocation: None,
                dispatch_closed: false,
                uncertain: false,
                frozen: None,
                requests: std::array::from_fn(|_| None),
                count: 0,
            })),
            signal,
        }
    }

    pub(crate) fn accepts(&self, observation: &EnforcementRuntimeStopObservation) -> bool {
        let work = self.work.lock().unwrap();
        Arc::ptr_eq(&self.work, &observation.work)
            && Arc::ptr_eq(&work.phase, &observation.phase)
            && Arc::ptr_eq(&work.control, &observation.control)
    }

    /// An abandoned enclosing phase cannot become reusable. Stop requests use
    /// already installed request cutoffs; this neither waits nor renews them.
    pub(crate) fn abandon(&self) {
        let mut work = self.work.lock().unwrap();
        work.dispatch_closed = true;
        work.uncertain = true;
        for record in work.requests.iter_mut().flatten() {
            if record.acknowledged_at.is_none() {
                record.stop_requested.store(true, Ordering::Release);
            }
        }
        // An earlier frozen observation remains immutable. The enclosing phase
        // still poisons its owner if that evidence was never consumed.
        if work.frozen.is_none() {
            work.frozen = Some(EnforcementRuntimeStopState::Uncertain);
        }
    }

    pub(super) fn signal_requested(&self) -> bool {
        self.signal
            .as_ref()
            .is_some_and(SignalRequest::is_requested)
    }

    pub(super) fn signal_token(&self) -> Option<SignalRequest> {
        self.signal.clone()
    }

    pub(super) fn check_open(&self) -> Result<(), EnforcementFailure> {
        let work = self.work.lock().unwrap();
        if work.uncertain {
            Err(EnforcementFailure::Cleanup)
        } else if work.dispatch_closed || work.frozen.is_some() {
            Err(EnforcementFailure::Provenance)
        } else {
            Ok(())
        }
    }

    /// Called only after the genuine origin lane was sealed and the disclosed
    /// root/identity matched. Calling this twice never retargets the registry.
    pub(super) fn open_dispatch(&self, key: &RepositoryKey) -> Result<(), EnforcementFailure> {
        let mut work = self.work.lock().unwrap();
        if self.signal_requested() {
            return Err(EnforcementFailure::Cancelled);
        }
        if work.key.is_some() || work.dispatch_closed || work.uncertain || work.frozen.is_some() {
            return Err(EnforcementFailure::Provenance);
        }
        work.key = Some(key.clone());
        Ok(())
    }

    pub(super) fn register(
        &self,
        dispatch: &Dispatch,
    ) -> Result<RequestOwnership, EnforcementFailure> {
        let mut work = self.work.lock().unwrap();
        if self.signal_requested() || dispatch.cancellation_requested() {
            return Err(EnforcementFailure::Cancelled);
        }
        if work.dispatch_closed || work.frozen.is_some() || work.uncertain {
            return Err(EnforcementFailure::Cleanup);
        }
        if work.count == DISPATCHES {
            return Err(EnforcementFailure::Budget("ownership dispatches"));
        }
        // Repository scope is GitHub identity, not presentation spelling. Each
        // request below still retains its own exact immutable provenance.
        if !work
            .key
            .as_ref()
            .is_some_and(|key| key.same_identity(&dispatch.key))
            || dispatch.sequence != work.count + 1
            || work
                .invocation
                .is_some_and(|invocation| invocation != dispatch.invocation)
            || dispatch.deadline > work.phase_deadline
            || dispatch.started >= dispatch.deadline
        {
            return Err(EnforcementFailure::Provenance);
        }
        let identity = Arc::new(RequestIdentity {
            invocation: dispatch.invocation,
            sequence: dispatch.sequence,
            key: dispatch.key.clone(),
            request: dispatch.request.clone(),
            started: dispatch.started,
            deadline: dispatch.deadline,
        });
        let index = work.count;
        let stop_requested = Arc::new(AtomicBool::new(false));
        work.requests[index] = Some(RequestRecord {
            identity: identity.clone(),
            // Absolute maximum exists BEFORE the owner thread may be created.
            cutoff: dispatch.deadline,
            acknowledged_at: None,
            missed: false,
            stop_requested: stop_requested.clone(),
        });
        work.count += 1;
        work.invocation = Some(dispatch.invocation);
        let watch = RequestWatch {
            work: self.work.clone(),
            identity,
            index,
            stop_requested,
        };
        Ok(RequestOwnership {
            owner: RequestOwner {
                watch: watch.clone(),
            },
            watch,
        })
    }

    pub(crate) fn close_dispatch(&self) {
        self.work.lock().unwrap().dispatch_closed = true;
    }

    /// No wait and no renewed allowance. Missing evidence at this final boundary
    /// freezes uncertainty, requests stop, and can never become reusable later.
    pub(crate) fn stop_observation(&self) -> EnforcementRuntimeStopObservation {
        let mut work = self.work.lock().unwrap();
        if work.frozen.is_none() {
            if !work.dispatch_closed {
                work.uncertain = true;
            }
            let now = Instant::now();
            let mut uncertain = work.uncertain;
            for record in work.requests.iter_mut().flatten() {
                record.check_cutoff(now);
                if record.missed || record.acknowledged_at.is_none() {
                    uncertain = true;
                    record.stop_requested.store(true, Ordering::Release);
                }
            }
            work.uncertain = uncertain;
            work.frozen = Some(if uncertain {
                EnforcementRuntimeStopState::Uncertain
            } else {
                EnforcementRuntimeStopState::Acknowledged
            });
        }
        EnforcementRuntimeStopObservation {
            work: self.work.clone(),
            phase: work.phase.clone(),
            control: work.control.clone(),
            state: work.frozen.unwrap(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn key() -> RepositoryKey {
        RepositoryKey {
            owner: "team".into(),
            name: "repo".into(),
        }
    }

    fn fixture() -> (EnforcementRuntimeEnrollment, Arc<()>, Arc<()>) {
        let phase = Arc::new(());
        let control = Arc::new(());
        // Pure registry fixture: no invocation/signal registration or helper
        // exists. Production construction always supplies a real phase token.
        let work = EnforcementRuntimeEnrollment::from_parts(
            phase.clone(),
            control.clone(),
            None,
            Instant::now() + Duration::from_secs(30),
        );
        (work, phase, control)
    }

    fn dispatch(sequence: usize) -> Dispatch {
        let now = Instant::now();
        Dispatch {
            invocation: 17,
            sequence,
            key: key(),
            request: Request::Repository,
            started: now,
            deadline: now + Duration::from_secs(5),
            captured: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            cancelled: Arc::new(AtomicBool::new(false)),
            signal: None,
            ownership: None,
        }
    }

    #[test]
    fn empty_open_dispatch_does_not_prove_zero_work_and_freezes_uncertainty() {
        let (work, _, _) = fixture();
        assert_eq!(
            work.stop_observation().state(),
            EnforcementRuntimeStopState::Uncertain
        );
        work.close_dispatch();
        assert_eq!(
            work.stop_observation().state(),
            EnforcementRuntimeStopState::Uncertain
        );
    }

    #[test]
    fn closed_unused_enrollment_proves_zero_owned_requests() {
        let (work, phase, _) = fixture();
        work.close_dispatch();
        let stop = work.stop_observation();
        assert_eq!(stop.state(), EnforcementRuntimeStopState::Acknowledged);
        assert!(stop.belongs_to_phase(&phase));
        assert!(work.accepts(&stop));
        assert!(work.register(&dispatch(1)).is_err());
    }

    #[test]
    fn registry_cannot_admit_before_scope_binding_or_retarget_after_binding() {
        let (work, _, _) = fixture();
        assert!(matches!(
            work.register(&dispatch(1)),
            Err(EnforcementFailure::Provenance)
        ));
        work.open_dispatch(&key()).unwrap();
        assert!(
            work.open_dispatch(&RepositoryKey {
                owner: "other".into(),
                name: "repo".into(),
            })
            .is_err()
        );
        let mut other = dispatch(1);
        other.key.owner = "other".into();
        assert!(matches!(
            work.register(&other),
            Err(EnforcementFailure::Provenance)
        ));
        assert!(work.register(&dispatch(1)).is_ok());
    }

    #[test]
    fn github_case_equivalent_scope_keeps_each_request_exact_and_rejects_another_repo() {
        let (work, _, _) = fixture();
        let original = RepositoryKey {
            owner: "TEAM".into(),
            name: "Repo".into(),
        };
        work.open_dispatch(&original).unwrap();
        let first = dispatch(1); // canonical lower-case spelling
        let owned = work.register(&first).unwrap();
        assert!(owned.matches(&first));
        let mut changed_spelling = dispatch(1);
        changed_spelling.started = first.started;
        changed_spelling.deadline = first.deadline;
        changed_spelling.key = original.clone();
        // Matching scope does not let another spelling impersonate this request.
        assert!(!owned.matches(&changed_spelling));
        owned.owner.acknowledge_runner_return();
        let mut other = dispatch(2);
        other.key.name = "actually-another-repository".into();
        assert!(matches!(
            work.register(&other),
            Err(EnforcementFailure::Provenance)
        ));
        assert_eq!(work.work.lock().unwrap().key, Some(original));
    }

    #[test]
    fn sixteen_request_slots_retain_actual_request_identity_and_do_not_expand() {
        let (work, _, _) = fixture();
        work.open_dispatch(&key()).unwrap();
        for sequence in 1..=DISPATCHES {
            let mut dispatch = dispatch(sequence);
            dispatch.request = Request::Detail {
                id: sequence as u64,
            };
            let owned = work.register(&dispatch).unwrap();
            assert!(owned.matches(&dispatch));
            dispatch.request = Request::Readback {
                id: sequence as u64,
            };
            assert!(!owned.matches(&dispatch));
            owned.owner.acknowledge_runner_return();
        }
        assert!(matches!(
            work.register(&dispatch(DISPATCHES + 1)),
            Err(EnforcementFailure::Budget("ownership dispatches"))
        ));
        work.close_dispatch();
        assert_eq!(
            work.stop_observation().state(),
            EnforcementRuntimeStopState::Acknowledged
        );
    }

    #[test]
    fn maximum_cutoff_exists_before_owner_start_and_cannot_be_renewed() {
        let (work, _, _) = fixture();
        work.open_dispatch(&key()).unwrap();
        let dispatch = dispatch(1);
        let owned = work.register(&dispatch).unwrap();
        assert_eq!(
            work.work.lock().unwrap().requests[0]
                .as_ref()
                .unwrap()
                .cutoff,
            dispatch.deadline
        );
        let tighter = dispatch.deadline - Duration::from_secs(1);
        owned.watch.tighten_cutoff(tighter);
        owned
            .watch
            .tighten_cutoff(dispatch.deadline + Duration::from_secs(10));
        assert_eq!(
            work.work.lock().unwrap().requests[0]
                .as_ref()
                .unwrap()
                .cutoff,
            tighter
        );
        owned.owner.acknowledge_runner_return();
    }

    #[test]
    fn first_observation_after_late_owner_ack_keeps_uncertainty() {
        let (work, _, _) = fixture();
        work.open_dispatch(&key()).unwrap();
        let dispatch = dispatch(1);
        let owned = work.register(&dispatch).unwrap();
        owned
            .owner
            .acknowledge_at(dispatch.deadline + Duration::from_nanos(1));
        work.close_dispatch();
        assert_eq!(
            work.stop_observation().state(),
            EnforcementRuntimeStopState::Uncertain
        );
    }

    #[test]
    fn tightening_cutoff_checks_already_recorded_owner_ack_timestamp() {
        let (work, _, _) = fixture();
        work.open_dispatch(&key()).unwrap();
        let dispatch = dispatch(1);
        let owned = work.register(&dispatch).unwrap();
        let at = dispatch.deadline - Duration::from_secs(1);
        owned.owner.acknowledge_at(at);
        owned.watch.tighten_cutoff(at - Duration::from_nanos(1));
        work.close_dispatch();
        assert_eq!(
            work.stop_observation().state(),
            EnforcementRuntimeStopState::Uncertain
        );
    }

    #[test]
    fn frozen_missing_ack_cannot_be_cleared_by_later_real_owner_return() {
        let (work, _, _) = fixture();
        work.open_dispatch(&key()).unwrap();
        let owned = work.register(&dispatch(1)).unwrap();
        work.close_dispatch();
        assert_eq!(
            work.stop_observation().state(),
            EnforcementRuntimeStopState::Uncertain
        );
        assert!(owned.watch.stop_requested());
        owned.owner.acknowledge_runner_return();
        assert_eq!(
            work.stop_observation().state(),
            EnforcementRuntimeStopState::Uncertain
        );
        assert!(work.register(&dispatch(2)).is_err());
    }

    #[test]
    fn abandoned_owner_and_definite_no_owner_start_are_distinct_evidence() {
        for acknowledge in [false, true] {
            let (work, _, _) = fixture();
            work.open_dispatch(&key()).unwrap();
            let owned = work.register(&dispatch(1)).unwrap();
            if acknowledge {
                owned.owner.acknowledge_no_owner_started();
            }
            drop(owned);
            work.close_dispatch();
            assert_eq!(
                work.stop_observation().state(),
                if acknowledge {
                    EnforcementRuntimeStopState::Acknowledged
                } else {
                    EnforcementRuntimeStopState::Uncertain
                },
            );
        }
    }

    #[test]
    fn cleanup_failure_is_uncertain_even_with_a_later_ack() {
        let (work, _, _) = fixture();
        work.open_dispatch(&key()).unwrap();
        let owned = work.register(&dispatch(1)).unwrap();
        owned.owner.cleanup_uncertain();
        owned.owner.acknowledge_runner_return();
        work.close_dispatch();
        assert_eq!(
            work.stop_observation().state(),
            EnforcementRuntimeStopState::Uncertain
        );
    }

    #[test]
    fn stop_proof_binds_phase_control_and_exact_runtime_not_just_outcome() {
        let (work, phase, _) = fixture();
        let (other, other_phase, _) = fixture();
        work.close_dispatch();
        other.close_dispatch();
        let stop = work.stop_observation();
        assert!(stop.belongs_to_phase(&phase));
        assert!(!stop.belongs_to_phase(&other_phase));
        assert!(work.accepts(&stop));
        assert!(!other.accepts(&stop));
    }

    #[test]
    fn invocation_sequence_deadline_and_scope_all_belong_to_the_admitted_request() {
        let (work, _, _) = fixture();
        work.open_dispatch(&key()).unwrap();
        let first = work.register(&dispatch(1)).unwrap();
        first.owner.acknowledge_runner_return();
        for case in 0..4 {
            let mut next = dispatch(2);
            match case {
                0 => next.invocation += 1,
                1 => next.sequence = 1,
                2 => next.deadline = Instant::now() + Duration::from_secs(31),
                3 => next.key.name = "another".into(),
                _ => unreachable!(),
            }
            assert!(matches!(
                work.register(&next),
                Err(EnforcementFailure::Provenance)
            ));
        }
        assert!(work.register(&dispatch(2)).is_ok());
    }

    #[test]
    fn local_cancellation_refuses_before_request_registration() {
        let (work, _, _) = fixture();
        work.open_dispatch(&key()).unwrap();
        let dispatch = dispatch(1);
        dispatch.cancelled.store(true, Ordering::Release);
        assert!(matches!(
            work.register(&dispatch),
            Err(EnforcementFailure::Cancelled)
        ));
        work.close_dispatch();
        assert_eq!(
            work.stop_observation().state(),
            EnforcementRuntimeStopState::Acknowledged
        );
    }

    #[test]
    fn abandoned_runtime_requests_stop_without_renewing_the_installed_cutoff() {
        let (work, _, _) = fixture();
        work.open_dispatch(&key()).unwrap();
        let dispatch = dispatch(1);
        let owned = work.register(&dispatch).unwrap();
        work.abandon();
        assert!(owned.watch.stop_requested());
        assert_eq!(
            work.work.lock().unwrap().requests[0]
                .as_ref()
                .unwrap()
                .cutoff,
            dispatch.deadline,
        );
        owned.owner.acknowledge_runner_return();
        assert_eq!(
            work.stop_observation().state(),
            EnforcementRuntimeStopState::Uncertain
        );
    }

    #[test]
    fn same_phase_different_control_or_runtime_cannot_supply_stop_proof() {
        let (work, phase, control) = fixture();
        let different_control = EnforcementRuntimeEnrollment::from_parts(
            phase.clone(),
            Arc::new(()),
            None,
            Instant::now() + Duration::from_secs(30),
        );
        let different_runtime = EnforcementRuntimeEnrollment::from_parts(
            phase.clone(),
            control,
            None,
            Instant::now() + Duration::from_secs(30),
        );
        work.close_dispatch();
        let stop = work.stop_observation();
        assert!(stop.belongs_to_phase(&phase));
        assert!(!different_control.accepts(&stop));
        assert!(!different_runtime.accepts(&stop));
    }
}

pub(super) struct RequestOwnership {
    pub(super) owner: RequestOwner,
    pub(super) watch: RequestWatch,
}

impl RequestOwnership {
    pub(super) fn matches(&self, dispatch: &Dispatch) -> bool {
        let identity = &self.watch.identity;
        identity.invocation == dispatch.invocation
            && identity.sequence == dispatch.sequence
            && identity.key == dispatch.key
            && identity.request == dispatch.request
            && identity.started == dispatch.started
            && identity.deadline == dispatch.deadline
    }
}

// Only this role travels to the actual owned-runner boundary. Foreground watches
// deliberately have no owner-return/no-work acknowledgement method.
pub(super) struct RequestOwner {
    watch: RequestWatch,
}

impl RequestOwner {
    pub(super) fn acknowledge_runner_return(&self) {
        self.acknowledge_at(Instant::now());
    }

    pub(super) fn acknowledge_no_owner_started(&self) {
        self.acknowledge_at(Instant::now());
    }

    fn acknowledge_at(&self, at: Instant) {
        let mut work = self.watch.work.lock().unwrap();
        let record = work.requests[self.watch.index].as_mut().unwrap();
        if !Arc::ptr_eq(&record.identity, &self.watch.identity) {
            work.uncertain = true;
            return;
        }
        record.acknowledged_at.get_or_insert(at);
        record.check_cutoff(at);
        if record.missed {
            work.uncertain = true;
        }
    }

    pub(super) fn cleanup_uncertain(&self) {
        self.watch.cleanup_uncertain();
    }
}

#[derive(Clone)]
pub(super) struct RequestWatch {
    work: Arc<Mutex<Work>>,
    identity: Arc<RequestIdentity>,
    index: usize,
    stop_requested: Arc<AtomicBool>,
}

impl RequestWatch {
    pub(super) fn acknowledged(&self) -> bool {
        let mut work = self.work.lock().unwrap();
        let record = work.requests[self.index].as_mut().unwrap();
        record.check_cutoff(Instant::now());
        let acknowledged = !record.missed && record.acknowledged_at.is_some();
        if record.missed {
            work.uncertain = true;
        }
        acknowledged
    }

    pub(super) fn stop_requested(&self) -> bool {
        self.stop_requested.load(Ordering::Acquire)
    }

    pub(super) fn tighten_cutoff(&self, until: Instant) {
        let mut work = self.work.lock().unwrap();
        let record = work.requests[self.index].as_mut().unwrap();
        record.cutoff = record.cutoff.min(until);
        // Also checks an ACK published before the foreground supplied a tighter
        // cutoff. Observing it late cannot erase its actual timestamp.
        record.check_cutoff(Instant::now());
        if record.missed {
            work.uncertain = true;
        }
    }

    pub(super) fn cleanup_uncertain(&self) {
        self.stop_requested.store(true, Ordering::Release);
        self.work.lock().unwrap().uncertain = true;
    }
}
