//! Source-preserving dependency edits, validated before any filesystem mutation.

use std::fmt;
use std::path::PathBuf;

use serde_json::Value;

use super::{
    LayerManifestError, LayerManifestFormat, LoadedLayerManifest, parse_source, validate_document,
};
use crate::diagnostic_text::display;
use crate::questions::AnswerAdditions;

mod json;
mod toml;
mod yaml;

/// A preparation failure. No variant implies that a file was opened or changed.
#[derive(Debug)]
pub enum EditError {
    /// The source structure cannot be edited without losing its original meaning or text.
    UnsupportedEdit {
        path: PathBuf,
        format: LayerManifestFormat,
        reason: String,
    },
    /// The complete intended data or prepared source failed the existing loading rules.
    InvalidCandidate {
        path: PathBuf,
        format: LayerManifestFormat,
        source: LayerManifestError,
    },
    /// The candidate decoded successfully, but changed more than the requested append.
    UnintendedChange {
        path: PathBuf,
        format: LayerManifestFormat,
        reason: String,
    },
}

impl fmt::Display for EditError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedEdit {
                path,
                format,
                reason,
            } => write!(
                formatter,
                "Could not safely edit {format} layer manifest '{}': {}",
                display(path.display()),
                display(reason)
            ),
            Self::InvalidCandidate {
                path,
                format,
                source,
            } => write!(
                formatter,
                "Prepared {format} layer manifest '{}' is invalid: {source}",
                display(path.display())
            ),
            Self::UnintendedChange {
                path,
                format,
                reason,
            } => write!(
                formatter,
                "Refused unsafe edit to {format} layer manifest '{}': {}",
                display(path.display()),
                display(reason)
            ),
        }
    }
}

impl std::error::Error for EditError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidCandidate { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Append references in supplied order while retaining the original format and source text.
///
/// This helper never accesses the filesystem or verifies dependency targets. Callers supply
/// the new references from their verified plan. Content validity still comes exclusively
/// from the maintained schema, including for direct callers of this function. An empty
/// batch returns the original source without invoking an editor.
pub fn append_dependencies(
    layer: &LoadedLayerManifest,
    references: &[&str],
) -> Result<String, EditError> {
    if references.is_empty() {
        return Ok(layer.source.clone());
    }

    let expected = expected_document(layer, references)?;
    // Check the complete intended content before editing, so even unsupported source
    // structures cannot obscure a schema-invalid supplied reference.
    validate_document(&expected).map_err(|source| {
        invalid_candidate(
            layer,
            LayerManifestError::Metadata {
                path: layer.path.clone(),
                source,
            },
        )
    })?;

    let candidate = match layer.format {
        LayerManifestFormat::Json | LayerManifestFormat::Jsonc => {
            json::append(&layer.source, references, layer.format)
        }
        LayerManifestFormat::Toml => toml::append(&layer.source, references),
        LayerManifestFormat::Yaml | LayerManifestFormat::Yml => {
            yaml::append(&layer.source, references)
        }
    }
    .map_err(|reason| unsupported(layer, reason))?;

    verify_candidate(layer, &expected, candidate)
}

/// Prepare one combined insertion-only candidate. No file access or staging.
/// Answers can only come from complete, frozen-validator-backed planning.
pub fn append_dependencies_and_answers(
    layer: &LoadedLayerManifest,
    references: &[&str],
    answers: &AnswerAdditions,
) -> Result<String, EditError> {
    if references.is_empty() && answers.is_empty() {
        return Ok(layer.source.clone());
    }
    let mut expected = if references.is_empty() {
        layer.document.clone()
    } else {
        expected_document(layer, references)?
    };
    for entry in answers.entries() {
        entry.validate().map_err(|e| {
            unsupported(
                layer,
                format!(
                    "Answer {}/{} failed frozen validation: {e}",
                    entry.layer_name, entry.question_id
                ),
            )
        })?;
        let root = expected
            .as_object_mut()
            .ok_or_else(|| unsupported(layer, "Expected an object.".into()))?;
        let groups = root
            .entry("answers")
            .or_insert_with(|| serde_json::json!({}))
            .as_object_mut()
            .ok_or_else(|| unsupported(layer, "Answers must be an object.".into()))?;
        let group = groups
            .entry(&entry.layer_name)
            .or_insert_with(|| serde_json::json!({}))
            .as_object_mut()
            .ok_or_else(|| unsupported(layer, "Answer group must be an object.".into()))?;
        if group.contains_key(&entry.question_id) {
            return Err(unsupported(
                layer,
                format!(
                    "Refusing to replace existing answer {}/{}.",
                    entry.layer_name, entry.question_id
                ),
            ));
        }
        group.insert(entry.question_id.clone(), entry.value.clone());
    }
    validate_document(&expected).map_err(|source| {
        invalid_candidate(
            layer,
            LayerManifestError::Metadata {
                path: layer.path.clone(),
                source,
            },
        )
    })?;
    let mut candidate = append_dependencies(layer, references)?;
    for entry in answers.entries() {
        let document = super::decode::document(&candidate, layer.format)
            .map_err(|reason| unsupported(layer, reason))?;
        let (path, key, value) = if document.get("answers").is_none() {
            (
                vec![],
                "answers",
                serde_json::json!({
                    &entry.layer_name: { &entry.question_id: &entry.value }
                }),
            )
        } else if document["answers"].get(&entry.layer_name).is_none() {
            (
                vec!["answers"],
                entry.layer_name.as_str(),
                serde_json::json!({
                    &entry.question_id: &entry.value
                }),
            )
        } else {
            (
                vec!["answers", entry.layer_name.as_str()],
                entry.question_id.as_str(),
                entry.value.clone(),
            )
        };
        let literal = encode_value(layer, &value).map_err(|reason| {
            unsupported(
                layer,
                format!(
                    "Cannot represent answer {}/{} in {}: {reason}",
                    entry.layer_name, entry.question_id, layer.format
                ),
            )
        })?;
        candidate = match layer.format {
            LayerManifestFormat::Json | LayerManifestFormat::Jsonc => {
                json::insert_member(&candidate, &path, key, &literal, layer.format)
            }
            LayerManifestFormat::Yaml | LayerManifestFormat::Yml => {
                yaml::insert_member(&candidate, &path, key, &literal)
            }
            LayerManifestFormat::Toml => toml::insert_member(&candidate, &path, key, &literal),
        }
        .map_err(|reason| unsupported(layer, reason))?;
    }
    // Each format editor replays/inserts around parser-owned original ranges.
    // Defend that invariant here as well, separately from decoded equality.
    let mut bytes = candidate.bytes();
    if !layer.source.bytes().all(|old| bytes.any(|new| old == new)) {
        return Err(EditError::UnintendedChange {
            path: layer.path.clone(),
            format: layer.format,
            reason: "Prepared answer edit removed or reordered original bytes.".into(),
        });
    }
    let result = verify_candidate(layer, &expected, candidate)?;
    // Validation here deliberately uses the same frozen validators, not fresh
    // source observations or only the generic answer-map schema.
    for entry in answers.entries() {
        entry
            .validate()
            .map_err(|e| unsupported(layer, e.to_string()))?;
    }
    Ok(result)
}

fn encode_value(layer: &LoadedLayerManifest, value: &Value) -> Result<String, String> {
    use serde::Serialize;
    let (literal, wrapper) = match layer.format {
        LayerManifestFormat::Toml => {
            let mut text = String::new();
            value
                .serialize(::toml::ser::ValueSerializer::new(&mut text))
                .map_err(|e| e.to_string())?;
            let wrapper = format!("x = {text}");
            (text, wrapper)
        }
        LayerManifestFormat::Yaml | LayerManifestFormat::Yml => {
            // JSON flow data is YAML-compatible, but escape the narrower YAML
            // source character set in new strings and keys only.
            let text = serde_json::to_string(value).map_err(|e| e.to_string())?;
            let mut literal = String::new();
            for c in text.chars() {
                if matches!(
                    c,
                    '\u{7f}'..='\u{9f}' | '\u{2028}' | '\u{2029}' | '\u{fffe}' | '\u{ffff}'
                ) {
                    use std::fmt::Write;
                    write!(literal, "\\u{:04x}", c as u32).expect("String writing");
                } else {
                    literal.push(c);
                }
            }
            let wrapper = format!("x: {literal}");
            (literal, wrapper)
        }
        _ => {
            let text = serde_json::to_string(value).map_err(|e| e.to_string())?;
            let wrapper = format!("{{\"x\":{text}}}");
            (text, wrapper)
        }
    };
    let decoded = super::decode::document(&wrapper, layer.format)?;
    if decoded.get("x") != Some(value) {
        return Err(
            "The encoded value cannot roundtrip with its exact JSON types and data.".into(),
        );
    }
    Ok(literal)
}

fn expected_document(layer: &LoadedLayerManifest, references: &[&str]) -> Result<Value, EditError> {
    let mut expected = layer.document.clone();
    let object = expected
        .as_object_mut()
        .ok_or_else(|| unsupported(layer, "Loaded layer manifest data is not an object.".into()))?;
    let dependencies = object
        .entry("dependencies")
        .or_insert_with(|| Value::Array(Vec::new()))
        .as_array_mut()
        .ok_or_else(|| {
            unsupported(
                layer,
                "Loaded layer manifest dependencies are not an array.".into(),
            )
        })?;
    dependencies.extend(references.iter().map(|text| Value::String((*text).into())));
    Ok(expected)
}

fn verify_candidate(
    layer: &LoadedLayerManifest,
    expected: &Value,
    candidate: String,
) -> Result<String, EditError> {
    let prepared = parse_source(&layer.path, layer.format, candidate)
        .map_err(|source| invalid_candidate(layer, source))?;
    if prepared.document != *expected {
        return Err(EditError::UnintendedChange {
            path: layer.path.clone(),
            format: layer.format,
            reason: "Prepared content changes data beyond the requested dependency append and missing-answer insertions; no update was prepared."
                .into(),
        });
    }
    Ok(prepared.source)
}

fn unsupported(layer: &LoadedLayerManifest, reason: String) -> EditError {
    EditError::UnsupportedEdit {
        path: layer.path.clone(),
        format: layer.format,
        reason,
    }
}

fn invalid_candidate(layer: &LoadedLayerManifest, source: LayerManifestError) -> EditError {
    EditError::InvalidCandidate {
        path: layer.path.clone(),
        format: layer.format,
        source,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn original() -> LoadedLayerManifest {
        parse_source(
            Path::new("/diagnostic-only/layer.json"),
            LayerManifestFormat::Json,
            r#"{"name":"app","dependencies":["../old"],"custom":{"keep":true}}"#.into(),
        )
        .unwrap()
    }

    #[test]
    fn proof_rejects_changes_to_metadata_unknown_data_or_dependency_order() {
        let original = original();
        let expected = expected_document(&original, &["../new"]).unwrap();
        for candidate in [
            r#"{"name":"other","dependencies":["../old","../new"],"custom":{"keep":true}}"#,
            r#"{"name":"app","dependencies":["../old","../new"],"custom":{"keep":false}}"#,
            r#"{"name":"app","dependencies":["../new","../old"],"custom":{"keep":true}}"#,
            r#"{"name":"app","dependencies":["../old","../new"],"custom":{}}"#,
            r#"{"name":"app","dependencies":["../old"],"custom":{"keep":true}}"#,
        ] {
            assert!(matches!(
                verify_candidate(&original, &expected, candidate.into()),
                Err(EditError::UnintendedChange { .. })
            ));
        }
    }

    #[test]
    fn proof_reuses_strict_decoder_and_complete_schema() {
        let original = original();
        let expected = expected_document(&original, &["../new"]).unwrap();
        for candidate in [
            r#"{"name":"app","dependencies":["../old","../new",],"custom":{"keep":true}}"#,
            r#"{"name":"app","dependencies":["../old","../new"],"custom":{"keep":true,"keep":true}}"#,
            r#"{"name":"app","dependencies":["bare-name"],"custom":{"keep":true}}"#,
        ] {
            assert!(matches!(
                verify_candidate(&original, &expected, candidate.into()),
                Err(EditError::InvalidCandidate { .. })
            ));
        }
    }

    #[test]
    fn combined_candidate_proof_rejects_saved_overwrite_planned_omission_change_and_unrelated_corruption()
     {
        let original = parse_source(
            Path::new("/diagnostic-only/layer.json"),
            LayerManifestFormat::Json,
            r#"{"name":"app","dependencies":["../old"],"answers":{"@team/zulu":{"saved":false}},"custom":{"keep":true}}"#.into(),
        ).unwrap();
        let mut expected = expected_document(&original, &["../new"]).unwrap();
        expected["answers"]["@team/zulu"]["new"] =
            serde_json::json!({"enabled":true,"values":[0,""]});
        verify_candidate(&original, &expected, expected.to_string()).unwrap();

        let mut overwritten = expected.clone();
        overwritten["answers"]["@team/zulu"]["saved"] = serde_json::json!(true);
        let mut omitted = expected.clone();
        omitted["answers"]["@team/zulu"]
            .as_object_mut()
            .unwrap()
            .remove("new");
        let mut changed = expected.clone();
        changed["answers"]["@team/zulu"]["new"]["values"] = serde_json::json!([0, "changed"]);
        let mut unrelated = expected.clone();
        unrelated["custom"]["keep"] = serde_json::json!(false);
        for candidate in [overwritten, omitted, changed, unrelated] {
            assert!(matches!(
                verify_candidate(&original, &expected, candidate.to_string()),
                Err(EditError::UnintendedChange { .. })
            ));
        }
    }
}
