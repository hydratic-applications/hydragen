//! Private scripted clipboard seam. No desktop helper is constructed or invoked.
use super::*;
use std::{
    cell::RefCell,
    collections::VecDeque,
    path::{Path, PathBuf},
    rc::Rc,
};

#[derive(Default)]
pub(super) struct CopyScript {
    pub(super) polls: VecDeque<CopyObservation>,
    pub(super) current: Option<CopyObservation>,
    pub(super) begin_error: Option<CopyFailure>,
    pub(super) hold_until: Option<PathBuf>,
    pub(super) uncertain_stop: bool,
    pub(super) begins: usize,
    pub(super) stops: Vec<StopReason>,
    pub(super) closed: bool,
    pub(super) payloads: Vec<String>,
    pub(super) began: Option<std::time::Instant>,
}

pub(super) struct ScriptedCopyBackend(pub(super) Rc<RefCell<CopyScript>>);

impl CopyBackend for ScriptedCopyBackend {
    fn begin(&mut self, snippet: &str) -> Result<(), CopyFailure> {
        let mut script = self.0.borrow_mut();
        script.begins += 1;
        if let Some(error) = script.begin_error {
            return Err(error);
        }
        script.payloads.push(snippet.to_owned());
        script.began = Some(std::time::Instant::now());
        script.current = Some(observation(CopyState::Starting, CleanupState::NotRequested));
        Ok(())
    }
    fn poll(&mut self) -> Option<CopyObservation> {
        let mut script = self.0.borrow_mut();
        if script.begins == 0 {
            return None;
        }
        if script
            .hold_until
            .as_ref()
            .is_some_and(|path| !path.exists())
        {
            if script
                .began
                .is_some_and(|at| at.elapsed() >= Duration::from_secs(2))
            {
                script.current = Some(observation(
                    CopyState::Failed(CopyFailure::InitialTimeout),
                    CleanupState::Acknowledged,
                ));
            }
            return script.current;
        }
        if let Some(next) = script.polls.pop_front() {
            script.current = Some(next);
        } else if script
            .current
            .is_some_and(|value| value.state == CopyState::Starting)
        {
            script.current = Some(observation(
                CopyState::AttemptedUnverified,
                CleanupState::NotRequested,
            ));
        }
        script.current
    }
    fn stop(&mut self, reason: StopReason) -> Option<CopyObservation> {
        let mut script = self.0.borrow_mut();
        script.stops.push(reason);
        if script.current.is_some() {
            script.current = Some(observation(
                CopyState::Stopped(reason),
                if script.uncertain_stop
                    || script
                        .current
                        .is_some_and(|value| value.cleanup == CleanupState::Uncertain)
                {
                    CleanupState::Uncertain
                } else {
                    CleanupState::Acknowledged
                },
            ));
        }
        script.current
    }
    fn close(&mut self) -> Option<CopyObservation> {
        self.0.borrow_mut().closed = true;
        // Deliberately return None: finalisation must retain the stop observation.
        None
    }
}

pub(super) fn observation(state: CopyState, cleanup: CleanupState) -> CopyObservation {
    CopyObservation { state, cleanup }
}

pub(super) fn fixture(root: &Path, dynamic: bool) -> install::Installed {
    use hydragen::{
        LayerManifestFormat, Metadata,
        badges::{PublicSourceUrl, placement, workflow},
    };
    let metadata = Metadata {
        name: "handoff-layer".into(),
        author: None,
        description: None,
    };
    std::fs::write(
        root.join("layer.yaml"),
        hydragen::encode_metadata(&metadata, LayerManifestFormat::Yaml).unwrap(),
    )
    .unwrap();
    std::fs::write(root.join("README.md"), "> Manual introduction.\n").unwrap();
    let release = workflow::ReleaseParameters::new("0.1.0", "0.1.0", &"1".repeat(40)).unwrap();
    let source = PublicSourceUrl::parse_shape(
        "https://raw.githubusercontent.com/example/project/main/layer.yaml",
    )
    .unwrap();
    install::execute_existing(
        install::prepare_existing(
            root,
            install::Request {
                delivery: if dynamic {
                    install::Delivery::Dynamic {
                        format: LayerManifestFormat::Yaml,
                        source: &source,
                    }
                } else {
                    install::Delivery::StoredText {
                        reason: install::StoredTextReason::NonPublic,
                        release: &release,
                    }
                },
                require_check: install::RequireCheck::Omitted,
                manual: install::ManualAuthority::ExplicitManualHandoff,
                placement_authority: placement::PlacementAuthority::AutomaticOnly,
                corroborated_repository_name: None,
            },
        )
        .result
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn snippet_accepts_exact_lf_and_crlf_without_normalisation() {
    for text in ["snippet\nnext\n", "snippet\r\nnext\r\n", "plain", "λ badge"] {
        assert!(safe_snippet(text));
    }
}
#[test]
fn snippet_refuses_bare_carriage_return() {
    for text in ["\r", "x\ry", "\r\r\n"] {
        assert!(!safe_snippet(text));
    }
}
#[test]
fn snippet_refuses_controls_del_and_c1() {
    for ch in ['\0', '\t', '\x1b', '\x7f', '\u{80}', '\u{9f}'] {
        assert!(!safe_snippet(&format!("before{ch}after")));
    }
}
#[test]
fn bare_interruption_is_the_only_native_cancel_error_shape() {
    assert!(bare_interrupted(&io::ErrorKind::Interrupted.into()));
    assert!(!bare_interrupted(&io::ErrorKind::BrokenPipe.into()));
}
#[test]
fn custom_interruption_retains_its_cause() {
    let error = io::Error::new(io::ErrorKind::Interrupted, "unexpected terminal failure");
    assert!(!bare_interrupted(&error));
    assert_eq!(
        error.get_ref().unwrap().to_string(),
        "unexpected terminal failure"
    );
}
#[cfg(unix)]
#[test]
fn os_interruption_is_not_bare_cancellation() {
    assert!(!bare_interrupted(&io::Error::from_raw_os_error(
        libc::EINTR
    )));
}
#[cfg(not(unix))]
#[test]
fn os_interruption_is_not_bare_cancellation() {
    assert!(!bare_interrupted(&io::Error::from_raw_os_error(4)));
}
#[test]
fn idle_and_acknowledged_copy_can_offer_explicit_retry() {
    assert!(retry_safe(None));
    assert!(retry_safe(Some(observation(
        CopyState::LeaseExpired,
        CleanupState::Acknowledged
    ))));
}
#[test]
fn pending_and_uncertain_copy_omit_retry() {
    for cleanup in [CleanupState::Pending, CleanupState::Uncertain] {
        assert!(!retry_safe(Some(observation(
            CopyState::Failed(CopyFailure::CleanupUncertain),
            cleanup
        ))));
    }
}
#[test]
fn active_copy_requires_stop_before_retry_not_an_automatic_begin() {
    let script = Rc::new(RefCell::new(CopyScript::default()));
    let mut backend = ScriptedCopyBackend(script.clone());
    backend.begin("exact\r\nsnippet").unwrap();
    let stopped = backend.stop(StopReason::Retry).unwrap();
    assert_eq!(stopped.cleanup, CleanupState::Acknowledged);
    assert_eq!(script.borrow().payloads, ["exact\r\nsnippet"]);
    assert_eq!(script.borrow().begins, 1);
}
#[test]
fn absent_close_observation_never_erases_last_evidence() {
    let value = observation(
        CopyState::Stopped(StopReason::Cancelled),
        CleanupState::Uncertain,
    );
    let mut last = Some(value);
    retain(&mut last, None);
    assert_eq!(last, Some(value));
    // Exercise the common finalizer for every exit family without replacing
    // native controls. Only cancellation reporting is a fallible output seam.
    for branch in 0..5 {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        let installed = fixture(&root, false);
        let ledger = installed.ledger.clone();
        let script = Rc::new(RefCell::new(CopyScript::default()));
        let mut backend = ScriptedCopyBackend(script.clone());
        backend.begin("exact").unwrap();
        let outcome = match branch {
            0 => Ok(Disposition::Verified),
            1 => Ok(Disposition::ContinuedUnverified),
            2 => Err(WorkFailure::cause(HandoffCause::Cancelled { input: None })),
            3 => Err(WorkFailure::cause(HandoffCause::Verification(
                install::VerificationError::LayerBytes,
            ))),
            _ => Err(WorkFailure::cause(HandoffCause::InvalidContext(
                install::ManualHandoffUnavailable::NotExecutedManual,
            ))),
        };
        let result = finalize(installed, &mut backend, None, None, outcome, |_| Ok(()));
        let state = match &result {
            Ok(value) => value.state(),
            Err(value) => value.state(),
        };
        assert_eq!(state.installed().ledger, ledger);
        assert!(state.final_copy().is_some());
        assert!(script.borrow().closed);
        assert_eq!(script.borrow().stops.len(), 1);
    }
}
#[test]
fn final_observation_replaces_earlier_nonfinal_evidence() {
    let value = observation(CopyState::LeaseExpired, CleanupState::Acknowledged);
    let mut last = Some(observation(CopyState::Starting, CleanupState::NotRequested));
    retain(&mut last, Some(value));
    assert_eq!(last, Some(value));
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    let installed = fixture(&root, false);
    let script = Rc::new(RefCell::new(CopyScript {
        uncertain_stop: true,
        ..Default::default()
    }));
    let mut backend = ScriptedCopyBackend(script);
    backend.begin("exact").unwrap();
    let observation = ReadmeVerification::Verified {
        path: root.join("README.md"),
    };
    let result = finalize(
        installed,
        &mut backend,
        Some(observation.clone()),
        last,
        Ok(Disposition::Verified),
        |_| panic!("not cancellation"),
    )
    .unwrap();
    assert_eq!(result.disposition(), Disposition::Verified);
    assert_eq!(result.state().latest_verification(), Some(&observation));
    assert_eq!(
        result.state().final_copy().unwrap().cleanup,
        CleanupState::Uncertain
    );
}
#[test]
fn stored_missing_and_stale_have_definite_checker_consequences() {
    for reason in [VerificationReason::Missing, VerificationReason::Stale] {
        assert!(
            continuation_message(&reason, HandoffChecker::StoredTextConsistency)
                .contains("will fail")
        );
    }
}
#[test]
fn uncertain_checker_consequence_is_qualified() {
    let reason = VerificationReason::Manual(vec![install::ManualReason::TitleConflict]);
    let text = continuation_message(&reason, HandoffChecker::StoredTextConsistency);
    assert!(text.contains("may fail"));
    assert!(!text.contains("will fail"));
}
#[test]
fn dynamic_handoff_makes_no_checker_claim() {
    assert_eq!(
        continuation_message(&VerificationReason::Missing, HandoffChecker::None),
        "README insertion remains unverified."
    );
}
#[test]
fn cleanup_keeps_primary_and_attempts_both_secondary_slots() {
    let mut result = Err(WorkFailure::terminal(
        TerminalAction::PollInput,
        io::Error::new(io::ErrorKind::Interrupted, "primary"),
    ));
    add_cleanup(
        &mut result,
        TerminalAction::ClearIndicator,
        io::Error::new(io::ErrorKind::BrokenPipe, "clear"),
    );
    add_cleanup(
        &mut result,
        TerminalAction::RestoreTerminal,
        io::Error::new(io::ErrorKind::Other, "restore"),
    );
    let failure = result.unwrap_err();
    assert!(matches!(
        failure.cause,
        HandoffCause::Terminal(TerminalIssue {
            action: TerminalAction::PollInput,
            ..
        })
    ));
    assert_eq!(
        failure.cleanup.indicator_clear.unwrap().to_string(),
        "clear"
    );
    assert_eq!(
        failure.cleanup.terminal_restore.unwrap().to_string(),
        "restore"
    );
    for fail_delivery in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        let installed = fixture(&root, false);
        let mut backend = ScriptedCopyBackend(Rc::new(RefCell::new(CopyScript::default())));
        let failure = finalize(
            installed,
            &mut backend,
            None,
            None,
            Err(WorkFailure {
                cause: HandoffCause::Cancelled {
                    input: Some(io::ErrorKind::Interrupted.into()),
                },
                cleanup: TerminalCleanupFailures {
                    terminal_restore: Some(io::Error::other("original restore")),
                    ..Default::default()
                },
            }),
            |text| {
                assert!(text.contains("Already created:"));
                assert!(!text.contains("No files were changed"));
                if fail_delivery {
                    Err(io::Error::new(
                        io::ErrorKind::BrokenPipe,
                        "feedback failure",
                    ))
                } else {
                    Ok(())
                }
            },
        )
        .unwrap_err();
        assert!(!failure.is_reported_cancellation());
        assert_eq!(
            failure.cancellation_delivery(),
            if fail_delivery {
                CancelDelivery::Failed
            } else {
                CancelDelivery::Delivered
            }
        );
        assert_eq!(
            failure
                .cleanup()
                .terminal_restore
                .as_ref()
                .unwrap()
                .to_string(),
            "original restore"
        );
        assert_eq!(
            failure.cleanup().cancellation_feedback.is_some(),
            fail_delivery
        );
    }
}
#[test]
fn successful_operation_with_cleanup_failure_is_not_clean_success() {
    let mut result = Ok(());
    add_cleanup(
        &mut result,
        TerminalAction::RestoreTerminal,
        io::ErrorKind::BrokenPipe.into(),
    );
    assert!(matches!(
        result.unwrap_err().cause,
        HandoffCause::Terminal(TerminalIssue {
            action: TerminalAction::RestoreTerminal,
            ..
        })
    ));
}
#[test]
fn rich_constructor_failure_legacy_adapter_keeps_old_precedence() {
    let failure = TerminalFailure {
        primary: TerminalIssue {
            action: TerminalAction::EnterRawMode,
            source: io::Error::other("primary"),
        },
        cleanup: TerminalCleanupFailures {
            terminal_restore: Some(io::Error::other("restore")),
            ..Default::default()
        },
    };
    assert_eq!(failure.primary.source.to_string(), "primary");
    assert_eq!(failure.into_legacy().to_string(), "restore");
}
#[test]
fn actual_manual_verification_is_read_only_and_keeps_original_history() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    let installed = fixture(&root, false);
    let layer = std::fs::read(root.join("layer.yaml")).unwrap();
    let caller_path = root.join(hydragen::badges::workflow::CALLER_PATH);
    let caller = std::fs::read(&caller_path).unwrap();
    let view = installed.manual_handoff_view().unwrap();
    let readme = format!("# Human edit\n\n## Later\n\n{}\n", view.snippet());
    std::fs::write(root.join("README.md"), &readme).unwrap();
    assert!(matches!(
        install::verify_manual(view.verification_request()),
        Ok(ReadmeVerification::Verified { .. })
    ));
    assert_eq!(std::fs::read(root.join("layer.yaml")).unwrap(), layer);
    assert_eq!(std::fs::read(caller_path).unwrap(), caller);
    assert_eq!(
        std::fs::read_to_string(root.join("README.md")).unwrap(),
        readme
    );
    assert!(matches!(
        installed.readme_verification,
        ReadmeVerification::Unverified { .. }
    ));
}
#[test]
fn executed_view_is_history_not_live_readme_proof() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    let installed = fixture(&root, true);
    std::fs::remove_file(root.join("README.md")).unwrap();
    let view = installed.manual_handoff_view().unwrap();
    assert!(!view.snippet().is_empty());
    assert!(matches!(
        install::verify_manual(view.verification_request()),
        Ok(ReadmeVerification::Unverified {
            reason: VerificationReason::Missing
        })
    ));
}
#[test]
fn ledger_display_escapes_paths_and_never_claims_no_changes() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    let mut installed = fixture(&root, false);
    installed.ledger.readme[0].path = root.join("README\x1b[2J.md");
    let text = ledger_text(&installed);
    assert!(!text.contains('\x1b'));
    assert!(text.contains("Already created:"));
    assert!(!text.contains("No files"));
}
