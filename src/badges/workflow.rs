//! Pure, inactive workflow templates and conservative dedicated-caller recognition.
//!
//! Release parameters establish syntax only, not package availability, tag/commit
//! association, or successful GitHub execution. No API here reads or writes files.

use std::fmt;

use serde::Deserialize;
use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};

use crate::layer_manifest::schema;

pub const CALLER_PATH: &str = ".github/workflows/hydragen-badge.yml";
pub const RECIPE_PATH: &str = ".github/workflows/hydragen-badge-check.yml";
pub const CALLER_JOB_NAME: &str = "Hydragen badge";
pub const RECIPE_JOB_NAME: &str = "Check declaration";
pub const REQUIRED_CONTEXT: &str = "Hydragen badge / Check declaration";
pub const CHECKOUT_SHA: &str = "3d3c42e5aac5ba805825da76410c181273ba90b1";
pub const TOOLCHAIN: &str = "1.89.0";
pub const MAX_CALLER_BYTES: usize = 64 * 1024;

const CALLER: &str = include_str!("../../templates/badges/caller.yml");
const RECIPE: &str = include_str!("../../templates/badges/check.yml");

/// Explicit lexical inputs; never an assertion of published release identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseParameters {
    tool_version: String,
    recipe_tag_version: String,
    recipe_sha: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VersionField {
    Tool,
    RecipeTag,
}

#[derive(Debug)]
pub enum ParameterError {
    Version {
        field: VersionField,
        source: schema::Error,
    },
    InvalidSha,
}

impl fmt::Display for ParameterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Version { field, source } => {
                let name = match field {
                    VersionField::Tool => "tool",
                    VersionField::RecipeTag => "recipe tag",
                };
                write!(f, "Invalid exact {name} version: {source}")
            }
            Self::InvalidSha => {
                f.write_str("The recipe pin must be a nonzero full 40-hex commit SHA.")
            }
        }
    }
}

impl std::error::Error for ParameterError {}

impl ReleaseParameters {
    pub fn new(
        tool_version: &str,
        recipe_tag_version: &str,
        full_sha: &str,
    ) -> Result<Self, ParameterError> {
        for (field, version) in [
            (VersionField::Tool, tool_version),
            (VersionField::RecipeTag, recipe_tag_version),
        ] {
            schema::validate_definition("exactVersion", &Value::String(version.to_owned()))
                .map_err(|source| ParameterError::Version { field, source })?;
        }
        if !full_sha_is_valid(full_sha) {
            return Err(ParameterError::InvalidSha);
        }
        Ok(Self {
            tool_version: tool_version.to_owned(),
            recipe_tag_version: recipe_tag_version.to_owned(),
            recipe_sha: full_sha.to_owned(),
        })
    }

    pub fn tool_version(&self) -> &str {
        &self.tool_version
    }

    /// Associated version-tag metadata, not an observed tag-to-commit mapping.
    pub fn recipe_tag_version(&self) -> &str {
        &self.recipe_tag_version
    }

    pub fn recipe_sha(&self) -> &str {
        &self.recipe_sha
    }
}

/// Intentionally unavailable until genuine distribution and execution evidence exists.
pub fn production_distribution() -> Option<ReleaseParameters> {
    None
}

fn repository() -> &'static str {
    // The maintained badge destination is trusted code, never caller/project input.
    super::DESTINATION
        .strip_prefix("https://github.com/")
        .expect("the maintained Hydragen destination must be a GitHub repository")
}

pub fn render_caller(parameters: &ReleaseParameters) -> String {
    CALLER
        .replace("@@REPOSITORY@@", repository())
        .replace("@@RECIPE_SHA@@", parameters.recipe_sha())
}

pub fn render_recipe(parameters: &ReleaseParameters) -> String {
    RECIPE
        .replace("@@RECIPE_TAG_VERSION@@", parameters.recipe_tag_version())
        .replace("@@TOOL_VERSION@@", parameters.tool_version())
}

/// A semantically recognised caller, with its original immutable pin unchanged.
/// This does not prove that the pin exists, is official, or belongs to a release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecognizedCaller {
    recipe_sha: String,
}

impl RecognizedCaller {
    pub fn recipe_sha(&self) -> &str {
        &self.recipe_sha
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallerConflict {
    ResourceLimit,
    UnsupportedYaml,
    Content,
    RecipeReference,
}

impl fmt::Display for CallerConflict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ResourceLimit => "The existing badge caller exceeds the workflow read limit.",
            Self::UnsupportedYaml => "The existing badge caller has ambiguous or unsupported YAML.",
            Self::Content => {
                "The existing workflow is not the dedicated read-only Hydragen badge caller."
            }
            Self::RecipeReference => {
                "The existing badge caller does not pin the official recipe to a full commit SHA."
            }
        })
    }
}

impl std::error::Error for CallerConflict {}

/// Recognise the complete dedicated caller, not a job hidden in another workflow.
///
/// Mapping order, quoting, comments, block/flow layout, and empty event mappings
/// may differ. Event-name sequences are equivalent to the unfiltered event map.
/// Extra keys, permissions, jobs, filters, conditions, inputs and secrets refuse.
/// No merge, normalisation rewrite, freshness lookup or pin upgrade is performed.
pub fn recognize_caller(text: &str) -> Result<RecognizedCaller, CallerConflict> {
    let mut document = decode_caller(text)?;
    normalize_events(&mut document)?;
    let reference = document
        .pointer("/jobs/badge/uses")
        .and_then(Value::as_str)
        .ok_or(CallerConflict::Content)?;
    let prefix = format!("{}/{RECIPE_PATH}@", repository());
    let pin = reference
        .strip_prefix(&prefix)
        .filter(|pin| full_sha_is_valid(pin))
        .ok_or(CallerConflict::RecipeReference)?
        .to_owned();

    // Compare every decoded field, retaining the candidate's own pin. This is
    // recognition, not release verification or a request to replace existing bytes.
    let expected_text = CALLER
        .replace("@@REPOSITORY@@", repository())
        .replace("@@RECIPE_SHA@@", &pin);
    let mut expected = decode_caller(&expected_text)?;
    normalize_events(&mut expected)?;
    if document != expected {
        return Err(CallerConflict::Content);
    }
    Ok(RecognizedCaller { recipe_sha: pin })
}

fn full_sha_is_valid(pin: &str) -> bool {
    pin.len() == 40
        && pin.bytes().all(|byte| byte.is_ascii_hexdigit())
        && pin.bytes().any(|byte| byte != b'0')
}

fn normalize_events(document: &mut Value) -> Result<(), CallerConflict> {
    let events = document.get_mut("on").ok_or(CallerConflict::Content)?;
    if let Value::Array(names) = events {
        let mut mapping = Map::new();
        for name in names.iter() {
            let name = name.as_str().ok_or(CallerConflict::Content)?;
            if mapping.insert(name.to_owned(), Value::Null).is_some() {
                return Err(CallerConflict::Content);
            }
        }
        *events = Value::Object(mapping);
    }
    let mapping = events.as_object_mut().ok_or(CallerConflict::Content)?;
    for value in mapping.values_mut() {
        if value.as_object().is_some_and(Map::is_empty) {
            *value = Value::Null;
        }
    }
    Ok(())
}

fn decode_caller(text: &str) -> Result<Value, CallerConflict> {
    if text.len() > MAX_CALLER_BYTES {
        return Err(CallerConflict::ResourceLimit);
    }
    // No explicit tags: even standard binary tags can otherwise be converted to
    // strings by a generic deserializer. Stream syntax before conversion so no
    // tagged value can silently become a matching trusted field.
    use serde_saphyr::granit_parser::{Event, Parser};
    for (index, item) in Parser::new_from_str(text).enumerate() {
        if index >= 4096 {
            return Err(CallerConflict::ResourceLimit);
        }
        let (event, _) = item.map_err(|_| CallerConflict::UnsupportedYaml)?;
        if event.tag().is_some() {
            return Err(CallerConflict::UnsupportedYaml);
        }
        // Alias expansion is unnecessary for this small dedicated caller. Its
        // parser/deserializer budgets still apply, including anchor handling.
        if matches!(event, Event::Alias { .. }) {
            return Err(CallerConflict::UnsupportedYaml);
        }
    }
    let options = serde_saphyr::options! {
        strict_booleans: true,
        duplicate_keys: serde_saphyr::DuplicateKeyPolicy::Error,
        merge_keys: serde_saphyr::MergeKeyPolicy::Error,
        reject_unsupported_tags: true,
        non_finite_float_policy: serde_saphyr::NonFiniteFloatPolicy::Reject,
        budget: serde_saphyr::budget! { max_nodes: 4096 },
    };
    serde_saphyr::from_str_with_options::<WorkflowValue>(text, options)
        .map(|value| value.0)
        .map_err(|_| CallerConflict::UnsupportedYaml)
}

// This intentionally narrow visitor refuses all typed numeric/boolean/binary
// values and non-string keys. A dedicated caller needs only strings, null,
// mappings and event-name sequences. Never coerce a YAML key (notably true/on),
// or let a generic JSON conversion discard duplicate keys before comparison.
struct WorkflowValue(Value);

struct WorkflowKey(String);

impl<'de> Deserialize<'de> for WorkflowKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct KeyVisitor;
        impl Visitor<'_> for KeyVisitor {
            type Value = WorkflowKey;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a string workflow key")
            }
            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(WorkflowKey(value.to_owned()))
            }
        }
        deserializer.deserialize_any(KeyVisitor)
    }
}

impl<'de> Deserialize<'de> for WorkflowValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ValueVisitor;
        impl<'de> Visitor<'de> for ValueVisitor {
            type Value = WorkflowValue;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("untagged workflow strings, null, mappings or sequences")
            }
            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(WorkflowValue(Value::String(value.to_owned())))
            }
            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(WorkflowValue(Value::Null))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut values = Vec::new();
                while let Some(WorkflowValue(value)) = seq.next_element()? {
                    values.push(value);
                }
                Ok(WorkflowValue(Value::Array(values)))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut values = Map::new();
                while let Some(WorkflowKey(key)) = map.next_key()? {
                    if values.contains_key(&key) {
                        return Err(de::Error::custom("duplicate workflow key"));
                    }
                    let WorkflowValue(value) = map.next_value()?;
                    values.insert(key, value);
                }
                Ok(WorkflowValue(Value::Object(values)))
            }
        }
        deserializer.deserialize_any(ValueVisitor)
    }
}
