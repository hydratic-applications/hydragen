//! Inactive init execution adapter, compiled as a child of badge_install_execute.
//! Main alone creates the layer manifest and reports its duplicate observation.
//! This adapter retains the original interrupt owner, consumes the exact bound
//! prospective plan, and shares local follow-up without an outro or remote work.

use std::{fmt, io, io::Write, path::Path};

use hydragen::CreatedLayerManifest;

use super::{
    Disclosure, FailureCause, GuidedSession, HandoffParts, InvocationInterruptOwner,
    InvocationOutput, LocalFailure, OriginalRepositoryIdentity, Presentation, ReadyLocal,
    RetainedContext, badge_install_handoff, deliver_disclosure_for_init, follow_up_local, install,
};
use crate::{badge_install::init_plan::PreparedProspective, diagnostic_body::Diagnostic};

/// Only a complete flushed disclosure followed by the original owner's latch
/// check can construct this receipt. It exposes no mutable plan/context access.
pub(crate) struct DisclosedInit<'inv> {
    prepared: PreparedProspective,
    context: RetainedContext,
    owner: &'inv InvocationInterruptOwner,
}

impl fmt::Debug for DisclosedInit<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DisclosedInit")
            .field("original_repository", self.prepared.original_repository())
            .field("has_session", &self.context.session.is_some())
            .finish_non_exhaustive()
    }
}

#[derive(Debug)]
pub(crate) enum PrecreationCause {
    Disclosure(io::Error),
    Cancelled,
    MissingGuidedSession,
}

pub(crate) struct InitPrecreationFailure<'inv> {
    prepared: PreparedProspective,
    context: RetainedContext,
    owner: &'inv InvocationInterruptOwner,
    cause: PrecreationCause,
}

impl fmt::Debug for InitPrecreationFailure<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("InitPrecreationFailure")
            .field("cause", &self.cause)
            .field("original_repository", self.prepared.original_repository())
            .finish_non_exhaustive()
    }
}

impl InitPrecreationFailure<'_> {
    pub(crate) fn cause(&self) -> &PrecreationCause {
        &self.cause
    }
    pub(crate) fn owner(&self) -> &InvocationInterruptOwner {
        self.owner
    }
    pub(crate) fn disclosure(&self) -> &Disclosure {
        self.prepared.disclosure()
    }
    pub(crate) fn original_repository(&self) -> &OriginalRepositoryIdentity {
        self.prepared.original_repository()
    }
    pub(crate) fn session_mut(&mut self) -> Option<&mut GuidedSession> {
        self.context.session.as_mut()
    }
    pub(crate) fn take_session(&mut self) -> Option<GuidedSession> {
        self.context.session.take()
    }
}

/// Called before main attempts create_init. The parent helper shares disclosure
/// composition but uses init-specific layer-creation wording, not the explicit
/// install promise that an existing layer manifest remains unchanged.
pub(crate) fn disclose_before_create<'inv>(
    prepared: PreparedProspective,
    context: RetainedContext,
    owner: &'inv InvocationInterruptOwner,
    presentation: Presentation,
    invocation: &InvocationOutput,
    output: &mut impl Write,
) -> Result<DisclosedInit<'inv>, InitPrecreationFailure<'inv>> {
    let result = (|| {
        // Init must retain its existing guided session; never install another.
        if context.session.is_none() {
            return Err(PrecreationCause::MissingGuidedSession);
        }
        deliver_disclosure_for_init(
            prepared.disclosure(),
            prepared.declaration(),
            &context.discoveries,
            presentation,
            invocation,
            output,
        )
        .map_err(PrecreationCause::Disclosure)?;
        if owner.signal_requested() {
            return Err(PrecreationCause::Cancelled);
        }
        Ok(())
    })();
    match result {
        Ok(()) => Ok(DisclosedInit {
            prepared,
            context,
            owner,
        }),
        Err(cause) => Err(InitPrecreationFailure {
            prepared,
            context,
            owner,
            cause,
        }),
    }
}

impl<'inv> DisclosedInit<'inv> {
    pub(crate) fn owner(&self) -> &InvocationInterruptOwner {
        self.owner
    }
    pub(crate) fn disclosure(&self) -> &Disclosure {
        self.prepared.disclosure()
    }
    /// If create_init fails, main retains its InitCreationError (including
    /// PossiblyPartial) and can borrow this session for its write-aware report.
    pub(crate) fn session_mut(&mut self) -> Option<&mut GuidedSession> {
        self.context.session.as_mut()
    }
    /// Detach on creation failure or exit, not before executing this receipt.
    pub(crate) fn take_session(&mut self) -> Option<GuidedSession> {
        self.context.session.take()
    }

    /// Main must exclusively create its layer manifest and report the resulting
    /// duplicate observation before calling. No substitute owner can be passed.
    pub(crate) fn execute_after_created(
        self,
        created: &CreatedLayerManifest,
    ) -> Result<ReadyLocal, InitLocalFailure<'inv>> {
        self.execute_following(created, install::verify_manual, |installed, slot| {
            // Receipt construction established this invariant, and its
            // private context has not been exposed since then.
            let session = slot
                .as_mut()
                .expect("init receipt retains its guided session");
            badge_install_handoff::run(installed, session).map(|done| done.into_parts())
        })
    }

    /// Test-only native follow-up with no desktop clipboard route, including an
    /// unexpectedly selected manual branch. Prospective execution stays exact.
    #[cfg(test)]
    pub(crate) fn execute_inert_fixture_after_created(
        self,
        created: &CreatedLayerManifest,
    ) -> Result<ReadyLocal, InitLocalFailure<'inv>> {
        self.execute_following(created, install::verify_manual, |installed, slot| {
            let session = slot
                .as_mut()
                .expect("init receipt retains its guided session");
            badge_install_handoff::run_inert_fixture(installed, session)
                .map(|done| done.into_parts())
        })
    }

    // Fixture seam changes follow-up observations only. Execution is always the
    // actual consuming prospective method; no supplied Installed/created flag.
    fn execute_following(
        self,
        created: &CreatedLayerManifest,
        verify: impl FnOnce(
            &install::VerificationRequest,
        ) -> Result<install::ReadmeVerification, install::VerificationError>,
        handoff: impl FnOnce(
            install::Installed,
            &mut Option<GuidedSession>,
        ) -> Result<HandoffParts, badge_install_handoff::Failure>,
    ) -> Result<ReadyLocal, InitLocalFailure<'inv>> {
        let Self {
            prepared,
            mut context,
            owner,
        } = self;
        let created_path = created.path.clone();
        if let Ok(discovery) = &created.observation {
            context.discoveries.push(discovery.clone());
        }
        if owner.signal_requested() {
            return Err(InitLocalFailure {
                created_path,
                owner,
                state: FailedState::Cancelled { prepared, context },
            });
        }
        let executed = match prepared.execute_after_init(created) {
            Ok(executed) => executed,
            Err(error) => {
                let (source, disclosure, original_repository) = error.into_parts();
                return Err(InitLocalFailure {
                    created_path,
                    owner,
                    state: FailedState::Local(LocalFailure {
                        cause: FailureCause::Execution(source),
                        disclosure,
                        original_repository,
                        context,
                    }),
                });
            }
        };
        let (installed, disclosure, original_repository) = executed.into_parts();
        // Freeze actual provenance before Installed reaches any follow-up code.
        let new_managed_caller = installed
            .ledger
            .caller
            .as_ref()
            .is_some_and(|record| record.state == install::FileState::Created);
        match follow_up_local(installed, &mut context, verify, handoff) {
            Ok((installed, latest_verification, final_copy)) => Ok(ReadyLocal {
                installed,
                latest_verification,
                final_copy,
                new_managed_caller,
                disclosure,
                original_repository,
                context,
            }),
            Err(cause) => Err(InitLocalFailure {
                created_path,
                owner,
                state: FailedState::Local(LocalFailure {
                    cause,
                    disclosure,
                    original_repository,
                    context,
                }),
            }),
        }
    }
}

enum FailedState {
    Cancelled {
        prepared: PreparedProspective,
        context: RetainedContext,
    },
    Local(LocalFailure),
}

pub(crate) struct InitLocalFailure<'inv> {
    created_path: std::path::PathBuf,
    owner: &'inv InvocationInterruptOwner,
    state: FailedState,
}

/// Owner-independent failure storage for the invocation error. Detachment moves
/// the complete typed state; it does not rebuild an execution result from a
/// diagnostic, a cloned ledger, or cancellation flags.
pub(crate) struct OwnedInitLocalFailure {
    created_path: std::path::PathBuf,
    state: FailedState,
}

impl fmt::Debug for InitLocalFailure<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("InitLocalFailure")
            .field("created_path", &self.created_path)
            .field("local_failure", &self.local_failure())
            .finish_non_exhaustive()
    }
}

impl InitLocalFailure<'_> {
    /// End the owner borrow while retaining the exact failure and session.
    /// The caller keeps the original invocation owner alive through reporting.
    pub(crate) fn into_owned(self) -> OwnedInitLocalFailure {
        OwnedInitLocalFailure {
            created_path: self.created_path,
            state: self.state,
        }
    }

    pub(crate) fn created_path(&self) -> &Path {
        &self.created_path
    }
    pub(crate) fn owner(&self) -> &InvocationInterruptOwner {
        self.owner
    }
    pub(crate) fn cancelled_before_badge_execution(&self) -> bool {
        matches!(&self.state, FailedState::Cancelled { .. })
    }
    pub(crate) fn local_failure(&self) -> Option<&LocalFailure> {
        match &self.state {
            FailedState::Local(failure) => Some(failure),
            FailedState::Cancelled { .. } => None,
        }
    }
    pub(crate) fn ledger(&self) -> Option<&install::Ledger> {
        self.local_failure().and_then(LocalFailure::ledger)
    }
    pub(crate) fn disclosure(&self) -> &Disclosure {
        match &self.state {
            FailedState::Cancelled { prepared, .. } => prepared.disclosure(),
            FailedState::Local(failure) => failure.disclosure(),
        }
    }
    pub(crate) fn original_repository(&self) -> &OriginalRepositoryIdentity {
        match &self.state {
            FailedState::Cancelled { prepared, .. } => prepared.original_repository(),
            FailedState::Local(failure) => failure.original_repository(),
        }
    }
    pub(crate) fn session_mut(&mut self) -> Option<&mut GuidedSession> {
        match &mut self.state {
            FailedState::Cancelled { context, .. } => context.session.as_mut(),
            FailedState::Local(failure) => failure.session_mut(),
        }
    }
    pub(crate) fn take_session(&mut self) -> Option<GuidedSession> {
        match &mut self.state {
            FailedState::Cancelled { context, .. } => context.session.take(),
            FailedState::Local(failure) => failure.context.session.take(),
        }
    }
    pub(crate) fn is_reported_cancellation(&self) -> bool {
        self.local_failure()
            .is_some_and(LocalFailure::is_reported_cancellation)
    }
    pub(crate) fn diagnostic(&self) -> Diagnostic {
        local_failure_diagnostic(&self.created_path, self.local_failure())
    }
}

impl OwnedInitLocalFailure {
    pub(crate) fn diagnostic_in(&self, paths: &crate::diagnostic_paths::PathContext) -> Diagnostic {
        local_failure_diagnostic_in(&self.created_path, self.local_failure(), paths)
    }
    pub(crate) fn created_path(&self) -> &Path {
        &self.created_path
    }
    pub(crate) fn cancelled_before_badge_execution(&self) -> bool {
        matches!(&self.state, FailedState::Cancelled { .. })
    }
    pub(crate) fn local_failure(&self) -> Option<&LocalFailure> {
        match &self.state {
            FailedState::Local(failure) => Some(failure),
            FailedState::Cancelled { .. } => None,
        }
    }
    pub(crate) fn ledger(&self) -> Option<&install::Ledger> {
        self.local_failure().and_then(LocalFailure::ledger)
    }
    pub(crate) fn disclosure(&self) -> &Disclosure {
        match &self.state {
            FailedState::Cancelled { prepared, .. } => prepared.disclosure(),
            FailedState::Local(failure) => failure.disclosure(),
        }
    }
    pub(crate) fn original_repository(&self) -> &OriginalRepositoryIdentity {
        match &self.state {
            FailedState::Cancelled { prepared, .. } => prepared.original_repository(),
            FailedState::Local(failure) => failure.original_repository(),
        }
    }
    pub(crate) fn session_mut(&mut self) -> Option<&mut GuidedSession> {
        match &mut self.state {
            FailedState::Cancelled { context, .. } => context.session.as_mut(),
            FailedState::Local(failure) => failure.session_mut(),
        }
    }
    pub(crate) fn take_session(&mut self) -> Option<GuidedSession> {
        match &mut self.state {
            FailedState::Cancelled { context, .. } => context.session.take(),
            FailedState::Local(failure) => failure.context.session.take(),
        }
    }
    pub(crate) fn is_reported_cancellation(&self) -> bool {
        self.local_failure()
            .is_some_and(LocalFailure::is_reported_cancellation)
    }
    pub(crate) fn diagnostic(&self) -> Diagnostic {
        local_failure_diagnostic(&self.created_path, self.local_failure())
    }
}

impl fmt::Debug for OwnedInitLocalFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OwnedInitLocalFailure")
            .field("created_path", &self.created_path)
            .field("local_failure", &self.local_failure())
            .finish_non_exhaustive()
    }
}

impl fmt::Display for OwnedInitLocalFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.diagnostic().body())
    }
}

impl std::error::Error for OwnedInitLocalFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.local_failure().map(|failure| failure as _)
    }
}

fn local_failure_diagnostic(created_path: &Path, local: Option<&LocalFailure>) -> Diagnostic {
    local_failure_diagnostic_in(
        created_path,
        local,
        &crate::diagnostic_paths::PathContext::selected(created_path),
    )
}

fn local_failure_diagnostic_in(
    created_path: &Path,
    local: Option<&LocalFailure>,
    paths: &crate::diagnostic_paths::PathContext,
) -> Diagnostic {
    use crate::{diagnostic_body::DiagnosticText as Text, diagnostic_paths::PathRole};
    let mut diagnostic = match local {
        Some(failure) => failure.diagnostic_in(paths),
        None => {
            let mut diagnostic = Diagnostic::new(Text::prose("Support badge setup cancelled."));
            diagnostic.details.field(
                "Layer manifest already created:",
                paths.path(created_path, PathRole::FileSystem),
            );
            diagnostic.state = Some(Text::prose(
                "Badge installation writes were not attempted. Remote settings were not changed.",
            ));
            diagnostic
        }
    };
    diagnostic.correction = Some(
        Text::prose("Keep the created layer manifest and inspect retained files and any staging or cleanup paths. Use ").then_literal("hydragen repo install badge").then_prose(" to continue when ready; do not rerun init. Manual README edits were not undone."),
    );
    diagnostic
}

impl fmt::Display for InitLocalFailure<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.diagnostic().body())
    }
}

impl std::error::Error for InitLocalFailure<'_> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.local_failure().map(|failure| failure as _)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        badge_install::{
            ExplicitPublicFallbackAuthority as Fallback, ExplicitReadmeChoice as Readme,
            init_plan::{self, ProspectivePreparation, ProspectiveRequest},
        },
        badge_provider, badge_repository,
    };
    use hydragen::{LayerManifestFormat, Metadata, PreparedInit, badges::workflow};
    use std::{cell::Cell, fs, path::PathBuf};

    struct Fixture {
        _directory: tempfile::TempDir,
        root: PathBuf,
        init: Option<PreparedInit>,
        metadata: Metadata,
        format: LayerManifestFormat,
        prepared: Option<PreparedProspective>,
        choice: Readme,
    }

    impl Fixture {
        fn new(format: LayerManifestFormat, readme: Option<&str>, choice: Readme) -> Self {
            Self::with_caller(format, readme, choice, false)
        }

        fn with_caller(
            format: LayerManifestFormat,
            readme: Option<&str>,
            choice: Readme,
            existing_caller: bool,
        ) -> Self {
            let directory = tempfile::tempdir().unwrap();
            let init = hydragen::inspect_init(directory.path())
                .unwrap()
                .prepare()
                .unwrap();
            let root = init.directory().to_owned();
            if let Some(readme) = readme {
                fs::write(root.join("README.md"), readme).unwrap();
            }
            let release = workflow::ReleaseParameters::new(
                env!("CARGO_PKG_VERSION"),
                env!("CARGO_PKG_VERSION"),
                "1234567890abcdef1234567890abcdef12345678",
            )
            .unwrap();
            if existing_caller {
                fs::create_dir_all(root.join(".github/workflows")).unwrap();
                fs::write(
                    root.join(workflow::CALLER_PATH),
                    workflow::render_caller(&release),
                )
                .unwrap();
            }
            let metadata = Metadata {
                name: "init-layer".into(),
                author: None,
                description: Some("Accepted description".into()),
            };
            let origin =
                badge_repository::fixture_origin(b"https://github.com/team/repo.git\n").unwrap();
            let document = serde_json::json!({
                "data": {"repository": {
                    "owner": {"login": "team"},
                    "name": "repo",
                    "nameWithOwner": "team/repo",
                    "visibility": "PRIVATE",
                    "isPrivate": true,
                    "isEmpty": false,
                    "defaultBranchRef": null
                }}
            });
            let provider = badge_provider::fixture_metadata(
                &origin,
                badge_provider::Source::GitHubCli,
                &document.to_string(),
            )
            .unwrap();
            let local =
                init_plan::inspect_prospective_with(&init, &metadata, format, |directory| {
                    assert_eq!(directory, root);
                    Ok(origin)
                })
                .unwrap();
            let context = local
                .complete_metadata(badge_provider::MetadataOutcome::Known(provider))
                .unwrap();
            let prepared = init_plan::prepare_prospective(
                ProspectiveRequest { release: &release },
                context.automatic_choices().with_readme_choice(choice),
            )
            .unwrap();
            let ProspectivePreparation::Ready(prepared) = prepared else {
                panic!("fixture must select an actual ready prospective branch");
            };
            drop(context);
            Self {
                _directory: directory,
                root,
                init: Some(init),
                metadata,
                format,
                prepared: Some(prepared),
                choice,
            }
        }

        fn prepared(&mut self) -> PreparedProspective {
            self.prepared.take().unwrap()
        }

        fn context(&self) -> RetainedContext {
            RetainedContext {
                discoveries: Vec::new(),
                used_public_fallback: Fallback::NotGranted,
                used_readme_decision: self.choice,
                intent: install::RequireCheck::Omitted,
                session: Some(GuidedSession::install(plain())),
                interaction_allowed: true,
            }
        }

        fn create(&mut self) -> CreatedLayerManifest {
            self.create_as(self.format)
        }

        fn create_as(&mut self, format: LayerManifestFormat) -> CreatedLayerManifest {
            hydragen::create_init(self.init.take().unwrap(), &self.metadata, format).unwrap()
        }

        fn no_badge_writes(&self) {
            assert!(!self.root.join("README.md").exists());
            assert!(!self.root.join(workflow::CALLER_PATH).exists());
        }
    }

    fn plain() -> Presentation {
        Presentation {
            decorated: false,
            basic: false,
        }
    }

    fn disclosed<'inv>(
        fixture: &mut Fixture,
        owner: &'inv InvocationInterruptOwner,
    ) -> DisclosedInit<'inv> {
        let context = fixture.context();
        disclose_before_create(
            fixture.prepared(),
            context,
            owner,
            plain(),
            &InvocationOutput::new(false),
            &mut Vec::new(),
        )
        .unwrap()
    }

    fn failure<'inv>(result: Result<ReadyLocal, InitLocalFailure<'inv>>) -> InitLocalFailure<'inv> {
        match result {
            Err(failure) => failure,
            Ok(_) => panic!("expected a retained init-local failure, not success"),
        }
    }

    struct Output<'inv> {
        bytes: Vec<u8>,
        fail_write: bool,
        fail_flush: bool,
        flushed: bool,
        request_signal_on_flush: Option<&'inv InvocationInterruptOwner>,
    }

    impl Write for Output<'_> {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.fail_write {
                return Err(io::Error::new(io::ErrorKind::BrokenPipe, "fixture write"));
            }
            self.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            self.flushed = true;
            if let Some(owner) = self.request_signal_on_flush {
                owner.fixture_request_signal();
            }
            if self.fail_flush {
                return Err(io::Error::new(io::ErrorKind::BrokenPipe, "fixture flush"));
            }
            Ok(())
        }
    }

    #[test]
    fn disclosure_write_and_flush_failures_cannot_issue_creation_receipt() {
        for fail_write in [true, false] {
            let mut fixture = Fixture::new(LayerManifestFormat::Yaml, None, Readme::AutomaticOnly);
            let owner = InvocationInterruptOwner::fixture();
            let context = fixture.context();
            let mut output = Output {
                bytes: Vec::new(),
                fail_write,
                fail_flush: !fail_write,
                flushed: false,
                request_signal_on_flush: None,
            };
            let failure = disclose_before_create(
                fixture.prepared(),
                context,
                &owner,
                plain(),
                &InvocationOutput::new(false),
                &mut output,
            )
            .unwrap_err();
            assert!(matches!(failure.cause(), PrecreationCause::Disclosure(_)));
            assert_eq!(output.flushed, !fail_write);
            assert!(std::ptr::eq(failure.owner(), &owner));
            assert!(!fixture.root.join("layer.yaml").exists());
            fixture.no_badge_writes();
        }
    }

    #[test]
    fn complete_disclosure_is_flushed_and_checks_latch_before_receipt() {
        let mut fixture = Fixture::new(LayerManifestFormat::Yaml, None, Readme::AutomaticOnly);
        let owner = InvocationInterruptOwner::fixture();
        let context = fixture.context();
        let mut output = Output {
            bytes: Vec::new(),
            fail_write: false,
            fail_flush: false,
            flushed: false,
            request_signal_on_flush: Some(&owner),
        };
        let failure = disclose_before_create(
            fixture.prepared(),
            context,
            &owner,
            plain(),
            &InvocationOutput::new(false),
            &mut output,
        )
        .unwrap_err();
        assert!(matches!(failure.cause(), PrecreationCause::Cancelled));
        assert!(output.flushed);
        let text = String::from_utf8(output.bytes).unwrap();
        assert!(text.contains("Declared Hydragen support:"));
        assert!(text.contains("Consistency workflow:"));
        assert!(!text.contains("The existing layer manifest remains unchanged."));
        assert!(!fixture.root.join("layer.yaml").exists());
        fixture.no_badge_writes();
    }

    #[test]
    fn receipt_requires_retained_guided_session_without_installing_another() {
        let mut fixture = Fixture::new(LayerManifestFormat::Yaml, None, Readme::AutomaticOnly);
        let owner = InvocationInterruptOwner::fixture();
        let mut context = fixture.context();
        context.session = None;
        let mut output = Vec::new();
        let failure = disclose_before_create(
            fixture.prepared(),
            context,
            &owner,
            plain(),
            &InvocationOutput::new(false),
            &mut output,
        )
        .unwrap_err();
        assert!(matches!(
            failure.cause(),
            PrecreationCause::MissingGuidedSession
        ));
        assert!(output.is_empty());
        fixture.no_badge_writes();
    }

    #[test]
    fn all_formats_use_actual_created_layer_manifest_and_actual_new_caller_provenance() {
        for format in LayerManifestFormat::ALL {
            let mut fixture = Fixture::new(format, None, Readme::AutomaticOnly);
            let owner = InvocationInterruptOwner::fixture();
            let original_repository = fixture
                .prepared
                .as_ref()
                .unwrap()
                .original_repository()
                .clone();
            let receipt = disclosed(&mut fixture, &owner);
            assert!(std::ptr::eq(receipt.owner(), &owner));
            let created = fixture.create();
            assert!(created.observation.is_ok());
            let original = fs::read(&created.path).unwrap();
            let ready = receipt
                .execute_following(
                    &created,
                    |_| panic!("automatic placement does not need best-effort verification"),
                    |_, _| panic!("automatic placement must not enter manual handoff"),
                )
                .unwrap();
            assert_eq!(
                ready.installed().ledger.layer_manifest,
                install::LayerState::Created(created.path.clone())
            );
            assert_eq!(
                ready.installed().ledger.caller.as_ref().unwrap().state,
                install::FileState::Created
            );
            assert!(ready.initial_offer_candidate());
            assert_eq!(ready.original_repository(), &original_repository);
            assert_eq!(ready.disclosure().format, format);
            assert_eq!(
                ready.used_decisions(),
                (Fallback::NotGranted, Readme::AutomaticOnly)
            );
            assert_eq!(fs::read(&created.path).unwrap(), original);
            assert!(ready.latest_verification().is_none());
            assert!(ready.final_copy().is_none());
        }
    }

    #[test]
    fn original_owner_cancellation_after_creation_preserves_layer_and_skips_badge_writes() {
        let mut fixture = Fixture::new(LayerManifestFormat::Yaml, None, Readme::AutomaticOnly);
        let original_owner = InvocationInterruptOwner::fixture();
        let other_owner = InvocationInterruptOwner::fixture();
        let receipt = disclosed(&mut fixture, &original_owner);
        let created = fixture.create();
        let original = fs::read(&created.path).unwrap();
        original_owner.fixture_request_signal();
        assert!(!other_owner.signal_requested());
        // There is intentionally no owner argument that could substitute other_owner.
        let error = failure(receipt.execute_after_created(&created));
        assert!(std::ptr::eq(error.owner(), &original_owner));
        assert!(error.cancelled_before_badge_execution());
        assert_eq!(error.created_path(), created.path);
        assert!(error.ledger().is_none());
        assert!(!error.is_reported_cancellation());
        assert_eq!(fs::read(&created.path).unwrap(), original);
        let diagnostic = error.diagnostic().body();
        assert!(diagnostic.contains("Layer manifest already created"));
        assert!(diagnostic.contains("do not rerun init"));
        assert!(!diagnostic.contains("No files were changed"));
        fixture.no_badge_writes();
    }

    #[test]
    fn wrong_created_directory_is_rejected_by_library_binding_before_badge_writes() {
        let mut expected = Fixture::new(LayerManifestFormat::Yaml, None, Readme::AutomaticOnly);
        let mut other = Fixture::new(LayerManifestFormat::Yaml, None, Readme::AutomaticOnly);
        let owner = InvocationInterruptOwner::fixture();
        let receipt = disclosed(&mut expected, &owner);
        let created = other.create();
        let error = failure(receipt.execute_after_created(&created));
        assert!(matches!(
            error.local_failure().unwrap().cause(),
            FailureCause::Execution(install::ExecutionError {
                cause: install::ExecutionCause::InitBinding,
                ..
            })
        ));
        assert_eq!(error.created_path(), created.path);
        assert!(matches!(
            error.ledger().unwrap().layer_manifest,
            install::LayerState::Created(ref path) if path == &created.path
        ));
        expected.no_badge_writes();
        other.no_badge_writes();
    }

    #[test]
    fn wrong_created_format_is_not_reprepared_or_retargeted() {
        let mut fixture = Fixture::new(LayerManifestFormat::Yaml, None, Readme::AutomaticOnly);
        let owner = InvocationInterruptOwner::fixture();
        let receipt = disclosed(&mut fixture, &owner);
        let created = fixture.create_as(LayerManifestFormat::Json);
        let original = fs::read(&created.path).unwrap();
        let error = failure(receipt.execute_after_created(&created));
        assert!(matches!(
            error.local_failure().unwrap().cause(),
            FailureCause::Execution(install::ExecutionError {
                cause: install::ExecutionCause::InitBinding,
                ..
            })
        ));
        assert_eq!(fs::read(&created.path).unwrap(), original);
        assert!(!fixture.root.join("layer.yaml").exists());
        fixture.no_badge_writes();
    }

    #[test]
    fn changed_created_configuration_bytes_fail_in_every_format() {
        for format in LayerManifestFormat::ALL {
            let mut fixture = Fixture::new(format, None, Readme::AutomaticOnly);
            let owner = InvocationInterruptOwner::fixture();
            let receipt = disclosed(&mut fixture, &owner);
            let created = fixture.create();
            let mut changed_metadata = fixture.metadata.clone();
            changed_metadata.name = "other-layer".into();
            changed_metadata.description = Some("Changed after exclusive creation".into());
            let changed = hydragen::encode_metadata(&changed_metadata, format).unwrap();
            fs::write(&created.path, &changed).unwrap();
            let error = failure(receipt.execute_after_created(&created));
            assert!(matches!(
                error.local_failure().unwrap().cause(),
                FailureCause::Execution(install::ExecutionError {
                    cause: install::ExecutionCause::LayerBytes,
                    ..
                })
            ));
            assert_eq!(fs::read(&created.path).unwrap(), changed);
            fixture.no_badge_writes();
        }
    }

    #[test]
    fn existing_caller_cannot_be_reported_as_created_by_this_invocation() {
        let mut fixture =
            Fixture::with_caller(LayerManifestFormat::Yaml, None, Readme::AutomaticOnly, true);
        let owner = InvocationInterruptOwner::fixture();
        let receipt = disclosed(&mut fixture, &owner);
        let created = fixture.create();
        let ready = receipt.execute_after_created(&created).unwrap();
        assert_eq!(
            ready.installed().ledger.caller.as_ref().unwrap().state,
            install::FileState::Current
        );
        assert!(!ready.initial_offer_candidate());
    }

    #[test]
    fn actual_manual_follow_up_reuses_session_and_freezes_caller_provenance_first() {
        let mut fixture = Fixture::new(
            LayerManifestFormat::Yaml,
            Some("> Introduction.\n"),
            Readme::ManualHandoff,
        );
        let owner = InvocationInterruptOwner::fixture();
        let context = fixture.context();
        let receipt = disclose_before_create(
            fixture.prepared(),
            context,
            &owner,
            plain(),
            &InvocationOutput::new(false),
            &mut Vec::new(),
        )
        .unwrap();
        let created = fixture.create();
        let handoffs = Cell::new(0);
        let ready = receipt
            .execute_following(
                &created,
                |_| panic!("manual verification belongs to the shared handoff"),
                |mut installed, slot| {
                    handoffs.set(handoffs.get() + 1);
                    assert!(installed.manual_handoff_view().is_ok());
                    assert!(
                        slot.is_some(),
                        "the retained init session must reach handoff"
                    );
                    assert_eq!(
                        installed.ledger.caller.as_ref().unwrap().state,
                        install::FileState::Created
                    );
                    // The fixture mutates public reporting data after actual
                    // execution; this cannot change frozen initial-offer provenance.
                    installed.ledger.caller.as_mut().unwrap().state = install::FileState::Current;
                    Ok((installed, None, None))
                },
            )
            .unwrap();
        assert_eq!(handoffs.get(), 1);
        assert!(ready.initial_offer_candidate());
        assert_eq!(
            ready.used_decisions(),
            (Fallback::NotGranted, Readme::ManualHandoff)
        );
        assert_eq!(
            fs::read_to_string(fixture.root.join("README.md")).unwrap(),
            "> Introduction.\n"
        );
    }

    #[test]
    fn actual_try_uses_shared_verification_not_manual_authority() {
        let mut fixture = Fixture::new(
            LayerManifestFormat::Yaml,
            Some("> Introduction.\n"),
            Readme::TryAddingAnyway,
        );
        let owner = InvocationInterruptOwner::fixture();
        let receipt = disclosed(&mut fixture, &owner);
        let created = fixture.create();
        let checks = Cell::new(0);
        let ready = receipt
            .execute_following(
                &created,
                |request| {
                    checks.set(checks.get() + 1);
                    install::verify_manual(request)
                },
                |_, _| panic!("Try must not imply executed manual handoff"),
            )
            .unwrap();
        assert_eq!(checks.get(), 1);
        assert!(matches!(
            ready.installed().readme_attempt(),
            install::ReadmeAttempt::BestEffort(_)
        ));
        assert!(ready.installed().manual_handoff_view().is_err());
        assert!(ready.latest_verification().is_some());
        assert_eq!(
            ready.used_decisions(),
            (Fallback::NotGranted, Readme::TryAddingAnyway)
        );
    }

    #[test]
    fn owned_execution_failure_retains_exact_source_ledger_and_detaches_session_once() {
        fn requires_owned<T: 'static>(_: &T) {}
        let mut fixture = Fixture::new(LayerManifestFormat::Yaml, None, Readme::AutomaticOnly);
        let owner = InvocationInterruptOwner::fixture();
        let receipt = disclosed(&mut fixture, &owner);
        let created = fixture.create();
        let mut changed = fs::read(&created.path).unwrap();
        changed.push(b'\n');
        fs::write(&created.path, &changed).unwrap();
        let borrowed = failure(receipt.execute_after_created(&created));
        let ledger = borrowed.ledger().unwrap().clone();
        let mut owned = borrowed.into_owned();
        requires_owned(&owned);
        // Moving the original owner is now legal; the caller retains it while
        // the detached failure and its original session remain available.
        let retained_owner = owner;
        assert!(!retained_owner.signal_requested());
        assert_eq!(owned.created_path(), created.path);
        assert_eq!(owned.ledger(), Some(&ledger));
        assert!(matches!(
            owned.local_failure().unwrap().cause(),
            FailureCause::Execution(install::ExecutionError {
                cause: install::ExecutionCause::LayerBytes,
                ..
            })
        ));
        let source = std::error::Error::source(&owned).unwrap();
        assert!(source.downcast_ref::<LocalFailure>().is_some());
        let session = owned.take_session().expect("original session retained");
        assert!(owned.take_session().is_none());
        assert_eq!(owned.ledger(), Some(&ledger));
        assert!(matches!(
            owned.local_failure().unwrap().cause(),
            FailureCause::Execution(install::ExecutionError {
                cause: install::ExecutionCause::LayerBytes,
                ..
            })
        ));
        assert_eq!(fs::read(&created.path).unwrap(), changed);
        fixture.no_badge_writes();
        drop(session);
    }

    #[test]
    fn owned_verification_failure_keeps_actual_installed_best_effort_provenance() {
        let mut fixture = Fixture::new(
            LayerManifestFormat::Yaml,
            Some("> Introduction.\n"),
            Readme::TryAddingAnyway,
        );
        let owner = InvocationInterruptOwner::fixture();
        let receipt = disclosed(&mut fixture, &owner);
        let created = fixture.create();
        let borrowed = failure(receipt.execute_following(
            &created,
            |_| Err(install::VerificationError::CandidatesChanged),
            |_, _| panic!("Try is not a manual handoff"),
        ));
        let ledger = borrowed.ledger().unwrap().clone();
        let owned = borrowed.into_owned();
        let boxed: Box<dyn std::error::Error> = Box::new(owned);
        let owned = boxed.downcast_ref::<OwnedInitLocalFailure>().unwrap();
        assert_eq!(owned.ledger(), Some(&ledger));
        match owned.local_failure().unwrap().cause() {
            FailureCause::Verification {
                installed,
                source: install::VerificationError::CandidatesChanged,
            } => {
                assert!(matches!(
                    installed.readme_attempt(),
                    install::ReadmeAttempt::BestEffort(_)
                ));
                assert!(installed.manual_handoff_view().is_err());
                assert_eq!(
                    installed.ledger.caller.as_ref().unwrap().state,
                    install::FileState::Created
                );
                assert_eq!(
                    installed.ledger.readme[0].state,
                    install::FileState::Updated
                );
            }
            other => panic!("lost original typed verification failure: {other:?}"),
        }
        assert!(!owned.is_reported_cancellation());
        assert!(owned.diagnostic().body().contains("do not rerun init"));
    }

    #[test]
    fn owned_cancelled_state_keeps_prospective_context_without_inventing_execution_ledger() {
        let mut fixture = Fixture::new(LayerManifestFormat::Yaml, None, Readme::AutomaticOnly);
        let owner = InvocationInterruptOwner::fixture();
        let receipt = disclosed(&mut fixture, &owner);
        let created = fixture.create();
        owner.fixture_request_signal();
        let borrowed = failure(receipt.execute_after_created(&created));
        let identity = borrowed.original_repository().clone();
        let mut owned = borrowed.into_owned();
        let retained_owner = owner;
        assert!(retained_owner.signal_requested());
        assert!(owned.cancelled_before_badge_execution());
        assert_eq!(owned.created_path(), created.path);
        assert_eq!(owned.original_repository(), &identity);
        assert!(owned.ledger().is_none());
        assert!(owned.local_failure().is_none());
        assert!(std::error::Error::source(&owned).is_none());
        assert!(!owned.is_reported_cancellation());
        assert!(owned.take_session().is_some());
        assert!(owned.take_session().is_none());
        fixture.no_badge_writes();
    }

    #[test]
    fn owned_handoff_boundary_keeps_original_installed_copy_cleanup_and_delivery_facts() {
        let mut fixture = Fixture::new(LayerManifestFormat::Yaml, None, Readme::AutomaticOnly);
        let owner = InvocationInterruptOwner::fixture();
        let receipt = disclosed(&mut fixture, &owner);
        let created = fixture.create();
        let ready = receipt.execute_after_created(&created).unwrap();
        let ReadyLocal {
            installed,
            disclosure,
            original_repository,
            mut context,
            ..
        } = ready;
        let ledger = installed.ledger.clone();
        // Actual automatic provenance refuses before native I/O. Reuse the
        // existing inert backend factory, not fabricated handoff/copy fields.
        let handoff = match badge_install_handoff::run_inert_fixture(
            installed,
            context.session.as_mut().unwrap(),
        ) {
            Err(failure) => failure,
            Ok(_) => panic!("automatic execution cannot supply actual-manual provenance"),
        };
        let borrowed = InitLocalFailure {
            created_path: created.path.clone(),
            owner: &owner,
            state: FailedState::Local(LocalFailure {
                cause: FailureCause::Handoff(handoff),
                disclosure,
                original_repository,
                context,
            }),
        };
        let mut owned = borrowed.into_owned();
        assert_eq!(owned.ledger(), Some(&ledger));
        let FailureCause::Handoff(handoff) = owned.local_failure().unwrap().cause() else {
            panic!("handoff failure must remain a typed retained source");
        };
        assert!(matches!(
            handoff.installed().readme_attempt(),
            install::ReadmeAttempt::Automatic
        ));
        assert!(handoff.installed().manual_handoff_view().is_err());
        assert!(handoff.latest_verification().is_none());
        assert!(handoff.final_copy().is_none());
        assert!(handoff.indicator_cleanup_failure().is_none());
        assert!(handoff.terminal_restore_failure().is_none());
        assert!(handoff.cancellation_feedback_failure().is_none());
        assert!(!handoff.cancellation_feedback_delivered());
        assert!(!handoff.cancellation_feedback_failed());
        assert!(!owned.is_reported_cancellation());
        assert!(
            std::error::Error::source(&owned)
                .unwrap()
                .downcast_ref::<LocalFailure>()
                .is_some()
        );
        assert!(owned.take_session().is_some());
        assert_eq!(owned.ledger(), Some(&ledger));
    }

    #[test]
    fn follow_up_failure_preserves_created_layer_and_completed_file_ledger() {
        let mut fixture = Fixture::new(
            LayerManifestFormat::Yaml,
            Some("> Introduction.\n"),
            Readme::TryAddingAnyway,
        );
        let owner = InvocationInterruptOwner::fixture();
        let receipt = disclosed(&mut fixture, &owner);
        let created = fixture.create();
        let original = fs::read(&created.path).unwrap();
        let error = failure(receipt.execute_following(
            &created,
            |_| Err(install::VerificationError::CandidatesChanged),
            |_, _| panic!("no manual handoff for Try"),
        ));
        assert!(matches!(
            error.local_failure().unwrap().cause(),
            FailureCause::Verification {
                source: install::VerificationError::CandidatesChanged,
                ..
            }
        ));
        let ledger = error.ledger().unwrap();
        assert_eq!(
            ledger.layer_manifest,
            install::LayerState::Created(created.path.clone())
        );
        assert_eq!(
            ledger.caller.as_ref().unwrap().state,
            install::FileState::Created
        );
        assert_eq!(ledger.readme[0].state, install::FileState::Updated);
        assert_eq!(fs::read(&created.path).unwrap(), original);
        assert!(fixture.root.join(workflow::CALLER_PATH).exists());
        assert!(error.diagnostic().body().contains("do not rerun init"));
    }
}
