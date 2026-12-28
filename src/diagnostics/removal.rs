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

#[derive(Debug)]
pub(crate) enum RemoveCommandError {
    CurrentDirectory(io::Error),
    Verification {
        failure: RemoveFailure,
        invocation: PathBuf,
    },
    Apply(RemoveApplicationError),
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
            Self::CurrentDirectory(source) | Self::Completion { source, .. } => source,
            Self::Verification { failure, .. } => failure,
            Self::Apply(source) => source,
        })
    }
}

pub(super) fn diagnostic(error: &RemoveCommandError) -> Diagnostic {
    match error {
        RemoveCommandError::CurrentDirectory(source) => {
            super::operations::current_directory(source)
        }
        RemoveCommandError::Verification {
            failure,
            invocation,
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
                    "Dependency checks failed ({} errors).",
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
            model
        }
        RemoveCommandError::Apply(RemoveApplicationError::Preparation(source)) => {
            super::operations::edit(source)
        }
        RemoveCommandError::Apply(RemoveApplicationError::Replacement(source)) => {
            super::operations::replacement_parts(
                source.operation(),
                source.layer_manifest_path(),
                source.path(),
                source.io_error(),
                source.staging_path(),
                source.cleanup_error(),
            )
        }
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

    fn failure(errors: Vec<RemovalFailure>) -> RemoveCommandError {
        RemoveCommandError::Verification {
            failure: RemoveFailure {
                directory: Some("/work/app".into()),
                discoveries: Vec::new(),
                errors,
            },
            invocation: "/work/app/nested".into(),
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
        assert!(message.starts_with("Internal layer manifest schema error."));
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
