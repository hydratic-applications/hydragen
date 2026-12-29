//! Bounded structural guard. It inspects maintained production source only;
//! behavioral/PTY tests prove actual roles, streams, state, and colour policy.
use std::fs;
use std::path::Path;

mod diagnostic_style_support;

#[derive(Debug)]
struct Token {
    text: String,
    string: bool,
}

// Only tokens needed for sink detection: comments and whitespace cannot hide an
// adjacent application label. String contents are never scanned as source code.
fn tokens(source: &str) -> Vec<Token> {
    assert!(source.len() <= 1_000_000, "guard source bound exceeded");
    let bytes = source.as_bytes();
    let mut result = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_whitespace() {
            i += 1;
        } else if bytes[i..].starts_with(b"//") {
            i += bytes[i..]
                .iter()
                .position(|b| *b == b'\n')
                .unwrap_or(bytes.len() - i);
        } else if bytes[i..].starts_with(b"/*") {
            i += 2;
            let mut depth = 1;
            while depth > 0 && i < bytes.len() {
                if bytes[i..].starts_with(b"/*") {
                    depth += 1;
                    i += 2;
                } else if bytes[i..].starts_with(b"*/") {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
        } else if bytes[i] == b'"' {
            let start = i + 1;
            i += 1;
            while i < bytes.len() && bytes[i] != b'"' {
                i += if bytes[i] == b'\\' { 2 } else { 1 };
            }
            result.push(Token {
                text: source[start..i.min(bytes.len())].to_owned(),
                string: true,
            });
            i += 1;
        } else if bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            result.push(Token {
                text: source[start..i].to_owned(),
                string: false,
            });
        } else {
            // ASCII punctuation is enough; skip an entire Unicode character.
            let ch = source[i..].chars().next().unwrap();
            result.push(Token {
                text: ch.to_string(),
                string: false,
            });
            i += ch.len_utf8();
        }
    }
    result
}

fn authored_label(text: &str) -> bool {
    // A new label spelling is caught without an English whitelist. Colons in
    // ordinary prose, URI values and opaque display(...) leaves are not banned.
    text.split("\\n").any(|line| {
        let line = line.trim_start();
        let Some((prefix, _)) = line.split_once(':') else {
            return false;
        };
        !prefix.is_empty()
            && prefix.len() <= 80
            && prefix.as_bytes()[0].is_ascii_uppercase()
            && prefix
                .bytes()
                .all(|b| b.is_ascii_alphabetic() || b" -/".contains(&b))
    })
}

fn prose_bypasses(source: &str) -> Vec<String> {
    let tokens = tokens(source);
    let mut failures = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if !token.string || !authored_label(&token.text) {
            continue;
        }
        // Find the nearest enclosing call, including format!(...) inside the
        // prose sink. Stop at statement boundaries, not entire exempt files.
        let start = index.saturating_sub(24);
        let context = &tokens[start..index];
        let boundary = context
            .iter()
            .rposition(|t| t.text == ";")
            .map_or(0, |i| i + 1);
        let context = &context[boundary..];
        let prose_sink = context.iter().any(|t| t.text == "Prose")
            || context.windows(2).any(|pair| {
                pair[0].text == "." && ["push", "insert"].contains(&pair[1].text.as_str())
            })
            || context.windows(3).any(|parts| {
                ["write", "writeln", "eprint", "eprintln", "print", "println"]
                    .contains(&parts[0].text.as_str())
                    && parts[1].text == "!"
                    && parts[2].text == "("
            });
        // Raw external payloads are allowed only through the explicit display
        // constructor's argument, not for other labels in the same statement.
        let escaped_payload = context
            .windows(2)
            .rev()
            .find(|pair| pair[1].text == "(")
            .is_some_and(|pair| pair[0].text == "display");
        // A Row::field label remains typed even when the completed row is
        // appended to a temporary vector. Exempt only that constructor argument,
        // not adjacent strings in the same statement or a surrounding push.
        let typed_field_label = context.len() >= 5
            && context[context.len() - 5..]
                .iter()
                .map(|t| t.text.as_str())
                .eq(["Row", ":", ":", "field", "("]);
        if prose_sink && !escaped_payload && !typed_field_label {
            failures.push(token.text.clone());
        }
    }
    failures
}

fn function(source: &str, name: &str) -> String {
    let marker = format!("fn {name}(");
    let start = source
        .find(&marker)
        .unwrap_or_else(|| panic!("missing delivery boundary {name}"));
    let body = &source[start..];
    let open = body.find('{').unwrap();
    let mut depth = 1;
    let mut result = String::new();
    for token in tokens(&body[open + 1..]) {
        if !token.string {
            if token.text == "{" {
                depth += 1;
            }
            if token.text == "}" {
                depth -= 1;
            }
        }
        if depth == 0 {
            break;
        }
        if token.string {
            result.push('"');
            result.push_str(&token.text);
            result.push('"');
        } else {
            result.push_str(&token.text);
        }
    }
    assert_eq!(depth, 0, "unterminated guarded function {name}");
    result
}

fn boundary(source: &str, name: &str, required: &str) {
    let body = function(source, name);
    let required_compact = required.split_whitespace().collect::<String>();
    assert!(
        body.contains(&required_compact),
        "{name} must retain structured delivery through {required}"
    );
    let tokens = tokens(&body);
    assert!(
        !tokens.windows(3).any(|t| t[0].text == "."
            && ["body", "diagnostic"].contains(&t[1].text.as_str())
            && t[2].text == "("),
        "{name} flattened semantic roles before delivery"
    );
}

#[test]
fn new_prose_labels_and_plain_body_delivery_cannot_bypass_shared_composition() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for directory in ["src/diagnostics", "src/usage_errors"] {
        let entries = fs::read_dir(root.join(directory))
            .unwrap()
            .collect::<Vec<_>>();
        assert!(
            entries.len() < 128,
            "audit new modules before expanding guard bound"
        );
        for entry in entries {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "rs") {
                let source = fs::read_to_string(&path).unwrap();
                let production = source.split("#[cfg(test)]\nmod tests").next().unwrap();
                assert_eq!(
                    prose_bypasses(production),
                    Vec::<String>::new(),
                    "{}",
                    path.display()
                );
            }
        }
    }
    let diagnostics = fs::read_to_string(root.join("src/diagnostics.rs")).unwrap();
    boundary(&diagnostics, "render_error", ".render(presentation)");
    boundary(&diagnostics, "report_observation", "report_observation_to(");
    boundary(&diagnostics, "report_observation_to", "report_warning_to(");
    boundary(&diagnostics, "report_warning", "report_warning_to(");
    boundary(
        &diagnostics,
        "report_warning_to",
        ".render_severity(presentation, Severity::Warning)",
    );
    for filename in ["src/usage_errors.rs", "src/diagnostics.rs"] {
        let source = fs::read_to_string(root.join(filename)).unwrap();
        let production = source.split("#[cfg(test)]\nmod tests").next().unwrap();
        assert!(
            prose_bypasses(production).is_empty(),
            "untyped label in {filename}"
        );
    }
    let main = fs::read_to_string(root.join("src/main.rs")).unwrap();
    let removal = fs::read_to_string(root.join("src/diagnostics/removal.rs")).unwrap();
    boundary(&removal, "report_completed_in", "super::report_warning_to(");
    boundary(&removal, "diagnostic", "task_first(");
    boundary(
        &main,
        "run_remove_delivering",
        "diagnostics::removal::report_completed_in(",
    );
    boundary(&main, "main", "diagnostics::render_error(");
    assert!(
        prose_bypasses(&function(&main, "main")).is_empty(),
        "command-local label bypasses main's shared delivery"
    );
    let usage = fs::read_to_string(root.join("src/usage_errors.rs")).unwrap();
    boundary(&usage, "render", ".render(presentation)");
}

#[test]
fn synthetic_new_labels_fail_but_narrow_opaque_and_native_boundaries_do_not_mask_neighbors() {
    for source in [
        r#"model.details.push(format!("New context: {}", display(value)));"#,
        r#"model.details.insert(0, "Future field: data".into());"#,
        r#"model.details.row(Row::Prose("Unexpected location: data".into()));"#,
        r#"write!(stderr, "New destination: {}", path);"#,
        r#"native_prompt("Name:"); model.details.push("Adjacent field: data".into());"#,
        r#"model.details.field("Details:", display("Tip: opaque")); model.details.push("Adjacent field: data".into());"#,
    ] {
        assert!(
            !prose_bypasses(source).is_empty(),
            "synthetic bypass escaped guard: {source}"
        );
    }
    for source in [
        r#"model.details.field("New context:", display(value));"#,
        r#"model.details.field("Details:", display("Tip: opaque"));"#,
        r#"native_prompt("Name:");"#,
        r#"model.details.push("Paths are relative to '/work'.".into());"#,
        r#"model.details.field("Conflicting source:", heading.plain());"#,
        r#"rows.push(Row::field("New context:", display(value)));"#,
    ] {
        assert!(
            prose_bypasses(source).is_empty(),
            "narrow exception rejected: {source}"
        );
    }
    let bypass = "fn report_warning() { warning.render_severity(presentation); warning.body(); }";
    assert!(
        std::panic::catch_unwind(|| boundary(bypass, "report_warning", ".render_severity("))
            .is_err()
    );
}

#[test]
fn role_assertions_require_labels_without_permitting_ansi_in_opaque_values() {
    let style = console::Style::new().force_styling(true);
    let label = diagnostic_style_support::authored_label("Details:");
    assert_eq!(label, "\x1b[1m\x1b[36mDetails:\x1b[0m");
    let header = style
        .clone()
        .red()
        .apply_to("✕ Error: A problem occurred.")
        .to_string();
    let value = r"Tip: 配置\literal\nCause:\x1b[2J";
    let good = format!("{header}\n\n  {label} {value}\n");
    diagnostic_style_support::assert_compact_roles(&good, true);
    for bad in [
        good.replace(&label, "Details:"),
        format!("{header}\n\n  Details: payload {label}\n"),
        format!(
            "{header}\n\n  Field: payload {}\n",
            diagnostic_style_support::authored_label("Field:")
        ),
        good.replace(value, &style.clone().cyan().apply_to(value).to_string()),
        good.replace(value, &style.clone().bold().apply_to(value).to_string()),
    ] {
        assert!(
            std::panic::catch_unwind(|| diagnostic_style_support::assert_compact_roles(&bad, true))
                .is_err(),
            "role assertion broadly allowed supporting ANSI or omitted role: {bad:?}"
        );
    }
}

#[test]
fn numbered_roles_anchor_the_normal_number_delimiter_and_unstyled_value() {
    let style = console::Style::new().force_styling(true);
    let label = diagnostic_style_support::authored_label("Matching declaration");
    let delimiter = diagnostic_style_support::authored_label(":");
    let row = format!("  {label} 3{delimiter} '../rules'.");
    let good = format!("Error: Ambiguous selection.\n\n{row}\n");
    diagnostic_style_support::assert_compact_roles(&good, true);
    for bad_row in [
        format!("  Matching declaration 3: payload {label} 3{delimiter} '../rules'."),
        format!(
            "  {label} {}{delimiter} '../rules'.",
            style.clone().bold().apply_to(3)
        ),
        format!(
            "  {label} 3{delimiter} {}.",
            style.clone().cyan().apply_to("'../rules'")
        ),
        format!("  {label} 3: payload 3{delimiter} '../rules'."),
    ] {
        let bad = format!("Error: Ambiguous selection.\n\n{bad_row}\n");
        assert!(
            std::panic::catch_unwind(|| diagnostic_style_support::assert_compact_roles(&bad, true))
                .is_err(),
            "numbered role accepted misplaced styles: {bad:?}"
        );
    }
}

#[test]
fn plain_mode_rejects_ansi_before_severity_and_syntax_branches() {
    let style = console::Style::new().force_styling(true);
    for bad in [
        format!(
            "{}\n",
            style.clone().red().apply_to("✕ Error: A problem occurred.")
        ),
        format!(
            "Error: Invalid input.\n\n  {} hydragen add\n",
            diagnostic_style_support::authored_label("Usage:")
        ),
        format!(
            "Error: Invalid input.\n\n  Usage: {}\n",
            style.clone().bold().apply_to("hydragen add")
        ),
        format!(
            "Error: Invalid input.\n\n  Usage: hydragen add\n  {} hydragen add ../rules\n",
            diagnostic_style_support::authored_label("Example:")
        ),
    ] {
        assert!(
            std::panic::catch_unwind(|| diagnostic_style_support::assert_compact_roles(
                &bad, false
            ))
            .is_err(),
            "plain-mode branch allowed ANSI: {bad:?}"
        );
    }
}
