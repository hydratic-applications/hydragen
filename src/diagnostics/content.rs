//! Shared schema and metadata facts for init, loading and add diagnostics.
//! This adapts existing validation results; it never validates input itself.

use crate::diagnostic_body::Diagnostic;
use hydragen::diagnostic_text::display;
use hydragen::layer_manifest::{MetadataError, schema};

pub(super) const DECLARED_REFERENCE_CORRECTION: &str = "Use an explicit local path beginning with ./ or ../, an absolute path, or a published reference with an exact version, such as '@scope/shared-config@1.2.3'.";

/// `path` is already escaped presentation text, supplied by the path-aware adapter.
pub(super) fn metadata_diagnostic(source: &MetadataError, path: &str) -> Diagnostic {
    let mut model = Diagnostic::new(format!("Invalid layer manifest '{path}'."));
    if let MetadataError::Schema(schema::Error::Association(_)) = source {
        model.summary = format!("Invalid answer association in layer manifest '{path}'.");
    }
    if let MetadataError::Schema(schema::Error::Content(violation)) = source
        && declared_reference_location(violation)
    {
        model.summary = format!("Invalid dependency reference in layer manifest '{}'.", path);
        model
            .details
            .push(format!("Field: {}", display(&violation.instance_path)));
        model.correction = Some(DECLARED_REFERENCE_CORRECTION.into());
    } else {
        metadata_details(source, &mut model);
    }
    if matches!(source, MetadataError::Schema(schema::Error::Setup { .. })) {
        model.summary = "Internal layer manifest schema error.".into();
        model.details.insert(0, format!("Layer manifest: '{path}'"));
    }
    if let MetadataError::Schema(schema::Error::Content(violation)) = source
        && let schema::ViolationKind::QuestionDefinition(error) = &violation.kind
    {
        use hydragen::questions::schema::DefinitionErrorKind;
        model.summary = match error.kind {
            DefinitionErrorKind::Setup => "Internal question-validator error.".into(),
            DefinitionErrorKind::UnsupportedProfile => {
                format!("Unsupported question schema in layer manifest '{path}'.")
            }
            DefinitionErrorKind::Resource { .. } => {
                format!("Question schema resource limit exceeded in layer manifest '{path}'.")
            }
            _ => format!("Invalid question definition in layer manifest '{path}'."),
        };
    }
    model
}

pub(super) fn known_reference_rule(violation: &schema::Violation) -> bool {
    violation.schema_path == "/$defs/reference/oneOf" && violation.keyword == "oneOf"
}

fn declared_reference_location(violation: &schema::Violation) -> bool {
    // Recognise the known direct array-item location in a schema diagnostic,
    // not another grammar for dependency values. Unknown pointer shapes keep
    // their original constraint details instead of borrowing this explanation.
    known_reference_rule(violation)
        && violation
            .instance_path
            .strip_prefix("/dependencies/")
            .is_some_and(|index| {
                index
                    .parse::<usize>()
                    .is_ok_and(|value| value.to_string() == index)
            })
}

pub(super) fn metadata_details(source: &MetadataError, model: &mut Diagnostic) {
    let (detail, correction) = match source {
        MetadataError::NotObject => (
            "Layer manifest must be one object/mapping document.".into(),
            "Use one object/mapping document for the layer manifest.".into(),
        ),
        MetadataError::MissingField { field } => (
            format!("Missing required metadata field '{}'.", display(field)),
            format!("Add the required '{}' field to the selected layer manifest.", display(field)),
        ),
        MetadataError::NotString { field } => (
            format!("Metadata field '{}' must be a string.", display(field)),
            format!("Set '{}' to a string, or omit it only if it is optional.", display(field)),
        ),
        MetadataError::Blank { field } => (
            format!("Metadata field '{}' must contain at least one non-whitespace character.", display(field)),
            format!("Provide a non-blank '{}' string, or omit it only if it is optional.", display(field)),
        ),
        MetadataError::InvalidName { guidance } => (
            format!("Metadata field 'name' is invalid. {}", display(guidance)),
            "Correct the 'name' field using the guidance above; names are not rewritten automatically.".into(),
        ),
        MetadataError::Schema(source) => { schema_details(source, model); return; }
    };
    model.details.push(detail);
    model.correction = Some(correction);
}

pub(super) fn schema_details(source: &schema::Error, model: &mut Diagnostic) {
    match source {
        schema::Error::Association(error) => {
            association_details(error, model);
        }
        schema::Error::Setup { message, detail } => {
            model.details.push(format!("Details: {}", display(message)));
            if let Some(detail) = detail {
                violation_details(detail, model);
            }
            model.correction = Some(
                "Report this internal error; changing valid input will not resolve it.".into(),
            );
        }
        schema::Error::Content(violation) => {
            if let schema::ViolationKind::QuestionDefinition(error) = &violation.kind {
                super::questions::definition_details(error, model);
                return;
            }
            if let schema::ViolationKind::Name { guidance } = &violation.kind
                && matches!(
                    (violation.schema_path.as_str(), violation.keyword.as_str()),
                    ("/$defs/layerNameSyntax/pattern", "pattern")
                        | ("/$defs/layerName/allOf/2/pattern", "pattern")
                        | ("/$defs/layerName/allOf/2/maxLength", "maxLength")
                )
            {
                // The approved explanation replaces the opaque regex dump, not
                // the field/rule locations needed to find and fix loaded data.
                model.details.push(format!(
                    "{} ({}): {}",
                    display(&violation.instance_path),
                    display(&violation.keyword),
                    display(guidance)
                ));
                model.details.push(format!(
                    "Schema rule: '{}'",
                    display(&violation.schema_path)
                ));
            } else {
                violation_details(violation, model);
            }
            model.correction = Some(match &violation.kind {
                schema::ViolationKind::NonBlank => "Provide a string containing at least one non-whitespace character at the reported field.".into(),
                schema::ViolationKind::Name { .. } => "Correct the layer name at the reported field; names are not rewritten automatically.".into(),
                schema::ViolationKind::Type => "Use the value type required by the reported schema constraint.".into(),
                schema::ViolationKind::Format { format } => format!("Provide a value in the required {} format at the reported field.", display(format)),
                schema::ViolationKind::Required { property } => format!("Add the required '{}' property at the reported location.", display(property)),
                schema::ViolationKind::Other => "Correct the value at the reported location using the schema constraint above.".into(),
                schema::ViolationKind::QuestionDefinition(_) => unreachable!("handled above"),
            });
        }
    }
}

fn association_details(error: &schema::AssociationError, model: &mut Diagnostic) {
    use schema::AssociationError;
    match error {
        AssociationError::Collision { key, first, second } => {
            model.details.push(format!("Duplicate answer key: '{key}'"));
            for declaration in [first, second] {
                model.details.push(format!(
                    "Declaration: /dependencies/{} ('{}')",
                    declaration.index,
                    display(&declaration.reference)
                ));
            }
            model.correction = Some(
                "Keep only one dependency declaration for each answer key; different published versions of the same name share one key.".into()
            );
        }
        AssociationError::Orphan {
            instance_path,
            key,
            available_keys,
        } => {
            model.details.push(format!(
                "Answer group: '{}' at {}",
                display(key),
                display(instance_path)
            ));
            model.details.push(format!(
                "Available answer keys: {}",
                if available_keys.is_empty() {
                    "(none)".into()
                } else {
                    available_keys
                        .iter()
                        .map(|key| format!("'{key}'"))
                        .collect::<Vec<_>>()
                        .join(", ")
                }
            ));
            model.correction = Some(
                "Match the outer answer-group key to its dependency's exact stored local path or versionless published name. Confirm the intended declaration before moving a legacy local-name group; preserve its question IDs and values.".into()
            );
        }
    }
}

fn violation_details(violation: &schema::Violation, model: &mut Diagnostic) {
    // Violation's Display escapes its instance path, keyword and opaque message.
    // Retain the schema location too; never dump a Debug representation of fields.
    model.details.push(violation.to_string());
    model.details.push(format!(
        "Schema rule: '{}'",
        display(&violation.schema_path)
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn association_model(document: serde_json::Value) -> Diagnostic {
        let error = schema::validate(&document).unwrap_err();
        assert!(matches!(error, schema::Error::Association(_)));
        metadata_diagnostic(&MetadataError::Schema(error), "layer.yaml")
    }

    #[test]
    fn association_diagnostics_attribute_collision_without_invented_schema_rules() {
        let model = association_model(json!({
            "name":"app", "dependencies":["@team/ui@1.0.0", "@team/ui@2.0.0"]
        }));
        assert_eq!(
            model.summary,
            "Invalid answer association in layer manifest 'layer.yaml'."
        );
        assert_eq!(
            model.details,
            [
                "Duplicate answer key: '@team/ui'",
                "Declaration: /dependencies/0 ('@team/ui@1.0.0')",
                "Declaration: /dependencies/1 ('@team/ui@2.0.0')",
            ]
        );
        assert!(
            model
                .correction
                .unwrap()
                .contains("different published versions")
        );
        assert!(model.state.is_none());
    }

    #[test]
    fn association_diagnostics_escape_orphans_and_explain_manual_outer_key_correction() {
        let model = association_model(json!({
            "name":"app", "dependencies":["../ui\n~old", "z@1.0.0"],
            "answers":{"../orphan\n~group":{}}
        }));
        assert_eq!(
            model.details,
            [
                r"Answer group: '../orphan\n~group' at /answers/..~1orphan\n~0group",
                r"Available answer keys: '../ui\n~old', 'z'",
            ]
        );
        let body = model.body();
        assert!(!body.contains("Schema rule"));
        assert!(!body.contains("question schema"));
        assert!(body.contains("preserve its question IDs and values"));
        let model = association_model(json!({"name":"app", "answers":{"legacy":{}}}));
        assert!(
            model
                .details
                .iter()
                .any(|line| line == "Available answer keys: (none)")
        );
    }
}
