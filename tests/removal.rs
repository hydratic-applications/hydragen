use std::fs;
use std::path::Path;

use hydragen::dependencies::SourceOrigin;
use hydragen::layer_manifest::{
    self, LayerManifestFormat as Format, edit, encode_document, parse_source,
};
use hydragen::removal::{RemovalError, RemoveApplicationError, apply_remove, prepare_remove};
use serde_json::{Value, json};

fn requests(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).into()).collect()
}

fn write_json(directory: &Path, document: Value) {
    fs::create_dir_all(directory).unwrap();
    fs::write(directory.join("layer.json"), document.to_string()).unwrap();
}

#[test]
fn all_formats_preserve_independently_specified_survivors_and_literal_values() {
    for format in Format::ALL {
        for author in [
            json!("  A person  "),
            json!({"name":"Team", "email":"team@example.com", "extra":[false,0]}),
        ] {
            let root = tempfile::tempdir().unwrap();
            let original = json!({
                "$schema":"https://example.com/layer.json",
                "hydragen":"=0.1.0",
                "name":"app", "author":author, "description":"  unchanged\ntext  ",
                "dependencies":["../gone", "@team/stay@1.0.0", "./empty", "./keep"],
                "questions":{"own":{"type":"object","default":{"prompt":"literal","choices":[false,0]}}},
                "answers":{
                    "../gone":{"old_id":{"nested":["",false,0]},"optional":false},
                    "./empty":{},
                    "@team/stay":{"keep":{"../gone":[true,0,""]}},
                    "./keep":{"literal":{"answers":{"../gone":"not association"}}}
                },
                "extra":{"dependencies":["../gone"],"answers":{"./empty":{}}}
            });
            let path = root.path().join(format.filename());
            fs::write(&path, encode_document(&original, format).unwrap()).unwrap();
            let plan = prepare_remove(root.path(), &requests(&["./empty", "../gone"])).unwrap();
            assert_eq!(
                plan.selected()
                    .iter()
                    .map(|entry| entry.index)
                    .collect::<Vec<_>>(),
                [2, 0]
            );
            let candidate = edit::remove_dependencies(&plan).unwrap();
            assert!(candidate.ends_with('\n'));
            assert!(!candidate.contains('\r'));
            let decoded = parse_source(&path, format, candidate).unwrap().document;
            let expected = json!({
                "$schema":"https://example.com/layer.json",
                "hydragen":"=0.1.0",
                "name":"app", "author":author, "description":"  unchanged\ntext  ",
                "dependencies":["@team/stay@1.0.0", "./keep"],
                "questions":{"own":{"type":"object","default":{"prompt":"literal","choices":[false,0]}}},
                "answers":{
                    "@team/stay":{"keep":{"../gone":[true,0,""]}},
                    "./keep":{"literal":{"answers":{"../gone":"not association"}}}
                },
                "extra":{"dependencies":["../gone"],"answers":{"./empty":{}}}
            });
            assert_eq!(decoded, expected, "{format}");
            apply_remove(&plan).unwrap();
            assert_eq!(
                layer_manifest::discover(root.path())
                    .unwrap()
                    .load()
                    .unwrap()
                    .document,
                expected
            );
            assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
        }
    }
}

#[test]
fn final_dependency_omission_and_answer_empty_rules_in_every_format() {
    for format in Format::ALL {
        for answers in [
            None,
            Some(json!({})),
            Some(json!({"./gone":{}})),
            Some(json!({"./gone":{"old":false}})),
        ] {
            let root = tempfile::tempdir().unwrap();
            let mut original = json!({"hydragen":"=0.1.0", "name":"app","dependencies":["./gone"]});
            if let Some(value) = &answers {
                original["answers"] = value.clone();
            }
            let path = root.path().join(format.filename());
            fs::write(&path, encode_document(&original, format).unwrap()).unwrap();
            let plan = prepare_remove(root.path(), &requests(&["./gone"])).unwrap();
            let candidate = edit::remove_dependencies(&plan).unwrap();
            let actual = parse_source(&path, format, candidate).unwrap().document;
            let expected = if answers == Some(json!({})) {
                json!({"hydragen":"=0.1.0", "name":"app","answers":{}})
            } else {
                json!({"hydragen":"=0.1.0", "name":"app"})
            };
            assert_eq!(actual, expected, "{format}: {answers:?}");
        }
    }
}

#[test]
fn name_and_reference_repeats_freeze_first_request_and_all_established_names() {
    let root = tempfile::tempdir().unwrap();
    write_json(
        root.path(),
        json!({"hydragen":"=0.1.0", "name":"app","dependencies":["./source","@team/pub@1.2.3"]}),
    );
    write_json(
        &root.path().join("source"),
        json!({"hydragen":"=0.1.0", "name":"@team/rules"}),
    );
    let plan = prepare_remove(
        root.path(),
        &requests(&["./source", "@team/pub", "@team/rules", "./source"]),
    )
    .unwrap();
    assert_eq!(plan.selected().len(), 2);
    assert_eq!(plan.selected()[0].name.as_deref(), Some("@team/rules"));
    assert_eq!(
        plan.selected()[0].answer_key.as_ref().unwrap().as_str(),
        "./source"
    );
    assert_eq!(
        plan.selected()[0].request,
        SourceOrigin::Argument {
            index: 0,
            reference: "./source".into()
        }
    );
    assert_eq!(
        plan.selected()[1].request,
        SourceOrigin::Argument {
            index: 1,
            reference: "@team/pub".into()
        }
    );
    assert_eq!(plan.discoveries().len(), 2);
}

#[test]
fn unknown_requests_are_unmodified_ordered_atomic_and_not_filesystem_aliases() {
    let root = tempfile::tempdir().unwrap();
    write_json(
        root.path(),
        json!({"hydragen":"=0.1.0", "name":"app","dependencies":["./source","rules@1.2.0"]}),
    );
    write_json(
        &root.path().join("source"),
        json!({"hydragen":"=0.1.0", "name":"declared"}),
    );
    let path = root.path().join("layer.json");
    let original = fs::read(&path).unwrap();
    let failure = prepare_remove(
        root.path(),
        &requests(&["./source", "././source", " rules", "rules@2.0.0", "Source"]),
    )
    .unwrap_err();
    assert_eq!(failure.errors.len(), 4);
    for (offset, entry) in failure.errors.iter().enumerate() {
        assert!(matches!(entry.error, RemovalError::Unknown));
        assert!(
            matches!(entry.origin, SourceOrigin::Argument { index, .. } if index == offset + 1)
        );
    }
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 2);
}

#[test]
fn unavailable_local_blocks_published_name_but_not_exact_references() {
    let root = tempfile::tempdir().unwrap();
    write_json(
        root.path(),
        json!({"hydragen":"=0.1.0", "name":"app","dependencies":["./missing","@team/pub@1.0.0"]}),
    );
    let failure = prepare_remove(root.path(), &requests(&["@team/pub"])).unwrap_err();
    assert!(matches!(
        failure.errors[0].error,
        RemovalError::UnavailableIdentity { .. }
    ));
    prepare_remove(root.path(), &requests(&["@team/pub@1.0.0"])).unwrap();
    prepare_remove(root.path(), &requests(&["./missing", "@team/pub@1.0.0"])).unwrap();
}

#[test]
fn duplicate_names_are_ambiguous_by_declaration_even_same_directory_aliases() {
    let root = tempfile::tempdir().unwrap();
    write_json(
        root.path(),
        json!({"hydragen":"=0.1.0", "name":"same","dependencies":["./source","././source","same@1.0.0"]}),
    );
    write_json(
        &root.path().join("source"),
        json!({"hydragen":"=0.1.0", "name":"same"}),
    );
    let failure = prepare_remove(root.path(), &requests(&["./source", "same"])).unwrap_err();
    let RemovalError::Ambiguous { matches } = &failure.errors[0].error else {
        panic!("{failure:?}")
    };
    assert_eq!(
        matches.iter().map(|entry| entry.index).collect::<Vec<_>>(),
        [0, 1, 2]
    );
    assert_eq!(failure.discoveries.len(), 2);
    prepare_remove(
        root.path(),
        &requests(&["./source", "././source", "same@1.0.0"]),
    )
    .unwrap();
}

#[test]
fn current_name_is_not_reserved_and_source_questions_are_not_compiled_or_traversed() {
    let root = tempfile::tempdir().unwrap();
    write_json(
        root.path(),
        json!({"hydragen":"=0.1.0", "name":"same","dependencies":["./source"]}),
    );
    let source = json!({
        "hydragen":"=0.1.0", "name":"same", "dependencies":["../unavailable"],
        "questions":{"bad":{"type":"not-a-json-schema-type"}}
    });
    // Public validation/full loading must continue to compile source questions.
    assert!(layer_manifest::schema::validate(&source).is_err());
    assert!(layer_manifest::validate_document(&source).is_err());
    write_json(&root.path().join("source"), source);
    assert!(
        layer_manifest::discover(&root.path().join("source"))
            .unwrap()
            .load()
            .is_err()
    );
    let plan = prepare_remove(root.path(), &requests(&["same"])).unwrap();
    assert_eq!(plan.selected()[0].name.as_deref(), Some("same"));
}

#[test]
fn strict_identity_loader_stays_strict_but_removal_requires_only_safe_name_projection() {
    let root = tempfile::tempdir().unwrap();
    write_json(
        root.path(),
        json!({"hydragen":"=0.1.0", "name":"app","dependencies":["./source"]}),
    );
    let source = root.path().join("source");
    fs::create_dir(&source).unwrap();
    for text in [
        r#"{"hydragen":"=0.1.0","name":"valid","answers":{"./orphan":{}}}"#,
        r#"{"hydragen":"=0.1.0","name":"valid","dependencies":["pub@1.0.0","pub@2.0.0"]}"#,
        r#"{"hydragen":"=0.1.0","name":"valid","questions":{"bad":{"optional":"true"}}}"#,
        r#"{"name":"valid","name":"valid"}"#,
        r#"{"hydragen":"=0.1.0","name":"INVALID"}"#,
    ] {
        fs::write(source.join("layer.json"), text).unwrap();
        assert!(
            layer_manifest::load_identity(&layer_manifest::discover(&source).unwrap()).is_err()
        );
        match prepare_remove(root.path(), &requests(&["valid"])) {
            Ok(plan) => {
                assert!(!text.contains(r#""name":"INVALID""#));
                assert!(!text.contains(r#""name":"valid","name""#));
                assert_eq!(plan.discoveries().len(), 2);
            }
            Err(failure) => {
                assert!(
                    text.contains(r#""name":"INVALID""#)
                        || text.contains(r#""name":"valid","name""#)
                );
                assert!(matches!(
                    failure.errors[0].error,
                    RemovalError::UnavailableIdentity { .. }
                ));
                assert_eq!(failure.discoveries.len(), 2);
            }
        }
        prepare_remove(root.path(), &requests(&["./source"])).unwrap();
    }
}

#[test]
fn nested_invocation_crosses_git_and_resolves_source_from_destination() {
    let root = tempfile::tempdir().unwrap();
    write_json(
        root.path(),
        json!({"hydragen":"=0.1.0", "name":"app","dependencies":["./source"]}),
    );
    write_json(
        &root.path().join("source"),
        json!({"hydragen":"=0.1.0", "name":"rules"}),
    );
    let nested = root.path().join("nested/deeper");
    fs::create_dir_all(nested.join(".git")).unwrap();
    let plan = prepare_remove(&nested, &requests(&["rules"])).unwrap();
    assert_eq!(plan.directory(), fs::canonicalize(root.path()).unwrap());
    assert_eq!(plan.selected()[0].reference, "./source");
}

#[test]
fn priority_no_fallback_and_observations_survive_failure() {
    let root = tempfile::tempdir().unwrap();
    write_json(
        root.path(),
        json!({"hydragen":"=0.1.0", "name":"parent","dependencies":["./source"]}),
    );
    let nested = root.path().join("nested");
    write_json(
        &nested,
        json!({"hydragen":"=0.1.0", "name":"child","dependencies":["./source"]}),
    );
    fs::write(
        nested.join("layer.yaml"),
        "name: INVALID\nhydragen: =0.1.0\n",
    )
    .unwrap();
    let failure = prepare_remove(&nested, &requests(&["./source"])).unwrap_err();
    assert_eq!(failure.discoveries.len(), 1);
    assert!(failure.discoveries[0].has_duplicates());
    assert_eq!(
        failure.discoveries[0].selected().unwrap().format,
        Format::Yaml
    );
    fs::remove_file(nested.join("layer.yaml")).unwrap();
    fs::create_dir(nested.join("layer.yaml")).unwrap();
    assert!(prepare_remove(&nested, &requests(&["./source"])).is_err());
}

#[cfg(unix)]
#[test]
fn source_symlink_is_readable_but_current_symlink_refused_and_permissions_preserved() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let root = tempfile::tempdir().unwrap();
    write_json(
        root.path(),
        json!({"hydragen":"=0.1.0", "name":"app","dependencies":["./source"]}),
    );
    let source = root.path().join("source");
    fs::create_dir(&source).unwrap();
    let target = root.path().join("identity.json");
    fs::write(&target, r#"{"hydragen":"=0.1.0","name":"rules"}"#).unwrap();
    symlink(&target, source.join("layer.json")).unwrap();
    let plan = prepare_remove(root.path(), &requests(&["rules"])).unwrap();
    let path = root.path().join("layer.json");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
    apply_remove(&plan).unwrap();
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o640
    );
    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        r#"{"hydragen":"=0.1.0","name":"rules"}"#
    );
    assert!(
        fs::symlink_metadata(source.join("layer.json"))
            .unwrap()
            .file_type()
            .is_symlink()
    );
    fs::remove_file(&path).unwrap();
    symlink(&target, &path).unwrap();
    let failure = prepare_remove(root.path(), &requests(&["rules"])).unwrap_err();
    assert!(matches!(
        failure.errors[0].error,
        RemovalError::Prerequisite(hydragen::dependencies::DependencyError::CurrentSymlink { .. })
    ));
}

#[test]
fn replacement_failure_keeps_plan_observations_and_reports_pre_update_state() {
    let root = tempfile::tempdir().unwrap();
    write_json(
        root.path(),
        json!({"hydragen":"=0.1.0", "name":"app","dependencies":["./missing"]}),
    );
    let plan = prepare_remove(root.path(), &requests(&["./missing"])).unwrap();
    let path = root.path().join("layer.json");
    fs::remove_file(&path).unwrap();
    let error = apply_remove(&plan).unwrap_err();
    let RemoveApplicationError::Replacement(error) = error else {
        panic!("{error:?}")
    };
    assert_eq!(
        error.operation(),
        hydragen::replacement::ReplaceLayerManifestOperation::InspectTarget
    );
    assert!(error.staging_path().is_none());
    assert_eq!(plan.discoveries().len(), 1);
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
}

#[test]
fn unrelated_orphan_answers_are_preserved_and_repeated_removal_is_unknown() {
    let root = tempfile::tempdir().unwrap();
    write_json(
        root.path(),
        json!({"hydragen":"=0.1.0", "name":"app","dependencies":["./missing"],"answers":{"./orphan":{}}}),
    );
    let plan = prepare_remove(root.path(), &requests(&["./missing"])).unwrap();
    assert_eq!(plan.retentions().len(), 1);
    apply_remove(&plan).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(root.path().join("layer.json")).unwrap())
            .unwrap(),
        json!({"hydragen":"=0.1.0", "name":"app","answers":{"./orphan":{}}})
    );
    write_json(
        root.path(),
        json!({"hydragen":"=0.1.0", "name":"app","dependencies":["pub@1.0.0"],"answers":{"pub":{"old":false}}}),
    );
    let plan = prepare_remove(root.path(), &requests(&["pub"])).unwrap();
    apply_remove(&plan).unwrap();
    let original = fs::read(root.path().join("layer.json")).unwrap();
    let failure = prepare_remove(root.path(), &requests(&["pub"])).unwrap_err();
    assert!(matches!(failure.errors[0].error, RemovalError::Unknown));
    assert_eq!(fs::read(root.path().join("layer.json")).unwrap(), original);
}

#[test]
fn canonical_removal_has_independent_native_output_expectations() {
    for (format, source, expected) in [
        (
            Format::Yaml,
            "# discarded\nhydragen: =0.1.0\ncustom: {keep: true}\ndependencies: ['./gone', '../stay']\nname: app",
            "name: app\nhydragen: =0.1.0\ndependencies:\n  - ../stay\ncustom:\n  keep: true\n",
        ),
        (
            Format::Yml,
            "{custom: {keep: true}, name: app, hydragen: '=0.1.0', dependencies: ['./gone', '../stay']} # discarded",
            "name: app\nhydragen: =0.1.0\ndependencies:\n  - ../stay\ncustom:\n  keep: true\n",
        ),
        (
            Format::Json,
            r#"{"custom":{"keep":true},"dependencies":["./gone","../stay"],"name":"app","hydragen":"=0.1.0"}"#,
            "{\n  \"name\": \"app\",\n  \"hydragen\": \"=0.1.0\",\n  \"dependencies\": [\n    \"../stay\"\n  ],\n  \"custom\": {\n    \"keep\": true\n  }\n}\n",
        ),
        (
            Format::Jsonc,
            "{\"custom\":{\"keep\":true},\"dependencies\":[\"./gone\", \"../stay\" /* discarded */],\"name\":\"app\",\"hydragen\":\"=0.1.0\",}",
            "{\n  \"name\": \"app\",\n  \"hydragen\": \"=0.1.0\",\n  \"dependencies\": [\n    \"../stay\"\n  ],\n  \"custom\": {\n    \"keep\": true\n  }\n}\n",
        ),
        (
            Format::Toml,
            "custom.keep=true\ndependencies=['./gone', '../stay'] # discarded\nname='app'\nhydragen='=0.1.0'",
            "name = \"app\"\nhydragen = \"=0.1.0\"\ndependencies = [\"../stay\"]\n\n[custom]\nkeep = true\n",
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join(format.filename()), source).unwrap();
        let plan = prepare_remove(root.path(), &requests(&["./gone"])).unwrap();
        assert_eq!(
            edit::remove_dependencies(&plan).unwrap(),
            expected,
            "{format}"
        );
    }
}

#[test]
fn own_invalid_question_definitions_are_preserved_without_advisory_audits() {
    let root = tempfile::tempdir().unwrap();
    write_json(
        root.path(),
        json!({
            "hydragen":"=0.1.0", "name":"app","dependencies":["./missing"],
            "questions":{"invalid":{"type":"not-a-type"}}
        }),
    );
    let plan = prepare_remove(root.path(), &requests(&["./missing"])).unwrap();
    assert!(plan.cleanup_limitations().is_empty());
    apply_remove(&plan).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(root.path().join("layer.json")).unwrap())
            .unwrap(),
        json!({"hydragen":"=0.1.0", "name":"app","questions":{"invalid":{"type":"not-a-type"}}})
    );
}

#[test]
fn selected_cleanup_limitations_and_invalid_survivors_roundtrip_in_every_format() {
    for (format, text) in [
        (
            Format::Yaml,
            "hydragen: '=0.1.0'\ndependencies: ['./gone', 'bad']\nanswers: {'./gone': false, legacy: 7}\nquestions: {invalid: {type: not-a-type}}\n",
        ),
        (
            Format::Yml,
            "hydragen: '=0.1.0'\ndependencies: ['./gone', 'bad']\nanswers: {'./gone': false, legacy: 7}\nquestions: {invalid: {type: not-a-type}}\n",
        ),
        (
            Format::Toml,
            "hydragen='=0.1.0'\ndependencies=['./gone','bad']\nanswers={'./gone'=false,legacy=7}\nquestions.invalid.type='not-a-type'\n",
        ),
        (
            Format::Json,
            r#"{"hydragen":"=0.1.0","dependencies":["./gone","bad"],"answers":{"./gone":false,"legacy":7},"questions":{"invalid":{"type":"not-a-type"}}}"#,
        ),
        (
            Format::Jsonc,
            r#"{"hydragen":"=0.1.0","dependencies":["./gone","bad"],"answers":{"./gone":false,"legacy":7},"questions":{"invalid":{"type":"not-a-type"}},/* discard */}"#,
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(format.filename());
        fs::write(&path, text).unwrap();
        let plan = prepare_remove(root.path(), &requests(&["./gone"])).unwrap();
        assert_eq!(plan.cleanup_limitations().len(), 1);
        let fact = &plan.cleanup_limitations()[0];
        assert_eq!(fact.key.as_str(), "./gone");
        assert_eq!(fact.selected_owner_indices, [0]);
        assert_eq!(fact.unknown_survivor_indices, [1]);
        assert!(plan.answer_deletions().is_empty());
        let outcome = apply_remove(&plan).unwrap();
        assert_eq!(
            outcome.plan().cleanup_limitations(),
            plan.cleanup_limitations()
        );
        // Decode the written native output independently, without imposing the
        // strict full-document validity gate on deliberately retained defects.
        let text = fs::read_to_string(&path).unwrap();
        let actual: Value = match format {
            Format::Yaml | Format::Yml => serde_saphyr::from_str(&text).unwrap(),
            Format::Toml => {
                serde_json::to_value(toml::from_str::<toml::Table>(&text).unwrap()).unwrap()
            }
            // Canonical JSONC output is the pretty JSON subset.
            Format::Json | Format::Jsonc => serde_json::from_str(&text).unwrap(),
        };
        assert_eq!(
            actual,
            json!({
                "hydragen":"=0.1.0",
                "dependencies":["bad"], "answers":{"./gone":false,"legacy":7},
                "questions":{"invalid":{"type":"not-a-type"}}
            }),
            "{format}"
        );
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }
}
