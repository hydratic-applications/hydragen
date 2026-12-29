//! Public help contract; no dependency on application-private help metadata.

pub const URL: &str = "https://github.com/hydratic-applications/hydragen#readme";
pub const INTRODUCTION: &str =
    "A development system for shared code, configuration, and project files.";
pub const HINT: &str = "Run hydragen <COMMAND> --help for command-specific options and arguments.";

pub fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn assert_help(text: &str, target: &str, width: u16) {
    assert!(!text.contains('\x1b'), "{text:?}");
    // Terminal delivery may supply exactly one invocation opening; captured
    // output supplies none. Payload/layout assertions cover the same help body.
    let text = text.strip_prefix('\n').unwrap_or(text);
    assert!(!text.starts_with('\n'));
    assert!(text.ends_with(&format!("Documentation:\n  {URL}\n")));
    assert_eq!(text.matches("Documentation:").count(), 1);
    assert_eq!(text.matches(URL).count(), 1);
    for forbidden in [
        "Build projects from shared layers",
        "Declare verified local layer dependencies",
        "Print help",
        "this command",
        "the specified command",
        "Finding author suggestions",
        "Initialise a layer",
        "Error:",
        "Warning:",
    ] {
        assert!(!text.contains(forbidden), "{forbidden}: {text}");
    }
    for decoration in ['┌', '│', '└', '◆', '◇', '✓', '✕', '▲'] {
        assert!(!text.contains(decoration), "{text}");
    }
    for line in text.lines() {
        // Only this intentionally intact token may exceed the width. Usage and
        // all prose must wrap; an entire Usage line is not an overflow exception.
        assert!(
            line.trim() == URL || console::measure_text_width(line) <= usize::from(width.min(100)),
            "{target} at {width}: {line:?}"
        );
        assert!(!line.ends_with(' '), "trailing layout space: {line:?}");
    }
    let prose = words(text);
    assert!(prose.contains("Run without asking questions"), "{text}");
    let (before_usage, remainder) = text.split_once("\n\nUsage: ").unwrap();
    let synopsis = remainder.split("\n\n").next().unwrap();
    match target {
        "root" => {
            assert_eq!(words(before_usage), INTRODUCTION);
            assert_eq!(words(synopsis), "hydragen [OPTIONS] <COMMAND> [ARGS]");
            if width == 40 {
                assert!(synopsis.contains('\n'), "root usage did not wrap: {text}");
            }
            let (before_commands, _) = text.split_once("\nCommands:\n").unwrap();
            assert!(words(before_commands).ends_with(HINT), "{text}");
            let commands = text
                .split_once("Commands:\n")
                .unwrap()
                .1
                .split_once("\nOptions:")
                .unwrap()
                .0;
            let names = commands
                .lines()
                .filter_map(|line| {
                    let name = line.split_whitespace().next()?;
                    matches!(name, "init" | "add" | "remove" | "help").then_some(name)
                })
                .collect::<Vec<_>>();
            assert_eq!(names, ["init", "add", "remove"], "{commands}");
            assert!(words(commands).contains("init Set up the current directory as a layer"));
            assert!(words(commands).contains("add Add one or more layers to the current layer"));
            assert!(words(commands).contains("remove Remove dependencies from the current layer"));
            assert!(prose.contains("Show general help"));
            assert!(prose.contains("Show version"));
            assert!(text.contains("-V, --version"));
        }
        "init" => {
            assert_eq!(
                words(before_usage),
                "Set up the current directory as a layer"
            );
            assert_eq!(words(synopsis), "hydragen init [OPTIONS]");
            for fact in [
                "Creates a layer manifest, the file identifying the layer, in the current directory.",
                "It will not overwrite an existing layer manifest or create a separate project directory.",
                "Any input flag: flag-only input; no follow-up questions.",
                "Input flags are --name, --author, --author-email, --author-url, --description, and --format.",
                "HT001 becomes ht001, My_Project becomes my-project, and café becomes cafe.",
                "Without a suggestion, guided input requires Name; flag-only input requires --name.",
                "Author and description are optional and omitted when not supplied.",
                "Explicit names are validated unchanged, never rewritten.",
                "--author-email and --author-url require --author.",
                "Equal shorthand and flag contacts are accepted once; differing values are errors.",
                "Flag-only input performs no author discovery.",
                "Included contacts may become public when the layer manifest is shared, including locally private Git email.",
                "Format defaults to yaml (layer.yaml).",
                "--format selects only the newly created layer manifest, not read-time priority.",
                "yaml, yml, toml, json, jsonc",
                "Show help for hydragen init",
            ] {
                assert!(prose.contains(fact), "missing {fact:?}: {text}");
            }
            for option in [
                "-n, --name <NAME>",
                "-a, --author <AUTHOR>",
                "--author-email <AUTHOR_EMAIL>",
                "--author-url <AUTHOR_URL>",
                "-d, --description <DESCRIPTION>",
                "-f, --format <FORMAT>",
                "--non-interactive",
                "-h, --help",
            ] {
                assert_next_line_description(text, option);
            }
        }
        "add" => {
            assert_eq!(
                words(before_usage),
                "Add one or more layers to the current layer"
            );
            assert_eq!(words(synopsis), "hydragen add [OPTIONS] <SOURCE>...");
            if width == 40 {
                assert!(synopsis.contains('\n'), "add usage did not wrap: {text}");
            }
            for fact in [
                "Records which other layers the current layer depends on in its layer manifest.",
                "The current layer is identified by the nearest layer manifest in this directory or its parents.",
                "Supply one or several local layer directories as sources.",
                "Supply explicit local paths: ./, ../, or absolute paths.",
                "Local references have no version and are stored unchanged.",
                "through the filesystem root without stopping at Git boundaries.",
                "Relative arguments resolve from that layer manifest's directory, NOT the invocation directory.",
                "Adding published references (name@version) is not supported yet.",
                "Bare names are not local paths.",
                "does not copy files from added layers, fetch content, render files, or change Git.",
                "Questions are required by default; source questions can declare optional: true.",
                "Required answers cannot be empty strings.",
                "map from answer keys for explicitly requested sources to question/value maps, without an answers wrapper.",
                "Local keys use the exact stored dependency path.",
                "Re-adding by another path keeps the stored key; new aliases use the first supplied path.",
                "Saved groups must match dependency declarations.",
                "Convert legacy local-name keys manually in saved and supplied maps;",
                "add does not migrate or fall back to names.",
                "Invalid inline JSON never falls back to a file.",
                "Explicit answers are entirely prompt-free:",
                "Missing optional answers are allowed; provided optional values are still validated.",
                "Relative answer-file paths use the invocation directory, unlike source paths.",
                "Files are read-only.",
                "neither route is for secrets.",
                "Show help for hydragen add",
            ] {
                assert!(prose.contains(fact), "missing {fact:?}: {text}");
            }
            for option in [
                "<SOURCE>...",
                "--answers <VALUE>",
                "--non-interactive",
                "-h, --help",
            ] {
                assert_next_line_description(text, option);
            }
        }
        "remove" => {
            assert_eq!(
                words(before_usage),
                "Remove dependencies from the current layer"
            );
            assert_eq!(words(synopsis), "hydragen remove [OPTIONS] <LAYER>...");
            for fact in [
                "Removes selected dependencies from the current layer's layer manifest and saved answers proven to belong only to them.",
                "The current layer is identified by the nearest layer manifest in this directory or its parents.",
                "It does not delete the layers' content.",
                "Select a declared layer name or an exact stored dependency reference, including a published name@version.",
                "Stored paths must match exactly; equivalent path spellings are not matched or resolved.",
                "A batch of exact references needs no source access.",
                "Name lookup reads every direct local source identity, even for a published-name request,",
                "and fails if any identity is unavailable or the name is ambiguous; use exact stored references in that case.",
                "Searches this directory and its parents for the nearest layer manifest.",
                "Unknown selections fail the whole batch without changes.",
                "Repeated selections are removed once, in first-request order.",
                "Removes declarations and whole saved answer groups proven to belong only to the selected dependencies, then formats the destination layer manifest.",
                "Answers shared with surviving dependencies, unmatched groups and uncertain data remain unchanged.",
                "Unrelated configuration issues do not block a safe removal.",
                "After completion, warnings identify selected answer groups whose cleanup was prevented by unresolved surviving ownership.",
                "Removal does not validate the remaining configuration.",
                "Does not delete content, source directories, contributions or project files, fetch layers, render files or change Git.",
                "Always prompt-free, including in a terminal.",
                "--non-interactive may appear before or after remove.",
                "Show help for hydragen remove",
            ] {
                assert!(prose.contains(fact), "missing {fact:?}: {text}");
            }
            for option in ["<LAYER>...", "--non-interactive", "-h, --help"] {
                assert_next_line_description(text, option);
            }
            assert!(!text.contains("--answers"));
        }
        _ => panic!("unknown help target {target}"),
    }
    if target != "root" {
        assert!(!text.contains("[ARGS]"));
        assert!(!text.contains(INTRODUCTION));
        assert!(!prose.contains(HINT));
        assert!(!text.contains("--version"));
        assert_examples(text, target);
    }
}

fn assert_next_line_description(text: &str, syntax: &str) {
    let lines = text.lines().collect::<Vec<_>>();
    let index = lines
        .iter()
        .position(|line| line.starts_with(' ') && line.trim() == syntax)
        .unwrap_or_else(|| panic!("option syntax not on its own line: {syntax:?}: {text}"));
    assert!(
        lines[index + 1].starts_with("          "),
        "{syntax}: {text}"
    );
    assert!(!lines[index + 1].trim().is_empty());
}

fn assert_examples(text: &str, target: &str) {
    let section = text
        .split_once("Examples:\n")
        .unwrap()
        .1
        .split("\n\n")
        .next()
        .unwrap();
    let mut scripts = Vec::new();
    let mut current = String::new();
    for line in section.lines() {
        current.push_str(line.trim_start());
        current.push('\n');
        if !line.ends_with('\\') {
            scripts.push(std::mem::take(&mut current));
        }
    }
    assert!(
        current.is_empty(),
        "unfinished shell continuation: {section}"
    );
    let expected: Vec<Vec<&str>> = if target == "init" {
        vec![
            vec!["hydragen", "init"],
            vec!["hydragen", "init", "--name", "shared-rules"],
            vec![
                "hydragen",
                "init",
                "--name",
                "shared-agent-rules",
                "--author",
                "Example team",
                "--description",
                "Shared agent rules.",
            ],
            vec!["hydragen", "init", "--non-interactive"],
            vec!["hydragen", "init", "--format", "json"],
        ]
    } else if target == "remove" {
        vec![
            vec!["hydragen", "remove", "shared-rules"],
            vec!["hydragen", "remove", "../rules-source"],
            vec!["hydragen", "remove", "@team/rules@1.2.3"],
            vec!["hydragen", "remove", "shared-rules", "tooling"],
        ]
    } else {
        vec![
            vec!["hydragen", "add", "../shared-config"],
            vec!["hydragen", "add", "./rules", "../shared-tooling"],
            vec!["hydragen", "--non-interactive", "add", "../ui"],
            vec!["hydragen", "add", "../ui", "--answers", "answers.json"],
            vec![
                "hydragen",
                "add",
                "../ui",
                "--answers",
                r#"{"../ui":{"variant":"primary"}}"#,
            ],
        ]
    };
    assert_eq!(scripts.len(), expected.len());
    #[cfg(unix)]
    for (script, expected) in scripts.iter().zip(expected) {
        assert_example_arguments(script, &expected);
    }
}

#[cfg(unix)]
fn assert_example_arguments(script: &str, expected: &[&str]) {
    // Parse the actual displayed examples with a shell, without invoking
    // Hydragen or modifying project files. The authored examples are trusted.
    let output = capture_shell(
        &format!("set -- {script}\nprintf '%s\\0' \"$@\""),
        std::time::Duration::from_secs(10),
    )
    .unwrap_or_else(|timeout| panic!("{script}: {timeout}"));
    assert!(output.status.success(), "{script}: {output:?}");
    assert!(output.stderr.is_empty(), "{script}: {output:?}");
    assert_eq!(
        shell_arguments(&output.stdout),
        expected,
        "shell argument boundaries changed: {script}"
    );
}

#[cfg(unix)]
fn shell_arguments(stdout: &[u8]) -> Vec<&str> {
    // printf terminates every argument, including an intentionally empty one.
    // Remove only the final delimiter; empty fields are actual arguments.
    stdout
        .strip_suffix(b"\0")
        .expect("shell argv capture lacks its final NUL delimiter")
        .split(|byte| *byte == 0)
        .map(|argument| std::str::from_utf8(argument).unwrap())
        .collect()
}

#[cfg(unix)]
#[derive(Debug)]
struct ShellTimeout {
    pid: u32,
    output: std::process::Output,
}

#[cfg(unix)]
impl std::fmt::Display for ShellTimeout {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "shell deadline expired; killed and reaped pid {} with {}; stdout: {:?}; stderr: {:?}",
            self.pid,
            self.output.status,
            String::from_utf8_lossy(&self.output.stdout),
            String::from_utf8_lossy(&self.output.stderr)
        )
    }
}

#[cfg(unix)]
fn capture_shell(
    script: &str,
    timeout: std::time::Duration,
) -> Result<std::process::Output, ShellTimeout> {
    use std::process::{Child, Command, Stdio};
    use std::time::{Duration, Instant};

    struct Running {
        child: Child,
        reaped: bool,
    }
    impl Drop for Running {
        fn drop(&mut self) {
            if !self.reaped {
                let _ = self.child.kill();
                let _ = self.child.wait();
            }
        }
    }

    // File-backed output cannot fill a pipe while we wait or require a reader
    // thread to finish after a timeout. Temporary captures never enter a project.
    let stdout = tempfile::NamedTempFile::new().unwrap();
    let stderr = tempfile::NamedTempFile::new().unwrap();
    let mut running = Running {
        child: Command::new("/bin/sh")
            .args(["-c", script])
            .stdin(Stdio::null())
            .stdout(stdout.reopen().unwrap())
            .stderr(stderr.reopen().unwrap())
            .spawn()
            .unwrap_or_else(|error| panic!("could not spawn shell for {script:?}: {error}")),
        reaped: false,
    };
    let pid = running.child.id();
    let deadline = Instant::now() + timeout;
    let (status, timed_out) = loop {
        if let Some(status) = running.child.try_wait().unwrap() {
            break (status, false);
        }
        if Instant::now() >= deadline {
            running.child.kill().unwrap_or_else(|error| {
                panic!("could not kill timed-out shell pid {pid} for {script:?}: {error}")
            });
            // Kill first, then reap the terminated child. Never block on an
            // unbounded wait for a still-running shell after the deadline.
            break (running.child.wait().unwrap(), true);
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    running.reaped = true;
    let output = std::process::Output {
        status,
        stdout: std::fs::read(stdout.path()).unwrap(),
        stderr: std::fs::read(stderr.path()).unwrap(),
    };
    if timed_out {
        Err(ShellTimeout { pid, output })
    } else {
        Ok(output)
    }
}

#[cfg(unix)]
#[test]
fn shell_argument_decoder_preserves_empty_arguments_and_detects_insertions() {
    assert_eq!(
        shell_arguments(b"\0hydragen\0\0add\0\0"),
        ["", "hydragen", "", "add", ""]
    );
    let expected = ["hydragen", "add", "../ui"];
    assert_example_arguments("hydragen add ../ui", &expected);
    assert!(
        std::panic::catch_unwind(|| {
            assert_example_arguments("hydragen add '' ../ui", &expected)
        })
        .is_err(),
        "an inserted empty shell argument must fail the example assertion"
    );
}

#[cfg(unix)]
#[test]
fn shell_capture_timeout_kills_and_reaps_without_losing_diagnostics() {
    use std::os::unix::process::ExitStatusExt;
    use std::time::{Duration, Instant};

    // Shell builtins only: there are no descendant processes to leave behind.
    let started = Instant::now();
    let timeout = capture_shell(
        "printf 'stdout before timeout'; printf 'stderr before timeout' >&2; while :; do :; done",
        Duration::from_secs(1),
    )
    .unwrap_err();
    assert!(started.elapsed() < Duration::from_secs(5), "{timeout}");
    assert_eq!(timeout.output.status.signal(), Some(9), "{timeout}");
    assert_eq!(timeout.output.stdout, b"stdout before timeout");
    assert_eq!(timeout.output.stderr, b"stderr before timeout");
    let probe = capture_shell(
        &format!("kill -0 {} 2>/dev/null", timeout.pid),
        Duration::from_secs(10),
    )
    .unwrap();
    assert!(
        !probe.status.success(),
        "shell pid {} survived cleanup",
        timeout.pid
    );
    assert!(probe.stdout.is_empty() && probe.stderr.is_empty());
}

pub fn assert_styled(raw: &str, target: &str) {
    use clap::builder::styling::{AnsiColor, Style};
    let heading = AnsiColor::Cyan.on_default().bold();
    let literal = Style::new().bold();
    let secondary = Style::new().dimmed();
    for label in ["Usage:", "Options:", "Documentation:"] {
        assert!(
            raw.contains(&format!("{heading}{label}{heading:#}")),
            "{raw:?}"
        );
    }
    assert!(
        raw.contains(&format!("{literal}--help{literal:#}")),
        "{raw:?}"
    );
    assert!(
        raw.contains(&format!("{secondary}[OPTIONS]{secondary:#}")),
        "{raw:?}"
    );
    assert!(raw.replace('\r', "").ends_with(&format!("\n  {URL}\n")));
    let labels = match target {
        "root" => vec!["Commands:"],
        "init" => vec!["Examples:", "Input:", "Author:", "Format:"],
        "add" => vec![
            "Arguments:",
            "Examples:",
            "Sources:",
            "Behaviour:",
            "Answers:",
        ],
        "remove" => vec!["Arguments:", "Examples:", "Selection:", "Behaviour:"],
        _ => unreachable!(),
    };
    for label in labels {
        assert!(
            raw.contains(&format!("{heading}{label}{heading:#}")),
            "{raw:?}"
        );
    }
    if target == "root" {
        assert_role(raw, "[ARGS]", false, true, None);
        assert!(raw.contains(&format!("{literal}init{literal:#}")));
        assert_role(raw, "A development system", false, false, None);
    } else {
        assert!(raw.contains(&format!("{literal}hydragen {target}")));
        assert_role(
            raw,
            if target == "init" {
                "Creates a layer manifest,"
            } else if target == "add" {
                "Records which other layers"
            } else {
                "Removes selected dependencies"
            },
            false,
            false,
            None,
        );
    }
}

// Check style state, not the placement of resets around native line wrapping.
// A narrow usage placeholder may end before a newline and reset afterwards.
fn assert_role(raw: &str, needle: &str, bold: bool, dim: bool, foreground: Option<u16>) {
    let mut style = (false, false, None);
    let mut characters = Vec::new();
    for (span, escape) in console::AnsiCodeIterator::new(raw) {
        if escape {
            let Some(parameters) = span
                .strip_prefix("\x1b[")
                .and_then(|span| span.strip_suffix('m'))
            else {
                panic!("help emitted a non-SGR terminal control: {span:?}");
            };
            for code in parameters
                .split(';')
                .map(|code| code.parse::<u16>().unwrap_or(0))
            {
                match code {
                    0 => style = (false, false, None),
                    1 => style.0 = true,
                    2 => style.1 = true,
                    22 => {
                        style.0 = false;
                        style.1 = false;
                    }
                    30..=37 | 90..=97 => style.2 = Some(code),
                    39 => style.2 = None,
                    _ => {}
                }
            }
        } else {
            characters.extend(span.chars().map(|character| (character, style)));
        }
    }
    let needle = needle.chars().collect::<Vec<_>>();
    let matching = characters
        .windows(needle.len())
        .filter(|window| {
            window
                .iter()
                .map(|(character, _)| character)
                .eq(needle.iter())
        })
        .collect::<Vec<_>>();
    assert!(!matching.is_empty(), "missing styled token: {needle:?}");
    for window in matching {
        assert!(
            window
                .iter()
                .all(|(_, style)| *style == (bold, dim, foreground)),
            "wrong token style: {window:?}"
        );
    }
}
