//! A small native-control adapter. Validation and frozen definitions stay in the backend.

use std::cell::RefCell;
use std::io;
use std::rc::Rc;

use hydragen::diagnostic_text::display;
use hydragen::questions::{
    AnswerLocation, AnswerValidationError, PendingQuestion, PromptKind, QuestionError,
    QuestionFailure, QuestionIssue, QuestionPlan, SuppliedAnswers, decode_answer_json,
};
use serde_json::Value;

use crate::diagnostics::AddCommandError;
use crate::interaction::{AnswerAction, GuidedSession};

fn label(question: &PendingQuestion) -> String {
    display(question.title()).to_string()
}

fn prompt_label(question: &PendingQuestion) -> String {
    match question.prompt() {
        PromptKind::Integer | PromptKind::Number => format!("{} (JSON number)", label(question)),
        PromptKind::Json => format!("{} (JSON value)", label(question)),
        _ => label(question),
    }
}

fn value_label(value: &Value) -> String {
    match value {
        Value::String(text) if text.is_empty() => "\"\"".into(),
        Value::String(text) => display(text).to_string(),
        value => display(value).to_string(),
    }
}

fn attributed(question: &PendingQuestion, source: AnswerValidationError) -> io::Error {
    io::Error::other(AddCommandError::Questions(QuestionFailure {
        issues: vec![QuestionIssue {
            layer_name: question.layer_name.clone(),
            dependency: Some(question.dependency.clone()),
            answer_key: question.answer_key.as_str().to_owned(),
            question_id: Some(question.id.clone()),
            source_path: Some(question.source_path.clone()),
            origin: Some(question.origin.clone()),
            error: QuestionError::InvalidAnswer {
                location: AnswerLocation::Collected {
                    pointer: format!(
                        "/{}/{}",
                        question
                            .answer_key
                            .as_str()
                            .replace('~', "~0")
                            .replace('/', "~1"),
                        question.id.replace('~', "~0").replace('/', "~1")
                    ),
                },
                source,
            },
        }],
    }))
}

fn retry(question: &PendingQuestion, error: &impl std::fmt::Display) -> String {
    let message = format!("{}: {}", label(question), display(error));
    if question.optional()
        && !matches!(
            question.prompt(),
            PromptKind::Enum { .. } | PromptKind::Boolean
        )
    {
        format!("{message}, or clear the field and press Enter to skip.")
    } else {
        message
    }
}

fn rejection(question: &PendingQuestion, error: &AnswerValidationError) -> String {
    if matches!(error, AnswerValidationError::RequiredEmpty(_)) {
        format!(
            "{}: Enter a non-empty answer; this question is required.",
            label(question)
        )
    } else {
        retry(question, error)
    }
}

/// Cliclack text callbacks can only retry. Keep fatal validator failures out of
/// that channel and return them as soon as the submitted control returns.
#[derive(Clone, Default)]
struct Validation(Rc<RefCell<Option<io::Error>>>);

impl Validation {
    fn check(
        &self,
        question: &PendingQuestion,
        result: Result<(), AnswerValidationError>,
    ) -> Result<(), String> {
        match result {
            Ok(()) => Ok(()),
            Err(error) if error.is_retryable() => Err(rejection(question, &error)),
            Err(error) => {
                *self.0.borrow_mut() = Some(attributed(question, error));
                Ok(())
            }
        }
    }

    fn finish<T>(&self, result: io::Result<T>) -> io::Result<T> {
        match self.0.borrow_mut().take() {
            Some(error) => Err(error),
            None => result,
        }
    }
}

fn parse_text(question: &PendingQuestion, text: &str) -> Result<Value, String> {
    if matches!(question.prompt(), PromptKind::String) {
        Ok(Value::String(text.to_owned()))
    } else {
        decode_answer_json(text)
            .map_err(|error| retry(question, &format!("Enter one strict JSON value: {error}")))
    }
}

fn check_text(
    question: &PendingQuestion,
    text: &str,
    validation: &Validation,
) -> Result<(), String> {
    if text.is_empty() {
        if question.optional() {
            return Ok(());
        }
        // Input interpretation only: the backend owns required-value acceptance
        // and its retryable/fatal classification, including before JSON parsing.
        return validation.check(question, question.validate(&Value::String(String::new())));
    }
    let value = parse_text(question, text)?;
    validation.check(question, question.validate(&value))
}

fn accepted_text(question: &PendingQuestion, accepted: &str) -> io::Result<Option<Value>> {
    if question.optional() && accepted.is_empty() {
        return Ok(None);
    }
    let value = parse_text(question, accepted).map_err(io::Error::other)?;
    question
        .validate(&value)
        .map_err(|error| attributed(question, error))?;
    Ok(Some(value))
}

fn text(question: &PendingQuestion) -> io::Result<Option<Value>> {
    let validation = Validation::default();
    let callback = validation.clone();
    let frozen = question.clone();
    let mut input = cliclack::input(prompt_label(question))
        .required(false)
        .validate(move |text: &String| check_text(&frozen, text, &callback));
    if question.optional() {
        input = input.placeholder("Clear the field and press Enter to skip.");
    }
    let accepted: String = validation.finish(input.interact())?;
    accepted_text(question, &accepted)
}

/// Confirm has no native validation callback. Reopen that same native control
/// after supported guided rejection feedback, without storing rejected values.
fn boolean(
    question: &PendingQuestion,
    mut confirm: impl FnMut(bool) -> io::Result<bool>,
    mut reject: impl FnMut(&str) -> io::Result<()>,
) -> io::Result<Value> {
    let mut highlighted = false;
    loop {
        let value = confirm(highlighted)?;
        match question.validate(&Value::Bool(value)) {
            Ok(()) => return Ok(Value::Bool(value)),
            Err(error) if error.is_retryable() => {
                reject(&rejection(question, &error))?;
                highlighted = value;
            }
            Err(error) => return Err(attributed(question, error)),
        }
    }
}

fn selected_value(
    question: &PendingQuestion,
    values: &[Value],
    action: AnswerAction,
) -> Result<Option<Value>, AnswerValidationError> {
    match action {
        AnswerAction::Skip => Ok(None),
        AnswerAction::Value(index) => {
            let value = values[index].clone();
            question.validate(&value)?;
            Ok(Some(value))
        }
    }
}

fn optional_select(
    question: &PendingQuestion,
    values: &[Value],
    session: &GuidedSession,
) -> io::Result<Option<Value>> {
    let mut rows = values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            (
                value_label(value),
                String::new(),
                AnswerAction::Value(index),
            )
        })
        .collect::<Vec<_>>();
    rows.push(("Skip".into(), "Leave unanswered".into(), AnswerAction::Skip));
    session.answer_rows(rows.clone());
    optional_select_with(
        question,
        values,
        || {
            let mut select = cliclack::select(label(question))
                .initial_value(AnswerAction::Skip)
                .max_rows(7);
            for (label, hint, action) in &rows {
                select = select.item(*action, label, hint);
            }
            select.interact()
        },
        |message| cliclack::log::error(message),
    )
}

// Keep the native control and feedback fallible while allowing the retry boundary
// to be exercised without a second terminal reader or process-global I/O changes.
fn optional_select_with(
    question: &PendingQuestion,
    values: &[Value],
    mut select: impl FnMut() -> io::Result<AnswerAction>,
    mut reject: impl FnMut(&str) -> io::Result<()>,
) -> io::Result<Option<Value>> {
    loop {
        let action = select()?;
        match selected_value(question, values, action) {
            Ok(value) => return Ok(value),
            Err(error) if error.is_retryable() => reject(&rejection(question, &error))?,
            Err(error) => return Err(attributed(question, error)),
        }
    }
}

fn collect_question(
    question: &PendingQuestion,
    session: &GuidedSession,
) -> io::Result<Option<Value>> {
    let _scope = session.question(question, prompt_label(question));
    if let Some(description) = question
        .description()
        .filter(|text| !text.trim().is_empty())
    {
        cliclack::log::info(display(description))?;
    }
    match question.prompt() {
        PromptKind::Enum { values } if question.optional() => {
            optional_select(question, values, session)
        }
        PromptKind::Boolean if question.optional() => {
            optional_select(question, &[Value::Bool(false), Value::Bool(true)], session)
        }
        PromptKind::Enum { values } => {
            let mut select = cliclack::select(label(question))
                .initial_value(0usize)
                .max_rows(7);
            for (index, value) in values.iter().enumerate() {
                select = select.item(index, value_label(value), "");
            }
            let index = select.interact()?;
            let value = values[index].clone();
            question
                .validate(&value)
                .map_err(|error| attributed(question, error))?;
            Ok(Some(value))
        }
        PromptKind::Boolean => boolean(
            question,
            |initial| {
                cliclack::confirm(label(question))
                    .initial_value(initial)
                    .interact()
            },
            |message| cliclack::log::error(message),
        )
        .map(Some),
        _ => text(question),
    }
}

pub fn collect(
    questions: &QuestionPlan,
    session: &GuidedSession,
    plan: &hydragen::dependencies::AddPlan,
) -> io::Result<SuppliedAnswers> {
    let result = (|| {
        session.open_add(plan)?;
        let mut answers = SuppliedAnswers::empty();
        for question in questions.missing() {
            if let Some(value) = collect_question(question, session)? {
                answers
                    .insert(question, value)
                    .map_err(|error| attributed(question, error))?;
            }
        }
        Ok(answers)
    })();
    session.finish_add_input(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn question(schema: Value) -> PendingQuestion {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        let rules = root.path().join("rules");
        std::fs::create_dir(&app).unwrap();
        std::fs::create_dir(&rules).unwrap();
        std::fs::write(
            app.join("layer.json"),
            r#"{"name":"app","hydragen":"=0.0.1"}"#,
        )
        .unwrap();
        std::fs::write(
            rules.join("layer.json"),
            json!({"name":"rules","hydragen":concat!("=", env!("CARGO_PKG_VERSION")),"questions":{"q":schema}}).to_string(),
        )
        .unwrap();
        let plan = hydragen::dependencies::prepare_add(&app, &["../rules".into()]).unwrap();
        hydragen::questions::prepare_questions(&plan)
            .unwrap()
            .missing()[0]
            .clone()
    }

    #[test]
    fn native_control_kinds_follow_frozen_backend_classification_and_filtered_typed_values() {
        for (schema, expected) in [
            (
                json!({"type":"string","default":"not-inserted"}),
                PromptKind::String,
            ),
            (json!({"type":"boolean"}), PromptKind::Boolean),
            (json!({"type":"integer"}), PromptKind::Integer),
            (json!({"type":"number"}), PromptKind::Number),
            (json!({"type":["string","null"]}), PromptKind::Json),
            (json!({"type":"object"}), PromptKind::Json),
            (json!({"allOf":[{"type":"string"}]}), PromptKind::Json),
            (
                json!({"$defs":{"value":{"type":"integer"}},"$ref":"#/$defs/value"}),
                PromptKind::Json,
            ),
            (json!(true), PromptKind::Json),
        ] {
            assert_eq!(question(schema).prompt(), &expected);
        }
        let q =
            question(json!({"enum":["false",false,7,null,{"x":1},["x"]],"not":{"type":"number"}}));
        let PromptKind::Enum { values } = q.prompt() else {
            panic!("expected enum")
        };
        assert_eq!(
            values,
            &vec![
                json!("false"),
                json!(false),
                json!(null),
                json!({"x":1}),
                json!(["x"])
            ]
        );
        assert_eq!(value_label(&values[0]), value_label(&values[1]));
        assert_ne!(values[0], values[1]); // Display collisions cannot merge payloads.
        for value in values {
            assert!(q.validate(value).is_ok());
        }
    }

    #[test]
    fn text_preserves_raw_empty_and_json_looking_strings_but_json_inputs_are_strict() {
        let raw = question(json!({"type":"string"}));
        for text in ["", " false ", "\"quoted\"", "01", "配置", "\u{202e}"] {
            assert_eq!(parse_text(&raw, text).unwrap(), json!(text));
        }
        let number = question(json!({"type":"integer","minimum":2}));
        for text in ["01", "+1", "1 2", "NaN", ""] {
            assert!(parse_text(&number, text).is_err(), "{text}");
        }
        for text in ["1", "\"3\"", "false"] {
            let value = parse_text(&number, text).unwrap();
            assert!(number.validate(&value).is_err());
        }
        assert_eq!(parse_text(&number, "3").unwrap(), json!(3));
        let json_input = question(json!(true));
        assert!(parse_text(&json_input, r#"{"a":1,"\u0061":2}"#).is_err());
        for (text, value) in [
            ("null", json!(null)),
            ("false", json!(false)),
            ("0", json!(0)),
            ("\"\"", json!("")),
            ("[]", json!([])),
            ("{}", json!({})),
        ] {
            assert_eq!(parse_text(&json_input, text).unwrap(), value);
        }
    }

    #[test]
    fn boolean_confirm_rejects_disallowed_false_then_accepts_true_and_false_is_not_cancellation() {
        let q = question(json!({"type":"boolean","const":true}));
        let mut submissions = [false, true].into_iter();
        let mut highlighted = Vec::new();
        let mut rejections = Vec::new();
        let value = boolean(
            &q,
            |initial| {
                highlighted.push(initial);
                Ok(submissions.next().unwrap())
            },
            |message| {
                rejections.push(message.to_owned());
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(value, json!(true));
        assert_eq!(highlighted, [false, false]);
        assert_eq!(rejections.len(), 1);
        assert!(rejections[0].contains("q:"));
        let q = question(json!({"type":"boolean"}));
        let value = boolean(&q, |_| Ok(false), |_| panic!("false is a valid answer")).unwrap();
        assert_eq!(value, json!(false));
        let error =
            boolean(&q, |_| Err(io::ErrorKind::Interrupted.into()), |_| Ok(())).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::Interrupted);
        assert!(!crate::interaction::is_reported_cancellation(&error));
    }

    #[test]
    fn constraint_rejections_retry_but_resource_and_evaluation_failures_exit_the_callback() {
        let q = question(json!({"type":"string","minLength":2}));
        let validation = Validation::default();
        let rejected = q.validate(&json!(""));
        assert!(validation.check(&q, rejected).is_err());
        assert!(validation.finish(Ok("still editable")).is_ok());
        let Err(AnswerValidationError::Rejected(violation)) = q.validate(&json!("x")) else {
            panic!("expected a constraint rejection")
        };
        for error in [
            AnswerValidationError::Evaluation(violation),
            AnswerValidationError::Resource {
                path: "/value".into(),
                metric: "bytes",
                limit: 64,
                observed: 65,
            },
        ] {
            assert!(validation.check(&q, Err(error)).is_ok());
            let error = validation.finish(Ok("not accepted")).unwrap_err();
            let text = crate::diagnostics::error_message(&error);
            // Retain structured attribution rather than retry text or an opaque I/O cause.
            let inner = error
                .get_ref()
                .unwrap()
                .downcast_ref::<AddCommandError>()
                .unwrap();
            assert!(matches!(inner, AddCommandError::Questions(_)));
            assert!(inner.to_string().contains("question 'q'"));
            assert!(!text.contains("Input required"));
        }
    }

    #[test]
    fn labels_and_enum_values_are_display_safe_without_changing_the_frozen_payload() {
        let raw = "hostile\x1b[2J\n\u{202e}\\literal";
        let q = question(json!({"optional":true,"title":raw,"description":raw,"choices":[raw,""]}));
        let safe = label(&q);
        assert!(!safe.contains(['\x1b', '\n', '\u{202e}']));
        assert!(safe.contains(&display(raw).to_string()));
        let PromptKind::Enum { values } = q.prompt() else {
            panic!("expected enum")
        };
        assert_eq!(values[0], json!(raw));
        assert_eq!(value_label(&values[0]), display(raw).to_string());
        assert_eq!(value_label(&values[1]), "\"\"");
        let feedback = retry(&q, &raw);
        assert!(!feedback.contains(['\x1b', '\n', '\u{202e}']));
    }

    #[test]
    fn text_presence_precedes_parsing_and_optional_omission_is_not_a_value() {
        for schema in [
            json!({"type":"string"}),
            json!({"type":"integer"}),
            json!(true),
        ] {
            let q = question(schema);
            let error = check_text(&q, "", &Validation::default()).unwrap_err();
            assert!(error.contains("q: Enter a non-empty answer"), "{error}");
            assert!(!error.contains("strict JSON"), "{error}");
        }
        let required_json = question(json!(true));
        assert!(
            check_text(&required_json, "\"\"", &Validation::default())
                .unwrap_err()
                .contains("required")
        );
        for schema in [
            json!({"optional":true,"type":"string","minLength":2}),
            json!({"optional":true,"type":"number"}),
            json!({"optional":true}),
        ] {
            let q = question(schema);
            assert!(check_text(&q, "", &Validation::default()).is_ok());
            assert_eq!(accepted_text(&q, "").unwrap(), None);
        }
        let raw = question(json!({"optional":true,"type":"string"}));
        assert_eq!(accepted_text(&raw, "  ").unwrap(), Some(json!("  ")));
        let optional_json = question(json!({"optional":true}));
        for (text, value) in [
            ("\"\"", json!("")),
            ("false", json!(false)),
            ("0", json!(0)),
            ("null", json!(null)),
        ] {
            assert_eq!(accepted_text(&optional_json, text).unwrap(), Some(value));
        }
        let error = check_text(&optional_json, " ", &Validation::default()).unwrap_err();
        assert!(error.contains("or clear the field and press Enter to skip."));
    }

    #[test]
    fn optional_selector_actions_do_not_interpret_payload_words_or_falsy_values() {
        let q = question(json!({"optional":true,"enum":["Skip","Skipped","",false,0,null]}));
        let PromptKind::Enum { values } = q.prompt() else {
            panic!("enum")
        };
        assert_eq!(
            selected_value(&q, values, AnswerAction::Skip).unwrap(),
            None
        );
        for (index, value) in values.iter().enumerate() {
            assert_eq!(
                selected_value(&q, values, AnswerAction::Value(index)).unwrap(),
                Some(value.clone())
            );
        }
        let q = question(json!({"optional":true,"type":"boolean","const":true}));
        let values = [json!(false), json!(true)];
        assert!(
            selected_value(&q, &values, AnswerAction::Value(0))
                .unwrap_err()
                .is_retryable()
        );
        assert_eq!(
            selected_value(&q, &values, AnswerAction::Value(1)).unwrap(),
            Some(json!(true))
        );
    }

    #[test]
    fn optional_boolean_selector_retries_the_native_choice_then_accepts_or_skips() {
        let q = question(json!({"optional":true,"type":"boolean","const":true}));
        let values = [json!(false), json!(true)];
        for (last, expected) in [
            (AnswerAction::Value(1), Some(json!(true))),
            (AnswerAction::Skip, None),
        ] {
            let mut actions = [AnswerAction::Value(0), last].into_iter();
            let mut messages = Vec::new();
            let accepted = optional_select_with(
                &q,
                &values,
                || {
                    Ok(actions
                        .next()
                        .expect("only rejected values reopen the selector"))
                },
                |message| {
                    messages.push(message.to_owned());
                    Ok(())
                },
            )
            .unwrap();
            assert_eq!(accepted, expected);
            assert!(actions.next().is_none());
            assert_eq!(messages.len(), 1);
            assert_eq!(
                messages[0],
                rejection(&q, &q.validate(&json!(false)).unwrap_err())
            );
            assert!(!messages[0].contains("clear the field"));
        }
    }

    #[test]
    fn native_choice_and_rejection_delivery_errors_exit_without_consuming_another_answer() {
        use std::io::Write;

        let q = question(json!({"optional":true,"type":"boolean","const":true}));
        let values = [json!(false), json!(true)];
        let root = tempfile::tempdir().unwrap();
        let missing = root.path().join("missing");
        let source = std::fs::File::open(&missing).unwrap_err();
        let expected_kind = source.kind();
        let expected_code = source.raw_os_error();
        let error = optional_select_with(
            &q,
            &values,
            || Err(std::fs::File::open(&missing).unwrap_err()),
            |_| panic!("a failed native control must not reject a nonexistent answer"),
        )
        .unwrap_err();
        assert_eq!(error.kind(), expected_kind);
        assert_eq!(error.raw_os_error(), expected_code);

        let path = root.path().join("read-only-output");
        std::fs::write(&path, b"unchanged").unwrap();
        for optional in [false, true] {
            let mut output = std::fs::File::open(&path).unwrap();
            let mut calls = 0;
            let error = if optional {
                optional_select_with(
                    &q,
                    &values,
                    || {
                        calls += 1;
                        assert_eq!(calls, 1, "feedback failure must stop retries");
                        Ok(AnswerAction::Value(0))
                    },
                    |message| output.write_all(message.as_bytes()),
                )
                .unwrap_err()
            } else {
                boolean(
                    &q,
                    |initial| {
                        calls += 1;
                        assert_eq!(calls, 1, "feedback failure must stop retries");
                        assert!(!initial);
                        Ok(false)
                    },
                    |message| output.write_all(message.as_bytes()),
                )
                .unwrap_err()
            };
            assert!(error.raw_os_error().is_some(), "{error}");
            assert!(!crate::interaction::is_reported_cancellation(&error));
            assert_eq!(calls, 1);
            assert_eq!(std::fs::read(&path).unwrap(), b"unchanged");
        }
    }

    #[test]
    fn collected_text_failures_retain_source_attribution_and_actual_resource_limits() {
        let q = question(json!({"optional":true,"type":"string"}));
        let oversized = "a".repeat(hydragen::questions::schema::ANSWER_BYTES + 1);
        let validation = Validation::default();
        assert!(check_text(&q, &oversized, &validation).is_ok());
        let error = validation.finish(Ok("must not be accepted")).unwrap_err();
        let command = error
            .get_ref()
            .unwrap()
            .downcast_ref::<AddCommandError>()
            .unwrap();
        let AddCommandError::Questions(failure) = command else {
            panic!("expected attributed question failure")
        };
        let chained = std::error::Error::source(command)
            .unwrap()
            .downcast_ref::<QuestionFailure>()
            .unwrap();
        assert!(std::ptr::eq(chained, failure));
        assert_eq!(failure.issues.len(), 1);
        let issue = &failure.issues[0];
        assert_eq!(issue.layer_name, q.layer_name);
        assert_eq!(issue.dependency.as_ref(), Some(&q.dependency));
        assert_eq!(issue.answer_key, q.answer_key.as_str());
        assert_eq!(issue.question_id.as_deref(), Some(q.id.as_str()));
        assert_eq!(issue.source_path.as_ref(), Some(&q.source_path));
        let QuestionError::InvalidAnswer { location, source } = &issue.error else {
            panic!("expected invalid collected answer")
        };
        assert!(matches!(
            location,
            AnswerLocation::Collected { pointer } if pointer == "/..~1rules/q"
        ));
        let AnswerValidationError::Resource {
            path,
            metric,
            limit,
            observed,
        } = source
        else {
            panic!("expected the actual answer-byte resource failure")
        };
        assert_eq!(path, "");
        assert_eq!(*metric, "bytes");
        assert_eq!(*limit, hydragen::questions::schema::ANSWER_BYTES);
        assert!(*observed > *limit);
        assert_eq!(source, &q.validate(&Value::String(oversized)).unwrap_err());
        // The command formats contextual CLI guidance; the retained validation
        // source owns the low-level resource diagnostic.
        assert!(source.to_string().contains("answer bytes exceeds limit"));
        assert_eq!(
            crate::diagnostics::error_message(&error)
                .matches("No files were changed.")
                .count(),
            1
        );
        // Fatal callback state is consumed once, not leaked into the next input.
        let interrupted = validation
            .finish::<()>(Err(io::ErrorKind::Interrupted.into()))
            .unwrap_err();
        assert_eq!(interrupted.kind(), io::ErrorKind::Interrupted);

        let number = question(json!({"type":"integer","minimum":2}));
        let error = accepted_text(&number, "1").unwrap_err();
        assert!(error.get_ref().unwrap().is::<AddCommandError>());
        assert!(error.to_string().contains("question 'q'"));
        let syntax = accepted_text(&number, "01").unwrap_err();
        assert!(syntax.to_string().contains("Enter one strict JSON value"));
        assert!(!syntax.get_ref().unwrap().is::<AddCommandError>());
    }
}
