//! Shared schema and metadata facts for init, loading and add diagnostics.
//! This adapts existing validation results; it never validates input itself.

use crate::diagnostic_body::{Diagnostic, DiagnosticText as Text, Row};
use hydragen::diagnostic_text::display;
use hydragen::layer_manifest::{MetadataError, schema};

/// `path` is escaped by the path-aware caller; declaration/name/version remain data.
pub(super) fn compatibility_diagnostic(
    source: &hydragen::compatibility::Error,
    name: Option<&str>,
    path: &str,
) -> Diagnostic {
    use hydragen::compatibility::Error;
    let mut model = match source {
        Error::Unsupported {
            requirement,
            running,
        } => {
            let subject = name.map_or_else(
                || Text::prose("The layer"),
                |name| {
                    Text::prose("Layer '")
                        .then_literal(display(name).to_string())
                        .then_prose("'")
                },
            );
            let mut model = Diagnostic::new(
                subject
                    .then_prose(" does not declare support for Hydragen ")
                    .then_literal(display(running).to_string())
                    .then_prose("."),
            );
            model.details.field(
                "Supported Hydragen versions:",
                display(requirement).to_string(),
            );
            model.correction = Some(Text::prose("Use a Hydragen release allowed by this declaration, or review and test the layer before changing its '").then_literal("hydragen").then_prose("' declaration."));
            model
        }
        Error::Schema(schema::Error::Content(violation)) if matches!(&violation.kind, schema::ViolationKind::Required { property } if property == "hydragen") =>
        {
            let mut model = Diagnostic::new(
                Text::prose("Missing required '")
                    .then_literal("hydragen")
                    .then_prose("' declaration."),
            );
            model.correction = Some(Text::prose("Ask the layer author to review and test supported Hydragen versions, then declare them in '").then_literal("hydragen").then_prose("'. Copying today's init default does not establish support."));
            model
        }
        Error::Schema(schema::Error::Content(violation))
            if violation.instance_path == "/hydragen" =>
        {
            let mut model = Diagnostic::new(Text::prose(match violation.kind {
                schema::ViolationKind::Type => "The 'hydragen' declaration must be a string.",
                schema::ViolationKind::CompatibilityBounds => {
                    "The 'hydragen' range is empty or reversed."
                }
                _ => "Invalid 'hydragen' declaration.",
            }));
            schema_details(&schema::Error::Content(violation.clone()), &mut model);
            model.correction = Some(match violation.kind {
                schema::ViolationKind::Type => Text::prose("Declare supported Hydragen versions as a string; '").then_literal("hydragen").then_prose("' is required."),
                schema::ViolationKind::CompatibilityBounds => Text::prose("Set the inclusive lower release bound below the exclusive upper release bound after reviewing the layer's supported versions."),
                _ if violation.schema_path == "/$defs/compatibility/oneOf"
                    && violation.keyword == "oneOf" => Text::prose("Use '").then_literal("=VERSION").then_prose("' or '").then_literal(">=LOWER <UPPER").then_prose("' with complete SemVer versions, release-only bounds, and ASCII spaces between range clauses; do not add surrounding whitespace. Review and test the layer's supported versions."),
                _ => model.correction.take().unwrap_or_else(|| Text::prose("Correct the declaration using the reported schema constraint after reviewing the layer's supported versions.")),
            });
            model
        }
        Error::Schema(error) => metadata_diagnostic(&MetadataError::from(error.clone()), path),
    };
    // Setup/root failures already retain the file through metadata composition.
    if matches!(source, Error::Unsupported { .. })
        || matches!(source, Error::Schema(schema::Error::Content(violation))
            if violation.instance_path == "/hydragen"
                || matches!(&violation.kind, schema::ViolationKind::Required { property } if property == "hydragen"))
    {
        model.details.prepend_field("Layer manifest:", path);
        if !matches!(source, Error::Unsupported { .. })
            && let Some(name) = name
        {
            model.details.field("Layer:", display(name).to_string());
        }
    }
    model
}

#[cfg(test)]
pub(super) const DECLARED_REFERENCE_CORRECTION: &str = "Use an explicit local path beginning with ./ or ../, an absolute path, or a published reference with an exact version, such as '@scope/shared-config@1.2.3'.";

pub(super) fn declared_reference_correction() -> Text {
    Text::prose("Use an explicit local path beginning with ")
        .then_literal("./")
        .then_prose(" or ")
        .then_literal("../")
        .then_prose(", an absolute path, or a published reference with an exact version, such as '")
        .then_literal("@scope/shared-config@1.2.3")
        .then_prose("'.")
}

/// `path` is already escaped presentation text, supplied by the path-aware adapter.
pub(super) fn metadata_diagnostic(source: &MetadataError, path: &str) -> Diagnostic {
    let mut model = Diagnostic::new(
        Text::prose("Invalid layer manifest '")
            .then_literal(path)
            .then_prose("'."),
    );
    if let MetadataError::Schema(schema::Error::Association(_)) = source {
        model.summary = Text::prose("Invalid answer association in layer manifest '")
            .then_literal(path)
            .then_prose("'.");
    }
    if let MetadataError::Schema(schema::Error::Content(violation)) = source
        && declared_reference_location(violation)
    {
        model.summary = Text::prose("Invalid dependency reference in layer manifest '")
            .then_literal(path)
            .then_prose("'.");
        model
            .details
            .field("Field:", display(&violation.instance_path).to_string());
        model.correction = Some(declared_reference_correction());
    } else {
        metadata_details(source, &mut model);
    }
    if matches!(source, MetadataError::Schema(schema::Error::Setup { .. })) {
        model.summary = Text::prose("Internal layer manifest schema error.");
        model
            .details
            .prepend_field("Layer manifest:", format!("'{path}'"));
    }
    if let MetadataError::Schema(schema::Error::Content(violation)) = source
        && let schema::ViolationKind::QuestionDefinition(error) = &violation.kind
    {
        use hydragen::questions::schema::DefinitionErrorKind;
        model.summary = match error.kind {
            DefinitionErrorKind::Setup => Text::prose("Internal question-validator error."),
            DefinitionErrorKind::UnsupportedProfile => {
                Text::prose("Unsupported question schema in layer manifest '")
                    .then_literal(path)
                    .then_prose("'.")
            }
            DefinitionErrorKind::Resource { .. } => {
                Text::prose("Question schema resource limit exceeded in layer manifest '")
                    .then_literal(path)
                    .then_prose("'.")
            }
            _ => Text::prose("Invalid question definition in layer manifest '")
                .then_literal(path)
                .then_prose("'."),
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
            Text::prose("Layer manifest must be one object/mapping document."),
            Text::prose("Use one object/mapping document for the layer manifest."),
        ),
        MetadataError::MissingField { field } => (
            Text::prose("Missing required metadata field '")
                .then_literal(display(field).to_string())
                .then_prose("'."),
            Text::prose("Add the required '")
                .then_literal(display(field).to_string())
                .then_prose("' field to the selected layer manifest."),
        ),
        MetadataError::NotString { field } => (
            Text::prose("Metadata field '")
                .then_literal(display(field).to_string())
                .then_prose("' must be a string."),
            Text::prose("Set '")
                .then_literal(display(field).to_string())
                .then_prose("' to a string, or omit it only if it is optional."),
        ),
        MetadataError::Blank { field } => (
            Text::prose("Metadata field '")
                .then_literal(display(field).to_string())
                .then_prose("' must contain at least one non-whitespace character."),
            Text::prose("Provide a non-blank '")
                .then_literal(display(field).to_string())
                .then_prose("' string, or omit it only if it is optional."),
        ),
        MetadataError::InvalidName { guidance } => (
            // Guidance is already-authored upstream, but arrives as an opaque String.
            Text::prose("Metadata field '")
                .then_literal("name")
                .then_prose("' is invalid. ")
                .then_literal(display(guidance).to_string()),
            Text::prose("Correct the '")
                .then_literal("name")
                .then_prose(
                    "' field using the guidance above; names are not rewritten automatically.",
                ),
        ),
        MetadataError::Schema(source) => {
            schema_details(source, model);
            return;
        }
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
            model
                .details
                .field("Details:", display(message).to_string());
            if let Some(detail) = detail {
                violation_details(detail, model);
            }
            model.correction = Some(Text::prose(
                "Report this internal error; changing valid input will not resolve it.",
            ));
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
                constraint_details(violation, guidance, model);
                model.details.field(
                    "Schema rule:",
                    format!("'{}'", display(&violation.schema_path)),
                );
            } else {
                violation_details(violation, model);
            }
            model.correction = Some(match &violation.kind {
                schema::ViolationKind::NonBlank => Text::prose(
                    "Provide a string containing at least one non-whitespace character at the reported field.",
                ),
                schema::ViolationKind::Name { .. } => Text::prose(
                    "Correct the layer name at the reported field; names are not rewritten automatically.",
                ),
                schema::ViolationKind::Type => {
                    Text::prose("Use the value type required by the reported schema constraint.")
                }
                schema::ViolationKind::Format { format } => {
                    Text::prose("Provide a value in the required ")
                        .then_literal(display(format).to_string())
                        .then_prose(" format at the reported field.")
                }
                schema::ViolationKind::Required { property } => Text::prose("Add the required '")
                    .then_literal(display(property).to_string())
                    .then_prose("' property at the reported location."),
                schema::ViolationKind::Other => Text::prose(
                    "Correct the value at the reported location using the schema constraint above.",
                ),
                schema::ViolationKind::CompatibilityBounds => Text::prose(
                    "Set the inclusive lower supported Hydragen version bound below the exclusive upper bound.",
                ),
                schema::ViolationKind::QuestionDefinition(_) => unreachable!("handled above"),
            });
        }
    }
}

fn association_details(error: &schema::AssociationError, model: &mut Diagnostic) {
    use schema::AssociationError;
    match error {
        AssociationError::Collision { key, first, second } => {
            model
                .details
                .field("Duplicate answer key:", format!("'{key}'"));
            for declaration in [first, second] {
                model.details.field(
                    "Declaration:",
                    format!(
                        "/dependencies/{} ('{}')",
                        declaration.index,
                        display(&declaration.reference)
                    ),
                );
            }
            model.correction = Some(Text::prose(
                "Keep only one dependency declaration for each answer key; different published versions of the same name share one key.",
            ));
        }
        AssociationError::Orphan {
            instance_path,
            key,
            available_keys,
        } => {
            model.details.field(
                "Answer group:",
                Text::prose("'")
                    .then_literal(display(key).to_string())
                    .then_prose("' at ")
                    .then_literal(display(instance_path).to_string()),
            );
            let mut keys = Text::default();
            if available_keys.is_empty() {
                keys = Text::prose("(none)");
            } else {
                for (index, key) in available_keys.iter().enumerate() {
                    keys = keys
                        .then_prose(
                            hydragen::inline_list::Conjunction::Or
                                .separator(index, available_keys.len()),
                        )
                        .then_prose("'")
                        .then_literal(key.to_string())
                        .then_prose("'");
                }
            }
            model.details.field("Available answer keys:", keys);
        }
    }
}

pub(super) fn constraint_details(
    violation: &schema::Violation,
    message: &str,
    model: &mut Diagnostic,
) {
    // Validator messages and schema-authored guidance remain opaque, including
    // their punctuation and internal spaces; this adapter cannot classify them.
    let path = if violation.instance_path.is_empty() {
        "<root>"
    } else {
        &violation.instance_path
    };
    model.details.rows(vec![
        Row::field("Field:", display(path).to_string()),
        Row::field(
            "Constraint:",
            format!("({}): {}", display(&violation.keyword), display(message)),
        ),
    ]);
}

fn violation_details(violation: &schema::Violation, model: &mut Diagnostic) {
    constraint_details(violation, &violation.message, model);
    model.details.field(
        "Schema rule:",
        format!("'{}'", display(&violation.schema_path)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn compatibility_support_literals_keep_roles_and_escape_once_at_narrow_widths() {
        let requirement = ">=1.0.0 <2.0.0";
        let running = "2.0.0+build with spaces\n";
        let name = "shared layer\x1b[2J";
        let path = r"folder with spaces/layer\n.yaml";
        let model = compatibility_diagnostic(
            &hydragen::compatibility::Error::Unsupported {
                requirement: requirement.into(),
                running: running.into(),
            },
            Some(name),
            path,
        );
        let canonical = model.body();
        for decorated in [false, true] {
            let output = model.render_at_width(
                crate::presentation::Presentation {
                    decorated,
                    basic: false,
                },
                40,
            );
            let plain = console::strip_ansi_codes(&output);
            for literal in [
                requirement,
                r"2.0.0+build with spaces\n",
                r"shared layer\x1b[2J",
                path,
            ] {
                assert!(plain.contains(literal), "{plain}");
            }
            assert!(!plain.contains(r"layer\\n.yaml"));
            assert!(!plain.contains("proven incompatible"));
            assert!(!plain.contains("force"));
            crate::diagnostic_body::assert_neutral_supporting(&output);
        }
        assert_eq!(model.body(), canonical);
    }

    #[test]
    fn compatibility_setup_keeps_internal_recovery_and_file_context() {
        let model = compatibility_diagnostic(
            &hydragen::compatibility::Error::Schema(schema::Error::Setup {
                message: "validator setup\x1b[2J\nfailed".into(),
                detail: None,
            }),
            Some("untrusted name"),
            "layer.json",
        );
        let body = model.body();
        assert!(body.starts_with("Internal layer manifest schema error."));
        assert!(body.contains("Layer manifest: 'layer.json'"));
        assert!(body.contains(r"validator setup\x1b[2J\nfailed"));
        assert!(body.contains("changing valid input will not resolve it"));
        assert!(!body.contains("untrusted name"));
        assert!(!body.contains("Use '=VERSION'"));
    }

    fn association_model(document: serde_json::Value) -> Diagnostic {
        let error = schema::validate(&document).unwrap_err();
        assert!(matches!(error, schema::Error::Association(_)));
        metadata_diagnostic(&MetadataError::Schema(error), "layer.yaml")
    }

    #[test]
    fn association_diagnostics_attribute_collision_without_invented_schema_rules() {
        let model = association_model(json!({
            "name":"app", "hydragen":"=0.1.0", "dependencies":["@team/ui@1.0.0", "@team/ui@2.0.0"]
        }));
        assert_eq!(
            model.summary.to_string(),
            "Invalid answer association in layer manifest 'layer.yaml'."
        );
        assert_eq!(
            model.details.plain_blocks(),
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
                .to_string()
                .contains("different published versions")
        );
        assert!(model.state.is_none());
    }

    #[test]
    fn association_diagnostics_escape_orphans_and_show_separated_fields_without_a_tip() {
        let model = association_model(json!({
            "name":"app", "hydragen":"=0.1.0", "dependencies":["../ui\n~old", "z@1.0.0"],
            "answers":{"../orphan\n~group":{}}
        }));
        assert_eq!(
            model.details.plain_blocks(),
            [
                r"Answer group: '../orphan\n~group' at /answers/..~1orphan\n~0group",
                r"Available answer keys: '../ui\n~old' or 'z'",
            ]
        );
        let body = model.body();
        assert!(!body.contains("Schema rule"));
        assert!(!body.contains("question schema"));
        assert!(body.contains(r"/answers/..~1orphan\n~0group"));
        assert!(body.contains("\n\nAvailable answer keys: "));
        assert!(!body.contains("Tip:"));
        assert!(model.correction.is_none());
        let model =
            association_model(json!({"name":"app", "hydragen":"=0.1.0", "answers":{"legacy":{}}}));
        assert!(model.body().contains("Available answer keys: (none)"));
    }

    #[test]
    fn reference_recovery_wraps_without_splitting_literal_syntax_or_reescaping_paths() {
        let violation = schema::Violation {
            instance_path: "/dependencies/0".into(),
            schema_path: "/$defs/reference/oneOf".into(),
            keyword: "oneOf".into(),
            message: "opaque constraint".into(),
            kind: schema::ViolationKind::Other,
        };
        let path = r"folder with spaces/layer\n.yaml";
        let model = metadata_diagnostic(
            &MetadataError::Schema(schema::Error::Content(Box::new(violation))),
            path,
        );
        let canonical = model.body();
        assert!(canonical.contains(DECLARED_REFERENCE_CORRECTION));
        let output = model.render_at_width(
            crate::presentation::Presentation {
                decorated: false,
                basic: false,
            },
            40,
        );
        assert!(output.contains(path));
        assert!(!output.contains(r"layer\\n.yaml"));
        assert!(output.contains("@scope/shared-config@1.2.3"));
        assert!(output.contains("./"));
        assert!(output.contains("../"));
        let tip = output
            .split("\n\n")
            .find(|block| block.starts_with("  Tip: "))
            .unwrap();
        assert!(tip.lines().count() > 1, "{output}");
        assert!(
            tip.lines().skip(1).all(|line| line.starts_with("       ")),
            "{output}"
        );
        assert_eq!(model.body(), canonical);
    }
}
