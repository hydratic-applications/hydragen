use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant, SystemTime};

use hydragen::LayerManifestFormat;
use serde_json::{Value, json};

mod diagnostic_assert_support;
mod diagnostic_body_support;
#[cfg(unix)]
mod diagnostic_style_support;
#[cfg(unix)]
#[allow(dead_code)]
mod question_pty_support;

struct Fixture {
    root: tempfile::TempDir,
    app: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        fs::create_dir(&app).unwrap();
        fs::write(
            app.join("layer.json"),
            r#"{"name":"app","hydragen":"=0.1.0"}"#,
        )
        .unwrap();
        fs::write(app.join("keep.txt"), "untouched user content\n").unwrap();
        Self { root, app }
    }

    // Writes exactly the supplied document, including intentional omissions.
    fn source(&self, directory: &str, format: LayerManifestFormat, document: &Value) -> PathBuf {
        let directory = self.root.path().join(directory);
        fs::create_dir_all(&directory).unwrap();
        let text = match format {
            LayerManifestFormat::Yaml | LayerManifestFormat::Yml => {
                serde_saphyr::to_string(document).unwrap()
            }
            LayerManifestFormat::Toml => toml::to_string_pretty(document).unwrap(),
            LayerManifestFormat::Json | LayerManifestFormat::Jsonc => {
                serde_json::to_string(document).unwrap()
            }
        };
        let path = directory.join(format.filename());
        fs::write(&path, text).unwrap();
        path
    }

    fn run(&self, arguments: &[&str]) -> Output {
        // Files outside the fixture tree avoid both pipe backpressure and false
        // positives in the no-staging/no-mutation snapshot.
        let stdout = tempfile::NamedTempFile::new().unwrap();
        let stderr = tempfile::NamedTempFile::new().unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_hydragen"));
        command
            .current_dir(&self.app)
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(stdout.reopen().unwrap())
            .stderr(stderr.reopen().unwrap());
        for key in ["CI", "NO_COLOR", "CLICOLOR", "FORCE_COLOR"] {
            command.env_remove(key);
        }
        command
            .env("TERM", "xterm-256color")
            .env("CLICOLOR_FORCE", "1");
        let mut child = Running(command.spawn().unwrap());
        let deadline = Instant::now() + Duration::from_secs(10);
        let status = loop {
            if let Some(status) = child.0.try_wait().unwrap() {
                break status;
            }
            assert!(
                Instant::now() < deadline,
                "compatibility check waited for input"
            );
            std::thread::sleep(Duration::from_millis(10));
        };
        Output {
            status,
            stdout: fs::read(stdout.path()).unwrap(),
            stderr: fs::read(stderr.path()).unwrap(),
        }
    }
}

struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Entry {
    path: PathBuf,
    bytes: Option<Vec<u8>>,
    modified: SystemTime,
    #[cfg(unix)]
    inode: u64,
    #[cfg(unix)]
    mode: u32,
}

fn snapshot(directory: &Path) -> Vec<Entry> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        let metadata = fs::metadata(&path).unwrap();
        if metadata.is_dir() {
            entries.extend(snapshot(&path));
        }
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;
        entries.push(Entry {
            bytes: metadata.is_file().then(|| fs::read(&path).unwrap()),
            modified: metadata.modified().unwrap(),
            #[cfg(unix)]
            inode: metadata.ino(),
            #[cfg(unix)]
            mode: metadata.mode(),
            path,
        });
    }
    entries.sort_by(|left, right| left.path.cmp(&right.path));
    entries
}

fn refusal(output: &Output) -> String {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let text = String::from_utf8(output.stderr.clone()).unwrap();
    assert!(!text.contains(['\x1b', '✕', '▲', '┌', '│', '└']), "{text}");
    assert_eq!(text.matches("No files were changed.").count(), 1, "{text}");
    for absent in [
        "Added ",
        "No changes needed",
        "Formatted layer manifest",
        "Initialise a layer",
        "Add rules to app",
        "hydragen init",
        "--force",
        "--ignore",
    ] {
        assert!(!text.contains(absent), "{text}");
    }
    text
}

fn contains_prose(text: &str, expected: &str) -> bool {
    // Only authored prose is compared across wrapping. File paths, source
    // identities, raw declaration values, and layout have separate assertions.
    diagnostic_assert_support::contains(
        text,
        expected,
        &["hydragen", "=VERSION", ">=LOWER <UPPER", "0.1.0", "=99.0.0"],
    )
}

#[test]
fn missing_type_syntax_bounds_and_mismatch_are_distinct_in_every_format_without_writes() {
    for format in LayerManifestFormat::ALL {
        for (declaration, headline, correction) in [
            (
                None,
                "Missing required 'hydragen' declaration.",
                "review and test supported Hydragen versions",
            ),
            (
                Some(json!(null)),
                "must be a string",
                "'hydragen' is required",
            ),
            (
                Some(json!(42)),
                "must be a string",
                "'hydragen' is required",
            ),
            (
                Some(json!("^1.2.3")),
                "Invalid 'hydragen' declaration.",
                "Use '=VERSION'",
            ),
            (
                Some(json!("")),
                "Invalid 'hydragen' declaration.",
                "Use '=VERSION'",
            ),
            (
                Some(json!(">=2.0.0 <1.0.0")),
                "range is empty or reversed",
                "lower release bound below",
            ),
            (
                Some(json!(">=1.0.0 <1.0.0")),
                "range is empty or reversed",
                "lower release bound below",
            ),
            (
                Some(json!("=99.0.0")),
                "does not declare support for Hydragen 0.1.0",
                "Use a Hydragen release allowed",
            ),
        ] {
            // TOML has no null value; exercise null in every format that can
            // represent it, and the numeric wrong-type case in all five.
            if format == LayerManifestFormat::Toml && declaration == Some(Value::Null) {
                continue;
            }
            let fixture = Fixture::new();
            let mut document = json!({"name":"rules"});
            if let Some(value) = declaration {
                document["hydragen"] = value;
            }
            fixture.source("rules", format, &document);
            let before = snapshot(fixture.root.path());
            let output = fixture.run(&["add", "../rules"]);
            let text = refusal(&output);
            diagnostic_body_support::assert_compact(&text);
            assert!(
                contains_prose(&text, headline),
                "{format}: {document}: {text}"
            );
            assert!(contains_prose(&text, correction), "{text}");
            assert!(
                text.contains(
                    &Path::new("../rules")
                        .join(format.filename())
                        .display()
                        .to_string()
                ),
                "{text}"
            );
            assert!(text.contains("rules"), "{text}");
            if document["hydragen"] == "=99.0.0" {
                assert!(
                    text.contains("Supported Hydragen versions: =99.0.0"),
                    "{text}"
                );
                assert!(!text.contains("proven incompatible"), "{text}");
            } else {
                assert!(!text.contains("does not declare support"), "{text}");
            }
            assert_eq!(snapshot(fixture.root.path()), before);
        }
    }
}

#[test]
fn former_key_only_and_invalid_new_declarations_refuse_without_cli_mutation_in_every_format() {
    for format in LayerManifestFormat::ALL {
        for current in [true, false] {
            for (declaration, headline) in [
                (None, "Missing required 'hydragen' declaration."),
                (
                    Some(json!(false)),
                    "The 'hydragen' declaration must be a string.",
                ),
                (Some(json!("^0.1.0")), "Invalid 'hydragen' declaration."),
            ] {
                let fixture = Fixture::new();
                fixture.source(
                    "rules",
                    LayerManifestFormat::Json,
                    &json!({
                        "name":"rules", "hydragen":"=0.1.0",
                        "questions":{"q":{"title":"Must not ask the old-key question","type":"boolean"}}
                    }),
                );
                if current {
                    fs::remove_file(fixture.app.join("layer.json")).unwrap();
                }
                let mut document = json!({
                    "name":if current {"app"} else {"rules"}, "compatibility":"=0.1.0",
                    "questions":{"q":{"$ref":"must-not-compile.json"}}
                });
                if let Some(value) = declaration {
                    document["hydragen"] = value;
                }
                let path = fixture.source(if current { "app" } else { "rules" }, format, &document);
                if !current && format != LayerManifestFormat::Json {
                    fs::remove_file(fixture.root.path().join("rules/layer.json")).unwrap();
                }
                let before = snapshot(fixture.root.path());
                let text = refusal(&fixture.run(&["add", "../rules"]));
                diagnostic_body_support::assert_compact(&text);
                assert!(
                    contains_prose(&text, headline),
                    "{format}: current={current}: {text}"
                );
                assert!(text.contains(format.filename()), "{text}");
                for absent in ["Must not ask", "must-not-compile", "Could not resolve", "◆"] {
                    assert!(!text.contains(absent), "{text}");
                }
                assert!(path.is_file());
                assert_eq!(snapshot(fixture.root.path()), before);
            }
        }
    }
}

#[test]
fn unsupported_content_is_gated_before_invalid_names_authors_dependencies_and_question_compilation()
{
    for name in [Some(json!("rules")), Some(json!("Invalid-Name")), None] {
        let fixture = Fixture::new();
        let mut document = json!({
            "hydragen":"=99.0.0", "author":42,
            "dependencies":["bare-name"],
            "questions":{"q":{"type":42,"$ref":"unavailable.json"}}
        });
        if let Some(name) = name {
            document["name"] = name;
        }
        fixture.source("rules", LayerManifestFormat::Json, &document);
        let before = snapshot(fixture.root.path());
        let text = refusal(&fixture.run(&["add", "../rules"]));
        assert!(
            contains_prose(&text, "does not declare support for Hydragen 0.1.0"),
            "{text}"
        );
        assert!(
            text.contains(
                &Path::new("../rules")
                    .join("layer.json")
                    .display()
                    .to_string()
            ),
            "{text}"
        );
        if document["name"] == "rules" {
            assert!(text.contains("Layer 'rules'"), "{text}");
        } else {
            assert!(
                contains_prose(&text, "The layer does not declare support"),
                "{text}"
            );
            assert!(!text.contains("Invalid-Name"), "{text}");
        }
        for absent in [
            "Invalid layer manifest",
            "Question",
            "/author",
            "/dependencies",
            "unavailable.json",
        ] {
            assert!(!text.contains(absent), "{text}");
        }
        assert_eq!(snapshot(fixture.root.path()), before);
    }
}

#[test]
fn current_compatibility_failures_precede_unrelated_content_and_source_resolution() {
    for (declaration, headline) in [
        (None, "Missing required 'hydragen' declaration."),
        (Some(json!("^1.2.3")), "Invalid 'hydragen' declaration."),
        (Some(json!(">=2.0.0 <1.0.0")), "range is empty or reversed"),
        (
            Some(json!("=99.0.0")),
            "does not declare support for Hydragen 0.1.0",
        ),
    ] {
        let fixture = Fixture::new();
        let mut document = json!({
            "name":"app", "author":null, "questions":{"q":{"$ref":"future-question.json"}}
        });
        if let Some(declaration) = declaration {
            document["hydragen"] = declaration;
        }
        let path = fixture.source("app", LayerManifestFormat::Json, &document);
        let before = snapshot(fixture.root.path());
        let text = refusal(&fixture.run(&["add", "../missing"]));
        diagnostic_body_support::assert_compact(&text);
        assert!(contains_prose(&text, headline), "{text}");
        assert!(text.contains("Layer manifest: layer.json"), "{text}");
        assert!(path.is_file());
        for absent in [
            "Could not resolve",
            "Source '../missing'",
            "/author",
            "future-question",
        ] {
            assert!(!text.contains(absent), "{text}");
        }
        assert_eq!(snapshot(fixture.root.path()), before);
    }
}

#[test]
fn existing_and_requested_compatibility_failures_join_ordered_mixed_source_diagnostics() {
    let fixture = Fixture::new();
    fixture.source(
        "app",
        LayerManifestFormat::Json,
        &json!({
            "name":"app", "hydragen":"=0.1.0", "dependencies":["../stored"]
        }),
    );
    fixture.source(
        "stored",
        LayerManifestFormat::Yaml,
        &json!({"name":"stored"}),
    );
    fixture.source(
        "bad",
        LayerManifestFormat::Json,
        &json!({"name":"bad","hydragen":"^1.2.3"}),
    );
    fixture.source(
        "good",
        LayerManifestFormat::Json,
        &json!({"name":"good","hydragen":"=0.1.0"}),
    );
    fixture.source(
        "unsupported",
        LayerManifestFormat::Json,
        &json!({"name":"unsupported","hydragen":"=99.0.0"}),
    );
    let before = snapshot(fixture.root.path());
    let text = refusal(&fixture.run(&["add", "../bad", "../good", "../unsupported", "../missing"]));
    diagnostic_body_support::assert_compact(&text);
    let existing = text.find("Existing dependency '../stored'").unwrap();
    let malformed = text.find("Source '../bad'").unwrap();
    let unsupported = text.find("Source '../unsupported'").unwrap();
    let missing = text.find("Source '../missing'").unwrap();
    assert!(
        existing < malformed && malformed < unsupported && unsupported < missing,
        "{text}"
    );
    assert!(
        text.contains("Dependency checks failed (4 errors)."),
        "{text}"
    );
    assert!(
        text.contains(
            &Path::new("../stored")
                .join("layer.yaml")
                .display()
                .to_string()
        ),
        "{text}"
    );
    assert!(
        text.contains(&Path::new("../bad").join("layer.json").display().to_string()),
        "{text}"
    );
    assert!(
        text.contains(
            &Path::new("../unsupported")
                .join("layer.json")
                .display()
                .to_string()
        ),
        "{text}"
    );
    assert!(
        text.contains("Supported Hydragen versions: =99.0.0"),
        "{text}"
    );
    assert!(!text.contains("Source '../good'"), "{text}");
    assert_eq!(snapshot(fixture.root.path()), before);
}

#[test]
fn duplicate_warnings_precede_current_or_requested_mismatch_without_lower_or_ancestor_fallback() {
    for current in [true, false] {
        let fixture = Fixture::new();
        fixture.source(
            "rules",
            LayerManifestFormat::Json,
            &json!({"name":"rules","hydragen":"=0.1.0"}),
        );
        fixture.source(
            "",
            LayerManifestFormat::Yaml,
            &json!({"name":"parent","hydragen":"=0.1.0"}),
        );
        let directory = if current { "app" } else { "rules" };
        fixture.source(
            directory,
            LayerManifestFormat::Yaml,
            &json!({"name":directory,"hydragen":"=99.0.0"}),
        );
        let before = snapshot(fixture.root.path());
        let text = refusal(&fixture.run(&["add", "../rules", "../rules"]));
        assert_eq!(text.matches("Warning:").count(), 1, "{text}");
        assert!(
            text.find("Warning:").unwrap() < text.find("Error:").unwrap(),
            "{text}"
        );
        assert!(
            text.contains("layer.yaml") && text.contains("layer.json"),
            "{text}"
        );
        assert!(
            contains_prose(&text, "does not declare support for Hydragen 0.1.0"),
            "{text}"
        );
        assert_eq!(snapshot(fixture.root.path()), before);
    }
}

#[test]
fn semantic_repeats_and_answer_only_updates_cannot_bypass_current_or_existing_source_support() {
    for current in [true, false] {
        for answers in [None, Some(r#"{"rules":{"q":false}}"#)] {
            let fixture = Fixture::new();
            fixture.source(
                "app",
                LayerManifestFormat::Json,
                &json!({
                    "name":"app", "hydragen":if current {"=99.0.0"} else {"=0.1.0"},
                    "dependencies":["../rules"]
                }),
            );
            fixture.source(
                "rules",
                LayerManifestFormat::Json,
                &json!({
                    "name":"rules", "hydragen":if current {"=0.1.0"} else {"=99.0.0"},
                    "questions":{"q":{"type":"boolean"}}
                }),
            );
            let before = snapshot(fixture.root.path());
            let mut arguments = vec!["add", "../rules"];
            if let Some(answers) = answers {
                arguments.extend(["--answers", answers]);
            }
            let text = refusal(&fixture.run(&arguments));
            assert!(
                contains_prose(&text, "does not declare support for Hydragen 0.1.0"),
                "{text}"
            );
            assert_eq!(snapshot(fixture.root.path()), before);
        }
    }
}

#[test]
fn unsupported_questionless_and_fully_answered_repeats_refuse_before_noop_or_formatting() {
    for current in [true, false] {
        for fully_answered in [false, true] {
            for formatting_only in [false, true] {
                let fixture = Fixture::new();
                let declaration = if current { "=99.0.0" } else { "=0.1.0" };
                let mut destination = json!({
                    "name":"app", "hydragen":declaration, "dependencies":["../rules"]
                });
                let mut source = json!({
                    "name":"rules", "hydragen":if current {"=0.1.0"} else {"=99.0.0"}
                });
                if fully_answered {
                    source["questions"] = json!({"q":{"type":"boolean"}});
                    destination["answers"] = json!({"../rules":{"q":false}});
                }
                fixture.source("rules", LayerManifestFormat::Json, &source);

                // These inputs need neither dependencies nor answers inserted.
                // Only the noncanonical variant would need a formatting update.
                let answers = if fully_answered {
                    ",\n  \"answers\": {\n    \"../rules\": {\n      \"q\": false\n    }\n  }"
                } else {
                    ""
                };
                let canonical = format!(
                    "{{\n  \"name\": \"app\",\n  \"hydragen\": \"{declaration}\",\n  \"dependencies\": [\n    \"../rules\"\n  ]{answers}\n}}\n"
                );
                let original = if formatting_only {
                    destination.to_string()
                } else {
                    canonical.clone()
                };
                assert_eq!(
                    serde_json::from_str::<Value>(&original).unwrap(),
                    destination
                );
                assert_eq!(original != canonical, formatting_only);
                fs::write(fixture.app.join("layer.json"), &original).unwrap();

                let before = snapshot(fixture.root.path());
                let text = refusal(&fixture.run(&["add", "../rules"]));
                diagnostic_body_support::assert_compact(&text);
                assert!(
                    text.contains(&format!(
                        "Layer '{}' does not declare support for Hydragen 0.1.0.",
                        if current { "app" } else { "rules" }
                    )),
                    "current={current}, fully_answered={fully_answered}, formatting_only={formatting_only}: {text}"
                );
                assert!(
                    text.contains("Supported Hydragen versions: =99.0.0"),
                    "{text}"
                );
                assert!(!text.contains("Missing answer"), "{text}");
                assert!(!text.contains("Recorded"), "{text}");
                assert_eq!(snapshot(fixture.root.path()), before);
            }
        }
    }
}

#[test]
fn compatible_formatting_keeps_requirement_spelling_and_direct_only_scope_then_becomes_a_noop() {
    let fixture = Fixture::new();
    let declaration = ">=0.0.0   <1.0.0";
    let expected = json!({
        "name":"app", "hydragen":declaration, "dependencies":["../rules"],
        "compatibility":"=99.0.0",
        "custom":{"hydragen":false,"compatibility":["literal",7]},
        "questions":{"own":{"const":{"hydragen":42,"compatibility":true}}}
    });
    let destination = fixture.source("app", LayerManifestFormat::Json, &expected);
    let source = fixture.source(
        "rules",
        LayerManifestFormat::Json,
        &json!({
            "name":"rules", "hydragen":"=0.1.0+source.7",
            "dependencies":["../absent-transitive", "published@1.2.3"]
        }),
    );
    let source_before = fs::read(&source).unwrap();
    let output = fixture.run(&["add", "../rules"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"Formatted layer manifest for app.\n");
    assert!(output.stderr.is_empty(), "{output:?}");
    let document: Value = serde_json::from_slice(&fs::read(&destination).unwrap()).unwrap();
    assert_eq!(document["hydragen"], declaration);
    assert_eq!(document, expected);
    assert_eq!(fs::read(source).unwrap(), source_before);
    let before = snapshot(fixture.root.path());
    let output = fixture.run(&["add", "../rules"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        output.stdout,
        b"No changes needed: ../rules (rules) is already a dependency of app.\n"
    );
    assert!(output.stderr.is_empty());
    assert_eq!(snapshot(fixture.root.path()), before);
}

#[cfg(unix)]
#[test]
fn compatibility_diagnostics_escape_native_source_paths_and_malformed_declarations() {
    for declaration in ["=99.0.0", "^1.2.3\x1b[2J\n\u{202e}"] {
        let fixture = Fixture::new();
        let directory = "rules\x1b[2J\n\u{202e}";
        let reference = format!("../{directory}");
        fixture.source(
            directory,
            LayerManifestFormat::Json,
            &json!({"name":"rules","hydragen":declaration}),
        );
        let before = snapshot(fixture.root.path());
        let text = refusal(&fixture.run(&["add", &reference]));
        diagnostic_body_support::assert_compact(&text);
        let shown =
            hydragen::diagnostic_text::display(&format!("{reference}/layer.json")).to_string();
        assert!(text.contains(&shown), "{text}");
        assert!(!text.contains(['\x1b', '\u{202e}']), "{text:?}");
        if declaration == "=99.0.0" {
            assert!(
                text.contains("Supported Hydragen versions: =99.0.0"),
                "{text}"
            );
        } else {
            assert!(text.contains("Invalid 'hydragen' declaration."), "{text}");
            assert!(text.contains("/hydragen"), "{text}");
        }
        assert_eq!(snapshot(fixture.root.path()), before);
    }
}

#[test]
fn help_version_and_usage_exit_before_compatibility_or_duplicate_discovery() {
    let fixture = Fixture::new();
    fixture.source(
        "app",
        LayerManifestFormat::Yaml,
        &json!({"name":"app","hydragen":"=99.0.0"}),
    );
    let before = snapshot(fixture.root.path());
    for (arguments, status) in [
        (vec!["--help"], 0),
        (vec!["--version"], 0),
        (vec!["init", "--help"], 0),
        (vec!["add", "--help"], 0),
        (vec!["add"], 2),
        (vec!["add", "../rules", "--force"], 2),
        (vec!["init", "--compatibility", "=0.1.0"], 2),
        (vec!["init", "--hydragen", "=0.1.0"], 2),
    ] {
        let output = fixture.run(&arguments);
        assert_eq!(output.status.code(), Some(status), "{output:?}");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!text.contains("does not declare support"), "{text}");
        assert!(!text.contains("Warning:"), "{text}");
        if status == 0 {
            assert!(output.stderr.is_empty());
        } else {
            assert!(output.stdout.is_empty());
        }
        assert_eq!(snapshot(fixture.root.path()), before);
    }
}

#[cfg(unix)]
#[test]
fn former_key_does_not_enable_guided_questions_when_hydragen_is_missing_or_invalid() {
    use question_pty_support::{Session, Settings, plain};
    for current in [true, false] {
        for (declaration, headline) in [
            (None, "Missing required 'hydragen' declaration."),
            (
                Some(json!(false)),
                "The 'hydragen' declaration must be a string.",
            ),
        ] {
            let fixture = Fixture::new();
            fixture.source(
                "rules",
                LayerManifestFormat::Json,
                &json!({
                    "name":"rules", "hydragen":"=0.1.0",
                    "questions":{"q":{"title":"Must not ask the old-key question","type":"boolean"}}
                }),
            );
            let mut document = json!({
                "name":if current {"app"} else {"rules"}, "compatibility":"=0.1.0",
                "questions":{"q":{"title":"Must not ask the old-key question","type":"boolean"}}
            });
            if let Some(value) = declaration {
                document["hydragen"] = value;
            }
            fixture.source(
                if current { "app" } else { "rules" },
                LayerManifestFormat::Json,
                &document,
            );
            let before = snapshot(fixture.root.path());
            let mut session = Session::spawn(
                &fixture.app,
                &["add", "../rules"],
                Settings {
                    no_color: true,
                    require_terminals: true,
                    ..Settings::default()
                },
            );
            assert_eq!(session.finish().exit_code(), 1);
            assert!(session.stdout.is_empty());
            let text = plain(&session.stderr);
            assert!(text.starts_with("\nError:"), "{text}");
            assert!(!session.stderr.contains(&b'\x1b'));
            assert!(contains_prose(&text, headline), "{text}");
            assert_eq!(text.matches("No files were changed.").count(), 1, "{text}");
            for absent in [
                "Must not ask",
                "Add rules to app",
                "◆",
                "┌",
                "└",
                "Warning:",
            ] {
                assert!(!text.contains(absent), "{text}");
            }
            diagnostic_body_support::assert_compact(&text);
            assert_eq!(snapshot(fixture.root.path()), before);
        }
    }
}

#[cfg(unix)]
#[test]
fn eligible_split_stream_terminals_refuse_mismatch_without_prompts_in_styled_and_no_color_modes() {
    use question_pty_support::{Session, Settings, plain};
    for current in [true, false] {
        for no_color in [false, true] {
            for narrow in [false, true] {
                let fixture = Fixture::new();
                fixture.source(
                    "app",
                    LayerManifestFormat::Json,
                    &json!({
                        "name":"app", "hydragen":if current {"=99.0.0"} else {"=0.1.0"}
                    }),
                );
                fixture.source(
                    "rules",
                    LayerManifestFormat::Json,
                    &json!({
                        "name":"rules", "hydragen":if current {"=0.1.0"} else {"=99.0.0"},
                        "questions":{"q":{"title":"Must not ask this question","type":"string"}}
                    }),
                );
                let before = snapshot(fixture.root.path());
                let mut session = Session::spawn(
                    &fixture.app,
                    &["add", "../rules"],
                    Settings {
                        no_color,
                        narrow,
                        require_terminals: true,
                        ..Settings::default()
                    },
                );
                assert_eq!(session.finish().exit_code(), 1);
                assert!(session.stdout.is_empty(), "{:?}", session.stdout);
                let text = plain(&session.stderr);
                assert!(
                    text.starts_with('\n') && !text.starts_with("\n\n"),
                    "exactly one terminal opening gap: {text:?}"
                );
                assert!(
                    contains_prose(&text, "does not declare support for Hydragen 0.1.0"),
                    "{text}"
                );
                assert!(
                    text.contains("Supported Hydragen versions: =99.0.0"),
                    "{text}"
                );
                let selected = if current {
                    PathBuf::from("layer.json")
                } else {
                    Path::new("../rules").join("layer.json")
                };
                assert!(text.contains(&selected.display().to_string()), "{text}");
                assert_eq!(text.matches("No files were changed.").count(), 1, "{text}");
                for absent in [
                    "Must not ask",
                    "Add rules to app",
                    "◆",
                    "┌",
                    "└",
                    "Warning:",
                ] {
                    assert!(!text.contains(absent), "{text}");
                }
                let raw = String::from_utf8_lossy(&session.stderr);
                assert_eq!(raw.contains('\x1b'), !no_color, "{raw}");
                assert_eq!(text.starts_with("\n✕ Error:"), !no_color, "{text}");
                if no_color {
                    assert!(text.starts_with("\nError:"), "{text}");
                }
                if !no_color {
                    assert!(raw.lines().nth(1).unwrap().contains("\x1b[31m"), "{raw}");
                }
                diagnostic_style_support::assert_compact_roles(&raw, !no_color);
                diagnostic_body_support::assert_compact(&text);
                assert_eq!(snapshot(fixture.root.path()), before);
                session.evidence(&format!(
                    "compatibility-mismatch-current-{current}-plain-{no_color}-narrow-{narrow}"
                ));
            }
        }
    }
}
