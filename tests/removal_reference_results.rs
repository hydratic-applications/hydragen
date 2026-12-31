use std::fs;
use std::path::Path;
use std::process::Command;

use hydragen::removal::{apply_remove, prepare_remove};
use serde_json::{Value, json};

fn write(directory: &Path, document: Value) {
    fs::create_dir_all(directory).unwrap();
    fs::write(directory.join("layer.json"), document.to_string()).unwrap();
}

fn completion(directory: &Path, requests: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_hydragen"))
        .current_dir(directory)
        .arg("remove")
        .args(requests)
        .env("CI", "true")
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output);
    assert!(output.stderr.is_empty(), "{:?}", output);
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn both_selectors_report_stored_local_spelling_without_compiling_questions() {
    for selector in ["./shared folder/../shared folder", "rules"] {
        let root = tempfile::tempdir().unwrap();
        write(
            &root.path().join("shared folder"),
            json!({"hydragen":"=0.1.0", "name":"rules", "author":false,
                "dependencies":["./unavailable"],
                "questions":{"broken":{"$ref":"https://unavailable.invalid/schema"}}}),
        );
        let original = json!({"hydragen":"=0.1.0", "name":"app",
            "dependencies":["./shared folder/../shared folder"],
            "answers":{"./shared folder/../shared folder":{"old":false}},
            "extra":[null,0,false]});
        write(root.path(), original);
        assert_eq!(
            completion(root.path(), &[selector]),
            "Removed ./shared folder/../shared folder (rules) from app.\n"
        );
        let actual: Value =
            serde_json::from_str(&fs::read_to_string(root.path().join("layer.json")).unwrap())
                .unwrap();
        assert_eq!(
            actual,
            json!({"hydragen":"=0.1.0", "name":"app","extra":[null,0,false]})
        );
    }
}

#[test]
fn unusable_optional_sources_fall_back_without_changing_selection_or_candidate() {
    for case in [
        "missing",
        "malformed",
        "nonregular",
        "invalid-name",
        "no-name",
        "root",
    ] {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        fs::create_dir(&source).unwrap();
        match case {
            "missing" => {}
            "malformed" => fs::write(source.join("layer.json"), "{").unwrap(),
            "nonregular" => fs::create_dir(source.join("layer.json")).unwrap(),
            "invalid-name" => write(&source, json!({"hydragen":"=0.1.0", "name":"INVALID"})),
            "no-name" => write(&source, json!({"author":"Someone"})),
            "root" => write(&source, json!([])),
            _ => unreachable!(),
        }
        let original = json!({"hydragen":"=0.1.0", "name":"app","dependencies":["./source","./unselected-unusable"],
            "answers":{"./source":{"old":false},"legacy":{"keep":null}}});
        write(root.path(), original.clone());
        let plan = prepare_remove(root.path(), &["./source".into()]).unwrap();
        assert!(plan.selected()[0].name.is_none());
        assert!(plan.selected()[0].display_name.is_none());
        assert_eq!(plan.discoveries().len(), 1);
        assert!(plan.cleanup_limitations().is_empty());
        assert_eq!(
            fs::read_to_string(root.path().join("layer.json")).unwrap(),
            original.to_string()
        );
        assert_eq!(
            completion(root.path(), &["./source"]),
            "Removed ./source from app.\n"
        );
        let actual: Value =
            serde_json::from_str(&fs::read_to_string(root.path().join("layer.json")).unwrap())
                .unwrap();
        assert_eq!(
            actual,
            json!({"hydragen":"=0.1.0", "name":"app","dependencies":["./unselected-unusable"],
            "answers":{"legacy":{"keep":null}}})
        );
    }
}

#[test]
fn display_only_duplicate_discovery_is_silent_and_source_symlink_is_supported() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    write(&source, json!({"hydragen":"=0.1.0", "name":"ignored"}));
    fs::write(source.join("layer.yaml"), "name: rules\nhydragen: =0.1.0\n").unwrap();
    write(
        root.path(),
        json!({"hydragen":"=0.1.0", "name":"app","dependencies":["./source","./missing"]}),
    );
    let plan = prepare_remove(root.path(), &["./source".into()]).unwrap();
    assert_eq!(plan.discoveries().len(), 1);
    assert!(plan.selected()[0].name.is_none());
    assert_eq!(plan.selected()[0].display_name.as_deref(), Some("rules"));
    assert_eq!(
        completion(root.path(), &["./source"]),
        "Removed ./source (rules) from app.\n"
    );

    #[cfg(unix)]
    {
        fs::remove_file(source.join("layer.yaml")).unwrap();
        fs::remove_file(source.join("layer.json")).unwrap();
        fs::write(
            root.path().join("source-data.json"),
            r#"{"hydragen":"=0.1.0","name":"linked"}"#,
        )
        .unwrap();
        std::os::unix::fs::symlink("../source-data.json", source.join("layer.json")).unwrap();
        write(
            root.path(),
            json!({"hydragen":"=0.1.0", "name":"app","dependencies":["./source"]}),
        );
        assert_eq!(
            completion(root.path(), &["./source"]),
            "Removed ./source (linked) from app.\n"
        );
    }
}

#[test]
fn published_selectors_keep_full_version_and_batch_dedup_keeps_first_request_order() {
    for selector in ["@team/rules", "@team/rules@1.2.3-beta.1+build.2"] {
        let root = tempfile::tempdir().unwrap();
        write(
            root.path(),
            json!({"hydragen":"=0.1.0", "name":"app","dependencies":["@team/rules@1.2.3-beta.1+build.2"]}),
        );
        assert_eq!(
            completion(root.path(), &[selector]),
            "Removed @team/rules@1.2.3-beta.1+build.2 from app.\n"
        );
    }
    let root = tempfile::tempdir().unwrap();
    write(
        &root.path().join("source"),
        json!({"hydragen":"=0.1.0", "name":"rules"}),
    );
    write(
        root.path(),
        json!({"hydragen":"=0.1.0", "name":"app",
        "dependencies":["./source","@team/pub@2.0.0","./source","INVALID"]}),
    );
    assert_eq!(
        completion(
            root.path(),
            &["@team/pub@2.0.0", "./source", "INVALID", "./source"]
        ),
        "Removed layers from app.\n\nRemoved (3):\n  @team/pub@2.0.0\n  ./source (rules)\n  INVALID\n"
    );
}

#[test]
fn available_hostile_path_is_escaped_once_and_display_does_not_enter_apply_proof() {
    let root = tempfile::tempdir().unwrap();
    let reference = if cfg!(windows) {
        "./raw\u{202e} folder"
    } else {
        "./raw\x1b[2J\n\t\u{202e} folder"
    };
    write(
        &root.path().join(&reference[2..]),
        json!({"hydragen":"=0.1.0", "name":"rules"}),
    );
    let original = json!({"hydragen":"=0.1.0", "name":"app","dependencies":[reference]});
    write(root.path(), original.clone());
    let plan = prepare_remove(root.path(), &[reference.into()]).unwrap();
    let expected = plan.expected_document().clone();
    assert!(plan.selected()[0].name.is_none());
    assert_eq!(plan.selected()[0].reference, reference);
    assert_eq!(plan.selected()[0].display_name.as_deref(), Some("rules"));
    // Removal application uses the frozen declaration/ownership facts even after
    // the source disappears; it must not refresh completion evidence.
    fs::remove_file(root.path().join(&reference[2..]).join("layer.json")).unwrap();
    apply_remove(&plan).unwrap();
    let actual: Value =
        serde_json::from_str(&fs::read_to_string(root.path().join("layer.json")).unwrap()).unwrap();
    assert_eq!(actual, expected);
    write(
        &root.path().join(&reference[2..]),
        json!({"hydragen":"=0.1.0", "name":"rules"}),
    );
    write(root.path(), original);
    let safe = hydragen::diagnostic_text::display(reference).to_string();
    assert_eq!(
        completion(root.path(), &[reference]),
        format!("Removed {safe} (rules) from app.\n")
    );
}
