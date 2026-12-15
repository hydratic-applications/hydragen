use std::fs;
use std::path::Path;

use hydragen::dependencies::prepare_add;
use hydragen::layer_manifest::{
    LayerManifestFormat as F, edit::append_dependencies_and_answers, parse_source,
};
use hydragen::questions::{SuppliedAnswers, prepare_questions};
use serde_json::{Value, json};

#[path = "support/insertion_oracle.rs"]
mod insertion_oracle;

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
        .get("s")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .map(|(id, _)| (id.clone(), json!(true)))
        .collect();
    fs::write(
        dependency.join("layer.json"),
        json!({"name":"s","questions":questions}).to_string(),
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
fn first_answer_and_dependency_have_independent_exact_insertion_oracles_in_all_formats() {
    for (format, source, position, insertion) in [
        (
            F::Json,
            r#"{"name":"app","custom":1e+2}"#,
            r#"{"name":"app","custom":1e+2}"#.len() - 1,
            r#", "dependencies": ["../source"], "answers": {"s":{"q":false}}"#,
        ),
        (
            F::Jsonc,
            "{\n  \"name\":\"app\" // name\n  // footer\n}\n",
            0,
            "",
        ),
        (
            F::Yaml,
            "name: app # name\n# footer\n",
            17,
            "dependencies: [\"../source\"]\n\"answers\": {\"s\":{\"q\":false}}\n",
        ),
        (
            F::Yml,
            "name: app # name\n# footer\n",
            17,
            "dependencies: [\"../source\"]\n\"answers\": {\"s\":{\"q\":false}}\n",
        ),
        (
            F::Toml,
            "name = 'app' # name\n# footer\n",
            20,
            "dependencies = [\"../source\"]\n\"answers\" = { s = { q = false } }\n",
        ),
    ] {
        let actual = prepare(format, source, json!({"s":{"q":false}}), &["../source"]).unwrap();
        if format == F::Jsonc {
            let name_end = source.find("\"app\"").unwrap() + "\"app\"".len();
            let footer = source.find("  // footer").unwrap();
            insertion_oracle::assert_insertions(
                source,
                &actual,
                &[
                    (name_end, ","),
                    (
                        footer,
                        "  \"dependencies\": [\"../source\"],\n  \"answers\": {\"s\":{\"q\":false}}\n",
                    ),
                ],
            );
        } else {
            insertion_oracle::assert_insertions(source, &actual, &[(position, insertion)]);
        }
    }
}

#[test]
fn nested_answer_layouts_preserve_existing_values_comments_and_only_insert_missing_keys() {
    for (format, source) in [
        (
            F::Json,
            r#"{"name":"app","answers":{"s":{"old":"kept"}},"custom":-0}"#,
        ),
        (
            F::Jsonc,
            "{\n\"name\":\"app\",\n\"answers\": {\n  \"s\": {\n    \"old\":\"kept\" // attached old\n    // group footer\n  } // source\n  // answers footer\n},\n\"custom\":1e+2\n}",
        ),
        (
            F::Yaml,
            "name: app\nanswers:\n  s:\n    old: 'kept' # attached old\n    # group footer\n  # answers footer\n# root footer\n",
        ),
        (
            F::Yml,
            "name: app\nanswers: {s: {old: 'kept'}} # source\ncustom: 1e+2\n",
        ),
        (
            F::Toml,
            "name='app'\nanswers = { s = { old = 'kept' } } # source\n",
        ),
        (
            F::Toml,
            "name='app'\nanswers = { s.old = 'kept' } # source\n",
        ),
        (
            F::Toml,
            "name='app'\nanswers = { s = {\n  old = 'kept', # attached old\n  # group footer\n} } # source\n",
        ),
        (
            F::Toml,
            "name='app'\n[answers.s] # source\nold='kept' # attached old\n# group footer\n\n[custom]\nx=1\n",
        ),
        (
            F::Toml,
            "name='app'\nanswers.s.old='kept' # attached old\ncustom.x=1\n",
        ),
        (
            F::Toml,
            "name='app'\n[answers]\ns = { old = 'kept' } # source\n[custom]\nx=1\n",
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
                    json!({"s":{"new":{"mixed":[true,1,"x",{}]}}}),
                    &[],
                )
                .unwrap();
                let before =
                    parse_source(Path::new(format.filename()), format, source.clone()).unwrap();
                let after =
                    parse_source(Path::new(format.filename()), format, result.clone()).unwrap();
                let mut expected = before.document.clone();
                expected["answers"]["s"]["new"] = json!({"mixed":[true,1,"x",{}]});
                assert_eq!(after.document, expected, "{format}:\n{result}");
                assert_eq!(source.ends_with('\n'), result.ends_with('\n'));
                if ending == "\r\n" {
                    assert!(!result.replace("\r\n", "").contains('\n'));
                }
                assert!(result.contains("old"));
                for line in source.lines().filter(|line| {
                    line.trim_start().starts_with('#') || line.contains("# attached old")
                }) {
                    assert!(
                        result.contains(line),
                        "{format} lost attached comment: {result}"
                    );
                }
            }
        }
    }
}

#[test]
fn answer_only_nested_insertions_have_fixture_owned_byte_and_comment_oracles() {
    for (format, source, marker, insertion) in [
        (
            F::Json,
            r#"{"name":"app","answers":{"s":{"old":1e+2}}}"#,
            "1e+2",
            r#", "q": false"#,
        ),
        (
            F::Yaml,
            "name: app\nanswers:\n  s:\n    old: 100 # old\n    # group footer\n# root footer\n",
            "    # group footer",
            "    \"q\": false\n",
        ),
        (
            F::Yml,
            "name: app\nanswers: {s: {old: 100}} # answer footer\n",
            "100",
            ", \"q\": false",
        ),
        (
            F::Toml,
            "name='app'\n[answers.s]\nold=100 # old\n# group footer\n",
            "# group footer",
            "\"q\" = false\n",
        ),
    ] {
        let candidate = prepare(format, source, json!({"s":{"q":false}}), &[]).unwrap();
        let offset = source.find(marker).unwrap()
            + if matches!(format, F::Json | F::Yml) {
                marker.len()
            } else {
                0
            };
        insertion_oracle::assert_insertions(source, &candidate, &[(offset, insertion)]);
    }
    let source = "{\n\"name\":\"app\",\n\"answers\":{\"s\":{\n  \"old\":100 // old\n  // group footer\n}}\n}";
    let candidate = prepare(F::Jsonc, source, json!({"s":{"q":false}}), &[]).unwrap();
    insertion_oracle::assert_insertions(
        source,
        &candidate,
        &[
            (source.find("100").unwrap() + 3, ","),
            (
                source.find("  // group footer").unwrap(),
                "  \"q\": false\n",
            ),
        ],
    );
}

#[test]
fn empty_and_new_groups_extend_existing_maps_and_keep_authored_alias_bytes() {
    for (format, source, question_fragment) in [
        (
            F::Json,
            r#"{"name":"app","questions":{"own":{"prompt":"Own?","choices":[true]}},"answers":{}}"#,
            Some(r#""questions":{"own":{"prompt":"Own?","choices":[true]}}"#),
        ),
        (
            F::Jsonc,
            "{\"name\":\"app\",\"questions\":{\"own\":{\"prompt\":\"Own?\",\"choices\":[true]}},\"answers\":{/* footer */}}",
            Some(r#""questions":{"own":{"prompt":"Own?","choices":[true]}}"#),
        ),
        (
            F::Yaml,
            "name: app\nquestions: {own: {prompt: 'Own?', choices: [true]}}\nanswers: {}\n",
            Some("questions: {own: {prompt: 'Own?', choices: [true]}}\n"),
        ),
        (
            F::Yml,
            "name: app\nquestions: {own: {prompt: 'Own?', choices: [true]}}\nanswers: {other: {q: 1}}\n",
            Some("questions: {own: {prompt: 'Own?', choices: [true]}}\n"),
        ),
        (
            F::Toml,
            "name='app'\nquestions.own = { prompt = 'Own?', choices = [true] }\n[answers]\n# answers footer\n",
            Some("questions.own = { prompt = 'Own?', choices = [true] }\n"),
        ),
        (
            F::Toml,
            "name='app'\nquestions.own = { prompt = 'Own?', choices = [true] }\n[answers.other]\nq=1\n",
            Some("questions.own = { prompt = 'Own?', choices = [true] }\n"),
        ),
        (F::Toml, "name='app'\nanswers.s = {}\n", None),
    ] {
        let result = prepare(format, source, json!({"s":{"a":false,"b":0,"c":""}}), &[]).unwrap();
        let before = parse_source(Path::new(format.filename()), format, source.into()).unwrap();
        let after = parse_source(Path::new(format.filename()), format, result.clone()).unwrap();
        assert_eq!(after.document["questions"], before.document["questions"]);
        assert_eq!(
            after.document["answers"]["s"],
            json!({"a":false,"b":0,"c":""})
        );
        if let Some(fragment) = question_fragment {
            assert!(
                source.contains(fragment),
                "invalid fixture-owned question fragment"
            );
            assert!(result.contains(fragment), "{format}: {result}");
            for corrupted in [
                result.replace("prompt", "title"),
                result.replace("choices", "enum"),
                result.replace("Own?", "Changed?"),
            ] {
                assert!(
                    !corrupted.contains(fragment),
                    "question oracle accepted alias/content corruption"
                );
            }
        }
    }
}

#[test]
fn arbitrary_json_values_roundtrip_where_representable_and_toml_limits_refuse_before_staging() {
    let value = json!({"array":[null,false,0,1.25,"",{"controls":"a\u{85}\n\"\\b"}],"object":{}});
    for format in [F::Yaml, F::Yml, F::Json, F::Jsonc] {
        let source = if matches!(format, F::Yaml | F::Yml) {
            "name: app\n"
        } else {
            r#"{"name":"app"}"#
        };
        let result = prepare(format, source, json!({"s":{"q":value}}), &[]).unwrap();
        let after = parse_source(Path::new(format.filename()), format, result).unwrap();
        assert_eq!(after.document["answers"]["s"]["q"], value);
    }
    for value in [Value::Null, json!({"nested":[null]}), json!(u64::MAX)] {
        let error = prepare(
            F::Toml,
            "name='app'\n",
            json!({"s":{"q":value}}),
            &["../source"],
        )
        .unwrap_err();
        assert!(error.contains("s/q") && error.contains("toml"), "{error}");
    }
    let value = json!([false, 1, "", {}, [1.5, true]]);
    let result = prepare(F::Toml, "name='app'\n", json!({"s":{"q":value}}), &[]).unwrap();
    let after = parse_source(Path::new("layer.toml"), F::Toml, result).unwrap();
    assert_eq!(after.document["answers"]["s"]["q"], value);
}

#[test]
fn unsafe_yaml_aliases_and_terminal_block_strings_are_refused_but_safe_cases_work() {
    for source in [
        "name: app\nanswers: &a {s: {old: 1}}\ncopy: *a\n",
        "name: app\nanswers:\n  s: &a {old: 1}\ncopy: *a\n",
        "name: app\nanswers:\n  s:\n    old: |\n      text",
    ] {
        for format in [F::Yaml, F::Yml] {
            assert!(
                prepare(format, source, json!({"s":{"new":1}}), &[]).is_err(),
                "{source}"
            );
        }
    }
    for source in [
        "name: app\nanswers:\n  s:\n    old: |-\n      text",
        "name: app\nanswers:\n  s:\n    old: |\n      text\n# root footer\n",
    ] {
        prepare(F::Yaml, source, json!({"s":{"new":1}}), &[]).unwrap();
    }
}

#[test]
fn true_noop_is_byte_identical_and_answer_only_is_a_real_prepared_change() {
    let root = tempfile::tempdir().unwrap();
    for format in F::ALL {
        let app = root.path().join(format.extension());
        fs::create_dir(&app).unwrap();
        let source_dir = root.path().join("source");
        fs::create_dir_all(&source_dir).unwrap();
        fs::write(
            source_dir.join("layer.json"),
            r#"{"name":"s","questions":{"q":true}}"#,
        )
        .unwrap();
        let doc = json!({"name":"app","dependencies":["../source"],"answers":{"s":{"q":false}}});
        let source = match format {
            F::Json | F::Jsonc => doc.to_string(),
            F::Toml => toml::to_string(&doc).unwrap(),
            _ => serde_saphyr::to_string(&doc).unwrap(),
        };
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
