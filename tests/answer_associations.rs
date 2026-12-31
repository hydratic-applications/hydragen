use std::path::Path;

use hydragen::layer_manifest::{
    LayerManifestError, LayerManifestFormat, MetadataError, encode_document, parse_source,
    schema::{self, AnswerKey, AssociationError, Error},
    validate_document,
};
use serde_json::json;

fn association(document: serde_json::Value) -> AssociationError {
    match schema::validate(&document).unwrap_err() {
        Error::Association(error) => *error,
        other => panic!("expected association failure, got {other:?}"),
    }
}

#[test]
fn keys_preserve_local_spelling_and_remove_only_validated_published_versions() {
    for reference in [
        "../Missing UI/../ui~literal@latest",
        "./ui",
        "/not/present",
        r"C:\Missing UI",
        r"\\server\share",
        ".",
        "..",
    ] {
        assert_eq!(
            AnswerKey::from_reference(reference).unwrap().as_str(),
            reference
        );
    }
    for reference in ["rules@1.2.3", "rules@2.0.0-beta.1+build.7"] {
        assert_eq!(
            AnswerKey::from_reference(reference).unwrap().as_str(),
            "rules"
        );
    }
    assert_eq!(
        AnswerKey::from_reference("@team/tooling@2.0.0-beta.1+build.7")
            .unwrap()
            .as_str(),
        "@team/tooling"
    );
    for reference in [
        "rules",
        "rules@latest",
        "@team/tooling@1.2",
        "rules@1.2.3@4.5.6",
    ] {
        assert!(matches!(
            AnswerKey::from_reference(reference),
            Err(Error::Content(_))
        ));
    }
}

#[test]
fn collisions_retain_both_original_declarations_even_without_answers() {
    for references in [
        ["../ui", "../ui"],
        ["rules@1.0.0", "rules@2.0.0-beta.1+build.7"],
        ["@team/rules@1.0.0", "@team/rules@1.0.0+other"],
    ] {
        let AssociationError::Collision { key, first, second } = association(
            json!({"hydragen":"=0.1.0", "name":"consumer", "dependencies": references}),
        ) else {
            panic!("expected collision")
        };
        assert_eq!(key, AnswerKey::from_reference(references[0]).unwrap());
        assert_eq!(first.index, 0);
        assert_eq!(first.reference, references[0]);
        assert_eq!(second.index, 1);
        assert_eq!(second.reference, references[1]);
    }
}

#[test]
fn orphan_groups_include_escaped_pointer_and_declaration_order_keys() {
    let error = association(json!({
        "hydragen":"=0.1.0", "name":"consumer", "dependencies":["z@1.0.0", "../ui"],
        "answers":{"../old~ui":{}}
    }));
    let AssociationError::Orphan {
        instance_path,
        key,
        available_keys,
    } = error
    else {
        panic!("expected orphan")
    };
    assert_eq!(instance_path, "/answers/..~1old~0ui");
    assert_eq!(key, "../old~ui");
    assert_eq!(
        available_keys
            .iter()
            .map(AnswerKey::as_str)
            .collect::<Vec<_>>(),
        ["z", "../ui"]
    );
    for document in [
        json!({"hydragen":"=0.1.0", "name":"consumer", "answers":{"legacy":{}}}),
        json!({"hydragen":"=0.1.0", "name":"consumer", "dependencies":[], "answers":{"legacy":{}}}),
        json!({"hydragen":"=0.1.0", "name":"consumer", "dependencies":["../ui"], "answers":{"../ui":{}, "legacy":{}}}),
    ] {
        assert!(matches!(
            association(document),
            AssociationError::Orphan { .. }
        ));
    }
}

#[test]
fn complete_validation_is_offline_and_does_not_interpret_nested_answer_data() {
    let document = json!({
        "hydragen":"=0.1.0", "name":"consumer",
        "dependencies":["../missing-source", "@team/ui@1.2.3", "../unused"],
        "answers":{
            "../missing-source":{"stale/id~":{"answers":{"orphan":null}}, "false":false},
            "@team/ui":{}
        }
    });
    let original = document.clone();
    schema::validate(&document).unwrap();
    validate_document(&document).unwrap();
    assert_eq!(document, original);
    schema::validate(&json!({"hydragen":"=0.1.0", "name":"consumer", "answers":{}})).unwrap();
    // Exact spelling, not filesystem identity, controls this offline check.
    schema::validate(
        &json!({"hydragen":"=0.1.0", "name":"consumer", "dependencies":["../ui", ".././ui"]}),
    )
    .unwrap();
}

#[test]
fn field_and_standalone_maps_are_structural_but_complete_candidates_are_not() {
    let answers = json!({"../missing":{}, "@team/ui":{"x":null}});
    schema::validate_value("answers", &answers).unwrap();
    schema::validate_definition("answers", &answers).unwrap();
    assert!(matches!(
        schema::validate(&json!({"hydragen":"=0.1.0", "name":"consumer", "answers":answers})),
        Err(Error::Association(_))
    ));
    let document = json!({"hydragen":"=0.0.1", "name":"consumer", "answers":{"legacy":{}}});
    assert!(matches!(
        validate_document(&document),
        Err(MetadataError::Schema(Error::Association(_)))
    ));
    for format in LayerManifestFormat::ALL {
        let source = match format {
            LayerManifestFormat::Toml => {
                "name = \"consumer\"\nhydragen = '=0.0.1'\n[answers.legacy]\n".to_owned()
            }
            _ => document.to_string(),
        };
        assert!(matches!(
            parse_source(Path::new("/diagnostic-only/layer"), format, source),
            Err(LayerManifestError::Metadata {
                source: MetadataError::Schema(Error::Association(_)),
                ..
            })
        ));
        assert!(encode_document(&document, format).is_err());
    }
}

#[test]
fn association_does_not_replace_question_compilation_or_structural_errors() {
    assert!(matches!(
        schema::validate(
            &json!({"hydragen":"=0.1.0", "name":"consumer", "answers":{"../ui":null}})
        ),
        Err(Error::Content(_))
    ));
    let Error::Content(violation) = schema::validate(&json!({
        "hydragen":"=0.1.0", "name":"consumer", "questions":{"x":{"type":42}}
    }))
    .unwrap_err() else {
        panic!("expected source question failure")
    };
    assert!(matches!(
        violation.kind,
        schema::ViolationKind::QuestionDefinition(_)
    ));
}
