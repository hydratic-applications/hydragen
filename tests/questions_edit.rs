use std::fs;
use std::path::Path;

use hydragen::dependencies::prepare_add;
use hydragen::layer_manifest::{
    LayerManifestFormat as F, edit::append_dependencies_and_answers, parse_source,
};
use hydragen::questions::{SuppliedAnswers, prepare_questions};
use serde_json::{Value, json};

fn prepare(
    format: F,
    source: &str,
    supplied: Value,
    references: &[&str],
) -> Result<String, String> {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("app");
    let dependency = root.path().join("source");
    fs::create_dir(&app).unwrap();
    fs::create_dir(&dependency).unwrap();
    fs::write(app.join(format.filename()), source).unwrap();
    let questions: serde_json::Map<_, _> = supplied
        .get("../source")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        // This fixture's `c` question intentionally persists an explicit empty
        // string. Keep every other editor fixture question required by default.
        .map(|(id, _)| {
            (
                id.clone(),
                if id == "c" {
                    json!({"optional":true})
                } else {
                    json!(true)
                },
            )
        })
        .collect();
    fs::write(
        dependency.join("layer.json"),
        json!({"name":"s","hydragen":"=0.0.1","questions":questions}).to_string(),
    )
    .unwrap();
    let add = prepare_add(&app, &["../source".into()]).unwrap();
    let questions = prepare_questions(&add).unwrap();
    let answers = questions
        .complete(&SuppliedAnswers::from_value(supplied, None).unwrap())
        .unwrap();
    let result = append_dependencies_and_answers(add.current(), references, &answers)
        .map_err(|e| e.to_string());
    // Every editor, including refusal and combined preparation, is pure.
    assert_eq!(
        fs::read_to_string(app.join(format.filename())).unwrap(),
        source
    );
    assert_eq!(fs::read_dir(&app).unwrap().count(), 1);
    result
}

#[test]
fn first_answer_and_dependency_have_independent_complete_native_expectations() {
    for (format, source, expected) in [
        (
            F::Json,
            r#"{"hydragen":"=0.0.1","name":"app"}"#,
            "{\n  \"name\": \"app\",\n  \"hydragen\": \"=0.0.1\",\n  \"dependencies\": [\n    \"../source\"\n  ],\n  \"answers\": {\n    \"../source\": {\n      \"q\": false\n    }\n  }\n}\n",
        ),
        (
            F::Jsonc,
            "{\n  \"hydragen\":\"=0.0.1\",\"name\":\"app\" // name\n  // footer\n}\n",
            "{\n  \"name\": \"app\",\n  \"hydragen\": \"=0.0.1\",\n  \"dependencies\": [\n    \"../source\"\n  ],\n  \"answers\": {\n    \"../source\": {\n      \"q\": false\n    }\n  }\n}\n",
        ),
        (
            F::Yaml,
            "name: app # name\nhydragen: =0.0.1\n# footer\n",
            "name: app\nhydragen: =0.0.1\ndependencies:\n  - ../source\nanswers:\n  ../source:\n    q: false\n",
        ),
        (
            F::Yml,
            "name: app # name\nhydragen: =0.0.1\n# footer\n",
            "name: app\nhydragen: =0.0.1\ndependencies:\n  - ../source\nanswers:\n  ../source:\n    q: false\n",
        ),
        (
            F::Toml,
            "name = 'app' # name\nhydragen = '=0.0.1'\n# footer\n",
            "name = \"app\"\nhydragen = \"=0.0.1\"\ndependencies = [\"../source\"]\n\n[answers.\"../source\"]\nq = false\n",
        ),
    ] {
        let actual = prepare(
            format,
            source,
            json!({"../source":{"q":false}}),
            &["../source"],
        )
        .unwrap();
        assert_eq!(actual, expected);
    }
}

#[test]
fn nested_answer_layouts_preserve_existing_values_and_only_insert_missing_keys() {
    for (format, source) in [
        (
            F::Json,
            r#"{"hydragen":"=0.0.1","name":"app","dependencies":["../source"],"answers":{"../source":{"old":"kept"}},"custom":-0}"#,
        ),
        (
            F::Jsonc,
            "{\n\"hydragen\":\"=0.0.1\",\"name\":\"app\",\"dependencies\":[\"../source\"],\n\"answers\": {\n  \"../source\": {\n    \"old\":\"kept\" // attached old\n    // group footer\n  } // source\n  // answers footer\n},\n\"custom\":1e+2\n}",
        ),
        (
            F::Yaml,
            "name: app\nhydragen: =0.0.1\ndependencies: [../source]\nanswers:\n  ../source:\n    old: 'kept' # attached old\n    # group footer\n  # answers footer\n# root footer\n",
        ),
        (
            F::Yml,
            "name: app\nhydragen: =0.0.1\ndependencies: [../source]\nanswers: {../source: {old: 'kept'}} # source\ncustom: 1e+2\n",
        ),
        (
            F::Toml,
            "name='app'\nhydragen = '=0.0.1'\ndependencies=['../source']\nanswers = { '../source' = { old = 'kept' } } # source\n",
        ),
        (
            F::Toml,
            "name='app'\nhydragen = '=0.0.1'\ndependencies=['../source']\nanswers = { '../source'.old = 'kept' } # source\n",
        ),
        (
            F::Toml,
            "name='app'\nhydragen = '=0.0.1'\ndependencies=['../source']\nanswers = { '../source' = {\n  old = 'kept', # attached old\n  # group footer\n} } # source\n",
        ),
        (
            F::Toml,
            "name='app'\nhydragen = '=0.0.1'\ndependencies=['../source']\n[answers.'../source'] # source\nold='kept' # attached old\n# group footer\n\n[custom]\nx=1\n",
        ),
        (
            F::Toml,
            "name='app'\nhydragen = '=0.0.1'\ndependencies=['../source']\nanswers.'../source'.old='kept' # attached old\ncustom.x=1\n",
        ),
        (
            F::Toml,
            "name='app'\nhydragen = '=0.0.1'\ndependencies=['../source']\n[answers]\n'../source' = { old = 'kept' } # source\n[custom]\nx=1\n",
        ),
    ] {
        for ending in ["\n", "\r\n"] {
            for final_newline in [false, true] {
                let source = format!(
                    "{}{}",
                    source.trim_end_matches('\n'),
                    if final_newline { "\n" } else { "" }
                )
                .replace('\n', ending);
                let result = prepare(
                    format,
                    &source,
                    json!({"../source":{"new":{"mixed":[true,1,"x",{}]}}}),
                    &[],
                )
                .unwrap();
                let before =
                    parse_source(Path::new(format.filename()), format, source.clone()).unwrap();
                let after =
                    parse_source(Path::new(format.filename()), format, result.clone()).unwrap();
                let mut expected = before.document.clone();
                expected["answers"]["../source"]["new"] = json!({"mixed":[true,1,"x",{}]});
                assert_eq!(after.document, expected, "{format}:\n{result}");
                assert!(result.ends_with('\n'));
                assert!(!result.contains('\r'));
                assert!(result.contains("old"));
                assert!(!result.contains("# attached old"));
                assert_eq!(
                    hydragen::layer_manifest::edit::append_dependencies(&after, &[]).unwrap(),
                    result
                );
            }
        }
    }
}

#[test]
fn answer_only_updates_preserve_saved_values_and_discard_comments() {
    for (format, source) in [
        (
            F::Json,
            r#"{"hydragen":"=0.0.1","name":"app","dependencies":["../source"],"answers":{"../source":{"old":1e+2}}}"#,
        ),
        (
            F::Yaml,
            "name: app\nhydragen: =0.0.1\ndependencies: [../source]\nanswers:\n  ../source:\n    old: 100 # old\n    # group footer\n# root footer\n",
        ),
        (
            F::Yml,
            "name: app\nhydragen: =0.0.1\ndependencies: [../source]\nanswers: {../source: {old: 100}} # answer footer\n",
        ),
        (
            F::Toml,
            "name='app'\nhydragen = '=0.0.1'\ndependencies=['../source']\n[answers.'../source']\nold=100 # old\n# group footer\n",
        ),
    ] {
        let candidate = prepare(format, source, json!({"../source":{"q":false}}), &[]).unwrap();
        let after = parse_source(Path::new(format.filename()), format, candidate.clone()).unwrap();
        let before = parse_source(Path::new(format.filename()), format, source.into()).unwrap();
        assert_eq!(
            after.document["answers"]["../source"]["old"],
            before.document["answers"]["../source"]["old"]
        );
        assert_eq!(after.document["answers"]["../source"]["q"], false);
        assert!(!candidate.contains("# group footer"));
    }
    let source = "{\n\"hydragen\":\"=0.0.1\",\"name\":\"app\",\"dependencies\":[\"../source\"],\n\"answers\":{\"../source\":{\n  \"old\":100 // old\n  // group footer\n}}\n}";
    let candidate = prepare(F::Jsonc, source, json!({"../source":{"q":false}}), &[]).unwrap();
    let after = parse_source(Path::new("layer.jsonc"), F::Jsonc, candidate.clone()).unwrap();
    assert_eq!(
        after.document["answers"]["../source"],
        json!({"old":100,"q":false})
    );
    assert!(!candidate.contains("//"));
}

#[test]
fn empty_and_new_groups_extend_existing_maps_and_keep_authored_alias_values() {
    for (format, source, question_fragment) in [
        (
            F::Json,
            r#"{"hydragen":"=0.0.1","name":"app","dependencies":["../source"],"questions":{"own":{"prompt":"Own?","choices":[true]}},"answers":{}}"#,
            Some(r#""questions":{"own":{"prompt":"Own?","choices":[true]}}"#),
        ),
        (
            F::Jsonc,
            "{\"hydragen\":\"=0.0.1\",\"name\":\"app\",\"dependencies\":[\"../source\"],\"questions\":{\"own\":{\"prompt\":\"Own?\",\"choices\":[true]}},\"answers\":{/* footer */}}",
            Some(r#""questions":{"own":{"prompt":"Own?","choices":[true]}}"#),
        ),
        (
            F::Yaml,
            "name: app\nhydragen: =0.0.1\ndependencies: [../source]\nquestions: {own: {prompt: 'Own?', choices: [true]}}\nanswers: {}\n",
            Some("questions: {own: {prompt: 'Own?', choices: [true]}}\n"),
        ),
        (
            F::Yml,
            "name: app\nhydragen: =0.0.1\ndependencies: [../source, 'other@1.0.0']\nquestions: {own: {prompt: 'Own?', choices: [true]}}\nanswers: {other: {q: 1}}\n",
            Some("questions: {own: {prompt: 'Own?', choices: [true]}}\n"),
        ),
        (
            F::Toml,
            "name='app'\nhydragen = '=0.0.1'\ndependencies=['../source']\nquestions.own = { prompt = 'Own?', choices = [true] }\n[answers]\n# answers footer\n",
            Some("questions.own = { prompt = 'Own?', choices = [true] }\n"),
        ),
        (
            F::Toml,
            "name='app'\nhydragen = '=0.0.1'\ndependencies=['../source','other@1.0.0']\nquestions.own = { prompt = 'Own?', choices = [true] }\n[answers.other]\nq=1\n",
            Some("questions.own = { prompt = 'Own?', choices = [true] }\n"),
        ),
        (
            F::Toml,
            "name='app'\nhydragen = '=0.0.1'\ndependencies=['../source']\nanswers.'../source' = {}\n",
            None,
        ),
    ] {
        let result = prepare(
            format,
            source,
            json!({"../source":{"a":false,"b":0,"c":""}}),
            &[],
        )
        .unwrap();
        let before = parse_source(Path::new(format.filename()), format, source.into()).unwrap();
        let after = parse_source(Path::new(format.filename()), format, result.clone()).unwrap();
        assert_eq!(after.document["questions"], before.document["questions"]);
        assert_eq!(
            after.document["answers"]["../source"],
            json!({"a":false,"b":0,"c":""})
        );
        if let Some(fragment) = question_fragment {
            assert!(
                source.contains(fragment),
                "invalid fixture-owned question fragment"
            );
            assert_eq!(
                after.document["questions"]["own"],
                json!({"prompt":"Own?","choices":[true]})
            );
            assert!(after.document["questions"]["own"].get("title").is_none());
            assert!(after.document["questions"]["own"].get("enum").is_none());
        }
    }
}

#[test]
fn arbitrary_json_values_roundtrip_where_representable_and_toml_limits_refuse_before_staging() {
    let value = json!({"array":[null,false,0,1.25,"",{"controls":"a\u{85}\n\"\\b"}],"object":{}});
    for format in [F::Yaml, F::Yml, F::Json, F::Jsonc] {
        let source = if matches!(format, F::Yaml | F::Yml) {
            "name: app\nhydragen: =0.0.1\n"
        } else {
            r#"{"name":"app","hydragen":"=0.0.1"}"#
        };
        let result = prepare(
            format,
            source,
            json!({"../source":{"q":value}}),
            &["../source"],
        )
        .unwrap();
        let after = parse_source(Path::new(format.filename()), format, result).unwrap();
        assert_eq!(after.document["answers"]["../source"]["q"], value);
    }
    for value in [Value::Null, json!({"nested":[null]}), json!(u64::MAX)] {
        let error = prepare(
            F::Toml,
            "name='app'\nhydragen = '=0.0.1'\n",
            json!({"../source":{"q":value}}),
            &["../source"],
        )
        .unwrap_err();
        assert!(
            error.contains("../source/q") && error.contains("toml"),
            "{error}"
        );
    }
    let value = json!([false, 1, "", {}, [1.5, true]]);
    let result = prepare(
        F::Toml,
        "name='app'\nhydragen = '=0.0.1'\n",
        json!({"../source":{"q":value}}),
        &["../source"],
    )
    .unwrap();
    let after = parse_source(Path::new("layer.toml"), F::Toml, result).unwrap();
    assert_eq!(after.document["answers"]["../source"]["q"], value);
}

#[test]
fn yaml_aliases_and_terminal_block_strings_are_serialized_as_independent_values() {
    for source in [
        "name: app\nhydragen: =0.0.1\ndependencies: [../source]\nanswers: &a {../source: {old: 1}}\ncopy: *a\n",
        "name: app\nhydragen: =0.0.1\ndependencies: [../source]\nanswers:\n  ../source: &a {old: 1}\ncopy: *a\n",
        "name: app\nhydragen: =0.0.1\ndependencies: [../source]\nanswers:\n  ../source:\n    old: |\n      text",
    ] {
        for format in [F::Yaml, F::Yml] {
            let before = parse_source(Path::new(format.filename()), format, source.into()).unwrap();
            let result = prepare(format, source, json!({"../source":{"new":1}}), &[]).unwrap();
            let after = parse_source(Path::new(format.filename()), format, result).unwrap();
            let mut expected = before.document;
            expected["answers"]["../source"]["new"] = json!(1);
            assert_eq!(after.document, expected);
        }
    }
    for source in [
        "name: app\nhydragen: =0.0.1\ndependencies: [../source]\nanswers:\n  ../source:\n    old: |-\n      text",
        "name: app\nhydragen: =0.0.1\ndependencies: [../source]\nanswers:\n  ../source:\n    old: |\n      text\n# root footer\n",
    ] {
        prepare(F::Yaml, source, json!({"../source":{"new":1}}), &[]).unwrap();
    }
}

#[test]
fn fully_answered_canonical_repeat_is_byte_identical_without_staging() {
    let root = tempfile::tempdir().unwrap();
    for format in F::ALL {
        let app = root.path().join(format.extension());
        fs::create_dir(&app).unwrap();
        let source_dir = root.path().join("source");
        fs::create_dir_all(&source_dir).unwrap();
        fs::write(
            source_dir.join("layer.json"),
            r#"{"name":"s","hydragen":"=0.0.1","questions":{"q":true}}"#,
        )
        .unwrap();
        let doc = json!({"hydragen":"=0.0.1", "name":"app","dependencies":["../source"],"answers":{"../source":{"q":false}}});
        let source =
            String::from_utf8(hydragen::layer_manifest::encode_document(&doc, format).unwrap())
                .unwrap();
        fs::write(app.join(format.filename()), &source).unwrap();
        let add = prepare_add(&app, &["../source".into()]).unwrap();
        let questions = prepare_questions(&add).unwrap();
        let answers = questions.complete(&SuppliedAnswers::empty()).unwrap();
        assert!(answers.is_noop(&add));
        assert_eq!(
            append_dependencies_and_answers(add.current(), &[], &answers).unwrap(),
            source
        );
        assert_eq!(fs::read_dir(&app).unwrap().count(), 1);
    }
}
