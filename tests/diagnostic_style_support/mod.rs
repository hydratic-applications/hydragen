//! Positive role checks for compact diagnostics, not native prompt/help frames.
//! This is an output assertion, never a production role classifier.

/// Match help's clap heading primitive, including its canonical ANSI ordering.
/// Console's visually equivalent cyan/bold combination emits different bytes.
pub fn authored_label(text: &str) -> String {
    let heading = clap::builder::styling::AnsiColor::Cyan.on_default().bold();
    format!("{heading}{text}{heading:#}")
}

const LABELS: &[&str] = &[
    "Answer group:",
    "Available answer keys:",
    "Layer manifest:",
    "Supported Hydragen versions:",
    "Layer root:",
    "Retained answer group:",
    "Additional cleanup limitations:",
    "Location:",
    "Retained:",
    "Remaining issue:",
    "Not fully checked:",
    "Additional notices:",
    "Saved answers retained:",
    "Retention reason:",
    "Field:",
    "Constraint:",
    "Schema rule:",
    "Details:",
    "Duplicate answer key:",
    "Declaration:",
    "Cause:",
    "Cycle:",
    "Selected layer manifest:",
    "Dependency",
    "Input flag:",
    "Completion output failed:",
    "Staging-file cleanup failed:",
    "Staging file:",
    "Reason:",
    "Conflicting source:",
    "Current layer path:",
    "Existing source path:",
    "Earlier source path:",
    "Declared source path:",
    "Requested source path:",
    "Conflicting field:",
    "Limit:",
    "Observed:",
    "Saved answer:",
    "Answer file:",
    "Question definition:",
    "Collected answer:",
    "Inline --answers:",
    "Answer key:",
    "Source layer manifest:",
    "Required-answer presence policy:",
    "Source schema rule:",
    "Answer location:",
    "Resource:",
    "Possible values:",
    "Commands:",
    "Tip:",
    "Required arguments:",
    "Conflicting arguments:",
    "Argument:",
    "Value:",
    "Suggested argument:",
    "Suggested command:",
    "Suggested value:",
    "Input:",
    "Arguments:",
    "Command:",
    "Values supplied:",
    "Values required:",
    "Minimum values:",
    "Source",
    "Existing dependency",
    "Current layer",
    "Layer",
    "Matching declaration",
];

/// Every visible authored role has its exact neutral style; removing these runs
/// must leave no ANSI in data/prose. Syntax has its own deliberately narrow block.
pub fn assert_compact_roles(raw: &str, decorated: bool) {
    if !decorated {
        assert!(!raw.contains('\x1b'), "plain output acquired ANSI: {raw:?}");
    }
    let mut syntax = false;
    let mut headline = None;
    for line in raw.lines() {
        let line = line.trim_end_matches('\r');
        let plain = console::strip_ansi_codes(line);
        let body = plain.trim_start();
        let indentation = plain.len() - body.len();
        let content = line.strip_prefix(&" ".repeat(indentation)).unwrap_or(line);
        if body.is_empty() {
            syntax = false;
            headline = None;
            assert!(!line.contains('\x1b'), "styled empty separator: {line:?}");
            continue;
        }
        if indentation == 0 {
            if body.starts_with("✕ Error:") || body.starts_with("Error:") {
                headline = Some(true);
            } else if body.starts_with("▲ Warning:") || body.starts_with("Warning:") {
                headline = Some(false);
            }
        }
        if let Some(error) = headline {
            if decorated {
                let style = console::Style::new().force_styling(true);
                let style = if error { style.red() } else { style.yellow() };
                assert_eq!(
                    line,
                    style.apply_to(&plain).to_string(),
                    "every logical headline line must retain exactly its severity role: {line:?}"
                );
            }
            continue;
        }
        if body.starts_with("Usage:") {
            syntax = true;
            if decorated {
                assert!(content.starts_with(&authored_label("Usage:")), "{line:?}");
            }
        }
        if syntax {
            assert!(!line.contains("\x1b[31m"), "severity in syntax: {line:?}");
            if body.starts_with("Example:") && decorated {
                let expected = authored_label("Example:");
                let after_label = content
                    .strip_prefix(&expected)
                    .expect("anchored Example label");
                let command = body.strip_prefix("Example: ").unwrap();
                assert_eq!(
                    after_label,
                    format!(
                        " {}",
                        console::Style::new()
                            .force_styling(true)
                            .bold()
                            .apply_to(command)
                    ),
                    "{line:?}"
                );
            }
            // Only the established neutral syntax palette is allowed here.
            let residual = line
                .replace("\x1b[1m", "")
                .replace("\x1b[2m", "")
                .replace("\x1b[36m", "")
                .replace("\x1b[0m", "");
            assert!(
                !residual.contains('\x1b'),
                "unexpected syntax style: {line:?}"
            );
            continue;
        }
        let role = LABELS
            .iter()
            .filter(|label| {
                if !matches!(indentation, 2 | 4) {
                    return false;
                }
                let Some(rest) = body.strip_prefix(**label) else {
                    return false;
                };
                label.ends_with(':')
                    || (["Source", "Existing dependency", "Current layer", "Layer"]
                        .contains(&**label)
                        && rest.trim().is_empty())
                    || rest.starts_with(" '")
                    || (**label == "Source"
                        && (rest.starts_with(" layer '") || rest.starts_with(" answer key '")))
                    || (**label == "Current layer" && rest.is_empty())
                    || (matches!(**label, "Matching declaration" | "Dependency")
                        && rest.starts_with(' ')
                        && rest
                            .trim_start()
                            .starts_with(|ch: char| ch.is_ascii_digit()))
            })
            .max_by_key(|label| label.len());
        if let Some(role) = role {
            let expected = authored_label(role);
            if decorated {
                assert!(
                    matches!(indentation, 2 | 4),
                    "unexpected supporting indent: {line:?}"
                );
                let mut residual = content
                    .strip_prefix(&expected)
                    .unwrap_or_else(|| panic!("authored role missing anchored style: {line:?}"));
                if matches!(*role, "Matching declaration" | "Dependency") {
                    let after_role = body.strip_prefix(*role).unwrap().trim_start();
                    let number = after_role.split_once(':').unwrap().0;
                    assert!(!number.is_empty() && number.bytes().all(|ch| ch.is_ascii_digit()));
                    let delimiter = authored_label(":");
                    residual = residual.strip_prefix(&format!(" {number}{delimiter}"))
                        .unwrap_or_else(|| panic!("number must be normal and immediately precede styled delimiter: {line:?}"));
                }
                assert!(
                    !residual.contains('\x1b'),
                    "data/prose acquired style: {line:?}"
                );
            } else {
                assert!(
                    !line.contains('\x1b'),
                    "plain role acquired style: {line:?}"
                );
            }
        } else {
            assert!(
                !line.contains('\x1b'),
                "unclassified supporting style: {line:?}"
            );
        }
    }
}
