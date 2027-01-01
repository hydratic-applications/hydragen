use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use hydragen::LayerManifestFormat;
use serde_json::json;
mod diagnostic_assert_support;

fn run(directory: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hydragen"))
        .current_dir(directory)
        .args(arguments)
        .env("CI", "true")
        .env("FORCE_COLOR", "1")
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn success(output: &Output, expected: &str) {
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(text(&output.stdout), expected);
    assert!(output.stderr.is_empty(), "{}", text(&output.stderr));
    assert!(!output.stdout.contains(&0x1b));
}

fn snapshot(root: &Path, exclude: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn visit(root: &Path, path: &Path, exclude: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            if path == exclude {
                continue;
            }
            if path.is_dir() {
                files.insert(path.strip_prefix(root).unwrap().to_owned(), Vec::new());
                visit(root, &path, exclude, files);
            } else {
                files.insert(
                    path.strip_prefix(root).unwrap().to_owned(),
                    fs::read(path).unwrap(),
                );
            }
        }
    }
    let mut files = BTreeMap::new();
    visit(root, root, exclude, &mut files);
    files
}

#[test]
fn all_five_formats_batch_cleanup_preserves_every_other_file_and_readd_has_no_old_answers() {
    for format in LayerManifestFormat::ALL {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        let source = root.path().join("source");
        let other = root.path().join("other");
        let nested = app.join("nested/work");
        fs::create_dir_all(&nested).unwrap();
        fs::create_dir_all(app.join(".git/objects")).unwrap();
        fs::create_dir(&source).unwrap();
        fs::create_dir(&other).unwrap();
        fs::write(app.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        fs::write(
            app.join(".git/config"),
            "[core]\nrepositoryformatversion = 0\n",
        )
        .unwrap();
        fs::write(app.join("own.txt"), "own content\n").unwrap();
        fs::write(nested.join("inherited.txt"), "workspace content\n").unwrap();
        fs::write(app.join("inherited.txt.patch"), "a contribution\n").unwrap();
        fs::write(source.join("content.txt"), "shared content\n").unwrap();
        fs::write(
            source.join("layer.json"),
            r#"{"hydragen":"=0.0.1","name":"rules","questions":{"q":{"type":"string"}}}"#,
        )
        .unwrap();
        fs::write(other.join("layer.yaml"), "name: other\nhydragen: =0.0.1\n").unwrap();
        let document = json!({
            "hydragen":"=0.0.1", "name":"app",
            "author":{"name":"Team","extra":false},
            "dependencies":["../source","../other","@team/pub@1.2.3"],
            "answers":{"../source":{"q":"old","obsolete":{"nested":[false,0]}},
                "../other":{"keep":true}, "@team/pub":{}},
            "questions":{"own":{"type":"boolean","default":false}},
            "extra":{"preserve":["literal",false]}
        });
        let path = app.join(format.filename());
        let encoded = hydragen::layer_manifest::encode_document(&document, format).unwrap();
        fs::write(&path, encoded).unwrap();
        let before = snapshot(root.path(), &path);
        success(
            &run(&nested, &["remove", "@team/pub", "rules", "../source"]),
            "Removed layers from app.\n\nRemoved (2):\n  @team/pub@1.2.3\n  ../source (rules)\n",
        );
        let loaded = hydragen::discover(&app).unwrap().load().unwrap();
        let mut expected = document.clone();
        expected["dependencies"] = json!(["../other"]);
        expected["answers"] = json!({"../other":{"keep":true}});
        assert_eq!(loaded.document, expected, "{format}");
        assert_eq!(snapshot(root.path(), &path), before, "{format}");
        let after_remove = fs::read(&path).unwrap();
        let missing = run(&app, &["add", "../source", "--non-interactive"]);
        assert!(!missing.status.success());
        assert!(text(&missing.stderr).contains("q"));
        assert_eq!(fs::read(&path).unwrap(), after_remove);
        success(
            &run(
                &app,
                &[
                    "add",
                    "../source",
                    "--answers",
                    r#"{"../source":{"q":"new"}}"#,
                ],
            ),
            "Added ../source (rules) to app.\n",
        );
        let readded = hydragen::discover(&app).unwrap().load().unwrap();
        assert_eq!(readded.document["answers"]["../source"], json!({"q":"new"}));
        assert_eq!(snapshot(root.path(), &path), before);
        success(
            &run(
                &app,
                &["--non-interactive", "remove", "../source", "../source"],
            ),
            "Removed ../source (rules) from app.\n",
        );
    }
}

#[test]
fn mixed_unknown_batch_and_repeated_later_removal_leave_original_bytes_unformatted() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("layer.yaml");
    let original = "# preserve on failure\nhydragen: =0.0.1\nname: app\ndependencies: [rules@1.0.0, other@2.0.0]\n";
    fs::write(&path, original).unwrap();
    let output = run(root.path(), &["remove", "rules", "unknown", "other@3.0.0"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let error = text(&output.stderr);
    assert!(
        error.contains("Removal could not complete (2 errors)"),
        "{error}"
    );
    assert!(error.find("'unknown'").unwrap() < error.find("'other@3.0.0'").unwrap());
    assert!(diagnostic_assert_support::contains(
        &error,
        "copy an entry from dependencies in 'layer.yaml'",
        &["dependencies", "layer.yaml"]
    ));
    assert_eq!(error.matches("No files were changed.").count(), 1);
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    success(
        &run(root.path(), &["remove", "rules"]),
        "Removed rules@1.0.0 from app.\n",
    );
    let updated = fs::read(&path).unwrap();
    let output = run(root.path(), &["remove", "rules"]);
    assert!(!output.status.success());
    assert_eq!(fs::read(&path).unwrap(), updated);
}

#[test]
fn exact_selection_ignores_missing_sources_and_escapes_hostile_reference_feedback() {
    let root = tempfile::tempdir().unwrap();
    let hostile = "../raw\x1b[2J\n\t\u{202e}source";
    let path = root.path().join("layer.json");
    fs::write(
        &path,
        json!({"hydragen":"=0.0.1", "name":"app","dependencies":[hostile,"../absent"],
        "answers":{hostile:{"obsolete":null}}})
        .to_string(),
    )
    .unwrap();
    let safe = hydragen::diagnostic_text::display(hostile).to_string();
    success(
        &run(root.path(), &["remove", hostile]),
        &format!("Removed {safe} from app.\n"),
    );
    let saved = hydragen::discover(root.path()).unwrap().load().unwrap();
    assert_eq!(
        saved.document,
        json!({"hydragen":"=0.0.1", "name":"app","dependencies":["../absent"]})
    );
    success(
        &run(root.path(), &["remove", "../absent"]),
        "Removed ../absent from app.\n",
    );
    let output = run(root.path(), &["remove", hostile]);
    let error = text(&output.stderr);
    assert!(error.contains(&safe));
    assert!(!error.contains('\x1b'));
    assert!(!error.contains('\u{202e}'));
    assert!(diagnostic_assert_support::contains(
        &error,
        "copy an entry from dependencies in 'layer.json'",
        &["dependencies", "layer.json"]
    ));
}

#[test]
fn unavailable_name_lookup_reports_actual_causes_and_exact_recovery_not_add_advice() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("layer.json");
    let original =
        json!({"hydragen":"=0.0.1", "name":"app","dependencies":["./absent","./file","pub@1.0.0"]})
            .to_string();
    fs::write(&path, &original).unwrap();
    fs::write(root.path().join("file"), "not a directory").unwrap();
    let output = run(root.path(), &["remove", "pub"]);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let error = text(&output.stderr);
    for expected in [
        "./absent",
        "./file",
        "copying an entry from dependencies in 'layer.json'",
        "Cannot identify a direct dependency",
    ] {
        assert!(
            diagnostic_assert_support::contains(
                &error,
                expected,
                &["./absent", "./file", "dependencies", "layer.json"]
            ),
            "{error}"
        );
    }
    for wrong in [
        "hydragen init",
        "published additions",
        "--answers",
        "--name",
        "Choose an existing",
    ] {
        assert!(!error.contains(wrong), "{error}");
    }
    assert_eq!(fs::read_to_string(path).unwrap(), original);
}

#[test]
fn observed_duplicate_warnings_precede_errors_once_per_directory() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("source")).unwrap();
    fs::write(
        root.path().join("layer.yaml"),
        "name: app\nhydragen: =0.0.1\ndependencies: [./source, ./source/.]\n",
    )
    .unwrap();
    fs::write(root.path().join("layer.json"), "{}").unwrap();
    fs::write(
        root.path().join("source/layer.yaml"),
        "name: shared\nhydragen: =0.0.1\n",
    )
    .unwrap();
    fs::write(root.path().join("source/layer.json"), "{}").unwrap();
    let output = run(root.path(), &["remove", "shared"]);
    let error = text(&output.stderr);
    assert!(!output.status.success());
    assert_eq!(
        error.matches("Warning: Multiple layer manifests").count(),
        2,
        "{error}"
    );
    assert!(error.rfind("Warning:").unwrap() < error.find("Error:").unwrap());
    assert!(error.contains("matches multiple direct declarations"));
    assert!(error.contains("./source/."));
}

#[cfg(unix)]
#[test]
fn deleted_cwd_still_allows_remove_help_and_usage_before_current_directory_resolution() {
    use std::os::unix::process::CommandExt;
    for arguments in [
        vec!["remove"],
        vec!["remove", "--help"],
        vec!["help", "remove"],
        vec!["remove", "--force"],
    ] {
        let root = tempfile::tempdir().unwrap();
        let directory = root.path().join("gone");
        fs::create_dir(&directory).unwrap();
        let removed = directory.clone();
        let mut command = Command::new(env!("CARGO_BIN_EXE_hydragen"));
        command.current_dir(&directory).args(&arguments);
        // The child alone removes its already-selected empty working directory.
        unsafe {
            command.pre_exec(move || fs::remove_dir(&removed));
        }
        let output = command.output().unwrap();
        let help = arguments.contains(&"--help");
        assert_eq!(output.status.code(), Some(if help { 0 } else { 2 }));
        let combined = format!("{}{}", text(&output.stdout), text(&output.stderr));
        assert!(!combined.contains("current directory"), "{combined}");
        if arguments.contains(&"help") {
            assert!(
                combined.contains("Unrecognized command 'help'"),
                "{combined}"
            );
            assert!(combined.contains("[ARGS]"), "{combined}");
        } else {
            assert!(combined.contains("hydragen remove"), "{combined}");
        }
    }
}
