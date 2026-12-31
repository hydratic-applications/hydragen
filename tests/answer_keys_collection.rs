use std::fs;
use std::path::{Path, PathBuf};

use hydragen::dependencies::{SourceOrigin, prepare_add};
use hydragen::layer_manifest::{
    LayerManifestFormat as F, edit::append_dependencies_and_answers, encode_document, parse_source,
};
use hydragen::questions::{
    AnswerLocation, QuestionError, SuppliedAnswers, decode_answer_file, decode_inline_answers,
    prepare_questions,
};
use serde_json::{Value, json};

fn source(root: &Path) -> PathBuf {
    let path = root.join("shared ui.~'quoted");
    fs::create_dir(&path).unwrap();
    fs::write(
        path.join("layer.json"),
        json!({"hydragen":"=0.0.1", "name":"@team/buttons","questions":{
            "q/~":{"type":"object"},"optional":{"optional":true}
        }})
        .to_string(),
    )
    .unwrap();
    path
}

const KEY: &str = "../shared ui.~'quoted";

fn value() -> Value {
    // Neither nested names, paths, aliases nor question-like keys are metadata.
    json!({"answers":{"legacy":null},"../orphan":{"optional":false},
        "prompt":"literal","choices":[false,0,"",null,{"q/~":[]}],"@team/buttons":{}})
}

#[test]
fn existing_alias_routes_use_retained_keys_and_keep_argument_attribution_in_every_format() {
    for format in F::ALL {
        for route in ["saved", "inline", "file", "collected"] {
            let root = tempfile::tempdir().unwrap();
            let target = source(root.path());
            let app = root.path().join("app");
            fs::create_dir(&app).unwrap();
            let mut document = json!({"hydragen":"=0.0.1", "name":"app","dependencies":[KEY],
                "answers":{KEY:{"stale":{"keep":false}}}});
            let path = app.join(format.filename());
            // TOML cannot represent null; use another arbitrary nested value there.
            let answer = if format == F::Toml {
                json!({"answers":{"legacy":false},"../orphan":{"optional":0},
                    "prompt":"literal","choices":[false,0,"",{"q/~":[]}],"@team/buttons":{}})
            } else {
                value()
            };
            if route == "saved" {
                document["answers"][KEY]["q/~"] = answer.clone();
            }
            let original = encode_document(&document, format).unwrap();
            fs::write(&path, &original).unwrap();
            let alias = target.join(".").to_str().unwrap().to_owned();
            let plan = prepare_add(&app, &[alias.clone(), KEY.into()]).unwrap();
            assert_eq!(plan.requested_sources().len(), 1);
            let requested = &plan.requested_sources()[0];
            assert_eq!(requested.dependency.reference, KEY);
            assert_eq!(requested.answer_key.as_str(), KEY);
            assert_eq!(
                requested.argument_origin,
                SourceOrigin::Argument {
                    index: 0,
                    reference: alias
                }
            );
            let questions = prepare_questions(&plan).unwrap();
            assert!(
                questions
                    .missing()
                    .iter()
                    .all(|q| q.layer_name == "@team/buttons")
            );
            let map = json!({KEY:{"q/~":answer}});
            let supplied = match route {
                "saved" => SuppliedAnswers::empty(),
                "inline" => decode_inline_answers(&map.to_string()).unwrap(),
                "file" => {
                    fs::write(root.path().join("answers.json"), map.to_string()).unwrap();
                    decode_answer_file(root.path(), Path::new("answers.json")).unwrap()
                }
                _ => {
                    let mut supplied = SuppliedAnswers::empty();
                    let q = questions.missing().iter().find(|q| q.id == "q/~").unwrap();
                    assert_eq!(q.answer_key.as_str(), KEY);
                    supplied.insert(q, answer.clone()).unwrap();
                    supplied
                }
            };
            let additions = questions.complete(&supplied).unwrap();
            let candidate =
                append_dependencies_and_answers(plan.current(), &[], &additions).unwrap();
            let after = parse_source(&path, format, candidate.clone()).unwrap();
            document["answers"][KEY]["q/~"] = answer;
            assert_eq!(after.document, document);
            assert!(
                !after.document["answers"][KEY]
                    .as_object()
                    .unwrap()
                    .contains_key("optional")
            );
            if format == F::Toml {
                assert!(
                    candidate.contains("[answers.\"../shared ui.~'quoted\""),
                    "{candidate}"
                );
            }
            assert_eq!(fs::read(&path).unwrap(), original);
            assert_eq!(fs::read_dir(&app).unwrap().count(), 1);
        }
    }
}

#[test]
fn repeated_new_aliases_keep_first_spelling_and_strict_supplied_membership() {
    let root = tempfile::tempdir().unwrap();
    let target = source(root.path());
    let app = root.path().join("app");
    fs::create_dir(&app).unwrap();
    fs::write(
        app.join("layer.json"),
        r#"{"hydragen":"=0.0.1","name":"app","dependencies":["unrequested@1.0.0"]}"#,
    )
    .unwrap();
    let alias = target.to_str().unwrap().to_owned();
    let first = format!("{KEY}/./");
    let plan = prepare_add(&app, &[first.clone(), alias.clone(), KEY.into()]).unwrap();
    assert_eq!(plan.new_references().collect::<Vec<_>>(), [first.as_str()]);
    assert_eq!(plan.requested_sources()[0].answer_key.as_str(), first);
    let questions = prepare_questions(&plan).unwrap();
    for key in [&alias, KEY, "@team/buttons", "unrequested"] {
        // Even a complete correct group cannot excuse a stale old/alias group.
        let supplied = decode_inline_answers(
            &json!({first.as_str():{"q/~":value()},key:{"q/~":value()}}).to_string(),
        )
        .unwrap();
        let error = questions.complete(&supplied).unwrap_err();
        assert_eq!(error.issues.len(), 1, "{error:?}");
        assert!(error.issues.iter().any(|issue| issue.answer_key == key
            && matches!(issue.error, QuestionError::UnknownAnswerKey { .. })));
    }
    let supplied =
        decode_inline_answers(&json!({first.as_str():{"q/~":value()}}).to_string()).unwrap();
    let additions = questions.complete(&supplied).unwrap();
    let candidate = append_dependencies_and_answers(
        plan.current(),
        &plan.new_references().collect::<Vec<_>>(),
        &additions,
    )
    .unwrap();
    let after = parse_source(Path::new("layer.json"), F::Json, candidate).unwrap();
    assert_eq!(after.document["answers"], json!({first:{"q/~":value()}}));
}

#[test]
fn existing_alias_conflicts_use_escaped_retained_keys() {
    let root = tempfile::tempdir().unwrap();
    let target = source(root.path());
    let app = root.path().join("app");
    fs::create_dir(&app).unwrap();
    let path = app.join("layer.json");
    fs::write(
        &path,
        json!({"hydragen":"=0.0.1", "name":"app","dependencies":[KEY],
        "answers":{KEY:{"q/~":value()}}})
        .to_string(),
    )
    .unwrap();
    let plan = prepare_add(&app, &[target.to_str().unwrap().into()]).unwrap();
    let questions = prepare_questions(&plan).unwrap();
    let supplied = decode_inline_answers(&json!({KEY:{"q/~":{}}}).to_string()).unwrap();
    let error = questions.complete(&supplied).unwrap_err();
    let QuestionError::Conflict {
        saved: AnswerLocation::Saved { pointer: saved, .. },
        supplied: AnswerLocation::Inline { pointer: inline },
    } = &error.issues[0].error
    else {
        panic!("{error:?}")
    };
    assert_eq!(saved, "/answers/..~1shared ui.~0'quoted/q~1~0");
    assert_eq!(inline, "/..~1shared ui.~0'quoted/q~1~0");
    assert_eq!(error.issues[0].layer_name, "@team/buttons");
}

#[test]
fn scoped_published_versionless_groups_survive_local_add_without_source_access_in_all_formats() {
    for format in F::ALL {
        let root = tempfile::tempdir().unwrap();
        source(root.path());
        let app = root.path().join("app");
        fs::create_dir(&app).unwrap();
        let published = "@scope/rules";
        let document = json!({"hydragen":"=0.0.1", "name":"app","dependencies":["@scope/rules@2.0.0-beta.1+build.7"],
            "answers":{published:{"stale/id~":{"nested":{"../unassociated":false}}}}});
        let path = app.join(format.filename());
        fs::write(&path, encode_document(&document, format).unwrap()).unwrap();
        let plan = prepare_add(&app, &[KEY.into()]).unwrap();
        let questions = prepare_questions(&plan).unwrap();
        // Existing published groups are preserved, but not accepted as supplied
        // groups when the invocation only requests the local source.
        let extra =
            decode_inline_answers(&json!({published:{},KEY:{"q/~":{}}}).to_string()).unwrap();
        assert!(
            questions
                .complete(&extra)
                .unwrap_err()
                .issues
                .iter()
                .any(|issue| issue.answer_key == published
                    && matches!(issue.error, QuestionError::UnknownAnswerKey { .. }))
        );
        let supplied = decode_inline_answers(&json!({KEY:{"q/~":{}}}).to_string()).unwrap();
        let additions = questions.complete(&supplied).unwrap();
        let candidate = append_dependencies_and_answers(
            plan.current(),
            &plan.new_references().collect::<Vec<_>>(),
            &additions,
        )
        .unwrap();
        let after = parse_source(&path, format, candidate).unwrap();
        assert_eq!(
            after.document["answers"][published],
            document["answers"][published]
        );
        assert_eq!(after.document["answers"][KEY], json!({"q/~":{}}));
        assert_eq!(
            after.document["dependencies"],
            json!(["@scope/rules@2.0.0-beta.1+build.7", KEY])
        );
    }
}
