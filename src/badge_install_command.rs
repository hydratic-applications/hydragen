//! Inactive explicit-command completion and enforcement selection.
//!
//! The main adapter must pass the actual opaque 14B2 preparation, not reconstruct
//! a prepared plan. Availability, startup registration and final dispatch stay
//! closed until their separately reviewed integration. Init owns a different
//! completion and must not call this explicit-command outro.
use std::{
    fmt,
    io::{self, Write},
    path::PathBuf,
};

use hydragen::{
    badges::{
        enforcement,
        install::{self, FileState, ReadmeVerification},
    },
    diagnostic_text::display,
};

use crate::{
    badge_enforcement::{
        self, ConfigurationChange, Control, DisclosedEnforcementTarget, EnforcementEntryFailure,
        EnforcementFailure, EnforcementOutcome, EnforcementPhaseReport,
    },
    badge_install::{DeliveryDisclosure, ExplicitRequest},
    badge_install_execute::{self, LocalFailure, ReadyLocal, RetainedContext},
    badge_interrupt::{
        EnforcementPhase, InterruptDisposition, InterruptSetupFailure, InvocationInterruptOwner,
    },
    badge_repository,
    diagnostic_body::Diagnostic,
    interaction::{
        GuidedSession, badge_enforcement_choice as choice,
        badge_install_flow::{
            self, ExplicitInputParts, ExplicitInteractionPolicy, OwnedExplicitInputFailure,
            UsedExplicitDecisions,
        },
    },
    presentation::{InvocationOutput, Presentation, Severity},
};

#[path = "badge_init_command.rs"]
pub(crate) mod init;

#[cfg(all(test, unix))]
#[path = "badge_install_command_terminal.rs"]
mod terminal_tests;

/// Own the interrupt adapter until the main error renderer has finished. The
/// borrowed preparation failure is detached before the owner is moved here.
pub(crate) struct InvocationError {
    owner: Option<InvocationInterruptOwner>,
    pub(crate) cause: InvocationCause,
}

pub(crate) enum InvocationCause {
    CurrentDirectory(io::Error),
    Interrupt(InterruptSetupFailure),
    Preparation(OwnedExplicitInputFailure),
    Local(LocalFailure),
    AfterLocal(Failure),
}

impl fmt::Debug for InvocationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BadgeInstallInvocationError")
            .field("retains_owner", &self.owner.is_some())
            .finish_non_exhaustive()
    }
}
impl fmt::Display for InvocationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&crate::diagnostics::badge_install_invocation(self).body())
    }
}
impl std::error::Error for InvocationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.cause {
            InvocationCause::CurrentDirectory(error) => Some(error),
            InvocationCause::Local(error) => Some(error),
            InvocationCause::AfterLocal(error) => Some(error),
            _ => None,
        }
    }
}
impl InvocationError {
    /// Use only retained verified operation facts, never the raw cwd argument.
    pub(crate) fn diagnostic_root(&self) -> Option<&std::path::Path> {
        match &self.cause {
            InvocationCause::AfterLocal(failure) => Some(&failure.local.target.root),
            InvocationCause::Local(failure) => {
                if let Some(ledger) = failure.ledger() {
                    let (install::LayerState::ReadOnly(path) | install::LayerState::Created(path)) =
                        &ledger.layer_manifest;
                    return path.parent();
                }
                failure
                    .discoveries()
                    .iter()
                    .find_map(|discovery| discovery.selected()?.path.parent())
            }
            InvocationCause::Preparation(failure) => failure
                .discoveries
                .iter()
                .find_map(|discovery| discovery.selected()?.path.parent()),
            InvocationCause::CurrentDirectory(_) | InvocationCause::Interrupt(_) => None,
        }
    }

    pub(crate) fn warn_preparation_duplicates(
        &self,
        presentation: Presentation,
        invocation: &InvocationOutput,
    ) {
        if let InvocationCause::Preparation(failure) = &self.cause {
            let mut warned = Vec::new();
            for discovery in failure
                .discoveries
                .iter()
                .filter(|value| value.has_duplicates())
            {
                if warned.contains(&discovery.directory) {
                    continue;
                }
                warned.push(discovery.directory.clone());
                crate::diagnostics::warn_duplicates_in(
                    discovery,
                    Some(&discovery.directory),
                    &discovery.directory,
                    presentation,
                    invocation,
                );
            }
        }
    }
    pub(crate) fn is_reported_cancellation(&self) -> bool {
        match &self.cause {
            InvocationCause::Preparation(error) => error.is_reported_cancellation(),
            InvocationCause::Local(error) => error.is_reported_cancellation(),
            InvocationCause::AfterLocal(error) => error.is_reported_cancellation(),
            _ => false,
        }
    }
}

/// Main calls this only AFTER the shared production availability gate. Startup
/// registration precedes cwd resolution and every helper. Tests of enabled
/// fixtures enter private seams with a synthetic owner, never a release selector.
pub(crate) fn run_available(
    release: &hydragen::badges::workflow::ReleaseParameters,
    require_check: bool,
    non_interactive: bool,
    presentation: Presentation,
    invocation: &InvocationOutput,
    directory: impl FnOnce() -> io::Result<PathBuf>,
) -> Result<(), InvocationError> {
    #[cfg(unix)]
    let baseline = crate::badge_interrupt::InterruptBaseline::UnixApplicationOwnedDefault;
    #[cfg(windows)]
    let baseline = crate::badge_interrupt::InterruptBaseline::WindowsApplicationOwnedStartup;
    #[cfg(not(any(unix, windows)))]
    let baseline = crate::badge_interrupt::InterruptBaseline::Unverified;
    let owner = InvocationInterruptOwner::register(baseline).map_err(|cause| InvocationError {
        owner: None,
        cause: InvocationCause::Interrupt(cause),
    })?;
    let result = (|| {
        let root = directory().map_err(InvocationCause::CurrentDirectory)?;
        run_at(
            &root,
            release,
            require_check,
            non_interactive,
            &owner,
            presentation,
            invocation,
        )
    })();
    result.map_err(|cause| InvocationError {
        owner: Some(owner),
        cause,
    })
}

fn run_at(
    root: &std::path::Path,
    release: &hydragen::badges::workflow::ReleaseParameters,
    require_check: bool,
    non_interactive: bool,
    owner: &InvocationInterruptOwner,
    presentation: Presentation,
    invocation: &InvocationOutput,
) -> Result<(), InvocationCause> {
    let interaction = ExplicitInteractionPolicy::detect(non_interactive);
    let input = badge_install_flow::prepare_explicit_input(
        root,
        preparation_request(release, require_check),
        owner,
        interaction,
        presentation,
        invocation,
    )
    .map_err(|failure| InvocationCause::Preparation(failure.into_owned()))?;
    let local = execute_prepared(
        input.into_parts(),
        presentation,
        invocation,
        &mut io::stderr().lock(),
    )
    .map_err(InvocationCause::Local)?;
    match choose_and_complete_omission(
        local,
        owner,
        presentation,
        invocation,
        &mut io::stdout().lock(),
        &mut io::stderr().lock(),
    )
    .map_err(InvocationCause::AfterLocal)?
    {
        Progress::Completed => Ok(()),
        Progress::Requested(requested) => execute_requested(
            requested,
            owner,
            presentation,
            invocation,
            &mut io::stdout().lock(),
            &mut io::stderr().lock(),
        )
        .map_err(InvocationCause::AfterLocal),
    }
}

/// Successful remote configuration never establishes an observed workflow run.
/// Production conversion must come from the retained 14C2 phase outcome, not
/// command flags, an HTTP exit code, or a caller-created success boolean.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RemoteCompletion {
    Uninspected,
    ConfiguredExecutionUnverified,
    ReusedExecutionUnverified,
    Refused,
    PendingLocal,
    CreationAcknowledgedUnverified,
    MutationUncertain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CompletionChannel {
    StandardOutput,
    GuidedStandardError,
}

/// This choice is private and can only follow original explicit intent or an
/// affirmative native control after fresh local-readiness eligibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectedIntent {
    Omitted,
    Explicit,
    AcceptedOffer,
}

/// Captured from the opaque prepared plan before local execution, never inferred
/// from a README path or replaced by a later origin observation.
struct OriginalTarget {
    root: PathBuf,
    owner: String,
    repository: String,
}

pub(crate) struct LocalCommand {
    ready: ReadyLocal,
    target: OriginalTarget,
    /// Preserve the complete consumed decision history, including Try-to-manual,
    /// rather than reconstructing it from the final execution branch.
    used_decisions: UsedExplicitDecisions,
    remote_readme: Option<ReadmeVerification>,
}

/// Only this module can create the affirmative transition. It retains local
/// state and the original target while the concrete phase adapter is attached.
pub(crate) struct RequestedCommand {
    local: LocalCommand,
    selected: SelectedIntent,
}

pub(crate) enum Progress {
    Completed,
    Requested(RequestedCommand),
}

/// Bind the original typed request unchanged. In particular --require-check
/// never becomes an Omitted preparation request merely to bypass a temporary
/// frontend refusal. Stored-text Requested preparation is supported by the
/// controller; the separate production frontend/distribution gate stays closed.
pub(crate) fn preparation_request(
    release: &hydragen::badges::workflow::ReleaseParameters,
    require_check: bool,
) -> ExplicitRequest<'_> {
    ExplicitRequest {
        release,
        require_check: if require_check {
            install::RequireCheck::Requested
        } else {
            install::RequireCheck::Omitted
        },
    }
}

/// Consume the actual 14B2 carrier. No new grant constructor, provider call or
/// retry is introduced here. The owner borrow belongs to this invocation.
pub(crate) fn execute_prepared(
    parts: ExplicitInputParts<'_>,
    presentation: Presentation,
    invocation: &InvocationOutput,
    disclosure_output: &mut impl Write,
) -> Result<LocalCommand, LocalFailure> {
    let ExplicitInputParts {
        prepared,
        used_decisions,
        discoveries,
        session,
        owner,
        interaction,
        intent,
    } = parts;
    let target = OriginalTarget {
        root: prepared.root().to_owned(),
        owner: prepared.original_repository().owner().to_owned(),
        repository: prepared.original_repository().repository().to_owned(),
    };
    badge_install_execute::execute_local(
        prepared,
        RetainedContext {
            discoveries,
            used_public_fallback: used_decisions.public_fallback,
            used_readme_decision: used_decisions.readme,
            intent,
            session,
            interaction_allowed: interaction == ExplicitInteractionPolicy::Native,
        },
        owner,
        presentation,
        invocation,
        disclosure_output,
    )
    .map(|ready| LocalCommand {
        ready,
        target,
        used_decisions,
        remote_readme: None,
    })
}

#[derive(Debug)]
enum Cause {
    Cancelled,
    Readiness(install::ManagedReadinessError),
    Choice(choice::Failure),
    Ownership(InterruptSetupFailure),
    /// Keep the semantic outcome/error independent from accepted stop evidence.
    Enforcement {
        outcome: Result<EnforcementOutcome, EnforcementEntryFailure>,
        stopped: InterruptDisposition,
    },
    Completion {
        channel: CompletionChannel,
        source: io::Error,
    },
}

/// Owns local work even when consent, verification or output fails afterwards.
/// No generic error path may discard this state or claim no files changed.
pub(crate) struct Failure {
    local: LocalCommand,
    remote: RemoteCompletion,
    cause: Cause,
    cancellation_delivered: bool,
    cancellation_feedback_failure: Option<io::Error>,
    completed_enforcement: Option<EnforcementOutcome>,
}

impl fmt::Debug for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BadgeInstallCommandFailure")
            .field("cause", &self.cause)
            .field("remote", &self.remote)
            .field("completed_enforcement", &self.completed_enforcement)
            .field("ledger", &self.local.ready.installed().ledger)
            .field("cancellation_delivered", &self.cancellation_delivered)
            .field(
                "cancellation_feedback_failure",
                &self.cancellation_feedback_failure,
            )
            .finish_non_exhaustive()
    }
}

impl Failure {
    pub(crate) fn local(&self) -> &ReadyLocal {
        &self.local.ready
    }
    pub(crate) fn is_reported_cancellation(&self) -> bool {
        self.cancellation_delivered
            && self.cancellation_feedback_failure.is_none()
            && clean_cancellation(&self.cause)
    }
    pub(crate) fn diagnostic(&self) -> Diagnostic {
        self.diagnostic_in(&crate::diagnostic_paths::PathContext::default())
    }

    pub(crate) fn diagnostic_in(&self, paths: &crate::diagnostic_paths::PathContext) -> Diagnostic {
        use crate::diagnostic_body::DiagnosticText as Text;
        let headline = match &self.cause {
            Cause::Cancelled | Cause::Choice(choice::Failure::Cancelled { .. }) => {
                if self.cancellation_feedback_failure.is_some() {
                    "Support badge setup was cancelled, but cancellation feedback failed."
                } else {
                    "Support badge setup cancelled."
                }
            }
            Cause::Readiness(_) => {
                "The local badge setup is not ready for required-check enforcement."
            }
            Cause::Choice(_) => "Could not complete the required-check choice.",
            Cause::Ownership(_) => "Could not start required-check enforcement.",
            Cause::Enforcement {
                stopped: InterruptDisposition::Cancelled,
                ..
            } => "Support badge setup cancelled during required-check enforcement.",
            Cause::Enforcement {
                stopped: InterruptDisposition::Uncertain | InterruptDisposition::ForeignEvidence,
                ..
            } => "Required-check enforcement stopped without confirmed helper cleanup.",
            Cause::Enforcement { .. } => "Could not confirm required-check enforcement.",
            Cause::Completion { .. } => "Could not report the support badge installation result.",
        };
        let mut diagnostic = Diagnostic::new(Text::prose(headline));
        match &self.cause {
            Cause::Readiness(error) => diagnostic
                .details
                .field("Cause:", display(error).to_string()),
            Cause::Choice(error) => {
                if let Some(source) = std::error::Error::source(error) {
                    diagnostic
                        .details
                        .field("Cause:", display(source).to_string());
                }
            }
            Cause::Ownership(error) => diagnostic.details.push(interrupt_diagnostic_text(error)),
            Cause::Enforcement { outcome, stopped } => {
                enforcement_diagnostic_details(outcome, paths, &mut diagnostic.details);
                match stopped {
                    InterruptDisposition::Uncertain => diagnostic.details.push(
                        Text::prose("Helper cleanup could not be confirmed; remote mutation state is reported separately.")),
                    InterruptDisposition::ForeignEvidence => diagnostic.details.push(
                        Text::prose("The returned stop evidence did not belong to this enforcement phase.")),
                    InterruptDisposition::Cancelled => diagnostic.details.push(
                        Text::prose("The invocation's retained OS-interrupt request was observed.")),
                    InterruptDisposition::Ready => (),
                }
            }
            Cause::Completion { channel, source } => {
                let label = match channel {
                    CompletionChannel::StandardOutput => "standard output",
                    CompletionChannel::GuidedStandardError => "guided standard error",
                };
                diagnostic.details.field("Output:", Text::prose(label));
                diagnostic
                    .details
                    .field("Cause:", display(source).to_string());
            }
            Cause::Cancelled => (),
        }
        if let Some(source) = &self.cancellation_feedback_failure {
            diagnostic
                .details
                .field("Cancellation feedback:", display(source).to_string());
        }
        if let Some(EnforcementOutcome::Configured { ruleset_id, .. }) = &self.completed_enforcement
        {
            diagnostic
                .details
                .field("Configured ruleset:", ruleset_id.to_string());
        }
        crate::diagnostics::badge_ledger_details(
            &self.local.ready.installed().ledger,
            paths,
            &mut diagnostic.details,
        );
        diagnostic.state = Some(Text::prose(remote_state(self.remote)));
        diagnostic.correction = Some(Text::prose(
            "Inspect the retained local files and reported remote state before retrying. Manual README edits were not undone.",
        ));
        diagnostic
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.diagnostic().body())
    }
}
impl std::error::Error for Failure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.cause {
            Cause::Readiness(error) => Some(error),
            Cause::Choice(error) => Some(error),
            Cause::Completion { source, .. } => Some(source),
            Cause::Cancelled | Cause::Ownership(_) | Cause::Enforcement { .. } => None,
        }
    }
}

/// Ordinary unverified Try placement suppresses an optional offer; hard setup,
/// selection, path, conflict and resource failures remain failures. The library's
/// private actual-executed-manual policy owns its unverified exception.
fn optional_offer_ready(
    ready: &ReadyLocal,
    check: impl FnOnce(
        &install::Installed,
    ) -> Result<install::ManagedReadiness, install::ManagedReadinessError>,
) -> Result<bool, install::ManagedReadinessError> {
    if !ready.initial_offer_candidate()
        || !matches!(
            &ready.disclosure().delivery,
            DeliveryDisclosure::StoredText { .. }
        )
    {
        return Ok(false);
    }
    match check(ready.installed()) {
        Ok(_) => Ok(true),
        Err(install::ManagedReadinessError::ReadmeUnverified)
            if matches!(
                ready.installed().readme_attempt(),
                install::ReadmeAttempt::BestEffort(_)
            ) =>
        {
            Ok(false)
        }
        Err(error) => Err(error),
    }
}

fn select_intent(
    ready: &mut ReadyLocal,
    owner: &InvocationInterruptOwner,
    presentation: Presentation,
    invocation: &InvocationOutput,
) -> Result<SelectedIntent, Cause> {
    select_intent_using(
        ready,
        owner,
        presentation,
        invocation,
        install::check_managed_readiness,
        choice::ask,
    )
}

fn select_intent_using(
    ready: &mut ReadyLocal,
    owner: &InvocationInterruptOwner,
    presentation: Presentation,
    invocation: &InvocationOutput,
    check: impl FnOnce(
        &install::Installed,
    ) -> Result<install::ManagedReadiness, install::ManagedReadinessError>,
    ask: impl FnOnce(
        &mut GuidedSession,
        &InvocationInterruptOwner,
    ) -> Result<choice::Decision, choice::Failure>,
) -> Result<SelectedIntent, Cause> {
    if owner.signal_requested() {
        return Err(Cause::Cancelled);
    }
    if ready.intent() == install::RequireCheck::Requested {
        return Ok(SelectedIntent::Explicit);
    }
    if !optional_offer_ready(ready, check).map_err(Cause::Readiness)? {
        return Ok(SelectedIntent::Omitted);
    }
    if owner.signal_requested() {
        return Err(Cause::Cancelled);
    }
    let (_, slot) = ready.enforcement_parts();
    let session = slot.get_or_insert_with(|| GuidedSession::install_with(presentation, invocation));
    match ask(session, owner).map_err(Cause::Choice)? {
        choice::Decision::Declined => Ok(SelectedIntent::Omitted),
        choice::Decision::Accepted => Ok(SelectedIntent::AcceptedOffer),
    }
}

/// The omitted/declined path completes here and cannot instantiate any remote
/// control or phase. The requested transition is opaque, not a new consent API.
pub(crate) fn choose_and_complete_omission(
    mut local: LocalCommand,
    owner: &InvocationInterruptOwner,
    presentation: Presentation,
    invocation: &InvocationOutput,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> Result<Progress, Failure> {
    match select_intent(&mut local.ready, owner, presentation, invocation) {
        Ok(SelectedIntent::Omitted) => {
            finish(
                local,
                RemoteCompletion::Uninspected,
                presentation,
                invocation,
                stdout,
            )?;
            Ok(Progress::Completed)
        }
        Ok(selected @ (SelectedIntent::Explicit | SelectedIntent::AcceptedOffer)) => {
            Ok(Progress::Requested(RequestedCommand { local, selected }))
        }
        Err(cause) => Err(fail_after_local(
            local,
            RemoteCompletion::Uninspected,
            cause,
            presentation,
            invocation,
            stderr,
        )),
    }
}

/// The only requested endpoint. Omission never reaches this function and cannot
/// instantiate its Control or exclusive phase. All suppliers below are fixed
/// production functions; the private seam exists only for fixture tests.
pub(crate) fn execute_requested(
    requested: RequestedCommand,
    owner: &InvocationInterruptOwner,
    presentation: Presentation,
    invocation: &InvocationOutput,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> Result<(), Failure> {
    execute_requested_using(
        requested,
        owner,
        presentation,
        invocation,
        stdout,
        stderr,
        |installed, target, phase, control| {
            badge_enforcement::ensure_in_phase(
                enforcement::Intent::Require,
                || Ok(installed),
                target,
                badge_repository::inspect_cancellable,
                phase,
                control,
            )
        },
    )
}

fn execute_requested_using(
    requested: RequestedCommand,
    owner: &InvocationInterruptOwner,
    presentation: Presentation,
    invocation: &InvocationOutput,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
    ensure: impl FnOnce(
        &install::Installed,
        &DisclosedEnforcementTarget,
        &mut EnforcementPhase<'_>,
        &Control,
    ) -> EnforcementPhaseReport,
) -> Result<(), Failure> {
    let ReadyEnforcement {
        local,
        remote,
        configured,
    } = run_requested_phase_using(requested, owner, presentation, invocation, stderr, ensure)?;
    finish(local, remote, presentation, invocation, stdout).map_err(|mut failure| {
        failure.completed_enforcement = Some(configured);
        failure
    })
}

/// Shared policy/phase result before any explicit-command outro. A later reviewed
/// init adapter can reuse selection and this phase boundary while retaining its
/// own filename completion; no generic action framework is introduced.
struct ReadyEnforcement {
    local: LocalCommand,
    remote: RemoteCompletion,
    configured: EnforcementOutcome,
}

fn run_requested_phase_using(
    requested: RequestedCommand,
    owner: &InvocationInterruptOwner,
    presentation: Presentation,
    invocation: &InvocationOutput,
    stderr: &mut impl Write,
    ensure: impl FnOnce(
        &install::Installed,
        &DisclosedEnforcementTarget,
        &mut EnforcementPhase<'_>,
        &Control,
    ) -> EnforcementPhaseReport,
) -> Result<ReadyEnforcement, Failure> {
    let RequestedCommand {
        mut local,
        selected,
    } = requested;
    debug_assert!(matches!(
        selected,
        SelectedIntent::Explicit | SelectedIntent::AcceptedOffer
    ));
    if owner.signal_requested() {
        return Err(fail_after_local(
            local,
            RemoteCompletion::Uninspected,
            Cause::Cancelled,
            presentation,
            invocation,
            stderr,
        ));
    }
    let control = Control::new();
    let mut phase = match owner.begin_enforcement() {
        Ok(phase) => phase,
        Err(error) => {
            let cause =
                if matches!(&error, InterruptSetupFailure::Cancelled) && owner.signal_requested() {
                    Cause::Cancelled
                } else {
                    Cause::Ownership(error)
                };
            return Err(fail_after_local(
                local,
                RemoteCompletion::Uninspected,
                cause,
                presentation,
                invocation,
                stderr,
            ));
        }
    };
    let target = DisclosedEnforcementTarget::new(
        local.target.root.clone(),
        local.target.owner.clone(),
        local.target.repository.clone(),
    );
    let report = ensure(local.ready.installed(), &target, &mut phase, &control);
    // Consume THIS phase's actual proof regardless of semantic success/refusal.
    let stopped = phase.finish_after_stop(report.stopped);
    let remote = remote_completion(&report.outcome);
    if stopped != InterruptDisposition::Ready
        || !matches!(&report.outcome, Ok(EnforcementOutcome::Configured { .. }))
    {
        return Err(fail_after_local(
            local,
            remote,
            Cause::Enforcement {
                outcome: report.outcome,
                stopped,
            },
            presentation,
            invocation,
            stderr,
        ));
    }
    let configured = report.outcome.expect("configured outcome checked above");
    if let EnforcementOutcome::Configured { readme, .. } = &configured {
        local.remote_readme = Some(readme.clone());
    }
    Ok(ReadyEnforcement {
        local,
        remote,
        configured,
    })
}

fn remote_completion(
    outcome: &Result<EnforcementOutcome, EnforcementEntryFailure>,
) -> RemoteCompletion {
    match outcome {
        Ok(EnforcementOutcome::Uninspected) => RemoteCompletion::Uninspected,
        Ok(EnforcementOutcome::Configured {
            change: ConfigurationChange::Created,
            ..
        }) => RemoteCompletion::ConfiguredExecutionUnverified,
        Ok(EnforcementOutcome::Configured {
            change: ConfigurationChange::AlreadyConfigured,
            ..
        }) => RemoteCompletion::ReusedExecutionUnverified,
        Ok(EnforcementOutcome::PendingLocal { .. }) => RemoteCompletion::PendingLocal,
        Ok(EnforcementOutcome::RefusedBeforeMutation { .. }) | Err(_) => RemoteCompletion::Refused,
        Ok(EnforcementOutcome::CreationAcknowledgedUnverified { .. }) => {
            RemoteCompletion::CreationAcknowledgedUnverified
        }
        Ok(EnforcementOutcome::MutationUncertain { .. }) => RemoteCompletion::MutationUncertain,
    }
}

fn fail_after_local(
    local: LocalCommand,
    remote: RemoteCompletion,
    cause: Cause,
    presentation: Presentation,
    invocation: &InvocationOutput,
    stderr: &mut impl Write,
) -> Failure {
    fail_using(
        local,
        remote,
        cause,
        presentation,
        invocation,
        stderr,
        choice::cancel,
    )
}

fn fail_using(
    mut local: LocalCommand,
    remote: RemoteCompletion,
    cause: Cause,
    presentation: Presentation,
    invocation: &InvocationOutput,
    stderr: &mut impl Write,
    guided_cancel: impl FnOnce(&GuidedSession, &str) -> io::Result<()>,
) -> Failure {
    let mut cancellation_delivered = false;
    let mut cancellation_feedback_failure = None;
    if clean_cancellation(&cause) {
        let mut details = Vec::new();
        if let Cause::Enforcement { outcome, .. } = &cause {
            enforcement_details(outcome, &mut details);
        }
        let message = format!(
            "Support badge setup cancelled.\n{}{}\nManual README edits were not undone.",
            if details.is_empty() {
                String::new()
            } else {
                format!("{}\n", details.join("\n"))
            },
            retained_state(&local.ready, remote),
        );
        let delivery = if let Some(session) = local.ready.session_mut() {
            guided_cancel(session, &message)
        } else {
            invocation
                .begin(stderr)
                .and_then(|()| {
                    writeln!(
                        stderr,
                        "{}",
                        compact_cancellation(&local, remote, &cause, presentation)
                    )
                })
                .and_then(|()| stderr.flush())
        };
        match delivery {
            Ok(()) => cancellation_delivered = true,
            Err(error) => cancellation_feedback_failure = Some(error),
        }
    }
    Failure {
        local,
        remote,
        cause,
        cancellation_delivered,
        cancellation_feedback_failure,
        completed_enforcement: None,
    }
}

fn compact_cancellation(
    local: &LocalCommand,
    remote: RemoteCompletion,
    cause: &Cause,
    presentation: Presentation,
) -> String {
    use crate::{diagnostic_body::DiagnosticText as Text, diagnostic_paths::PathContext};
    let paths = PathContext::new(Some(&local.target.root), None);
    let mut model = Diagnostic::new(Text::prose("Support badge setup cancelled."));
    if let Cause::Enforcement { outcome, .. } = cause {
        enforcement_diagnostic_details(outcome, &paths, &mut model.details);
    }
    crate::diagnostics::badge_ledger_details(
        &local.ready.installed().ledger,
        &paths,
        &mut model.details,
    );
    model.state =
        Some(Text::prose(remote_state(remote)).then_prose(" Manual README edits were not undone."));
    model.render(presentation)
}

fn clean_cancellation(cause: &Cause) -> bool {
    matches!(
        cause,
        Cause::Cancelled
            | Cause::Choice(choice::Failure::Cancelled { .. })
            | Cause::Enforcement {
                stopped: InterruptDisposition::Cancelled,
                ..
            }
    )
}

fn effective_verification(ready: &ReadyLocal) -> &ReadmeVerification {
    ready
        .latest_verification()
        .unwrap_or(&ready.installed().readme_verification)
}

fn local_changed(ready: &ReadyLocal) -> bool {
    let ledger = &ready.installed().ledger;
    !ledger.created_directories.is_empty()
        || ledger.caller.iter().chain(&ledger.readme).any(|record| {
            matches!(
                record.state,
                FileState::Created | FileState::Updated | FileState::Partial
            )
        })
}

fn completion(ready: &ReadyLocal, remote: RemoteCompletion) -> (Severity, String) {
    let (severity, headline, supporting) = completion_with_verification(ready, remote, None);
    let mut lines = vec![headline];
    lines.extend(supporting);
    (severity, lines.join("\n"))
}

fn completion_with_verification(
    ready: &ReadyLocal,
    remote: RemoteCompletion,
    latest: Option<&ReadmeVerification>,
) -> (Severity, String, Vec<String>) {
    let changed = local_changed(ready) || remote == RemoteCompletion::ConfiguredExecutionUnverified;
    let mut headline = if changed {
        "Support badge setup completed.".into()
    } else {
        "No changes needed: support badge setup is current.".into()
    };
    let mut lines: Vec<String> = Vec::new();
    if let ReadmeVerification::Unverified { reason } =
        latest.unwrap_or_else(|| effective_verification(ready))
    {
        // A no-op is not evidence that README placement became verified.
        headline = if changed {
            "Support badge setup completed with README insertion unverified.".into()
        } else {
            "No files changed; README insertion remains unverified.".into()
        };
        let has_checker = matches!(
            &ready.disclosure().delivery,
            DeliveryDisclosure::StoredText { .. }
        );
        lines.push(match (has_checker, reason) {
            (true, install::VerificationReason::Missing | install::VerificationReason::Stale) =>
                "The installed consistency check will fail until the README badge is corrected.".into(),
            (true, _) =>
                "The installed consistency check may fail; README correctness has not been established.".into(),
            (false, _) => "No managed consistency checker is installed for this dynamic badge.".into(),
        });
    }
    match remote {
        RemoteCompletion::Uninspected => (),
        RemoteCompletion::ConfiguredExecutionUnverified => lines.push(
            "Required check configured on GitHub. Workflow execution remains unverified.".into()
        ),
        RemoteCompletion::ReusedExecutionUnverified => lines.push(
            "The required check was already configured on GitHub. Workflow execution remains unverified.".into()
        ),
        RemoteCompletion::Refused | RemoteCompletion::PendingLocal
        | RemoteCompletion::CreationAcknowledgedUnverified | RemoteCompletion::MutationUncertain => {
            unreachable!("failed enforcement states cannot enter successful completion")
        }
    }
    (
        if changed {
            Severity::Success
        } else {
            Severity::Info
        },
        headline,
        lines,
    )
}

fn retained_state(ready: &ReadyLocal, remote: RemoteCompletion) -> String {
    let ledger = &ready.installed().ledger;
    let mut lines = vec![match &ledger.layer_manifest {
        install::LayerState::ReadOnly(path) => format!(
            "Existing layer manifest left unchanged: {}",
            display(path.display())
        ),
        install::LayerState::Created(path) => format!(
            "Layer manifest already created: {}",
            display(path.display())
        ),
    }];
    for path in &ledger.created_directories {
        lines.push(format!(
            "Directory already created: {}",
            display(path.display())
        ));
    }
    for record in ledger.caller.iter().chain(&ledger.readme) {
        let state = match record.state {
            FileState::Pending => "Pending",
            FileState::Current => "Already current",
            FileState::Created => "Already created",
            FileState::Updated => "Already updated",
            FileState::Partial => "Partially created",
            FileState::Manual => "Manual README insertion pending or unverified",
        };
        lines.push(format!("{state}: {}", display(record.path.display())));
    }
    lines.push(match remote {
        RemoteCompletion::Uninspected => "Remote enforcement was not inspected or changed.".into(),
        RemoteCompletion::ConfiguredExecutionUnverified =>
            "The required check was configured on GitHub; workflow execution remains unverified.".into(),
        RemoteCompletion::ReusedExecutionUnverified =>
            "The existing required-check configuration was reused; workflow execution remains unverified.".into(),
        RemoteCompletion::Refused =>
            "Required-check enforcement was refused before a configured remote change was established.".into(),
        RemoteCompletion::PendingLocal =>
            "Required-check enforcement remains pending local readiness; no configured remote change was made.".into(),
        RemoteCompletion::CreationAcknowledgedUnverified =>
            "GitHub acknowledged ruleset creation, but the resulting required-check configuration could not be verified. A remote change may already exist.".into(),
        RemoteCompletion::MutationUncertain =>
            "Remote mutation may have occurred. The resulting required-check configuration is uncertain; inspect remote state before retrying.".into(),
    });
    lines.join("\n")
}

fn remote_state(remote: RemoteCompletion) -> &'static str {
    match remote {
        RemoteCompletion::Uninspected => "Remote enforcement was not inspected or changed.",
        RemoteCompletion::ConfiguredExecutionUnverified => {
            "The required check was configured on GitHub; workflow execution remains unverified."
        }
        RemoteCompletion::ReusedExecutionUnverified => {
            "The existing required-check configuration was reused; workflow execution remains unverified."
        }
        RemoteCompletion::Refused => {
            "Required-check enforcement was refused before a configured remote change was established."
        }
        RemoteCompletion::PendingLocal => {
            "Required-check enforcement remains pending local readiness; no configured remote change was made."
        }
        RemoteCompletion::CreationAcknowledgedUnverified => {
            "GitHub acknowledged ruleset creation, but the resulting required-check configuration could not be verified. A remote change may already exist."
        }
        RemoteCompletion::MutationUncertain => {
            "Remote mutation may have occurred. The resulting required-check configuration is uncertain; inspect remote state before retrying."
        }
    }
}

fn enforcement_diagnostic_details(
    outcome: &Result<EnforcementOutcome, EnforcementEntryFailure>,
    paths: &crate::diagnostic_paths::PathContext,
    details: &mut crate::diagnostic_body::Supporting,
) {
    use crate::{diagnostic_body::DiagnosticText as Text, diagnostic_paths::PathRole};
    match outcome {
        Err(EnforcementEntryFailure::Ownership(error)) => {
            details.push(interrupt_diagnostic_text(error))
        }
        Err(EnforcementEntryFailure::OriginStop(_)) => details.push(Text::prose(
            "The fresh origin inspection did not supply clean phase-bound stop evidence.",
        )),
        Err(EnforcementEntryFailure::RootChanged { expected, observed }) => {
            details.field("Prepared root:", paths.path(expected, PathRole::FileSystem));
            details.field("Observed root:", paths.path(observed, PathRole::FileSystem));
        }
        Err(EnforcementEntryFailure::TargetChanged {
            expected_owner,
            expected_repository,
            observed_owner,
            observed_repository,
        }) => {
            details.field(
                "Prepared repository:",
                format!(
                    "{}/{}",
                    display(expected_owner),
                    display(expected_repository)
                ),
            );
            details.field(
                "Observed origin:",
                format!(
                    "{}/{}",
                    display(observed_owner),
                    display(observed_repository)
                ),
            );
            details.push(Text::prose("The origin changed after local preparation. No enforcement API request was opened for the new target."));
        }
        Err(EnforcementEntryFailure::Origin(error)) => details.push(origin_diagnostic_text(error)),
        Ok(EnforcementOutcome::Uninspected) => {
            details.push(Text::prose("No requested enforcement result was returned."))
        }
        Ok(EnforcementOutcome::PendingLocal { cause }) => match cause {
            badge_enforcement::LocalSetupFailure::NotCompleted => {
                details.push(Text::prose("Local badge installation did not complete."))
            }
            badge_enforcement::LocalSetupFailure::Managed(error) => {
                details.field("Local readiness:", display(error).to_string())
            }
        },
        Ok(
            EnforcementOutcome::RefusedBeforeMutation { cause }
            | EnforcementOutcome::MutationUncertain { cause, .. },
        ) => enforcement_cause_details(cause, details),
        Ok(EnforcementOutcome::CreationAcknowledgedUnverified {
            cause, ruleset_id, ..
        }) => {
            enforcement_cause_details(cause, details);
            if let Some(id) = ruleset_id {
                details.field("Acknowledged ruleset:", id.to_string());
            }
        }
        Ok(EnforcementOutcome::Configured { ruleset_id, .. }) => {
            details.field("Configured ruleset:", ruleset_id.to_string());
            details.push(Text::prose("Workflow execution remains unverified."));
        }
    }
}

fn enforcement_cause_details(
    error: &EnforcementFailure,
    details: &mut crate::diagnostic_body::Supporting,
) {
    use crate::diagnostic_body::DiagnosticText as Text;
    match error {
        EnforcementFailure::Context(source) => {
            details.field("Repository context:", display(source).to_string())
        }
        EnforcementFailure::Evidence(source) => {
            details.field("Required-check evidence:", display(source).to_string())
        }
        EnforcementFailure::Budget(limit) => details.push(
            Text::prose("The enforcement phase exceeded its ")
                .then_literal(display(limit).to_string())
                .then_prose(" limit."),
        ),
        _ => details.push(Text::prose(enforcement_failure_text(error))),
    }
}

/// Successful delivery consumes the continuation once. This must run only after
/// a requested phase has returned both its outcome and accepted actual stop proof.
fn finish(
    local: LocalCommand,
    remote: RemoteCompletion,
    presentation: Presentation,
    invocation: &InvocationOutput,
    stdout: &mut impl Write,
) -> Result<(), Failure> {
    finish_using(
        local,
        remote,
        presentation,
        invocation,
        stdout,
        choice::finish,
    )
}

fn finish_using(
    mut local: LocalCommand,
    remote: RemoteCompletion,
    presentation: Presentation,
    invocation: &InvocationOutput,
    stdout: &mut impl Write,
    guided: impl FnOnce(&GuidedSession, &str) -> io::Result<()>,
) -> Result<(), Failure> {
    let (severity, headline, supporting) =
        completion_with_verification(&local.ready, remote, local.remote_readme.as_ref());
    let supporting = supporting
        .iter()
        .map(|line| format!("  {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    let message = presentation.diagnostic_parts(severity, &[headline], &supporting);
    let channel = if local.ready.session_mut().is_some() {
        CompletionChannel::GuidedStandardError
    } else {
        CompletionChannel::StandardOutput
    };
    let result = match channel {
        CompletionChannel::GuidedStandardError => {
            // The final adapter borrows the retained actual-question session.
            let result = guided(
                local
                    .ready
                    .session_mut()
                    .expect("channel selected by session"),
                &message,
            );
            return result.map_err(|source| Failure {
                local,
                remote,
                cause: Cause::Completion { channel, source },
                cancellation_delivered: false,
                cancellation_feedback_failure: None,
                completed_enforcement: None,
            });
        }
        CompletionChannel::StandardOutput => invocation
            .begin(stdout)
            .and_then(|()| writeln!(stdout, "{message}"))
            .and_then(|()| stdout.flush()),
    };
    result.map_err(|source| Failure {
        local,
        remote,
        cause: Cause::Completion { channel, source },
        cancellation_delivered: false,
        cancellation_feedback_failure: None,
        completed_enforcement: None,
    })
}

pub(crate) fn interrupt_failure_text(error: &InterruptSetupFailure) -> String {
    match error {
        InterruptSetupFailure::UnsupportedBaseline => {
            "The process startup interrupt baseline could not be established.".into()
        }
        InterruptSetupFailure::Ignored => {
            "The process inherited an ignored interrupt disposition.".into()
        }
        InterruptSetupFailure::Custom => "Another interrupt handler was already installed.".into(),
        InterruptSetupFailure::Blocked => "The interrupt signal is blocked.".into(),
        InterruptSetupFailure::Registration(source) => {
            format!("Interrupt registration failed: {}", display(source))
        }
        InterruptSetupFailure::AlreadyAttempted => {
            "Interrupt registration was already attempted in this process.".into()
        }
        InterruptSetupFailure::Busy => "Another helper phase still owns this invocation.".into(),
        InterruptSetupFailure::Poisoned => {
            "Earlier helper cleanup was not confirmed; another phase cannot start safely.".into()
        }
        InterruptSetupFailure::Cancelled => {
            "The invocation's retained interrupt request prevents another helper phase.".into()
        }
    }
}

pub(crate) fn interrupt_diagnostic_text(
    error: &InterruptSetupFailure,
) -> crate::diagnostic_body::DiagnosticText {
    use crate::diagnostic_body::DiagnosticText as Text;
    match error {
        InterruptSetupFailure::Registration(source) => {
            Text::prose("Interrupt registration failed: ").then_literal(display(source).to_string())
        }
        _ => Text::prose(interrupt_failure_text(error)),
    }
}

pub(crate) fn origin_diagnostic_text(
    error: &badge_repository::CancellableOriginError,
) -> crate::diagnostic_body::DiagnosticText {
    use crate::diagnostic_body::DiagnosticText as Text;
    match error {
        badge_repository::CancellableOriginError::Origin(source) => {
            Text::prose("Could not inspect the repository origin: ")
                .then_literal(display(source).to_string())
        }
        badge_repository::CancellableOriginError::Inspection {
            source: crate::badge_root::CancellableInspectionError::Ownership(error),
            ..
        } => interrupt_diagnostic_text(error),
        _ => Text::prose(origin_failure_text(error)),
    }
}

fn enforcement_details(
    outcome: &Result<EnforcementOutcome, EnforcementEntryFailure>,
    details: &mut Vec<String>,
) {
    match outcome {
        Err(EnforcementEntryFailure::Ownership(error)) => {
            details.push(interrupt_failure_text(error))
        }
        Err(EnforcementEntryFailure::OriginStop(_)) => details.push(
            "The fresh origin inspection did not supply clean phase-bound stop evidence.".into(),
        ),
        Err(EnforcementEntryFailure::RootChanged { expected, observed }) => {
            details.push(format!("Prepared root: {}", display(expected.display())));
            details.push(format!("Observed root: {}", display(observed.display())));
        }
        Err(EnforcementEntryFailure::TargetChanged {
            expected_owner,
            expected_repository,
            observed_owner,
            observed_repository,
        }) => {
            details.push(format!(
                "Prepared repository: {}/{}",
                display(expected_owner),
                display(expected_repository)
            ));
            details.push(format!(
                "Observed origin: {}/{}",
                display(observed_owner),
                display(observed_repository)
            ));
            details.push("The origin changed after local preparation. No enforcement API request was opened for the new target.".into());
        }
        Err(EnforcementEntryFailure::Origin(error)) => details.push(origin_failure_text(error)),
        Ok(EnforcementOutcome::Uninspected) => {
            details.push("No requested enforcement result was returned.".into())
        }
        Ok(EnforcementOutcome::PendingLocal { cause }) => match cause {
            badge_enforcement::LocalSetupFailure::NotCompleted => {
                details.push("Local badge installation did not complete.".into())
            }
            badge_enforcement::LocalSetupFailure::Managed(error) => {
                details.push(format!("Local readiness: {}", display(error)))
            }
        },
        Ok(
            EnforcementOutcome::RefusedBeforeMutation { cause }
            | EnforcementOutcome::MutationUncertain { cause, .. },
        ) => details.push(enforcement_failure_text(cause)),
        Ok(EnforcementOutcome::CreationAcknowledgedUnverified {
            cause, ruleset_id, ..
        }) => {
            details.push(enforcement_failure_text(cause));
            if let Some(id) = ruleset_id {
                details.push(format!("Acknowledged ruleset: {id}"));
            }
        }
        Ok(EnforcementOutcome::Configured { ruleset_id, .. }) => details.push(format!(
            "Configured ruleset: {ruleset_id}. Workflow execution remains unverified."
        )),
    }
}

pub(crate) fn origin_failure_text(error: &badge_repository::CancellableOriginError) -> String {
    match error {
        badge_repository::CancellableOriginError::Cancelled => {
            "The fresh origin inspection was cancelled.".into()
        }
        badge_repository::CancellableOriginError::Origin(error) => format!(
            "Could not inspect the repository origin: {}",
            display(error)
        ),
        badge_repository::CancellableOriginError::Inspection { source, .. } => {
            match source {
                crate::badge_root::CancellableInspectionError::Cancelled => {
                    "The read-only repository query was cancelled.".into()
                }
                crate::badge_root::CancellableInspectionError::Ownership(error) => {
                    interrupt_failure_text(error)
                }
                crate::badge_root::CancellableInspectionError::Inspection(error) => {
                    use crate::badge_root::Error;
                    match error {
                    Error::Timeout => "The read-only repository query exceeded its execution or cleanup deadline.",
                    Error::Overflow => "The read-only repository query exceeded its output limit.",
                    Error::Cleanup => "Owned repository-query helper cleanup could not be confirmed.",
                    Error::Unavailable => "The read-only repository query could not complete successfully.",
                    Error::UnsafeMarker => "A safe non-symlink Git marker was not available.",
                    Error::Malformed => "The read-only repository query returned malformed evidence.",
                    Error::NotRoot => "The invocation directory is not the confirmed Git working-tree root.",
                }.into()
                }
            }
        }
    }
}

fn enforcement_failure_text(error: &EnforcementFailure) -> String {
    match error {
        EnforcementFailure::Context(error) => format!("Repository context: {}", display(error)),
        EnforcementFailure::Evidence(error) => {
            format!("Required-check evidence: {}", display(error))
        }
        EnforcementFailure::Budget(limit) => format!(
            "The enforcement phase exceeded its {} limit.",
            display(limit)
        ),
        EnforcementFailure::Cancelled => "The enforcement runtime observed cancellation.".into(),
        EnforcementFailure::HelperUnavailable => {
            "Existing authorised GitHub CLI access was unavailable.".into()
        }
        EnforcementFailure::Transport => {
            "The GitHub CLI request did not complete successfully.".into()
        }
        EnforcementFailure::Cleanup => {
            "Owned GitHub CLI helper cleanup could not be confirmed.".into()
        }
        EnforcementFailure::Http => {
            "The GitHub response did not have supported HTTP framing.".into()
        }
        EnforcementFailure::Json => {
            "The GitHub response did not contain valid supported JSON.".into()
        }
        EnforcementFailure::Status(status) => format!("GitHub returned HTTP {status}."),
        EnforcementFailure::Repository => {
            "GitHub repository evidence did not match the requested scope.".into()
        }
        EnforcementFailure::ClassicIncomplete => {
            "Classic branch-protection evidence was incomplete.".into()
        }
        EnforcementFailure::Readback => {
            "The configured required check could not be confirmed by readback.".into()
        }
        EnforcementFailure::Provenance => {
            "The remote observation did not match this enforcement invocation.".into()
        }
        EnforcementFailure::LocalChanged => {
            "Local managed badge setup changed before the remote action.".into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        badge_install::{self, ExplicitPreparation, ExplicitReadmeChoice as Readme},
        badge_provider, badge_repository,
        interaction::badge_install_flow::UsedExplicitDecisions,
    };
    use hydragen::{LayerManifestFormat, badges::workflow};
    use std::{cell::Cell, fs, path::Path};

    /// Parent-driven combined-flow seam. Only the ignored unit-test binary reads
    /// these fixture variables; no main/release availability route is affected.
    /// Bounded 88/40-column styled/NO_COLOR parents are a follow-on to source
    /// acceptance. Never invoke this child directly as a production command.
    #[cfg(unix)]
    #[test]
    #[ignore = "child-only combined explicit-install native driver; bounded PTY parent required"]
    fn combined_terminal_driver() {
        use std::io::IsTerminal;
        let root = PathBuf::from(
            std::env::var_os("HYDRAGEN_BADGE_COMMAND_TEST_ROOT").expect("fixture root"),
        );
        let scenario = std::env::var("HYDRAGEN_BADGE_COMMAND_TEST_CASE").expect("fixture case");
        assert!(matches!(
            scenario.as_str(),
            "pre-cancel"
                | "try-no"
                | "manual-no"
                | "post-cancel"
                | "manual-post-cancel"
                | "unguided"
                | "explicit-refused"
        ));
        assert_eq!(root, root.canonicalize().unwrap());
        assert!(
            io::stdin().is_terminal() && io::stderr().is_terminal() && io::stdout().is_terminal()
        );
        // Same deliberately noncanonical parent-driven baseline as the existing
        // native flow/handoff children, without stty, shell or OS signal changes.
        let mut mode: libc::termios = unsafe { std::mem::zeroed() };
        assert_eq!(unsafe { libc::tcgetattr(0, &mut mode) }, 0);
        mode.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG);
        mode.c_cc[libc::VMIN] = 1;
        mode.c_cc[libc::VTIME] = 0;
        assert_eq!(unsafe { libc::tcsetattr(0, libc::TCSANOW, &mode) }, 0);
        let baseline = mode;
        fs::write(
            root.join("layer.yaml"),
            format!(
                "name: example\nhydragen: '={}'\n",
                env!("CARGO_PKG_VERSION")
            ),
        )
        .unwrap();
        let initial = if scenario == "unguided" || scenario == "explicit-refused" {
            "# Example\n\nOrdinary prose.\n"
        } else {
            "> Opening quotation.\n"
        };
        fs::write(root.join("README.md"), initial).unwrap();
        let original_layer = fs::read(root.join("layer.yaml")).unwrap();
        let origin =
            badge_repository::fixture_origin(b"https://github.com/team/repo.git\n").unwrap();
        let metadata = badge_provider::fixture_metadata(
            &origin, badge_provider::Source::GitHubCli,
            r#"{"data":{"repository":{"owner":{"login":"team"},"name":"repo","nameWithOwner":"team/repo","visibility":"PRIVATE","isPrivate":true,"isEmpty":false,"defaultBranchRef":{"name":"main"}}}}"#,
        ).unwrap();
        let owner = InvocationInterruptOwner::fixture();
        let presentation = Presentation::detect();
        presentation.configure();
        let invocation = InvocationOutput::detect();
        let release = release();
        struct Capture(Vec<u8>);
        impl Write for Capture {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                let count = io::stdout().lock().write(bytes)?;
                self.0.extend_from_slice(&bytes[..count]);
                Ok(count)
            }
            fn flush(&mut self) -> io::Result<()> {
                io::stdout().lock().flush()
            }
        }
        let mut stdout = Capture(Vec::new());
        let result = (|| {
            let input = badge_install_flow::prepare_command_fixture(
                &root,
                preparation_request(&release, scenario == "explicit-refused"),
                &owner,
                if scenario == "unguided" {
                    ExplicitInteractionPolicy::Disabled
                } else {
                    ExplicitInteractionPolicy::Native
                },
                presentation,
                &invocation,
                badge_provider::MetadataOutcome::Known(metadata),
            )
            .map_err(|failure| InvocationCause::Preparation(failure.into_owned()))?;
            let parts = input.into_parts();
            let target = OriginalTarget {
                root: parts.prepared.root().to_owned(),
                owner: parts.prepared.original_repository().owner().to_owned(),
                repository: parts.prepared.original_repository().repository().to_owned(),
            };
            let used_decisions = parts.used_decisions;
            let ready = badge_install_execute::execute_inert_fixture(
                parts.prepared,
                RetainedContext {
                    discoveries: parts.discoveries,
                    used_public_fallback: used_decisions.public_fallback,
                    used_readme_decision: used_decisions.readme,
                    intent: parts.intent,
                    session: parts.session,
                    interaction_allowed: parts.interaction == ExplicitInteractionPolicy::Native,
                },
                parts.owner,
                presentation,
                &invocation,
                &mut io::stderr().lock(),
            )
            .map_err(InvocationCause::Local)?;
            fs::write(root.join("executed"), b"1").unwrap();
            let local = LocalCommand {
                ready,
                target,
                used_decisions,
                remote_readme: None,
            };
            match choose_and_complete_omission(
                local,
                &owner,
                presentation,
                &invocation,
                &mut stdout,
                &mut io::stderr().lock(),
            )
            .map_err(InvocationCause::AfterLocal)?
            {
                Progress::Completed => Ok(()),
                Progress::Requested(requested) => execute_requested_using(
                    requested,
                    &owner,
                    presentation,
                    &invocation,
                    &mut stdout,
                    &mut io::stderr().lock(),
                    |_, _, phase, control| {
                        phase_report(
                            phase,
                            control,
                            EnforcementOutcome::RefusedBeforeMutation {
                                cause: EnforcementFailure::Status(403),
                            },
                            true,
                        )
                    },
                )
                .map_err(InvocationCause::AfterLocal),
            }
        })();
        let failed = result.is_err();
        if let Err(cause) = result {
            let error = InvocationError {
                owner: Some(owner),
                cause,
            };
            error.warn_preparation_duplicates(presentation, &invocation);
            if !error.is_reported_cancellation() {
                let mut stderr = io::stderr().lock();
                invocation.begin(&mut stderr).unwrap();
                write!(
                    stderr,
                    "{}",
                    crate::diagnostics::render_error(&error, presentation)
                )
                .unwrap();
                stderr.flush().unwrap();
            }
        }
        fs::write(root.join("command-stdout"), &stdout.0).unwrap();
        fs::write(
            root.join("command-result"),
            if failed { "error" } else { "ok" },
        )
        .unwrap();
        assert_eq!(fs::read(root.join("layer.yaml")).unwrap(), original_layer);
        let mut after: libc::termios = unsafe { std::mem::zeroed() };
        assert_eq!(unsafe { libc::tcgetattr(0, &mut after) }, 0);
        assert_eq!(after.c_iflag, baseline.c_iflag);
        assert_eq!(after.c_oflag, baseline.c_oflag);
        assert_eq!(after.c_cflag, baseline.c_cflag);
        assert_eq!(after.c_lflag, baseline.c_lflag);
        assert_eq!(after.c_cc, baseline.c_cc);
    }

    fn plain() -> Presentation {
        Presentation {
            decorated: false,
            basic: false,
        }
    }
    fn directory(readme: &str) -> tempfile::TempDir {
        let parent = std::env::temp_dir().canonicalize().unwrap();
        let root = tempfile::tempdir_in(parent).unwrap();
        fs::write(
            root.path().join("layer.yaml"),
            hydragen::encode_metadata(
                &hydragen::Metadata {
                    name: "example".into(),
                    author: None,
                    description: None,
                },
                LayerManifestFormat::Yaml,
            )
            .unwrap(),
        )
        .unwrap();
        fs::write(root.path().join("README.md"), readme).unwrap();
        root
    }
    fn release() -> workflow::ReleaseParameters {
        // Lexical fixture only: no package/tag/publication claim.
        workflow::ReleaseParameters::new("0.1.0", "0.1.0", &"1".repeat(40)).unwrap()
    }
    fn prepared(
        root: &Path,
        readme: Readme,
        intent: install::RequireCheck,
    ) -> badge_install::PreparedExplicit {
        let origin =
            badge_repository::fixture_origin(b"https://github.com/team/repo.git\n").unwrap();
        let metadata = badge_provider::fixture_metadata(
            &origin, badge_provider::Source::GitHubCli,
            r#"{"data":{"repository":{"owner":{"login":"team"},"name":"repo","nameWithOwner":"team/repo","visibility":"PRIVATE","isPrivate":true,"isEmpty":false,"defaultBranchRef":{"name":"main"}}}}"#,
        ).unwrap();
        let local = badge_install::inspect_explicit_local_with(
            root,
            |_| Ok(origin),
            badge_install::inspect_existing_layer,
        )
        .result
        .unwrap();
        let context = local
            .complete_metadata(badge_provider::MetadataOutcome::Known(metadata))
            .unwrap();
        let release = release();
        let result = badge_install::prepare_explicit(
            ExplicitRequest {
                release: &release,
                require_check: intent,
            },
            context.automatic_choices().with_readme_choice(readme),
        )
        .result
        .unwrap();
        match result {
            ExplicitPreparation::Ready(ready) => ready,
            other => panic!("fixture did not prepare: {other:?}"),
        }
    }
    fn local_command(
        root: &Path,
        readme: Readme,
        intent: install::RequireCheck,
        native: bool,
        owner: &InvocationInterruptOwner,
        session: Option<GuidedSession>,
    ) -> LocalCommand {
        execute_prepared(
            fixture_parts(root, readme, intent, native, owner, session),
            plain(),
            &InvocationOutput::new(false),
            &mut Vec::new(),
        )
        .unwrap()
    }

    fn fixture_parts<'inv>(
        root: &Path,
        readme: Readme,
        intent: install::RequireCheck,
        native: bool,
        owner: &'inv InvocationInterruptOwner,
        session: Option<GuidedSession>,
    ) -> ExplicitInputParts<'inv> {
        ExplicitInputParts {
            prepared: prepared(root, readme, intent),
            used_decisions: UsedExplicitDecisions {
                public_fallback: badge_install::ExplicitPublicFallbackAuthority::NotGranted,
                readme,
                tried_then_manual: false,
            },
            discoveries: Vec::new(),
            session,
            owner,
            interaction: if native {
                ExplicitInteractionPolicy::Native
            } else {
                ExplicitInteractionPolicy::Disabled
            },
            intent,
        }
    }

    #[test]
    fn invocation_refuses_a_missing_git_marker_before_preparation_or_writes() {
        use crate::{badge_root, interaction::badge_install_flow::InputCause};
        use std::error::Error as _;

        let root = directory("# Example\n");
        let original = fs::read(root.path().join("layer.yaml")).unwrap();
        let owner = InvocationInterruptOwner::fixture();
        let invocation = InvocationOutput::new(true);
        // With no .git marker this production adapter stops before starting a
        // Git, metadata, or enforcement helper. It has no real signal owner.
        let Err(cause) = run_at(
            root.path(),
            &release(),
            true,
            true,
            &owner,
            plain(),
            &invocation,
        ) else {
            panic!("a fixture without a Git marker must be refused");
        };
        let error = InvocationError {
            owner: Some(owner),
            cause,
        };
        let InvocationCause::Preparation(failure) = &error.cause else {
            panic!("{error:?}");
        };
        assert!(matches!(
            failure.cause,
            InputCause::Origin(badge_repository::CancellableOriginError::Origin(
                badge_repository::Error::Inspection(badge_repository::Inspection::Root(
                    badge_root::Error::UnsafeMarker
                ))
            ))
        ));
        assert_eq!(failure.helper, Some(InterruptDisposition::Ready));
        assert!(failure.discoveries.is_empty());
        assert_eq!(error.diagnostic_root(), None);
        assert!(!error.is_reported_cancellation());
        assert!(error.source().is_none());
        assert!(format!("{error:?}").contains("retains_owner: true"));
        assert!(error.to_string().contains("safe Git working-tree root"));
        assert!(!root.path().join(workflow::CALLER_PATH).exists());
        assert_eq!(fs::read(root.path().join("layer.yaml")).unwrap(), original);
        assert_eq!(
            fs::read(root.path().join("README.md")).unwrap(),
            b"# Example\n"
        );
    }

    #[test]
    fn invalid_selected_layer_retains_duplicate_evidence_without_falling_back() {
        use crate::{
            badge_install::{PreflightError, PreflightRefusal, PreviewError},
            interaction::badge_install_flow::InputCause,
        };

        let root = directory("# Example\n");
        let selected = root.path().join("layer.yaml");
        let invalid = b"name: [\n";
        fs::write(&selected, invalid).unwrap();
        let alternate = format!(
            "name = 'fallback'\nhydragen = '={}'\n",
            env!("CARGO_PKG_VERSION")
        );
        fs::write(root.path().join("layer.toml"), &alternate).unwrap();
        let owner = InvocationInterruptOwner::fixture();
        let invocation = InvocationOutput::new(true);
        let Err(failure) = badge_install_flow::prepare_command_fixture(
            root.path(),
            preparation_request(&release(), true),
            &owner,
            ExplicitInteractionPolicy::Disabled,
            plain(),
            &invocation,
            badge_provider::MetadataOutcome::Cancelled,
        ) else {
            panic!("an invalid selected layer must block preparation");
        };
        let mut failure = failure.into_owned();
        assert!(matches!(
            &failure.cause,
            InputCause::Preflight(PreflightError::Refused(PreflightRefusal::Layer(
                PreviewError::Load(hydragen::LayerManifestError::Decode { path, .. })
            ))) if path == &selected
        ));
        assert_eq!(failure.discoveries.len(), 1);
        assert_eq!(failure.discoveries[0].selected().unwrap().path, selected);
        assert!(failure.discoveries[0].has_duplicates());
        // The invocation may receive multiple observations of the same root.
        failure.discoveries.push(failure.discoveries[0].clone());
        let error = InvocationError {
            owner: Some(owner),
            cause: InvocationCause::Preparation(failure),
        };
        assert_eq!(error.diagnostic_root(), Some(root.path()));
        error.warn_preparation_duplicates(plain(), &invocation);
        let mut subsequent_output = Vec::new();
        invocation.begin(&mut subsequent_output).unwrap();
        assert!(
            subsequent_output.is_empty(),
            "the warning claimed the opening"
        );
        assert!(!error.is_reported_cancellation());
        assert!(!root.path().join(workflow::CALLER_PATH).exists());
        assert_eq!(fs::read(selected).unwrap(), invalid);
        assert_eq!(
            fs::read(root.path().join("layer.toml")).unwrap(),
            alternate.as_bytes()
        );
    }

    #[test]
    fn failed_disclosure_keeps_the_verified_root_but_attempts_no_writes() {
        use crate::badge_install_execute::FailureCause;
        use std::error::Error as _;

        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let mut parts = fixture_parts(
            root.path(),
            Readme::AutomaticOnly,
            install::RequireCheck::Requested,
            false,
            &owner,
            None,
        );
        parts.discoveries = vec![hydragen::layer_manifest::discover(root.path()).unwrap()];
        let Err(failure) = execute_prepared(
            parts,
            plain(),
            &InvocationOutput::new(false),
            &mut Broken(true),
        ) else {
            panic!("a disclosure flush failure must prevent execution");
        };
        assert!(matches!(
            failure.cause(),
            FailureCause::Disclosure(source) if source.kind() == io::ErrorKind::BrokenPipe
        ));
        assert!(failure.ledger().is_none());
        let error = InvocationError {
            owner: Some(owner),
            cause: InvocationCause::Local(failure),
        };
        assert_eq!(error.diagnostic_root(), Some(root.path()));
        assert!(error.source().unwrap().is::<LocalFailure>());
        assert!(!error.is_reported_cancellation());
        assert!(
            error
                .to_string()
                .contains("No installation writes were attempted")
        );
        assert!(!root.path().join(workflow::CALLER_PATH).exists());
        assert_eq!(
            fs::read(root.path().join("README.md")).unwrap(),
            b"# Example\n"
        );
    }

    #[test]
    fn disabled_manual_handoff_reports_the_checker_already_written() {
        use crate::badge_install_execute::FailureCause;

        let readme = "> Manual introduction.\n";
        let root = directory(readme);
        let original = fs::read(root.path().join("layer.yaml")).unwrap();
        let owner = InvocationInterruptOwner::fixture();
        let Err(failure) = execute_prepared(
            fixture_parts(
                root.path(),
                Readme::ManualHandoff,
                install::RequireCheck::Omitted,
                false,
                &owner,
                None,
            ),
            plain(),
            &InvocationOutput::new(false),
            &mut Vec::new(),
        ) else {
            panic!("manual handoff needs native interaction even after local writes");
        };
        assert!(matches!(
            failure.cause(),
            FailureCause::ManualInteractionDisabled { .. }
        ));
        let ledger = failure.ledger().unwrap();
        assert_eq!(ledger.caller.as_ref().unwrap().state, FileState::Created);
        assert_eq!(ledger.readme.len(), 1);
        assert_eq!(ledger.readme[0].state, FileState::Manual);
        let error = InvocationError {
            owner: Some(owner),
            cause: InvocationCause::Local(failure),
        };
        assert_eq!(error.diagnostic_root(), Some(root.path()));
        assert!(!error.is_reported_cancellation());
        let text = crate::diagnostics::render_error(&error, plain());
        assert!(text.contains("requires guided interaction"), "{text}");
        assert!(text.contains("Already created:"), "{text}");
        assert!(text.contains("Remote settings were not changed"), "{text}");
        assert!(
            !text.contains("No installation writes were attempted"),
            "{text}"
        );
        assert!(root.path().join(workflow::CALLER_PATH).is_file());
        assert_eq!(fs::read(root.path().join("layer.yaml")).unwrap(), original);
        assert_eq!(
            fs::read(root.path().join("README.md")).unwrap(),
            readme.as_bytes()
        );
    }

    #[test]
    fn explicit_flag_is_never_downgraded_for_preparation() {
        let release = release();
        assert_eq!(
            preparation_request(&release, true).require_check,
            install::RequireCheck::Requested
        );
        assert_eq!(
            preparation_request(&release, false).require_check,
            install::RequireCheck::Omitted
        );
    }
    #[test]
    fn original_root_and_identity_are_captured_before_plan_consumption() {
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let local = local_command(
            root.path(),
            Readme::AutomaticOnly,
            install::RequireCheck::Omitted,
            false,
            &owner,
            None,
        );
        assert_eq!(local.target.root, root.path());
        assert_eq!(local.target.owner, "team");
        assert_eq!(local.target.repository, "repo");
    }
    #[test]
    fn nonnative_and_complete_repeat_skip_readiness_and_offer() {
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let mut first = local_command(
            root.path(),
            Readme::AutomaticOnly,
            install::RequireCheck::Omitted,
            false,
            &owner,
            None,
        );
        assert_eq!(
            select_intent_using(
                &mut first.ready,
                &owner,
                plain(),
                &InvocationOutput::new(false),
                |_| panic!("disabled interaction must not check optional-offer readiness"),
                |_, _| panic!("disabled interaction must not ask"),
            )
            .unwrap(),
            SelectedIntent::Omitted
        );
        let mut repeated = local_command(
            root.path(),
            Readme::AutomaticOnly,
            install::RequireCheck::Omitted,
            true,
            &owner,
            None,
        );
        assert_eq!(
            select_intent_using(
                &mut repeated.ready,
                &owner,
                plain(),
                &InvocationOutput::new(false),
                |_| panic!("complete repeat must not check optional-offer readiness"),
                |_, _| panic!("complete repeat must not ask"),
            )
            .unwrap(),
            SelectedIntent::Omitted
        );
    }
    #[test]
    fn eligible_offer_has_fresh_readiness_and_distinct_accept_decline() {
        for accepted in [true, false] {
            let root = directory("# Example\n");
            let owner = InvocationInterruptOwner::fixture();
            let mut local = local_command(
                root.path(),
                Readme::AutomaticOnly,
                install::RequireCheck::Omitted,
                true,
                &owner,
                None,
            );
            let checked = Cell::new(0);
            let asked = Cell::new(0);
            let result = select_intent_using(
                &mut local.ready,
                &owner,
                plain(),
                &InvocationOutput::new(false),
                |installed| {
                    checked.set(checked.get() + 1);
                    install::check_managed_readiness(installed)
                },
                |_, _| {
                    assert_eq!(checked.get(), 1);
                    asked.set(asked.get() + 1);
                    Ok(if accepted {
                        choice::Decision::Accepted
                    } else {
                        choice::Decision::Declined
                    })
                },
            )
            .unwrap();
            assert_eq!(checked.get(), 1);
            assert_eq!(asked.get(), 1);
            assert_eq!(
                result,
                if accepted {
                    SelectedIntent::AcceptedOffer
                } else {
                    SelectedIntent::Omitted
                }
            );
            assert!(local.ready.session_mut().is_some());
        }
    }
    #[test]
    fn requested_noop_skips_offer_even_with_native_interaction() {
        // This fixture becomes runnable only after the approved final controller
        // integration removes the temporary Requested frontend refusals. It
        // deliberately prepares Requested rather than forging intent on Omitted.
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let _first = local_command(
            root.path(),
            Readme::AutomaticOnly,
            install::RequireCheck::Omitted,
            false,
            &owner,
            None,
        );
        let mut repeated = local_command(
            root.path(),
            Readme::AutomaticOnly,
            install::RequireCheck::Requested,
            true,
            &owner,
            None,
        );
        assert!(!local_changed(&repeated.ready));
        assert_eq!(
            select_intent_using(
                &mut repeated.ready,
                &owner,
                plain(),
                &InvocationOutput::new(false),
                |_| panic!("requested readiness belongs to the requested phase"),
                |_, _| panic!("explicit request must not ask a redundant opt-in question"),
            )
            .unwrap(),
            SelectedIntent::Explicit
        );
    }
    #[test]
    fn ordinary_unverified_try_suppresses_offer_but_hard_failures_do_not() {
        let root = directory("> Quoted introduction.\n");
        let owner = InvocationInterruptOwner::fixture();
        let local = local_command(
            root.path(),
            Readme::TryAddingAnyway,
            install::RequireCheck::Omitted,
            true,
            &owner,
            None,
        );
        assert!(
            !optional_offer_ready(&local.ready, |_| Err(
                install::ManagedReadinessError::ReadmeUnverified
            ))
            .unwrap()
        );
        assert!(matches!(
            optional_offer_ready(&local.ready, |_| Err(
                install::ManagedReadinessError::Verification(
                    install::VerificationError::LayerBytes
                )
            )),
            Err(install::ManagedReadinessError::Verification(
                install::VerificationError::LayerBytes
            ))
        ));
    }
    #[test]
    fn retained_os_signal_prevents_the_offer_before_readiness_or_controls() {
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let mut local = local_command(
            root.path(),
            Readme::AutomaticOnly,
            install::RequireCheck::Omitted,
            true,
            &owner,
            None,
        );
        owner.fixture_request_signal();
        assert!(matches!(
            select_intent_using(
                &mut local.ready,
                &owner,
                plain(),
                &InvocationOutput::new(false),
                |_| panic!("cancelled invocation must not start a readiness check"),
                |_, _| panic!("cancelled invocation must not ask"),
            ),
            Err(Cause::Cancelled)
        ));
    }
    #[test]
    fn unguided_completion_is_stdout_only_and_wait_only_does_not_create_session() {
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let local = local_command(
            root.path(),
            Readme::AutomaticOnly,
            install::RequireCheck::Omitted,
            false,
            &owner,
            None,
        );
        let mut stdout = Vec::new();
        finish_using(
            local,
            RemoteCompletion::Uninspected,
            plain(),
            &InvocationOutput::new(false),
            &mut stdout,
            |_, _| panic!("no actual question session means no guided outro"),
        )
        .unwrap();
        assert_eq!(
            String::from_utf8(stdout).unwrap(),
            "Support badge setup completed.\n"
        );
    }
    #[test]
    fn actual_question_session_has_one_guided_completion_and_no_stdout_result() {
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let invocation = InvocationOutput::new(false);
        let session = GuidedSession::install_with(plain(), &invocation);
        let local = local_command(
            root.path(),
            Readme::AutomaticOnly,
            install::RequireCheck::Omitted,
            false,
            &owner,
            Some(session),
        );
        let calls = Cell::new(0);
        let mut stdout = Vec::new();
        finish_using(
            local,
            RemoteCompletion::ConfiguredExecutionUnverified,
            plain(),
            &invocation,
            &mut stdout,
            |_, message| {
                calls.set(calls.get() + 1);
                assert!(message.contains("Required check configured"));
                assert!(message.contains("execution remains unverified"));
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(calls.get(), 1);
        assert!(stdout.is_empty());
    }
    struct Broken(bool);
    impl Write for Broken {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.0 {
                Ok(bytes.len())
            } else {
                Err(io::ErrorKind::BrokenPipe.into())
            }
        }
        fn flush(&mut self) -> io::Result<()> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
    }
    #[test]
    fn actual_dispatch_uses_retained_postlocal_root_without_rewriting_raw_data() {
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let local = local_command(
            root.path(),
            Readme::AutomaticOnly,
            install::RequireCheck::Omitted,
            false,
            &owner,
            None,
        );
        let raw = "../raw stored ref/../source@1.2.3\nliteral";
        let error = InvocationError {
            owner: Some(owner),
            cause: InvocationCause::AfterLocal(Failure {
                local,
                remote: RemoteCompletion::ConfiguredExecutionUnverified,
                cause: Cause::Completion {
                    channel: CompletionChannel::StandardOutput,
                    source: io::Error::other(raw),
                },
                cancellation_delivered: false,
                cancellation_feedback_failure: None,
                completed_enforcement: None,
            }),
        };
        let caller = std::path::Path::new(workflow::CALLER_PATH)
            .components()
            .collect::<PathBuf>();
        let expected_caller = format!("Already created: {}", display(caller.display()));
        let unwrapped = crate::diagnostics::render_error(&error, plain());
        assert!(
            unwrapped.contains("Layer manifest left unchanged: layer.yaml")
                || unwrapped.contains("layer manifest left unchanged: layer.yaml"),
            "{unwrapped}"
        );
        assert!(unwrapped.contains(&expected_caller), "{unwrapped}");
        assert!(unwrapped.contains(&display(raw).to_string()), "{unwrapped}");
        assert!(
            !unwrapped.contains(&root.path().display().to_string()),
            "{unwrapped}"
        );
        let styled = crate::diagnostics::render_error(
            &error,
            Presentation {
                decorated: true,
                basic: false,
            },
        );
        assert!(styled.contains("\x1b["), "{styled}");
        assert!(console::strip_ansi_codes(&styled).contains(&display(raw).to_string()));
        assert!(console::strip_ansi_codes(&styled).contains(&expected_caller));
        let wrapped = crate::diagnostics::in_layer(Box::new(error), root.path(), root.path());
        assert_eq!(
            crate::diagnostics::render_error(wrapped.as_ref(), plain()),
            unwrapped
        );
        let nested = root.path().join("nested");
        let wrapped = crate::diagnostics::in_layer(wrapped, root.path(), &nested);
        let contextual = crate::diagnostics::render_error(wrapped.as_ref(), plain());
        assert!(
            contextual.contains("Paths are relative to layer root"),
            "{contextual}"
        );
        assert!(contextual.contains(&expected_caller), "{contextual}");
        assert!(crate::diagnostics::original_error(wrapped.as_ref()).is::<InvocationError>());
    }

    #[test]
    fn actual_dispatch_does_not_invent_a_root_for_preroot_failures() {
        let error = InvocationError {
            owner: None,
            cause: InvocationCause::CurrentDirectory(io::Error::other("/unknown/cwd\nopaque")),
        };
        assert!(error.diagnostic_root().is_none());
        let rendered = crate::diagnostics::render_error(&error, plain());
        assert!(rendered.contains("/unknown/cwd\\nopaque"), "{rendered}");
        assert!(!rendered.contains("Paths are relative"), "{rendered}");
    }

    #[test]
    fn final_write_or_flush_failure_retains_local_and_remote_completed_facts() {
        use std::error::Error as _;

        for flush_only in [true, false] {
            let root = directory("# Example\n");
            let owner = InvocationInterruptOwner::fixture();
            let local = local_command(
                root.path(),
                Readme::AutomaticOnly,
                install::RequireCheck::Omitted,
                false,
                &owner,
                None,
            );
            let error = finish_using(
                local,
                RemoteCompletion::ConfiguredExecutionUnverified,
                plain(),
                &InvocationOutput::new(false),
                &mut Broken(flush_only),
                |_, _| panic!("unguided output"),
            )
            .unwrap_err();
            assert!(matches!(
                error.cause,
                Cause::Completion {
                    channel: CompletionChannel::StandardOutput,
                    ..
                }
            ));
            let source = error.source().unwrap().downcast_ref::<io::Error>().unwrap();
            assert_eq!(source.kind(), io::ErrorKind::BrokenPipe);
            assert!(!error.is_reported_cancellation());
            assert_eq!(
                error
                    .local()
                    .installed()
                    .ledger
                    .caller
                    .as_ref()
                    .unwrap()
                    .state,
                FileState::Created
            );
            let text = error.diagnostic().body();
            assert!(text.contains("Already created"));
            assert!(text.contains("required check was configured"));
            assert!(!text.contains("No files were changed"));
        }
    }
    #[test]
    fn complete_repeat_is_info_even_when_existing_remote_configuration_is_reused() {
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let _first = local_command(
            root.path(),
            Readme::AutomaticOnly,
            install::RequireCheck::Omitted,
            false,
            &owner,
            None,
        );
        let repeated = local_command(
            root.path(),
            Readme::AutomaticOnly,
            install::RequireCheck::Omitted,
            false,
            &owner,
            None,
        );
        let (severity, text) =
            completion(&repeated.ready, RemoteCompletion::ReusedExecutionUnverified);
        assert!(matches!(severity, Severity::Info));
        assert!(text.starts_with("No changes needed"));
        assert!(text.contains("execution remains unverified"));
    }
    fn requested_fixture(root: &Path, owner: &InvocationInterruptOwner) -> RequestedCommand {
        RequestedCommand {
            local: local_command(
                root,
                Readme::AutomaticOnly,
                install::RequireCheck::Requested,
                false,
                owner,
                None,
            ),
            selected: SelectedIntent::Explicit,
        }
    }
    fn phase_report(
        phase: &mut EnforcementPhase<'_>,
        control: &Control,
        outcome: EnforcementOutcome,
        close: bool,
    ) -> EnforcementPhaseReport {
        let runtime = phase.enroll_runtime(control).unwrap();
        if close {
            runtime.close_dispatch();
        }
        let stopped = runtime.stop_observation();
        EnforcementPhaseReport {
            outcome: Ok(outcome),
            stopped: phase.stop_observation(Some(&stopped)),
        }
    }

    #[test]
    fn requested_enforcement_rechecks_the_git_marker_before_dispatch() {
        use crate::badge_root;
        use std::error::Error as _;

        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let invocation = InvocationOutput::new(false);
        let local = requested_fixture(root.path(), &owner).local;
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let Progress::Requested(requested) = choose_and_complete_omission(
            local,
            &owner,
            plain(),
            &invocation,
            &mut stdout,
            &mut stderr,
        )
        .unwrap() else {
            panic!("explicit intent must reach the requested continuation");
        };
        assert_eq!(requested.selected, SelectedIntent::Explicit);
        // The missing marker guarantees the fixed inspector cannot start a
        // subprocess. Local setup is real and remains in the temporary fixture.
        let failure = execute_requested(
            requested,
            &owner,
            plain(),
            &invocation,
            &mut stdout,
            &mut stderr,
        )
        .unwrap_err();
        assert!(matches!(
            failure.cause,
            Cause::Enforcement {
                outcome: Err(EnforcementEntryFailure::Origin(
                    badge_repository::CancellableOriginError::Origin(
                        badge_repository::Error::Inspection(badge_repository::Inspection::Root(
                            badge_root::Error::UnsafeMarker
                        ))
                    )
                )),
                stopped: InterruptDisposition::Ready,
            }
        ));
        assert!(stdout.is_empty());
        assert!(stderr.is_empty());
        assert_eq!(failure.remote, RemoteCompletion::Refused);
        assert!(failure.source().is_none());
        let error = InvocationError {
            owner: Some(owner),
            cause: InvocationCause::AfterLocal(failure),
        };
        assert!(error.source().unwrap().is::<Failure>());
        assert!(!error.is_reported_cancellation());
        let text = error.to_string();
        assert!(text.contains("safe Git working-tree root"), "{text}");
        assert!(
            text.contains("refused before a configured remote change"),
            "{text}"
        );
        assert!(root.path().join(workflow::CALLER_PATH).is_file());
    }

    #[test]
    fn requested_enforcement_does_not_take_over_an_active_helper_phase() {
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let requested = requested_fixture(root.path(), &owner);
        let active = owner.begin_read_only_helpers().unwrap();
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let failure = execute_requested_using(
            requested,
            &owner,
            plain(),
            &InvocationOutput::new(false),
            &mut stdout,
            &mut stderr,
            |_, _, _, _| panic!("a busy owner must not reach enforcement"),
        )
        .unwrap_err();
        assert!(matches!(
            failure.cause,
            Cause::Ownership(InterruptSetupFailure::Busy)
        ));
        assert!(!failure.is_reported_cancellation());
        assert!(stdout.is_empty());
        assert!(stderr.is_empty());
        assert!(root.path().join(workflow::CALLER_PATH).is_file());
        let text = failure.to_string();
        assert!(
            text.contains("Another helper phase still owns this invocation"),
            "{text}"
        );
        assert!(
            text.contains("Remote enforcement was not inspected or changed"),
            "{text}"
        );
        let stopped = active.stop_observation();
        assert_eq!(
            active.finish_after_stop(stopped),
            InterruptDisposition::Ready
        );
    }

    #[test]
    fn requested_enforcement_refuses_changed_local_files_before_origin() {
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let requested = requested_fixture(root.path(), &owner);
        let caller = fs::read(root.path().join(workflow::CALLER_PATH)).unwrap();
        let changed = b"# User removed the badge before enforcement\n";
        fs::write(root.path().join("README.md"), changed).unwrap();
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let failure = execute_requested_using(
            requested,
            &owner,
            plain(),
            &InvocationOutput::new(false),
            &mut stdout,
            &mut stderr,
            |installed, target, phase, control| {
                badge_enforcement::ensure_in_phase(
                    enforcement::Intent::Require,
                    || Ok(installed),
                    target,
                    |_, _| panic!("unverified local setup must stop before rechecking origin"),
                    phase,
                    control,
                )
            },
        )
        .unwrap_err();
        assert!(matches!(
            failure.cause,
            Cause::Enforcement {
                outcome: Ok(EnforcementOutcome::PendingLocal {
                    cause: badge_enforcement::LocalSetupFailure::Managed(
                        install::ManagedReadinessError::ReadmeUnverified
                    )
                }),
                stopped: InterruptDisposition::Ready
            }
        ));
        assert_eq!(failure.remote, RemoteCompletion::PendingLocal);
        let text = failure.to_string();
        assert!(
            text.contains("Local readiness: The README is unverified"),
            "{text}"
        );
        assert!(
            text.contains("no configured remote change was made"),
            "{text}"
        );
        assert!(stdout.is_empty());
        assert!(stderr.is_empty());
        assert_eq!(fs::read(root.path().join("README.md")).unwrap(), changed);
        assert_eq!(
            fs::read(root.path().join(workflow::CALLER_PATH)).unwrap(),
            caller
        );
    }

    #[test]
    fn cancellation_after_explicit_selection_retains_writes_and_never_dispatches() {
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let requested = requested_fixture(root.path(), &owner);
        let readme = fs::read(root.path().join("README.md")).unwrap();
        owner.fixture_request_signal();
        let invocation = InvocationOutput::new(true);
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let failure = execute_requested_using(
            requested,
            &owner,
            plain(),
            &invocation,
            &mut stdout,
            &mut stderr,
            |_, _, _, _| panic!("a cancelled owner must not reach enforcement"),
        )
        .unwrap_err();
        assert!(matches!(failure.cause, Cause::Cancelled));
        assert!(failure.is_reported_cancellation());
        assert!(stdout.is_empty());
        let feedback = String::from_utf8(stderr).unwrap();
        assert!(feedback.starts_with("\nError: Support badge setup cancelled."));
        assert_eq!(
            feedback.matches("Support badge setup cancelled.").count(),
            1
        );
        assert!(
            feedback.contains("Already updated: README.md"),
            "{feedback}"
        );
        assert!(
            feedback.contains("Remote enforcement was not inspected"),
            "{feedback}"
        );
        assert_eq!(fs::read(root.path().join("README.md")).unwrap(), readme);
    }

    #[test]
    fn cancellation_feedback_flush_failure_is_still_reportable_as_an_error() {
        use std::error::Error as _;

        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let local = requested_fixture(root.path(), &owner).local;
        owner.fixture_request_signal();
        let invocation = InvocationOutput::new(true);
        let mut stdout = Vec::new();
        let Err(failure) = choose_and_complete_omission(
            local,
            &owner,
            plain(),
            &invocation,
            &mut stdout,
            &mut Broken(true),
        ) else {
            panic!("cancelled selection cannot complete");
        };
        assert!(!failure.is_reported_cancellation());
        assert_eq!(
            failure
                .cancellation_feedback_failure
                .as_ref()
                .unwrap()
                .kind(),
            io::ErrorKind::BrokenPipe
        );
        assert!(stdout.is_empty());
        let mut recovery_output = Vec::new();
        invocation.begin(&mut recovery_output).unwrap();
        assert!(
            recovery_output.is_empty(),
            "the failed attempt claimed the opening"
        );
        let text = failure.to_string();
        assert!(
            text.contains("cancelled, but cancellation feedback failed"),
            "{text}"
        );
        assert!(text.contains("Cancellation feedback:"), "{text}");
        assert!(text.contains("Already created:"), "{text}");
        assert!(failure.source().is_none());
        assert!(format!("{failure:?}").contains("cancellation_delivered: false"));
    }

    #[test]
    fn offer_rechecks_cancellation_after_readiness_and_before_opening_a_control() {
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let mut local = local_command(
            root.path(),
            Readme::AutomaticOnly,
            install::RequireCheck::Omitted,
            true,
            &owner,
            None,
        );
        let selection = select_intent_using(
            &mut local.ready,
            &owner,
            plain(),
            &InvocationOutput::new(false),
            |installed| {
                let result = install::check_managed_readiness(installed);
                assert!(result.is_ok());
                owner.fixture_request_signal();
                result
            },
            |_, _| panic!("no control may open after the retained interrupt"),
        );
        assert!(matches!(selection, Err(Cause::Cancelled)));
        assert!(local.ready.session_mut().is_none());
        assert!(root.path().join(workflow::CALLER_PATH).is_file());
    }

    #[test]
    fn changed_layer_after_local_install_refuses_the_optional_offer() {
        use std::error::Error as _;

        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let local = local_command(
            root.path(),
            Readme::AutomaticOnly,
            install::RequireCheck::Omitted,
            true,
            &owner,
            None,
        );
        let layer = root.path().join("layer.yaml");
        let mut edited = fs::read(&layer).unwrap();
        edited.extend_from_slice(b"# User edit during setup\n");
        fs::write(&layer, &edited).unwrap();
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let Err(failure) = choose_and_complete_omission(
            local,
            &owner,
            plain(),
            &InvocationOutput::new(false),
            &mut stdout,
            &mut stderr,
        ) else {
            panic!("changed governing bytes must refuse the optional offer");
        };
        assert!(matches!(
            failure.cause,
            Cause::Readiness(install::ManagedReadinessError::Verification(
                install::VerificationError::LayerBytes
            ))
        ));
        assert!(
            failure
                .source()
                .unwrap()
                .is::<install::ManagedReadinessError>()
        );
        assert!(!failure.is_reported_cancellation());
        assert_eq!(failure.remote, RemoteCompletion::Uninspected);
        assert!(stdout.is_empty());
        assert!(stderr.is_empty());
        assert_eq!(fs::read(layer).unwrap(), edited);
        assert!(root.path().join(workflow::CALLER_PATH).is_file());
        let text = failure.to_string();
        assert!(
            text.contains("The local badge setup is not ready"),
            "{text}"
        );
        assert!(text.contains("The layer manifest changed"), "{text}");
    }

    #[test]
    fn foreign_stop_evidence_blocks_an_otherwise_configured_completion() {
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let foreign_owner = InvocationInterruptOwner::fixture();
        let mut foreign_phase = foreign_owner.begin_enforcement().unwrap();
        let foreign_stop = foreign_phase.stop_observation(None);
        let requested = requested_fixture(root.path(), &owner);
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let failure = execute_requested_using(
            requested,
            &owner,
            plain(),
            &InvocationOutput::new(false),
            &mut stdout,
            &mut stderr,
            |installed, _, _, _| EnforcementPhaseReport {
                outcome: Ok(EnforcementOutcome::Configured {
                    ruleset_id: 23,
                    change: ConfigurationChange::AlreadyConfigured,
                    readme: installed.readme_verification.clone(),
                    execution: badge_enforcement::ExecutionUnverified,
                }),
                stopped: foreign_stop,
            },
        )
        .unwrap_err();
        let stopped = foreign_phase.stop_observation(None);
        assert_eq!(
            foreign_phase.finish_after_stop(stopped),
            InterruptDisposition::Ready
        );
        assert!(matches!(
            failure.cause,
            Cause::Enforcement {
                stopped: InterruptDisposition::ForeignEvidence,
                ..
            }
        ));
        assert_eq!(failure.remote, RemoteCompletion::ReusedExecutionUnverified);
        assert!(matches!(
            owner.begin_enforcement(),
            Err(InterruptSetupFailure::Poisoned)
        ));
        assert!(!failure.is_reported_cancellation());
        assert!(stdout.is_empty());
        assert!(stderr.is_empty());
        let text = failure.to_string();
        assert!(
            text.contains("stop evidence did not belong to this enforcement phase"),
            "{text}"
        );
        assert!(text.contains("Configured ruleset: 23"), "{text}");
        assert!(text.contains("configuration was reused"), "{text}");
    }

    #[test]
    fn requested_phase_binds_fresh_origin_before_any_remote_api() {
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let requested = requested_fixture(root.path(), &owner);
        let origins = Cell::new(0);
        let mut stdout = Vec::new();
        let error =
            execute_requested_using(
                requested,
                &owner,
                plain(),
                &InvocationOutput::new(false),
                &mut stdout,
                &mut Vec::new(),
                |installed, target, phase, control| {
                    badge_enforcement::ensure_in_phase(
                        enforcement::Intent::Require,
                        || Ok(installed),
                        target,
                        |_, _| {
                            origins.set(origins.get() + 1);
                            Ok(badge_repository::fixture_origin(
                                b"https://github.com/other/repo.git\n",
                            )
                            .unwrap())
                        },
                        phase,
                        control,
                    )
                },
            )
            .unwrap_err();
        assert_eq!(origins.get(), 1);
        assert!(stdout.is_empty());
        assert!(matches!(
            error.cause,
            Cause::Enforcement {
                outcome: Err(EnforcementEntryFailure::TargetChanged { .. }),
                stopped: InterruptDisposition::Ready,
            }
        ));
        assert!(
            error
                .diagnostic()
                .body()
                .contains("No enforcement API request")
        );
    }
    #[test]
    fn requested_refusal_and_uncertain_mutation_keep_local_writes() {
        for branch in 0..3 {
            let root = directory("# Example\n");
            let owner = InvocationInterruptOwner::fixture();
            let requested = requested_fixture(root.path(), &owner);
            let mut stdout = Vec::new();
            let error = execute_requested_using(
                requested,
                &owner,
                plain(),
                &InvocationOutput::new(false),
                &mut stdout,
                &mut Vec::new(),
                |installed, _, phase, control| {
                    let readme = installed.readme_verification.clone();
                    let outcome = match branch {
                        0 => EnforcementOutcome::RefusedBeforeMutation {
                            cause: EnforcementFailure::Status(403),
                        },
                        1 => EnforcementOutcome::CreationAcknowledgedUnverified {
                            ruleset_id: Some(9),
                            cause: EnforcementFailure::Readback,
                            readme,
                        },
                        _ => EnforcementOutcome::MutationUncertain {
                            cause: EnforcementFailure::Transport,
                            readme,
                        },
                    };
                    phase_report(phase, control, outcome, true)
                },
            )
            .unwrap_err();
            assert!(stdout.is_empty());
            assert_eq!(
                error
                    .local()
                    .installed()
                    .ledger
                    .caller
                    .as_ref()
                    .unwrap()
                    .state,
                FileState::Created
            );
            let text = error.diagnostic().body();
            assert!(text.contains("Already created"));
            assert!(!text.contains("No files were changed"));
        }
    }
    #[test]
    fn configured_semantics_do_not_override_uncertain_stop_proof() {
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let requested = requested_fixture(root.path(), &owner);
        let mut stdout = Vec::new();
        let error = execute_requested_using(
            requested,
            &owner,
            plain(),
            &InvocationOutput::new(false),
            &mut stdout,
            &mut Vec::new(),
            |installed, _, phase, control| {
                phase_report(
                    phase,
                    control,
                    EnforcementOutcome::Configured {
                        ruleset_id: 11,
                        change: ConfigurationChange::Created,
                        readme: installed.readme_verification.clone(),
                        execution: badge_enforcement::ExecutionUnverified,
                    },
                    false,
                )
            },
        )
        .unwrap_err();
        assert!(stdout.is_empty());
        assert!(matches!(
            error.cause,
            Cause::Enforcement {
                stopped: InterruptDisposition::Uncertain,
                ..
            }
        ));
        assert!(
            error
                .diagnostic()
                .body()
                .contains("required check was configured")
        );
        assert!(!error.is_reported_cancellation());
    }
    #[test]
    fn configured_completion_flush_error_keeps_exact_remote_outcome() {
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let requested = requested_fixture(root.path(), &owner);
        let error = execute_requested_using(
            requested,
            &owner,
            plain(),
            &InvocationOutput::new(false),
            &mut Broken(true),
            &mut Vec::new(),
            |installed, _, phase, control| {
                phase_report(
                    phase,
                    control,
                    EnforcementOutcome::Configured {
                        ruleset_id: 17,
                        change: ConfigurationChange::Created,
                        readme: installed.readme_verification.clone(),
                        execution: badge_enforcement::ExecutionUnverified,
                    },
                    true,
                )
            },
        )
        .unwrap_err();
        assert!(matches!(
            error.completed_enforcement,
            Some(EnforcementOutcome::Configured { ruleset_id: 17, .. })
        ));
        assert!(error.diagnostic().body().contains("Configured ruleset: 17"));
    }
    #[test]
    fn phase_cancel_preserves_possible_mutation_and_delivers_once_after_actual_stop() {
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let requested = requested_fixture(root.path(), &owner);
        let mut stderr = Vec::new();
        let error = execute_requested_using(
            requested,
            &owner,
            plain(),
            &InvocationOutput::new(false),
            &mut Vec::new(),
            &mut stderr,
            |installed, _, phase, control| {
                let report = phase_report(
                    phase,
                    control,
                    EnforcementOutcome::MutationUncertain {
                        cause: EnforcementFailure::Cancelled,
                        readme: installed.readme_verification.clone(),
                    },
                    true,
                );
                owner.fixture_request_signal();
                report
            },
        )
        .unwrap_err();
        assert!(error.is_reported_cancellation());
        let text = String::from_utf8(stderr).unwrap();
        assert_eq!(text.matches("Support badge setup cancelled.").count(), 1);
        assert!(text.contains("Remote mutation may have occurred"));
        let diagnostic = error.to_string();
        assert!(diagnostic.contains("cancelled during required-check enforcement"));
        assert!(diagnostic.contains("retained OS-interrupt request was observed"));
        assert!(matches!(
            error.cause,
            Cause::Enforcement {
                stopped: InterruptDisposition::Cancelled,
                ..
            }
        ));
    }
    #[test]
    fn native_cancel_feedback_is_once_and_retains_post_write_state() {
        for feedback_fails in [false, true] {
            let root = directory("# Example\n");
            let owner = InvocationInterruptOwner::fixture();
            let invocation = InvocationOutput::new(false);
            let session = GuidedSession::install_with(plain(), &invocation);
            let local = local_command(
                root.path(),
                Readme::AutomaticOnly,
                install::RequireCheck::Omitted,
                false,
                &owner,
                Some(session),
            );
            let calls = Cell::new(0);
            let mut stderr = Vec::new();
            let error = fail_using(
                local,
                RemoteCompletion::Uninspected,
                Cause::Choice(choice::Failure::Cancelled {
                    input: Some(io::ErrorKind::Interrupted.into()),
                }),
                plain(),
                &invocation,
                &mut stderr,
                |_, message| {
                    calls.set(calls.get() + 1);
                    assert!(message.contains("Already created"));
                    assert!(message.contains("Manual README edits were not undone"));
                    assert!(!message.contains("No files were changed"));
                    if feedback_fails {
                        Err(io::ErrorKind::BrokenPipe.into())
                    } else {
                        Ok(())
                    }
                },
            );
            assert_eq!(calls.get(), 1);
            assert!(
                stderr.is_empty(),
                "guided feedback must not duplicate compact stderr"
            );
            assert_eq!(error.is_reported_cancellation(), !feedback_fails);
            assert_eq!(
                error.cancellation_feedback_failure.is_some(),
                feedback_fails
            );
        }
    }
    #[test]
    fn guided_completion_failure_keeps_completed_remote_state_without_retrying_outro() {
        let root = directory("# Example\n");
        let owner = InvocationInterruptOwner::fixture();
        let invocation = InvocationOutput::new(false);
        let session = GuidedSession::install_with(plain(), &invocation);
        let local = local_command(
            root.path(),
            Readme::AutomaticOnly,
            install::RequireCheck::Omitted,
            false,
            &owner,
            Some(session),
        );
        let calls = Cell::new(0);
        let mut stdout = Vec::new();
        let error = finish_using(
            local,
            RemoteCompletion::ConfiguredExecutionUnverified,
            plain(),
            &invocation,
            &mut stdout,
            |_, _| {
                calls.set(calls.get() + 1);
                Err(io::ErrorKind::BrokenPipe.into())
            },
        )
        .unwrap_err();
        assert_eq!(calls.get(), 1);
        assert!(stdout.is_empty());
        assert!(!error.is_reported_cancellation());
        assert!(matches!(
            error.cause,
            Cause::Completion {
                channel: CompletionChannel::GuidedStandardError,
                ..
            }
        ));
        assert!(
            error
                .diagnostic()
                .body()
                .contains("required check was configured")
        );
    }
}
