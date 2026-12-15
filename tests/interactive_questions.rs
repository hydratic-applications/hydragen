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
        fs::write(app.join("layer.json"), r#"{"name":"app"}"#).unwrap();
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
        let bytes = json!({
            "name": name, "questions": questions,
            // Direct collection must not traverse an unavailable transitive path.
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
    let mut label = format!("{} / {}", display(layer), display(id));
    if let Some(title) = title {
        label.push_str(&format!(" — {}", display(title)));
    }
    label
}

#[test]
fn eligible_terminal_answer_files_never_open_sessions_for_complete_or_rejected_input() {
    let mut fixture = Fixture::new();
    fixture.source(
        "rules",
        json!({
            "q": {"choices":["old","new"]}, "saved": {"type":"boolean"}
        }),
    );
    let original = br#"{"name":"app","answers":{"rules":{"saved":false}}}"#;
    let input = fixture.root.path().join("answers.json");
    for (label, contents, succeeds, cause) in [
        (
            "complete",
            r#"{"rules":{"q":"old","saved":false}}"#,
            true,
            "",
        ),
        ("incomplete", "{}", false, "Missing answer"),
        ("malformed", "{", false, "Could not decode"),
        (
            "duplicate",
            r#"{"rules":{"q":"old","\u0071":"new"}}"#,
            false,
            "duplicate",
        ),
        ("wrong-shape", r#"{"rules":null}"#, false, "answer map"),
        (
            "unknown-layer",
            r#"{"rules":{"q":"old"},"other":{}}"#,
            false,
            "unrequested",
        ),
        (
            "unknown-question",
            r#"{"rules":{"q":"old","unknown":7}}"#,
            false,
            "undefined question",
        ),
        (
            "schema-invalid",
            r#"{"rules":{"q":"old","saved":0}}"#,
            false,
            "Invalid answer",
        ),
        (
            "enum-invalid",
            r#"{"rules":{"q":"elsewhere"}}"#,
            false,
            "Invalid answer",
        ),
        (
            "conflict",
            r#"{"rules":{"q":"old","saved":true}}"#,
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
                    "✓ Added rules to app.\n\nAnswers saved (1)\n  rules\n"
                );
                assert_eq!(
                    fixture.stored()["answers"]["rules"],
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
        "c_empty":{"type":"string","default":"not-inserted"},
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
    terminal.frame(since, "◆", "b / b_zero");
    let since = terminal.send(b"\r");
    terminal.frame(since, "◆", "b / c_empty");
    let since = terminal.send(b"\r");
    terminal.frame(since, "◆", "b / d_bool");
    assert!(plain(&terminal.stderr[since..]).contains("\"\""));
    assert!(!plain(&terminal.stderr).contains("Skipped"));
    let since = terminal.send(b"\r"); // native No/false is an answer
    terminal.frame(since, "◆", "b / e_numeric (JSON number)");
    let number = "b / e_numeric (JSON number)";
    terminal.edit(number, "01");
    let since = terminal.send(b"\r");
    terminal.frame(since, "✕", number);
    fixture.unchanged(&original, &before);
    terminal.clear(number, 2);
    terminal.edit(number, "1");
    let since = terminal.send(b"\r");
    terminal.frame(since, "✕", number);
    terminal.clear(number, 1);
    terminal.edit(number, "3");
    let since = terminal.send(b"\r");
    let object = "b / f_json (JSON value)";
    terminal.frame(since, "◆", object);
    let duplicate = r#"{"host":"a","host":"b"}"#;
    terminal.edit(object, duplicate);
    let since = terminal.send(b"\r");
    let frame = terminal.frame(since, "✕", object);
    assert!(frame.contains("duplicate"), "{frame}");
    terminal.clear(object, duplicate.chars().count());
    terminal.edit(object, "{}");
    let since = terminal.send(b"\r");
    terminal.frame(since, "✕", object);
    terminal.clear(object, 2);
    terminal.edit(object, r#"{"host":"local"}"#);
    let since = terminal.send(b"\r");
    terminal.frame(since, "◆", "a / a_true");
    let since = terminal.send(b"\r"); // const true rejects native No
    terminal.frame(since, "◆", "a / a_true");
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
    assert_eq!(stderr.matches("Hydragen").count(), 1);
    assert_eq!(stderr.matches("Dependencies updated for app.").count(), 1);
    assert!(!String::from_utf8_lossy(&terminal.stderr).contains("\x1b[2J"));
    assert!(!String::from_utf8_lossy(&terminal.stderr).contains('\u{202e}'));
    let stored = fixture.stored();
    assert_eq!(stored["dependencies"], json!(["../b", "../a"]));
    assert_eq!(
        stored["answers"]["b"],
        json!({
            "a_enum":{"host":"x"},"b_zero":0,"c_empty":"","d_bool":false,
            "e_numeric":3,"f_json":{"host":"local"}
        })
    );
    assert_eq!(
        stored["answers"]["a"],
        json!({"a_true":true,hostile_id:hostile})
    );
    assert_eq!(fs::read_dir(&fixture.app).unwrap().count(), 1);
    fixture.sources_unchanged();
    terminal.evidence("native-controls-and-corrections");
    drop(terminal);
    // A rerun with complete saved values is compact even in an eligible terminal.
    let mut terminal = fixture.terminal(&["add", "../b", "../a"]);
    assert!(terminal.finish().success());
    terminal.assert_compact();
    assert!(terminal.stderr.is_empty());
    assert!(plain(&terminal.stdout).starts_with("ℹ No changes needed"));
    terminal.evidence("native-rerun-noop");
}

#[test]
fn escape_and_ctrl_c_after_progress_across_sources_cancel_once_without_any_staging() {
    for (label, key) in [
        ("escape", b"\x1b".as_slice()),
        ("ctrl-c", b"\x03".as_slice()),
    ] {
        let mut fixture = Fixture::new();
        for source in ["b", "a"] {
            fixture.source(source, json!({"z":{"type":"string"},"a":{"type":"string"}}));
        }
        let original = fs::read(fixture.path()).unwrap();
        let before = fs::metadata(fixture.path()).unwrap();
        let mut terminal = fixture.terminal(&["add", "../b", "../a"]);
        terminal.frame(0, "◆", "b / a");
        for (current, next) in [("b / a", "b / z"), ("b / z", "a / a"), ("a / a", "a / z")] {
            terminal.edit(current, "accepted-in-memory");
            let since = terminal.send(b"\r");
            terminal.frame(since, "◆", next);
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
        assert!(String::from_utf8_lossy(&terminal.stderr).contains("\x1b[31m"));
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
    terminal.frame(0, "◆", "rules / a");
    for character in "accepted".chars() {
        let mut bytes = [0; 4];
        let since = terminal.send_on(&mut input, character.encode_utf8(&mut bytes).as_bytes());
        terminal.frame(since, "◆", "rules / a");
    }
    let since = terminal.send_on(&mut input, b"\r");
    terminal.frame(since, "◆", "rules / z");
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
    fixture.source(
        "rules",
        json!({"variant":{"title":title,"choices":choices}}),
    );
    let label = field("rules", "variant", Some(title));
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
    assert_eq!(fixture.stored()["answers"]["rules"]["variant"], choices[11]);
    fixture.sources_unchanged();
    terminal.evidence("narrow-no-colour-long-enum");
}
