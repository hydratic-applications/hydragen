//! Universal compact-status checks. Usage/help and operation state are separate
//! contracts: neither belongs on every error (or on successful no-op output).

pub fn assert_compact(text: &str) -> Vec<Vec<&str>> {
    assert_status(text, "✕ ", "Error: ")
}

#[allow(dead_code)]
pub fn assert_warning(text: &str) -> Vec<Vec<&str>> {
    assert_status(text, "▲ ", "Warning: ")
}

/// Opt-in check for a known authored labelled row occupying its own block.
/// Opaque parser/I/O fields and native usage are deliberately not reinterpreted.
#[allow(dead_code)]
pub fn assert_hanging_block(text: &str, label: &str) {
    let block = text
        .split("\n\n")
        .find(|block| {
            block.lines().next().is_some_and(|line| {
                line.trim_start().starts_with(&format!("{label} ")) || line.trim_start() == label
            })
        })
        .unwrap_or_else(|| panic!("missing known labelled block {label:?}: {text:?}"));
    let mut lines = block.lines();
    let first = lines.next().unwrap();
    let base = first.len() - first.trim_start().len();
    let column = base + console::measure_text_width(label) + 1;
    for continuation in lines {
        let indent = continuation.len() - continuation.trim_start().len();
        assert_eq!(
            indent, column,
            "labelled prose must hang beneath its value: {continuation:?}"
        );
    }
}

fn assert_status<'a>(text: &'a str, icon: &str, label: &str) -> Vec<Vec<&'a str>> {
    let text = text.strip_prefix('\n').unwrap_or(text);
    assert!(!text.starts_with('\n'), "repeated invocation gap: {text:?}");
    assert!(text.ends_with('\n'), "missing final newline: {text:?}");
    assert!(
        text.chars().all(|ch| !ch.is_control() || ch == '\n'),
        "unsafe compact text: {text:?}"
    );
    for ch in ['\u{2028}', '\u{2029}', '\u{202e}', '\u{2066}'] {
        assert!(!text.contains(ch), "unsafe compact text: {text:?}");
    }
    let lines = text.lines().collect::<Vec<_>>();
    let headline = lines[0].strip_prefix(icon).unwrap_or(lines[0]);
    let summary = headline
        .strip_prefix(label)
        .expect("one compact status headline");
    let headline_end = lines
        .iter()
        .position(|line| line.is_empty())
        .unwrap_or(lines.len());
    let final_summary_line = lines[headline_end - 1].trim_end();
    assert!(
        summary.chars().next().is_some_and(char::is_uppercase) || summary.starts_with('\''),
        "sentence-case summary: {text:?}"
    );
    assert!(
        final_summary_line.ends_with('.') && !final_summary_line.ends_with(".."),
        "summary punctuation: {text:?}"
    );
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.strip_prefix(icon).unwrap_or(line).starts_with(label))
            .count(),
        1,
        "one status headline, not occurrences within escaped data: {text:?}"
    );
    let mut blocks = vec![vec![lines[0]]];
    let mut after_blank = false;
    for (index, line) in lines.iter().enumerate().skip(1) {
        if line.is_empty() {
            assert!(!after_blank, "more than one blank line: {text:?}");
            after_blank = true;
            continue;
        }
        assert!(
            !line.chars().all(char::is_whitespace),
            "separator must be literally empty: {text:?}"
        );
        if index < headline_end {
            let prefix_width =
                console::measure_text_width(lines[0]) - console::measure_text_width(summary);
            assert!(
                line.starts_with(&" ".repeat(prefix_width)),
                "headline continuation must hang under its message: {line:?}"
            );
        }
        assert!(
            line.starts_with("  "),
            "two-space supporting indent: {line:?}"
        );
        if after_blank {
            blocks.push(Vec::new());
            after_blank = false;
        }
        blocks.last_mut().unwrap().push(line);
        for obsolete in [
            "tip:",
            "possible values:",
            "[possible values:",
            "[Possible values:",
            "Examples:",
        ] {
            assert!(
                !line.trim_start().starts_with(obsolete),
                "old label: {line:?}"
            );
        }
        for label in ["Tip:", "Usage:", "Example:", "Possible values:"] {
            if let Some(value) = line.trim_start().strip_prefix(label) {
                assert!(!value.trim().is_empty(), "empty placeholder: {line:?}");
            }
        }
    }
    assert!(!after_blank, "trailing blank block: {text:?}");
    assert_eq!(
        blocks[0].len(),
        headline_end,
        "logical summary must be its own block: {text:?}"
    );
    for block in &blocks[1..] {
        for (index, line) in block.iter().enumerate() {
            if line.trim_start().starts_with("Tip:") {
                assert_eq!(
                    index, 0,
                    "Tip must start a separate recovery block: {text:?}"
                );
                let base = line.len() - line.trim_start().len();
                for continuation in &block[index + 1..] {
                    assert!(
                        continuation.starts_with(&" ".repeat(base + "Tip: ".len())),
                        "recovery continuation must hang beneath its text: {continuation:?}"
                    );
                }
            }
        }
    }
    blocks
}

#[allow(dead_code)]
pub fn assert_verification(text: &str, failures: usize, labels: &[&str]) {
    let text = text.strip_prefix('\n').unwrap_or(text);
    let blocks = assert_compact(text);
    assert_eq!(text.matches("No files were changed.").count(), 1, "{text}");
    assert_eq!(
        blocks.last().unwrap().as_slice(),
        ["  No files were changed."]
    );
    for noise in [
        "source argument",
        "Could not add dependencies (",
        "Local paths resolve from",
        "Usage:",
        "Example:",
        "For more information,",
    ] {
        assert!(
            !text.contains(noise),
            "obsolete/unneeded wrapper {noise:?}: {text}"
        );
    }
    for line in text.lines() {
        assert!(
            !line
                .trim_start()
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_digit()),
            "outer ordinal: {line:?}"
        );
    }
    if failures == 1 {
        assert!(labels.is_empty());
        assert!(
            !text.contains("Dependency checks failed ("),
            "counted single failure: {text}"
        );
    } else {
        assert_eq!(labels.len(), failures);
        assert_eq!(
            blocks[0]
                .iter()
                .enumerate()
                .map(|(index, line)| {
                    if index == 0 {
                        line.strip_prefix("✕ ").unwrap_or(line)
                    } else {
                        line.trim_start()
                    }
                })
                .collect::<Vec<_>>()
                .join(" "),
            format!("Error: Dependency checks failed ({failures} errors).")
        );
        let group_blocks = blocks
            .iter()
            .filter(|block| {
                block[0].starts_with("  Source ")
                    || block[0] == "  Source"
                    || block[0].starts_with("  Existing dependency ")
                    || block[0] == "  Existing dependency"
                    || block[0] == "  Current layer"
            })
            .collect::<Vec<_>>();
        assert_eq!(
            group_blocks.len(),
            failures,
            "missing failure groups: {text}"
        );
        for (block, label) in group_blocks.iter().zip(labels) {
            let heading_lines = block
                .iter()
                .enumerate()
                .take_while(|(index, line)| {
                    *index == 0 || !line.starts_with("    ") || line.starts_with("     ")
                })
                .count();
            let heading = block[..heading_lines]
                .iter()
                .map(|line| line.trim())
                .collect::<Vec<_>>()
                .join(" ");
            assert_eq!(heading, *label, "group order/identity: {text}");
            assert!(block.len() > 1, "empty group: {text}");
            for line in &block[1..] {
                assert!(line.starts_with("    "), "group indent: {line:?}");
            }
        }
        // Context and correction now have their own blocks. They still belong
        // to the preceding source until another heading or report state begins.
        let mut in_group = false;
        for block in blocks.iter().skip(1) {
            let heading = block[0].starts_with("  Source ")
                || block[0] == "  Source"
                || block[0].starts_with("  Existing dependency ")
                || block[0] == "  Existing dependency"
                || block[0] == "  Current layer";
            if heading {
                in_group = true;
                continue;
            }
            if block[0] == "  No files were changed." {
                in_group = false;
            }
            if in_group {
                for line in block {
                    assert!(
                        line.starts_with("    "),
                        "source continuation escaped its group: {line:?}"
                    );
                }
            }
        }
    }
}
