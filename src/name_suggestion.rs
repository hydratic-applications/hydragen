//! Best-effort directory suggestions, never interpretation of explicit layer names.

use std::path::Path;

use hydragen::layer_manifest::schema;
use hydragen::{InitError, validate_metadata_value};
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::{compose, decompose_canonical, is_combining_mark};

#[derive(Debug)]
pub(crate) enum NameSuggestion {
    Suggested(String),
    Unavailable(Unavailability),
}

#[derive(Debug)]
pub(crate) enum Unavailability {
    MissingComponent,
    InvalidEncoding,
    UnsupportedCharacters,
    NoLettersOrDigits,
    InvalidCandidate(InitError),
}

impl NameSuggestion {
    pub(crate) fn as_deref(&self) -> Option<&str> {
        match self {
            Self::Suggested(name) => Some(name),
            Self::Unavailable(_) => None,
        }
    }
}

pub(crate) fn from_directory(directory: &Path) -> Result<NameSuggestion, InitError> {
    from_directory_validating(directory, validate_metadata_value)
}

fn from_directory_validating(
    directory: &Path,
    validate: impl FnOnce(&'static str, &str) -> Result<(), InitError>,
) -> Result<NameSuggestion, InitError> {
    let Some(component) = directory.file_name() else {
        return Ok(NameSuggestion::Unavailable(
            Unavailability::MissingComponent,
        ));
    };
    let Some(component) = component.to_str() else {
        return Ok(NameSuggestion::Unavailable(Unavailability::InvalidEncoding));
    };
    let Some(folded) = fold_latin_accents(component) else {
        return Ok(NameSuggestion::Unavailable(
            Unavailability::UnsupportedCharacters,
        ));
    };
    let mut candidate = String::with_capacity(folded.len());
    let mut separator_run = false;
    for character in folded.trim_matches(' ').chars() {
        if matches!(character, ' ' | '_') {
            if !separator_run {
                candidate.push('-');
            }
            separator_run = true;
        } else {
            candidate.push(character.to_ascii_lowercase());
            separator_run = false;
        }
    }
    if !candidate.chars().any(|ch| ch.is_ascii_alphanumeric()) {
        return Ok(NameSuggestion::Unavailable(
            Unavailability::NoLettersOrDigits,
        ));
    }
    match validate("name", &candidate) {
        Ok(()) => Ok(NameSuggestion::Suggested(candidate)),
        Err(
            error @ (InitError::InvalidMetadata { .. }
            | InitError::InvalidName { .. }
            | InitError::Schema(schema::Error::Content(_))),
        ) => Ok(NameSuggestion::Unavailable(
            Unavailability::InvalidCandidate(error),
        )),
        Err(error) => Err(error),
    }
}

/// An accent is supported only when Unicode's canonical composition data
/// associates it with an ASCII Latin letter. This excludes enclosing marks,
/// variation selectors and unrelated script marks without a hand-written map.
fn is_latin_accent(mark: char) -> bool {
    is_combining_mark(mark)
        && ('A'..='Z')
            .chain('a'..='z')
            .any(|letter| compose(letter, mark).is_some())
}

fn fold_latin_accents(component: &str) -> Option<String> {
    let mut folded = String::with_capacity(component.len());
    let mut attached_to_latin = false;
    for original in component.chars() {
        if original.is_ascii() {
            if !original.is_ascii_alphanumeric() && !matches!(original, '.' | '_' | '-' | ' ') {
                return None;
            }
            folded.push(original);
            attached_to_latin = original.is_ascii_alphabetic();
            continue;
        }

        let mut decomposition = Vec::new();
        decompose_canonical(original, |ch| decomposition.push(ch));
        if is_combining_mark(original) {
            // Keep attachment evidence from the original sequence. Decomposing
            // the whole string and deleting marks would lose this boundary.
            if !attached_to_latin || !decomposition.iter().copied().all(is_latin_accent) {
                return None;
            }
        } else {
            let (&letter, accents) = decomposition.split_first()?;
            // Canonical symbols such as K and Å must not masquerade as original
            // Latin letters. Require actual accents and a round-trip to the
            // original precomposed letter (Å instead recomposes to Å).
            if !letter.is_ascii_alphabetic()
                || accents.is_empty()
                || !accents.iter().copied().all(is_latin_accent)
                || decomposition.iter().copied().nfc().ne([original])
            {
                return None;
            }
            folded.push(letter);
            attached_to_latin = true;
        }
    }
    Some(folded)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn suggestion(component: &str) -> NameSuggestion {
        from_directory(Path::new(component)).unwrap()
    }

    #[test]
    fn only_the_basename_supplies_a_conservative_candidate() {
        for (input, expected) in [
            ("unrelated/PARENT/HT001", "ht001"),
            ("My_Project", "my-project"),
            ("My Project", "my-project"),
            (" My__ Project ", "my-project"),
            ("CamelCase", "camelcase"),
            ("123", "123"),
            ("ht001", "ht001"),
            ("my--project", "my--project"),
            ("my.project", "my.project"),
            ("_project", "-project"),
        ] {
            assert_eq!(suggestion(input).as_deref(), Some(expected), "{input:?}");
        }
    }

    #[test]
    fn supported_latin_accents_have_equivalent_composed_and_decomposed_results() {
        for (composed, decomposed, expected) in [
            ("Café", "Cafe\u{301}", "cafe"),
            (
                "Crème_Brûlée",
                "Cre\u{300}me_Bru\u{302}le\u{301}e",
                "creme-brulee",
            ),
            ("São Paulo", "Sa\u{303}o Paulo", "sao-paulo"),
            ("ǜber", "u\u{308}\u{300}ber", "uber"),
            ("Ṍ", "O\u{303}\u{301}", "o"),
            ("ậ", "a\u{323}\u{302}", "a"),
            ("Å", "A\u{30a}", "a"),
        ] {
            assert_eq!(
                suggestion(composed).as_deref(),
                Some(expected),
                "{composed}"
            );
            assert_eq!(
                suggestion(decomposed).as_deref(),
                Some(expected),
                "{decomposed}"
            );
        }
        // Canonically equivalent accent characters, not compatibility mappings.
        assert_eq!(suggestion("cafe\u{340}").as_deref(), Some("cafe"));
    }

    #[test]
    fn unsupported_original_characters_abstain_for_the_entire_component() {
        for input in [
            "東京-project",
            "straße",
            "ø-project",
            "ł-project",
            "æ-project",
            "œ-project",
            "ﬀ-project",
            "Ａ-project",
            "K-project",
            "Å-project",
            "😀-project",
            "@scope",
            "project!",
            "project\t",
            "project\n",
            "project\u{1b}",
            "project\u{a0}",
            "project\u{feff}",
            "\u{301}project",
            "1\u{301}project",
            ".\u{301}project",
            " \u{301}project",
            "_\u{301}project",
            "-\u{301}project",
            "project\u{fe0f}",
            "project\u{e0100}",
            "a\u{20dd}",
            "1\u{20e3}",
            "a\u{34f}",
            "a\u{5b0}",
            "a\u{338}",
        ] {
            assert!(
                matches!(
                    suggestion(input),
                    NameSuggestion::Unavailable(Unavailability::UnsupportedCharacters)
                ),
                "{input:?}"
            );
        }
    }

    #[test]
    fn usefulness_and_schema_content_rejections_are_unavailable_not_errors() {
        for input in ["   ", "___", "---", "...", " ._- "] {
            assert!(
                matches!(
                    suggestion(input),
                    NameSuggestion::Unavailable(Unavailability::NoLettersOrDigits)
                ),
                "{input:?}"
            );
        }
        for input in [".hidden".to_owned(), "A".repeat(215)] {
            assert!(
                matches!(
                    suggestion(&input),
                    NameSuggestion::Unavailable(Unavailability::InvalidCandidate(_))
                ),
                "{input:?}"
            );
        }
        assert_eq!(
            suggestion(&"A".repeat(214)).as_deref(),
            Some("a".repeat(214).as_str())
        );
    }

    #[test]
    fn missing_final_components_are_unavailable() {
        for input in ["/", "", ".", ".."] {
            assert!(matches!(
                suggestion(input),
                NameSuggestion::Unavailable(Unavailability::MissingComponent)
            ));
        }
    }

    #[cfg(unix)]
    #[test]
    fn invalid_native_encoding_is_not_lossily_replaced() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        assert!(matches!(
            from_directory(Path::new(OsStr::from_bytes(b"parent/\xff"))).unwrap(),
            NameSuggestion::Unavailable(Unavailability::InvalidEncoding)
        ));
    }

    #[test]
    fn schema_setup_failure_propagates_instead_of_requesting_a_name() {
        let error = from_directory_validating(Path::new("Café"), |field, candidate| {
            assert_eq!((field, candidate), ("name", "cafe"));
            Err(InitError::from(
                schema::validate_field("unknown", "valid").unwrap_err(),
            ))
        })
        .unwrap_err();
        assert!(matches!(
            error,
            InitError::Schema(schema::Error::Setup { .. })
        ));
    }
}
