use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn run(directory: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hydragen"))
        .current_dir(fs::canonicalize(directory).unwrap())
        .args(arguments)
        .env("CI", "true")
        .output()
        .unwrap()
}

#[test]
fn nested_current_loading_uses_one_layer_root_context_and_the_selected_filename() {
    let root = tempfile::tempdir().unwrap();
    let nested = root.path().join("src/deep");
    fs::create_dir_all(&nested).unwrap();
    fs::write(root.path().join("layer.yaml"), "[").unwrap();
    for arguments in [vec!["add", "./source"], vec!["remove", "./source"]] {
        let output = run(&nested, &arguments);
        assert!(!output.status.success());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            error.contains("Could not decode yaml layer manifest 'layer.yaml'."),
            "{error}"
        );
        assert_eq!(
            error.matches("Paths are relative to layer root").count(),
            1,
            "{error}"
        );
        assert!(!error.contains(&root.path().join("layer.yaml").display().to_string()));
        assert!(error.contains("No files were changed."));
    }
}

#[test]
fn absolute_supplied_references_are_not_shortened_with_their_filesystem_locations() {
    let root = tempfile::tempdir().unwrap();
    let nested = root.path().join("src");
    let source = root.path().join("source");
    fs::create_dir_all(&nested).unwrap();
    fs::create_dir(&source).unwrap();
    fs::write(
        root.path().join("layer.yaml"),
        "name: app\nhydragen: =0.1.0\n",
    )
    .unwrap();
    fs::write(source.join("layer.yaml"), "name: app\nhydragen: =0.1.0\n").unwrap();
    let absolute = fs::canonicalize(&source).unwrap();
    let absolute = absolute.to_str().unwrap();
    let output = run(&nested, &["add", absolute]);
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success());
    assert!(error.contains(&format!("Source '{absolute}'")), "{error}");
    assert!(error.contains("Current layer path: ."), "{error}");
    assert!(error.contains("Requested source path: source"), "{error}");
    assert_eq!(error.matches("Paths are relative to layer root").count(), 1);
    assert_eq!(
        fs::read_to_string(root.path().join("layer.yaml")).unwrap(),
        "name: app\nhydragen: =0.1.0\n"
    );
}

#[test]
fn answer_file_locations_use_layer_context_but_input_still_uses_the_invocation_base() {
    let root = tempfile::tempdir().unwrap();
    let nested = root.path().join("src");
    let source = root.path().join("source");
    fs::create_dir_all(&nested).unwrap();
    fs::create_dir(&source).unwrap();
    fs::write(
        root.path().join("layer.yaml"),
        "name: app\nhydragen: =0.1.0\n",
    )
    .unwrap();
    fs::write(
        source.join("layer.yaml"),
        "name: source\nhydragen: =0.1.0\n",
    )
    .unwrap();
    fs::write(nested.join("answers.json"), "[").unwrap();
    let output = run(&nested, &["add", "./source", "--answers", "answers.json"]);
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success());
    assert!(
        error.contains(&format!(
            "Could not decode strict-JSON answer file '{}'.",
            Path::new("src").join("answers.json").display()
        )),
        "{error}"
    );
    assert_eq!(error.matches("Paths are relative to layer root").count(), 1);
    assert_eq!(
        fs::read_to_string(nested.join("answers.json")).unwrap(),
        "["
    );
}

#[test]
fn a_missing_layer_does_not_invent_a_layer_root() {
    let root = tempfile::tempdir().unwrap();
    let output = run(root.path(), &["add", "./absent"]);
    assert!(!output.status.success());
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("No layer manifest found in this directory or its parents."));
    assert!(!error.contains("Paths are relative"));
}

#[test]
fn nested_exact_removal_with_no_valid_destination_name_attributes_its_silent_success() {
    use serde_json::json;
    for invalid_name in [None, Some(json!(false))] {
        let root = tempfile::tempdir().unwrap();
        let nested = root.path().join("src/deep");
        fs::create_dir_all(&nested).unwrap();
        let mut document = json!({
            "hydragen": "=0.1.0",
            "author": 42,
            "dependencies": ["./absent"],
            "answers": {
                "./absent": {"obsolete": false},
                "legacy": {"private": "keep"}
            },
            "extra": {"keep": [null, true]}
        });
        if let Some(name) = invalid_name {
            document["name"] = name;
        }
        let path = root.path().join("layer.json");
        fs::write(&path, document.to_string()).unwrap();
        let output = run(&nested, &["remove", "./absent"]);
        assert!(output.status.success(), "{:?}", output.stderr);
        assert!(output.stderr.is_empty(), "{:?}", output.stderr);
        let layer_root = fs::canonicalize(root.path()).unwrap();
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            format!(
                "Removed ./absent from layer manifest 'layer.json'.\n\n  Layer root: {}\n",
                hydragen::diagnostic_text::display(layer_root.display()),
            ),
        );
        let mut expected = document;
        expected.as_object_mut().unwrap().remove("dependencies");
        expected["answers"]
            .as_object_mut()
            .unwrap()
            .remove("./absent");
        let saved: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(saved, expected);
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 2);
    }
}
