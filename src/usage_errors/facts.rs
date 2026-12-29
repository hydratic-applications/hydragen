//! The single ErrorKind-to-presentation-facts adapter. clap still decides validity,
//! supplies choices/suggestions, and owns all argument parsing.

use crate::diagnostic_body::{DiagnosticText, Supporting};
use clap::error::{ContextKind as K, ContextValue as V, ErrorKind as E};
use hydragen::inline_list::Conjunction::{self, And, Or};

use super::{
    Diagnostic,
    catalog::{Catalog, Origin},
};

pub(super) fn adapt(
    error: &clap::Error,
    catalog: &Catalog<'_>,
    origin: Origin,
) -> Option<Diagnostic> {
    let mut fields = Fields {
        error,
        used: Vec::new(),
        valid: true,
    };
    let mut details = Supporting::default();
    let mut recovery = None;
    let summary = match error.kind() {
        E::ArgumentConflict => {
            let (noun, invalid) = if let Some(invalid) = fields.string(K::InvalidArg) {
                ("argument", invalid)
            } else {
                ("command", fields.string(K::InvalidSubcommand)?)
            };
            match fields.value(K::PriorArg)? {
                V::String(prior) if prior == invalid => {
                    DiagnosticText::prose(format!("The {noun} '"))
                        .then_literal(invalid)
                        .then_prose("' cannot be used multiple times.")
                }
                V::String(prior) => DiagnosticText::prose(format!("The {noun} '"))
                    .then_literal(invalid)
                    .then_prose("' cannot be used with '")
                    .then_literal(prior)
                    .then_prose("'."),
                V::Strings(prior) if !prior.is_empty() => {
                    details.field("Conflicting arguments:", choices(prior, true, And));
                    DiagnosticText::prose(format!("The {noun} '"))
                        .then_literal(invalid)
                        .then_prose("' conflicts with other arguments.")
                }
                V::None => DiagnosticText::prose(format!("The {noun} '"))
                    .then_literal(invalid)
                    .then_prose("' cannot be used with other arguments."),
                _ => return None,
            }
        }
        E::NoEquals => DiagnosticText::prose("An equals sign is required for '")
            .then_literal(fields.string(K::InvalidArg)?)
            .then_prose("'."),
        E::InvalidValue => {
            let argument = fields.string(K::InvalidArg)?;
            let value = fields.string(K::InvalidValue)?;
            let values = fields.strings(K::ValidValue)?;
            if !values.is_empty() {
                details.field("Possible values:", choices(values, false, Or));
            }
            recovery = catalog.recovery(origin, error.kind(), argument);
            if value.is_empty() {
                DiagnosticText::prose("A value is required for '")
                    .then_literal(argument)
                    .then_prose("'.")
            } else {
                invalid_value(value, argument)
            }
        }
        E::InvalidSubcommand => DiagnosticText::prose("Unrecognized command '")
            .then_literal(fields.string(K::InvalidSubcommand)?)
            .then_prose("'."),
        E::MissingRequiredArgument => {
            let missing = fields.strings(K::InvalidArg)?;
            if missing.is_empty() {
                return None;
            }
            if let [argument] = missing {
                recovery = catalog.recovery(origin, error.kind(), argument);
            }
            match recovery.and_then(|content| content.summary) {
                Some(summary) => DiagnosticText::prose(summary),
                None => {
                    details.field("Required arguments:", choices(missing, false, And));
                    DiagnosticText::prose("Required arguments are missing.")
                }
            }
        }
        E::MissingSubcommand => {
            let parent = fields.string(K::InvalidSubcommand)?;
            let commands = fields.strings(K::ValidSubcommand)?;
            if !commands.is_empty() {
                details.field("Commands:", choices(commands, false, Or));
            }
            DiagnosticText::prose("'")
                .then_literal(parent)
                .then_prose("' requires a command.")
        }
        E::InvalidUtf8 => DiagnosticText::prose("Invalid UTF-8 was detected in an argument."),
        E::TooManyValues => {
            let argument = fields.string(K::InvalidArg)?;
            let value = fields.string(K::InvalidValue)?;
            DiagnosticText::prose("Unexpected value '")
                .then_literal(value)
                .then_prose("' for '")
                .then_literal(argument)
                .then_prose("'; no more values were expected.")
        }
        E::TooFewValues => {
            let argument = fields.string(K::InvalidArg)?;
            let minimum = fields.number(K::MinValues)?;
            let actual = fields.number(K::ActualNumValues)?;
            DiagnosticText::prose(format!(
                "At least {minimum} {} required for '",
                value_verb(minimum, "required"),
            ))
            .then_literal(argument)
            .then_prose(format!(
                "'; {actual} {} provided.",
                value_verb(actual, "provided")
            ))
        }
        E::ValueValidation => {
            let argument = fields.string(K::InvalidArg)?;
            let value = fields.string(K::InvalidValue)?;
            invalid_value(value, argument)
        }
        E::WrongNumberOfValues => {
            let argument = fields.string(K::InvalidArg)?;
            let expected = fields.number(K::ExpectedNumValues)?;
            let actual = fields.number(K::ActualNumValues)?;
            DiagnosticText::prose(format!(
                "Expected {expected} {} for '",
                if expected == 1 { "value" } else { "values" },
            ))
            .then_literal(argument)
            .then_prose(format!(
                "', but {actual} {} provided.",
                value_verb(actual, "provided")
            ))
        }
        E::UnknownArgument => DiagnosticText::prose("Unexpected argument '")
            .then_literal(fields.string(K::InvalidArg)?)
            .then_prose("'."),
        E::DisplayHelpOnMissingArgumentOrSubcommand => {
            let commands = catalog.commands(origin)?;
            if commands.is_empty() {
                DiagnosticText::prose("Arguments are required.")
            } else {
                details.field("Commands:", choices(&commands, false, Or));
                DiagnosticText::prose("A command is required.")
            }
        }
        _ => return None,
    };

    for kind in [
        K::SuggestedCommand,
        K::SuggestedSubcommand,
        K::SuggestedArg,
        K::SuggestedValue,
    ] {
        match fields.value(kind) {
            Some(V::String(value)) => details.field(
                "Tip:",
                DiagnosticText::prose("Did you mean '")
                    .then_literal(value)
                    .then_prose("'?"),
            ),
            Some(V::Strings(values)) if !values.is_empty() => details.field(
                "Tip:",
                DiagnosticText::prose("Did you mean ")
                    .then(choices(values, true, Or))
                    .then_prose("?"),
            ),
            Some(V::Strings(_)) | None => {}
            _ => return None,
        }
    }
    if let Some(value) = fields.value(K::Suggested) {
        let V::StyledStrs(suggestions) = value else {
            return None;
        };
        for suggestion in suggestions {
            // The encoded leaf has already been escaped; do not case-convert raw
            // user text in copied separator/cross-command suggestions.
            let suggestion = suggestion.ansi().to_string();
            if !suggestion.is_empty() {
                let punctuation = if suggestion.ends_with(['.', '?', '!']) {
                    ""
                } else {
                    "."
                };
                // Copied clap prose has no authored run boundaries. Preserve it
                // as one opaque payload, unlike the four typed suggestions above.
                details.field(
                    "Tip:",
                    DiagnosticText::literal(format!("{suggestion}{punctuation}")),
                );
            }
        }
    }
    fields.value(K::Usage);
    if !fields.complete() {
        return None;
    }
    let mut model = Diagnostic::for_usage(summary, catalog, origin);
    model.details = details;
    model.example = recovery.map(|content| content.example);
    Some(model)
}

/// Context values are already escaped. Only authored list separators are prose;
/// each value (including internal spaces) stays an indivisible literal.
fn choices(values: &[String], quoted: bool, conjunction: Conjunction) -> DiagnosticText {
    let mut text = DiagnosticText::default();
    for (index, value) in values.iter().enumerate() {
        text = text.then_prose(conjunction.separator(index, values.len()));
        if quoted {
            text = text.then_prose("'");
        }
        text = text.then_literal(value);
        if quoted {
            text = text.then_prose("'");
        }
    }
    text
}

fn invalid_value(value: &str, argument: &str) -> DiagnosticText {
    DiagnosticText::prose("Invalid value '")
        .then_literal(value)
        .then_prose("' for '")
        .then_literal(argument)
        .then_prose("'.")
}

fn value_verb(count: isize, purpose: &str) -> &'static str {
    match (count == 1, purpose) {
        (true, "required") => "value is",
        (false, "required") => "values are",
        (true, _) => "value was",
        (false, _) => "values were",
    }
}

// Track consumed keys so even a known context with an unexpected meaning cannot
// silently disappear. Typed extraction rejects unexpected value shapes.
struct Fields<'a> {
    error: &'a clap::Error,
    used: Vec<K>,
    valid: bool,
}

impl<'a> Fields<'a> {
    fn value(&mut self, kind: K) -> Option<&'a V> {
        self.used.push(kind);
        self.error.get(kind)
    }
    fn string(&mut self, kind: K) -> Option<&'a str> {
        match self.value(kind)? {
            V::String(value) => Some(value),
            _ => {
                self.valid = false;
                None
            }
        }
    }
    fn strings(&mut self, kind: K) -> Option<&'a [String]> {
        match self.value(kind)? {
            V::Strings(values) => Some(values),
            _ => None,
        }
    }
    fn number(&mut self, kind: K) -> Option<isize> {
        match self.value(kind)? {
            V::Number(value) if *value >= 0 => Some(*value),
            _ => None,
        }
    }
    fn complete(&self) -> bool {
        self.valid
            && self
                .error
                .context()
                .all(|(kind, _)| self.used.contains(&kind))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choice_cardinalities_keep_authored_grammar_and_literal_spacing_separate() {
        let values = [
            "first  value".to_owned(),
            "second value".to_owned(),
            "third".to_owned(),
        ];
        for (conjunction, expected) in [
            (
                And,
                [
                    "",
                    "first  value",
                    "first  value and second value",
                    "first  value, second value, and third",
                ],
            ),
            (
                Or,
                [
                    "",
                    "first  value",
                    "first  value or second value",
                    "first  value, second value, or third",
                ],
            ),
        ] {
            for (count, expected) in expected.into_iter().enumerate() {
                let text = choices(&values[..count], false, conjunction);
                assert_eq!(text.to_string(), expected);
                let lines = text.lines(20, 0, 0);
                if count > 1 {
                    assert!(lines.len() > 1, "{lines:?}");
                    assert!(lines.iter().any(|line| line.contains("second value")));
                }
                if count > 0 {
                    assert!(lines.iter().any(|line| line.contains("first  value")));
                }
                assert_eq!(text.to_string(), expected);
            }
        }
        let quoted = choices(&values, true, Or);
        assert_eq!(
            quoted.to_string(),
            "'first  value', 'second value', or 'third'"
        );
        let lines = quoted.lines(20, 0, 0);
        for value in &values {
            assert!(
                lines
                    .iter()
                    .any(|line| line.contains(&format!("'{value}'"))),
                "{lines:?}"
            );
        }
    }
}
