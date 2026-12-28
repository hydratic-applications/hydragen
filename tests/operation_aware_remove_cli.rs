use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn run(root: &Path, selections: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hydragen"))
        .current_dir(root)
        .arg("remove")
        .args(selections)
        .env("CI", "true")
        .env("FORCE_COLOR", "1")
        .output()
        .unwrap()
}

fn saved(root: &Path) -> Value {
    serde_json::from_slice(&fs::read(root.join("layer.json")).unwrap()).unwrap()
}

#[test]
fn orphan_answer_key_and_directory_basename_never_establish_dependency_selection() {
    for has_dependency in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("layer-b");
        fs::create_dir(&app).unwrap();
        fs::create_dir(root.path().join("layer-a")).unwrap();
        fs::write(
            root.path().join("layer-a/layer.json"),
            r#"{"name":"different-declared-name"}"#,
        )
        .unwrap();
        let mut document = json!({
            "name": "layer-b",
            "answers": {"layer-a": {"variant": "saved-answer-must-not-select"}}
        });
        if has_dependency {
            document["dependencies"] = json!(["../layer-a"]);
        }
        let path = app.join("layer.json");
        let original = format!("  {}  \n", document);
        fs::write(&path, &original).unwrap();

        let output = run(&app, &["layer-a"]);
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success(), "{error}");
        assert!(output.stdout.is_empty());
        assert!(
            error.starts_with("Error: Could not remove 'layer-a'."),
            "{error}"
        );
        assert!(
            error.contains("No direct dependency matches 'layer-a'."),
            "{error}"
        );
        assert!(error.contains("No files were changed."), "{error}");
        for forbidden in [
            "Answer group:",
            "Available answer keys:",
            "saved answer group",
            "Removal completed",
            "Retained:",
            "Warning:",
            "saved-answer-must-not-select",
        ] {
            assert!(!error.contains(forbidden), "{forbidden}: {error}");
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
    }
}

#[test]
fn nested_unclassified_name_failure_identifies_the_selected_parent_layer_manifest() {
    let root = tempfile::tempdir().unwrap();
    let nested = root.path().join("nested/work");
    fs::create_dir_all(&nested).unwrap();
    let path = root.path().join("layer.json");
    let original = r#"{"name":"app","dependencies":[false,"pub@1.0.0"]}"#;
    fs::write(&path, original).unwrap();

    let output = run(&nested, &["pub"]);
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success(), "{error}");
    assert!(output.stdout.is_empty());
    assert!(
        error.starts_with("Error: Could not remove 'pub'."),
        "{error}"
    );
    let selected = fs::canonicalize(&path).unwrap();
    assert!(
        error.contains(&format!(
            "Layer manifest: {}",
            hydragen::diagnostic_text::display(selected.display())
        )),
        "{error}"
    );
    assert!(error.contains("Location: /dependencies/0"), "{error}");
    assert!(
        error.contains("Select exact stored dependency references"),
        "{error}"
    );
    assert!(error.contains("No files were changed."), "{error}");
    assert!(!error.contains("Removal completed"), "{error}");
    assert_eq!(fs::read_to_string(path).unwrap(), original);
}

#[test]
fn actual_legacy_yaml_preserves_author_and_answers_for_both_routes() {
    for selection in ["../layer-a", "layer-a"] {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("layer-b");
        fs::create_dir(&app).unwrap();
        fs::create_dir(root.path().join("layer-a")).unwrap();
        fs::write(
            root.path().join("layer-a/layer.yaml"),
            "name: layer-a\nquestions:\n  variant:\n    type: string\n",
        )
        .unwrap();
        fs::write(app.join("layer.yaml"),
            "name: layer-b\nauthor:\n  name: Example\n  extra: false\ndependencies: [../layer-a]\nanswers:\n  layer-a:\n    variant: secret-saved-value\n").unwrap();
        let output = run(&app, &[selection]);
        let warning = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "{warning}");
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .starts_with("Removed ")
        );
        assert!(warning.contains("Removal completed"));
        assert!(warning.contains("/answers/layer-a"));
        assert!(warning.contains("saved answers were left unchanged"));
        assert!(warning.contains("no matching dependency declaration"));
        assert!(!warning.contains("secret-saved-value"));
        assert!(!warning.contains("Tip:"));
        assert!(!warning.contains('\x1b'));
        let observed: Value =
            serde_saphyr::from_str(&fs::read_to_string(app.join("layer.yaml")).unwrap()).unwrap();
        assert_eq!(observed["author"], json!({"name":"Example","extra":false}));
        assert_eq!(
            observed["answers"]["layer-a"]["variant"],
            "secret-saved-value"
        );
        assert!(observed.get("dependencies").is_none());
    }
}

#[test]
fn canonical_cleanup_and_valid_named_source_questions_are_quiet() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("source")).unwrap();
    fs::write(
        root.path().join("source/layer.json"),
        json!({"name":"source","questions":{"q":{"type":"string"}}}).to_string(),
    )
    .unwrap();
    fs::write(
        root.path().join("layer.json"),
        json!({"name":"app","dependencies":["./source"],"answers":{"./source":{"q":"secret"}}})
            .to_string(),
    )
    .unwrap();
    let output = run(root.path(), &["source"]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    assert_eq!(saved(root.path()), json!({"name":"app"}));
}

#[test]
fn opaque_unknown_survivor_partial_owner_and_path_fallback_are_honest() {
    for (document, selection, retained) in [
        (
            json!({"name":"app","dependencies":["./absent"],"answers":["secret"]}),
            "./absent",
            "not an object",
        ),
        (
            json!({"name":"app","dependencies":["./absent",42],"answers":{"./absent":{"q":"secret"}}}),
            "./absent",
            "unknown answer ownership",
        ),
        (
            json!({"name":"app","dependencies":["pub@1.0.0","pub@2.0.0"],"answers":{"pub":{"q":"secret"}}}),
            "pub@1.0.0",
            "surviving declaration also owns",
        ),
        (
            json!({"name":false,"author":42,"dependencies":["./absent"],"answers":{"legacy":{"q":"secret"}}}),
            "./absent",
            "no matching dependency declaration",
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("layer.json"), document.to_string()).unwrap();
        let output = run(root.path(), &[selection]);
        let warning = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "{warning}");
        assert!(warning.contains(retained), "{warning}");
        assert!(warning.contains("Removal completed"));
        assert!(!warning.contains("secret"));
        assert_eq!(saved(root.path())["answers"], document["answers"]);
        if document["name"] == false {
            assert!(
                String::from_utf8(output.stdout)
                    .unwrap()
                    .contains("layer manifest '")
            );
        }
    }
}

#[test]
fn duplicate_invalid_exact_entries_are_one_selection_without_source_reads() {
    let root = tempfile::tempdir().unwrap();
    fs::write(
        root.path().join("layer.json"),
        json!({"name":"app","dependencies":["INVALID","INVALID","./missing"]}).to_string(),
    )
    .unwrap();
    let output = run(root.path(), &["INVALID"]);
    assert!(output.status.success());
    assert_eq!(output.stdout, b"Removed INVALID from app.\n");
    assert_eq!(saved(root.path())["dependencies"], json!(["./missing"]));
}

#[test]
fn unsafe_containers_unclassified_name_sources_and_unknown_batches_are_task_first() {
    for (document, selections, obstacle) in [
        (json!([]), vec!["pub"], "root is not an object"),
        (
            json!({"name":"app","dependencies":{}}),
            vec!["pub"],
            "not an array",
        ),
        (
            json!({"name":"app","dependencies":[false,"pub@1.0.0"]}),
            vec!["pub"],
            "/dependencies/0",
        ),
        (
            json!({"name":"app","dependencies":["./missing","pub@1.0.0"]}),
            vec!["pub"],
            "identity",
        ),
        (
            json!({"name":"app","dependencies":["pub@1.0.0"]}),
            vec!["pub", "unknown"],
            "No direct dependency",
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        let original = document.to_string();
        fs::write(root.path().join("layer.json"), &original).unwrap();
        let output = run(root.path(), &selections);
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success());
        assert!(error.starts_with("Error: Could not remove "), "{error}");
        assert!(error.contains(obstacle), "{error}");
        assert!(error.contains("'pub'"), "{error}");
        assert!(error.contains("No files were changed"));
        assert!(!error.contains("Removal completed"));
        assert_eq!(
            fs::read_to_string(root.path().join("layer.json")).unwrap(),
            original
        );
    }
}

#[test]
fn genuine_question_refusal_and_exhausted_budget_warn_even_without_final_findings() {
    for questions in [
        json!({"q":{"$ref":"https://example.invalid/private-secret-schema"}}),
        Value::Object(
            (0..40)
                .map(|i| (format!("q{i}"), json!({"type":"string"})))
                .collect(),
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        fs::write(
            root.path().join("layer.json"),
            json!({"name":"app","dependencies":["./missing"],"questions":questions}).to_string(),
        )
        .unwrap();
        let output = run(root.path(), &["./missing"]);
        let warning = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "{warning}");
        assert!(warning.contains("not fully checked"), "{warning}");
        assert!(!warning.contains("private-secret-schema"), "{warning}");
    }
}

#[test]
fn source_findings_are_attributed_and_nested_schema_values_are_redacted() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("source")).unwrap();
    fs::write(
        root.path().join("source/layer.json"),
        json!({"name":"source","author":42,"answers":{"orphan":{"secret":"do-not-print"}}})
            .to_string(),
    )
    .unwrap();
    fs::write(root.path().join("layer.json"),
        json!({"name":"app","dependencies":["./source"],"questions":{"q":{"enum":["private-enum"],"type":42}}}).to_string()).unwrap();
    let output = run(root.path(), &["source"]);
    let warning = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{warning}");
    assert!(warning.contains("source/layer.json"));
    assert!(warning.contains("/author"));
    assert!(!warning.contains("do-not-print"));
    assert!(!warning.contains("private-enum"));
}

#[test]
fn invalid_source_name_blocks_name_lookup_but_not_exact_selection() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("source")).unwrap();
    fs::write(
        root.path().join("source/layer.json"),
        r#"{"name":"UPPERCASE"}"#,
    )
    .unwrap();
    let original = r#"{"name":"app","dependencies":["./source","pub@1.0.0"]}"#;
    fs::write(root.path().join("layer.json"), original).unwrap();
    let output = run(root.path(), &["pub"]);
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success());
    assert!(error.starts_with("Error: Could not remove 'pub'."));
    assert!(error.contains("source/layer.json"));
    assert!(error.contains("lowercase"));
    assert!(error.contains("exact stored dependency references"));
    assert_eq!(
        fs::read_to_string(root.path().join("layer.json")).unwrap(),
        original
    );
    assert!(run(root.path(), &["./source"]).status.success());
}

#[test]
fn self_source_reports_only_final_destination_findings() {
    let root = tempfile::tempdir().unwrap();
    fs::write(
        root.path().join("layer.json"),
        json!({"name":"app","dependencies":["./"],"answers":{"./":42}}).to_string(),
    )
    .unwrap();
    let output = run(root.path(), &["app"]);
    assert!(output.status.success(), "{:?}", output.stderr);
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    assert_eq!(saved(root.path()), json!({"name":"app"}));
}
