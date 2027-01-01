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

use crate::diagnostic_body::{Diagnostic, DiagnosticText as Text, Row, SourceGroup, SourceHeading};
use crate::diagnostic_paths::{PathContext, PathRole};

/// The outcome token proves replacement, including when warning delivery fails.
#[cfg(test)]
pub(crate) fn report_completed(
    outcome: &hydragen::removal::RemovalOutcome<'_>,
    presentation: crate::presentation::Presentation,
    invocation: &crate::presentation::InvocationOutput,
    stderr: &mut impl io::Write,
) {
    report_completed_in(
        outcome,
        presentation,
        invocation,
        &PathContext::selected(&outcome.plan().current().path),
        stderr,
    );
}

pub(crate) fn report_completed_in(
    outcome: &hydragen::removal::RemovalOutcome<'_>,
    presentation: crate::presentation::Presentation,
    invocation: &crate::presentation::InvocationOutput,
    paths: &PathContext,
    stderr: &mut impl io::Write,
) {
    if let Some(mut warning) = completed_warning(outcome) {
        paths.explain(&mut warning);
        super::report_warning_to(&warning, presentation, invocation, stderr);
    }
}

fn completed_warning(outcome: &hydragen::removal::RemovalOutcome<'_>) -> Option<Diagnostic> {
    let plan = outcome.plan();
    let limitations = plan.cleanup_limitations();
    if limitations.is_empty() {
        return None;
    }
    let mut model = Diagnostic::new(Text::prose(
        "Removal completed; unresolved surviving ownership prevented some saved-answer cleanup.",
    ));
    model.details.field(
        "Layer manifest:",
        PathContext::selected(&plan.current().path)
            .path(&plan.current().path, PathRole::FileSystem),
    );
    // Core facts retain original declaration indices for proof. Do not present
    // those indices as locations in the document after removal.
    model.details.rows(limitations.iter().take(32).map(|limitation| {
        Row::field(
            "Retained answer group:",
            Text::prose("'")
                .then_literal(display(limitation.location()).to_string())
                .then_prose("': saved values were retained because an unresolved surviving declaration may also own this group."),
        )
    }).collect());
    let omitted = limitations.len().saturating_sub(32);
    if omitted > 0 {
        model.details.field(
            "Additional cleanup limitations:",
            Text::literal(omitted.to_string()).then_prose(" more selected answer groups were retained because surviving ownership is unresolved."),
        );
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
            with_removal_action(super::operations::current_directory(source), requests)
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
                let mut model = Diagnostic::new(Text::prose(format!(
                    "Removal could not complete ({} errors).",
                    failure.errors.len()
                )));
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
            if failure.errors.iter().any(|problem| {
                matches!(
                    problem.error,
                    RemovalError::UnavailableIdentity { .. }
                        | RemovalError::Unknown
                        | RemovalError::Ambiguous { .. }
                        | RemovalError::Uninterpretable { .. }
                        | RemovalError::UnclassifiedDeclaration { .. }
                        | RemovalError::Candidate(_)
                        | RemovalError::Prerequisite(_)
                )
            }) {
                PathContext::new(failure.directory.as_deref(), Some(invocation))
                    .explain(&mut model);
            }
            model.state = Some(Text::prose("No files were changed."));
            if matches!(
                failure.errors.as_slice(),
                [RemovalFailure {
                    error: RemovalError::Unknown,
                    ..
                }]
            ) || failure.errors.len() != 1
            {
                model
            } else {
                with_removal_action(model, requests)
            }
        }
        RemoveCommandError::Apply {
            source: RemoveApplicationError::Preparation(source),
            requests,
        } => with_removal_action(super::operations::edit(source), requests),
        RemoveCommandError::Apply {
            source: RemoveApplicationError::Replacement(source),
            requests,
        } => with_removal_action(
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
            let mut model = Diagnostic::new(
                Text::prose("Could not report completion for '")
                    .then_literal(display(layer).to_string())
                    .then_prose("'."),
            );
            model
                .details
                .field("Completion output failed:", display(source).to_string());
            model.correction = Some(Text::prose(
                "Check the output destination before running the command again.",
            ));
            model.state = Some(
                Text::prose("The layer manifest '")
                    .then_literal(PathContext::selected(path).path(path, PathRole::FileSystem))
                    .then_prose("' was already updated; do not assume removal failed."),
            );
            model
        }
    }
}

fn with_removal_action(mut model: Diagnostic, requests: &[String]) -> Diagnostic {
    // Preserve the child's typed summary in the same logical headline. Its
    // punctuation and case are authored by its adapter, never parsed here.
    let mut action = Text::prose("Could not remove ");
    for (index, request) in requests.iter().enumerate() {
        action = action
            .then_prose(hydragen::inline_list::Conjunction::And.separator(index, requests.len()));
        action = action
            .then_prose("'")
            .then_literal(display(request).to_string())
            .then_prose("'");
    }
    model.summary = action.then_prose(": ").then(model.summary);
    model
}

fn selected_layer_manifest(context: &AddFailure) -> Option<Text> {
    context
        .discoveries
        .iter()
        .find(|discovery| Some(&discovery.directory) == context.directory.as_ref())
        .and_then(|discovery| discovery.selected())
        .map(|selected| {
            Text::literal(
                PathContext::new(context.directory.as_deref(), None)
                    .path(&selected.path, PathRole::FileSystem),
            )
        })
}

fn copy_entry_tip(context: &AddFailure, opening: &str) -> Text {
    let text = Text::prose(opening).then_literal("dependencies");
    match selected_layer_manifest(context) {
        Some(path) => text.then_prose(" in '").then(path).then_prose("'."),
        // Synthetic/internal callers need not have discovery evidence. Never
        // invent a selected filename or perform a read just to improve wording.
        None => text.then_prose(" in the selected layer manifest."),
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
            let mut model = Diagnostic::new(Text::prose("Remove requires at least one layer."));
            model.correction = Some(
                Text::prose("Use '")
                    .then_literal("hydragen remove <LAYER>...")
                    .then_prose("' to select declared dependencies."),
            );
            model
        }
        RemovalError::Uninterpretable { path, container } => {
            let mut model = Diagnostic::new(match container {
                hydragen::removal::RemovalContainer::Root => {
                    Text::prose("The layer manifest root is not an object.")
                }
                hydragen::removal::RemovalContainer::Dependencies => Text::prose("The ")
                    .then_literal("dependencies")
                    .then_prose(" field is not an array."),
            });
            model.details.field(
                "Layer manifest:",
                PathContext::new(context.directory.as_deref(), None)
                    .path(path, PathRole::FileSystem),
            );
            model.correction = Some(match container {
                hydragen::removal::RemovalContainer::Root => Text::prose(
                    "Make the layer manifest root an object before removing dependencies.",
                ),
                hydragen::removal::RemovalContainer::Dependencies => Text::prose("Make ")
                    .then_literal("dependencies")
                    .then_prose(" an array before removing dependencies."),
            });
            model
        }
        RemovalError::UnclassifiedDeclaration { index } => {
            let mut model = Diagnostic::new(Text::prose(
                "A dependency entry cannot be identified for name lookup.",
            ));
            if let Some(selected) = context
                .discoveries
                .iter()
                .find(|discovery| Some(&discovery.directory) == context.directory.as_ref())
                .and_then(|discovery| discovery.selected())
            {
                model.details.field(
                    "Layer manifest:",
                    PathContext::new(context.directory.as_deref(), None)
                        .path(&selected.path, PathRole::FileSystem),
                );
            }
            model
                .details
                .field("Location:", format!("/dependencies/{index}"));
            model.correction = Some(copy_entry_tip(
                context,
                "Correct the reported dependency entry before selecting by name, or copy the entry to remove from ",
            ));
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
                Text::prose("Could not remove '")
                    .then_literal(requested)
                    .then_prose("': it is not a dependency of this layer.")
            } else {
                Text::prose("This selection is not a dependency of this layer.")
            });
            model.correction = Some(copy_entry_tip(
                context,
                "Check the name, or copy an entry from ",
            ));
            model
        }
        RemovalError::Ambiguous { matches } => {
            let mut model = Diagnostic::new(if single {
                Text::literal(origin_label(&problem.origin).plain())
                    .then_prose(" matches multiple direct declarations.")
            } else {
                Text::prose("The name matches multiple direct declarations.")
            });
            for entry in matches {
                model.details.row(Row::Numbered {
                    label: "Matching declaration",
                    number: entry.index + 1,
                    value: Text::literal(format!("'{}'.", display(&entry.reference))),
                });
            }
            model.correction = Some(copy_entry_tip(
                context,
                "Instead of this name, copy one of the listed matching entries from ",
            ));
            model
        }
        RemovalError::UnavailableIdentity { cause } => {
            let compatibility_failure = matches!(cause,
                DependencyError::LayerManifest(source)
                    if matches!(source.as_ref(), hydragen::LayerManifestError::Compatibility { .. }));
            let cause = super::add_verification::adapt(
                cause,
                &problem.origin,
                context,
                &HashSet::new(),
                false,
            );
            let mut model = Diagnostic::new(
                Text::prose("Cannot identify a direct dependency: ").then(cause.summary),
            );
            if single {
                model.details.source(origin_label(&problem.origin));
            }
            model.details.extend(cause.details);
            let exact_recovery = copy_entry_tip(
                context,
                "Restore the reported source so its layer name can be read, or remove by copying an entry from ",
            );
            model.correction = Some(if compatibility_failure {
                match cause.correction {
                    Some(correction) => correction.then_prose(" ").then(copy_entry_tip(
                        context,
                        "Alternatively, remove by copying an entry from ",
                    )),
                    None => exact_recovery,
                }
            } else {
                exact_recovery
            });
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
    fn unknown_selection_uses_every_selected_filename_and_nested_layer_base_without_valid_name() {
        for format in hydragen::LayerManifestFormat::ALL {
            let root = tempfile::tempdir().unwrap();
            // Keep the fixture's invocation and expected layer root in the same
            // native spelling, including macOS's /var -> /private/var alias.
            let layer_root = root.path().canonicalize().unwrap();
            let nested = layer_root.join("nested");
            std::fs::create_dir(&nested).unwrap();
            let content = match format {
                hydragen::LayerManifestFormat::Toml => {
                    "name = 'INVALID NAME'\nhydragen = '=0.0.1'\n"
                }
                hydragen::LayerManifestFormat::Json | hydragen::LayerManifestFormat::Jsonc => {
                    "{\"name\":\"INVALID NAME\",\"hydragen\":\"=0.0.1\"}\n"
                }
                _ => "name: INVALID NAME\nhydragen: '=0.0.1'\n",
            };
            std::fs::write(layer_root.join(format.filename()), content).unwrap();
            let failure =
                hydragen::removal::prepare_remove(&nested, &["layer-z".into()]).unwrap_err();
            let error = RemoveCommandError::Verification {
                failure,
                invocation: nested,
                requests: vec!["layer-z".into()],
            };
            let model = diagnostic(&error);
            let body = model.body();
            assert!(
                body.starts_with(
                    "Could not remove 'layer-z': it is not a dependency of this layer."
                )
            );
            assert!(
                body.contains(&format!(
                    "Tip: Check the name, or copy an entry from dependencies in '{}'.",
                    format.filename()
                )),
                "{body}"
            );
            assert!(
                body.contains(&format!(
                    "Paths are relative to layer root '{}'.",
                    display(layer_root.display())
                )),
                "{body}"
            );
            assert!(!body.contains("INVALID NAME"));
            assert!(!body.contains("whole batch"));
            assert!(!body.contains("exact stored"));
            assert_eq!(body.matches("No files were changed.").count(), 1);
            for decorated in [false, true] {
                let output = model.render_at_width(
                    crate::presentation::Presentation {
                        decorated,
                        basic: false,
                    },
                    40,
                );
                assert!(output.contains(format.filename()));
                crate::diagnostic_body::assert_neutral_supporting(&output);
                assert_eq!(model.body(), body);
            }
        }
    }

    #[test]
    fn unknown_literal_selection_is_escaped_once_and_not_split_at_internal_spaces() {
        let request = "missing layer\x1b[2J\n";
        let error = RemoveCommandError::Verification {
            failure: RemoveFailure {
                directory: Some("/work/app".into()),
                discoveries: Vec::new(),
                errors: vec![RemovalFailure {
                    origin: SourceOrigin::Argument {
                        index: 0,
                        reference: request.into(),
                    },
                    error: RemovalError::Unknown,
                }],
            },
            invocation: "/work/app".into(),
            requests: vec![request.into()],
        };
        let model = diagnostic(&error);
        let output = model.render_at_width(
            crate::presentation::Presentation {
                decorated: false,
                basic: false,
            },
            40,
        );
        assert!(output.contains("'missing layer\\x1b[2J\\n'"), "{output}");
        assert!(!output.contains('\x1b'));
        assert_eq!(model.body().matches(r"\x1b[2J\n").count(), 1);
    }

    #[test]
    fn unavailable_compatibility_identity_retains_internal_recovery_and_exact_selection_alternative()
     {
        let error = failure(vec![RemovalFailure {
            origin: SourceOrigin::Existing {
                index: 0,
                reference: "../shared layer".into(),
            },
            error: RemovalError::UnavailableIdentity {
                cause: DependencyError::LayerManifest(std::sync::Arc::new(
                    hydragen::LayerManifestError::Compatibility {
                        path: "/work/shared layer/layer.yaml".into(),
                        name: None,
                        source: hydragen::compatibility::Error::Schema(schema::Error::Setup {
                            message: "setup unavailable".into(),
                            detail: None,
                        }),
                    },
                )),
            },
        }]);
        let model = diagnostic(&error);
        let body = model.body();
        assert!(body.starts_with("Could not remove 'requested': Cannot identify a direct dependency: Internal layer manifest schema error."));
        assert!(body.contains("changing valid input will not resolve it"));
        assert!(body.contains("Alternatively, remove by copying an entry from dependencies"));
        assert!(!body.contains("Restore the reported source"));
        assert!(!body.contains("invalid input"));
        assert_eq!(body.matches("No files were changed.").count(), 1);
    }

    #[test]
    fn removal_request_inventory_uses_authored_grammar_without_splitting_literals() {
        let model = with_removal_action(
            Diagnostic::new(Text::prose("The selected path cannot be read.")),
            &["first layer".into(), "second\nlayer".into(), "third".into()],
        );
        assert_eq!(
            model.summary.to_string(),
            r"Could not remove 'first layer', 'second\nlayer', and 'third': The selected path cannot be read."
        );
        let output = model.render_at_width(
            crate::presentation::Presentation {
                decorated: false,
                basic: false,
            },
            40,
        );
        assert!(output.contains("'first layer'"));
        assert!(output.contains(r"'second\nlayer'"));
    }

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
        assert!(message.starts_with("Could not remove 'requested': "));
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
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["./absent",42],"answers":{"./absent":{"q":"private"}}}"#,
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
        assert_eq!(saved["dependencies"], serde_json::json!([42]));
        assert_eq!(saved["answers"]["./absent"]["q"], "private");
    }

    #[test]
    fn relevant_cleanup_notices_are_bounded_without_truncating_core_facts() {
        let root = tempfile::tempdir().unwrap();
        let groups: serde_json::Map<String, serde_json::Value> = (0..80)
            .map(|i| {
                (
                    format!("./source{i}"),
                    serde_json::json!({"secret":"saved-payload-do-not-print"}),
                )
            })
            .collect();
        let requests: Vec<String> = (0..80).map(|i| format!("./source{i}")).collect();
        let mut declarations: Vec<serde_json::Value> = requests
            .iter()
            .cloned()
            .map(serde_json::Value::String)
            .collect();
        declarations.push(serde_json::json!(false));
        std::fs::write(
            root.path().join("layer.json"),
            serde_json::json!({"name":"app","hydragen":concat!("=", env!("CARGO_PKG_VERSION")),"dependencies":declarations,"answers":groups})
                .to_string(),
        )
        .unwrap();
        let plan = hydragen::removal::prepare_remove(root.path(), &requests).unwrap();
        assert_eq!(plan.cleanup_limitations().len(), 80);
        let outcome = hydragen::removal::apply_remove(&plan).unwrap();
        let model = completed_warning(&outcome).unwrap();
        let message = model.body();
        assert_eq!(message.matches("Retained answer group:").count(), 32);
        assert!(message.contains("48 more selected answer groups"));
        assert!(message.contains("Removal completed"));
        assert!(!message.contains("not fully checked"));
        assert_eq!(message.matches("layer.json").count(), 1);
        assert!(!message.contains("saved-payload-do-not-print"));
        assert!(message.lines().count() < 90, "{message}");
        let styled = model.render_severity(
            crate::presentation::Presentation {
                decorated: true,
                basic: false,
            },
            crate::presentation::Severity::Warning,
        );
        assert!(styled.contains("\x1b[36mRetained answer group:"));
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
        assert!(
            message
                .split("\n\n")
                .next()
                .unwrap()
                .contains("read source identity"),
            "the known source obstacle belongs in the logical headline: {message}"
        );
        assert!(!message.contains("it is not a dependency"));
        assert!(message.contains("or remove by copying an entry from dependencies"));
        assert!(message.contains("Paths are relative to layer root '/work/app'"));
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
        assert!(message.starts_with("Could not remove 'requested': "));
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
