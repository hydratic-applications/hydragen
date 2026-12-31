//! One public-output contract, shared by captured and actual-terminal tests.

use crate::diagnostic_assert_support as prose_support;
use crate::diagnostic_body_support;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Root,
    Init,
    Add,
    Remove,
}

impl Scope {
    pub fn command(self) -> &'static str {
        match self {
            Self::Root => "hydragen",
            Self::Init => "hydragen init",
            Self::Add => "hydragen add",
            Self::Remove => "hydragen remove",
        }
    }

    pub fn usage(self) -> &'static str {
        match self {
            Self::Root => "Usage: hydragen [OPTIONS] <COMMAND> [ARGS]",
            Self::Init => "Usage: hydragen init [OPTIONS]",
            Self::Add => "Usage: hydragen add [OPTIONS] <SOURCE>...",
            Self::Remove => "Usage: hydragen remove [OPTIONS] <LAYER>...",
        }
    }
}

pub struct Case {
    pub label: &'static str,
    pub arguments: &'static [&'static str],
    pub scope: Scope,
    pub facts: &'static [&'static str],
    pub example: Option<&'static str>,
}

pub const CASES: &[Case] = &[
    Case {
        label: "remove-missing-layer",
        arguments: &["remove"],
        scope: Scope::Remove,
        facts: &["Remove requires at least one layer."],
        example: Some("hydragen remove ../shared-config"),
    },
    Case {
        label: "remove-unknown-flag",
        arguments: &["remove", "--force", "../rules"],
        scope: Scope::Remove,
        facts: &["--force"],
        example: None,
    },
    Case {
        label: "root-missing-command",
        arguments: &[],
        scope: Scope::Root,
        facts: &["command", "Commands:", "init", "add", "remove"],
        example: None,
    },
    Case {
        label: "root-global-only",
        arguments: &["--non-interactive"],
        scope: Scope::Root,
        facts: &["command", "Commands:", "init", "add", "remove"],
        example: None,
    },
    Case {
        label: "root-unknown-flag",
        arguments: &["--bogus"],
        scope: Scope::Root,
        facts: &["--bogus"],
        example: None,
    },
    Case {
        label: "root-unknown-command",
        arguments: &["inti"],
        scope: Scope::Root,
        facts: &["Unrecognized command 'inti'.", "Tip:", "init"],
        example: None,
    },
    Case {
        label: "root-notreal",
        arguments: &["notreal"],
        scope: Scope::Root,
        facts: &["Unrecognized command 'notreal'."],
        example: None,
    },
    Case {
        label: "root-render",
        arguments: &["render"],
        scope: Scope::Root,
        facts: &["Unrecognized command 'render'."],
        example: None,
    },
    Case {
        label: "removed-help",
        arguments: &["help"],
        scope: Scope::Root,
        facts: &["Unrecognized command 'help'."],
        example: None,
    },
    Case {
        label: "removed-help-add",
        arguments: &["help", "add"],
        scope: Scope::Root,
        facts: &["Unrecognized command 'help'."],
        example: None,
    },
    Case {
        label: "removed-help-remove",
        arguments: &["help", "remove"],
        scope: Scope::Root,
        facts: &["Unrecognized command 'help'."],
        example: None,
    },
    Case {
        label: "init-unknown-flag",
        arguments: &["init", "--nme", "rules"],
        scope: Scope::Init,
        facts: &["--nme", "Tip:", "--name"],
        example: None,
    },
    Case {
        label: "add-unknown-flag",
        arguments: &["add", "--path", "../rules"],
        scope: Scope::Add,
        facts: &["--path", "Tip:"],
        example: None,
    },
    Case {
        label: "add-global-typo",
        arguments: &["add", "--non-interactiv"],
        scope: Scope::Add,
        facts: &["--non-interactiv", "Tip:", "--non-interactive"],
        example: None,
    },
    Case {
        label: "init-invalid-format",
        arguments: &["init", "--format", "yam"],
        scope: Scope::Init,
        facts: &[
            "Invalid value 'yam' for '--format <FORMAT>'.",
            "Possible values: yaml, yml, toml, json, or jsonc",
            "Tip: Did you mean 'yaml'?",
        ],
        example: Some("hydragen init --format yaml"),
    },
    Case {
        label: "init-invalid-format-no-suggestion",
        arguments: &["init", "--format", "xml"],
        scope: Scope::Init,
        facts: &[
            "--format",
            "xml",
            "Possible values: yaml, yml, toml, json, or jsonc",
        ],
        example: None,
    },
    Case {
        label: "init-missing-name",
        arguments: &["init", "--name"],
        scope: Scope::Init,
        facts: &["--name", "<NAME>", "value"],
        example: None,
    },
    Case {
        label: "init-missing-author",
        arguments: &["init", "--author"],
        scope: Scope::Init,
        facts: &["--author", "<AUTHOR>", "value"],
        example: None,
    },
    Case {
        label: "init-missing-description",
        arguments: &["init", "--description"],
        scope: Scope::Init,
        facts: &["--description", "<DESCRIPTION>", "value"],
        example: None,
    },
    Case {
        label: "init-missing-format",
        arguments: &["init", "--format"],
        scope: Scope::Init,
        facts: &[
            "--format",
            "value",
            "Possible values: yaml, yml, toml, json, or jsonc",
        ],
        example: None,
    },
    Case {
        label: "init-repeat-conflict",
        arguments: &["init", "--name", "first", "--name", "second"],
        scope: Scope::Init,
        facts: &["--name"],
        example: None,
    },
    Case {
        label: "add-missing-source",
        arguments: &["add"],
        scope: Scope::Add,
        facts: &["Add requires at least one source."],
        example: Some("hydragen add ../shared-config"),
    },
];

/// Accept a normalised LF transcript, with or without the decorative cross.
/// This checks the grammar itself, not a separate snapshot for every error kind.
pub fn assert_body(text: &str, expected_scope: Option<Scope>) {
    let text = text.strip_prefix('\n').unwrap_or(text);
    let blocks = diagnostic_body_support::assert_compact(text);
    let lines = text.lines().collect::<Vec<_>>();
    for line in &lines[1..] {
        if line.trim().is_empty() {
            continue;
        }
        let content = line.trim_start();
        for label in ["Possible values:", "Tip:", "Usage:", "Example:"] {
            if let Some(value) = content.strip_prefix(label) {
                assert!(!value.trim().is_empty(), "empty placeholder: {line:?}");
                assert_eq!(*line, format!("  {content}"), "label indentation: {line:?}");
            }
        }
        if content.starts_with("Possible values:") {
            assert!(
                !content.contains(['[', ']']),
                "bracketed choice style: {line:?}"
            );
        }
    }
    assert!(
        matches!(blocks.len(), 3..=5),
        "expected headline, optional context and correction blocks, usage/example, footer: {blocks:?}"
    );
    let usage_block = &blocks[blocks.len() - 2];
    assert!(
        usage_block[0].starts_with("  Usage: "),
        "usage is not the penultimate block: {text:?}"
    );
    let usage_lines = usage_block
        .iter()
        .take_while(|line| !line.starts_with("  Example:"))
        .copied()
        .collect::<Vec<_>>();
    let example_lines = &usage_block[usage_lines.len()..];
    assert!(example_lines.len() <= 1, "usage/example grouping: {text:?}");
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.trim_start().starts_with("Usage:"))
            .count(),
        1
    );
    assert!(
        lines
            .iter()
            .filter(|line| line.trim_start().starts_with("Example:"))
            .count()
            <= 1
    );
    let mut saw_correction = false;
    for block in &blocks[1..blocks.len() - 2] {
        for line in block {
            assert!(!line.trim_start().starts_with("Usage:"));
            assert!(!line.trim_start().starts_with("Example:"));
            assert!(!line.contains("For more information,"));
            if line.trim_start().starts_with("Tip:") {
                assert!(
                    block[0].trim_start().starts_with("Tip:"),
                    "correction must be a separate block: {text:?}"
                );
                assert!(!saw_correction, "duplicate correction block: {text:?}");
                saw_correction = true;
            }
            if line.trim_start().starts_with("Possible values:")
                || line.trim_start().starts_with("Commands:")
            {
                assert!(!saw_correction, "context must precede correction: {text:?}");
            }
        }
    }
    let footer = blocks.last().unwrap();
    let footer_text = footer
        .iter()
        .map(|line| line.trim_start())
        .collect::<Vec<_>>()
        .join(" ");
    let scope = [Scope::Root, Scope::Init, Scope::Add, Scope::Remove]
        .into_iter()
        .find(|scope| {
            let command = format!("{} --help", scope.command());
            footer_text == format!("For more information, try '{command}'.")
                && footer.join("\n").contains(&command)
        })
        .expect("footer must name a full trusted help command");
    if let Some(expected_scope) = expected_scope {
        assert_eq!(scope, expected_scope, "wrong help command: {text:?}");
    }
    assert_eq!(
        usage_lines
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
        scope.usage(),
        "usage and help must share canonical command context: {text:?}"
    );
    if let Some(example) = example_lines.first() {
        assert_ne!(
            scope,
            Scope::Root,
            "root errors have no verified scoped example: {text:?}"
        );
        assert!(
            example.starts_with(&format!("  Example: {} ", scope.command())),
            "example belongs to a different command: {text:?}"
        );
    }
    for forbidden in [
        "Options:",
        "Sources:",
        "Behaviour:",
        "Build projects from shared layers",
        "A development system for shared code",
        "Documentation:",
        "https://github.com/hydratic-applications/hydragen#readme",
        "Context: InvalidArg",
        "Context: Usage",
    ] {
        assert!(
            !text.contains(forbidden),
            "unsolicited help or internal debug context: {text:?}"
        );
    }
}

pub fn assert_case(text: &str, case: &Case) {
    let text = text.strip_prefix('\n').unwrap_or(text);
    assert_body(text, Some(case.scope));
    for fact in case.facts {
        assert!(
            prose_support::contains(text, fact, case.arguments),
            "{} lost {fact:?}: {text:?}",
            case.label
        );
    }
    if let Some(example) = case.example {
        assert!(
            text.contains(&format!("  Example: {example}\n")),
            "{} lost useful example: {text:?}",
            case.label
        );
    }
    let suggested = match case.label {
        "root-unknown-command" => Some("'init'"),
        "init-unknown-flag" => Some("'--name'"),
        "add-global-typo" => Some("'--non-interactive'"),
        _ => None,
    };
    if let Some(suggested) = suggested {
        assert!(
            text.split("\n\n")
                .any(|block| block.starts_with("  Tip:") && block.contains(suggested)),
            "{} lost its actual suggested correction {suggested}: {text:?}",
            case.label
        );
    }
    if case.label == "init-repeat-conflict" {
        assert!(
            [
                "more than once",
                "multiple times",
                "repeated",
                "only be used once"
            ]
            .iter()
            .any(|fact| prose_support::contains(text, fact, case.arguments)),
            "repeat-count fact lost: {text:?}"
        );
    }
    if matches!(case.label, "root-missing-command" | "root-global-only") {
        let choices = text
            .lines()
            .find_map(|line| line.strip_prefix("  Commands: "))
            .expect("missing command choices");
        assert_eq!(
            choices, "init, add, remove, or repo",
            "root command inventory changed: {text}"
        );
        assert!(
            !choices.contains("help"),
            "removed help command advertised: {text}"
        );
        assert_eq!(
            text.lines().next().unwrap().trim_start_matches("✕ "),
            if case.label == "root-global-only" {
                "Error: 'hydragen' requires a command."
            } else {
                "Error: A command is required."
            }
        );
    }
}
