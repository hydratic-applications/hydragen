#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::PathBuf;

use hydragen::diagnostic_text::display;
use serde_json::{Value, json};

mod question_pty_support;
use question_pty_support::{Input, Session, Settings, plain};

struct Fixture {
    root: tempfile::TempDir,
    app: PathBuf,
    sources: Vec<(PathBuf, Vec<u8>)>,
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
        fs::set_permissions(app.join("layer.json"), fs::Permissions::from_mode(0o640)).unwrap();
        Self {
            root,
            app,
            sources: vec![],
        }
    }

    fn source(&mut self, name: &str, questions: Value) {
        let directory = self.root.path().join(name);
        fs::create_dir(&directory).unwrap();
        let path = directory.join("layer.json");
        let transitive = self.root.path().join("not-a-transitive-questionnaire");
        if !transitive.exists() {
            fs::create_dir(&transitive).unwrap();
            let path = transitive.join("layer.json");
            let bytes =
                br#"{"name":"transitive","hydragen":"=0.1.0","questions":{"never_collected":false}}"#
                    .to_vec();
            fs::write(&path, &bytes).unwrap();
            self.sources.push((path, bytes));
        }
        let bytes = json!({
            "name": name, "hydragen":"=0.1.0", "questions": questions,
            // Graph checks may load this layer; answer collection must ignore it.
            "dependencies": ["../not-a-transitive-questionnaire"]
        })
        .to_string()
        .into_bytes();
        fs::write(&path, &bytes).unwrap();
        self.sources.push((path, bytes));
    }

    fn path(&self) -> PathBuf {
        self.app.join("layer.json")
    }

    fn stored(&self) -> Value {
        hydragen::discover(&self.app)
            .unwrap()
            .load()
            .unwrap()
            .document
    }

    fn unchanged(&self, original: &[u8], before: &fs::Metadata) {
        assert_eq!(fs::read(self.path()).unwrap(), original);
        let after = fs::metadata(self.path()).unwrap();
        assert_eq!(after.ino(), before.ino());
        assert_eq!(after.modified().unwrap(), before.modified().unwrap());
        assert_eq!(after.permissions().mode(), before.permissions().mode());
        assert_eq!(
            fs::read_dir(&self.app).unwrap().count(),
            1,
            "No staging file"
        );
        self.sources_unchanged();
    }

    fn sources_unchanged(&self) {
        for (path, bytes) in &self.sources {
            assert_eq!(&fs::read(path).unwrap(), bytes);
        }
    }

    fn terminal(&self, args: &[&str]) -> Session {
        Session::spawn(
            &self.app,
            args,
            Settings {
                require_terminals: true,
                ..Settings::default()
            },
        )
    }
}

fn field(layer: &str, id: &str, title: Option<&str>) -> String {
    question_field(layer, id, title, "", false)
}

#[test]
fn retained_dependency_identity_is_shared_by_intro_question_error_and_saved_result() {
    for narrow in [false, true] {
        for no_color in [false, true] {
            for existing in [false, true] {
                let mut fixture = Fixture::new();
                let directory = "UI space\\literal\n\u{1b}[2J";
                let source = fixture.root.path().join(directory);
                fs::create_dir(&source).unwrap();
                let source_path = source.join("layer.json");
                let source_bytes = json!({
                    "hydragen":"=0.1.0", "name":"design-system",
                    "questions":{"mode":{"title":"Choose mode","type":"string","minLength":2}}
                })
                .to_string()
                .into_bytes();
                fs::write(&source_path, &source_bytes).unwrap();
                fixture.sources.push((source_path, source_bytes));
                let retained = format!("../{directory}/./");
                let alias = format!("../{directory}");
                if existing {
                    fs::write(
                        fixture.path(),
                        json!({"hydragen":"=0.1.0", "name":"app","dependencies":[retained]})
                            .to_string(),
                    )
                    .unwrap();
                }
                let reference = if existing { &retained } else { &alias };
                let escaped = if existing {
                    r"../UI space\literal\n\x1b[2J/./"
                } else {
                    r"../UI space\literal\n\x1b[2J"
                };
                let dependency = format!("{escaped} (design-system)");
                let label = question_field_reference(
                    reference,
                    "design-system",
                    "mode",
                    Some("Choose mode"),
                    "",
                    false,
                );
                let original = fs::read(fixture.path()).unwrap();
                let before = fs::metadata(fixture.path()).unwrap();
                let mut terminal = Session::spawn(
                    &fixture.app,
                    &["add", alias.as_str(), retained.as_str(), alias.as_str()],
                    Settings {
                        narrow,
                        no_color,
                        require_terminals: true,
                        ..Settings::default()
                    },
                );
                let active = terminal.frame(0, "◆", &label);
                assert!(
                    active.contains(&format!("│  {dependency} · mode")),
                    "{active}"
                );
                let opening = plain(&terminal.stderr);
                assert_eq!(
                    opening.matches(&format!("Add {dependency} to app")).count(),
                    1,
                    "{opening}"
                );
                if !no_color {
                    let raw = String::from_utf8_lossy(&terminal.stderr);
                    let style = console::Style::new().force_styling(true);
                    assert!(
                        raw.contains(&style.clone().bold().apply_to(&dependency).to_string()),
                        "{raw:?}"
                    );
                    assert!(
                        raw.contains(&style.dim().apply_to(&dependency).to_string()),
                        "{raw:?}"
                    );
                }
                let since = terminal.send(b"x\r");
                let rejected = terminal.frame(since, "✕", &label);
                assert!(
                    rejected.contains(&format!("│  {dependency} · mode")),
                    "{rejected}"
                );
                fixture.unchanged(&original, &before);
                terminal.send(b"\x7fok\r");
                assert!(terminal.finish().success(), "{}", plain(&terminal.stderr));
                assert!(terminal.stdout.is_empty());
                let stderr = plain(&terminal.stderr);
                let result = if existing {
                    format!("Saved answers for {dependency} to app.")
                } else {
                    format!("Added {dependency} to app.")
                };
                assert_eq!(stderr.matches(&result).count(), 1, "{stderr}");
                assert!(!stderr.contains('\u{1b}'), "{stderr:?}");
                if no_color {
                    let raw = String::from_utf8_lossy(&terminal.stderr);
                    for sequence in raw.split("\x1b[").skip(1) {
                        assert_ne!(
                            sequence.chars().find(|c| c.is_ascii_alphabetic()),
                            Some('m'),
                            "{sequence:?}"
                        );
                    }
                }
                assert_eq!(fixture.stored()["dependencies"], json!([reference]));
                assert_eq!(
                    fixture.stored()["answers"],
                    json!({reference: {"mode":"ok"}})
                );
                fixture.sources_unchanged();
                terminal.evidence(&format!(
                    "retained-identity-{}-{}-{}",
                    if narrow { 40 } else { 80 },
                    if no_color { "plain" } else { "styled" },
                    if existing { "existing" } else { "new" },
                ));
            }
        }
    }
}

#[test]
fn invocation_opening_uses_only_the_first_actual_channel_in_split_terminal_streams() {
    for narrow in [false, true] {
        for no_color in [false, true] {
            for (label, arguments, success, stdout_first) in [
                ("root-help", vec!["--help"], true, true),
                ("init-help", vec!["init", "--help"], true, true),
                ("add-help", vec!["add", "--help"], true, true),
                ("version", vec!["--version"], true, true),
                ("root-error", vec!["notreal"], false, false),
                (
                    "operation-error",
                    vec!["init", "--name", "UPPER"],
                    false,
                    false,
                ),
                (
                    "compact-success",
                    vec!["add", "../rules", "--non-interactive"],
                    true,
                    true,
                ),
            ] {
                let mut fixture = Fixture::new();
                fixture.source("rules", json!({}));
                let mut terminal = Session::spawn(
                    &fixture.app,
                    &arguments,
                    Settings {
                        narrow,
                        no_color,
                        require_terminals: true,
                        ..Default::default()
                    },
                );
                assert_eq!(terminal.finish().success(), success, "{label}");
                let stdout = plain(&terminal.stdout);
                let stderr = plain(&terminal.stderr);
                let (first, unused) = if stdout_first {
                    (&stdout, &stderr)
                } else {
                    (&stderr, &stdout)
                };
                assert!(
                    first.starts_with('\n') && !first.starts_with("\n\n"),
                    "{label}: {first:?}"
                );
                assert!(
                    unused.is_empty(),
                    "{label} leaked to unused stream: {unused:?}"
                );
                terminal.evidence(&format!(
                    "opening-{label}-{}-{}",
                    if narrow { 40 } else { 80 },
                    if no_color { "plain" } else { "styled" }
                ));
            }
        }
    }
}

#[test]
fn warning_before_result_error_or_guided_intro_claims_the_only_invocation_gap() {
    for narrow in [false, true] {
        for no_color in [false, true] {
            for outcome in ["result", "error", "guided"] {
                let mut fixture = Fixture::new();
                fixture.source(
                    "rules",
                    if outcome == "guided" {
                        json!({"q": {"type":"string"}})
                    } else {
                        json!({})
                    },
                );
                let source = fixture.root.path().join("rules");
                let contents = fs::read(source.join("layer.json")).unwrap();
                fs::write(
                    source.join("layer.yaml"),
                    if outcome == "error" {
                        b"[".as_slice()
                    } else {
                        &contents
                    },
                )
                .unwrap();
                let mut terminal = Session::spawn(
                    &fixture.app,
                    &["add", "../rules"],
                    Settings {
                        narrow,
                        no_color,
                        require_terminals: true,
                        ..Default::default()
                    },
                );
                if outcome == "guided" {
                    let question = field("rules", "q", None);
                    terminal.frame(0, "◆", &question);
                    terminal.edit(&question, "answer");
                    terminal.send(b"\r");
                }
                assert_eq!(terminal.finish().success(), outcome != "error");
                let stderr = plain(&terminal.stderr);
                let stdout = plain(&terminal.stdout);
                assert!(
                    stderr.starts_with(if no_color {
                        "\nWarning:"
                    } else {
                        "\n▲ Warning:"
                    }),
                    "{stderr:?}"
                );
                assert!(!stderr.starts_with("\n\n"));
                assert!(
                    !stdout.starts_with('\n'),
                    "warning already claimed opening: {stdout:?}"
                );
                if outcome == "result" {
                    assert!(stdout.contains("Added ../rules (rules) to app."));
                } else {
                    assert!(stdout.is_empty());
                }
                if outcome == "guided" {
                    assert!(stderr.contains("Add ../rules (rules) to app"));
                    assert!(!stderr.contains("\n\n●  Add"));
                    assert!(!stderr.contains("\n\n•  Add"));
                } else if outcome == "error" {
                    assert!(stderr.contains("Error:"));
                }
                terminal.evidence(&format!(
                    "opening-warning-{outcome}-{}-{}",
                    if narrow { 40 } else { 80 },
                    if no_color { "plain" } else { "styled" }
                ));
            }
        }
    }
}

fn question_field(
    layer: &str,
    id: &str,
    title: Option<&str>,
    suffix: &str,
    optional: bool,
) -> String {
    question_field_reference(&format!("../{layer}"), layer, id, title, suffix, optional)
}

fn question_field_reference(
    reference: &str,
    layer: &str,
    id: &str,
    title: Option<&str>,
    suffix: &str,
    optional: bool,
) -> String {
    let title = title.unwrap_or(id);
    format!(
        "{}{suffix}{}\n│  {} ({}){}",
        display(title),
        if optional { " (optional)" } else { "" },
        display(reference),
        display(layer),
        if title != id {
            format!(" · {}", display(id))
        } else {
            String::new()
        }
    )
}

#[test]
fn eligible_terminal_answer_files_never_open_sessions_for_complete_or_rejected_input() {
    let mut fixture = Fixture::new();
    fixture.source(
        "rules",
        json!({
            "q": {"choices":["old","new"]}, "saved": {"type":"boolean"},
            "optional": {"optional":true,"type":"integer"}
        }),
    );
    let original =
        br#"{"hydragen":"=0.1.0","name":"app","dependencies":["../rules"],"answers":{"../rules":{"saved":false}}}"#;
    let input = fixture.root.path().join("answers.json");
    for (label, contents, succeeds, cause) in [
        (
            "complete",
            r#"{"../rules":{"q":"old","saved":false}}"#,
            true,
            "",
        ),
        ("incomplete", "{}", false, "Missing answer"),
        ("malformed", "{", false, "Could not decode"),
        (
            "duplicate",
            r#"{"../rules":{"q":"old","\u0071":"new"}}"#,
            false,
            "duplicate",
        ),
        ("wrong-shape", r#"{"../rules":null}"#, false, "answer map"),
        (
            "required-empty",
            r#"{"../rules":{"q":""}}"#,
            false,
            "Required answer is empty",
        ),
        (
            "optional-invalid",
            r#"{"../rules":{"q":"old","optional":"bad"}}"#,
            false,
            "Invalid answer",
        ),
        (
            "unknown-layer",
            r#"{"../rules":{"q":"old"},"../other":{}}"#,
            false,
            "unrequested",
        ),
        (
            "unknown-question",
            r#"{"../rules":{"q":"old","unknown":7}}"#,
            false,
            "undefined question",
        ),
        (
            "schema-invalid",
            r#"{"../rules":{"q":"old","saved":0}}"#,
            false,
            "Invalid answer",
        ),
        (
            "enum-invalid",
            r#"{"../rules":{"q":"elsewhere"}}"#,
            false,
            "Invalid answer",
        ),
        (
            "conflict",
            r#"{"../rules":{"q":"old","saved":true}}"#,
            false,
            "Conflicting answers",
        ),
    ] {
        for route in ["file", "inline"] {
            fs::write(fixture.path(), original).unwrap();
            fs::write(&input, contents).unwrap();
            let before = fs::metadata(fixture.path()).unwrap();
            let inline = format!(" \t\r\n {contents}\n");
            let argument = if route == "inline" {
                inline.as_str()
            } else {
                input.to_str().unwrap()
            };
            let mut terminal = fixture.terminal(&["add", "../rules", "--answers", argument]);
            let status = terminal.finish();
            assert_eq!(
                status.exit_code(),
                if succeeds { 0 } else { 1 },
                "{label}: {}",
                plain(&terminal.stderr)
            );
            terminal.assert_compact();
            if succeeds {
                assert!(terminal.stderr.is_empty());
                assert_eq!(
                    plain(&terminal.stdout),
                    "\n✓ Saved answers for ../rules (rules) to app.\n"
                );
                assert_eq!(
                    fixture.stored()["answers"]["../rules"],
                    json!({"q":"old","saved":false})
                );
                assert_eq!(fixture.stored()["dependencies"], json!(["../rules"]));
                assert_eq!(
                    fs::metadata(fixture.path()).unwrap().permissions().mode(),
                    before.permissions().mode()
                );
            } else {
                assert!(terminal.stdout.is_empty());
                let error = plain(&terminal.stderr);
                assert!(error.contains(cause), "{label}: {error}");
                assert_eq!(
                    error.matches("No files were changed.").count(),
                    1,
                    "{error}"
                );
                fixture.unchanged(original, &before);
                if route == "inline" {
                    assert!(error.contains("--answers"), "{error}");
                    assert!(!error.contains("Answer file:"), "{error}");
                    assert!(!error.contains("Collected answer:"), "{error}");
                }
            }
            fixture.sources_unchanged();
            assert_eq!(fs::read_to_string(&input).unwrap(), contents);
            assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
            terminal.evidence(&format!("{route}-{label}"));
        }
    }
}

#[test]
fn legacy_and_old_plus_new_keys_refuse_before_guided_opening_or_questions() {
    for both in [false, true] {
        for no_color in [false, true] {
            let mut fixture = Fixture::new();
            fixture.source(
                "rules",
                json!({"q":{"title":"Do not ask","type":"boolean"}}),
            );
            let mut document = json!({"hydragen":"=0.1.0", "name":"app","dependencies":["../rules"],
                "answers":{"rules":{"q":false}}});
            if both {
                document["answers"]["../rules"] = json!({"q":true});
            }
            let original = document.to_string().into_bytes();
            fs::write(fixture.path(), &original).unwrap();
            let before = fs::metadata(fixture.path()).unwrap();
            let mut terminal = Session::spawn(
                &fixture.app,
                &["add", "../rules"],
                Settings {
                    no_color,
                    require_terminals: true,
                    ..Settings::default()
                },
            );
            assert_eq!(terminal.finish().exit_code(), 1);
            terminal.assert_compact();
            let error = plain(&terminal.stderr);
            assert!(error.contains("Answer group: 'rules'"), "{error}");
            assert!(error.contains("../rules"), "{error}");
            assert!(!error.contains("Do not ask"), "{error}");
            assert!(!error.contains("Add ../rules (rules) to app"), "{error}");
            fixture.unchanged(&original, &before);
            fixture.sources_unchanged();
            if no_color {
                assert_no_colour(&terminal.stderr);
            }
            terminal.evidence("legacy-answer-key-refusal");
        }
    }
}

#[test]
fn prompted_alias_readd_displays_and_persists_the_retained_reference_with_separate_name() {
    for no_color in [false, true] {
        let mut fixture = Fixture::new();
        fixture.source(
            "rules",
            json!({"q/~":{"title":"Choose mode","type":"boolean"}}),
        );
        let retained = "../rules/./";
        let document = json!({"hydragen":"=0.1.0", "name":"app","dependencies":[retained]});
        let original = document.to_string().into_bytes();
        fs::write(fixture.path(), &original).unwrap();
        let before = fs::metadata(fixture.path()).unwrap();
        let absolute = fixture.root.path().join("rules");
        let mut terminal = Session::spawn(
            &fixture.app,
            &["add", absolute.to_str().unwrap(), "../rules"],
            Settings {
                no_color,
                require_terminals: true,
                ..Settings::default()
            },
        );
        let label =
            question_field_reference(retained, "rules", "q/~", Some("Choose mode"), "", false);
        let frame = terminal.frame(0, "◆", &label);
        assert!(frame.contains("../rules/./ (rules)"), "{frame}");
        assert!(!frame.contains(absolute.to_str().unwrap()), "{frame}");
        assert!(plain(&terminal.stderr).contains("Add ../rules/./ (rules) to app"));
        fixture.unchanged(&original, &before);
        terminal.send(b"\r");
        assert!(terminal.finish().success(), "{}", plain(&terminal.stderr));
        assert!(terminal.stdout.is_empty());
        assert_eq!(fixture.stored()["dependencies"], json!([retained]));
        assert_eq!(fixture.stored()["answers"], json!({retained:{"q/~":false}}));
        fixture.sources_unchanged();
        assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
        if no_color {
            assert_no_colour(&terminal.stderr);
        }
        terminal.evidence("prompted-retained-answer-key");
    }
}

#[test]
fn missing_answer_gates_and_unanswerable_enum_remain_compact_in_real_terminals() {
    for control in ["non-interactive", "ci", "redirected-input"] {
        let mut fixture = Fixture::new();
        fixture.source("rules", json!({"q":{"type":"string"}}));
        let original = fs::read(fixture.path()).unwrap();
        let before = fs::metadata(fixture.path()).unwrap();
        let input = fixture.root.path().join("piped-answers");
        fs::write(&input, r#"{"rules":{"q":"must-not-be-read"}}"#).unwrap();
        let args = if control == "non-interactive" {
            vec!["add", "../rules", "--non-interactive"]
        } else {
            vec!["add", "../rules"]
        };
        let mut terminal = Session::spawn(
            &fixture.app,
            &args,
            Settings {
                ci: control == "ci",
                stdin: (control == "redirected-input").then_some(input.as_path()),
                require_terminals: control != "redirected-input",
                ..Settings::default()
            },
        );
        assert_eq!(terminal.finish().exit_code(), 1);
        terminal.assert_compact();
        assert!(terminal.stdout.is_empty());
        assert!(plain(&terminal.stderr).contains("Missing answer"));
        fixture.unchanged(&original, &before);
        terminal.evidence(&format!("gate-{control}"));
    }
    let mut fixture = Fixture::new();
    fixture.source("rules", json!({"q":{"enum":[0],"type":"string"}}));
    let original = fs::read(fixture.path()).unwrap();
    let before = fs::metadata(fixture.path()).unwrap();
    let mut terminal = fixture.terminal(&["add", "../rules"]);
    assert_eq!(terminal.finish().exit_code(), 1);
    terminal.assert_compact();
    assert!(plain(&terminal.stderr).contains("No admissible answer"));
    fixture.unchanged(&original, &before);
    terminal.evidence("unanswerable-enum");
}

#[test]
fn native_controls_preserve_typed_values_retry_constraints_and_follow_frozen_request_order() {
    let mut fixture = Fixture::new();
    let hostile = "payload\x1b[2J\n\u{202e}\\literal";
    let title = "Select\x1b[2J\n\u{202e}";
    let hostile_id = "z_hostile\n\u{202e}";
    fixture.source("b",json!({
        "a_enum":{"prompt":title,"description":hostile,
            "enum":[-1,false,0,null,{"host":"x"},["x"],"discard"],"not":{"type":["number","string"]}},
        "b_zero":{"choices":[0,1]},
        "c_empty":{"type":"string","optional":true,"default":"not-inserted"},
        "d_bool":{"type":"boolean"},
        "e_numeric":{"type":"integer","minimum":2},
        "f_json":{"type":"object","required":["host"],"additionalProperties":false,
            "properties":{"host":{"type":"string","minLength":1}}}
    }));
    fixture.source(
        "a",
        json!({
            "a_true":{"type":"boolean","const":true},
            hostile_id: {"choices":[hostile,""]}
        }),
    );
    let original = fs::read(fixture.path()).unwrap();
    let before = fs::metadata(fixture.path()).unwrap();
    let mut terminal = fixture.terminal(&["add", "../b", "../a", "../b/./"]);
    let enum_field = field("b", "a_enum", Some(title));
    let frame = terminal.frame(0, "◆", &enum_field);
    assert!(frame.contains("● false"), "{frame}");
    for absent in ["discard", "-1"] {
        assert!(!frame.contains(absent), "{frame}");
    }
    assert!(plain(&terminal.stderr).contains(&display(hostile).to_string()));
    assert!(!String::from_utf8_lossy(&terminal.stderr).contains("\x1b[2J"));
    assert!(!String::from_utf8_lossy(&terminal.stderr).contains('\u{202e}'));
    for _ in 0..2 {
        let since = terminal.send(b"\x1b[B");
        terminal.frame(since, "◆", &enum_field);
    }
    fixture.unchanged(&original, &before);
    let since = terminal.send(b"\r");
    terminal.frame(since, "◆", &field("b", "b_zero", None));
    let since = terminal.send(b"\r");
    terminal.frame(since, "◆", &question_field("b", "c_empty", None, "", true));
    let since = terminal.send(b"\r");
    terminal.frame(since, "◆", &field("b", "d_bool", None));
    assert!(plain(&terminal.stderr[since..]).contains("Skipped"));
    let since = terminal.send(b"\r"); // native No/false is an answer
    let number = question_field("b", "e_numeric", None, " (JSON number)", false);
    terminal.frame(since, "◆", &number);
    terminal.edit(&number, "01");
    let since = terminal.send(b"\r");
    terminal.frame(since, "✕", &number);
    fixture.unchanged(&original, &before);
    terminal.clear(&number, 2);
    terminal.edit(&number, "1");
    let since = terminal.send(b"\r");
    terminal.frame(since, "✕", &number);
    terminal.clear(&number, 1);
    terminal.edit(&number, "3");
    let since = terminal.send(b"\r");
    let object = question_field("b", "f_json", None, " (JSON value)", false);
    terminal.frame(since, "◆", &object);
    let duplicate = r#"{"host":"a","host":"b"}"#;
    terminal.edit(&object, duplicate);
    let since = terminal.send(b"\r");
    let frame = terminal.frame(since, "✕", &object);
    assert!(frame.contains("duplicate"), "{frame}");
    terminal.clear(&object, duplicate.chars().count());
    terminal.edit(&object, "{}");
    let since = terminal.send(b"\r");
    terminal.frame(since, "✕", &object);
    terminal.clear(&object, 2);
    terminal.edit(&object, r#"{"host":"local"}"#);
    let since = terminal.send(b"\r");
    terminal.frame(since, "◆", &field("a", "a_true", None));
    let since = terminal.send(b"\r"); // const true rejects native No
    terminal.frame(since, "◆", &field("a", "a_true", None));
    let rejected = plain(&terminal.stderr[since..]);
    assert!(rejected.contains("Answer rejected"), "{rejected}");
    assert!(String::from_utf8_lossy(&terminal.stderr[since..]).contains("\x1b[31m"));
    fixture.unchanged(&original, &before);
    let since = terminal.send(b"y");
    let last = field("a", hostile_id, None);
    terminal.frame(since, "◆", &last);
    let _ = terminal.send(b"\r");
    assert!(terminal.finish().success(), "{}", plain(&terminal.stderr));
    assert!(terminal.stdout.is_empty());
    let stderr = plain(&terminal.stderr);
    assert!(!stderr.contains("Hydragen"));
    assert_eq!(
        stderr.matches("Add ../b (b) and ../a (a) to app").count(),
        1,
        "{stderr}"
    );
    assert_eq!(stderr.matches("Dependencies updated for app.").count(), 1);
    assert!(!String::from_utf8_lossy(&terminal.stderr).contains("\x1b[2J"));
    assert!(!String::from_utf8_lossy(&terminal.stderr).contains('\u{202e}'));
    let stored = fixture.stored();
    assert_eq!(stored["dependencies"], json!(["../b", "../a"]));
    assert_eq!(
        stored["answers"]["../b"],
        json!({
            "a_enum":{"host":"x"},"b_zero":0,"d_bool":false,
            "e_numeric":3,"f_json":{"host":"local"}
        })
    );
    assert_eq!(
        stored["answers"]["../a"],
        json!({"a_true":true,hostile_id:hostile})
    );
    assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
    fixture.sources_unchanged();
    terminal.evidence("native-controls-and-corrections");
    drop(terminal);
    // A rerun with complete saved values is compact even in an eligible terminal.
    let mut terminal = fixture.terminal(&["add", "../b", "../a", "--answers", "{}"]);
    assert!(terminal.finish().success());
    terminal.assert_compact();
    assert!(terminal.stderr.is_empty());
    assert!(plain(&terminal.stdout).starts_with("\nℹ No changes needed"));
    terminal.evidence("native-rerun-noop");
}

#[test]
fn escape_and_ctrl_c_after_progress_across_sources_cancel_once_without_any_staging() {
    for (label, key, no_color) in [
        ("escape", b"\x1b".as_slice(), false),
        ("ctrl-c", b"\x03".as_slice(), false),
        ("escape-plain", b"\x1b".as_slice(), true),
        ("ctrl-c-plain", b"\x03".as_slice(), true),
    ] {
        let mut fixture = Fixture::new();
        for source in ["b", "a"] {
            fixture.source(
                source,
                json!({"z":{"type":"string"},"a":{"type":"string","optional":true}}),
            );
        }
        let original = fs::read(fixture.path()).unwrap();
        let before = fs::metadata(fixture.path()).unwrap();
        let mut terminal = Session::spawn(
            &fixture.app,
            &["add", "../b", "../a"],
            Settings {
                no_color,
                require_terminals: true,
                ..Settings::default()
            },
        );
        terminal.frame(0, "◆", &question_field("b", "a", None, "", true));
        for (layer, id, next_layer, next_id) in [
            ("b", "a", "b", "z"),
            ("b", "z", "a", "a"),
            ("a", "a", "a", "z"),
        ] {
            let current = question_field(layer, id, None, "", id == "a");
            if id != "a" {
                terminal.edit(&current, "accepted-in-memory");
            }
            let since = terminal.send(b"\r");
            terminal.frame(
                since,
                "◆",
                &question_field(next_layer, next_id, None, "", next_id == "a"),
            );
            fixture.unchanged(&original, &before);
        }
        let _ = terminal.send(key);
        assert_eq!(terminal.finish().exit_code(), 1);
        assert!(terminal.stdout.is_empty());
        let stderr = plain(&terminal.stderr);
        assert_eq!(
            stderr.matches("Layer addition cancelled.").count(),
            1,
            "{stderr}"
        );
        assert_eq!(
            stderr.matches("No files were changed.").count(),
            1,
            "{stderr}"
        );
        assert!(!stderr.contains("Error:"), "{stderr}");
        assert!(!stderr.contains("Dependencies updated"), "{stderr}");
        if no_color {
            assert_no_colour(&terminal.stderr);
        } else {
            assert!(String::from_utf8_lossy(&terminal.stderr).contains("\x1b[31m"));
        }
        fixture.unchanged(&original, &before);
        terminal.evidence(&format!("cancel-after-progress-{label}"));
    }
}

#[test]
fn physical_stdin_loss_after_progress_is_an_io_error_not_cancel_or_synthetic_submit() {
    let mut fixture = Fixture::new();
    fixture.source(
        "rules",
        json!({"a":{"type":"string"},"z":{"choices":["must-not-submit"]}}),
    );
    let original = fs::read(fixture.path()).unwrap();
    let before = fs::metadata(fixture.path()).unwrap();
    let mut input = Input::new();
    let input_path = input.pair.master.tty_name().unwrap();
    let mut terminal = Session::spawn(
        &fixture.app,
        &["add", "../rules"],
        Settings {
            stdin: Some(&input_path),
            require_terminals: true,
            ..Settings::default()
        },
    );
    terminal.frame(0, "◆", &field("rules", "a", None));
    for character in "accepted".chars() {
        let mut bytes = [0; 4];
        let since = terminal.send_on(&mut input, character.encode_utf8(&mut bytes).as_bytes());
        terminal.frame(since, "◆", &field("rules", "a", None));
    }
    let since = terminal.send_on(&mut input, b"\r");
    terminal.frame(since, "◆", &field("rules", "z", None));
    terminal.dedicated_ready(input.pair.master.as_ref());
    fixture.unchanged(&original, &before);
    // Close every master-side stdin handle; stderr and its protected terminal stay usable.
    // Neither this File writer nor the pair injects Enter/EOT on Drop.
    drop(input);
    assert_eq!(terminal.finish().exit_code(), 1);
    assert!(terminal.stdout.is_empty());
    let stderr = plain(&terminal.stderr);
    assert!(
        stderr.contains("Could not collect layer answers."),
        "{stderr}"
    );
    assert!(!stderr.contains("cancelled"), "{stderr}");
    assert_eq!(
        stderr.matches("No files were changed.").count(),
        1,
        "{stderr}"
    );
    fixture.unchanged(&original, &before);
    terminal.evidence("physical-input-loss-after-progress");
}

#[test]
fn narrow_colour_disabled_long_enum_scrolls_natively_with_complete_labels_and_wrapping() {
    let mut fixture = Fixture::new();
    let choices = (0..12)
        .map(|index| format!("variant-{index:02}-with-a-long-readable-label"))
        .collect::<Vec<_>>();
    let title = "Choose a variant with enough context to wrap at forty columns";
    let id = "variant_identifier_with_enough_context_to_wrap\n\u{202e}";
    fixture.source("rules", json!({id:{"title":title,"choices":choices}}));
    let label = field("rules", id, Some(title));
    let original = fs::read(fixture.path()).unwrap();
    let before = fs::metadata(fixture.path()).unwrap();
    let mut terminal = Session::spawn(
        &fixture.app,
        &["add", "../rules"],
        Settings {
            narrow: true,
            no_color: true,
            require_terminals: true,
            ..Settings::default()
        },
    );
    let first = terminal.frame(0, "◆", &label);
    assert!(
        first.contains(&format!("│  ../rules (rules) · {}", display(id))),
        "{first}"
    );
    assert!(!first.contains(['—', '\u{202e}']), "{first}");
    assert!(first.contains(&choices[0]), "{first}");
    assert!(
        !first.contains(&choices[11]),
        "Native row limit should hide the tail initially: {first}"
    );
    let mut last = first;
    for _ in 0..11 {
        let since = terminal.send(b"\x1b[B");
        last = terminal.frame(since, "◆", &label);
        fixture.unchanged(&original, &before);
    }
    assert!(last.contains(&format!("● {}", choices[11])), "{last}");
    assert!(last.contains(title), "{last}");
    let _ = terminal.send(b"\r");
    assert!(terminal.finish().success(), "{}", plain(&terminal.stderr));
    assert!(terminal.stdout.is_empty());
    // Native cursor movement/erasure must remain available without colour.
    // Match the existing init contract: reject SGR styling, not all ANSI.
    let raw = String::from_utf8_lossy(&terminal.stderr);
    for sequence in raw.split("\x1b[").skip(1) {
        assert_ne!(
            sequence.chars().find(|ch| ch.is_ascii_alphabetic()),
            Some('m'),
            "NO_COLOR must disable SGR styling: {sequence:?}"
        );
    }
    assert!(!plain(&terminal.stderr).contains("Skipped"));
    assert_eq!(fixture.stored()["answers"]["../rules"][id], choices[11]);
    fixture.sources_unchanged();
    terminal.evidence("narrow-no-colour-long-enum");
}

#[test]
fn required_text_controls_reject_blank_before_parsing_in_styled_and_plain_frames() {
    for (no_color, narrow) in [(false, false), (true, false), (false, true), (true, true)] {
        for (definition, suffix, answer, expected) in [
            (json!({"type":"string"}), "", "  ", json!("  ")),
            (json!({"type":"integer"}), " (JSON number)", "0", json!(0)),
            (json!({}), " (JSON value)", "null", json!(null)),
        ] {
            let mut fixture = Fixture::new();
            let mut definition = definition;
            definition["title"] = json!("What should this project use?");
            fixture.source("rules", json!({"q":definition}));
            let original = fs::read(fixture.path()).unwrap();
            let before = fs::metadata(fixture.path()).unwrap();
            let label = question_field(
                "rules",
                "q",
                Some("What should this project use?"),
                suffix,
                false,
            );
            let mut terminal = Session::spawn(
                &fixture.app,
                &["add", "../rules"],
                Settings {
                    no_color,
                    narrow,
                    require_terminals: true,
                    ..Settings::default()
                },
            );
            let first = terminal.frame(0, "◆", &label);
            assert!(first.contains("│  ../rules (rules) · q"), "{first}");
            let opening = plain(&terminal.stderr);
            assert!(
                opening.starts_with("\n●  Add ../rules (rules) to app\n")
                    || opening.starts_with("\n•  Add ../rules (rules) to app\n"),
                "Exactly one leading blank line before the native introduction: {opening:?}"
            );
            assert!(terminal.stdout.is_empty());
            assert_eq!(
                opening.matches("Add ../rules (rules) to app").count(),
                1,
                "{opening}"
            );
            assert!(!opening.contains("Hydragen"), "{opening}");
            assert!(!opening.contains(env!("CARGO_PKG_VERSION")), "{opening}");
            assert!(
                !opening
                    .chars()
                    .any(|c| ('\u{2800}'..='\u{28ff}').contains(&c)),
                "{opening}"
            );
            assert!(!opening.contains("Enter accepts"));
            assert!(!opening.contains("Answer each required question."));
            assert!(!opening.contains("empty text is a string answer"));
            let since = terminal.send(b"\r");
            let rejected = terminal.frame(since, "✕", &label);
            assert!(rejected.contains("Enter a non-empty answer"), "{rejected}");
            assert!(!rejected.contains("strict JSON"), "{rejected}");
            fixture.unchanged(&original, &before);
            if suffix == " (JSON value)" {
                terminal.edit(&label, "\"\"");
                let since = terminal.send(b"\r");
                let rejected = terminal.frame(since, "✕", &label);
                assert!(rejected.contains("this question is required"), "{rejected}");
                terminal.clear(&label, 2);
            }
            terminal.edit(&label, answer);
            let _ = terminal.send(b"\r");
            assert!(terminal.finish().success(), "{}", plain(&terminal.stderr));
            assert!(terminal.stdout.is_empty());
            assert_eq!(fixture.stored()["answers"]["../rules"]["q"], expected);
            let stderr = plain(&terminal.stderr);
            assert!(!stderr.contains("empty text is a string answer"));
            assert_eq!(stderr.matches("Added ../rules (rules) to app.").count(), 1);
            if no_color {
                assert_no_colour(&terminal.stderr);
            }
            terminal.evidence(&format!(
                "required-{}-{}-{}",
                if no_color { "plain" } else { "styled" },
                if narrow { 40 } else { 80 },
                suffix.len()
            ));
        }
    }
}

fn assert_no_colour(bytes: &[u8]) {
    for sequence in String::from_utf8_lossy(bytes).split("\x1b[").skip(1) {
        assert_ne!(
            sequence.chars().find(|ch| ch.is_ascii_alphabetic()),
            Some('m'),
            "{sequence:?}"
        );
    }
}

#[test]
fn guided_optional_skips_format_noncanonical_destination_then_repeat_without_writes() {
    for no_color in [false, true] {
        let mut fixture = Fixture::new();
        fixture.source(
            "rules",
            json!({
                "a_text":{"optional":true,"type":"string"},
                "b_flag":{"optional":true,"type":"boolean"}
            }),
        );
        fs::write(
            fixture.path(),
            "{ \"dependencies\": [\"../rules\"], \"name\": \"app\", \"hydragen\": \"=0.1.0\" }\r\n",
        )
        .unwrap();
        let canonical =
            b"{\n  \"name\": \"app\",\n  \"hydragen\": \"=0.1.0\",\n  \"dependencies\": [\n    \"../rules\"\n  ]\n}\n";
        for formatting in [true, false] {
            let original = fs::read(fixture.path()).unwrap();
            let before = fs::metadata(fixture.path()).unwrap();
            let mut terminal = Session::spawn(
                &fixture.app,
                &["add", "../rules"],
                Settings {
                    no_color,
                    require_terminals: true,
                    ..Settings::default()
                },
            );
            terminal.frame(0, "◆", &question_field("rules", "a_text", None, "", true));
            fixture.unchanged(&original, &before);
            let since = terminal.send(b"\r");
            let frame = terminal.frame(
                since,
                "◆",
                &question_field("rules", "b_flag", None, "", true),
            );
            assert!(frame.contains("● Skip (Leave unanswered)"), "{frame}");
            fixture.unchanged(&original, &before);
            terminal.send(b"\r");
            assert!(terminal.finish().success(), "{}", plain(&terminal.stderr));
            assert!(terminal.stdout.is_empty());
            let stderr = plain(&terminal.stderr);
            let expected = if formatting {
                "Formatted layer manifest for app."
            } else {
                "No changes needed: ../rules (rules) is already a dependency of app."
            };
            assert_eq!(stderr.matches(expected).count(), 1, "{stderr}");
            assert_eq!(
                stderr.matches("Formatted layer manifest").count(),
                usize::from(formatting)
            );
            assert_eq!(
                stderr.matches("No changes needed:").count(),
                usize::from(!formatting)
            );
            assert!(!stderr.contains("Saved answers"));
            assert!(!stderr.contains("Answers saved"));
            assert!(stderr.contains("Skipped"), "{stderr}");
            assert_eq!(fs::read(fixture.path()).unwrap(), canonical);
            assert_eq!(
                fixture.stored(),
                json!({"name":"app","hydragen":"=0.1.0","dependencies":["../rules"]}),
                "Skipping must not persist an answer group or skip marker"
            );
            let after = fs::metadata(fixture.path()).unwrap();
            assert_eq!(after.permissions().mode(), before.permissions().mode());
            if formatting {
                assert_ne!(after.ino(), before.ino());
            } else {
                fixture.unchanged(&original, &before);
            }
            fixture.sources_unchanged();
            assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
            if no_color {
                assert_no_colour(&terminal.stderr);
            }
            terminal.evidence(&format!(
                "optional-skips-{}-{}",
                if formatting {
                    "formatted"
                } else {
                    "canonical-noop"
                },
                if no_color { "plain" } else { "styled" }
            ));
        }
    }
}

#[test]
fn optional_text_omission_preserves_intentional_values_and_repeat_skips_are_true_noops() {
    let mut fixture = Fixture::new();
    fixture.source(
        "rules",
        json!({
            "a_text":{"optional":true,"type":"string","minLength":2},
            "b_number":{"optional":true,"type":"integer"},
            "c_json":{"optional":true},
            "d_empty_value":{"optional":true},
            "e_spaces":{"optional":true,"type":"string"},
            "f_zero":{"optional":true,"type":"number"},
            "g_null":{"optional":true}
        }),
    );
    let mut terminal = fixture.terminal(&["add", "../rules"]);
    let entries = [
        ("a_text", "", ""),
        ("b_number", " (JSON number)", ""),
        ("c_json", " (JSON value)", ""),
        ("d_empty_value", " (JSON value)", "\"\""),
        ("e_spaces", "", "  "),
        ("f_zero", " (JSON number)", "0"),
        ("g_null", " (JSON value)", "null"),
    ];
    let mut since = 0;
    for (id, suffix, value) in entries {
        let label = question_field("rules", id, None, suffix, true);
        let frame = terminal.frame(since, "◆", &label);
        assert!(
            frame.contains("Clear the field and press Enter to skip."),
            "{frame}"
        );
        if id == "a_text" {
            terminal.edit(&label, "x");
            let rejected_since = terminal.send(b"\r");
            let rejected = terminal.frame(rejected_since, "✕", &label);
            assert!(
                rejected.contains("or clear the field and press Enter to skip."),
                "{rejected}"
            );
            terminal.clear(&label, 1);
        }
        terminal.edit(&label, value);
        since = terminal.send(b"\r");
    }
    assert!(terminal.finish().success(), "{}", plain(&terminal.stderr));
    assert!(terminal.stdout.is_empty());
    assert_eq!(
        fixture.stored()["answers"]["../rules"],
        json!({
            "d_empty_value":"","e_spaces":"  ","f_zero":0,"g_null":null
        })
    );
    assert!(plain(&terminal.stderr).contains("Skipped"));
    terminal.evidence("optional-text-values-and-skips");
    drop(terminal);
    let original = fs::read(fixture.path()).unwrap();
    let before = fs::metadata(fixture.path()).unwrap();
    for no_color in [false, true] {
        let mut terminal = Session::spawn(
            &fixture.app,
            &["add", "../rules"],
            Settings {
                no_color,
                require_terminals: true,
                ..Settings::default()
            },
        );
        let mut since = 0;
        for (id, suffix, _) in entries.into_iter().take(3) {
            terminal.frame(since, "◆", &question_field("rules", id, None, suffix, true));
            since = terminal.send(b"\r");
        }
        assert!(terminal.finish().success(), "{}", plain(&terminal.stderr));
        fixture.unchanged(&original, &before);
        assert!(terminal.stdout.is_empty());
        let stderr = plain(&terminal.stderr);
        assert_eq!(stderr.matches("No changes needed:").count(), 1, "{stderr}");
        assert!(!stderr.contains("Answers saved"));
        if no_color {
            assert_no_colour(&terminal.stderr);
        }
        terminal.evidence(if no_color {
            "repeat-skips-plain-noop"
        } else {
            "repeat-skips-styled-noop"
        });
    }
}

#[test]
fn optional_selectors_initially_skip_without_colliding_with_words_empty_values_or_booleans() {
    let mut fixture = Fixture::new();
    let choices = json!(["Skip", "Skipped", ""]);
    fixture.source(
        "rules",
        json!({
            "a_skip_word":{"optional":true,"choices":choices},
            "b_skipped_word":{"optional":true,"choices":choices},
            "c_empty_value":{"optional":true,"choices":choices},
            "d_false":{"optional":true,"type":"boolean"},
            "e_true":{"optional":true,"type":"boolean"},
            "f_skip_bool":{"optional":true,"type":"boolean"}
        }),
    );
    fixture.source("empty", json!({"q":{"optional":true,"enum":[]}}));
    let mut terminal = fixture.terminal(&["add", "../rules", "../empty"]);
    let original = fs::read(fixture.path()).unwrap();
    let before = fs::metadata(fixture.path()).unwrap();
    let mut since = 0;
    for (layer, id, up) in [
        ("rules", "a_skip_word", 3),
        ("rules", "b_skipped_word", 2),
        ("rules", "c_empty_value", 1),
        ("rules", "d_false", 2),
        ("rules", "e_true", 1),
        ("rules", "f_skip_bool", 0),
        ("empty", "q", 0),
    ] {
        let label = question_field(layer, id, None, "", true);
        let frame = terminal.frame(since, "◆", &label);
        assert!(frame.contains("● Skip (Leave unanswered)"), "{frame}");
        if layer == "empty" {
            assert!(!frame.contains("○ "), "{frame}");
        }
        for _ in 0..up {
            since = terminal.send(b"\x1b[A");
            terminal.frame(since, "◆", &label);
        }
        fixture.unchanged(&original, &before);
        since = terminal.send(b"\r");
    }
    assert!(terminal.finish().success(), "{}", plain(&terminal.stderr));
    assert!(terminal.stdout.is_empty());
    assert_eq!(
        fixture.stored()["answers"],
        json!({"../rules":{
            "a_skip_word":"Skip","b_skipped_word":"Skipped","c_empty_value":"","d_false":false,"e_true":true
        }})
    );
    fixture.sources_unchanged();
    terminal.evidence("optional-native-selectors");
}

#[test]
fn actual_init_frames_retain_required_optional_skip_and_completion_parity() {
    for no_color in [false, true] {
        let fixture = Fixture::new();
        fs::remove_file(fixture.path()).unwrap();
        // A directly declared, name-only author keeps these parity frames
        // deterministic without changing init discovery or selector defaults.
        fs::write(
            fixture.app.join("package.json"),
            r#"{"author":"Hydragen parity fixture team"}"#,
        )
        .unwrap();
        let mut terminal = Session::spawn(
            &fixture.app,
            &["init"],
            Settings {
                no_color,
                require_terminals: true,
                ..Settings::default()
            },
        );
        terminal.frame(0, "◆", "Name");
        terminal.edit("Name", "Bad");
        let since = terminal.send(b"\r");
        let frame = terminal.frame(since, "✕", "Name");
        assert!(frame.contains("Use lowercase"), "{frame}");
        terminal.clear("Name", 3);
        terminal.edit("Name", "example");
        let since = terminal.send(b"\r");
        terminal.frame(since, "◆", "Author (optional)");
        let since = terminal.send(b"\r");
        terminal.frame(since, "◆", "Author email (optional)");
        let since = terminal.send(b"\r");
        terminal.frame(since, "◆", "Author URL (optional)");
        let since = terminal.send(b"\r");
        terminal.frame(since, "◆", "Description (optional)");
        terminal.edit("Description (optional)", " ");
        let since = terminal.send(b"\r");
        let frame = terminal.frame(since, "✕", "Description (optional)");
        assert!(
            frame.contains("or clear the field and press Enter to skip."),
            "{frame}"
        );
        terminal.clear("Description (optional)", 1);
        let since = terminal.send(b"\r");
        terminal.frame(since, "◆", "Layer manifest format");
        let _ = terminal.send(b"\r");
        assert!(terminal.finish().success(), "{}", plain(&terminal.stderr));
        let stderr = plain(&terminal.stderr);
        assert!(stderr.contains("Skipped"), "{stderr}");
        assert_eq!(
            stderr
                .matches("Layer initialised, layer manifest created at: layer.yaml")
                .count(),
            1
        );
        assert!(terminal.stdout.is_empty());
        if no_color {
            assert_no_colour(&terminal.stderr);
        }
        terminal.evidence(if no_color {
            "init-parity-plain"
        } else {
            "init-parity-styled"
        });
        drop(terminal);
        fs::remove_file(fixture.app.join("layer.yaml")).unwrap();
        let mut terminal = Session::spawn(
            &fixture.app,
            &["init"],
            Settings {
                no_color,
                require_terminals: true,
                ..Settings::default()
            },
        );
        terminal.frame(0, "◆", "Name");
        let _ = terminal.send(b"\x1b");
        assert_eq!(terminal.finish().exit_code(), 1);
        let stderr = plain(&terminal.stderr);
        assert_eq!(stderr.matches("Layer initialisation cancelled.").count(), 1);
        assert_eq!(stderr.matches("No files were changed.").count(), 1);
        assert!(!fixture.app.join("layer.yaml").exists());
        if no_color {
            assert_no_colour(&terminal.stderr);
        }
        terminal.evidence(if no_color {
            "init-cancel-plain"
        } else {
            "init-cancel-styled"
        });
    }
}

#[test]
fn inline_grammar_and_vertical_groups_stay_distinct_at_review_widths() {
    for columns in [40, 60, 80] {
        for no_color in [false, true] {
            for outcome in ["answers", "groups", "failures"] {
                let mut fixture = Fixture::new();
                let mut document = json!({"name":"app", "hydragen":"=0.1.0"});
                for name in ["tooling", "rules", "ui"] {
                    fixture.source(
                        name,
                        if outcome == "answers" {
                            json!({"q":{"title":"Choose a value","enum":["yes"]}})
                        } else {
                            json!({})
                        },
                    );
                }
                if outcome == "answers" {
                    document["dependencies"] = json!(["../tooling", "../rules", "../ui"]);
                } else if outcome == "groups" {
                    document["dependencies"] = json!(["../rules"]);
                }
                fs::write(fixture.path(), document.to_string()).unwrap();
                let args = if outcome == "failures" {
                    vec!["add", "../missing-one", "../missing-two"]
                } else {
                    vec!["add", "../tooling", "../rules", "../ui", "../tooling"]
                };
                let mut terminal = Session::spawn(
                    &fixture.app,
                    &args,
                    Settings {
                        columns: Some(columns),
                        no_color,
                        require_terminals: true,
                        ..Default::default()
                    },
                );
                if outcome == "answers" {
                    let mut since = 0;
                    for name in ["tooling", "rules", "ui"] {
                        terminal.frame(since, "◆", &field(name, "q", Some("Choose a value")));
                        since = terminal.send(b"\r");
                    }
                }
                let status = terminal.finish();
                assert_eq!(status.success(), outcome != "failures");
                let stdout = plain(&terminal.stdout);
                let stderr = plain(&terminal.stderr);
                match outcome {
                    "answers" => {
                        assert!(stdout.is_empty());
                        assert!(
                            stderr.contains(
                                "Add ../tooling (tooling), ../rules (rules), and ../ui (ui) to app"
                            ),
                            "{stderr}"
                        );
                        assert!(
                            stderr.contains("Saved answers for ../tooling (tooling), ../rules (rules), and ../ui (ui) to app."),
                            "{stderr}"
                        );
                        assert_eq!(
                            fixture.stored()["answers"],
                            json!({
                                "../tooling":{"q":"yes"}, "../rules":{"q":"yes"}, "../ui":{"q":"yes"}
                            })
                        );
                    }
                    "groups" => {
                        assert!(stderr.is_empty());
                        assert!(
                            stdout.contains("Added (2)\n  ../tooling (tooling)\n  ../ui (ui)"),
                            "{stdout}"
                        );
                        assert!(
                            stdout.contains("Already present (1)\n  ../rules (rules)"),
                            "{stdout}"
                        );
                        assert!(!stdout.contains("tooling and ui"));
                    }
                    _ => {
                        assert!(stdout.is_empty());
                        let headline = stderr
                            .trim_start_matches('\n')
                            .split_once("\n\n")
                            .expect("logical headline followed by source groups")
                            .0;
                        assert_eq!(
                            headline.split_whitespace().collect::<Vec<_>>().join(" "),
                            if no_color {
                                "Error: Dependency checks failed (2 errors)."
                            } else {
                                "✕ Error: Dependency checks failed (2 errors)."
                            },
                            "{stderr}"
                        );
                        assert!(stderr.contains("../missing-one"), "{stderr}");
                        assert!(stderr.contains("../missing-two"), "{stderr}");
                        assert_eq!(
                            stderr.matches("Could not resolve local directory").count(),
                            2,
                            "{stderr}"
                        );
                        assert_eq!(stderr.matches("No files were changed.").count(), 1);
                        assert!(
                            stderr.find("../missing-one").unwrap()
                                < stderr.find("../missing-two").unwrap()
                        );
                        assert_eq!(fixture.stored(), document);
                    }
                }
                if no_color {
                    assert_no_colour(&terminal.stderr);
                    assert_no_colour(&terminal.stdout);
                }
                terminal.evidence(&format!("inline-list-{outcome}-{columns}-{no_color}"));
            }
        }
    }
}

#[test]
fn guided_add_and_answer_only_completions_end_at_one_concise_outro() {
    for narrow in [false, true] {
        for no_color in [false, true] {
            for kind in ["added", "answer-only", "batch-answer-only"] {
                let mut fixture = Fixture::new();
                let title = "Which button variant?";
                let question = json!({
                    "button_variant":{"title":title,"enum":["primary","secondary"]}
                });
                fixture.source("layer-a", question.clone());
                let batch = kind == "batch-answer-only";
                let mut document = json!({"name":"layer-b","hydragen":"=0.1.0"});
                let mut args = vec!["add", "../layer-a"];
                if kind != "added" {
                    document["dependencies"] = json!(["../layer-a"]);
                }
                if batch {
                    fixture.source("layer-c", question);
                    document["dependencies"] = json!(["../layer-a", "../layer-c"]);
                    args.extend(["../layer-c", "../layer-a/./"]);
                }
                fs::write(fixture.path(), document.to_string()).unwrap();
                let original = fs::read(fixture.path()).unwrap();
                let before = fs::metadata(fixture.path()).unwrap();
                let mut terminal = Session::spawn(
                    &fixture.app,
                    &args,
                    Settings {
                        narrow,
                        no_color,
                        require_terminals: true,
                        ..Default::default()
                    },
                );
                terminal.frame(0, "◆", &field("layer-a", "button_variant", Some(title)));
                fixture.unchanged(&original, &before);
                let since = terminal.send(b"\r");
                if batch {
                    terminal.frame(since, "◆", &field("layer-c", "button_variant", Some(title)));
                    fixture.unchanged(&original, &before);
                    terminal.send(b"\r");
                }
                assert!(terminal.finish().success(), "{}", plain(&terminal.stderr));
                assert!(terminal.stdout.is_empty());
                let stderr = plain(&terminal.stderr);
                let expected = match kind {
                    "added" => "Added ../layer-a (layer-a) to layer-b.",
                    "answer-only" => "Saved answers for ../layer-a (layer-a) to layer-b.",
                    _ => {
                        "Saved answers for ../layer-a (layer-a) and ../layer-c (layer-c) to layer-b."
                    }
                };
                let (_, outro) = stderr.rsplit_once("\n└  ").expect("guided outro");
                assert_eq!(
                    outro.trim(),
                    format!("{}{expected}", if no_color { "" } else { "✓ " }),
                    "{stderr}"
                );
                assert_eq!(stderr.matches(expected).count(), 1, "{stderr}");
                assert!(!stderr.contains("Answers saved"));
                assert!(!stderr.contains("Already present"));
                assert!(!stderr.contains("No changes needed"));
                assert!(!outro.contains("primary"));
                let stored = fixture.stored();
                document["dependencies"] = if batch {
                    json!(["../layer-a", "../layer-c"])
                } else {
                    json!(["../layer-a"])
                };
                document["answers"] = json!({"../layer-a":{"button_variant":"primary"}});
                if batch {
                    document["answers"]["../layer-c"] = json!({"button_variant":"primary"});
                }
                assert_eq!(stored, document);
                assert_eq!(
                    fs::metadata(fixture.path()).unwrap().permissions().mode(),
                    before.permissions().mode()
                );
                fixture.sources_unchanged();
                assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
                if no_color {
                    assert_no_colour(&terminal.stderr);
                }
                terminal.evidence(&format!(
                    "concise-{kind}-{}-{}",
                    if narrow { 40 } else { 80 },
                    if no_color { "plain" } else { "styled" }
                ));
            }
        }
    }
}
