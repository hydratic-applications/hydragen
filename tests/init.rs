use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Barrier};

use hydragen::LayerManifestFormat;
use serde_json::{Value, json};
mod diagnostic_assert_support;
mod diagnostic_body_support;
#[cfg(unix)]
mod output_failure_support;
mod support;
use support::tempdir;

const CURRENT_REQUIREMENT: &str = concat!("=", env!("CARGO_PKG_VERSION"));

fn command(directory: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_hydragen"));
    command
        .current_dir(fs::canonicalize(directory).unwrap())
        .stdin(Stdio::null());
    command
}

fn init(directory: &Path, arguments: &[&str]) -> Output {
    command(directory)
        .arg("init")
        .args(arguments)
        .output()
        .unwrap()
}

fn assert_success(output: &Output) {
    assert_success_in_format(output, LayerManifestFormat::Yaml);
}

fn assert_success_in_format(output: &Output, format: LayerManifestFormat) {
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!(
            "Layer initialised, layer manifest created at: {}\n",
            format.filename()
        )
    );
}

fn assert_failure(output: &Output, message: &str) {
    assert!(!output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        diagnostic_assert_support::contains(
            &stderr,
            message,
            &["--name", "--author", "--description"]
        ),
        "{stderr}"
    );
    assert!(!output.stderr.contains(&b'\x1b'));
}

#[test]
fn short_and_long_flags_create_identical_layer_manifest_bytes_in_every_format() {
    let text = "  \"quoted\" \\path\n配置 🦀  ";
    for format in LayerManifestFormat::ALL {
        for (metadata, expected) in [
            (
                vec![],
                json!({"name":"example", "hydragen":CURRENT_REQUIREMENT}),
            ),
            (
                vec![("-a", "--author", text)],
                json!({"name":"example", "author":{"name":text}, "hydragen":CURRENT_REQUIREMENT}),
            ),
            (
                vec![("-d", "--description", text)],
                json!({"name":"example", "description":text, "hydragen":CURRENT_REQUIREMENT}),
            ),
            (
                vec![
                    ("-d", "--description", text),
                    (
                        "-a",
                        "--author",
                        "Alex <alex@example.com> (https://example.com)",
                    ),
                ],
                json!({"name":"example", "author":{"name":"Alex", "email":"alex@example.com", "url":"https://example.com"}, "description":text, "hydragen":CURRENT_REQUIREMENT}),
            ),
        ] {
            let mut sources = Vec::new();
            for short in [false, true] {
                let directory = tempdir().unwrap();
                let mut arguments = vec![
                    if short { "-f" } else { "--format" },
                    format.extension(),
                    if short { "-n" } else { "--name" },
                    "example",
                ];
                for &(short_flag, long_flag, value) in &metadata {
                    arguments.extend([if short { short_flag } else { long_flag }, value]);
                }
                if metadata.len() == 2 {
                    arguments.extend([
                        "--author-email",
                        "alex@example.com",
                        "--author-url",
                        "https://example.com",
                    ]);
                }
                assert_success_in_format(&init(directory.path(), &arguments), format);
                assert_eq!(
                    independently_read_format(directory.path(), format),
                    expected
                );
                sources.push(fs::read(directory.path().join(format.filename())).unwrap());
                assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
            }
            assert_eq!(sources[0], sources[1], "{format:?}: {metadata:?}");
        }
    }
}

#[test]
fn invalid_short_metadata_keeps_canonical_flag_diagnostics_and_never_writes() {
    for (arguments, flag) in [
        (vec!["-n", "Shared-Config"], "--name"),
        (vec!["-a", " "], "--author"),
        (vec!["-d", " "], "--description"),
        (vec!["-a", "Alex <bad>"], "--author"),
        (vec!["-a", "Alex (https://bad host)"], "--author"),
        (
            vec![
                "-a",
                "Alex <a@example.com>",
                "--author-email",
                "b@example.com",
            ],
            "--author-email",
        ),
        (
            vec![
                "-a",
                "Alex (https://a.example)",
                "--author-url",
                "https://b.example",
            ],
            "--author-url",
        ),
    ] {
        let directory = tempdir().unwrap();
        let output = init(directory.path(), &arguments);
        assert_eq!(output.status.code(), Some(1));
        assert_failure(&output, flag);
        let error = String::from_utf8_lossy(&output.stderr);
        assert_eq!(error.matches("No files were changed.").count(), 1);
        diagnostic_body_support::assert_compact(&error);
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
    }
}

#[test]
fn author_contacts_and_shorthand_generate_ordered_objects_in_every_format() {
    for format in LayerManifestFormat::ALL {
        for (text, email, url, expected) in [
            ("  Équipe 🦀  ", None, None, json!({"name":"  Équipe 🦀  "})),
            (
                "Alex <alex@example.com>",
                None,
                None,
                json!({"name":"Alex", "email":"alex@example.com"}),
            ),
            (
                "Alex (mailto:alex@example.com)",
                None,
                None,
                json!({"name":"Alex", "url":"mailto:alex@example.com"}),
            ),
            (
                "Alex <alex@example.com> (https://alex.example)",
                Some("alex@example.com"),
                Some("https://alex.example"),
                json!({"name":"Alex", "email":"alex@example.com", "url":"https://alex.example"}),
            ),
            (
                "Alex (team)",
                Some("other@example.com"),
                Some("https://example.com/a?q=x&v=2"),
                json!({"name":"Alex (team)", "email":"other@example.com", "url":"https://example.com/a?q=x&v=2"}),
            ),
        ] {
            let directory = tempdir().unwrap();
            let mut arguments = vec![
                "--format",
                format.extension(),
                "--description",
                "Root description",
                "--author",
                text,
            ];
            if let Some(value) = url {
                arguments.extend(["--author-url", value]);
            }
            if let Some(value) = email {
                arguments.extend(["--author-email", value]);
            }
            let output = init(directory.path(), &arguments);
            assert_success_in_format(&output, format);
            let loaded = hydragen::discover(directory.path())
                .unwrap()
                .load()
                .unwrap();
            assert_eq!(loaded.document["author"], expected);
            assert_eq!(loaded.document["description"], "Root description");
            assert_eq!(loaded.compatibility, CURRENT_REQUIREMENT);
            assert_eq!(loaded.document["hydragen"], CURRENT_REQUIREMENT);
            assert_eq!(
                loaded.document["name"],
                directory.path().file_name().unwrap().to_str().unwrap()
            );
            let source = fs::read_to_string(directory.path().join(format.filename())).unwrap();
            assert!(source.ends_with('\n'));
            let email = source.find(if format == LayerManifestFormat::Toml {
                "email ="
            } else {
                "email"
            });
            let url = source.find(if format == LayerManifestFormat::Toml {
                "url ="
            } else {
                "url"
            });
            if let (Some(email), Some(url)) = (email, url) {
                assert!(email < url, "{source}");
            }
            if format == LayerManifestFormat::Toml {
                assert!(
                    source.find("description =").unwrap() < source.find("[author]").unwrap(),
                    "{source}"
                );
                assert!(
                    source.find("hydragen =").unwrap() < source.find("[author]").unwrap(),
                    "{source}"
                );
            }
        }
    }
}

#[test]
fn invalid_author_components_and_conflicts_have_relevant_flags_and_no_writes() {
    for (arguments, flags, location) in [
        (
            vec!["--author", "Alex <not-an-email>"],
            vec!["--author"],
            "/author/email",
        ),
        (
            vec!["--author", "Alex (https://bad host)"],
            vec!["--author"],
            "/author/url",
        ),
        (
            vec!["--author", "Alex", "--author-email", ""],
            vec!["--author-email"],
            "/author/email",
        ),
        (
            vec!["--author", "Alex", "--author-url", "relative/path"],
            vec!["--author-url"],
            "/author/url",
        ),
        (
            vec![
                "--author",
                "Alex <a@example.com>",
                "--author-email",
                "b@example.com",
            ],
            vec!["--author", "--author-email"],
            "author.email",
        ),
        (
            vec![
                "--author",
                "Alex (https://a.example)",
                "--author-url",
                "https://b.example",
            ],
            vec!["--author", "--author-url"],
            "author.url",
        ),
        (
            vec!["--author", "Alex <bad>", "--author-email", "bad"],
            vec!["--author"],
            "/author/email",
        ),
        (
            vec!["--author", "Alex <a@example.com>", "--author-email", "bad"],
            vec!["--author-email"],
            "/author/email",
        ),
    ] {
        let directory = tempdir().unwrap();
        let output = init(directory.path(), &arguments);
        assert_eq!(output.status.code(), Some(1));
        for flag in flags {
            assert_failure(&output, flag);
        }
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(error.contains(location), "{error}");
        assert_eq!(error.matches("No files were changed.").count(), 1);
        assert!(!error.contains("Author (optional)"));
        diagnostic_body_support::assert_compact(&error);
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
    }
}

#[test]
fn contact_usage_failures_precede_occupied_target_checks_and_help_stays_successful() {
    for flag in ["--author-email", "--author-url"] {
        for arguments in [
            vec![flag],
            vec![flag, "value"],
            vec!["--author", "Alex", flag],
        ] {
            let directory = tempdir().unwrap();
            let path = directory.path().join("layer.yaml");
            fs::write(&path, "invalid occupied layer manifest").unwrap();
            let output = init(directory.path(), &arguments);
            assert_eq!(output.status.code(), Some(2));
            assert_failure(
                &output,
                if arguments.len() == 2 {
                    "--author <AUTHOR>"
                } else {
                    flag
                },
            );
            let error = String::from_utf8_lossy(&output.stderr);
            assert!(error.contains("hydragen init --help"), "{error}");
            assert!(!error.contains("already has a layer manifest"));
            assert_eq!(
                fs::read_to_string(path).unwrap(),
                "invalid occupied layer manifest"
            );
        }
        let directory = tempdir().unwrap();
        let output = init(directory.path(), &[flag, "value", "--help"]);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
    }
}

fn assert_occupied_layer_manifest(output: &Output) {
    assert_failure(output, "This directory already has a layer manifest (");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let refusal = stderr.split_once("Error: ").unwrap().1;
    assert_eq!(refusal.lines().count(), 3, "{stderr}");
    assert!(
        refusal.lines().nth(1).unwrap().trim().is_empty(),
        "{stderr}"
    );
    let advice = refusal.lines().nth(2).unwrap().trim();
    assert_eq!(
        advice,
        "Initialisation creates a new layer manifest; it won’t overwrite an existing one."
    );
    for unsafe_advice in ["delete", "remove", "--force"] {
        assert!(!advice.contains(unsafe_advice), "{stderr}");
    }
}

#[test]
fn non_interactive_override_is_accepted_before_and_after_init() {
    for arguments in [
        vec!["--non-interactive", "init", "--name", "example"],
        vec!["init", "--name", "example", "--non-interactive"],
    ] {
        let directory = tempdir().unwrap();
        assert_success(&command(directory.path()).args(arguments).output().unwrap());
        assert_eq!(
            read_layer_manifest(directory.path()),
            json!({"name": "example", "hydragen":CURRENT_REQUIREMENT})
        );
    }
}

#[test]
fn ci_and_explicit_override_use_the_directory_name_without_prompts() {
    for ci in ["true", "1", "false", "0"] {
        let directory = tempdir().unwrap();
        let output = command(directory.path())
            .env("CI", ci)
            .args(["init", "--non-interactive"])
            .output()
            .unwrap();
        assert_success(&output);
        assert_eq!(
            read_layer_manifest(directory.path()),
            json!({"name": directory.path().file_name().unwrap().to_str().unwrap(), "hydragen":CURRENT_REQUIREMENT})
        );
    }
}

#[test]
fn captured_results_and_diagnostics_stay_plain_even_when_colour_is_forced() {
    for ci in ["", "false", "0", "true", "1"] {
        for format in LayerManifestFormat::ALL {
            let directory = tempdir().unwrap();
            let run = |arguments: &[&str]| {
                command(directory.path())
                    .env("CI", ci)
                    .env("TERM", "xterm-256color")
                    .env_remove("NO_COLOR")
                    .env_remove("CLICOLOR")
                    .env("CLICOLOR_FORCE", "1")
                    .args(arguments)
                    .output()
                    .unwrap()
            };
            let invalid = run(&["init", "--format", format.extension(), "--name", " "]);
            assert_failure(&invalid, "--name");
            assert!(!String::from_utf8_lossy(&invalid.stderr).contains('✕'));
            assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);

            let output = run(&["init", "--format", format.extension()]);
            assert_success_in_format(&output, format);
            let original = fs::read(directory.path().join(format.filename())).unwrap();
            let duplicate = LayerManifestFormat::ALL
                .into_iter()
                .find(|other| *other != format)
                .unwrap();
            fs::write(directory.path().join(duplicate.filename()), "keep").unwrap();
            let refused = run(&["init"]);
            assert_occupied_layer_manifest(&refused);
            let stderr = String::from_utf8_lossy(&refused.stderr);
            assert_eq!(stderr.matches("Warning:").count(), 1, "{stderr}");
            assert!(stderr.find("Warning:").unwrap() < stderr.find("Error:").unwrap());
            for forbidden in ["Hydragen", "Initialise a layer", "✓", "▲", "✕"] {
                assert!(!stderr.contains(forbidden), "{stderr}");
            }
            assert_eq!(
                fs::read(directory.path().join(format.filename())).unwrap(),
                original
            );
            assert_eq!(
                fs::read_to_string(directory.path().join(duplicate.filename())).unwrap(),
                "keep"
            );
            assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 2);
        }
    }
}

#[test]
fn version_flags_print_only_the_version_number() {
    for flag in ["--version", "-V"] {
        let directory = tempdir().unwrap();
        let output = command(directory.path())
            .env("CI", "true")
            .env("CLICOLOR_FORCE", "1")
            .arg(flag)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(output.stderr.is_empty(), "{output:?}");
        assert_eq!(
            output.stdout,
            format!("{}\n", env!("CARGO_PKG_VERSION")).as_bytes()
        );
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
    }
}

#[test]
fn help_and_version_bypass_input_collection() {
    for arguments in [vec!["--help"], vec!["init", "--help"], vec!["--version"]] {
        let directory = tempdir().unwrap();
        let output = command(directory.path())
            .env("CI", "true")
            .args(arguments)
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert!(!output.stdout.contains(&b'\x1b'));
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
    }
}

#[test]
fn a_live_input_pipe_is_not_read_or_awaited() {
    use std::time::{Duration, Instant};

    let directory = tempdir().unwrap();
    let mut child = command(directory.path())
        .arg("init")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _input = child.stdin.take().unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("Non-interactive init waited for input");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_success(&child.wait_with_output().unwrap());
    assert_eq!(
        read_layer_manifest(directory.path()),
        json!({"name": directory.path().file_name().unwrap().to_str().unwrap(), "hydragen":CURRENT_REQUIREMENT})
    );
}

#[cfg(unix)]
#[test]
fn a_result_output_failure_does_not_claim_the_layer_manifest_was_not_created() {
    let directory = tempdir().unwrap();
    fs::write(directory.path().join("keep.txt"), "untouched").unwrap();
    let capture = output_failure_support::run(
        directory.path(),
        &["init", "--name", "example"],
        output_failure_support::Stream::Stdout,
        output_failure_support::Delivery::BrokenPipe,
    )
    .unwrap();
    let output = capture.output;
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_failure(&output, "was already created");
    assert_eq!(
        String::from_utf8_lossy(&output.stderr)
            .matches("Error:")
            .count(),
        1
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("Broken pipe"));
    diagnostic_body_support::assert_compact(&String::from_utf8_lossy(&output.stderr));
    assert!(!String::from_utf8_lossy(&output.stderr).contains("No files were changed"));
    assert_eq!(
        read_layer_manifest(directory.path()),
        json!({"name": "example", "hydragen":CURRENT_REQUIREMENT})
    );
    assert_eq!(
        fs::read_to_string(directory.path().join("keep.txt")).unwrap(),
        "untouched"
    );
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 2);
    assert!(capture.consumed.is_empty());
}

#[cfg(unix)]
#[test]
fn a_live_result_reader_receives_the_complete_init_report_before_assertions() {
    let directory = tempdir().unwrap();
    let capture = output_failure_support::run(
        directory.path(),
        &["init", "--name", "example"],
        output_failure_support::Stream::Stdout,
        output_failure_support::Delivery::LiveReader,
    )
    .unwrap();
    assert!(capture.output.status.success(), "{:?}", capture.output);
    assert!(capture.output.stdout.is_empty());
    assert!(capture.output.stderr.is_empty());
    assert_eq!(
        capture.consumed,
        b"Layer initialised, layer manifest created at: layer.yaml\n"
    );
    assert_eq!(
        read_layer_manifest(directory.path()),
        json!({"name":"example", "hydragen":CURRENT_REQUIREMENT})
    );
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn closed_stdout_runtime_acceptance_is_distinct_from_a_returned_broken_pipe() {
    let directory = tempdir().unwrap();
    let capture = output_failure_support::run(
        directory.path(),
        &["init", "--name", "example"],
        output_failure_support::Stream::Stdout,
        output_failure_support::Delivery::ClosedDescriptor,
    )
    .unwrap();
    assert_eq!(
        capture.output.status.code(),
        Some(0),
        "{:?}",
        capture.output
    );
    assert!(capture.output.stdout.is_empty());
    assert!(capture.output.stderr.is_empty());
    assert_eq!(
        read_layer_manifest(directory.path()),
        json!({"name":"example", "hydragen":CURRENT_REQUIREMENT})
    );
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}

fn read_layer_manifest(directory: &Path) -> Value {
    // Independent parser validation: do not rely on Hydragen's matching reader.
    independently_read_format(directory, LayerManifestFormat::Yaml)
}

#[test]
fn initialises_without_git_and_creates_only_the_layer_manifest() {
    let directory = tempdir().unwrap();
    assert_success(&init(directory.path(), &["--name", "example"]));
    assert_eq!(
        read_layer_manifest(directory.path()),
        json!({"name": "example", "hydragen":CURRENT_REQUIREMENT})
    );
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[test]
fn accepts_independent_optional_fields() {
    for (arguments, expected) in [
        (
            vec!["--author", "Team"],
            json!({"name": "example", "author": {"name": "Team"}, "hydragen":CURRENT_REQUIREMENT}),
        ),
        (
            vec!["--description", "Layer"],
            json!({"name": "example", "description": "Layer", "hydragen":CURRENT_REQUIREMENT}),
        ),
        (
            vec!["--author", "Team", "--description", "Layer"],
            json!({"name": "example", "author": {"name": "Team"}, "description": "Layer", "hydragen":CURRENT_REQUIREMENT}),
        ),
    ] {
        let directory = tempdir().unwrap();
        let mut flags = vec!["--name", "example"];
        flags.extend(arguments);
        assert_success(&init(directory.path(), &flags));
        assert_eq!(read_layer_manifest(directory.path()), expected);
    }
}

#[test]
fn optional_metadata_preserves_whitespace_escaping_and_unicode() {
    let directory = tempdir().unwrap();
    let text = "  \"quoted\" \\path\n配置 🦀  ";
    assert_success(&init(
        directory.path(),
        &[
            "--name",
            "@example/.config",
            "--author",
            text,
            "--description",
            text,
        ],
    ));
    assert_eq!(
        read_layer_manifest(directory.path()),
        json!({"name": "@example/.config", "author": {"name": text}, "description": text, "hydragen":CURRENT_REQUIREMENT})
    );
}

#[test]
fn omitted_name_defaults_to_the_current_directory() {
    for arguments in [
        vec![],
        vec!["--author", "Team"],
        vec!["--description", "Layer"],
        vec!["--author", "Team", "--description", "Layer"],
    ] {
        let directory = tempdir().unwrap();
        let output = init(directory.path(), &arguments);
        assert_success(&output);
        let result = read_layer_manifest(directory.path());
        assert_eq!(
            result["name"],
            directory.path().file_name().unwrap().to_str().unwrap()
        );
        assert_eq!(
            result.get("author").is_some(),
            arguments.contains(&"--author")
        );
        assert_eq!(
            result.get("description").is_some(),
            arguments.contains(&"--description")
        );
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }
}

#[test]
fn supplied_blank_metadata_is_an_error_without_writes() {
    for flag in ["--name", "--author", "--description"] {
        for value in ["", " \t\n", "\u{00a0}\u{2003}", "\u{85}"] {
            let directory = tempdir().unwrap();
            let arguments = if flag == "--name" {
                vec![flag, value]
            } else {
                vec!["--name", "example", flag, value]
            };
            assert_failure(&init(directory.path(), &arguments), flag);
            assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
        }
    }
}

#[test]
fn every_format_rejects_invalid_name_flags_without_normalization_or_writes() {
    let mut names: Vec<_> = [
        "Shared-Config",
        " shared-config",
        "shared-config ",
        "shared config",
        "café",
        "配置",
        "\u{feff}",
        ".config",
        "_config",
        "@scope",
        "@/config",
        "@scope/",
        "@Scope/config",
        "@scope/Config",
        "@.scope/config",
        "@_scope/config",
        "scope/config",
        "name@1.2.3",
        "config\n",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    names.extend(["a".repeat(215), format!("@s/{}", "a".repeat(212))]);
    for format in LayerManifestFormat::ALL {
        for name in &names {
            let directory = tempdir().unwrap();
            let output = init(
                directory.path(),
                &["--format", format.extension(), "--name", name],
            );
            assert_failure(&output, "--name");
            let diagnostic = String::from_utf8_lossy(&output.stderr);
            assert!(
                !diagnostic.contains("non-whitespace"),
                "{name:?}: {diagnostic}"
            );
            assert!(!diagnostic.contains("non-blank"), "{name:?}: {diagnostic}");
            assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
        }
    }
}

#[test]
fn every_format_preserves_valid_scoped_names_and_full_name_length_boundaries() {
    let mut names: Vec<_> = [
        "shared-config.v2_rules",
        "my_project",
        "---",
        "@scope/.config",
        "@scope/_config",
        "node_modules",
        "fs",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    names.extend(["a".repeat(214), format!("@s/{}", "a".repeat(211))]);
    for format in LayerManifestFormat::ALL {
        for name in &names {
            let directory = tempdir().unwrap();
            // Equals syntax keeps leading hyphens in the explicit value rather
            // than asking clap to treat them as another option.
            let name_flag = format!("--name={name}");
            let output = init(
                directory.path(),
                &["--format", format.extension(), &name_flag],
            );
            assert_success_in_format(&output, format);
            assert_eq!(
                independently_read_format(directory.path(), format),
                json!({"name": name, "hydragen":CURRENT_REQUIREMENT})
            );
            assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
        }
    }
}

#[test]
fn metadata_flags_still_require_values_when_used() {
    for flag in ["--name", "--author", "--description"] {
        let directory = tempdir().unwrap();
        assert_failure(&init(directory.path(), &[flag]), flag);
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
    }
}

#[test]
fn help_explains_defaults_and_optional_metadata_without_writes() {
    let directory = tempdir().unwrap();
    for arguments in [vec!["--help"], vec!["init", "--help"]] {
        let output = command(directory.path()).args(&arguments).output().unwrap();
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let help = String::from_utf8_lossy(&output.stdout);
        let prose = help.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(help.contains("Usage:"));
        if arguments.len() == 2 {
            for expected in [
                "Set the layer name",
                "current directory name",
                "Credit a person or organisation",
                "Describe what the layer provides",
                "hydragen init --name shared-rules",
                "Name <email> (URL); contacts optional",
                "requires --author",
                "--format <FORMAT>",
                "yaml, yml, toml, json, jsonc",
                "defaults to yaml (layer.yaml)",
                "With any input flag, init runs without follow-up questions",
                "Prompts require stdin, stdout, and stderr to be terminals.",
                "CI or --non-interactive disables prompts.",
                "Author and description are optional.",
                "Without a suggestion, enter a name at the prompt or supply --name.",
                "Explicit names are kept unchanged.",
            ] {
                assert!(prose.contains(expected), "{help}");
            }
            assert!(!prose.contains("Included contacts may become public"));
            assert!(!prose.contains("Guided Author offers project-declared authors"));
        }
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
    }
}

#[test]
fn captured_help_uses_the_unknown_width_fallback_and_stays_plain() {
    let directory = tempdir().unwrap();
    let output = command(directory.path())
        .env_remove("COLUMNS")
        .env("CLICOLOR_FORCE", "1")
        .args(["init", "--help"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert!(!output.stdout.contains(&b'\x1b'));
    let help = String::from_utf8(output.stdout).unwrap();
    let longest = help.lines().map(console::measure_text_width).max().unwrap();
    assert!((81..=100).contains(&longest), "{help}");
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
}

#[cfg(unix)]
#[test]
fn copied_help_examples_keep_their_shell_arguments() {
    let parent = tempdir().unwrap();
    let output = command(parent.path())
        .env_remove("COLUMNS")
        .args(["init", "--help"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).unwrap();
    let examples = help
        .split("Examples:\n")
        .nth(1)
        .unwrap()
        .split("\n\nInput:")
        .next()
        .unwrap();
    let mut commands = Vec::new();
    let mut current = String::new();
    for line in examples.lines() {
        if line.is_empty() {
            assert!(current.is_empty(), "blank line splits a continued example");
            continue;
        }
        current.push_str(line.trim_start());
        current.push('\n');
        if !line.ends_with('\\') {
            commands.push(std::mem::take(&mut current));
        }
    }
    assert_eq!(commands.len(), 3);
    assert!(current.is_empty());
    for (index, script) in commands.iter().enumerate() {
        let directory = parent.path().join(format!("example-{index}"));
        fs::create_dir(&directory).unwrap();
        let script = script.replacen("hydragen", "\"$HYDRAGEN\"", 1);
        let output = Command::new("/bin/sh")
            .args(["-c", &script])
            .env("HYDRAGEN", env!("CARGO_BIN_EXE_hydragen"))
            .current_dir(&directory)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let format = if index == 2 {
            assert_success_in_format(&output, LayerManifestFormat::Json);
            LayerManifestFormat::Json
        } else {
            assert_success(&output);
            LayerManifestFormat::Yaml
        };
        let expected = match index {
            0 | 2 => json!({"name": format!("example-{index}"), "hydragen":CURRENT_REQUIREMENT}),
            1 => json!({"name": "shared-rules", "hydragen":CURRENT_REQUIREMENT}),
            _ => unreachable!(),
        };
        assert_eq!(independently_read_format(&directory, format), expected);
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
    }
}

#[test]
fn transformed_directory_suggestions_are_shared_by_flag_only_routes() {
    for format in LayerManifestFormat::ALL {
        for (name, expected) in [
            ("HT001", "ht001"),
            ("MyProject", "myproject"),
            ("My_Project", "my-project"),
            #[cfg(not(windows))]
            (" My__ Project ", "my-project"),
            #[cfg(windows)]
            (" My__ Project", "my-project"),
            ("Café", "cafe"),
            ("Cafe\u{301}", "cafe"),
            ("Crème_Brûlée", "creme-brulee"),
            ("São Paulo", "sao-paulo"),
            ("123", "123"),
            ("my--project", "my--project"),
            ("my.project", "my.project"),
        ] {
            let parent = tempdir().unwrap();
            let directory = parent.path().join(name);
            fs::create_dir(&directory).unwrap();
            let output = init(&directory, &["--format", format.extension()]);
            assert_success_in_format(&output, format);
            assert_eq!(
                independently_read_format(&directory, format),
                json!({"name": expected, "hydragen":CURRENT_REQUIREMENT})
            );
            assert!(directory.is_dir(), "the directory spelling must not change");
            assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
        }
    }
}

#[test]
fn unavailable_directory_suggestions_allow_explicit_overrides() {
    for name in [
        #[cfg(not(windows))]
        " My Project 配置 🦀 ",
        #[cfg(windows)]
        " My Project 配置 🦀",
        ".project",
        "東京-project",
        "straße",
        "\u{301}project",
        "project\u{fe0f}",
        "project!\u{301}",
        "K-project",
        "Å-project",
    ] {
        let parent = tempdir().unwrap();
        let directory = parent.path().join(name);
        fs::create_dir(&directory).unwrap();
        assert_failure(&init(&directory, &[]), "Supply --name explicitly");
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 0);
        assert_success(&init(&directory, &["--name", "explicit"]));
        assert_eq!(
            read_layer_manifest(&directory),
            json!({"name": "explicit", "hydragen":CURRENT_REQUIREMENT})
        );
    }
}

#[cfg(unix)]
#[test]
fn an_unusable_directory_name_needs_an_explicit_override() {
    let parent = tempdir().unwrap();
    let directory = parent.path().join("   ");
    fs::create_dir(&directory).unwrap();
    assert_failure(&init(&directory, &[]), "Supply --name explicitly");
    assert!(!directory.join("layer.yaml").exists());
    assert_success(&init(&directory, &["--name", "explicit"]));
    assert_eq!(
        read_layer_manifest(&directory),
        json!({"name": "explicit", "hydragen":CURRENT_REQUIREMENT})
    );
}

#[test]
fn initialises_at_git_roots_without_modifying_existing_files() {
    for git_directory in [true, false] {
        let directory = tempdir().unwrap();
        let marker = directory.path().join(".git");
        let git_file = if git_directory {
            fs::create_dir(&marker).unwrap();
            marker.join("config")
        } else {
            marker.clone()
        };
        fs::write(&git_file, b"existing git metadata\n").unwrap();
        fs::create_dir(directory.path().join("src")).unwrap();
        let source = directory.path().join("src/main.txt");
        fs::write(&source, b"existing source\n").unwrap();
        fs::write(directory.path().join(".gitignore"), b"existing ignore\n").unwrap();
        assert_success(&init(directory.path(), &["--name", "example"]));
        assert_eq!(fs::read(&git_file).unwrap(), b"existing git metadata\n");
        assert_eq!(fs::read(source).unwrap(), b"existing source\n");
        assert_eq!(
            fs::read(directory.path().join(".gitignore")).unwrap(),
            b"existing ignore\n"
        );
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 4);
    }
}

#[test]
fn refuses_nested_locations_and_identifies_the_repository_root() {
    for git_directory in [true, false] {
        let directory = tempdir().unwrap();
        let marker = directory.path().join(".git");
        if git_directory {
            fs::create_dir(marker).unwrap();
        } else {
            fs::write(marker, "gitdir: somewhere\n").unwrap();
        }
        let nested = directory.path().join("nested");
        fs::create_dir(&nested).unwrap();
        let output = init(&nested, &["--name", "example"]);
        assert_failure(&output, "repository root");
        assert!(
            String::from_utf8_lossy(&output.stderr)
                .contains(&*directory.path().canonicalize().unwrap().to_string_lossy())
        );
        assert!(!directory.path().join("layer.yaml").exists());
        assert_eq!(fs::read_dir(nested).unwrap().count(), 0);
    }
}

#[test]
fn a_nested_repository_uses_its_own_root() {
    let directory = tempdir().unwrap();
    fs::create_dir(directory.path().join(".git")).unwrap();
    let nested = directory.path().join("nested");
    fs::create_dir(&nested).unwrap();
    fs::write(nested.join(".git"), "gitdir: somewhere\n").unwrap();
    assert_success(&init(&nested, &["--name", "example"]));
    assert!(!directory.path().join("layer.yaml").exists());
}

#[test]
fn refuses_existing_layer_manifests_even_when_malformed() {
    for original in [b"not valid JSON".as_slice(), b"{\"name\":\"existing\"}\n"] {
        let directory = tempdir().unwrap();
        let path = directory.path().join("layer.json");
        fs::write(&path, original).unwrap();
        let output = init(directory.path(), &["--name", "replacement"]);
        assert_occupied_layer_manifest(&output);
        assert!(String::from_utf8_lossy(&output.stderr).contains("layer.json"));
        assert_eq!(fs::read(path).unwrap(), original);
    }
}

#[test]
fn occupied_layer_manifest_guidance_uses_the_filename_in_a_long_unicode_directory() {
    let parent = tempdir().unwrap();
    let directory = parent
        .path()
        .join(format!("Project 配置 🦀 {}", "long-name-".repeat(15)));
    fs::create_dir(&directory).unwrap();
    let path = directory.join("layer.json");
    fs::write(&path, "not a valid layer manifest").unwrap();
    let output = init(&directory, &["--name", "example"]);
    assert_occupied_layer_manifest(&output);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.starts_with("Error: This directory already has a layer manifest (layer.json).\n")
    );
    assert!(!stderr.contains(&directory.display().to_string()));
    assert!(!stderr.contains(&directory.canonicalize().unwrap().display().to_string()));
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "not a valid layer manifest"
    );
    assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
}

#[test]
fn repeated_init_leaves_the_layer_manifest_unchanged() {
    let directory = tempdir().unwrap();
    assert_success(&init(directory.path(), &["--name", "first"]));
    let original = fs::read(directory.path().join("layer.yaml")).unwrap();
    assert_occupied_layer_manifest(&init(directory.path(), &["--name", "second"]));
    assert_eq!(
        fs::read(directory.path().join("layer.yaml")).unwrap(),
        original
    );
}

#[test]
fn a_directory_at_the_layer_manifest_path_is_not_replaced() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("layer.json");
    fs::create_dir(&path).unwrap();
    fs::write(path.join("keep.txt"), "keep").unwrap();
    assert_occupied_layer_manifest(&init(directory.path(), &["--name", "example"]));
    assert_eq!(fs::read_to_string(path.join("keep.txt")).unwrap(), "keep");
}

#[cfg(unix)]
#[test]
fn existing_and_dangling_symlinks_are_not_followed_or_replaced() {
    use std::os::unix::fs::symlink;

    for target_exists in [true, false] {
        let directory = tempdir().unwrap();
        let target = directory.path().join("target");
        if target_exists {
            fs::write(&target, "keep").unwrap();
        }
        let path = directory.path().join("layer.json");
        symlink(&target, &path).unwrap();
        assert_occupied_layer_manifest(&init(directory.path(), &["--name", "example"]));
        assert_eq!(fs::read_link(path).unwrap(), target);
        if target_exists {
            assert_eq!(fs::read_to_string(target).unwrap(), "keep");
        } else {
            assert!(!target.exists());
        }
    }
}

#[test]
fn concurrent_init_has_one_winner_without_overwriting_it() {
    let directory = tempdir().unwrap();
    let barrier = Arc::new(Barrier::new(2));
    let handles: Vec<_> = ["first", "second"]
        .into_iter()
        .map(|name| {
            let directory = directory.path().to_owned();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                barrier.wait();
                (name, init(&directory, &["--name", name]))
            })
        })
        .collect();
    let outputs: Vec<_> = handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .collect();
    assert_eq!(
        outputs
            .iter()
            .filter(|(_, output)| output.status.success())
            .count(),
        1
    );
    for (_, output) in &outputs {
        if output.status.success() {
            assert_success(output);
        } else {
            assert_occupied_layer_manifest(output);
        }
    }
    let (winner, _) = outputs
        .iter()
        .find(|(_, output)| output.status.success())
        .unwrap();
    assert_eq!(read_layer_manifest(directory.path())["name"], *winner);
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[test]
fn runs_without_stdin_git_or_service_configuration() {
    let directory = tempdir().unwrap();
    let mut isolated = command(directory.path());
    isolated.env_clear();
    if let Some(profile) = std::env::var_os("LLVM_PROFILE_FILE") {
        isolated.env("LLVM_PROFILE_FILE", profile);
    }
    let output = isolated
        .env("PATH", directory.path())
        .args(["init", "--name", "example"])
        .output()
        .unwrap();
    assert_success(&output);
    assert_eq!(
        read_layer_manifest(directory.path()),
        json!({"name": "example", "hydragen":CURRENT_REQUIREMENT})
    );
}

#[cfg(unix)]
#[test]
fn inspection_errors_are_reported_without_writes() {
    use std::os::unix::fs::symlink;

    let directory = tempdir().unwrap();
    symlink(".git", directory.path().join(".git")).unwrap();
    let output = init(directory.path(), &["--name", "example"]);
    assert_failure(&output, "inspect repository marker");
    assert!(String::from_utf8_lossy(&output.stderr).contains(".git"));
    assert!(!directory.path().join("layer.yaml").exists());
}

#[cfg(unix)]
#[test]
fn write_failures_report_the_path_without_false_success() {
    let directory = tempdir().unwrap();
    // Limit only the child process. Ignoring SIGXFSZ makes write return an error
    // instead of killing the CLI, so this exercises its real write-error branch.
    // This child cannot save a coverage file either. Discard only its profiling
    // output rather than mixing LLVM's own write error into the CLI diagnostic.
    let output = Command::new("/bin/sh")
        .args([
            "-c",
            "export LLVM_PROFILE_FILE=/dev/null\ntrap '' XFSZ\nulimit -f 0\nexec \"$1\" init --name example",
            "write-failure",
            env!("CARGO_BIN_EXE_hydragen"),
        ])
        .current_dir(directory.path())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_failure(&output, "write layer manifest");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("layer.yaml"));
    assert!(stderr.contains("An empty or partially written layer manifest may remain"));
    assert!(!stderr.contains("No files were changed"));
    diagnostic_body_support::assert_compact(&stderr);
    assert_eq!(fs::read(directory.path().join("layer.yaml")).unwrap(), b"");
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}

fn independently_read_format(directory: &Path, format: LayerManifestFormat) -> Value {
    let text = fs::read_to_string(directory.join(format.filename())).unwrap();
    assert!(text.ends_with('\n'));
    let document = match format {
        LayerManifestFormat::Yaml | LayerManifestFormat::Yml => {
            serde_saphyr::from_str(&text).unwrap()
        }
        LayerManifestFormat::Toml => {
            let table: toml::Table = toml::from_str(&text).unwrap();
            serde_json::to_value(table).unwrap()
        }
        LayerManifestFormat::Json | LayerManifestFormat::Jsonc => {
            serde_json::from_str(&text).unwrap()
        }
    };
    hydragen::layer_manifest::schema::validate(&document).unwrap();
    assert_eq!(document["hydragen"], CURRENT_REQUIREMENT);
    document
}

#[test]
fn every_format_flag_alone_uses_directory_name_and_exact_filename() {
    for format in LayerManifestFormat::ALL {
        let directory = tempdir().unwrap();
        let output = init(directory.path(), &["--format", format.extension()]);
        assert_success_in_format(&output, format);
        assert_eq!(
            independently_read_format(directory.path(), format),
            json!({"name": directory.path().file_name().unwrap().to_str().unwrap(), "hydragen":CURRENT_REQUIREMENT})
        );
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }
}

#[test]
fn all_formats_preserve_metadata_and_omit_unsupplied_fields() {
    for format in LayerManifestFormat::ALL {
        for author in [false, true] {
            for description in [false, true] {
                let directory = tempdir().unwrap();
                let text = "  true # \"quoted\" \\path\n配置 🦀  ";
                let mut args = vec!["--format", format.extension(), "--name", "@example/_config"];
                if author {
                    args.extend(["--author", text]);
                }
                if description {
                    args.extend(["--description", text]);
                }
                let output = init(directory.path(), &args);
                assert_success_in_format(&output, format);
                let document = independently_read_format(directory.path(), format);
                assert_eq!(document["name"], "@example/_config");
                assert_eq!(
                    document.get("author"),
                    author.then(|| json!({"name": text})).as_ref()
                );
                assert_eq!(
                    document.get("description"),
                    description.then(|| json!(text)).as_ref()
                );
                assert_eq!(
                    document.as_object().unwrap().len(),
                    2 + usize::from(author) + usize::from(description)
                );
                assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
            }
        }
    }
}

#[test]
fn all_formats_transform_directory_suggestions_and_preserve_optional_combinations() {
    for format in LayerManifestFormat::ALL {
        for author in [false, true] {
            for description in [false, true] {
                let parent = tempdir().unwrap();
                let directory = parent.path().join("my-project.v2_config");
                fs::create_dir(&directory).unwrap();
                let mut args = vec!["--format", format.extension()];
                let mut expected =
                    json!({"name": "my-project.v2-config", "hydragen":CURRENT_REQUIREMENT});
                if author {
                    args.extend(["--author", "Team"]);
                    expected["author"] = json!({"name": "Team"});
                }
                if description {
                    args.extend(["--description", "Layer"]);
                    expected["description"] = json!("Layer");
                }
                let output = init(&directory, &args);
                assert_success_in_format(&output, format);
                assert_eq!(independently_read_format(&directory, format), expected);
                assert_eq!(fs::read_dir(directory).unwrap().count(), 1);
            }
        }
    }
}

#[test]
fn all_cli_codecs_preserve_schema_unicode_and_overflow_looking_strings() {
    for format in LayerManifestFormat::ALL {
        for value in [
            "\u{feff}",
            "\u{85}visible\u{2003}",
            "18446744073709551616",
            "0x1_0000_0000_0000_0000",
            "-9223372036854775809",
            "0B10000000000000000000000000000000000000000000000000000000000000000",
        ] {
            let directory = tempdir().unwrap();
            // Optional metadata keeps arbitrary strings, including leading minus.
            let author = format!("--author={value}");
            let description = format!("--description={value}");
            let output = init(
                directory.path(),
                &[
                    "--format",
                    format.extension(),
                    "--name",
                    "example",
                    &author,
                    &description,
                ],
            );
            assert!(output.status.success(), "{format}: {value:?}: {output:?}");
            assert!(output.stderr.is_empty(), "{output:?}");
            assert_eq!(
                independently_read_format(directory.path(), format),
                json!({"name": "example", "author": {"name": value}, "description": value, "hydragen":CURRENT_REQUIREMENT})
            );
            // The real loader must also preserve writer-quoted numeric-looking strings.
            assert_eq!(
                hydragen::discover(directory.path())
                    .unwrap()
                    .load()
                    .unwrap()
                    .document,
                json!({"name": "example", "author": {"name": value}, "description": value, "hydragen":CURRENT_REQUIREMENT})
            );
        }
    }
}

#[test]
fn every_format_retains_exact_full_output_and_invalid_input_diagnostics() {
    for format in LayerManifestFormat::ALL {
        let directory = tempdir().unwrap();
        let output = init(
            directory.path(),
            &[
                "--format",
                format.extension(),
                "--name",
                "example",
                "--author",
                "Example team",
                "--description",
                "Shared rules",
            ],
        );
        assert_success_in_format(&output, format);
        let expected = match format {
            LayerManifestFormat::Yaml | LayerManifestFormat::Yml => {
                "name: example\nauthor:\n  name: Example team\ndescription: Shared rules\nhydragen: =0.0.1\n"
            }
            LayerManifestFormat::Toml => {
                "name = \"example\"\ndescription = \"Shared rules\"\nhydragen = \"=0.0.1\"\n\n[author]\nname = \"Example team\"\n"
            }
            LayerManifestFormat::Json | LayerManifestFormat::Jsonc => {
                "{\n  \"name\": \"example\",\n  \"author\": {\n    \"name\": \"Example team\"\n  },\n  \"description\": \"Shared rules\",\n  \"hydragen\": \"=0.0.1\"\n}\n"
            }
        };
        assert_eq!(
            fs::read_to_string(directory.path().join(format.filename())).unwrap(),
            expected
        );
        for field in ["--name", "--author", "--description"] {
            let invalid = tempdir().unwrap();
            let output = init(
                invalid.path(),
                &["--format", format.extension(), field, "\u{85}"],
            );
            assert_failure(&output, &format!("Invalid value for '{field}':"));
            let error = String::from_utf8_lossy(&output.stderr);
            assert!(diagnostic_assert_support::contains(
                &error,
                "the value must contain at least one non-whitespace character.",
                &[]
            ));
            assert_eq!(error.contains("omit this optional flag"), field != "--name");
            assert_eq!(error.matches("No files were changed.").count(), 1);
            diagnostic_body_support::assert_compact(&error);
            assert_eq!(fs::read_dir(invalid.path()).unwrap().count(), 0);
        }
    }
}

#[test]
fn every_format_rejects_schema_invalid_defaults_but_preserves_explicit_overrides() {
    for format in LayerManifestFormat::ALL {
        for name in [
            #[cfg(not(windows))]
            "   ",
            // Windows trims all-space names in ordinary filesystem paths.
            // Pure name-suggestion unit tests still exercise those inputs.
            "\u{85}",
            "配置",
            ".project",
            "straße",
        ] {
            let parent = tempdir().unwrap();
            let directory = parent.path().join(name);
            fs::create_dir(&directory).unwrap();
            let output = init(&directory, &["--format", format.extension()]);
            assert_failure(&output, "Supply --name explicitly");
            assert_eq!(fs::read_dir(&directory).unwrap().count(), 0);
            let output = init(&directory, &["-f", format.extension(), "-n", "explicit"]);
            assert!(output.status.success(), "{output:?}");
            assert!(output.stderr.is_empty());
            assert_eq!(
                independently_read_format(&directory, format),
                json!({"name": "explicit", "hydragen":CURRENT_REQUIREMENT})
            );
        }
    }
}

#[test]
fn explicit_json_retains_two_space_pretty_style_and_escaping() {
    let directory = tempdir().unwrap();
    let output = init(
        directory.path(),
        &[
            "--format",
            "json",
            "--name",
            "example",
            "--description",
            "a\"b\nc",
        ],
    );
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty());
    assert_eq!(
        fs::read_to_string(directory.path().join("layer.json")).unwrap(),
        "{\n  \"name\": \"example\",\n  \"description\": \"a\\\"b\\nc\",\n  \"hydragen\": \"=0.0.1\"\n}\n"
    );
}

#[test]
fn every_existing_and_requested_format_pair_refuses_without_reading_or_changes() {
    for existing in LayerManifestFormat::ALL {
        for requested in LayerManifestFormat::ALL {
            for is_directory in [false, true] {
                let directory = tempdir().unwrap();
                let path = directory.path().join(existing.filename());
                if is_directory {
                    fs::create_dir(&path).unwrap();
                    fs::write(path.join("keep"), "keep").unwrap();
                } else {
                    fs::write(&path, b"invalid UTF-8 \xff").unwrap();
                }
                let output = init(directory.path(), &["--format", requested.extension()]);
                assert_occupied_layer_manifest(&output);
                let stderr = String::from_utf8_lossy(&output.stderr);
                assert!(stderr.contains(existing.filename()));
                assert!(!stderr.contains("Warning:"));
                if is_directory {
                    assert_eq!(fs::read_to_string(path.join("keep")).unwrap(), "keep");
                } else {
                    assert_eq!(fs::read(path).unwrap(), b"invalid UTF-8 \xff");
                }
                assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn all_existing_and_requested_formats_preserve_regular_and_dangling_symlinks() {
    use std::os::unix::fs::symlink;
    for existing in LayerManifestFormat::ALL {
        for requested in LayerManifestFormat::ALL {
            for target_exists in [false, true] {
                let directory = tempdir().unwrap();
                let target = directory.path().join("target");
                if target_exists {
                    fs::write(&target, "keep").unwrap();
                }
                let path = directory.path().join(existing.filename());
                symlink(&target, &path).unwrap();
                let output = init(directory.path(), &["--format", requested.extension()]);
                assert_occupied_layer_manifest(&output);
                assert!(!String::from_utf8_lossy(&output.stderr).contains("Warning:"));
                assert_eq!(fs::read_link(path).unwrap(), target);
                if target_exists {
                    assert_eq!(fs::read_to_string(target).unwrap(), "keep");
                } else {
                    assert!(!target.exists());
                }
                assert_eq!(
                    fs::read_dir(directory.path()).unwrap().count(),
                    1 + usize::from(target_exists)
                );
            }
        }
    }
}

#[test]
fn duplicate_refusal_warns_once_in_priority_order_before_error() {
    for selected_is_directory in [false, true] {
        let directory = tempdir().unwrap();
        for format in LayerManifestFormat::ALL.into_iter().rev() {
            let path = directory.path().join(format.filename());
            if selected_is_directory && format == LayerManifestFormat::Yaml {
                fs::create_dir(&path).unwrap();
            } else {
                fs::write(path, b"not parsed \xff").unwrap();
            }
        }
        let output = init(directory.path(), &["--format", "jsonc"]);
        assert_occupied_layer_manifest(&output);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(stderr.matches("Warning:").count(), 1, "{stderr}");
        assert!(stderr.starts_with("Warning: Multiple layer manifests"));
        assert!(stderr.contains("Multiple layer manifests found in '.'"));
        assert!(!stderr.contains(&*directory.path().canonicalize().unwrap().to_string_lossy()));
        let filenames = [
            "layer.yaml",
            "layer.yml",
            "layer.toml",
            "layer.json",
            "layer.jsonc",
        ];
        assert!(diagnostic_assert_support::contains(
            &stderr,
            "layer.yaml, layer.yml, layer.toml, layer.json, and layer.jsonc.",
            &filenames
        ));
        assert!(diagnostic_assert_support::contains(
            &stderr,
            "layer.yaml takes priority",
            &filenames
        ));
        assert!(diagnostic_assert_support::contains(
            &stderr,
            "priority: layer.yaml > layer.yml > layer.toml > layer.json > layer.jsonc",
            &filenames
        ));
        assert!(stderr.contains("not merged"));
        assert!(!stderr.contains("loaded"));
        assert!(!stderr.contains("Using"));
        assert!(stderr.find("Warning:").unwrap() < stderr.find("Error:").unwrap());
        for format in LayerManifestFormat::ALL {
            let path = directory.path().join(format.filename());
            if selected_is_directory && format == LayerManifestFormat::Yaml {
                assert!(path.is_dir());
            } else {
                assert_eq!(fs::read(path).unwrap(), b"not parsed \xff");
            }
        }
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 5);
    }
}

#[test]
fn help_version_and_usage_errors_bypass_duplicate_discovery() {
    for (args, success) in [
        (vec!["--help"], true),
        (vec!["init", "--help"], true),
        (vec!["--version"], true),
        (vec!["init", "--unknown"], false),
        (vec!["init", "--format"], false),
        (vec!["init", "--name"], false),
    ] {
        let directory = tempdir().unwrap();
        fs::write(directory.path().join("layer.yaml"), "bad").unwrap();
        fs::write(directory.path().join("layer.json"), "bad").unwrap();
        let output = command(directory.path()).args(args).output().unwrap();
        assert_eq!(output.status.success(), success, "{output:?}");
        assert!(!String::from_utf8_lossy(&output.stderr).contains("Warning:"));
        assert!(!String::from_utf8_lossy(&output.stderr).contains("already exists"));
        assert!(!output.stderr.contains(&b'\x1b'));
        if success {
            assert!(output.stderr.is_empty());
        } else {
            assert!(output.stdout.is_empty());
        }
        assert_eq!(
            fs::read_to_string(directory.path().join("layer.yaml")).unwrap(),
            "bad"
        );
        assert_eq!(
            fs::read_to_string(directory.path().join("layer.json")).unwrap(),
            "bad"
        );
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 2);
    }
}

#[test]
fn invalid_format_values_are_clap_errors_not_paths_or_prompts() {
    for value in [
        "",
        "YAML",
        "Yaml",
        "JSON",
        "json5",
        ".yaml",
        "layer.yaml",
        "../layer.json",
        "xml",
    ] {
        let directory = tempdir().unwrap();
        fs::write(directory.path().join("layer.yaml"), "keep").unwrap();
        fs::write(directory.path().join("layer.json"), "keep").unwrap();
        let output = init(directory.path(), &["--format", value]);
        assert_failure(
            &output,
            if value.is_empty() {
                "Error: A value is required"
            } else {
                "Error: Invalid value"
            },
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2));
        assert!(stderr.contains("yaml, yml, toml, json, or jsonc"));
        assert!(!stderr.contains("Warning:"));
        assert!(!stderr.contains("already exists"));
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 2);
    }
}
