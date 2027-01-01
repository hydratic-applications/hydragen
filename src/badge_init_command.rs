//! Guided-init coordinator, a child of badge_install_command so enforcement
//! policy is shared without using the explicit command's completion.
use std::{error::Error, fmt, io, io::Write, path::PathBuf};

use hydragen::{CreatedLayerManifest, PreparedInit};

use super::{
    Cause, LocalCommand, OriginalTarget, RemoteCompletion, RequestedCommand, SelectedIntent,
    badge_enforcement, badge_repository, choice, enforcement, install,
};
use crate::{
    author_discovery,
    badge_install_execute::{RetainedContext, init as execution},
    badge_interrupt::{InterruptBaseline, InterruptSetupFailure, InvocationInterruptOwner},
    diagnostic_body::{Diagnostic, DiagnosticText as Text, Supporting},
    diagnostic_paths::{PathContext, PathRole},
    interaction::{
        self, GuidedSession, Mode,
        badge_init_flow::{self as input, Permission},
    },
    presentation::{InvocationOutput, Presentation, Severity},
};

#[cfg(all(test, unix))]
#[path = "badge_init_command_terminal.rs"]
mod terminal_tests;

/// Both the owner and the actual session survive until main finishes diagnostic
/// delivery. Borrowed adapter failures are detached while their owner is alive.
pub(crate) struct InvocationError {
    owner: Option<InvocationInterruptOwner>,
    failure: DetachedFailure,
}

struct DetachedFailure {
    diagnostic: Diagnostic,
    session: Option<GuidedSession>,
    source: Option<Box<dyn Error>>,
    input_cause: Option<input::FailureCause>,
    ledger: Option<install::Ledger>,
    created: Option<PathBuf>,
    reported_cancellation: bool,
}

impl fmt::Debug for DetachedFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DetachedInitFailure")
            .field("diagnostic", &self.diagnostic.body())
            .field("created", &self.created)
            .field("ledger", &self.ledger)
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for InvocationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BadgeInitInvocationError")
            .field("retains_owner", &self.owner.is_some())
            .field("retains_session", &self.failure.session.is_some())
            .field("input_cause", &self.failure.input_cause)
            .field("ledger", &self.failure.ledger)
            .field("created", &self.failure.created)
            .finish_non_exhaustive()
    }
}

impl fmt::Display for InvocationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.failure.diagnostic.body())
    }
}

impl Error for InvocationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.failure.source.as_deref()
    }
}

impl InvocationError {
    pub(crate) fn diagnostic_root(&self) -> Option<&std::path::Path> {
        self.failure
            .created
            .as_deref()
            .and_then(std::path::Path::parent)
    }

    pub(crate) fn diagnostic(&self) -> &Diagnostic {
        &self.failure.diagnostic
    }

    pub(crate) fn diagnostic_in(&self, paths: &PathContext) -> Diagnostic {
        // Rebuild path-bearing owned failures from retained facts. Cached-only
        // input failures keep their typed roles and literal/prose runs intact.
        let mut model = match self.failure.source.as_deref() {
            Some(source) if source.is::<super::Failure>() => source
                .downcast_ref::<super::Failure>()
                .unwrap()
                .diagnostic_in(paths),
            Some(source) if source.is::<execution::OwnedInitLocalFailure>() => source
                .downcast_ref::<execution::OwnedInitLocalFailure>()
                .unwrap()
                .diagnostic_in(paths),
            Some(source) if source.is::<hydragen::InitCreationError>() => {
                crate::diagnostics::init_creation_in(
                    source
                        .downcast_ref::<hydragen::InitCreationError>()
                        .unwrap(),
                    paths,
                )
            }
            _ => self.failure.diagnostic.clone(),
        };
        // The init-specific recovery is authored when detaching and must not be
        // replaced by the explicit-install recovery used by its retained source.
        model.correction = self.failure.diagnostic.correction.clone();
        model
    }

    pub(crate) fn is_reported_cancellation(&self) -> bool {
        self.failure.reported_cancellation
    }
}

impl DetachedFailure {
    fn before(diagnostic: Diagnostic, session: Option<GuidedSession>) -> Self {
        Self {
            diagnostic,
            session,
            source: None,
            input_cause: None,
            ledger: None,
            created: None,
            reported_cancellation: false,
        }
    }
}

pub(crate) struct Route {
    permission: Permission,
    owner: InvocationInterruptOwner,
}

/// Called only after init's original safety and schema checks. Permission None
/// must not even attempt registration. Safe baseline refusals omit the optional
/// feature; uncertain/partial registration and ownership errors are fatal.
pub(crate) fn route(mode: Mode) -> Result<Option<Route>, InvocationError> {
    route_using(Permission::for_mode(mode), || {
        #[cfg(unix)]
        let baseline = InterruptBaseline::UnixApplicationOwnedDefault;
        #[cfg(windows)]
        let baseline = InterruptBaseline::WindowsApplicationOwnedStartup;
        #[cfg(not(any(unix, windows)))]
        let baseline = InterruptBaseline::Unverified;
        InvocationInterruptOwner::register(baseline)
    })
    .map(|route| route.map(|(permission, owner)| Route { permission, owner }))
}

fn route_using<P>(
    permission: Option<P>,
    register: impl FnOnce() -> Result<InvocationInterruptOwner, InterruptSetupFailure>,
) -> Result<Option<(P, InvocationInterruptOwner)>, InvocationError> {
    let Some(permission) = permission else {
        return Ok(None);
    };
    match register() {
        Ok(owner) => Ok(Some((permission, owner))),
        Err(
            InterruptSetupFailure::UnsupportedBaseline
            | InterruptSetupFailure::Ignored
            | InterruptSetupFailure::Custom
            | InterruptSetupFailure::Blocked,
        ) => Ok(None),
        Err(cause) => {
            let mut diagnostic =
                Diagnostic::new(Text::prose("Could not safely start layer initialisation."));
            diagnostic
                .details
                .push(super::interrupt_diagnostic_text(&cause));
            diagnostic.state = Some(Text::prose(
                "No files were changed. No author or badge helpers were started.",
            ));
            Err(InvocationError {
                owner: None,
                failure: DetachedFailure::before(diagnostic, None),
            })
        }
    }
}

pub(crate) fn run(
    route: Route,
    prepared: PreparedInit,
    presentation: Presentation,
    invocation: &InvocationOutput,
    start: impl FnOnce(&std::path::Path) -> io::Result<author_discovery::Preparation>,
) -> Result<(), InvocationError> {
    let Route { permission, owner } = route;
    let result = run_owned(
        &permission,
        &owner,
        prepared,
        presentation,
        invocation,
        start,
    );
    result.map_err(|failure| InvocationError {
        owner: Some(owner),
        failure,
    })
}

fn run_owned(
    permission: &Permission,
    owner: &InvocationInterruptOwner,
    prepared: PreparedInit,
    presentation: Presentation,
    invocation: &InvocationOutput,
    start: impl FnOnce(&std::path::Path) -> io::Result<author_discovery::Preparation>,
) -> Result<(), DetachedFailure> {
    if owner.signal_requested() {
        return Err(cancelled_before(None));
    }
    // The original prepare_author boundary still owns suggestion derivation and
    // author startup; the route already owns interrupts before any worker starts.
    let author = prepare_enabled_author(owner, &prepared, start).map_err(|failure| {
        let AuthorStartFailure::Source(source) = failure else {
            return cancelled_before(None);
        };
        let mut diagnostic =
            Diagnostic::new(Text::prose("Could not prepare layer initialisation."));
        diagnostic.details.field(
            "Cause:",
            hydragen::diagnostic_text::display(&source).to_string(),
        );
        diagnostic.state = Some(Text::prose("No files were changed."));
        let mut failure = DetachedFailure::before(diagnostic, None);
        failure.source = Some(Box::new(source));
        failure
    })?;
    let mut session = GuidedSession::install_with(presentation, invocation);
    let collected = input::collect_init_input(
        permission,
        &prepared,
        author.0.as_deref(),
        &mut session,
        &author.1,
        owner,
    );
    let collected = match collected {
        Ok(collected) => collected,
        Err(failure) => {
            return Err(detach_input_in(
                failure,
                session,
                &PathContext::new(Some(prepared.directory()), Some(prepared.directory())),
            ));
        }
    };
    // This also observes cleanup failures on the successful input route before
    // any layer manifest or managed badge file can be created.
    if let Err(source) = author.1.close_and_snapshot() {
        let mut diagnostic =
            Diagnostic::new(Text::prose("Could not confirm author helper cleanup."));
        diagnostic.details.field(
            "Cause:",
            hydragen::diagnostic_text::display(&source).to_string(),
        );
        diagnostic.state = Some(Text::prose("No files were changed."));
        let mut failure = DetachedFailure::before(diagnostic, Some(session));
        failure.source = Some(Box::new(source));
        return Err(failure);
    }
    run_collected(
        prepared,
        collected,
        session,
        presentation,
        invocation,
        &mut io::stderr().lock(),
        hydragen::create_init,
        |created| crate::diagnostics::report_observation(created, presentation, invocation),
        |local, created, owner, stderr| {
            complete_local(local, created, owner, presentation, invocation, stderr)
        },
    )
}

enum AuthorStartFailure {
    Cancelled,
    Source(io::Error),
}

fn prepare_enabled_author(
    owner: &InvocationInterruptOwner,
    prepared: &PreparedInit,
    start: impl FnOnce(&std::path::Path) -> io::Result<author_discovery::Preparation>,
) -> Result<
    (
        crate::name_suggestion::NameSuggestion,
        author_discovery::Preparation,
    ),
    AuthorStartFailure,
> {
    // Requiring the already-registered owner here makes the startup ordering
    // testable without a release selector or an environment-controlled bypass.
    if owner.signal_requested() {
        return Err(AuthorStartFailure::Cancelled);
    }
    crate::prepare_author(
        Mode::Guided,
        prepared.directory(),
        hydragen::compatibility::ensure_ready,
        start,
    )
    .map(|author| author.expect("guided author preparation"))
    .map_err(AuthorStartFailure::Source)
}

/// This boundary preserves the original PreparedInit until disclosure succeeds.
/// Tests substitute creation/observation, not permission, owner or a badge plan.
#[allow(clippy::too_many_arguments)]
fn run_collected<'inv, W: Write>(
    prepared: PreparedInit,
    collected: input::PreparedInput<'inv>,
    session: GuidedSession,
    presentation: Presentation,
    invocation: &InvocationOutput,
    stderr: &mut W,
    create: impl FnOnce(
        PreparedInit,
        &hydragen::Metadata,
        hydragen::LayerManifestFormat,
    ) -> Result<CreatedLayerManifest, hydragen::InitCreationError>,
    observe: impl FnOnce(&CreatedLayerManifest),
    complete: impl FnOnce(
        LocalCommand,
        &CreatedLayerManifest,
        &InvocationInterruptOwner,
        &mut W,
    ) -> Result<(), DetachedFailure>,
) -> Result<(), DetachedFailure> {
    run_collected_using(
        prepared,
        collected,
        session,
        presentation,
        invocation,
        stderr,
        create,
        observe,
        |receipt, created| receipt.execute_after_created(created),
        complete,
    )
}

/// The production wrapper supplies the fixed consuming init endpoint. Native
/// fixtures may substitute only its desktop-inert cfg(test) sibling; both keep
/// exclusive creation, observation and the real prospective executor here.
#[allow(clippy::too_many_arguments)]
fn run_collected_using<'inv, W: Write>(
    prepared: PreparedInit,
    collected: input::PreparedInput<'inv>,
    session: GuidedSession,
    presentation: Presentation,
    invocation: &InvocationOutput,
    stderr: &mut W,
    create: impl FnOnce(
        PreparedInit,
        &hydragen::Metadata,
        hydragen::LayerManifestFormat,
    ) -> Result<CreatedLayerManifest, hydragen::InitCreationError>,
    observe: impl FnOnce(&CreatedLayerManifest),
    execute: impl FnOnce(
        execution::DisclosedInit<'inv>,
        &CreatedLayerManifest,
    ) -> Result<
        crate::badge_install_execute::ReadyLocal,
        execution::InitLocalFailure<'inv>,
    >,
    complete: impl FnOnce(
        LocalCommand,
        &CreatedLayerManifest,
        &InvocationInterruptOwner,
        &mut W,
    ) -> Result<(), DetachedFailure>,
) -> Result<(), DetachedFailure> {
    let input::PreparedInput {
        input: interaction::InitInput { metadata, format },
        badge,
        used_decisions,
        owner,
        ..
    } = collected;
    let Some(badge) = badge else {
        if owner.signal_requested() {
            return Err(cancelled_before(Some(session)));
        }
        let created = match create(prepared, &metadata, format) {
            Ok(created) => created,
            Err(source) => {
                return Err(creation_failure(
                    source,
                    Some(session),
                    presentation,
                    invocation,
                ));
            }
        };
        observe(&created);
        return finish_layer_manifest_only(session, &created, presentation);
    };
    // Capture the original root and identity BEFORE consuming the plan. Never
    // derive an enforcement target from a later README path or fresh origin.
    let target = OriginalTarget {
        root: prepared.directory().to_owned(),
        owner: badge.original_repository().owner().to_owned(),
        repository: badge.original_repository().repository().to_owned(),
    };
    let Some(used_decisions) = used_decisions else {
        let mut diagnostic = Diagnostic::new(Text::prose(
            "The badge plan is missing its recorded decisions.",
        ));
        diagnostic.state = Some(Text::prose("No files were changed."));
        return Err(DetachedFailure::before(diagnostic, Some(session)));
    };
    let context = RetainedContext {
        discoveries: Vec::new(),
        used_public_fallback: used_decisions.public_fallback,
        used_readme_decision: used_decisions.readme,
        intent: install::RequireCheck::Omitted,
        session: Some(session),
        interaction_allowed: true,
    };
    let mut receipt = match execution::disclose_before_create(
        badge,
        context,
        owner,
        presentation,
        invocation,
        stderr,
    ) {
        Ok(receipt) => receipt,
        Err(mut failure) => {
            let mut diagnostic = Diagnostic::new(Text::prose(match failure.cause() {
                execution::PrecreationCause::Cancelled => "Layer initialisation cancelled.",
                _ => "Could not disclose support badge setup before layer creation.",
            }));
            if let execution::PrecreationCause::Disclosure(source) = failure.cause() {
                diagnostic.details.field(
                    "Cause:",
                    hydragen::diagnostic_text::display(source).to_string(),
                );
            }
            diagnostic.state = Some(Text::prose("No files were changed."));
            return Err(DetachedFailure::before(diagnostic, failure.take_session()));
        }
    };
    // Keep the receipt and its session alive if exclusive creation fails. The
    // InitCreationError retains PossiblyPartial rather than becoming "no change".
    let created = match create(prepared, &metadata, format) {
        Ok(created) => created,
        Err(source) => {
            let session = receipt.take_session();
            return Err(creation_failure(source, session, presentation, invocation));
        }
    };
    observe(&created);
    let ready = match execute(receipt, &created) {
        Ok(ready) => ready,
        Err(failure) => {
            // Remove only the invocation-owner borrow. Keep the original typed
            // execution/verification/handoff failure, including Installed and
            // copy/cleanup facts, rather than retaining just its presentation.
            let mut failure = failure.into_owned();
            let diagnostic = failure.diagnostic();
            let ledger = failure.ledger().cloned();
            let reported_cancellation = failure.is_reported_cancellation();
            let session = failure.take_session();
            let mut detached = DetachedFailure::before(diagnostic, session);
            detached.ledger = ledger;
            detached.created = Some(created.path);
            detached.reported_cancellation = reported_cancellation;
            detached.source = Some(Box::new(failure));
            return Err(detached);
        }
    };
    complete(
        LocalCommand {
            ready,
            target,
            used_decisions,
            remote_readme: None,
        },
        &created,
        owner,
        stderr,
    )
}

fn creation_failure(
    source: hydragen::InitCreationError,
    session: Option<GuidedSession>,
    presentation: Presentation,
    invocation: &InvocationOutput,
) -> DetachedFailure {
    if let Some(discovery) = &source.discovery {
        crate::diagnostics::warn_duplicates_in(
            discovery,
            Some(&discovery.directory),
            &discovery.directory,
            presentation,
            invocation,
        );
    }
    // Reuse the maintained typed init creation adapter, including partial-file
    // recovery; do not interpret its English to choose a write state.
    let mut diagnostic = crate::diagnostics::init_creation(&source);
    if source.state == hydragen::InitCreationState::PossiblyPartial {
        diagnostic.correction = Some(Text::prose(
            "Inspect the reported partial layer manifest and retain any useful content before continuing. Badge writes were not attempted; do not rerun init over that file.",
        ));
    }
    let mut failure = DetachedFailure::before(diagnostic, session);
    failure.source = Some(Box::new(source));
    failure
}

fn cancelled_before(session: Option<GuidedSession>) -> DetachedFailure {
    let mut diagnostic = Diagnostic::new(Text::prose("Layer initialisation cancelled."));
    diagnostic.state = Some(Text::prose("No files were changed."));
    DetachedFailure::before(diagnostic, session)
}

#[cfg(test)]
fn detach_input(failure: input::InputFailure<'_>, session: GuidedSession) -> DetachedFailure {
    detach_input_in(failure, session, &PathContext::default())
}

fn detach_input_in(
    failure: input::InputFailure<'_>,
    session: GuidedSession,
    paths: &PathContext,
) -> DetachedFailure {
    let mut diagnostic = Diagnostic::new(Text::prose(if failure.is_cancellation() {
        "Layer initialisation cancelled."
    } else {
        "Could not collect layer initialisation input."
    }));
    if failure.cleanup_uncertain() {
        diagnostic.details.push(Text::prose(
            "Helper or terminal cleanup could not be confirmed.",
        ));
    }
    if let Some(source) = failure.indicator_clear_error() {
        diagnostic.details.field(
            "Progress cleanup:",
            hydragen::diagnostic_text::display(source).to_string(),
        );
    }
    if let Some(source) = failure.terminal_restore_error() {
        diagnostic.details.field(
            "Terminal restoration:",
            hydragen::diagnostic_text::display(source).to_string(),
        );
    }
    if let Some(source) = &failure.author_cleanup {
        diagnostic.details.field(
            "Author cleanup:",
            hydragen::diagnostic_text::display(source).to_string(),
        );
    }
    match &failure.cause {
        input::FailureCause::Native { source, .. } => diagnostic.details.field(
            "Input:",
            hydragen::diagnostic_text::display(source).to_string(),
        ),
        input::FailureCause::Interrupt(error) => diagnostic
            .details
            .push(super::interrupt_diagnostic_text(error)),
        input::FailureCause::Origin(error) => diagnostic
            .details
            .push(super::origin_diagnostic_text(error)),
        input::FailureCause::MetadataValidation(error) => diagnostic.details.field(
            "Metadata:",
            hydragen::diagnostic_text::display(error).to_string(),
        ),
        input::FailureCause::Preflight(error) => {
            append_preflight(error, paths, &mut diagnostic.details)
        }
        input::FailureCause::Start(error) => start_details(error, &mut diagnostic.details),
        input::FailureCause::Wait(error) => {
            shared_input_details_in(error.cause(), paths, &mut diagnostic.details)
        }
        input::FailureCause::Control(error) => {
            shared_input_details_in(error.cause(), paths, &mut diagnostic.details);
            if let Some(source) = error.cancellation_input_error() {
                diagnostic.details.field(
                    "Cancellation input:",
                    hydragen::diagnostic_text::display(source).to_string(),
                );
            }
        }
        input::FailureCause::Inspection(
            crate::badge_install::init_plan::InspectionFailure::Origin(error),
        ) => diagnostic
            .details
            .push(super::origin_diagnostic_text(error)),
        input::FailureCause::Inspection(
            crate::badge_install::init_plan::InspectionFailure::Preflight(error),
        ) => append_preflight(error, paths, &mut diagnostic.details),
        input::FailureCause::FrozenRootMismatch => diagnostic.details.push(Text::prose(
            "The prepared directory did not match the retained origin inspection.",
        )),
        input::FailureCause::UnexpectedPreparationStop => diagnostic.details.push(Text::prose(
            "Repository metadata preparation stopped without a user-cancellation observation.",
        )),
        input::FailureCause::InvalidTransition => diagnostic.details.push(Text::prose(
            "Badge preparation returned an unexpected decision transition.",
        )),
        _ => (),
    }
    diagnostic.state = Some(Text::prose("No files were changed."));
    let mut detached = DetachedFailure::before(diagnostic, Some(session));
    detached.input_cause = Some(failure.cause);
    detached
}

fn start_details(error: &crate::badge_preparation::StartFailure, details: &mut Supporting) {
    match error {
        crate::badge_preparation::StartFailure::Interrupt(error) => {
            details.push(super::interrupt_diagnostic_text(error))
        }
        crate::badge_preparation::StartFailure::Worker(source) => {
            details.push(Text::prose(
                "Could not start repository metadata preparation.",
            ));
            details.field(
                "Cause:",
                hydragen::diagnostic_text::display(source).to_string(),
            );
        }
    }
}

#[cfg(test)]
fn shared_input_details(
    cause: &crate::interaction::badge_install_flow::InputCause,
    details: &mut Supporting,
) {
    shared_input_details_in(cause, &PathContext::default(), details)
}

fn shared_input_details_in(
    cause: &crate::interaction::badge_install_flow::InputCause,
    paths: &PathContext,
    details: &mut Supporting,
) {
    use crate::interaction::badge_install_flow::InputCause;
    match cause {
        InputCause::Cancelled(_) => (),
        InputCause::Declined(_) => details.push(Text::prose(
            "The required badge preparation choice was declined.",
        )),
        InputCause::InteractionRequired(_) => details.push(Text::prose(
            "Badge preparation requires an explicit terminal choice.",
        )),
        InputCause::Interrupt(error) => details.push(super::interrupt_diagnostic_text(error)),
        InputCause::Origin(error) => details.push(super::origin_diagnostic_text(error)),
        InputCause::Start(error) => start_details(error, details),
        InputCause::Preflight(error) => append_preflight(error, paths, details),
        InputCause::Terminal { source, .. } => details.field(
            "Terminal input or output:",
            hydragen::diagnostic_text::display(source).to_string(),
        ),
        InputCause::CleanupUncertain => details.push(Text::prose(
            "Repository helper cleanup could not be confirmed.",
        )),
        InputCause::UnexpectedPreparationStop => details.push(Text::prose(
            "Repository metadata preparation stopped without a usable owned result.",
        )),
        InputCause::InvalidTransition => details.push(Text::prose(
            "Badge preparation returned an unexpected decision transition.",
        )),
    }
}

fn append_preflight(
    error: &crate::badge_install::PreflightError,
    paths: &PathContext,
    details: &mut Supporting,
) {
    let model = crate::diagnostics::badge_install_preflight_in(error, paths);
    details.push(model.summary);
    details.extend(model.details);
    if let Some(correction) = model.correction {
        details.field("Recovery:", correction);
    }
}

fn complete_local(
    local: LocalCommand,
    created: &CreatedLayerManifest,
    owner: &InvocationInterruptOwner,
    presentation: Presentation,
    invocation: &InvocationOutput,
    stderr: &mut impl Write,
) -> Result<(), DetachedFailure> {
    complete_local_using(
        local,
        created,
        presentation,
        invocation,
        stderr,
        |ready| super::select_intent(ready, owner, presentation, invocation),
        |requested, stderr| {
            super::run_requested_phase_using(
                requested,
                owner,
                presentation,
                invocation,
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
        },
        |local, remote, configured| finish_local(local, remote, configured, created, presentation),
    )
}

#[allow(clippy::too_many_arguments)]
fn complete_local_using<W: Write>(
    mut local: LocalCommand,
    created: &CreatedLayerManifest,
    presentation: Presentation,
    invocation: &InvocationOutput,
    stderr: &mut W,
    select: impl FnOnce(&mut crate::badge_install_execute::ReadyLocal) -> Result<SelectedIntent, Cause>,
    requested: impl FnOnce(RequestedCommand, &mut W) -> Result<super::ReadyEnforcement, super::Failure>,
    finish: impl FnOnce(
        LocalCommand,
        RemoteCompletion,
        Option<crate::badge_enforcement::EnforcementOutcome>,
    ) -> Result<(), DetachedFailure>,
) -> Result<(), DetachedFailure> {
    let selected = match select(&mut local.ready) {
        Ok(selected) => selected,
        Err(cause) => {
            return Err(after_local(
                super::fail_after_local(
                    local,
                    RemoteCompletion::Uninspected,
                    cause,
                    presentation,
                    invocation,
                    stderr,
                ),
                created,
            ));
        }
    };
    // Omission starts no Control, enforcement phase, origin query or API work.
    let (local, remote, configured) = match selected {
        SelectedIntent::Omitted => (local, RemoteCompletion::Uninspected, None),
        selected => {
            let result = requested(RequestedCommand { local, selected }, stderr);
            match result {
                Ok(done) => (done.local, done.remote, Some(done.configured)),
                Err(failure) => return Err(after_local(failure, created)),
            }
        }
    };
    finish(local, remote, configured)
}

fn after_local(failure: super::Failure, created: &CreatedLayerManifest) -> DetachedFailure {
    let mut diagnostic = failure.diagnostic();
    diagnostic.correction = Some(Text::prose("Keep the created layer manifest and inspect retained local files and reported remote state before continuing with ").then_literal("hydragen repo install badge").then_prose(". Do not rerun init. Manual README edits were not undone."));
    let ledger = Some(failure.local().installed().ledger.clone());
    let reported_cancellation = failure.is_reported_cancellation();
    // The owned parent Failure retains its session and all semantic remote facts.
    let mut detached = DetachedFailure::before(diagnostic, None);
    detached.source = Some(Box::new(failure));
    detached.ledger = ledger;
    detached.created = Some(created.path.clone());
    detached.reported_cancellation = reported_cancellation;
    detached
}

fn layer_manifest_message(created: &CreatedLayerManifest) -> String {
    format!(
        "Layer initialised, layer manifest created at: {}",
        hydragen::diagnostic_text::display(
            created
                .path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
        ),
    )
}

fn finish_layer_manifest_only(
    session: GuidedSession,
    created: &CreatedLayerManifest,
    presentation: Presentation,
) -> Result<(), DetachedFailure> {
    let result = choice::finish(
        &session,
        &presentation.diagnostic_parts(Severity::Success, &[layer_manifest_message(created)], ""),
    );
    result.map_err(|source| {
        let mut diagnostic = Diagnostic::new(Text::prose(
            "Could not report the layer initialisation result.",
        ));
        diagnostic.details.field(
            "Cause:",
            hydragen::diagnostic_text::display(&source).to_string(),
        );
        diagnostic.details.field(
            "Layer manifest already created:",
            PathContext::selected(&created.path).path(&created.path, PathRole::FileSystem),
        );
        diagnostic.correction = Some(Text::prose(
            "Keep the created layer manifest; do not rerun init.",
        ));
        let mut failure = DetachedFailure::before(diagnostic, Some(session));
        failure.created = Some(created.path.clone());
        failure.source = Some(Box::new(source));
        failure
    })
}

fn finish_local(
    local: LocalCommand,
    remote: RemoteCompletion,
    configured: Option<crate::badge_enforcement::EnforcementOutcome>,
    created: &CreatedLayerManifest,
    presentation: Presentation,
) -> Result<(), DetachedFailure> {
    finish_local_using(
        local,
        remote,
        configured,
        created,
        presentation,
        choice::finish,
    )
}

fn finish_local_using(
    mut local: LocalCommand,
    remote: RemoteCompletion,
    configured: Option<crate::badge_enforcement::EnforcementOutcome>,
    created: &CreatedLayerManifest,
    presentation: Presentation,
    deliver: impl FnOnce(&GuidedSession, &str) -> io::Result<()>,
) -> Result<(), DetachedFailure> {
    let (headline, supporting) = init_completion(&local, remote, created);
    let supporting = supporting
        .iter()
        .map(|line| format!("  {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    let message = presentation.diagnostic_parts(Severity::Success, &[headline], &supporting);
    let result = match local.ready.session_mut() {
        Some(session) => deliver(session, &message),
        None => Err(io::Error::other("guided init lost its retained session")),
    };
    result.map_err(|source| {
        let failure = super::Failure {
            local,
            remote,
            cause: Cause::Completion {
                channel: super::CompletionChannel::GuidedStandardError,
                source,
            },
            cancellation_delivered: false,
            cancellation_feedback_failure: None,
            completed_enforcement: configured,
        };
        after_local(failure, created)
    })
}

fn init_completion(
    local: &LocalCommand,
    remote: RemoteCompletion,
    created: &CreatedLayerManifest,
) -> (String, Vec<String>) {
    let headline = layer_manifest_message(created);
    let mut lines = Vec::new();
    match local
        .remote_readme
        .as_ref()
        .unwrap_or_else(|| super::effective_verification(&local.ready))
    {
        install::ReadmeVerification::Verified { .. } => {
            lines.push("README support badge verified.".into())
        }
        install::ReadmeVerification::Unverified { reason } => {
            lines.push("README badge insertion remains unverified.".into());
            if matches!(
                &local.ready.disclosure().delivery,
                crate::badge_install::DeliveryDisclosure::StoredText { .. }
            ) {
                lines.push(match reason {
                    install::VerificationReason::Missing | install::VerificationReason::Stale => "The installed consistency check will fail until the README badge is corrected.",
                    _ => "The installed consistency check may fail; README correctness has not been established.",
                }.into());
            }
        }
    }
    match remote {
        RemoteCompletion::Uninspected => (),
        RemoteCompletion::ConfiguredExecutionUnverified => lines.push("Required check configured on GitHub. Workflow execution remains unverified.".into()),
        RemoteCompletion::ReusedExecutionUnverified => lines.push("The required check was already configured on GitHub. Workflow execution remains unverified.".into()),
        _ => unreachable!("failed remote outcomes cannot complete init successfully"),
    }
    (headline, lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        badge_install::{
            ExplicitPublicFallbackAuthority as Fallback, ExplicitReadmeChoice as Readme,
            init_plan::{self, PreparedProspective, ProspectivePreparation, ProspectiveRequest},
        },
        badge_provider,
        interaction::badge_install_flow::UsedExplicitDecisions,
    };
    use hydragen::{LayerManifestFormat, Metadata, badges::workflow};
    use std::{
        cell::{Cell, RefCell},
        fs,
        rc::Rc,
    };

    fn plain() -> Presentation {
        Presentation {
            decorated: false,
            basic: false,
        }
    }

    /// Only a bounded PTY parent invokes this ignored test. Environment values
    /// select test fixtures here, never production availability or services.
    #[cfg(unix)]
    #[test]
    #[ignore = "child-only guided-init lifecycle driver; bounded native PTY parent required"]
    fn combined_terminal_driver() {
        use std::io::IsTerminal;
        let root = PathBuf::from(
            std::env::var_os("HYDRAGEN_BADGE_INIT_COMMAND_TEST_ROOT").expect("fixture root"),
        );
        let case = std::env::var("HYDRAGEN_BADGE_INIT_COMMAND_TEST_CASE").expect("fixture case");
        assert!(matches!(
            case.as_str(),
            "decline-format" | "stored-no" | "pre-cancel" | "post-cancel"
        ));
        assert_eq!(root, root.canonicalize().unwrap());
        assert!(fs::read_dir(&root).unwrap().next().is_none());
        assert!(
            io::stdin().is_terminal() && io::stdout().is_terminal() && io::stderr().is_terminal()
        );

        // Freeze actual terminal policy before capturing command-owned stdout.
        // Libtest's own pre/post-test output remains outside this capture.
        let presentation = Presentation::detect();
        presentation.configure();
        let invocation = InvocationOutput::detect();
        let mut terminal = NativeTerminal::install();
        let mut stdout = NativeStdout::capture(&root.join("init-command-stdout"));
        fs::write(root.join("README.md"), "# Example\n\nOrdinary prose.\n").unwrap();
        let prepared = hydragen::inspect_init(&root).unwrap().prepare().unwrap();
        let owner = InvocationInterruptOwner::fixture();
        let provider_starts = Cell::new(0);
        let mut session = GuidedSession::install_with(presentation, &invocation);
        let collected =
            input::prepare_command_fixture(&prepared, &mut session, &owner, &provider_starts);
        let result = match collected {
            Err(failure) => Err(detach_input(failure, session)),
            Ok(collected) => {
                assert_native_metadata(&collected.input.metadata);
                assert_eq!(collected.input.format, LayerManifestFormat::Yaml);
                if case == "decline-format" {
                    assert!(matches!(collected.outcome, input::Outcome::Declined));
                    assert!(collected.badge.is_none());
                    assert!(collected.used_decisions.is_none());
                } else {
                    assert!(matches!(collected.outcome, input::Outcome::Prepared));
                    assert!(collected.badge.is_some());
                    assert_eq!(
                        collected.used_decisions.as_ref().unwrap().readme,
                        Readme::AutomaticOnly
                    );
                }
                run_collected_using(
                    prepared,
                    collected,
                    session,
                    presentation,
                    &invocation,
                    &mut io::stderr().lock(),
                    hydragen::create_init,
                    |created| {
                        crate::diagnostics::report_observation(created, presentation, &invocation);
                        fs::write(root.join("init-command-observed"), b"1").unwrap();
                    },
                    |receipt, created| {
                        // Even an unexpected actual manual branch cannot reach
                        // a desktop clipboard backend in this test process.
                        receipt.execute_inert_fixture_after_created(created)
                    },
                    |local, created, owner, stderr| {
                        assert!(matches!(
                            local.ready.installed().readme_attempt(),
                            install::ReadmeAttempt::Automatic
                        ));
                        fs::write(root.join("init-command-executed"), b"1").unwrap();
                        complete_local_using(
                            local,
                            created,
                            presentation,
                            &invocation,
                            stderr,
                            |ready| {
                                super::super::select_intent(ready, owner, presentation, &invocation)
                            },
                            |_, _| {
                                // Do not rely on the parent's intended No key:
                                // an unexpected affirmative choice fails before
                                // any remote Control, phase, Git query or API.
                                panic!(
                                    "native fixture refuses requested enforcement before production services"
                                )
                            },
                            |local, remote, configured| {
                                assert_eq!(remote, RemoteCompletion::Uninspected);
                                assert!(configured.is_none());
                                finish_local(local, remote, configured, created, presentation)
                            },
                        )
                    },
                )
            }
        };
        assert_eq!(
            provider_starts.get(),
            usize::from(matches!(case.as_str(), "stored-no" | "post-cancel"))
        );
        fs::write(
            root.join("init-provider-starts"),
            provider_starts.get().to_string(),
        )
        .unwrap();
        let success = result.is_ok();
        assert_eq!(
            success,
            matches!(case.as_str(), "decline-format" | "stored-no")
        );
        if let Err(failure) = result {
            if case == "pre-cancel" {
                assert!(failure.created.is_none());
                assert!(matches!(
                    &failure.input_cause,
                    Some(input::FailureCause::Native {
                        cancelled: true,
                        ..
                    })
                ));
            } else {
                assert_eq!(failure.created, Some(root.join("layer.yaml")));
                let ledger = failure
                    .ledger
                    .as_ref()
                    .expect("retain actual managed ledger");
                assert_eq!(
                    ledger.layer_manifest,
                    install::LayerState::Created(root.join("layer.yaml"))
                );
                assert_eq!(
                    ledger.caller.as_ref().unwrap().state,
                    install::FileState::Created
                );
                assert_eq!(ledger.readme[0].state, install::FileState::Updated);
            }
            let error = InvocationError {
                owner: Some(owner),
                failure,
            };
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
            // The invocation owner and actual session/source remain alive until
            // the final error/cancellation delivery above has completed.
            assert!(error.owner.is_some());
        }
        assert_native_created_files(&root, &case);
        fs::write(
            root.join("init-command-result"),
            if success {
                b"ok".as_slice()
            } else {
                b"error".as_slice()
            },
        )
        .unwrap();
        stdout.restore();
        assert!(io::stdout().is_terminal());
        assert!(
            fs::read(root.join("init-command-stdout"))
                .unwrap()
                .is_empty()
        );
        terminal.assert_baseline();
        terminal.restore();
        // Nothing can announce completion before both descriptor and terminal
        // restoration checks have succeeded. Parent uses this final stderr mark.
        eprintln!("INIT_COMMAND_CHILD_DONE:{case}");
        io::stderr().lock().flush().unwrap();
    }

    #[cfg(unix)]
    fn assert_native_metadata(metadata: &Metadata) {
        // Independently supplied expected fixture values, not an echo of the
        // prepared input or parsed on-disk metadata.
        assert_eq!(
            serde_json::to_value(metadata).unwrap(),
            serde_json::json!({
                "name": "example-layer",
                "author": {
                    "name": "  Accepted Author  ",
                    "email": "author@example.com",
                    "url": "https://example.com/author",
                    "credit": {"role": "maintainer"}
                },
                "description": "  Accepted description\nwith a second line.  "
            })
        );
    }

    #[cfg(unix)]
    fn assert_native_created_files(root: &std::path::Path, case: &str) {
        if case == "pre-cancel" {
            for format in LayerManifestFormat::ALL {
                assert!(!root.join(format.filename()).exists());
            }
            assert!(!root.join(".github").exists());
            assert_eq!(
                fs::read_to_string(root.join("README.md")).unwrap(),
                "# Example\n\nOrdinary prose.\n"
            );
            return;
        }
        let discovery = hydragen::layer_manifest::discover(root).unwrap();
        assert_eq!(
            discovery.selected().unwrap().format,
            LayerManifestFormat::Yaml
        );
        let loaded = discovery.load().unwrap();
        assert_eq!(loaded.path, root.join("layer.yaml"));
        assert_native_metadata(&loaded.metadata);
        assert_eq!(
            loaded.compatibility,
            hydragen::compatibility::init_requirement().unwrap()
        );
        if case == "decline-format" {
            assert!(!root.join(".github").exists());
            assert_eq!(
                fs::read_to_string(root.join("README.md")).unwrap(),
                "# Example\n\nOrdinary prose.\n"
            );
        } else {
            let caller = fs::read_to_string(root.join(workflow::CALLER_PATH)).unwrap();
            let recognized = workflow::recognize_caller(&caller).unwrap();
            // This exact independent expected test pin is NOT derived from the
            // recognized output or exposed as production distribution evidence.
            assert_eq!(
                recognized.recipe_sha(),
                "1234567890abcdef1234567890abcdef12345678"
            );
            let expected_release = workflow::ReleaseParameters::new(
                env!("CARGO_PKG_VERSION"),
                env!("CARGO_PKG_VERSION"),
                "1234567890abcdef1234567890abcdef12345678",
            )
            .unwrap();
            assert_eq!(caller, workflow::render_caller(&expected_release));
            let checked = hydragen::badges::service::check(root).result.unwrap();
            assert_eq!(checked.layer_name, "example-layer");
            assert_eq!(checked.declaration, loaded.compatibility);
            assert_eq!(checked.layer_manifest_path, root.join("layer.yaml"));
            assert_eq!(checked.readme_path, root.join("README.md"));
        }
    }

    #[cfg(unix)]
    struct NativeStdout {
        saved: Option<std::os::fd::OwnedFd>,
        _capture: fs::File,
    }

    #[cfg(unix)]
    impl NativeStdout {
        fn capture(path: &std::path::Path) -> Self {
            use std::os::fd::{AsRawFd, FromRawFd};
            io::stdout().lock().flush().unwrap();
            let capture = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .unwrap();
            let saved = unsafe { libc::dup(libc::STDOUT_FILENO) };
            assert!(saved >= 0);
            let saved = unsafe { std::os::fd::OwnedFd::from_raw_fd(saved) };
            assert_eq!(
                unsafe { libc::fcntl(saved.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) },
                0
            );
            let guard = Self {
                saved: Some(saved),
                _capture: capture,
            };
            assert_eq!(
                unsafe { libc::dup2(guard._capture.as_raw_fd(), libc::STDOUT_FILENO) },
                libc::STDOUT_FILENO
            );
            guard
        }

        fn restore(&mut self) {
            use std::os::fd::AsRawFd;
            let flushed = io::stdout().lock().flush();
            let saved = self.saved.as_ref().expect("stdout restored once");
            assert_eq!(
                unsafe { libc::dup2(saved.as_raw_fd(), libc::STDOUT_FILENO) },
                libc::STDOUT_FILENO
            );
            self.saved.take();
            flushed.unwrap();
        }
    }

    #[cfg(unix)]
    impl Drop for NativeStdout {
        fn drop(&mut self) {
            use std::os::fd::AsRawFd;
            if let Some(saved) = self.saved.take() {
                let _ = io::stdout().lock().flush();
                unsafe {
                    libc::dup2(saved.as_raw_fd(), libc::STDOUT_FILENO);
                }
            }
        }
    }

    #[cfg(unix)]
    struct NativeTerminal {
        original: libc::termios,
        baseline: libc::termios,
        restored: bool,
    }

    #[cfg(unix)]
    impl NativeTerminal {
        fn read() -> libc::termios {
            let mut mode = unsafe { std::mem::zeroed() };
            assert_eq!(unsafe { libc::tcgetattr(libc::STDIN_FILENO, &mut mode) }, 0);
            mode
        }

        fn install() -> Self {
            let original = Self::read();
            let mut baseline = original;
            baseline.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG);
            baseline.c_cc[libc::VMIN] = 1;
            baseline.c_cc[libc::VTIME] = 0;
            assert_eq!(
                unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &baseline) },
                0
            );
            // Store what the kernel actually installed, after proving it still
            // matches the complete requested noncanonical fixture settings.
            let applied = Self::read();
            Self::assert_mode(&applied, &baseline);
            assert_eq!(
                applied.c_lflag & (libc::ICANON | libc::ECHO | libc::ISIG),
                0
            );
            Self {
                original,
                baseline: applied,
                restored: false,
            }
        }

        fn assert_mode(actual: &libc::termios, expected: &libc::termios) {
            assert_eq!(actual.c_iflag, expected.c_iflag);
            assert_eq!(actual.c_oflag, expected.c_oflag);
            assert_eq!(actual.c_cflag, expected.c_cflag);
            assert_eq!(actual.c_lflag, expected.c_lflag);
            assert_eq!(actual.c_cc, expected.c_cc);
            assert_eq!(unsafe { libc::cfgetispeed(actual) }, unsafe {
                libc::cfgetispeed(expected)
            });
            assert_eq!(unsafe { libc::cfgetospeed(actual) }, unsafe {
                libc::cfgetospeed(expected)
            });
        }

        fn assert_baseline(&self) {
            Self::assert_mode(&Self::read(), &self.baseline);
        }

        fn assert_original_restored(&self, actual: &libc::termios) {
            #[cfg(target_os = "macos")]
            let expected = {
                let mut expected = self.original;
                if self.baseline.c_lflag & libc::ICANON == 0
                    && self.original.c_lflag & libc::ICANON != 0
                {
                    // Darwin sys/termios.h defines PENDIN as input-queue state.
                    // XNU ttioctl_locked sets/preserves it on OFF->ON ICANON:
                    // https://github.com/apple-oss-distributions/xnu/blob/main/bsd/kern/tty.c#L1357-L1391
                    // (TIOCSETA*, ICANON transition and t_lflag assignment).
                    // Match the established author_terminal fixture protocol,
                    // but ONLY at this fixture's final canonical restoration.
                    // Production-returned noncanonical baseline remains strict.
                    expected.c_lflag =
                        (expected.c_lflag & !libc::PENDIN) | (actual.c_lflag & libc::PENDIN);
                }
                expected
            };
            #[cfg(not(target_os = "macos"))]
            let expected = self.original;
            Self::assert_mode(actual, &expected);
        }

        fn restore(&mut self) {
            assert_eq!(
                unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &self.original) },
                0
            );
            self.assert_original_restored(&Self::read());
            self.restored = true;
        }
    }

    #[cfg(unix)]
    impl Drop for NativeTerminal {
        fn drop(&mut self) {
            if !self.restored {
                unsafe {
                    libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &self.original);
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn final_fixture_restore_allows_only_documented_darwin_pending_state() {
        let mut original: libc::termios = unsafe { std::mem::zeroed() };
        original.c_lflag = libc::ICANON | libc::ECHO | libc::ISIG | libc::IEXTEN;
        original.c_ispeed = libc::B9600;
        original.c_ospeed = libc::B9600;
        let mut baseline = original;
        baseline.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG);
        let fixture = NativeTerminal {
            original,
            baseline,
            restored: true,
        };
        let mut pending = original;
        pending.c_lflag |= libc::PENDIN;
        fixture.assert_original_restored(&original);
        fixture.assert_original_restored(&pending);
        let pending_original = NativeTerminal {
            original: pending,
            baseline,
            restored: true,
        };
        pending_original.assert_original_restored(&original);
        pending_original.assert_original_restored(&pending);

        // The baseline comparator still catches even this exact state delta;
        // the exception applies only to final OFF->ON canonical restoration.
        assert!(
            std::panic::catch_unwind(|| NativeTerminal::assert_mode(&pending, &original)).is_err()
        );
        let raw_original = NativeTerminal {
            original: baseline,
            baseline,
            restored: true,
        };
        let mut raw_pending = baseline;
        raw_pending.c_lflag |= libc::PENDIN;
        assert!(
            std::panic::catch_unwind(|| raw_original.assert_original_restored(&raw_pending))
                .is_err()
        );

        let rejects = |different: libc::termios| {
            assert!(
                std::panic::catch_unwind(|| fixture.assert_original_restored(&different)).is_err()
            );
        };
        for flag in [
            libc::ICANON,
            libc::ECHO,
            libc::ISIG,
            libc::IEXTEN,
            libc::NOFLSH,
            libc::FLUSHO,
        ] {
            let mut different = pending;
            different.c_lflag ^= flag;
            rejects(different);
        }
        let mut different = pending;
        different.c_iflag ^= libc::ICRNL;
        rejects(different);
        let mut different = pending;
        different.c_oflag ^= libc::OPOST;
        rejects(different);
        let mut different = pending;
        different.c_cflag ^= libc::CLOCAL;
        rejects(different);
        let mut different = pending;
        different.c_cc[libc::VMIN] ^= 1;
        rejects(different);
        let mut different = pending;
        different.c_ispeed = libc::B4800;
        rejects(different);
        let mut different = pending;
        different.c_ospeed = libc::B4800;
        rejects(different);
    }

    #[test]
    fn absent_permission_never_attempts_owner_registration() {
        assert!(
            route_using::<()>(None, || panic!("no registration without permission"))
                .unwrap()
                .is_none()
        );
        for mode in [Mode::Guided, Mode::FlagOnly] {
            assert!(
                Permission::for_mode(mode).is_none(),
                "production availability stays closed"
            );
        }
    }

    #[test]
    fn safe_baselines_omit_the_optional_route_without_repair() {
        for cause in [
            InterruptSetupFailure::UnsupportedBaseline,
            InterruptSetupFailure::Ignored,
            InterruptSetupFailure::Custom,
            InterruptSetupFailure::Blocked,
        ] {
            let calls = Cell::new(0);
            assert!(
                route_using(Some(()), || {
                    calls.set(calls.get() + 1);
                    Err(cause)
                })
                .unwrap()
                .is_none()
            );
            assert_eq!(calls.get(), 1);
        }
    }

    #[test]
    fn partial_registration_and_owner_failures_are_not_optional_baselines() {
        for cause in [
            InterruptSetupFailure::Registration(io::Error::other("partial registration")),
            InterruptSetupFailure::AlreadyAttempted,
            InterruptSetupFailure::Busy,
            InterruptSetupFailure::Poisoned,
            InterruptSetupFailure::Cancelled,
        ] {
            let error = route_using(Some(()), || Err(cause))
                .err()
                .expect("fatal registration");
            let text = error.to_string();
            assert!(
                text.contains("No author or badge helpers were started"),
                "{text}"
            );
            assert!(!error.is_reported_cancellation());
        }
    }

    #[test]
    fn registration_finishes_before_enabled_route_can_start_author_work() {
        let directory = tempfile::tempdir().unwrap();
        let prepared = hydragen::inspect_init(directory.path())
            .unwrap()
            .prepare()
            .unwrap();
        let events = RefCell::new(Vec::new());
        let (_, owner) = route_using(Some(()), || {
            events.borrow_mut().push("owner");
            Ok(InvocationInterruptOwner::fixture())
        })
        .unwrap()
        .unwrap();
        let result = prepare_enabled_author(&owner, &prepared, |actual| {
            assert_eq!(actual, prepared.directory());
            assert_eq!(*events.borrow(), ["owner"]);
            events.borrow_mut().push("author");
            Err(io::Error::other("fixture author startup"))
        });
        assert!(matches!(result, Err(AuthorStartFailure::Source(_))));
        assert_eq!(*events.borrow(), ["owner", "author"]);
    }

    #[test]
    fn retained_cancel_prevents_author_start_without_bare_interrupted_conversion() {
        let directory = tempfile::tempdir().unwrap();
        let prepared = hydragen::inspect_init(directory.path())
            .unwrap()
            .prepare()
            .unwrap();
        let owner = InvocationInterruptOwner::fixture();
        owner.fixture_request_signal();
        assert!(matches!(
            prepare_enabled_author(&owner, &prepared, |_| panic!(
                "no author worker after cancellation"
            )),
            Err(AuthorStartFailure::Cancelled),
        ));
    }

    struct Fixture {
        _temp: tempfile::TempDir,
        root: PathBuf,
        init: Option<PreparedInit>,
        metadata: Metadata,
        badge: Option<PreparedProspective>,
        format: LayerManifestFormat,
    }

    impl Fixture {
        fn new(format: LayerManifestFormat) -> Self {
            let temp = tempfile::tempdir().unwrap();
            let init = hydragen::inspect_init(temp.path())
                .unwrap()
                .prepare()
                .unwrap();
            let root = init.directory().to_owned();
            let metadata = Metadata {
                name: "init-layer".into(),
                author: None,
                description: Some("Exact accepted metadata".into()),
            };
            let origin =
                badge_repository::fixture_origin(b"https://github.com/team/repo.git\n").unwrap();
            let provider = badge_provider::fixture_metadata(
                &origin,
                badge_provider::Source::GitHubCli,
                r#"{"data":{"repository":{"owner":{"login":"team"},"name":"repo","nameWithOwner":"team/repo","visibility":"PRIVATE","isPrivate":true,"isEmpty":false,"defaultBranchRef":null}}}"#,
            ).unwrap();
            let local =
                init_plan::inspect_prospective_with(&init, &metadata, format, |_| Ok(origin))
                    .unwrap();
            let context = local
                .complete_metadata(badge_provider::MetadataOutcome::Known(provider))
                .unwrap();
            let release = workflow::ReleaseParameters::new(
                env!("CARGO_PKG_VERSION"),
                env!("CARGO_PKG_VERSION"),
                "1234567890abcdef1234567890abcdef12345678",
            )
            .unwrap();
            let ProspectivePreparation::Ready(badge) = init_plan::prepare_prospective(
                ProspectiveRequest { release: &release },
                context.automatic_choices(),
            )
            .unwrap() else {
                panic!("automatic prospective fixture")
            };
            drop(context);
            Self {
                _temp: temp,
                root,
                init: Some(init),
                metadata,
                badge: Some(badge),
                format,
            }
        }

        fn collected<'inv>(
            &mut self,
            owner: &'inv InvocationInterruptOwner,
        ) -> input::PreparedInput<'inv> {
            input::PreparedInput {
                input: interaction::InitInput {
                    metadata: self.metadata.clone(),
                    format: self.format,
                },
                badge: self.badge.take(),
                used_decisions: Some(UsedExplicitDecisions {
                    public_fallback: Fallback::NotGranted,
                    readme: Readme::AutomaticOnly,
                    tried_then_manual: false,
                }),
                outcome: input::Outcome::Prepared,
                owner,
            }
        }

        fn session(&self) -> GuidedSession {
            GuidedSession::install(plain())
        }

        fn untouched(&self) {
            assert!(!self.root.join(self.format.filename()).exists());
            assert!(!self.root.join("README.md").exists());
            assert!(!self.root.join(workflow::CALLER_PATH).exists());
        }
    }

    struct Output {
        fail_flush: bool,
        flushed: Rc<Cell<bool>>,
        bytes: Vec<u8>,
    }

    impl Write for Output {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            if self.fail_flush {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            self.flushed.set(true);
            Ok(())
        }
    }

    #[test]
    fn cancelled_inputs_never_reach_exclusive_creation_with_or_without_a_badge_plan() {
        for accepted_badge in [false, true] {
            let mut fixture = Fixture::new(LayerManifestFormat::Toml);
            let owner = InvocationInterruptOwner::fixture();
            let mut collected = fixture.collected(&owner);
            if !accepted_badge {
                collected.badge = None;
                collected.used_decisions = None;
                collected.outcome = input::Outcome::Declined;
            }
            owner.fixture_request_signal();
            let mut disclosure = Vec::new();
            let failure = run_collected(
                fixture.init.take().unwrap(),
                collected,
                fixture.session(),
                plain(),
                &InvocationOutput::new(false),
                &mut disclosure,
                |_, _, _| panic!("no creation after a retained cancellation request"),
                |_| panic!("no completed creation to observe"),
                |_, _, _, _| panic!("no badge completion"),
            )
            .unwrap_err();

            assert!(failure.session.is_some());
            assert!(failure.ledger.is_none());
            assert!(failure.created.is_none());
            assert!(!failure.reported_cancellation);
            assert_eq!(disclosure.is_empty(), !accepted_badge);
            let body = failure.diagnostic.body();
            assert!(
                body.starts_with("Layer initialisation cancelled."),
                "{body}"
            );
            assert!(body.contains("No files were changed."), "{body}");
            fixture.untouched();
        }
    }

    #[test]
    fn accepted_plan_without_recorded_decisions_stops_before_disclosure() {
        let mut fixture = Fixture::new(LayerManifestFormat::Yaml);
        let owner = InvocationInterruptOwner::fixture();
        let mut collected = fixture.collected(&owner);
        collected.used_decisions = None;
        let mut disclosure = Vec::new();
        let failure = run_collected(
            fixture.init.take().unwrap(),
            collected,
            fixture.session(),
            plain(),
            &InvocationOutput::new(false),
            &mut disclosure,
            |_, _, _| panic!("cannot create from a plan missing its decision history"),
            |_| panic!("no completed creation to observe"),
            |_, _, _, _| panic!("no badge completion"),
        )
        .unwrap_err();
        let body = failure.diagnostic.body();
        assert!(body.contains("missing its recorded decisions"), "{body}");
        assert!(body.contains("No files were changed."), "{body}");
        assert!(failure.session.is_some());
        assert!(failure.created.is_none());
        assert!(disclosure.is_empty());
        fixture.untouched();
    }

    #[test]
    fn declining_badges_preserves_concurrent_layer_manifests_on_exclusive_collision() {
        let mut fixture = Fixture::new(LayerManifestFormat::Jsonc);
        let owner = InvocationInterruptOwner::fixture();
        let mut collected = fixture.collected(&owner);
        collected.badge = None;
        collected.used_decisions = None;
        collected.outcome = input::Outcome::Declined;
        let selected = fixture.root.join("layer.jsonc");
        let higher_priority = fixture.root.join("layer.yaml");
        fs::write(&selected, b"{}").unwrap();
        fs::write(&higher_priority, b"name: other\n").unwrap();

        let mut disclosure = Vec::new();
        let failure = run_collected(
            fixture.init.take().unwrap(),
            collected,
            fixture.session(),
            plain(),
            &InvocationOutput::new(false),
            &mut disclosure,
            hydragen::create_init,
            |_| panic!("collision did not create a layer manifest"),
            |_, _, _, _| panic!("badge declined"),
        )
        .unwrap_err();
        let error = InvocationError {
            owner: Some(owner),
            failure,
        };
        let creation = error
            .source()
            .unwrap()
            .downcast_ref::<hydragen::InitCreationError>()
            .unwrap();
        assert_eq!(creation.state, hydragen::InitCreationState::NotCreated);
        let discovery = creation.discovery.as_ref().unwrap();
        assert!(discovery.has_duplicates());
        assert_eq!(
            discovery.selected().unwrap().format,
            LayerManifestFormat::Yaml
        );
        assert!(error.diagnostic_root().is_none());
        assert!(error.failure.session.is_some());
        let paths = PathContext::new(Some(&fixture.root), Some(&fixture.root));
        let body = error.diagnostic_in(&paths).body();
        assert!(body.contains("layer.jsonc"), "{body}");
        assert!(!body.contains(fixture.root.to_str().unwrap()), "{body}");
        assert!(disclosure.is_empty());
        assert_eq!(fs::read(&selected).unwrap(), b"{}");
        assert_eq!(fs::read(&higher_priority).unwrap(), b"name: other\n");
        assert!(!fixture.root.join("README.md").exists());
        assert!(!fixture.root.join(workflow::CALLER_PATH).exists());
    }

    #[test]
    fn failed_disclosure_flush_prevents_creation_and_retains_session() {
        let mut fixture = Fixture::new(LayerManifestFormat::Yaml);
        let owner = InvocationInterruptOwner::fixture();
        let input = fixture.collected(&owner);
        let mut output = Output {
            fail_flush: true,
            flushed: Rc::new(Cell::new(false)),
            bytes: Vec::new(),
        };
        let failure = run_collected(
            fixture.init.take().unwrap(),
            input,
            fixture.session(),
            plain(),
            &InvocationOutput::new(false),
            &mut output,
            |_, _, _| panic!("disclosure is a creation barrier"),
            |_| panic!("no creation observation"),
            |_, _, _, _| panic!("no local completion"),
        )
        .unwrap_err();
        assert!(failure.session.is_some());
        assert!(failure.created.is_none());
        assert!(failure.diagnostic.body().contains("No files were changed"));
        fixture.untouched();
    }

    #[test]
    fn exclusive_creation_failure_retains_possibly_partial_and_never_writes_badges() {
        let mut fixture = Fixture::new(LayerManifestFormat::Jsonc);
        let owner = InvocationInterruptOwner::fixture();
        let input = fixture.collected(&owner);
        let path = fixture.root.join(fixture.format.filename());
        let failure = run_collected(
            fixture.init.take().unwrap(),
            input,
            fixture.session(),
            plain(),
            &InvocationOutput::new(false),
            &mut Vec::new(),
            |_, _, _| {
                fs::write(&path, b"{").unwrap();
                Err(hydragen::InitCreationError {
                    error: hydragen::InitError::Io {
                        action: "write",
                        path: path.clone(),
                        source: io::ErrorKind::WriteZero.into(),
                    },
                    discovery: None,
                    state: hydragen::InitCreationState::PossiblyPartial,
                })
            },
            |_| panic!("no completed creation"),
            |_, _, _, _| panic!("no badge execution"),
        )
        .unwrap_err();
        assert!(failure.session.is_some());
        let source = failure
            .source
            .as_ref()
            .unwrap()
            .downcast_ref::<hydragen::InitCreationError>()
            .unwrap();
        assert_eq!(source.state, hydragen::InitCreationState::PossiblyPartial);
        let text = failure.diagnostic.body();
        assert!(!text.contains("No files were changed"), "{text}");
        assert!(text.contains("do not rerun init"), "{text}");
        let error = InvocationError {
            owner: Some(owner),
            failure,
        };
        let paths = PathContext::new(Some(&fixture.root), Some(&fixture.root));
        let rebased = error.diagnostic_in(&paths);
        assert_eq!(rebased.correction, error.diagnostic().correction);
        let text = rebased.body();
        assert!(text.contains("layer.jsonc"), "{text}");
        assert!(text.contains("Badge writes were not attempted"), "{text}");
        assert!(!text.contains(fixture.root.to_str().unwrap()), "{text}");
        assert_eq!(fs::read(path).unwrap(), b"{");
        assert!(!fixture.root.join("README.md").exists());
        assert!(!fixture.root.join(workflow::CALLER_PATH).exists());
    }

    #[test]
    fn actual_postcreate_execution_failure_retains_typed_source_and_complete_created_state() {
        let mut fixture = Fixture::new(LayerManifestFormat::Yaml);
        let owner = InvocationInterruptOwner::fixture();
        let collected = fixture.collected(&owner);
        let invocation = InvocationOutput::new(false);
        let changed = b"name: concurrent-edit\n";
        let failure = run_collected(
            fixture.init.take().unwrap(),
            collected,
            fixture.session(),
            plain(),
            &invocation,
            &mut Vec::new(),
            hydragen::create_init,
            |created| {
                crate::diagnostics::report_observation(created, plain(), &invocation);
                // Model a concurrent edit after actual exclusive creation and
                // observation. The real prospective executor must reject it.
                fs::write(&created.path, changed).unwrap();
            },
            |_, _, _, _| panic!("failed actual execution cannot complete"),
        )
        .unwrap_err();

        let retained = failure
            .source
            .as_ref()
            .unwrap()
            .downcast_ref::<execution::OwnedInitLocalFailure>()
            .expect("retain the actual owner-independent init failure, not text");
        let actual_path = fixture.root.join("layer.yaml");
        assert_eq!(retained.created_path(), actual_path);
        assert!(!retained.cancelled_before_badge_execution());
        assert_eq!(retained.original_repository().owner(), "team");
        assert_eq!(retained.original_repository().repository(), "repo");
        let local = retained.local_failure().expect("original local failure");
        let crate::badge_install_execute::FailureCause::Execution(error) = local.cause() else {
            panic!("retain the original typed execution failure");
        };
        assert!(matches!(error.cause, install::ExecutionCause::LayerBytes));
        assert_eq!(
            error.ledger.layer_manifest,
            install::LayerState::Created(actual_path.clone())
        );
        assert_eq!(retained.ledger(), failure.ledger.as_ref());
        assert_eq!(retained.ledger(), Some(&error.ledger));
        assert!(error.ledger.created_directories.is_empty());
        let caller = error
            .ledger
            .caller
            .as_ref()
            .expect("complete pending caller record");
        assert_eq!(caller.path, fixture.root.join(workflow::CALLER_PATH));
        assert_eq!(caller.state, install::FileState::Pending);
        assert_eq!(error.ledger.readme.len(), 1);
        assert_eq!(error.ledger.readme[0].path, fixture.root.join("README.md"));
        assert_eq!(error.ledger.readme[0].state, install::FileState::Pending);
        assert!(std::ptr::eq(
            Error::source(retained)
                .unwrap()
                .downcast_ref::<crate::badge_install_execute::LocalFailure>()
                .unwrap(),
            local,
        ));
        assert!(std::ptr::eq(
            Error::source(local)
                .unwrap()
                .downcast_ref::<install::ExecutionError>()
                .unwrap(),
            error,
        ));

        // The exact session is rehomed in the static invocation error while the
        // detached source retains all other original FailedState contents.
        assert!(failure.session.is_some());
        let invocation_error = InvocationError {
            owner: Some(owner),
            failure,
        };
        let retained = Error::source(&invocation_error)
            .unwrap()
            .downcast_ref::<execution::OwnedInitLocalFailure>()
            .unwrap();
        assert_eq!(retained.created_path(), actual_path);
        assert!(invocation_error.owner.is_some());
        assert!(invocation_error.failure.session.is_some());
        assert_eq!(
            invocation_error.diagnostic_root(),
            Some(fixture.root.as_path())
        );
        let paths = PathContext::new(Some(&fixture.root), Some(&fixture.root));
        let relative = invocation_error.diagnostic_in(&paths);
        assert_eq!(
            relative.correction,
            invocation_error.diagnostic().correction
        );
        let relative = relative.body();
        assert!(relative.contains("layer.yaml"), "{relative}");
        assert!(
            !relative.contains(fixture.root.to_str().unwrap()),
            "{relative}"
        );
        let diagnostic = crate::diagnostics::error_message(&invocation_error);
        assert!(
            diagnostic.contains("Layer manifest already created"),
            "{diagnostic}"
        );
        assert!(diagnostic.contains("do not rerun init"), "{diagnostic}");
        assert!(
            !diagnostic.contains("No files were changed"),
            "{diagnostic}"
        );
        assert_eq!(fs::read(&actual_path).unwrap(), changed);
        assert!(!fixture.root.join("README.md").exists());
        assert!(!fixture.root.join(workflow::CALLER_PATH).exists());
    }

    #[test]
    fn creation_observation_precedes_badge_writes_and_preserves_exact_created_binding() {
        for format in [
            LayerManifestFormat::Yaml,
            LayerManifestFormat::Toml,
            LayerManifestFormat::Jsonc,
        ] {
            let mut fixture = Fixture::new(format);
            let owner = InvocationInterruptOwner::fixture();
            let collected = fixture.collected(&owner);
            let root = fixture.root.clone();
            let observed = Cell::new(false);
            let flushed = Rc::new(Cell::new(false));
            let mut output = Output {
                fail_flush: false,
                flushed: flushed.clone(),
                bytes: Vec::new(),
            };
            run_collected(
                fixture.init.take().unwrap(),
                collected,
                fixture.session(),
                plain(),
                &InvocationOutput::new(false),
                &mut output,
                |init, metadata, selected| {
                    assert!(flushed.get(), "disclosure must flush first");
                    assert_eq!(selected, format);
                    assert_eq!(metadata, &fixture.metadata);
                    let created = hydragen::create_init(init, metadata, selected)?;
                    // Simulate a concurrent different-format creation. Ordinary
                    // init's observation is retained, not another initial guard.
                    let other = if format == LayerManifestFormat::Yaml {
                        "layer.json"
                    } else {
                        "layer.jsonc"
                    };
                    if other != format.filename() {
                        fs::write(root.join(other), b"{}").unwrap();
                    }
                    Ok(created)
                },
                |created| {
                    assert!(created.path.exists());
                    assert!(!root.join("README.md").exists());
                    assert!(!root.join(workflow::CALLER_PATH).exists());
                    observed.set(true);
                },
                |local, created, actual_owner, _| {
                    assert!(observed.get());
                    assert!(std::ptr::eq(actual_owner, &owner));
                    assert_eq!(local.target.root, root);
                    assert_eq!(local.target.owner, "team");
                    assert_eq!(local.target.repository, "repo");
                    assert_eq!(
                        local.ready.installed().ledger.layer_manifest,
                        install::LayerState::Created(created.path.clone())
                    );
                    assert!(root.join("README.md").exists());
                    assert!(root.join(workflow::CALLER_PATH).exists());
                    Ok(())
                },
            )
            .unwrap();
        }
    }

    #[test]
    fn completion_is_one_guided_filename_outro_and_retains_created_ledger_on_output_error() {
        let mut fixture = Fixture::new(LayerManifestFormat::Yaml);
        let owner = InvocationInterruptOwner::fixture();
        let collected = fixture.collected(&owner);
        let calls = Cell::new(0);
        let failure = run_collected(
            fixture.init.take().unwrap(),
            collected,
            fixture.session(),
            plain(),
            &InvocationOutput::new(false),
            &mut Vec::new(),
            hydragen::create_init,
            |_| (),
            |local, created, _, _| {
                finish_local_using(
                    local,
                    RemoteCompletion::Uninspected,
                    None,
                    created,
                    plain(),
                    |_, message| {
                        calls.set(calls.get() + 1);
                        assert!(
                            message.starts_with(
                                "Layer initialised, layer manifest created at: layer.yaml"
                            ),
                            "{message}"
                        );
                        assert!(!message.contains("Support badge setup completed"));
                        assert!(!message.contains("No changes needed"));
                        assert!(!message.contains("Workflow execution verified"));
                        Err(io::ErrorKind::BrokenPipe.into())
                    },
                )
            },
        )
        .unwrap_err();
        assert_eq!(calls.get(), 1);
        assert!(failure.created.as_ref().unwrap().exists());
        assert!(failure.ledger.is_some());
        assert!(
            failure
                .source
                .as_ref()
                .unwrap()
                .is::<super::super::Failure>()
        );
        assert!(failure.diagnostic.body().contains("Do not rerun init"));
        assert!(!failure.diagnostic.body().contains("No files were changed"));
    }

    #[test]
    fn bare_interrupted_input_without_typed_cancel_stays_an_error() {
        let owner = InvocationInterruptOwner::fixture();
        let session = GuidedSession::install(plain());
        let failure = detach_input(
            input::InputFailure {
                owner: &owner,
                cause: input::FailureCause::Native {
                    stage: input::NativeStage::Format,
                    source: io::ErrorKind::Interrupted.into(),
                    cancelled: false,
                },
                helper: None,
                author_cleanup: None,
            },
            session,
        );
        assert!(
            !failure
                .diagnostic
                .body()
                .contains("initialisation cancelled")
        );
        assert!(!failure.reported_cancellation);
        assert!(failure.session.is_some());
    }

    #[test]
    fn input_failures_preserve_stage_specific_cause_and_uncertain_cleanup() {
        use crate::badge_preparation::StartFailure;
        use crate::badge_repository::{CancellableOriginError, Ineligible};
        use input::FailureCause;

        let missing_origin = || {
            CancellableOriginError::Origin(badge_repository::Error::Ineligible(
                Ineligible::MissingOrigin,
            ))
        };
        let owner = InvocationInterruptOwner::fixture();
        for (cause, expected_detail, cancelled) in [
            (
                FailureCause::Interrupt(InterruptSetupFailure::Registration(io::Error::other(
                    "registration failed",
                ))),
                "registration failed",
                false,
            ),
            (
                FailureCause::Origin(missing_origin()),
                "No origin fetch repository was declared.",
                false,
            ),
            (
                FailureCause::Inspection(init_plan::InspectionFailure::Origin(missing_origin())),
                "No origin fetch repository was declared.",
                false,
            ),
            (
                FailureCause::MetadataValidation(hydragen::InitError::InvalidMetadata {
                    field: "description",
                }),
                "Metadata:",
                false,
            ),
            (
                FailureCause::Start(StartFailure::Worker(io::Error::other(
                    "worker spawn failed",
                ))),
                "Could not start repository metadata preparation.",
                false,
            ),
            (
                FailureCause::Start(StartFailure::Interrupt(InterruptSetupFailure::Cancelled)),
                "retained interrupt request",
                true,
            ),
            (
                FailureCause::FrozenRootMismatch,
                "did not match the retained origin inspection",
                false,
            ),
            (
                FailureCause::UnexpectedPreparationStop,
                "without a user-cancellation observation",
                false,
            ),
            (
                FailureCause::InvalidTransition,
                "unexpected decision transition",
                false,
            ),
        ] {
            let expected_cause = std::mem::discriminant(&cause);
            let failure = detach_input(
                input::InputFailure {
                    owner: &owner,
                    cause,
                    helper: None,
                    author_cleanup: Some(io::Error::other("could not stop helper\x1b\n")),
                },
                GuidedSession::install(plain()),
            );
            let error = InvocationError {
                owner: None,
                failure,
            };
            let diagnostic = error.diagnostic_in(&PathContext::default());
            assert_eq!(&diagnostic.details, &error.diagnostic().details);
            let body = diagnostic.body();
            let headline = if cancelled {
                "Layer initialisation cancelled."
            } else {
                "Could not collect layer initialisation input."
            };
            assert!(body.starts_with(headline), "{body}");
            assert!(body.contains(expected_detail), "{body}");
            assert!(
                body.contains("Helper or terminal cleanup could not be confirmed."),
                "{body}"
            );
            assert!(
                body.contains(r"Author cleanup: could not stop helper\x1b\n"),
                "{body}"
            );
            assert!(!body.contains('\x1b'), "{body}");
            assert!(body.contains("No files were changed."), "{body}");
            assert_eq!(
                std::mem::discriminant(error.failure.input_cause.as_ref().unwrap()),
                expected_cause,
            );
            assert!(error.source().is_none());
            assert!(error.failure.session.is_some());
            assert!(!error.is_reported_cancellation());
        }
    }

    #[test]
    fn shared_input_failures_keep_distinct_recovery_and_terminal_details() {
        use crate::badge_install::{PreflightError, PreflightRefusal};
        use crate::badge_preparation::StartFailure;
        use crate::badge_repository::CancellableOriginError;
        use crate::interaction::badge_install_flow::{CancelSource, Consent, InputCause, Stage};

        let mut details = Supporting::default();
        shared_input_details(&InputCause::Cancelled(CancelSource::Escape), &mut details);
        assert_eq!(details, Supporting::default());

        for (cause, expected) in [
            (
                InputCause::Declined(Consent::ManualInsertion),
                "required badge preparation choice was declined",
            ),
            (
                InputCause::InteractionRequired(Consent::PublicFallback),
                "requires an explicit terminal choice",
            ),
            (
                InputCause::Interrupt(InterruptSetupFailure::Cancelled),
                "retained interrupt request",
            ),
            (
                InputCause::Origin(CancellableOriginError::Origin(
                    badge_repository::Error::Ineligible(
                        badge_repository::Ineligible::MissingOrigin,
                    ),
                )),
                "No origin fetch repository was declared.",
            ),
            (
                InputCause::Start(StartFailure::Worker(io::Error::other("worker failed"))),
                "Cause: worker failed",
            ),
            (
                InputCause::Preflight(PreflightError::Refused(PreflightRefusal::MetadataUnknown(
                    badge_provider::Unknown::Cleanup,
                ))),
                "Recovery: Check repository identity, visibility, and existing access",
            ),
            (
                InputCause::Terminal {
                    stage: Stage::Read,
                    source: io::Error::other("terminal read failed"),
                },
                "Terminal input or output: terminal read failed",
            ),
            (
                InputCause::CleanupUncertain,
                "Repository helper cleanup could not be confirmed.",
            ),
            (
                InputCause::UnexpectedPreparationStop,
                "without a usable owned result",
            ),
            (
                InputCause::InvalidTransition,
                "Badge preparation returned an unexpected decision transition.",
            ),
        ] {
            let mut model = Diagnostic::new(Text::prose("Could not collect init input."));
            shared_input_details(&cause, &mut model.details);
            let body = model.body();
            assert!(body.contains(expected), "{body}");
        }
    }

    #[test]
    fn preflight_input_diagnostics_reuse_shared_typed_body_without_double_escaping() {
        use crate::badge_install::{PreflightError, PreflightRefusal, PreviewError};
        use crate::interaction::badge_install_flow::InputCause;
        let error = || {
            PreflightError::Refused(PreflightRefusal::Layer(PreviewError::Utf8 {
                path: PathBuf::from("fixture\x1b[31m\n\\literal-layer.yaml"),
            }))
        };
        let expected = crate::diagnostics::badge_install_preflight(&error()).body();
        assert!(!expected.contains('\x1b'));
        for (_label, cause) in [
            ("Badge preparation", input::FailureCause::Preflight(error())),
            (
                "Badge inspection",
                input::FailureCause::Inspection(init_plan::InspectionFailure::Preflight(error())),
            ),
        ] {
            let owner = InvocationInterruptOwner::fixture();
            let detached = detach_input(
                input::InputFailure {
                    owner: &owner,
                    cause,
                    helper: None,
                    author_cleanup: None,
                },
                GuidedSession::install(plain()),
            );
            let nested = crate::diagnostics::badge_install_preflight(&error());
            let mut expected_details = Supporting::default();
            expected_details.push(nested.summary);
            expected_details.extend(nested.details);
            assert_eq!(detached.diagnostic.details, expected_details);
            assert!(
                detached.input_cause.is_some(),
                "retain the actual typed input failure"
            );
            assert!(!detached.diagnostic.body().contains('\x1b'));
            assert!(!detached.diagnostic.body().contains("PreflightRefusal"));
        }
        let mut details = Supporting::default();
        shared_input_details(&InputCause::Preflight(error()), &mut details);
        let nested = crate::diagnostics::badge_install_preflight(&error());
        let mut expected_details = Supporting::default();
        expected_details.push(nested.summary);
        expected_details.extend(nested.details);
        assert_eq!(details, expected_details);
    }

    #[test]
    fn cancellation_after_actual_creation_retains_created_state_before_badge_writes() {
        let mut fixture = Fixture::new(LayerManifestFormat::Yaml);
        let owner = InvocationInterruptOwner::fixture();
        let collected = fixture.collected(&owner);
        let failure = run_collected(
            fixture.init.take().unwrap(),
            collected,
            fixture.session(),
            plain(),
            &InvocationOutput::new(false),
            &mut Vec::new(),
            hydragen::create_init,
            |_| owner.fixture_request_signal(),
            |_, _, _, _| panic!("cancelled before badge execution"),
        )
        .unwrap_err();
        assert!(failure.session.is_some());
        assert_eq!(failure.created, Some(fixture.root.join("layer.yaml")));
        assert!(fixture.root.join("layer.yaml").exists());
        assert!(!fixture.root.join("README.md").exists());
        assert!(!fixture.root.join(workflow::CALLER_PATH).exists());
        let text = failure.diagnostic.body();
        assert!(text.contains("Layer manifest already created"), "{text}");
        assert!(text.contains("do not rerun init"), "{text}");
        assert!(!text.contains("No files were changed"), "{text}");
        assert!(
            !failure.reported_cancellation,
            "main still owns cancellation delivery"
        );
    }

    #[test]
    fn declining_fresh_required_check_offer_opens_no_remote_phase_and_finishes_once() {
        let mut fixture = Fixture::new(LayerManifestFormat::Yaml);
        let owner = InvocationInterruptOwner::fixture();
        let collected = fixture.collected(&owner);
        let asks = Cell::new(0);
        let completions = Cell::new(0);
        let invocation = InvocationOutput::new(false);
        run_collected(
            fixture.init.take().unwrap(),
            collected,
            fixture.session(),
            plain(),
            &invocation,
            &mut Vec::new(),
            hydragen::create_init,
            |_| (),
            |local, created, owner, stderr| {
                complete_local_using(
                    local,
                    created,
                    plain(),
                    &invocation,
                    stderr,
                    |ready| {
                        super::super::select_intent_using(
                            ready,
                            owner,
                            plain(),
                            &invocation,
                            install::check_managed_readiness,
                            |_, _| {
                                asks.set(asks.get() + 1);
                                Ok(choice::Decision::Declined)
                            },
                        )
                    },
                    |_, _| panic!("declining opens no Control, phase, origin or API"),
                    |local, remote, configured| {
                        assert_eq!(remote, RemoteCompletion::Uninspected);
                        assert!(configured.is_none());
                        finish_local_using(
                            local,
                            remote,
                            configured,
                            created,
                            plain(),
                            |_, message| {
                                completions.set(completions.get() + 1);
                                assert!(message.starts_with(
                                    "Layer initialised, layer manifest created at: layer.yaml"
                                ));
                                assert!(message.contains("README support badge verified"));
                                assert!(!message.contains("Required check configured"));
                                Ok(())
                            },
                        )
                    },
                )
            },
        )
        .unwrap();
        assert_eq!(asks.get(), 1);
        assert_eq!(completions.get(), 1);
    }

    fn with_installed_badge(
        fixture: &mut Fixture,
        owner: &InvocationInterruptOwner,
        invocation: &InvocationOutput,
        complete: impl FnOnce(
            LocalCommand,
            &CreatedLayerManifest,
            &InvocationInterruptOwner,
            &mut Vec<u8>,
        ) -> Result<(), DetachedFailure>,
    ) -> Result<(), DetachedFailure> {
        let collected = fixture.collected(owner);
        run_collected_using(
            fixture.init.take().unwrap(),
            collected,
            fixture.session(),
            plain(),
            invocation,
            &mut Vec::new(),
            hydragen::create_init,
            |_| (),
            |receipt, created| receipt.execute_inert_fixture_after_created(created),
            complete,
        )
    }

    #[test]
    fn readme_changed_after_installation_blocks_the_offer_and_keeps_written_files() {
        let mut fixture = Fixture::new(LayerManifestFormat::Toml);
        let owner = InvocationInterruptOwner::fixture();
        let invocation = InvocationOutput::new(false);
        let readme = fixture.root.join("README.md");
        let caller = fixture.root.join(workflow::CALLER_PATH);
        let changed_readme = b"# Maintainer removed the badge\n";
        let failure = with_installed_badge(
            &mut fixture,
            &owner,
            &invocation,
            |local, created, owner, stderr| {
                // The fixed command stops at local readiness without a prompt,
                // origin inspection, or remote helper.
                fs::write(&readme, changed_readme).unwrap();
                assert!(matches!(
                    install::check_managed_readiness(local.ready.installed()),
                    Err(install::ManagedReadinessError::ReadmeUnverified)
                ));
                let disclosed = stderr.len();
                let result = complete_local(local, created, owner, plain(), &invocation, stderr);
                assert_eq!(stderr.len(), disclosed);
                result
            },
        )
        .unwrap_err();
        let error = InvocationError {
            owner: Some(owner),
            failure,
        };
        let source = error
            .source()
            .unwrap()
            .downcast_ref::<super::super::Failure>()
            .unwrap();
        assert!(matches!(
            source.cause,
            Cause::Readiness(install::ManagedReadinessError::ReadmeUnverified)
        ));
        assert_eq!(source.remote, RemoteCompletion::Uninspected);
        let ledger = error.failure.ledger.as_ref().unwrap();
        assert_eq!(
            ledger.layer_manifest,
            install::LayerState::Created(fixture.root.join("layer.toml"))
        );
        assert_eq!(
            ledger.caller.as_ref().unwrap().state,
            install::FileState::Created
        );
        assert_eq!(ledger.readme[0].state, install::FileState::Created);
        let paths = PathContext::new(Some(&fixture.root), Some(&fixture.root));
        let body = error.diagnostic_in(&paths).body();
        assert!(
            body.contains("Remote enforcement was not inspected or changed"),
            "{body}"
        );
        assert!(body.contains("Do not rerun init"), "{body}");
        assert!(!body.contains(fixture.root.to_str().unwrap()), "{body}");
        assert!(!body.contains("No files were changed"), "{body}");
        assert_eq!(fs::read(readme).unwrap(), changed_readme);
        assert!(caller.is_file());
        assert!(fixture.root.join("layer.toml").is_file());
    }

    #[test]
    fn accepted_offer_with_busy_owner_keeps_local_setup_and_never_dispatches() {
        let mut fixture = Fixture::new(LayerManifestFormat::Yaml);
        let owner = InvocationInterruptOwner::fixture();
        let invocation = InvocationOutput::new(false);
        let failure = with_installed_badge(
            &mut fixture,
            &owner,
            &invocation,
            |local, created, owner, stderr| {
                let active = owner.begin_read_only_helpers().unwrap();
                let result = complete_local_using(
                    local,
                    created,
                    plain(),
                    &invocation,
                    stderr,
                    |ready| {
                        super::super::select_intent_using(
                            ready,
                            owner,
                            plain(),
                            &invocation,
                            install::check_managed_readiness,
                            |_, _| Ok(choice::Decision::Accepted),
                        )
                    },
                    |requested, stderr| {
                        assert_eq!(requested.selected, SelectedIntent::AcceptedOffer);
                        super::super::run_requested_phase_using(
                            requested,
                            owner,
                            plain(),
                            &invocation,
                            stderr,
                            |_, _, _, _| panic!("a busy owner cannot dispatch enforcement"),
                        )
                    },
                    |_, _, _| panic!("an unstarted enforcement request cannot complete"),
                );
                let stopped = active.stop_observation();
                assert_eq!(
                    active.finish_after_stop(stopped),
                    crate::badge_interrupt::InterruptDisposition::Ready
                );
                result
            },
        )
        .unwrap_err();
        let source = failure
            .source
            .as_ref()
            .unwrap()
            .downcast_ref::<super::super::Failure>()
            .unwrap();
        assert!(matches!(
            source.cause,
            Cause::Ownership(InterruptSetupFailure::Busy)
        ));
        assert_eq!(source.remote, RemoteCompletion::Uninspected);
        assert_eq!(failure.created, Some(fixture.root.join("layer.yaml")));
        assert_eq!(
            failure.ledger.as_ref(),
            Some(&source.local().installed().ledger)
        );
        assert!(fixture.root.join(workflow::CALLER_PATH).is_file());
        assert!(
            hydragen::badges::service::check(&fixture.root)
                .result
                .is_ok()
        );
        assert!(!failure.reported_cancellation);
    }

    #[test]
    fn requested_completion_distinguishes_created_and_reused_rules_without_claiming_execution() {
        use crate::badge_enforcement::{
            ConfigurationChange, EnforcementOutcome, EnforcementPhaseReport, ExecutionUnverified,
        };

        for (change, expected_status) in [
            (
                ConfigurationChange::Created,
                "Required check configured on GitHub.",
            ),
            (
                ConfigurationChange::AlreadyConfigured,
                "The required check was already configured on GitHub.",
            ),
        ] {
            let mut fixture = Fixture::new(LayerManifestFormat::Json);
            let owner = InvocationInterruptOwner::fixture();
            let invocation = InvocationOutput::new(false);
            let readme = fixture.root.join("README.md");
            let finished = Cell::new(false);
            with_installed_badge(
                &mut fixture,
                &owner,
                &invocation,
                |local, created, owner, stderr| {
                    complete_local_using(
                        local,
                        created,
                        plain(),
                        &invocation,
                        stderr,
                        |ready| {
                            super::super::select_intent_using(
                                ready,
                                owner,
                                plain(),
                                &invocation,
                                install::check_managed_readiness,
                                |_, _| Ok(choice::Decision::Accepted),
                            )
                        },
                        |requested, stderr| {
                            super::super::run_requested_phase_using(
                                requested,
                                owner,
                                plain(),
                                &invocation,
                                stderr,
                                |installed, _, phase, control| {
                                    let readiness =
                                        install::check_managed_readiness(installed).unwrap();
                                    assert_eq!(
                                        readiness.readme_verification(),
                                        &install::ReadmeVerification::Verified { path: readme },
                                    );
                                    // Close an inert runtime without a transport or API.
                                    let runtime = phase.enroll_runtime(control).unwrap();
                                    runtime.close_dispatch();
                                    let stopped = runtime.stop_observation();
                                    EnforcementPhaseReport {
                                        outcome: Ok(EnforcementOutcome::Configured {
                                            ruleset_id: 17,
                                            change,
                                            readme: readiness.readme_verification().clone(),
                                            execution: ExecutionUnverified,
                                        }),
                                        stopped: phase.stop_observation(Some(&stopped)),
                                    }
                                },
                            )
                        },
                        |local, remote, configured| {
                            assert!(matches!(
                                configured,
                                Some(EnforcementOutcome::Configured { ruleset_id: 17, change: actual, .. })
                                    if actual == change
                            ));
                            finish_local_using(
                                local,
                                remote,
                                configured,
                                created,
                                plain(),
                                |_, text| {
                                    assert!(!finished.replace(true));
                                    assert_eq!(
                                        text,
                                        format!(
                                            "Layer initialised, layer manifest created at: layer.json\n\n  README support badge verified.\n  {expected_status} Workflow execution remains unverified."
                                        ),
                                    );
                                    Ok(())
                                },
                            )
                        },
                    )
                },
            )
            .unwrap();
            assert!(finished.get());
        }
    }

    #[test]
    fn unverified_stored_readme_distinguishes_known_missing_badge_from_uncertain_recognition() {
        let mut fixture = Fixture::new(LayerManifestFormat::Yaml);
        let owner = InvocationInterruptOwner::fixture();
        let invocation = InvocationOutput::new(false);
        let readme = fixture.root.join("README.md");
        let unsupported = fixture.root.join("README.rst");
        with_installed_badge(
            &mut fixture,
            &owner,
            &invocation,
            |mut local, created, _, _| {
                fs::write(&readme, b"# Maintainer edit without a badge\n").unwrap();
                let verify = |local: &LocalCommand| {
                    install::verify_manual(local.ready.installed().verification_request()).unwrap()
                };
                let missing = verify(&local);
                assert_eq!(
                    missing,
                    install::ReadmeVerification::Unverified {
                        reason: install::VerificationReason::Missing,
                    }
                );
                fs::write(&unsupported, b"Another README format\n").unwrap();
                let uncertain = verify(&local);
                assert!(matches!(
                    uncertain,
                    install::ReadmeVerification::Unverified {
                        reason: install::VerificationReason::Manual(_),
                    }
                ));
                for (verification, consequence) in [
                    (
                        missing,
                        "The installed consistency check will fail until the README badge is corrected.",
                    ),
                    (
                        uncertain,
                        "The installed consistency check may fail; README correctness has not been established.",
                    ),
                ] {
                    local.remote_readme = Some(verification);
                    let (headline, lines) =
                        init_completion(&local, RemoteCompletion::Uninspected, created);
                    assert_eq!(
                        headline,
                        "Layer initialised, layer manifest created at: layer.yaml"
                    );
                    assert_eq!(
                        lines,
                        ["README badge insertion remains unverified.", consequence]
                    );
                }
                Ok(())
            },
        )
        .unwrap();
    }
}
