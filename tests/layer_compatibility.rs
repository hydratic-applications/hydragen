use std::fs;
use std::path::{Path, PathBuf};

use hydragen::compatibility::{self, Error as CompatibilityError};
use hydragen::dependencies::{DependencyError, SourceOrigin, prepare_add};
use hydragen::layer_manifest::edit::{
    EditError, append_dependencies, append_dependencies_and_answers,
};
use hydragen::layer_manifest::{
    LayerManifestError, LayerManifestFormat as F, parse_source, schema,
};
use hydragen::questions::{SuppliedAnswers, prepare_questions};
use hydragen::{Metadata, create_init, discover, inspect_init, validate_document};
use serde_json::{Value, json};

const CURRENT_SUPPORT: &str = concat!("=", env!("CARGO_PKG_VERSION"));

// These encode exactly the supplied fixture. In particular, they never insert a
// declaration: missing-hydragen cases must reach the real library boundary.
fn source(document: &Value, format: F) -> String {
    match format {
        F::Yaml | F::Yml => serde_saphyr::to_string(document).unwrap(),
        F::Toml => toml::to_string(document).unwrap(),
        F::Json => document.to_string(),
        F::Jsonc => format!("// independently authored fixture\n{document}\n"),
    }
}

fn write(directory: &Path, document: &Value, format: F) -> (PathBuf, String) {
    fs::create_dir_all(directory).unwrap();
    let path = directory.join(format.filename());
    let text = source(document, format);
    fs::write(&path, &text).unwrap();
    (path, text)
}

fn unsupported(error: &LayerManifestError, path: &Path, name: Option<&str>, requirement: &str) {
    let LayerManifestError::Compatibility {
        path: actual_path,
        name: actual_name,
        source:
            CompatibilityError::Unsupported {
                requirement: actual,
                running,
            },
    } = error
    else {
        panic!("expected an attributed support refusal, got {error:?}");
    };
    assert_eq!(actual_path, path);
    assert_eq!(actual_name.as_deref(), name);
    assert_eq!(actual, requirement);
    assert_eq!(running, compatibility::RUNNING_VERSION);
}

#[test]
fn missing_declarations_are_explicit_content_and_operational_failures_in_every_format() {
    let document = json!({"name":"review-required","questions":{"q":true}});
    let schema::Error::Content(content) = schema::validate(&document).unwrap_err() else {
        panic!("missing hydragen is a content failure");
    };
    assert_eq!(content.instance_path, "");
    assert_eq!(
        content.kind,
        schema::ViolationKind::Required {
            property: "hydragen".into()
        }
    );
    assert!(validate_document(&document).is_err());
    for format in F::ALL {
        let root = tempfile::tempdir().unwrap();
        let (path, original) = write(root.path(), &document, format);
        for error in [
            parse_source(&path, format, original.clone()).unwrap_err(),
            discover(root.path()).unwrap().load().unwrap_err(),
        ] {
            let LayerManifestError::Compatibility {
                path: actual,
                name,
                source: CompatibilityError::Schema(schema::Error::Content(violation)),
            } = error
            else {
                panic!("missing hydragen must not become an unrelated failure: {error:?}");
            };
            assert_eq!(actual, path);
            assert_eq!(name.as_deref(), Some("review-required"));
            assert_eq!(violation.instance_path, content.instance_path);
            assert_eq!(violation.kind, content.kind);
            assert_eq!(violation.keyword, content.keyword);
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }
}

#[test]
fn former_root_key_is_not_a_fallback_for_missing_or_invalid_hydragen_in_any_format() {
    for declaration in [None, Some(json!(false)), Some(json!("^0.1.0"))] {
        let mut document = json!({
            "name":"review-required", "compatibility":"=0.1.0",
            "questions":{"q":{"$ref":"must-not-compile.json"}}
        });
        if let Some(value) = &declaration {
            document["hydragen"] = value.clone();
        }
        let schema::Error::Content(expected) = schema::validate(&document).unwrap_err() else {
            panic!("the former key cannot supply a valid declaration");
        };
        if declaration.is_none() {
            assert_eq!(expected.instance_path, "");
            assert_eq!(
                expected.kind,
                schema::ViolationKind::Required {
                    property: "hydragen".into()
                }
            );
        } else {
            assert_eq!(expected.instance_path, "/hydragen");
        }
        assert!(validate_document(&document).is_err());
        for format in F::ALL {
            let root = tempfile::tempdir().unwrap();
            let (path, original) = write(root.path(), &document, format);
            let parsed = parse_source(&path, format, original.clone()).unwrap_err();
            let loaded = discover(root.path()).unwrap().load().unwrap_err();
            let failure = prepare_add(root.path(), &["../must-not-resolve".into()]).unwrap_err();
            assert_eq!(failure.errors.len(), 1);
            assert_eq!(failure.errors[0].origin, SourceOrigin::Current);
            let DependencyError::LayerManifest(verified) = &failure.errors[0].error else {
                panic!("support refusal must precede dependency resolution");
            };
            for error in [&parsed, &loaded, verified.as_ref()] {
                let LayerManifestError::Compatibility {
                    path: actual,
                    name,
                    source: CompatibilityError::Schema(schema::Error::Content(violation)),
                } = error
                else {
                    panic!("the former key bypassed the Hydragen gate: {error:?}");
                };
                assert_eq!(
                    fs::canonicalize(actual).unwrap(),
                    fs::canonicalize(&path).unwrap()
                );
                assert_eq!(name.as_deref(), Some("review-required"));
                assert_eq!(violation.instance_path, expected.instance_path);
                assert_eq!(violation.kind, expected.kind);
                assert_eq!(violation.keyword, expected.keyword);
            }
            assert_eq!(fs::read_to_string(&path).unwrap(), original);
            assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
        }
    }
}

#[test]
fn invalid_declarations_fail_as_content_not_unsupported_versions_or_repair() {
    for value in [
        Value::Null,
        json!(false),
        json!(42),
        json!([]),
        json!({}),
        json!(""),
        json!("0.1.0"),
        json!("^0.1.0"),
        json!(" =0.1.0"),
        json!(">=0.1.0 <0.1.0"),
        json!(">=1.0.0 <0.1.0"),
    ] {
        let document = json!({"name":"invalid","hydragen":value});
        assert!(matches!(
            schema::validate(&document),
            Err(schema::Error::Content(_))
        ));
        for format in F::ALL {
            if format == F::Toml && value.is_null() {
                continue;
            }
            let root = tempfile::tempdir().unwrap();
            let (path, original) = write(root.path(), &document, format);
            let error = discover(root.path()).unwrap().load().unwrap_err();
            let LayerManifestError::Compatibility {
                path: actual,
                source: CompatibilityError::Schema(schema::Error::Content(violation)),
                ..
            } = error
            else {
                panic!("{format}: {value}: {error:?}");
            };
            assert_eq!(actual, path);
            assert_eq!(violation.instance_path, "/hydragen");
            if value.as_str().is_some_and(|text| text.starts_with(">=")) {
                assert_eq!(violation.kind, schema::ViolationKind::CompatibilityBounds);
            }
            assert_eq!(fs::read_to_string(&path).unwrap(), original);
            assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
        }
    }
}

#[test]
fn content_only_validation_accepts_foreign_support_without_granting_operational_eligibility() {
    for requirement in ["=0.1.0", "=0.2.0", "=1.0.0-rc.1", ">=1.0.0 <2.0.0"] {
        let document = json!({"name":"foreign","hydragen":requirement,"questions":{"q":true}});
        let original = document.clone();
        schema::validate(&document).unwrap();
        assert_eq!(validate_document(&document).unwrap().name, "foreign");
        assert_eq!(document, original);
        for format in F::ALL {
            let path = Path::new("/diagnostic-only").join(format.filename());
            let error = parse_source(&path, format, source(&document, format)).unwrap_err();
            unsupported(&error, &path, Some("foreign"), requirement);
        }
    }
}

#[test]
fn operational_guard_precedes_unrelated_metadata_and_source_question_interpretation() {
    for unrelated in [
        json!({"author":false}),
        json!({"$schema":false}),
        json!({"dependencies":["bare-name"]}),
        json!({"questions":{"q":{"type":"future-type"}}}),
        json!({"questions":{"q":{"$ref":"https://unreachable.invalid/new-dialect"}}}),
        json!({"questions":{"q":{"prompt":"one","title":"two"}}}),
    ] {
        let mut document = json!({"name":"newer","hydragen":"=9.0.0"});
        document
            .as_object_mut()
            .unwrap()
            .extend(unrelated.as_object().unwrap().clone());
        // This proves the fixture really has a second content failure, rather
        // than relying on a vacuously valid unfamiliar extension.
        assert!(schema::validate(&document).is_err());
        for format in F::ALL {
            let root = tempfile::tempdir().unwrap();
            let (path, original) = write(root.path(), &document, format);
            unsupported(
                &discover(root.path()).unwrap().load().unwrap_err(),
                &path,
                Some("newer"),
                "=9.0.0",
            );
            assert_eq!(fs::read_to_string(&path).unwrap(), original);
            assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
        }
        document["hydragen"] = json!(CURRENT_SUPPORT);
        assert!(matches!(
            parse_source(Path::new("layer.json"), F::Json, document.to_string()),
            Err(LayerManifestError::Metadata { .. })
        ));
    }
}

#[test]
fn compatibility_refusal_uses_a_name_only_when_independently_valid() {
    for name in [
        None,
        Some(json!("Invalid-Name")),
        Some(json!(7)),
        Some(json!("valid")),
    ] {
        let mut document = json!({"hydragen":"=9.0.0","questions":{"q":{"type":42}}});
        if let Some(name) = &name {
            document["name"] = name.clone();
        }
        for format in F::ALL {
            let path = Path::new("/diagnostic-only").join(format.filename());
            let error = parse_source(&path, format, source(&document, format)).unwrap_err();
            unsupported(
                &error,
                &path,
                if name == Some(json!("valid")) {
                    Some("valid")
                } else {
                    None
                },
                "=9.0.0",
            );
        }
    }
}

#[test]
fn missing_and_invalid_names_still_fail_after_a_matching_declaration() {
    for name in [None, Some(json!("Invalid-Name")), Some(json!(7))] {
        let mut document = json!({"hydragen":CURRENT_SUPPORT});
        if let Some(name) = name {
            document["name"] = name;
        }
        for format in F::ALL {
            assert!(matches!(
                parse_source(
                    Path::new(format.filename()),
                    format,
                    source(&document, format)
                ),
                Err(LayerManifestError::Metadata { .. })
            ));
        }
    }
}

#[test]
fn unsupported_selection_never_falls_back_to_lower_priority_or_parent_layers() {
    for (index, higher) in F::ALL.into_iter().enumerate() {
        for lower in F::ALL.into_iter().skip(index + 1) {
            let root = tempfile::tempdir().unwrap();
            write(
                root.path(),
                &json!({"name":"parent","hydragen":CURRENT_SUPPORT}),
                F::Json,
            );
            let child = root.path().join("child");
            let (selected, original) = write(
                &child,
                &json!({"name":"selected","hydragen":"=9.0.0"}),
                higher,
            );
            let (fallback, fallback_bytes) = write(
                &child,
                &json!({"name":"fallback","hydragen":CURRENT_SUPPORT}),
                lower,
            );
            let discovery = discover(&child).unwrap();
            assert!(discovery.has_duplicates());
            unsupported(
                &discovery.load().unwrap_err(),
                &selected,
                Some("selected"),
                "=9.0.0",
            );
            let failure = prepare_add(&child, &["../unavailable".into()]).unwrap_err();
            assert_eq!(failure.errors.len(), 1);
            assert_eq!(failure.errors[0].origin, SourceOrigin::Current);
            assert_eq!(failure.discoveries.len(), 1);
            assert_eq!(
                failure.discoveries[0].selected().unwrap().path,
                fs::canonicalize(&selected).unwrap()
            );
            assert_eq!(fs::read_to_string(selected).unwrap(), original);
            assert_eq!(fs::read_to_string(fallback).unwrap(), fallback_bytes);
            assert_eq!(fs::read_dir(&child).unwrap().count(), 2);
        }
    }
}

#[test]
fn direct_library_init_builds_complete_minimal_documents_without_changing_metadata_input() {
    compatibility::ensure_ready().unwrap();
    assert_eq!(compatibility::RUNNING_VERSION, env!("CARGO_PKG_VERSION"));
    assert_eq!(compatibility::init_requirement().unwrap(), CURRENT_SUPPORT);
    let metadata = Metadata {
        name: "library".into(),
        author: None,
        description: None,
    };
    // Metadata is descriptive input, not a complete persisted layer document.
    assert_eq!(
        serde_json::to_value(&metadata).unwrap(),
        json!({"name":"library"})
    );
    for format in F::ALL {
        let root = tempfile::tempdir().unwrap();
        let prepared = inspect_init(root.path()).unwrap().prepare().unwrap();
        let created = create_init(prepared, &metadata, format).unwrap();
        let text = fs::read_to_string(&created.path).unwrap();
        let independently_decoded: Value = match format {
            F::Yaml | F::Yml => serde_saphyr::from_str(&text).unwrap(),
            F::Toml => serde_json::to_value(toml::from_str::<toml::Table>(&text).unwrap()).unwrap(),
            F::Json | F::Jsonc => serde_json::from_str(&text).unwrap(),
        };
        assert_eq!(
            independently_decoded,
            json!({"name":"library","hydragen":CURRENT_SUPPORT})
        );
        let loaded = discover(root.path()).unwrap().load().unwrap();
        assert_eq!(loaded.compatibility, CURRENT_SUPPORT);
        assert_eq!(loaded.document, independently_decoded);
        assert_eq!(loaded.metadata, metadata);
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }
}

#[test]
fn accepted_multispace_requirements_survive_combined_answer_only_and_formatting_updates() {
    const REQUIREMENT: &str = ">=0.0.1   <1.0.0";
    for format in F::ALL {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        let (source_path, source_bytes) = write(
            &root.path().join("source"),
            &json!({"name":"source","hydragen":CURRENT_SUPPORT,"questions":{"q":true}}),
            F::Json,
        );
        for mode in ["combined", "answer-only", "formatting-only"] {
            let mut expected = json!({
                "name":"app", "hydragen":REQUIREMENT,
                "compatibility":{"hydragen":false,"nested":{"compatibility":"literal"}},
                "custom":{"keep":[false,0],"hydragen":"not a declaration","compatibility":[true,7]},
                "questions":{"own":{"const":{"hydragen":false,"compatibility":"literal"}}}
            });
            if mode != "combined" {
                expected["dependencies"] = json!(["../source"]);
            }
            if mode == "formatting-only" {
                expected["answers"] = json!({"../source":{"q":false}});
            }
            let (path, original) = write(&app, &expected, format);
            let plan = prepare_add(&app, &["../source".into()]).unwrap();
            assert_eq!(plan.current().compatibility, REQUIREMENT);
            let questions = prepare_questions(&plan).unwrap();
            let answers = questions
                .complete(
                    &SuppliedAnswers::from_value(json!({"../source":{"q":false}}), None).unwrap(),
                )
                .unwrap();
            assert_eq!(
                answers.answer_count(),
                usize::from(mode != "formatting-only")
            );
            let candidate = append_dependencies_and_answers(
                plan.current(),
                &plan.new_references().collect::<Vec<_>>(),
                &answers,
            )
            .unwrap();
            expected["dependencies"] = json!(["../source"]);
            expected["answers"] = json!({"../source":{"q":false}});
            let decoded = parse_source(&path, format, candidate.clone()).unwrap();
            assert_eq!(decoded.document, expected);
            assert_eq!(decoded.compatibility, REQUIREMENT);
            assert_eq!(append_dependencies(&decoded, &[]).unwrap(), candidate);
            assert_eq!(fs::read_to_string(&path).unwrap(), original);
            assert_eq!(fs::read_to_string(&source_path).unwrap(), source_bytes);
            assert_eq!(fs::read_dir(&app).unwrap().count(), 1);
            hydragen::replacement::replace_layer_manifest(&path, candidate.as_bytes()).unwrap();
            assert_eq!(discover(&app).unwrap().load().unwrap().document, expected);
        }
    }
}

#[test]
fn existing_and_requested_direct_failures_are_ordered_and_no_partial_batch_is_staged() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("app");
    let (current_path, current_bytes) = write(
        &app,
        &json!({
            "name":"app","hydragen":CURRENT_SUPPORT,"dependencies":["../old","offline@1.2.3"]
        }),
        F::Json,
    );
    let (old_path, old_bytes) = write(
        &root.path().join("old"),
        &json!({"name":"old","hydragen":"=0.2.0"}),
        F::Yaml,
    );
    let (new_path, new_bytes) = write(
        &root.path().join("new"),
        &json!({
            "name":"new","hydragen":"=9.0.0","questions":{"q":{"type":"future"}}
        }),
        F::Toml,
    );
    write(
        &root.path().join("good"),
        &json!({"name":"good","hydragen":CURRENT_SUPPORT}),
        F::Json,
    );
    let failure = prepare_add(&app, &["../good".into(), "../new".into()]).unwrap_err();
    assert_eq!(failure.errors.len(), 2);
    assert!(matches!(
        failure.errors[0].origin,
        SourceOrigin::Existing { index: 0, .. }
    ));
    assert!(matches!(
        failure.errors[1].origin,
        SourceOrigin::Argument { index: 1, .. }
    ));
    for (failure, path, name, requirement) in [
        (&failure.errors[0], &old_path, "old", "=0.2.0"),
        (&failure.errors[1], &new_path, "new", "=9.0.0"),
    ] {
        let DependencyError::LayerManifest(error) = &failure.error else {
            panic!("expected compatibility failure: {failure:?}");
        };
        unsupported(
            error,
            &fs::canonicalize(path).unwrap(),
            Some(name),
            requirement,
        );
    }
    for (path, original) in [
        (current_path, current_bytes),
        (old_path, old_bytes),
        (new_path, new_bytes),
    ] {
        assert_eq!(fs::read_to_string(path).unwrap(), original);
    }
    assert_eq!(fs::read_dir(app).unwrap().count(), 1);
}

#[test]
fn repeats_recheck_current_and_existing_direct_source_support_before_noop_or_questions() {
    for unsupported_current in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        let (current_path, current_bytes) = write(
            &app,
            &json!({
                "name":"app","hydragen":if unsupported_current { "=9.0.0" } else { CURRENT_SUPPORT },
                "dependencies":["../source"],"answers":{"../source":{"q":false}}
            }),
            F::Json,
        );
        let (source_path, source_bytes) = write(
            &root.path().join("source"),
            &json!({
                "name":"source","hydragen":if unsupported_current { CURRENT_SUPPORT } else { "=9.0.0" },
                "questions":{"q":true}
            }),
            F::Json,
        );
        for arguments in [vec![], vec!["../source".into()]] {
            let failure = prepare_add(&app, &arguments).unwrap_err();
            assert!(failure.errors.iter().all(|failure| matches!(
                &failure.error, DependencyError::LayerManifest(error)
                    if matches!(error.as_ref(), LayerManifestError::Compatibility { .. })
            )));
            if unsupported_current {
                assert_eq!(failure.errors.len(), 1);
                assert_eq!(failure.errors[0].origin, SourceOrigin::Current);
                assert_eq!(failure.discoveries.len(), 1);
            } else {
                assert!(matches!(
                    failure.errors[0].origin,
                    SourceOrigin::Existing { .. }
                ));
            }
        }
        assert_eq!(fs::read_to_string(current_path).unwrap(), current_bytes);
        assert_eq!(fs::read_to_string(source_path).unwrap(), source_bytes);
        assert_eq!(fs::read_dir(app).unwrap().count(), 1);
    }
}

#[test]
fn new_edges_check_transitive_compatibility_but_existing_edges_keep_direct_scope() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("app");
    write(
        &app,
        &json!({"name":"app","hydragen":CURRENT_SUPPORT}),
        F::Json,
    );
    write(
        &root.path().join("direct"),
        &json!({
            "name":"direct","hydragen":CURRENT_SUPPORT,
            "dependencies":["../transitive","unfetched@1.2.3"]
        }),
        F::Json,
    );
    let (transitive_path, transitive_bytes) = write(
        &root.path().join("transitive"),
        &json!({
            "name":"transitive","hydragen":"=9.0.0","questions":{"q":{"type":"future"}}
        }),
        F::Yaml,
    );
    let failure = prepare_add(&app, &["../direct".into()]).unwrap_err();
    let DependencyError::LocalCheckIncomplete { cause, .. } = &failure.errors[0].error else {
        panic!("new relationship requires a completed local check");
    };
    assert!(
        matches!(cause.as_ref(), DependencyError::LayerManifest(error)
        if matches!(error.as_ref(), LayerManifestError::Compatibility { .. }))
    );
    write(
        &app,
        &json!({"name":"app","hydragen":CURRENT_SUPPORT,"dependencies":["../direct"]}),
        F::Json,
    );
    let plan = prepare_add(&app, &["../direct".into()]).unwrap();
    assert_eq!(plan.discoveries().len(), 2);
    assert_eq!(plan.already_present()[0].name, "direct");
    assert!(prepare_questions(&plan).unwrap().missing().is_empty());
    let failure = prepare_add(&app, &["../transitive".into()]).unwrap_err();
    let DependencyError::LayerManifest(error) = &failure.errors[0].error else {
        panic!()
    };
    unsupported(
        error,
        &fs::canonicalize(&transitive_path).unwrap(),
        Some("transitive"),
        "=9.0.0",
    );
    assert_eq!(
        fs::read_to_string(transitive_path).unwrap(),
        transitive_bytes
    );
    assert_eq!(fs::read_dir(app).unwrap().count(), 1);
}

#[test]
fn direct_edit_rechecks_publicly_mutated_loaded_documents_even_for_formatting_only() {
    for format in F::ALL {
        let path = Path::new("/diagnostic-only").join(format.filename());
        let mut loaded = parse_source(
            &path,
            format,
            source(&json!({"name":"app","hydragen":CURRENT_SUPPORT}), format),
        )
        .unwrap();
        loaded.document["hydragen"] = json!("=9.0.0");
        loaded.document["questions"] = json!({"q":{"type":"future"}});
        for references in [vec![], vec!["../new"]] {
            let EditError::InvalidCandidate { source: error, .. } =
                append_dependencies(&loaded, &references).unwrap_err()
            else {
                panic!("an edited public document cannot bypass eligibility");
            };
            unsupported(&error, &path, Some("app"), "=9.0.0");
        }
    }
}
