//! Question/answer facts adapted to shared compact composition, never validation.

use hydragen::diagnostic_text::display;
use hydragen::questions::schema::{DefinitionError, DefinitionErrorKind};
use hydragen::questions::{
    AnswerFileError, AnswerLocation, AnswerValidationError, InlineAnswerError, QuestionError,
    QuestionFailure, QuestionIssue, SuppliedAnswerOrigin,
};

use crate::diagnostic_body::{Diagnostic, Row, SourceGroup, SourceHeading};
use crate::diagnostic_paths::{PathContext, PathRole};

pub(super) fn definition_details(error: &DefinitionError, model: &mut Diagnostic) {
    model.details.rows(vec![
        Row::field("Field:", display(&error.path).to_string()),
        Row::field(
            "Constraint:",
            format!("({}): {}", display(&error.keyword), display(&error.message)),
        ),
    ]);
    model.correction = Some(match &error.kind {
        DefinitionErrorKind::AliasConflict { canonical_path } => {
            model.details.field("Conflicting field:", display(canonical_path).to_string());
            "Use equal alias and canonical values, or keep only one spelling.".into()
        }
        DefinitionErrorKind::InvalidSchema =>
            "Correct the source question's JSON Schema at the reported location.".into(),
        DefinitionErrorKind::UnsupportedProfile =>
            "Adjust the source question to the supported profile described by the reported constraint; no schema resources are retrieved.".into(),
        DefinitionErrorKind::Resource { limit, observed } => {
            model.details.rows(vec![Row::field("Limit:", limit.to_string()), Row::field("Observed:", format!("{observed}."))]);
            "Reduce the source question schema to fit the reported resource limit.".into()
        }
        DefinitionErrorKind::Setup =>
            "Report this internal question-validator error; changing valid answers will not resolve it.".into(),
    });
}

pub(super) fn file_in(error: &AnswerFileError, paths: &PathContext) -> Diagnostic {
    let mut model = match error {
        AnswerFileError::Read { path, source } => {
            let mut model =
                super::operations::io_failure_in("read answer file", path, source, paths);
            if source.kind() == std::io::ErrorKind::InvalidData {
                model.correction = Some("Save the answer file as UTF-8 strict JSON.".into());
            }
            model
        }
        AnswerFileError::Decode { path, message } => {
            let mut model = Diagnostic::new(format!(
                "Could not decode strict-JSON answer file '{}'.",
                paths.path(path, PathRole::FileSystem)
            ));
            model
                .details
                .field("Details:", display(message).to_string());
            model.correction = Some(
                "Correct the reported JSON decoding error; the answer file must use strict JSON."
                    .into(),
            );
            model
        }
        AnswerFileError::Shape { path, source } => {
            let mut model = Diagnostic::new(format!(
                "Invalid answer map in '{}'.",
                paths.path(path, PathRole::FileSystem)
            ));
            super::content::schema_details(source, &mut model);
            if !matches!(
                source,
                hydragen::layer_manifest::schema::Error::Setup { .. }
            ) {
                model.correction = Some("Use a JSON object mapping effective requested answer keys to question/value objects, without an 'answers' wrapper. Local keys use the exact retained dependency path; correct the reported field.".into());
            } else {
                model.summary = "Internal layer manifest schema error.".into();
                model.details.prepend_field(
                    "Answer file:",
                    format!("'{}'", paths.path(path, PathRole::FileSystem)),
                );
            }
            model
        }
    };
    model.state = Some("No files were changed.".into());
    model
}

pub(super) fn inline(error: &InlineAnswerError) -> Diagnostic {
    let mut model = match error {
        InlineAnswerError::Decode { message } => {
            let mut model = Diagnostic::new("Could not decode inline strict JSON in '--answers'.");
            model
                .details
                .field("Details:", display(message).to_string());
            model.correction = Some("Correct the reported JSON decoding error in --answers VALUE; inline input must use strict JSON and never falls back to a file.".into());
            model
        }
        InlineAnswerError::Shape { source } => {
            let mut model = Diagnostic::new("Invalid inline answer map in '--answers'.");
            super::content::schema_details(source, &mut model);
            if matches!(
                source.as_ref(),
                hydragen::layer_manifest::schema::Error::Setup { .. }
            ) {
                model.summary = "Internal layer manifest schema error.".into();
                model
                    .details
                    .prepend_field("Input:", "inline '--answers' object.");
            } else {
                model.correction = Some("Use an object mapping effective requested answer keys to question/value objects, without an 'answers' wrapper. Local keys use the exact retained dependency path; correct the reported field in --answers VALUE.".into());
            }
            model
        }
    };
    model.state = Some("No files were changed.".into());
    model
}

fn location(location: &AnswerLocation, paths: &PathContext) -> Row {
    match location {
        AnswerLocation::Saved { path, pointer } => Row::field(
            "Saved answer:",
            format!(
                "'{}' at {}",
                paths.path(path, PathRole::FileSystem),
                display(pointer)
            ),
        ),
        AnswerLocation::File { path, pointer } => Row::field(
            "Answer file:",
            format!(
                "'{}' at {}",
                paths.path(path, PathRole::FileSystem),
                display(pointer)
            ),
        ),
        AnswerLocation::Definition { path, pointer } => Row::field(
            "Question definition:",
            format!(
                "'{}' at {}",
                paths.path(path, PathRole::FileSystem),
                display(pointer)
            ),
        ),
        AnswerLocation::Collected { pointer } => {
            Row::field("Collected answer:", display(pointer).to_string())
        }
        AnswerLocation::Inline { pointer } => {
            Row::field("Inline --answers:", display(pointer).to_string())
        }
    }
}

fn identity(issue: &QuestionIssue) -> String {
    if matches!(issue.error, QuestionError::UnknownAnswerKey { .. }) {
        return format!("answer key '{}'", display(&issue.answer_key));
    }
    match &issue.question_id {
        Some(id) => format!(
            "layer '{}', question '{}'",
            display(&issue.layer_name),
            display(id)
        ),
        None => format!("layer '{}'", display(&issue.layer_name)),
    }
}

fn issue(issue: &QuestionIssue, origin: &SuppliedAnswerOrigin, paths: &PathContext) -> Diagnostic {
    let identity = identity(issue);
    let supplied = match origin {
        SuppliedAnswerOrigin::Inline => "Inline --answers",
        SuppliedAnswerOrigin::File(_) => "Answer file",
        SuppliedAnswerOrigin::Collected => "Supplied answers",
    };
    let mut model = Diagnostic::new(match &issue.error {
        QuestionError::InvalidAnswer {
            source: AnswerValidationError::RequiredEmpty(_),
            ..
        } => format!("Required answer is empty for {identity}."),
        QuestionError::InvalidAnswer {
            source: AnswerValidationError::Rejected(_),
            ..
        } => format!("Invalid answer for {identity}."),
        QuestionError::InvalidAnswer {
            source: AnswerValidationError::Resource { .. },
            ..
        } => format!("Answer resource limit exceeded for {identity}."),
        QuestionError::InvalidAnswer {
            source: AnswerValidationError::Evaluation(_),
            ..
        } => format!("Could not evaluate the answer for {identity}."),
        QuestionError::Conflict { .. } => format!("Conflicting answers for {identity}."),
        QuestionError::UnknownAnswerKey { .. } => {
            format!("{supplied} names an unrequested {identity}.")
        }
        QuestionError::UnknownQuestion { .. } => {
            format!("{supplied} names an undefined question for {identity}.")
        }
        QuestionError::Missing => format!("Missing answer for {identity}."),
        QuestionError::Unanswerable { .. } => format!("No admissible answer for {identity}."),
    });
    if !matches!(issue.error, QuestionError::UnknownAnswerKey { .. }) {
        model
            .details
            .field("Answer key:", format!("'{}'", display(&issue.answer_key)));
    }
    if let Some(path) = &issue.source_path {
        model.details.field(
            "Source layer manifest:",
            format!("'{}'", paths.path(path, PathRole::FileSystem)),
        );
    }
    match &issue.error {
        QuestionError::InvalidAnswer {
            location: at,
            source,
        } => {
            model.details.row(location(at, paths));
            match source {
                AnswerValidationError::RequiredEmpty(violation) => {
                    super::content::constraint_details(violation, &violation.message, &mut model);
                    model.details.field(
                        "Required-answer presence policy:",
                        format!("'{}'", display(&violation.schema_path)),
                    );
                }
                AnswerValidationError::Rejected(violation)
                | AnswerValidationError::Evaluation(violation) => {
                    super::content::constraint_details(violation, &violation.message, &mut model);
                    model.details.field(
                        "Source schema rule:",
                        format!("'{}'", display(&violation.schema_path)),
                    );
                }
                AnswerValidationError::Resource {
                    path,
                    metric,
                    limit,
                    observed,
                } => {
                    model
                        .details
                        .field("Answer location:", format!("'{}'", display(path)));
                    model.details.rows(vec![
                        Row::field("Resource:", display(metric).to_string()),
                        Row::field("Limit:", limit.to_string()),
                        Row::field("Observed:", format!("{observed}.")),
                    ]);
                }
            }
            model.correction = Some(match (at, source) {
                (AnswerLocation::Saved { .. }, AnswerValidationError::RequiredEmpty(_)) =>
                    "Correct the recorded required answer so it is not the empty string. Add does not replace saved answers, even with --answers.".into(),
                (_, AnswerValidationError::RequiredEmpty(_)) =>
                    "Provide an answer that is not the empty string; required answers cannot be omitted.".into(),
                (_, AnswerValidationError::Evaluation(_)) =>
                    "Inspect the source constraint and reported evaluation failure; this is not an ordinary invalid-answer retry.".into(),
                (AnswerLocation::Saved { .. }, _) =>
                    "Correct the recorded answer or source constraint. Add does not replace saved answers, even with --answers.".into(),
                (_, AnswerValidationError::Resource { .. }) =>
                    "Reduce the answer to fit the reported resource limit without changing its intended meaning.".into(),
                _ => "Correct the answer using the reported source constraint.".into(),
            });
        }
        QuestionError::Conflict { saved, supplied } => {
            model
                .details
                .rows(vec![location(saved, paths), location(supplied, paths)]);
            model.correction = Some("Supply the recorded value or omit that supplied entry; add does not replace saved answers.".into());
        }
        QuestionError::UnknownAnswerKey { location: at } => {
            model.details.row(location(at, paths));
            model.correction = Some("Use the exact retained dependency path for a requested local source, or remove this supplied group. Only effective explicitly requested answer keys accept supplied answers; alias arguments do not change a saved key.".into());
        }
        QuestionError::UnknownQuestion { location: at } => {
            model.details.row(location(at, paths));
            model.correction = Some("Remove or correct this supplied key using the requested source's declared question identifiers.".into());
        }
        QuestionError::Missing => {
            if let SuppliedAnswerOrigin::Inline = origin {
                let escape = |text: &str| text.replace('~', "~0").replace('/', "~1");
                let pointer = match &issue.question_id {
                    Some(id) => format!("/{}/{}", escape(&issue.answer_key), escape(id)),
                    None => format!("/{}", escape(&issue.answer_key)),
                };
                model
                    .details
                    .row(location(&AnswerLocation::Inline { pointer }, paths));
            }
            model.correction = Some(match origin {
                SuppliedAnswerOrigin::File(_) => "Complete the strict-JSON map supplied with --answers VALUE. File input never falls back to questions; saved valid answers are reused.",
                SuppliedAnswerOrigin::Inline => "Complete the inline object supplied with --answers VALUE. Inline input never falls back to files or questions; saved valid answers are reused.",
                SuppliedAnswerOrigin::Collected => "Run without --non-interactive or CI in a terminal with all three standard streams attached, or supply a complete strict-JSON map with --answers VALUE.",
            }.into());
        }
        QuestionError::Unanswerable { reason } => {
            model
                .details
                .field("Reason:", format!("{}.", display(reason)));
            model.correction =
                Some("Correct the source question so its schema admits an answer.".into());
        }
    }
    model
}

#[cfg(test)]
pub(super) fn failure(failure: &QuestionFailure) -> Diagnostic {
    failure_in(failure, &PathContext::default())
}

pub(super) fn failure_in(failure: &QuestionFailure, paths: &PathContext) -> Diagnostic {
    input_failure_in(failure, &SuppliedAnswerOrigin::Collected, paths)
}

#[cfg(test)]
pub(super) fn input_failure(
    failure: &QuestionFailure,
    origin: &SuppliedAnswerOrigin,
) -> Diagnostic {
    input_failure_in(failure, origin, &PathContext::default())
}

pub(super) fn input_failure_in(
    failure: &QuestionFailure,
    origin: &SuppliedAnswerOrigin,
    paths: &PathContext,
) -> Diagnostic {
    let mut model = if let [problem] = failure.issues.as_slice() {
        issue(problem, origin, paths)
    } else {
        let mut model = Diagnostic::new(format!(
            "Dependency checks failed ({} errors).",
            failure.issues.len()
        ));
        for problem in &failure.issues {
            let content = issue(problem, origin, paths);
            model.groups.push(SourceGroup {
                label: SourceHeading::new("Source", Some(identity(problem))),
                summary: content.summary,
                details: content.details,
                correction: content.correction,
            });
        }
        model
    };
    model.state = Some("No files were changed.".into());
    model
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definition_locations_and_layer_level_inline_missing_answers_keep_attribution() {
        let raw = "source\x1b[2J\n";
        let at = AnswerLocation::Definition {
            path: raw.into(),
            pointer: "/questions/q".into(),
        };
        let model = failure(&QuestionFailure {
            issues: vec![QuestionIssue {
                layer_name: "rules".into(),
                answer_key: "../rules".into(),
                question_id: Some("q".into()),
                source_path: None,
                origin: None,
                error: QuestionError::InvalidAnswer {
                    location: at,
                    source: AnswerValidationError::Resource {
                        path: "/questions/q".into(),
                        metric: "nodes",
                        limit: 1,
                        observed: 2,
                    },
                },
            }],
        });
        let body = model.body();
        assert!(body.contains(r"Question definition: 'source\x1b[2J\n' at /questions/q"));
        assert!(body.contains("Resource: nodes\nLimit: 1\nObserved: 2."));
        assert!(body.contains("Reduce the answer to fit"));
        assert!(!body.contains('\x1b'));
        assert_eq!(body.matches("No files were changed.").count(), 1);

        let model = input_failure(
            &QuestionFailure {
                issues: vec![QuestionIssue {
                    layer_name: "@scope/rules~test".into(),
                    answer_key: "@scope/rules~test".into(),
                    question_id: None,
                    source_path: None,
                    origin: None,
                    error: QuestionError::Missing,
                }],
            },
            &SuppliedAnswerOrigin::Inline,
        );
        let body = model.body();
        assert!(body.starts_with("Missing answer for layer '@scope/rules~test'."));
        assert!(body.contains("Inline --answers: /@scope~1rules~0test"));
        assert!(body.contains("Inline input never falls back to files or questions"));
        assert!(!body.contains("question '"));
    }

    #[test]
    fn question_validator_setup_failure_keeps_internal_cause_and_rejects_answer_retry_advice() {
        use hydragen::layer_manifest::{MetadataError, schema};
        let error = DefinitionError {
            path: "/questions/q".into(),
            keyword: "setup".into(),
            message: "validator\x1b[2J\nunavailable".into(),
            kind: DefinitionErrorKind::Setup,
        };
        let source = MetadataError::Schema(schema::Error::Content(Box::new(schema::Violation {
            instance_path: "/questions/q".into(),
            schema_path: "".into(),
            keyword: "setup".into(),
            message: "validator unavailable".into(),
            kind: schema::ViolationKind::QuestionDefinition(Box::new(error)),
        })));
        let model = super::super::content::metadata_diagnostic(&source, "source/layer.yaml");
        let body = model.body();
        assert!(body.starts_with("Internal question-validator error."));
        assert!(body.contains("Field: /questions/q"));
        assert!(body.contains(r"validator\x1b[2J\nunavailable"));
        assert!(body.contains("changing valid answers will not resolve it"));
        assert!(!body.contains("Correct the source question"));
        assert!(!body.contains('\x1b'));
    }

    #[test]
    fn required_empty_diagnostic_names_presence_policy_and_preserves_saved_recovery() {
        let source = hydragen::questions::schema::compile(&serde_json::json!(true))
            .unwrap()
            .validate(&serde_json::json!(""))
            .unwrap_err();
        for at in [
            AnswerLocation::Saved {
                path: "layer.json".into(),
                pointer: "/answers/..~1rules/q".into(),
            },
            AnswerLocation::Inline {
                pointer: "/..~1rules/q".into(),
            },
        ] {
            let saved = matches!(at, AnswerLocation::Saved { .. });
            let model = failure(&QuestionFailure {
                issues: vec![QuestionIssue {
                    layer_name: "rules".into(),
                    answer_key: "../rules".into(),
                    question_id: Some("q".into()),
                    source_path: Some("source/layer.json".into()),
                    origin: None,
                    error: QuestionError::InvalidAnswer {
                        location: at,
                        source: source.clone(),
                    },
                }],
            });
            assert!(model.summary.contains("Required answer is empty"));
            assert!(
                model
                    .details
                    .plain_blocks()
                    .iter()
                    .any(|d| d.contains("Required-answer presence policy:"))
            );
            assert!(
                !model
                    .details
                    .plain_blocks()
                    .iter()
                    .any(|d| d.contains("Source schema rule:"))
            );
            if saved {
                assert!(
                    model
                        .details
                        .plain_blocks()
                        .iter()
                        .any(|d| d.contains("/answers/..~1rules/q"))
                );
                assert!(
                    model
                        .correction
                        .as_deref()
                        .unwrap()
                        .contains("does not replace saved answers")
                );
            }
        }
    }

    #[test]
    fn structured_question_locations_limits_and_definition_conflicts_escape_external_data() {
        let raw = "value\x1b[2J\n\u{202e}";
        let at = AnswerLocation::File {
            path: raw.into(),
            pointer: raw.into(),
        };
        let model = failure(&QuestionFailure {
            issues: vec![QuestionIssue {
                layer_name: "rules".into(),
                answer_key: "../rules".into(),
                question_id: Some(raw.into()),
                source_path: Some(raw.into()),
                origin: None,
                error: QuestionError::InvalidAnswer {
                    location: at,
                    source: AnswerValidationError::Resource {
                        path: raw.into(),
                        metric: "bytes",
                        limit: 64,
                        observed: 65,
                    },
                },
            }],
        });
        let body = model.body();
        assert!(!body.contains(['\x1b', '\u{202e}']));
        assert!(body.contains(&display(raw).to_string()));
        assert!(body.contains("Limit: 64\nObserved: 65"));
        assert_eq!(body.matches("No files were changed.").count(), 1);
        let mut model = Diagnostic::new("Invalid question definition.");
        definition_details(
            &DefinitionError {
                path: raw.into(),
                keyword: "prompt".into(),
                message: raw.into(),
                kind: DefinitionErrorKind::AliasConflict {
                    canonical_path: raw.into(),
                },
            },
            &mut model,
        );
        assert!(model.body().contains("Conflicting field:"));
        assert!(!model.body().contains(['\x1b', '\u{202e}']));
    }

    #[test]
    fn inline_diagnostics_keep_argument_identity_pointers_and_inert_details() {
        let raw = "bad\x1b[2J\n\u{202e}";
        let model = inline(&InlineAnswerError::Decode {
            message: raw.into(),
        });
        assert!(model.summary.contains("'--answers'"));
        assert!(model.body().contains(&display(raw).to_string()));
        assert!(!model.body().contains(['\x1b', '\u{202e}']));
        let model = input_failure(
            &QuestionFailure {
                issues: vec![QuestionIssue {
                    layer_name: "rules".into(),
                    answer_key: "../rules".into(),
                    question_id: Some(raw.into()),
                    source_path: None,
                    origin: None,
                    error: QuestionError::UnknownQuestion {
                        location: AnswerLocation::Inline {
                            pointer: raw.into(),
                        },
                    },
                }],
            },
            &SuppliedAnswerOrigin::Inline,
        );
        let body = model.body();
        assert!(body.contains("Inline --answers:"));
        assert!(!body.contains("Answer file"));
        assert!(!body.contains("Collected answer"));
        assert!(!body.contains(['\x1b', '\u{202e}']));
    }
}
