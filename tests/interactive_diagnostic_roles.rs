#![cfg(unix)]

mod add_pty_support;
mod diagnostic_assert_support;
mod diagnostic_style_support;
use add_pty_support::{Settings, run};
use serde_json::json;
use std::fs;

#[test]
fn actual_question_and_schema_delivery_keeps_context_before_tips_and_related_rows_adjacent() {
    for width in [32, 80] {
        for (case, questions, answers) in [
            ("definition", json!({"variant":{"type":42}}), None),
            (
                "answer",
                json!({"variant":{"type":"integer","minimum":3}}),
                Some(r#"{"../rules":{"variant":1}}"#),
            ),
            (
                "presence",
                json!({"variant":{"type":"string"}}),
                Some(r#"{"../rules":{"variant":""}}"#),
            ),
        ] {
            let root = tempfile::tempdir().unwrap();
            let app = root.path().join("app");
            let rules = root.path().join("rules");
            fs::create_dir(&app).unwrap();
            fs::create_dir(&rules).unwrap();
            let original = b"name: app\n";
            fs::write(app.join("layer.yaml"), original).unwrap();
            fs::write(
                rules.join("layer.json"),
                json!({"name":"rules","questions":questions}).to_string(),
            )
            .unwrap();
            let mut args = vec!["add", "../rules", "--non-interactive"];
            if let Some(answers) = answers {
                args.extend(["--answers", answers]);
            }
            let mut previous: Option<String> = None;
            for environment in [&[][..], &[("NO_COLOR", "1")][..]] {
                let output = run(
                    &app,
                    &args,
                    Settings {
                        width,
                        environment,
                        ..Default::default()
                    },
                );
                assert_eq!(output.status.exit_code(), 1, "{case}: {}", output.plain());
                diagnostic_style_support::assert_compact_roles(&output.raw, environment.is_empty());
                let plain = output.plain();
                assert!(plain.starts_with('\n') && !plain.starts_with("\n\n"));
                let field = plain.find("\n  Field:").expect("useful field context");
                let constraint = plain
                    .find("\n  Constraint:")
                    .expect("useful schema constraint");
                assert!(field < constraint);
                assert!(
                    !plain[field..constraint].contains("\n\n"),
                    "related rows split: {plain}"
                );
                let tip = plain.find("\n\n  Tip:").expect("cause-specific correction");
                assert!(constraint < tip, "context must precede recovery: {plain}");
                assert_eq!(plain.matches("No files were changed.").count(), 1);
                let comparable = plain.replacen("\n✕ ", "\n", 1);
                if let Some(previous) = &previous {
                    diagnostic_assert_support::same_width_modes(
                        &comparable,
                        previous,
                        &[
                            "../rules/layer.json",
                            "../rules",
                            "variant",
                            "/questions/variant",
                            "/answers/..~1rules/variant",
                        ],
                    );
                }
                previous = Some(comparable);
                assert_eq!(fs::read(app.join("layer.yaml")).unwrap(), original);
                assert_eq!(fs::read_dir(&app).unwrap().count(), 1);
                output.evidence(&format!("roles-{case}-{width}-{}", environment.is_empty()));
            }
        }
    }
}

#[test]
fn label_like_hostile_source_data_stays_inert_and_ordinary_unicode_is_not_double_escaped() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("app");
    fs::create_dir(&app).unwrap();
    let original = b"name: app\n";
    fs::write(app.join("layer.yaml"), original).unwrap();
    let source = "../Tip: 配置\\literal\nCause:\x1b[2J\u{202e}";
    for width in [32, 80] {
        let output = run(
            &app,
            &["add", source, "../another-missing"],
            Settings {
                width,
                ..Default::default()
            },
        );
        assert_eq!(output.status.exit_code(), 1);
        diagnostic_style_support::assert_compact_roles(&output.raw, true);
        let plain = output.plain();
        assert!(
            plain.contains(r"配置\literal\nCause:\x1b[2J\u{202e}"),
            "{plain}"
        );
        assert!(!output.raw.contains("\x1b[2J"));
        assert!(!plain.contains('\u{202e}'));
        assert!(!plain.contains("\nCause:"));
        assert_eq!(fs::read(app.join("layer.yaml")).unwrap(), original);
        assert_eq!(fs::read_dir(&app).unwrap().count(), 1);
    }
}

#[test]
fn recorded_answer_result_heading_has_neutral_role_dim_count_and_normal_items() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("app");
    let rules = root.path().join("rules");
    fs::create_dir(&app).unwrap();
    fs::create_dir(&rules).unwrap();
    fs::write(app.join("layer.yaml"), "name: app\n").unwrap();
    fs::write(
        rules.join("layer.json"),
        json!({"name":"rules","questions":{"variant":{"type":"boolean"}}}).to_string(),
    )
    .unwrap();
    let output = run(
        &app,
        &[
            "add",
            "../rules",
            "--answers",
            r#"{"../rules":{"variant":false}}"#,
        ],
        Settings::default(),
    );
    assert_eq!(output.status.exit_code(), 0, "{}", output.plain());
    let style = console::Style::new().force_styling(true);
    assert!(
        output.raw.contains(&format!(
            "{} {}",
            diagnostic_style_support::authored_label("Answers saved"),
            style.clone().dim().apply_to("(1)")
        )),
        "{:?}",
        output.raw
    );
    let item = output
        .raw
        .lines()
        .find(|line| console::strip_ansi_codes(line).trim() == "../rules (rules)")
        .unwrap();
    assert!(
        !item.contains('\x1b'),
        "result item acquired label style: {item:?}"
    );
}
