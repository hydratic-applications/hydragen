//! Narrow local-install facade over the existing post-write manual interaction.
//! The parent declares this module; no command or production gate is enabled here.
use hydragen::badges::install::{self, ReadmeVerification};
use std::{fmt, io};

use super::{GuidedSession, badge_handoff};
use crate::{
    badge_clipboard::{ClipboardContext, ClipboardSession, CopyObservation},
    diagnostic_body::Diagnostic,
};

pub(crate) struct Completion(badge_handoff::HandoffCompletion);

impl Completion {
    pub(crate) fn into_parts(
        self,
    ) -> (
        install::Installed,
        Option<ReadmeVerification>,
        Option<CopyObservation>,
    ) {
        self.0.into_state().into_parts()
    }
}

/// Retains the original cause, terminal cleanup, copy state and cancellation
/// delivery together. Do not turn a reported cancellation into a second error.
#[derive(Debug)]
pub(crate) struct Failure(badge_handoff::HandoffFailure);

impl Failure {
    pub(crate) fn installed(&self) -> &install::Installed {
        self.0.state().installed()
    }
    pub(crate) fn latest_verification(&self) -> Option<&ReadmeVerification> {
        self.0.state().latest_verification()
    }
    pub(crate) fn final_copy(&self) -> Option<CopyObservation> {
        self.0.state().final_copy()
    }
    pub(crate) fn is_reported_cancellation(&self) -> bool {
        self.0.is_reported_cancellation()
    }
    pub(crate) fn diagnostic(&self) -> Diagnostic {
        self.0.diagnostic()
    }
    pub(crate) fn diagnostic_in(&self, paths: &crate::diagnostic_paths::PathContext) -> Diagnostic {
        self.0.diagnostic_in(paths)
    }
    pub(crate) fn cancellation_feedback_delivered(&self) -> bool {
        self.0.cancellation_delivery() == badge_handoff::CancelDelivery::Delivered
    }
    pub(crate) fn cancellation_feedback_failed(&self) -> bool {
        self.0.cancellation_delivery() == badge_handoff::CancelDelivery::Failed
    }
    pub(crate) fn indicator_cleanup_failure(&self) -> Option<&io::Error> {
        self.0.cleanup().indicator_clear.as_ref()
    }
    pub(crate) fn terminal_restore_failure(&self) -> Option<&io::Error> {
        self.0.cleanup().terminal_restore.as_ref()
    }
    pub(crate) fn cancellation_feedback_failure(&self) -> Option<&io::Error> {
        self.0.cleanup().cancellation_feedback.as_ref()
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl std::error::Error for Failure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// Borrow exactly the caller's session. Clipboard construction is inert and the
/// phase-13 controls alone can authorise an actual copy attempt.
pub(crate) fn run(
    installed: install::Installed,
    session: &mut GuidedSession,
) -> Result<Completion, Failure> {
    badge_handoff::run(
        installed,
        session,
        ClipboardSession::new(ClipboardContext::current()),
    )
    .map(Completion)
    .map_err(Failure)
}

#[cfg(test)]
pub(crate) fn run_inert_fixture(
    installed: install::Installed,
    session: &mut GuidedSession,
) -> Result<Completion, Failure> {
    badge_handoff::run_inert_fixture(installed, session)
        .map(Completion)
        .map_err(Failure)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presentation::{InvocationOutput, Presentation};
    use hydragen::{
        LayerManifestFormat,
        badges::{placement, workflow},
    };
    use std::fs;

    #[test]
    fn mutable_manual_outcomes_cannot_manufacture_a_handoff_or_copy_attempt() {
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
        fs::write(root.path().join("README.md"), "# Example\n").unwrap();
        let release = workflow::ReleaseParameters::new("0.1.0", "0.1.0", &"1".repeat(40)).unwrap();
        let plan = install::prepare_existing(
            root.path(),
            install::Request {
                delivery: install::Delivery::StoredText {
                    reason: install::StoredTextReason::NonPublic,
                    release: &release,
                },
                require_check: install::RequireCheck::Omitted,
                manual: install::ManualAuthority::ExplicitManualHandoff,
                placement_authority: placement::PlacementAuthority::AutomaticOnly,
                corroborated_repository_name: None,
            },
        )
        .result
        .unwrap();
        let mut installed = install::execute_existing(plan).unwrap();
        assert!(installed.manual_handoff_view().is_err());
        installed.local_state = install::LocalState::Partial;
        installed.ledger.readme[0].state = install::FileState::Manual;
        let ledger = installed.ledger.clone();
        let readme = fs::read(root.path().join("README.md")).unwrap();
        let invocation = InvocationOutput::new(false);
        let mut session = GuidedSession::install_with(
            Presentation {
                decorated: false,
                basic: false,
            },
            &invocation,
        );
        // Invalid actual-manual provenance refuses before all native output,
        // input and copy actions. ClipboardSession construction/closure is inert.
        let error = match run(installed, &mut session) {
            Err(error) => error,
            Ok(_) => panic!("public fields must not manufacture handoff authority"),
        };
        assert_eq!(error.installed().ledger, ledger);
        assert!(error.final_copy().is_none());
        assert!(error.latest_verification().is_none());
        assert!(!error.is_reported_cancellation());
        assert_eq!(fs::read(root.path().join("README.md")).unwrap(), readme);
    }
}
