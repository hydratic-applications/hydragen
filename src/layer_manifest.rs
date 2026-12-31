//! Read-only layer manifest discovery, selected-only loading, and shared metadata codecs.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::diagnostic_text::display;
use crate::{Author, Metadata};

mod decode;
pub mod edit;
mod encode;
pub mod reporting;
pub mod schema;

pub use encode::encode_document;

/// Decode one strict JSON value, retaining the recursive duplicate-key guard.
/// This is syntax only; callers validate answer shape and constraints separately.
pub fn decode_json_value(text: &str) -> Result<Value, String> {
    decode::strict_json(text)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayerManifestFormat {
    #[default]
    Yaml,
    Yml,
    Toml,
    Json,
    Jsonc,
}

impl LayerManifestFormat {
    /// Supported choices, from highest to lowest discovery priority.
    pub const ALL: [Self; 5] = [Self::Yaml, Self::Yml, Self::Toml, Self::Json, Self::Jsonc];

    pub const fn extension(self) -> &'static str {
        match self {
            Self::Yaml => "yaml",
            Self::Yml => "yml",
            Self::Toml => "toml",
            Self::Json => "json",
            Self::Jsonc => "jsonc",
        }
    }

    pub const fn filename(self) -> &'static str {
        match self {
            Self::Yaml => "layer.yaml",
            Self::Yml => "layer.yml",
            Self::Toml => "layer.toml",
            Self::Json => "layer.json",
            Self::Jsonc => "layer.jsonc",
        }
    }
}

impl fmt::Display for LayerManifestFormat {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.extension())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayerManifestCandidate {
    pub path: PathBuf,
    pub format: LayerManifestFormat,
}

/// An observation, not a reservation. Retain it to report duplicates even if loading fails.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayerManifestDiscovery {
    pub directory: PathBuf,
    pub candidates: Vec<LayerManifestCandidate>,
}

impl LayerManifestDiscovery {
    pub fn selected(&self) -> Option<&LayerManifestCandidate> {
        self.candidates.first()
    }

    pub fn has_duplicates(&self) -> bool {
        self.candidates.len() > 1
    }

    pub fn load(&self) -> Result<LoadedLayerManifest, LayerManifestError> {
        load(self)
    }
}

/// Inspect only the supported names in this directory, without reading their contents.
pub fn discover(directory: &Path) -> Result<LayerManifestDiscovery, LayerManifestError> {
    let mut candidates = Vec::new();
    for format in LayerManifestFormat::ALL {
        let path = directory.join(format.filename());
        match fs::symlink_metadata(&path) {
            Ok(_) => candidates.push(LayerManifestCandidate { path, format }),
            Err(source) if source.kind() == io::ErrorKind::NotFound => {}
            Err(source) => {
                return Err(LayerManifestError::Io {
                    action: "inspect layer manifest path",
                    path,
                    source,
                });
            }
        }
    }
    Ok(LayerManifestDiscovery {
        directory: directory.to_owned(),
        candidates,
    })
}

#[derive(Debug)]
pub struct LoadedLayerManifest {
    pub path: PathBuf,
    pub format: LayerManifestFormat,
    pub metadata: Metadata,
    /// The actual accepted `hydragen` declaration, never an inferred or generated load default.
    pub compatibility: String,
    /// Complete JSON-compatible data, including uninterpreted additional fields.
    pub document: Value,
    /// Original UTF-8 text, including comments, formatting, and line endings.
    pub source: String,
    /// Independent normalized validators; authored data and bytes remain untouched.
    pub questions: crate::questions::schema::CompiledQuestions,
}

/// Guarded syntax observation, without a claim that metadata or content is valid.
/// Only operation-specific code may decide which content facts it requires.
#[derive(Clone, Debug)]
pub struct DecodedLayerManifest {
    pub path: PathBuf,
    pub format: LayerManifestFormat,
    pub document: Value,
    pub source: String,
}

pub(crate) fn observe(
    discovery: &LayerManifestDiscovery,
) -> Result<DecodedLayerManifest, LayerManifestError> {
    let (candidate, source) = read_selected(discovery)?;
    observe_source(&candidate.path, candidate.format, source)
}

pub(crate) fn observe_source(
    path: &Path,
    format: LayerManifestFormat,
    source: String,
) -> Result<DecodedLayerManifest, LayerManifestError> {
    let document =
        decode::document(&source, format).map_err(|message| LayerManifestError::Decode {
            path: path.to_owned(),
            format,
            message,
        })?;
    Ok(DecodedLayerManifest {
        path: path.to_owned(),
        format,
        document,
        source,
    })
}

/// Read only the candidate selected by the original observation. Never retry a lower priority.
pub fn load(discovery: &LayerManifestDiscovery) -> Result<LoadedLayerManifest, LayerManifestError> {
    ensure_compatibility_ready(discovery)?;
    let (candidate, text) = read_selected(discovery)?;
    parse_source(&candidate.path, candidate.format, text)
}

fn ensure_compatibility_ready(
    discovery: &LayerManifestDiscovery,
) -> Result<(), LayerManifestError> {
    crate::compatibility::ensure_ready().map_err(|source| LayerManifestError::Metadata {
        path: discovery.selected().map_or_else(
            || discovery.directory.clone(),
            |candidate| candidate.path.clone(),
        ),
        source: MetadataError::Schema(source),
    })
}

/// Shared selected-only I/O, without validation or eligibility policy.
/// Callers prepare their required schema/runtime machinery before reading.
fn read_selected(
    discovery: &LayerManifestDiscovery,
) -> Result<(&LayerManifestCandidate, String), LayerManifestError> {
    let candidate = discovery
        .selected()
        .ok_or_else(|| LayerManifestError::Missing {
            directory: discovery.directory.clone(),
        })?;
    let path = &candidate.path;
    let io_error = |source| LayerManifestError::Io {
        action: "read layer manifest",
        path: path.clone(),
        source,
    };
    // Follow symlinks, but do not intentionally open special files such as FIFOs.
    if !fs::metadata(path).map_err(io_error)?.is_file() {
        return Err(LayerManifestError::NotRegular { path: path.clone() });
    }
    // The string API rejects invalid UTF-8 before any parser can replace or reinterpret it.
    let text = fs::read_to_string(path).map_err(io_error)?;
    Ok((candidate, text))
}

/// A source identity observation, not a fully loaded layer. Question definitions
/// have not been compiled and no dependency relationships have been inspected.
#[derive(Clone, Debug)]
pub struct LayerIdentity {
    pub path: PathBuf,
    pub format: LayerManifestFormat,
    pub name: String,
}

/// Read only the selected source, using guarded decoding, maintained structural
/// validation, and offline answer associations. Deliberately excludes question
/// compilation; normal `load`, `parse_source`, and public validation are unchanged.
pub fn load_identity(
    discovery: &LayerManifestDiscovery,
) -> Result<LayerIdentity, LayerManifestError> {
    ensure_compatibility_ready(discovery)?;
    let (candidate, source) = read_selected(discovery)?;
    let observed = observe_source(&candidate.path, candidate.format, source)?;
    check_observed_compatibility(&observed)?;
    let document = observed.document;
    schema::validate_identity_content(&document).map_err(|source| {
        LayerManifestError::Metadata {
            path: candidate.path.clone(),
            source: MetadataError::from(source),
        }
    })?;
    let metadata = extract_metadata(&document).map_err(|source| LayerManifestError::Metadata {
        path: candidate.path.clone(),
        source,
    })?;
    Ok(LayerIdentity {
        path: candidate.path.clone(),
        format: candidate.format,
        name: metadata.name,
    })
}

/// Decode and operationally load in-memory source with exactly the loading rules.
/// Compatibility is checked before complete content validation or source questions.
/// The path is diagnostic context only: this operation never accesses the filesystem.
pub fn parse_source(
    path: &Path,
    format: LayerManifestFormat,
    source: String,
) -> Result<LoadedLayerManifest, LayerManifestError> {
    crate::compatibility::ensure_ready().map_err(|source| LayerManifestError::Metadata {
        path: path.to_owned(),
        source: MetadataError::Schema(source),
    })?;
    let observed = observe_source(path, format, source)?;
    check_observed_compatibility(&observed)?;
    let document = observed.document;
    let (metadata, questions) = validate_content(path, &document)?;
    Ok(LoadedLayerManifest {
        path: path.to_owned(),
        format,
        metadata,
        compatibility: document["hydragen"]
            .as_str()
            .expect("validated hydragen declaration")
            .to_owned(),
        document,
        source: observed.source,
        questions,
    })
}

/// Complete content checks shared by operational loading (after eligibility)
/// and reporting. Offline answer associations and question compilation must not
/// be skipped by either route.
fn validate_content(
    path: &Path,
    document: &Value,
) -> Result<(Metadata, crate::questions::schema::CompiledQuestions), LayerManifestError> {
    let questions =
        schema::validate_and_compile(document).map_err(|source| LayerManifestError::Metadata {
            path: path.to_owned(),
            source: MetadataError::from(source),
        })?;
    let metadata = extract_metadata(document).map_err(|source| LayerManifestError::Metadata {
        path: path.to_owned(),
        source,
    })?;
    Ok((metadata, questions))
}

/// Check operational eligibility without requiring unrelated metadata, questions,
/// or answer associations to be valid. Raw observations remain content-only.
pub fn check_observed_compatibility(
    observed: &DecodedLayerManifest,
) -> Result<(), LayerManifestError> {
    crate::compatibility::check_document(&observed.document).map_err(|source| {
        LayerManifestError::Compatibility {
            path: observed.path.clone(),
            name: validated_document_name(&observed.document),
            source,
        }
    })
}

/// Early diagnostics may name only the current document's independently valid
/// name. Missing or invalid names must not mask the compatibility failure.
fn validated_document_name(document: &Value) -> Option<String> {
    document
        .get("name")
        .and_then(Value::as_str)
        .filter(|name| schema::validate_field("name", name).is_ok())
        .map(str::to_owned)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MetadataError {
    NotObject,
    MissingField { field: &'static str },
    NotString { field: &'static str },
    Blank { field: &'static str },
    InvalidName { guidance: String },
    Schema(schema::Error),
}

/// Known root properties are diagnostic wiring, not independently maintained rules.
fn metadata_field(path: &str) -> Option<&'static str> {
    match path {
        "/name" => Some("name"),
        "/author" => Some("author"),
        "/description" => Some("description"),
        "/$schema" => Some("$schema"),
        _ => None,
    }
}

impl From<schema::Error> for MetadataError {
    fn from(error: schema::Error) -> Self {
        if let schema::Error::Content(violation) = &error {
            match &violation.kind {
                schema::ViolationKind::Name { guidance } if violation.instance_path == "/name" => {
                    return Self::InvalidName {
                        guidance: guidance.clone(),
                    };
                }
                schema::ViolationKind::Type if violation.instance_path.is_empty() => {
                    return Self::NotObject;
                }
                schema::ViolationKind::Required { property }
                    if violation.instance_path.is_empty() =>
                {
                    if let Some(field) = metadata_field(&format!("/{property}")) {
                        return Self::MissingField { field };
                    }
                }
                schema::ViolationKind::Type | schema::ViolationKind::NonBlank => {
                    // Author is a string/object union, not a string-only field.
                    if violation.instance_path == "/author"
                        && violation.kind == schema::ViolationKind::Type
                    {
                        return Self::Schema(error);
                    }
                    if let Some(field) = metadata_field(&violation.instance_path) {
                        return if violation.kind == schema::ViolationKind::NonBlank {
                            Self::Blank { field }
                        } else {
                            Self::NotString { field }
                        };
                    }
                }
                _ => {}
            }
        }
        Self::Schema(error)
    }
}

impl fmt::Display for MetadataError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotObject => {
                formatter.write_str("Layer manifest must be one object/mapping document.")
            }
            Self::MissingField { field } => {
                write!(formatter, "Missing required metadata field '{field}'.")
            }
            Self::NotString { field } => {
                write!(formatter, "Metadata field '{field}' must be a string.")
            }
            Self::Blank { field } => write!(
                formatter,
                "Metadata field '{field}' must contain at least one non-whitespace character."
            ),
            Self::Schema(source) => source.fmt(formatter),
            Self::InvalidName { guidance } => {
                write!(
                    formatter,
                    "Metadata field 'name' is invalid. {}",
                    display(guidance)
                )
            }
        }
    }
}

impl std::error::Error for MetadataError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Schema(source) => Some(source),
            _ => None,
        }
    }
}

/// The common field rule used by file validation, init flags, defaults, and guided answers.
pub fn validate_field(field: &'static str, value: &str) -> Result<(), MetadataError> {
    schema::validate_field(field, value).map_err(MetadataError::from)
}

/// Validate complete parsed content, including ordered compatibility bounds, without
/// claiming running-version support. This authoring API never fills missing fields,
/// normalises strings, or grants permission to process or write a layer.
pub fn validate_document(document: &Value) -> Result<Metadata, MetadataError> {
    schema::validate(document).map_err(MetadataError::from)?;
    extract_metadata(document)
}

fn extract_metadata(document: &Value) -> Result<Metadata, MetadataError> {
    // Validation is authoritative. These conversions only defend extraction if
    // the schema's supported shapes ever diverge from the typed metadata view.
    let object = document.as_object().ok_or(MetadataError::NotObject)?;
    let field_value = |field: &'static str| -> Result<Option<String>, MetadataError> {
        object
            .get(field)
            .map(|value| {
                let text = value.as_str().ok_or(MetadataError::NotString { field })?;
                Ok(text.to_owned())
            })
            .transpose()
    };
    Ok(Metadata {
        name: field_value("name")?.ok_or(MetadataError::MissingField { field: "name" })?,
        author: object
            .get("author")
            .map(|value| {
                serde_json::from_value::<Author>(value.clone()).map_err(|error| {
                    MetadataError::Schema(schema::Error::Setup {
                        message: format!("Validated author cannot be extracted: {error}"),
                        detail: None,
                    })
                })
            })
            .transpose()?,
        description: field_value("description")?,
    })
}

#[derive(Debug)]
pub enum LayerManifestError {
    Compatibility {
        path: PathBuf,
        /// Only an independently schema-valid name is used in early diagnostics.
        name: Option<String>,
        source: crate::compatibility::Error,
    },
    Missing {
        directory: PathBuf,
    },
    Io {
        action: &'static str,
        path: PathBuf,
        source: io::Error,
    },
    NotRegular {
        path: PathBuf,
    },
    Decode {
        path: PathBuf,
        format: LayerManifestFormat,
        message: String,
    },
    Metadata {
        path: PathBuf,
        source: MetadataError,
    },
}

impl fmt::Display for LayerManifestError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Compatibility { path, source, .. } => write!(
                formatter,
                "Cannot process layer manifest '{}': {source}",
                display(path.display())
            ),
            Self::Missing { directory } => write!(
                formatter,
                "No layer manifest found in '{}'; expected one of: {}.",
                display(directory.display()),
                crate::inline_list::Conjunction::Or
                    .join(&LayerManifestFormat::ALL.map(LayerManifestFormat::filename))
            ),
            Self::Io {
                action,
                path,
                source,
            } => write!(
                formatter,
                "Could not {action} '{}': {}",
                display(path.display()),
                display(source)
            ),
            Self::NotRegular { path } => write!(
                formatter,
                "Could not read layer manifest '{}': target must be a regular file (or a symlink to one).",
                display(path.display())
            ),
            Self::Decode {
                path,
                format,
                message,
            } => write!(
                formatter,
                "Could not decode {format} layer manifest '{}': {}",
                display(path.display()),
                display(message)
            ),
            Self::Metadata { path, source } => {
                write!(
                    formatter,
                    "Invalid layer manifest '{}': {source}",
                    display(path.display())
                )
            }
        }
    }
}

impl std::error::Error for LayerManifestError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Compatibility { source, .. } => Some(source),
            Self::Io { source, .. } => Some(source),
            Self::Metadata { source, .. } => Some(source),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub enum EncodeError {
    Metadata(MetadataError),
    Serialization {
        format: LayerManifestFormat,
        message: String,
    },
}

impl fmt::Display for EncodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Metadata(source) => source.fmt(formatter),
            Self::Serialization { format, message } => write!(
                formatter,
                "Could not serialise {format} layer manifest: {}",
                display(message)
            ),
        }
    }
}

impl std::error::Error for EncodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Metadata(source) => Some(source),
            _ => None,
        }
    }
}

/// Build a complete init document from descriptive input and the executable's baseline.
/// This never repairs or supplies defaults for an existing layer manifest.
pub fn init_document(metadata: &Metadata) -> Result<Value, EncodeError> {
    let mut value = serde_json::to_value(metadata).map_err(|error| EncodeError::Serialization {
        format: LayerManifestFormat::Json,
        message: error.to_string(),
    })?;
    let compatibility = crate::compatibility::init_requirement()
        .map_err(|error| EncodeError::Metadata(MetadataError::Schema(error)))?;
    value["hydragen"] = Value::String(compatibility.to_owned());
    Ok(value)
}

/// Generate and encode a complete init document, validating before any file is opened.
pub fn encode_metadata(
    metadata: &Metadata,
    format: LayerManifestFormat,
) -> Result<Vec<u8>, EncodeError> {
    let value = init_document(metadata)?;
    crate::compatibility::check_document(&value).map_err(|error| {
        EncodeError::Metadata(MetadataError::Schema(match error {
            crate::compatibility::Error::Schema(error) => error,
            other => schema::Error::Setup {
                message: format!("Generated init document is unsupported: {other}"),
                detail: None,
            },
        }))
    })?;
    encode_document(&value, format)
}

#[cfg(test)]
mod compatibility_tests {
    use super::*;
    use crate::compatibility::{self, Error as CompatibilityError};
    use serde_json::json;

    #[test]
    fn raw_observation_is_content_only_but_identity_loading_requires_eligibility() {
        for document in [
            json!({"name":"example"}),
            json!({"name":"example","hydragen":"=99.0.0","author":false}),
        ] {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join("layer.json");
            fs::write(&path, document.to_string()).unwrap();
            let discovery = discover(root.path()).unwrap();
            let observed = observe(&discovery).unwrap();
            assert_eq!(observed.document, document);
            assert!(matches!(
                check_observed_compatibility(&observed),
                Err(LayerManifestError::Compatibility { .. })
            ));
            assert!(matches!(
                load_identity(&discovery),
                Err(LayerManifestError::Compatibility { .. })
            ));
            assert!(matches!(
                load(&discovery),
                Err(LayerManifestError::Compatibility { .. })
            ));
            assert_eq!(fs::read_to_string(&path).unwrap(), document.to_string());
        }
        let observed = observe_source(
            Path::new("layer.json"),
            LayerManifestFormat::Json,
            json!({"name":false,"hydragen":concat!("=", env!("CARGO_PKG_VERSION")),"questions":[false]}).to_string(),
        )
        .unwrap();
        check_observed_compatibility(&observed).unwrap();
        assert!(validate_document(&observed.document).is_err());
    }

    #[test]
    fn all_operational_decoders_require_compatibility_without_repair() {
        for (format, source) in [
            (LayerManifestFormat::Yaml, "name: example\n"),
            (LayerManifestFormat::Yml, "name: example\n"),
            (LayerManifestFormat::Toml, "name = 'example'\n"),
            (LayerManifestFormat::Json, r#"{"name":"example"}"#),
            (
                LayerManifestFormat::Jsonc,
                "{/* comment */\"name\":\"example\"}",
            ),
        ] {
            let error =
                parse_source(Path::new(format.filename()), format, source.into()).unwrap_err();
            assert!(matches!(
                error,
                LayerManifestError::Compatibility {
                    source: CompatibilityError::Schema(schema::Error::Content(ref violation)), ..
                } if matches!(&violation.kind, schema::ViolationKind::Required { property } if property == "hydragen")
            ));
            assert!(validate_document(&json!({"name":"example"})).is_err());
        }
    }

    #[test]
    fn former_key_only_is_missing_hydragen_in_every_format() {
        let document = json!({"name":"example","compatibility":"=0.1.0"});
        assert!(matches!(
            validate_document(&document),
            Err(MetadataError::Schema(schema::Error::Content(ref violation)))
                if matches!(&violation.kind, schema::ViolationKind::Required { property } if property == "hydragen")
        ));
        assert!(matches!(
            schema::validate_field("compatibility", "=0.1.0"),
            Err(schema::Error::Setup { .. })
        ));
        for (format, source) in [
            (
                LayerManifestFormat::Yaml,
                "name: example\ncompatibility: '=0.1.0'\n",
            ),
            (
                LayerManifestFormat::Yml,
                "name: example\ncompatibility: '=0.1.0'\n",
            ),
            (
                LayerManifestFormat::Toml,
                "name = 'example'\ncompatibility = '=0.1.0'\n",
            ),
            (
                LayerManifestFormat::Json,
                r#"{"name":"example","compatibility":"=0.1.0"}"#,
            ),
            (
                LayerManifestFormat::Jsonc,
                "{/* former key */\"name\":\"example\",\"compatibility\":\"=0.1.0\"}",
            ),
        ] {
            assert!(matches!(
                parse_source(Path::new(format.filename()), format, source.into()),
                Err(LayerManifestError::Compatibility {
                    source: CompatibilityError::Schema(schema::Error::Content(ref violation)), ..
                }) if matches!(&violation.kind, schema::ViolationKind::Required { property } if property == "hydragen")
            ));
        }
        assert!(document.get("hydragen").is_none());
    }

    #[test]
    fn valid_former_key_never_rescues_invalid_or_unmet_hydragen() {
        for value in [
            Value::Null,
            json!(42),
            json!("^1.2.3"),
            json!(">=2.0.0 <1.0.0"),
            json!("=99.0.0"),
        ] {
            let document = json!({
                "name":"example",
                "hydragen":value,
                "compatibility":compatibility::init_requirement().unwrap()
            });
            let error = parse_source(
                Path::new("layer.json"),
                LayerManifestFormat::Json,
                document.to_string(),
            )
            .unwrap_err();
            match error {
                LayerManifestError::Compatibility {
                    source: CompatibilityError::Schema(schema::Error::Content(violation)),
                    ..
                } => {
                    assert_ne!(value, "=99.0.0");
                    assert_eq!(violation.instance_path, "/hydragen");
                    assert!(schema::validate_value("hydragen", &value).is_err());
                }
                LayerManifestError::Compatibility {
                    source: CompatibilityError::Unsupported { requirement, .. },
                    ..
                } => {
                    assert_eq!(value, "=99.0.0");
                    assert_eq!(requirement, "=99.0.0");
                }
                other => panic!("expected failure of the actual 'hydragen' declaration: {other:?}"),
            }
        }
    }

    #[test]
    fn former_key_extra_is_uninterpreted_and_preserved_by_canonical_updates() {
        for extra in [
            json!(false),
            json!(42),
            json!("not a requirement"),
            json!(["=99.0.0", ">=9.0.0 <1.0.0"]),
            json!({"compatibility":"literal","hydragen":"also literal"}),
        ] {
            for format in LayerManifestFormat::ALL {
                let document = json!({
                    "name":"example",
                    "hydragen":compatibility::init_requirement().unwrap(),
                    "dependencies":[],
                    "questions":{},
                    "answers":{},
                    "a-extra":"first",
                    "compatibility":extra,
                    "z-extra":"last"
                });
                let bytes = encode_document(&document, format).unwrap();
                let loaded = parse_source(
                    Path::new(format.filename()),
                    format,
                    String::from_utf8(bytes).unwrap(),
                )
                .unwrap();
                assert_eq!(loaded.document, document);
                assert_eq!(loaded.compatibility, document["hydragen"].as_str().unwrap());
                let candidate = edit::append_dependencies(&loaded, &["../shared"]).unwrap();
                let updated =
                    parse_source(Path::new(format.filename()), format, candidate.clone()).unwrap();
                let mut expected = document.clone();
                expected["dependencies"] = json!(["../shared"]);
                assert_eq!(updated.document, expected);
                assert_eq!(updated.document["compatibility"], extra);
                assert_eq!(updated.compatibility, loaded.compatibility);
                assert_eq!(
                    encode_document(&updated.document, format).unwrap(),
                    candidate.as_bytes()
                );
                // Check logical ordering independently of TOML's native table groups.
                let canonical = String::from_utf8(
                    encode_document(&updated.document, LayerManifestFormat::Json).unwrap(),
                )
                .unwrap();
                let positions: Vec<_> = [
                    "name",
                    "hydragen",
                    "dependencies",
                    "questions",
                    "answers",
                    "a-extra",
                    "compatibility",
                    "z-extra",
                ]
                .iter()
                .map(|field| canonical.find(&format!("\n  \"{field}\":")).unwrap())
                .collect();
                assert!(
                    positions.windows(2).all(|pair| pair[0] < pair[1]),
                    "{canonical}"
                );
            }
        }
    }

    #[test]
    fn nested_literal_compatibility_keys_survive_canonical_updates() {
        let literal = json!({"compatibility":"literal data","hydragen":"not a requirement"});
        let document = json!({
            "name":"example",
            "hydragen":compatibility::init_requirement().unwrap(),
            "dependencies":["example@1.0.0"],
            "author":{"name":"A","compatibility":literal},
            "questions":{"config":{
                "type":"object",
                "$defs":{"compatibility":{"type":"string"}},
                "properties":{
                    "compatibility":{"$ref":"#/$defs/compatibility"},
                    "hydragen":{"type":"string"}
                },
                "required":["compatibility"],
                "default":literal,
                "const":literal
            }},
            "answers":{"example":{"config":literal}},
            "custom":{"compatibility":literal}
        });
        for format in LayerManifestFormat::ALL {
            let bytes = encode_document(&document, format).unwrap();
            let loaded = parse_source(
                Path::new(format.filename()),
                format,
                String::from_utf8(bytes).unwrap(),
            )
            .unwrap();
            assert_eq!(loaded.document, document);
            let candidate = edit::append_dependencies(&loaded, &["../shared"]).unwrap();
            let updated = parse_source(Path::new(format.filename()), format, candidate).unwrap();
            let mut expected = document.clone();
            expected["dependencies"] = json!(["example@1.0.0", "../shared"]);
            assert_eq!(updated.document, expected);
            for field in ["author", "questions", "answers", "custom"] {
                assert_eq!(updated.document[field], document[field]);
            }
        }
    }

    #[test]
    fn unsupported_guard_precedes_unrelated_content_and_question_compilation() {
        let path = Path::new("/diagnostic-only/layer.json");
        for name in [
            None,
            Some(json!("Bad Name")),
            Some(json!(42)),
            Some(json!("example")),
        ] {
            let mut document = json!({
                "hydragen": "=999999999999999999999999999999999.0.0",
                "author": null,
                "dependencies": false,
                "questions": {"future": {"$ref":"https://unavailable.invalid/new-schema"}},
            });
            if let Some(name) = &name {
                document["name"] = name.clone();
            }
            let error =
                parse_source(path, LayerManifestFormat::Json, document.to_string()).unwrap_err();
            let LayerManifestError::Compatibility {
                path: actual,
                name: actual_name,
                source:
                    CompatibilityError::Unsupported {
                        requirement,
                        running,
                    },
            } = error
            else {
                panic!("expected early compatibility mismatch, got {error:?}");
            };
            assert_eq!(actual, path);
            assert_eq!(requirement, document["hydragen"].as_str().unwrap());
            assert_eq!(running, compatibility::RUNNING_VERSION);
            assert_eq!(
                actual_name.as_deref(),
                name.as_ref()
                    .and_then(Value::as_str)
                    .filter(|name| *name == "example")
            );
        }
        // A supported declaration still receives complete validation.
        let supported = json!({
            "name":"example", "hydragen": compatibility::init_requirement().unwrap(),
            "questions":{"invalid":{"type":42}}
        });
        assert!(matches!(
            parse_source(path, LayerManifestFormat::Json, supported.to_string()),
            Err(LayerManifestError::Metadata { .. })
        ));
    }

    #[test]
    fn content_only_validation_is_not_operational_eligibility() {
        let document = json!({"name":"example","hydragen":"=99.0.0"});
        validate_document(&document).unwrap();
        assert!(matches!(
            parse_source(
                Path::new("layer.json"),
                LayerManifestFormat::Json,
                document.to_string()
            ),
            Err(LayerManifestError::Compatibility {
                source: CompatibilityError::Unsupported { .. },
                ..
            })
        ));
        for document in [json!(null), json!([]), json!("layer")] {
            assert!(matches!(
                compatibility::check_document(&document),
                Err(CompatibilityError::Schema(schema::Error::Content(ref violation)))
                    if violation.kind == schema::ViolationKind::Type && violation.instance_path.is_empty()
            ));
        }
        for text in [">=2.0.0 <1.0.0", ">=1.0.0 <1.0.0"] {
            assert!(matches!(
                schema::validate(&json!({"name":"example","hydragen":text})),
                Err(schema::Error::Content(ref violation)) if violation.kind == schema::ViolationKind::CompatibilityBounds
            ));
            assert!(schema::validate_field("hydragen", text).is_err());
        }
    }

    #[test]
    fn loaded_declaration_and_canonical_update_keep_multiple_spaces_exactly() {
        for format in LayerManifestFormat::ALL {
            let document = json!({
                "$schema":"not-retrieved",
                "name":"example",
                "author":{"name":"A","email":"a@example.invalid"},
                "description":"Purpose",
                "hydragen":">=0.0.1   <99.0.0",
                "dependencies":[],
                "questions":{},
                "answers":{},
                "z-extra":{"compatibility":"literal"}
            });
            let bytes = encode_document(&document, format).unwrap();
            let source = String::from_utf8(bytes.clone()).unwrap();
            let loaded = parse_source(Path::new(format.filename()), format, source).unwrap();
            assert_eq!(loaded.compatibility, ">=0.0.1   <99.0.0");
            assert_eq!(loaded.document, document);
            let candidate = edit::append_dependencies(&loaded, &["../shared"]).unwrap();
            let updated = parse_source(Path::new(format.filename()), format, candidate).unwrap();
            assert_eq!(updated.compatibility, loaded.compatibility);
            assert_eq!(updated.document["hydragen"], document["hydragen"]);
            assert_eq!(encode_document(&loaded.document, format).unwrap(), bytes);
            if format != LayerManifestFormat::Toml {
                let fields = [
                    "$schema",
                    "name",
                    "author",
                    "description",
                    "hydragen",
                    "dependencies",
                    "questions",
                    "answers",
                    "z-extra",
                ];
                let positions: Vec<_> = fields
                    .iter()
                    .map(|field| loaded.source.find(field).unwrap())
                    .collect();
                assert!(
                    positions.windows(2).all(|pair| pair[0] < pair[1]),
                    "{}",
                    loaded.source
                );
            } else {
                assert!(
                    loaded.source.find("hydragen").unwrap()
                        < loaded.source.find("[author]").unwrap()
                );
                assert!(
                    loaded.source.find("dependencies").unwrap()
                        < loaded.source.find("[author]").unwrap()
                );
            }
        }
    }

    #[test]
    fn library_init_generates_complete_supported_document_in_every_format() {
        let metadata = Metadata {
            name: "example".into(),
            author: None,
            description: None,
        };
        for format in LayerManifestFormat::ALL {
            let bytes = encode_metadata(&metadata, format).unwrap();
            let loaded = parse_source(
                Path::new(format.filename()),
                format,
                String::from_utf8(bytes).unwrap(),
            )
            .unwrap();
            assert_eq!(loaded.metadata, metadata);
            assert_eq!(
                loaded.compatibility,
                compatibility::init_requirement().unwrap()
            );
            assert_eq!(loaded.document.as_object().unwrap().len(), 2);
        }
    }
}

#[cfg(test)]
mod coverage_contracts {
    use super::*;
    use serde_json::json;
    use std::error::Error;

    #[test]
    fn missing_layer_manifest_lists_filename_alternatives_without_changing_path_escaping() {
        let error = LayerManifestError::Missing {
            directory: "missing\nlayer".into(),
        };
        assert_eq!(
            error.to_string(),
            r"No layer manifest found in 'missing\nlayer'; expected one of: layer.yaml, layer.yml, layer.toml, layer.json, or layer.jsonc."
        );
    }

    #[test]
    fn unknown_required_property_retains_the_real_schema_violation() {
        let definition = json!({"type": "object", "required": ["future_metadata"]});
        let validator = jsonschema::options()
            .with_draft(jsonschema::Draft::Draft202012)
            .offline()
            .build(&definition)
            .unwrap();
        let document = json!({"name": "app", "hydragen": "=0.1.0"});
        let rejection = validator.validate(&document).unwrap_err();
        let violation = schema::Violation::standard(rejection);
        assert_eq!(
            violation.kind,
            schema::ViolationKind::Required {
                property: "future_metadata".into(),
            }
        );
        assert_eq!(violation.instance_path, "");
        assert_eq!(violation.schema_path, "/required");
        assert_eq!(violation.keyword, "required");

        let original = schema::Error::Content(Box::new(violation));
        let expected = original.clone();
        let converted = MetadataError::from(original);
        assert_eq!(converted, MetadataError::Schema(expected.clone()));
        assert_eq!(
            converted.source().unwrap().downcast_ref::<schema::Error>(),
            Some(&expected)
        );
        assert_eq!(converted.to_string(), expected.to_string());
        assert!(converted.to_string().contains("future_metadata"));
        // The local schema above tests error adaptation, not new layer manifest
        // acceptance rules or a change to the maintained required properties.
        assert_eq!(schema::validate(&document), Ok(()));
    }

    #[test]
    fn field_adapter_uses_schema_policy_without_normalizing_input() {
        assert_eq!(validate_field("name", "valid-name"), Ok(()));
        assert!(matches!(
            validate_field("name", "UPPER"),
            Err(MetadataError::InvalidName { .. })
        ));
        assert_eq!(
            validate_field("description", " \t"),
            Err(MetadataError::Blank {
                field: "description"
            })
        );
        let error = validate_field("unknown", "value").unwrap_err();
        assert!(matches!(
            &error,
            MetadataError::Schema(schema::Error::Setup { .. })
        ));
        assert!(error.source().unwrap().is::<schema::Error>());
        assert!(MetadataError::NotObject.source().is_none());
    }

    #[test]
    fn extractor_refuses_author_shapes_that_cannot_fit_the_typed_view() {
        // Extraction is defensive, not another content acceptance policy:
        // normal loading rejects this document through the maintained schema.
        let document = json!({"name": "app", "hydragen": "=0.1.0", "author": 42});
        assert!(validate_document(&document).is_err());
        let error = extract_metadata(&document).unwrap_err();
        let MetadataError::Schema(schema::Error::Setup { message, detail }) = &error else {
            panic!("an extraction mismatch is an internal setup failure");
        };
        assert!(message.starts_with("Validated author cannot be extracted:"));
        assert!(detail.is_none());
        assert!(error.source().unwrap().is::<schema::Error>());
    }

    #[test]
    fn layer_manifest_and_encoding_errors_keep_only_real_error_sources() {
        let io_error = LayerManifestError::Io {
            action: "read layer manifest",
            path: "layer\n.json".into(),
            source: io::Error::other("failed\tread"),
        };
        assert_eq!(
            io_error.to_string(),
            r"Could not read layer manifest 'layer\n.json': failed\tread"
        );
        assert!(io_error.source().unwrap().is::<io::Error>());
        let decode = LayerManifestError::Decode {
            path: "layer.json".into(),
            format: LayerManifestFormat::Json,
            message: "invalid".into(),
        };
        assert!(decode.source().is_none());

        let error = encode_document(
            &json!({"name": "", "hydragen": "=0.1.0"}),
            LayerManifestFormat::Yaml,
        )
        .unwrap_err();
        assert_eq!(error.to_string(), error.source().unwrap().to_string());
        assert!(error.source().unwrap().is::<MetadataError>());
        assert!(matches!(error, EncodeError::Metadata(_)));
        let serialization = EncodeError::Serialization {
            format: LayerManifestFormat::Toml,
            message: "cannot\nrepresent".into(),
        };
        assert_eq!(
            serialization.to_string(),
            r"Could not serialise toml layer manifest: cannot\nrepresent"
        );
        assert!(serialization.source().is_none());
    }
}
