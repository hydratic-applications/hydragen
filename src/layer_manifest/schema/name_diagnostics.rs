//! Explanations for an already rejected name under the reviewed schema policy.
//!
//! These observations never decide validity. The caller first obtains a schema
//! failure and verifies both its rule location and the approved policy fingerprint.

use serde_json::Value;

/// The policy reviewed for these explanations, not an automatically renewed token.
pub(super) const REVIEWED_FINGERPRINT: &str =
    "225f6b51735509610a0236ccd835ca20f7a00934da13e48254d59ddfb4a7f6a8";

pub(super) fn guidance(value: &Value, max_length: u64) -> Option<String> {
    let name = value.as_str()?;
    let mut causes = Vec::new();
    if name.bytes().any(|byte| byte.is_ascii_uppercase()) {
        causes.push("Name contains uppercase letters. Use lowercase letters.".to_owned());
    }
    if name.contains(' ') {
        causes.push("Name contains spaces. Replace spaces with hyphens or underscores.".to_owned());
    }
    if name.chars().any(char::is_control) {
        causes.push("Name contains control characters. Remove control characters.".to_owned());
    }
    if name
        .chars()
        .any(|character| !character.is_ascii() && !character.is_control())
    {
        causes.push("Name contains non-ASCII characters. Replace them with lowercase ASCII letters or digits.".to_owned());
    }
    if name.bytes().any(|byte| {
        byte.is_ascii_punctuation() && !matches!(byte, b'.' | b'_' | b'-' | b'@' | b'/')
    }) {
        causes.push("Name contains unsupported punctuation. Remove it or replace it with lowercase letters or digits.".to_owned());
    }
    if let Some(scoped) = name.strip_prefix('@') {
        if scoped.starts_with(['.', '_']) {
            causes.push("Scope cannot start with a dot or underscore. Choose a different first character for the scope.".to_owned());
        }
        if !scoped.split_once('/').is_some_and(|(scope, package)| {
            !scope.is_empty() && !package.is_empty() && !package.contains('/')
        }) {
            causes.push(
                "Scoped names need a non-empty scope and name separated by one slash: @scope/name."
                    .to_owned(),
            );
        }
        if scoped.contains('@') {
            causes.push(
                "Name contains an extra '@'. Use '@' only at the start of a scoped name."
                    .to_owned(),
            );
        }
    } else {
        if name.starts_with(['.', '_']) {
            causes.push("Unscoped names cannot start with a dot or underscore. Choose a different first character.".to_owned());
        }
        if name.contains('/') {
            causes.push(
                "Unscoped names cannot contain a slash. Use @scope/name for a scoped name."
                    .to_owned(),
            );
        }
        if name.contains('@') {
            causes.push(
                "Name contains a misplaced '@'. Use '@' only at the start of a scoped name."
                    .to_owned(),
            );
        }
    }
    // Read the bound from the maintained schema, not from a second field rule.
    if name.chars().count() as u64 > max_length {
        causes.push(format!("Name exceeds {max_length} characters. Shorten the complete name to at most {max_length} characters."));
    }
    // Unknown causes retain the original structured failure; never invent one.
    (!causes.is_empty()).then(|| causes.join(" "))
}
