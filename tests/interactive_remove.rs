#![cfg(unix)]

use std::fs;
use std::path::Path;

mod add_pty_support;
mod diagnostic_style_support;
use add_pty_support::{Settings, run};

fn fixture(directory: &Path) {
    fs::write(
        directory.join("layer.yaml"),
        "name: app\ndependencies: [../absent, pub@1.0.0]\nanswers:\n  ../absent:\n    old: false\n",
    )
    .unwrap();
}

fn no_session(text: &str) {
    for forbidden in [
        "┌", "│", "└", "◇", "◆", "Hydragen", "Finding", "Confirm", "Author", "Name:",
    ] {
        assert!(!text.contains(forbidden), "{text:?}");
    }
}

#[test]
fn prompt_free_plain_and_styled_remove_results_errors_and_help_at_review_widths() {
    let root = tempfile::tempdir().unwrap();
    for width in [40, 80] {
        for environment in [vec![], vec![("NO_COLOR", "1")]] {
            fixture(root.path());
            let output = run(
                root.path(),
                &["remove", "../absent", "pub@1.0.0"],
                Settings {
                    width,
                    environment: &environment,
                    ..Settings::default()
                },
            );
            output.evidence(&format!("remove-batch-{width}-{}", environment.is_empty()));
            assert_eq!(output.status.exit_code(), 0, "{}", output.plain());
            let prefix = if environment.is_empty() { "✓ " } else { "" };
            assert_eq!(
                output.plain(),
                format!("\n{prefix}Removed layers from app.\n\nRemoved (2):\n  ../absent\n  pub\n")
            );
            assert_eq!(output.raw.contains('\x1b'), environment.is_empty());
            if environment.is_empty() {
                let style = console::Style::new().force_styling(true);
                assert!(
                    output.raw.contains(&format!(
                        "{} {}{}",
                        diagnostic_style_support::authored_label("Removed"),
                        style.clone().dim().apply_to("(2)"),
                        diagnostic_style_support::authored_label(":")
                    )),
                    "{:?}",
                    output.raw
                );
            }
            no_session(&output.plain());
            let output = run(
                root.path(),
                &["remove", "unknown"],
                Settings {
                    width,
                    environment: &environment,
                    ..Settings::default()
                },
            );
            assert_eq!(output.status.exit_code(), 1);
            assert!(output.plain().contains("No direct dependency matches"));
            assert!(output.plain().contains("No files were changed."));
            assert!(output.plain().starts_with('\n'));
            assert!(!output.plain().starts_with("\n\n"));
            diagnostic_style_support::assert_compact_roles(&output.raw, environment.is_empty());
            no_session(&output.plain());
            for arguments in [vec!["remove", "-h"], vec!["remove", "--help"]] {
                let output = run(
                    root.path(),
                    &arguments,
                    Settings {
                        width,
                        environment: &environment,
                        ..Settings::default()
                    },
                );
                output.evidence(&format!("remove-help-{width}"));
                assert_eq!(output.status.exit_code(), 0);
                assert_eq!(output.raw.contains('\x1b'), environment.is_empty());
                assert!(output.plain().starts_with('\n'));
                assert!(!output.plain().starts_with("\n\n"));
                let prose = output
                    .plain()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
                for expected in [
                    "<LAYER>...",
                    "Selection:",
                    "saved answer groups",
                    "match exactly",
                    "whole batch",
                    "no source access",
                    "Show help for hydragen remove",
                    "Documentation:",
                ] {
                    assert!(prose.contains(expected), "{:?}", output.plain());
                }
                no_session(&output.plain());
                assert!(!output.plain().contains("--answers"));
            }
        }
    }
}

#[test]
fn retained_legacy_answers_warn_after_removal_with_neutral_labels_and_no_tip() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("layer-b");
    fs::create_dir(&app).unwrap();
    fs::create_dir(root.path().join("layer-a")).unwrap();
    fs::write(root.path().join("layer-a/layer.yaml"), "name: layer-a\n").unwrap();
    let path = app.join("layer.yaml");
    let original =
        "name: layer-b\ndependencies: [../layer-a]\nanswers:\n  layer-a:\n    variant: primary\n";
    for width in [40, 80] {
        for (environment, decorated) in [
            (vec![], true),
            (vec![("NO_COLOR", "1"), ("FORCE_COLOR", "1")], false),
            (vec![("CLICOLOR", "0"), ("FORCE_COLOR", "1")], false),
            (vec![("TERM", "dumb"), ("FORCE_COLOR", "1")], false),
            (vec![("CI", "true"), ("FORCE_COLOR", "1")], false),
        ] {
            fs::write(&path, original).unwrap();
            let output = run(
                &app,
                &["remove", "layer-a"],
                Settings {
                    width,
                    environment: &environment,
                    ..Settings::default()
                },
            );
            output.evidence(&format!("remove-orphan-{width}-{environment:?}"));
            assert_eq!(output.status.exit_code(), 0);
            let plain = output.plain();
            assert!(
                plain.contains("saved answers were left unchanged"),
                "{plain:?}"
            );
            assert!(plain.contains("/answers/layer-a"));
            assert!(plain.contains("Removal completed"));
            assert!(plain.contains("Removed layer-a from layer-b."));
            assert!(!plain.contains("No files were changed."));
            assert!(plain.find("Warning:").unwrap() < plain.find("Removed layer-a").unwrap());
            assert!(!plain.contains("\n\n✓ Removed"));
            assert!(!plain.contains("Tip:"));
            if decorated {
                for label in ["Layer manifest:", "Retained:", "Remaining issue:"] {
                    assert!(
                        output
                            .raw
                            .contains(&format!("\x1b[1m\x1b[36m{label}\x1b[0m ")),
                        "{:?}",
                        output.raw
                    );
                }
            } else {
                assert!(!output.raw.contains('\x1b'), "{:?}", output.raw);
            }
            no_session(&plain);
            let value: serde_json::Value =
                serde_saphyr::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            assert!(value.get("dependencies").is_none());
            assert_eq!(value["answers"]["layer-a"]["variant"], "primary");
        }
    }
}

#[test]
fn removal_style_controls_and_noninteractive_placement_share_existing_policy() {
    let root = tempfile::tempdir().unwrap();
    for (environment, decorated) in [
        (vec![("FORCE_COLOR", "1")], true),
        (vec![("CLICOLOR_FORCE", "1")], true),
        (vec![("NO_COLOR", "1"), ("FORCE_COLOR", "1")], false),
        (vec![("CLICOLOR", "0"), ("FORCE_COLOR", "1")], false),
        (vec![("TERM", "dumb"), ("FORCE_COLOR", "1")], false),
        (vec![("CI", "true"), ("FORCE_COLOR", "1")], false),
    ] {
        for arguments in [
            vec!["remove", "../absent"],
            vec!["--non-interactive", "remove", "../absent"],
            vec!["remove", "../absent", "--non-interactive"],
        ] {
            fixture(root.path());
            let output = run(
                root.path(),
                &arguments,
                Settings {
                    environment: &environment,
                    ..Settings::default()
                },
            );
            assert_eq!(output.status.exit_code(), 0);
            assert_eq!(
                output.raw.contains('\x1b'),
                decorated,
                "{environment:?}: {:?}",
                output.raw
            );
            assert_eq!(
                output.plain(),
                format!(
                    "{}{}Removed ../absent from app.\n",
                    if environment.iter().any(|(key, _)| *key == "CI") {
                        ""
                    } else {
                        "\n"
                    },
                    if decorated { "✓ " } else { "" }
                )
            );
            no_session(&output.plain());
        }
    }
}

#[test]
fn warning_then_remove_result_or_failure_has_only_one_terminal_opening() {
    let root = tempfile::tempdir().unwrap();
    for environment in [vec![], vec![("NO_COLOR", "1")]] {
        for request in ["../absent", "unknown"] {
            fixture(root.path());
            fs::write(root.path().join("layer.json"), "{}").unwrap();
            let output = run(
                root.path(),
                &["remove", request],
                Settings {
                    environment: &environment,
                    ..Settings::default()
                },
            );
            let plain = output.plain();
            assert!(plain.starts_with('\n'), "{plain:?}");
            assert!(!plain.starts_with("\n\n"), "{plain:?}");
            assert_eq!(
                plain.matches("Warning: Multiple layer manifests").count(),
                1
            );
            assert_eq!(output.status.exit_code(), u32::from(request == "unknown"));
            let outcome = if request == "unknown" {
                "Error:"
            } else {
                "Removed "
            };
            assert!(plain.find("Warning:").unwrap() < plain.find(outcome).unwrap());
            assert!(
                !plain.contains(&format!("\n\n{outcome}"))
                    && !plain.contains(&format!("\n\n✓ {outcome}"))
                    && !plain.contains(&format!("\n\n✕ {outcome}")),
                "output state must not restart between warning and outcome: {plain:?}"
            );
            no_session(&plain);
        }
    }
}

#[test]
fn all_redirected_stream_masks_keep_remove_plain_and_completion_only_on_stdout() {
    let root = tempfile::tempdir().unwrap();
    let captures = tempfile::tempdir().unwrap();
    for streams in [
        "stdin",
        "stdout",
        "stderr",
        "stdin,stdout",
        "stdin,stderr",
        "stdout,stderr",
        "stdin,stdout,stderr",
    ] {
        fixture(root.path());
        let capture = captures.path().join(streams.replace(',', "-"));
        let output = run(
            root.path(),
            &["remove", "../absent"],
            Settings {
                environment: &[("FORCE_COLOR", "1")],
                redirect: Some((streams, &capture)),
                ..Settings::default()
            },
        );
        assert_eq!(output.status.exit_code(), 0);
        let file = fs::read_to_string(&capture).unwrap_or_default();
        let combined = format!("{}{file}", output.plain());
        assert_eq!(combined.replace('\r', ""), "Removed ../absent from app.\n");
        assert!(!output.raw.contains('\x1b'));
        assert!(!file.contains('\x1b'));
        if streams.split(',').any(|stream| stream == "stdout") {
            assert!(output.raw.is_empty(), "{:?}", output.raw);
            assert_eq!(file, "Removed ../absent from app.\n");
        } else {
            assert!(file.is_empty(), "{file:?}");
        }
    }
}

#[test]
fn task_first_unclassified_name_failure_keeps_neutral_location_and_single_opening() {
    let root = tempfile::tempdir().unwrap();
    fs::write(
        root.path().join("layer.json"),
        r#"{"name":"app","dependencies":[false,"pub@1.0.0"]}"#,
    )
    .unwrap();
    for (environment, decorated) in [(vec![], true), (vec![("NO_COLOR", "1")], false)] {
        let output = run(
            root.path(),
            &["remove", "pub"],
            Settings {
                width: 40,
                environment: &environment,
                ..Settings::default()
            },
        );
        assert_eq!(output.status.exit_code(), 1);
        let plain = output.plain();
        assert!(plain.contains("Could not remove 'pub'."));
        assert!(plain.contains("Location: /dependencies/0"));
        assert!(plain.starts_with('\n'));
        assert!(!plain.starts_with("\n\n"));
        diagnostic_style_support::assert_compact_roles(&output.raw, decorated);
        no_session(&plain);
    }
}
