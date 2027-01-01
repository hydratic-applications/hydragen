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
                    matches!(name, "init" | "add" | "remove" | "repo" | "help").then_some(name)
                })
                .collect::<Vec<_>>();
            assert_eq!(names, ["init", "add", "remove", "repo"], "{commands}");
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
                "Creates a layer manifest, the file identifying the layer, in this directory.",
                "Existing layer manifests are never overwritten.",
                "With no input flags, init asks for the layer details.",
                "With any input flag, init runs without follow-up questions:",
                "--name, --author, --author-email, --author-url, --description, or --format.",
                "Prompts require stdin, stdout, and stderr to be terminals.",
                "CI or --non-interactive disables prompts.",
                "safe suggestion from the current directory name when possible.",
                "Without a suggestion, enter a name at the prompt or supply --name.",
                "Explicit names are kept unchanged.",
                "Author and description are optional.",
                "omitted metadata stays absent.",
                "Name <email> (URL)",
                "requires --author",
                "URL with its scheme",
                "defaults to yaml (layer.yaml)",
                "yaml, yml, toml, json, jsonc",
                "Show help for hydragen init",
            ] {
                assert!(prose.contains(fact), "missing {fact:?}: {text}");
            }
            for retired in [
                "Included contacts may become public",
                "GitHub email suggestions",
                "older binaries",
                "214 characters",
                "project-declared authors first",
            ] {
                assert!(
                    !prose.contains(retired),
                    "retired reference detail: {retired}"
                );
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
                "Records dependencies and their answers",
                "without copying files",
                "using ./, ../, or absolute paths.",
                "References are stored unchanged.",
                "nearest layer manifest in this directory or its parents",
                "filesystem root without stopping at Git boundaries.",
                "Relative source paths start from that layer manifest's directory, not the directory where you run the command.",
                "Adding published layers (name@version) is not supported yet.",
                "Add reuses valid saved answers.",
                "stdin, stdout, and stderr are terminals, CI is disabled, and --non-interactive is absent.",
                "Missing required answers fail when prompts are unavailable.",
                "Optional questions may be skipped.",
                "missing optional answers are allowed; every supplied value must still be valid.",
                "strict JSON object or a file containing one, without prompts.",
                "exact stored dependency path",
                "with no answers wrapper.",
                "only for explicitly requested sources.",
                "Re-adding through another path keeps the stored answer key",
                "first supplied path becomes its key.",
                "Relative answer-file paths start from the directory where you run the command, unlike source paths.",
                "Answer files are read-only.",
                "A leading { after JSON whitespace selects inline JSON",
                "Use ./ before a filename starting with {",
                "Invalid inline JSON does not fall back to a file.",
                "fail without follow-up questions.",
                "Use a file for large input.",
                "Do not supply secrets through either route.",
                "saves dependencies and new answers together",
                "reformats the destination layer manifest.",
                "Comments are not retained",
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
                "Removes dependency entries from the current layer's layer manifest.",
                "Source directories and content files are left alone.",
                "Use a declared layer name",
                "Use an exact entry from dependencies when sources are unavailable or names are ambiguous.",
                "published name@version entries.",
                "Stored paths must match exactly; equivalent path spellings are not resolved.",
                "Unknown or ambiguous requests stop the whole batch without changes.",
                "nearest layer manifest in this directory or its parents.",
                "Removal is always prompt-free.",
                "Removes the selected declarations and saved answer groups belonging only to them.",
                "Shared or uncertain answer data is kept.",
                "Removal does not validate the remaining configuration.",
                "Reformats the destination layer manifest; comments are not retained.",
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
        assert_authored_structure(text, target);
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
        .take_while(|block| block.starts_with("  "))
        .collect::<Vec<_>>()
        .join("\n\n");
    let section = section.as_str();
    let mut scripts = Vec::new();
    let mut current = String::new();
    for line in section.lines() {
        if line.is_empty() {
            assert!(current.is_empty(), "blank line splits a continued example");
            continue;
        }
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
            vec!["hydragen", "init", "--format", "json"],
        ]
    } else if target == "remove" {
        vec![
            vec!["hydragen", "remove", "shared-rules"],
            vec!["hydragen", "remove", "../rules-source"],
            vec!["hydragen", "remove", "shared-rules", "tooling"],
        ]
    } else {
        vec![
            vec!["hydragen", "add", "../shared-config"],
            vec!["hydragen", "add", "./rules", "../shared-tooling"],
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

fn assert_authored_structure(text: &str, target: &str) {
    let examples = text.split_once("Examples:\n").unwrap().1;
    assert!(examples.contains("\n\n  hydragen "), "{text}");
    let heading = match target {
        "init" => "Input:",
        "remove" => "Selection:",
        "add" => {
            assert!(text.contains("\n\nQuestions:\n  Add reuses"), "{text}");
            return;
        }
        _ => unreachable!(),
    };
    let list = text
        .split_once(&format!("{heading}\n"))
        .unwrap()
        .1
        .split_once("\n\n")
        .unwrap()
        .0;
    assert_eq!(
        list.lines().filter(|line| line.starts_with("  - ")).count(),
        2
    );
    assert!(
        list.lines().any(|line| line.starts_with("    ")),
        "list must actually wrap: {list}"
    );
    for line in list.lines() {
        assert!(
            line.starts_with("  - ") || line.starts_with("    "),
            "{line:?}"
        );
        assert!(
            !line.starts_with("     "),
            "continuation over-indented: {line:?}"
        );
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
        "init" => vec!["Examples:", "Input:", "Defaults:"],
        "add" => vec![
            "Arguments:",
            "Examples:",
            "Sources:",
            "Questions:",
            "Answers:",
        ],
        "remove" => vec!["Arguments:", "Examples:", "Selection:", "Changes:"],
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
                "Records dependencies"
            } else {
                "Removes dependency entries"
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
