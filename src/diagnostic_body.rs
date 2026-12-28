//! Compact CLI composition, after adapters have escaped every untrusted leaf.
//!
//! Strings here are presentation text, not raw errors or paths. Do not escape a
//! completed body: its line breaks are intentional. This module does no delivery.

use crate::presentation::{Presentation, Severity};

/// Ordered logical blocks. Each block contains adjacent related rows; blocks
/// are separated by exactly one empty line. All strings supplied here are
/// authored layout or already-escaped leaves, never raw user/library output.
#[derive(Default, Debug, PartialEq, Eq)]
pub(crate) struct Supporting(Vec<Vec<Row>>);

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Row {
    Prose(String),
    Field {
        label: &'static str,
        value: String,
    },
    Numbered {
        label: &'static str,
        number: usize,
        value: String,
    },
    Source(SourceHeading),
}

/// Only the authored role is accented. Identity is already escaped; occurrence
/// comes from typed argument/declaration position, not a formatted label.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SourceHeading {
    pub role: &'static str,
    pub identity: Option<String>,
    pub occurrence: Option<(&'static str, usize)>,
}

impl SourceHeading {
    pub fn new(role: &'static str, identity: Option<String>) -> Self {
        Self {
            role,
            identity,
            occurrence: None,
        }
    }

    pub fn plain(&self) -> String {
        self.render(false)
    }

    fn render(&self, decorated: bool) -> String {
        let mut text = crate::help::diagnostic_label(self.role, decorated);
        if let Some(identity) = &self.identity {
            text.push(' ');
            text.push_str(identity);
        }
        if let Some((kind, number)) = self.occurrence {
            text.push_str(&format!(" ({kind} {number})"));
        }
        text
    }
}

impl Row {
    pub fn field(label: &'static str, value: impl Into<String>) -> Self {
        Self::Field {
            label,
            value: value.into(),
        }
    }

    fn render(&self, decorated: bool) -> String {
        match self {
            Self::Prose(text) => text.clone(),
            Self::Field { label, value } => {
                format!(
                    "{} {value}",
                    crate::help::diagnostic_label(label, decorated)
                )
            }
            Self::Numbered {
                label,
                number,
                value,
            } => format!(
                "{} {number}{} {value}",
                crate::help::diagnostic_label(label, decorated),
                crate::help::diagnostic_label(":", decorated)
            ),
            Self::Source(heading) => heading.render(decorated),
        }
    }
}

impl Supporting {
    /// Prose is not inspected for colons, English prefixes, or ANSI roles.
    pub fn push(&mut self, prose: String) {
        self.rows(vec![Row::Prose(prose)]);
    }

    pub fn insert(&mut self, index: usize, prose: String) {
        self.0.insert(index, vec![Row::Prose(prose)]);
    }

    pub fn field(&mut self, label: &'static str, value: impl Into<String>) {
        self.rows(vec![Row::field(label, value)]);
    }

    pub fn prepend_field(&mut self, label: &'static str, value: impl Into<String>) {
        self.0.insert(0, vec![Row::field(label, value)]);
    }

    pub fn source(&mut self, heading: SourceHeading) {
        self.rows(vec![Row::Source(heading)]);
    }

    pub fn prepend_source(&mut self, heading: SourceHeading) {
        self.0.insert(0, vec![Row::Source(heading)]);
    }

    pub fn rows(&mut self, rows: Vec<Row>) {
        if !rows.is_empty() {
            self.0.push(rows);
        }
    }

    pub fn row(&mut self, row: Row) {
        self.rows(vec![row]);
    }

    pub fn extend(&mut self, other: Self) {
        self.0.extend(other.0);
    }

    fn blocks(&self, decorated: bool) -> Vec<String> {
        self.0
            .iter()
            .map(|rows| {
                rows.iter()
                    .map(|row| row.render(decorated))
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .collect()
    }

    #[cfg(test)]
    pub fn plain_blocks(&self) -> Vec<String> {
        self.blocks(false)
    }
}

#[derive(Default)]
pub(crate) struct Diagnostic {
    pub summary: String,
    pub details: Supporting,
    pub correction: Option<String>,
    pub groups: Vec<SourceGroup>,
    pub usage: Option<String>,
    pub syntax: Option<crate::help::UsageSyntax>,
    pub example: Option<&'static str>,
    pub help: Option<String>,
    /// Supplied by the operation's control flow, never inferred from its cause.
    pub state: Option<String>,
}

pub(crate) struct SourceGroup {
    pub label: SourceHeading,
    pub summary: String,
    pub details: Supporting,
    pub correction: Option<String>,
}

fn supporting_blocks(
    details: &Supporting,
    correction: Option<&str>,
    decorated: bool,
) -> Vec<String> {
    let mut blocks = details.blocks(decorated);
    if let Some(correction) = correction {
        blocks.push(Row::field("Tip:", correction).render(decorated));
    }
    blocks
}

impl Diagnostic {
    pub fn new(summary: impl Into<String>) -> Self {
        Self {
            summary: summary.into(),
            ..Self::default()
        }
    }

    /// Plain Display body without status prefix, base indentation or final newline.
    /// Terminal delivery must use render/render_severity to retain authored roles.
    pub fn body(&self) -> String {
        self.compose(None)
    }

    fn compose(&self, presentation: Option<Presentation>) -> String {
        let mut blocks = vec![self.summary.clone()];
        let decorated = presentation.is_some_and(|presentation| presentation.decorated);
        blocks.extend(supporting_blocks(
            &self.details,
            self.correction.as_deref(),
            decorated,
        ));
        for group in &self.groups {
            let mut nested = vec![group.summary.clone()];
            nested.extend(supporting_blocks(
                &group.details,
                group.correction.as_deref(),
                decorated,
            ));
            let content = nested
                .join("\n\n")
                .lines()
                .map(|line| {
                    if line.is_empty() {
                        String::new()
                    } else {
                        format!("  {line}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            let block = format!("{}\n{content}", group.label.render(decorated));
            blocks.push(block);
        }
        if let Some(usage) = &self.usage {
            let mut block = match (presentation, &self.syntax) {
                (Some(presentation), Some(syntax)) => {
                    syntax.render(presentation.decorated, crate::help::diagnostic_width())
                }
                _ => usage.clone(),
            };
            if let Some(example) = self.example {
                block.push('\n');
                block.push_str(&crate::help::diagnostic_example(
                    example,
                    presentation.is_some_and(|presentation| presentation.decorated),
                ));
            }
            blocks.push(block);
        }
        if let Some(help) = &self.help {
            blocks.push(format!("For more information, try '{help}'."));
        }
        if let Some(state) = &self.state {
            blocks.push(state.clone());
        }
        blocks.join("\n\n")
    }

    pub fn render(&self, presentation: Presentation) -> String {
        self.render_severity(presentation, Severity::Error)
    }

    pub fn render_severity(&self, presentation: Presentation, severity: Severity) -> String {
        format!(
            "{}\n",
            presentation.diagnostic(severity, &self.compose(Some(presentation)))
        )
    }
}

/// The supporting palette is neutral only; model/adapter tests separately assert
/// exact values, locations, attribution, and plain/styled equivalence.
#[cfg(test)]
pub(crate) fn assert_neutral_supporting(text: &str) {
    for line in text.lines().skip(1) {
        let without_supported_styles = line
            .replace("\x1b[1m", "")
            .replace("\x1b[2m", "")
            .replace("\x1b[36m", "")
            .replace("\x1b[0m", "");
        assert_eq!(
            without_supported_styles,
            console::strip_ansi_codes(line),
            "{line:?}"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hydragen::diagnostic_text::display;

    #[test]
    fn typed_source_occurrences_and_numbered_rows_never_accent_identity_or_counts() {
        let mut details = Supporting::default();
        details.row(Row::Numbered {
            label: "Matching declaration",
            number: 3,
            value: "'../配置\\literal'.".into(),
        });
        let mut label = SourceHeading::new("Layer", Some("'shared'".into()));
        label.occurrence = Some(("argument", 2));
        let model = Diagnostic {
            summary: "Dependency checks failed (2 errors).".into(),
            groups: vec![SourceGroup {
                label,
                summary: "Ambiguous selection.\nThe source is unchanged.".into(),
                details,
                correction: Some("Select an exact reference.\nThen retry.".into()),
            }],
            ..Diagnostic::default()
        };
        let plain = model.render(Presentation {
            decorated: false,
            basic: false,
        });
        let styled = model.render(Presentation {
            decorated: true,
            basic: false,
        });
        assert_eq!(console::strip_ansi_codes(&styled), format!("✕ {plain}"));
        assert!(styled.contains(&format!(
            "{} 'shared' (argument 2)",
            crate::help::diagnostic_label("Layer", true)
        )));
        assert!(styled.contains(&format!(
            "{} 3{} '../配置\\literal'.",
            crate::help::diagnostic_label("Matching declaration", true),
            crate::help::diagnostic_label(":", true)
        )));
        assert!(plain.contains("\n    The source is unchanged.\n\n    Matching declaration"));
        assert!(plain.contains("\n    Then retry.\n"));
        assert!(!plain.contains("\n\n\n"));
        assert!(
            plain
                .lines()
                .all(|line| line.is_empty() || !line.chars().all(char::is_whitespace))
        );
    }

    #[test]
    fn omitted_blocks_have_no_labels_or_filler_and_example_requires_usage() {
        let mut model = Diagnostic::new("A problem occurred.");
        model.example = Some("hydragen init");
        assert_eq!(model.body(), "A problem occurred.");
        model.state = Some("The layer manifest was already updated.".into());
        assert_eq!(
            model.body(),
            "A problem occurred.\n\nThe layer manifest was already updated."
        );
        assert!(!model.body().contains("No files"));
    }

    #[test]
    fn optional_blocks_order_groups_and_indent_once_without_ordinals() {
        let mut context = Supporting::default();
        context.push("Paths are relative to '/work/app'.".into());
        let mut second = Supporting::default();
        second.rows(vec![
            Row::field("Field:", "/name"),
            Row::field("Constraint:", "Use lowercase."),
        ]);
        let model = Diagnostic {
            summary: "Dependency checks failed (2 errors).".into(),
            details: context,
            groups: vec![
                SourceGroup {
                    label: SourceHeading::new("Source", Some("'../first'".into())),
                    summary: "No layer manifest found.".into(),
                    details: Supporting::default(),
                    correction: Some("Choose a layer directory.\nThen retry.".into()),
                },
                SourceGroup {
                    label: SourceHeading::new("Existing dependency", Some("'../second'".into())),
                    summary: "Invalid contents.".into(),
                    details: second,
                    correction: None,
                },
            ],
            usage: Some("Usage: hydragen add [OPTIONS] <SOURCE>...".into()),
            example: Some("hydragen add ../rules"),
            help: Some("hydragen add --help".into()),
            state: Some("No files were changed.".into()),
            ..Diagnostic::default()
        };
        let plain = model.render(Presentation {
            decorated: false,
            basic: false,
        });
        assert_eq!(
            plain,
            concat!(
                "Error: Dependency checks failed (2 errors).\n\n",
                "  Paths are relative to '/work/app'.\n\n",
                "  Source '../first'\n    No layer manifest found.\n\n",
                "    Tip: Choose a layer directory.\n    Then retry.\n\n",
                "  Existing dependency '../second'\n    Invalid contents.\n\n    Field: /name\n    Constraint: Use lowercase.\n\n",
                "  Usage: hydragen add [OPTIONS] <SOURCE>...\n  Example: hydragen add ../rules\n\n",
                "  For more information, try 'hydragen add --help'.\n\n  No files were changed.\n"
            )
        );
        let styled = model.render(Presentation {
            decorated: true,
            basic: false,
        });
        assert_eq!(console::strip_ansi_codes(&styled), format!("✕ {plain}"));
        for label in [
            "Source",
            "Existing dependency",
            "Field:",
            "Constraint:",
            "Tip:",
        ] {
            assert!(styled.contains(&crate::help::diagnostic_label(label, true)));
        }
        assert!(!styled.contains("\x1b[36m'../first'"));
        assert!(!styled.contains("\n  Then retry."));
        let example = crate::help::diagnostic_example("hydragen add ../rules", true);
        assert!(styled.contains(&format!("  {example}\n")));
        assert!(example.contains("\x1b[1mhydragen add ../rules"));
    }

    #[test]
    fn labeled_fields_share_help_styles_without_styling_values_or_changing_plain_text() {
        let fields = || {
            let mut details = Supporting::default();
            details.field("Answer group:", display("raw\x1b[2J\nvalue").to_string());
            details.field("Available answer keys:", "'../rules'");
            details
        };
        let model = Diagnostic {
            summary: "Invalid configuration.".into(),
            details: fields(),
            correction: Some("Correct this relationship.\nThen retry.".into()),
            groups: vec![SourceGroup {
                label: SourceHeading::new("Source", Some("'../rules'".into())),
                summary: "Invalid configuration.".into(),
                details: fields(),
                correction: None,
            }],
            ..Diagnostic::default()
        };
        let plain = model.render(Presentation {
            decorated: false,
            basic: false,
        });
        assert!(plain.contains("\n\n  Answer group: raw\\x1b[2J\\nvalue\n\n"));
        assert!(plain.contains("\n\n    Answer group: raw\\x1b[2J\\nvalue\n\n    Available"));
        assert!(plain.contains("  Available answer keys: '../rules'\n\n  Tip:"));
        let styled = model.render(Presentation {
            decorated: true,
            basic: false,
        });
        assert_eq!(console::strip_ansi_codes(&styled), format!("✕ {plain}"));
        assert_eq!(
            styled
                .matches("\x1b[1m\x1b[36mAnswer group:\x1b[0m raw")
                .count(),
            2
        );
        assert!(!styled.contains("\x1b[2J"));
    }

    #[test]
    fn escaped_leaves_cannot_inject_layout_in_any_block() {
        let raw = "配置 🦀\\literal\x1b[2J\n\r\t\u{85}\u{202e}";
        let safe = display(raw).to_string();
        let details = || {
            let mut details = Supporting::default();
            details.field("Cause:", safe.clone());
            details
        };
        let model = Diagnostic {
            summary: format!("Problem '{safe}'."),
            details: details(),
            correction: Some(format!("Check '{safe}'.")),
            groups: vec![SourceGroup {
                label: SourceHeading::new("Source", Some(format!("'{safe}'"))),
                summary: format!("Problem '{safe}'."),
                details: details(),
                correction: Some(format!("Check '{safe}'.")),
            }],
            state: Some(format!("Created '{safe}'.")),
            ..Diagnostic::default()
        };
        let body = model.body();
        assert_eq!(body.matches(&safe).count(), 8);
        assert!(body.chars().all(|ch| !ch.is_control() || ch == '\n'));
        assert!(!body.contains('\u{202e}'));
        assert!(body.contains("配置 🦀\\literal"));
    }
}
