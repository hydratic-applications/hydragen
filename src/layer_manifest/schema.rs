//! Cached, offline validation of parsed layer manifest content using the bundled schema.

use std::fmt;
use std::fmt::Write;
use std::sync::OnceLock;

use jsonschema::{
    Draft, PatternOptions, PatternSyntax, Registry, Retrieve, Uri, ValidationError, Validator,
    error::ValidationErrorKind,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::diagnostic_text::display;

mod associations;
mod inspection;
mod name_diagnostics;
pub use associations::{
    AnswerKey, AssociationError, AssociationObservation, AssociationOccurrence, Declaration,
};
pub use inspection::{
    Finding, FindingReason, InspectionBudget, InspectionLimit, InspectionLimitation,
    InspectionPhase, InspectionReport, SchemaRule,
};

const SCHEMA: &str = include_str!("../../schemas/layer-manifest.schema.json");
// An in-memory resource identifier, not a published URL or a layer manifest property.
const SCHEMA_URI: &str = "urn:hydragen:layer-manifest";
const FIELDS: [&str; 4] = ["name", "author", "description", "$schema"];
const AUTHOR_FIELDS: [(&str, &str); 3] = [
    ("author.name", "authorName"),
    ("author.email", "authorEmail"),
    ("author.url", "authorUrl"),
];
const NONBLANK_PATTERN_PATH: &str = "/$defs/nonBlankString/pattern";
const NONBLANK_APPROVAL_PATH: &str = "/$defs/nonBlankString/x-hydragen-nonblank-pattern-sha256";
const DEFINITIONS: [&str; 25] = [
    "questionId",
    "questionSchema",
    "questionRootSchema",
    "requiredAnswerValue",
    "questions",
    "answerGroup",
    "answerKey",
    "answers",
    "author",
    "authorObject",
    "authorName",
    "authorEmail",
    "authorUrl",
    "layerNameSyntax",
    "layerName",
    "exactVersionSuffix",
    "exactVersion",
    "releaseVersion",
    "exactCompatibility",
    "boundedCompatibility",
    "compatibility",
    "compatibilityEnvelope",
    "localReference",
    "publishedReference",
    "reference",
];
static VALIDATORS: OnceLock<Result<Validators, Error>> = OnceLock::new();

/// Internal schema failures must not be presented as retryable user input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Setup {
        message: String,
        /// Structured detail when schema compilation or meta-validation failed.
        detail: Option<Box<Violation>>,
    },
    Content(Box<Violation>),
    /// Document-local relationships, not JSON Schema keyword failures.
    Association(Box<AssociationError>),
}

/// The first failed schema rule. Paths are JSON Pointers; an empty path means the root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    pub instance_path: String,
    pub schema_path: String,
    pub keyword: String,
    pub message: String,
    pub kind: ViolationKind,
}

/// Diagnostic classifications derived after schema rejection, never acceptance rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViolationKind {
    NonBlank,
    Name {
        guidance: String,
    },
    Type,
    Format {
        format: String,
    },
    Required {
        property: String,
    },
    /// Source-authored schema facts, not a failure of bundled schema setup.
    QuestionDefinition(Box<crate::questions::schema::DefinitionError>),
    Other,
    CompatibilityBounds,
}

impl Error {
    fn setup(message: impl fmt::Display) -> Self {
        Self::Setup {
            message: message.to_string(),
            detail: None,
        }
    }

    fn compilation(error: ValidationError<'_>) -> Self {
        Self::Setup {
            message: "The bundled layer manifest schema could not be prepared".to_owned(),
            detail: Some(Box::new(Violation::from_error(error, None, None, None))),
        }
    }
}

impl Violation {
    /// Standard-validator facts without metadata-specific diagnostic assumptions.
    pub(crate) fn standard(error: ValidationError<'_>) -> Self {
        Self::from_error(error, None, None, None)
    }
    fn from_error(
        error: ValidationError<'_>,
        field: Option<&str>,
        approved_nonblank_pattern: Option<&str>,
        approved_name_max_length: Option<u64>,
    ) -> Self {
        let schema_path = error.schema_path().to_string();
        let kind = match error.kind() {
            // Friendly feedback requires both the named location and fingerprint
            // approval of this exact pattern, not merely whichever pattern is current.
            ValidationErrorKind::Pattern { pattern }
                if schema_path == NONBLANK_PATTERN_PATH
                    && Some(pattern.as_str()) == approved_nonblank_pattern =>
            {
                ViolationKind::NonBlank
            }
            ValidationErrorKind::Pattern { .. } | ValidationErrorKind::MaxLength { .. }
                if approved_name_max_length.is_some()
                    && matches!(
                        schema_path.as_str(),
                        "/$defs/layerNameSyntax/pattern"
                            | "/$defs/layerName/allOf/2/pattern"
                            | "/$defs/layerName/allOf/2/maxLength"
                    ) =>
            {
                name_diagnostics::guidance(error.instance(), approved_name_max_length.unwrap())
                    .map_or(ViolationKind::Other, |guidance| ViolationKind::Name {
                        guidance,
                    })
            }
            ValidationErrorKind::Type { .. } => ViolationKind::Type,
            ValidationErrorKind::Format { format } => ViolationKind::Format {
                format: format.to_string(),
            },
            ValidationErrorKind::Required {
                property: Value::String(property),
            } => ViolationKind::Required {
                property: property.clone(),
            },
            _ => ViolationKind::Other,
        };
        // Field wrappers validate isolated values, so restore their known content path.
        let mut instance_path = match field {
            Some(field) => format!("/{}{}", field.replace('.', "/"), error.instance_path()),
            None => error.instance_path().to_string(),
        };
        if let ValidationErrorKind::PropertyNames { error: nested } = error.kind()
            && let Some(key) = nested.instance().as_str()
        {
            instance_path.push('/');
            instance_path.push_str(&key.replace('~', "~0").replace('/', "~1"));
        }
        Self {
            instance_path,
            schema_path,
            keyword: error.kind().keyword().to_owned(),
            message: error.to_string(),
            kind,
        }
    }
}

impl fmt::Display for Violation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = if self.instance_path.is_empty() {
            "<root>"
        } else {
            &self.instance_path
        };
        write!(
            formatter,
            "{} ({}): {}",
            display(path),
            display(&self.keyword),
            display(&self.message)
        )
    }
}

impl std::error::Error for Violation {}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Setup { message, detail } => {
                write!(
                    formatter,
                    "Internal layer manifest schema error: {}",
                    display(message)
                )?;
                if let Some(detail) = detail {
                    write!(formatter, ": {detail}")?;
                }
                Ok(())
            }
            Self::Content(violation) => violation.fmt(formatter),
            Self::Association(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Setup { detail, .. } => detail.as_deref().map(|detail| detail as _),
            Self::Content(violation) => Some(violation.as_ref()),
            Self::Association(error) => Some(error.as_ref()),
        }
    }
}

// Registry preparation has its own retriever, separate from ValidationOptions::offline.
// Reject every unavailable resource before any network or external-file operation.
struct NoRetrieval;

impl Retrieve for NoRetrieval {
    fn retrieve(
        &self,
        uri: &Uri<String>,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        Err(format!("External schema retrieval is disabled: {uri}").into())
    }
}

struct Validators {
    root: Validator,
    fields: Vec<(&'static str, Validator)>,
    approved_nonblank_pattern: Option<String>,
    approved_name_max_length: Option<u64>,
    definitions: Vec<(&'static str, Validator)>,
}

impl Validators {
    // A private constructor also permits focused schema variations in unit tests.
    fn compile(source: &str) -> Result<Self, Error> {
        let schema: Value = serde_json::from_str(source).map_err(Error::setup)?;
        jsonschema::draft202012::meta::validate(&schema).map_err(Error::compilation)?;
        for field in FIELDS.into_iter().chain(["dependencies", "hydragen"]) {
            if schema.pointer(&format!("/properties/{field}")).is_none() {
                return Err(Error::setup(format!(
                    "Missing layer manifest schema definition /properties/{field}"
                )));
            }
        }
        for definition in DEFINITIONS {
            if schema.pointer(&format!("/$defs/{definition}")).is_none() {
                return Err(Error::setup(format!(
                    "Missing layer manifest schema definition /$defs/{definition}"
                )));
            }
        }
        let nonblank_pattern = schema
            .pointer(NONBLANK_PATTERN_PATH)
            .and_then(Value::as_str)
            .ok_or_else(|| {
                Error::setup(format!(
                    "Missing layer manifest schema definition {NONBLANK_PATTERN_PATH}"
                ))
            })?;
        // This annotation approves diagnostics, not input validity. Missing, malformed,
        // or stale approval must never prevent compilation or weaken the schema rule.
        let digest = Sha256::digest(nonblank_pattern.as_bytes());
        let mut fingerprint = String::with_capacity(digest.len() * 2);
        for byte in digest {
            write!(fingerprint, "{byte:02x}").expect("writing to a String cannot fail");
        }
        let approved_nonblank_pattern = schema
            .pointer(NONBLANK_APPROVAL_PATH)
            .and_then(Value::as_str)
            .filter(|approval| *approval == fingerprint)
            .map(|_| nonblank_pattern.to_owned());
        let name_rules = json!([
            schema["$defs"]["layerName"],
            schema["$defs"]["layerNameSyntax"]
        ]);
        let digest = Sha256::digest(name_rules.to_string().as_bytes());
        let mut name_fingerprint = String::with_capacity(digest.len() * 2);
        for byte in digest {
            write!(name_fingerprint, "{byte:02x}").expect("writing to a String cannot fail");
        }
        let approved_name_max_length = schema["x-hydragen-name-policy-sha256"]
            .as_str()
            .filter(|approval| {
                *approval == name_fingerprint && *approval == name_diagnostics::REVIEWED_FINGERPRINT
            })
            .and_then(|_| schema["$defs"]["layerName"]["allOf"][2]["maxLength"].as_u64());
        let registry = Registry::new()
            .draft(Draft::Draft202012)
            .retriever(NoRetrieval)
            .add(SCHEMA_URI, schema.clone())
            .map_err(Error::setup)?
            .prepare()
            .map_err(Error::setup)?;
        let options = jsonschema::options()
            .with_draft(Draft::Draft202012)
            .should_validate_formats(true)
            // The shared schema's non-blank rule uses the engine's Unicode
            // whitespace classes, not ECMA-262's different whitespace set.
            .with_pattern_options(PatternOptions::fancy_regex().syntax(PatternSyntax::Engine))
            .offline()
            .with_registry(&registry);
        let root = options
            .clone()
            .with_base_uri(SCHEMA_URI)
            .build(&schema)
            .map_err(Error::compilation)?;
        let mut fields = Vec::with_capacity(FIELDS.len());
        for field in FIELDS.into_iter().chain(["hydragen"]) {
            let wrapper = json!({"$ref": format!("{SCHEMA_URI}#/properties/{field}")});
            fields.push((field, options.build(&wrapper).map_err(Error::compilation)?));
        }
        for (field, definition) in AUTHOR_FIELDS {
            let wrapper = json!({"$ref": format!("{SCHEMA_URI}#/$defs/{definition}")});
            fields.push((field, options.build(&wrapper).map_err(Error::compilation)?));
        }
        let mut definitions = Vec::with_capacity(DEFINITIONS.len());
        for definition in DEFINITIONS {
            let wrapper = json!({"$ref": format!("{SCHEMA_URI}#/$defs/{definition}")});
            definitions.push((
                definition,
                options.build(&wrapper).map_err(Error::compilation)?,
            ));
        }
        Ok(Self {
            root,
            fields,
            approved_nonblank_pattern,
            approved_name_max_length,
            definitions,
        })
    }

    fn validate(&self, document: &Value) -> Result<(), Error> {
        self.root.validate(document).map_err(|error| {
            Error::Content(Box::new(Violation::from_error(
                error,
                None,
                self.approved_nonblank_pattern.as_deref(),
                self.approved_name_max_length,
            )))
        })?;
        self.validate_associations(document)
    }

    fn validate_field(&self, field: &'static str, value: &str) -> Result<(), Error> {
        self.validate_value(field, &Value::String(value.to_owned()))
    }

    fn validate_value(&self, field: &'static str, value: &Value) -> Result<(), Error> {
        let (_, validator) = self
            .fields
            .iter()
            .find(|(name, _)| *name == field)
            .ok_or_else(|| {
                Error::setup(format!(
                    "Unknown layer manifest schema field selector '{field}'"
                ))
            })?;
        validator.validate(value).map_err(|error| {
            Error::Content(Box::new(Violation::from_error(
                error,
                Some(field),
                self.approved_nonblank_pattern.as_deref(),
                self.approved_name_max_length,
            )))
        })
    }

    fn definition(&self, name: &str) -> Result<&Validator, Error> {
        self.definitions
            .iter()
            .find(|(definition, _)| *definition == name)
            .map(|(_, validator)| validator)
            .ok_or_else(|| {
                Error::setup(format!(
                    "Unknown layer manifest schema definition selector '{name}'"
                ))
            })
    }

    fn classify_reference<'a>(&self, value: &'a str) -> Result<Reference<'a>, Error> {
        let instance = Value::String(value.to_owned());
        self.definition("reference")?
            .validate(&instance)
            .map_err(|error| {
                Error::Content(Box::new(Violation::from_error(
                    error,
                    None,
                    self.approved_nonblank_pattern.as_deref(),
                    self.approved_name_max_length,
                )))
            })?;
        if self.definition("localReference")?.is_valid(&instance) {
            return Ok(Reference::Local(value));
        }
        // Branch membership is schema-derived too. Extraction has no acceptance grammar.
        self.definition("publishedReference")?
            .validate(&instance)
            .map_err(|error| {
                Error::Content(Box::new(Violation::from_error(
                    error,
                    None,
                    self.approved_nonblank_pattern.as_deref(),
                    self.approved_name_max_length,
                )))
            })?;
        let (name, version) = value.rsplit_once('@').ok_or_else(|| {
            Error::setup("Published reference schema no longer guarantees a name/version separator")
        })?;
        Ok(Reference::Published { name, version })
    }
}

fn cached<'a>(
    cache: &'a OnceLock<Result<Validators, Error>>,
    source: &str,
) -> Result<&'a Validators, Error> {
    cache
        .get_or_init(|| Validators::compile(source))
        .as_ref()
        .map_err(Clone::clone)
}

/// Prepare once before guided input, so setup failures cannot become retry loops.
pub fn ensure_ready() -> Result<(), Error> {
    cached(&VALIDATORS, SCHEMA).map(|_| ())
}

/// Validate complete parsed content and ordered compatibility bounds without file
/// access, normalization, or running-version matching. Operational loaders must
/// check eligibility before calling this content-only API.
pub fn validate(document: &Value) -> Result<(), Error> {
    validate_and_compile(document).map(|_| ())
}

pub(crate) fn validate_and_compile(
    document: &Value,
) -> Result<crate::questions::schema::CompiledQuestions, Error> {
    validate_identity_content(document)?;
    crate::questions::schema::compile_map(document)
}

/// Structural and document-local association checks only. This deliberately does
/// not certify source-authored question definitions.
pub(crate) fn validate_identity_content(document: &Value) -> Result<(), Error> {
    cached(&VALIDATORS, SCHEMA)?.validate(document)?;
    if let Some(text) = document.get("hydragen").and_then(Value::as_str) {
        crate::compatibility::Requirement::parse(text)?;
    }
    Ok(())
}

/// Validate container/identifier/alias structures through maintained definitions.
pub fn validate_definition(name: &str, value: &Value) -> Result<(), Error> {
    cached(&VALIDATORS, SCHEMA)?
        .definition(name)?
        .validate(value)
        .map_err(|e| Error::Content(Box::new(Violation::standard(e))))
}

/// Freeze the maintained presence validator during question compilation. Setup
/// happens here, never lazily while validating a prompt or deciding to retry.
pub(crate) fn required_answer_validator() -> Result<Validator, Error> {
    cached(&VALIDATORS, SCHEMA)?
        .definition("requiredAnswerValue")
        .cloned()
}

/// Validate a string root property or `author.name`, `author.email`, `author.url`
/// directly, without manufacturing unrelated metadata. Use `validate_value` for
/// a whole author object or a value whose type must also be checked.
pub fn validate_field(field: &'static str, value: &str) -> Result<(), Error> {
    if field == "hydragen" {
        return validate_value(field, &Value::String(value.to_owned()));
    }
    cached(&VALIDATORS, SCHEMA)?.validate_field(field, value)
}

/// Validate a whole author, a nested author field, or another known root field.
/// Selectors are `author`, `author.name`, `author.email`, `author.url`, `name`,
/// `description`, `hydragen`, and `$schema`. The `hydragen` field also checks ordered
/// bounds, not running-version support. Unknown selectors are internal setup errors.
pub fn validate_value(field: &'static str, value: &Value) -> Result<(), Error> {
    if field == "hydragen" {
        cached(&VALIDATORS, SCHEMA)?.validate_value(field, value)?;
        crate::compatibility::Requirement::parse(value.as_str().ok_or_else(|| {
            Error::setup("Validated 'hydragen' declaration cannot be extracted as a string")
        })?)?;
        return Ok(());
    }
    if field == "questions" {
        validate_definition("questions", value)?;
        return crate::questions::schema::compile_map(&json!({"questions": value})).map(|_| ());
    }
    if field == "answers" {
        return validate_definition("answers", value);
    }
    cached(&VALIDATORS, SCHEMA)?.validate_value(field, value)
}

/// Borrowed, schema-validated syntax. Local paths are not interpreted for the host here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reference<'a> {
    Local(&'a str),
    Published { name: &'a str, version: &'a str },
}

/// Classify a portable reference offline, preserving its complete accepted spelling.
pub fn classify_reference(value: &str) -> Result<Reference<'_>, Error> {
    cached(&VALIDATORS, SCHEMA)?.classify_reference(value)
}

/// Partial offline ownership for operation-specific proofs. Structural validity
/// is not implied; unknown occurrences remain part of the relation.
pub fn observe_associations(document: &Value) -> Result<AssociationObservation, Error> {
    cached(&VALIDATORS, SCHEMA)?.observe_associations(document)
}

#[cfg(test)]
mod coverage_contracts {
    use super::*;
    use std::error::Error as _;

    #[test]
    fn setup_display_stops_before_detail_when_the_opening_output_fails() {
        use std::fmt::Write as _;

        struct LimitedOutput {
            text: String,
            limit: usize,
            failures: usize,
        }
        impl fmt::Write for LimitedOutput {
            fn write_str(&mut self, text: &str) -> fmt::Result {
                if self.text.len() + text.len() > self.limit {
                    self.failures += 1;
                    return Err(fmt::Error);
                }
                self.text.push_str(text);
                Ok(())
            }
        }

        let error = Validators::compile(r#"{"type":42}"#)
            .err()
            .expect("invalid bundled-schema shape must produce a real setup error");
        let Error::Setup {
            detail: Some(detail),
            ..
        } = &error
        else {
            panic!("the setup error must retain its standard-validator detail");
        };
        assert_eq!(detail.instance_path, "/type");
        let complete = error.to_string();
        let heading = "Internal layer manifest schema error: ";
        assert!(complete.starts_with(heading));
        for prefix in ["", heading] {
            let mut output = LimitedOutput {
                text: String::new(),
                limit: prefix.len(),
                failures: 0,
            };
            assert!(write!(&mut output, "{error}").is_err());
            assert_eq!(output.text, prefix);
            assert_eq!(output.failures, 1, "detail must not render after failure");
            assert!(!output.text.contains("/type"));
            assert_eq!(error.to_string(), complete);
            assert_eq!(
                error.source().unwrap().downcast_ref::<Violation>(),
                Some(detail.as_ref())
            );
        }
    }

    #[test]
    fn setup_diagnostics_preserve_optional_detail_and_escape_raw_message() {
        let detail = Violation {
            instance_path: "/type\n".into(),
            schema_path: "/type".into(),
            keyword: "type".into(),
            message: "invalid\tdefinition".into(),
            kind: ViolationKind::Type,
        };
        let error = Error::Setup {
            message: "bad\nschema".into(),
            detail: Some(Box::new(detail.clone())),
        };
        assert_eq!(
            error.to_string(),
            r"Internal layer manifest schema error: bad\nschema: /type\n (type): invalid\tdefinition"
        );
        assert_eq!(
            error.source().unwrap().downcast_ref::<Violation>(),
            Some(&detail)
        );
        let error = Error::Setup {
            message: "unavailable".into(),
            detail: None,
        };
        assert_eq!(
            error.to_string(),
            "Internal layer manifest schema error: unavailable"
        );
        assert!(error.source().is_none());
    }

    #[test]
    fn reference_classifier_defends_against_drifting_schema_branch_guarantees() {
        let mut changed: Value = serde_json::from_str(SCHEMA).unwrap();
        // These deliberate private-constructor variations verify that Rust does
        // not substitute a second acceptance grammar when schema rules change.
        changed["$defs"]["reference"] = json!({"type": "string"});
        changed["$defs"]["localReference"] = json!(false);
        changed["$defs"]["publishedReference"] = json!({"const": "allowed@1.0.0"});
        let validators = Validators::compile(&changed.to_string()).unwrap();
        let Error::Content(violation) = validators.classify_reference("other@1.0.0").unwrap_err()
        else {
            panic!("published branch rejection must remain a content failure");
        };
        assert_eq!(violation.keyword, "const");
        assert!(violation.instance_path.is_empty());
        assert_eq!(
            validators.classify_reference("allowed@1.0.0").unwrap(),
            Reference::Published {
                name: "allowed",
                version: "1.0.0"
            }
        );

        changed["$defs"]["publishedReference"] = json!(true);
        let validators = Validators::compile(&changed.to_string()).unwrap();
        let error = validators
            .classify_reference("missing-separator")
            .unwrap_err();
        assert!(matches!(&error, Error::Setup { detail: None, .. }));
        assert_eq!(
            error.to_string(),
            "Internal layer manifest schema error: Published reference schema no longer guarantees a name/version separator"
        );
    }

    #[test]
    fn answer_value_selector_delegates_to_the_maintained_container_definition() {
        for value in [
            json!({}),
            json!({"@scope/layer": {"q/~": [false, 0, null, ""]}}),
        ] {
            assert_eq!(validate_value("answers", &value), Ok(()));
            assert_eq!(validate_definition("answers", &value), Ok(()));
        }
        for value in [json!([]), json!({"layer": []}), json!({"UPPER": {}})] {
            assert_eq!(
                validate_value("answers", &value),
                validate_definition("answers", &value)
            );
            assert!(matches!(
                validate_value("answers", &value),
                Err(Error::Content(_))
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schema() -> Value {
        serde_json::from_str(SCHEMA).unwrap()
    }

    fn compile(schema: &Value) -> Validators {
        Validators::compile(&schema.to_string()).unwrap()
    }

    fn violation(error: Error) -> Violation {
        match error {
            Error::Content(violation) => *violation,
            other => panic!("expected content failure, got {other:?}"),
        }
    }

    #[test]
    fn schema_is_valid_draft_2020_12() {
        jsonschema::draft202012::meta::validate(&schema()).unwrap();
        ensure_ready().unwrap();
    }

    #[test]
    fn answer_key_union_reuses_shared_definitions_and_setup_contract() {
        let validators = compile(&schema());
        for key in ["../ui", r"C:\ui", "@team/ui", "ui"] {
            assert!(
                validators
                    .definition("answerKey")
                    .unwrap()
                    .is_valid(&json!(key))
            );
        }
        for key in ["", "ui@1.2.3", "Uppercase", "unmarked/path"] {
            assert!(
                !validators
                    .definition("answerKey")
                    .unwrap()
                    .is_valid(&json!(key))
            );
        }
        let mut changed = schema();
        changed["$defs"]["localReference"]["pattern"] = json!("^new-local:");
        changed["$defs"]["layerNameSyntax"]["pattern"] = json!("^prefix-");
        let validators = compile(&changed);
        for (key, valid) in [
            ("../ui", false),
            ("new-local:ui", true),
            ("ui", false),
            ("prefix-ui", true),
        ] {
            assert_eq!(
                validators
                    .definition("answerKey")
                    .unwrap()
                    .is_valid(&json!(key)),
                valid
            );
        }
        changed["$defs"]
            .as_object_mut()
            .unwrap()
            .remove("answerKey");
        assert!(matches!(
            Validators::compile(&changed.to_string()),
            Err(Error::Setup { .. })
        ));
    }

    #[test]
    fn required_answer_policy_uses_maintained_definition_and_prepares_fatally() {
        let mut changed = schema();
        changed["$defs"]["requiredAnswerValue"] = json!({"not":{"const":"blocked"}});
        let validators = compile(&changed);
        let validator = validators.definition("requiredAnswerValue").unwrap();
        assert!(validator.is_valid(&json!("")));
        assert!(!validator.is_valid(&json!("blocked")));
        changed["$defs"]
            .as_object_mut()
            .unwrap()
            .remove("requiredAnswerValue");
        assert!(matches!(
            Validators::compile(&changed.to_string()),
            Err(Error::Setup { .. })
        ));
        changed["$defs"]["requiredAnswerValue"] = json!({"type":42});
        assert!(matches!(
            Validators::compile(&changed.to_string()),
            Err(Error::Setup { .. })
        ));
        required_answer_validator().unwrap();
    }

    #[test]
    fn nested_author_definitions_are_asserted_offline_with_useful_paths() {
        for (field, value, kind, keyword) in [
            (
                "name",
                json!("\u{85}\u{a0}\u{2003}"),
                ViolationKind::NonBlank,
                "pattern",
            ),
            ("name", json!(42), ViolationKind::Type, "type"),
            (
                "email",
                json!("not-an-email"),
                ViolationKind::Format {
                    format: "email".into(),
                },
                "format",
            ),
            (
                "url",
                json!("relative/path"),
                ViolationKind::Format {
                    format: "uri".into(),
                },
                "format",
            ),
            ("email", Value::Null, ViolationKind::Type, "type"),
            ("url", json!([]), ViolationKind::Type, "type"),
        ] {
            let selector = match field {
                "name" => "author.name",
                "email" => "author.email",
                "url" => "author.url",
                _ => unreachable!(),
            };
            let mut author = json!({"name": "Alex", "unknown": {"email": false}});
            author[field] = value.clone();
            let nested = violation(validate_value(selector, &value).unwrap_err());
            let whole_author = violation(validate_value("author", &author).unwrap_err());
            let root = violation(
                validate(&json!({"hydragen": "=0.1.0", "name": "layer", "author": author}))
                    .unwrap_err(),
            );
            assert_eq!(nested, whole_author);
            assert_eq!(nested, root);
            assert_eq!(nested.instance_path, format!("/author/{field}"));
            assert_eq!(nested.kind, kind);
            assert_eq!(nested.keyword, keyword);
        }
        for author in [
            json!({}),
            json!({"email": "a@example.invalid"}),
            json!({"url": "urn:example:x"}),
        ] {
            let missing = violation(validate_value("author", &author).unwrap_err());
            assert_eq!(missing.instance_path, "/author");
            assert_eq!(
                missing.kind,
                ViolationKind::Required {
                    property: "name".into()
                }
            );
            assert_eq!(missing.keyword, "required");
        }
        for (selector, value) in [
            ("author.name", "  配置 🦀 \n  "),
            ("author.email", "Alex+work@unreachable.invalid"),
            ("author.url", "https://unreachable.invalid/not-there"),
            ("author.url", "mailto:Alex@unreachable.invalid"),
            ("author.url", "urn:example:person"),
        ] {
            validate_field(selector, value).unwrap();
        }
    }

    #[test]
    fn changed_author_definitions_control_fields_whole_authors_and_documents_together() {
        for (field, definition, selector) in [
            ("name", "authorName", "author.name"),
            ("email", "authorEmail", "author.email"),
            ("url", "authorUrl", "author.url"),
        ] {
            let mut changed = schema();
            changed["$defs"][definition]["const"] = json!("only-this");
            let validators = compile(&changed);
            let valid_contact = match field {
                "name" => "Alex",
                "email" => "a@example.invalid",
                _ => "https://example.invalid",
            };
            let mut author = json!({"name": "Alex"});
            author[field] = json!(valid_contact);
            let nested = violation(
                validators
                    .validate_field(selector, valid_contact)
                    .unwrap_err(),
            );
            assert_eq!(nested.keyword, "const");
            assert_eq!(nested.instance_path, format!("/author/{field}"));
            assert_eq!(
                nested,
                violation(validators.validate_value("author", &author).unwrap_err())
            );
            assert_eq!(
                nested,
                violation(
                    validators
                        .validate(&json!({"hydragen": "=0.1.0", "name": "layer", "author": author}))
                        .unwrap_err()
                )
            );
        }
        for selector in ["author.bad", "author/name", "author.email.type"] {
            assert!(matches!(
                validate_value(selector, &json!("x")),
                Err(Error::Setup { .. })
            ));
        }
    }

    #[test]
    fn shipped_diagnostic_fingerprints_match_independent_sha256_vectors() {
        // Independently computed with Python hashlib over the pattern's UTF-8
        // bytes and the compact, key-sorted JSON name-rule array respectively.
        // These fixed vectors also check lower-case hex and per-byte zero padding.
        let schema = schema();
        assert_eq!(
            schema
                .pointer(NONBLANK_APPROVAL_PATH)
                .and_then(Value::as_str),
            Some("f308e30ae4a261113af20ed108cd840829a39d26af2024f66ab1b4e08ffc3514")
        );
        assert_eq!(
            schema["x-hydragen-name-policy-sha256"].as_str(),
            Some("225f6b51735509610a0236ccd835ca20f7a00934da13e48254d59ddfb4a7f6a8")
        );
        let validators = compile(&schema);
        assert!(validators.approved_nonblank_pattern.is_some());
        assert!(validators.approved_name_max_length.is_some());
        assert_eq!(
            violation(validators.validate_field("author", " \t").unwrap_err()).kind,
            ViolationKind::NonBlank
        );
        assert!(matches!(
            violation(validators.validate_field("name", "Uppercase").unwrap_err()).kind,
            ViolationKind::Name { .. }
        ));
    }

    #[test]
    fn approved_name_feedback_reports_only_actual_independent_causes() {
        for (name, expected) in [
            ("HT001".to_owned(), "Name contains uppercase letters. Use lowercase letters.".to_owned()),
            ("two words".to_owned(), "Name contains spaces. Replace spaces with hyphens or underscores.".to_owned()),
            ("Upper Name".to_owned(), "Name contains uppercase letters. Use lowercase letters. Name contains spaces. Replace spaces with hyphens or underscores.".to_owned()),
            ("A".repeat(215), "Name contains uppercase letters. Use lowercase letters. Name exceeds 214 characters. Shorten the complete name to at most 214 characters.".to_owned()),
            (".hidden".to_owned(), "Unscoped names cannot start with a dot or underscore. Choose a different first character.".to_owned()),
            ("@.scope/name".to_owned(), "Scope cannot start with a dot or underscore. Choose a different first character for the scope.".to_owned()),
            ("@scope/".to_owned(), "Scoped names need a non-empty scope and name separated by one slash: @scope/name.".to_owned()),
            ("a/b".to_owned(), "Unscoped names cannot contain a slash. Use @scope/name for a scoped name.".to_owned()),
            ("café".to_owned(), "Name contains non-ASCII characters. Replace them with lowercase ASCII letters or digits.".to_owned()),
            ("a+b".to_owned(), "Name contains unsupported punctuation. Remove it or replace it with lowercase letters or digits.".to_owned()),
            ("Café+".to_owned(), "Name contains uppercase letters. Use lowercase letters. Name contains non-ASCII characters. Replace them with lowercase ASCII letters or digits. Name contains unsupported punctuation. Remove it or replace it with lowercase letters or digits.".to_owned()),
            ("bad\nname".to_owned(), "Name contains control characters. Remove control characters.".to_owned()),
        ] {
            let field = violation(validate_field("name", &name).unwrap_err());
            assert_eq!(field.kind, ViolationKind::Name { guidance: expected }, "{name:?}");
            assert_eq!(field, violation(validate(&json!({"hydragen": "=0.1.0", "name": name})).unwrap_err()));
        }
    }

    #[test]
    fn names_use_one_schema_policy_without_normalisation_or_reserved_names() {
        let validators = compile(&schema());
        assert!(validators.approved_name_max_length.is_some());
        let longest = "a".repeat(214);
        let longest_scoped = format!("@s/{}", "a".repeat(211));
        for name in [
            "a",
            "0",
            "-",
            "shared-config",
            "node_modules",
            "favicon.ico",
            "@example/.config",
            "@example/_config",
            "@-/pkg",
            &longest,
            &longest_scoped,
        ] {
            let original = json!({"hydragen": "=0.1.0", "name": name});
            validate_field("name", name).unwrap();
            validate(&original).unwrap();
            assert_eq!(original["name"], name);
            let reference = format!("{name}@1.2.3-beta.1+build.007");
            assert_eq!(
                classify_reference(&reference).unwrap(),
                Reference::Published {
                    name,
                    version: "1.2.3-beta.1+build.007"
                }
            );
        }
        for name in [
            "",
            " ",
            "\u{85}",
            "Layer",
            " layer",
            "layer ",
            "layer\n",
            "配置",
            ".layer",
            "_layer",
            "@/pkg",
            "@scope/",
            "@.scope/pkg",
            "@_scope/pkg",
            "@scope/Package",
            "a/b",
            "a@b",
            &"a".repeat(215),
            &format!("@s/{}", "a".repeat(212)),
        ] {
            assert!(validate_field("name", name).is_err(), "{name:?}");
            assert!(
                validate(&json!({"hydragen": "=0.1.0", "name": name})).is_err(),
                "{name:?}"
            );
            assert!(
                classify_reference(&format!("{name}@1.2.3")).is_err(),
                "{name:?}"
            );
        }
        for name in ["Uppercase", ".hidden", &"a".repeat(215)] {
            let failure = violation(validate_field("name", name).unwrap_err());
            assert!(matches!(failure.kind, ViolationKind::Name { .. }));
            assert_eq!(failure.instance_path, "/name");
        }
        for text in ["", "\u{85}", " \t\u{00a0}\u{2003}"] {
            assert_eq!(
                violation(validate_field("name", text).unwrap_err()).kind,
                ViolationKind::NonBlank
            );
        }
    }

    #[test]
    fn references_are_offline_portable_and_borrow_original_text() {
        for local in [
            ".",
            "..",
            "./",
            "../shared",
            "./Shared 配置/@literal@latest",
            "../a b/../c",
            "/",
            "/work/Shared",
            r".\shared",
            r"..\shared",
            r"\rooted",
            r"C:\shared",
            "C:/shared",
            "C:relative",
            "C:",
            r"\\server\share",
            r"\\?\C:\shared",
            r"\\.\device",
        ] {
            let reference = classify_reference(local).unwrap();
            assert_eq!(reference, Reference::Local(local));
            let Reference::Local(borrowed) = reference else {
                unreachable!()
            };
            assert_eq!(borrowed.as_ptr(), local.as_ptr());
            validate(&json!({"hydragen": "=0.1.0", "name": "layer", "dependencies": [local]}))
                .unwrap();
        }
        for version in [
            "0.0.0",
            "1.2.3",
            "1.2.3-alpha",
            "1.2.3-alpha.1",
            "1.2.3-0",
            "1.2.3-00a",
            "1.2.3--",
            "1.2.3+001",
            "1.2.3-beta.1+build.7",
            "999999999999999999999999999999.0.0",
        ] {
            let reference = format!("@scope/.config@{version}");
            let result = classify_reference(&reference).unwrap();
            assert_eq!(
                result,
                Reference::Published {
                    name: "@scope/.config",
                    version
                }
            );
            let Reference::Published {
                name,
                version: borrowed,
            } = result
            else {
                unreachable!()
            };
            assert_eq!(name.as_ptr(), reference.as_ptr());
            assert_eq!(borrowed, version);
            validate(&json!({"hydragen": "=0.1.0", "name": "layer", "dependencies": [reference]}))
                .unwrap();
            assert!(
                compile(&schema())
                    .definition("exactVersion")
                    .unwrap()
                    .is_valid(&json!(version))
            );
        }
        for version in [
            "",
            "latest",
            "^1.2.3",
            "~1.2.3",
            ">=1.2.3",
            "1",
            "1.2",
            "v1.2.3",
            "01.2.3",
            "1.02.3",
            "1.2.03",
            "1.2.3-01",
            "1.2.3-alpha.01",
            "1.2.3-",
            "1.2.3+",
            "1.2.3-a..b",
            "1.2.3+build..1",
            "1.2.3 ",
            "1.2.3\n",
            " 1.2.3",
            "1.2.3+水",
        ] {
            let reference = format!("layer@{version}");
            assert!(classify_reference(&reference).is_err(), "{reference:?}");
            assert!(
                validate(
                    &json!({"hydragen": "=0.1.0", "name": "layer", "dependencies": [reference]})
                )
                .is_err()
            );
            assert!(
                !compile(&schema())
                    .definition("exactVersion")
                    .unwrap()
                    .is_valid(&json!(version)),
                "{version:?}"
            );
        }
        for reference in [
            "shared-config",
            "shared/config",
            "~/shared",
            "$HOME/shared",
            "file:../shared",
            "link:../shared",
            "git+https://example.com/layer",
            "npm:layer@1.2.3",
            "layer@other@1.2.3",
            "@scope/name@other@1.2.3",
            "./x".trim_start_matches("./"),
        ] {
            assert!(classify_reference(reference).is_err(), "{reference:?}");
        }
    }

    #[test]
    fn compatibility_operators_never_widen_exact_published_version_syntax() {
        for rejected in [
            "layer@>=1.2.3",
            "layer@=1.2.3",
            "layer@>=1.2.3 <2.0.0",
            "layer@^1.2.3",
            "layer@~1.2.3",
            "layer@1.2",
            "layer@v1.2.3",
            "layer@01.2.3",
            "layer@1.2.3-01",
            "layer@1.2.3 ",
            "layer@1.2.3\n",
        ] {
            assert!(
                matches!(classify_reference(rejected), Err(Error::Content(_))),
                "{rejected:?}"
            );
        }
        for version in [
            "0.0.0",
            "1.2.3",
            "1.2.3-beta.1+build.007",
            "999999999999999999999999999999.0.0",
        ] {
            let text = format!("layer@{version}");
            assert_eq!(
                classify_reference(&text).unwrap(),
                Reference::Published {
                    name: "layer",
                    version
                }
            );
        }
        assert!(validate_definition("exactVersion", &json!("=1.2.3")).is_err());
        assert!(validate_definition("releaseVersion", &json!("1.2.3+build")).is_err());
        assert!(validate_definition("releaseVersion", &json!("1.2.3-rc.1")).is_err());
    }

    #[test]
    fn dependency_shapes_order_and_unknown_fields_follow_complete_schema() {
        for dependencies in [json!([]), json!(["../shared", "layer@1.2.3", "../other"])] {
            let document = json!({"hydragen": "=0.1.0", "name": "layer", "dependencies": dependencies, "custom": {"dependencies": null}});
            let original = document.clone();
            validate(&document).unwrap();
            assert_eq!(document, original);
        }
        for dependencies in [
            Value::Null,
            json!({"layer": "../shared"}),
            json!([null]),
            json!([42]),
            json!([["layer", "1.2.3"]]),
            json!([{"source": "../shared"}]),
            json!(["layer@latest"]),
        ] {
            let failure = violation(
                validate(
                    &json!({"hydragen": "=0.1.0", "name": "layer", "dependencies": dependencies}),
                )
                .unwrap_err(),
            );
            assert!(failure.instance_path.starts_with("/dependencies"));
            assert_ne!(failure.kind, ViolationKind::NonBlank);
        }
    }

    #[test]
    fn altered_shared_definitions_control_classification_and_keep_accurate_diagnostics() {
        let mut schema = schema();
        schema["$defs"]["layerNameSyntax"]["pattern"] = json!("^prefix-");
        let validators = compile(&schema);
        assert!(validators.approved_name_max_length.is_none());
        let field = violation(validators.validate_field("name", "layer").unwrap_err());
        assert_eq!(field.kind, ViolationKind::Other);
        assert_eq!(field.schema_path, "/$defs/layerNameSyntax/pattern");
        assert_eq!(
            field,
            violation(
                validators
                    .validate(&json!({"hydragen": "=0.1.0", "name": "layer"}))
                    .unwrap_err()
            )
        );
        assert!(validators.classify_reference("layer@1.2.3").is_err());
        validators.validate_field("name", "prefix-layer").unwrap();
        assert!(validators.classify_reference("prefix-layer@1.2.3").is_ok());
        schema["$defs"]["exactVersionSuffix"]["pattern"] = json!("@special$");
        let validators = compile(&schema);
        assert_eq!(
            validators
                .classify_reference("prefix-layer@special")
                .unwrap(),
            Reference::Published {
                name: "prefix-layer",
                version: "special"
            }
        );
        assert!(validators.classify_reference("prefix-layer@1.2.3").is_err());
        assert!(matches!(
            validators.definition("unknown"),
            Err(Error::Setup { .. })
        ));
    }

    #[test]
    fn changed_name_policy_cannot_renew_unreviewed_specific_explanations() {
        let mut changed = schema();
        changed["$defs"]["layerNameSyntax"]["pattern"] = json!("^prefix-");
        // Even a matching annotation for a different policy is not evidence that
        // these reviewed explanations apply to its rejected values.
        let rules = json!([
            changed["$defs"]["layerName"],
            changed["$defs"]["layerNameSyntax"]
        ]);
        let digest = Sha256::digest(rules.to_string().as_bytes());
        let fingerprint: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        changed["x-hydragen-name-policy-sha256"] = json!(fingerprint);
        let validators = compile(&changed);
        assert!(validators.approved_name_max_length.is_none());
        validators.validate_field("name", "prefix-UPPER").unwrap();
        let failure = violation(validators.validate_field("name", "UPPER").unwrap_err());
        assert_eq!(failure.kind, ViolationKind::Other);
        assert_eq!(failure.schema_path, "/$defs/layerNameSyntax/pattern");
        assert!(failure.message.contains("^prefix-"));
    }

    #[test]
    fn diagnostic_approval_changes_explanations_never_name_acceptance() {
        let shipped = compile(&schema());
        let mut unapproved = schema();
        unapproved
            .as_object_mut()
            .unwrap()
            .remove("x-hydragen-name-policy-sha256");
        let unapproved = compile(&unapproved);
        for value in [
            "-",
            "0",
            "HT001",
            "my_project",
            "@team/.config",
            "@-/pkg",
            ".hidden",
            "café",
            "two words",
            "@",
            "a/b",
            "bad\nname",
            &"A".repeat(215),
            &"a".repeat(214),
        ] {
            assert_eq!(
                shipped.validate_field("name", value).is_ok(),
                unapproved.validate_field("name", value).is_ok(),
                "{value:?}"
            );
        }
    }

    #[test]
    fn changed_name_constraints_or_stale_approval_never_blame_blank_input() {
        let mut changed = schema();
        changed["$defs"]["layerName"]["allOf"][2]["maxLength"] = json!(3);
        let validators = compile(&changed);
        assert!(validators.approved_name_max_length.is_none());
        let failure = violation(validators.validate_field("name", "layer").unwrap_err());
        assert_eq!(failure.kind, ViolationKind::Other);
        assert_eq!(failure.keyword, "maxLength");
        assert!(failure.message.contains('3'));
        assert_eq!(
            failure,
            violation(
                validators
                    .validate(&json!({"hydragen": "=0.1.0", "name": "layer"}))
                    .unwrap_err()
            )
        );
        for approval in [
            None,
            Some(json!("stale")),
            Some(Value::Null),
            Some(json!(42)),
        ] {
            let mut changed = schema();
            match approval {
                Some(approval) => {
                    changed["x-hydragen-name-policy-sha256"] = approval;
                }
                None => {
                    changed
                        .as_object_mut()
                        .unwrap()
                        .remove("x-hydragen-name-policy-sha256");
                }
            }
            let validators = compile(&changed);
            assert!(validators.approved_name_max_length.is_none());
            let failure = violation(validators.validate_field("name", "Uppercase").unwrap_err());
            assert_eq!(failure.kind, ViolationKind::Other);
            assert_eq!(failure.keyword, "pattern");
            validators.validate_field("name", "layer").unwrap();
        }
    }

    #[test]
    fn nonblank_preserves_unicode_whitespace_semantics_for_both_engines() {
        let schema = schema();
        let blanks = [
            "",
            "\t",
            "\n",
            "\u{000b}",
            "\u{000c}",
            "\r",
            " ",
            "\u{0085}",
            "\u{00a0}",
            "\u{1680}",
            "\u{2000}",
            "\u{2001}",
            "\u{2002}",
            "\u{2003}",
            "\u{2004}",
            "\u{2005}",
            "\u{2006}",
            "\u{2007}",
            "\u{2008}",
            "\u{2009}",
            "\u{200a}",
            "\u{2028}",
            "\u{2029}",
            "\u{202f}",
            "\u{205f}",
            "\u{3000}",
            " \t\r\n\u{0085}\u{00a0}\u{2003}",
        ];
        let accepted = [
            "\u{feff}",
            "\u{200b}",
            "\u{180e}",
            "\0",
            " \u{0085}visible\u{2003} ",
            " Hydragène 水 🦀 ",
        ];
        for options in [
            jsonschema::options()
                .with_pattern_options(PatternOptions::fancy_regex().syntax(PatternSyntax::Engine)),
            jsonschema::options()
                .with_pattern_options(PatternOptions::regex().syntax(PatternSyntax::Engine)),
        ] {
            let validator = options
                .offline()
                .with_draft(Draft::Draft202012)
                .build(&schema["$defs"]["nonBlankString"])
                .unwrap();
            for field in ["author", "description", "$schema"] {
                for (texts, valid) in [(&blanks[..], false), (&accepted[..], true)] {
                    for text in texts {
                        let mut document = json!({"hydragen": "=0.1.0", "name": "layer"});
                        document[field] = json!(text);
                        assert_eq!(validator.is_valid(&json!(text)), valid, "{field}={text:?}");
                        assert_eq!(validate(&document).is_ok(), valid, "{field}={text:?}");
                        assert_eq!(
                            validate_field(field, text).is_ok(),
                            valid,
                            "{field}={text:?}"
                        );
                        assert_eq!(document[field], json!(text));
                        if !valid {
                            let root = violation(validate(&document).unwrap_err());
                            let field_error = violation(validate_field(field, text).unwrap_err());
                            assert_eq!(root.kind, ViolationKind::NonBlank);
                            assert_eq!(field_error, root);
                        }
                    }
                }
            }
            for text in blanks {
                let root =
                    violation(validate(&json!({"hydragen": "=0.1.0", "name": text})).unwrap_err());
                let field = violation(validate_field("name", text).unwrap_err());
                assert_eq!(root, field);
                assert_eq!(field.kind, ViolationKind::NonBlank);
            }
            for text in accepted {
                assert!(validator.is_valid(&json!(text)), "{text:?}");
            }
        }
    }

    #[test]
    fn complete_documents_preserve_the_metadata_contract() {
        for document in [
            json!({"hydragen": "=0.1.0", "name": "layer"}),
            json!({"hydragen": "=0.1.0", "name": "layer", "author": "person"}),
            json!({"hydragen": "=0.1.0", "name": "layer", "description": "purpose"}),
            json!({"hydragen": "=0.1.0", "name": "layer", "author": "person", "description": "purpose"}),
            json!({"hydragen": "=0.1.0", "name": "layer", "$schema": "https://unavailable.invalid/schema.json", "extra": {"array": [null, false, 42]}}),
            json!({"hydragen": "=0.1.0", "name": "layer", "$schema": "file:///unavailable/schema.json"}),
        ] {
            let original = document.clone();
            validate(&document).unwrap();
            assert_eq!(document, original);
        }
        for document in [
            Value::Null,
            json!(false),
            json!(1),
            json!("layer"),
            json!([]),
        ] {
            let failure = violation(validate(&document).unwrap_err());
            assert_eq!(failure.kind, ViolationKind::Type);
            assert_eq!(failure.instance_path, "");
            assert_eq!(failure.keyword, "type");
        }
        let missing = violation(validate(&json!({})).unwrap_err());
        assert_eq!(
            missing.kind,
            ViolationKind::Required {
                property: "name".to_owned()
            }
        );
        assert_eq!(missing.instance_path, "");
        assert_eq!(missing.schema_path, "/required");
        assert_eq!(missing.keyword, "required");
        assert!(missing.message.contains("name"));
        for field in FIELDS {
            for value in [Value::Null, json!(false), json!(1), json!([]), json!({})] {
                let mut document = json!({"hydragen": "=0.1.0", "name": "layer"});
                document[field] = value;
                let failure = violation(validate(&document).unwrap_err());
                let missing_author_name = field == "author" && document[field].is_object();
                assert_eq!(
                    failure.kind,
                    if missing_author_name {
                        ViolationKind::Required {
                            property: "name".into(),
                        }
                    } else {
                        ViolationKind::Type
                    }
                );
                assert_eq!(failure.instance_path, format!("/{field}"));
                assert_eq!(
                    failure.keyword,
                    if missing_author_name {
                        "required"
                    } else {
                        "type"
                    }
                );
            }
        }
    }

    #[test]
    fn changed_field_constraint_applies_to_field_and_complete_content() {
        let mut schema = schema();
        schema["properties"]["name"]["maxLength"] = json!(3);
        let validators = compile(&schema);
        validators.validate_field("name", "abc").unwrap();
        validators
            .validate(&json!({"hydragen": "=0.1.0", "name": "abc"}))
            .unwrap();
        let field = violation(validators.validate_field("name", "abcd").unwrap_err());
        let root = violation(
            validators
                .validate(&json!({"hydragen": "=0.1.0", "name": "abcd"}))
                .unwrap_err(),
        );
        assert_eq!(field, root);
        assert_eq!(field.instance_path, "/name");
        assert_eq!(field.keyword, "maxLength");
        assert_eq!(field.kind, ViolationKind::Other);
        assert!(field.message.contains('3'));
    }

    #[test]
    fn unrelated_pattern_failure_is_not_labelled_nonblank() {
        let mut schema = schema();
        schema["properties"]["name"]["pattern"] = json!("^prefix-");
        let validators = compile(&schema);
        let field = violation(validators.validate_field("name", "visible").unwrap_err());
        let root = violation(
            validators
                .validate(&json!({"hydragen": "=0.1.0", "name": "visible"}))
                .unwrap_err(),
        );
        assert_eq!(field, root);
        assert_eq!(field.kind, ViolationKind::Other);
        assert_eq!(field.keyword, "pattern");
        assert_eq!(field.schema_path, "/properties/name/pattern");
    }

    #[test]
    fn changed_named_pattern_without_new_approval_uses_generic_feedback() {
        let mut schema = schema();
        let approval = schema.pointer(NONBLANK_APPROVAL_PATH).unwrap().clone();
        schema["$defs"]["nonBlankString"]["pattern"] = json!("^prefix-");
        let validators = compile(&schema);
        assert!(validators.approved_nonblank_pattern.is_none());
        assert_eq!(schema.pointer(NONBLANK_APPROVAL_PATH), Some(&approval));
        for field in FIELDS {
            let mut document = json!({"hydragen": "=0.1.0", "name": "prefix-layer"});
            document[field] = json!("visible");
            let field_error = violation(validators.validate_field(field, "visible").unwrap_err());
            let root_error = violation(validators.validate(&document).unwrap_err());
            assert_eq!(field_error, root_error);
            assert_eq!(field_error.kind, ViolationKind::Other);
            assert_eq!(field_error.keyword, "pattern");
            assert_eq!(field_error.schema_path, NONBLANK_PATTERN_PATH);
            validators.validate_field(field, "prefix-visible").unwrap();
            document[field] = json!("prefix-visible");
            validators.validate(&document).unwrap();
        }
    }

    #[test]
    fn missing_or_stale_approval_changes_feedback_not_validity() {
        let shipped = compile(&schema());
        assert!(shipped.approved_nonblank_pattern.is_some());
        for approval in [
            None,
            Some(json!("stale")),
            Some(Value::Null),
            Some(json!(42)),
        ] {
            let mut schema = schema();
            let definition = schema["$defs"]["nonBlankString"].as_object_mut().unwrap();
            match approval {
                Some(approval) => {
                    definition.insert("x-hydragen-nonblank-pattern-sha256".to_owned(), approval);
                }
                None => {
                    definition.remove("x-hydragen-nonblank-pattern-sha256");
                }
            }
            let validators = compile(&schema);
            assert!(validators.approved_nonblank_pattern.is_none());
            for field in FIELDS {
                for text in ["", "\u{0085}", " \t\u{00a0}\u{2003}"] {
                    let mut document = json!({"hydragen": "=0.1.0", "name": "layer"});
                    document[field] = json!(text);
                    let approved = violation(shipped.validate_field(field, text).unwrap_err());
                    assert_eq!(approved.kind, ViolationKind::NonBlank);
                    let field_error =
                        violation(validators.validate_field(field, text).unwrap_err());
                    let root_error = violation(validators.validate(&document).unwrap_err());
                    assert_eq!(field_error, root_error);
                    assert_eq!(field_error.kind, ViolationKind::Other);
                    assert_eq!(field_error.keyword, approved.keyword);
                    assert_eq!(field_error.schema_path, approved.schema_path);
                    assert_eq!(field_error.message, approved.message);
                }
                let accepted = if field == "name" {
                    &["visible"][..]
                } else {
                    &["visible", "\u{feff}", " 水🦀 "][..]
                };
                for text in accepted {
                    let mut document = json!({"hydragen": "=0.1.0", "name": "layer"});
                    document[field] = json!(text);
                    validators.validate_field(field, text).unwrap();
                    validators.validate(&document).unwrap();
                }
            }
        }
    }

    #[test]
    fn whole_object_constraints_remain_independent_of_field_feedback() {
        let mut schema = schema();
        schema["dependentRequired"] = json!({"author": ["description"]});
        let validators = compile(&schema);
        validators.validate_field("name", "layer").unwrap();
        validators.validate_field("author", "person").unwrap();
        let error = violation(
            validators
                .validate(&json!({"hydragen": "=0.1.0", "name": "layer", "author": "person"}))
                .unwrap_err(),
        );
        assert_eq!(error.keyword, "required");
        assert_eq!(
            error.kind,
            ViolationKind::Required {
                property: "description".to_owned()
            }
        );
        assert_eq!(error.instance_path, "");
        validators
            .validate(&json!({"hydragen": "=0.1.0", "name": "layer", "author": "person", "description": "purpose"}))
            .unwrap();
    }

    #[test]
    fn malformed_or_invalid_schema_is_an_owned_setup_failure() {
        for source in ["{", "null", r#"{"type":42}"#, r#"{"required":[42]}"#] {
            let error = Validators::compile(source).err().expect("must fail");
            assert!(matches!(error, Error::Setup { .. }));
            assert_eq!(error.clone(), error);
            assert!(
                error
                    .to_string()
                    .contains("Internal layer manifest schema error")
            );
        }
        let error = Validators::compile(r#"{"type":42}"#).err().unwrap();
        let Error::Setup {
            detail: Some(detail),
            ..
        } = error
        else {
            panic!("expected structured invalid-schema detail");
        };
        assert_eq!(detail.instance_path, "/type");
        assert!(!detail.keyword.is_empty());
        assert!(!detail.schema_path.is_empty());
        assert!(!detail.message.is_empty());
        let mut schema = schema();
        schema["properties"]["name"]["pattern"] = json!("[");
        assert!(matches!(
            Validators::compile(&schema.to_string()),
            Err(Error::Setup { .. })
        ));
    }

    #[test]
    fn external_http_and_file_references_fail_offline() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("external.schema.json");
        std::fs::write(&path, r#"{"type":"string"}"#).unwrap();
        // A Windows path needs forward slashes and a leading slash before its
        // drive letter. Encode spaces and other URI-sensitive path characters
        // so this tests retrieval refusal, not malformed-reference rejection.
        let native_path = path.to_str().unwrap().replace('\\', "/");
        let mut existing_file_uri = String::from("file://");
        if !native_path.starts_with('/') {
            existing_file_uri.push('/');
        }
        for byte in native_path.bytes() {
            if byte.is_ascii_alphanumeric() || b"/:-._~".contains(&byte) {
                existing_file_uri.push(char::from(byte));
            } else {
                use std::fmt::Write as _;
                write!(existing_file_uri, "%{byte:02X}").unwrap();
            }
        }
        for uri in [
            "http://unavailable.invalid/schema.json",
            "https://unavailable.invalid/schema.json",
            "file:///unavailable/schema.json",
            &existing_file_uri,
        ] {
            let mut schema = schema();
            schema["properties"]["name"]["$ref"] = json!(uri);
            let error = Validators::compile(&schema.to_string())
                .err()
                .expect("must not resolve external references");
            assert!(matches!(error, Error::Setup { .. }));
            assert!(error.to_string().contains(uri));
            assert!(
                error
                    .to_string()
                    .contains("External schema retrieval is disabled"),
                "{uri}: {error}"
            );
        }
    }

    #[test]
    fn content_errors_outlive_the_document_and_keep_their_source() {
        let error = {
            let document = json!({"hydragen": "=0.1.0", "name": "layer", "description": null});
            validate(&document).unwrap_err()
        };
        let cloned = error.clone();
        assert_eq!(error, cloned);
        let failure = violation(cloned);
        assert_eq!(failure.instance_path, "/description");
        assert_eq!(failure.keyword, "type");
        assert_eq!(failure.kind, ViolationKind::Type);
        assert!(std::error::Error::source(&error).is_some());
        assert!(error.to_string().contains("/description (type)"));
    }

    #[test]
    fn unavailable_definitions_and_unknown_selectors_fail_explicitly() {
        for definition in DEFINITIONS {
            let mut schema = schema();
            schema["$defs"].as_object_mut().unwrap().remove(definition);
            assert!(matches!(
                Validators::compile(&schema.to_string()),
                Err(Error::Setup { .. })
            ));
        }
        for field in FIELDS.into_iter().chain(["dependencies"]) {
            let mut schema = schema();
            schema["properties"].as_object_mut().unwrap().remove(field);
            let error = Validators::compile(&schema.to_string())
                .err()
                .expect("missing field definition");
            assert!(matches!(error, Error::Setup { .. }));
            assert!(error.to_string().contains(&format!("/properties/{field}")));
        }
        let mut missing_target = schema();
        missing_target["properties"]["name"]["$ref"] = json!("#/$defs/missing");
        assert!(matches!(
            Validators::compile(&missing_target.to_string()),
            Err(Error::Setup { .. })
        ));
        let mut missing_nonblank = schema();
        missing_nonblank["$defs"]
            .as_object_mut()
            .unwrap()
            .remove("nonBlankString");
        assert!(matches!(
            Validators::compile(&missing_nonblank.to_string()),
            Err(Error::Setup { .. })
        ));
        for field in ["unknown", "", "name/type"] {
            let error = validate_field(field, "valid").unwrap_err();
            assert!(matches!(error, Error::Setup { .. }));
            assert!(
                error
                    .to_string()
                    .contains("Unknown layer manifest schema field selector")
            );
        }
    }

    #[test]
    fn successful_initialization_is_cached() {
        let cache = OnceLock::new();
        let first = cached(&cache, SCHEMA).unwrap();
        // An invalid second source cannot replace or recompile a successful result.
        let second = cached(&cache, "not JSON").unwrap();
        assert!(std::ptr::eq(first, second));
        second.validate_field("name", "layer").unwrap();
        assert!(std::ptr::eq(
            cached(&VALIDATORS, SCHEMA).unwrap(),
            cached(&VALIDATORS, SCHEMA).unwrap()
        ));
    }

    #[test]
    fn initialization_failure_is_cached() {
        let mut external = schema();
        external["properties"]["name"]["$ref"] = json!("https://unavailable.invalid/schema.json");
        for source in ["not JSON", r#"{"type":42}"#, &external.to_string()] {
            let cache = OnceLock::new();
            let first = cached(&cache, source).err().expect("invalid schema");
            // A valid second source must not retry a failed initialization.
            let second = cached(&cache, SCHEMA).err().expect("cached failure");
            assert_eq!(first, second);
            assert!(matches!(first, Error::Setup { .. }));
        }
    }
}
