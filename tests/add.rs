use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use hydragen::LayerManifestFormat;
use serde_json::json;

mod diagnostic_assert_support;
mod diagnostic_body_support;
#[cfg(unix)]
mod output_failure_support;

struct Fixture {
    _root: tempfile::TempDir,
    app: PathBuf,
}

#[test]
fn inline_answer_lists_use_conjunctions_and_oxford_commas_for_inline_and_file_input() {
    for (count, names) in [
        (1, "../tooling (tooling)"),
        (2, "../tooling (tooling) and ../rules (rules)"),
        (3, "../tooling (tooling), ../rules (rules), and ../ui (ui)"),
        (
            4,
            "../tooling (tooling), ../rules (rules), ../ui (ui), and ../docs (docs)",
        ),
    ] {
        for file in [false, true] {
            let fixture = Fixture::new();
            let layers = ["tooling", "rules", "ui", "docs"];
            let references = ["../tooling", "../rules", "../ui", "../docs"];
            let mut supplied = serde_json::Map::new();
            for name in &layers[..count] {
                question_source(&fixture, name, json!({"q": {"type": "boolean"}}));
                supplied.insert(format!("../{name}"), json!({"q": false}));
            }
            fixture.current(
                LayerManifestFormat::Json,
                &json!({
                    "name": "app", "hydragen": "=0.1.0",
                    "dependencies": &references[..count]
                })
                .to_string(),
            );
            let answers = serde_json::Value::Object(supplied);
            let inline = answers.to_string();
            let input = if file {
                fs::write(fixture.app.join("answers.json"), &inline).unwrap();
                "answers.json"
            } else {
                inline.as_str()
            };
            let mut args = vec!["add"];
            args.extend_from_slice(&references[..count]);
            args.push(references[0]); // Repeat does not create another list item.
            args.extend(["--answers", input]);
            let output = fixture.run(&args);
            assert!(output.status.success(), "{}", text(&output.stderr));
            assert!(output.stderr.is_empty());
            assert_eq!(
                text(&output.stdout),
                format!("Saved answers for {names} to app.\n")
            );
            let stored = hydragen::discover(&fixture.app)
                .unwrap()
                .load()
                .unwrap()
                .document;
            assert_eq!(stored["answers"], answers);
            assert_eq!(stored["dependencies"], json!(&references[..count]));
        }
    }
}

impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        fs::create_dir(&app).unwrap();
        Self { _root: root, app }
    }

    fn layer(&self, directory: &str, name: &str) -> PathBuf {
        let path = self._root.path().join(directory);
        fs::create_dir_all(&path).unwrap();
        fs::write(
            path.join("layer.yaml"),
            format!(
                "name: {}\nhydragen: =0.1.0\n",
                serde_json::to_string(name).unwrap()
            ),
        )
        .unwrap();
        path
    }

    fn current(&self, format: LayerManifestFormat, source: &str) -> PathBuf {
        let path = self.app.join(format.filename());
        fs::write(&path, source).unwrap();
        path
    }

    fn run(&self, arguments: &[&str]) -> Output {
        run(&self.app, arguments, &[])
    }
}

// File captures avoid pipe backpressure; the bound and Drop guard also make a
// prompt regression fail rather than leaving a child or the test runner blocked.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn run(directory: &Path, arguments: &[&str], environment: &[(&str, &str)]) -> Output {
    let arguments = arguments
        .iter()
        .map(std::ffi::OsStr::new)
        .collect::<Vec<_>>();
    run_os(directory, &arguments, environment)
}

fn run_os(
    directory: &Path,
    arguments: &[&std::ffi::OsStr],
    environment: &[(&str, &str)],
) -> Output {
    let stdout = tempfile::NamedTempFile::new().unwrap();
    let stderr = tempfile::NamedTempFile::new().unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_hydragen"));
    command
        .current_dir(fs::canonicalize(directory).unwrap())
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(stdout.reopen().unwrap())
        .stderr(stderr.reopen().unwrap());
    for key in [
        "CI",
        "NO_COLOR",
        "CLICOLOR",
        "CLICOLOR_FORCE",
        "FORCE_COLOR",
        "TERM",
    ] {
        command.env_remove(key);
    }
    command.envs(environment.iter().copied());
    let mut child = Running(command.spawn().unwrap());
    let status = wait(&mut child);
    Output {
        status,
        stdout: fs::read(stdout.path()).unwrap(),
        stderr: fs::read(stderr.path()).unwrap(),
    }
}

fn wait(child: &mut Running) -> std::process::ExitStatus {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(status) = child.0.try_wait().unwrap() {
            return status;
        }
        assert!(Instant::now() < deadline, "add child timed out");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn assert_plain(output: &Output) {
    for bytes in [&output.stdout, &output.stderr] {
        let message = text(bytes);
        for unwanted in ['\x1b', '✓', 'ℹ', '✕', '▲', '┌', '│', '└', '⠀'] {
            assert!(!message.contains(unwanted), "{message}");
        }
        assert!(
            !message.lines().any(|line| line.starts_with("Hydragen")),
            "unexpected product banner: {message}"
        );
    }
}

#[test]
fn actual_batch_edits_canonicalize_every_format_and_report_mixed_outcomes_once() {
    for format in LayerManifestFormat::ALL {
        let fixture = Fixture::new();
        fixture.layer("old", "old");
        fixture.layer("unrequested", "unrequested");
        fixture.layer("Shared Rules @team", "@example/shared-rules");
        fixture.layer("tooling", "tooling");
        let (source, expected_source) = match format {
            LayerManifestFormat::Yaml | LayerManifestFormat::Yml => (
                "# app metadata\nname: app\nhydragen: =0.1.0\ndependencies:\n  - ../old # keep dependency comment\n  - ../unrequested\n# keep custom attached\ncustom: {greeting: 'héllo', count: 7}\n",
                "name: app\nhydragen: =0.1.0\ndependencies:\n  - ../old\n  - ../unrequested\n  - ../Shared Rules @team\n  - ../tooling\ncustom:\n  count: 7\n  greeting: héllo\n",
            ),
            LayerManifestFormat::Toml => (
                "# app metadata\nname = 'app'\nhydragen = \"=0.1.0\"\ndependencies = [\n  '../old', # keep dependency comment\n  '../unrequested',\n]\n# keep custom attached\n[custom]\ngreeting = 'héllo'\ncount = 7\n",
                "name = \"app\"\nhydragen = \"=0.1.0\"\ndependencies = [\n    \"../old\",\n    \"../unrequested\",\n    \"../Shared Rules @team\",\n    \"../tooling\",\n]\n\n[custom]\ncount = 7\ngreeting = \"héllo\"\n",
            ),
            LayerManifestFormat::Json => (
                "{\n  \"name\": \"app\",\n  \"hydragen\": \"=0.1.0\",\n  \"dependencies\": [\"../old\", \"../unrequested\"],\n  \"custom\": {\"greeting\": \"héllo\", \"count\": 7}\n}\n",
                "{\n  \"name\": \"app\",\n  \"hydragen\": \"=0.1.0\",\n  \"dependencies\": [\n    \"../old\",\n    \"../unrequested\",\n    \"../Shared Rules @team\",\n    \"../tooling\"\n  ],\n  \"custom\": {\n    \"count\": 7,\n    \"greeting\": \"héllo\"\n  }\n}\n",
            ),
            LayerManifestFormat::Jsonc => (
                "{\n  // app metadata\n  \"name\": \"app\",\n  \"hydragen\": \"=0.1.0\",\n  \"dependencies\": [\"../old\", /* keep dependency comment */ \"../unrequested\",],\n  // keep custom attached\n  \"custom\": {\"greeting\": \"héllo\", \"count\": 7},\n}\n",
                "{\n  \"name\": \"app\",\n  \"hydragen\": \"=0.1.0\",\n  \"dependencies\": [\n    \"../old\",\n    \"../unrequested\",\n    \"../Shared Rules @team\",\n    \"../tooling\"\n  ],\n  \"custom\": {\n    \"count\": 7,\n    \"greeting\": \"héllo\"\n  }\n}\n",
            ),
        };
        let path = fixture.current(format, source);
        fs::write(fixture.app.join("content.txt"), "project content").unwrap();
        let output = fixture.run(&[
            "add",
            "../Shared Rules @team",
            "../old",
            "../tooling",
            "../Shared Rules @team",
            "../old",
        ]);
        assert!(output.status.success(), "{}", text(&output.stderr));
        assert_eq!(
            text(&output.stdout),
            "Dependencies updated for app.\n\nAdded (2)\n  ../Shared Rules @team (@example/shared-rules)\n  ../tooling (tooling)\n\nAlready present (1)\n  ../old (old)\n"
        );
        assert!(output.stderr.is_empty());
        assert_plain(&output);
        let edited = fs::read_to_string(path).unwrap();
        assert_eq!(edited, expected_source, "{format}");
        let loaded = hydragen::discover(&fixture.app).unwrap().load().unwrap();
        assert_eq!(
            loaded.document,
            json!({"name":"app", "hydragen":"=0.1.0", "dependencies":["../old","../unrequested","../Shared Rules @team","../tooling"], "custom":{"greeting":"héllo","count":7}})
        );
        assert_eq!(
            fs::read_to_string(fixture.app.join("content.txt")).unwrap(),
            "project content"
        );
        assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 2);
        assert_eq!(
            fs::read_to_string(fixture._root.path().join("tooling/layer.yaml")).unwrap(),
            "name: \"tooling\"\nhydragen: =0.1.0\n"
        );
    }
}

#[test]
fn single_results_cover_scoped_names_repeats_aliases_and_unrequested_declarations() {
    for (label, name, destination, requests, unrelated) in [
        ("single", "rules", "app", "single", false),
        (
            "scoped",
            "@example/shared-rules",
            "@example/project",
            "single",
            false,
        ),
        ("repeated", "rules", "app", "repeated", false),
        ("aliases", "rules", "app", "aliases", false),
        (
            "unrequested",
            "@example/shared-rules",
            "@example/project",
            "aliases",
            true,
        ),
    ] {
        let fixture = Fixture::new();
        let rules = fixture.layer("Shared Rules @team", name);
        fixture.layer("unrequested", "unrequested");
        let mut document = json!({"name": destination, "hydragen":"=0.1.0"});
        if unrelated {
            document["dependencies"] = json!(["../unrequested", "unrequested-published@1.2.3"]);
        }
        let path = fixture.current(LayerManifestFormat::Json, &document.to_string());
        let reference = "../Shared Rules @team/./";
        let mut arguments = vec!["add", reference];
        if requests == "repeated" {
            arguments.extend([reference, reference]);
        } else if requests == "aliases" {
            arguments.extend(["../Shared Rules @team", rules.to_str().unwrap(), reference]);
        }
        let output = fixture.run(&arguments);
        assert!(output.status.success(), "{label}: {}", text(&output.stderr));
        assert_eq!(
            text(&output.stdout),
            format!("Added {reference} ({name}) to {destination}.\n"),
            "{label}"
        );
        assert!(output.stderr.is_empty());
        assert_plain(&output);
        let mut expected = if unrelated {
            vec!["../unrequested", "unrequested-published@1.2.3"]
        } else {
            vec![]
        };
        expected.push(reference);
        document["dependencies"] = json!(expected);
        assert_eq!(
            hydragen::discover(&fixture.app)
                .unwrap()
                .load()
                .unwrap()
                .document,
            document
        );
        let original = fs::read(&path).unwrap();
        let before = fs::metadata(&path).unwrap();
        let output = fixture.run(&arguments);
        assert!(output.status.success(), "{label}: {}", text(&output.stderr));
        assert_eq!(
            text(&output.stdout),
            format!(
                "No changes needed: {reference} ({name}) is already a dependency of {destination}.\n"
            ),
            "{label}"
        );
        assert!(output.stderr.is_empty());
        assert_plain(&output);
        assert_eq!(fs::read(&path).unwrap(), original);
        assert_eq!(
            fs::metadata(&path).unwrap().modified().unwrap(),
            before.modified().unwrap()
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(fs::metadata(&path).unwrap().ino(), before.ino());
        }
        assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
        assert_eq!(
            fs::read_to_string(rules.join("layer.yaml")).unwrap(),
            format!(
                "name: {}\nhydragen: =0.1.0\n",
                serde_json::to_string(name).unwrap()
            )
        );
    }
}

#[test]
fn two_effective_results_keep_grouped_output_even_with_one_name_in_each_group() {
    for (existing, expected) in [
        (
            "[]",
            "Dependencies updated for app.\n\nAdded (2)\n  ../tooling (tooling)\n  ../rules (rules)\n",
        ),
        (
            "\n  - ../rules\n  - ../tooling\n  - ../unrequested",
            "No changes needed for app.\n\nAlready present (2)\n  ../tooling (tooling)\n  ../rules (rules)\n",
        ),
        (
            "[../rules, ../unrequested]",
            "Dependencies updated for app.\n\nAdded (1)\n  ../tooling (tooling)\n\nAlready present (1)\n  ../rules (rules)\n",
        ),
    ] {
        let fixture = Fixture::new();
        for name in ["rules", "tooling", "unrequested"] {
            fixture.layer(name, name);
        }
        fixture.current(
            LayerManifestFormat::Yaml,
            &format!(
                "name: app\nhydragen: =0.1.0\ndependencies:{}{existing}\n",
                if existing.starts_with('\n') { "" } else { " " }
            ),
        );
        let output = fixture.run(&["add", "../tooling", "../rules", "../tooling"]);
        assert!(output.status.success(), "{}", text(&output.stderr));
        assert_eq!(text(&output.stdout), expected);
        assert!(output.stderr.is_empty());
        assert_plain(&output);
        assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
    }
}

#[cfg(unix)]
#[test]
fn retained_labels_and_answer_keys_survive_aliases_controls_and_mixed_recording() {
    for existing in [false, true] {
        for multiple in [false, true] {
            let fixture = Fixture::new();
            let directory = "UI space\\literal\n\u{1b}[2J";
            let source = fixture.layer(directory, "design-system");
            fs::write(
                source.join("layer.yaml"),
                json!({"hydragen":"=0.1.0", "name":"design-system","questions":{"a":true,"b":true}}).to_string(),
            )
            .unwrap();
            let stored = format!("../{directory}/./");
            let alias = format!("../{directory}");
            let effective = if existing { &stored } else { &alias };
            let escaped = if existing {
                r"../UI space\literal\n\x1b[2J/./"
            } else {
                r"../UI space\literal\n\x1b[2J"
            };
            let label = format!("{escaped} (design-system)");
            let mut document = json!({"hydragen":"=0.1.0", "name":"app"});
            if existing {
                document["dependencies"] = json!([stored]);
            }
            let path = fixture.current(LayerManifestFormat::Json, &document.to_string());
            let mut input = json!({effective: {"a":false,"b":0}});
            let mut arguments = vec!["add", alias.as_str(), stored.as_str(), alias.as_str()];
            if multiple {
                let tooling = fixture.layer("tooling", "tools");
                fs::write(
                    tooling.join("layer.yaml"),
                    json!({"hydragen":"=0.1.0", "name":"tools","questions":{"q":true}}).to_string(),
                )
                .unwrap();
                input["../tooling/./"] = json!({"q":null});
                arguments.extend(["../tooling/./", "../tooling"]);
            }
            let supplied = input.to_string();
            arguments.extend(["--answers", &supplied]);
            let plan = hydragen::dependencies::prepare_add(
                &fixture.app,
                &arguments[1..arguments.len() - 2]
                    .iter()
                    .map(|argument| (*argument).to_owned())
                    .collect::<Vec<_>>(),
            )
            .unwrap();
            let questions = hydragen::questions::prepare_questions(&plan).unwrap();
            assert_eq!(questions.missing()[0].layer_name, "design-system");
            assert_eq!(questions.missing()[0].dependency.reference, *effective);
            assert_eq!(
                questions.missing()[0].answer_key.as_str(),
                effective.as_str()
            );
            let answers = questions
                .complete(&hydragen::questions::decode_inline_answers(&supplied).unwrap())
                .unwrap();
            assert_eq!(answers.answer_count(), if multiple { 3 } else { 2 });
            assert_eq!(
                answers.saved_layers(),
                if multiple {
                    vec!["design-system", "tools"]
                } else {
                    vec!["design-system"]
                }
            );
            let output = fixture.run(&arguments);
            assert!(output.status.success(), "{}", text(&output.stderr));
            assert!(output.stderr.is_empty());
            let expected = match (existing, multiple) {
                (false, false) => {
                    format!("Added {label} to app.\n")
                }
                (true, false) => format!("Saved answers for {label} to app.\n"),
                (false, true) => format!(
                    "Dependencies updated for app.\n\nAdded (2)\n  {label}\n  ../tooling/./ (tools)\n"
                ),
                (true, true) => format!(
                    "Dependencies updated for app.\n\nAdded (1)\n  ../tooling/./ (tools)\n\nAlready present (1)\n  {label}\n"
                ),
            };
            assert_eq!(text(&output.stdout), expected);
            assert_plain(&output);
            let loaded = hydragen::discover(&fixture.app).unwrap().load().unwrap();
            assert_eq!(loaded.document["dependencies"][0], *effective);
            assert_eq!(
                loaded.document["answers"][effective],
                json!({"a":false,"b":0})
            );
            assert!(loaded.document["answers"].get("design-system").is_none());
            if multiple {
                assert_eq!(
                    loaded.document["answers"]["../tooling/./"],
                    json!({"q":null})
                );
            }
            let original = fs::read(&path).unwrap();
            let repeat = fixture.run(&["add", alias.as_str(), stored.as_str(), "--answers", "{}"]);
            assert!(repeat.status.success(), "{}", text(&repeat.stderr));
            assert_eq!(
                text(&repeat.stdout),
                format!("No changes needed: {label} is already a dependency of app.\n")
            );
            assert!(repeat.stderr.is_empty());
            assert_eq!(fs::read(&path).unwrap(), original);
        }
    }
}

#[test]
fn questionless_unknown_id_uses_retained_dependency_but_unknown_key_remains_key_only() {
    let fixture = Fixture::new();
    fixture.layer("shared-ui", "design-system");
    let original = r#"{"hydragen":"=0.1.0","name":"app","dependencies":["../shared-ui/./"]}"#;
    let path = fixture.current(LayerManifestFormat::Json, original);
    let output = fixture.run(&[
        "add",
        "../shared-ui",
        "--answers",
        r#"{"../shared-ui/./":{"unknown":1},"unrequested":{}}"#,
    ]);
    let error = assert_answer_refusal(&output, &path, original.as_bytes());
    assert!(
        error.contains("layer '../shared-ui/./ (design-system)', question 'unknown'"),
        "{error}"
    );
    assert!(error.contains("answer key 'unrequested'"), "{error}");
    assert!(!error.contains("unrequested ("), "{error}");
    assert!(
        error.contains("Inline --answers: /..~1shared-ui~1.~1/unknown"),
        "{error}"
    );
    assert!(!error.contains("Add ../shared-ui"), "{error}");
}

#[test]
fn absent_and_empty_arrays_are_editable_in_every_format() {
    for format in LayerManifestFormat::ALL {
        for empty in [false, true] {
            let fixture = Fixture::new();
            fixture.layer("rules", "rules");
            let mut document = json!({"name":"app", "hydragen":"=0.1.0", "custom":{"keep":true}});
            if empty {
                document["dependencies"] = json!([]);
            }
            let source = match format {
                LayerManifestFormat::Yaml | LayerManifestFormat::Yml => {
                    format!(
                        "name: app\nhydragen: =0.1.0\n{}custom: {{keep: true}}\n",
                        if empty { "dependencies: []\n" } else { "" }
                    )
                }
                LayerManifestFormat::Toml => format!(
                    "name = 'app'\nhydragen = \"=0.1.0\"\n{}[custom]\nkeep = true\n",
                    if empty { "dependencies = []\n" } else { "" }
                ),
                _ => serde_json::to_string_pretty(&document).unwrap(),
            };
            fixture.current(format, &source);
            let output = fixture.run(&["add", "../rules", "../rules"]);
            assert!(output.status.success(), "{}", text(&output.stderr));
            assert!(!text(&output.stdout).contains("Already present"));
            assert_eq!(text(&output.stdout), "Added ../rules (rules) to app.\n");
            document["dependencies"] = json!(["../rules"]);
            assert_eq!(
                hydragen::discover(&fixture.app)
                    .unwrap()
                    .load()
                    .unwrap()
                    .document,
                document
            );
            assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
        }
    }
}

#[test]
fn formatting_only_expands_alias_values_then_canonical_repeat_keeps_inode_and_mtime() {
    let fixture = Fixture::new();
    let rules = fixture.layer("rules", "rules");
    fixture.layer("other", "other");
    let source = "name: app\nhydragen: =0.1.0\ndependencies: &deps [../rules, ../other] # keep\ncustom: *deps\n";
    let path = fixture.current(LayerManifestFormat::Yaml, source);
    let before = fs::metadata(&path).unwrap();
    let absolute = rules.to_str().unwrap();
    let output = fixture.run(&["add", absolute, "../rules", absolute]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(text(&output.stdout), "Formatted layer manifest for app.\n");
    let canonical = "name: app\nhydragen: =0.1.0\ndependencies:\n  - ../rules\n  - ../other\ncustom:\n  - ../rules\n  - ../other\n";
    assert_eq!(fs::read_to_string(&path).unwrap(), canonical);
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert_ne!(fs::metadata(&path).unwrap().ino(), before.ino());
    }
    let before = fs::metadata(&path).unwrap();
    let output = fixture.run(&["add", absolute, "../rules", absolute]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        "No changes needed: ../rules (rules) is already a dependency of app.\n"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), canonical);
    assert_eq!(
        fs::metadata(&path).unwrap().modified().unwrap(),
        before.modified().unwrap()
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert_eq!(fs::metadata(&path).unwrap().ino(), before.ino());
    }
    assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
}

#[test]
fn nested_invocation_crosses_git_boundary_but_uses_layer_directory_as_base() {
    let fixture = Fixture::new();
    fixture.layer("rules", "rules");
    fixture.current(LayerManifestFormat::Yaml, "name: app\nhydragen: =0.1.0\n");
    let nested = fixture.app.join("src/deep");
    fs::create_dir_all(nested.join(".git")).unwrap();
    let output = run(&nested, &["--non-interactive", "add", "../rules"], &[]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(
        hydragen::discover(&fixture.app)
            .unwrap()
            .load()
            .unwrap()
            .document["dependencies"],
        json!(["../rules"])
    );
    let output = run(&nested, &["add", "../rules", "--non-interactive"], &[]);
    assert!(output.status.success());
    assert!(text(&output.stdout).contains("No changes needed"));
    assert_eq!(fs::read_dir(nested).unwrap().count(), 1);
}

#[test]
fn independent_failures_are_grouped_in_source_order_with_base_and_no_partial_update() {
    let fixture = Fixture::new();
    fixture.layer("valid", "valid");
    let invalid = fixture.layer("invalid", "invalid");
    fs::write(invalid.join("layer.yaml"), "name: [\nhydragen: =0.1.0\n").unwrap();
    let original = "name: app\nhydragen: =0.1.0\n";
    let path = fixture.current(LayerManifestFormat::Yaml, original);
    let selected_base = fixture.app.canonicalize().unwrap();
    // Unix cwd reporting may resolve a temporary-directory symlink. Use that
    // canonical spelling there; keep Windows' supplied spelling so extended
    // canonical prefixes still exercise relative-base context.
    let invocation = if cfg!(windows) {
        fixture.app.clone()
    } else {
        selected_base.clone()
    };
    let output = run(
        &invocation,
        &[
            "add",
            "../valid",
            "../missing",
            "../invalid",
            "bare-name",
            "shared@1.2.0",
        ],
        &[],
    );
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let error = text(&output.stderr);
    assert!(
        error.starts_with("Error: Dependency checks failed (4 errors).\n"),
        "{error}"
    );
    let mut previous = 0;
    for phrase in [
        "Source '../missing'",
        "Source '../invalid'",
        "Source 'bare-name'",
        "Source 'shared@1.2.0'",
    ] {
        let index = error
            .find(phrase)
            .unwrap_or_else(|| panic!("{phrase}: {error}"));
        assert!(index > previous);
        previous = index;
    }
    diagnostic_body_support::assert_verification(
        &error,
        4,
        &[
            "Source '../missing'",
            "Source '../invalid'",
            "Source 'bare-name'",
            "Source 'shared@1.2.0'",
        ],
    );
    // The diagnostic compares the CLI's actual current directory with its base.
    // Unix getcwd resolves temporary-directory aliases such as /var -> /private/var.
    // Windows canonical paths can carry an extended prefix unlike current_dir.
    assert_eq!(
        error.contains("Paths are relative"),
        cfg!(windows) && fixture.app != fixture.app.canonicalize().unwrap(),
        "{error}"
    );
    assert!(
        !error.contains(&invalid.display().to_string()),
        "known selection should use supplied spelling: {error}"
    );
    assert!(error.contains("./ or ../"));
    assert!(error.contains("Adding published layers is not supported yet"));
    assert!(error.contains("No files were changed"));
    assert!(!error.contains("--name"));
    assert_eq!(error.matches("Error:").count(), 1);
    assert_eq!(fs::read_to_string(path).unwrap(), original);
    assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
    assert_plain(&output);
}

#[test]
fn existing_failures_and_conflicts_identify_their_sources_without_upgrade_advice() {
    for existing in ["../missing", "rules@1.2.0"] {
        let fixture = Fixture::new();
        fixture.layer("rules", "rules");
        fixture.layer("conflict", "app");
        let original = format!("name: app\nhydragen: =0.1.0\ndependencies: ['{existing}']\n");
        let path = fixture.current(LayerManifestFormat::Yaml, &original);
        let output = fixture.run(&["add", "../rules", "../conflict"]);
        assert!(!output.status.success());
        let error = text(&output.stderr);
        assert!(
            error.contains(&format!("Existing dependency '{existing}'")),
            "{error}"
        );
        assert!(error.contains("Source '../conflict'"));
        assert!(error.contains("Conflicting source: Current layer"));
        assert!(error.contains("Current layer path:"));
        assert!(error.contains("Requested source path:"));
        if existing == "../missing" {
            assert!(
                error.find("Existing dependency '../missing'").unwrap()
                    < error.find("Source '../conflict'").unwrap()
            );
        } else {
            assert!(error.contains("existing declarations are not replaced"));
        }
        assert!(!error.contains("hydragen upgrade"));
        assert_eq!(fs::read_to_string(path).unwrap(), original);
    }
}

#[test]
fn discovery_warnings_are_once_per_directory_before_selected_failure_without_fallback() {
    let fixture = Fixture::new();
    fixture.current(LayerManifestFormat::Yaml, "name: app\nhydragen: =0.1.0\n");
    fixture.current(
        LayerManifestFormat::Json,
        "{\"name\":\"ignored-current\",\"hydragen\":\"=0.1.0\"}",
    );
    let rules = fixture.layer("rules", "rules");
    fs::write(
        rules.join("layer.json"),
        "{\"name\":\"ignored\",\"hydragen\":\"=0.1.0\"}",
    )
    .unwrap();
    for malformed in [false, true] {
        fs::write(
            rules.join("layer.yaml"),
            if malformed {
                "["
            } else {
                "name: rules\nhydragen: =0.1.0\n"
            },
        )
        .unwrap();
        let output = fixture.run(&["add", "../rules", rules.to_str().unwrap(), "../rules"]);
        assert_eq!(output.status.success(), !malformed);
        let error = text(&output.stderr);
        assert_eq!(
            error.matches("Warning: Multiple layer manifests").count(),
            2,
            "{error}"
        );
        assert_eq!(
            diagnostic_assert_support::prose(&error, &["layer.yaml", "layer.json"])
                .matches("layer.yaml and layer.json.")
                .count(),
            2
        );
        assert!(error.contains("layer.yaml takes priority"));
        if malformed {
            assert!(error.rfind("Warning:").unwrap() < error.find("Error:").unwrap());
            assert!(output.stdout.is_empty());
            diagnostic_body_support::assert_verification(
                &error[error.find("Error:").unwrap()..],
                4,
                &[
                    "Existing dependency '../rules'",
                    "Source '../rules' (argument 1)",
                    &format!("Source '{}'", rules.display()),
                    "Source '../rules' (argument 3)",
                ],
            );
        }
        assert!(!text(&output.stdout).contains("ignored"));
    }
}

#[test]
fn nearest_occupied_selection_is_not_skipped_for_valid_parent_or_lower_priority() {
    for occupied_directory in [false, true] {
        let fixture = Fixture::new();
        let parent = fixture.current(LayerManifestFormat::Yaml, "name: app\nhydragen: =0.1.0\n");
        let nested = fixture.app.join("nested");
        fs::create_dir(&nested).unwrap();
        fs::write(
            nested.join("layer.json"),
            "{\"name\":\"valid-lower\",\"hydragen\":\"=0.1.0\"}",
        )
        .unwrap();
        if occupied_directory {
            fs::create_dir(nested.join("layer.yaml")).unwrap();
        } else {
            fs::write(nested.join("layer.yaml"), "[").unwrap();
        }
        let output = run(&nested, &["add", "../missing"], &[]);
        assert!(!output.status.success());
        let error = text(&output.stderr);
        assert!(error.contains("'layer.yaml'"), "{error}");
        assert!(
            !error.contains("Paths are relative"),
            "the occupied nested layer is itself the base"
        );
        assert!(
            !error.contains("source argument"),
            "prerequisite must fail alone: {error}"
        );
        assert_eq!(error.matches("Warning:").count(), 1);
        assert_eq!(
            fs::read_to_string(parent).unwrap(),
            "name: app\nhydragen: =0.1.0\n"
        );
    }
}

#[test]
fn clap_help_version_and_usage_do_not_discover_or_prompt_even_with_duplicates() {
    let fixture = Fixture::new();
    fixture.current(LayerManifestFormat::Yaml, "[");
    fixture.current(LayerManifestFormat::Json, "{}");
    for arguments in [
        vec!["add", "--help"],
        vec!["--help"],
        vec!["--version"],
        vec!["add"],
        vec!["add", "--path", "../rules"],
    ] {
        let output = fixture.run(&arguments);
        assert_eq!(
            output.status.success(),
            arguments
                .iter()
                .any(|arg| ["--help", "--version"].contains(arg))
        );
        assert!(!text(&output.stderr).contains("Warning:"));
        assert!(!text(&output.stderr).contains("Could not add dependencies"));
        assert_plain(&output);
    }
    assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 2);
}

#[test]
fn captured_output_stays_plain_even_with_force_and_interaction_controls() {
    for environment in [
        vec![("CI", "1"), ("CLICOLOR_FORCE", "1")],
        vec![("CI", "false"), ("FORCE_COLOR", "1")],
        vec![("TERM", "dumb"), ("CLICOLOR_FORCE", "1")],
        vec![("NO_COLOR", "1"), ("CLICOLOR_FORCE", "1")],
    ] {
        let fixture = Fixture::new();
        fixture.layer("rules", "rules");
        fixture.current(LayerManifestFormat::Yaml, "name: app\nhydragen: =0.1.0\n");
        let output = run(
            &fixture.app,
            &["add", "../rules", "--non-interactive"],
            &environment,
        );
        assert!(output.status.success());
        assert_plain(&output);
        assert_eq!(text(&output.stdout), "Added ../rules (rules) to app.\n");
        assert!(output.stderr.is_empty());
        let output = run(
            &fixture.app,
            &["--non-interactive", "add", "../rules", "../rules"],
            &environment,
        );
        assert!(output.status.success());
        assert_plain(&output);
        assert_eq!(
            text(&output.stdout),
            "No changes needed: ../rules (rules) is already a dependency of app.\n"
        );
        assert!(output.stderr.is_empty());
        let output = run(&fixture.app, &["add", "../missing"], &environment);
        assert!(!output.status.success());
        assert_plain(&output);
    }
}

#[test]
fn canonical_update_expands_shared_alias_without_changing_its_other_value() {
    let fixture = Fixture::new();
    fixture.layer("rules", "rules");
    fixture.layer("new", "new");
    let original = "name: app\nhydragen: =0.1.0\ndependencies: &deps [../rules]\ncustom: *deps\n";
    let path = fixture.current(LayerManifestFormat::Yaml, original);
    let output = fixture.run(&["add", "../new"]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert!(output.stderr.is_empty());
    assert_eq!(text(&output.stdout), "Added ../new (new) to app.\n");
    assert_eq!(
        fs::read_to_string(path).unwrap(),
        "name: app\nhydragen: =0.1.0\ndependencies:\n  - ../rules\n  - ../new\ncustom:\n  - ../rules\n"
    );
    assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
}

#[test]
fn shared_transitive_warnings_are_deduplicated_before_ordered_incomplete_failures() {
    let fixture = Fixture::new();
    let original = "name: app\nhydragen: =0.1.0\n";
    let path = fixture.current(LayerManifestFormat::Yaml, original);
    for name in ["b", "c"] {
        let directory = fixture.layer(name, name);
        fs::write(directory.join("layer.yaml"),
            format!("name: {name}\nhydragen: =0.1.0\ndependencies: [../d]\nquestions: {{q: {{type: string}}}}\n")).unwrap();
    }
    let d = fixture.layer("d", "d");
    fs::write(
        d.join("layer.yaml"),
        "name: d\nhydragen: =0.1.0\ndependencies: [../missing]\n",
    )
    .unwrap();
    fs::write(d.join("layer.json"), "{}").unwrap();
    let output = fixture.run(&["add", "../b", "../c"]);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let error = text(&output.stderr);
    assert_eq!(error.matches("Warning:").count(), 1, "{error}");
    assert!(error.find("Warning:").unwrap() < error.find("Error:").unwrap());
    assert!(error.find("Source '../b'").unwrap() < error.find("Source '../c'").unwrap());
    assert_eq!(error.matches("No files were changed.").count(), 1);
    assert!(!error.contains("Add ../b (b) and ../c (c) to app"));
    assert_eq!(fs::read_to_string(path).unwrap(), original);
    assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
}

#[test]
fn invalid_layer_names_are_content_errors_without_init_flag_guidance() {
    for current in [false, true] {
        let fixture = Fixture::new();
        fixture.layer("rules", if current { "rules" } else { "Invalid-Name" });
        let original = if current {
            "name: Invalid-Name\nhydragen: =0.1.0\n"
        } else {
            "name: app\nhydragen: =0.1.0\n"
        };
        let path = fixture.current(LayerManifestFormat::Yaml, original);
        let output = fixture.run(&["add", "../rules"]);
        assert!(!output.status.success());
        let error = text(&output.stderr);
        assert!(
            error.contains("Metadata field 'name' is invalid"),
            "{error}"
        );
        assert!(error.contains("lowercase"));
        assert!(!error.contains("--name"));
        assert!(!error.contains("non-blank"));
        assert_eq!(fs::read_to_string(path).unwrap(), original);
        assert!(output.stdout.is_empty());
    }
}

#[cfg(unix)]
#[test]
fn warning_delivery_is_best_effort_and_cannot_turn_completed_add_into_failure() {
    for delivery in [
        output_failure_support::Delivery::BrokenPipe,
        output_failure_support::Delivery::LiveReader,
    ] {
        let fixture = Fixture::new();
        let rules = fixture.layer("rules", "rules");
        let dependency_before = fs::read(rules.join("layer.yaml")).unwrap();
        fs::write(rules.join("layer.json"), "{}").unwrap();
        fixture.current(LayerManifestFormat::Yaml, "name: app\nhydragen: =0.1.0\n");
        fs::write(fixture.app.join("keep.txt"), "unrelated content").unwrap();
        let capture = output_failure_support::run(
            &fixture.app,
            &["add", "../rules"],
            output_failure_support::Stream::Stderr,
            delivery,
        )
        .unwrap();
        assert_eq!(
            capture.output.status.code(),
            Some(0),
            "{:?}",
            capture.output
        );
        assert_eq!(capture.output.stdout, b"Added ../rules (rules) to app.\n");
        assert!(capture.output.stderr.is_empty());
        if matches!(delivery, output_failure_support::Delivery::BrokenPipe) {
            assert!(capture.consumed.is_empty());
        } else {
            let warning = text(&capture.consumed);
            assert_eq!(warning.matches("Warning:").count(), 1, "{warning}");
            assert!(warning.contains("layer.yaml takes priority"), "{warning}");
            assert!(
                warning.contains("Layer manifests are not merged"),
                "{warning}"
            );
        }
        assert_eq!(
            hydragen::discover(&fixture.app)
                .unwrap()
                .load()
                .unwrap()
                .document["dependencies"],
            json!(["../rules"])
        );
        assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 2);
        assert_eq!(
            fs::read_to_string(fixture.app.join("keep.txt")).unwrap(),
            "unrelated content"
        );
        assert_eq!(
            fs::read_to_string(fixture.app.join("layer.yaml")).unwrap(),
            "name: app\nhydragen: =0.1.0\ndependencies:\n  - ../rules\n"
        );
        assert_eq!(
            fs::read(rules.join("layer.yaml")).unwrap(),
            dependency_before
        );
        assert_eq!(fs::read_to_string(rules.join("layer.json")).unwrap(), "{}");
    }
}

#[cfg(unix)]
#[test]
fn symlinked_current_is_refused_but_dependency_links_and_directory_aliases_are_readable() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new();
    let external = fixture._root.path().join("external.yaml");
    fs::write(&external, "name: app\nhydragen: =0.1.0\n").unwrap();
    symlink(&external, fixture.app.join("layer.yaml")).unwrap();
    let output = fixture.run(&["add", "../rules"]);
    assert!(!output.status.success());
    assert!(text(&output.stderr).contains("symlinked current layer manifest"));
    assert!(
        fs::symlink_metadata(fixture.app.join("layer.yaml"))
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(
        fs::read_to_string(&external).unwrap(),
        "name: app\nhydragen: =0.1.0\n"
    );
    fs::remove_file(fixture.app.join("layer.yaml")).unwrap();
    fixture.current(LayerManifestFormat::Yaml, "name: app\nhydragen: =0.1.0\n");
    let rules = fixture.layer("rules", "rules");
    let source = fixture._root.path().join("rules-source.yaml");
    fs::rename(rules.join("layer.yaml"), &source).unwrap();
    symlink(&source, rules.join("layer.yaml")).unwrap();
    fs::write(rules.join("layer.json"), "{}").unwrap();
    symlink(&rules, fixture._root.path().join("rules-link")).unwrap();
    let output = fixture.run(&["add", "../rules-link", "../rules"]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        "Added ../rules-link (rules) to app.\n"
    );
    assert_eq!(text(&output.stderr).matches("Warning:").count(), 1);
    assert_eq!(
        hydragen::discover(&fixture.app)
            .unwrap()
            .load()
            .unwrap()
            .document["dependencies"],
        json!(["../rules-link"])
    );
    let path = fixture.app.join("layer.yaml");
    let before = fs::metadata(&path).unwrap();
    let original = fs::read(&path).unwrap();
    let repeated = fixture.run(&["add", "../rules", "../rules-link", rules.to_str().unwrap()]);
    assert!(repeated.status.success(), "{}", text(&repeated.stderr));
    assert_eq!(
        text(&repeated.stdout),
        "No changes needed: ../rules-link (rules) is already a dependency of app.\n"
    );
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(
        fs::metadata(&path).unwrap().modified().unwrap(),
        before.modified().unwrap()
    );
    use std::os::unix::fs::MetadataExt;
    assert_eq!(fs::metadata(&path).unwrap().ino(), before.ino());
    assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn broken_stdout_reports_actual_updated_or_unchanged_state() {
    for noop in [false, true] {
        let capture = completion_case(noop, output_failure_support::Delivery::BrokenPipe);
        assert_eq!(
            capture.output.status.code(),
            Some(1),
            "{:?}",
            capture.output
        );
        let error = text(&capture.output.stderr);
        assert_eq!(error.matches("Error:").count(), 1, "{error}");
        assert!(error.contains("Broken pipe"), "{error}");
        assert!(error.contains("Completion output failed"));
        assert_eq!(error.contains("was already updated"), !noop);
        assert_eq!(error.contains("was not updated"), noop);
        assert!(!error.contains("No files were changed"));
        assert!(capture.output.stdout.is_empty());
        assert!(capture.consumed.is_empty());
    }
}

#[cfg(unix)]
fn completion_case(
    noop: bool,
    delivery: output_failure_support::Delivery,
) -> output_failure_support::Capture {
    use std::os::unix::fs::MetadataExt;
    let fixture = Fixture::new();
    let dependency = fixture.layer("rules", "rules").join("layer.yaml");
    let dependency_before = fs::read(&dependency).unwrap();
    let path = fixture.current(
        LayerManifestFormat::Yaml,
        if noop {
            "name: app\nhydragen: =0.1.0\ndependencies:\n  - ../rules\n"
        } else {
            "name: app\nhydragen: =0.1.0\n"
        },
    );
    fs::write(fixture.app.join("keep.txt"), "unrelated content").unwrap();
    let original = fs::read(&path).unwrap();
    let before = fs::metadata(&path).unwrap();
    let capture = output_failure_support::run(
        &fixture.app,
        &["add", "../rules"],
        output_failure_support::Stream::Stdout,
        delivery,
    )
    .unwrap();
    assert_eq!(
        hydragen::discover(&fixture.app)
            .unwrap()
            .load()
            .unwrap()
            .document["dependencies"],
        json!(["../rules"])
    );
    if noop {
        assert_eq!(fs::read(&path).unwrap(), original);
        assert_eq!(fs::metadata(&path).unwrap().ino(), before.ino());
        assert_eq!(
            fs::metadata(&path).unwrap().modified().unwrap(),
            before.modified().unwrap()
        );
    } else {
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "name: app\nhydragen: =0.1.0\ndependencies:\n  - ../rules\n"
        );
        assert_ne!(fs::metadata(&path).unwrap().ino(), before.ino());
    }
    assert_eq!(
        fs::read_to_string(fixture.app.join("keep.txt")).unwrap(),
        "unrelated content"
    );
    assert_eq!(fs::read(&dependency).unwrap(), dependency_before);
    assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 2);
    capture
}

#[cfg(unix)]
#[test]
fn live_stdout_reader_is_a_successful_complete_report_negative_control() {
    for noop in [false, true] {
        let capture = completion_case(noop, output_failure_support::Delivery::LiveReader);
        assert_eq!(
            capture.output.status.code(),
            Some(0),
            "{:?}",
            capture.output
        );
        assert!(capture.output.stdout.is_empty());
        assert!(capture.output.stderr.is_empty());
        assert_eq!(
            capture.consumed,
            if noop {
                b"No changes needed: ../rules (rules) is already a dependency of app.\n".as_slice()
            } else {
                b"Added ../rules (rules) to app.\n".as_slice()
            }
        );
    }
}

#[cfg(unix)]
#[test]
fn closed_stdout_runtime_acceptance_preserves_update_and_noop_state() {
    for noop in [false, true] {
        let capture = completion_case(noop, output_failure_support::Delivery::ClosedDescriptor);
        assert_eq!(
            capture.output.status.code(),
            Some(0),
            "{:?}",
            capture.output
        );
        assert!(capture.output.stdout.is_empty());
        assert!(capture.output.stderr.is_empty());
    }
}

fn question_source(fixture: &Fixture, name: &str, questions: serde_json::Value) -> PathBuf {
    let directory = fixture.layer(name, name);
    fs::write(
        directory.join("layer.yaml"),
        serde_json::json!({"name":name,"hydragen":"=0.1.0","questions":questions}).to_string(),
    )
    .unwrap();
    directory.join("layer.yaml")
}

fn assert_answer_refusal(output: &Output, path: &Path, original: &[u8]) -> String {
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_plain(output);
    let error = text(&output.stderr);
    diagnostic_body_support::assert_compact(&error);
    assert_eq!(
        error.matches("No files were changed.").count(),
        1,
        "{error}"
    );
    assert_eq!(fs::read(path).unwrap(), original);
    // Fixtures keep only the current layer manifest in this directory.
    assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
    error
}

#[test]
fn answer_file_combines_typed_values_with_saved_answers_and_uses_invocation_base() {
    let fixture = Fixture::new();
    let questions = json!({
        "array":{"type":"array"}, "object":{"type":"object","required":["host"]},
        "empty":{"type":"string","optional":true}, "false":{"type":"boolean"},
        "zero":{"type":"integer"}, "null":true,
        "choice":{"prompt":"Variant", "choices":["primary","secondary"]},
        "saved":{"type":"number"}, "raw":{"type":"string"}
    });
    let source = question_source(&fixture, "rules", questions);
    let source_before = fs::read(&source).unwrap();
    let saved =
        json!({"../rules":{"saved":1.5,"stale":{"preserve":true}},"unrequested":{"keep":42}});
    let path = fixture.current(
        LayerManifestFormat::Json,
        &json!({"hydragen":"=0.1.0", "name":"app","dependencies":["../rules","unrequested@1.0.0"],"answers":saved})
            .to_string(),
    );
    // This misleading file must not be read; input is relative to nested cwd.
    fs::write(fixture.app.join("answers.json"), "bad parent file").unwrap();
    let nested = fixture.app.join("src");
    fs::create_dir(&nested).unwrap();
    let values = json!({"../rules":{
        "array":[null,false,0,"",{"x":1}], "object":{"host":"localhost"},
        "empty":"", "false":false, "zero":0, "null":null,
        "choice":"secondary", "saved":1.5, "raw":" false "
    }});
    let input = nested.join("answers.json");
    let input_before = values.to_string();
    fs::write(&input, &input_before).unwrap();
    let output = run(
        &nested,
        &["add", "../rules", "--answers", "answers.json"],
        &[],
    );
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert!(output.stderr.is_empty());
    assert_plain(&output);
    assert_eq!(
        text(&output.stdout),
        "Saved answers for ../rules (rules) to app.\n"
    );
    let document = hydragen::discover(&fixture.app)
        .unwrap()
        .load()
        .unwrap()
        .document;
    for (id, value) in values["../rules"].as_object().unwrap() {
        assert_eq!(&document["answers"]["../rules"][id], value);
    }
    assert_eq!(
        document["answers"]["../rules"]["stale"],
        saved["../rules"]["stale"]
    );
    assert_eq!(document["answers"]["unrequested"], saved["unrequested"]);
    assert_eq!(
        document["dependencies"],
        json!(["../rules", "unrequested@1.0.0"])
    );
    assert_eq!(fs::read_to_string(input).unwrap(), input_before);
    assert_eq!(fs::read(source).unwrap(), source_before);
    assert!(path.exists());
    assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 3);
}

#[test]
fn answer_only_update_is_success_then_saved_falsy_answers_are_a_true_noop() {
    let fixture = Fixture::new();
    question_source(&fixture, "rules", json!({"q":true}));
    let path = fixture.current(
        LayerManifestFormat::Yaml,
        "name: app\nhydragen: =0.1.0\ndependencies: [../rules]\n",
    );
    let input = fixture._root.path().join("answers.json");
    fs::write(&input, r#"{"../rules":{"q":null}}"#).unwrap();
    let output = fixture.run(&["add", "../rules", "--answers", input.to_str().unwrap()]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        "Saved answers for ../rules (rules) to app.\n"
    );
    assert!(output.stderr.is_empty());
    let original = fs::read(&path).unwrap();
    let before = fs::metadata(&path).unwrap();
    for args in [
        vec!["add", "../rules", "--non-interactive"],
        vec![
            "--non-interactive",
            "add",
            "../rules",
            "--answers",
            input.to_str().unwrap(),
        ],
    ] {
        let output = fixture.run(&args);
        assert!(output.status.success(), "{}", text(&output.stderr));
        assert_eq!(
            text(&output.stdout),
            "No changes needed: ../rules (rules) is already a dependency of app.\n"
        );
        assert!(output.stderr.is_empty());
        assert_plain(&output);
        assert_eq!(fs::read(&path).unwrap(), original);
        assert_eq!(
            fs::metadata(&path).unwrap().modified().unwrap(),
            before.modified().unwrap()
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(fs::metadata(&path).unwrap().ino(), before.ino());
        }
        assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
    }
}

#[test]
fn strict_invalid_incomplete_unknown_and_conflicting_files_never_update() {
    let fixture = Fixture::new();
    question_source(
        &fixture,
        "rules",
        json!({
            "q":{"choices":["old","new"]}, "saved":{"type":"boolean"}
        }),
    );
    let original = r#"{"hydragen":"=0.1.0","name":"app","dependencies":["../rules"],"answers":{"../rules":{"saved":false,"stale":9}}}"#;
    let path = fixture.current(LayerManifestFormat::Json, original);
    let input = fixture._root.path().join("answers.json");
    for (contents, expected) in [
        ("", "Could not decode strict-JSON"),
        ("{\"rules\":", "Could not decode strict-JSON"),
        (
            "{\"rules\":{\"q\":\"old\",},}",
            "Could not decode strict-JSON",
        ),
        (r#"{"../rules":{"q":"old","q":"new"}}"#, "duplicate"),
        (
            r#"{"../rules":{"q":"old","nested":{"a":1,"\u0061":2}}}"#,
            "duplicate",
        ),
        ("null", "Invalid answer map"),
        (r#"{"../rules":null}"#, "Invalid answer map"),
        (
            r#"{"../rules":{"q":"old"},"unknown":{}}"#,
            "unrequested answer key 'unknown'",
        ),
        (
            r#"{"../rules":{"q":"old","stale":9}}"#,
            "undefined question",
        ),
        (r#"{"../rules":{"q":"bad"}}"#, "Invalid answer"),
        (
            r#"{"../rules":{"q":"old","saved":true}}"#,
            "Conflicting answers",
        ),
        ("{}", "Missing answer"),
    ] {
        fs::write(&input, contents).unwrap();
        let output = fixture.run(&["add", "../rules", "--answers", input.to_str().unwrap()]);
        let error = assert_answer_refusal(&output, &path, original.as_bytes());
        assert!(error.contains(expected), "{contents}: {error}");
        if expected == "Conflicting answers" {
            for fact in [
                "Saved answer:",
                "Answer file:",
                "/answers/..~1rules/saved",
                "/..~1rules/saved",
            ] {
                assert!(error.contains(fact), "{error}");
            }
        }
        assert_eq!(fs::read_to_string(&input).unwrap(), contents);
    }
    fs::write(&input, [0xff]).unwrap();
    let output = fixture.run(&["add", "../rules", "--answers", input.to_str().unwrap()]);
    let error = assert_answer_refusal(&output, &path, original.as_bytes());
    assert!(error.contains("UTF-8"), "{error}");
}

#[test]
fn missing_answers_without_file_fail_and_full_batch_and_saved_checks_precede_file_reads() {
    let fixture = Fixture::new();
    question_source(&fixture, "rules", json!({"q":{"type":"boolean"}}));
    let original = b"name: app\nhydragen: =0.1.0\n";
    let path = fixture.current(
        LayerManifestFormat::Yaml,
        std::str::from_utf8(original).unwrap(),
    );
    let output = fixture.run(&["add", "../rules"]);
    let error = assert_answer_refusal(&output, &path, original);
    assert!(error.contains("Missing answer for layer '../rules (rules)', question 'q'"));
    assert!(error.contains("--answers VALUE"));
    assert!(error.contains("terminal with all three standard streams attached"));
    let output = fixture.run(&[
        "add",
        "../rules",
        "../missing",
        "--answers",
        "missing-file.json",
    ]);
    let error = assert_answer_refusal(&output, &path, original);
    assert!(error.contains("Could not resolve local directory '../missing'"));
    assert!(!error.contains("answer file"));
    // Invalid recorded values cannot be replaced by a file, even a valid one.
    let original = b"name: app\nhydragen: =0.1.0\ndependencies: [../rules]\nanswers: {../rules: {q: invalid}}\n";
    fs::write(&path, original).unwrap();
    let output = fixture.run(&["add", "../rules", "--answers", "missing-file.json"]);
    let error = assert_answer_refusal(&output, &path, original);
    assert!(error.contains("Saved answer:"), "{error}");
    assert!(error.contains("/answers/..~1rules/q"), "{error}");
    assert!(!error.contains("Could not read answer file"));
}

#[test]
fn incomplete_file_guidance_never_suggests_falling_back_to_guided_input() {
    let fixture = Fixture::new();
    question_source(&fixture, "rules", json!({"q":{"type":"string"}}));
    let path = fixture.current(LayerManifestFormat::Yaml, "name: app\nhydragen: =0.1.0\n");
    let input = fixture._root.path().join("answers.json");
    fs::write(&input, "{}").unwrap();
    let output = fixture.run(&["add", "../rules", "--answers", input.to_str().unwrap()]);
    let error = assert_answer_refusal(&output, &path, b"name: app\nhydragen: =0.1.0\n");
    assert!(
        diagnostic_assert_support::contains(
            &error,
            "File input never falls back to questions",
            &[]
        ),
        "{error}"
    );
    assert!(
        !error.contains("terminal with all three standard streams attached"),
        "{error}"
    );
}

#[test]
fn questionless_file_and_parser_boundaries_remain_compact_and_source_required() {
    let fixture = Fixture::new();
    fixture.layer("rules", "rules");
    fixture.current(LayerManifestFormat::Yaml, "[");
    fixture.current(LayerManifestFormat::Json, "{}");
    for (args, code) in [
        (
            vec!["add", "../rules", "--answers", "unreadable.json", "--help"],
            0,
        ),
        (vec!["add", "--answers", "unreadable.json"], 2),
        (vec!["add", "../rules", "--answers"], 2),
        (vec!["init", "--answers", "unreadable.json"], 2),
    ] {
        let output = fixture.run(&args);
        assert_eq!(output.status.code(), Some(code), "{}", text(&output.stderr));
        let error = text(&output.stderr);
        assert!(!error.contains("Warning:"));
        assert!(!error.contains("Could not read answer file"));
        assert!(!error.contains("Invalid layer manifest"));
        assert_plain(&output);
    }
    fs::remove_file(fixture.app.join("layer.json")).unwrap();
    fs::write(
        fixture.app.join("layer.yaml"),
        "name: app\nhydragen: =0.1.0\n",
    )
    .unwrap();
    let input = fixture._root.path().join("answers.json");
    fs::write(&input, "{}").unwrap();
    let output = fixture.run(&["add", "../rules", "--answers", input.to_str().unwrap()]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(text(&output.stdout), "Added ../rules (rules) to app.\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn answer_groups_follow_explicit_requests_and_do_not_collect_unrequested_or_transitive_questions() {
    let fixture = Fixture::new();
    question_source(&fixture, "b", json!({"z":true,"a":{"optional":true}}));
    question_source(&fixture, "a", json!({"q":true}));
    question_source(&fixture, "unrequested", json!({"q":false}));
    // Transitive sources are checked, but their required questions are not collected.
    question_source(&fixture, "transitive", json!({"not_requested":false}));
    fs::write(
        fixture._root.path().join("a/layer.yaml"),
        r#"{"name":"a","hydragen":"=0.1.0","questions":{"q":true},"dependencies":["../transitive"]}"#,
    )
    .unwrap();
    fixture.current(
        LayerManifestFormat::Yaml,
        "name: app\nhydragen: =0.1.0\ndependencies: [../unrequested]\nquestions: {own: false}\n",
    );
    let input = fixture._root.path().join("answers.json");
    fs::write(&input, r#"{"../a":{"q":false},"../b":{"z":0,"a":""}}"#).unwrap();
    let args = [
        "add",
        "../b",
        "../a",
        "../b/./",
        "--answers",
        input.to_str().unwrap(),
    ];
    let output = fixture.run(&args);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        "Dependencies updated for app.\n\nAdded (2)\n  ../b (b)\n  ../a (a)\n"
    );
    let document = hydragen::discover(&fixture.app)
        .unwrap()
        .load()
        .unwrap()
        .document;
    assert_eq!(
        document["dependencies"],
        json!(["../unrequested", "../b", "../a"])
    );
    assert!(document["answers"].get("../unrequested").is_none());
    assert!(document["answers"].get("../transitive").is_none());
    assert_eq!(
        document["answers"],
        json!({"../a":{"q":false},"../b":{"z":0,"a":""}})
    );
    // Reuse references but remove answers to cover a multi-source answer-only update.
    let mut document = document;
    document.as_object_mut().unwrap().remove("answers");
    fs::write(fixture.app.join("layer.yaml"), document.to_string()).unwrap();
    // Answer-only re-adds do not traverse even a now-unavailable transitive source.
    fs::remove_file(fixture._root.path().join("transitive/layer.yaml")).unwrap();
    let output = fixture.run(&args);
    assert!(output.status.success(), "{}", text(&output.stderr));
    let stored = hydragen::discover(&fixture.app)
        .unwrap()
        .load()
        .unwrap()
        .document;
    assert_eq!(stored["dependencies"], document["dependencies"]);
    assert_eq!(
        text(&output.stdout),
        "Saved answers for ../b (b) and ../a (a) to app.\n"
    );
    assert!(output.stderr.is_empty());
    assert_plain(&output);
}

#[test]
fn subset_answer_saves_and_mixed_additions_report_changes_without_answer_groups() {
    for mixed in [false, true] {
        for route in ["inline", "file"] {
            let fixture = Fixture::new();
            let sources = [
                question_source(&fixture, "rules", json!({"q":true,"r":true})),
                question_source(&fixture, "tooling", json!({"q":true})),
                question_source(&fixture, "optional", json!({"q":{"optional":true}})),
            ];
            let source_bytes = sources.map(|path| (path.clone(), fs::read(path).unwrap()));
            fixture.layer("new", "new");
            fixture.current(
                LayerManifestFormat::Json,
                &json!({
                    "name":"app", "hydragen":"=0.1.0",
                    "dependencies":["../rules","../tooling","../optional"],
                    "answers":{"../tooling":{"q":false}}
                })
                .to_string(),
            );
            let input = r#"{"../rules":{"q":null,"r":0}}"#;
            let path = fixture._root.path().join("answers.json");
            fs::write(&path, input).unwrap();
            let argument = if route == "file" {
                path.to_str().unwrap()
            } else {
                input
            };
            let mut args = vec![
                "add",
                "../tooling",
                "../rules",
                "../optional",
                "../rules/./",
            ];
            if mixed {
                args.push("../new");
            }
            args.extend(["--answers", argument]);
            let output = run(
                &fixture.app,
                &args,
                &[("CI", "true"), ("CLICOLOR_FORCE", "1")],
            );
            assert!(output.status.success(), "{}", text(&output.stderr));
            assert!(output.stderr.is_empty());
            assert_plain(&output);
            assert_eq!(
                text(&output.stdout),
                if mixed {
                    "Dependencies updated for app.\n\nAdded (1)\n  ../new (new)\n\nAlready present (3)\n  ../tooling (tooling)\n  ../rules (rules)\n  ../optional (optional)\n"
                } else {
                    "Saved answers for ../rules (rules) to app.\n"
                }
            );
            let stored = hydragen::discover(&fixture.app)
                .unwrap()
                .load()
                .unwrap()
                .document;
            assert_eq!(
                stored["answers"],
                json!({"../tooling":{"q":false},"../rules":{"q":null,"r":0}})
            );
            let mut dependencies = vec!["../rules", "../tooling", "../optional"];
            if mixed {
                dependencies.push("../new");
            }
            assert_eq!(stored["dependencies"], json!(dependencies));
            for (path, bytes) in source_bytes {
                assert_eq!(fs::read(path).unwrap(), bytes);
            }
            assert_eq!(fs::read_to_string(path).unwrap(), input);
            assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
        }
    }
}

#[test]
fn source_definition_profile_alias_and_resource_failures_have_attributed_diagnostics() {
    let fixture = Fixture::new();
    let source = question_source(&fixture, "rules", json!({}));
    let original = b"name: app\nhydragen: =0.1.0\n";
    let path = fixture.current(LayerManifestFormat::Yaml, "name: app\nhydragen: =0.1.0\n");
    for (schema, summary, fact) in [
        (
            json!({"prompt":"one","title":"two"}),
            "Invalid question definition",
            "Conflicting field:",
        ),
        (
            json!({"type":42}),
            "Invalid question definition",
            "/questions/q/type",
        ),
        (
            json!({"$ref":"other.json"}),
            "Unsupported question schema",
            "$ref",
        ),
        (
            json!({"enum":["x".repeat(262_145)]}),
            "resource limit exceeded",
            "Limit:",
        ),
    ] {
        fs::write(
            &source,
            json!({"name":"rules","hydragen":"=0.1.0","questions":{"q":schema}}).to_string(),
        )
        .unwrap();
        let output = fixture.run(&["add", "../rules", "--answers", "missing-input.json"]);
        let error = assert_answer_refusal(&output, &path, original);
        assert!(error.contains(summary), "{error}");
        assert!(error.contains(fact), "{error}");
        assert!(
            error.contains(
                &Path::new("../rules")
                    .join("layer.yaml")
                    .display()
                    .to_string()
            ),
            "{error}"
        );
        assert!(
            !error.contains("Internal layer manifest schema error"),
            "{error}"
        );
        assert!(!error.contains("Could not read answer file"), "{error}");
    }
}

#[test]
fn file_answer_resource_and_toml_representation_refusals_do_not_write() {
    let fixture = Fixture::new();
    question_source(&fixture, "rules", json!({"q":true}));
    let original = b"name = 'app'\nhydragen = \"=0.1.0\"\n";
    let path = fixture.current(
        LayerManifestFormat::Toml,
        "name = 'app'\nhydragen = \"=0.1.0\"\n",
    );
    let input = fixture._root.path().join("answers.json");
    for (value, fact) in [
        (
            json!({"nested":null}),
            "Cannot represent answer ../rules/q in toml",
        ),
        (json!("x".repeat(65_537)), "Answer resource limit exceeded"),
    ] {
        fs::write(&input, json!({"../rules":{"q":value}}).to_string()).unwrap();
        let output = fixture.run(&["add", "../rules", "--answers", input.to_str().unwrap()]);
        let error = assert_answer_refusal(&output, &path, original);
        assert!(error.contains(fact), "{error}");
    }
}

#[test]
fn inline_answers_save_typed_values_then_reuse_saved_answers_without_rewriting() {
    let fixture = Fixture::new();
    question_source(
        &fixture,
        "rules",
        json!({"q":true,"saved":{"type":"boolean"}}),
    );
    let path = fixture.current(
        LayerManifestFormat::Json,
        r#"{"hydragen":"=0.1.0","name":"app","dependencies":["../rules"],"answers":{"../rules":{"saved":false,"extra":9}}}"#,
    );
    let input =
        " \t\r\n {\"../rules\":{\"q\":[null,false,0,\"\",{\"nested\":[\" exact \",{}]}]}}\r\n";
    let output = fixture.run(&["add", "../rules", "--answers", input]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        "Saved answers for ../rules (rules) to app.\n"
    );
    assert!(output.stderr.is_empty());
    let document = hydragen::discover(&fixture.app)
        .unwrap()
        .load()
        .unwrap()
        .document;
    assert_eq!(
        document["answers"]["../rules"],
        json!({
            "saved":false,"extra":9,"q":[null,false,0,"",{"nested":[" exact ",{}]}]
        })
    );
    let original = fs::read(&path).unwrap();
    let before = fs::metadata(&path).unwrap();
    for supplied in ["{}", input] {
        let output = fixture.run(&["add", "../rules", "--answers", supplied]);
        assert!(output.status.success(), "{}", text(&output.stderr));
        assert_eq!(
            text(&output.stdout),
            "No changes needed: ../rules (rules) is already a dependency of app.\n"
        );
        assert_eq!(fs::read(&path).unwrap(), original);
        assert_eq!(
            fs::metadata(&path).unwrap().modified().unwrap(),
            before.modified().unwrap()
        );
    }
    assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
}

#[test]
fn inline_failures_have_argument_attribution_and_never_read_a_same_spelled_file() {
    let fixture = Fixture::new();
    question_source(
        &fixture,
        "rules",
        json!({"q":{"choices":["old","new"]},"saved":{"type":"boolean"}}),
    );
    let original =
        br#"{"hydragen":"=0.1.0","name":"app","dependencies":["../rules"],"answers":{"../rules":{"saved":false}}}"#;
    let path = fixture.current(
        LayerManifestFormat::Json,
        std::str::from_utf8(original).unwrap(),
    );
    // A same-spelled valid file cannot rescue malformed inline input.
    fs::write(fixture.app.join("{bad"), r#"{"../rules":{"q":"old"}}"#).unwrap();
    let brace_before = fs::read(fixture.app.join("{bad")).unwrap();
    for (input, cause) in [
        ("{bad", "Could not decode inline"),
        ("{\"rules\":{},}", "Could not decode inline"),
        ("{/*comment*/}", "Could not decode inline"),
        (r#"{"rules":{},"\u0072ules":{}}"#, "duplicate"),
        (r#"{"../rules":{"q":{"x":1,"\u0078":2}}}"#, "duplicate"),
        (r#"{"../rules":null}"#, "Invalid inline answer map"),
        (r#"{"other":{}}"#, "unrequested"),
        (
            r#"{"../rules":{"q":"old","unknown":1}}"#,
            "undefined question",
        ),
        (r#"{"../rules":{"q":"bad"}}"#, "Invalid answer"),
        (r#"{"../rules":{"q":"old","saved":0}}"#, "Invalid answer"),
        (
            r#"{"../rules":{"q":"old","saved":true}}"#,
            "Conflicting answers",
        ),
        ("{}", "Missing answer"),
    ] {
        let output = fixture.run(&["add", "../rules", "--answers", input]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let error = text(&output.stderr);
        diagnostic_body_support::assert_compact(&error);
        assert!(error.contains(cause), "{input}: {error}");
        assert!(error.contains("--answers"), "{error}");
        assert!(!error.contains("Answer file:"), "{error}");
        assert!(!error.contains("Collected answer:"), "{error}");
        assert!(!error.contains("<collected answers>"), "{error}");
        assert_eq!(error.matches("No files were changed.").count(), 1);
        if cause == "Conflicting answers" {
            assert!(
                error.contains("Inline --answers: /..~1rules/saved"),
                "{error}"
            );
            assert!(error.contains("/answers/..~1rules/saved"), "{error}");
        }
        if input == "{}" {
            assert!(error.contains("Inline --answers: /..~1rules/q"), "{error}");
        }
        assert_eq!(fs::read(&path).unwrap(), original);
        assert_eq!(fs::read(fixture.app.join("{bad")).unwrap(), brace_before);
        assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 2);
    }
}

#[test]
fn native_answer_paths_keep_braces_whitespace_non_object_tokens_and_invocation_base() {
    let fixture = Fixture::new();
    question_source(&fixture, "rules", json!({"q":{"type":"boolean"}}));
    let path = fixture.current(
        LayerManifestFormat::Json,
        r#"{"name":"app","hydragen":"=0.1.0"}"#,
    );
    let nested = fixture.app.join("src");
    fs::create_dir(&nested).unwrap();
    for spelling in [
        "./{literal}",
        " answers.json ",
        "[]",
        "null",
        "false",
        "\u{a0}{literal}",
    ] {
        fs::write(&path, r#"{"name":"app","hydragen":"=0.1.0"}"#).unwrap();
        let answer_path = nested.join(spelling);
        fs::write(&answer_path, r#"{"../rules":{"q":false}}"#).unwrap();
        // A different parent file would fail if the wrong resolution base were used.
        fs::write(fixture.app.join(spelling), "not JSON").unwrap();
        let output = run(&nested, &["add", "../rules", "--answers", spelling], &[]);
        assert!(
            output.status.success(),
            "{spelling:?}: {}",
            text(&output.stderr)
        );
        assert_eq!(
            fs::read_to_string(&answer_path).unwrap(),
            r#"{"../rules":{"q":false}}"#
        );
        assert_eq!(
            hydragen::discover(&fixture.app)
                .unwrap()
                .load()
                .unwrap()
                .document["answers"]["../rules"]["q"],
            false
        );
    }
    let absolute = nested.join("{literal}");
    fs::write(&path, r#"{"name":"app","hydragen":"=0.1.0"}"#).unwrap();
    let output = run(
        &nested,
        &["add", "../rules", "--answers", absolute.to_str().unwrap()],
        &[],
    );
    assert!(output.status.success(), "{}", text(&output.stderr));
}

#[cfg(unix)]
#[test]
fn cli_accepts_non_utf8_answer_path_even_when_its_first_native_byte_is_a_brace() {
    use hydragen::questions::{AnswerArgumentError, AnswerFileError, decode_answer_argument};
    use std::ffi::{OsStr, OsString};
    use std::os::unix::ffi::OsStringExt;
    let fixture = Fixture::new();
    question_source(&fixture, "rules", json!({"q":{"type":"boolean"}}));
    let original = r#"{"name":"app","hydragen":"=0.1.0"}"#;
    let current = fixture.current(LayerManifestFormat::Json, original);
    let spelling = OsString::from_vec(vec![b'{', 0xff, b'}']);
    let answer_path = fixture.app.join(&spelling);
    let created = match fs::write(&answer_path, r#"{"../rules":{"q":false}}"#) {
        Ok(()) => true,
        // macOS filesystems may reject this filename. Still exercise the real
        // native CLI argument and prove it reaches file I/O, not inline decoding.
        Err(error) if cfg!(target_os = "macos") && error.raw_os_error() == Some(libc::EILSEQ) => {
            let Err(AnswerArgumentError::File(error)) =
                decode_answer_argument(&fixture.app, Path::new(&spelling))
            else {
                panic!("non-UTF-8 argument must remain a file path");
            };
            let AnswerFileError::Read { path, source } = *error else {
                panic!("expected native filesystem refusal");
            };
            assert_eq!(path.as_os_str(), answer_path.as_os_str());
            // The failed creation can make a subsequent read report NotFound
            // rather than the filename-encoding error from creation.
            assert!(
                source.kind() == std::io::ErrorKind::NotFound
                    || source.raw_os_error() == Some(libc::EILSEQ),
                "{source}"
            );
            false
        }
        Err(error) => panic!("could not create native answer-path fixture: {error}"),
    };
    let output = run_os(
        &fixture.app,
        &[
            OsStr::new("add"),
            OsStr::new("../rules"),
            OsStr::new("--answers"),
            &spelling,
        ],
        &[],
    );
    if !created {
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let error = text(&output.stderr);
        assert!(error.contains("read answer file"), "{error}");
        assert!(!error.contains("inline"), "{error}");
        assert!(error.contains("No files were changed."), "{error}");
        assert_eq!(fs::read_to_string(current).unwrap(), original);
        assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
        return;
    }
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(text(&output.stdout), "Added ../rules (rules) to app.\n");
    assert_eq!(
        fs::read_to_string(fixture.app.join(&spelling)).unwrap(),
        r#"{"../rules":{"q":false}}"#
    );
}

#[test]
fn parsing_and_verification_still_precede_inline_interpretation() {
    let fixture = Fixture::new();
    let current = fixture.current(LayerManifestFormat::Yaml, "[");
    fixture.current(LayerManifestFormat::Json, "{}");
    for (args, code) in [
        (vec!["add", "--answers", "{bad", "--help"], 0),
        (vec!["add", "--answers", "{bad"], 2),
        (vec!["add", "../rules", "--answers-json", "{}"], 2),
    ] {
        let output = fixture.run(&args);
        assert_eq!(output.status.code(), Some(code));
        assert!(!text(&output.stderr).contains("Could not decode inline"));
        assert!(!text(&output.stderr).contains("Warning:"));
    }
    fs::remove_file(fixture.app.join("layer.json")).unwrap();
    fs::write(&current, "name: app\nhydragen: =0.1.0\n").unwrap();
    question_source(&fixture, "rules", json!({"q":{"type":"boolean"}}));
    let output = fixture.run(&["add", "../rules", "../missing", "--answers", "{bad"]);
    assert!(text(&output.stderr).contains("Could not resolve local directory '../missing'"));
    assert!(!text(&output.stderr).contains("Could not decode inline"));
    fs::write(
        &current,
        "name: app\nhydragen: =0.1.0\ndependencies: [../rules]\nanswers: {../rules: {q: invalid}}\n",
    )
    .unwrap();
    let output = fixture.run(&["add", "../rules", "--answers", "{bad"]);
    assert!(text(&output.stderr).contains("Saved answer:"));
    assert!(!text(&output.stderr).contains("Could not decode inline"));
}

#[test]
fn omitted_optionals_allow_unattended_add_and_explicit_empty_maps_without_answer_groups() {
    for route in ["disabled", "inline", "file"] {
        let fixture = Fixture::new();
        question_source(
            &fixture,
            "rules",
            json!({
                "text":{"optional":true,"type":"string"},
                "numeric":{"optional":true,"type":"integer"},
                "none":{"optional":true,"enum":[]}
            }),
        );
        let path = fixture.current(
            LayerManifestFormat::Json,
            r#"{"name":"app","hydragen":"=0.1.0"}"#,
        );
        let input = fixture._root.path().join("answers.json");
        fs::write(&input, "{}").unwrap();
        let args = match route {
            "disabled" => vec!["add", "../rules", "--non-interactive"],
            "inline" => vec!["add", "../rules", "--answers", "{}"],
            _ => vec!["add", "../rules", "--answers", input.to_str().unwrap()],
        };
        let output = fixture.run(&args);
        assert!(output.status.success(), "{}", text(&output.stderr));
        assert_eq!(text(&output.stdout), "Added ../rules (rules) to app.\n");
        let stored = hydragen::discover(&fixture.app)
            .unwrap()
            .load()
            .unwrap()
            .document;
        assert!(stored.get("answers").is_none(), "{stored}");
        let original = fs::read(&path).unwrap();
        let modified = fs::metadata(&path).unwrap().modified().unwrap();
        let output = fixture.run(&args);
        assert!(output.status.success(), "{}", text(&output.stderr));
        assert_eq!(
            text(&output.stdout),
            "No changes needed: ../rules (rules) is already a dependency of app.\n"
        );
        assert_eq!(fs::read(&path).unwrap(), original);
        assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), modified);
    }
}

#[test]
fn required_empty_input_and_invalid_saved_or_supplied_optionals_fail_without_replacement() {
    for schema in [
        json!({"type":"string"}),
        json!({"type":"integer"}),
        json!(true),
    ] {
        let fixture = Fixture::new();
        question_source(
            &fixture,
            "rules",
            json!({"required":schema,"optional":{"optional":true,"type":"integer"}}),
        );
        let original = br#"{"name":"app","hydragen":"=0.1.0"}"#;
        let path = fixture.current(
            LayerManifestFormat::Json,
            std::str::from_utf8(original).unwrap(),
        );
        let input = fixture._root.path().join("answers.json");
        let supplied = r#"{"../rules":{"required":""}}"#;
        fs::write(&input, supplied).unwrap();
        for argument in [supplied, input.to_str().unwrap()] {
            let output = fixture.run(&["add", "../rules", "--answers", argument]);
            let error = assert_answer_refusal(&output, &path, original);
            assert!(error.contains("Required answer is empty"), "{error}");
            assert!(error.contains("Required-answer presence policy"), "{error}");
            assert!(!error.contains("Source schema rule"), "{error}");
        }
    }
    let fixture = Fixture::new();
    question_source(
        &fixture,
        "rules",
        json!({"q":{"optional":true,"type":"integer"}}),
    );
    let original = br#"{"name":"app","hydragen":"=0.1.0"}"#;
    let path = fixture.current(
        LayerManifestFormat::Json,
        std::str::from_utf8(original).unwrap(),
    );
    let output = fixture.run(&[
        "add",
        "../rules",
        "--answers",
        r#"{"../rules":{"q":"bad"}}"#,
    ]);
    assert!(assert_answer_refusal(&output, &path, original).contains("Invalid answer"));
    let saved = br#"{"hydragen":"=0.1.0","name":"app","dependencies":["../rules"],"answers":{"../rules":{"q":"bad"}}}"#;
    fs::write(&path, saved).unwrap();
    let output = fixture.run(&["add", "../rules", "--answers", r#"{"../rules":{"q":1}}"#]);
    let error = assert_answer_refusal(&output, &path, saved);
    assert!(error.contains("Saved answer"), "{error}");
    assert!(error.contains("does not replace saved answers"), "{error}");
}

#[test]
fn legacy_or_old_plus_new_groups_fail_before_supplied_input_without_migration_in_five_formats() {
    for format in LayerManifestFormat::ALL {
        for both in [false, true] {
            let fixture = Fixture::new();
            question_source(&fixture, "rules", json!({"q":true}));
            let mut document = json!({"hydragen":"=0.1.0", "name":"app","dependencies":["../rules"],
                "answers":{"rules":{"q":{"nested":[false,0,""]}}}});
            if both {
                document["answers"]["../rules"] = json!({"q":false});
            }
            // Invalid complete documents are deliberate input fixtures, not
            // candidates for the maintained complete-document encoder.
            let original = match format {
                LayerManifestFormat::Json => document.to_string(),
                LayerManifestFormat::Jsonc => format!("/* unchanged */{document}"),
                LayerManifestFormat::Toml => toml::to_string(&document).unwrap(),
                _ => serde_saphyr::to_string(&document).unwrap(),
            };
            let path = fixture.current(format, &original);
            for input in ["missing-input.json", "{malformed"] {
                let output = fixture.run(&["add", "../rules", "--answers", input]);
                let error = assert_answer_refusal(&output, &path, original.as_bytes());
                assert!(error.contains("Answer group: 'rules'"), "{error}");
                assert!(error.contains("/answers/rules"), "{error}");
                assert!(error.contains("../rules"), "{error}");
                assert!(error.contains("\n\n  Available answer keys: "), "{error}");
                assert!(!error.contains("Tip:"), "{error}");
                assert!(!error.contains("Could not decode inline"), "{error}");
                assert!(!error.contains("Could not read answer file"), "{error}");
            }
        }
    }
}
