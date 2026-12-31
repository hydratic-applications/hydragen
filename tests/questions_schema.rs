use hydragen::layer_manifest::{LayerManifestFormat, parse_source, schema as maintained};
use hydragen::questions::schema::{self, AnswerValidationError, DefinitionErrorKind, compile};
use hydragen::questions::{PromptKind, prepare_questions};
use serde_json::{Value, json};
use std::path::Path;

#[test]
fn all_schema_positions_normalize_without_touching_literals_or_dictionary_keys() {
    for keyword in [
        "$defs",
        "definitions",
        "properties",
        "patternProperties",
        "dependentSchemas",
    ] {
        let authored =
            json!({keyword: {"choices": {"prompt": "", "choices": [false, 0, "", null]}}});
        let compiled = compile(&authored).unwrap();
        assert_eq!(
            compiled.canonical()[keyword]["choices"],
            json!({"title":"","enum":[false,0,"",null]})
        );
        assert_eq!(authored[keyword]["choices"]["prompt"], "");
    }
    for keyword in ["allOf", "anyOf", "oneOf", "prefixItems"] {
        let compiled = compile(&json!({keyword: [{"choices": [true]}]})).unwrap();
        assert_eq!(compiled.canonical()[keyword][0], json!({"enum":[true]}));
    }
    for keyword in [
        "additionalProperties",
        "unevaluatedProperties",
        "propertyNames",
        "items",
        "contains",
        "unevaluatedItems",
        "not",
        "if",
        "then",
        "else",
        "contentSchema",
    ] {
        let compiled = compile(&json!({keyword: {"choices": ["x"]}})).unwrap();
        assert_eq!(compiled.canonical()[keyword], json!({"enum":["x"]}));
    }
    let data = json!({"prompt":"literal","choices":[1]});
    let authored = json!({
        "enum":[data], "const":data, "default":data, "examples":[data],
        "required":["prompt","choices"], "x-extension":data,
        "properties": {"prompt":true,"choices":true},
    });
    assert_eq!(compile(&authored).unwrap().canonical(), &authored);
}

#[test]
fn aliases_use_standard_keyword_validation_and_keep_authored_error_paths() {
    compile(&json!({"prompt":"","title":"","choices":[null],"enum":[null]})).unwrap();
    let error = compile(&json!({"prompt":"one","title":"two"})).unwrap_err();
    assert!(matches!(
        error.kind,
        DefinitionErrorKind::AliasConflict { .. }
    ));
    assert_eq!(error.path, "/prompt");
    for invalid in [
        json!({"type":42}),
        json!({"choices":"not array"}),
        json!({"required":"host"}),
        json!({"properties":{"x":{"type":42}}}),
    ] {
        assert!(compile(&invalid).is_err(), "{invalid}");
    }
    for choices in [json!([]), json!([1, 1])] {
        let authored = json!({"choices":choices});
        let compiled = compile(&authored).unwrap();
        if !choices.as_array().unwrap().is_empty() {
            compiled.validate(&json!(1)).unwrap();
        }
        let AnswerValidationError::Rejected(violation) = compiled.validate(&json!(2)).unwrap_err()
        else {
            panic!("enum nonmember must be rejected by the standard validator");
        };
        assert_eq!(violation.schema_path, "/choices");
        assert_eq!(authored, json!({"choices":choices}));
    }
    for literal in [true, false] {
        compile(&json!(literal)).unwrap();
    }
}

#[test]
fn standard_constraints_formats_and_falsy_values_share_one_engine() {
    for value in [
        json!(null),
        json!(false),
        json!(0),
        json!(""),
        json!([]),
        json!({}),
    ] {
        let required = compile(&json!(true)).unwrap();
        if value == json!("") {
            assert!(matches!(
                required.validate(&value),
                Err(AnswerValidationError::RequiredEmpty(_))
            ));
        } else {
            required.validate(&value).unwrap();
        }
        compile(&json!({"optional":true}))
            .unwrap()
            .validate(&value)
            .unwrap();
        assert!(compile(&json!(false)).unwrap().validate(&value).is_err());
    }
    let object = compile(&json!({"type":"object","required":["host"],"properties":{
        "host":{"type":"string","format":"hostname"}}, "additionalProperties":false}))
    .unwrap();
    object.validate(&json!({"host":"example.invalid"})).unwrap();
    assert!(object.validate(&json!({})).is_err());
    assert!(object.validate(&json!({"host":"bad host"})).is_err());
    let composed =
        compile(&json!({"allOf":[{"type":"integer"},{"minimum":2}], "not":{"const":3}})).unwrap();
    composed.validate(&json!(4)).unwrap();
    for invalid in [json!(1), json!(3), json!("4")] {
        assert!(composed.validate(&invalid).is_err());
    }
}

#[test]
fn local_pointer_anchor_dynamic_and_root_identity_work_without_retrieval() {
    for reference in ["#/$defs/value", "#value"] {
        for keyword in ["$ref", "$dynamicRef"] {
            let compiled = compile(&json!({
                "$id":"https://unreachable.invalid/q",
                "$defs":{"value":{"$anchor":"value","choices":[false,0]}},
                keyword: reference
            }))
            .unwrap();
            compiled.validate(&json!(false)).unwrap();
            assert!(compiled.validate(&json!(true)).is_err());
        }
    }
    let dynamic =
        compile(&json!({"$defs":{"v":{"$dynamicAnchor":"v","const":7}}, "$dynamicRef":"#v"}))
            .unwrap();
    dynamic.validate(&json!(7)).unwrap();
    assert!(dynamic.validate(&json!(8)).is_err());
    for id in ["urn:example:q", "relative.json"] {
        compile(&json!({"$id":id,"$defs":{"v":{"type":"string"}}, "$ref":"#/$defs/v"})).unwrap();
    }
    compile(&json!({"$schema":"https://json-schema.org/draft/2020-12/schema#"})).unwrap();
    let escaped =
        compile(&json!({"$defs":{"a/b~c":{"const":1}}, "$ref":"#/$defs/a~1b~0c"})).unwrap();
    escaped.validate(&json!(1)).unwrap();
    compile(&json!({"$defs":{"a b":true}, "$ref":"#/$defs/a%20b"})).unwrap();
}

#[test]
fn profile_rejects_external_nested_literal_unknown_and_recursive_targets() {
    for authored in [
        json!({"$ref":"https://unreachable.invalid/q"}),
        json!({"$ref":"file:///should-not-open"}),
        json!({"$ref":"../other.json#/questions/x"}),
        json!({"$ref":"#/$defs/missing"}),
        json!({"$defs":{"x":{"$id":"nested","type":"string"}}}),
        json!({"$schema":"http://json-schema.org/draft-07/schema#"}),
        json!({"default":{"type":"string"},"$ref":"#/default"}),
        json!({"x-extra":{"$anchor":"hidden","type":"string"},"$ref":"#hidden"}),
        json!({"$ref":"#"}),
        json!({"properties":{"child":{"$ref":"#"}}}),
        json!({"$defs":{"a":{"$ref":"#/$defs/b"},"b":{"$ref":"#/$defs/a"}}}),
        json!({"$dynamicAnchor":"root","$dynamicRef":"#root"}),
    ] {
        assert!(compile(&authored).is_err(), "{authored}");
    }
}

fn nested(depth: usize) -> Value {
    (1..depth).fold(Value::Null, |v, _| json!([v]))
}

#[test]
fn schema_tree_byte_depth_and_node_limits_use_root_one_and_include_literal_data() {
    let exact = json!({"x":"a".repeat(schema::SCHEMA_BYTES - 8)});
    assert_eq!(exact.to_string().len(), schema::SCHEMA_BYTES);
    compile(&exact).unwrap();
    assert!(matches!(
        compile(&json!({"x":"a".repeat(schema::SCHEMA_BYTES - 7)}))
            .unwrap_err()
            .kind,
        DefinitionErrorKind::Resource {
            limit: schema::SCHEMA_BYTES,
            ..
        }
    ));
    compile(&json!({"x":nested(31)})).unwrap();
    assert!(compile(&json!({"x":nested(32)})).is_err());
    let exact_nodes = json!({"default":vec![Value::Null; schema::SCHEMA_NODES-2]});
    compile(&exact_nodes).unwrap();
    assert!(compile(&json!({"default":vec![Value::Null; schema::SCHEMA_NODES-1]})).is_err());
}

fn expanded(extra: usize) -> Value {
    let mut defs = serde_json::Map::new();
    defs.insert("n0".into(), json!(true));
    for i in 1..=8 {
        defs.insert(
            format!("n{i}"),
            json!({"allOf":[
                {"$ref":format!("#/$defs/n{}",i-1)},{"$ref":format!("#/$defs/n{}",i-1)}
            ]}),
        );
    }
    for i in 0..extra {
        defs.insert(format!("extra{i}"), json!(true));
    }
    json!({"$defs":defs, "$ref":"#/$defs/n8"})
}

#[test]
fn expanded_reference_visits_count_repeated_edges_without_unbounded_materialization() {
    compile(&expanded(1057)).unwrap(); // 3039 + 1057 = 4096 visits.
    let error = compile(&expanded(1058)).unwrap_err();
    assert!(matches!(
        error.kind,
        DefinitionErrorKind::Resource {
            limit: 4096,
            observed: 4097
        }
    ));
}

#[test]
fn answer_limits_are_shared_and_not_normal_input_retries() {
    let validator = compile(&json!(true)).unwrap();
    validator
        .validate(&json!("a".repeat(schema::ANSWER_BYTES - 2)))
        .unwrap();
    validator.validate(&nested(64)).unwrap();
    validator.validate(&json!(vec![Value::Null; 4095])).unwrap();
    for value in [
        json!("a".repeat(schema::ANSWER_BYTES - 1)),
        nested(65),
        json!(vec![Value::Null; 4096]),
    ] {
        let failure = validator.validate(&value).unwrap_err();
        assert!(matches!(failure, AnswerValidationError::Resource { .. }));
        assert!(!failure.is_retryable());
    }
}

#[test]
fn question_patterns_preserve_engine_unicode_whitespace_semantics() {
    let whitespace = compile(&json!({"type":"string","pattern":r"^\s+$"})).unwrap();
    let nonblank = compile(&json!({"type":"string","pattern":r"\S"})).unwrap();
    // Rust engine whitespace includes NEXT LINE but excludes BOM; ECMA-262
    // makes the opposite choices. These values must not change on upgrade.
    for (text, blank) in [
        ("\u{0085}", true),
        ("\u{00a0}\u{2003}", true),
        ("\u{feff}", false),
        ("\u{200b}", false),
    ] {
        assert_eq!(whitespace.validate(&json!(text)).is_ok(), blank, "{text:?}");
        assert_eq!(nonblank.validate(&json!(text)).is_ok(), !blank, "{text:?}");
    }
}

#[test]
fn regex_backtracking_failures_are_fatal_with_typed_evaluation_evidence() {
    // Based on upstream unfinished_matches.rs's failed-lookbehind fixture.
    // Many candidate positions exceed the unchanged production 10,000 limit.
    let pattern = json!({"type":"string","pattern":r"(?<=x)c"});
    for definition in [
        pattern.clone(),
        json!({"not":pattern}),
        json!({"anyOf":[pattern,{"const":"different"}]}),
    ] {
        let validator = compile(&definition).unwrap();
        let error = validator.validate(&json!("c".repeat(20_000))).unwrap_err();
        assert!(
            matches!(error, AnswerValidationError::Evaluation(_)),
            "{error:?}"
        );
        assert!(!error.is_retryable());
    }
}

#[test]
fn standalone_if_rejects_malformed_patterns_as_attributed_content() {
    let authored = json!({"if":{"pattern":"["}});
    let failure = compile(&authored).unwrap_err();
    assert_eq!(failure.kind, DefinitionErrorKind::InvalidSchema);
    assert_eq!(failure.path, "/if/pattern");
    assert!(failure.message.contains("regex"), "{failure}");

    let source =
        json!({"name":"source","hydragen":"=0.0.1","questions":{"q/~":authored}}).to_string();
    let error =
        parse_source(Path::new("layer.json"), LayerManifestFormat::Json, source).unwrap_err();
    let hydragen::LayerManifestError::Metadata {
        source: hydragen::MetadataError::Schema(maintained::Error::Content(violation)),
        ..
    } = error
    else {
        panic!("an authored invalid pattern is not an internal setup failure");
    };
    assert_eq!(violation.instance_path, "/questions/q~1~0/if/pattern");
    let maintained::ViolationKind::QuestionDefinition(definition) = violation.kind else {
        panic!("authored schema evidence must not be flattened");
    };
    assert_eq!(definition.kind, DefinitionErrorKind::InvalidSchema);
    assert_eq!(definition.path, violation.instance_path);

    // A valid standalone condition imposes no then/else constraint.
    let valid = compile(&json!({"if":{"type":"string","pattern":"^x"}})).unwrap();
    valid.validate(&json!("x")).unwrap();
    valid.validate(&json!("other")).unwrap();
    valid.validate(&json!(42)).unwrap();
}

#[test]
fn local_pointer_array_indices_require_canonical_decimal_spelling() {
    let authored = json!({"allOf":[true,{"const":7}],"$ref":"#/allOf/1"});
    let compiled = compile(&authored).unwrap();
    compiled.validate(&json!(7)).unwrap();
    assert!(compiled.validate(&json!(8)).unwrap_err().is_retryable());
    for index in ["01", "+1"] {
        let mut invalid = authored.clone();
        invalid["$ref"] = json!(format!("#/allOf/{index}"));
        let failure = compile(&invalid).unwrap_err();
        assert!(
            matches!(
                failure.kind,
                DefinitionErrorKind::InvalidSchema | DefinitionErrorKind::UnsupportedProfile
            ),
            "{failure:?}"
        );
        assert_eq!(failure.keyword, "$ref");
    }
}

#[test]
fn false_property_names_reject_the_specific_escaped_name_not_the_whole_object() {
    let validator = compile(&json!({
        "type":"object",
        "properties":{"payload":{"type":"object","propertyNames":false}}
    }))
    .unwrap();
    validator.validate(&json!({"payload":{}})).unwrap();
    let failure = validator
        .validate(&json!({"payload":{"a/b~c":42}}))
        .unwrap_err();
    assert!(failure.is_retryable());
    let AnswerValidationError::Rejected(violation) = failure else {
        panic!("a forbidden property name is a normal constraint rejection");
    };
    assert_eq!(violation.instance_path, "/payload/a~1b~0c");
    assert_eq!(violation.schema_path, "/properties/payload/propertyNames");
    assert_eq!(violation.keyword, "propertyNames");
}

#[test]
fn nested_referenced_backtracking_errors_remain_fatal_and_located_at_the_answer() {
    let validator = compile(&json!({
        "$defs":{"value":{"type":"string","pattern":r"(?<=x)c"}},
        "type":"object",
        "properties":{"payload":{"$ref":"#/$defs/value"}}
    }))
    .unwrap();
    let failure = validator
        .validate(&json!({"payload":"c".repeat(20_000)}))
        .unwrap_err();
    assert!(!failure.is_retryable());
    let AnswerValidationError::Evaluation(violation) = failure else {
        panic!("unfinished regex matching is not editable input rejection");
    };
    assert_eq!(violation.instance_path, "/payload");
    assert_eq!(violation.schema_path, "/$defs/value/pattern");
    assert_eq!(violation.keyword, "pattern");
}

#[test]
fn known_map_shapes_and_schema_definitions_are_checked_by_every_loader() {
    let document = json!({"hydragen":"=0.0.1", "name":"source","dependencies":["@scope/a@1.0.0"],"questions":{
        "object":{"type":"object","properties":{"choices":{"choices":[1]}}},
        "flag":true
    }, "answers":{"@scope/a":{"q/~":[false,0,""]}}});
    for format in LayerManifestFormat::ALL {
        let source = match format {
            LayerManifestFormat::Json => document.to_string(),
            LayerManifestFormat::Jsonc => format!("/* original */{document}"),
            LayerManifestFormat::Toml => toml::to_string(&document).unwrap(),
            _ => serde_saphyr::to_string(&document).unwrap(),
        };
        let loaded = parse_source(Path::new(format.filename()), format, source.clone()).unwrap();
        assert_eq!(loaded.source, source);
        assert_eq!(loaded.document, document);
        assert_eq!(loaded.questions.len(), 2);
    }
    for document in [
        json!({"hydragen":"=0.1.0", "name":"s","questions":null}),
        json!({"hydragen":"=0.1.0", "name":"s","questions":{" ":true}}),
        json!({"hydragen":"=0.1.0", "name":"s","questions":{"q":1}}),
        json!({"hydragen":"=0.1.0", "name":"s","questions":{"q":{"type":42}}}),
        json!({"hydragen":"=0.1.0", "name":"s","answers":{"Bad":{}}}),
        json!({"hydragen":"=0.1.0", "name":"s","answers":{"a":null}}),
        json!({"hydragen":"=0.1.0", "name":"s","answers":{"a":{" ":null}}}),
    ] {
        assert!(maintained::validate(&document).is_err(), "{document}");
    }
    maintained::validate_value("questions", &json!({"q":{"choices":[false]}})).unwrap();
    assert!(maintained::validate_value("questions", &json!({"q":{"items":{"type":42}}})).is_err());
}

#[test]
fn authored_definition_failures_are_content_not_internal_setup_with_escaped_question_paths() {
    let failure = maintained::validate(
        &json!({"hydragen":"=0.1.0", "name":"s","questions":{"q/~":{"items":{"type":42}}}}),
    )
    .unwrap_err();
    let maintained::Error::Content(violation) = failure else {
        panic!("authored schema must be content");
    };
    assert!(
        violation
            .instance_path
            .starts_with("/questions/q~1~0/items/type"),
        "{violation:?}"
    );
    let failure =
        maintained::validate_definition("not-a-maintained-definition", &json!({})).unwrap_err();
    assert!(matches!(failure, maintained::Error::Setup { .. }));
    for (format, source) in [
        (
            LayerManifestFormat::Json,
            r#"{"hydragen":"=0.1.0","name":"s","questions":{"q":{"type":"string","type":"integer"}}}"#,
        ),
        (
            LayerManifestFormat::Jsonc,
            r#"{"hydragen":"=0.1.0","name":"s","questions":{"q":{"type":"string","ty\u0070e":"integer"}}}"#,
        ),
        (
            LayerManifestFormat::Yaml,
            "name: s\nhydragen: =0.1.0\nquestions:\n  q: {type: string, type: integer}\n",
        ),
        (
            LayerManifestFormat::Yml,
            "name: s\nhydragen: =0.1.0\nquestions:\n  q: true\n  q: false\n",
        ),
        (
            LayerManifestFormat::Toml,
            "name='s'\nhydragen = '=0.1.0'\nquestions.q.type='string'\nquestions.q.type='integer'\n",
        ),
    ] {
        assert!(
            matches!(
                parse_source(Path::new(format.filename()), format, source.into()),
                Err(hydragen::LayerManifestError::Decode { .. })
            ),
            "{source}"
        );
    }
}

#[test]
fn loader_preserves_definition_kinds_both_conflict_paths_and_resource_payloads() {
    fn definition(question: Value) -> schema::DefinitionError {
        let source =
            json!({"hydragen":"=0.0.1", "name":"s","questions":{"q/~":question}}).to_string();
        let failure =
            parse_source(Path::new("layer.json"), LayerManifestFormat::Json, source).unwrap_err();
        let hydragen::LayerManifestError::Metadata {
            source: hydragen::MetadataError::Schema(maintained::Error::Content(violation)),
            ..
        } = failure
        else {
            panic!("authored definition must remain a content failure");
        };
        let maintained::ViolationKind::QuestionDefinition(definition) = violation.kind else {
            panic!("definition facts were flattened");
        };
        assert_eq!(violation.instance_path, definition.path);
        assert_eq!(violation.schema_path, definition.path);
        *definition
    }

    let conflict = definition(json!({"properties":{"nested":{"prompt":"one","title":"two"}}}));
    assert_eq!(conflict.path, "/questions/q~1~0/properties/nested/prompt");
    assert_eq!(
        conflict.kind,
        DefinitionErrorKind::AliasConflict {
            canonical_path: "/questions/q~1~0/properties/nested/title".into(),
        }
    );
    let invalid = definition(json!({"items":{"type":42}}));
    assert_eq!(invalid.kind, DefinitionErrorKind::InvalidSchema);
    assert!(invalid.path.starts_with("/questions/q~1~0/items/type"));
    let profile = definition(json!({"properties":{"nested":{"$id":"nested"}}}));
    assert_eq!(profile.kind, DefinitionErrorKind::UnsupportedProfile);
    assert_eq!(profile.path, "/questions/q~1~0/properties/nested/$id");
    let resource = definition(json!({"description":"x".repeat(schema::SCHEMA_BYTES)}));
    assert_eq!(
        resource.kind,
        DefinitionErrorKind::Resource {
            limit: schema::SCHEMA_BYTES,
            observed: schema::SCHEMA_BYTES + 1,
        }
    );
    assert_eq!(resource.keyword, "bytes");
    assert!(resource.path.starts_with("/questions/q~1~0"));
}

#[test]
fn canonical_copy_bounds_large_literals_and_counts_only_retained_equal_aliases() {
    let huge = json!({"default":"x".repeat(4*1024*1024)});
    let failure = compile(&huge).unwrap_err();
    assert_eq!(failure.path, "/default");
    assert_eq!(
        failure.kind,
        DefinitionErrorKind::Resource {
            limit: schema::SCHEMA_BYTES,
            observed: schema::SCHEMA_BYTES + 1,
        }
    );

    // An escaped character occupies six compact JSON bytes, not one.
    let escaped = json!({"default":"\0".repeat(schema::SCHEMA_BYTES/6)});
    assert!(matches!(
        compile(&escaped).unwrap_err().kind,
        DefinitionErrorKind::Resource {
            limit: schema::SCHEMA_BYTES,
            ..
        }
    ));

    let text = "x".repeat(schema::SCHEMA_BYTES - r#"{"title":""}"#.len());
    let canonical = json!({"title":text});
    assert_eq!(canonical.to_string().len(), schema::SCHEMA_BYTES);
    compile(&canonical).unwrap();
    let duplicate = json!({"prompt":text,"title":text});
    assert!(duplicate.to_string().len() > schema::SCHEMA_BYTES);
    let original = duplicate.clone();
    assert_eq!(compile(&duplicate).unwrap().canonical(), &canonical);
    assert_eq!(duplicate, original);
    let over = json!({"prompt":format!("{text}x"),"title":format!("{text}x")});
    assert!(matches!(compile(&over).unwrap_err().kind,
        DefinitionErrorKind::Resource { limit:schema::SCHEMA_BYTES, observed } if observed==schema::SCHEMA_BYTES+1));

    // Equal choices/enum literals must not double-count canonical value nodes.
    // Use distinct integers so standard enum uniqueness remains valid.
    let values: Vec<_> = (0..schema::SCHEMA_NODES - 2).map(|i| json!(i)).collect();
    let duplicate_choices = json!({"choices":values,"enum":values});
    compile(&duplicate_choices).unwrap();
}

#[test]
fn enum_filter_and_prompt_descriptors_are_standard_validator_backed() {
    let dir = tempfile::tempdir().unwrap();
    for (name, doc) in [
        ("app", json!({"hydragen":"=0.0.1", "name":"app"})),
        (
            "source",
            json!({"hydragen":"=0.0.1", "name":"source","questions":{
                "e":{"enum":[false,0,"",null,[],{}],"type":["integer","null"]},
                "s":{"type":"string"}, "b":{"type":"boolean","const":false},
                "i":{"type":"integer"},"n":{"type":"number"},"u":{"type":["string","null"]},
                "r":{"$defs":{"v":{"type":"string"}},"$ref":"#/$defs/v"}
            }}),
        ),
    ] {
        std::fs::create_dir(dir.path().join(name)).unwrap();
        std::fs::write(dir.path().join(name).join("layer.json"), doc.to_string()).unwrap();
    }
    let add = hydragen::dependencies::prepare_add(&dir.path().join("app"), &["../source".into()])
        .unwrap();
    let plan = prepare_questions(&add).unwrap();
    let kinds: std::collections::BTreeMap<_, _> = plan
        .missing()
        .iter()
        .map(|q| (q.id.as_str(), q.prompt()))
        .collect();
    assert_eq!(
        kinds["e"],
        &PromptKind::Enum {
            values: vec![json!(0), Value::Null]
        }
    );
    assert_eq!(kinds["s"], &PromptKind::String);
    assert_eq!(kinds["b"], &PromptKind::Boolean);
    assert_eq!(kinds["i"], &PromptKind::Integer);
    assert_eq!(kinds["n"], &PromptKind::Number);
    assert_eq!(kinds["u"], &PromptKind::Json);
    assert_eq!(kinds["r"], &PromptKind::Json);
    std::fs::write(
        dir.path().join("source/layer.json"),
        json!({"hydragen":"=0.0.1", "name":"source","questions":{"empty":{"choices":[]}}})
            .to_string(),
    )
    .unwrap();
    let add = hydragen::dependencies::prepare_add(&dir.path().join("app"), &["../source".into()])
        .unwrap();
    let failure = prepare_questions(&add).unwrap_err();
    assert!(matches!(
        failure.issues[0].error,
        hydragen::questions::QuestionError::Unanswerable { .. }
    ));
}
