//! Prompt-free removal adapters. Selection and mutation facts come from the plan,
//! never from parsing an error's English text or reopening dependency sources.

use std::collections::HashSet;
use std::error::Error;
use std::fmt;
use std::io;
use std::path::PathBuf;

use hydragen::dependencies::{AddFailure, DependencyError, SourceOrigin};
use hydragen::diagnostic_text::display;
use hydragen::removal::{RemovalError, RemovalFailure, RemoveApplicationError, RemoveFailure};

use crate::diagnostic_body::{Diagnostic, Row, SourceGroup, SourceHeading};

/// The outcome token proves replacement, including when warning delivery fails.
pub(crate) fn report_completed(
    outcome: &hydragen::removal::RemovalOutcome<'_>,
    presentation: crate::presentation::Presentation,
    invocation: &crate::presentation::InvocationOutput,
    stderr: &mut impl io::Write,
) {
    if let Some(warning) = completed_warning(outcome) {
        super::report_warning_to(&warning, presentation, invocation, stderr);
    }
}

fn completed_warning(outcome: &hydragen::removal::RemovalOutcome<'_>) -> Option<Diagnostic> {
    use hydragen::layer_manifest::schema::{FindingReason, InspectionLimit, SchemaRule};
    use hydragen::removal::AnswerRetentionReason;
    let plan = outcome.plan();
    let mut model =
        Diagnostic::new("Removal completed; some saved data or configuration needs attention.");
    model.details.field(
        "Layer manifest:",
        display(plan.current().path.display()).to_string(),
    );
    let mut rows = Vec::new();
    // Retentions are independent of final validity, and must survive budget exhaustion.
    for retention in plan.retentions() {
        let reason = match &retention.reason {
            AnswerRetentionReason::OpaqueContainer => {
                "saved answers were left unchanged because answers is not an object; no answer cleanup was performed."
            }
            AnswerRetentionReason::UnknownSurvivingDeclarations { .. } => {
                "all saved answers were left unchanged because surviving declarations have unknown answer ownership."
            }
            AnswerRetentionReason::SharedWithSurvivors { .. } => {
                "saved answers were left unchanged because a surviving declaration also owns this group."
            }
            AnswerRetentionReason::Unmatched => {
                "saved answers were left unchanged because this group has no matching dependency declaration."
            }
        };
        rows.push(Row::field(
            "Retained:",
            format!("'{}': {reason}", display(retention.location())),
        ));
    }
    for finding in plan.inspection().remaining_findings() {
        let reason = match &finding.reason {
            FindingReason::Schema { rule, .. } => match rule {
                SchemaRule::NonBlank => "a non-blank value is required.",
                SchemaRule::Name => "the layer name does not meet the name rules.",
                SchemaRule::Type => "the value has an invalid type.",
                SchemaRule::Format => "the value has an invalid format.",
                SchemaRule::Required => "a required field is missing.",
                SchemaRule::Other => "the value does not meet the layer manifest schema.",
            },
            FindingReason::SharedAnswerKey { .. } => "multiple declarations share an answer key.",
            FindingReason::UnmatchedAnswer { .. } => {
                "a saved answer group has no proven matching declaration."
            }
            FindingReason::QuestionDefinition => "a question definition is invalid.",
            FindingReason::QuestionProfile => {
                "a question uses an unsupported schema feature or reference."
            }
            FindingReason::QuestionResource => "question inspection exceeded a resource limit.",
        };
        rows.push(Row::field(
            "Remaining issue:",
            format!(
                "'{}' at '{}': {reason}",
                display(finding.path.display()),
                display(&finding.location)
            ),
        ));
    }
    let mut incomplete = false;
    for limitation in plan.inspection().remaining_limitations() {
        let reason = match limitation.reason {
            InspectionLimit::SourceQuestionsNotInspected => continue,
            InspectionLimit::Budget => "the invocation-wide inspection budget was exhausted.",
            InspectionLimit::QuestionInspection => {
                "intended question inspection could not be completed."
            }
        };
        incomplete = true;
        rows.push(Row::field(
            "Not fully checked:",
            format!("'{}': {reason}", display(limitation.path.display())),
        ));
    }
    if rows.is_empty() {
        return None;
    }
    let omitted = rows.len().saturating_sub(32);
    model.details.rows(rows.into_iter().take(32).collect());
    if omitted > 0 {
        model.details.field("Additional notices:", format!("{omitted} retention, configuration or inspection notices omitted; details are not fully reported."));
        // Retained-data facts must remain explicit even if individual locations overflow.
        model.details.field("Saved answers retained:", format!("{} retention decisions; saved values covered by these decisions were left unchanged.", plan.retentions().len()));
        for (label, count) in [
            (
                "unmatched groups",
                plan.retentions()
                    .iter()
                    .filter(|r| matches!(r.reason, AnswerRetentionReason::Unmatched))
                    .count(),
            ),
            (
                "groups shared with surviving declarations",
                plan.retentions()
                    .iter()
                    .filter(|r| {
                        matches!(r.reason, AnswerRetentionReason::SharedWithSurvivors { .. })
                    })
                    .count(),
            ),
            (
                "whole-container retentions due to unknown surviving ownership",
                plan.retentions()
                    .iter()
                    .filter(|r| {
                        matches!(
                            r.reason,
                            AnswerRetentionReason::UnknownSurvivingDeclarations { .. }
                        )
                    })
                    .count(),
            ),
            (
                "opaque answers containers",
                plan.retentions()
                    .iter()
                    .filter(|r| matches!(r.reason, AnswerRetentionReason::OpaqueContainer))
                    .count(),
            ),
        ] {
            if count > 0 {
                model
                    .details
                    .field("Retention reason:", format!("{count} {label}."));
            }
        }
    }
    if incomplete {
        model
            .details
            .push("Removal completed, but remaining configuration was not fully checked.".into());
    }
    Some(model)
}

#[derive(Debug)]
pub(crate) enum RemoveCommandError {
    CurrentDirectory {
        source: io::Error,
        requests: Vec<String>,
    },
    Verification {
        failure: RemoveFailure,
        invocation: PathBuf,
        requests: Vec<String>,
    },
    Apply {
        source: RemoveApplicationError,
        requests: Vec<String>,
    },
    Completion {
        layer: String,
        path: PathBuf,
        source: io::Error,
    },
}

impl fmt::Display for RemoveCommandError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&diagnostic(self).body())
    }
}

impl Error for RemoveCommandError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(match self {
            Self::CurrentDirectory { source, .. } | Self::Completion { source, .. } => source,
            Self::Verification { failure, .. } => failure,
            Self::Apply { source, .. } => source,
        })
    }
}

pub(super) fn diagnostic(error: &RemoveCommandError) -> Diagnostic {
    match error {
        RemoveCommandError::CurrentDirectory { source, requests } => {
            task_first(super::operations::current_directory(source), requests)
        }
        RemoveCommandError::Verification {
            failure,
            invocation,
            requests,
        } => {
            let context = AddFailure {
                directory: failure.directory.clone(),
                discoveries: failure.discoveries.clone(),
                errors: Vec::new(),
            };
            let mut seen = HashSet::new();
            let mut ambiguous = HashSet::new();
            for problem in &failure.errors {
                let label = origin_label(&problem.origin).plain();
                if !seen.insert(label.clone()) {
                    ambiguous.insert(label);
                }
            }
            let mut model = if let [problem] = failure.errors.as_slice() {
                selection(problem, &context, true)
            } else {
                let mut model = Diagnostic::new(format!(
                    "Removal could not complete ({} errors).",
                    failure.errors.len()
                ));
                for problem in &failure.errors {
                    let content = selection(problem, &context, false);
                    model.groups.push(SourceGroup {
                        label: positioned_label(&problem.origin, &ambiguous),
                        summary: content.summary,
                        details: content.details,
                        correction: content.correction,
                    });
                }
                model
            };
            if let Some(directory) = &failure.directory
                && directory != invocation
                && failure.errors.iter().any(|problem| {
                    matches!(problem.error, RemovalError::UnavailableIdentity { .. })
                })
            {
                model.details.insert(
                    0,
                    format!("Paths are relative to '{}'.", display(directory.display())),
                );
            }
            model.state = Some("No files were changed.".into());
            task_first(model, requests)
        }
        RemoveCommandError::Apply {
            source: RemoveApplicationError::Preparation(source),
            requests,
        } => task_first(super::operations::edit(source), requests),
        RemoveCommandError::Apply {
            source: RemoveApplicationError::Replacement(source),
            requests,
        } => task_first(
            super::operations::replacement_parts(
                source.operation(),
                source.layer_manifest_path(),
                source.path(),
                source.io_error(),
                source.staging_path(),
                source.cleanup_error(),
            ),
            requests,
        ),
        RemoveCommandError::Completion {
            layer,
            path,
            source,
        } => {
            let mut model = Diagnostic::new(format!(
                "Could not report completion for '{}'.",
                display(layer)
            ));
            model
                .details
                .field("Completion output failed:", display(source).to_string());
            model.correction =
                Some("Check the output destination before running the command again.".into());
            model.state = Some(format!(
                "The layer manifest '{}' was already updated; do not assume removal failed.",
                display(path.display())
            ));
            model
        }
    }
}

fn task_first(mut model: Diagnostic, requests: &[String]) -> Diagnostic {
    let selections = requests
        .iter()
        .map(|value| format!("'{}'", display(value)))
        .collect::<Vec<_>>()
        .join(", ");
    let cause = std::mem::replace(
        &mut model.summary,
        format!("Could not remove {selections}."),
    );
    model.details.insert(0, cause);
    model
}

fn origin_label(origin: &SourceOrigin) -> SourceHeading {
    match origin {
        SourceOrigin::Current => SourceHeading::new("Current layer", None),
        SourceOrigin::Existing { reference, .. } => SourceHeading::new(
            "Existing dependency",
            Some(format!("'{}'", display(reference))),
        ),
        SourceOrigin::Argument { reference, .. } => {
            SourceHeading::new("Layer", Some(format!("'{}'", display(reference))))
        }
    }
}

fn positioned_label(origin: &SourceOrigin, ambiguous: &HashSet<String>) -> SourceHeading {
    let mut label = origin_label(origin);
    if !ambiguous.contains(&label.plain()) {
        return label;
    }
    label.occurrence = match origin {
        SourceOrigin::Current => None,
        SourceOrigin::Existing { index, .. } => Some(("declaration", index + 1)),
        SourceOrigin::Argument { index, .. } => Some(("argument", index + 1)),
    };
    label
}

fn selection(problem: &RemovalFailure, context: &AddFailure, single: bool) -> Diagnostic {
    match &problem.error {
        RemovalError::Prerequisite(DependencyError::MissingCurrent { .. }) => {
            super::add_verification::missing_current()
        }
        RemovalError::Prerequisite(source) => super::add_verification::adapt(
            source,
            &problem.origin,
            context,
            &HashSet::new(),
            single,
        ),
        RemovalError::EmptyRequests => {
            let mut model = Diagnostic::new("Remove requires at least one layer.");
            model.correction =
                Some("Use 'hydragen remove <LAYER>...' to select declared dependencies.".into());
            model
        }
        RemovalError::Uninterpretable { path, container } => {
            let mut model = Diagnostic::new(match container {
                hydragen::removal::RemovalContainer::Root => {
                    "The layer manifest root is not an object."
                }
                hydragen::removal::RemovalContainer::Dependencies => {
                    "The dependencies field is not an array."
                }
            });
            model
                .details
                .field("Layer manifest:", display(path.display()).to_string());
            model.correction = Some(
                match container {
                    hydragen::removal::RemovalContainer::Root => {
                        "Make the layer manifest root an object before removing dependencies."
                    }
                    hydragen::removal::RemovalContainer::Dependencies => {
                        "Make dependencies an array before removing dependencies."
                    }
                }
                .into(),
            );
            model
        }
        RemovalError::UnclassifiedDeclaration { index } => {
            let mut model =
                Diagnostic::new("A direct declaration cannot be identified for name lookup.");
            if let Some(selected) = context
                .discoveries
                .iter()
                .find(|discovery| Some(&discovery.directory) == context.directory.as_ref())
                .and_then(|discovery| discovery.selected())
            {
                model.details.field(
                    "Layer manifest:",
                    display(selected.path.display()).to_string(),
                );
            }
            model
                .details
                .field("Location:", format!("/dependencies/{index}"));
            model.correction = Some("Select exact stored dependency references, or correct the unclassified declaration before selecting by name.".into());
            model
        }
        RemovalError::Candidate(source) => super::operations::edit(source),
        RemovalError::Unknown => {
            let requested = match &problem.origin {
                SourceOrigin::Argument { reference, .. }
                | SourceOrigin::Existing { reference, .. } => display(reference).to_string(),
                SourceOrigin::Current => String::new(),
            };
            let mut model = Diagnostic::new(if single {
                format!("No direct dependency matches '{requested}'.")
            } else {
                "No direct dependency matches this selection.".into()
            });
            model.correction = Some(
                "Select a declared layer name or an exact stored dependency reference. Stored paths must match exactly; an unknown selection fails the whole batch.".into()
            );
            model
        }
        RemovalError::Ambiguous { matches } => {
            let mut model = Diagnostic::new(if single {
                format!(
                    "{} matches multiple direct declarations.",
                    origin_label(&problem.origin).plain()
                )
            } else {
                "The name matches multiple direct declarations.".into()
            });
            for entry in matches {
                model.details.row(Row::Numbered {
                    label: "Matching declaration",
                    number: entry.index + 1,
                    value: format!("'{}'.", display(&entry.reference)),
                });
            }
            model.correction = Some(
                "Select an exact stored dependency reference instead of this ambiguous name."
                    .into(),
            );
            model
        }
        RemovalError::UnavailableIdentity { cause } => {
            let cause = super::add_verification::adapt(
                cause,
                &problem.origin,
                context,
                &HashSet::new(),
                false,
            );
            let mut model = Diagnostic::new("Cannot establish a direct dependency's identity.");
            if single {
                model.details.source(origin_label(&problem.origin));
            }
            model.details.push(cause.summary);
            model.details.extend(cause.details);
            model.correction = Some(
                "Use exact stored dependency references for source-independent removal, or restore readable source identities before selecting by name.".into()
            );
            model
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hydragen::layer_manifest::schema;
    use hydragen::removal::RemovalMatch;

    #[test]
    fn candidate_failure_is_task_first_and_keeps_preparation_state() {
        let error = failure(vec![RemovalFailure {
            origin: SourceOrigin::Current,
            error: RemovalError::Candidate(
                hydragen::layer_manifest::edit::EditError::UnintendedChange {
                    path: "/work/app/layer.json".into(),
                    format: hydragen::LayerManifestFormat::Json,
                    reason: "Preservation could not be proved.".into(),
                },
            ),
        }]);
        let message = diagnostic(&error).body();
        assert!(message.starts_with("Could not remove 'requested'."));
        assert!(message.contains("Preservation could not be proved"));
        assert!(message.contains("No files were changed"));
        assert!(!message.contains("Removal completed"));
    }

    #[test]
    fn completed_warning_delivery_failure_is_best_effort_and_claims_one_gap_without_flush() {
        struct Broken;
        impl io::Write for Broken {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::Error::other("warning destination unavailable"))
            }
            fn flush(&mut self) -> io::Result<()> {
                panic!("warning delivery must not flush or probe")
            }
        }
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("layer.json");
        std::fs::write(
            &path,
            r#"{"name":"app","dependencies":["./absent"],"answers":{"legacy":{"q":"private"}}}"#,
        )
        .unwrap();
        let plan = hydragen::removal::prepare_remove(root.path(), &["./absent".into()]).unwrap();
        let outcome = hydragen::removal::apply_remove(&plan).unwrap();
        let invocation = crate::presentation::InvocationOutput::new(true);
        let presentation = crate::presentation::Presentation {
            decorated: false,
            basic: false,
        };
        report_completed(&outcome, presentation, &invocation, &mut Broken);
        let mut stdout = Vec::new();
        invocation.begin(&mut stdout).unwrap();
        io::Write::write_all(
            &mut stdout,
            presentation.remove_completion(outcome.plan()).as_bytes(),
        )
        .unwrap();
        assert_eq!(stdout, b"Removed ./absent from app.\n");
        assert_eq!(outcome.state(), hydragen::removal::RemovalState::Replaced);
        let saved: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert!(saved.get("dependencies").is_none());
        assert_eq!(saved["answers"]["legacy"]["q"], "private");
    }

    #[test]
    fn many_retentions_are_bounded_but_cleanup_reasons_and_completed_state_remain_visible() {
        let root = tempfile::tempdir().unwrap();
        let groups: serde_json::Map<String, serde_json::Value> = (0..80)
            .map(|i| {
                (
                    format!("legacy{i}"),
                    serde_json::json!({"secret":"saved-payload-do-not-print"}),
                )
            })
            .collect();
        std::fs::write(
            root.path().join("layer.json"),
            serde_json::json!({"name":"app","dependencies":["./absent"],"answers":groups})
                .to_string(),
        )
        .unwrap();
        let plan = hydragen::removal::prepare_remove(root.path(), &["./absent".into()]).unwrap();
        let outcome = hydragen::removal::apply_remove(&plan).unwrap();
        let model = completed_warning(&outcome).unwrap();
        let message = model.body();
        assert!(message.contains("80 retention decisions"));
        assert!(message.contains("saved answers were left unchanged"));
        assert!(message.contains("not fully checked"));
        assert!(!message.contains("saved-payload-do-not-print"));
        assert!(message.lines().count() < 90, "{message}");
        let styled = model.render_severity(
            crate::presentation::Presentation {
                decorated: true,
                basic: false,
            },
            crate::presentation::Severity::Warning,
        );
        assert!(styled.contains("\x1b[36mRetained:"));
        assert!(!styled.contains("\x1b[36m'/answers/"));
    }

    fn failure(errors: Vec<RemovalFailure>) -> RemoveCommandError {
        RemoveCommandError::Verification {
            failure: RemoveFailure {
                directory: Some("/work/app".into()),
                discoveries: Vec::new(),
                errors,
            },
            invocation: "/work/app/nested".into(),
            requests: vec!["requested".into()],
        }
    }

    #[test]
    fn unavailable_identity_keeps_hostile_typed_cause_paths_and_source_independent_recovery() {
        let raw = "raw\x1b[2J\n\t\u{202e}";
        let safe = display(raw).to_string();
        let error = failure(vec![RemovalFailure {
            origin: SourceOrigin::Existing {
                index: 0,
                reference: raw.into(),
            },
            error: RemovalError::UnavailableIdentity {
                cause: DependencyError::Io {
                    action: "read source identity",
                    path: PathBuf::from(raw),
                    source: io::Error::other(raw),
                },
            },
        }]);
        let message = diagnostic(&error).body();
        assert!(message.contains(&safe), "{message}");
        assert!(message.contains("read source identity"));
        assert!(message.contains("exact stored dependency references"));
        assert!(message.contains("Paths are relative to '/work/app'"));
        assert!(!message.contains('\x1b'));
        assert!(!message.contains('\u{202e}'));
        assert!(!message.contains("hydragen init"));
        assert!(!message.contains("Supply an explicit native path"));
        assert_eq!(message.matches("No files were changed.").count(), 1);
    }

    #[test]
    fn independent_selection_failures_keep_order_positions_matches_and_one_state() {
        let error = failure(vec![
            RemovalFailure {
                origin: SourceOrigin::Argument {
                    index: 1,
                    reference: "absent".into(),
                },
                error: RemovalError::Unknown,
            },
            RemovalFailure {
                origin: SourceOrigin::Argument {
                    index: 2,
                    reference: "shared".into(),
                },
                error: RemovalError::Ambiguous {
                    matches: vec![
                        RemovalMatch {
                            index: 0,
                            reference: "./a".into(),
                            name: "shared".into(),
                        },
                        RemovalMatch {
                            index: 1,
                            reference: "./b".into(),
                            name: "shared".into(),
                        },
                    ],
                },
            },
        ]);
        let model = diagnostic(&error);
        assert_eq!(model.groups.len(), 2);
        assert_eq!(model.groups[0].label.plain(), "Layer 'absent'");
        assert_eq!(model.groups[1].label.plain(), "Layer 'shared'");
        let message = model.body();
        assert!(message.contains("Matching declaration 1: './a'"));
        assert!(message.contains("Matching declaration 2: './b'"));
        assert_eq!(message.matches("No files were changed.").count(), 1);
    }

    #[test]
    fn internal_setup_is_distinct_from_source_unavailability_and_does_not_blame_input() {
        let error = failure(vec![RemovalFailure {
            origin: SourceOrigin::Current,
            error: RemovalError::Prerequisite(DependencyError::Schema(schema::Error::Setup {
                message: "broken bundled schema".into(),
                detail: None,
            })),
        }]);
        let message = diagnostic(&error).body();
        assert!(message.starts_with("Could not remove 'requested'."));
        assert!(message.contains("Internal layer manifest schema error."));
        assert!(message.contains("Report this internal error"));
        assert!(!message.contains("exact stored"));
        assert!(!message.contains("Correct"));
    }

    #[test]
    fn only_visibly_colliding_group_labels_need_occurrence_positions() {
        let error = failure(vec![
            RemovalFailure {
                origin: SourceOrigin::Argument {
                    index: 0,
                    reference: "raw\nvalue".into(),
                },
                error: RemovalError::Unknown,
            },
            RemovalFailure {
                origin: SourceOrigin::Argument {
                    index: 1,
                    reference: r"raw\nvalue".into(),
                },
                error: RemovalError::Unknown,
            },
            RemovalFailure {
                origin: SourceOrigin::Argument {
                    index: 2,
                    reference: "other".into(),
                },
                error: RemovalError::Unknown,
            },
        ]);
        let model = diagnostic(&error);
        assert_eq!(
            model.groups[0].label.plain(),
            r"Layer 'raw\nvalue' (argument 1)"
        );
        assert_eq!(
            model.groups[1].label.plain(),
            r"Layer 'raw\nvalue' (argument 2)"
        );
        assert_eq!(model.groups[2].label.plain(), "Layer 'other'");
    }
}
