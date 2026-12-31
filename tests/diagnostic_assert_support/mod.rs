//! Test-only comparisons for authored prose after physical wrapping.
//! Callers supply literal facts explicitly; no quoting or English role inference.
#![allow(dead_code)]

pub fn prose(text: &str, literals: &[&str]) -> String {
    let mut literals = literals.to_vec();
    literals.sort_by_key(|literal| std::cmp::Reverse(literal.len()));
    literals.dedup();
    let mut protected = text.to_owned();
    let mut replacements = Vec::new();
    for literal in literals {
        if literal.is_empty() || !protected.contains(literal) {
            continue;
        }
        let marker = format!("__DIAGNOSTIC_LITERAL_{}__", replacements.len());
        protected = protected.replace(literal, &marker);
        replacements.push((marker, literal));
    }
    let mut result = protected.split_whitespace().collect::<Vec<_>>().join(" ");
    for (marker, literal) in replacements.into_iter().rev() {
        result = result.replace(&marker, literal);
    }
    result
}

pub fn contains(text: &str, expected: &str, literals: &[&str]) -> bool {
    // A prose comparison must never disguise a split or rewritten known atom.
    for literal in literals {
        if !literal.is_empty() && expected.contains(literal) && !text.contains(literal) {
            return false;
        }
    }
    prose(text, literals).contains(&prose(expected, literals))
}

pub fn equivalent(actual: &str, expected: &str, literals: &[&str]) {
    for literal in literals {
        if !literal.is_empty() && expected.contains(literal) {
            assert_eq!(
                actual.matches(literal).count(),
                expected.matches(literal).count(),
                "literal changed or split: {literal:?}\nactual: {actual:?}"
            );
        }
    }
    assert_eq!(blocks(actual, literals), blocks(expected, literals));
}

pub fn blocks(text: &str, literals: &[&str]) -> String {
    text.trim_matches('\n')
        .split("\n\n")
        .map(|block| prose(block, literals))
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// At the same width only the headline's decorative prefix changes its budget.
/// Supporting rows (including opaque payloads and native usage) stay byte-exact.
pub fn same_width_modes(actual: &str, expected: &str, literals: &[&str]) {
    let (actual_headline, actual_supporting) = actual
        .trim_matches('\n')
        .split_once("\n\n")
        .expect("actual supporting blocks");
    let (expected_headline, expected_supporting) = expected
        .trim_matches('\n')
        .split_once("\n\n")
        .expect("expected supporting blocks");
    equivalent(actual_headline, expected_headline, literals);
    assert_eq!(actual_supporting, expected_supporting);
}

/// Test transcripts can contain a warning followed by an error. Normalize only
/// their known logical severity blocks; preserve every supporting byte.
pub fn headlines(text: &str, literals: &[&str]) -> String {
    let mut result = Vec::new();
    let mut headline = Vec::new();
    let mut collecting = false;
    for line in text.lines() {
        if line.starts_with("Error: ") || line.starts_with("Warning: ") {
            if !headline.is_empty() {
                result.push(prose(&headline.join("\n"), literals));
                headline.clear();
            }
            collecting = true;
        }
        if collecting && !line.is_empty() {
            headline.push(line);
        } else {
            if collecting {
                result.push(prose(&headline.join("\n"), literals));
                headline.clear();
                collecting = false;
            }
            result.push(line.to_owned());
        }
    }
    if !headline.is_empty() {
        result.push(prose(&headline.join("\n"), literals));
    }
    let mut result = result.join("\n");
    if text.ends_with('\n') {
        result.push('\n');
    }
    result
}
