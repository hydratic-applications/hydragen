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
