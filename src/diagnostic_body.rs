//! Compact CLI composition, after adapters have escaped every untrusted leaf.
//!
//! Strings here are opaque presentation data, not proof of authored prose or
//! escaping. Opt into wrapping with `DiagnosticText::prose`; escape raw leaves
//! before composition, never a completed body. This module does no delivery.

pub(crate) use crate::diagnostic_layout::DiagnosticText;
use crate::presentation::{Presentation, Severity};

/// Ordered logical blocks. Each block contains adjacent related rows; blocks
/// are separated by exactly one empty line. All strings supplied here are
/// authored layout or already-escaped leaves, never raw user/library output.
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub(crate) struct Supporting(Vec<Vec<Row>>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Row {
    Prose(DiagnosticText),
    Field {
        label: &'static str,
        value: DiagnosticText,
    },
    Numbered {
        label: &'static str,
        number: usize,
        value: DiagnosticText,
    },
    Source(SourceHeading),
}

/// Only the authored role is accented. Identity is already escaped; occurrence
/// comes from typed argument/declaration position, not a formatted label.
#[derive(Clone, Debug, PartialEq, Eq)]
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
    pub fn field(label: &'static str, value: impl Into<DiagnosticText>) -> Self {
        Self::Field {
            label,
            value: value.into(),
        }
    }

    fn render(&self, decorated: bool) -> String {
        match self {
            Self::Prose(text) => text.to_string(),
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

    fn render_at_width(&self, decorated: bool, width: usize, indent: usize) -> String {
        match self {
            Self::Prose(text) => layout_row(text, "", "", width, indent),
            Self::Field { label, value } => layout_row(
                value,
                &format!("{label} "),
                &format!("{} ", crate::help::diagnostic_label(label, decorated)),
                width,
                indent,
            ),
            Self::Numbered {
                label,
                number,
                value,
            } => layout_row(
                value,
                &format!("{label} {number}: "),
                &format!(
                    "{} {number}{} ",
                    crate::help::diagnostic_label(label, decorated),
                    crate::help::diagnostic_label(":", decorated),
                ),
                width,
                indent,
            ),
            Self::Source(heading) => {
                let mut value = DiagnosticText::default();
                if let Some(identity) = &heading.identity {
                    value = value.then_literal(identity);
                }
                if let Some((kind, number)) = heading.occurrence {
                    value = value.then_literal(format!(" ({kind} {number})"));
                }
                let space = if heading.identity.is_some() { " " } else { "" };
                layout_row(
                    &value,
                    &format!("{}{space}", heading.role),
                    &format!(
                        "{}{space}",
                        crate::help::diagnostic_label(heading.role, decorated)
                    ),
                    width,
                    indent,
                )
            }
        }
    }
}

/// Labels are literal roles, not prose. Measure the final physical prefix line,
/// then place unstyled value runs before substituting the styled prefix. A label
/// with semantic newlines therefore gets its actual hanging column.
fn layout_row(
    text: &DiagnosticText,
    prefix: &str,
    styled_prefix: &str,
    width: usize,
    indent: usize,
) -> String {
    let column = indent + console::measure_text_width(prefix.rsplit('\n').next().unwrap_or(""));
    let lines = text.lines(width, column, column);
    let mut output = String::new();
    for (index, line) in lines.iter().enumerate() {
        if index != 0 {
            output.push('\n');
        }
        if index == 0 && !prefix.is_empty() {
            for (part_index, part) in styled_prefix.split('\n').enumerate() {
                if part_index != 0 {
                    output.push('\n');
                }
                if !part.is_empty() {
                    output.push_str(&" ".repeat(indent));
                    output.push_str(part);
                }
            }
            output.push_str(line);
        } else if !line.is_empty() {
            output.push_str(&" ".repeat(if index == 0 { indent } else { column }));
            output.push_str(line);
        }
    }
    output
}

impl Supporting {
    /// Unlabelled text is not inspected for colons, English prefixes, or ANSI
    /// roles. String conversions are opaque; authored prose must opt in.
    pub fn push(&mut self, prose: DiagnosticText) {
        self.rows(vec![Row::Prose(prose)]);
    }

    pub fn insert(&mut self, index: usize, prose: DiagnosticText) {
        self.0.insert(index, vec![Row::Prose(prose)]);
    }

    pub fn field(&mut self, label: &'static str, value: impl Into<DiagnosticText>) {
        self.rows(vec![Row::field(label, value)]);
    }

    pub fn prepend_field(&mut self, label: &'static str, value: impl Into<DiagnosticText>) {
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

    fn blocks_at_width(&self, decorated: bool, width: usize, indent: usize) -> Vec<String> {
        self.0
            .iter()
            .map(|rows| {
                rows.iter()
                    .map(|row| row.render_at_width(decorated, width, indent))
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

#[derive(Clone, Default)]
pub(crate) struct Diagnostic {
    pub summary: DiagnosticText,
    pub details: Supporting,
    pub correction: Option<DiagnosticText>,
    pub groups: Vec<SourceGroup>,
    pub usage: Option<String>,
    pub syntax: Option<crate::help::UsageSyntax>,
    pub example: Option<&'static str>,
    pub help: Option<DiagnosticText>,
    /// Supplied by the operation's control flow, never inferred from its cause.
    pub state: Option<DiagnosticText>,
}

#[derive(Clone)]
pub(crate) struct SourceGroup {
    pub label: SourceHeading,
    pub summary: DiagnosticText,
    pub details: Supporting,
    pub correction: Option<DiagnosticText>,
}

fn supporting_blocks(
    details: &Supporting,
    correction: Option<&DiagnosticText>,
    decorated: bool,
) -> Vec<String> {
    let mut blocks = details.blocks(decorated);
    if let Some(correction) = correction {
        blocks.push(Row::field("Tip:", correction.clone()).render(decorated));
    }
    blocks
}

impl Diagnostic {
    pub fn new(summary: impl Into<DiagnosticText>) -> Self {
        Self {
            summary: summary.into(),
            ..Self::default()
        }
    }

    /// Plain Display body without status prefix, base indentation or final newline.
    /// Terminal delivery must use render/render_severity to retain authored roles.
    pub fn body(&self) -> String {
        self.compose()
    }

    fn compose(&self) -> String {
        let mut blocks = vec![self.summary.to_string()];
        let decorated = false;
        blocks.extend(supporting_blocks(
            &self.details,
            self.correction.as_ref(),
            decorated,
        ));
        for group in &self.groups {
            let mut nested = vec![group.summary.to_string()];
            nested.extend(supporting_blocks(
                &group.details,
                group.correction.as_ref(),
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
            let mut block = usage.clone();
            if let Some(example) = self.example {
                block.push('\n');
                block.push_str(&crate::help::diagnostic_example(example, false));
            }
            blocks.push(block);
        }
        if let Some(help) = &self.help {
            blocks.push(format!("For more information, try '{help}'."));
        }
        if let Some(state) = &self.state {
            blocks.push(state.to_string());
        }
        blocks.join("\n\n")
    }

    pub fn render(&self, presentation: Presentation) -> String {
        self.render_severity(presentation, Severity::Error)
    }

    pub fn render_severity(&self, presentation: Presentation, severity: Severity) -> String {
        self.render_severity_at_width(presentation, severity, crate::help::diagnostic_width())
    }

    #[cfg(test)]
    pub fn render_at_width(&self, presentation: Presentation, width: usize) -> String {
        self.render_severity_at_width(presentation, Severity::Error, width)
    }

    pub fn render_severity_at_width(
        &self,
        presentation: Presentation,
        severity: Severity,
        width: usize,
    ) -> String {
        let width = crate::help::resolved_diagnostic_width(width);
        let prefix = presentation.diagnostic_prefix(severity);
        let prefix_width = console::measure_text_width(&prefix);
        let headline = self.summary.lines(width, prefix_width, prefix_width);
        let decorated = presentation.decorated;
        let mut blocks = self.details.blocks_at_width(decorated, width, 2);
        if let Some(correction) = &self.correction {
            blocks
                .push(Row::field("Tip:", correction.clone()).render_at_width(decorated, width, 2));
        }
        for group in &self.groups {
            let mut nested = vec![layout_row(&group.summary, "", "", width, 4)];
            nested.extend(group.details.blocks_at_width(decorated, width, 4));
            if let Some(correction) = &group.correction {
                nested.push(
                    Row::field("Tip:", correction.clone()).render_at_width(decorated, width, 4),
                );
            }
            blocks.push(format!(
                "{}\n{}",
                Row::Source(SourceHeading {
                    role: group.label.role,
                    identity: group.label.identity.clone(),
                    occurrence: group.label.occurrence,
                })
                .render_at_width(decorated, width, 2),
                nested.join("\n\n"),
            ));
        }
        if let Some(usage) = &self.usage {
            let native = match &self.syntax {
                Some(syntax) => syntax.render(decorated, width),
                None => usage.clone(),
            };
            let mut block = indent_native(&native, 2);
            if let Some(example) = self.example {
                block.push('\n');
                block.push_str(&indent_native(
                    &crate::help::diagnostic_example(example, decorated),
                    2,
                ));
            }
            blocks.push(block);
        }
        if let Some(help) = &self.help {
            let text = DiagnosticText::prose("For more information, try '")
                .then(help.clone())
                .then_prose("'.");
            blocks.push(layout_row(&text, "", "", width, 2));
        }
        if let Some(state) = &self.state {
            blocks.push(layout_row(state, "", "", width, 2));
        }
        format!(
            "{}\n",
            presentation.diagnostic_parts(severity, &headline, &blocks.join("\n\n"))
        )
    }
}

fn indent_native(text: &str, indent: usize) -> String {
    text.lines()
        .map(|line| {
            if line.is_empty() {
                String::new()
            } else {
                format!("{}{line}", " ".repeat(indent))
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The supporting palette is neutral only; model/adapter tests separately assert
/// exact values, locations, attribution, and plain/styled equivalence.
#[cfg(test)]
pub(crate) fn assert_neutral_supporting(text: &str) {
    // Structured diagnostics separate the complete logical headline from body
    // blocks. Every wrapped headline line may carry severity colour.
    for line in text.split_once("\n\n").map_or("", |(_, body)| body).lines() {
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

    fn presentation(decorated: bool) -> Presentation {
        Presentation {
            decorated,
            basic: false,
        }
    }

    #[test]
    fn explicit_widths_cap_and_fallback_leave_canonical_body_unchanged() {
        let mut model = Diagnostic::new(DiagnosticText::prose(
            "Could not finish this requested operation because the selected configuration needs correction.",
        ));
        model.correction = Some(
            DiagnosticText::prose(
                "Check the selected layer name, then copy the dependency entry from ",
            )
            .then_literal("'layer.toml'")
            .then_prose(" and retry the operation."),
        );
        model.state = Some(DiagnosticText::prose("No files were changed."));
        let canonical = model.body();
        assert_eq!(
            canonical.lines().next().unwrap(),
            "Could not finish this requested operation because the selected configuration needs correction."
        );
        for width in [1, 2, 40, 80, 100, 200, 0] {
            for decorated in [false, true] {
                let output = model.render_at_width(presentation(decorated), width);
                if width >= 40 || width == 0 {
                    for line in output.lines() {
                        assert!(
                            console::measure_text_width(line)
                                <= crate::help::resolved_diagnostic_width(width),
                            "{width}: {line:?}"
                        );
                    }
                }
                assert_eq!(model.body(), canonical);
                assert_neutral_supporting(&output);
            }
        }
        for decorated in [false, true] {
            let at = |width| model.render_at_width(presentation(decorated), width);
            assert_eq!(at(200), at(100));
            assert_eq!(at(0), at(100));
            assert_ne!(at(40), at(80));
        }
    }

    #[test]
    fn every_headline_continuation_is_severity_styled_with_actual_prefix_cost() {
        let mut model = Diagnostic::new(DiagnosticText::prose(
            "Could not remove this layer because it is not a dependency of the selected destination.",
        ));
        model
            .details
            .field("File:", "'a path with spaces/layer.yaml'");
        for severity in [
            Severity::Error,
            Severity::Warning,
            Severity::Info,
            Severity::Success,
        ] {
            for decorated in [false, true] {
                let policy = presentation(decorated);
                let output = model.render_severity_at_width(policy, severity, 40);
                let (headline, body) = output.split_once("\n\n").unwrap();
                let prefix = policy.diagnostic_prefix(severity);
                let column = console::measure_text_width(&prefix);
                assert!(headline.lines().count() > 1);
                for (index, line) in headline.lines().enumerate() {
                    let plain = console::strip_ansi_codes(line);
                    assert!(console::measure_text_width(line) <= 40);
                    if index != 0 {
                        assert!(plain.starts_with(&" ".repeat(column)));
                    }
                    if decorated {
                        // Re-applying the known typed severity style reproduces
                        // the whole line, not merely its first physical fragment.
                        let style = match severity {
                            Severity::Error => policy.style().red(),
                            Severity::Warning => policy.style().yellow(),
                            Severity::Info => policy.style().blue(),
                            Severity::Success => policy.style().green(),
                        };
                        assert_eq!(line, style.apply_to(&plain).to_string());
                    } else {
                        assert!(!line.contains('\x1b'));
                    }
                }
                assert!(body.starts_with("  "));
                assert!(body.contains(&crate::help::diagnostic_label("File:", decorated)));
                assert!(
                    console::strip_ansi_codes(body)
                        .contains("File: 'a path with spaces/layer.yaml'")
                );
                assert_neutral_supporting(&output);
            }
        }
        let plain = model.render_at_width(presentation(false), 40);
        let styled = model.render_at_width(presentation(true), 42);
        // The icon costs two cells. Giving those cells back yields identical
        // message breaks, while each mode retains its actual hanging column.
        let plain_head = plain.split("\n\n").next().unwrap();
        let styled_head = console::strip_ansi_codes(styled.split("\n\n").next().unwrap());
        assert_eq!(
            plain_head.lines().map(str::trim_start).collect::<Vec<_>>(),
            styled_head
                .lines()
                .map(|line| line.strip_prefix("✕ ").unwrap_or(line).trim_start())
                .collect::<Vec<_>>(),
        );
    }

    #[test]
    fn nested_labels_numbers_tips_and_manual_actions_have_real_hanging_columns() {
        let mut details = Supporting::default();
        details.rows(vec![
            Row::field(
                "Context:",
                DiagnosticText::prose("These related facts explain the selected problem clearly."),
            ),
            Row::Numbered {
                label: "Matching declaration",
                number: 12,
                value: DiagnosticText::prose(
                    "This authored explanation occupies several physical lines.",
                ),
            },
        ]);
        let model = Diagnostic {
            summary: DiagnosticText::prose("Two dependency checks failed."),
            groups: vec![SourceGroup {
                label: SourceHeading::new("Source", Some("'../a path with spaces'".into())),
                summary: DiagnosticText::prose(
                    "The source needs a correction before this operation can continue.",
                ),
                details,
                correction: Some(
                    DiagnosticText::prose("Copy the listed entry from ")
                        .then_literal("dependencies")
                        .then_prose(" in ")
                        .then_literal("'layer.jsonc'")
                        .then_prose(".")
                        .line_break()
                        .then_prose("Then retry the requested operation.")
                        .paragraph_break()
                        .then_prose("Keep the source unchanged."),
                ),
            }],
            ..Diagnostic::default()
        };
        for decorated in [false, true] {
            let output = model.render_at_width(presentation(decorated), 40);
            let plain = console::strip_ansi_codes(&output);
            assert!(plain.contains("  Source '../a path with spaces'\n    The source"));
            assert!(plain.contains("\n         Then retry the requested\n         operation."));
            assert!(plain.contains("\n\n         Keep the source unchanged."));
            assert!(plain.contains(
                "\n    Matching declaration 12: This\n                             authored"
            ));
            assert!(!plain.contains("\n\n\n"));
            for line in plain.lines() {
                assert!(line.is_empty() || !line.chars().all(char::is_whitespace));
                assert!(console::measure_text_width(line) <= 40, "{line:?}");
            }
            assert_neutral_supporting(&output);
        }
    }

    #[test]
    fn multiline_unicode_labels_measure_the_last_prefix_line_and_keep_values_neutral() {
        let row = Row::field(
            "長いラベル\n理由:",
            DiagnosticText::prose("配置 e\u{301} needs a deliberate correction before continuing."),
        );
        let plain = row.render_at_width(false, 24, 4);
        let styled = row.render_at_width(true, 24, 4);
        assert_eq!(console::strip_ansi_codes(&styled), plain);
        assert!(plain.starts_with("    長いラベル\n    理由: 配置"));
        let continuation = 4 + console::measure_text_width("理由: ");
        for line in plain.lines().skip(2) {
            assert!(line.starts_with(&" ".repeat(continuation)), "{line:?}");
            assert!(console::measure_text_width(line) <= 24, "{line:?}");
        }
    }

    #[test]
    fn opaque_fields_and_literal_commands_keep_spaces_and_escape_bytes_when_overlong() {
        let opaque = "opaque library cause: a path with spaces\\n\\x1b[2J  ";
        let mut model = Diagnostic::new(DiagnosticText::prose("The operation failed."));
        model.details.field("Cause:", opaque.to_owned());
        model.correction = Some(
            DiagnosticText::prose("Use '")
                .then_literal("hydragen add --answers VALUE")
                .then_prose("' and retry."),
        );
        let body = model.body();
        for width in [1, 20, 40, 80] {
            let output = model.render_at_width(presentation(false), width);
            assert!(output.contains(&format!("  Cause: {opaque}\n")));
            assert!(output.contains("'hydragen add --answers VALUE'"));
            assert_eq!(model.body(), body);
        }
    }

    #[test]
    fn native_usage_and_atomic_examples_have_one_indent_and_no_prose_pass() {
        use clap::CommandFactory;
        let root = crate::Cli::command();
        let command = root.find_subcommand("add").unwrap();
        let usage = command.clone().render_usage().to_string();
        let mut model = Diagnostic::new(DiagnosticText::prose("A source is required."));
        model.usage = Some(usage.clone());
        model.syntax = Some(crate::help::UsageSyntax::new(command, false));
        model.example = Some("hydragen add '../a path with spaces'");
        for decorated in [false, true] {
            let output = model.render_at_width(presentation(decorated), 40);
            let expected = model
                .syntax
                .as_ref()
                .unwrap()
                .render_indented(decorated, 40, 2);
            assert!(output.contains(&indent_native(&expected, 2)));
            assert!(
                console::strip_ansi_codes(&output)
                    .contains("\n  Example: hydragen add '../a path with spaces'\n")
            );
            assert!(model.body().contains(&usage));
        }
    }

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
        assert!(plain.contains("\n         Then retry.\n"));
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
                "    Tip: Choose a layer directory.\n         Then retry.\n\n",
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
            summary: format!("Problem '{safe}'.").into(),
            details: details(),
            correction: Some(format!("Check '{safe}'.").into()),
            groups: vec![SourceGroup {
                label: SourceHeading::new("Source", Some(format!("'{safe}'"))),
                summary: format!("Problem '{safe}'.").into(),
                details: details(),
                correction: Some(format!("Check '{safe}'.").into()),
            }],
            state: Some(format!("Created '{safe}'.").into()),
            ..Diagnostic::default()
        };
        let body = model.body();
        assert_eq!(body.matches(&safe).count(), 8);
        assert!(body.chars().all(|ch| !ch.is_control() || ch == '\n'));
        assert!(!body.contains('\u{202e}'));
        assert!(body.contains("配置 🦀\\literal"));
    }
}
