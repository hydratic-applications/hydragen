//! Complete canonical dependency/answer candidates, prepared without filesystem mutation.

use std::fmt;
use std::path::PathBuf;

use serde_json::Value;

use super::{
    EncodeError, LayerManifestError, LayerManifestFormat, LoadedLayerManifest, encode_document,
    parse_source, validate_document, validated_document_name,
};
use crate::diagnostic_text::display;
use crate::questions::AnswerAdditions;

/// A preparation failure. No variant implies that a file was opened or changed.
#[derive(Debug)]
pub enum EditError {
    /// A value cannot be represented safely, or a planned answer cannot be inserted.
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
    /// The candidate decoded successfully, but differs from the intended edit.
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

/// Append references in supplied order and canonically encode the complete document.
///
/// This helper never accesses the filesystem or verifies dependency targets. Callers supply
/// the new references from their verified plan. Content validity still comes exclusively
/// from the maintained schema, including for direct callers of this function. An empty
/// batch still prepares canonical output; the caller decides whether bytes changed.
pub fn append_dependencies(
    layer: &LoadedLayerManifest,
    references: &[&str],
) -> Result<String, EditError> {
    check_compatibility(layer, &layer.document)?;
    canonical_candidate(layer, &expected_document(layer, references)?)
}

/// Prove and encode the frozen removal mutation, including only answer members
/// whose ownership was proved. Uncertain and unrelated values remain unchanged.
pub fn remove_dependencies(plan: &crate::removal::RemovePlan) -> Result<String, EditError> {
    remove_dependencies_with(plan, std::convert::identity)
}

fn remove_dependencies_with(
    plan: &crate::removal::RemovePlan,
    serialized: impl FnOnce(String) -> String,
) -> Result<String, EditError> {
    let layer = plan.current();
    let expected = crate::removal::expected_document(plan)?;
    let changed = || EditError::UnintendedChange {
        path: layer.path.clone(),
        format: layer.format,
        reason: "Prepared content differs from the frozen removal mutation.".into(),
    };
    if expected != *plan.expected_document() {
        return Err(changed());
    }
    let (bytes, decoded) = super::encode::canonical_roundtrip_with(&expected, layer.format, serialized).map_err(|_| {
        // Serialization messages can contain saved answer values. This
        // operation-specific boundary exposes only safe, typed attribution.
        EditError::UnsupportedEdit {
            path: layer.path.clone(), format: layer.format,
            reason: "The complete intended configuration cannot be represented and guarded-roundtripped exactly in this format.".into(),
        }
    })?;
    let reparsed = super::DecodedLayerManifest {
        path: layer.path.clone(),
        format: layer.format,
        document: decoded.clone(),
        source: String::new(),
    };
    super::check_observed_compatibility(&reparsed).map_err(|source| {
        EditError::InvalidCandidate {
            path: layer.path.clone(),
            format: layer.format,
            source,
        }
    })?;
    if decoded != expected {
        return Err(changed());
    }
    // Equality proves all survivor data and permitted cleanup, including mixed
    // arrays and intentionally unmatched retained answers. Full validity does not.
    if !decoded.is_object()
        || decoded
            .get("dependencies")
            .is_some_and(|value| !value.is_array())
    {
        return Err(changed());
    }
    String::from_utf8(bytes).map_err(|_| changed())
}

/// Tests may corrupt only native serialized text, never the frozen plan, expected
/// data, parser or decoded result. All ordinary removal preparation checks run.
#[cfg(test)]
pub(crate) fn remove_with_corrupted_serialization(
    plan: &crate::removal::RemovePlan,
    serialized: impl FnOnce(String) -> String,
) -> Result<String, EditError> {
    remove_dependencies_with(plan, serialized)
}

/// Prepare one combined canonical candidate. No file access or staging.
/// Answers can only come from complete, frozen-validator-backed planning.
pub fn append_dependencies_and_answers(
    layer: &LoadedLayerManifest,
    references: &[&str],
    answers: &AnswerAdditions,
) -> Result<String, EditError> {
    // Loaded data is public to library callers. Recheck eligibility before any
    // answer or complete-content interpretation, even if they changed that data.
    check_compatibility(layer, &layer.document)?;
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
                    entry.answer_key.as_str(),
                    entry.question_id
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
            .entry(entry.answer_key.as_str())
            .or_insert_with(|| serde_json::json!({}))
            .as_object_mut()
            .ok_or_else(|| unsupported(layer, "Answer group must be an object.".into()))?;
        if group.contains_key(&entry.question_id) {
            return Err(unsupported(
                layer,
                format!(
                    "Refusing to replace existing answer {}/{}.",
                    entry.answer_key.as_str(),
                    entry.question_id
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
    // Check each new TOML answer separately to retain layer/question attribution
    // when its JSON value has no exact TOML representation.
    for entry in answers.entries() {
        if layer.format == LayerManifestFormat::Toml {
            check_toml_value(&entry.value).map_err(|reason| {
                unsupported(
                    layer,
                    format!(
                        "Cannot represent answer {}/{} in {}: {reason}",
                        entry.answer_key.as_str(),
                        entry.question_id,
                        layer.format
                    ),
                )
            })?;
        }
    }
    let result = canonical_candidate(layer, &expected)?;
    // Validation here deliberately uses the same frozen validators, not fresh
    // source observations or only the generic answer-map schema.
    for entry in answers.entries() {
        entry
            .validate()
            .map_err(|e| unsupported(layer, e.to_string()))?;
    }
    Ok(result)
}

fn check_toml_value(value: &Value) -> Result<(), String> {
    let wrapper = ::toml::to_string_pretty(&serde_json::json!({"x": value}))
        .map_err(|error| error.to_string())?;
    let decoded = super::decode::document(&wrapper, LayerManifestFormat::Toml)?;
    if decoded.get("x") != Some(value) {
        return Err(
            "The encoded value cannot roundtrip with its exact JSON types and data.".into(),
        );
    }
    Ok(())
}

fn check_compatibility(layer: &LoadedLayerManifest, expected: &Value) -> Result<(), EditError> {
    crate::compatibility::check_document(expected).map_err(|source| {
        invalid_candidate(
            layer,
            LayerManifestError::Compatibility {
                path: layer.path.clone(),
                name: validated_document_name(expected),
                source,
            },
        )
    })
}

fn canonical_candidate(layer: &LoadedLayerManifest, expected: &Value) -> Result<String, EditError> {
    check_compatibility(layer, expected)?;
    let bytes = encode_document(expected, layer.format).map_err(|error| match error {
        EncodeError::Metadata(source) => invalid_candidate(
            layer,
            LayerManifestError::Metadata {
                path: layer.path.clone(),
                source,
            },
        ),
        EncodeError::Serialization { message, .. } => unsupported(layer, message),
    })?;
    let candidate =
        String::from_utf8(bytes).map_err(|error| unsupported(layer, error.to_string()))?;
    verify_candidate(layer, expected, candidate)
}

fn expected_document(layer: &LoadedLayerManifest, references: &[&str]) -> Result<Value, EditError> {
    let mut expected = layer.document.clone();
    if references.is_empty() {
        return Ok(expected);
    }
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
            reason: "Prepared content differs from the intended configuration changes; no update was prepared."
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

    fn planned_answers() -> (tempfile::TempDir, AnswerAdditions) {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        let source = root.path().join("source");
        std::fs::create_dir(&app).unwrap();
        std::fs::create_dir(&source).unwrap();
        std::fs::write(
            app.join("layer.json"),
            r#"{"name":"app","hydragen":"=0.0.1"}"#,
        )
        .unwrap();
        std::fs::write(
            source.join("layer.json"),
            r#"{"name":"source","hydragen":"=0.0.1","questions":{"q":{"type":"integer"}}}"#,
        )
        .unwrap();
        let plan = crate::dependencies::prepare_add(&app, &["../source".into()]).unwrap();
        let questions = crate::questions::prepare_questions(&plan).unwrap();
        let supplied = crate::questions::decode_inline_answers(r#"{"../source":{"q":0}}"#).unwrap();
        let answers = questions.complete(&supplied).unwrap();
        (root, answers)
    }

    #[test]
    fn public_editor_refuses_existing_answers_even_when_equal_to_the_plan() {
        use std::error::Error;

        let (_root, answers) = planned_answers();
        let mut layer = original();
        layer.document["dependencies"] = serde_json::json!(["../old", "../source"]);
        layer.document["answers"] = serde_json::json!({"../source": {"q": 0}});
        let before = layer.document.clone();
        let error = append_dependencies_and_answers(&layer, &[], &answers).unwrap_err();
        assert!(matches!(&error, EditError::UnsupportedEdit { .. }));
        assert!(
            error
                .to_string()
                .contains("Refusing to replace existing answer ../source/q.")
        );
        assert!(error.source().is_none());
        assert_eq!(layer.document, before);
    }

    #[test]
    fn malformed_public_loaded_data_is_rejected_without_mutating_the_input() {
        use std::error::Error;

        let (_root, answers) = planned_answers();
        let mut layer = original();
        layer.document["dependencies"] = serde_json::json!({});
        let before = layer.document.clone();
        let error = append_dependencies(&layer, &["../new"]).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("Loaded layer manifest dependencies are not an array.")
        );
        assert!(error.source().is_none());
        assert_eq!(layer.document, before);

        layer.document = serde_json::json!({"name": "UPPER", "hydragen": concat!("=", env!("CARGO_PKG_VERSION"))});
        let before = layer.document.clone();
        let error = append_dependencies_and_answers(&layer, &[], &answers).unwrap_err();
        assert!(matches!(&error, EditError::InvalidCandidate { .. }));
        assert!(error.source().unwrap().is::<LayerManifestError>());
        assert_eq!(layer.document, before);
    }

    #[test]
    fn serialization_refusal_is_attributed_without_returning_a_lossy_candidate() {
        use std::error::Error;

        let mut layer = original();
        layer.format = LayerManifestFormat::Toml;
        layer.document["extra"] = Value::Null;
        let before = layer.document.clone();
        let error = append_dependencies(&layer, &[]).unwrap_err();
        assert!(matches!(
            &error,
            EditError::UnsupportedEdit {
                format: LayerManifestFormat::Toml,
                ..
            }
        ));
        assert!(
            error
                .to_string()
                .contains("Could not safely edit toml layer manifest")
        );
        assert!(error.source().is_none());
        assert_eq!(layer.document, before);
    }

    fn original() -> LoadedLayerManifest {
        parse_source(
            Path::new("/diagnostic-only/layer.json"),
            LayerManifestFormat::Json,
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["../old"],"custom":{"keep":true}}"#.into(),
        )
        .unwrap()
    }

    #[test]
    fn proof_rejects_changes_to_metadata_unknown_data_or_dependency_order() {
        let original = original();
        let expected = expected_document(&original, &["../new"]).unwrap();
        for candidate in [
            r#"{"name":"other","hydragen":"=0.0.1","dependencies":["../old","../new"],"custom":{"keep":true}}"#,
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["../old","../new"],"custom":{"keep":false}}"#,
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["../new","../old"],"custom":{"keep":true}}"#,
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["../old","../new"],"custom":{}}"#,
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["../old"],"custom":{"keep":true}}"#,
            r#"{"name":"app","hydragen":">=0.0.1  <1.0.0","dependencies":["../old","../new"],"custom":{"keep":true}}"#,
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
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["../old","../new",],"custom":{"keep":true}}"#,
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["../old","../new"],"custom":{"keep":true,"keep":true}}"#,
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["bare-name"],"custom":{"keep":true}}"#,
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
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["../old","@team/zulu@1.0.0"],"answers":{"@team/zulu":{"saved":false}},"custom":{"keep":true}}"#.into(),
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

    #[test]
    fn direct_edit_callers_cannot_interpret_mutated_unsupported_loaded_content() {
        let root = tempfile::tempdir().unwrap();
        crate::initialize(
            root.path(),
            &crate::Metadata {
                name: "app".into(),
                author: None,
                description: None,
            },
        )
        .unwrap();
        let plan = crate::dependencies::prepare_add(root.path(), &[]).unwrap();
        let questions = crate::questions::prepare_questions(&plan).unwrap();
        let answers = questions
            .complete(&crate::questions::SuppliedAnswers::empty())
            .unwrap();
        let mut loaded = original();
        loaded.metadata.name = "Invalid Metadata".into();
        loaded.document["name"] = serde_json::json!("actual-layer");
        loaded.document["hydragen"] = serde_json::json!("=99.0.0");
        loaded.document["questions"] = serde_json::json!({"future":{"type":42}});
        for result in [
            append_dependencies(&loaded, &[]),
            append_dependencies_and_answers(&loaded, &[], &answers),
        ] {
            assert!(matches!(
                result,
                Err(EditError::InvalidCandidate {
                    source: LayerManifestError::Compatibility {
                        name: Some(ref name),
                        source: crate::compatibility::Error::Unsupported { .. },
                        ..
                    },
                    ..
                }) if name == "actual-layer"
            ));
        }
    }

    #[test]
    fn nonempty_append_checks_compatibility_before_dependencies_and_uses_only_document_names() {
        use serde_json::json;

        for metadata_name in ["stale-valid-name", "Invalid Metadata"] {
            for document_name in [
                None,
                Some(json!(null)),
                Some(json!(42)),
                Some(json!("Invalid Document")),
                Some(json!("actual-layer")),
            ] {
                let mut loaded = original();
                loaded.metadata.name = metadata_name.into();
                loaded.document["hydragen"] = json!("=99.0.0");
                loaded.document["dependencies"] = json!(false);
                if let Some(name) = &document_name {
                    loaded.document["name"] = name.clone();
                } else {
                    loaded.document.as_object_mut().unwrap().remove("name");
                }
                let error = append_dependencies(&loaded, &["../new"]).unwrap_err();
                let EditError::InvalidCandidate {
                    source:
                        LayerManifestError::Compatibility {
                            path,
                            name,
                            source: crate::compatibility::Error::Unsupported { .. },
                        },
                    ..
                } = error
                else {
                    panic!("expected early typed compatibility failure, got {error:?}");
                };
                assert_eq!(path, loaded.path);
                assert_eq!(
                    name.as_deref(),
                    document_name
                        .as_ref()
                        .and_then(Value::as_str)
                        .filter(|name| *name == "actual-layer")
                );
            }
        }
    }
}
