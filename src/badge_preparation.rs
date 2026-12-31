//! Silent, invocation-owned metadata preparation. No prompts or terminal output.
use crate::{
    badge_interrupt::{InterruptSetupFailure, ReadOnlyHelperPhase},
    badge_process::CLEANUP,
    badge_provider::{self, Cancellation, LookupStopObservation, LookupStopState, MetadataOutcome},
    badge_repository::GitHubOrigin,
};
use std::{
    io,
    sync::{Arc, Condvar, Mutex},
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
struct State {
    result: Option<MetadataOutcome>,
    frozen: Option<MetadataOutcome>,
    finished: bool,
    cleanup_until: Option<Instant>,
    abandoned: bool,
}
struct Shared {
    state: Mutex<State>,
    changed: Condvar,
}

pub(crate) struct Preparation {
    cancellation: Cancellation,
    shared: Arc<Shared>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PreparationStatus {
    Pending,
    Complete(MetadataOutcome),
}

#[derive(Debug)]
pub(crate) enum StartFailure {
    Interrupt(InterruptSetupFailure),
    Worker(io::Error),
}

impl Preparation {
    pub(crate) fn start(origin: GitHubOrigin) -> io::Result<Self> {
        Self::start_job(Cancellation::new(), move |control| {
            badge_provider::lookup(&origin, &control)
        })
    }

    /// Enrol the lookup before a worker can possibly dispatch a helper. The
    /// phase retains identity even when thread creation fails.
    pub(crate) fn start_in_phase(
        origin: GitHubOrigin,
        phase: &ReadOnlyHelperPhase<'_>,
    ) -> Result<Self, StartFailure> {
        let cancellation = Cancellation::new();
        phase
            .register_lookup(&cancellation)
            .map_err(StartFailure::Interrupt)?;
        let no_spawn = cancellation.clone();
        Self::start_job(cancellation, move |control| {
            badge_provider::lookup(&origin, &control)
        })
        .map_err(|error| {
            no_spawn.close_dispatch();
            let observation = no_spawn.stop_observation(Instant::now());
            let _ = phase.retain_lookup_stop(&observation);
            StartFailure::Worker(error)
        })
    }

    #[cfg(test)]
    pub(crate) fn start_fixture_in_phase(
        phase: &ReadOnlyHelperPhase<'_>,
        work: impl FnOnce(Cancellation) -> MetadataOutcome + Send + 'static,
    ) -> Result<Self, StartFailure> {
        let cancellation = Cancellation::new();
        phase
            .register_lookup(&cancellation)
            .map_err(StartFailure::Interrupt)?;
        let no_spawn = cancellation.clone();
        Self::start_job(cancellation, work).map_err(|error| {
            no_spawn.close_dispatch();
            let _ = phase.retain_lookup_stop(&no_spawn.stop_observation(Instant::now()));
            StartFailure::Worker(error)
        })
    }

    fn start_job(
        cancellation: Cancellation,
        work: impl FnOnce(Cancellation) -> MetadataOutcome + Send + 'static,
    ) -> io::Result<Self> {
        let shared = Arc::new(Shared {
            state: Mutex::new(State::default()),
            changed: Condvar::new(),
        });
        let worker = shared.clone();
        let control = cancellation.clone();
        thread::Builder::new()
            .name("badge-metadata-preparation".into())
            .spawn(move || {
                let result = work(control.clone());
                control.close_dispatch();
                let mut state = worker.state.lock().unwrap();
                if state.frozen.is_none() && !state.abandoned {
                    state.result = Some(if Instant::now() + CLEANUP >= control.hard_deadline() {
                        MetadataOutcome::Expired
                    } else {
                        control.terminal().unwrap_or(result)
                    });
                }
                state.finished = true;
                worker.changed.notify_all();
            })?;
        Ok(Self {
            cancellation,
            shared,
        })
    }

    pub(crate) fn ready(&self) -> bool {
        matches!(self.status(), PreparationStatus::Complete(_))
    }

    fn observe(&self, state: &mut State) -> PreparationStatus {
        if let Some(result) = state.frozen.as_ref().or(state.result.as_ref()) {
            return PreparationStatus::Complete(result.clone());
        }
        if !state.abandoned && Instant::now() + CLEANUP >= self.cancellation.hard_deadline() {
            state.frozen = Some(MetadataOutcome::Expired);
            return PreparationStatus::Complete(MetadataOutcome::Expired);
        }
        PreparationStatus::Pending
    }

    pub(crate) fn status(&self) -> PreparationStatus {
        self.observe(&mut self.shared.state.lock().unwrap())
    }

    pub(crate) fn wait_for_change(&self) -> PreparationStatus {
        let mut state = self.shared.state.lock().unwrap();
        if self.observe(&mut state) == PreparationStatus::Pending && !state.abandoned {
            let until = self
                .cancellation
                .hard_deadline()
                .checked_sub(CLEANUP)
                .unwrap_or_else(Instant::now);
            let wait =
                Duration::from_millis(20).min(until.saturating_duration_since(Instant::now()));
            // The predicate is checked under the same lock as publication.
            state = self.shared.changed.wait_timeout(state, wait).unwrap().0;
        }
        self.observe(&mut state)
    }

    pub(crate) fn freeze_complete(&self) -> Option<MetadataOutcome> {
        let mut state = self.shared.state.lock().unwrap();
        let PreparationStatus::Complete(result) = self.observe(&mut state) else {
            return None;
        };
        state.frozen.get_or_insert_with(|| result.clone());
        drop(state);
        let _ = self.stop_for_failure();
        Some(result)
    }

    /// Starts the separate five-second budget once, never during earlier input.
    /// The provider reserves cleanup inside this deadline before each child.
    pub(crate) fn begin_foreground_wait(&self) {
        let mut state = self.shared.state.lock().unwrap();
        if self.observe(&mut state) == PreparationStatus::Pending && !state.abandoned {
            self.cancellation.begin_foreground_wait();
        }
    }

    /// Legacy pending-stop adapter; new input flows must use freeze_complete.
    /// Freezes the current result, or a typed expiry/cancellation if still pending.
    /// Late workers cannot replace it. One shared cleanup cutoff bounds repeated
    /// freeze/cancel/drop calls; no unbounded join or renewed cleanup allowance.
    pub(crate) fn freeze(&self) -> MetadataOutcome {
        self.stop(false)
    }
    pub(crate) fn cancel(&self) -> MetadataOutcome {
        self.stop(true)
    }

    fn stop(&self, deliberate: bool) -> MetadataOutcome {
        let mut state = self.shared.state.lock().unwrap();
        if state.frozen.is_none() {
            state.frozen = Some(if deliberate {
                MetadataOutcome::Cancelled
            } else {
                state
                    .result
                    .clone()
                    .or_else(|| self.cancellation.terminal())
                    .unwrap_or(MetadataOutcome::Cancelled)
            });
        }
        let result = state.frozen.clone().expect("frozen under lock");
        drop(state);
        let _ = self.stop_for_failure();
        result
    }

    pub(crate) fn stop_observation(&self) -> Option<LookupStopObservation> {
        self.cancellation.existing_stop_observation()
    }

    /// Close dispatch before signalling stop. Completion/result is deliberately
    /// not used as evidence that every nested owner acknowledged cleanup.
    pub(crate) fn stop_for_failure(&self) -> LookupStopObservation {
        let mut state = self.shared.state.lock().unwrap();
        state.abandoned = true;
        let until = *state.cleanup_until.get_or_insert_with(|| {
            (Instant::now() + CLEANUP).min(self.cancellation.hard_deadline())
        });
        self.cancellation.close_dispatch();
        self.cancellation.cancel();
        loop {
            let observation = self.cancellation.stop_observation(until);
            if observation.state() != LookupStopState::Pending {
                return observation;
            }
            let wait =
                Duration::from_millis(20).min(until.saturating_duration_since(Instant::now()));
            state = self.shared.changed.wait_timeout(state, wait).unwrap().0;
        }
    }
}
impl Drop for Preparation {
    fn drop(&mut self) {
        let _ = self.stop_for_failure();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::badge_provider::Unknown;
    use std::{sync::mpsc, time::Duration};

    fn await_ready(preparation: &Preparation) {
        let until = Instant::now() + Duration::from_secs(1);
        while !preparation.ready() {
            assert!(Instant::now() < until, "preparation did not become ready");
            thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn already_ready_freeze_retains_result_without_wait_or_late_replacement() {
        let preparation = Preparation::start_job(Cancellation::new(), |_| {
            MetadataOutcome::Unknown(Unknown::HttpStatus(404))
        })
        .unwrap();
        await_ready(&preparation);
        let start = Instant::now();
        assert_eq!(
            preparation.freeze(),
            MetadataOutcome::Unknown(Unknown::HttpStatus(404))
        );
        assert!(start.elapsed() < CLEANUP);
        assert_eq!(preparation.freeze(), preparation.cancel());
    }

    #[test]
    fn pending_freeze_is_immutable_and_late_worker_publication_is_ignored() {
        let (started_send, started) = mpsc::sync_channel(1);
        let (release, released) = mpsc::sync_channel(1);
        let preparation = Preparation::start_job(Cancellation::new(), move |_| {
            started_send.send(()).unwrap();
            let _ = released.recv_timeout(Duration::from_secs(1));
            MetadataOutcome::Unknown(Unknown::Identity)
        })
        .unwrap();
        started.recv_timeout(Duration::from_secs(1)).unwrap();
        let start = Instant::now();
        assert_eq!(preparation.freeze(), MetadataOutcome::Cancelled);
        assert!(start.elapsed() < Duration::from_millis(300));
        release.send(()).unwrap();
        let until = Instant::now() + Duration::from_secs(1);
        while !preparation.shared.state.lock().unwrap().finished {
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(preparation.freeze(), MetadataOutcome::Cancelled);
        assert!(preparation.shared.state.lock().unwrap().result.is_none());
    }

    #[test]
    fn lifetime_and_foreground_expiry_remain_distinct_from_deliberate_cancel() {
        for foreground in [None, Some(Duration::from_millis(30))] {
            let control = Cancellation::test_bounds(
                if foreground.is_none() {
                    Duration::from_millis(30)
                } else {
                    Duration::from_secs(1)
                },
                foreground,
            );
            let preparation = Preparation::start_job(control, |control| {
                let until = Instant::now() + Duration::from_secs(1);
                loop {
                    if let Some(result) = control.terminal() {
                        return result;
                    }
                    if Instant::now() >= until {
                        return MetadataOutcome::Unknown(Unknown::Timeout);
                    }
                    thread::sleep(Duration::from_millis(1));
                }
            })
            .unwrap();
            await_ready(&preparation);
            assert_eq!(preparation.freeze(), MetadataOutcome::Expired);
        }
        let preparation = Preparation::start_job(Cancellation::new(), |control| {
            let until = Instant::now() + Duration::from_secs(1);
            while control.terminal().is_none() && Instant::now() < until {
                thread::sleep(Duration::from_millis(1));
            }
            MetadataOutcome::Unknown(Unknown::Timeout)
        })
        .unwrap();
        assert_eq!(preparation.cancel(), MetadataOutcome::Cancelled);
    }

    #[test]
    fn foreground_budget_starts_once_and_does_not_restart_on_repeated_calls() {
        let (release, released) = mpsc::sync_channel(1);
        let preparation = Preparation::start_job(Cancellation::new(), move |_| {
            let _ = released.recv_timeout(Duration::from_secs(1));
            MetadataOutcome::Unknown(Unknown::Json)
        })
        .unwrap();
        let lifetime = preparation.cancellation.hard_deadline();
        preparation.begin_foreground_wait();
        let first = preparation.cancellation.hard_deadline();
        assert!(first < lifetime);
        assert!(first <= Instant::now() + badge_provider::FOREGROUND);
        preparation.begin_foreground_wait();
        assert_eq!(preparation.cancellation.hard_deadline(), first);
        let _ = release.send(());
    }

    #[test]
    fn repeated_cancellation_and_drop_do_not_renew_cleanup_allowance() {
        let (started_send, started) = mpsc::sync_channel(1);
        let (release, released) = mpsc::sync_channel(1);
        let preparation = Preparation::start_job(Cancellation::new(), move |_| {
            started_send.send(()).unwrap();
            let _ = released.recv_timeout(Duration::from_secs(1));
            MetadataOutcome::Unknown(Unknown::Transport)
        })
        .unwrap();
        started.recv_timeout(Duration::from_secs(1)).unwrap();
        assert_eq!(preparation.cancel(), MetadataOutcome::Cancelled);
        let cutoff = preparation.shared.state.lock().unwrap().cleanup_until;
        assert_eq!(preparation.cancel(), MetadataOutcome::Cancelled);
        assert_eq!(
            preparation.shared.state.lock().unwrap().cleanup_until,
            cutoff
        );
        release.send(()).unwrap();
        let start = Instant::now();
        drop(preparation);
        assert!(start.elapsed() < CLEANUP);
    }

    #[test]
    fn drop_cancels_worker_without_input_rendering_or_unbounded_join() {
        let (finished_send, finished) = mpsc::sync_channel(1);
        let preparation = Preparation::start_job(Cancellation::new(), move |control| {
            let until = Instant::now() + Duration::from_secs(1);
            while control.terminal().is_none() && Instant::now() < until {
                thread::sleep(Duration::from_millis(1));
            }
            let _ = finished_send.send(());
            MetadataOutcome::Cancelled
        })
        .unwrap();
        drop(preparation);
        finished.recv_timeout(Duration::from_secs(1)).unwrap();
    }

    #[test]
    fn pending_freeze_complete_has_no_stop_or_publication_side_effect() {
        let (release, released) = mpsc::sync_channel(1);
        let preparation = Preparation::start_job(Cancellation::new(), move |_| {
            released.recv_timeout(Duration::from_secs(1)).unwrap();
            MetadataOutcome::Unknown(Unknown::Json)
        })
        .unwrap();
        assert_eq!(preparation.freeze_complete(), None);
        assert!(preparation.stop_observation().is_none());
        assert!(preparation.shared.state.lock().unwrap().frozen.is_none());
        release.send(()).unwrap();
        await_ready(&preparation);
        assert_eq!(
            preparation.freeze_complete(),
            Some(MetadataOutcome::Unknown(Unknown::Json))
        );
    }

    #[test]
    fn completed_result_remains_usable_after_deadline_without_new_wait() {
        let control = Cancellation::test_bounds(Duration::from_secs(1), None);
        let preparation =
            Preparation::start_job(control, |_| MetadataOutcome::Unknown(Unknown::Json)).unwrap();
        await_ready(&preparation);
        // Private deterministic deadline control; no production override.
        preparation.cancellation.expire_fixture();
        preparation.begin_foreground_wait();
        assert_eq!(
            preparation.status(),
            PreparationStatus::Complete(MetadataOutcome::Unknown(Unknown::Json))
        );
        assert_eq!(
            preparation.freeze_complete(),
            Some(MetadataOutcome::Unknown(Unknown::Json))
        );
    }

    #[test]
    fn cancel_supersedes_published_but_unfrozen_completion() {
        let preparation = Preparation::start_job(Cancellation::new(), |_| {
            MetadataOutcome::Unknown(Unknown::Json)
        })
        .unwrap();
        await_ready(&preparation);
        assert_eq!(preparation.cancel(), MetadataOutcome::Cancelled);
        assert_eq!(
            preparation.freeze_complete(),
            Some(MetadataOutcome::Cancelled)
        );
    }

    #[test]
    fn completed_freeze_wins_later_cancel() {
        let preparation = Preparation::start_job(Cancellation::new(), |_| {
            MetadataOutcome::Unknown(Unknown::Json)
        })
        .unwrap();
        await_ready(&preparation);
        let result = preparation.freeze_complete().unwrap();
        assert_eq!(preparation.cancel(), result);
    }

    #[test]
    fn spurious_wake_never_manufactures_cancellation() {
        let (release, released) = mpsc::sync_channel(1);
        let preparation = Preparation::start_job(Cancellation::new(), move |_| {
            let _ = released.recv_timeout(Duration::from_secs(1));
            MetadataOutcome::Unknown(Unknown::Json)
        })
        .unwrap();
        preparation.shared.changed.notify_all();
        assert_eq!(preparation.wait_for_change(), PreparationStatus::Pending);
        assert!(preparation.shared.state.lock().unwrap().frozen.is_none());
        release.send(()).unwrap();
    }

    #[test]
    fn failure_stop_retains_primary_state_without_user_cancel_metadata() {
        let (release, released) = mpsc::sync_channel(1);
        let preparation = Preparation::start_job(Cancellation::new(), move |_| {
            let _ = released.recv_timeout(Duration::from_secs(1));
            MetadataOutcome::Unknown(Unknown::Json)
        })
        .unwrap();
        assert_eq!(
            preparation.stop_for_failure().state(),
            LookupStopState::Acknowledged
        );
        assert!(preparation.shared.state.lock().unwrap().frozen.is_none());
        assert!(preparation.shared.state.lock().unwrap().abandoned);
        release.send(()).unwrap();
    }

    #[test]
    fn preparation_stop_evidence_is_lookup_bound() {
        let a = Preparation::start_job(Cancellation::new(), |_| {
            MetadataOutcome::Unknown(Unknown::Json)
        })
        .unwrap();
        let b = Preparation::start_job(Cancellation::new(), |_| {
            MetadataOutcome::Unknown(Unknown::Json)
        })
        .unwrap();
        let observation = a.stop_for_failure();
        assert!(observation.belongs_to(&a.cancellation));
        assert!(!observation.belongs_to(&b.cancellation));
    }

    #[test]
    fn publication_after_stop_boundary_is_expired_not_newly_usable() {
        let control = Cancellation::test_bounds(Duration::ZERO, None);
        let preparation =
            Preparation::start_job(control, |_| MetadataOutcome::Unknown(Unknown::Json)).unwrap();
        await_ready(&preparation);
        assert_eq!(
            preparation.freeze_complete(),
            Some(MetadataOutcome::Expired)
        );
    }

    #[test]
    fn worker_result_and_finish_do_not_acknowledge_nested_owner() {
        let preparation = Preparation::start_job(Cancellation::new(), |control| {
            badge_provider::fixture_outcome_without_ack(&control)
        })
        .unwrap();
        await_ready(&preparation);
        assert_eq!(
            preparation.freeze_complete(),
            Some(MetadataOutcome::Unknown(Unknown::Transport))
        );
        assert!(preparation.shared.state.lock().unwrap().finished);
        assert_eq!(
            preparation.stop_observation().unwrap().state(),
            LookupStopState::Uncertain
        );
        assert_eq!(
            preparation.stop_for_failure().state(),
            LookupStopState::Uncertain
        );
    }
}
