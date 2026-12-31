//! Actual delivery checks; logical blocks are identified only in test output.
//! Do not use the legacy first-physical-line diagnostic assertion helpers here.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(unix)]
mod add_pty_support;

const FILENAMES: [&str; 5] = [
    "layer.yaml",
    "layer.yml",
    "layer.toml",
    "layer.json",
    "layer.jsonc",
];

fn fixture(directory: &Path, filename: &str, name: &str) -> PathBuf {
    fs::create_dir_all(directory).unwrap();
    let content = match filename {
        "layer.yaml" | "layer.yml" => {
            format!(
                "# Keep this layout unchanged.\nhydragen: =0.1.0\nname: {name}\ndependencies: [rules@1.0.0]\n"
            )
        }
        "layer.toml" => {
            format!(
                "# Keep this layout unchanged.\nname = \"{name}\"\nhydragen = '=0.1.0'\ndependencies = [\"rules@1.0.0\"]\n"
            )
        }
        "layer.json" => {
            format!(
                "{{ \"name\": \"{name}\", \"hydragen\": \"=0.1.0\", \"dependencies\": [\"rules@1.0.0\"] }}\n"
            )
        }
        "layer.jsonc" => format!(
            "// Keep this layout unchanged.\n{{ \"name\": \"{name}\", \"hydragen\": \"=0.1.0\", \"dependencies\": [\"rules@1.0.0\"] }}\n"
        ),
        _ => unreachable!(),
    };
    let path = directory.join(filename);
    fs::write(&path, content).unwrap();
    path
}

fn captured(directory: &Path, request: &str) -> std::process::Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_hydragen"));
    command
        .current_dir(directory)
        .args(["remove", request])
        .stdin(Stdio::null());
    for key in [
        "CI",
        "NO_COLOR",
        "CLICOLOR",
        "CLICOLOR_FORCE",
        "FORCE_COLOR",
        "COLUMNS",
    ] {
        command.env_remove(key);
    }
    // Redirection must win even over an explicit request for colour.
    command
        .env("TERM", "xterm-256color")
        .env("FORCE_COLOR", "1")
        .env("CLICOLOR_FORCE", "1")
        .output()
        .unwrap()
}

/// Collapse authored whitespace only after checking and protecting every literal.
/// In particular, this must not hide wrapping inside a value containing spaces.
fn authored_whitespace(text: &str, literals: &[&str]) -> String {
    let mut protected = text.to_owned();
    for (index, literal) in literals.iter().enumerate() {
        assert!(
            protected.contains(literal),
            "literal {literal:?} lost: {text:?}"
        );
        protected = protected.replace(literal, &format!("LITERAL_{index}_ATOM"));
    }
    let mut normalized = protected.split_whitespace().collect::<Vec<_>>().join(" ");
    for (index, literal) in literals.iter().enumerate() {
        normalized = normalized.replace(&format!("LITERAL_{index}_ATOM"), literal);
    }
    normalized
}

fn assert_unknown(plain: &str, escaped_request: &str, filename: &str, decorated: bool) {
    let text = plain.trim_matches('\n');
    assert!(!text.contains("\n\n\n"), "{plain:?}");
    assert!(
        text.lines()
            .all(|line| line.is_empty() || !line.trim().is_empty())
    );
    let blocks: Vec<_> = text.split("\n\n").collect();
    assert!(blocks.len() >= 3, "{plain:?}");
    let prefix = if decorated { "✕ Error: " } else { "Error: " };
    assert_eq!(
        authored_whitespace(blocks[0], &[escaped_request]),
        format!(
            "{prefix}Could not remove '{escaped_request}': it is not a dependency of this layer."
        ),
        "{plain:?}"
    );
    assert_eq!(text.matches(escaped_request).count(), 1, "{plain:?}");
    let supporting = blocks[1..].join("\n\n");
    assert!(!supporting.contains("not a dependency"), "{plain:?}");
    assert!(!supporting.contains("Could not remove"), "{plain:?}");
    let tip = blocks
        .iter()
        .find(|block| block.starts_with("  Tip: "))
        .expect("selected-file recovery block");
    assert_eq!(
        authored_whitespace(tip, &["dependencies", filename]),
        format!("Tip: Check the name, or copy an entry from dependencies in '{filename}'."),
        "{plain:?}"
    );
    for continuation in tip.lines().skip(1) {
        assert!(continuation.starts_with("       "), "{plain:?}");
        assert!(!continuation.starts_with("        "), "{plain:?}");
    }
    assert_eq!(
        blocks.last().copied(),
        Some("  No files were changed."),
        "{plain:?}"
    );
    assert_eq!(text.matches("No files were changed.").count(), 1);
    for obsolete in [
        "exact stored dependency reference",
        "No direct dependency matches",
        "whole batch",
        "match exactly",
        "batch rules",
    ] {
        assert!(!text.contains(obsolete), "{plain:?}");
    }
    for other in FILENAMES {
        if other != filename {
            assert!(!tip.contains(&format!("'{other}'")), "{plain:?}");
        }
    }
}

#[test]
fn captured_unknown_removal_uses_each_selected_filename_without_writes() {
    for filename in FILENAMES {
        for nested_invalid_name in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let app = root.path().join("app with spaces");
            let path = fixture(
                &app,
                filename,
                if nested_invalid_name {
                    "INVALID NAME"
                } else {
                    "app"
                },
            );
            let invocation = if nested_invalid_name {
                app.join("nested invocation")
            } else {
                app.clone()
            };
            fs::create_dir_all(&invocation).unwrap();
            let before = fs::read(&path).unwrap();
            let output = captured(&invocation, "layer-z");
            assert_eq!(output.status.code(), Some(1));
            assert!(output.stdout.is_empty(), "{output:?}");
            let stderr = String::from_utf8(output.stderr).unwrap();
            assert!(!stderr.contains('\x1b'), "{stderr:?}");
            assert!(!stderr.starts_with('\n'), "{stderr:?}");
            assert_unknown(&stderr, "layer-z", filename, false);
            assert_eq!(fs::read(&path).unwrap(), before);
            if !nested_invalid_name {
                for line in stderr.lines() {
                    assert!(console::measure_text_width(line) <= 100, "{stderr:?}");
                }
            }
            if nested_invalid_name {
                let base = fs::canonicalize(&app).unwrap();
                let base = base.to_str().unwrap();
                assert!(stderr.contains(base), "{stderr:?}");
                let prose = authored_whitespace(&stderr, &[base]);
                assert!(
                    prose.contains(&format!("Paths are relative to layer root '{base}'.")),
                    "{stderr:?}"
                );
                assert!(!stderr.contains("nested invocation"), "{stderr:?}");
            }
        }
    }
}

#[test]
fn captured_unknown_removal_preserves_spaced_unicode_and_escaped_hostile_atoms() {
    let root = tempfile::tempdir().unwrap();
    let path = fixture(root.path(), "layer.jsonc", "app");
    for (request, escaped) in [
        ("missing layer with spaces", "missing layer with spaces"),
        ("配置 missing 層", "配置 missing 層"),
        (
            "missing\x1b[31m\nTip: forged\r\tlayer",
            r"missing\x1b[31m\nTip: forged\r\tlayer",
        ),
    ] {
        let before = fs::read(&path).unwrap();
        let output = captured(root.path(), request);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!stderr.contains('\x1b'), "{stderr:?}");
        assert_unknown(&stderr, escaped, "layer.jsonc", false);
        assert_eq!(fs::read(&path).unwrap(), before);
    }
}

#[cfg(unix)]
fn assert_terminal_roles(raw: &str, decorated: bool) {
    let raw = raw.replace('\r', "");
    let raw = raw.trim_matches('\n');
    let (headline, supporting) = raw.split_once("\n\n").unwrap();
    if !decorated {
        assert!(!raw.contains('\x1b'), "{raw:?}");
        return;
    }
    let red = console::Style::new().force_styling(true).red();
    for line in headline.lines() {
        let plain = console::strip_ansi_codes(line);
        assert_eq!(line, red.apply_to(&plain).to_string(), "{raw:?}");
    }
    // This fixture has exactly one authored label. All remaining supporting
    // bytes, including paths, prose, recovery and state, must be neutral.
    let cyan = clap::builder::styling::AnsiColor::Cyan.on_default().bold();
    let styled_tip = format!("{cyan}Tip:{cyan:#}");
    assert!(supporting.contains(&styled_tip), "{raw:?}");
    assert!(
        !supporting.replace(&styled_tip, "Tip:").contains('\x1b'),
        "{raw:?}"
    );
}

#[cfg(unix)]
#[test]
fn terminal_unknown_removal_wraps_at_40_and_80_independently_of_colour() {
    use add_pty_support::{Settings, run};

    let root = tempfile::tempdir().unwrap();
    let path = fixture(root.path(), "layer.toml", "app");
    for width in [40, 80] {
        for (mode, environment, decorated) in [
            ("styled", vec![], true),
            ("no-color", vec![("NO_COLOR", "1")], false),
            ("basic", vec![("TERM", "dumb")], false),
        ] {
            let before = fs::read(&path).unwrap();
            let output = run(
                root.path(),
                &["remove", "配置 missing 層"],
                Settings {
                    width,
                    environment: &environment,
                    ..Settings::default()
                },
            );
            output.evidence(&format!("diagnostic-wrapping-{width}-{mode}"));
            assert_eq!(output.status.exit_code(), 1);
            let plain = output.plain();
            assert!(plain.starts_with('\n') && !plain.starts_with("\n\n"));
            assert_unknown(&plain, "配置 missing 層", "layer.toml", decorated);
            assert_terminal_roles(&output.raw, decorated);
            for line in plain.lines() {
                assert!(
                    console::measure_text_width(line) <= usize::from(width),
                    "width {width}: {line:?}"
                );
            }
            let headline = plain.trim_matches('\n').split("\n\n").next().unwrap();
            if width == 40 {
                assert!(headline.lines().count() > 1, "{plain:?}");
                let indent = if decorated { 9 } else { 7 };
                for line in headline.lines().skip(1) {
                    assert!(line.starts_with(&" ".repeat(indent)), "{plain:?}");
                }
            }
            assert_eq!(fs::read(&path).unwrap(), before);
        }
    }
}

#[cfg(unix)]
#[test]
fn terminal_long_literal_overflows_without_splitting_its_internal_spaces() {
    use add_pty_support::{Settings, run};

    let root = tempfile::tempdir().unwrap();
    let path = fixture(root.path(), "layer.yml", "app");
    let request = format!("配置 {} literal with spaces 層", "x".repeat(85));
    let before = fs::read(&path).unwrap();
    let output = run(
        root.path(),
        &["remove", &request],
        Settings {
            width: 40,
            ..Settings::default()
        },
    );
    output.evidence("diagnostic-wrapping-long-literal-40");
    assert_eq!(output.status.exit_code(), 1);
    let plain = output.plain();
    assert_unknown(&plain, &request, "layer.yml", true);
    assert_terminal_roles(&output.raw, true);
    assert!(plain.lines().any(|line| line.contains(&request)));
    for line in plain.lines() {
        if console::measure_text_width(line) > 40 {
            assert!(
                line.contains(&request),
                "unexpected prose overflow: {line:?}"
            );
        }
    }
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[cfg(unix)]
#[test]
fn terminal_ci_and_redirected_stdout_keep_width_but_disable_style_and_opening_gap() {
    use add_pty_support::{Settings, run};

    let root = tempfile::tempdir().unwrap();
    let path = fixture(root.path(), "layer.json", "app");
    let capture = root.path().join("stdout capture");
    for ci in [false, true] {
        let before = fs::read(&path).unwrap();
        let environment = if ci { vec![("CI", "true")] } else { vec![] };
        let output = run(
            root.path(),
            &["remove", "layer-z"],
            Settings {
                width: 40,
                environment: &environment,
                redirect: Some(("stdout", &capture)),
                ..Settings::default()
            },
        );
        output.evidence(&format!("diagnostic-wrapping-redirected-stdout-ci-{ci}"));
        assert_eq!(output.status.exit_code(), 1);
        assert!(fs::read(&capture).unwrap().is_empty());
        let plain = output.plain();
        assert!(!plain.starts_with('\n'), "{plain:?}");
        assert_unknown(&plain, "layer-z", "layer.json", false);
        assert_terminal_roles(&output.raw, false);
        for line in plain.lines() {
            assert!(console::measure_text_width(line) <= 40, "{plain:?}");
        }
        assert_eq!(fs::read(&path).unwrap(), before);
    }
}
