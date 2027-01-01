//! Inactive local explicit-install execution, between 14B2 and 14C3.
//!
//! No dispatch, helper phase, OS-handler registration, remote operation, readiness
//! check or successful outro lives here. The parent owns module declarations and
//! consumes the moving 14B2 flow into this boundary.
use std::{
    fmt,
    io::{self, Write},
};

use hydragen::{
    LayerManifestDiscovery,
    badges::{install, placement},
    diagnostic_text::display,
    inline_list::Conjunction::And,
};

use crate::{
    badge_clipboard::CopyObservation,
    badge_install::{
        DeliveryDisclosure, Disclosure, ExplicitPublicFallbackAuthority, ExplicitReadmeChoice,
        OriginalRepositoryIdentity, PreparedExplicit, PublicReference,
    },
    badge_interrupt::InvocationInterruptOwner,
    diagnostic_body::Diagnostic,
    interaction::{GuidedSession, badge_install_handoff},
    presentation::{InvocationOutput, Presentation, Severity},
};

#[path = "badge_init_execute.rs"]
pub(crate) mod init;

/// Reporting/context facts supplied while consuming 14B2. These cannot create a
/// prepared plan or confer placement, manual, fallback or remote authority.
pub(crate) struct RetainedContext {
    pub(crate) discoveries: Vec<LayerManifestDiscovery>,
    pub(crate) used_public_fallback: ExplicitPublicFallbackAuthority,
    pub(crate) used_readme_decision: ExplicitReadmeChoice,
    pub(crate) intent: install::RequireCheck,
    pub(crate) session: Option<GuidedSession>,
    /// The invocation's established input policy, not a colour decision.
    pub(crate) interaction_allowed: bool,
}

struct PreparedLocal {
    plan: install::PreparedExisting,
    disclosure: Disclosure,
    original_repository: OriginalRepositoryIdentity,
    context: RetainedContext,
}

impl PreparedLocal {
    // Only an already prepared, scoped plan can enter this boundary.
    fn consume(prepared: PreparedExplicit, context: RetainedContext) -> Self {
        let (plan, disclosure, original_repository) = prepared.into_parts();
        Self {
            plan,
            disclosure,
            original_repository,
            context,
        }
    }
}

/// Successful local continuation, not a final operation outcome. Private fields
/// prevent callers from changing Installed's public ledger before offer checks.
pub(crate) struct ReadyLocal {
    installed: install::Installed,
    latest_verification: Option<install::ReadmeVerification>,
    final_copy: Option<CopyObservation>,
    new_managed_caller: bool,
    disclosure: Disclosure,
    original_repository: OriginalRepositoryIdentity,
    context: RetainedContext,
}

impl ReadyLocal {
    pub(crate) fn installed(&self) -> &install::Installed {
        &self.installed
    }
    pub(crate) fn latest_verification(&self) -> Option<&install::ReadmeVerification> {
        self.latest_verification.as_ref()
    }
    pub(crate) fn final_copy(&self) -> Option<CopyObservation> {
        self.final_copy
    }
    pub(crate) fn disclosure(&self) -> &Disclosure {
        &self.disclosure
    }
    pub(crate) fn original_repository(&self) -> &OriginalRepositoryIdentity {
        &self.original_repository
    }
    pub(crate) fn discoveries(&self) -> &[LayerManifestDiscovery] {
        &self.context.discoveries
    }
    pub(crate) fn intent(&self) -> install::RequireCheck {
        self.context.intent
    }
    pub(crate) fn used_decisions(&self) -> (ExplicitPublicFallbackAuthority, ExplicitReadmeChoice) {
        (
            self.context.used_public_fallback,
            self.context.used_readme_decision,
        )
    }
    pub(crate) fn session_mut(&mut self) -> Option<&mut GuidedSession> {
        self.context.session.as_mut()
    }
    /// Only an initial-offer candidate. 14C3 must also obtain fresh managed
    /// readiness before offering and separate consent before remote work.
    pub(crate) fn initial_offer_candidate(&self) -> bool {
        self.new_managed_caller && self.context.interaction_allowed
    }
    /// Borrow disjoint local state for 14C3 without permitting ledger mutation.
    pub(crate) fn enforcement_parts(
        &mut self,
    ) -> (&install::Installed, &mut Option<GuidedSession>) {
        (&self.installed, &mut self.context.session)
    }
    /// Transfer only after 14C3 has made its provenance-sensitive decisions.
    pub(crate) fn into_parts(
        self,
    ) -> (
        install::Installed,
        Option<install::ReadmeVerification>,
        Option<CopyObservation>,
        Disclosure,
        OriginalRepositoryIdentity,
        RetainedContext,
    ) {
        (
            self.installed,
            self.latest_verification,
            self.final_copy,
            self.disclosure,
            self.original_repository,
            self.context,
        )
    }
}

#[derive(Debug)]
pub(crate) enum FailureCause {
    Disclosure(io::Error),
    CancelledBeforeExecution,
    Execution(install::ExecutionError),
    Verification {
        installed: install::Installed,
        source: install::VerificationError,
    },
    ManualInteractionDisabled {
        installed: install::Installed,
    },
    Handoff(badge_install_handoff::Failure),
}

/// All original context and any actual write/cleanup/copy facts survive failure.
/// Reporting is left to the owner of the full operation.
pub(crate) struct LocalFailure {
    cause: FailureCause,
    disclosure: Disclosure,
    original_repository: OriginalRepositoryIdentity,
    context: RetainedContext,
}

impl fmt::Debug for LocalFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LocalFailure")
            .field("cause", &self.cause)
            .field("original_repository", &self.original_repository)
            .field("discoveries", &self.context.discoveries)
            .field("has_session", &self.context.session.is_some())
            .finish_non_exhaustive()
    }
}

impl fmt::Display for LocalFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.diagnostic().body())
    }
}

impl std::error::Error for LocalFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.cause {
            FailureCause::Disclosure(error) => Some(error),
            FailureCause::Execution(error) => Some(error),
            FailureCause::Verification { source, .. } => Some(source),
            FailureCause::Handoff(error) => Some(error),
            _ => None,
        }
    }
}

impl LocalFailure {
    pub(crate) fn cause(&self) -> &FailureCause {
        &self.cause
    }
    pub(crate) fn ledger(&self) -> Option<&install::Ledger> {
        match &self.cause {
            FailureCause::Execution(error) => Some(&error.ledger),
            FailureCause::Verification { installed, .. }
            | FailureCause::ManualInteractionDisabled { installed } => Some(&installed.ledger),
            FailureCause::Handoff(error) => Some(&error.installed().ledger),
            _ => None,
        }
    }
    pub(crate) fn discoveries(&self) -> &[LayerManifestDiscovery] {
        &self.context.discoveries
    }
    pub(crate) fn original_repository(&self) -> &OriginalRepositoryIdentity {
        &self.original_repository
    }
    pub(crate) fn disclosure(&self) -> &Disclosure {
        &self.disclosure
    }
    pub(crate) fn session_mut(&mut self) -> Option<&mut GuidedSession> {
        self.context.session.as_mut()
    }
    pub(crate) fn is_reported_cancellation(&self) -> bool {
        matches!(&self.cause, FailureCause::Handoff(error) if error.is_reported_cancellation())
    }
    pub(crate) fn diagnostic(&self) -> Diagnostic {
        self.diagnostic_in(&crate::diagnostic_paths::PathContext::default())
    }

    pub(crate) fn diagnostic_in(&self, paths: &crate::diagnostic_paths::PathContext) -> Diagnostic {
        use crate::diagnostic_body::DiagnosticText as Text;
        if let FailureCause::Handoff(error) = &self.cause {
            return error.diagnostic_in(paths);
        }
        let (headline, cause) = match &self.cause {
            FailureCause::Disclosure(error) => (
                "Could not deliver the support badge installation disclosure.",
                Some(display(error).to_string()),
            ),
            FailureCause::CancelledBeforeExecution => ("Support badge setup cancelled.", None),
            FailureCause::Execution(_) => {
                ("Could not finish local support badge installation.", None)
            }
            FailureCause::Verification { .. } => {
                ("Could not verify the best-effort README insertion.", None)
            }
            FailureCause::ManualInteractionDisabled { .. } => (
                "The executed manual README handoff requires guided interaction.",
                None,
            ),
            FailureCause::Handoff(_) => unreachable!(),
        };
        let mut diagnostic = Diagnostic::new(Text::prose(headline));
        if let Some(cause) = cause {
            diagnostic.details.field("Cause:", cause);
        }
        let nested = match &self.cause {
            FailureCause::Execution(error) => {
                Some(crate::diagnostics::badge_execution_diagnostic(error, paths))
            }
            FailureCause::Verification { source, .. } => Some(
                crate::diagnostics::badge_verification_diagnostic(source, paths),
            ),
            _ => None,
        };
        if let Some(nested) = nested {
            diagnostic.details.push(nested.summary);
            diagnostic.details.extend(nested.details);
            if let Some(state) = nested.state {
                diagnostic.details.push(state);
            }
        }
        diagnostic.state = Some(match self.ledger() {
            Some(ledger) => {
                crate::diagnostics::badge_ledger_details(ledger, paths, &mut diagnostic.details);
                Text::prose("Remote settings were not changed by this local step.")
            }
            None => Text::prose(
                "No installation writes were attempted. Remote settings were not changed.",
            ),
        });
        diagnostic.correction = Some(if self.ledger().is_some() {
            Text::prose(
                "Inspect the retained files and any reported staging or cleanup paths before retrying. Manual README edits were not undone.",
            )
        } else {
            Text::prose("Check the output destination and retry explicit installation when ready.")
        });
        diagnostic
    }
}

/// `output` is the owner's stderr disclosure stream, never the final stdout
/// result. The owner must pass its existing interaction policy and signal owner.
pub(crate) fn execute_local(
    prepared: PreparedExplicit,
    context: RetainedContext,
    owner: &InvocationInterruptOwner,
    presentation: Presentation,
    invocation: &InvocationOutput,
    output: &mut impl Write,
) -> Result<ReadyLocal, LocalFailure> {
    execute_with(
        PreparedLocal::consume(prepared, context),
        presentation,
        invocation,
        output,
        || owner.signal_requested(),
        install::execute_existing,
        install::verify_manual,
        |installed, slot| {
            let session =
                slot.get_or_insert_with(|| GuidedSession::install_with(presentation, invocation));
            badge_install_handoff::run(installed, session).map(|done| done.into_parts())
        },
    )
}

/// Combined native-command fixtures use actual preparation/execution and the
/// existing handoff controls, but have no desktop clipboard backend.
#[cfg(test)]
pub(crate) fn execute_inert_fixture(
    prepared: PreparedExplicit,
    context: RetainedContext,
    owner: &InvocationInterruptOwner,
    presentation: Presentation,
    invocation: &InvocationOutput,
    output: &mut impl Write,
) -> Result<ReadyLocal, LocalFailure> {
    execute_with(
        PreparedLocal::consume(prepared, context),
        presentation,
        invocation,
        output,
        || owner.signal_requested(),
        install::execute_existing,
        install::verify_manual,
        |installed, slot| {
            let session =
                slot.get_or_insert_with(|| GuidedSession::install_with(presentation, invocation));
            badge_install_handoff::run_inert_fixture(installed, session)
                .map(|done| done.into_parts())
        },
    )
}

type HandoffParts = (
    install::Installed,
    Option<install::ReadmeVerification>,
    Option<CopyObservation>,
);

// Small private seams, not an alternative production runner or authority API.
fn execute_with(
    prepared: PreparedLocal,
    presentation: Presentation,
    invocation: &InvocationOutput,
    output: &mut impl Write,
    cancelled: impl FnOnce() -> bool,
    execute: impl FnOnce(
        install::PreparedExisting,
    ) -> Result<install::Installed, install::ExecutionError>,
    verify: impl FnOnce(
        &install::VerificationRequest,
    ) -> Result<install::ReadmeVerification, install::VerificationError>,
    handoff: impl FnOnce(
        install::Installed,
        &mut Option<GuidedSession>,
    ) -> Result<HandoffParts, badge_install_handoff::Failure>,
) -> Result<ReadyLocal, LocalFailure> {
    let PreparedLocal {
        plan,
        disclosure,
        original_repository,
        mut context,
    } = prepared;
    let result = (|| {
        // Current is derived from the immutable prepared actions: Current README
        // and no caller creation. It is not a claim from mutable Installed fields.
        // Never silently replan this readonly repeat into a writing operation.
        let quiet_current = plan.disclosure().initial_state == install::LocalState::Current
            && context.intent == install::RequireCheck::Omitted
            && context.session.is_none()
            && context.used_public_fallback == ExplicitPublicFallbackAuthority::NotGranted
            && context.used_readme_decision == ExplicitReadmeChoice::AutomaticOnly;
        if quiet_current {
            if deliver_duplicate_warnings(&context.discoveries, presentation, invocation, output)
                .map_err(FailureCause::Disclosure)?
            {
                output.flush().map_err(FailureCause::Disclosure)?;
            }
        } else {
            // All write-capable, requested and actual-question routes retain the
            // successful full disclosure plus flush barrier before execution.
            deliver_disclosure(
                &disclosure,
                plan.declaration(),
                &context.discoveries,
                presentation,
                invocation,
                output,
            )
            .map_err(FailureCause::Disclosure)?;
        }
        if cancelled() {
            return Err(FailureCause::CancelledBeforeExecution);
        }
        let installed = execute(plan).map_err(FailureCause::Execution)?;
        // Capture immediately, before any facade/caller can access public fields.
        let new_managed_caller = installed
            .ledger
            .caller
            .as_ref()
            .is_some_and(|record| record.state == install::FileState::Created);
        let (installed, latest_verification, final_copy) =
            follow_up_local(installed, &mut context, verify, handoff)?;
        Ok((
            installed,
            latest_verification,
            final_copy,
            new_managed_caller,
        ))
    })();
    match result {
        Ok((installed, latest_verification, final_copy, new_managed_caller)) => Ok(ReadyLocal {
            installed,
            latest_verification,
            final_copy,
            new_managed_caller,
            disclosure,
            original_repository,
            context,
        }),
        Err(cause) => Err(LocalFailure {
            cause,
            disclosure,
            original_repository,
            context,
        }),
    }
}

/// Shared post-execution shape, deliberately still private. Its only production
/// caller supplies the actual common executor result. A future reviewed init
/// adapter must supply execute_after_init's result from its private prospective
/// consume path, not public fields or claimed execution booleans.
///
/// This helper executes no plan, creates no ReadyLocal, checks no readiness and
/// emits no successful outro. Init and explicit installation keep their own
/// creation, disclosure, write-order and final-completion owners.
fn follow_up_local(
    installed: install::Installed,
    context: &mut RetainedContext,
    verify: impl FnOnce(
        &install::VerificationRequest,
    ) -> Result<install::ReadmeVerification, install::VerificationError>,
    handoff: impl FnOnce(
        install::Installed,
        &mut Option<GuidedSession>,
    ) -> Result<HandoffParts, badge_install_handoff::Failure>,
) -> Result<HandoffParts, FailureCause> {
    if installed.manual_handoff_view().is_ok() {
        if !context.interaction_allowed {
            return Err(FailureCause::ManualInteractionDisabled { installed });
        }
        handoff(installed, &mut context.session).map_err(FailureCause::Handoff)
    } else if matches!(
        installed.readme_attempt(),
        install::ReadmeAttempt::BestEffort(_)
    ) {
        let verification = match verify(installed.verification_request()) {
            Ok(verification) => verification,
            Err(source) => {
                return Err(FailureCause::Verification { installed, source });
            }
        };
        Ok((installed, Some(verification), None))
    } else {
        Ok((installed, None, None))
    }
}

fn deliver_disclosure(
    disclosure: &Disclosure,
    declaration: &str,
    discoveries: &[LayerManifestDiscovery],
    presentation: Presentation,
    invocation: &InvocationOutput,
    output: &mut impl Write,
) -> io::Result<()> {
    deliver_disclosure_as(
        disclosure,
        declaration,
        discoveries,
        presentation,
        invocation,
        output,
        LayerManifestDisclosure::Existing,
    )
}

/// Init calls this before exclusive creation, retaining the same composition and
/// flush obligation without claiming that an existing layer manifest is kept.
fn deliver_disclosure_for_init(
    disclosure: &Disclosure,
    declaration: &str,
    discoveries: &[LayerManifestDiscovery],
    presentation: Presentation,
    invocation: &InvocationOutput,
    output: &mut impl Write,
) -> io::Result<()> {
    deliver_disclosure_as(
        disclosure,
        declaration,
        discoveries,
        presentation,
        invocation,
        output,
        LayerManifestDisclosure::Init,
    )
}

enum LayerManifestDisclosure {
    Existing,
    Init,
}

fn deliver_duplicate_warnings(
    discoveries: &[LayerManifestDiscovery],
    presentation: Presentation,
    invocation: &InvocationOutput,
    output: &mut impl Write,
) -> io::Result<bool> {
    use crate::diagnostic_body::{DiagnosticText as Text, Row};
    let mut warned = Vec::new();
    // A later no-duplicate observation must not erase earlier duplicate evidence.
    for discovery in discoveries.iter().filter(|value| value.has_duplicates()) {
        if warned.contains(&discovery.directory) {
            continue;
        }
        warned.push(discovery.directory.clone());
        invocation.begin(output)?;
        let names = discovery
            .candidates
            .iter()
            .map(|candidate| candidate.format.filename())
            .collect::<Vec<_>>();
        let selected = discovery
            .selected()
            .map(|candidate| candidate.format.filename())
            .unwrap_or("no selected layer manifest");
        let priority = hydragen::LayerManifestFormat::ALL
            .map(hydragen::LayerManifestFormat::filename)
            .join(" > ");
        let mut warning = Diagnostic::new(
            Text::prose("Multiple layer manifests found in '")
                .then_literal(display(discovery.directory.display()).to_string())
                .then_prose("': ")
                .then_literal(And.join(&names))
                .then_prose("."),
        );
        warning.details.rows(vec![
            Row::Prose(
                Text::literal(selected)
                    .then_prose(" takes priority (priority: ")
                    .then_literal(priority)
                    .then_prose(")."),
            ),
            Row::Prose(Text::prose(
                "Layer manifests are not merged; keep only the intended layer manifest.",
            )),
        ]);
        writeln!(
            output,
            "{}",
            warning.render_severity(presentation, Severity::Warning)
        )?;
    }
    Ok(!warned.is_empty())
}

fn deliver_disclosure_as(
    disclosure: &Disclosure,
    declaration: &str,
    discoveries: &[LayerManifestDiscovery],
    presentation: Presentation,
    invocation: &InvocationOutput,
    output: &mut impl Write,
    layer_manifest: LayerManifestDisclosure,
) -> io::Result<()> {
    use crate::diagnostic_body::{DiagnosticText as Text, Row};
    deliver_duplicate_warnings(discoveries, presentation, invocation, output)?;
    invocation.begin(output)?;
    let mut model = Diagnostic::new(
        Text::prose("Support badge installation for ")
            .then_literal(display(&disclosure.repository.owner).to_string())
            .then_prose("/")
            .then_literal(display(&disclosure.repository.repository).to_string())
            .then_prose("."),
    );
    let mut rows = vec![
        Row::field(
            "Declared Hydragen support:",
            display(declaration).to_string(),
        ),
        Row::field(
            "Repository visibility:",
            Text::prose(match disclosure.repository.visibility {
                crate::badge_provider::Visibility::Public => "public.",
                crate::badge_provider::Visibility::NonPublic => "non-public.",
            }),
        ),
    ];
    match &disclosure.delivery {
        DeliveryDisclosure::Dynamic { source, reference } => {
            rows.push(Row::Prose(
                Text::prose("Shields will read the public layer manifest at ")
                    .then_literal(display(source.as_url().as_str()).to_string())
                    .then_prose("."),
            ));
            let name = match reference {
                PublicReference::ObservedDefaultBranch(name) => name,
                PublicReference::ConfiguredFutureDefaultBranch(name) => {
                    rows.push(Row::Prose(Text::prose(
                        "The default branch is configured but not yet observed.",
                    )));
                    name
                }
            };
            rows.push(Row::field(
                "Default branch:",
                Text::literal(display(name).to_string()).then_prose("."),
            ));
            rows.push(Row::Prose(Text::prose("Commit and push the layer manifest for the image to reflect it; Shields caching can delay updates. No image or source URL was fetched. No consistency workflow is installed.")));
        }
        DeliveryDisclosure::StoredText { reason } => {
            if *reason == install::StoredTextReason::ExplicitlyAuthorisedPublicFallback {
                rows.push(Row::field(
                    "Explicit public fallback:",
                    Text::prose("a usable dynamic default-branch reference was unavailable."),
                ));
            }
            rows.push(Row::Prose(Text::prose("The stored-text image sends the support declaration, icon, and style to Shields, not private source or credentials.")));
            rows.push(Row::Prose(Text::prose("The managed workflow checks consistency read-only. Refresh the badge locally when the declaration changes; installed files do not prove CI execution.")));
        }
    }
    for path in &disclosure.files.readme_paths {
        rows.push(Row::field("README:", display(path.display()).to_string()));
    }
    if let Some(path) = &disclosure.files.caller_path {
        rows.push(Row::field(
            "Consistency workflow:",
            display(path.display()).to_string(),
        ));
    }
    if let Some(pin) = &disclosure.files.retained_caller_pin {
        rows.push(Row::field(
            "Existing caller pin retained:",
            display(pin).to_string(),
        ));
    }
    if disclosure.files.manual.is_some() {
        rows.push(Row::Prose(Text::prose("Managed setup completes before manual README editing; Hydragen will not insert the snippet automatically.")));
    }
    if let Some(best_effort) = &disclosure.files.best_effort {
        match best_effort.projection.policy() {
            placement::ProjectionPolicy::BeforeOpeningRootBlockquote => rows.push(Row::field(
                "Try adding it anyway:",
                Text::prose("insert the linked badge before the opening root blockquote. Introductory presentation remains unverified and a duplicate badge is possible.")
            )),
        }
        rows.push(Row::field(
            "Best-effort target:",
            display(best_effort.path.display()).to_string(),
        ));
        // The prepared Markdown is an immutable native snippet, not authored
        // prose to wrap, escape again, or interpret for diagnostic roles.
        rows.push(Row::Prose(Text::literal(
            best_effort.projection.snippet().markdown.clone(),
        )));
    }
    rows.push(Row::Prose(Text::prose(match layer_manifest {
        LayerManifestDisclosure::Existing =>
            "The existing layer manifest remains unchanged. This local step changes no Git state or remote settings.",
        LayerManifestDisclosure::Init =>
            "The layer manifest will be created exclusively before badge writes. This local step changes no Git state or remote settings.",
    })));
    model.details.rows(rows);
    writeln!(
        output,
        "{}",
        model.render_severity(presentation, Severity::Info)
    )?;
    output.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        badge_install::{self, ExplicitPreparation, ExplicitRequest},
        badge_provider, badge_repository,
    };
    use hydragen::{LayerManifestFormat, badges::workflow};
    use std::{cell::Cell, fs, path::Path};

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
    fn prepared(root: &Path, choice: ExplicitReadmeChoice) -> PreparedExplicit {
        prepared_for(root, choice, install::RequireCheck::Omitted)
    }
    fn prepared_for(
        root: &Path,
        choice: ExplicitReadmeChoice,
        intent: install::RequireCheck,
    ) -> PreparedExplicit {
        let origin =
            badge_repository::fixture_origin(b"https://github.com/team/repo.git\n").unwrap();
        let metadata = badge_provider::fixture_metadata(
            &origin,
            badge_provider::Source::GitHubCli,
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
        let release = workflow::ReleaseParameters::new("0.1.0", "0.1.0", &"1".repeat(40)).unwrap();
        let ready = badge_install::prepare_explicit(
            ExplicitRequest {
                release: &release,
                require_check: intent,
            },
            context.automatic_choices().with_readme_choice(choice),
        )
        .result
        .unwrap();
        match ready {
            ExplicitPreparation::Ready(ready) => ready,
            other => panic!("fixture did not prepare: {other:?}"),
        }
    }
    fn retained(choice: ExplicitReadmeChoice) -> RetainedContext {
        RetainedContext {
            discoveries: Vec::new(),
            used_public_fallback: ExplicitPublicFallbackAuthority::NotGranted,
            used_readme_decision: choice,
            intent: install::RequireCheck::Omitted,
            session: None,
            interaction_allowed: true,
        }
    }
    fn local(root: &Path, choice: ExplicitReadmeChoice) -> PreparedLocal {
        PreparedLocal::consume(prepared(root, choice), retained(choice))
    }
    fn success(result: Result<ReadyLocal, LocalFailure>) -> ReadyLocal {
        result.unwrap_or_else(|error| panic!("{}", error.diagnostic().body()))
    }
    fn failure(result: Result<ReadyLocal, LocalFailure>) -> LocalFailure {
        match result {
            Err(error) => error,
            Ok(_) => panic!("expected local failure"),
        }
    }
    fn run_auto(prepared: PreparedLocal, output: &mut impl Write) -> ReadyLocal {
        success(execute_with(
            prepared,
            plain(),
            &InvocationOutput::new(false),
            output,
            || false,
            install::execute_existing,
            |_| panic!("automatic execution must not verify again"),
            |_, _| panic!("automatic execution must not enter handoff"),
        ))
    }

    #[test]
    fn automatic_and_repeat_have_no_extra_work_or_premature_completion() {
        let root = directory("# Example\n\nOrdinary prose.\n");
        let original_layer = fs::read(root.path().join("layer.yaml")).unwrap();
        let mut output = Vec::new();
        let done = run_auto(
            local(root.path(), ExplicitReadmeChoice::AutomaticOnly),
            &mut output,
        );
        assert!(done.initial_offer_candidate());
        assert!(done.latest_verification().is_none());
        assert!(done.final_copy().is_none());
        assert!(done.context.session.is_none());
        assert!(matches!(
            done.installed().readme_attempt(),
            install::ReadmeAttempt::Automatic
        ));
        assert_eq!(
            fs::read(root.path().join("layer.yaml")).unwrap(),
            original_layer
        );
        let readme = fs::read(root.path().join("README.md")).unwrap();
        let caller = fs::read(root.path().join(workflow::CALLER_PATH)).unwrap();
        output.clear();
        let repeated = run_auto(
            local(root.path(), ExplicitReadmeChoice::AutomaticOnly),
            &mut output,
        );
        assert!(!repeated.initial_offer_candidate());
        assert_eq!(
            repeated.installed().ledger.caller.as_ref().unwrap().state,
            install::FileState::Current
        );
        assert_eq!(fs::read(root.path().join("README.md")).unwrap(), readme);
        assert_eq!(
            fs::read(root.path().join(workflow::CALLER_PATH)).unwrap(),
            caller
        );
        assert!(
            output.is_empty(),
            "an unchanged no-question repeat is quiet until controller completion"
        );
    }

    #[derive(Default)]
    struct Counted {
        bytes: Vec<u8>,
        flushes: usize,
    }
    impl Write for Counted {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            self.flushes += 1;
            Ok(())
        }
    }

    #[test]
    fn quiet_current_uses_no_output_gap_but_still_checks_latch_and_executes_once() {
        let root = directory("# Example\n");
        run_auto(
            local(root.path(), ExplicitReadmeChoice::AutomaticOnly),
            &mut Vec::new(),
        );
        let plan = local(root.path(), ExplicitReadmeChoice::AutomaticOnly);
        assert_eq!(
            plan.plan.disclosure().initial_state,
            install::LocalState::Current
        );
        let checks = Cell::new(0);
        let executions = Cell::new(0);
        let invocation = InvocationOutput::new(true);
        let mut output = Counted::default();
        success(execute_with(
            plan,
            plain(),
            &invocation,
            &mut output,
            || {
                checks.set(checks.get() + 1);
                false
            },
            |plan| {
                executions.set(executions.get() + 1);
                install::execute_existing(plan)
            },
            |_| panic!("quiet automatic repeat must not verify again"),
            |_, _| panic!("quiet repeat must not ask questions"),
        ));
        assert_eq!(checks.get(), 1);
        assert_eq!(executions.get(), 1);
        assert!(output.bytes.is_empty());
        assert_eq!(output.flushes, 0);
        let mut final_stdout = Vec::new();
        invocation.begin(&mut final_stdout).unwrap();
        assert_eq!(
            final_stdout, b"\n",
            "quiet preparation must not claim the first actual output"
        );
    }

    #[test]
    fn quiet_current_never_replans_or_writes_when_bound_snapshot_becomes_stale() {
        let root = directory("# Example\n");
        run_auto(
            local(root.path(), ExplicitReadmeChoice::AutomaticOnly),
            &mut Vec::new(),
        );
        let plan = local(root.path(), ExplicitReadmeChoice::AutomaticOnly);
        let readme = fs::read(root.path().join("README.md")).unwrap();
        let caller = fs::read(root.path().join(workflow::CALLER_PATH)).unwrap();
        let mut changed = fs::read(root.path().join("layer.yaml")).unwrap();
        changed.push(b'\n');
        fs::write(root.path().join("layer.yaml"), &changed).unwrap();
        let executions = Cell::new(0);
        let mut output = Counted::default();
        let error = failure(execute_with(
            plan,
            plain(),
            &InvocationOutput::new(false),
            &mut output,
            || false,
            |plan| {
                executions.set(executions.get() + 1);
                install::execute_existing(plan)
            },
            |_| panic!("stale repeat must not verify"),
            |_, _| panic!("stale repeat must not ask"),
        ));
        assert!(matches!(error.cause(), FailureCause::Execution(_)));
        assert_eq!(executions.get(), 1);
        assert!(output.bytes.is_empty());
        assert_eq!(fs::read(root.path().join("layer.yaml")).unwrap(), changed);
        assert_eq!(fs::read(root.path().join("README.md")).unwrap(), readme);
        assert_eq!(
            fs::read(root.path().join(workflow::CALLER_PATH)).unwrap(),
            caller
        );
    }

    #[test]
    fn quiet_current_delivers_and_flushes_duplicate_warning_without_verbose_disclosure() {
        let root = directory("# Example\n");
        run_auto(
            local(root.path(), ExplicitReadmeChoice::AutomaticOnly),
            &mut Vec::new(),
        );
        fs::write(root.path().join("layer.json"), "{}").unwrap();
        let mut plan = local(root.path(), ExplicitReadmeChoice::AutomaticOnly);
        let duplicate = hydragen::discover(root.path()).unwrap();
        plan.context.discoveries = vec![duplicate.clone(), duplicate];
        let mut output = Counted::default();
        run_auto(plan, &mut output);
        let text = String::from_utf8(output.bytes).unwrap();
        assert_eq!(text.matches("Multiple layer manifests found").count(), 1);
        assert!(!text.contains("Support badge installation for"));
        assert_eq!(output.flushes, 1);
    }

    #[test]
    fn writing_requested_and_retained_session_paths_keep_full_flushed_disclosure() {
        let root = directory("# Example\n");
        let mut initial = Counted::default();
        run_auto(
            local(root.path(), ExplicitReadmeChoice::AutomaticOnly),
            &mut initial,
        );
        assert!(String::from_utf8_lossy(&initial.bytes).contains("Support badge installation for"));
        assert_eq!(initial.flushes, 1);
        let mut requested_context = retained(ExplicitReadmeChoice::AutomaticOnly);
        requested_context.intent = install::RequireCheck::Requested;
        let requested = PreparedLocal::consume(
            prepared_for(
                root.path(),
                ExplicitReadmeChoice::AutomaticOnly,
                install::RequireCheck::Requested,
            ),
            requested_context,
        );
        let mut output = Counted::default();
        run_auto(requested, &mut output);
        assert!(String::from_utf8_lossy(&output.bytes).contains("Support badge installation for"));
        assert_eq!(output.flushes, 1);
        let mut session_plan = local(root.path(), ExplicitReadmeChoice::AutomaticOnly);
        session_plan.context.session = Some(GuidedSession::install_with(
            plain(),
            &InvocationOutput::new(false),
        ));
        let mut output = Counted::default();
        run_auto(session_plan, &mut output);
        assert!(String::from_utf8_lossy(&output.bytes).contains("Support badge installation for"));
        assert_eq!(output.flushes, 1);
    }

    #[test]
    fn init_disclosure_shares_full_flush_but_describes_exclusive_creation() {
        let root = directory("# Example\n");
        let plan = local(root.path(), ExplicitReadmeChoice::AutomaticOnly);
        let mut output = Counted::default();
        deliver_disclosure_for_init(
            &plan.disclosure,
            plan.plan.declaration(),
            &plan.context.discoveries,
            plain(),
            &InvocationOutput::new(false),
            &mut output,
        )
        .unwrap();
        let text = String::from_utf8(output.bytes).unwrap();
        assert!(text.contains("layer manifest will be created exclusively before badge writes"));
        assert!(!text.contains("existing layer manifest remains unchanged"));
        assert_eq!(output.flushes, 1);
    }

    #[test]
    fn typed_disclosure_keeps_roles_full_footprint_and_literal_projected_snippet() {
        let root = directory("> Opening quotation.\n");
        let plan = local(root.path(), ExplicitReadmeChoice::TryAddingAnyway);
        let best_effort = plan.disclosure.files.best_effort.as_ref().unwrap();
        let snippet = &best_effort.projection.snippet().markdown;
        for decorated in [false, true] {
            let presentation = Presentation {
                decorated,
                basic: false,
            };
            let mut output = Counted::default();
            deliver_disclosure(
                &plan.disclosure,
                plan.plan.declaration(),
                &plan.context.discoveries,
                presentation,
                &InvocationOutput::new(false),
                &mut output,
            )
            .unwrap();
            assert_eq!(output.flushes, 1);
            let rendered = String::from_utf8(output.bytes).unwrap();
            let plain = console::strip_ansi_codes(&rendered);
            assert!(
                plain.contains("Support badge installation for team/repo."),
                "{plain}"
            );
            assert!(
                plain.contains(&format!(
                    "README: {}",
                    display(root.path().join("README.md").display())
                )),
                "{plain}"
            );
            assert!(
                plain.contains(&format!(
                    "Best-effort target: {}",
                    display(best_effort.path.display())
                )),
                "{plain}"
            );
            for line in snippet.lines().filter(|line| !line.is_empty()) {
                assert!(
                    plain.contains(line),
                    "immutable snippet line changed: {plain}"
                );
            }
            assert!(rendered.contains(&crate::help::diagnostic_label(
                "Declared Hydragen support:",
                decorated
            )));
            assert!(rendered.contains(&crate::help::diagnostic_label("README:", decorated)));
            assert!(!plain.contains("Error:"), "{plain}");
        }
    }

    struct Broken {
        write_fails: bool,
        flushes: usize,
    }
    impl Write for Broken {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.write_fails {
                Err(io::ErrorKind::BrokenPipe.into())
            } else {
                Ok(bytes.len())
            }
        }
        fn flush(&mut self) -> io::Result<()> {
            self.flushes += 1;
            Err(io::ErrorKind::BrokenPipe.into())
        }
    }
    #[test]
    fn disclosure_write_and_flush_failures_are_hard_barriers() {
        for write_fails in [true, false] {
            let root = directory("# Example\n");
            let before = fs::read(root.path().join("README.md")).unwrap();
            let invocation = InvocationOutput::new(true);
            let mut output = Broken {
                write_fails,
                flushes: 0,
            };
            let error = failure(execute_with(
                local(root.path(), ExplicitReadmeChoice::AutomaticOnly),
                plain(),
                &invocation,
                &mut output,
                || panic!("latch is checked only after successful flush"),
                |_| panic!("disclosure failure must not execute"),
                |_| panic!("must not verify"),
                |_, _| panic!("must not start handoff or clipboard"),
            ));
            assert!(matches!(error.cause(), FailureCause::Disclosure(_)));
            assert!(error.ledger().is_none());
            assert_eq!(output.flushes, usize::from(!write_fails));
            assert_eq!(fs::read(root.path().join("README.md")).unwrap(), before);
            assert!(!root.path().join(".github").exists());
            let mut fallback = Vec::new();
            invocation.begin(&mut fallback).unwrap();
            assert!(fallback.is_empty(), "opening attempt must not repeat");
        }
    }
    #[test]
    fn retained_cancellation_is_checked_after_flush_before_execution() {
        struct Barrier<'a>(&'a Cell<bool>, Vec<u8>);
        impl Write for Barrier<'_> {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                self.1.extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                self.0.set(true);
                Ok(())
            }
        }
        let root = directory("# Example\n");
        let flushed = Cell::new(false);
        let mut output = Barrier(&flushed, Vec::new());
        let error = failure(execute_with(
            local(root.path(), ExplicitReadmeChoice::AutomaticOnly),
            plain(),
            &InvocationOutput::new(false),
            &mut output,
            || {
                assert!(flushed.get());
                true
            },
            |_| panic!("cancelled before writes"),
            |_| panic!("must not verify"),
            |_, _| panic!("must not enter handoff"),
        ));
        assert!(matches!(
            error.cause(),
            FailureCause::CancelledBeforeExecution
        ));
        assert!(
            !error.is_reported_cancellation(),
            "owner still owes cancellation delivery"
        );
        assert!(!root.path().join(".github").exists());
    }
    #[test]
    fn manual_grant_is_not_an_executed_manual_branch() {
        let root = directory("# Example\n\nProse.\n");
        let done = run_auto(
            local(root.path(), ExplicitReadmeChoice::ManualHandoff),
            &mut Vec::new(),
        );
        assert!(done.installed().manual_handoff_view().is_err());
        assert!(done.context.session.is_none());
    }
    #[test]
    fn actual_manual_reuses_same_session_without_touching_clipboard() {
        let root = directory("> Manual introduction.\n");
        let invocation = InvocationOutput::new(false);
        let mut prepared = local(root.path(), ExplicitReadmeChoice::ManualHandoff);
        prepared.context.session = Some(GuidedSession::install_with(plain(), &invocation));
        let called = Cell::new(0);
        let done = success(execute_with(
            prepared,
            plain(),
            &invocation,
            &mut Vec::new(),
            || false,
            install::execute_existing,
            |_| panic!("manual checks belong to phase 13"),
            |installed, slot| {
                called.set(called.get() + 1);
                assert!(installed.manual_handoff_view().is_ok());
                assert!(
                    slot.is_some(),
                    "the existing guided session must be retained"
                );
                assert!(root.path().join(workflow::CALLER_PATH).exists());
                // Scripted continuation: no native controls, clipboard context,
                // desktop helper or copy backend is constructed.
                Ok((installed, None, None))
            },
        ));
        assert_eq!(called.get(), 1);
        assert!(done.context.session.is_some());
        assert!(done.final_copy().is_none());
        assert_eq!(
            fs::read_to_string(root.path().join("README.md")).unwrap(),
            "> Manual introduction.\n"
        );
    }
    #[test]
    fn try_verifies_once_and_retains_best_effort_history_separately() {
        for verified in [false, true] {
            let root = directory("> Manual introduction.\n");
            let calls = Cell::new(0);
            let done = success(execute_with(
                local(root.path(), ExplicitReadmeChoice::TryAddingAnyway),
                plain(),
                &InvocationOutput::new(false),
                &mut Vec::new(),
                || false,
                install::execute_existing,
                |request| {
                    calls.set(calls.get() + 1);
                    if verified {
                        // Exercise the real read-only verifier against the fixture.
                        install::verify_manual(request)
                    } else {
                        Ok(install::ReadmeVerification::Unverified {
                            reason: install::VerificationReason::Missing,
                        })
                    }
                },
                |_, _| panic!("Try is not manual handoff authority"),
            ));
            assert_eq!(calls.get(), 1);
            assert!(matches!(
                done.installed().readme_attempt(),
                install::ReadmeAttempt::BestEffort(_)
            ));
            assert!(matches!(
                done.installed().readme_verification,
                install::ReadmeVerification::Unverified {
                    reason: install::VerificationReason::BestEffortUnverified(_)
                }
            ));
            assert_eq!(
                matches!(
                    done.latest_verification(),
                    Some(install::ReadmeVerification::Verified { .. })
                ),
                verified
            );
            assert!(done.context.session.is_none());
        }
    }
    #[test]
    fn try_verification_failure_retains_completed_write_ledger() {
        let root = directory("> Manual introduction.\n");
        let error = failure(execute_with(
            local(root.path(), ExplicitReadmeChoice::TryAddingAnyway),
            plain(),
            &InvocationOutput::new(false),
            &mut Vec::new(),
            || false,
            install::execute_existing,
            |_| Err(install::VerificationError::CandidatesChanged),
            |_, _| panic!("must not enter handoff"),
        ));
        assert!(matches!(error.cause(), FailureCause::Verification { .. }));
        assert_eq!(
            error.ledger().unwrap().caller.as_ref().unwrap().state,
            install::FileState::Created
        );
        assert_eq!(
            error.ledger().unwrap().readme[0].state,
            install::FileState::Updated
        );
        assert!(error.diagnostic().body().contains("Already created"));
        assert!(!error.diagnostic().body().contains("No files were changed"));
    }
    #[test]
    fn execution_failure_keeps_exact_ledger_and_partial_write_facts() {
        let root = directory("# Example\n");
        let error = failure(execute_with(
            local(root.path(), ExplicitReadmeChoice::AutomaticOnly),
            plain(),
            &InvocationOutput::new(false),
            &mut Vec::new(),
            || false,
            |plan| {
                // Explicit fake failure after real managed setup. Its reported
                // partial bytes are materialised, not claimed from a plan.
                let installed = install::execute_existing(plan)?;
                fs::write(root.path().join("README.md"), "# Partial").unwrap();
                let mut ledger = installed.ledger;
                ledger.readme[0].state = install::FileState::Partial;
                Err(install::ExecutionError {
                    cause: install::ExecutionCause::LayerBytes,
                    ledger,
                })
            },
            |_| panic!("failed execution must not verify"),
            |_, _| panic!("failed execution must not enter handoff"),
        ));
        assert!(matches!(error.cause(), FailureCause::Execution(_)));
        assert_eq!(
            error.ledger().unwrap().readme[0].state,
            install::FileState::Partial
        );
        assert_eq!(
            error.ledger().unwrap().caller.as_ref().unwrap().state,
            install::FileState::Created
        );
        assert_eq!(
            fs::read_to_string(root.path().join("README.md")).unwrap(),
            "# Partial"
        );
        assert!(error.diagnostic().body().contains("Partially created"));
    }
    #[test]
    fn unchanged_prepared_layer_is_rechecked_by_the_common_executor() {
        let root = directory("# Example\n");
        let plan = local(root.path(), ExplicitReadmeChoice::AutomaticOnly);
        fs::write(
            root.path().join("layer.yaml"),
            "name: changed\nhydragen: '=0.0.1'\n",
        )
        .unwrap();
        let error = failure(execute_with(
            plan,
            plain(),
            &InvocationOutput::new(false),
            &mut Vec::new(),
            || false,
            install::execute_existing,
            |_| panic!("stale plan must not verify"),
            |_, _| panic!("stale plan must not enter handoff"),
        ));
        assert!(matches!(error.cause(), FailureCause::Execution(_)));
        assert!(!root.path().join(".github").exists());
        assert_eq!(
            fs::read_to_string(root.path().join("README.md")).unwrap(),
            "# Example\n"
        );
        assert_eq!(
            error.ledger().unwrap().caller.as_ref().unwrap().state,
            install::FileState::Pending
        );
    }
    #[test]
    fn actual_manual_without_a_session_reaches_only_the_handoff_session_factory() {
        let root = directory("> Manual introduction.\n");
        let invocation = InvocationOutput::new(false);
        let factories = Cell::new(0);
        let done = success(execute_with(
            local(root.path(), ExplicitReadmeChoice::ManualHandoff),
            plain(),
            &invocation,
            &mut Vec::new(),
            || false,
            install::execute_existing,
            |_| panic!("no automatic manual verification"),
            |installed, slot| {
                assert!(installed.manual_handoff_view().is_ok());
                slot.get_or_insert_with(|| {
                    factories.set(factories.get() + 1);
                    GuidedSession::install_with(plain(), &invocation)
                });
                Ok((
                    installed,
                    Some(install::ReadmeVerification::Unverified {
                        reason: install::VerificationReason::Missing,
                    }),
                    None,
                ))
            },
        ));
        assert_eq!(factories.get(), 1);
        assert!(done.context.session.is_some());
        assert!(done.latest_verification().is_some());
        assert!(done.final_copy().is_none());
    }
    #[test]
    fn disabled_handoff_retains_writes_without_opening_controls_or_clipboard() {
        let root = directory("> Manual introduction.\n");
        let mut plan = local(root.path(), ExplicitReadmeChoice::ManualHandoff);
        plan.context.interaction_allowed = false;
        let error = failure(execute_with(
            plan,
            plain(),
            &InvocationOutput::new(false),
            &mut Vec::new(),
            || false,
            install::execute_existing,
            |_| panic!("must not verify"),
            |_, _| panic!("must not open controls or construct clipboard"),
        ));
        assert!(matches!(
            error.cause(),
            FailureCause::ManualInteractionDisabled { .. }
        ));
        assert_eq!(
            error.ledger().unwrap().caller.as_ref().unwrap().state,
            install::FileState::Created
        );
        assert!(error.context.session.is_none());
    }
    #[test]
    fn offer_candidate_is_captured_history_not_a_later_mutable_public_field() {
        let root = directory("# Example\n");
        let mut done = run_auto(
            local(root.path(), ExplicitReadmeChoice::AutomaticOnly),
            &mut Vec::new(),
        );
        // Only this private child test can mutate the hidden Installed. External
        // callers have immutable access until the continuation is consumed.
        done.installed.ledger.caller.as_mut().unwrap().state = install::FileState::Current;
        done.installed.local_state = install::LocalState::Partial;
        assert!(done.initial_offer_candidate());
        let mut repeated = run_auto(
            local(root.path(), ExplicitReadmeChoice::AutomaticOnly),
            &mut Vec::new(),
        );
        repeated.installed.ledger.caller.as_mut().unwrap().state = install::FileState::Created;
        assert!(!repeated.initial_offer_candidate());
    }
    #[test]
    fn duplicate_evidence_is_warned_once_and_survives_a_later_clean_observation() {
        let root = directory("# Example\n");
        let mut plan = local(root.path(), ExplicitReadmeChoice::AutomaticOnly);
        let clean = hydragen::discover(root.path()).unwrap();
        let mut duplicate = clean.clone();
        let mut extra = clean.selected().unwrap().clone();
        extra.format = LayerManifestFormat::Json;
        extra.path = root.path().join("layer.json");
        duplicate.candidates.push(extra);
        plan.context.discoveries = vec![duplicate.clone(), clean, duplicate];
        let mut output = Vec::new();
        let done = run_auto(plan, &mut output);
        assert_eq!(done.discoveries().len(), 3);
        let text = String::from_utf8(output).unwrap();
        assert_eq!(text.matches("Multiple layer manifests found").count(), 1);
        assert!(text.contains("layer.yaml and layer.json"));
        assert!(text.contains("layer.yaml takes priority"));
    }
}
