//! Direct, frozen answer planning. This module never prompts, stages, or writes.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::Value;

use crate::dependencies::{AddPlan, DeclaredDependency, SourceOrigin};
use crate::layer_manifest::{decode_json_value, schema as maintained};

pub mod schema;
pub use schema::{AnswerValidationError, DefinitionError, QuestionSchema};

pub type AnswerMap = BTreeMap<String, BTreeMap<String, Value>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnswerLocation {
    Saved { path: PathBuf, pointer: String },
    File { path: PathBuf, pointer: String },
    Inline { pointer: String },
    Collected { pointer: String },
    Definition { path: PathBuf, pointer: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SuppliedAnswerOrigin {
    Collected,
    File(PathBuf),
    Inline,
}

#[derive(Debug)]
pub enum InlineAnswerError {
    Decode { message: String },
    Shape { source: Box<maintained::Error> },
}

impl fmt::Display for InlineAnswerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode { message } => write!(
                f,
                "Invalid inline JSON in '--answers': {}",
                crate::diagnostic_text::display(message)
            ),
            Self::Shape { source } => {
                write!(f, "Invalid inline answer map in '--answers': {source}")
            }
        }
    }
}

impl std::error::Error for InlineAnswerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Shape { source } => Some(source.as_ref()),
            Self::Decode { .. } => None,
        }
    }
}

#[derive(Debug)]
pub enum AnswerArgumentError {
    File(Box<AnswerFileError>),
    Inline(Box<InlineAnswerError>),
}

impl fmt::Display for AnswerArgumentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(error) => error.fmt(f),
            Self::Inline(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for AnswerArgumentError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(match self {
            Self::File(error) => error.as_ref(),
            Self::Inline(error) => error.as_ref(),
        })
    }
}

/// Interpret the native argument without probing the filesystem or changing its
/// spelling. Only leading JSON whitespace participates in inline detection;
/// the shared decoder receives the original text, including that whitespace.
pub fn decode_answer_argument(
    invocation: &Path,
    argument: &Path,
) -> Result<SuppliedAnswers, AnswerArgumentError> {
    if let Some(text) = argument.as_os_str().to_str()
        && text
            .trim_start_matches([' ', '\t', '\r', '\n'])
            .starts_with('{')
    {
        return decode_inline_answers(text)
            .map_err(|error| AnswerArgumentError::Inline(Box::new(error)));
    }
    decode_answer_file(invocation, argument)
        .map_err(|error| AnswerArgumentError::File(Box::new(error)))
}

pub fn decode_inline_answers(text: &str) -> Result<SuppliedAnswers, InlineAnswerError> {
    let value = decode_json_value(text).map_err(|message| InlineAnswerError::Decode { message })?;
    SuppliedAnswers::from_origin(value, SuppliedAnswerOrigin::Inline).map_err(|source| {
        InlineAnswerError::Shape {
            source: Box::new(source),
        }
    })
}

#[derive(Debug)]
pub enum AnswerFileError {
    Read {
        path: PathBuf,
        source: io::Error,
    },
    Decode {
        path: PathBuf,
        message: String,
    },
    Shape {
        path: PathBuf,
        source: maintained::Error,
    },
}
impl fmt::Display for AnswerFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => write!(
                f,
                "Could not read answers '{}': {}",
                crate::diagnostic_text::display(path.display()),
                crate::diagnostic_text::display(source)
            ),
            Self::Decode { path, message } => write!(
                f,
                "Invalid JSON answers '{}': {}",
                crate::diagnostic_text::display(path.display()),
                crate::diagnostic_text::display(message)
            ),
            Self::Shape { path, source } => write!(
                f,
                "Invalid answer map '{}': {source}",
                crate::diagnostic_text::display(path.display())
            ),
        }
    }
}
impl std::error::Error for AnswerFileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read { source, .. } => Some(source),
            Self::Shape { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// The file spelling is retained for diagnostics; the caller supplies invocation
/// cwd explicitly, never the discovered layer manifest's directory.
pub fn decode_answer_file(
    invocation: &Path,
    path: &Path,
) -> Result<SuppliedAnswers, AnswerFileError> {
    let resolved = invocation.join(path);
    let text = fs::read_to_string(&resolved).map_err(|source| AnswerFileError::Read {
        path: resolved.clone(),
        source,
    })?;
    let value = decode_json_value(&text).map_err(|message| AnswerFileError::Decode {
        path: resolved.clone(),
        message,
    })?;
    SuppliedAnswers::from_value(value, Some(resolved))
}

/// Decode generic/numeric prompt JSON with the exact recursive duplicate guard.
pub fn decode_answer_json(text: &str) -> Result<Value, String> {
    decode_json_value(text)
}

#[derive(Clone, Debug)]
pub struct SuppliedAnswers {
    values: AnswerMap,
    origin: SuppliedAnswerOrigin,
}
impl SuppliedAnswers {
    pub fn empty() -> Self {
        Self {
            values: BTreeMap::new(),
            origin: SuppliedAnswerOrigin::Collected,
        }
    }
    pub fn from_value(value: Value, file: Option<PathBuf>) -> Result<Self, AnswerFileError> {
        let origin = file
            .as_ref()
            .map_or(SuppliedAnswerOrigin::Collected, |path| {
                SuppliedAnswerOrigin::File(path.clone())
            });
        Self::from_origin(value, origin).map_err(|source| AnswerFileError::Shape {
            path: file.unwrap_or_else(|| PathBuf::from("<collected answers>")),
            source,
        })
    }
    fn from_origin(value: Value, origin: SuppliedAnswerOrigin) -> Result<Self, maintained::Error> {
        maintained::validate_definition("answers", &value)?;
        // The maintained definition already establishes these exact map shapes.
        let values = serde_json::from_value(value).expect("validated answer map");
        Ok(Self { values, origin })
    }
    pub fn origin(&self) -> &SuppliedAnswerOrigin {
        &self.origin
    }
    pub fn values(&self) -> &AnswerMap {
        &self.values
    }
    pub fn insert(
        &mut self,
        question: &PendingQuestion,
        value: Value,
    ) -> Result<(), AnswerValidationError> {
        question.validate(&value)?;
        self.values
            .entry(question.answer_key.as_str().to_owned())
            .or_default()
            .insert(question.id.clone(), value);
        Ok(())
    }
    fn location(&self, layer: &str, id: &str) -> AnswerLocation {
        let pointer = if id.is_empty() {
            format!("/{}", schema::escape(layer))
        } else {
            format!("/{}/{}", schema::escape(layer), schema::escape(id))
        };
        match &self.origin {
            SuppliedAnswerOrigin::File(path) => AnswerLocation::File {
                path: path.clone(),
                pointer,
            },
            SuppliedAnswerOrigin::Collected => AnswerLocation::Collected { pointer },
            SuppliedAnswerOrigin::Inline => AnswerLocation::Inline { pointer },
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PromptKind {
    Enum { values: Vec<Value> },
    String,
    Boolean,
    Integer,
    Number,
    Json,
}

#[derive(Clone, Debug)]
pub struct PendingQuestion {
    pub layer_name: String,
    /// Retained raw declaration facts for presentation, not answer association.
    pub dependency: DeclaredDependency,
    /// Exact effective declaration identity; never used as the prompt's layer label.
    pub answer_key: maintained::AnswerKey,
    pub id: String,
    pub source_path: PathBuf,
    pub origin: SourceOrigin,
    schema: Arc<QuestionSchema>,
    prompt: PromptKind,
}
impl PendingQuestion {
    pub fn optional(&self) -> bool {
        self.schema.optional()
    }
    pub fn schema(&self) -> &QuestionSchema {
        &self.schema
    }
    pub fn prompt(&self) -> &PromptKind {
        &self.prompt
    }
    pub fn title(&self) -> &str {
        self.schema
            .title()
            .filter(|t| !t.trim().is_empty())
            .unwrap_or(&self.id)
    }
    pub fn description(&self) -> Option<&str> {
        self.schema.description()
    }
    pub fn validate(&self, value: &Value) -> Result<(), AnswerValidationError> {
        self.schema.validate(value)
    }
}

#[derive(Debug)]
pub enum QuestionError {
    InvalidAnswer {
        location: AnswerLocation,
        source: AnswerValidationError,
    },
    Conflict {
        saved: AnswerLocation,
        supplied: AnswerLocation,
    },
    UnknownAnswerKey {
        location: AnswerLocation,
    },
    UnknownQuestion {
        location: AnswerLocation,
    },
    Missing,
    Unanswerable {
        reason: &'static str,
    },
}

#[derive(Debug)]
pub struct QuestionIssue {
    pub layer_name: String,
    /// Known requested declaration; absent for an unrecognised supplied answer key.
    pub dependency: Option<DeclaredDependency>,
    pub answer_key: String,
    pub question_id: Option<String>,
    pub source_path: Option<PathBuf>,
    pub origin: Option<SourceOrigin>,
    pub error: QuestionError,
}
#[derive(Debug)]
pub struct QuestionFailure {
    pub issues: Vec<QuestionIssue>,
}
impl fmt::Display for QuestionFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Question preparation failed ({} issue(s))",
            self.issues.len()
        )
    }
}
impl std::error::Error for QuestionFailure {}

#[derive(Debug)]
struct KnownQuestion {
    question: PendingQuestion,
    saved: Option<Value>,
}

#[derive(Debug)]
pub struct QuestionPlan {
    current_path: PathBuf,
    layers: BTreeMap<maintained::AnswerKey, DeclaredDependency>,
    all: Vec<KnownQuestion>,
    missing: Vec<PendingQuestion>,
}

fn issue(question: &PendingQuestion, error: QuestionError) -> QuestionIssue {
    QuestionIssue {
        layer_name: question.layer_name.clone(),
        dependency: Some(question.dependency.clone()),
        answer_key: question.answer_key.as_str().to_owned(),
        question_id: Some(question.id.clone()),
        source_path: Some(question.source_path.clone()),
        origin: Some(question.origin.clone()),
        error,
    }
}

fn prompt_kind(question: &PendingQuestion) -> Result<PromptKind, Box<QuestionError>> {
    let schema = question.schema();
    if schema.canonical() == &Value::Bool(false) {
        return Err(Box::new(QuestionError::Unanswerable {
            reason: "The declared false schema accepts no answer",
        }));
    }
    if let Some(values) = schema.canonical().get("enum").and_then(Value::as_array) {
        let mut accepted = Vec::new();
        for (index, value) in values.iter().enumerate() {
            match schema.validate(value) {
                Ok(()) => accepted.push(value.clone()),
                Err(e) if e.is_retryable() => {}
                Err(source) => {
                    return Err(Box::new(QuestionError::InvalidAnswer {
                        location: AnswerLocation::Definition {
                            path: question.source_path.clone(),
                            pointer: format!(
                                "/questions/{}{}/{index}",
                                schema::escape(&question.id),
                                schema.authored_path("/enum")
                            ),
                        },
                        source,
                    }));
                }
            }
        }
        if accepted.is_empty() && !question.optional() {
            return Err(Box::new(QuestionError::Unanswerable {
                reason: "No enum member satisfies the complete schema",
            }));
        }
        return Ok(PromptKind::Enum { values: accepted });
    }
    Ok(
        match schema.canonical().get("type").and_then(Value::as_str) {
            Some("string") => PromptKind::String,
            Some("boolean") => PromptKind::Boolean,
            Some("integer") => PromptKind::Integer,
            Some("number") => PromptKind::Number,
            _ => PromptKind::Json,
        },
    )
}

pub fn prepare_questions(plan: &AddPlan) -> Result<QuestionPlan, QuestionFailure> {
    let mut all = Vec::new();
    let mut missing = Vec::new();
    let mut issues = Vec::new();
    let mut layers = BTreeMap::new();
    for requested in plan.requested_sources() {
        let name = &requested.dependency.name;
        let key = &requested.answer_key;
        layers.insert(key.clone(), requested.dependency.clone());
        for (id, schema) in &requested.layer.questions {
            let mut question = PendingQuestion {
                layer_name: name.clone(),
                dependency: requested.dependency.clone(),
                answer_key: key.clone(),
                id: id.clone(),
                source_path: requested.layer.path.clone(),
                origin: requested.argument_origin.clone(),
                schema: Arc::clone(schema),
                prompt: PromptKind::Json,
            };
            let saved = plan
                .current()
                .document
                .get("answers")
                .and_then(|v| v.get(key.as_str()))
                .and_then(|v| v.get(id))
                .cloned();
            if let Some(value) = &saved {
                if let Err(source) = question.validate(value) {
                    issues.push(issue(
                        &question,
                        QuestionError::InvalidAnswer {
                            location: saved_location(&plan.current().path, key.as_str(), id),
                            source,
                        },
                    ));
                }
            } else {
                match prompt_kind(&question) {
                    Ok(kind) => question.prompt = kind,
                    Err(error) => issues.push(issue(&question, *error)),
                }
                missing.push(question.clone());
            }
            all.push(KnownQuestion { question, saved });
        }
    }
    if !issues.is_empty() {
        return Err(QuestionFailure { issues });
    }
    Ok(QuestionPlan {
        current_path: plan.current().path.clone(),
        layers,
        all,
        missing,
    })
}

fn saved_location(path: &Path, layer: &str, id: &str) -> AnswerLocation {
    AnswerLocation::Saved {
        path: path.to_owned(),
        pointer: format!("/answers/{}/{}", schema::escape(layer), schema::escape(id)),
    }
}

impl QuestionPlan {
    pub fn missing(&self) -> &[PendingQuestion] {
        &self.missing
    }
    pub fn complete(&self, supplied: &SuppliedAnswers) -> Result<AnswerAdditions, QuestionFailure> {
        let known: HashMap<_, _> = self
            .all
            .iter()
            .map(|q| ((q.question.answer_key.as_str(), q.question.id.as_str()), q))
            .collect();
        let mut issues = Vec::new();
        for (key, values) in &supplied.values {
            let Some(dependency) = self.layers.get(key.as_str()) else {
                issues.push(QuestionIssue {
                    layer_name: String::new(),
                    dependency: None,
                    answer_key: key.clone(),
                    question_id: None,
                    source_path: None,
                    origin: None,
                    error: QuestionError::UnknownAnswerKey {
                        location: supplied.location(key, ""),
                    },
                });
                continue;
            };
            for id in values.keys() {
                if !known.contains_key(&(key.as_str(), id.as_str())) {
                    issues.push(QuestionIssue {
                        layer_name: dependency.name.clone(),
                        dependency: Some(dependency.clone()),
                        answer_key: key.clone(),
                        question_id: Some(id.clone()),
                        source_path: None,
                        origin: None,
                        error: QuestionError::UnknownQuestion {
                            location: supplied.location(key, id),
                        },
                    });
                }
            }
        }
        let mut entries = Vec::new();
        for known in &self.all {
            let q = &known.question;
            let supplied_value = supplied
                .values
                .get(q.answer_key.as_str())
                .and_then(|g| g.get(&q.id));
            if let Some(value) = supplied_value {
                if let Err(source) = q.validate(value) {
                    issues.push(issue(
                        q,
                        QuestionError::InvalidAnswer {
                            location: supplied.location(q.answer_key.as_str(), &q.id),
                            source,
                        },
                    ));
                    continue;
                }
                if let Some(saved) = &known.saved {
                    if saved != value {
                        issues.push(issue(
                            q,
                            QuestionError::Conflict {
                                saved: saved_location(
                                    &self.current_path,
                                    q.answer_key.as_str(),
                                    &q.id,
                                ),
                                supplied: supplied.location(q.answer_key.as_str(), &q.id),
                            },
                        ));
                    }
                } else {
                    entries.push(AnswerInsertion {
                        layer_name: q.layer_name.clone(),
                        answer_key: q.answer_key.clone(),
                        question_id: q.id.clone(),
                        value: value.clone(),
                        schema: Arc::clone(&q.schema),
                    });
                }
            } else if known.saved.is_none() && !q.optional() {
                issues.push(issue(q, QuestionError::Missing));
            }
        }
        if !issues.is_empty() {
            return Err(QuestionFailure { issues });
        }
        Ok(AnswerAdditions { entries })
    }
}

#[derive(Clone, Debug)]
pub struct AnswerInsertion {
    pub layer_name: String,
    pub answer_key: maintained::AnswerKey,
    pub question_id: String,
    pub value: Value,
    schema: Arc<QuestionSchema>,
}
impl AnswerInsertion {
    pub fn validate(&self) -> Result<(), AnswerValidationError> {
        self.schema.validate(&self.value)
    }
}

/// Only constructed by successful full completion; entries retain request then
/// lexical question order. No saved value is included or replaced.
#[derive(Debug)]
pub struct AnswerAdditions {
    entries: Vec<AnswerInsertion>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    Unchanged,
    DependenciesOnly,
    AnswersOnly,
    DependenciesAndAnswers,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChangeSummary {
    pub kind: ChangeKind,
    pub new_dependencies: usize,
    pub new_answers: usize,
    pub sources_with_new_answers: usize,
}

impl AnswerAdditions {
    pub fn entries(&self) -> &[AnswerInsertion] {
        &self.entries
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn answer_count(&self) -> usize {
        self.entries.len()
    }
    pub fn saved_layers(&self) -> Vec<&str> {
        let mut result = Vec::new();
        for entry in &self.entries {
            if result.last().copied() != Some(entry.layer_name.as_str()) {
                result.push(entry.layer_name.as_str());
            }
        }
        result
    }
    pub fn is_noop(&self, plan: &AddPlan) -> bool {
        plan.is_noop() && self.is_empty()
    }
    pub fn changes(&self, plan: &AddPlan) -> ChangeSummary {
        let kind = match (plan.is_noop(), self.is_empty()) {
            (true, true) => ChangeKind::Unchanged,
            (false, true) => ChangeKind::DependenciesOnly,
            (true, false) => ChangeKind::AnswersOnly,
            (false, false) => ChangeKind::DependenciesAndAnswers,
        };
        ChangeSummary {
            kind,
            new_dependencies: plan.added().len(),
            new_answers: self.answer_count(),
            sources_with_new_answers: self.saved_layers().len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn inline_errors_preserve_decode_and_shape_contracts_through_argument_wrapper() {
        let decode = InlineAnswerError::Decode {
            message: "unexpected\n\u{1b}[2J".into(),
        };
        assert_eq!(
            decode.to_string(),
            r"Invalid inline JSON in '--answers': unexpected\n\x1b[2J"
        );
        assert!(decode.source().is_none());
        let wrapped = AnswerArgumentError::Inline(Box::new(decode));
        assert_eq!(wrapped.to_string(), wrapped.source().unwrap().to_string());
        assert!(
            wrapped
                .source()
                .unwrap()
                .downcast_ref::<InlineAnswerError>()
                .is_some()
        );

        let shape = decode_inline_answers(r#"{"layer":[]}"#).unwrap_err();
        assert!(matches!(&shape, InlineAnswerError::Shape { .. }));
        assert_eq!(
            shape.to_string(),
            format!(
                "Invalid inline answer map in '--answers': {}",
                shape.source().unwrap()
            )
        );
        assert!(
            shape
                .source()
                .unwrap()
                .downcast_ref::<maintained::Error>()
                .is_some()
        );
    }

    #[test]
    fn file_errors_escape_raw_fields_and_keep_typed_causes() {
        let read = AnswerFileError::Read {
            path: PathBuf::from("answers\n.json"),
            source: io::Error::other("read\tfailed"),
        };
        assert_eq!(
            read.to_string(),
            r"Could not read answers 'answers\n.json': read\tfailed"
        );
        assert_eq!(
            read.source()
                .unwrap()
                .downcast_ref::<io::Error>()
                .unwrap()
                .kind(),
            io::ErrorKind::Other
        );
        let wrapped = AnswerArgumentError::File(Box::new(read));
        assert_eq!(wrapped.to_string(), wrapped.source().unwrap().to_string());
        assert!(
            wrapped
                .source()
                .unwrap()
                .downcast_ref::<AnswerFileError>()
                .is_some()
        );

        let decode = AnswerFileError::Decode {
            path: PathBuf::from("answers\r.json"),
            message: "bad\nJSON".into(),
        };
        assert_eq!(
            decode.to_string(),
            r"Invalid JSON answers 'answers\r.json': bad\nJSON"
        );
        assert!(decode.source().is_none());

        let shape = SuppliedAnswers::from_value(Value::Null, Some(PathBuf::from("answers\t.json")))
            .unwrap_err();
        assert!(matches!(&shape, AnswerFileError::Shape { .. }));
        assert_eq!(
            shape.to_string(),
            format!(
                r"Invalid answer map 'answers\t.json': {}",
                shape.source().unwrap()
            )
        );
        assert!(
            shape
                .source()
                .unwrap()
                .downcast_ref::<maintained::Error>()
                .is_some()
        );
    }

    #[test]
    fn question_failure_reports_actual_issue_count_without_inventing_a_source() {
        let mut failure = QuestionFailure { issues: Vec::new() };
        assert_eq!(
            failure.to_string(),
            "Question preparation failed (0 issue(s))"
        );
        failure.issues.push(QuestionIssue {
            layer_name: "layer".into(),
            dependency: Some(DeclaredDependency {
                name: "layer".into(),
                reference: "../layer".into(),
                source: crate::dependencies::DependencySource::Local {
                    directory: "/layer".into(),
                },
                origin: SourceOrigin::Current,
            }),
            answer_key: "../layer".into(),
            question_id: Some("required".into()),
            source_path: None,
            origin: None,
            error: QuestionError::Missing,
        });
        assert_eq!(
            failure.to_string(),
            "Question preparation failed (1 issue(s))"
        );
        assert!(failure.source().is_none());
        assert!(matches!(failure.issues[0].error, QuestionError::Missing));
    }
}
