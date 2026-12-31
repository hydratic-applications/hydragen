//! Question/answer facts adapted to shared compact composition, never validation.

use hydragen::diagnostic_text::display;
use hydragen::questions::schema::{DefinitionError, DefinitionErrorKind};
use hydragen::questions::{
    AnswerFileError, AnswerLocation, AnswerValidationError, InlineAnswerError, QuestionError,
    QuestionFailure, QuestionIssue, SuppliedAnswerOrigin,
};

use crate::diagnostic_body::{Diagnostic, DiagnosticText as Text, Row, SourceGroup, SourceHeading};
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
            model
                .details
                .field("Conflicting field:", display(canonical_path).to_string());
            Text::prose("Give both reported fields the same value, or keep only one spelling.")
        }
        DefinitionErrorKind::InvalidSchema => {
            Text::prose("Correct the source question's JSON Schema at the reported location.")
        }
        DefinitionErrorKind::UnsupportedProfile => Text::prose(
            "Change the source question's schema to use only the supported dialect and references described by the reported constraint. Hydragen does not download schema resources.",
        ),
        DefinitionErrorKind::Resource { limit, observed } => {
            model.details.rows(vec![
                Row::field("Limit:", limit.to_string()),
                Row::field("Observed:", format!("{observed}.")),
            ]);
            Text::prose(
                "Simplify the source question's schema to stay within the reported resource limit.",
            )
        }
        DefinitionErrorKind::Setup => Text::prose(
            "Report this internal question-validator error; changing valid answers will not resolve it.",
        ),
    });
}

pub(super) fn file_in(error: &AnswerFileError, paths: &PathContext) -> Diagnostic {
    let mut model = match error {
        AnswerFileError::Read { path, source } => {
            let mut model =
                super::operations::io_failure_in("read answer file", path, source, paths);
            if source.kind() == std::io::ErrorKind::InvalidData {
                model.correction = Some(Text::prose("Save the answer file as UTF-8 strict JSON."));
            }
            model
        }
        AnswerFileError::Decode { path, message } => {
            let mut model = Diagnostic::new(
                Text::prose("Could not decode strict-JSON answer file '")
                    .then_literal(paths.path(path, PathRole::FileSystem))
                    .then_prose("'."),
            );
            model
                .details
                .field("Details:", display(message).to_string());
            model.correction = Some(Text::prose(
                "Correct the reported JSON decoding error; the answer file must use strict JSON.",
            ));
            model
        }
        AnswerFileError::Shape { path, source } => {
            let mut model = Diagnostic::new(
                Text::prose("Invalid answer map in '")
                    .then_literal(paths.path(path, PathRole::FileSystem))
                    .then_prose("'."),
            );
            super::content::schema_details(source, &mut model);
            if !matches!(
                source,
                hydragen::layer_manifest::schema::Error::Setup { .. }
            ) {
                model.correction = Some(
                    answer_map_tip().then_prose(" Correct the reported field in the answer file."),
                );
            } else {
                model.summary = Text::prose("Internal layer manifest schema error.");
                model.details.prepend_field(
                    "Answer file:",
                    format!("'{}'", paths.path(path, PathRole::FileSystem)),
                );
            }
            model
        }
    };
    model.state = Some(Text::prose("No files were changed."));
    model
}

pub(super) fn inline(error: &InlineAnswerError) -> Diagnostic {
    let mut model = match error {
        InlineAnswerError::Decode { message } => {
            let mut model = Diagnostic::new(
                Text::prose("Could not decode inline strict JSON in '")
                    .then_literal("--answers")
                    .then_prose("'."),
            );
            model
                .details
                .field("Details:", display(message).to_string());
            model.correction = Some(
                Text::prose("Correct the reported JSON decoding error in ")
                    .then_literal("--answers VALUE")
                    .then_prose(
                        "; inline input must use strict JSON and never falls back to a file.",
                    ),
            );
            model
        }
        InlineAnswerError::Shape { source } => {
            let mut model = Diagnostic::new(
                Text::prose("Invalid inline answer map in '")
                    .then_literal("--answers")
                    .then_prose("'."),
            );
            super::content::schema_details(source, &mut model);
            if matches!(
                source.as_ref(),
                hydragen::layer_manifest::schema::Error::Setup { .. }
            ) {
                model.summary = Text::prose("Internal layer manifest schema error.");
                model.details.prepend_field(
                    "Input:",
                    Text::prose("inline '")
                        .then_literal("--answers")
                        .then_prose("' object."),
                );
            } else {
                model.correction = Some(
                    answer_map_tip()
                        .then_prose(" Correct the reported field in ")
                        .then_literal("--answers VALUE")
                        .then_prose("."),
                );
            }
            model
        }
    };
    model.state = Some(Text::prose("No files were changed."));
    model
}

fn answer_map_tip() -> Text {
    Text::prose("Use a JSON object whose outer keys identify the requested dependencies and whose values map question IDs to answers, without an '")
        .then_literal("answers").then_prose("' wrapper. ")
        .then(answer_key_tip())
}

fn answer_key_tip() -> Text {
    Text::prose("For a local dependency already listed in ")
        .then_literal("dependencies")
        .then_prose(" in the destination layer manifest, use that entry unchanged, even when requesting it through another path. For a new local dependency, use the first path supplied for that source, unchanged; later paths to the same source do not change the key. For a published dependency, use its layer name without the version.")
}

fn location(location: &AnswerLocation, paths: &PathContext) -> Row {
    match location {
        AnswerLocation::Saved { path, pointer } => Row::field(
            "Saved answer:",
            Text::prose("'")
                .then_literal(paths.path(path, PathRole::FileSystem))
                .then_prose("' at ")
                .then_literal(display(pointer).to_string()),
        ),
        AnswerLocation::File { path, pointer } => Row::field(
            "Answer file:",
            Text::prose("'")
                .then_literal(paths.path(path, PathRole::FileSystem))
                .then_prose("' at ")
                .then_literal(display(pointer).to_string()),
        ),
        AnswerLocation::Definition { path, pointer } => Row::field(
            "Question definition:",
            Text::prose("'")
                .then_literal(paths.path(path, PathRole::FileSystem))
                .then_prose("' at ")
                .then_literal(display(pointer).to_string()),
        ),
        AnswerLocation::Collected { pointer } => {
            Row::field("Collected answer:", display(pointer).to_string())
        }
        AnswerLocation::Inline { pointer } => {
            Row::field("Inline --answers:", display(pointer).to_string())
        }
    }
}

fn identity(issue: &QuestionIssue) -> Text {
    if matches!(issue.error, QuestionError::UnknownAnswerKey { .. }) {
        return Text::prose("answer key '")
            .then_literal(display(&issue.answer_key).to_string())
            .then_prose("'");
    }
    let label = issue.dependency.as_ref().map_or_else(
        || display(&issue.layer_name).to_string(),
        crate::presentation::declared_dependency_label,
    );
    match &issue.question_id {
        Some(id) => Text::prose("layer '")
            .then_literal(label)
            .then_prose("', question '")
            .then_literal(display(id).to_string())
            .then_prose("'"),
        None => Text::prose("layer '").then_literal(label).then_prose("'"),
    }
}

fn issue(issue: &QuestionIssue, origin: &SuppliedAnswerOrigin, paths: &PathContext) -> Diagnostic {
    let identity = identity(issue);
    let supplied = match origin {
        SuppliedAnswerOrigin::Inline => Text::prose("Inline ").then_literal("--answers"),
        SuppliedAnswerOrigin::File(_) => Text::prose("Answer file"),
        SuppliedAnswerOrigin::Collected => Text::prose("Supplied answers"),
    };
    let mut model = Diagnostic::new(match &issue.error {
        QuestionError::InvalidAnswer {
            source: AnswerValidationError::RequiredEmpty(_),
            ..
        } => Text::prose("Required answer is empty for ")
            .then(identity.clone())
            .then_prose("."),
        QuestionError::InvalidAnswer {
            source: AnswerValidationError::Rejected(_),
            ..
        } => Text::prose("Invalid answer for ")
            .then(identity.clone())
            .then_prose("."),
        QuestionError::InvalidAnswer {
            source: AnswerValidationError::Resource { .. },
            ..
        } => Text::prose("Answer resource limit exceeded for ")
            .then(identity.clone())
            .then_prose("."),
        QuestionError::InvalidAnswer {
            source: AnswerValidationError::Evaluation(_),
            ..
        } => Text::prose("Could not evaluate the answer for ")
            .then(identity.clone())
            .then_prose("."),
        QuestionError::Conflict { .. } => Text::prose("Conflicting answers for ")
            .then(identity.clone())
            .then_prose("."),
        QuestionError::UnknownAnswerKey { .. } => supplied
            .clone()
            .then_prose(" names an unrequested ")
            .then(identity.clone())
            .then_prose("."),
        QuestionError::UnknownQuestion { .. } => supplied
            .clone()
            .then_prose(" names an undefined question for ")
            .then(identity.clone())
            .then_prose("."),
        QuestionError::Missing => Text::prose("Missing answer for ")
            .then(identity.clone())
            .then_prose("."),
        QuestionError::Unanswerable { .. } => Text::prose("No valid answer for ")
            .then(identity.clone())
            .then_prose("."),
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
                    Text::prose("Correct the recorded required answer so it is not the empty string. Add does not replace saved answers, even with ")
                        .then_literal("--answers").then_prose("."),
                (_, AnswerValidationError::RequiredEmpty(_)) =>
                    Text::prose("Provide an answer that is not the empty string; required answers cannot be omitted."),
                (_, AnswerValidationError::Evaluation(_)) =>
                    Text::prose("Inspect the source question's schema and the reported evaluation failure. The validator could not evaluate the answer; changing the answer alone may not resolve it."),
                (AnswerLocation::Saved { .. }, AnswerValidationError::Resource { .. }) =>
                    Text::prose("Reduce the recorded answer to fit the reported resource limit without changing its intended meaning. Add does not replace saved answers, even with ")
                        .then_literal("--answers").then_prose("."),
                (AnswerLocation::Saved { .. }, _) =>
                    Text::prose("Correct the recorded answer or source question's schema. Add does not replace saved answers, even with ")
                        .then_literal("--answers").then_prose("."),
                (_, AnswerValidationError::Resource { .. }) =>
                    Text::prose("Reduce the answer to fit the reported resource limit without changing its intended meaning."),
                _ => Text::prose("Correct the answer to meet the reported rule in the source question's schema."),
            });
        }
        QuestionError::Conflict { saved, supplied } => {
            model
                .details
                .rows(vec![location(saved, paths), location(supplied, paths)]);
            model.correction = Some(Text::prose(
                "Supply the recorded value or omit that supplied entry; add does not replace saved answers.",
            ));
        }
        QuestionError::UnknownAnswerKey { location: at } => {
            model.details.row(location(at, paths));
            model.correction = Some(Text::prose("Remove this supplied group, or use the answer key for a dependency explicitly requested in this command. ")
                .then(answer_key_tip()));
        }
        QuestionError::UnknownQuestion { location: at } => {
            model.details.row(location(at, paths));
            model.correction = Some(
                Text::prose(
                    "Remove this supplied question ID, or replace it with an ID declared in ",
                )
                .then_literal("questions")
                .then_prose(" in the requested source's layer manifest."),
            );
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
                SuppliedAnswerOrigin::File(_) => Text::prose("Complete the strict-JSON map supplied with ")
                    .then_literal("--answers VALUE")
                    .then_prose(". File input never falls back to questions; saved valid answers are reused."),
                SuppliedAnswerOrigin::Inline => Text::prose("Complete the inline object supplied with ")
                    .then_literal("--answers VALUE")
                    .then_prose(". Inline input never falls back to files or questions; saved valid answers are reused."),
                SuppliedAnswerOrigin::Collected => Text::prose("Run without ")
                    .then_literal("--non-interactive")
                    .then_prose(" or CI in a terminal with all three standard streams attached, or supply a complete strict-JSON map with ")
                    .then_literal("--answers VALUE").then_prose("."),
            });
        }
        QuestionError::Unanswerable { reason } => {
            model
                .details
                .field("Reason:", format!("{}.", display(reason)));
            model.correction = Some(Text::prose(
                "Correct the source question's schema so it allows an answer.",
            ));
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
        let mut model = Diagnostic::new(Text::prose(format!(
            "Dependency checks failed ({} errors).",
            failure.issues.len()
        )));
        for problem in &failure.issues {
            let content = issue(problem, origin, paths);
            model.groups.push(SourceGroup {
                label: SourceHeading::new("Source", Some(identity(problem).to_string())),
                summary: content.summary,
                details: content.details,
                correction: content.correction,
            });
        }
        model
    };
    model.state = Some(Text::prose("No files were changed."));
    model
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dependency(reference: &str, name: &str) -> hydragen::dependencies::DeclaredDependency {
        hydragen::dependencies::DeclaredDependency {
            reference: reference.into(),
            name: name.into(),
            source: hydragen::dependencies::DependencySource::Local {
                directory: "/source".into(),
            },
            origin: hydragen::dependencies::SourceOrigin::Current,
        }
    }

    fn assert_local_answer_key_recovery(existing: bool) {
        use hydragen::dependencies::prepare_add;
        use hydragen::questions::{decode_inline_answers, prepare_questions};

        let root = tempfile::tempdir().unwrap();
        // Windows cannot create control-containing filenames. Keep a spaced
        // source there; hostile supplied keys below still exercise escaping.
        let source_name = if cfg!(windows) {
            "rules space"
        } else {
            "rules space\x1b[2J\n"
        };
        let source = root.path().join(source_name);
        std::fs::create_dir(&source).unwrap();
        std::fs::write(
            source.join("layer.json"),
            r#"{"name":"rules","hydragen":"=0.0.1","questions":{"q":{"type":"string"}}}"#,
        )
        .unwrap();
        let stored = format!("./{source_name}");
        let alias = format!("{stored}/.");
        let document = if existing {
            serde_json::json!({"name":"app","hydragen":concat!("=", env!("CARGO_PKG_VERSION")),"dependencies":[stored.clone()]})
        } else {
            serde_json::json!({"name":"app","hydragen":concat!("=", env!("CARGO_PKG_VERSION"))})
        };
        let path = root.path().join("layer.json");
        let original = document.to_string();
        std::fs::write(&path, &original).unwrap();
        let plan = prepare_add(root.path(), &[alias.clone(), stored.clone()]).unwrap();
        let expected = if existing { &stored } else { &alias };
        assert_eq!(plan.requested_sources().len(), 1);
        assert_eq!(
            plan.requested_sources()[0].answer_key.as_str(),
            expected.as_str()
        );
        let questions = prepare_questions(&plan).unwrap();
        assert_eq!(
            questions.missing()[0].answer_key.as_str(),
            expected.as_str()
        );

        let rejected = "./unrequested key\x1b[2J\n";
        let supplied =
            decode_inline_answers(&serde_json::json!({rejected: {"q":"value"}}).to_string())
                .unwrap();
        let problem = questions.complete(&supplied).unwrap_err();
        assert_eq!(problem.issues.len(), 2);
        assert!(matches!(
            problem.issues[0].error,
            QuestionError::UnknownAnswerKey { .. }
        ));
        assert_eq!(problem.issues[0].answer_key, rejected);
        assert!(matches!(problem.issues[1].error, QuestionError::Missing));
        assert_eq!(&problem.issues[1].answer_key, expected);
        assert!(problem.issues[0].dependency.is_none());
        assert_eq!(
            problem.issues[1].dependency.as_ref(),
            Some(&plan.requested_sources()[0].dependency)
        );
        assert_eq!(questions.missing()[0].dependency.reference, *expected);
        let model = input_failure(&problem, supplied.origin());
        let body = model.body();
        let dependency = crate::presentation::dependency_label(expected, Some("rules"));
        assert!(
            body.contains(&format!("layer '{dependency}', question 'q'")),
            "{body}"
        );
        for width in [40, 80] {
            for decorated in [false, true] {
                let rendered = model.render_at_width(
                    crate::presentation::Presentation {
                        decorated,
                        basic: false,
                    },
                    width,
                );
                assert!(rendered.contains(&dependency), "{rendered:?}");
                assert!(
                    rendered.contains(&display(rejected).to_string()),
                    "{rendered:?}"
                );
                assert!(!rendered.contains("\x1b[2J"));
            }
        }
        assert!(
            body.contains(&format!("Answer key: '{}'", display(expected))),
            "{body}"
        );
        assert!(
            body.contains(&format!("answer key '{}'", display(rejected))),
            "{body}"
        );
        assert!(!body.contains('\x1b'));
        assert!(body.contains("already listed in dependencies in the destination layer manifest"));
        assert!(
            body.contains("use that entry unchanged, even when requesting it through another path")
        );
        assert!(body.contains(
            "For a new local dependency, use the first path supplied for that source, unchanged"
        ));
        assert!(body.contains("later paths to the same source do not change the key"));
        assert!(!body.contains("copy its unchanged path from dependencies"));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
        assert_eq!(body.matches("No files were changed.").count(), 1);
        if !existing {
            assert!(document.get("dependencies").is_none());
        }

        // Shape failures carry no requested-source keys; their recovery must
        // explain both cases rather than invent an expected key or a declaration.
        let shape = inline(&decode_inline_answers("[]").unwrap_err()).body();
        assert!(shape.contains(&answer_key_tip().to_string()));
        assert!(!shape.contains("copy its unchanged path from dependencies"));
    }

    #[test]
    fn new_local_answer_key_recovery_does_not_assume_a_written_dependency() {
        assert_local_answer_key_recovery(false);
    }

    #[test]
    fn existing_local_alias_recovery_preserves_original_stored_answer_key() {
        assert_local_answer_key_recovery(true);
    }

    #[test]
    fn questionless_requested_sources_keep_retained_identity_for_unknown_question_ids() {
        use hydragen::dependencies::prepare_add;
        use hydragen::questions::{decode_inline_answers, prepare_questions};
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("shared ui")).unwrap();
        std::fs::write(
            root.path().join("shared ui/layer.json"),
            r#"{"name":"design-system","hydragen":"=0.0.1"}"#,
        )
        .unwrap();
        std::fs::write(
            root.path().join("layer.json"),
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["./shared ui"]}"#,
        )
        .unwrap();
        let plan = prepare_add(root.path(), &["./shared ui/.".into()]).unwrap();
        let questions = prepare_questions(&plan).unwrap();
        assert!(questions.missing().is_empty());
        let supplied =
            decode_inline_answers(r#"{"./shared ui":{"unknown":true},"unrequested":{}}"#).unwrap();
        let failure = questions.complete(&supplied).unwrap_err();
        assert_eq!(failure.issues.len(), 2);
        let known = &failure.issues[0];
        assert_eq!(known.layer_name, "design-system");
        assert_eq!(known.answer_key, "./shared ui");
        assert_eq!(
            known.dependency.as_ref(),
            Some(&plan.requested_sources()[0].dependency)
        );
        assert!(known.source_path.is_none());
        assert!(known.origin.is_none());
        let unknown = &failure.issues[1];
        assert!(unknown.dependency.is_none());
        assert!(unknown.layer_name.is_empty());
        let body = input_failure(&failure, supplied.origin()).body();
        assert!(
            body.contains("layer './shared ui (design-system)', question 'unknown'"),
            "{body}"
        );
        assert!(body.contains("answer key 'unrequested'"), "{body}");
        assert!(!body.contains("unrequested ("), "{body}");
    }

    #[test]
    fn answer_file_prose_wraps_while_path_and_command_stay_atomic() {
        let path = std::path::PathBuf::from("a directory with spaces/answers.json");
        let model = file_in(
            &AnswerFileError::Decode {
                path,
                message: "opaque decoder details with internal spaces".into(),
            },
            &PathContext::default(),
        );
        let canonical = model.body();
        let output = model.render_at_width(
            crate::presentation::Presentation {
                decorated: false,
                basic: false,
            },
            40,
        );
        assert!(output.contains("'a directory with spaces/answers.json'"));
        assert!(output.contains("Details: opaque decoder details with internal spaces"));
        assert!(output.contains("\n       "));
        assert_eq!(model.body(), canonical);
        let inline_model = inline(&InlineAnswerError::Decode {
            message: "invalid JSON".into(),
        });
        assert!(
            inline_model
                .render_at_width(
                    crate::presentation::Presentation {
                        decorated: false,
                        basic: false,
                    },
                    20
                )
                .contains("--answers VALUE")
        );
    }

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
                dependency: Some(dependency("../rules", "rules")),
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
                    dependency: Some(dependency("./source", "@scope/rules~test")),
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
        assert!(body.starts_with("Missing answer for layer './source (@scope/rules~test)'."));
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
                    dependency: Some(dependency("../rules", "rules")),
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
            assert!(
                model
                    .summary
                    .to_string()
                    .contains("Required answer is empty")
            );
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
                        .as_ref()
                        .unwrap()
                        .to_string()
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
                dependency: Some(dependency("../rules", "rules")),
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
        assert!(model.summary.to_string().contains("'--answers'"));
        assert!(model.body().contains(&display(raw).to_string()));
        assert!(!model.body().contains(['\x1b', '\u{202e}']));
        let model = input_failure(
            &QuestionFailure {
                issues: vec![QuestionIssue {
                    layer_name: "rules".into(),
                    dependency: Some(dependency("../rules", "rules")),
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
