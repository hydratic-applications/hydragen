//! Removal unit tests, kept outside the production source coverage inventory.

use super::*;
use serde_json::{Value, json};

const CURRENT_SUPPORT: &str = concat!("=", env!("CARGO_PKG_VERSION"));

fn requests(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).into()).collect()
}

#[test]
fn current_compatibility_blocks_before_dependency_interpretation_or_source_access() {
    for declaration in [None, Some(json!("=99.0.0")), Some(json!(false))] {
        let root = tempfile::tempdir().unwrap();
        let mut document = json!({
            "name":"app", "dependencies":false,
            "questions":{"future":{"type":42}}
        });
        if let Some(declaration) = declaration {
            document["hydragen"] = declaration;
        }
        write(root.path(), document.clone());
        let failure = prepare_with(root.path(), &requests(&["./source"]), |_, _, _, _| {
            panic!("compatibility must precede source lookup")
        })
        .unwrap_err();
        assert!(matches!(&failure.errors[0].error,
            RemovalError::Prerequisite(DependencyError::LayerManifest(error))
                if matches!(error.as_ref(), LayerManifestError::Compatibility { .. })));
        assert_eq!(
            fs::read_to_string(root.path().join("layer.json")).unwrap(),
            document.to_string()
        );
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }
    let root = tempfile::tempdir().unwrap();
    write(root.path(), json!([]));
    assert!(
        matches!(&prepare_remove(root.path(), &requests(&["./source"])).unwrap_err().errors[0].error,
        RemovalError::Prerequisite(DependencyError::LayerManifest(error))
            if matches!(error.as_ref(), LayerManifestError::Compatibility { .. }))
    );
}

#[test]
fn incompatible_source_blocks_required_name_but_exact_selection_silently_omits_display_name() {
    let root = tempfile::tempdir().unwrap();
    write(
        root.path(),
        json!({
            "name":"app","hydragen":CURRENT_SUPPORT,"dependencies":["./source"]
        }),
    );
    write(
        &root.path().join("source"),
        json!({
            "name":"source","hydragen":"=99.0.0","author":false,
            "questions":{"future":{"type":42}}
        }),
    );
    let failure = prepare_remove(root.path(), &requests(&["source"])).unwrap_err();
    assert!(matches!(&failure.errors[0].error,
    RemovalError::UnavailableIdentity { cause: DependencyError::LayerManifest(error) }
        if matches!(error.as_ref(), LayerManifestError::Compatibility {
            source: crate::compatibility::Error::Unsupported { .. }, ..
        })));
    let plan = prepare_remove(root.path(), &requests(&["./source"])).unwrap();
    assert!(plan.selected()[0].display_name.is_none());
    assert_eq!(plan.discoveries().len(), 1);
    assert!(plan.cleanup_limitations().is_empty());
    assert_eq!(
        decoded(&plan),
        json!({"name":"app","hydragen":CURRENT_SUPPORT})
    );
}

#[test]
fn removal_preserves_declaration_text_and_rechecks_original_eligibility_before_replacement() {
    let original = json!({
        "name":false, "hydragen":">=0.0.1   <1.0.0",
        "author":false, "dependencies":["./gone"], "questions":[false],
        "extra":{"hydragen":"literal"}
    });
    let (root, mut plan) = prepare(original.clone(), &["./gone"]);
    let mut expected = original.clone();
    expected.as_object_mut().unwrap().remove("dependencies");
    assert_eq!(decoded(&plan), expected);
    assert_eq!(decoded(&plan)["hydragen"], original["hydragen"]);
    plan.current.document["hydragen"] = json!("=99.0.0");
    assert!(matches!(
        apply_remove(&plan),
        Err(RemoveApplicationError::Preparation(source))
            if matches!(source.as_ref(), layer_manifest::edit::EditError::InvalidCandidate {
                source: LayerManifestError::Compatibility { .. },
                ..
            })
    ));
    assert_eq!(
        fs::read_to_string(root.path().join("layer.json")).unwrap(),
        original.to_string()
    );
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
}

fn write(directory: &Path, document: Value) {
    fs::create_dir_all(directory).unwrap();
    fs::write(directory.join("layer.json"), document.to_string()).unwrap();
}

fn prepare(document: Value, requested: &[&str]) -> (tempfile::TempDir, RemovePlan) {
    let root = tempfile::tempdir().unwrap();
    write(root.path(), document);
    let plan = prepare_remove(root.path(), &requests(requested)).unwrap();
    (root, plan)
}

fn decoded(plan: &RemovePlan) -> Value {
    layer_manifest::observe_source(
        &plan.current.path,
        plan.current.format,
        layer_manifest::edit::remove_dependencies(plan).unwrap(),
    )
    .unwrap()
    .document
}

#[test]
fn actual_legacy_shape_preserves_unmatched_data_without_guessing_and_has_completed_token() {
    let original = json!({
        "hydragen":CURRENT_SUPPORT, "name":"layer-b", "dependencies":["../layer-a"],
        "answers":{"layer-a":{"enabled":false,"nested":[0,null,"private answer"]}}
    });
    let (root, plan) = prepare(original.clone(), &["../layer-a"]);
    assert_eq!(plan.discoveries().len(), 1);
    assert!(plan.answer_deletions().is_empty());
    assert_eq!(
        plan.retentions(),
        [AnswerRetention {
            key: Some("layer-a".into()),
            reason: AnswerRetentionReason::Unmatched,
        }]
    );
    let mut expected = original;
    expected.as_object_mut().unwrap().remove("dependencies");
    assert_eq!(decoded(&plan), expected);
    assert!(plan.cleanup_limitations().is_empty());
    assert_eq!(plan.state(), RemovalState::Prepared);
    let outcome = apply_remove(&plan).unwrap();
    assert_eq!(outcome.state(), RemovalState::Replaced);
    assert_eq!(outcome.plan().retentions(), plan.retentions());
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(root.path().join("layer.json")).unwrap())
            .unwrap(),
        expected
    );
    assert!(!format!("{:?}", plan.cleanup_limitations()).contains("private answer"));
}

#[test]
fn legacy_name_selection_accepts_only_source_root_and_valid_name() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("layer-b");
    let source = root.path().join("layer-a");
    let source_doc = json!({
        "hydragen":CURRENT_SUPPORT, "name":"layer-a", "author":12, "description":false,
        "dependencies":["bad"], "answers":{"orphan":false},
        "questions":{"bad":{"type":"not-a-type","$ref":"https://unavailable.invalid/schema"}}
    });
    write(&source, source_doc.clone());
    write(
        &app,
        json!({"hydragen":CURRENT_SUPPORT,"name":"layer-b","dependencies":["../layer-a"],"answers":{"layer-a":{"keep":false}}}),
    );
    let plan = prepare_remove(&app, &requests(&["layer-a"])).unwrap();
    assert_eq!(plan.selected()[0].name.as_deref(), Some("layer-a"));
    assert_eq!(
        decoded(&plan),
        json!({"hydragen":CURRENT_SUPPORT,"name":"layer-b","answers":{"layer-a":{"keep":false}}})
    );
    assert!(plan.cleanup_limitations().is_empty());
    let discovery = layer_manifest::discover(&source).unwrap();
    assert!(layer_manifest::load_identity(&discovery).is_err());
    assert!(discovery.load().is_err());
    assert!(schema::validate(&source_doc).is_err());
    assert_eq!(
        fs::read_to_string(source.join("layer.json")).unwrap(),
        source_doc.to_string()
    );
}

#[test]
fn nonobject_and_missing_name_sources_block_name_lookup_but_exact_removal_leaves_sources_unchanged()
{
    for source_document in [
        json!([]),
        json!({"hydragen":CURRENT_SUPPORT,"description":"no declared name"}),
    ] {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        write(
            root.path(),
            json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["./source"]}),
        );
        write(&source, source_document.clone());
        let destination = root.path().join("layer.json");
        let source_path = source.join("layer.json");
        let original_destination = fs::read(&destination).unwrap();
        let original_source = fs::read(&source_path).unwrap();
        let failure = prepare_remove(root.path(), &requests(&["source"])).unwrap_err();
        let RemovalError::UnavailableIdentity {
            cause: DependencyError::LayerManifest(error),
        } = &failure.errors[0].error
        else {
            panic!("source projection must fail with its actual metadata prerequisite");
        };
        if source_document.is_object() {
            assert!(matches!(error.as_ref(), LayerManifestError::Metadata {
                path,
                source: MetadataError::MissingField { field: "name" },
            } if path == &fs::canonicalize(&source_path).unwrap()));
        } else {
            assert!(matches!(error.as_ref(), LayerManifestError::Compatibility {
                path,
                source: crate::compatibility::Error::Schema(schema::Error::Content(violation)),
                ..
            } if path == &fs::canonicalize(&source_path).unwrap()
                && violation.instance_path.is_empty()
                && violation.kind == schema::ViolationKind::Type));
        }
        assert_eq!(fs::read(&destination).unwrap(), original_destination);
        assert_eq!(fs::read(&source_path).unwrap(), original_source);

        let exact = prepare_remove(root.path(), &requests(&["./source"])).unwrap();
        assert_eq!(
            exact.discoveries().len(),
            1,
            "exact removal must not inspect source directories"
        );
        assert_eq!(
            apply_remove(&exact).unwrap().state(),
            RemovalState::Replaced
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&fs::read(&destination).unwrap()).unwrap(),
            json!({"hydragen":CURRENT_SUPPORT,"name":"app"})
        );
        assert_eq!(fs::read(&source_path).unwrap(), original_source);
    }
}

#[test]
fn repeated_invalid_exact_strings_are_one_group_and_never_become_answer_keys() {
    let original = json!({
        "hydragen":CURRENT_SUPPORT, "name":false, "dependencies":["invalid", "./gone", "invalid", 7, "./keep"],
        "answers":{"invalid":{"secret":"unchanged"},"./gone":false}
    });
    let (_root, plan) = prepare(original.clone(), &["invalid", "invalid"]);
    assert_eq!(plan.selected().len(), 1);
    assert_eq!(plan.selected()[0].indices, [0, 2]);
    assert!(plan.selected()[0].answer_key.is_none());
    assert_eq!(plan.associations().occurrences.len(), 5);
    assert!(plan.answer_deletions().is_empty());
    assert!(
        matches!(plan.destination(), RemovalDestination::LayerManifest(path) if path == &plan.current.path)
    );
    assert!(matches!(&plan.retentions()[0].reason,
        AnswerRetentionReason::UnknownSurvivingDeclarations { indices } if indices == &[3]));
    let mut expected = original;
    expected["dependencies"] = json!(["./gone", 7, "./keep"]);
    assert_eq!(decoded(&plan), expected);
}

#[test]
fn unknown_selected_does_not_block_independently_proven_cleanup_or_invent_ownership() {
    let (_root, plan) = prepare(
        json!({
            "hydragen":CURRENT_SUPPORT, "name":"app","dependencies":["bad","./gone","bad"],
            "answers":{"bad":{"payload":[false,0,null]},"./gone":7}
        }),
        &["bad", "./gone"],
    );
    assert_eq!(plan.selected()[0].indices, [0, 2]);
    assert!(plan.selected()[0].answer_key.is_none());
    assert!(plan.cleanup_limitations().is_empty());
    assert_eq!(
        plan.answer_deletions()
            .iter()
            .map(AnswerKey::as_str)
            .collect::<Vec<_>>(),
        ["./gone"]
    );
    assert_eq!(
        decoded(&plan),
        json!({"hydragen":CURRENT_SUPPORT,"name":"app","answers":{"bad":{"payload":[false,0,null]}}})
    );
}

#[test]
fn repeated_valid_references_remove_all_occurrences_and_canonical_malformed_member() {
    let (_root, plan) = prepare(
        json!({
            "hydragen":CURRENT_SUPPORT, "name":"app","dependencies":["./gone","pub@1.0.0","./gone"],
            "answers":{"./gone":false,"pub":{"keep":[0,false]}}
        }),
        &["./gone"],
    );
    assert_eq!(plan.selected()[0].indices, [0, 2]);
    assert_eq!(
        decoded(&plan),
        json!({
            "hydragen":CURRENT_SUPPORT, "name":"app","dependencies":["pub@1.0.0"],"answers":{"pub":{"keep":[0,false]}}
        })
    );
}

#[test]
fn shared_key_partial_retention_survives_resolved_collision_and_all_owner_cleanup_works() {
    let original = json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["pub@1.0.0","pub@2.0.0"],
        "answers":{"pub":["malformed",false]}});
    let (_root, partial) = prepare(original.clone(), &["pub@1.0.0"]);
    assert!(partial.answer_deletions().is_empty());
    assert_eq!(
        partial.retentions(),
        [AnswerRetention {
            key: Some("pub".into()),
            reason: AnswerRetentionReason::SharedWithSurvivors { indices: vec![1] }
        }]
    );
    assert_eq!(
        decoded(&partial),
        json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["pub@2.0.0"],
        "answers":{"pub":["malformed",false]}})
    );
    assert!(partial.cleanup_limitations().is_empty());
    let (_root, all) = prepare(original, &["pub@2.0.0", "pub@1.0.0"]);
    assert_eq!(all.selected()[0].index, 1);
    assert!(all.retentions().is_empty());
    assert_eq!(
        decoded(&all),
        json!({"hydragen":CURRENT_SUPPORT,"name":"app"})
    );
}

#[test]
fn unknown_survivor_preserves_every_answer_even_selected_canonical_members() {
    for unknown in [
        json!(null),
        json!({"reference":"./unknown"}),
        json!("invalid"),
    ] {
        let original = json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["./gone",unknown],
            "answers":{"./gone":{"keep":"secret"},"legacy":false}});
        let (_root, plan) = prepare(original.clone(), &["./gone"]);
        assert!(plan.answer_deletions().is_empty());
        assert!(plan.retentions().iter().any(|retention|
            matches!(&retention.reason, AnswerRetentionReason::UnknownSurvivingDeclarations { indices } if indices == &[1])));
        assert_eq!(decoded(&plan)["answers"], original["answers"]);
        let limitation = &plan.cleanup_limitations()[0];
        assert_eq!(plan.cleanup_limitations().len(), 1);
        assert_eq!(limitation.key.as_str(), "./gone");
        assert_eq!(limitation.location(), "/answers/.~1gone");
        assert_eq!(limitation.selected_owner_indices, [0]);
        assert_eq!(limitation.unknown_survivor_indices, [1]);
        assert!(!format!("{limitation:?}").contains("secret"));
        let failure =
            prepare_remove(plan.directory(), &requests(&["./gone", "anything"])).unwrap_err();
        assert!(failure.errors.iter().any(|failure| matches!(
            failure.error,
            RemovalError::UnclassifiedDeclaration { index: 1 }
        )));
    }
}

#[test]
fn selected_cleanup_facts_require_existing_member_and_no_known_surviving_owner() {
    for document in [
        json!({"hydragen":CURRENT_SUPPORT,"dependencies":["./gone","bad"]}),
        json!({"hydragen":CURRENT_SUPPORT,"dependencies":["./gone","bad"],"answers":{}}),
        json!({"hydragen":CURRENT_SUPPORT,"dependencies":["./gone","bad"],"answers":{"legacy":{"./gone":false}}}),
        json!({"hydragen":CURRENT_SUPPORT,"dependencies":["./gone","bad"],"answers":[{"./gone":false}]}),
        json!({"hydragen":CURRENT_SUPPORT,"dependencies":["pub@1.0.0","pub@2.0.0","bad"],"answers":{"pub":false}}),
        json!({"hydragen":CURRENT_SUPPORT,"dependencies":["bad",false],"answers":{"bad":false}}),
    ] {
        let reference = document["dependencies"][0].as_str().unwrap();
        let (_root, plan) = prepare(document.clone(), &[reference]);
        assert!(plan.cleanup_limitations().is_empty(), "{document}");
        assert!(plan.answer_deletions().is_empty());
        assert_eq!(decoded(&plan).get("answers"), document.get("answers"));
    }
}

#[test]
fn selected_cleanup_facts_keep_complete_original_multiplicity_and_escape_only_locations() {
    let (_root, plan) = prepare(
        json!({
            "hydragen":CURRENT_SUPPORT, "dependencies":["pub@1.0.0","bad","pub@2.0.0",false,"pub@1.0.0","./a~b"],
            "answers":{"pub":null,"./a~b":{"private":"payload"},"legacy":false}
        }),
        &["./a~b", "pub@2.0.0", "pub@1.0.0"],
    );
    assert_eq!(plan.cleanup_limitations().len(), 2);
    let published = plan
        .cleanup_limitations()
        .iter()
        .find(|fact| fact.key.as_str() == "pub")
        .unwrap();
    assert_eq!(published.selected_owner_indices, [0, 2, 4]);
    assert_eq!(published.unknown_survivor_indices, [1, 3]);
    assert_eq!(published.location(), "/answers/pub");
    let local = plan
        .cleanup_limitations()
        .iter()
        .find(|fact| fact.key.as_str() == "./a~b")
        .unwrap();
    assert_eq!(local.selected_owner_indices, [5]);
    assert_eq!(local.key.as_str(), "./a~b");
    assert_eq!(local.location(), "/answers/.~1a~0b");
    assert!(!format!("{:?}", plan.cleanup_limitations()).contains("payload"));
    assert_eq!(decoded(&plan)["dependencies"], json!(["bad", false]));
}

#[test]
fn selected_cleanup_fact_collection_is_not_truncated_by_advisory_notice_budgets() {
    let dependencies: Vec<_> = (0..80).map(|index| format!("./source-{index}")).collect();
    let groups: serde_json::Map<String, Value> = dependencies
        .iter()
        .map(|reference| (reference.clone(), json!(false)))
        .collect();
    let requested: Vec<_> = dependencies.iter().map(String::as_str).collect();
    let mut original =
        json!({"hydragen":CURRENT_SUPPORT,"dependencies":dependencies.clone(),"answers":groups});
    original["dependencies"]
        .as_array_mut()
        .unwrap()
        .push(json!("bad"));
    let (_root, plan) = prepare(original.clone(), &requested);
    assert_eq!(plan.cleanup_limitations().len(), 80);
    assert!(
        plan.cleanup_limitations()
            .iter()
            .all(|fact| fact.unknown_survivor_indices == [80])
    );
    assert_eq!(decoded(&plan)["answers"], original["answers"]);
}

#[test]
fn changed_frozen_cleanup_facts_are_refused_before_staging_or_replacement() {
    for variant in 0..4 {
        let (root, mut plan) = prepare(
            json!({"hydragen":CURRENT_SUPPORT,"dependencies":["./gone","bad"],"answers":{"./gone":false}}),
            &["./gone"],
        );
        let before = fs::read(root.path().join("layer.json")).unwrap();
        match variant {
            0 => plan.cleanup_limitations.clear(),
            1 => plan.cleanup_limitations[0].selected_owner_indices = vec![1],
            2 => plan.cleanup_limitations[0].unknown_survivor_indices.clear(),
            _ => plan
                .cleanup_limitations
                .push(plan.cleanup_limitations[0].clone()),
        }
        assert!(matches!(
            apply_remove(&plan),
            Err(RemoveApplicationError::Preparation(_))
        ));
        assert_eq!(fs::read(root.path().join("layer.json")).unwrap(), before);
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }
}

#[test]
fn opaque_answers_preserved_with_container_reason_and_no_cleanup_claim() {
    for answers in [
        json!(false),
        json!([{"nested":"secret"}]),
        json!(7),
        json!(null),
        json!("opaque"),
    ] {
        let (_root, plan) = prepare(
            json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["./gone"],"answers":answers}),
            &["./gone"],
        );
        assert_eq!(
            plan.retentions(),
            [AnswerRetention {
                key: None,
                reason: AnswerRetentionReason::OpaqueContainer
            }]
        );
        assert!(plan.answer_deletions().is_empty());
        assert!(plan.cleanup_limitations().is_empty());
        assert_eq!(
            decoded(&plan),
            json!({"hydragen":CURRENT_SUPPORT,"name":"app","answers":answers})
        );
    }
}

#[test]
fn preexisting_empty_answers_retained_but_explicit_final_member_deletion_omits_container() {
    for (answers, expected) in [
        (
            json!({}),
            json!({"hydragen":CURRENT_SUPPORT,"name":"app","answers":{}}),
        ),
        (
            json!({"./gone":{}}),
            json!({"hydragen":CURRENT_SUPPORT,"name":"app"}),
        ),
        (
            json!({"./gone":["bad"]}),
            json!({"hydragen":CURRENT_SUPPORT,"name":"app"}),
        ),
    ] {
        let (_root, plan) = prepare(
            json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["./gone"],"answers":answers}),
            &["./gone"],
        );
        assert_eq!(decoded(&plan), expected);
    }
}

#[test]
fn legacy_looking_key_that_matches_published_survivor_keeps_actual_association() {
    let (_root, plan) = prepare(
        json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["../layer-a","layer-a@1.0.0"],
        "answers":{"layer-a":{"keep":false},"../layer-a":{"delete":true}}}),
        &["../layer-a"],
    );
    assert!(plan.retentions().is_empty());
    assert_eq!(
        decoded(&plan),
        json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["layer-a@1.0.0"],
        "answers":{"layer-a":{"keep":false}}})
    );
}

#[test]
fn source_free_exact_selection_seam_handles_invalid_and_mixed_entries() {
    let root = tempfile::tempdir().unwrap();
    write(
        root.path(),
        json!({"hydragen":CURRENT_SUPPORT,"dependencies":["bad",false,"./missing","pub@1.0.0"],"answers":false}),
    );
    let plan = prepare_with(
        root.path(),
        &requests(&["bad", "./missing"]),
        |_, _, _, _| panic!("no source reads"),
    )
    .unwrap();
    assert_eq!(plan.discoveries().len(), 1);
    assert_eq!(
        decoded(&plan),
        json!({"hydragen":CURRENT_SUPPORT,"dependencies":[false,"pub@1.0.0"],"answers":false})
    );
}

#[test]
fn duplicate_identical_name_groups_deduplicate_but_distinct_reference_names_remain_ambiguous() {
    let root = tempfile::tempdir().unwrap();
    write(
        root.path(),
        json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["./source","./source","pub@1.0.0"]}),
    );
    write(
        &root.path().join("source"),
        json!({"hydragen":CURRENT_SUPPORT,"name":"source"}),
    );
    let plan = prepare_remove(root.path(), &requests(&["pub", "source", "./source"])).unwrap();
    assert_eq!(plan.selected().len(), 2);
    assert_eq!(plan.selected()[0].reference, "pub@1.0.0");
    assert_eq!(plan.selected()[1].indices, [0, 1]);
    write(
        root.path(),
        json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["./source","././source","source@1.0.0"]}),
    );
    let failure = prepare_remove(root.path(), &requests(&["source"])).unwrap_err();
    assert!(
        matches!(&failure.errors[0].error,RemovalError::Ambiguous { matches } if matches.len()==3)
    );
}

#[test]
fn unclassified_or_unavailable_identity_blocks_published_names_even_in_mixed_batches() {
    for extra in [json!("bad"), json!(false), json!("./missing")] {
        let root = tempfile::tempdir().unwrap();
        let document =
            json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["pub@1.0.0",extra]});
        write(root.path(), document.clone());
        assert!(prepare_remove(root.path(), &requests(&["pub@1.0.0", "pub"])).is_err());
        assert_eq!(
            fs::read_to_string(root.path().join("layer.json")).unwrap(),
            document.to_string()
        );
        prepare_remove(root.path(), &requests(&["pub@1.0.0"])).unwrap();
    }
}

#[test]
fn empty_universe_unknown_and_uninterpretable_containers_are_typed_without_writes() {
    for document in [
        json!({"hydragen":CURRENT_SUPPORT}),
        json!({"hydragen":CURRENT_SUPPORT,"dependencies":[]}),
    ] {
        let root = tempfile::tempdir().unwrap();
        write(root.path(), document.clone());
        let failure = prepare_remove(root.path(), &requests(&["gone", "other"])).unwrap_err();
        assert_eq!(failure.errors.len(), 2);
        assert!(
            failure
                .errors
                .iter()
                .all(|failure| matches!(failure.error, RemovalError::Unknown))
        );
        assert_eq!(
            fs::read_to_string(root.path().join("layer.json")).unwrap(),
            document.to_string()
        );
    }
    for (document, container) in [
        (
            json!({"hydragen":CURRENT_SUPPORT,"dependencies":null}),
            RemovalContainer::Dependencies,
        ),
        (
            json!({"hydragen":CURRENT_SUPPORT,"dependencies":"./gone"}),
            RemovalContainer::Dependencies,
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        write(root.path(), document);
        let failure = prepare_remove(root.path(), &requests(&["./gone"])).unwrap_err();
        assert!(
            matches!(failure.errors[0].error,RemovalError::Uninterpretable { container:actual,.. } if actual==container)
        );
    }
}

#[test]
fn invalid_destination_fields_and_question_profile_are_preserved_without_auditing() {
    let original = json!({"hydragen":CURRENT_SUPPORT,"name":"INVALID","author":false,"description":3,
        "dependencies":["./gone"],
        "questions":{"profile":{"$ref":"https://not-fetched.invalid/schema"},"bad":{"type":"invalid"}},
        "extra":{"literal":{"answers":{"./gone":false},"choices":[false,0]}}});
    let (_root, plan) = prepare(original.clone(), &["./gone"]);
    let mut expected = original.clone();
    expected.as_object_mut().unwrap().remove("dependencies");
    assert_eq!(decoded(&plan), expected);
    assert!(matches!(
        plan.destination(),
        RemovalDestination::LayerManifest(_)
    ));
    assert!(plan.cleanup_limitations().is_empty());
    assert!(
        layer_manifest::parse_source(
            &plan.current.path,
            plan.current.format,
            original.to_string()
        )
        .is_err()
    );
    assert!(schema::validate(&original).is_err());
    assert!(layer_manifest::encode_document(&original, plan.current.format).is_err());
    assert!(crate::dependencies::prepare_add(plan.directory(), &["./gone".into()]).is_err());
}

#[test]
fn own_question_resource_refusal_is_not_compiled_for_removal() {
    let original = json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["./gone"],
        "questions":{"large":{"enum":vec![json!(false);crate::questions::schema::SCHEMA_NODES+1]}}});
    let (_root, plan) = prepare(original.clone(), &["./gone"]);
    assert!(plan.cleanup_limitations().is_empty());
    assert_eq!(decoded(&plan)["questions"], original["questions"]);
    assert!(schema::validate(&original).is_err());
}

#[test]
fn uninterpretable_own_question_container_is_preserved_without_auditing() {
    let (_root, plan) = prepare(
        json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["./gone"],"questions":[false]}),
        &["./gone"],
    );
    assert_eq!(
        decoded(&plan),
        json!({"hydragen":CURRENT_SUPPORT,"name":"app","questions":[false]})
    );
    assert!(plan.cleanup_limitations().is_empty());
}

#[test]
fn unrelated_groups_do_not_create_cleanup_limitations_and_preservation_is_complete() {
    let mut groups = serde_json::Map::new();
    for index in 0..80 {
        groups.insert(format!("orphan-{index}"), json!({"payload":"secret"}));
    }
    let original = json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["./gone",false],"answers":groups});
    let (_root, plan) = prepare(original.clone(), &["./gone"]);
    assert!(plan.cleanup_limitations().is_empty());
    assert!(plan.answer_deletions().is_empty());
    let mut expected = original;
    expected["dependencies"] = json!([false]);
    assert_eq!(decoded(&plan), expected);
    assert!(!format!("{:?}", plan.cleanup_limitations()).contains("secret"));
}

#[test]
fn many_own_questions_are_preserved_without_question_compilation() {
    let questions: serde_json::Map<String, Value> = (0..80)
        .map(|index| (format!("q{index}"), json!({"type":"string"})))
        .collect();
    let (_root, plan) = prepare(
        json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["./gone"],"questions":questions}),
        &["./gone"],
    );
    assert!(plan.cleanup_limitations().is_empty());
    assert_eq!(decoded(&plan)["questions"].as_object().unwrap().len(), 80);
    assert!(decoded(&plan).get("dependencies").is_none());
}

#[test]
fn unrelated_source_content_does_not_limit_required_identity_checks() {
    let root = tempfile::tempdir().unwrap();
    write(
        root.path(),
        json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["./first","./second","./third"]}),
    );
    let groups: serde_json::Map<String, Value> = (0..50)
        .map(|index| (format!("orphan-{index}"), json!({})))
        .collect();
    write(
        &root.path().join("first"),
        json!({"hydragen":CURRENT_SUPPORT,"name":"first","answers":groups}),
    );
    write(
        &root.path().join("second"),
        json!({"hydragen":CURRENT_SUPPORT,"name":"second","author":false}),
    );
    write(
        &root.path().join("third"),
        json!({"hydragen":CURRENT_SUPPORT,"name":"third","description":false}),
    );
    let plan = prepare_remove(root.path(), &requests(&["first", "second", "third"])).unwrap();
    assert_eq!(plan.selected().len(), 3);
    assert!(plan.cleanup_limitations().is_empty());
    assert_eq!(plan.discoveries().len(), 4);
}

#[test]
fn self_source_preserves_unrelated_data_without_stale_audit_facts() {
    let root = tempfile::tempdir().unwrap();
    write(
        root.path(),
        json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["./"],"answers":{"./":false,"legacy":false},"description":false}),
    );
    let plan = prepare_remove(root.path(), &requests(&["app"])).unwrap();
    assert_eq!(plan.discoveries().len(), 1);
    assert!(plan.cleanup_limitations().is_empty());
    assert_eq!(
        decoded(&plan),
        json!({"hydragen":CURRENT_SUPPORT,"name":"app","answers":{"legacy":false},"description":false})
    );
}

#[test]
fn invalid_retained_data_roundtrips_in_all_five_native_formats() {
    for (format, text) in [
        (
            layer_manifest::LayerManifestFormat::Yaml,
            "hydragen: '=0.0.1'\nname: INVALID\ndependencies: ['./gone', './keep']\nanswers:\n  legacy: false\nextra: {keep: [false, 0]}\n",
        ),
        (
            layer_manifest::LayerManifestFormat::Yml,
            "hydragen: '=0.0.1'\nname: INVALID\ndependencies: ['./gone', './keep']\nanswers: {legacy: false}\nextra: {keep: [false, 0]}\n",
        ),
        (
            layer_manifest::LayerManifestFormat::Toml,
            "hydragen='=0.0.1'\nname='INVALID'\ndependencies=['./gone', './keep']\nanswers.legacy=false\nextra.keep=[false,0]\n",
        ),
        (
            layer_manifest::LayerManifestFormat::Json,
            r#"{"hydragen":"=0.0.1","name":"INVALID","dependencies":["./gone","./keep"],"answers":{"legacy":false},"extra":{"keep":[false,0]}}"#,
        ),
        (
            layer_manifest::LayerManifestFormat::Jsonc,
            r#"{"hydragen":"=0.0.1","name":"INVALID","dependencies":["./gone","./keep"],"answers":{"legacy":false},/*discard*/"extra":{"keep":[false,0]},}"#,
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join(format.filename()), text).unwrap();
        let plan = prepare_remove(root.path(), &requests(&["./gone"])).unwrap();
        assert_eq!(
            decoded(&plan),
            json!({"hydragen":CURRENT_SUPPORT,"name":"INVALID","dependencies":["./keep"],
            "answers":{"legacy":false},"extra":{"keep":[false,0]}})
        );
        assert!(plan.candidate().ends_with('\n'));
        assert!(!plan.candidate().contains('\r'));
    }
}

#[test]
fn cleanup_evidence_retains_original_indices_after_survivors_shift() {
    let (_root, plan) = prepare(
        json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["./gone","bad"],
        "answers":{"./gone":false}}),
        &["./gone"],
    );
    assert_eq!(plan.cleanup_limitations()[0].selected_owner_indices, [0]);
    assert_eq!(plan.cleanup_limitations()[0].unknown_survivor_indices, [1]);
    assert_eq!(
        decoded(&plan),
        json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["bad"],"answers":{"./gone":false}})
    );
}

#[test]
fn changed_frozen_indices_ownership_or_expected_document_are_refused_before_writes() {
    for variant in 0..4 {
        let (root, mut plan) = prepare(
            json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["./gone","./stay"],
            "answers":{"./gone":false,"./stay":true}}),
            &["./gone"],
        );
        let before = fs::read(root.path().join("layer.json")).unwrap();
        match variant {
            0 => plan.selected[0].indices = vec![1],
            1 => plan.answer_deletions.clear(),
            2 => plan.expected["answers"]["./stay"] = json!("changed"),
            _ => plan.current.document["extra"] = json!("added"),
        }
        assert!(matches!(
            apply_remove(&plan),
            Err(RemoveApplicationError::Preparation(_))
        ));
        assert_eq!(fs::read(root.path().join("layer.json")).unwrap(), before);
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }
}

#[test]
fn candidate_encoding_failure_has_no_saved_payload_and_no_staging() {
    let root = tempfile::tempdir().unwrap();
    fs::write(
        root.path().join("layer.toml"),
        "name='app'\nhydragen='=0.0.1'\ndependencies=['./gone']\n",
    )
    .unwrap();
    let mut plan = prepare_remove(root.path(), &requests(&["./gone"])).unwrap();
    // Synthetic unrepresentable retained value at the private operation boundary.
    plan.current.document["extra"] = json!({"secret":"not for diagnostics","null":null});
    plan.expected = expected_document(&plan).unwrap();
    let error = apply_remove(&plan).unwrap_err();
    assert!(matches!(error, RemoveApplicationError::Preparation(_)));
    assert!(!error.to_string().contains("not for diagnostics"));
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
}

#[test]
fn generated_removal_candidate_guarded_decode_failure_propagates_before_staging() {
    let (root, plan) = prepare(
        json!({
            "hydragen":CURRENT_SUPPORT, "name":"app","dependencies":["./gone"],
            "answers":{"legacy":{"payload":"secret"}},"extra":{"keep":true}
        }),
        &["./gone"],
    );
    let path = root.path().join("layer.json");
    let original = fs::read(&path).unwrap();
    let mut generated = false;
    let failure = apply_remove_with(&plan, |plan| {
        layer_manifest::edit::remove_with_corrupted_serialization(plan, |mut source| {
            // Start with genuine native serializer output of the unchanged
            // frozen expected document, then model corrupt serialized bytes.
            assert_eq!(
                serde_json::from_str::<Value>(&source).unwrap(),
                *plan.expected_document()
            );
            generated = true;
            source.push_str("\ninvalid trailing input");
            source
        })
    })
    .unwrap_err();
    assert!(generated);
    assert!(matches!(
        failure,
        RemoveApplicationError::Preparation(ref source)
            if matches!(source.as_ref(), layer_manifest::edit::EditError::UnsupportedEdit { .. })
    ));
    assert!(!failure.to_string().contains("secret"));
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
}

#[test]
fn generated_removal_candidate_decoded_inequality_propagates_before_staging() {
    let (root, plan) = prepare(
        json!({
            "hydragen":CURRENT_SUPPORT, "name":"app","dependencies":["./gone"],
            "answers":{"legacy":{"payload":"secret"}},"extra":{"keep":true}
        }),
        &["./gone"],
    );
    let path = root.path().join("layer.json");
    let original = fs::read(&path).unwrap();
    let mut generated = false;
    let failure = apply_remove_with(&plan, |plan| {
        layer_manifest::edit::remove_with_corrupted_serialization(plan, |source| {
            assert_eq!(
                serde_json::from_str::<Value>(&source).unwrap(),
                *plan.expected_document()
            );
            let changed = source.replace("\"keep\": true", "\"keep\": false");
            assert_ne!(
                changed, source,
                "the real native output must have been altered"
            );
            // The corruption is valid JSON: decoding succeeds, so the actual
            // canonical roundtrip equality check must refuse the changed value.
            let decoded: Value = serde_json::from_str(&changed).unwrap();
            assert_eq!(decoded["extra"]["keep"], json!(false));
            assert_ne!(decoded, *plan.expected_document());
            generated = true;
            changed
        })
    })
    .unwrap_err();
    assert!(generated);
    assert!(matches!(
        failure,
        RemoveApplicationError::Preparation(ref source)
            if matches!(source.as_ref(), layer_manifest::edit::EditError::UnsupportedEdit { .. })
    ));
    assert!(!failure.to_string().contains("secret"));
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
}

#[test]
fn parse_duplicate_key_and_selected_file_errors_still_block_without_fallback() {
    for text in [
        r#"{"dependencies":["./gone"],"extra":{"a":0,"a":1}}"#,
        r#"{"dependencies":["./gone"],}"#,
    ] {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("layer.json"), text).unwrap();
        let failure = prepare_remove(root.path(), &requests(&["./gone"])).unwrap_err();
        assert!(matches!(
            failure.errors[0].error,
            RemovalError::Prerequisite(_)
        ));
        assert_eq!(
            fs::read_to_string(root.path().join("layer.json")).unwrap(),
            text
        );
    }
}

#[cfg(unix)]
#[test]
fn source_file_alias_of_destination_is_not_reported_as_a_separate_stale_source() {
    use std::os::unix::fs::symlink;
    let root = tempfile::tempdir().unwrap();
    write(
        root.path(),
        json!({"hydragen":CURRENT_SUPPORT,"name":"app","dependencies":["./alias"],"answers":{"legacy":false}}),
    );
    fs::create_dir(root.path().join("alias")).unwrap();
    symlink(
        root.path().join("layer.json"),
        root.path().join("alias/layer.json"),
    )
    .unwrap();
    let plan = prepare_remove(root.path(), &requests(&["app"])).unwrap();
    assert!(plan.cleanup_limitations().is_empty());
    assert_eq!(plan.discoveries().len(), 2);
    assert_eq!(
        decoded(&plan),
        json!({"hydragen":CURRENT_SUPPORT,"name":"app","answers":{"legacy":false}})
    );
}
