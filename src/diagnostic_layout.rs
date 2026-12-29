//! Small display-only text boundary for compact diagnostics.
//!
//! This is not an escaping boundary. Callers must escape external leaves before
//! making literals. Ordinary string conversions deliberately remain opaque.

use std::fmt;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct DiagnosticText(Vec<Run>);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Run {
    Prose(String),
    Literal(String),
    Break,
}

impl DiagnosticText {
    pub fn prose(text: impl Into<String>) -> Self {
        Self(vec![Run::Prose(text.into())])
    }

    pub fn literal(text: impl Into<String>) -> Self {
        Self(vec![Run::Literal(text.into())])
    }

    /// Append exactly the supplied text, without inserting a space. This makes
    /// punctuation/quotes attach deliberately: `.then_literal(path).then_prose("'.")`.
    pub fn then_prose(mut self, text: impl Into<String>) -> Self {
        self.0.push(Run::Prose(text.into()));
        self
    }

    pub fn then_literal(mut self, text: impl Into<String>) -> Self {
        self.0.push(Run::Literal(text.into()));
        self
    }

    pub fn then(mut self, text: Self) -> Self {
        self.0.extend(text.0);
        self
    }

    pub fn line_break(mut self) -> Self {
        self.0.push(Run::Break);
        self
    }

    /// Insert an explicit semantic paragraph boundary without embedding newlines
    /// in authored prose. Retained for diagnostic composition; current callers
    /// exercise this boundary only in tests.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "retain the explicit semantic paragraph-break API for diagnostic composition"
        )
    )]
    pub fn paragraph_break(self) -> Self {
        self.line_break().line_break()
    }

    /// Lay out unstyled content with caller-owned prefix columns. Returned lines
    /// do not include prefixes; empty semantic lines stay literally empty.
    pub fn lines(&self, width: usize, first_column: usize, continuation: usize) -> Vec<String> {
        let mut tokens = Vec::new();
        for run in &self.0 {
            match run {
                Run::Break => tokens.push(Token::Break),
                Run::Literal(text) => {
                    for (index, line) in text.split('\n').enumerate() {
                        if index != 0 {
                            tokens.push(Token::Break);
                        }
                        word(&mut tokens, line);
                    }
                }
                Run::Prose(text) => {
                    let mut segment = String::new();
                    let mut space = false;
                    for ch in text.chars() {
                        if ch == '\n' {
                            flush(&mut tokens, &mut segment, space);
                            tokens.push(Token::Break);
                        } else {
                            let next_space = ch.is_whitespace();
                            if next_space != space {
                                flush(&mut tokens, &mut segment, space);
                            }
                            space = next_space;
                            segment.push(ch);
                        }
                    }
                    flush(&mut tokens, &mut segment, space);
                }
            }
        }

        let mut lines = Vec::new();
        let mut line = String::new();
        let mut pending = String::new();
        let mut column = first_column;
        for token in tokens {
            match token {
                Token::Break => {
                    // Pending whitespace comes only from prose. A semantic
                    // separator must be empty, but literal space atoms already
                    // in `line` are data and must not be trimmed.
                    if !line.is_empty() {
                        line.push_str(&pending);
                    }
                    pending.clear();
                    lines.push(std::mem::take(&mut line));
                    column = continuation;
                }
                Token::Space(text) => pending.push_str(&text),
                Token::Word(text) => {
                    let cost =
                        console::measure_text_width(&pending) + console::measure_text_width(&text);
                    if !line.is_empty()
                        && column + console::measure_text_width(&line) + cost > width
                    {
                        lines.push(std::mem::take(&mut line));
                        pending.clear();
                        column = continuation;
                    }
                    line.push_str(&pending);
                    pending.clear();
                    line.push_str(&text);
                }
            }
        }
        // The same rule applies to a final whitespace-only prose segment.
        if !line.is_empty() {
            line.push_str(&pending);
        }
        lines.push(line);
        lines
    }
}

enum Token {
    Word(String),
    Space(String),
    Break,
}

fn word(tokens: &mut Vec<Token>, text: &str) {
    if text.is_empty() {
        return;
    }
    // Adjacent runs have no implicit breakpoint. Quotes and punctuation stay
    // with their atom, without examining their spelling.
    if let Some(Token::Word(previous)) = tokens.last_mut() {
        previous.push_str(text);
    } else {
        tokens.push(Token::Word(text.to_owned()));
    }
}

fn flush(tokens: &mut Vec<Token>, text: &mut String, space: bool) {
    if space && !text.is_empty() {
        tokens.push(Token::Space(std::mem::take(text)));
    } else {
        word(tokens, text);
        text.clear();
    }
}

impl From<String> for DiagnosticText {
    fn from(text: String) -> Self {
        Self::literal(text)
    }
}

impl From<&str> for DiagnosticText {
    fn from(text: &str) -> Self {
        Self::literal(text)
    }
}

impl fmt::Display for DiagnosticText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for run in &self.0 {
            match run {
                Run::Prose(text) | Run::Literal(text) => formatter.write_str(text)?,
                Run::Break => formatter.write_str("\n")?,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prose_whitespace_only_lines_are_empty_without_changing_canonical_text_or_body() {
        let canonical = "First.  \n \t\nNext.\n \t";
        let text = DiagnosticText::prose(canonical);
        let model = crate::diagnostic_body::Diagnostic::new(text.clone());
        for width in [1, 40, 80, 100] {
            assert_eq!(text.lines(width, 2, 2), ["First.  ", "", "Next.", ""]);
            assert_eq!(text.to_string(), canonical);
            assert_eq!(model.body(), canonical);
            let rendered = model.render_at_width(
                crate::presentation::Presentation {
                    decorated: false,
                    basic: false,
                },
                width,
            );
            assert!(
                rendered
                    .lines()
                    .all(|line| line.is_empty() || !line.chars().all(char::is_whitespace))
            );
        }
        let whitespace = DiagnosticText::prose(" \t");
        assert_eq!(whitespace.lines(40, 2, 2), [""]);
        assert_eq!(whitespace.to_string(), " \t");
        assert_eq!(
            crate::diagnostic_body::Diagnostic::new(whitespace).body(),
            " \t"
        );
    }

    #[test]
    fn literal_space_only_lines_and_opaque_values_are_not_separator_whitespace() {
        let canonical = "First.\n \nNext.\n ";
        let literal = DiagnosticText::literal(canonical);
        let opaque: DiagnosticText = " ".to_owned().into();
        for width in [1, 40, 80, 100] {
            assert_eq!(literal.lines(width, 2, 2), ["First.", " ", "Next.", " "]);
            assert_eq!(opaque.lines(width, 2, 2), [" "]);
        }
        assert_eq!(literal.to_string(), canonical);
        assert_eq!(
            crate::diagnostic_body::Diagnostic::new(literal).body(),
            canonical
        );
        assert_eq!(opaque.to_string(), " ");
        assert_eq!(crate::diagnostic_body::Diagnostic::new(opaque).body(), " ");
    }

    #[test]
    fn literal_spaces_escapes_and_attached_punctuation_are_indivisible() {
        let text = DiagnosticText::prose("Copy '")
            .then_literal("../a path/\\n\\x1b[2J")
            .then_prose("' with ")
            .then_literal("--answers VALUE")
            .then_prose(".");
        let lines = text.lines(24, 2, 2);
        assert_eq!(
            lines,
            ["Copy", "'../a path/\\n\\x1b[2J'", "with --answers VALUE."]
        );
        assert_eq!(
            text.to_string(),
            "Copy '../a path/\\n\\x1b[2J' with --answers VALUE."
        );
    }

    #[test]
    fn console_cells_cover_wide_combining_and_ignore_ansi() {
        assert_eq!(console::measure_text_width("配置"), 4);
        assert_eq!(console::measure_text_width("e\u{301}"), 1);
        assert_eq!(
            console::measure_text_width("\x1b[31m配置e\u{301}\x1b[0m"),
            5
        );
        assert_eq!(
            DiagnosticText::prose("配置 e\u{301} next").lines(8, 2, 2),
            ["配置 e\u{301}", "next"]
        );
    }

    #[test]
    fn semantic_breaks_and_opaque_defaults_survive_tiny_widths() {
        let text = DiagnosticText::prose("First action.")
            .line_break()
            .then_prose("Then retry.")
            .paragraph_break()
            .then_literal("a very long command");
        for width in [0, 1, 2, 40, 80, 100] {
            let lines = text.lines(width, 9, 9);
            assert!(lines.iter().any(String::is_empty));
            assert_eq!(lines.last().unwrap(), "a very long command");
        }
        let opaque: DiagnosticText = "opaque cause with internal spaces".to_owned().into();
        assert_eq!(opaque.lines(1, 2, 2), ["opaque cause with internal spaces"]);
        assert_eq!(
            text.to_string(),
            "First action.\nThen retry.\n\na very long command"
        );
    }
}
