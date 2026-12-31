use std::fs;
use std::path::{Path, PathBuf};

use hydragen::dependencies::prepare_add;
use hydragen::questions::{
    AnswerLocation, QuestionError, SuppliedAnswers, decode_answer_file, decode_answer_json,
    prepare_questions,
};
use serde_json::{Value, json};

fn write(root: &Path, name: &str, document: Value) -> PathBuf {
    let path = root.join(name);
    fs::create_dir_all(&path).unwrap();
    fs::write(path.join("layer.json"), document.to_string()).unwrap();
    path
}

#[test]
fn frozen_sources_keep_request_and_lexical_question_order_and_ignore_unrequested_chains() {
    let root = tempfile::tempdir().unwrap();
    let app = write(
        root.path(),
        "app",
        json!({"hydragen":"=0.0.1", "name":"app","dependencies":["../unrequested"]}),
    );
    write(
        root.path(),
        "unrequested",
        json!({"hydragen":"=0.0.1", "name":"unrequested",
            "dependencies":["../unavailable"],"questions":{"ignored":false}}),
    );
    let b = write(
        root.path(),
        "b",
        json!({"hydragen":"=0.0.1", "name":"b","dependencies":["../transitive"],"questions":{
        "zebra":{"choices":["old"]},"alpha":true}}),
    );
    // New-edge verification loads this layer, but its required unanswered
    // question must not become part of direct-source answer collection.
    let transitive = write(
        root.path(),
        "transitive",
        json!({"hydragen":"=0.0.1", "name":"transitive",
            "questions":{"not_requested":{"type":"string"}}}),
    );
    write(
        root.path(),
        "a",
        json!({"hydragen":"=0.0.1", "name":"a","questions":{"q":true}}),
    );
    let plan = prepare_add(&app, &["../b".into(), "../a".into(), "../b/./".into()]).unwrap();
    assert!(
        plan.discoveries()
            .iter()
            .any(|discovery| discovery.directory == transitive.canonicalize().unwrap())
    );
    fs::write(
        b.join("layer.json"),
        json!({"hydragen":"=0.0.1", "name":"changed","questions":{"new":false}}).to_string(),
    )
    .unwrap();
    let questions = prepare_questions(&plan).unwrap();
    let ids: Vec<_> = questions
        .missing()
        .iter()
        .map(|q| (q.layer_name.as_str(), q.id.as_str()))
        .collect();
    assert_eq!(ids, [("b", "alpha"), ("b", "zebra"), ("a", "q")]);
    let mut supplied = SuppliedAnswers::empty();
    for q in questions.missing() {
        supplied
            .insert(
                q,
                if q.id == "zebra" {
                    json!("old")
                } else {
                    json!(null)
                },
            )
            .unwrap();
    }
    let additions = questions.complete(&supplied).unwrap();
    assert_eq!(additions.saved_layers(), ["b", "a"]);
    assert!(!additions.saved_layers().contains(&"transitive"));
    assert!(!additions.saved_layers().contains(&"unrequested"));
    assert_eq!(additions.answer_count(), 3);
    assert_eq!(plan.requested_sources().len(), 2);
    assert_eq!(plan.requested_sources()[0].layer.metadata.name, "b");
}

#[test]
fn saved_falsy_values_are_present_and_extras_and_predeclared_groups_are_preserved() {
    let root = tempfile::tempdir().unwrap();
    let stored = json!({"../s":{"false":false,"zero":0,"empty":"","null":null,"stale":{"x":1}},
        "unrequested":{"anything":42}});
    let app = write(
        root.path(),
        "app",
        json!({"hydragen":"=0.0.1", "name":"app","dependencies":["../s","unrequested@1.0.0"],"answers":stored}),
    );
    write(
        root.path(),
        "s",
        json!({"hydragen":"=0.0.1", "name":"s","questions":{
            "false":true,"zero":true,"empty":{"optional":true},"null":true
        }}),
    );
    let add = prepare_add(&app, &["../s".into()]).unwrap();
    let questions = prepare_questions(&add).unwrap();
    assert!(questions.missing().is_empty());
    let additions = questions.complete(&SuppliedAnswers::empty()).unwrap();
    assert!(additions.is_empty());
    assert_eq!(add.current().document["answers"], stored);
    assert!(additions.is_noop(&add));
}

#[test]
fn invalid_saved_values_fail_before_file_can_replace_and_conflicts_keep_both_locations() {
    let root = tempfile::tempdir().unwrap();
    let app = write(
        root.path(),
        "app",
        json!({"hydragen":"=0.0.1", "name":"app","dependencies":["../s"],"answers":{"../s":{"q":1}}}),
    );
    write(
        root.path(),
        "s",
        json!({"hydragen":"=0.0.1", "name":"s","questions":{"q":{"type":"string"}}}),
    );
    let add = prepare_add(&app, &["../s".into()]).unwrap();
    let failure = prepare_questions(&add).unwrap_err();
    assert!(matches!(
        failure.issues[0].error,
        QuestionError::InvalidAnswer {
            location: AnswerLocation::Saved { .. },
            ..
        }
    ));
    fs::write(
        app.join("layer.json"),
        json!({"hydragen":"=0.0.1", "name":"app","dependencies":["../s"],"answers":{"../s":{"q":"old"}}}).to_string(),
    )
    .unwrap();
    let add = prepare_add(&app, &["../s".into()]).unwrap();
    let questions = prepare_questions(&add).unwrap();
    let equal = SuppliedAnswers::from_value(json!({"../s":{"q":"old"}}), Some("input.json".into()))
        .unwrap();
    assert!(questions.complete(&equal).unwrap().is_empty());
    let changed =
        SuppliedAnswers::from_value(json!({"../s":{"q":"new"}}), Some("input.json".into()))
            .unwrap();
    let failure = questions.complete(&changed).unwrap_err();
    assert!(matches!(
        failure.issues[0].error,
        QuestionError::Conflict {
            saved: AnswerLocation::Saved { .. },
            supplied: AnswerLocation::File { .. }
        }
    ));
}

#[test]
fn completeness_ignores_annotations_and_supplied_membership_is_strict() {
    let root = tempfile::tempdir().unwrap();
    let app = write(
        root.path(),
        "app",
        json!({"hydragen":"=0.0.1", "name":"app","dependencies":["../other"]}),
    );
    write(
        root.path(),
        "other",
        json!({"hydragen":"=0.0.1", "name":"other"}),
    );
    write(
        root.path(),
        "s",
        json!({"hydragen":"=0.0.1", "name":"s","questions":{"q":{"default":1,"examples":[1]}}}),
    );
    let add = prepare_add(&app, &["../s".into()]).unwrap();
    let questions = prepare_questions(&add).unwrap();
    assert_eq!(questions.missing().len(), 1);
    assert!(matches!(
        questions
            .complete(&SuppliedAnswers::empty())
            .unwrap_err()
            .issues[0]
            .error,
        QuestionError::Missing
    ));
    for value in [
        json!({"../other":{}}),
        json!({"../s":{"stale":1}}),
        json!({"answers":{}}),
    ] {
        let supplied = SuppliedAnswers::from_value(value, None).unwrap();
        let failure = questions.complete(&supplied).unwrap_err();
        assert!(failure.issues.iter().any(|i| matches!(
            i.error,
            QuestionError::UnknownAnswerKey { .. } | QuestionError::UnknownQuestion { .. }
        )));
    }
}

#[test]
fn strict_file_and_prompt_decoders_reject_recursive_decoded_duplicates_and_extensions() {
    let root = tempfile::tempdir().unwrap();
    for text in [
        "",
        "{} {}",
        "//comment\n{}",
        "{\"s\":{},}",
        "{s:{}}",
        "{\"s\":{},\"\\u0073\":{}}",
        "{\"s\":{\"q\":1,\"\\u0071\":2}}",
        "{\"s\":{\"q\":{\"a\":1,\"\\u0061\":2}}}",
        "{\"s\":{\"q\":[{\"a\":1,\"a\":2}]}}",
    ] {
        fs::write(root.path().join("input.json"), text).unwrap();
        assert!(
            decode_answer_file(root.path(), Path::new("input.json")).is_err(),
            "{text}"
        );
        assert!(decode_answer_json(text).is_err(), "{text}");
    }
    for shape in [
        json!(null),
        json!([]),
        json!({"s":null}),
        json!({"Bad":{}}),
        json!({"s":{" ":1}}),
    ] {
        fs::write(root.path().join("input.json"), shape.to_string()).unwrap();
        assert!(
            decode_answer_file(root.path(), Path::new("input.json")).is_err(),
            "{shape}"
        );
    }
    fs::write(root.path().join("input.json"), b"{\"s\":{\"\xff\":1}}").unwrap();
    assert!(decode_answer_file(root.path(), Path::new("input.json")).is_err());
    assert!(decode_answer_file(root.path(), Path::new("absent.json")).is_err());
    for value in ["0", "false", "null", "\"\"", "1.5", "[]", "{}"] {
        assert!(decode_answer_json(value).is_ok(), "{value}");
    }
    for value in ["01", "+1", "NaN", "1 2", "\"raw\tcontrol\""] {
        assert!(decode_answer_json(value).is_err(), "{value}");
    }
}

#[test]
fn file_path_uses_invocation_directory_and_combines_with_saved_without_writing() {
    let root = tempfile::tempdir().unwrap();
    let app = write(
        root.path(),
        "app",
        json!({"hydragen":"=0.0.1", "name":"app","dependencies":["../s"],"answers":{"../s":{"saved":false}}}),
    );
    let nested = app.join("src");
    fs::create_dir(&nested).unwrap();
    write(
        root.path(),
        "s",
        json!({"hydragen":"=0.0.1", "name":"s","questions":{"saved":true,"new":{"type":"array"}}}),
    );
    fs::write(
        nested.join("answers.json"),
        r#"{"../s":{"new":[null,{},false,0,""]}}"#,
    )
    .unwrap();
    fs::write(app.join("answers.json"), "malformed parent input").unwrap();
    let original = fs::read(app.join("layer.json")).unwrap();
    let add = prepare_add(&nested, &["../s".into()]).unwrap();
    let questions = prepare_questions(&add).unwrap();
    let supplied = decode_answer_file(&nested, Path::new("answers.json")).unwrap();
    let additions = questions.complete(&supplied).unwrap();
    assert_eq!(additions.answer_count(), 1);
    assert_eq!(
        additions.entries()[0].value,
        json!([null, {}, false, 0, ""])
    );
    assert_eq!(fs::read(app.join("layer.json")).unwrap(), original);
    assert!(!fs::read_dir(&app).unwrap().any(|e| {
        e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".hydragen")
    }));
}

#[test]
fn missing_false_and_fully_filtered_enum_fail_before_any_interaction() {
    for definition in [json!(false), json!({"enum":[1,2],"minimum":3})] {
        let root = tempfile::tempdir().unwrap();
        let app = write(
            root.path(),
            "app",
            json!({"hydragen":"=0.0.1", "name":"app"}),
        );
        write(
            root.path(),
            "s",
            json!({"hydragen":"=0.0.1", "name":"s","questions":{"q":definition}}),
        );
        let add = prepare_add(&app, &["../s".into()]).unwrap();
        assert!(matches!(
            prepare_questions(&add).unwrap_err().issues[0].error,
            QuestionError::Unanswerable { .. }
        ));
    }
}

#[test]
fn inline_routing_is_lossless_and_deterministic_without_existence_or_parse_fallback() {
    use hydragen::questions::{
        AnswerArgumentError, InlineAnswerError, SuppliedAnswerOrigin, decode_answer_argument,
        decode_inline_answers,
    };
    let root = tempfile::tempdir().unwrap();
    let map = r#"{"s":{"q":[null,false,0,"",{"nested":[1,2]}]}}"#;
    for text in [map.to_owned(), format!(" \t\r\n {map}\r\n")] {
        let supplied = decode_answer_argument(root.path(), Path::new(&text)).unwrap();
        assert_eq!(supplied.origin(), &SuppliedAnswerOrigin::Inline);
        assert_eq!(
            supplied.values()["s"]["q"],
            json!([null,false,0,"",{"nested":[1,2]}])
        );
    }
    fs::write(root.path().join("{bad"), map).unwrap();
    assert!(matches!(
        decode_answer_argument(root.path(), Path::new("{bad")),
        Err(AnswerArgumentError::Inline(_))
    ));
    for spelling in [
        "./{bad",
        " answers.json ",
        "[]",
        "null",
        "false",
        "\u{a0}{not-inline}",
    ] {
        fs::write(root.path().join(spelling), map).unwrap();
        let supplied = decode_answer_argument(root.path(), Path::new(spelling)).unwrap();
        assert_eq!(
            supplied.origin(),
            &SuppliedAnswerOrigin::File(root.path().join(spelling))
        );
    }
    let absolute = root.path().join("{bad");
    assert!(matches!(
        decode_answer_argument(root.path(), &absolute)
            .unwrap()
            .origin(),
        SuppliedAnswerOrigin::File(_)
    ));
    // Useful decoder locations prove that detection did not trim the parsed input.
    let Err(InlineAnswerError::Decode { message }) = decode_inline_answers(" \n\t{bad") else {
        panic!("expected inline syntax rejection");
    };
    assert!(message.contains("line 2"), "{message}");
    for text in [
        "{",
        "{/*comment*/}",
        "{\"s\":{},}",
        "{} {}",
        "{\"s\":{},\"\\u0073\":{}}",
        "{\"s\":{\"q\":{\"x\":1,\"\\u0078\":2}}}",
    ] {
        assert!(
            matches!(
                decode_inline_answers(text),
                Err(InlineAnswerError::Decode { .. })
            ),
            "{text}"
        );
    }
    for text in ["[]", "null", r#"{"s":null}"#, r#"{"Bad":{}}"#] {
        assert!(
            matches!(
                decode_inline_answers(text),
                Err(InlineAnswerError::Shape { .. })
            ),
            "{text}"
        );
    }
}

#[test]
fn inline_validation_reuses_saved_values_and_keeps_inline_pointers_for_relationship_errors() {
    use hydragen::questions::{SuppliedAnswerOrigin, decode_inline_answers};
    let root = tempfile::tempdir().unwrap();
    let app = write(
        root.path(),
        "app",
        json!({"hydragen":"=0.0.1", "name":"app","dependencies":["../s"],
        "answers":{"../s":{"q/~":false,"stale":7}}}),
    );
    write(
        root.path(),
        "s",
        json!({"hydragen":"=0.0.1", "name":"s","questions":{"q/~":{"type":"boolean"}}}),
    );
    let plan = prepare_add(&app, &["../s".into()]).unwrap();
    let questions = prepare_questions(&plan).unwrap();
    let supplied = decode_inline_answers(r#"{"../s":{"q/~":false}}"#).unwrap();
    assert_eq!(supplied.origin(), &SuppliedAnswerOrigin::Inline);
    assert!(questions.complete(&supplied).unwrap().is_noop(&plan));
    let supplied = decode_inline_answers(r#"{"../s":{"q/~":true}}"#).unwrap();
    let failure = questions.complete(&supplied).unwrap_err();
    assert!(matches!(&failure.issues[0].error,QuestionError::Conflict {
        saved:AnswerLocation::Saved {pointer,..},
        supplied:AnswerLocation::Inline {pointer: inline},
    } if pointer=="/answers/..~1s/q~1~0" && inline=="/..~1s/q~1~0"));
    for (text, pointer) in [
        (r#"{"../s":{"q/~":0}}"#, "/..~1s/q~1~0"),
        (r#"{"../s":{"unknown":null}}"#, "/..~1s/unknown"),
        (r#"{"other":{}}"#, "/other"),
    ] {
        let supplied = decode_inline_answers(text).unwrap();
        let failure = questions.complete(&supplied).unwrap_err();
        assert!(
            failure.issues.iter().any(|issue| match &issue.error {
                QuestionError::InvalidAnswer {
                    location: AnswerLocation::Inline { pointer: p },
                    ..
                }
                | QuestionError::UnknownQuestion {
                    location: AnswerLocation::Inline { pointer: p },
                }
                | QuestionError::UnknownAnswerKey {
                    location: AnswerLocation::Inline { pointer: p },
                } => p == pointer,
                _ => false,
            }),
            "{failure:?}"
        );
    }
}

#[test]
fn conflicts_keep_declared_scoped_names_separate_from_path_keys_and_escape_exact_ids() {
    let root = tempfile::tempdir().unwrap();
    let app = write(
        root.path(),
        "app",
        json!({"hydragen":"=0.0.1", "name":"app","dependencies":["../unrelated-directory"],"answers":{"../unrelated-directory":{"q/~":0}}}),
    );
    write(
        root.path(),
        "unrelated-directory",
        json!({"hydragen":"=0.0.1", "name":"@team/buttons","questions":{"q/~":true}}),
    );
    let add = prepare_add(&app, &["../unrelated-directory".into()]).unwrap();
    let plan = prepare_questions(&add).unwrap();
    let values = SuppliedAnswers::from_value(
        json!({"../unrelated-directory":{"q/~":false}}),
        Some("file.json".into()),
    )
    .unwrap();
    let failure = plan.complete(&values).unwrap_err();
    let QuestionError::Conflict {
        saved: AnswerLocation::Saved { pointer: saved, .. },
        supplied: AnswerLocation::File {
            pointer: supplied, ..
        },
    } = &failure.issues[0].error
    else {
        panic!("conflict");
    };
    assert_eq!(failure.issues[0].layer_name, "@team/buttons");
    assert_eq!(failure.issues[0].answer_key, "../unrelated-directory");
    assert_eq!(saved, "/answers/..~1unrelated-directory/q~1~0");
    assert_eq!(supplied, "/..~1unrelated-directory/q~1~0");
}
