use std::error::Error as _;
use std::fs;
use std::path::Path;

use hydragen::compatibility;
use hydragen::layer_manifest::{
    self, LayerManifestError, LayerManifestFormat as Format, MetadataError, discover, reporting,
    schema,
};
use hydragen::questions::schema::{self as question_schema, DefinitionErrorKind};
use serde_json::{Value, json};

const FUTURE: &str = "=999999999999999999999999999999999.0.0";

// Test serialization deliberately does not validate: malformed content must reach
// the reporting loader rather than fail in a validating production encoder.
fn source_for(format: Format, document: &Value) -> String {
    match format {
        Format::Yaml | Format::Yml => serde_saphyr::to_string(document).unwrap(),
        Format::Toml => toml::to_string(document).unwrap(),
        Format::Json => serde_json::to_string_pretty(document).unwrap(),
        Format::Jsonc => format!("/* authored comment */\n{}", document),
    }
}

fn parse(
    format: Format,
    document: &Value,
) -> Result<reporting::ReportedLayerManifest, LayerManifestError> {
    reporting::parse_source(
        Path::new(format.filename()),
        format,
        source_for(format, document),
    )
}

fn content_violation(error: &LayerManifestError) -> &schema::Violation {
    let LayerManifestError::Metadata {
        source: MetadataError::Schema(schema::Error::Content(violation)),
        ..
    } = error
    else {
        panic!("expected an attributed content violation, got {error:?}");
    };
    violation
}

#[test]
fn reporting_all_five_formats_keep_complete_data_and_exact_declarations() {
    for declaration in [
        FUTURE,
        ">=1.5.0   <2.0.0",
        "=1.0.0-rC.1+Build.007",
        ">=999999999999999999999999999999999.0.0 <1000000000000000000000000000000000.0.0",
    ] {
        let document = json!({
            "$schema": "https://unretrieved.invalid/layer-schema",
            "name": "@team/example",
            "hydragen": declaration,
            "author": {
                "name": "  Example Team  ",
                "email": "team@example.invalid",
                "url": "https://example.invalid/",
                "extra": {"choices": ["literal"]}
            },
            "description": "  Authored description  ",
            "dependencies": ["./does-not-exist", "published@1.2.3+Build.007"],
            "questions": {
                "variant": {
                    "prompt": "Choose a variant",
                    "choices": ["primary", "secondary"],
                    "optional": true,
                    "default": "primary"
                }
            },
            "answers": {
                "./does-not-exist": {
                    "literal": {"prompt": "unchanged", "choices": [false, 0, ""]}
                },
                "published": {"choice": false, "count": 0, "empty": ""}
            },
            "compatibility": {"hydragen": "literal extra, not a declaration"},
            "z-extra": {"prompt": "literal", "choices": [false, 0, ""]}
        });
        for format in Format::ALL {
            let source = source_for(format, &document);
            let path = Path::new("diagnostic-only").join(format.filename());
            let reported = reporting::parse_source(&path, format, source.clone()).unwrap();
            assert_eq!(reported.path, path);
            assert_eq!(reported.format, format);
            assert_eq!(reported.name, "@team/example");
            assert_eq!(reported.compatibility, declaration);
            assert_eq!(reported.document, document);
            assert_eq!(reported.source.as_bytes(), source.as_bytes());
            // Aliases are compiled for validation, never normalized in the data.
            assert!(
                reported.document["questions"]["variant"]
                    .get("title")
                    .is_none()
            );
            assert!(
                reported.document["questions"]["variant"]
                    .get("enum")
                    .is_none()
            );
            assert!(matches!(
                layer_manifest::parse_source(&path, format, source),
                Err(LayerManifestError::Compatibility {
                    source: compatibility::Error::Unsupported { .. },
                    ..
                })
            ));
        }
    }
}

#[test]
fn reporting_and_strict_loading_reject_offline_answer_associations_in_every_format() {
    for (members, key, collision) in [
        (
            json!({"dependencies": ["./missing"], "answers": {"missing": {}}}),
            "missing",
            false,
        ),
        (
            json!({"dependencies": ["./missing"], "answers": {"./other": {}}}),
            "./other",
            false,
        ),
        (json!({"answers": {"orphan": {}}}), "orphan", false),
        (
            json!({"dependencies": ["./missing", "./missing"]}),
            "./missing",
            true,
        ),
        (
            json!({"dependencies": ["@team/shared@1.0.0", "@team/shared@2.0.0"]}),
            "@team/shared",
            true,
        ),
    ] {
        for format in Format::ALL {
            let mut document = members.clone();
            document["name"] = json!("example");
            document["hydragen"] = json!(compatibility::init_requirement().unwrap());
            let source = source_for(format, &document);
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join(format.filename());
            fs::write(&path, &source).unwrap();
            let discovery = discover(directory.path()).unwrap();
            // Missing dependency directories must not hide a document-local
            // association error or trigger any legacy name-key fallback.
            let errors = [
                reporting::parse_source(&path, format, source.clone()).unwrap_err(),
                reporting::load(&discovery).unwrap_err(),
                layer_manifest::parse_source(&path, format, source.clone()).unwrap_err(),
                layer_manifest::load(&discovery).unwrap_err(),
                layer_manifest::load_identity(&discovery).unwrap_err(),
            ];
            for error in errors {
                let LayerManifestError::Metadata {
                    path: actual_path,
                    source: MetadataError::Schema(schema::Error::Association(association)),
                } = &error
                else {
                    panic!("expected structured association failure, got {error:?}");
                };
                assert_eq!(actual_path, &path);
                match association.as_ref() {
                    schema::AssociationError::Collision {
                        key: actual_key,
                        first,
                        second,
                    } => {
                        assert!(collision);
                        assert_eq!(actual_key.as_str(), key);
                        assert_eq!(first.index, 0);
                        assert_eq!(second.index, 1);
                        assert_eq!(
                            first.reference,
                            document["dependencies"][0].as_str().unwrap()
                        );
                        assert_eq!(
                            second.reference,
                            document["dependencies"][1].as_str().unwrap()
                        );
                    }
                    schema::AssociationError::Orphan {
                        instance_path,
                        key: actual_key,
                        ..
                    } => {
                        assert!(!collision);
                        assert_eq!(actual_key, key);
                        assert_eq!(
                            instance_path,
                            &format!("/answers/{}", key.replace('~', "~0").replace('/', "~1"))
                        );
                    }
                }
                let metadata = error
                    .source()
                    .unwrap()
                    .downcast_ref::<MetadataError>()
                    .unwrap();
                assert!(matches!(
                    metadata.source().unwrap().downcast_ref::<schema::Error>(),
                    Some(schema::Error::Association(_))
                ));
            }
            assert!(matches!(
                layer_manifest::validate_document(&document),
                Err(MetadataError::Schema(schema::Error::Association(_)))
            ));
            assert_eq!(fs::read(&path).unwrap(), source.as_bytes());

            // Operational eligibility still wins before association validation;
            // reporting has no such eligibility claim and still rejects content.
            document["hydragen"] = json!(FUTURE);
            let source = source_for(format, &document);
            assert!(matches!(
                layer_manifest::parse_source(&path, format, source.clone()),
                Err(LayerManifestError::Compatibility {
                    source: compatibility::Error::Unsupported { .. },
                    ..
                })
            ));
            assert!(matches!(
                reporting::parse_source(&path, format, source),
                Err(LayerManifestError::Metadata {
                    source: MetadataError::Schema(schema::Error::Association(_)),
                    ..
                })
            ));
        }
    }
}

#[test]
fn reporting_load_preserves_hand_authored_bytes_in_every_format() {
    // Independent literal inputs include comments, noncanonical ordering, CRLF,
    // and no final newline; no production encoder defines these expectations.
    for (format, source) in [
        (
            Format::Yaml,
            "# retain\r\nhydragen: '>=1.5.0   <2.0.0'\r\nname: example",
        ),
        (
            Format::Yml,
            "# retain\r\nhydragen: '>=1.5.0   <2.0.0'\r\nname: example",
        ),
        (
            Format::Toml,
            "# retain\r\nhydragen = '>=1.5.0   <2.0.0'\r\nname = 'example'",
        ),
        (
            Format::Json,
            "{\r\n  \"hydragen\": \">=1.5.0   <2.0.0\", \"name\": \"example\"\r\n}",
        ),
        (
            Format::Jsonc,
            "{/* retain */\r\n \"hydragen\": \">=1.5.0   <2.0.0\", \"name\": \"example\",\r\n}",
        ),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(format.filename());
        fs::write(&path, source).unwrap();
        let discovery = discover(directory.path()).unwrap();
        let reported = reporting::load(&discovery).unwrap();
        assert_eq!(reported.path, path);
        assert_eq!(reported.format, format);
        assert_eq!(reported.compatibility, ">=1.5.0   <2.0.0");
        assert_eq!(reported.source.as_bytes(), source.as_bytes());
        assert_eq!(fs::read(&path).unwrap(), source.as_bytes());
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
        assert!(matches!(
            discovery.load(),
            Err(LayerManifestError::Compatibility {
                source: compatibility::Error::Unsupported { .. },
                ..
            })
        ));
        assert_eq!(fs::read(path).unwrap(), source.as_bytes());
    }
}

#[test]
fn reporting_missing_malformed_and_empty_declarations_are_content_failures_in_all_formats() {
    let mut documents = vec![json!({"name": "example", "compatibility": FUTURE})];
    for declaration in [
        json!(""),
        json!(false),
        json!(42),
        json!("^1.5.0"),
        json!("=01.5.0"),
        json!(">=1.5.0\t<2.0.0"),
        json!("=1.0.0\n"),
        json!(">=1.5.0-rc.1 <2.0.0"),
    ] {
        documents.push(json!({"name": "example", "hydragen": declaration}));
    }
    for document in documents {
        for format in Format::ALL {
            let error = parse(format, &document).unwrap_err();
            let violation = content_violation(&error);
            if document.get("hydragen").is_none() {
                assert!(matches!(
                    &violation.kind,
                    schema::ViolationKind::Required { property } if property == "hydragen"
                ));
            } else {
                assert_eq!(violation.instance_path, "/hydragen");
            }
            let LayerManifestError::Metadata { path, .. } = &error else {
                unreachable!()
            };
            assert_eq!(path, Path::new(format.filename()));
        }
    }
}

#[test]
fn reporting_empty_and_reversed_intervals_keep_ordered_bounds_classification() {
    for declaration in [
        ">=1.5.0 <1.5.0",
        ">=2.0.0 <1.5.0",
        ">=1000000000000000000000000000000000.0.0 <999999999999999999999999999999999.0.0",
    ] {
        for format in Format::ALL {
            let error =
                parse(format, &json!({"name": "example", "hydragen": declaration})).unwrap_err();
            let violation = content_violation(&error);
            assert_eq!(violation.kind, schema::ViolationKind::CompatibilityBounds);
            assert_eq!(violation.keyword, "orderedBounds");
            assert_eq!(violation.instance_path, "/hydragen");
        }
    }
}

#[test]
fn reporting_validates_the_whole_document_in_every_format() {
    for (field, value) in [
        ("name", json!("Uppercase")),
        ("author", json!({"name": "Team", "email": "not an email"})),
        ("description", json!("   ")),
        ("dependencies", json!(["unversioned-name"])),
        ("questions", json!([])),
        ("answers", json!({"Uppercase": {}})),
    ] {
        for format in Format::ALL {
            let mut document = json!({"name": "example", "hydragen": FUTURE});
            document[field] = value.clone();
            let error = parse(format, &document).unwrap_err();
            assert!(
                matches!(error, LayerManifestError::Metadata { .. }),
                "{error:?}"
            );
        }
    }
    for document in [json!(null), json!([]), json!("layer"), json!(42)] {
        let error = reporting::parse_source(
            Path::new("unread/layer.json"),
            Format::Json,
            document.to_string(),
        )
        .unwrap_err();
        assert!(matches!(
            error,
            LayerManifestError::Metadata {
                source: MetadataError::NotObject,
                ..
            }
        ));
    }
}

#[test]
fn reporting_compiles_source_question_schemas_in_all_formats_even_when_optional() {
    for (definition, expected) in [
        (json!({"type": 42}), DefinitionErrorKind::InvalidSchema),
        (
            json!({"$ref": "https://unavailable.invalid/schema"}),
            DefinitionErrorKind::UnsupportedProfile,
        ),
        (
            json!({"$ref": "file:///not-to-be-read"}),
            DefinitionErrorKind::UnsupportedProfile,
        ),
        (
            json!({"$schema": "http://json-schema.org/draft-07/schema#"}),
            DefinitionErrorKind::UnsupportedProfile,
        ),
    ] {
        for optional in [false, true] {
            let mut definition = definition.clone();
            definition["optional"] = json!(optional);
            let document = json!({
                "name": "example", "hydragen": FUTURE,
                "questions": {"q/~": definition}
            });
            for format in Format::ALL {
                let error = parse(format, &document).unwrap_err();
                let violation = content_violation(&error);
                let schema::ViolationKind::QuestionDefinition(detail) = &violation.kind else {
                    panic!("source-authored schema failure lost its classification: {error:?}");
                };
                assert_eq!(detail.kind, expected);
                assert!(detail.path.starts_with("/questions/q~1~0"));
                assert_eq!(violation.instance_path, detail.path);
            }
        }
    }
}

#[test]
fn reporting_alias_conflicts_keep_both_attributed_question_paths() {
    for format in Format::ALL {
        let error = parse(
            format,
            &json!({
                "name": "example", "hydragen": FUTURE,
                "questions": {"q/~": {"prompt": "one", "title": "two"}}
            }),
        )
        .unwrap_err();
        let schema::ViolationKind::QuestionDefinition(detail) = &content_violation(&error).kind
        else {
            panic!("expected a source question alias conflict");
        };
        assert_eq!(detail.path, "/questions/q~1~0/prompt");
        assert_eq!(
            detail.kind,
            DefinitionErrorKind::AliasConflict {
                canonical_path: "/questions/q~1~0/title".into()
            }
        );
    }
}

#[test]
fn reporting_preserves_question_byte_depth_and_node_resource_refusals() {
    let nested = (0..question_schema::SCHEMA_DEPTH).fold(json!(false), |value, _| json!([value]));
    for definition in [
        json!({"optional": true, "default": "x".repeat(question_schema::SCHEMA_BYTES)}),
        json!({"optional": true, "default": nested}),
        json!({"optional": true, "default": vec![false; question_schema::SCHEMA_NODES]}),
    ] {
        for format in Format::ALL {
            let error = parse(
                format,
                &json!({
                    "name": "example", "hydragen": FUTURE,
                    "questions": {"bounded": definition}
                }),
            )
            .unwrap_err();
            let schema::ViolationKind::QuestionDefinition(detail) = &content_violation(&error).kind
            else {
                panic!("resource refusal must remain attributed content: {error:?}");
            };
            assert!(matches!(detail.kind, DefinitionErrorKind::Resource { .. }));
            assert!(detail.path.starts_with("/questions/bounded"));
        }
    }
}

#[test]
fn reporting_preserves_expanded_reference_resource_refusal() {
    let mut definitions = serde_json::Map::new();
    definitions.insert("n0".into(), json!(true));
    for index in 1..=8 {
        definitions.insert(
            format!("n{index}"),
            json!({"allOf": [
                {"$ref": format!("#/$defs/n{}", index - 1)},
                {"$ref": format!("#/$defs/n{}", index - 1)}
            ]}),
        );
    }
    // This fits the authored tree budget but expands beyond 4096 visits.
    for index in 0..1058 {
        definitions.insert(format!("extra{index}"), json!(true));
    }
    let document = json!({
        "name": "example", "hydragen": FUTURE,
        "questions": {"expanded": {"$defs": definitions, "$ref": "#/$defs/n8"}}
    });
    for format in Format::ALL {
        let error = parse(format, &document).unwrap_err();
        let schema::ViolationKind::QuestionDefinition(detail) = &content_violation(&error).kind
        else {
            panic!("expanded resource refusal lost its source attribution: {error:?}");
        };
        assert!(matches!(
            detail.kind,
            DefinitionErrorKind::Resource {
                limit: question_schema::EXPANDED_NODES,
                observed: 4097
            }
        ));
        assert!(detail.path.starts_with("/questions/expanded"));
    }
}

#[test]
fn reporting_rejects_unresolved_and_recursive_source_questions() {
    for definition in [
        json!({"$ref": "#/$defs/missing"}),
        json!({"$ref": "#"}),
        json!({"properties": {"recursive": {"$ref": "#"}}}),
    ] {
        for format in Format::ALL {
            let error = parse(
                format,
                &json!({
                    "name": "example", "hydragen": FUTURE,
                    "questions": {"invalid": definition}
                }),
            )
            .unwrap_err();
            assert!(matches!(
                content_violation(&error).kind,
                schema::ViolationKind::QuestionDefinition(_)
            ));
        }
    }
}

#[test]
fn reporting_and_operational_parse_keep_different_eligibility_and_unchanged_precedence() {
    for format in Format::ALL {
        for invalid_content in [
            json!({"author": false}),
            json!({"questions": {"future": {"$ref": "https://unavailable.invalid/new"}}}),
        ] {
            let mut document = json!({"name": "example", "hydragen": FUTURE});
            for (key, value) in invalid_content.as_object().unwrap() {
                document[key] = value.clone();
            }
            let source = source_for(format, &document);
            let path = Path::new(format.filename());
            assert!(matches!(
                reporting::parse_source(path, format, source.clone()),
                Err(LayerManifestError::Metadata { .. })
            ));
            assert!(matches!(
                layer_manifest::parse_source(path, format, source.clone()),
                Err(LayerManifestError::Compatibility {
                    name: Some(name),
                    source: compatibility::Error::Unsupported { requirement, .. },
                    ..
                }) if name == "example" && requirement == FUTURE
            ));
            let directory = tempfile::tempdir().unwrap();
            let file = directory.path().join(format.filename());
            fs::write(&file, &source).unwrap();
            let discovery = discover(directory.path()).unwrap();
            assert!(matches!(
                reporting::load(&discovery),
                Err(LayerManifestError::Metadata { .. })
            ));
            assert!(matches!(
                layer_manifest::load(&discovery),
                Err(LayerManifestError::Compatibility {
                    source: compatibility::Error::Unsupported { .. },
                    ..
                })
            ));
            assert_eq!(fs::read(&file).unwrap(), source.as_bytes());
        }
        for declaration in [None, Some("^1.0.0"), Some(">=2.0.0 <1.0.0")] {
            let mut document = json!({
                "name": "Uppercase", "author": false,
                "questions": {"bad": {"type": 42}}
            });
            if let Some(declaration) = declaration {
                document["hydragen"] = json!(declaration);
            }
            let error = layer_manifest::parse_source(
                Path::new(format.filename()),
                format,
                source_for(format, &document),
            )
            .unwrap_err();
            let LayerManifestError::Compatibility {
                name: None,
                source: compatibility::Error::Schema(schema::Error::Content(violation)),
                ..
            } = error
            else {
                panic!("declaration rejection must precede invalid names and questions: {error:?}");
            };
            if declaration.is_none() {
                assert!(matches!(
                    violation.kind,
                    schema::ViolationKind::Required { property } if property == "hydragen"
                ));
            } else {
                assert_eq!(violation.instance_path, "/hydragen");
            }
        }
    }
}

#[test]
fn reporting_does_not_change_supported_operational_loading() {
    for format in Format::ALL {
        let document = json!({
            "name": "example", "hydragen": compatibility::init_requirement().unwrap(),
            "questions": {"variant": {"prompt": "Variant", "choices": ["one"]}}
        });
        let source = source_for(format, &document);
        let path = Path::new(format.filename());
        let reported = reporting::parse_source(path, format, source.clone()).unwrap();
        let operational = layer_manifest::parse_source(path, format, source).unwrap();
        assert_eq!(reported.document, operational.document);
        assert_eq!(reported.source, operational.source);
        assert_eq!(reported.compatibility, operational.compatibility);
        assert_eq!(reported.name, operational.metadata.name);
        assert_eq!(operational.questions["variant"].title(), Some("Variant"));
    }
}

#[test]
fn reporting_discovery_retains_all_five_candidates_and_never_falls_back() {
    let directory = tempfile::tempdir().unwrap();
    for format in Format::ALL {
        fs::write(
            directory.path().join(format.filename()),
            source_for(format, &json!({"name": "example", "hydragen": FUTURE})),
        )
        .unwrap();
    }
    let discovery = discover(directory.path()).unwrap();
    assert!(discovery.has_duplicates());
    assert_eq!(discovery.candidates.len(), 5);
    assert_eq!(reporting::load(&discovery).unwrap().format, Format::Yaml);
    let selected = directory.path().join("layer.yaml");
    fs::write(&selected, "name: example\nhydragen: '^1.0.0'\n").unwrap();
    let error = reporting::load(&discovery).unwrap_err();
    assert!(matches!(
        error, LayerManifestError::Metadata { ref path, .. } if *path == selected
    ));
    fs::write(&selected, "name: [unterminated").unwrap();
    assert!(matches!(
        reporting::load(&discovery),
        Err(LayerManifestError::Decode { path, format: Format::Yaml, .. }) if path == selected
    ));
    fs::remove_file(&selected).unwrap();
    assert!(matches!(
        reporting::load(&discovery),
        Err(LayerManifestError::Io { path, .. }) if path == selected
    ));
    // Even a stale observation does not re-discover a different candidate.
    assert_eq!(discovery.selected().unwrap().format, Format::Yaml);
}

#[test]
fn reporting_is_single_directory_and_does_not_traverse_dependencies() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("layer.json");
    let source = json!({
        "name": "dependent", "hydragen": FUTURE,
        "dependencies": ["./missing", "published@1.0.0"],
        "questions": {"required": {"type": "string"}}
    })
    .to_string();
    fs::write(&root, &source).unwrap();
    let nested = directory.path().join("nested");
    fs::create_dir(&nested).unwrap();
    assert_eq!(
        reporting::load(&discover(directory.path()).unwrap())
            .unwrap()
            .name,
        "dependent"
    );
    assert!(matches!(
        reporting::load(&discover(&nested).unwrap()),
        Err(LayerManifestError::Missing { directory }) if directory == nested
    ));
    assert_eq!(fs::read(root).unwrap(), source.as_bytes());
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 2);
    assert_eq!(fs::read_dir(nested).unwrap().count(), 0);
}

#[test]
fn reporting_decode_errors_keep_format_source_path_and_duplicate_guards() {
    for (format, source) in [
        (
            Format::Yaml,
            "name: example\nname: repeated\nhydragen: '=1.0.0'",
        ),
        (
            Format::Yml,
            "name: example\nname: repeated\nhydragen: '=1.0.0'",
        ),
        (
            Format::Toml,
            "name = 'example'\nname = 'repeated'\nhydragen = '=1.0.0'",
        ),
        (
            Format::Json,
            r#"{"name":"example","name":"repeated","hydragen":"=1.0.0"}"#,
        ),
        (
            Format::Jsonc,
            r#"{"name":"example",/* duplicate */"name":"repeated","hydragen":"=1.0.0"}"#,
        ),
    ] {
        let path = Path::new("source\ncontext").join(format.filename());
        let error = reporting::parse_source(&path, format, source.into()).unwrap_err();
        assert!(matches!(
            &error, LayerManifestError::Decode { path: actual, format: actual_format, message }
                if *actual == path && *actual_format == format && !message.is_empty()
        ));
        let rendered = error.to_string();
        assert!(!rendered.contains('\n'));
        assert!(rendered.contains(r"source\ncontext"));
    }
}

#[test]
fn reporting_load_rejects_invalid_utf8_nonregular_and_missing_selected_files() {
    let directory = tempfile::tempdir().unwrap();
    let discovery = discover(directory.path()).unwrap();
    assert!(matches!(
        reporting::load(&discovery),
        Err(LayerManifestError::Missing { .. })
    ));
    let path = directory.path().join("layer.yaml");
    fs::write(&path, [0xff, 0xfe]).unwrap();
    let discovery = discover(directory.path()).unwrap();
    assert!(matches!(
        reporting::load(&discovery),
        Err(LayerManifestError::Io { path: actual, source, .. })
            if actual == path && source.kind() == std::io::ErrorKind::InvalidData
    ));
    assert_eq!(fs::read(&path).unwrap(), [0xff, 0xfe]);
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert!(matches!(
        reporting::load(&discovery), Err(LayerManifestError::NotRegular { path: actual }) if actual == path
    ));
}

#[test]
fn reporting_errors_retain_shared_setup_content_and_io_source_types() {
    // Public APIs do not inject a faulty bundled schema. Exercise the shared
    // wrapper with the real setup error returned by an unknown schema selector;
    // do not misrepresent an invalid source question as a setup fault.
    let setup = schema::validate_field("unknown-reporting-selector", "value").unwrap_err();
    assert!(matches!(setup, schema::Error::Setup { .. }));
    let error = LayerManifestError::Metadata {
        path: "layer.json".into(),
        source: MetadataError::Schema(setup),
    };
    let metadata = error
        .source()
        .unwrap()
        .downcast_ref::<MetadataError>()
        .unwrap();
    assert!(matches!(
        metadata.source().unwrap().downcast_ref::<schema::Error>(),
        Some(schema::Error::Setup { .. })
    ));
    let invalid = parse(
        Format::Json,
        &json!({
            "name": "example", "hydragen": FUTURE, "questions": {"bad": {"type": 42}}
        }),
    )
    .unwrap_err();
    assert!(matches!(
        content_violation(&invalid).kind,
        schema::ViolationKind::QuestionDefinition(_)
    ));
    assert!(invalid.source().unwrap().is::<MetadataError>());
    let directory = tempfile::tempdir().unwrap();
    fs::write(directory.path().join("layer.json"), [0xff]).unwrap();
    let error = reporting::load(&discover(directory.path()).unwrap()).unwrap_err();
    assert!(matches!(error, LayerManifestError::Io { .. }));
    assert!(error.source().unwrap().is::<std::io::Error>());
}

#[cfg(unix)]
#[test]
fn reporting_shared_loader_handles_regular_and_dangling_symlinks_without_fallback() {
    use std::os::unix::fs::symlink;

    let directory = tempfile::tempdir().unwrap();
    let target = directory.path().join("source.txt");
    let source = format!("name: example\nhydragen: '{FUTURE}'\n");
    fs::write(&target, &source).unwrap();
    let selected = directory.path().join("layer.yaml");
    symlink(&target, &selected).unwrap();
    fs::write(
        directory.path().join("layer.json"),
        json!({"name": "lower", "hydragen": FUTURE}).to_string(),
    )
    .unwrap();
    let discovery = discover(directory.path()).unwrap();
    let reported = reporting::load(&discovery).unwrap();
    assert_eq!(reported.path, selected);
    assert_eq!(reported.source, source);
    fs::remove_file(&target).unwrap();
    assert!(matches!(
        reporting::load(&discovery), Err(LayerManifestError::Io { path, .. }) if path == selected
    ));
}
