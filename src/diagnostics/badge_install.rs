//! Typed explicit-install adaptation into the shared compact diagnostic body.
use crate::{
    badge_install::{
        DeliveryError, PreflightError, PreflightFatal, PreflightRefusal, PreviewError,
    },
    badge_install_command::{self, InvocationCause, InvocationError},
    diagnostic_body::{Diagnostic, DiagnosticText as Text},
    diagnostic_paths::{PathContext, PathRole},
    interaction::badge_install_flow::{Consent, InputCause, OwnedExplicitInputFailure, Stage},
};
use hydragen::diagnostic_text::display;

pub(crate) fn diagnostic(error: &InvocationError) -> Diagnostic {
    diagnostic_in(error, &PathContext::default())
}

pub(crate) fn diagnostic_in(error: &InvocationError, paths: &PathContext) -> Diagnostic {
    match &error.cause {
        InvocationCause::CurrentDirectory(source) => super::operations::current_directory(source),
        InvocationCause::Interrupt(source) => {
            let mut model = Diagnostic::new(Text::prose(
                "Could not establish safe interrupt ownership for badge installation.",
            ));
            model
                .details
                .push(badge_install_command::interrupt_diagnostic_text(source));
            model.correction = Some(Text::prose(
                "Retry in a fresh supported CLI process; do not replace existing signal handlers or ignore incomplete cleanup.",
            ));
            model.state = Some(Text::prose(
                "No directory was resolved, no helper was started, and no files or remote settings were changed.",
            ));
            model
        }
        InvocationCause::Preparation(failure) => preparation(failure, paths),
        InvocationCause::Local(failure) => failure.diagnostic_in(paths),
        InvocationCause::AfterLocal(failure) => failure.diagnostic_in(paths),
    }
}

fn preparation(failure: &OwnedExplicitInputFailure, paths: &PathContext) -> Diagnostic {
    let mut model = match &failure.cause {
        InputCause::Cancelled(_) => Diagnostic::new(Text::prose(
            if failure.indicator_clear.is_some()
                || failure.terminal_restore.is_some()
                || failure.cancellation_feedback.is_some()
                || matches!(
                    failure.helper,
                    Some(
                        crate::badge_interrupt::InterruptDisposition::Uncertain
                            | crate::badge_interrupt::InterruptDisposition::ForeignEvidence
                    )
                )
            {
                "Support badge setup was cancelled, but cleanup or feedback could not be confirmed."
            } else {
                "Support badge setup cancelled."
            },
        )),
        InputCause::Declined(consent) => {
            let mut model = Diagnostic::new(
                Text::prose(consent_label(*consent)).then_prose(" was not authorised."),
            );
            model.correction = Some(Text::prose(
                "Retry explicit installation if you want to approve that setup; declining is not a successful installation.",
            ));
            model
        }
        InputCause::InteractionRequired(consent) => {
            let mut model = Diagnostic::new(
                Text::prose(consent_label(*consent))
                    .then_prose(" needs an explicit interactive choice."),
            );
            model.correction = Some(
                Text::prose("Retry in a terminal with CI disabled and without ")
                    .then_literal("--non-interactive")
                    .then_prose(". Piped input is not accepted as consent."),
            );
            model
        }
        InputCause::Interrupt(error) => {
            Diagnostic::new(badge_install_command::interrupt_diagnostic_text(error))
        }
        InputCause::Origin(error) => {
            Diagnostic::new(badge_install_command::origin_diagnostic_text(error))
        }
        InputCause::Start(crate::badge_preparation::StartFailure::Interrupt(error)) => {
            Diagnostic::new(badge_install_command::interrupt_diagnostic_text(error))
        }
        InputCause::Start(crate::badge_preparation::StartFailure::Worker(error)) => {
            let mut model = Diagnostic::new(Text::prose(
                "Could not start repository metadata preparation.",
            ));
            model.details.field("Cause:", display(error).to_string());
            model
        }
        InputCause::Preflight(error) => preflight_in(error, paths),
        InputCause::Terminal { stage, source } => {
            let mut model = Diagnostic::new(
                Text::prose("Could not ")
                    .then_prose(stage_label(*stage))
                    .then_prose("."),
            );
            model.details.field("Cause:", display(source).to_string());
            model.correction = Some(Text::prose(
                "Check the terminal and output destination before retrying.",
            ));
            model
        }
        InputCause::CleanupUncertain => Diagnostic::new(Text::prose(
            "Repository preparation stopped without confirmed helper cleanup.",
        )),
        InputCause::UnexpectedPreparationStop => Diagnostic::new(Text::prose(
            "Repository preparation stopped without a usable owned result.",
        )),
        InputCause::InvalidTransition => Diagnostic::new(Text::prose(
            "Badge installation reached an invalid consent transition.",
        )),
    };
    for (label, source) in [
        ("Indicator cleanup:", failure.indicator_clear.as_ref()),
        ("Terminal restoration:", failure.terminal_restore.as_ref()),
        (
            "Cancellation feedback:",
            failure.cancellation_feedback.as_ref(),
        ),
    ] {
        if let Some(source) = source {
            model.details.field(label, display(source).to_string());
        }
    }
    if matches!(
        failure.helper,
        Some(
            crate::badge_interrupt::InterruptDisposition::Uncertain
                | crate::badge_interrupt::InterruptDisposition::ForeignEvidence
        )
    ) {
        model.details.push(Text::prose(
            "The invocation's helper-stop evidence did not confirm clean owned shutdown.",
        ));
    }
    if let Some(source) = &failure.cancel_input {
        model
            .details
            .field("Cancellation input:", display(source).to_string());
    }
    // The invocation renderer delivers retained duplicate observations through
    // the shared warning path before this dependent error, once per directory.
    model.state = Some(Text::prose(
        "No installation files or remote settings were changed.",
    ));
    model
}

fn consent_label(consent: Consent) -> &'static str {
    match consent {
        Consent::PublicFallback => "Stored-text public fallback",
        Consent::ManualInsertion => "Manual README insertion",
        Consent::Placement => "README placement",
    }
}
fn stage_label(stage: Stage) -> &'static str {
    match stage {
        Stage::Opening => "start installation output",
        Stage::Disclosure => "deliver the installation disclosure",
        Stage::Choice => "read the installation choice",
        Stage::EnterRawMode => "prepare terminal input",
        Stage::Indicator => "display repository preparation progress",
        Stage::Poll | Stage::Read => "read foreground terminal input",
        Stage::Clear => "clear the progress indicator",
        Stage::Restore => "restore the terminal",
        Stage::Feedback => "deliver cancellation feedback",
    }
}

pub(crate) fn preflight(error: &PreflightError) -> Diagnostic {
    preflight_in(error, &PathContext::default())
}

pub(crate) fn preflight_in(error: &PreflightError, paths: &PathContext) -> Diagnostic {
    match error {
        PreflightError::Cancelled => {
            Diagnostic::new(Text::prose("Repository preparation was cancelled."))
        }
        PreflightError::Fatal(PreflightFatal::Schema(source)) => {
            let mut model = Diagnostic::new(Text::prose(
                "Could not prepare Hydragen's bundled validation machinery.",
            ));
            super::content::schema_details(source, &mut model);
            model
        }
        PreflightError::Fatal(PreflightFatal::Invariant(message)) => {
            Diagnostic::new(Text::prose(*message))
        }
        PreflightError::Refused(reason) => match reason {
            PreflightRefusal::Origin(source) => Diagnostic::new(Text::prose(source.to_string())),
            PreflightRefusal::Layer(
                PreviewError::Discovery(source) | PreviewError::Load(source),
            ) => super::operations::load_in(source, paths),
            PreflightRefusal::Layer(PreviewError::Schema(source)) => {
                let mut model = Diagnostic::new(Text::prose(
                    "Could not validate the existing layer manifest.",
                ));
                super::content::schema_details(source, &mut model);
                model
            }
            PreflightRefusal::Layer(PreviewError::File(source)) => {
                super::badges::file_diagnostic(source, paths)
            }
            PreflightRefusal::Layer(PreviewError::Utf8 { path }) => {
                let mut model = Diagnostic::new(Text::prose(
                    "The existing layer manifest is not valid UTF-8.",
                ));
                model
                    .details
                    .field("Layer manifest:", paths.path(path, PathRole::FileSystem));
                model
            }
            PreflightRefusal::MetadataUnknown(reason) => {
                let mut model = Diagnostic::new(Text::prose(
                    "Repository metadata could not establish badge delivery.",
                ));
                model.details.push(Text::prose(metadata_reason(*reason)));
                model.correction = Some(Text::prose(
                    "Check repository identity, visibility, and existing access before retrying. No login or permission expansion was attempted.",
                ));
                model
            }
            PreflightRefusal::MetadataExpired => Diagnostic::new(Text::prose(
                "Repository metadata preparation exceeded its deadline.",
            )),
            PreflightRefusal::Delivery(source) => delivery(source),
            PreflightRefusal::Local(source) => prepare_diagnostic(source, paths),
            PreflightRefusal::LocalWithObservation {
                source,
                observation,
            } => {
                let mut model = prepare_diagnostic(source, paths);
                let observation = preflight_in(observation, paths);
                model.details.push(observation.summary);
                model.details.extend(observation.details);
                model
            }
            PreflightRefusal::ChangedObservation { component } => {
                let component = match component {
                    crate::badge_install::ChangedComponent::Root => "repository root",
                    crate::badge_install::ChangedComponent::SelectedPath => "selected path",
                    crate::badge_install::ChangedComponent::Format => "format",
                    crate::badge_install::ChangedComponent::Bytes => "file bytes",
                    crate::badge_install::ChangedComponent::Declaration => {
                        "Hydragen support declaration"
                    }
                };
                let mut model = Diagnostic::new(
                    Text::prose("The prepared layer manifest's ")
                        .then_prose(component)
                        .then_prose(" changed during installation preparation."),
                );
                model.correction = Some(Text::prose(
                    "Review the layer manifest and retry from a fresh preparation; no replacement or fallback was attempted.",
                ));
                model
            }
            PreflightRefusal::MissingObservation { .. } => Diagnostic::new(Text::prose(
                "The prepared installation lacks a required bound layer-manifest observation.",
            )),
        },
    }
}

fn delivery(source: &DeliveryError) -> Diagnostic {
    match source {
        DeliveryError::DynamicRequireCheck => {
            let mut model = Diagnostic::new(Text::prose(
                "A public dynamic badge has no managed consistency check to require.",
            ));
            model.correction = Some(Text::prose("Omit ").then_literal("--require-check").then_prose(" for this dynamic badge. The flag does not authorise a switch to stored-text delivery."));
            model
        }
        DeliveryError::PublicFallbackConsentRequired { reason } => {
            let mut model = Diagnostic::new(Text::prose(
                "Stored-text fallback needs explicit consent because a usable public default-branch reference is unavailable.",
            ));
            model.details.push(Text::prose(metadata_reason(*reason)));
            model.correction = Some(
                Text::prose(
                    "Retry with interactive consent, or correct the default-branch evidence. ",
                )
                .then_literal("--require-check")
                .then_prose(" does not authorise fallback."),
            );
            model
        }
        DeliveryError::IdentityMismatch => Diagnostic::new(Text::prose(
            "Repository metadata does not match the originally observed origin.",
        )),
        DeliveryError::SourceSafety(reason) => {
            use crate::badge_install::SourceSafety;
            Diagnostic::new(Text::prose(match reason {
                SourceSafety::EmptySegment => {
                    "The public source reference contains an empty path segment."
                }
                SourceSafety::Traversal => {
                    "The public source reference contains a path-traversal segment."
                }
                SourceSafety::ConcealedSeparator => {
                    "The public source reference contains a concealed URL separator."
                }
                SourceSafety::ControlOrBackslash => {
                    "The public source reference contains a control character or backslash."
                }
            }))
        }
        DeliveryError::Resource(reason) => {
            use crate::badge_install::SourceResource;
            Diagnostic::new(Text::prose(match reason {
                SourceResource::UrlBytes => {
                    "The public source reference exceeded the URL byte limit."
                }
                SourceResource::DecodePasses => {
                    "The public source reference exceeded the decoding-pass limit."
                }
                SourceResource::WorkBytes => {
                    "The public source reference exceeded the URL-preparation work limit."
                }
            }))
        }
        DeliveryError::Source(source) => super::badges::badge_error(source),
    }
}

fn metadata_reason(reason: crate::badge_provider::Unknown) -> String {
    use crate::badge_provider::Unknown;
    match reason {
        Unknown::HelperUnavailable => "The existing metadata helper was unavailable.".into(),
        Unknown::Transport => "Repository metadata transport failed.".into(),
        Unknown::Timeout => "Repository metadata lookup exceeded its deadline.".into(),
        Unknown::Cleanup => "Repository metadata helper cleanup could not be confirmed.".into(),
        Unknown::CaptureLimit => "Repository metadata exceeded its output limit.".into(),
        Unknown::MalformedHttp => "Repository metadata had malformed HTTP framing.".into(),
        Unknown::HttpStatus(status) => format!("Repository metadata returned HTTP {status}."),
        Unknown::Json => "Repository metadata was not supported JSON.".into(),
        Unknown::GraphQlErrors => "GitHub returned GraphQL errors.".into(),
        Unknown::Identity => "Repository metadata did not establish the requested identity.".into(),
        Unknown::Visibility => "Repository visibility was not established.".into(),
        Unknown::Reference => "A usable default-branch reference was not established.".into(),
        Unknown::ConflictingEvidence => {
            "Repository metadata sources supplied conflicting evidence.".into()
        }
    }
}

pub(crate) fn prepare_diagnostic(
    error: &hydragen::badges::install::PrepareError,
    paths: &PathContext,
) -> Diagnostic {
    use hydragen::badges::install::PrepareError;
    match error {
        PrepareError::Init(error) => super::operations::init_in(error, paths),
        PrepareError::LayerManifest(error) => super::operations::load_in(error, paths),
        PrepareError::File(error) => super::badges::file_diagnostic(error, paths),
        PrepareError::Creation(error) => super::badges::creation_diagnostic(error, paths),
        PrepareError::Utf8 { path } => {
            let mut model = Diagnostic::new(Text::prose("The badge source is not valid UTF-8."));
            model
                .details
                .field("Path:", paths.path(path, PathRole::FileSystem));
            model
        }
        PrepareError::Readme { path, source } => {
            let mut model = Diagnostic::new(Text::prose("Could not assess README placement."));
            model
                .details
                .field("README:", paths.path(path, PathRole::FileSystem));
            model
                .details
                .field("Cause:", Text::literal(source.to_string()));
            model
        }
        PrepareError::DuplicateBadges { paths: readmes } => {
            let mut model =
                Diagnostic::new(Text::prose("Multiple Hydragen support badges were found."));
            for path in readmes {
                model
                    .details
                    .field("README:", paths.path(path, PathRole::FileSystem));
            }
            model.correction = Some(Text::prose("Keep one unambiguous badge before installing."));
            model
        }
        // These variants carry only closed decisions, not a formatted path.
        PrepareError::DeliveryFormat
        | PrepareError::DynamicRequireCheck
        | PrepareError::Caller(_)
        | PrepareError::ManualRequired(_) => Diagnostic::new(Text::prose(error.to_string())),
    }
}

pub(crate) fn execution_diagnostic(
    error: &hydragen::badges::install::ExecutionError,
    paths: &PathContext,
) -> Diagnostic {
    use hydragen::badges::install::ExecutionCause;
    match &error.cause {
        ExecutionCause::Preparation(error) => prepare_diagnostic(error, paths),
        ExecutionCause::File(error) => super::badges::file_diagnostic(error, paths),
        ExecutionCause::Creation(error) => super::badges::creation_diagnostic(error, paths),
        ExecutionCause::LayerSelection { expected, observed } => {
            let mut model = Diagnostic::new(Text::prose(
                "Could not confirm the governing layer manifest after preparation.",
            ));
            model.details.field(
                "Prepared layer manifest:",
                paths.path(expected, PathRole::FileSystem),
            );
            match observed {
                Ok(discovery) => {
                    if let Some(candidate) = discovery.selected() {
                        model.details.field(
                            "Observed layer manifest:",
                            paths.path(&candidate.path, PathRole::FileSystem),
                        );
                    } else {
                        model.details.field(
                            "Directory without a layer manifest:",
                            paths.path(&discovery.directory, PathRole::FileSystem),
                        );
                    }
                }
                Err(source) => {
                    let nested = super::operations::load_in(source, paths);
                    model.details.push(nested.summary);
                    model.details.extend(nested.details);
                }
            }
            model
        }
        ExecutionCause::ReadmeCandidatesChanged { expected, actual } => {
            let mut model = Diagnostic::new(Text::prose(
                "The README candidate set changed after badge preparation.",
            ));
            for candidate in expected {
                model.details.field(
                    "Prepared README:",
                    paths.path(&candidate.path, PathRole::FileSystem),
                );
            }
            for candidate in actual {
                model.details.field(
                    "Observed README:",
                    paths.path(&candidate.path, PathRole::FileSystem),
                );
            }
            model
        }
        ExecutionCause::InitBinding => Diagnostic::new(Text::prose(
            "The init creation result does not match the prepared badge installation.",
        )),
        ExecutionCause::LayerBytes => Diagnostic::new(Text::prose(
            "The layer manifest bytes changed after badge preparation.",
        )),
    }
}

pub(crate) fn verification_diagnostic(
    error: &hydragen::badges::install::VerificationError,
    paths: &PathContext,
) -> Diagnostic {
    match error {
        hydragen::badges::install::VerificationError::Preparation(error) => {
            prepare_diagnostic(error, paths)
        }
        _ => Diagnostic::new(Text::prose(error.to_string())),
    }
}

/// Retain per-file write facts as roles, not a preformatted state paragraph.
pub(crate) fn ledger_details(
    ledger: &hydragen::badges::install::Ledger,
    paths: &PathContext,
    details: &mut crate::diagnostic_body::Supporting,
) {
    use hydragen::badges::install::{FileState, LayerState};
    let (label, path) = match &ledger.layer_manifest {
        LayerState::ReadOnly(path) => ("Existing layer manifest left unchanged:", path),
        LayerState::Created(path) => ("Layer manifest already created:", path),
    };
    details.field(label, paths.path(path, PathRole::FileSystem));
    for path in &ledger.created_directories {
        details.field(
            "Directory already created:",
            paths.path(path, PathRole::FileSystem),
        );
    }
    for record in ledger.caller.iter().chain(&ledger.readme) {
        let label = match record.state {
            FileState::Pending => "Pending:",
            FileState::Current => "Already current:",
            FileState::Created => "Already created:",
            FileState::Updated => "Already updated:",
            FileState::Partial => "Partially created:",
            FileState::Manual => "Manual README insertion pending or unverified:",
        };
        details.field(label, paths.path(&record.path, PathRole::FileSystem));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        badge_install::{ChangedComponent, MissingObservation, SourceResource, SourceSafety},
        badge_interrupt::{InterruptDisposition, InterruptSetupFailure},
        badge_preparation::StartFailure,
        badge_provider::Unknown,
        badge_repository::{self, CancellableOriginError},
        interaction::badge_install_flow::{CancelDelivery, CancelSource},
        presentation::Presentation,
    };
    use hydragen::{
        LayerManifestCandidate, LayerManifestDiscovery, LayerManifestError, LayerManifestFormat,
        badges::{
            files::{self, ReadmeCandidate, ReadmeKind},
            install::{
                ExecutionCause, ExecutionError, FileRecord, FileState, LayerState, Ledger,
                PrepareError, VerificationError,
            },
            placement, workflow,
        },
        layer_manifest::schema,
    };
    use std::{io, path::Path};

    const ROOT: &str = "/fixture/repository";
    const NO_INSTALL_CHANGES: &str = "No installation files or remote settings were changed.";

    fn paths() -> PathContext {
        PathContext::new(Some(Path::new(ROOT)), None)
    }

    fn failed_input(cause: InputCause) -> OwnedExplicitInputFailure {
        OwnedExplicitInputFailure {
            cause,
            helper: None,
            discoveries: Vec::new(),
            session: None,
            cancellation_delivery: CancelDelivery::NotAttempted,
            cancel_input: None,
            indicator_clear: None,
            terminal_restore: None,
            cancellation_feedback: None,
        }
    }

    fn assert_rows(model: &Diagnostic, rows: &[(&'static str, &str)]) {
        let plain = model.body();
        let styled = model.render_at_width(
            Presentation {
                decorated: true,
                basic: false,
            },
            100,
        );
        for (label, value) in rows {
            let row = format!("{label} {value}");
            let styled_label = crate::help::diagnostic_label(label, true);
            assert!(plain.lines().any(|line| line == row), "{plain}");
            assert!(
                styled.contains(&format!("{styled_label} {value}")),
                "{styled}"
            );
        }
        crate::diagnostic_body::assert_neutral_supporting(&styled);
    }

    #[test]
    fn consent_failures_distinguish_declining_from_unavailable_interaction() {
        for (consent, label) in [
            (Consent::PublicFallback, "Stored-text public fallback"),
            (Consent::ManualInsertion, "Manual README insertion"),
            (Consent::Placement, "README placement"),
        ] {
            let declined = preparation(&failed_input(InputCause::Declined(consent)), &paths());
            assert_eq!(
                declined.summary.to_string(),
                format!("{label} was not authorised.")
            );
            assert!(declined.body().contains("Retry explicit installation"));
            assert!(declined.body().ends_with(NO_INSTALL_CHANGES));

            let required = preparation(
                &failed_input(InputCause::InteractionRequired(consent)),
                &paths(),
            );
            assert_eq!(
                required.summary.to_string(),
                format!("{label} needs an explicit interactive choice.")
            );
            let body = required.body();
            assert!(body.contains("without --non-interactive."));
            assert!(body.contains("Piped input is not accepted as consent."));
            assert!(body.ends_with(NO_INSTALL_CHANGES));
        }
    }

    #[test]
    fn cancellation_reports_unconfirmed_cleanup_and_escapes_each_terminal_detail() {
        let mut failure = failed_input(InputCause::Cancelled(CancelSource::Escape));
        let clean = preparation(&failure, &paths());
        assert_eq!(
            clean.body(),
            format!("Support badge setup cancelled.\n\n{NO_INSTALL_CHANGES}")
        );

        failure.helper = Some(InterruptDisposition::ForeignEvidence);
        let unconfirmed = preparation(&failure, &paths());
        assert_eq!(
            unconfirmed.summary.to_string(),
            "Support badge setup was cancelled, but cleanup or feedback could not be confirmed."
        );
        let body = unconfirmed.body();
        assert!(body.contains("did not confirm clean owned shutdown"));

        failure.cancellation_delivery = CancelDelivery::Failed;
        failure.indicator_clear = Some(io::Error::other("clear\nfailed"));
        failure.terminal_restore = Some(io::Error::other("restore\x1b[2J"));
        failure.cancellation_feedback = Some(io::Error::other("feedback\tfailed"));
        failure.cancel_input = Some(io::Error::other("read\u{202e}failed"));
        let damaged = preparation(&failure, &paths());
        assert_eq!(damaged.summary, unconfirmed.summary);
        assert_rows(
            &damaged,
            &[
                ("Indicator cleanup:", r"clear\nfailed"),
                ("Terminal restoration:", r"restore\x1b[2J"),
                ("Cancellation feedback:", r"feedback\tfailed"),
                ("Cancellation input:", r"read\u{202e}failed"),
            ],
        );
        assert!(damaged.body().ends_with(NO_INSTALL_CHANGES));
        assert!(!damaged.body().contains(['\x1b', '\t', '\u{202e}']));
    }

    #[test]
    fn terminal_failures_explain_the_failed_step_and_where_to_check_before_retrying() {
        for (stage, action) in [
            (Stage::Opening, "start installation output"),
            (Stage::Disclosure, "deliver the installation disclosure"),
            (Stage::Choice, "read the installation choice"),
            (Stage::EnterRawMode, "prepare terminal input"),
            (Stage::Indicator, "display repository preparation progress"),
            (Stage::Poll, "read foreground terminal input"),
            (Stage::Read, "read foreground terminal input"),
            (Stage::Clear, "clear the progress indicator"),
            (Stage::Restore, "restore the terminal"),
            (Stage::Feedback, "deliver cancellation feedback"),
        ] {
            let failure = failed_input(InputCause::Terminal {
                stage,
                source: io::Error::other("terminal\nclosed"),
            });
            let model = preparation(&failure, &paths());
            assert_eq!(model.summary.to_string(), format!("Could not {action}."));
            assert_rows(&model, &[("Cause:", r"terminal\nclosed")]);
            let body = model.body();
            assert!(body.contains("Tip: Check the terminal and output destination"));
            assert!(body.ends_with(NO_INSTALL_CHANGES));
        }
    }

    #[test]
    fn preparation_distinguishes_worker_start_interrupt_and_stopped_work() {
        let worker = preparation(
            &failed_input(InputCause::Start(StartFailure::Worker(io::Error::other(
                "thread\nunavailable",
            )))),
            &paths(),
        );
        assert_eq!(
            worker.summary.to_string(),
            "Could not start repository metadata preparation."
        );
        assert_rows(&worker, &[("Cause:", r"thread\nunavailable")]);
        assert!(worker.body().ends_with(NO_INSTALL_CHANGES));

        for (cause, expected) in [
            (
                InputCause::Interrupt(InterruptSetupFailure::Blocked),
                "The interrupt signal is blocked.",
            ),
            (
                InputCause::Start(StartFailure::Interrupt(InterruptSetupFailure::Busy)),
                "Another helper phase still owns this invocation.",
            ),
            (
                InputCause::CleanupUncertain,
                "Repository preparation stopped without confirmed helper cleanup.",
            ),
            (
                InputCause::UnexpectedPreparationStop,
                "Repository preparation stopped without a usable owned result.",
            ),
            (
                InputCause::InvalidTransition,
                "Badge installation reached an invalid consent transition.",
            ),
            (
                InputCause::Preflight(PreflightError::Cancelled),
                "Repository preparation was cancelled.",
            ),
        ] {
            let model = preparation(&failed_input(cause), &paths());
            assert_eq!(model.body(), format!("{expected}\n\n{NO_INSTALL_CHANGES}"));
        }
    }

    #[test]
    fn unsafe_origin_diagnostics_omit_the_credential_bearing_url() {
        let source = badge_repository::fixture_origin(
            b"https://fixture-user:fixture-secret@github.com/team/repo\n",
        )
        .unwrap_err();
        let refused = preflight(&PreflightError::Refused(PreflightRefusal::Origin(source)));
        let foreground = preparation(
            &failed_input(InputCause::Origin(CancellableOriginError::Origin(source))),
            &paths(),
        );
        let refused = refused.body();
        let foreground = foreground.body();
        assert_eq!(
            refused,
            "The raw or effective origin evidence contains unsafe structure."
        );
        assert!(foreground.starts_with("Could not inspect the repository origin: "));
        assert!(foreground.contains(refused.as_str()));
        assert!(foreground.ends_with(NO_INSTALL_CHANGES));
        for body in [refused, foreground] {
            assert!(!body.contains("fixture-user"));
            assert!(!body.contains("fixture-secret"));
            assert!(!body.contains("github.com/team/repo"));
        }
    }

    #[test]
    fn metadata_and_delivery_refusals_explain_the_limit_without_implying_consent() {
        for (reason, expected) in [
            (
                Unknown::HelperUnavailable,
                "metadata helper was unavailable",
            ),
            (Unknown::Transport, "metadata transport failed"),
            (Unknown::Timeout, "metadata lookup exceeded its deadline"),
            (Unknown::Cleanup, "helper cleanup could not be confirmed"),
            (Unknown::CaptureLimit, "exceeded its output limit"),
            (Unknown::MalformedHttp, "malformed HTTP framing"),
            (Unknown::HttpStatus(403), "returned HTTP 403"),
            (Unknown::Json, "not supported JSON"),
            (Unknown::GraphQlErrors, "GitHub returned GraphQL errors."),
            (
                Unknown::Identity,
                "did not establish the requested identity",
            ),
            (Unknown::Visibility, "visibility was not established"),
            (
                Unknown::Reference,
                "default-branch reference was not established",
            ),
            (
                Unknown::ConflictingEvidence,
                "supplied conflicting evidence",
            ),
        ] {
            let error = PreflightError::Refused(PreflightRefusal::MetadataUnknown(reason));
            let body = preflight(&error).body();
            assert!(body.starts_with("Repository metadata could not establish badge delivery."));
            assert!(body.contains(expected), "{body}");
            assert!(body.contains("No login or permission expansion was attempted."));
        }

        let dynamic = delivery(&DeliveryError::DynamicRequireCheck).body();
        assert!(dynamic.contains("no managed consistency check to require."));
        assert!(dynamic.contains("Omit --require-check for this dynamic badge."));
        let fallback = preflight(&PreflightError::Refused(PreflightRefusal::Delivery(
            DeliveryError::PublicFallbackConsentRequired {
                reason: Unknown::Reference,
            },
        )))
        .body();
        assert!(fallback.starts_with("Stored-text fallback needs explicit consent"));
        assert!(fallback.contains("A usable default-branch reference was not established."));
        assert!(fallback.contains("--require-check does not authorise fallback."));

        for (cause, expected) in [
            (
                DeliveryError::IdentityMismatch,
                "does not match the originally observed origin",
            ),
            (
                DeliveryError::SourceSafety(SourceSafety::EmptySegment),
                "empty path segment",
            ),
            (
                DeliveryError::SourceSafety(SourceSafety::Traversal),
                "path-traversal segment",
            ),
            (
                DeliveryError::SourceSafety(SourceSafety::ConcealedSeparator),
                "concealed URL separator",
            ),
            (
                DeliveryError::SourceSafety(SourceSafety::ControlOrBackslash),
                "control character or backslash",
            ),
            (
                DeliveryError::Resource(SourceResource::UrlBytes),
                "URL byte limit",
            ),
            (
                DeliveryError::Resource(SourceResource::DecodePasses),
                "decoding-pass limit",
            ),
            (
                DeliveryError::Resource(SourceResource::WorkBytes),
                "URL-preparation work limit",
            ),
            (
                DeliveryError::Source(hydragen::badges::Error::Delivery(
                    hydragen::badges::DeliveryError::UnsafeSource,
                )),
                "does not have a supported safe HTTPS shape",
            ),
        ] {
            let model = delivery(&cause);
            let summary = model.summary.to_string();
            assert!(summary.contains(expected), "{summary}");
            assert!(model.correction.is_none());
        }
    }

    #[test]
    fn preflight_keeps_observation_mismatches_and_nested_readme_failure_attributed() {
        for (component, label) in [
            (ChangedComponent::Root, "repository root"),
            (ChangedComponent::SelectedPath, "selected path"),
            (ChangedComponent::Format, "format"),
            (ChangedComponent::Bytes, "file bytes"),
            (
                ChangedComponent::Declaration,
                "Hydragen support declaration",
            ),
        ] {
            let model = preflight(&PreflightError::Refused(
                PreflightRefusal::ChangedObservation { component },
            ));
            assert_eq!(
                model.summary.to_string(),
                format!(
                    "The prepared layer manifest's {label} changed during installation preparation."
                )
            );
            let body = model.body();
            assert!(body.contains("no replacement or fallback was attempted."));
        }
        let model = preflight_in(
            &PreflightError::Refused(PreflightRefusal::LocalWithObservation {
                source: PrepareError::Readme {
                    path: Path::new(ROOT).join("README\n draft.md"),
                    source: placement::Error::SourceConflict,
                },
                observation: Box::new(PreflightError::Refused(PreflightRefusal::Layer(
                    PreviewError::Utf8 {
                        path: Path::new(ROOT).join("layer.yaml"),
                    },
                ))),
            }),
            &paths(),
        );
        assert_eq!(
            model.summary.to_string(),
            "Could not assess README placement."
        );
        let body = model.body();
        assert!(body.contains("points to a different source"));
        assert!(body.contains("The existing layer manifest is not valid UTF-8."));
        assert_rows(
            &model,
            &[
                ("README:", r"README\n draft.md"),
                ("Layer manifest:", "layer.yaml"),
            ],
        );
        assert!(!body.contains(ROOT));

        for (reason, expected) in [
            (
                PreflightRefusal::MissingObservation {
                    component: MissingObservation::ExistingLayerSnapshot,
                },
                "The prepared installation lacks a required bound layer-manifest observation.",
            ),
            (
                PreflightRefusal::MetadataExpired,
                "Repository metadata preparation exceeded its deadline.",
            ),
        ] {
            assert_eq!(preflight(&PreflightError::Refused(reason)).body(), expected);
        }
    }

    #[test]
    fn preflight_distinguishes_bundled_schema_failure_from_invalid_layer_content() {
        let fatal = preflight(&PreflightError::Fatal(PreflightFatal::Schema(
            schema::Error::Setup {
                message: "schema\nunavailable".into(),
                detail: None,
            },
        )));
        assert_eq!(
            fatal.summary.to_string(),
            "Could not prepare Hydragen's bundled validation machinery."
        );
        assert_rows(&fatal, &[("Details:", r"schema\nunavailable")]);
        let body = fatal.body();
        assert!(body.contains("changing valid input will not resolve it"));

        let invalid =
            schema::validate(&serde_json::json!({"name": 12, "hydragen": "=0.1.0"})).unwrap_err();
        let refused = preflight(&PreflightError::Refused(PreflightRefusal::Layer(
            PreviewError::Schema(invalid),
        )));
        assert_eq!(
            refused.summary.to_string(),
            "Could not validate the existing layer manifest."
        );
        assert!(refused.body().contains("/name"));
        assert!(!refused.body().contains("internal error"));
    }

    #[test]
    fn placement_and_verification_keep_readme_locations_and_specific_recovery() {
        let root = Path::new(ROOT);
        let duplicate = preflight_in(
            &PreflightError::Refused(PreflightRefusal::Local(PrepareError::DuplicateBadges {
                paths: vec![
                    root.join("README.md"),
                    root.join("docs").join("Readme draft.md"),
                ],
            })),
            &paths(),
        );
        let documentation_readme = Path::new("docs").join("Readme draft.md");
        let documentation_readme = documentation_readme.to_str().unwrap();
        assert_eq!(
            duplicate.summary.to_string(),
            "Multiple Hydragen support badges were found."
        );
        assert_rows(
            &duplicate,
            &[("README:", "README.md"), ("README:", documentation_readme)],
        );
        let body = duplicate.body();
        assert!(body.contains("Keep one unambiguous badge before installing."));

        let verify = verification_diagnostic(
            &VerificationError::Preparation(PrepareError::Utf8 {
                path: root.join("README.md"),
            }),
            &paths(),
        );
        assert_eq!(
            verify.summary.to_string(),
            "The badge source is not valid UTF-8."
        );
        assert_rows(&verify, &[("Path:", "README.md")]);
        let changed = verification_diagnostic(&VerificationError::CandidatesChanged, &paths());
        assert!(changed.body().contains("check the edited README again"));

        let caller = prepare_diagnostic(
            &PrepareError::Caller(workflow::CallerConflict::RecipeReference),
            &paths(),
        );
        let body = caller.body();
        assert!(body.contains("pin the official recipe to a full commit SHA"));
    }

    fn execution(cause: ExecutionCause) -> Diagnostic {
        execution_diagnostic(
            &ExecutionError {
                cause,
                ledger: Ledger {
                    layer_manifest: LayerState::ReadOnly(Path::new(ROOT).join("layer.yaml")),
                    created_directories: Vec::new(),
                    caller: None,
                    readme: Vec::new(),
                },
            },
            &paths(),
        )
    }

    #[test]
    fn execution_reports_the_new_selection_or_the_reason_it_could_not_be_confirmed() {
        let directory = Path::new(ROOT);
        for (observed, label, value) in [
            (
                Ok(LayerManifestDiscovery {
                    directory: directory.to_owned(),
                    candidates: vec![LayerManifestCandidate {
                        path: directory.join("layer.json"),
                        format: LayerManifestFormat::Json,
                    }],
                }),
                "Observed layer manifest:",
                "layer.json",
            ),
            (
                Ok(LayerManifestDiscovery {
                    directory: directory.to_owned(),
                    candidates: Vec::new(),
                }),
                "Directory without a layer manifest:",
                ".",
            ),
            (
                Err(LayerManifestError::Io {
                    action: "inspect layer manifest path",
                    path: directory.join("layer.json"),
                    source: io::Error::other("inspection\nfailed"),
                }),
                "Cause:",
                r"inspection\nfailed",
            ),
        ] {
            let model = execution(ExecutionCause::LayerSelection {
                expected: directory.join("layer.yaml"),
                observed,
            });
            assert_eq!(
                model.summary.to_string(),
                "Could not confirm the governing layer manifest after preparation."
            );
            assert_rows(
                &model,
                &[("Prepared layer manifest:", "layer.yaml"), (label, value)],
            );
            assert!(!model.body().contains(ROOT));
        }

        let candidate = |name| ReadmeCandidate {
            path: directory.join(name),
            kind: ReadmeKind::SupportedMarkdown,
        };
        let readmes = execution(ExecutionCause::ReadmeCandidatesChanged {
            expected: vec![candidate("README.md")],
            actual: vec![candidate("README.md"), candidate("README draft.md")],
        });
        assert_eq!(
            readmes.summary.to_string(),
            "The README candidate set changed after badge preparation."
        );
        assert_rows(
            &readmes,
            &[
                ("Prepared README:", "README.md"),
                ("Observed README:", "README.md"),
                ("Observed README:", "README draft.md"),
            ],
        );

        let init = execution(ExecutionCause::InitBinding);
        assert_eq!(
            init.summary.to_string(),
            "The init creation result does not match the prepared badge installation."
        );
        let bytes = execution(ExecutionCause::LayerBytes);
        assert_eq!(
            bytes.summary.to_string(),
            "The layer manifest bytes changed after badge preparation."
        );
    }

    #[test]
    fn failed_readme_creation_keeps_completed_ledger_rows_separate_from_the_failed_step() {
        let root = Path::new(ROOT);
        let readme = root.join("README.md");
        let destination = files::CreationError {
            operation: files::CreationOperation::Write,
            path: readme.clone(),
            destination: readme.clone(),
            failure: files::Failure::Io(io::Error::other("write failed")),
            state: files::CreationState::Partial,
            bytes_written: 24,
            synced: false,
            created_directories: Vec::new(),
        };
        let error = ExecutionError {
            cause: ExecutionCause::Creation(destination),
            ledger: Ledger {
                layer_manifest: LayerState::Created(root.join("layer.yaml")),
                created_directories: vec![root.join(".github")],
                caller: Some(FileRecord {
                    path: root.join(workflow::CALLER_PATH),
                    state: FileState::Created,
                }),
                readme: vec![FileRecord {
                    path: readme,
                    state: FileState::Partial,
                }],
            },
        };
        let mut model = execution_diagnostic(&error, &paths());
        ledger_details(&error.ledger, &paths(), &mut model.details);
        let caller = Path::new(".github")
            .join("workflows")
            .join("hydragen-badge.yml");
        assert_rows(
            &model,
            &[
                ("Layer manifest already created:", "layer.yaml"),
                ("Directory already created:", ".github"),
                ("Already created:", caller.to_str().unwrap()),
                ("Partially created:", "README.md"),
            ],
        );
        let body = model.body();
        assert!(body.contains("The target file was created but writing"));
        assert!(!body.contains(NO_INSTALL_CHANGES));
        assert!(!body.contains("left unchanged"));
    }
}
