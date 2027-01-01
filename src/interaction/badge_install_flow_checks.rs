use super::*;
use hydragen::badges::workflow;
use std::{cell::Cell, fs, path::PathBuf, thread, time::Instant};

pub(super) struct Fixture {
    _directory: tempfile::TempDir,
    pub(super) root: PathBuf,
    layer: Vec<u8>,
}
impl Fixture {
    pub(super) fn new(readme: &str) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        let layer =
            format!("name: repo\nhydragen: '={}'\n", env!("CARGO_PKG_VERSION")).into_bytes();
        fs::write(root.join("layer.yaml"), &layer).unwrap();
        fs::write(root.join("README.md"), readme).unwrap();
        Self {
            _directory: directory,
            root,
            layer,
        }
    }
    pub(super) fn unchanged(&self, readme: &str) {
        assert_eq!(fs::read(self.root.join("layer.yaml")).unwrap(), self.layer);
        assert_eq!(
            fs::read_to_string(self.root.join("README.md")).unwrap(),
            readme
        );
        assert!(!self.root.join(workflow::CALLER_PATH).exists());
    }
}

pub(super) fn origin() -> GitHubOrigin {
    badge_repository::fixture_origin(b"https://github.com/team/repo.git\n").unwrap()
}
pub(super) fn outcome(public: bool, reference: bool) -> MetadataOutcome {
    let document = serde_json::json!({
        "data": { "repository": {
            "owner": {"login":"team"}, "name":"repo", "nameWithOwner":"team/repo",
            "visibility": if public {"PUBLIC"} else {"PRIVATE"},
            "isPrivate": !public, "isEmpty": false,
            "defaultBranchRef": if reference {Some(serde_json::json!({"name":"main"}))} else {None}
        }}
    });
    MetadataOutcome::Known(
        crate::badge_provider::fixture_metadata(
            &origin(),
            crate::badge_provider::Source::GitHubCli,
            &document.to_string(),
        )
        .unwrap(),
    )
}
pub(super) fn release() -> workflow::ReleaseParameters {
    // Lexical test parameters, not evidence of a published package/tag.
    workflow::ReleaseParameters::new(
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_VERSION"),
        "1234567890abcdef1234567890abcdef12345678",
    )
    .unwrap()
}
pub(super) fn presentation() -> Presentation {
    Presentation {
        decorated: false,
        basic: false,
    }
}
fn ready(preparation: &Preparation) {
    let until = Instant::now() + Duration::from_secs(2);
    while !preparation.ready() {
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(1));
    }
}

struct Reset;
impl Drop for Reset {
    fn drop(&mut self) {
        TEST_OBSERVE.with(|slot| *slot.borrow_mut() = None);
        TEST_POLL.with(|slot| *slot.borrow_mut() = None);
        TEST_OUTPUT.with(|slot| *slot.borrow_mut() = None);
    }
}
fn no_input() -> Reset {
    TEST_POLL
        .with(|slot| *slot.borrow_mut() = Some(Box::new(|_| panic!("unexpected terminal poll"))));
    Reset
}

#[test]
fn shared_policy_preserves_ci_redirect_and_noninteractive_gates() {
    use std::ffi::OsStr;
    for stream in 0..3 {
        let mut terminals = [true; 3];
        terminals[stream] = false;
        assert_eq!(
            ExplicitInteractionPolicy::from_mode(Mode::select(false, false, terminals, None)),
            ExplicitInteractionPolicy::Disabled
        );
    }
    for ci in ["1", "true"] {
        assert_eq!(
            ExplicitInteractionPolicy::from_mode(Mode::select(
                false,
                false,
                [true; 3],
                Some(OsStr::new(ci))
            )),
            ExplicitInteractionPolicy::Disabled
        );
    }
    assert_eq!(
        ExplicitInteractionPolicy::from_mode(Mode::select(false, true, [true; 3], None)),
        ExplicitInteractionPolicy::Disabled
    );
    assert_eq!(
        ExplicitInteractionPolicy::from_mode(Mode::select(false, false, [true; 3], None)),
        ExplicitInteractionPolicy::Native
    );
}

#[test]
fn ready_shared_wait_needs_no_raw_mode_input_session_or_theme() {
    let _reset = no_input();
    let owner = InvocationInterruptOwner::fixture();
    let phase = owner.begin_read_only_helpers().unwrap();
    let expected = outcome(true, true);
    let result = expected.clone();
    let preparation = Preparation::start_fixture_in_phase(&phase, move |_| result).unwrap();
    ready(&preparation);
    let completed = wait_for_metadata(
        &preparation,
        &owner,
        ExplicitInteractionPolicy::Native,
        presentation(),
        &InvocationOutput::new(false),
    )
    .unwrap();
    assert_eq!(completed.outcome, expected);
    assert_eq!(completed.stop.state(), LookupStopState::Acknowledged);
    phase.retain_lookup_stop(&completed.stop).unwrap();
    let evidence = phase.stop_observation();
    assert_eq!(
        phase.finish_after_stop(evidence),
        InterruptDisposition::Ready
    );
}

#[test]
fn silent_pending_wait_observes_os_latch_without_input() {
    let _reset = no_input();
    let owner = InvocationInterruptOwner::fixture();
    let phase = owner.begin_read_only_helpers().unwrap();
    let preparation = Preparation::start_fixture_in_phase(&phase, |control| {
        let until = Instant::now() + Duration::from_secs(2);
        while control.terminal().is_none() && Instant::now() < until {
            thread::sleep(Duration::from_millis(1));
        }
        control.terminal().unwrap_or(MetadataOutcome::Unknown(
            crate::badge_provider::Unknown::Timeout,
        ))
    })
    .unwrap();
    let failure = thread::scope(|scope| {
        scope.spawn(|| {
            thread::sleep(Duration::from_millis(10));
            owner.fixture_request_signal();
        });
        wait_for_metadata(
            &preparation,
            &owner,
            ExplicitInteractionPolicy::Disabled,
            presentation(),
            &InvocationOutput::new(false),
        )
        .unwrap_err()
    });
    assert!(matches!(
        failure.cause(),
        InputCause::Cancelled(CancelSource::OsSignal)
    ));
    assert!(owner.signal_requested());
    phase.retain_lookup_stop(failure.stop()).unwrap();
    let evidence = phase.stop_observation();
    assert_eq!(
        phase.finish_after_stop(evidence),
        InterruptDisposition::Cancelled
    );
}

#[test]
fn expired_metadata_is_not_deliberate_cancellation() {
    let _reset = no_input();
    let owner = InvocationInterruptOwner::fixture();
    let phase = owner.begin_read_only_helpers().unwrap();
    let preparation =
        Preparation::start_fixture_in_phase(&phase, |_| MetadataOutcome::Expired).unwrap();
    let completed = wait_for_metadata(
        &preparation,
        &owner,
        ExplicitInteractionPolicy::Disabled,
        presentation(),
        &InvocationOutput::new(false),
    )
    .unwrap();
    assert_eq!(completed.outcome, MetadataOutcome::Expired);
    assert!(!owner.signal_requested());
    phase.retain_lookup_stop(&completed.stop).unwrap();
    let evidence = phase.stop_observation();
    assert_eq!(
        phase.finish_after_stop(evidence),
        InterruptDisposition::Ready
    );
}

#[test]
fn typed_decisions_do_not_transfer_grants_or_allow_retry_loops() {
    let mut decisions = UsedExplicitDecisions::automatic();
    decisions.choose_readme(Readme::TryAddingAnyway).unwrap();
    assert_eq!(decisions.public_fallback, Fallback::NotGranted);
    assert!(decisions.choose_readme(Readme::TryAddingAnyway).is_err());
    decisions.choose_readme(Readme::ManualHandoff).unwrap();
    assert!(decisions.tried_then_manual);
    assert!(decisions.choose_readme(Readme::ManualHandoff).is_err());
    assert!(decisions.choose_readme(Readme::TryAddingAnyway).is_err());
    decisions.grant_fallback().unwrap();
    assert!(decisions.grant_fallback().is_err());
}

#[test]
fn fallback_grant_does_not_grant_manual_or_try() {
    let mut decisions = UsedExplicitDecisions::automatic();
    decisions.grant_fallback().unwrap();
    assert_eq!(decisions.readme, Readme::AutomaticOnly);
    assert!(!decisions.tried_then_manual);
}

fn run_disabled<'a>(
    fixture: &Fixture,
    owner: &'a InvocationInterruptOwner,
    outcome: MetadataOutcome,
    require: install::RequireCheck,
    inspections: &Cell<usize>,
    starts: &Cell<usize>,
) -> Result<PreparedExplicitInput<'a>, ExplicitInputFailure<'a>> {
    prepare_using(
        &fixture.root,
        badge_install::ExplicitRequest {
            release: &release(),
            require_check: require,
        },
        owner,
        ExplicitInteractionPolicy::Disabled,
        presentation(),
        &InvocationOutput::new(false),
        |_, _| {
            inspections.set(inspections.get() + 1);
            Ok(origin())
        },
        |_, phase| {
            starts.set(starts.get() + 1);
            Preparation::start_fixture_in_phase(phase, move |_| outcome)
        },
    )
}

#[test]
fn automatic_ready_is_consumable_and_retains_original_identity_owner_without_session() {
    let _reset = no_input();
    let fixture = Fixture::new("# Repo\n\nOverview.\n");
    let owner = InvocationInterruptOwner::fixture();
    let inspections = Cell::new(0);
    let starts = Cell::new(0);
    let prepared = match run_disabled(
        &fixture,
        &owner,
        outcome(true, true),
        install::RequireCheck::Omitted,
        &inspections,
        &starts,
    ) {
        Ok(prepared) => prepared,
        Err(failure) => panic!("unexpected {:?}", failure.cause()),
    };
    let identity = prepared.original_repository().clone();
    assert_eq!(
        prepared.used_decisions(),
        &UsedExplicitDecisions::automatic()
    );
    let parts = prepared.into_parts();
    assert_eq!(*parts.original_repository(), identity);
    assert_eq!(parts.intent, install::RequireCheck::Omitted);
    assert_eq!(parts.interaction, ExplicitInteractionPolicy::Disabled);
    assert!(std::ptr::eq(parts.owner, &owner));
    assert!(parts.session.is_none());
    assert!(!parts.discoveries.is_empty());
    assert_eq!(inspections.get(), 1);
    assert_eq!(starts.get(), 1);
    fixture.unchanged("# Repo\n\nOverview.\n");
}

#[test]
fn require_check_preserves_requested_intent_through_read_only_stored_preparation() {
    let _reset = no_input();
    let fixture = Fixture::new("# Repo\n");
    let owner = InvocationInterruptOwner::fixture();
    let inspections = Cell::new(0);
    let starts = Cell::new(0);
    let prepared = match run_disabled(
        &fixture,
        &owner,
        outcome(false, false),
        install::RequireCheck::Requested,
        &inspections,
        &starts,
    ) {
        Err(failure) => panic!("stored requested preparation failed: {:?}", failure.cause()),
        Ok(prepared) => prepared,
    };
    let parts = prepared.into_parts();
    assert_eq!(parts.intent, install::RequireCheck::Requested);
    assert!(parts.session.is_none());
    assert_eq!(inspections.get(), 1);
    assert_eq!(starts.get(), 1);
    fixture.unchanged("# Repo\n");
}

#[test]
fn require_check_does_not_consent_to_public_missing_reference_fallback() {
    let _reset = no_input();
    let fixture = Fixture::new("# Repo\n");
    let owner = InvocationInterruptOwner::fixture();
    let inspections = Cell::new(0);
    let starts = Cell::new(0);
    let failure = match run_disabled(
        &fixture,
        &owner,
        outcome(true, false),
        install::RequireCheck::Requested,
        &inspections,
        &starts,
    ) {
        Err(failure) => failure,
        Ok(_) => panic!("flag must not grant public fallback"),
    };
    assert!(matches!(
        failure.cause(),
        InputCause::InteractionRequired(Consent::PublicFallback)
    ));
    fixture.unchanged("# Repo\n");
}

#[test]
fn owned_failure_detaches_borrow_without_discarding_cause_or_stop_evidence() {
    fn requires_owned<T: 'static>(_: &T) {}
    let _reset = no_input();
    let fixture = Fixture::new("# Repo\n");
    let owner = InvocationInterruptOwner::fixture();
    let failure = match run_disabled(
        &fixture,
        &owner,
        outcome(true, false),
        install::RequireCheck::Requested,
        &Cell::new(0),
        &Cell::new(0),
    ) {
        Err(failure) => failure,
        Ok(_) => panic!("fallback consent is required"),
    };
    let disposition = failure.helper_disposition();
    let count = failure.discoveries().len();
    let owned = failure.into_owned();
    requires_owned(&owned);
    assert!(matches!(
        owned.cause,
        InputCause::InteractionRequired(Consent::PublicFallback)
    ));
    assert_eq!(owned.helper, disposition);
    assert_eq!(owned.discoveries.len(), count);
    assert!(!owned.is_reported_cancellation());
    assert!(owned.session.is_none());
    // The caller still owns the invocation throughout diagnostic delivery.
    assert!(!owner.signal_requested());
}

#[test]
fn disabled_fallback_never_infers_consent() {
    let _reset = no_input();
    let fixture = Fixture::new("# Repo\n");
    let owner = InvocationInterruptOwner::fixture();
    let failure = match run_disabled(
        &fixture,
        &owner,
        outcome(true, false),
        install::RequireCheck::Omitted,
        &Cell::new(0),
        &Cell::new(0),
    ) {
        Err(f) => f,
        Ok(_) => panic!("missing consent"),
    };
    assert!(matches!(
        failure.cause(),
        InputCause::InteractionRequired(Consent::PublicFallback)
    ));
    assert!(failure.session.is_none());
    assert_eq!(
        failure.cancellation_delivery(),
        CancelDelivery::NotAttempted
    );
    fixture.unchanged("# Repo\n");
}

#[test]
fn disabled_placement_never_infers_manual_or_try() {
    let _reset = no_input();
    let fixture = Fixture::new("> Opening quotation.\n");
    let owner = InvocationInterruptOwner::fixture();
    let failure = match run_disabled(
        &fixture,
        &owner,
        outcome(true, true),
        install::RequireCheck::Omitted,
        &Cell::new(0),
        &Cell::new(0),
    ) {
        Err(f) => f,
        Ok(_) => panic!("missing placement choice"),
    };
    assert!(matches!(
        failure.cause(),
        InputCause::InteractionRequired(Consent::Placement)
    ));
    fixture.unchanged("> Opening quotation.\n");
}

#[test]
fn unknown_visibility_is_not_a_stored_text_offer() {
    let _reset = no_input();
    let fixture = Fixture::new("# Repo\n");
    let owner = InvocationInterruptOwner::fixture();
    let failure = match run_disabled(
        &fixture,
        &owner,
        MetadataOutcome::Unknown(crate::badge_provider::Unknown::HttpStatus(404)),
        install::RequireCheck::Omitted,
        &Cell::new(0),
        &Cell::new(0),
    ) {
        Err(f) => f,
        Ok(_) => panic!("unknown visibility"),
    };
    assert!(matches!(
        failure.cause(),
        InputCause::Preflight(PreflightError::Refused(PreflightRefusal::MetadataUnknown(
            _
        )))
    ));
    assert!(failure.session.is_none());
    fixture.unchanged("# Repo\n");
}

#[test]
fn changed_layer_after_preview_refuses_without_retarget_or_provider_restart() {
    let _reset = no_input();
    let fixture = Fixture::new("# Repo\n");
    let owner = InvocationInterruptOwner::fixture();
    let starts = Cell::new(0);
    let changed = fixture.root.join("layer.yaml");
    let result = prepare_using(
        &fixture.root,
        badge_install::ExplicitRequest {
            release: &release(),
            require_check: install::RequireCheck::Omitted,
        },
        &owner,
        ExplicitInteractionPolicy::Disabled,
        presentation(),
        &InvocationOutput::new(false),
        |_, _| Ok(origin()),
        |_, phase| {
            starts.set(starts.get() + 1);
            fs::write(
                &changed,
                format!(
                    "name: changed\nhydragen: '={}'\n",
                    env!("CARGO_PKG_VERSION")
                ),
            )
            .unwrap();
            Preparation::start_fixture_in_phase(phase, move |_| outcome(true, true))
        },
    );
    let failure = match result {
        Err(f) => f,
        Ok(_) => panic!("changed snapshot accepted"),
    };
    assert!(matches!(
        failure.cause(),
        InputCause::Preflight(PreflightError::Refused(
            PreflightRefusal::ChangedObservation { .. }
                | PreflightRefusal::LocalWithObservation { .. }
        ))
    ));
    assert_eq!(starts.get(), 1);
    assert!(fs::read_to_string(changed).unwrap().contains("changed"));
    assert!(!fixture.root.join(workflow::CALLER_PATH).exists());
}

#[test]
fn actual_unacknowledged_lookup_is_a_hard_poisoned_failure() {
    let _reset = no_input();
    let fixture = Fixture::new("# Repo\n");
    let owner = InvocationInterruptOwner::fixture();
    let result = prepare_using(
        &fixture.root,
        badge_install::ExplicitRequest {
            release: &release(),
            require_check: install::RequireCheck::Omitted,
        },
        &owner,
        ExplicitInteractionPolicy::Disabled,
        presentation(),
        &InvocationOutput::new(false),
        |_, _| Ok(origin()),
        |_, phase| {
            Preparation::start_fixture_in_phase(phase, |control| {
                crate::badge_provider::fixture_outcome_without_ack(&control)
            })
        },
    );
    let failure = match result {
        Err(f) => f,
        Ok(_) => panic!("uncertain cleanup accepted"),
    };
    assert_eq!(
        failure.helper_disposition(),
        Some(InterruptDisposition::Uncertain)
    );
    assert!(!failure.is_reported_cancellation());
    assert!(matches!(
        owner.begin_read_only_helpers(),
        Err(InterruptSetupFailure::Poisoned)
    ));
    fixture.unchanged("# Repo\n");
}
