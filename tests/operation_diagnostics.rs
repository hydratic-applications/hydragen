mod diagnostic_body_support;
mod operation_diagnostic_support;
#[cfg(unix)]
mod output_failure_support;
mod permission_support;

#[test]
fn explicit_names_report_relevant_causes_without_normalising_or_writing() {
    for (name, causes, absent) in [
        (
            "HT001".to_owned(),
            vec!["uppercase letters", "Use lowercase letters"],
            vec!["214", "digits", "spaces", "@scope"],
        ),
        (
            "two words".to_owned(),
            vec!["contains spaces", "Replace spaces"],
            vec!["uppercase", "214", "digits", "@scope"],
        ),
        (
            "A".repeat(215),
            vec!["uppercase letters", "exceeds 214 characters"],
            vec!["spaces", "digits", "@scope"],
        ),
        (
            "café".to_owned(),
            vec!["non-ASCII characters", "Replace them with lowercase ASCII"],
            vec![
                "uppercase",
                "214",
                "@scope",
                "dots",
                "underscores",
                "hyphens",
                "punctuation",
            ],
        ),
        (
            "a+b".to_owned(),
            vec!["unsupported punctuation", "Remove it or replace it"],
            vec![
                "uppercase",
                "non-ASCII",
                "214",
                "@scope",
                "dots",
                "underscores",
                "hyphens",
            ],
        ),
        (
            "Café+".to_owned(),
            vec![
                "uppercase letters",
                "non-ASCII characters",
                "unsupported punctuation",
            ],
            vec!["214", "@scope", "dots", "underscores", "hyphens"],
        ),
    ] {
        let mut case = operation_diagnostic_support::Case::new("name-case");
        case.arguments[2] = name;
        let output = case.captured(&[]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let text = String::from_utf8(output.stderr).unwrap();
        assert!(text.starts_with("Error: Invalid value for '--name'."));
        for cause in causes {
            assert!(text.contains(cause), "{text}");
        }
        for irrelevant in absent
            .into_iter()
            .chain(["^(?:", "optionally as", "does not match"])
        {
            assert!(!text.contains(irrelevant), "{text}");
        }
        assert_eq!(text.matches("No files were changed.").count(), 1);
        assert_eq!(std::fs::read_dir(&case.app).unwrap().count(), 1);
    }
}

#[test]
fn add_loaded_name_errors_preserve_field_file_and_all_independent_causes() {
    use hydragen::layer_manifest::schema::{self, Error, ViolationKind};
    use serde_json::json;
    for name in ["HT001", "Upper Name", &"A".repeat(215)] {
        let Error::Content(violation) = schema::validate_field("name", name).unwrap_err() else {
            panic!("expected content rejection");
        };
        let ViolationKind::Name { guidance } = violation.kind else {
            panic!("expected relevant name guidance");
        };
        for origin in ["current", "argument", "existing"] {
            let mut case = operation_diagnostic_support::Case::new("name-case");
            let bad = case.app.parent().unwrap().join("bad");
            std::fs::create_dir(&bad).unwrap();
            let bad_path = bad.join("layer.json");
            let bad_text = json!({"name": name, "hydragen":"=0.1.0"}).to_string();
            std::fs::write(&bad_path, &bad_text).unwrap();
            let good = case.app.parent().unwrap().join("good");
            std::fs::create_dir(&good).unwrap();
            std::fs::write(
                good.join("layer.json"),
                r#"{"name":"good","hydragen":"=0.1.0"}"#,
            )
            .unwrap();
            let current_path = case.app.join("layer.json");
            let current = match origin {
                "current" => json!({"name": name, "hydragen":"=0.1.0"}),
                "existing" => {
                    json!({"name":"app", "hydragen":"=0.1.0", "dependencies":["../bad"]})
                }
                _ => json!({"name":"app", "hydragen":"=0.1.0"}),
            }
            .to_string();
            std::fs::write(&current_path, &current).unwrap();
            case.arguments = [
                "add",
                if origin == "argument" {
                    "../bad"
                } else {
                    "../good"
                },
            ]
            .into_iter()
            .map(str::to_owned)
            .collect();
            let output = case.captured(&[]);
            assert_eq!(output.status.code(), Some(1), "{origin}: {output:?}");
            assert!(output.stdout.is_empty());
            let text = String::from_utf8(output.stderr).unwrap();
            assert_eq!(text.matches(&guidance).count(), 1, "{origin}: {text}");
            assert!(text.contains("field 'name'"), "{text}");
            assert!(text.contains("layer.json"), "{text}");
            let affected = if origin == "current" {
                &current_path
            } else {
                &bad_path
            };
            // Supplied/stored references may shorten the directory spelling, but
            // must still identify the actual invalid file, not its parent layer.
            let expected_path = if origin == "current" {
                affected.canonicalize().unwrap()
            } else {
                std::path::Path::new("../bad").join("layer.json")
            };
            assert!(
                text.contains(&expected_path.display().to_string()),
                "{text}"
            );
            assert_eq!(text.matches("No files were changed.").count(), 1);
            assert!(!text.contains("^(?:"));
            assert!(!text.contains("optionally as"));
            assert!(!text.contains("hydragen init"));
            assert_eq!(std::fs::read_to_string(&current_path).unwrap(), current);
            assert_eq!(std::fs::read_to_string(&bad_path).unwrap(), bad_text);
        }
    }
}

#[test]
fn captured_operations_share_structure_without_flattening_write_state_or_constraints() {
    for label in operation_diagnostic_support::labels() {
        for environment in [
            &[][..],
            &[("CI", "1"), ("FORCE_COLOR", "1"), ("CLICOLOR_FORCE", "1")][..],
        ] {
            let case = match operation_diagnostic_support::Case::try_new(&label) {
                Ok(permission_support::Setup::Ready(case)) => {
                    if matches!(
                        label.as_str(),
                        "init-open-permission" | "replacement-create-permission"
                    ) {
                        eprintln!(
                            "CAPABILITY {label}: native create denial verified; running CLI assertions"
                        );
                    }
                    case
                }
                Ok(permission_support::Setup::Unsupported(reason)) => {
                    eprintln!("SKIP {label}: {reason}");
                    continue;
                }
                Err(error) => panic!("{label}: fixture setup failed: {error}"),
            };
            let output = case.captured(environment);
            assert_eq!(output.status.code(), Some(1), "{label}: {output:?}");
            assert!(output.stdout.is_empty(), "{label}: {output:?}");
            let text = String::from_utf8(output.stderr).unwrap();
            assert!(
                !text.contains(['\x1b', '✕', '▲', '┌', '│', '└']),
                "{label}: {text}"
            );
            case.assert_output(&text);
            if environment.is_empty()
                && let Some(directory) = std::env::var_os("HYDRAGEN_OPERATION_EVIDENCE")
            {
                std::fs::create_dir_all(&directory).unwrap();
                std::fs::write(
                    std::path::Path::new(&directory)
                        .join(format!("phase3-captured-{label}.plain.txt")),
                    text,
                )
                .unwrap();
            }
        }
    }
}

#[test]
fn explicit_name_bypasses_invalid_defaults_without_rewriting_optional_metadata() {
    for label in operation_diagnostic_support::labels()
        .into_iter()
        .filter(|label| label.starts_with("default-"))
    {
        let mut case = operation_diagnostic_support::Case::new(&label);
        let failed = case.captured(&[]);
        assert_eq!(failed.status.code(), Some(1));
        case.assert_output(&String::from_utf8(failed.stderr).unwrap());
        let keep = case.app.join("keep.txt");
        let before = std::fs::metadata(&keep).unwrap();
        let raw = "  配置 \\literal\n\u{202e}\x1b[2J  ";
        case.arguments = [
            "init",
            "--name",
            "valid",
            "--author",
            raw,
            "--description",
            raw,
            "--format",
            "json",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
        let output = case.captured(&[]);
        assert!(output.status.success(), "{label}: {output:?}");
        assert!(output.stderr.is_empty());
        let document: serde_json::Value =
            serde_json::from_slice(&std::fs::read(case.app.join("layer.json")).unwrap()).unwrap();
        assert_eq!(
            document,
            serde_json::json!({"name":"valid", "author":{"name":raw}, "description":raw, "hydragen":"=0.1.0"})
        );
        assert_eq!(
            std::fs::read_to_string(&keep).unwrap(),
            "untouched user content\n"
        );
        assert_eq!(
            std::fs::metadata(&keep).unwrap().modified().unwrap(),
            before.modified().unwrap()
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(std::fs::metadata(&keep).unwrap().ino(), before.ino());
        }
        assert_eq!(std::fs::read_dir(&case.app).unwrap().count(), 2);
    }
}
