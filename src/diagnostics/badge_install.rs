//! Typed explicit-install adaptation into the shared compact diagnostic body.
use crate::{
    badge_install::{
        DeliveryError, PreflightError, PreflightFatal, PreflightRefusal, PreviewError,
    },
    badge_install_command::{self, InvocationCause, InvocationError},
    diagnostic_body::Diagnostic,
    interaction::badge_install_flow::{Consent, InputCause, OwnedExplicitInputFailure, Stage},
};
use hydragen::diagnostic_text::display;

pub(crate) fn diagnostic(error: &InvocationError) -> Diagnostic {
    match &error.cause {
        InvocationCause::CurrentDirectory(source) => super::operations::current_directory(source),
        InvocationCause::Interrupt(source) => {
            let mut model = Diagnostic::new(
                "Could not establish safe interrupt ownership for badge installation.",
            );
            model
                .details
                .push(badge_install_command::interrupt_failure_text(source));
            model.correction = Some("Retry in a fresh supported CLI process; do not replace existing signal handlers or ignore incomplete cleanup.".into());
            model.state = Some("No directory was resolved, no helper was started, and no files or remote settings were changed.".into());
            model
        }
        InvocationCause::Preparation(failure) => preparation(failure),
        InvocationCause::Local(failure) => failure.diagnostic(),
        InvocationCause::AfterLocal(failure) => failure.diagnostic(),
    }
}

fn preparation(failure: &OwnedExplicitInputFailure) -> Diagnostic {
    let mut model = match &failure.cause {
        InputCause::Cancelled(_) => Diagnostic::new(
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
        ),
        InputCause::Declined(consent) => {
            let mut model =
                Diagnostic::new(format!("{} was not authorised.", consent_label(*consent)));
            model.correction = Some("Retry explicit installation if you want to approve that setup; declining is not a successful installation.".into());
            model
        }
        InputCause::InteractionRequired(consent) => {
            let mut model = Diagnostic::new(format!(
                "{} needs an explicit interactive choice.",
                consent_label(*consent)
            ));
            model.correction = Some("Retry in a terminal with CI disabled and without --non-interactive. Piped input is not accepted as consent.".into());
            model
        }
        InputCause::Interrupt(error) => {
            Diagnostic::new(badge_install_command::interrupt_failure_text(error))
        }
        InputCause::Origin(error) => {
            Diagnostic::new(badge_install_command::origin_failure_text(error))
        }
        InputCause::Start(crate::badge_preparation::StartFailure::Interrupt(error)) => {
            Diagnostic::new(badge_install_command::interrupt_failure_text(error))
        }
        InputCause::Start(crate::badge_preparation::StartFailure::Worker(error)) => {
            let mut model = Diagnostic::new("Could not start repository metadata preparation.");
            model.details.push(format!("Cause: {}", display(error)));
            model
        }
        InputCause::Preflight(error) => preflight(error),
        InputCause::Terminal { stage, source } => {
            let mut model = Diagnostic::new(format!("Could not {}.", stage_label(*stage)));
            model.details.push(format!("Cause: {}", display(source)));
            model.correction =
                Some("Check the terminal and output destination before retrying.".into());
            model
        }
        InputCause::CleanupUncertain => {
            Diagnostic::new("Repository preparation stopped without confirmed helper cleanup.")
        }
        InputCause::UnexpectedPreparationStop => {
            Diagnostic::new("Repository preparation stopped without a usable owned result.")
        }
        InputCause::InvalidTransition => {
            Diagnostic::new("Badge installation reached an invalid consent transition.")
        }
    };
    for (label, source) in [
        ("Indicator cleanup", failure.indicator_clear.as_ref()),
        ("Terminal restoration", failure.terminal_restore.as_ref()),
        (
            "Cancellation feedback",
            failure.cancellation_feedback.as_ref(),
        ),
    ] {
        if let Some(source) = source {
            model.details.push(format!("{label}: {}", display(source)));
        }
    }
    if matches!(
        failure.helper,
        Some(
            crate::badge_interrupt::InterruptDisposition::Uncertain
                | crate::badge_interrupt::InterruptDisposition::ForeignEvidence
        )
    ) {
        model.details.push(
            "The invocation's helper-stop evidence did not confirm clean owned shutdown.".into(),
        );
    }
    if let Some(source) = &failure.cancel_input {
        model
            .details
            .push(format!("Cancellation input: {}", display(source)));
    }
    // The invocation renderer delivers retained duplicate observations through
    // the shared warning path before this dependent error, once per directory.
    model.state = Some("No installation files or remote settings were changed.".into());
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
    match error {
        PreflightError::Cancelled => Diagnostic::new("Repository preparation was cancelled."),
        PreflightError::Fatal(PreflightFatal::Schema(source)) => {
            let mut model =
                Diagnostic::new("Could not prepare Hydragen's bundled validation machinery.");
            model.details.push(format!("Cause: {}", display(source)));
            model
        }
        PreflightError::Fatal(PreflightFatal::Invariant(message)) => Diagnostic::new(*message),
        PreflightError::Refused(reason) => match reason {
            PreflightRefusal::Origin(source) => Diagnostic::new(source.to_string()),
            PreflightRefusal::Layer(
                PreviewError::Discovery(source) | PreviewError::Load(source),
            ) => super::operations::load(source),
            PreflightRefusal::Layer(PreviewError::Schema(source)) => {
                let mut model = Diagnostic::new("Could not validate the existing layer manifest.");
                model.details.push(format!("Cause: {}", display(source)));
                model
            }
            PreflightRefusal::Layer(PreviewError::File(source)) => {
                Diagnostic::new(source.to_string())
            }
            PreflightRefusal::Layer(PreviewError::Utf8 { path }) => {
                let mut model = Diagnostic::new("The existing layer manifest is not valid UTF-8.");
                model
                    .details
                    .push(format!("Layer manifest: {}", display(path.display())));
                model
            }
            PreflightRefusal::MetadataUnknown(reason) => {
                let mut model =
                    Diagnostic::new("Repository metadata could not establish badge delivery.");
                model.details.push(metadata_reason(*reason));
                model.correction = Some("Check repository identity, visibility, and existing access before retrying. No login or permission expansion was attempted.".into());
                model
            }
            PreflightRefusal::MetadataExpired => {
                Diagnostic::new("Repository metadata preparation exceeded its deadline.")
            }
            PreflightRefusal::Delivery(source) => delivery(source),
            PreflightRefusal::Local(source) => Diagnostic::new(source.to_string()),
            PreflightRefusal::LocalWithObservation {
                source,
                observation,
            } => {
                let mut model = Diagnostic::new(source.to_string());
                let observation = preflight(observation);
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
                let mut model = Diagnostic::new(format!(
                    "The prepared layer manifest's {component} changed during installation preparation."
                ));
                model.correction = Some("Review the layer manifest and retry from a fresh preparation; no replacement or fallback was attempted.".into());
                model
            }
            PreflightRefusal::MissingObservation { .. } => Diagnostic::new(
                "The prepared installation lacks a required bound layer-manifest observation.",
            ),
        },
    }
}

fn delivery(source: &DeliveryError) -> Diagnostic {
    match source {
        DeliveryError::DynamicRequireCheck => {
            let mut model = Diagnostic::new(
                "A public dynamic badge has no managed consistency check to require.",
            );
            model.correction = Some("Omit --require-check for this dynamic badge. The flag does not authorise a switch to stored-text delivery.".into());
            model
        }
        DeliveryError::PublicFallbackConsentRequired { reason } => {
            let mut model = Diagnostic::new(
                "Stored-text fallback needs explicit consent because a usable public default-branch reference is unavailable.",
            );
            model.details.push(metadata_reason(*reason));
            model.correction = Some("Retry with interactive consent, or correct the default-branch evidence. --require-check does not authorise fallback.".into());
            model
        }
        DeliveryError::IdentityMismatch => {
            Diagnostic::new("Repository metadata does not match the originally observed origin.")
        }
        DeliveryError::SourceSafety(reason) => {
            use crate::badge_install::SourceSafety;
            Diagnostic::new(match reason {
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
            })
        }
        DeliveryError::Resource(reason) => {
            use crate::badge_install::SourceResource;
            Diagnostic::new(match reason {
                SourceResource::UrlBytes => {
                    "The public source reference exceeded the URL byte limit."
                }
                SourceResource::DecodePasses => {
                    "The public source reference exceeded the decoding-pass limit."
                }
                SourceResource::WorkBytes => {
                    "The public source reference exceeded the URL-preparation work limit."
                }
            })
        }
        DeliveryError::Source(source) => Diagnostic::new(source.to_string()),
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
