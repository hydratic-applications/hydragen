//! Inactive explicit-install input: read-only preparation, native wait and
//! scoped consent. No executor, init, handoff, enforcement or availability gate.
use super::{
    GuidedSession, Mode,
    foreground_wait::{
        RawMode, TerminalAction, TerminalCleanupFailures, TerminalFailure, WaitIndicator, WaitLabel,
    },
};
use crate::{
    badge_install::{
        self, ExplicitPreparation, ExplicitPublicFallbackAuthority as Fallback,
        ExplicitReadmeChoice as Readme, PreflightError, PreflightRefusal,
    },
    badge_interrupt::{
        InterruptDisposition, InterruptSetupFailure, InvocationInterruptOwner, ReadOnlyHelperPhase,
    },
    badge_preparation::{Preparation, PreparationStatus, StartFailure},
    badge_provider::{LookupStopObservation, LookupStopState, MetadataOutcome},
    badge_repository::{self, CancellableOriginError, GitHubOrigin},
    presentation::{InvocationOutput, Presentation},
};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use hydragen::{badges::install, layer_manifest::LayerManifestDiscovery};
use std::{
    io::{self, Write},
    path::Path,
    time::Duration,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExplicitInteractionPolicy {
    Native,
    Disabled,
}
impl ExplicitInteractionPolicy {
    pub(crate) fn detect(non_interactive: bool) -> Self {
        Self::from_mode(Mode::detect(false, non_interactive))
    }
    fn from_mode(mode: Mode) -> Self {
        if mode == Mode::Guided {
            Self::Native
        } else {
            Self::Disabled
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Consent {
    PublicFallback,
    ManualInsertion,
    Placement,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CancelSource {
    Escape,
    ControlC,
    OsSignal,
    NativeControl,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    Opening,
    Disclosure,
    Choice,
    EnterRawMode,
    Indicator,
    Poll,
    Read,
    Clear,
    Restore,
    Feedback,
}
#[derive(Debug)]
pub(crate) enum InputCause {
    Cancelled(CancelSource),
    Declined(Consent),
    InteractionRequired(Consent),
    Interrupt(InterruptSetupFailure),
    Origin(CancellableOriginError),
    Start(StartFailure),
    Preflight(PreflightError),
    Terminal { stage: Stage, source: io::Error },
    CleanupUncertain,
    UnexpectedPreparationStop,
    InvalidTransition,
}

#[derive(Debug)]
pub(super) struct WorkFailure {
    cause: InputCause,
    cleanup: TerminalCleanupFailures,
    cancel_input: Option<io::Error>,
}
impl WorkFailure {
    pub(super) fn cause_ref(&self) -> &InputCause {
        &self.cause
    }
    pub(super) fn terminal_cleanup_failed(&self) -> bool {
        !self.cleanup.is_empty()
    }
    pub(super) fn terminal_cleanup(&self) -> &TerminalCleanupFailures {
        &self.cleanup
    }
    pub(super) fn cancellation_input_error(&self) -> Option<&io::Error> {
        self.cancel_input.as_ref()
    }
}
impl WorkFailure {
    fn cause(cause: InputCause) -> Self {
        Self {
            cause,
            cleanup: Default::default(),
            cancel_input: None,
        }
    }
    fn terminal(stage: Stage, source: io::Error) -> Self {
        Self::cause(InputCause::Terminal { stage, source })
    }
}
impl From<TerminalFailure> for WorkFailure {
    fn from(value: TerminalFailure) -> Self {
        let stage = match value.primary.action {
            TerminalAction::EnterRawMode => Stage::EnterRawMode,
            TerminalAction::StartIndicator => Stage::Indicator,
            TerminalAction::PollInput => Stage::Poll,
            TerminalAction::ReadInput => Stage::Read,
            TerminalAction::ClearIndicator => Stage::Clear,
            TerminalAction::RestoreTerminal => Stage::Restore,
            _ => Stage::Disclosure,
        };
        Self {
            cause: InputCause::Terminal {
                stage,
                source: value.primary.source,
            },
            cleanup: value.cleanup,
            cancel_input: None,
        }
    }
}

#[derive(Debug)]
pub(crate) struct MetadataWaitCompletion {
    pub(crate) outcome: MetadataOutcome,
    pub(crate) stop: LookupStopObservation,
}
#[derive(Debug)]
pub(crate) struct MetadataWaitFailure {
    work: WorkFailure,
    stop: LookupStopObservation,
}
impl MetadataWaitFailure {
    pub(crate) fn cause(&self) -> &InputCause {
        &self.work.cause
    }
    pub(crate) fn stop(&self) -> &LookupStopObservation {
        &self.stop
    }
    pub(crate) fn terminal_cleanup_failed(&self) -> bool {
        !self.work.cleanup.is_empty()
    }
    pub(super) fn terminal_cleanup(&self) -> &TerminalCleanupFailures {
        &self.work.cleanup
    }
}

/// Shared with later guided-init work. Does not own/install a GuidedSession,
/// change the theme, finish a helper phase, ask questions or report completion.
pub(crate) fn wait_for_metadata(
    preparation: &Preparation,
    owner: &InvocationInterruptOwner,
    interaction: ExplicitInteractionPolicy,
    presentation: Presentation,
    output: &InvocationOutput,
) -> Result<MetadataWaitCompletion, MetadataWaitFailure> {
    let result = (|| {
        check_signal(owner)?;
        if preparation.status() == PreparationStatus::Pending {
            preparation.begin_foreground_wait();
        }
        if preparation.status() == PreparationStatus::Pending {
            if interaction == ExplicitInteractionPolicy::Native {
                native_wait(preparation, owner, presentation, output)?;
            } else {
                while preparation.status() == PreparationStatus::Pending {
                    check_signal(owner)?;
                    let _ = preparation.wait_for_change();
                }
            }
        }
        check_signal(owner)?;
        preparation
            .freeze_complete()
            .ok_or_else(|| WorkFailure::cause(InputCause::UnexpectedPreparationStop))
    })();
    match result {
        Ok(outcome) => Ok(MetadataWaitCompletion {
            outcome,
            stop: preparation
                .stop_observation()
                .unwrap_or_else(|| preparation.stop_for_failure()),
        }),
        Err(work) => {
            let stop = if matches!(work.cause, InputCause::Cancelled(_)) {
                let _ = preparation.cancel();
                preparation
                    .stop_observation()
                    .unwrap_or_else(|| preparation.stop_for_failure())
            } else {
                preparation.stop_for_failure()
            };
            Err(MetadataWaitFailure { work, stop })
        }
    }
}

fn check_signal(owner: &InvocationInterruptOwner) -> Result<(), WorkFailure> {
    if owner.signal_requested() {
        Err(WorkFailure::cause(InputCause::Cancelled(
            CancelSource::OsSignal,
        )))
    } else {
        Ok(())
    }
}

fn native_wait(
    preparation: &Preparation,
    owner: &InvocationInterruptOwner,
    presentation: Presentation,
    output: &InvocationOutput,
) -> Result<(), WorkFailure> {
    // Recheck at each ownership boundary. No terminal work for a ready result.
    check_signal(owner)?;
    if preparation.status() != PreparationStatus::Pending {
        return Ok(());
    }
    let mut raw = RawMode::enter_preserving().map_err(WorkFailure::from)?;
    let mut result = (|| {
        check_signal(owner)?;
        let pending = preparation.status() == PreparationStatus::Pending;
        if pending {
            output
                .begin(&mut io::stderr().lock())
                .map_err(|e| WorkFailure::terminal(Stage::Opening, e))?;
        }
        let mut indicator =
            WaitIndicator::start_preserving(WaitLabel::BadgeMetadata, pending, presentation.basic)
                .map_err(WorkFailure::from)?;
        #[cfg(test)]
        if pending {
            observe(TestAction::WaitStarted);
        }
        let mut result = (|| {
            while preparation.status() == PreparationStatus::Pending {
                check_signal(owner)?;
                if poll_events(Duration::from_millis(20))
                    .map_err(|e| WorkFailure::terminal(Stage::Poll, e))?
                {
                    let event = event::read().map_err(|e| WorkFailure::terminal(Stage::Read, e))?;
                    #[cfg(test)]
                    if matches!(&event, Event::Key(key) if key.code == KeyCode::Enter) {
                        observe(TestAction::WaitEnter);
                    }
                    // Consume only observed events. No purge or race-free handover.
                    if let Event::Key(key) = event
                        && key.kind != KeyEventKind::Release
                    {
                        if key.code == KeyCode::Esc {
                            return Err(WorkFailure::cause(InputCause::Cancelled(
                                CancelSource::Escape,
                            )));
                        }
                        if matches!(key.code, KeyCode::Char('c' | 'C'))
                            && key.modifiers.contains(KeyModifiers::CONTROL)
                        {
                            return Err(WorkFailure::cause(InputCause::Cancelled(
                                CancelSource::ControlC,
                            )));
                        }
                    }
                }
            }
            check_signal(owner)
        })();
        if result.is_err() {
            // Stop before restoring the terminal; no renewed cleanup allowance.
            if matches!(&result, Err(work) if matches!(work.cause, InputCause::Cancelled(_))) {
                let _ = preparation.cancel();
            } else {
                let _ = preparation.stop_for_failure();
            }
        }
        if let Err(error) = indicator.clear() {
            add_cleanup(&mut result, Stage::Clear, error);
        }
        result
    })();
    if let Err(error) = raw.restore() {
        add_cleanup(&mut result, Stage::Restore, error);
    }
    result
}

fn add_cleanup(result: &mut Result<(), WorkFailure>, stage: Stage, error: io::Error) {
    match result {
        Ok(()) => *result = Err(WorkFailure::terminal(stage, error)),
        Err(work) => match stage {
            Stage::Clear => work.cleanup.indicator_clear = Some(error),
            Stage::Restore => work.cleanup.terminal_restore = Some(error),
            _ => unreachable!(),
        },
    }
}

fn poll_events(timeout: Duration) -> io::Result<bool> {
    #[cfg(test)]
    if let Some(result) =
        TEST_POLL.with(|slot| slot.borrow_mut().as_mut().map(|poll| poll(timeout)))
    {
        return result;
    }
    event::poll(timeout)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct UsedExplicitDecisions {
    pub(crate) public_fallback: Fallback,
    pub(crate) readme: Readme,
    pub(crate) tried_then_manual: bool,
}
impl UsedExplicitDecisions {
    fn automatic() -> Self {
        Self {
            public_fallback: Fallback::NotGranted,
            readme: Readme::AutomaticOnly,
            tried_then_manual: false,
        }
    }
    fn grant_fallback(&mut self) -> Result<(), WorkFailure> {
        if self.public_fallback != Fallback::NotGranted {
            return Err(WorkFailure::cause(InputCause::InvalidTransition));
        }
        self.public_fallback = Fallback::GrantedForUnavailableDefaultRef;
        Ok(())
    }
    fn choose_readme(&mut self, choice: Readme) -> Result<(), WorkFailure> {
        match (self.readme, choice) {
            (Readme::AutomaticOnly, Readme::ManualHandoff | Readme::TryAddingAnyway) => {}
            (Readme::TryAddingAnyway, Readme::ManualHandoff) if !self.tried_then_manual => {
                self.tried_then_manual = true;
            }
            _ => return Err(WorkFailure::cause(InputCause::InvalidTransition)),
        }
        self.readme = choice;
        Ok(())
    }
}

pub(crate) struct PreparedExplicitInput<'inv> {
    prepared: badge_install::PreparedExplicit,
    decisions: UsedExplicitDecisions,
    discoveries: Vec<LayerManifestDiscovery>,
    session: Option<GuidedSession>,
    owner: &'inv InvocationInterruptOwner,
    interaction: ExplicitInteractionPolicy,
    intent: install::RequireCheck,
}
pub(crate) struct ExplicitInputParts<'inv> {
    // Keep plan, disclosure and identity together in the existing opaque carrier.
    // 14C1 consumes this directly with its RetainedContext.
    pub(crate) prepared: badge_install::PreparedExplicit,
    pub(crate) used_decisions: UsedExplicitDecisions,
    pub(crate) discoveries: Vec<LayerManifestDiscovery>,
    pub(crate) session: Option<GuidedSession>,
    pub(crate) owner: &'inv InvocationInterruptOwner,
    pub(crate) interaction: ExplicitInteractionPolicy,
    pub(crate) intent: install::RequireCheck,
}
impl ExplicitInputParts<'_> {
    pub(crate) fn disclosure(&self) -> &badge_install::Disclosure {
        self.prepared.disclosure()
    }
    pub(crate) fn original_repository(&self) -> &badge_install::OriginalRepositoryIdentity {
        self.prepared.original_repository()
    }
}
impl<'inv> PreparedExplicitInput<'inv> {
    pub(crate) fn disclosure(&self) -> &badge_install::Disclosure {
        self.prepared.disclosure()
    }
    pub(crate) fn original_repository(&self) -> &badge_install::OriginalRepositoryIdentity {
        self.prepared.original_repository()
    }
    pub(crate) fn used_decisions(&self) -> &UsedExplicitDecisions {
        &self.decisions
    }
    pub(crate) fn into_parts(self) -> ExplicitInputParts<'inv> {
        ExplicitInputParts {
            prepared: self.prepared,
            used_decisions: self.decisions,
            discoveries: self.discoveries,
            session: self.session,
            owner: self.owner,
            interaction: self.interaction,
            intent: self.intent,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CancelDelivery {
    NotAttempted,
    Delivered,
    Failed,
}
pub(crate) struct ExplicitInputFailure<'inv> {
    owner: &'inv InvocationInterruptOwner,
    cause: InputCause,
    cleanup: TerminalCleanupFailures,
    helper: Option<InterruptDisposition>,
    discoveries: Vec<LayerManifestDiscovery>,
    session: Option<GuidedSession>,
    cancellation_delivery: CancelDelivery,
    cancel_input: Option<io::Error>,
}
/// Detached failure facts. The invocation owner remains with the command through
/// reporting, while the actual cause, session and cleanup evidence move intact.
pub(crate) struct OwnedExplicitInputFailure {
    pub(crate) cause: InputCause,
    pub(crate) helper: Option<InterruptDisposition>,
    pub(crate) discoveries: Vec<LayerManifestDiscovery>,
    pub(crate) session: Option<GuidedSession>,
    pub(crate) cancellation_delivery: CancelDelivery,
    pub(crate) cancel_input: Option<io::Error>,
    pub(crate) indicator_clear: Option<io::Error>,
    pub(crate) terminal_restore: Option<io::Error>,
    pub(crate) cancellation_feedback: Option<io::Error>,
}
impl OwnedExplicitInputFailure {
    pub(crate) fn is_reported_cancellation(&self) -> bool {
        matches!(self.cause, InputCause::Cancelled(_))
            && self.indicator_clear.is_none()
            && self.terminal_restore.is_none()
            && self.cancellation_feedback.is_none()
            && !matches!(
                self.helper,
                Some(InterruptDisposition::Uncertain | InterruptDisposition::ForeignEvidence)
            )
            && self.cancellation_delivery == CancelDelivery::Delivered
    }
}
impl ExplicitInputFailure<'_> {
    pub(crate) fn into_owned(self) -> OwnedExplicitInputFailure {
        OwnedExplicitInputFailure {
            cause: self.cause,
            helper: self.helper,
            discoveries: self.discoveries,
            session: self.session,
            cancellation_delivery: self.cancellation_delivery,
            cancel_input: self.cancel_input,
            indicator_clear: self.cleanup.indicator_clear,
            terminal_restore: self.cleanup.terminal_restore,
            cancellation_feedback: self.cleanup.cancellation_feedback,
        }
    }
    pub(crate) fn cause(&self) -> &InputCause {
        &self.cause
    }
    pub(crate) fn helper_disposition(&self) -> Option<InterruptDisposition> {
        self.helper
    }
    pub(crate) fn discoveries(&self) -> &[LayerManifestDiscovery] {
        &self.discoveries
    }
    pub(crate) fn owner(&self) -> &InvocationInterruptOwner {
        self.owner
    }
    pub(crate) fn terminal_cleanup_failed(&self) -> bool {
        !self.cleanup.is_empty()
    }
    pub(crate) fn cancellation_delivery(&self) -> CancelDelivery {
        self.cancellation_delivery
    }
    pub(crate) fn cancellation_input_error(&self) -> Option<&io::Error> {
        self.cancel_input.as_ref()
    }
    pub(crate) fn indicator_clear_error(&self) -> Option<&io::Error> {
        self.cleanup.indicator_clear.as_ref()
    }
    pub(crate) fn terminal_restore_error(&self) -> Option<&io::Error> {
        self.cleanup.terminal_restore.as_ref()
    }
    pub(crate) fn cancellation_feedback_error(&self) -> Option<&io::Error> {
        self.cleanup.cancellation_feedback.as_ref()
    }
    pub(crate) fn is_reported_cancellation(&self) -> bool {
        matches!(self.cause, InputCause::Cancelled(_))
            && self.cleanup.is_empty()
            && !matches!(
                self.helper,
                Some(InterruptDisposition::Uncertain | InterruptDisposition::ForeignEvidence)
            )
            && self.cancellation_delivery == CancelDelivery::Delivered
    }
}

pub(crate) fn prepare_explicit_input<'inv>(
    root: &Path,
    request: badge_install::ExplicitRequest<'_>,
    owner: &'inv InvocationInterruptOwner,
    interaction: ExplicitInteractionPolicy,
    presentation: Presentation,
    output: &InvocationOutput,
) -> Result<PreparedExplicitInput<'inv>, ExplicitInputFailure<'inv>> {
    prepare_using(
        root,
        request,
        owner,
        interaction,
        presentation,
        output,
        badge_repository::inspect_cancellable,
        Preparation::start_in_phase,
    )
}

/// Exact combined-command test driver supplier boundary; absent from production.
/// It retains actual phase enrolment, native consent and aggregate preparation.
#[cfg(test)]
pub(crate) fn prepare_command_fixture<'inv>(
    root: &Path,
    request: badge_install::ExplicitRequest<'_>,
    owner: &'inv InvocationInterruptOwner,
    interaction: ExplicitInteractionPolicy,
    presentation: Presentation,
    output: &InvocationOutput,
    metadata: MetadataOutcome,
) -> Result<PreparedExplicitInput<'inv>, ExplicitInputFailure<'inv>> {
    prepare_using(
        root,
        request,
        owner,
        interaction,
        presentation,
        output,
        |_, _| {
            Ok(
                badge_repository::fixture_origin(b"https://github.com/team/repo.git\n")
                    .expect("fixed fixture origin"),
            )
        },
        |_, phase| Preparation::start_fixture_in_phase(phase, move |_| metadata),
    )
}

// Fixed production suppliers above; tests substitute read-only fixtures. No
// provider abstraction, release switch or replacement acceptance rules.
fn prepare_using<'inv>(
    root: &Path,
    request: badge_install::ExplicitRequest<'_>,
    owner: &'inv InvocationInterruptOwner,
    interaction: ExplicitInteractionPolicy,
    presentation: Presentation,
    output: &InvocationOutput,
    inspect_origin: impl FnOnce(
        &Path,
        &ReadOnlyHelperPhase<'_>,
    ) -> Result<GitHubOrigin, CancellableOriginError>,
    start: impl FnOnce(GitHubOrigin, &ReadOnlyHelperPhase<'_>) -> Result<Preparation, StartFailure>,
) -> Result<PreparedExplicitInput<'inv>, ExplicitInputFailure<'inv>> {
    let mut discoveries = Vec::new();
    let mut session = None;
    let mut helper = None;
    let result = (|| {
        check_signal(owner)?;
        let phase = owner
            .begin_read_only_helpers()
            .map_err(|cause| WorkFailure::cause(InputCause::Interrupt(cause)))?;
        let work = (|| {
            let origin = inspect_origin(root, &phase).map_err(|cause| {
                if matches!(cause, CancellableOriginError::Cancelled) && owner.signal_requested() {
                    WorkFailure::cause(InputCause::Cancelled(CancelSource::OsSignal))
                } else {
                    WorkFailure::cause(InputCause::Origin(cause))
                }
            })?;
            check_signal(owner)?;
            let local = badge_install::inspect_explicit_local_with(
                root,
                |_| Ok(origin),
                badge_install::inspect_existing_layer,
            );
            discoveries.extend(local.discoveries);
            let local = local
                .result
                .map_err(|e| WorkFailure::cause(InputCause::Preflight(e)))?;
            check_signal(owner)?;
            let preparation = start(local.origin().clone(), &phase)
                .map_err(|e| WorkFailure::cause(InputCause::Start(e)))?;
            let completed =
                wait_for_metadata(&preparation, owner, interaction, presentation, output);
            let (outcome, stop) = match completed {
                Ok(completed) => (Ok(completed.outcome), completed.stop),
                Err(failure) => (Err(failure.work), failure.stop),
            };
            let retained = phase.retain_lookup_stop(&stop);
            let outcome = outcome?;
            if retained.is_err() {
                return Err(WorkFailure::cause(InputCause::CleanupUncertain));
            }
            if outcome == MetadataOutcome::Cancelled {
                return Err(WorkFailure::cause(InputCause::UnexpectedPreparationStop));
            }
            let context = local
                .complete_metadata(outcome)
                .map_err(|e| WorkFailure::cause(InputCause::Preflight(e)))?;
            if stop.state() != LookupStopState::Acknowledged {
                return Err(WorkFailure::cause(InputCause::CleanupUncertain));
            }
            Ok(context)
        })();
        let stopped = phase.stop_observation();
        let disposition = phase.finish_after_stop(stopped);
        helper = Some(disposition);
        let context = work?;
        if matches!(
            disposition,
            InterruptDisposition::Uncertain | InterruptDisposition::ForeignEvidence
        ) {
            return Err(WorkFailure::cause(InputCause::CleanupUncertain));
        }
        check_signal(owner)?;
        let mut decisions = UsedExplicitDecisions::automatic();
        for _ in 0..4 {
            check_signal(owner)?;
            #[cfg(test)]
            observe(TestAction::Preparing);
            let prepared = badge_install::prepare_explicit(
                badge_install::ExplicitRequest {
                    release: request.release,
                    require_check: request.require_check,
                },
                context
                    .automatic_choices()
                    .with_public_fallback_authority(decisions.public_fallback)
                    .with_readme_choice(decisions.readme),
            );
            discoveries.extend(prepared.discoveries);
            let prepared = prepared
                .result
                .map_err(|e| WorkFailure::cause(InputCause::Preflight(e)))?;
            check_signal(owner)?;
            match prepared {
                ExplicitPreparation::Ready(prepared) => return Ok((prepared, decisions)),
                ExplicitPreparation::NeedsPublicFallback { .. } => {
                    if decisions.public_fallback != Fallback::NotGranted {
                        return Err(WorkFailure::cause(InputCause::InvalidTransition));
                    }
                    let session = ensure_session(
                        &mut session,
                        interaction,
                        Consent::PublicFallback,
                        presentation,
                        output,
                    )?;
                    if !public_fallback_control(session, owner)? {
                        return Err(WorkFailure::cause(InputCause::Declined(
                            Consent::PublicFallback,
                        )));
                    }
                    decisions.grant_fallback()?;
                }
                ExplicitPreparation::NeedsReadmeDecision { handoff } => {
                    let retry_manual =
                        decisions.readme == Readme::TryAddingAnyway && !decisions.tried_then_manual;
                    if decisions.readme != Readme::AutomaticOnly && !retry_manual {
                        return Err(WorkFailure::cause(InputCause::InvalidTransition));
                    }
                    let kind = if handoff.try_offer().is_some() && !retry_manual {
                        Consent::Placement
                    } else {
                        Consent::ManualInsertion
                    };
                    let session =
                        ensure_session(&mut session, interaction, kind, presentation, output)?;
                    let choice = readme_control(session, owner, handoff.try_offer(), retry_manual)?
                        .ok_or_else(|| {
                            WorkFailure::cause(InputCause::Declined(Consent::ManualInsertion))
                        })?;
                    decisions.choose_readme(choice)?;
                }
            }
        }
        Err(WorkFailure::cause(InputCause::InvalidTransition))
    })();
    match result {
        Ok((prepared, decisions)) => Ok(PreparedExplicitInput {
            prepared,
            decisions,
            discoveries,
            session,
            owner,
            interaction,
            intent: request.require_check,
        }),
        Err(work) => {
            let mut failure = ExplicitInputFailure {
                owner,
                cause: work.cause,
                cleanup: work.cleanup,
                helper,
                discoveries,
                session,
                cancellation_delivery: CancelDelivery::NotAttempted,
                cancel_input: work.cancel_input,
            };
            if matches!(failure.cause, InputCause::Cancelled(_)) {
                let message = "Support badge setup cancelled. Hydragen did not change any files.";
                let result = (|| {
                    output.begin(&mut io::stderr().lock())?;
                    #[cfg(test)]
                    output_fault(Stage::Feedback)?;
                    if failure.session.is_some() {
                        cliclack::outro_cancel(message)?;
                    } else {
                        writeln!(io::stderr().lock(), "{message}")?;
                    }
                    io::stderr().lock().flush()
                })();
                match result {
                    Ok(()) => failure.cancellation_delivery = CancelDelivery::Delivered,
                    Err(error) => {
                        failure.cancellation_delivery = CancelDelivery::Failed;
                        failure.cleanup.cancellation_feedback = Some(error);
                    }
                }
            }
            Err(failure)
        }
    }
}

fn ensure_session<'a>(
    slot: &'a mut Option<GuidedSession>,
    policy: ExplicitInteractionPolicy,
    kind: Consent,
    presentation: Presentation,
    output: &InvocationOutput,
) -> Result<&'a mut GuidedSession, WorkFailure> {
    if policy == ExplicitInteractionPolicy::Disabled {
        return Err(WorkFailure::cause(InputCause::InteractionRequired(kind)));
    }
    if slot.is_none() {
        *slot = Some(GuidedSession::install_with(presentation, output));
        super::open_guided("Install the support badge", output)
            .map_err(|e| WorkFailure::terminal(Stage::Opening, e))?;
    }
    Ok(slot.as_mut().unwrap())
}

fn explain(session: &GuidedSession, message: &str) -> Result<(), WorkFailure> {
    #[cfg(test)]
    output_fault(Stage::Disclosure).map_err(|e| WorkFailure::terminal(Stage::Disclosure, e))?;
    session
        .invocation
        .begin(&mut io::stderr().lock())
        .and_then(|()| cliclack::log::info(message))
        .and_then(|()| io::stderr().lock().flush())
        .map_err(|e| WorkFailure::terminal(Stage::Disclosure, e))
}

/// Shared native controls borrow the caller's existing session. They know
/// neither existing/prospective layer context nor grants, and perform no work.
pub(super) fn public_fallback_control(
    session: &mut GuidedSession,
    owner: &InvocationInterruptOwner,
) -> Result<bool, WorkFailure> {
    check_signal(owner)?;
    explain(
        session,
        "A usable public default ref is unavailable. Stored-text fallback adds a read-only consistency workflow. The requirement, icon, and style are sent to Shields when the badge is requested; private source and credentials are not. Run hydragen repo refresh badge after declaration changes; the checker detects stale text but does not correct it.",
    )?;
    confirm(
        session,
        owner,
        Consent::PublicFallback,
        "Use the stored-text badge and consistency workflow?",
    )
}

pub(super) fn readme_control(
    session: &mut GuidedSession,
    owner: &InvocationInterruptOwner,
    offer: Option<&hydragen::badges::placement::TryOffer>,
    after_try: bool,
) -> Result<Option<Readme>, WorkFailure> {
    check_signal(owner)?;
    if offer.is_some() && !after_try {
        explain(
            session,
            "Automatic README placement needs your choice. Try adds a standalone badge before the opening quotation and may create a duplicate. Manual insertion leaves the README for you to edit after managed setup. Neither choice bypasses file safety checks.",
        )?;
        placement(session, owner).map(Some)
    } else {
        explain(
            session,
            if after_try {
                "The supported best-effort insertion is unavailable. Manual insertion needs fresh approval: managed setup would run first, then you would add the badge to the README. Hydragen has not changed any files."
            } else {
                "The README needs manual insertion. Managed setup would run first, then you would add the exact badge snippet to the README. Hydragen has not changed any files."
            },
        )?;
        confirm(
            session,
            owner,
            Consent::ManualInsertion,
            "Continue with manual README insertion?",
        )
        .map(|yes| yes.then_some(Readme::ManualHandoff))
    }
}
fn begin_choice(session: &mut GuidedSession, kind: Consent) {
    session.begin_handoff_control();
    #[cfg(test)]
    observe(TestAction::Choice(kind));
    #[cfg(not(test))]
    let _ = kind;
}
fn native_value<T>(session: &GuidedSession, result: io::Result<T>) -> Result<T, WorkFailure> {
    result.map_err(|source| {
        if session.handoff_cancel_observed()
            && source.kind() == io::ErrorKind::Interrupted
            && source.raw_os_error().is_none()
            && source.get_ref().is_none()
        {
            WorkFailure {
                cause: InputCause::Cancelled(CancelSource::NativeControl),
                cleanup: Default::default(),
                cancel_input: Some(source),
            }
        } else {
            WorkFailure::terminal(Stage::Choice, source)
        }
    })
}
fn confirm(
    session: &mut GuidedSession,
    owner: &InvocationInterruptOwner,
    kind: Consent,
    label: &str,
) -> Result<bool, WorkFailure> {
    check_signal(owner)?;
    begin_choice(session, kind);
    let value = native_value(
        session,
        cliclack::confirm(label).initial_value(false).interact(),
    )?;
    check_signal(owner)?;
    Ok(value)
}
fn placement(
    session: &mut GuidedSession,
    owner: &InvocationInterruptOwner,
) -> Result<Readme, WorkFailure> {
    check_signal(owner)?;
    begin_choice(session, Consent::Placement);
    let value = native_value(
        session,
        cliclack::select("How should the badge be inserted?")
            .item(Readme::ManualHandoff, "Manual insertion", "")
            .item(Readme::TryAddingAnyway, "Try adding it anyway", "")
            .initial_value(Readme::ManualHandoff)
            .interact(),
    )?;
    check_signal(owner)?;
    Ok(value)
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TestAction {
    WaitStarted,
    WaitEnter,
    Choice(Consent),
    Preparing,
}
#[cfg(test)]
thread_local! {
    static TEST_OBSERVE: std::cell::RefCell<Option<Box<dyn FnMut(TestAction)>>> = const { std::cell::RefCell::new(None) };
    static TEST_POLL: std::cell::RefCell<Option<Box<dyn FnMut(Duration) -> io::Result<bool>>>> = const { std::cell::RefCell::new(None) };
    static TEST_OUTPUT: std::cell::RefCell<Option<(Stage, io::Error)>> = const { std::cell::RefCell::new(None) };
}
#[cfg(test)]
fn observe(action: TestAction) {
    TEST_OBSERVE.with(|slot| {
        if let Some(observe) = slot.borrow_mut().as_mut() {
            observe(action);
        }
    });
}
#[cfg(test)]
fn output_fault(stage: Stage) -> io::Result<()> {
    TEST_OUTPUT.with(|slot| {
        let mut fault = slot.borrow_mut();
        if fault
            .as_ref()
            .is_some_and(|(expected, _)| *expected == stage)
        {
            Err(fault.take().unwrap().1)
        } else {
            Ok(())
        }
    })
}

#[cfg(all(test, unix))]
#[path = "badge_install_flow_terminal.rs"]
mod terminal_tests;
#[cfg(test)]
#[path = "badge_install_flow_checks.rs"]
mod tests;
