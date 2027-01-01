//! Inactive guided-init input. Borrows the existing session and startup-owned
//! interrupt adapter; creates no layer manifest and never completes a session.
//! Main must acquire permission and register the owner before author workers.

use std::{
    fmt, io,
    io::Write,
    path::{Path, PathBuf},
};

use hydragen::{LayerManifestFormat, Metadata, PreparedInit, badges::placement::TryOffer};

use super::{
    GuidedSession, InitInput, Mode,
    badge_install_flow::{
        self as shared, CancelSource, Consent, ExplicitInteractionPolicy, InputCause,
        MetadataWaitCompletion, MetadataWaitFailure, UsedExplicitDecisions, WorkFailure,
    },
};
use crate::{
    author_discovery,
    badge_install::{
        self, AvailabilityError, ExplicitPublicFallbackAuthority as Fallback,
        ExplicitReadmeChoice as Readme, PreflightError, PreflightRefusal,
        init_plan::{self, PreparedProspective, ProspectivePreparation, ProspectiveRequest},
    },
    badge_interrupt::{
        InterruptDisposition, InterruptSetupFailure, InvocationInterruptOwner, ReadOnlyHelperPhase,
    },
    badge_preparation::{Preparation, StartFailure},
    badge_repository::{self, CancellableOriginError, GitHubOrigin},
    badge_root,
};

const INSTALL_QUESTION: &str = "Install the Hydragen badge in your README?";
const INSTALL_DEFAULT: bool = false;

/// Sealed readiness permission, not lexical release inputs or a caller bool.
/// Current None/FrontendIncomplete gates cannot construct this in production.
pub(crate) struct Permission {
    release: hydragen::badges::workflow::ReleaseParameters,
}

impl Permission {
    pub(crate) fn for_mode(mode: Mode) -> Option<Self> {
        if mode != Mode::Guided {
            return None;
        }
        match badge_install::require_production_frontend() {
            Ok(release) => Some(Self { release }),
            Err(
                AvailabilityError::DistributionUnavailable | AvailabilityError::FrontendIncomplete,
            ) => None,
        }
    }
}

#[derive(Debug)]
pub(crate) enum Outcome {
    NotOffered { reason: CancellableOriginError },
    Declined,
    Skipped { reason: SkipReason },
    Prepared,
}

#[derive(Debug)]
pub(crate) enum SkipReason {
    Preflight(PreflightRefusal),
    Declined(Consent),
}

impl SkipReason {
    fn explanation(&self) -> &'static str {
        match self {
            Self::Preflight(PreflightRefusal::MetadataUnknown(_)) => {
                "repository metadata could not be confirmed"
            }
            Self::Preflight(PreflightRefusal::MetadataExpired) => {
                "repository metadata preparation expired"
            }
            Self::Preflight(_) => "a safe local badge plan could not be prepared",
            Self::Declined(Consent::PublicFallback) => "stored-text fallback was declined",
            Self::Declined(_) => "manual README insertion was declined",
        }
    }
}

/// The plan retains original identity and the complete expected configuration.
/// No borrowed metadata/context escapes; the owner borrow survives through main.
pub(crate) struct PreparedInput<'inv> {
    pub(crate) input: InitInput,
    pub(crate) badge: Option<PreparedProspective>,
    pub(crate) used_decisions: Option<UsedExplicitDecisions>,
    pub(crate) outcome: Outcome,
    pub(crate) owner: &'inv InvocationInterruptOwner,
}

impl fmt::Debug for PreparedInput<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PreparedInput")
            .field("format", &self.input.format)
            .field("has_badge_plan", &self.badge.is_some())
            .field("used_decisions", &self.used_decisions)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NativeStage {
    Metadata,
    Format,
    BadgeConsent,
    SkipFeedback,
}

#[derive(Debug)]
pub(crate) enum FailureCause {
    Native {
        stage: NativeStage,
        source: io::Error,
        cancelled: bool,
    },
    Cancelled(CancelSource),
    Interrupt(InterruptSetupFailure),
    Origin(CancellableOriginError),
    Start(StartFailure),
    Wait(MetadataWaitFailure),
    Control(ControlFailure),
    MetadataValidation(hydragen::InitError),
    Preflight(PreflightError),
    Inspection(init_plan::InspectionFailure),
    Declined(Consent),
    CleanupUncertain,
    InvalidTransition,
    FrozenRootMismatch,
    UnexpectedPreparationStop,
}

/// Preserve the shared control failure without widening its terminal-internal
/// type or losing its primary, cancellation-input and restoration evidence.
#[derive(Debug)]
pub(crate) struct ControlFailure(WorkFailure);

impl ControlFailure {
    pub(crate) fn cause(&self) -> &InputCause {
        self.0.cause_ref()
    }
    pub(crate) fn cancellation_input_error(&self) -> Option<&io::Error> {
        self.0.cancellation_input_error()
    }
}

/// No cancellation feedback has been delivered here. Main owns the one
/// pre-write cancellation/error report and must retain secondary cleanup facts.
pub(crate) struct InputFailure<'inv> {
    pub(crate) owner: &'inv InvocationInterruptOwner,
    pub(crate) cause: FailureCause,
    pub(crate) helper: Option<InterruptDisposition>,
    pub(crate) author_cleanup: Option<io::Error>,
}

impl fmt::Debug for InputFailure<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("InputFailure")
            .field("cause", &self.cause)
            .field("helper", &self.helper)
            .field("author_cleanup", &self.author_cleanup)
            .finish_non_exhaustive()
    }
}

impl InputFailure<'_> {
    pub(crate) fn is_cancellation(&self) -> bool {
        match &self.cause {
            FailureCause::Cancelled(_)
            | FailureCause::Native {
                cancelled: true, ..
            }
            | FailureCause::Preflight(PreflightError::Cancelled)
            | FailureCause::Origin(CancellableOriginError::Cancelled)
            | FailureCause::Origin(CancellableOriginError::Inspection {
                source: badge_root::CancellableInspectionError::Cancelled,
                ..
            })
            | FailureCause::Interrupt(InterruptSetupFailure::Cancelled)
            | FailureCause::Start(StartFailure::Interrupt(InterruptSetupFailure::Cancelled)) => {
                true
            }
            FailureCause::Wait(failure) => {
                matches!(failure.cause(), InputCause::Cancelled(_))
            }
            FailureCause::Control(failure) => {
                matches!(failure.cause(), InputCause::Cancelled(_))
            }
            _ => false,
        }
    }

    pub(crate) fn cleanup_uncertain(&self) -> bool {
        matches!(
            self.helper,
            Some(InterruptDisposition::Uncertain | InterruptDisposition::ForeignEvidence)
        ) || match &self.cause {
            FailureCause::Wait(failure) => failure.terminal_cleanup_failed(),
            FailureCause::Control(failure) => failure.0.terminal_cleanup_failed(),
            FailureCause::CleanupUncertain => true,
            FailureCause::Preflight(PreflightError::Refused(
                PreflightRefusal::MetadataUnknown(crate::badge_provider::Unknown::Cleanup),
            )) => true,
            _ => false,
        } || self.author_cleanup.is_some()
    }

    pub(crate) fn indicator_clear_error(&self) -> Option<&io::Error> {
        match &self.cause {
            FailureCause::Wait(failure) => failure.terminal_cleanup().indicator_clear.as_ref(),
            FailureCause::Control(failure) => failure.0.terminal_cleanup().indicator_clear.as_ref(),
            _ => None,
        }
    }

    pub(crate) fn terminal_restore_error(&self) -> Option<&io::Error> {
        match &self.cause {
            FailureCause::Wait(failure) => failure.terminal_cleanup().terminal_restore.as_ref(),
            FailureCause::Control(failure) => {
                failure.0.terminal_cleanup().terminal_restore.as_ref()
            }
            _ => None,
        }
    }
}

/// Inactive production entry: permission cannot currently be acquired. Initial
/// target/schema checks and owner registration belong to main, before author
/// preparation. There is deliberately no registration, theme install or outro.
pub(crate) fn collect_init_input<'inv>(
    permission: &Permission,
    init: &PreparedInit,
    default_name: Option<&str>,
    session: &mut GuidedSession,
    author: &author_discovery::Preparation,
    owner: &'inv InvocationInterruptOwner,
) -> Result<PreparedInput<'inv>, InputFailure<'inv>> {
    let metadata = (|| {
        check_signal(owner)?;
        hydragen::compatibility::ensure_ready().map_err(|error| {
            FailureCause::Preflight(PreflightError::Fatal(
                badge_install::PreflightFatal::Schema(error),
            ))
        })?;
        session.begin_handoff_control();
        let metadata = super::collect_init_metadata(default_name, session, author)
            .map_err(|source| native_failure(session, NativeStage::Metadata, source))?;
        check_signal(owner)?;
        Ok(metadata)
    })();
    let result = match metadata {
        Ok(metadata) => collect_after_metadata(
            permission,
            init,
            metadata,
            session,
            owner,
            &mut NativeControls,
            badge_repository::inspect_cancellable,
            Preparation::start_in_phase,
            |preparation, owner, session| {
                shared::wait_for_metadata(
                    preparation,
                    owner,
                    ExplicitInteractionPolicy::Native,
                    session.presentation,
                    &session.invocation,
                )
            },
        ),
        Err(cause) => Err(InputFailure {
            owner,
            cause,
            helper: None,
            author_cleanup: None,
        }),
    };
    result.map_err(|mut failure| {
        // Close optional author work before main attempts failure reporting.
        failure.author_cleanup = author.close_and_snapshot().err();
        failure
    })
}

fn check_signal(owner: &InvocationInterruptOwner) -> Result<(), FailureCause> {
    if owner.signal_requested() {
        Err(FailureCause::Cancelled(CancelSource::OsSignal))
    } else {
        Ok(())
    }
}

fn native_failure(session: &GuidedSession, stage: NativeStage, source: io::Error) -> FailureCause {
    let cancelled = session.handoff_cancel_observed()
        && source.kind() == io::ErrorKind::Interrupted
        && source.raw_os_error().is_none()
        && source.get_ref().is_none();
    FailureCause::Native {
        stage,
        source,
        cancelled,
    }
}

// A small badge-specific control seam. Fixtures replace input, not validation,
// context binding, helper evidence or the maintained prospective planner.
trait Controls {
    fn consent(
        &mut self,
        session: &mut GuidedSession,
        owner: &InvocationInterruptOwner,
    ) -> Result<bool, FailureCause>;
    fn format(&mut self, session: &mut GuidedSession) -> Result<LayerManifestFormat, FailureCause>;
    fn fallback(
        &mut self,
        session: &mut GuidedSession,
        owner: &InvocationInterruptOwner,
    ) -> Result<bool, FailureCause>;
    fn readme(
        &mut self,
        session: &mut GuidedSession,
        owner: &InvocationInterruptOwner,
        offer: Option<&TryOffer>,
        after_try: bool,
    ) -> Result<Option<Readme>, FailureCause>;
    fn skipped(&mut self, session: &GuidedSession, reason: &SkipReason)
    -> Result<(), FailureCause>;
}

struct NativeControls;

impl Controls for NativeControls {
    fn consent(
        &mut self,
        session: &mut GuidedSession,
        owner: &InvocationInterruptOwner,
    ) -> Result<bool, FailureCause> {
        check_signal(owner)?;
        cliclack::log::info(
            "Badge setup may edit your README and add a read-only consistency workflow. It does not change GitHub settings.",
        )
        .map_err(|source| native_failure(session, NativeStage::BadgeConsent, source))?;
        session.begin_handoff_control();
        let result = cliclack::confirm(INSTALL_QUESTION)
            .initial_value(INSTALL_DEFAULT)
            .interact();
        let accepted =
            result.map_err(|source| native_failure(session, NativeStage::BadgeConsent, source))?;
        check_signal(owner)?;
        Ok(accepted)
    }

    fn format(&mut self, session: &mut GuidedSession) -> Result<LayerManifestFormat, FailureCause> {
        session.begin_handoff_control();
        super::collect_init_format()
            .map_err(|source| native_failure(session, NativeStage::Format, source))
    }

    fn fallback(
        &mut self,
        session: &mut GuidedSession,
        owner: &InvocationInterruptOwner,
    ) -> Result<bool, FailureCause> {
        shared::public_fallback_control(session, owner)
            .map_err(|failure| FailureCause::Control(ControlFailure(failure)))
    }

    fn readme(
        &mut self,
        session: &mut GuidedSession,
        owner: &InvocationInterruptOwner,
        offer: Option<&TryOffer>,
        after_try: bool,
    ) -> Result<Option<Readme>, FailureCause> {
        shared::readme_control(session, owner, offer, after_try)
            .map_err(|failure| FailureCause::Control(ControlFailure(failure)))
    }

    fn skipped(
        &mut self,
        session: &GuidedSession,
        reason: &SkipReason,
    ) -> Result<(), FailureCause> {
        cliclack::log::warning(format!(
            "Badge setup skipped because {}. Layer initialisation will continue; run hydragen repo install badge after creation to try again.",
            reason.explanation()
        ))
        .and_then(|()| io::stderr().lock().flush())
        .map_err(|source| native_failure(session, NativeStage::SkipFeedback, source))
    }
}

fn close_phase<T>(
    phase: ReadOnlyHelperPhase<'_>,
    result: Result<T, FailureCause>,
    helper: &mut Option<InterruptDisposition>,
) -> Result<T, FailureCause> {
    let stopped = phase.stop_observation();
    let disposition = phase.finish_after_stop(stopped);
    *helper = Some(disposition);
    // Keep a primary failure alongside cleanup uncertainty, not instead of it.
    let value = result?;
    match disposition {
        InterruptDisposition::Ready => Ok(value),
        InterruptDisposition::Cancelled => Err(FailureCause::Cancelled(CancelSource::OsSignal)),
        InterruptDisposition::Uncertain | InterruptDisposition::ForeignEvidence => {
            Err(FailureCause::CleanupUncertain)
        }
    }
}

fn optional_origin(error: &CancellableOriginError) -> bool {
    match error {
        CancellableOriginError::Origin(
            badge_repository::Error::Inspection(badge_repository::Inspection::Root(
                badge_root::Error::Cleanup,
            ))
            | badge_repository::Error::Inspection(badge_repository::Inspection::Runner {
                source: badge_root::Error::Cleanup,
                ..
            }),
        ) => false,
        CancellableOriginError::Origin(_) => true,
        CancellableOriginError::Inspection {
            source: badge_root::CancellableInspectionError::Inspection(error),
            ..
        } => *error != badge_root::Error::Cleanup,
        _ => false,
    }
}

fn optional_refusal(reason: &PreflightRefusal) -> bool {
    match reason {
        PreflightRefusal::MetadataUnknown(crate::badge_provider::Unknown::Cleanup) => false,
        PreflightRefusal::MetadataUnknown(_)
        | PreflightRefusal::MetadataExpired
        | PreflightRefusal::Local(_) => true,
        // Only ordinary source-safety/delivery/resource refusals are optional.
        // Identity disagreement is a hard binding failure; a requested dynamic
        // checker or an unhandled fallback decision is an orchestration failure.
        PreflightRefusal::Delivery(
            badge_install::DeliveryError::SourceSafety(_)
            | badge_install::DeliveryError::Resource(_)
            | badge_install::DeliveryError::Source(
                hydragen::badges::Error::Delivery(_) | hydragen::badges::Error::Resource(_),
            ),
        ) => true,
        // An internal binding failure or an unsupported orchestration request
        // must not be presented as ordinary optional discovery unavailability.
        _ => false,
    }
}

struct FrozenOrigin {
    directory: PathBuf,
    origin: GitHubOrigin,
}

#[allow(clippy::too_many_arguments)]
fn collect_after_metadata<'inv>(
    permission: &Permission,
    init: &PreparedInit,
    metadata: Metadata,
    session: &mut GuidedSession,
    owner: &'inv InvocationInterruptOwner,
    controls: &mut impl Controls,
    inspect: impl FnOnce(
        &Path,
        &ReadOnlyHelperPhase<'_>,
    ) -> Result<GitHubOrigin, CancellableOriginError>,
    start: impl FnOnce(GitHubOrigin, &ReadOnlyHelperPhase<'_>) -> Result<Preparation, StartFailure>,
    wait: impl FnOnce(
        &Preparation,
        &InvocationInterruptOwner,
        &GuidedSession,
    ) -> Result<MetadataWaitCompletion, MetadataWaitFailure>,
) -> Result<PreparedInput<'inv>, InputFailure<'inv>> {
    let mut helper = None;
    let result = (|| {
        check_signal(owner)?;
        // Fake controls cannot bypass complete schema-backed init validation.
        metadata
            .validate()
            .map_err(FailureCause::MetadataValidation)?;
        let phase = owner
            .begin_read_only_helpers()
            .map_err(FailureCause::Interrupt)?;
        let origin = inspect(init.directory(), &phase).map_err(FailureCause::Origin);
        let origin = close_phase(phase, origin, &mut helper);
        let (origin, without_badge) = match origin {
            Ok(origin) => {
                check_signal(owner)?;
                let accepted = controls.consent(session, owner)?;
                check_signal(owner)?;
                if accepted {
                    (
                        Some(FrozenOrigin {
                            directory: init.directory().to_owned(),
                            origin,
                        }),
                        Outcome::Prepared,
                    )
                } else {
                    (None, Outcome::Declined)
                }
            }
            Err(FailureCause::Origin(reason))
                if helper == Some(InterruptDisposition::Ready) && optional_origin(&reason) =>
            {
                (None, Outcome::NotOffered { reason })
            }
            Err(error) => return Err(error),
        };
        check_signal(owner)?;
        let format = controls.format(session)?;
        check_signal(owner)?;
        let Some(origin) = origin else {
            return Ok((format, None, None, without_badge));
        };

        let planned = plan_badge(
            permission,
            init,
            &metadata,
            format,
            origin,
            session,
            owner,
            controls,
            start,
            wait,
            &mut helper,
        );
        match planned {
            Ok((prepared, decisions)) => {
                check_signal(owner)?;
                Ok((format, Some(prepared), Some(decisions), Outcome::Prepared))
            }
            Err(FailureCause::Preflight(PreflightError::Refused(reason)))
                if helper == Some(InterruptDisposition::Ready) && optional_refusal(&reason) =>
            {
                check_signal(owner)?;
                let reason = SkipReason::Preflight(reason);
                controls.skipped(session, &reason)?;
                check_signal(owner)?;
                Ok((format, None, None, Outcome::Skipped { reason }))
            }
            Err(FailureCause::Declined(consent)) => {
                check_signal(owner)?;
                let reason = SkipReason::Declined(consent);
                controls.skipped(session, &reason)?;
                check_signal(owner)?;
                Ok((format, None, None, Outcome::Skipped { reason }))
            }
            Err(error) => Err(error),
        }
    })();
    match result {
        Ok((format, badge, used_decisions, outcome)) => Ok(PreparedInput {
            input: InitInput { metadata, format },
            badge,
            used_decisions,
            outcome,
            owner,
        }),
        Err(cause) => Err(InputFailure {
            owner,
            cause,
            helper,
            author_cleanup: None,
        }),
    }
}

#[allow(clippy::too_many_arguments)]
fn plan_badge(
    permission: &Permission,
    init: &PreparedInit,
    metadata: &Metadata,
    format: LayerManifestFormat,
    frozen: FrozenOrigin,
    session: &mut GuidedSession,
    owner: &InvocationInterruptOwner,
    controls: &mut impl Controls,
    start: impl FnOnce(GitHubOrigin, &ReadOnlyHelperPhase<'_>) -> Result<Preparation, StartFailure>,
    wait: impl FnOnce(
        &Preparation,
        &InvocationInterruptOwner,
        &GuidedSession,
    ) -> Result<MetadataWaitCompletion, MetadataWaitFailure>,
    helper: &mut Option<InterruptDisposition>,
) -> Result<(PreparedProspective, UsedExplicitDecisions), FailureCause> {
    // The one origin inspection already used this same prepared directory.
    // This supplier returns frozen evidence, never another Git observation.
    if init.directory() != frozen.directory.as_path() {
        return Err(FailureCause::FrozenRootMismatch);
    }
    // inspect_prospective_with supplies exactly init.directory(), already
    // compared with the retained inspection directory above.
    let local = init_plan::inspect_prospective_with(init, metadata, format, |_| Ok(frozen.origin))
        .map_err(FailureCause::Inspection)?;
    check_signal(owner)?;
    let phase = owner
        .begin_read_only_helpers()
        .map_err(FailureCause::Interrupt)?;
    let work = (|| {
        let preparation = start(local.origin().clone(), &phase).map_err(FailureCause::Start)?;
        let waited = wait(&preparation, owner, session);
        let retained = match &waited {
            Ok(completed) => phase.retain_lookup_stop(&completed.stop),
            Err(failure) => phase.retain_lookup_stop(failure.stop()),
        };
        let completed = waited.map_err(FailureCause::Wait)?;
        if retained.is_err() {
            return Err(FailureCause::CleanupUncertain);
        }
        Ok(completed.outcome)
    })();
    let outcome = close_phase(phase, work, helper)?;
    check_signal(owner)?;
    if outcome == crate::badge_provider::MetadataOutcome::Cancelled {
        // Worker stop alone is not evidence of deliberate user cancellation.
        return Err(FailureCause::UnexpectedPreparationStop);
    }
    let context = local
        .complete_metadata(outcome)
        .map_err(FailureCause::Preflight)?;
    let mut decisions = UsedExplicitDecisions {
        public_fallback: Fallback::NotGranted,
        readme: Readme::AutomaticOnly,
        tried_then_manual: false,
    };
    // Fallback, Try, fresh Manual, then Ready: at most four preparations.
    for _ in 0..4 {
        check_signal(owner)?;
        let prepared = init_plan::prepare_prospective(
            ProspectiveRequest {
                release: &permission.release,
            },
            context
                .automatic_choices()
                .with_public_fallback_authority(decisions.public_fallback)
                .with_readme_choice(decisions.readme),
        )
        .map_err(FailureCause::Preflight)?;
        check_signal(owner)?;
        match prepared {
            ProspectivePreparation::Ready(prepared) => return Ok((prepared, decisions)),
            ProspectivePreparation::NeedsPublicFallback { .. } => {
                if decisions.public_fallback != Fallback::NotGranted {
                    return Err(FailureCause::InvalidTransition);
                }
                let accepted = controls.fallback(session, owner)?;
                check_signal(owner)?;
                if !accepted {
                    return Err(FailureCause::Declined(Consent::PublicFallback));
                }
                decisions.public_fallback = Fallback::GrantedForUnavailableDefaultRef;
            }
            ProspectivePreparation::NeedsReadmeDecision { handoff } => {
                let after_try =
                    decisions.readme == Readme::TryAddingAnyway && !decisions.tried_then_manual;
                if decisions.readme != Readme::AutomaticOnly && !after_try {
                    return Err(FailureCause::InvalidTransition);
                }
                let choice = controls.readme(session, owner, handoff.try_offer(), after_try)?;
                check_signal(owner)?;
                let Some(choice) = choice else {
                    return Err(FailureCause::Declined(Consent::ManualInsertion));
                };
                match (decisions.readme, choice) {
                    (Readme::AutomaticOnly, Readme::ManualHandoff | Readme::TryAddingAnyway) => {}
                    (Readme::TryAddingAnyway, Readme::ManualHandoff) if after_try => {
                        decisions.tried_then_manual = true;
                    }
                    _ => return Err(FailureCause::InvalidTransition),
                }
                decisions.readme = choice;
            }
        }
    }
    Err(FailureCause::InvalidTransition)
}

/// Parent-driven native lifecycle fixture only. It skips unrelated identity
/// discovery/metadata questions but uses the real consent, format, preparation
/// wait and scoped decision controls. No production permission can reach it.
#[cfg(test)]
pub(crate) fn prepare_command_fixture<'inv>(
    init: &PreparedInit,
    session: &mut GuidedSession,
    owner: &'inv InvocationInterruptOwner,
    provider_starts: &std::cell::Cell<usize>,
) -> Result<PreparedInput<'inv>, InputFailure<'inv>> {
    let permission = Permission {
        release: hydragen::badges::workflow::ReleaseParameters::new(
            env!("CARGO_PKG_VERSION"),
            env!("CARGO_PKG_VERSION"),
            "1234567890abcdef1234567890abcdef12345678",
        )
        .expect("lexical test-only release identity"),
    };
    let metadata = Metadata {
        name: "example-layer".into(),
        author: Some(
            serde_json::from_value(serde_json::json!({
                "name": "  Accepted Author  ",
                "email": "author@example.com",
                "url": "https://example.com/author",
                "credit": {"role": "maintainer"}
            }))
            .unwrap(),
        ),
        description: Some("  Accepted description\nwith a second line.  ".into()),
    };
    let origin = badge_repository::fixture_origin(b"https://github.com/team/repo.git\n").unwrap();
    let expected_directory = init.directory().to_owned();
    super::open_guided("Initialise a layer", &session.invocation).map_err(|source| {
        InputFailure {
            owner,
            cause: native_failure(session, NativeStage::Metadata, source),
            helper: None,
            author_cleanup: None,
        }
    })?;
    collect_after_metadata(
        &permission,
        init,
        metadata,
        session,
        owner,
        &mut NativeControls,
        move |directory, _| {
            assert_eq!(directory, expected_directory);
            Ok(origin)
        },
        |frozen_origin, phase| {
            assert_eq!(frozen_origin.owner(), "team");
            assert_eq!(frozen_origin.repository(), "repo");
            let metadata = crate::badge_provider::fixture_metadata(
                &frozen_origin,
                crate::badge_provider::Source::GitHubCli,
                r#"{"data":{"repository":{"owner":{"login":"team"},"name":"repo","nameWithOwner":"team/repo","visibility":"PRIVATE","isPrivate":true,"isEmpty":false,"defaultBranchRef":{"name":"main"}}}}"#,
            ).unwrap();
            // Count only this actual successful worker-start supplier. Preparing
            // fixture data and declining consent must not increment the counter.
            let preparation = Preparation::start_fixture_in_phase(phase, move |_| {
                crate::badge_provider::MetadataOutcome::Known(metadata)
            })?;
            provider_starts.set(provider_starts.get() + 1);
            Ok(preparation)
        },
        |preparation, owner, session| {
            shared::wait_for_metadata(
                preparation,
                owner,
                ExplicitInteractionPolicy::Native,
                session.presentation,
                &session.invocation,
            )
        },
    )
}

#[cfg(test)]
#[path = "badge_init_flow_checks.rs"]
mod tests;
