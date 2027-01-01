use super::*;
use crate::{
    badge_provider::{self, MetadataOutcome},
    presentation::{InvocationOutput, Presentation},
};
use std::{
    cell::RefCell,
    collections::VecDeque,
    fs,
    rc::Rc,
    time::{Duration, Instant},
};

type Events = Rc<RefCell<Vec<&'static str>>>;

struct Fixture {
    _directory: tempfile::TempDir,
    init: PreparedInit,
}

impl Fixture {
    fn new(readme: Option<&str>) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let init = hydragen::inspect_init(directory.path())
            .unwrap()
            .prepare()
            .unwrap();
        if let Some(readme) = readme {
            fs::write(init.directory().join("README.md"), readme).unwrap();
        }
        Self {
            _directory: directory,
            init,
        }
    }

    fn unchanged(&self, readme: Option<&str>) {
        let names = fs::read_dir(self.init.directory())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect::<Vec<_>>();
        if let Some(readme) = readme {
            assert_eq!(names, vec![std::ffi::OsString::from("README.md")]);
            assert_eq!(
                fs::read_to_string(self.init.directory().join("README.md")).unwrap(),
                readme
            );
        } else {
            assert!(names.is_empty());
        }
    }
}

fn metadata() -> Metadata {
    Metadata {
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
    }
}

fn origin() -> GitHubOrigin {
    badge_repository::fixture_origin(b"https://github.com/team/repo.git\n").unwrap()
}

fn outcome(public: bool, reference: bool) -> MetadataOutcome {
    outcome_for("team", "repo", public, reference)
}

fn outcome_for(owner: &str, repository: &str, public: bool, reference: bool) -> MetadataOutcome {
    let expected_origin = badge_repository::fixture_origin(
        format!("https://github.com/{owner}/{repository}.git\n").as_bytes(),
    )
    .unwrap();
    let document = serde_json::json!({
        "data": {"repository": {
            "owner": {"login": owner},
            "name": repository,
            "nameWithOwner": format!("{owner}/{repository}"),
            "visibility": if public {"PUBLIC"} else {"PRIVATE"},
            "isPrivate": !public,
            "isEmpty": false,
            "defaultBranchRef": if reference {
                Some(serde_json::json!({"name": "main"}))
            } else {
                None
            }
        }}
    });
    MetadataOutcome::Known(
        badge_provider::fixture_metadata(
            &expected_origin,
            badge_provider::Source::GitHubCli,
            &document.to_string(),
        )
        .unwrap(),
    )
}

fn permission() -> Permission {
    // Private cfg(test) construction, not a production selector or publication.
    Permission {
        release: hydragen::badges::workflow::ReleaseParameters::new(
            env!("CARGO_PKG_VERSION"),
            env!("CARGO_PKG_VERSION"),
            "1234567890abcdef1234567890abcdef12345678",
        )
        .unwrap(),
    }
}

fn session() -> GuidedSession {
    GuidedSession::install_with(
        Presentation {
            decorated: false,
            basic: false,
        },
        &InvocationOutput::new(false),
    )
}

struct Script<'inv> {
    owner: &'inv InvocationInterruptOwner,
    events: Events,
    accept: bool,
    format: LayerManifestFormat,
    fallback: bool,
    readme: VecDeque<Option<Readme>>,
    format_failure: Option<FailureCause>,
    cancel_after_format: bool,
    replace_readme_on_try: Option<std::path::PathBuf>,
    skip_failure: bool,
    session_address: Option<usize>,
}

impl<'inv> Script<'inv> {
    fn new(owner: &'inv InvocationInterruptOwner) -> Self {
        Self {
            owner,
            events: Rc::new(RefCell::new(Vec::new())),
            accept: false,
            format: LayerManifestFormat::default(),
            fallback: false,
            readme: VecDeque::new(),
            format_failure: None,
            cancel_after_format: false,
            replace_readme_on_try: None,
            skip_failure: false,
            session_address: None,
        }
    }

    fn input(&mut self, name: &'static str, session: &GuidedSession) {
        // Native controls must be reached only after helpers have stopped.
        let phase = self.owner.begin_read_only_helpers().unwrap();
        let stopped = phase.stop_observation();
        assert_eq!(
            phase.finish_after_stop(stopped),
            InterruptDisposition::Ready
        );
        let address = session as *const GuidedSession as usize;
        if let Some(expected) = self.session_address {
            assert_eq!(address, expected);
        } else {
            self.session_address = Some(address);
        }
        self.events.borrow_mut().push(name);
    }
}

impl Controls for Script<'_> {
    fn consent(
        &mut self,
        session: &mut GuidedSession,
        _: &InvocationInterruptOwner,
    ) -> Result<bool, FailureCause> {
        self.input("consent", session);
        Ok(self.accept)
    }

    fn format(&mut self, session: &mut GuidedSession) -> Result<LayerManifestFormat, FailureCause> {
        self.input("format", session);
        assert!(!self.events.borrow().contains(&"start"));
        if let Some(failure) = self.format_failure.take() {
            return Err(failure);
        }
        if self.cancel_after_format {
            self.owner.fixture_request_signal();
        }
        Ok(self.format)
    }

    fn fallback(
        &mut self,
        session: &mut GuidedSession,
        _: &InvocationInterruptOwner,
    ) -> Result<bool, FailureCause> {
        self.input("fallback", session);
        Ok(self.fallback)
    }

    fn readme(
        &mut self,
        session: &mut GuidedSession,
        _: &InvocationInterruptOwner,
        offer: Option<&TryOffer>,
        after_try: bool,
    ) -> Result<Option<Readme>, FailureCause> {
        self.input(if after_try { "fresh-manual" } else { "readme" }, session);
        if after_try {
            assert!(offer.is_none());
        }
        let choice = self.readme.pop_front().expect("unexpected README choice");
        if choice == Some(Readme::TryAddingAnyway) {
            assert!(offer.is_some());
            if let Some(path) = self.replace_readme_on_try.take() {
                // A fixture human edit, never a managed write by the input flow.
                fs::write(path, "<span>No projection</span>\n").unwrap();
            }
        }
        Ok(choice)
    }

    fn skipped(
        &mut self,
        session: &GuidedSession,
        reason: &SkipReason,
    ) -> Result<(), FailureCause> {
        self.input("skip", session);
        assert!(!reason.explanation().is_empty());
        if self.skip_failure {
            return Err(FailureCause::Native {
                stage: NativeStage::SkipFeedback,
                source: io::Error::new(io::ErrorKind::BrokenPipe, "fixture feedback failure"),
                cancelled: false,
            });
        }
        Ok(())
    }
}

fn run<'inv>(
    fixture: &Fixture,
    owner: &'inv InvocationInterruptOwner,
    script: &mut Script<'inv>,
    origin_result: Result<GitHubOrigin, CancellableOriginError>,
    outcome: MetadataOutcome,
) -> Result<PreparedInput<'inv>, InputFailure<'inv>> {
    let inspect_events = script.events.clone();
    let start_events = script.events.clone();
    let wait_events = script.events.clone();
    collect_after_metadata(
        &permission(),
        &fixture.init,
        metadata(),
        &mut session(),
        owner,
        script,
        |directory, _| {
            inspect_events.borrow_mut().push("inspect");
            assert_eq!(directory, fixture.init.directory());
            origin_result
        },
        |frozen, phase| {
            start_events.borrow_mut().push("start");
            assert_eq!(frozen.owner(), "team");
            assert_eq!(frozen.repository(), "repo");
            Preparation::start_fixture_in_phase(phase, move |_| outcome)
        },
        |preparation, owner, session| {
            wait_events.borrow_mut().push("wait");
            shared::wait_for_metadata(
                preparation,
                owner,
                ExplicitInteractionPolicy::Disabled,
                session.presentation,
                &session.invocation,
            )
        },
    )
}

#[test]
fn actual_closed_gate_and_flag_route_cannot_supply_permission() {
    assert!(hydragen::badges::workflow::production_distribution().is_none());
    assert!(Permission::for_mode(Mode::Guided).is_none());
    assert!(Permission::for_mode(Mode::FlagOnly).is_none());
    // There is no production constructor taking ReleaseParameters or a bool.
    assert!(!INSTALL_DEFAULT);
    assert_eq!(
        INSTALL_QUESTION,
        "Install the Hydragen badge in your README?"
    );
}

#[test]
fn declined_consent_selects_format_without_starting_provider_or_changing_input() {
    let fixture = Fixture::new(None);
    let owner = InvocationInterruptOwner::fixture();
    let mut script = Script::new(&owner);
    let prepared = run(
        &fixture,
        &owner,
        &mut script,
        Ok(origin()),
        outcome(false, false),
    )
    .unwrap();
    assert!(matches!(prepared.outcome, Outcome::Declined));
    assert!(prepared.badge.is_none());
    assert!(prepared.used_decisions.is_none());
    assert_eq!(prepared.input.metadata, metadata());
    assert_eq!(prepared.input.format, LayerManifestFormat::default());
    assert!(std::ptr::eq(prepared.owner, &owner));
    assert_eq!(
        *script.events.borrow(),
        vec!["inspect", "consent", "format"]
    );
    fixture.unchanged(None);
}

#[test]
fn missing_or_unsupported_origin_omits_consent_and_provider_but_keeps_format() {
    for reason in [
        badge_repository::Ineligible::MissingOrigin,
        badge_repository::Ineligible::UnsupportedHost,
        badge_repository::Ineligible::UnsafeEvidence,
        badge_repository::Ineligible::ConflictingOrigins,
    ] {
        let fixture = Fixture::new(None);
        let owner = InvocationInterruptOwner::fixture();
        let mut script = Script::new(&owner);
        let result = run(
            &fixture,
            &owner,
            &mut script,
            Err(CancellableOriginError::Origin(
                badge_repository::Error::Ineligible(reason),
            )),
            outcome(false, false),
        )
        .unwrap();
        assert!(matches!(result.outcome, Outcome::NotOffered { .. }));
        assert!(result.badge.is_none());
        assert_eq!(*script.events.borrow(), vec!["inspect", "format"]);
        fixture.unchanged(None);
    }
}

#[test]
fn all_formats_start_once_after_format_and_return_owned_plan_without_writes() {
    for format in LayerManifestFormat::ALL {
        let fixture = Fixture::new(None);
        let owner = InvocationInterruptOwner::fixture();
        let mut script = Script::new(&owner);
        script.accept = true;
        script.format = format;
        let result = run(
            &fixture,
            &owner,
            &mut script,
            Ok(origin()),
            outcome(true, true),
        )
        .unwrap();
        assert!(matches!(result.outcome, Outcome::Prepared));
        assert_eq!(result.input.metadata, metadata());
        assert_eq!(result.input.format, format);
        let plan = result.badge.unwrap();
        assert_eq!(plan.disclosure().format, format);
        assert_eq!(
            plan.disclosure().files.readme_paths,
            vec![fixture.init.directory().join("README.md")]
        );
        assert_eq!(
            plan.disclosure().files.caller_path.is_some(),
            format == LayerManifestFormat::Jsonc
        );
        assert_eq!(
            *script.events.borrow(),
            vec!["inspect", "consent", "format", "start", "wait"]
        );
        fixture.unchanged(None);
    }
}

#[test]
fn unknown_and_expired_metadata_skip_with_recovery_after_helper_closure() {
    for outcome in [
        MetadataOutcome::Unknown(badge_provider::Unknown::HttpStatus(404)),
        MetadataOutcome::Expired,
    ] {
        let fixture = Fixture::new(None);
        let owner = InvocationInterruptOwner::fixture();
        let mut script = Script::new(&owner);
        script.accept = true;
        let result = run(&fixture, &owner, &mut script, Ok(origin()), outcome).unwrap();
        assert!(matches!(result.outcome, Outcome::Skipped { .. }));
        assert!(result.badge.is_none());
        assert_eq!(result.input.metadata, metadata());
        assert_eq!(
            *script.events.borrow(),
            vec!["inspect", "consent", "format", "start", "wait", "skip"]
        );
        fixture.unchanged(None);
    }
}

#[test]
fn completed_metadata_for_another_repository_is_fatal_without_skip_or_success() {
    let fixture = Fixture::new(None);
    let owner = InvocationInterruptOwner::fixture();
    let mut script = Script::new(&owner);
    script.accept = true;
    let failure = run(
        &fixture,
        &owner,
        &mut script,
        Ok(origin()),
        outcome_for("another-team", "another-repo", false, true),
    )
    .unwrap_err();
    assert!(matches!(
        failure.cause,
        FailureCause::Preflight(PreflightError::Refused(PreflightRefusal::Delivery(
            badge_install::DeliveryError::IdentityMismatch
        )))
    ));
    assert_eq!(failure.helper, Some(InterruptDisposition::Ready));
    assert!(!failure.is_cancellation());
    assert_eq!(
        *script.events.borrow(),
        vec!["inspect", "consent", "format", "start", "wait"]
    );
    assert!(!script.events.borrow().contains(&"skip"));
    fixture.unchanged(None);
}

#[test]
fn optional_delivery_classification_excludes_binding_and_orchestration_failures() {
    for error in [
        badge_install::DeliveryError::IdentityMismatch,
        badge_install::DeliveryError::DynamicRequireCheck,
        badge_install::DeliveryError::PublicFallbackConsentRequired {
            reason: badge_provider::Unknown::Reference,
        },
        badge_install::DeliveryError::Source(hydragen::badges::Error::Setup(
            hydragen::layer_manifest::schema::Error::Setup {
                message: "fixture setup failure".into(),
                detail: None,
            },
        )),
    ] {
        assert!(!optional_refusal(&PreflightRefusal::Delivery(error)));
    }
    for error in [
        badge_install::DeliveryError::SourceSafety(badge_install::SourceSafety::Traversal),
        badge_install::DeliveryError::Resource(badge_install::SourceResource::UrlBytes),
        badge_install::DeliveryError::Source(hydragen::badges::Error::Delivery(
            hydragen::badges::DeliveryError::UnsafeSource,
        )),
        badge_install::DeliveryError::Source(hydragen::badges::Error::Resource(
            hydragen::badges::ResourceLimit::UrlBytes,
        )),
    ] {
        assert!(optional_refusal(&PreflightRefusal::Delivery(error)));
    }
    assert!(optional_refusal(&PreflightRefusal::MetadataUnknown(
        badge_provider::Unknown::HttpStatus(404)
    )));
    assert!(optional_refusal(&PreflightRefusal::MetadataExpired));
    assert!(optional_origin(&CancellableOriginError::Origin(
        badge_repository::Error::Ineligible(badge_repository::Ineligible::MissingOrigin)
    )));
}

#[test]
fn fallback_decline_skips_but_manual_or_try_does_not_authorise_fallback() {
    let fixture = Fixture::new(None);
    let owner = InvocationInterruptOwner::fixture();
    let mut script = Script::new(&owner);
    script.accept = true;
    let result = run(
        &fixture,
        &owner,
        &mut script,
        Ok(origin()),
        outcome(true, false),
    )
    .unwrap();
    assert!(matches!(
        result.outcome,
        Outcome::Skipped {
            reason: SkipReason::Declined(Consent::PublicFallback)
        }
    ));
    assert_eq!(
        *script.events.borrow(),
        vec![
            "inspect", "consent", "format", "start", "wait", "fallback", "skip"
        ]
    );
    fixture.unchanged(None);
}

#[test]
fn fallback_and_manual_are_separate_consumed_grants_with_one_provider() {
    let fixture = Fixture::new(Some("> Introduction.\n"));
    let owner = InvocationInterruptOwner::fixture();
    let mut script = Script::new(&owner);
    script.accept = true;
    script.fallback = true;
    script.readme.push_back(Some(Readme::ManualHandoff));
    let result = run(
        &fixture,
        &owner,
        &mut script,
        Ok(origin()),
        outcome(true, false),
    )
    .unwrap();
    let decisions = result.used_decisions.unwrap();
    assert_eq!(
        decisions.public_fallback,
        Fallback::GrantedForUnavailableDefaultRef
    );
    assert_eq!(decisions.readme, Readme::ManualHandoff);
    assert!(!decisions.tried_then_manual);
    assert!(result.badge.unwrap().disclosure().files.manual.is_some());
    assert_eq!(
        *script.events.borrow(),
        vec![
            "inspect", "consent", "format", "start", "wait", "fallback", "readme"
        ]
    );
    fixture.unchanged(Some("> Introduction.\n"));
}

#[test]
fn try_to_manual_requires_one_fresh_choice_and_preserves_fixture_human_edit() {
    let fixture = Fixture::new(Some("> Introduction.\n"));
    let owner = InvocationInterruptOwner::fixture();
    let mut script = Script::new(&owner);
    script.accept = true;
    script
        .readme
        .extend([Some(Readme::TryAddingAnyway), Some(Readme::ManualHandoff)]);
    script.replace_readme_on_try = Some(fixture.init.directory().join("README.md"));
    let result = run(
        &fixture,
        &owner,
        &mut script,
        Ok(origin()),
        outcome(false, false),
    )
    .unwrap();
    let decisions = result.used_decisions.unwrap();
    assert!(decisions.tried_then_manual);
    assert_eq!(decisions.readme, Readme::ManualHandoff);
    assert_eq!(decisions.public_fallback, Fallback::NotGranted);
    assert_eq!(
        *script.events.borrow(),
        vec![
            "inspect",
            "consent",
            "format",
            "start",
            "wait",
            "readme",
            "fresh-manual"
        ]
    );
    fixture.unchanged(Some("<span>No projection</span>\n"));
}

#[test]
fn manual_decline_is_optional_skip_not_deliberate_cancellation() {
    let fixture = Fixture::new(Some("<span>No projection</span>\n"));
    let owner = InvocationInterruptOwner::fixture();
    let mut script = Script::new(&owner);
    script.accept = true;
    script.readme.push_back(None);
    let result = run(
        &fixture,
        &owner,
        &mut script,
        Ok(origin()),
        outcome(false, false),
    )
    .unwrap();
    assert!(matches!(
        result.outcome,
        Outcome::Skipped {
            reason: SkipReason::Declined(Consent::ManualInsertion)
        }
    ));
    assert!(!owner.signal_requested());
    fixture.unchanged(Some("<span>No projection</span>\n"));
}

#[test]
fn format_failure_or_observed_cancellation_starts_no_provider() {
    for cancelled in [false, true] {
        let fixture = Fixture::new(None);
        let owner = InvocationInterruptOwner::fixture();
        let mut script = Script::new(&owner);
        script.accept = true;
        script.format_failure = Some(FailureCause::Native {
            stage: NativeStage::Format,
            source: io::Error::from(io::ErrorKind::Interrupted),
            cancelled,
        });
        let failure = run(
            &fixture,
            &owner,
            &mut script,
            Ok(origin()),
            outcome(false, false),
        )
        .unwrap_err();
        assert_eq!(failure.is_cancellation(), cancelled);
        assert_eq!(
            *script.events.borrow(),
            vec!["inspect", "consent", "format"]
        );
        assert!(!owner.signal_requested());
        fixture.unchanged(None);
    }
}

#[test]
fn monotonic_signal_after_format_prevents_provider_and_has_no_input_completion() {
    let fixture = Fixture::new(None);
    let owner = InvocationInterruptOwner::fixture();
    let mut script = Script::new(&owner);
    script.accept = true;
    script.cancel_after_format = true;
    let failure = run(
        &fixture,
        &owner,
        &mut script,
        Ok(origin()),
        outcome(false, false),
    )
    .unwrap_err();
    assert!(failure.is_cancellation());
    assert!(owner.signal_requested());
    assert_eq!(
        *script.events.borrow(),
        vec!["inspect", "consent", "format"]
    );
    fixture.unchanged(None);
}

#[test]
fn unacknowledged_origin_work_is_fatal_even_when_origin_was_optional() {
    let fixture = Fixture::new(None);
    let owner = InvocationInterruptOwner::fixture();
    let mut script = Script::new(&owner);
    let failure = collect_after_metadata(
        &permission(),
        &fixture.init,
        metadata(),
        &mut session(),
        &owner,
        &mut script,
        |_, phase| {
            let _unacknowledged = phase
                .register_origin(Instant::now() + Duration::from_secs(1))
                .unwrap();
            Err(CancellableOriginError::Origin(
                badge_repository::Error::Ineligible(badge_repository::Ineligible::MissingOrigin),
            ))
        },
        |_, _| panic!("provider must not start"),
        |_, _, _| panic!("wait must not start"),
    )
    .unwrap_err();
    assert!(failure.cleanup_uncertain());
    assert!(matches!(failure.cause, FailureCause::Origin(_)));
    assert!(script.events.borrow().is_empty());
    fixture.unchanged(None);
}

#[test]
fn unacknowledged_metadata_stop_cannot_become_optional_skip() {
    let fixture = Fixture::new(None);
    let owner = InvocationInterruptOwner::fixture();
    let mut script = Script::new(&owner);
    script.accept = true;
    let failure = collect_after_metadata(
        &permission(),
        &fixture.init,
        metadata(),
        &mut session(),
        &owner,
        &mut script,
        |_, _| Ok(origin()),
        |_, phase| {
            Preparation::start_fixture_in_phase(phase, |control| {
                badge_provider::fixture_outcome_without_ack(&control)
            })
        },
        |preparation, owner, session| {
            shared::wait_for_metadata(
                preparation,
                owner,
                ExplicitInteractionPolicy::Disabled,
                session.presentation,
                &session.invocation,
            )
        },
    )
    .unwrap_err();
    assert!(failure.cleanup_uncertain());
    assert!(matches!(failure.cause, FailureCause::CleanupUncertain));
    assert_eq!(*script.events.borrow(), vec!["consent", "format"]);
    fixture.unchanged(None);
}

#[test]
fn worker_cancelled_outcome_is_fatal_not_an_invented_user_cancellation() {
    let fixture = Fixture::new(None);
    let owner = InvocationInterruptOwner::fixture();
    let mut script = Script::new(&owner);
    script.accept = true;
    let failure = run(
        &fixture,
        &owner,
        &mut script,
        Ok(origin()),
        MetadataOutcome::Cancelled,
    )
    .unwrap_err();
    assert!(matches!(
        failure.cause,
        FailureCause::UnexpectedPreparationStop
    ));
    assert!(!failure.is_cancellation());
    fixture.unchanged(None);
}

#[test]
fn invalid_metadata_is_fatal_before_any_origin_or_question_callback() {
    let fixture = Fixture::new(None);
    let owner = InvocationInterruptOwner::fixture();
    let mut script = Script::new(&owner);
    let mut invalid = metadata();
    invalid.name = "UPPERCASE".into();
    let failure = collect_after_metadata(
        &permission(),
        &fixture.init,
        invalid,
        &mut session(),
        &owner,
        &mut script,
        |_, _| panic!("origin must not run"),
        |_, _| panic!("provider must not run"),
        |_, _, _| panic!("wait must not run"),
    )
    .unwrap_err();
    assert!(matches!(failure.cause, FailureCause::MetadataValidation(_)));
    assert!(failure.helper.is_none());
    assert!(script.events.borrow().is_empty());
    fixture.unchanged(None);
}

#[test]
fn already_observed_signal_prevents_all_origin_provider_and_control_callbacks() {
    let fixture = Fixture::new(None);
    let owner = InvocationInterruptOwner::fixture();
    owner.fixture_request_signal();
    let mut script = Script::new(&owner);
    let failure = collect_after_metadata(
        &permission(),
        &fixture.init,
        metadata(),
        &mut session(),
        &owner,
        &mut script,
        |_, _| panic!("origin must not run"),
        |_, _| panic!("provider must not run"),
        |_, _, _| panic!("wait must not run"),
    )
    .unwrap_err();
    assert!(failure.is_cancellation());
    assert!(failure.helper.is_none());
    assert!(script.events.borrow().is_empty());
    fixture.unchanged(None);
}

#[test]
fn metadata_worker_start_failure_is_fatal_and_retains_primary_io_error() {
    let fixture = Fixture::new(None);
    let owner = InvocationInterruptOwner::fixture();
    let mut script = Script::new(&owner);
    script.accept = true;
    let failure = collect_after_metadata(
        &permission(),
        &fixture.init,
        metadata(),
        &mut session(),
        &owner,
        &mut script,
        |_, _| Ok(origin()),
        |_, _| {
            Err(StartFailure::Worker(io::Error::other(
                "fixture worker creation failure",
            )))
        },
        |_, _, _| panic!("wait must not run after start failure"),
    )
    .unwrap_err();
    assert!(matches!(
        failure.cause,
        FailureCause::Start(StartFailure::Worker(ref source))
            if source.to_string() == "fixture worker creation failure"
    ));
    assert_eq!(failure.helper, Some(InterruptDisposition::Ready));
    assert!(!failure.is_cancellation());
    assert_eq!(*script.events.borrow(), vec!["consent", "format"]);
    fixture.unchanged(None);
}

#[test]
fn metadata_cleanup_reason_is_not_downgraded_to_optional_unavailability() {
    let fixture = Fixture::new(None);
    let owner = InvocationInterruptOwner::fixture();
    let mut script = Script::new(&owner);
    script.accept = true;
    let failure = run(
        &fixture,
        &owner,
        &mut script,
        Ok(origin()),
        MetadataOutcome::Unknown(badge_provider::Unknown::Cleanup),
    )
    .unwrap_err();
    assert!(failure.cleanup_uncertain());
    assert!(matches!(
        failure.cause,
        FailureCause::Preflight(PreflightError::Refused(PreflightRefusal::MetadataUnknown(
            badge_provider::Unknown::Cleanup
        )))
    ));
    assert!(!script.events.borrow().contains(&"skip"));
    fixture.unchanged(None);
}

#[test]
fn skip_feedback_failure_is_fatal_and_does_not_claim_creation() {
    let fixture = Fixture::new(None);
    let owner = InvocationInterruptOwner::fixture();
    let mut script = Script::new(&owner);
    script.accept = true;
    script.skip_failure = true;
    let failure = run(
        &fixture,
        &owner,
        &mut script,
        Ok(origin()),
        MetadataOutcome::Expired,
    )
    .unwrap_err();
    assert!(matches!(
        failure.cause,
        FailureCause::Native {
            stage: NativeStage::SkipFeedback,
            cancelled: false,
            ..
        }
    ));
    fixture.unchanged(None);
}

#[test]
fn unexplained_interrupted_input_does_not_reuse_a_cancellation_observation() {
    let mut session = session();
    session.begin_handoff_control();
    let failure = native_failure(
        &session,
        NativeStage::Format,
        io::Error::from(io::ErrorKind::Interrupted),
    );
    assert!(matches!(
        failure,
        FailureCause::Native {
            cancelled: false,
            ..
        }
    ));
    session
        .cancelled
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let failure = native_failure(
        &session,
        NativeStage::Format,
        io::Error::from(io::ErrorKind::Interrupted),
    );
    assert!(matches!(
        failure,
        FailureCause::Native {
            cancelled: true,
            ..
        }
    ));
    session.begin_handoff_control();
    let failure = native_failure(
        &session,
        NativeStage::BadgeConsent,
        io::Error::new(io::ErrorKind::Interrupted, "fixture operational failure"),
    );
    assert!(matches!(
        failure,
        FailureCause::Native {
            cancelled: false,
            ..
        }
    ));
}
