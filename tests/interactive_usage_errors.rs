#![cfg(unix)]

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

mod add_pty_support;
use add_pty_support::{Output, Settings, run, run_os};
mod usage_body_support;
use usage_body_support::{CASES, assert_body, assert_case};
mod help_output_support;
use help_output_support::{assert_help, assert_styled};

fn assert_no_session(text: &str) {
    for frame in ['┌', '│', '└', '◇', '◆', '⠀'] {
        assert!(!text.contains(frame), "{text:?}");
    }
    for forbidden in [
        "Hydragen",
        "Warning:",
        "Could not add dependencies",
        "Author (optional",
    ] {
        assert!(!text.contains(forbidden), "{text:?}");
    }
}

fn assert_styled_failure(output: &Output) {
    assert_eq!(output.status.exit_code(), 2, "{}", output.plain());
    let plain = output.plain();
    assert!(plain.starts_with("\n✕ Error:"), "{plain:?}");
    assert_eq!(plain.matches("✕ Error:").count(), 1);
    assert!(
        output.raw.lines().nth(1).unwrap().contains("\x1b[31m"),
        "{:?}",
        output.raw
    );
    let mut usage = false;
    for line in output.raw.lines().skip(2) {
        let plain = console::strip_ansi_codes(line);
        if plain.trim_start().starts_with("Usage:") {
            usage = true;
        }
        if plain.trim().is_empty() {
            usage = false;
        }
        if let Some(example) = plain.trim_start().strip_prefix("Example: ") {
            usage = false;
            assert!(
                line.contains(&format!("\x1b[1m{example}")),
                "example command is not bold: {line:?}"
            );
            assert!(
                line.contains("\x1b[1m\x1b[36mExample:"),
                "example label does not share the usage palette: {line:?}"
            );
            assert!(!line.contains("\x1b[31m"), "{line:?}");
            continue;
        }
        if usage {
            assert!(
                !line.contains("\x1b[31m"),
                "severity leaked into syntax: {line:?}"
            );
        } else {
            assert!(
                !line.contains('\x1b'),
                "ordinary supporting text is styled: {line:?}"
            );
        }
    }
    assert_no_session(&plain);
    assert_body(&plain, None);
}

#[test]
fn parser_error_families_share_body_policy_and_plain_styled_content_at_review_widths() {
    let directory = tempfile::tempdir().unwrap();
    for width in [40, 80, 100, 120] {
        for case in CASES {
            let output = run(
                directory.path(),
                case.arguments,
                Settings {
                    width,
                    ..Settings::default()
                },
            );
            output.evidence(&format!("usage-{}-{width}", case.label));
            assert_styled_failure(&output);
            assert_case(&output.plain(), case);
            let plain = run(
                directory.path(),
                case.arguments,
                Settings {
                    width,
                    environment: &[("NO_COLOR", "1")],
                    ..Settings::default()
                },
            );
            plain.evidence(&format!("usage-{}-{width}-plain", case.label));
            assert_eq!(plain.status.exit_code(), 2);
            assert!(!plain.raw.contains('\x1b'));
            let body = plain.plain();
            let usage = body
                .split("\n\n")
                .find(|block| block.trim_start().starts_with("Usage:"))
                .unwrap();
            for line in usage
                .lines()
                .take_while(|line| !line.trim_start().starts_with("Example:"))
            {
                assert!(
                    console::measure_text_width(line) <= usize::from(width.min(100)),
                    "usage must include its diagnostic indent in wrapping: {line:?}"
                );
            }
            assert_case(&plain.plain(), case);
            assert_eq!(
                output.plain().replacen("\n✕ ", "\n", 1),
                plain.plain(),
                "decoration changed body content: {}",
                case.label
            );
        }
    }
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
}

#[test]
fn non_interactive_before_or_after_each_subcommand_does_not_disable_error_styling() {
    let directory = tempfile::tempdir().unwrap();
    for (label, arguments) in [
        ("add-before", vec!["--non-interactive", "add"]),
        ("add-after", vec!["add", "--non-interactive"]),
        ("remove-before", vec!["--non-interactive", "remove"]),
        ("remove-after", vec!["remove", "--non-interactive"]),
        ("init-before", vec!["--non-interactive", "init", "--name"]),
        ("init-after", vec!["init", "--non-interactive", "--name"]),
    ] {
        let output = run(directory.path(), &arguments, Settings::default());
        output.evidence(&format!("usage-non-interactive-{label}"));
        assert_styled_failure(&output);
    }
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
}

#[test]
fn shared_colour_gates_win_over_both_force_variables_for_every_command() {
    let directory = tempfile::tempdir().unwrap();
    for (label, environment) in [
        ("no-color", vec![("NO_COLOR", "1"), ("FORCE_COLOR", "1")]),
        (
            "clicolor-zero",
            vec![("CLICOLOR", "0"), ("FORCE_COLOR", "1")],
        ),
        ("ci", vec![("CI", "true"), ("FORCE_COLOR", "1")]),
        ("dumb", vec![("TERM", "dumb"), ("FORCE_COLOR", "1")]),
    ] {
        for (command, arguments) in [
            ("root", vec!["--bogus"]),
            ("init", vec!["init", "--format", "yam"]),
            ("add", vec!["add"]),
            ("remove", vec!["remove"]),
        ] {
            let output = run(
                directory.path(),
                &arguments,
                Settings {
                    environment: &environment,
                    ..Settings::default()
                },
            );
            output.evidence(&format!("usage-{label}-beats-force-{command}"));
            assert_eq!(output.status.exit_code(), 2);
            assert!(!output.raw.contains('\x1b'), "{label}: {:?}", output.raw);
            assert!(
                output
                    .plain()
                    .starts_with(if label == "ci" { "Error:" } else { "\nError:" })
            );
            assert!(!output.plain().contains('✕'));
            assert_no_session(&output.plain());
            assert_body(&output.plain(), None);
        }
    }
    // Empty NO_COLOR and false CI are not explicit disables.
    let output = run(
        directory.path(),
        &["add"],
        Settings {
            environment: &[("NO_COLOR", ""), ("CI", "false"), ("FORCE_COLOR", "1")],
            ..Settings::default()
        },
    );
    assert_styled_failure(&output);
    output.evidence("usage-empty-no-color-false-ci");
    for arguments in [vec!["--bogus"], vec!["init", "--name"], vec!["add"]] {
        let output = run(
            directory.path(),
            &arguments,
            Settings {
                environment: &[("CLICOLOR_FORCE", "0"), ("FORCE_COLOR", "0")],
                ..Settings::default()
            },
        );
        assert_styled_failure(&output);
    }
}

#[test]
fn every_redirected_stream_mask_is_plain_and_usage_errors_stay_on_stderr() {
    let directory = tempfile::tempdir().unwrap();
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
        for (label, arguments) in [
            ("root", vec!["--bogus"]),
            ("init", vec!["init", "--format", "yam"]),
            ("add", vec!["add"]),
            ("remove", vec!["remove"]),
        ] {
            let capture = captures.path().join(format!("{streams}-{label}.txt"));
            let output = run(
                directory.path(),
                &arguments,
                Settings {
                    environment: &[("FORCE_COLOR", "1")],
                    redirect: Some((streams, &capture)),
                    ..Settings::default()
                },
            );
            output.evidence(&format!(
                "usage-redirect-{}-{label}",
                streams.replace(',', "-")
            ));
            let file = fs::read_to_string(&capture).unwrap_or_default();
            assert_eq!(output.status.exit_code(), 2);
            let combined = format!("{}{file}", output.raw);
            assert!(!combined.contains('\x1b'), "{streams}: {combined:?}");
            assert!(combined.starts_with("Error:"), "{combined:?}");
            assert!(!combined.contains('✕'));
            assert_no_session(&combined);
            assert_body(&combined.replace('\r', ""), None);
            if streams.split(',').any(|stream| stream == "stderr") {
                assert!(
                    output.raw.is_empty(),
                    "stdout unexpectedly used: {:?}",
                    output.raw
                );
                assert!(!file.is_empty());
            } else {
                assert!(file.is_empty(), "stdout unexpectedly used: {file:?}");
            }
        }
    }
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
}

#[test]
fn explicit_help_and_version_keep_streams_and_widths_in_hostile_layer_state() {
    let directory = tempfile::tempdir().unwrap();
    for filename in [
        "layer.yaml",
        "layer.yml",
        "layer.toml",
        "layer.json",
        "layer.jsonc",
    ] {
        fs::write(directory.path().join(filename), "invalid [\n").unwrap();
    }
    let before = state(directory.path());
    for width in [40, 80, 100] {
        for (target, form, arguments) in help_forms() {
            let capture = tempfile::NamedTempFile::new().unwrap();
            let output = run(
                directory.path(),
                &arguments,
                Settings {
                    width,
                    // Capture stderr separately to prove successful stdout.
                    redirect: Some(("stderr", capture.path())),
                    ..Settings::default()
                },
            );
            assert!(fs::read(capture.path()).unwrap().is_empty());
            assert!(output.status.success(), "{}", output.plain());
            assert!(!output.raw.contains('\x1b'), "{:?}", output.raw);
            let plain = output.plain();
            assert!(!plain.contains("Error:"));
            assert_no_session(&plain);
            assert_help(&plain, target, width);
            output.evidence(&format!("help-{target}-{form}-{width}-stderr-redirected"));
            let eligible = run(
                directory.path(),
                &arguments,
                Settings {
                    width,
                    ..Settings::default()
                },
            );
            eligible.evidence(&format!("help-{target}-{form}-{width}-styled"));
            assert!(eligible.status.success());
            assert_styled(&eligible.raw, target);
            assert_eq!(eligible.plain(), format!("\n{plain}"));
            let disabled = run(
                directory.path(),
                &arguments,
                Settings {
                    width,
                    environment: &[("NO_COLOR", "1")],
                    ..Settings::default()
                },
            );
            disabled.evidence(&format!("help-{target}-{form}-{width}-plain"));
            assert!(disabled.status.success());
            assert!(!disabled.raw.contains('\x1b'));
            assert_eq!(disabled.plain(), format!("\n{plain}"));
            assert_eq!(state(directory.path()), before);
        }
        for arguments in [
            vec!["-V"],
            vec!["--version"],
            vec!["--non-interactive", "--version"],
        ] {
            let output = run(
                directory.path(),
                &arguments,
                Settings {
                    width,
                    ..Settings::default()
                },
            );
            assert!(output.status.success());
            assert_eq!(output.plain(), format!("\n{}\n", env!("CARGO_PKG_VERSION")));
            assert!(!output.raw.contains('\x1b'));
            assert_eq!(state(directory.path()), before);
        }
    }
}

fn help_forms() -> Vec<(&'static str, String, Vec<&'static str>)> {
    let mut forms = Vec::new();
    for target in ["root", "init", "add", "remove"] {
        for flag in ["-h", "--help"] {
            let base = if target == "root" {
                vec![flag]
            } else {
                vec![target, flag]
            };
            let mut before = vec!["--non-interactive"];
            before.extend(&base);
            let mut after = base.clone();
            after.push("--non-interactive");
            for (global, arguments) in [
                ("native", base),
                ("global-before", before),
                ("global-after", after),
            ] {
                forms.push((
                    target,
                    format!("{}-{global}", if flag == "-h" { "short" } else { "long" }),
                    arguments,
                ));
            }
        }
    }
    forms
}

#[test]
fn help_caps_at_100_and_unknown_width_matches_the_same_native_layout() {
    let directory = tempfile::tempdir().unwrap();
    for target in ["root", "init", "add", "remove"] {
        for flag in ["-h", "--help"] {
            let arguments = if target == "root" {
                vec![flag]
            } else {
                vec![target, flag]
            };
            let reference = run(
                directory.path(),
                &arguments,
                Settings {
                    width: 100,
                    ..Settings::default()
                },
            );
            for width in [120, 160] {
                let output = run(
                    directory.path(),
                    &arguments,
                    Settings {
                        width,
                        ..Settings::default()
                    },
                );
                assert!(output.status.success());
                assert_eq!(output.plain(), reference.plain());
                output.evidence(&format!(
                    "help-{target}-{}-{width}-capped-styled",
                    if flag == "-h" { "short" } else { "long" }
                ));
            }
            // All standard streams are pipes: terminal size is genuinely
            // unavailable, not mocked by a width environment variable.
            assert_eq!(
                unknown_width_help(directory.path(), &arguments),
                reference.plain().strip_prefix('\n').unwrap()
            );
            assert_help(&reference.plain(), target, 100);
        }
    }
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
}

fn unknown_width_help(directory: &Path, arguments: &[&str]) -> String {
    use std::process::{Child, Command, Stdio};
    use std::time::{Duration, Instant};
    struct Running(Child);
    impl Drop for Running {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let stdout = tempfile::NamedTempFile::new().unwrap();
    let stderr = tempfile::NamedTempFile::new().unwrap();
    let mut child = Running(
        Command::new(env!("CARGO_BIN_EXE_hydragen"))
            .current_dir(directory)
            .args(arguments)
            .env_remove("COLUMNS")
            .env("FORCE_COLOR", "1")
            .stdin(Stdio::piped())
            .stdout(stdout.reopen().unwrap())
            .stderr(stderr.reopen().unwrap())
            .spawn()
            .unwrap(),
    );
    // Keep the pipe open: accidental prompting must hit the bounded deadline,
    // not quietly proceed after EOF.
    let _input = child.0.stdin.take().unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let status = loop {
        if let Some(status) = child.0.try_wait().unwrap() {
            break status;
        }
        assert!(Instant::now() < deadline, "captured help awaited input");
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(status.success());
    assert!(fs::read(stderr.path()).unwrap().is_empty());
    let output = fs::read_to_string(stdout.path()).unwrap();
    assert!(!output.contains('\x1b'));
    output
}

#[test]
fn help_obeys_every_shared_colour_gate_and_force_precedence() {
    let directory = tempfile::tempdir().unwrap();
    for (label, disabled) in [
        ("no-color-one", ("NO_COLOR", "1")),
        ("no-color-zero", ("NO_COLOR", "0")),
        ("no-color-false", ("NO_COLOR", "false")),
        ("clicolor-zero", ("CLICOLOR", "0")),
        ("ci-one", ("CI", "1")),
        ("ci-true", ("CI", "true")),
        ("dumb", ("TERM", "dumb")),
    ] {
        let environment = [disabled, ("FORCE_COLOR", "1"), ("CLICOLOR_FORCE", "1")];
        for target in ["root", "init", "add", "remove"] {
            for flag in ["-h", "--help"] {
                let arguments = if target == "root" {
                    vec![flag]
                } else {
                    vec![target, flag]
                };
                let output = run(
                    directory.path(),
                    &arguments,
                    Settings {
                        environment: &environment,
                        ..Settings::default()
                    },
                );
                assert!(output.status.success());
                assert!(!output.raw.contains('\x1b'), "{label}: {:?}", output.raw);
                assert_eq!(
                    output.plain().starts_with('\n'),
                    !label.starts_with("ci-"),
                    "{label}: {:?}",
                    output.plain()
                );
                assert_help(&output.plain(), target, 80);
                output.evidence(&format!(
                    "help-{target}-{}-80-gate-{label}-plain",
                    if flag == "-h" { "short" } else { "long" }
                ));
            }
        }
    }
    for (label, environment) in [
        ("empty-no-color", vec![("NO_COLOR", "")]),
        ("empty-ci", vec![("CI", "")]),
        ("zero-ci", vec![("CI", "0")]),
        ("false-ci", vec![("CI", "false")]),
        ("empty-clicolor", vec![("CLICOLOR", "")]),
        ("clicolor-one", vec![("CLICOLOR", "1")]),
        ("clicolor-false", vec![("CLICOLOR", "false")]),
        (
            "zero-forces",
            vec![("FORCE_COLOR", "0"), ("CLICOLOR_FORCE", "0")],
        ),
        (
            "empty-forces",
            vec![("FORCE_COLOR", ""), ("CLICOLOR_FORCE", "")],
        ),
        (
            "false-forces",
            vec![("FORCE_COLOR", "false"), ("CLICOLOR_FORCE", "false")],
        ),
    ] {
        for target in ["root", "init", "add", "remove"] {
            let arguments = if target == "root" {
                vec!["--help"]
            } else {
                vec![target, "--help"]
            };
            let output = run(
                directory.path(),
                &arguments,
                Settings {
                    environment: &environment,
                    ..Settings::default()
                },
            );
            assert!(output.status.success());
            assert_styled(&output.raw, target);
            output.evidence(&format!(
                "help-{target}-long-80-nondisabling-{label}-styled"
            ));
        }
    }
}

#[test]
fn help_is_plain_stdout_with_every_mixed_redirected_stream_mask() {
    let directory = tempfile::tempdir().unwrap();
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
        for target in ["root", "init", "add", "remove"] {
            for flag in ["-h", "--help"] {
                let capture = captures.path().join("output");
                let arguments = if target == "root" {
                    vec![flag]
                } else {
                    vec![target, flag]
                };
                let output = run(
                    directory.path(),
                    &arguments,
                    Settings {
                        environment: &[("FORCE_COLOR", "1"), ("CLICOLOR_FORCE", "1")],
                        redirect: Some((streams, &capture)),
                        ..Settings::default()
                    },
                );
                assert!(output.status.success());
                let file = fs::read_to_string(&capture).unwrap_or_default();
                let combined = format!("{}{file}", output.raw).replace('\r', "");
                assert!(
                    !combined.starts_with('\n'),
                    "redirected invocation added an opening gap: {streams}: {combined:?}"
                );
                // Help measures stdout. Redirecting it removes detectable width
                // even while another standard stream still has an 80-column PTY.
                let stdout_redirected = streams.split(',').any(|stream| stream == "stdout");
                let layout_width = if stdout_redirected { 100 } else { 80 };
                assert_help(&combined, target, layout_width);
                if stdout_redirected {
                    assert!(
                        output.raw.is_empty(),
                        "help leaked to stderr: {:?}",
                        output.raw
                    );
                    assert!(!file.is_empty());
                } else {
                    assert!(file.is_empty(), "help leaked to stderr: {file:?}");
                }
                output.evidence(&format!(
                    "help-{target}-{}-80-redirect-{}-layout{layout_width}-plain",
                    if flag == "-h" { "short" } else { "long" },
                    streams.replace(',', "-")
                ));
            }
        }
    }
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct FileState {
    path: std::path::PathBuf,
    bytes: Option<Vec<u8>>,
    device: u64,
    inode: u64,
    mtime: i64,
    mtime_nsec: i64,
    link: Option<std::path::PathBuf>,
}

fn state(directory: &Path) -> Vec<FileState> {
    let mut entries = fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .chain(std::iter::once(directory.to_owned()))
        .map(|path| {
            let metadata = fs::symlink_metadata(&path).unwrap();
            FileState {
                bytes: metadata.is_file().then(|| fs::read(&path).unwrap()),
                link: metadata
                    .file_type()
                    .is_symlink()
                    .then(|| fs::read_link(&path).unwrap()),
                path,
                device: metadata.dev(),
                inode: metadata.ino(),
                mtime: metadata.mtime(),
                mtime_nsec: metadata.mtime_nsec(),
            }
        })
        .collect::<Vec<_>>();
    entries.sort();
    entries
}

#[test]
fn parser_failures_never_warn_or_change_invalid_duplicate_layer_manifests_on_a_terminal() {
    let directory = tempfile::tempdir().unwrap();
    for filename in [
        "layer.yaml",
        "layer.yml",
        "layer.toml",
        "layer.json",
        "layer.jsonc",
    ] {
        fs::write(directory.path().join(filename), "[invalid\n").unwrap();
    }
    let before = state(directory.path());
    for arguments in [
        vec![],
        vec!["--bogus"],
        vec!["inti"],
        vec!["notreal"],
        vec!["render"],
        vec!["help"],
        vec!["help", "init"],
        vec!["help", "add"],
        vec!["help", "remove"],
        vec!["init", "unexpected"],
        vec!["init", "--name"],
        vec!["init", "--format", "yam"],
        vec!["add"],
        vec!["add", "--path", "../rules"],
        vec!["remove"],
        vec!["remove", "--force"],
    ] {
        let output = run(directory.path(), &arguments, Settings::default());
        assert_styled_failure(&output);
        assert_eq!(state(directory.path()), before);
    }
}

#[test]
fn terminal_parser_security_escapes_raw_controls_but_not_generated_layout_or_headline_style() {
    let directory = tempfile::tempdir().unwrap();
    let raw = "--bad\u{1b}[2J\r\n\t\u{85}\u{9b}\u{202e}\u{2028}";
    let escaped = r"--bad\x1b[2J\r\n\t\u{85}\u{9b}\u{202e}\u{2028}";
    let unknown = raw.trim_start_matches("--");
    let escaped_unknown = escaped.trim_start_matches("--");
    for environment in [&[][..], &[("NO_COLOR", "1")][..]] {
        let output = run(
            directory.path(),
            &[unknown],
            Settings {
                environment,
                ..Settings::default()
            },
        );
        assert_eq!(output.status.exit_code(), 2);
        assert!(
            output
                .plain()
                .contains(&format!("Unrecognized command '{escaped_unknown}'."))
        );
        assert!(!output.raw.contains("\x1b[2J"));
        assert_body(&output.plain(), None);
        output.evidence(if environment.is_empty() {
            "usage-command-control-styled"
        } else {
            "usage-command-control-plain"
        });
    }
    for arguments in [vec![raw], vec!["init", raw], vec!["add", raw]] {
        let output = run(directory.path(), &arguments, Settings::default());
        assert_styled_failure(&output);
        let plain = output.plain();
        assert!(plain.contains(escaped), "{plain:?}");
        assert!(plain.contains("Usage:"));
        for forbidden in ['\u{85}', '\u{9b}', '\u{202e}', '\u{2028}', '\t'] {
            assert!(!plain.contains(forbidden), "{plain:?}");
        }
        assert!(!output.raw.contains("\x1b[2J"), "{:?}", output.raw);
        if arguments[0] == "add" {
            assert!(
                plain.matches(escaped).count() >= 2,
                "tip was not escaped: {plain:?}"
            );
        }
        output.evidence(&format!(
            "usage-control-safety-{}",
            arguments[0]
                .trim_start_matches('-')
                .chars()
                .take(3)
                .collect::<String>()
        ));
    }
}

#[test]
fn invalid_utf8_uses_the_same_terminal_body_without_panicking_or_rewriting_argv() {
    use std::ffi::{OsStr, OsString};
    use std::os::unix::ffi::OsStringExt;
    let directory = tempfile::tempdir().unwrap();
    let invalid = OsString::from_vec(vec![b'.', b'/', 0xff]);
    for prefix in [
        vec!["add"],
        vec!["init", "--name"],
        vec!["init", "--format"],
    ] {
        let arguments = prefix
            .iter()
            .map(OsStr::new)
            .chain(std::iter::once(invalid.as_os_str()));
        let output = run_os(directory.path(), arguments, Settings::default());
        assert_styled_failure(&output);
        assert!(output.plain().contains("UTF-8"));
        assert!(!output.plain().contains("panicked"));
        output.evidence(&format!(
            "usage-invalid-utf8-{}",
            prefix.join("-").replace("--", "")
        ));
    }
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
}
