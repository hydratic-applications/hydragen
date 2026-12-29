use std::fs;
use std::path::{Path, PathBuf};

use hydragen::dependencies::prepare_add;
use hydragen::layer_manifest::{
    LayerManifestFormat as F, edit::append_dependencies_and_answers, parse_source,
    schema as maintained,
};
use hydragen::questions::schema::{DefinitionErrorKind, compile};
use hydragen::questions::{
    AnswerLocation, AnswerValidationError, PromptKind, QuestionError, SuppliedAnswers,
    decode_answer_file, decode_inline_answers, prepare_questions,
};
use serde_json::{Value, json};

fn write(root: &Path, directory: &str, document: Value) -> PathBuf {
    let path = root.join(directory);
    fs::create_dir_all(&path).unwrap();
    fs::write(path.join("layer.json"), document.to_string()).unwrap();
    path
}

fn fixture(questions: Value, saved: Option<Value>) -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let mut current = json!({"hydragen":"=0.1.0", "name":"app"});
    if let Some(saved) = saved {
        current["dependencies"] = json!(["../source"]);
        current["answers"] = saved;
    }
    let app = write(root.path(), "app", current);
    write(
        root.path(),
        "source",
        json!({"hydragen":"=0.1.0", "name":"source","questions":questions}),
    );
    (root, app)
}

fn encode(format: F, value: &Value) -> String {
    match format {
        F::Json => value.to_string(),
        F::Jsonc => format!("// source retained\n{value}\n"),
        F::Toml => toml::to_string(value).unwrap(),
        F::Yaml | F::Yml => serde_saphyr::to_string(value).unwrap(),
    }
}

#[test]
fn optional_is_boolean_root_metadata_only_and_loaders_preserve_source_and_canonical_data() {
    for authored in [
        json!(true),
        json!(false),
        json!({}),
        json!({"optional":false}),
    ] {
        assert!(!compile(&authored).unwrap().optional());
    }
    let nested = json!({
        "optional":true,
        "type":"object",
        "properties":{"optional":{"optional":"nested annotation","type":"string"}},
        "$defs":{"nested":{"optional":42}},
        "default":{"optional":42},
        "examples":[{"optional":[]}]
    });
    let compiled = compile(&nested).unwrap();
    assert!(compiled.optional());
    assert_eq!(compiled.canonical(), &nested);
    compiled.validate(&json!({"optional":""})).unwrap();
    let literal = json!({"enum":[{"optional":null}],"const":{"optional":null}});
    let compiled_literal = compile(&literal).unwrap();
    assert_eq!(compiled_literal.canonical(), &literal);
    assert!(!compiled_literal.optional());
    compiled_literal
        .validate(&json!({"optional":null}))
        .unwrap();
    assert!(
        !compile(&json!({"properties":{"child":{"optional":true}}}))
            .unwrap()
            .optional()
    );
    for invalid in [Value::Null, json!("true"), json!(1), json!([]), json!({})] {
        let error = compile(&json!({"optional":invalid})).unwrap_err();
        assert_eq!(error.kind, DefinitionErrorKind::InvalidSchema);
        assert_eq!(error.path, "/optional");
    }
    for format in F::ALL {
        let document = json!({"hydragen":"=0.1.0", "name":"layer","questions":{
            "required":true,"explicit":{"optional":false},"optional":nested
        }});
        let source = encode(format, &document);
        let loaded = parse_source(Path::new(format.filename()), format, source.clone()).unwrap();
        assert_eq!(loaded.source, source);
        assert_eq!(loaded.document, document);
        assert!(loaded.questions["optional"].optional());
        let invalid = json!({"hydragen":"=0.1.0", "name":"layer","questions":{"q":{"optional":1}}});
        assert!(
            parse_source(
                Path::new(format.filename()),
                format,
                encode(format, &invalid)
            )
            .is_err()
        );
    }
    // The root-only definition must not tighten the schema-position definition.
    maintained::validate_definition("questionSchema", &json!({"optional":"nested"})).unwrap();
    assert!(
        maintained::validate_definition("questionRootSchema", &json!({"optional":"root"})).is_err()
    );
}

#[test]
fn required_empty_is_typed_retryable_presence_failure_and_other_values_remain_source_controlled() {
    for definition in [
        json!(true),
        json!({}),
        json!({"optional":false}),
        json!({"type":"string"}),
    ] {
        let required = compile(&definition).unwrap();
        let error = required.validate(&json!("")).unwrap_err();
        assert!(matches!(&error, AnswerValidationError::RequiredEmpty(_)));
        assert!(error.is_retryable());
    }
    let required = compile(&json!(true)).unwrap();
    let optional = compile(&json!({"optional":true})).unwrap();
    optional.validate(&json!("")).unwrap();
    for value in [
        json!(false),
        json!(0),
        Value::Null,
        json!([]),
        json!({}),
        json!(" \t"),
        json!({"nested":""}),
        json!([""]),
    ] {
        required.validate(&value).unwrap();
        optional.validate(&value).unwrap();
    }
    let constrained = compile(&json!({"optional":true,"type":"string","minLength":1})).unwrap();
    assert!(matches!(
        constrained.validate(&json!("")),
        Err(AnswerValidationError::Rejected(_))
    ));
    assert!(matches!(
        compile(&json!({"optional":true,"type":"integer"}))
            .unwrap()
            .validate(&json!(false)),
        Err(AnswerValidationError::Rejected(_))
    ));
}

#[test]
fn presence_policy_does_not_wrap_source_resources_or_reinterpret_nested_optionality() {
    for optional in [false, true] {
        let authored = json!({
            "optional":optional,
            "$id":"https://unreachable.invalid/independent",
            "$defs":{"value":{"$anchor":"value","optional":"nested only","type":"string"}},
            "$ref":"#value"
        });
        let compiled = compile(&authored).unwrap();
        assert_eq!(compiled.canonical(), &authored);
        compiled.validate(&json!(" \t")).unwrap();
        if optional {
            compiled.validate(&json!("")).unwrap();
        } else {
            assert!(matches!(
                compiled.validate(&json!("")),
                Err(AnswerValidationError::RequiredEmpty(_))
            ));
        }
        let error = compiled.validate(&json!(1)).unwrap_err();
        let AnswerValidationError::Rejected(violation) = error else {
            panic!("source constraint");
        };
        assert_eq!(violation.schema_path, "/$defs/value/type");
    }
    assert_eq!(
        compile(&json!({"optional":true,"$ref":"https://unreachable.invalid/other"}))
            .unwrap_err()
            .kind,
        DefinitionErrorKind::UnsupportedProfile
    );
    assert!(matches!(
        compile(&json!({"optional":true,"description":"x".repeat(262_144)}))
            .unwrap_err()
            .kind,
        DefinitionErrorKind::Resource { limit: 262_144, .. }
    ));
}

#[test]
fn required_empty_is_rejected_for_saved_file_inline_collected_and_final_answer_values() {
    let (_root, app) = fixture(json!({"q":true}), Some(json!({"../source":{"q":""}})));
    let add = prepare_add(&app, &["../source".into()]).unwrap();
    let failure = prepare_questions(&add).unwrap_err();
    assert!(matches!(
        &failure.issues[0].error,
        QuestionError::InvalidAnswer {
            location: AnswerLocation::Saved { .. },
            source: AnswerValidationError::RequiredEmpty(_)
        }
    ));

    let (root, app) = fixture(json!({"q":true}), None);
    let original = fs::read(app.join("layer.json")).unwrap();
    let add = prepare_add(&app, &["../source".into()]).unwrap();
    let plan = prepare_questions(&add).unwrap();
    let q = &plan.missing()[0];
    let mut collected = SuppliedAnswers::empty();
    assert!(matches!(
        collected.insert(q, json!("")),
        Err(AnswerValidationError::RequiredEmpty(_))
    ));
    let path = root.path().join("answers.json");
    fs::write(&path, r#"{"../source":{"q":""}}"#).unwrap();
    for supplied in [
        decode_answer_file(root.path(), Path::new("answers.json")).unwrap(),
        decode_inline_answers(r#"{"../source":{"q":""}}"#).unwrap(),
        SuppliedAnswers::from_value(json!({"../source":{"q":""}}), None).unwrap(),
    ] {
        let failure = plan.complete(&supplied).unwrap_err();
        assert!(matches!(
            &failure.issues[0].error,
            QuestionError::InvalidAnswer {
                source: AnswerValidationError::RequiredEmpty(_),
                ..
            }
        ));
    }
    collected.insert(q, json!("valid")).unwrap();
    let additions = plan.complete(&collected).unwrap();
    let mut final_answer = additions.entries()[0].clone();
    final_answer.value = json!("");
    assert!(matches!(
        final_answer.validate(),
        Err(AnswerValidationError::RequiredEmpty(_))
    ));
    assert_eq!(fs::read(app.join("layer.json")).unwrap(), original);
    assert_eq!(fs::read_dir(app).unwrap().count(), 1);
}

#[test]
fn optional_omission_completes_every_route_but_explicit_empty_stays_a_valid_value() {
    let (root, app) = fixture(
        json!({
            "required":{"type":"boolean"},
            "empty":{"optional":true,"type":"string"},
            "object":{"optional":true,"type":"object","required":["host"]}
        }),
        Some(json!({"../source":{"required":false}})),
    );
    let add = prepare_add(&app, &["../source".into()]).unwrap();
    let plan = prepare_questions(&add).unwrap();
    assert!(plan.missing().iter().all(|q| q.optional()));
    fs::write(root.path().join("answers.json"), "{}").unwrap();
    for omitted in [
        SuppliedAnswers::empty(),
        decode_inline_answers("{}").unwrap(),
        decode_answer_file(root.path(), Path::new("answers.json")).unwrap(),
    ] {
        let additions = plan.complete(&omitted).unwrap();
        assert!(additions.is_empty());
        assert_eq!(additions.answer_count(), 0);
    }
    fs::write(
        root.path().join("answers.json"),
        r#"{"../source":{"empty":""}}"#,
    )
    .unwrap();
    for supplied in [
        SuppliedAnswers::from_value(json!({"../source":{"empty":""}}), None).unwrap(),
        decode_inline_answers(r#"{"../source":{"empty":""}}"#).unwrap(),
        decode_answer_file(root.path(), Path::new("answers.json")).unwrap(),
    ] {
        let additions = plan.complete(&supplied).unwrap();
        assert_eq!(additions.entries()[0].value, json!(""));
        additions.entries()[0].validate().unwrap();
    }
    let invalid = decode_inline_answers(r#"{"../source":{"object":{}}}"#).unwrap();
    assert!(matches!(
        &plan.complete(&invalid).unwrap_err().issues[0].error,
        QuestionError::InvalidAnswer {
            source: AnswerValidationError::Rejected(_),
            ..
        }
    ));
    assert_eq!(fs::read_dir(app).unwrap().count(), 1);
}

#[test]
fn invalid_saved_optional_values_are_fatal_and_cannot_be_replaced_or_ignored() {
    let (_root, app) = fixture(
        json!({"q":{"optional":true,"type":"integer"}}),
        Some(json!({"../source":{"q":"invalid"}})),
    );
    let add = prepare_add(&app, &["../source".into()]).unwrap();
    let failure = prepare_questions(&add).unwrap_err();
    assert!(matches!(
        &failure.issues[0].error,
        QuestionError::InvalidAnswer {
            location: AnswerLocation::Saved { .. },
            source: AnswerValidationError::Rejected(_)
        }
    ));
}

#[test]
fn optional_enums_can_be_skip_only_but_never_suppress_resource_or_evaluation_failure() {
    for definition in [
        json!({"optional":true,"enum":[]}),
        json!({"optional":true,"enum":[1,2],"minimum":3}),
    ] {
        let (_root, app) = fixture(json!({"q":definition}), None);
        let add = prepare_add(&app, &["../source".into()]).unwrap();
        let plan = prepare_questions(&add).unwrap();
        assert_eq!(
            plan.missing()[0].prompt(),
            &PromptKind::Enum { values: vec![] }
        );
        assert!(plan.complete(&SuppliedAnswers::empty()).unwrap().is_empty());
    }
    let (_root, app) = fixture(json!({"q":{"choices":["",false,0,null]}}), None);
    let add = prepare_add(&app, &["../source".into()]).unwrap();
    let plan = prepare_questions(&add).unwrap();
    assert_eq!(
        plan.missing()[0].prompt(),
        &PromptKind::Enum {
            values: vec![json!(false), json!(0), Value::Null]
        }
    );
    for definition in [
        json!({"optional":true,"enum":["x".repeat(65_537)]}),
        json!({"optional":true,"enum":["c".repeat(20_000)],"pattern":"(?<=x)c"}),
    ] {
        let (_root, app) = fixture(json!({"q":definition}), None);
        let add = prepare_add(&app, &["../source".into()]).unwrap();
        let failure = prepare_questions(&add).unwrap_err();
        let QuestionError::InvalidAnswer { source, .. } = &failure.issues[0].error else {
            panic!("fatal failure");
        };
        assert!(matches!(
            source,
            AnswerValidationError::Resource { .. } | AnswerValidationError::Evaluation(_)
        ));
        assert!(!source.is_retryable());
    }
}

#[test]
fn omitting_optionals_never_creates_answer_groups_and_readding_can_offer_them_again() {
    for format in F::ALL {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        fs::create_dir(&app).unwrap();
        write(
            root.path(),
            "source",
            json!({"hydragen":"=0.1.0", "name":"source","questions":{
                "q":{"optional":true,"default":"not inserted"}
            }}),
        );
        let path = app.join(format.filename());
        let original = encode(format, &json!({"hydragen":"=0.1.0", "name":"app"}));
        fs::write(&path, &original).unwrap();
        let add = prepare_add(&app, &["../source".into()]).unwrap();
        let plan = prepare_questions(&add).unwrap();
        assert!(plan.missing()[0].optional());
        let omitted = plan.complete(&SuppliedAnswers::empty()).unwrap();
        let candidate = append_dependencies_and_answers(
            add.current(),
            &add.new_references().collect::<Vec<_>>(),
            &omitted,
        )
        .unwrap();
        let decoded = parse_source(&path, format, candidate.clone()).unwrap();
        assert_eq!(
            decoded.document,
            json!({"hydragen":"=0.1.0", "name":"app","dependencies":["../source"]})
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
        assert_eq!(fs::read_dir(&app).unwrap().count(), 1);
        fs::write(&path, &candidate).unwrap(); // Explicit fixture setup for re-add.
        let add = prepare_add(&app, &["../source".into()]).unwrap();
        let plan = prepare_questions(&add).unwrap();
        assert_eq!(plan.missing().len(), 1);
        let omitted = plan.complete(&SuppliedAnswers::empty()).unwrap();
        assert!(omitted.is_noop(&add));
        assert_eq!(
            append_dependencies_and_answers(add.current(), &[], &omitted).unwrap(),
            candidate
        );
        assert_eq!(fs::read_dir(&app).unwrap().count(), 1);
    }
}
