//! Bounded structural guard. It inspects maintained production source only;
//! behavioral/PTY tests prove actual roles, streams, state, and colour policy.
use std::fs;
use std::path::Path;

mod diagnostic_assert_support;
mod diagnostic_body_support;
mod diagnostic_style_support;

#[derive(Debug)]
struct Token {
    text: String,
    string: bool,
    offset: usize,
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
                offset: start - 1,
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
                offset: start,
            });
        } else {
            // ASCII punctuation is enough; skip an entire Unicode character.
            let ch = source[i..].chars().next().unwrap();
            result.push(Token {
                text: ch.to_string(),
                string: false,
                offset: i,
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

/// A finite construction guard, not Rust type checking or exhaustive dataflow.
/// Formatted prose currently interpolates only authored role/noun choices and
/// counts. External display payloads belong in literal runs, not whole-message
/// format strings. New authored interpolation forms need an explicit review.
fn formatted_prose_bypasses(source: &str) -> Vec<String> {
    let tokens = tokens(source);
    let mut failures = Vec::new();
    for (index, part) in tokens.iter().enumerate() {
        if part.string || !["prose", "then_prose"].contains(&part.text.as_str()) {
            continue;
        }
        let tail = &tokens[index + 1..];
        if tail.len() < 5
            || !tail[..4]
                .iter()
                .map(|t| t.text.as_str())
                .eq(["(", "format", "!", "("])
            || !tail[4].string
        {
            continue;
        }
        let format = &tail[4].text;
        let mut captures = Vec::new();
        let mut chars = format.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch != '{' {
                continue;
            }
            if chars.peek() == Some(&'{') {
                chars.next();
                continue;
            }
            let mut field = String::new();
            for ch in chars.by_ref() {
                if ch == '}' {
                    break;
                }
                field.push(ch);
            }
            let capture = field.split([':', '!']).next().unwrap();
            if !capture.is_empty() {
                captures.push(capture.to_owned());
            }
        }
        let captured_data = captures.iter().any(|name| {
            !["noun", "kind", "role", "minimum", "actual", "expected"].contains(&name.as_str())
        });
        let mut depth = 1;
        let mut arguments = Vec::new();
        for token in &tail[5..] {
            if !token.string {
                match token.text.as_str() {
                    "(" => depth += 1,
                    ")" => depth -= 1,
                    _ => {}
                }
            }
            if depth == 0 {
                break;
            }
            arguments.push(token);
        }
        let unknown_argument = arguments.iter().any(|token| {
            !token.string
                && token
                    .text
                    .chars()
                    .next()
                    .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_')
                && ![
                    "failure",
                    "errors",
                    "issues",
                    "len",
                    "value_verb",
                    "minimum",
                    "actual",
                    "expected",
                    "if",
                    "else",
                ]
                .contains(&token.text.as_str())
        });
        if captured_data || unknown_argument {
            failures.push(format.clone());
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
    let content = &body[open + 1..];
    let mut depth = 1;
    for token in tokens(content) {
        if !token.string {
            if token.text == "{" {
                depth += 1;
            }
            if token.text == "}" {
                depth -= 1;
            }
        }
        if depth == 0 {
            // Keep the original lexical boundaries. Reassembling token text
            // without separators merges `return super` into `returnsuper`,
            // and can manufacture comments from separate punctuation tokens.
            return content[..token.offset].to_owned();
        }
    }
    panic!("unterminated guarded function {name}");
}

fn boundary(source: &str, name: &str, required: &str) {
    let body = function(source, name);
    // Compare source tokens, not flattened spelling or a string payload that
    // happens to contain the desired call. Whitespace/comments are irrelevant;
    // a syntactically optional trailing argument comma is irrelevant too.
    let body_tokens = tokens(&body);
    let required_tokens = tokens(required);
    let call_tokens = |parts: &[Token]| {
        parts
            .iter()
            .enumerate()
            .filter_map(|(index, token)| {
                let trailing_comma = !token.string
                    && token.text == ","
                    && parts
                        .get(index + 1)
                        .is_some_and(|next| !next.string && next.text == ")");
                (!trailing_comma).then_some((token.text.clone(), token.string))
            })
            .collect::<Vec<_>>()
    };
    let actual = call_tokens(&body_tokens);
    let expected = call_tokens(&required_tokens);
    assert!(
        actual
            .windows(expected.len())
            .any(|window| window == expected.as_slice()),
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
                let source = source.replace("\r\n", "\n");
                let production = source.split("#[cfg(test)]\nmod tests").next().unwrap();
                assert_eq!(
                    prose_bypasses(production),
                    Vec::<String>::new(),
                    "{}",
                    path.display()
                );
                assert!(
                    formatted_prose_bypasses(production).is_empty(),
                    "formatted data lost its literal boundary in {}",
                    path.display()
                );
            }
        }
    }
    let diagnostics = fs::read_to_string(root.join("src/diagnostics.rs")).unwrap();
    boundary(&diagnostics, "render_error", ".render(presentation)");
    let operations = fs::read_to_string(root.join("src/diagnostics/operations.rs")).unwrap();
    boundary(
        &operations,
        "diagnostic_in",
        "super::badge_install::diagnostic_in(",
    );
    boundary(
        &operations,
        "diagnostic_in",
        "super::badges::diagnostic_in(",
    );
    boundary(&operations, "diagnostic_in", ".diagnostic_in(paths)");
    let badge_command = fs::read_to_string(root.join("src/badge_install_command.rs")).unwrap();
    boundary(
        &badge_command,
        "compact_cancellation",
        ".render(presentation)",
    );
    // Badge controls/snippets keep native rendering. Guard only their compact
    // diagnostic adapters, not unrelated native prompts or immutable snippets.
    for filename in [
        "src/badge_install_command.rs",
        "src/badge_install_execute.rs",
        "src/badge_init_command.rs",
        "src/interaction/badge_handoff.rs",
    ] {
        let source = fs::read_to_string(root.join(filename)).unwrap();
        let adapter = function(&source, "diagnostic_in");
        assert!(
            prose_bypasses(&adapter).is_empty(),
            "untyped badge diagnostic label in {filename}"
        );
        assert!(
            formatted_prose_bypasses(&adapter).is_empty(),
            "lost badge literal boundary in {filename}"
        );
        assert!(
            !adapter.contains(".body("),
            "flattened badge delivery in {filename}"
        );
    }
    boundary(&diagnostics, "report_observation", "report_observation_to(");
    boundary(&diagnostics, "report_observation_to", "report_warning_to(");
    boundary(&diagnostics, "report_warning", "report_warning_to(");
    boundary(
        &diagnostics,
        "report_warning_to",
        ".render_severity(presentation, Severity::Warning)",
    );
    for filename in [
        "src/usage_errors.rs",
        "src/diagnostics.rs",
        "src/diagnostic_paths.rs",
    ] {
        let source = fs::read_to_string(root.join(filename)).unwrap();
        let source = source.replace("\r\n", "\n");
        let production = source.split("#[cfg(test)]\nmod tests").next().unwrap();
        assert!(
            prose_bypasses(production).is_empty(),
            "untyped label in {filename}"
        );
        assert!(
            formatted_prose_bypasses(production).is_empty(),
            "formatted data in {filename}"
        );
    }
    let main = fs::read_to_string(root.join("src/main.rs")).unwrap();
    let removal = fs::read_to_string(root.join("src/diagnostics/removal.rs")).unwrap();
    boundary(&removal, "report_completed_in", "super::report_warning_to(");
    boundary(&removal, "diagnostic", "selection(");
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
    let body = fs::read_to_string(root.join("src/diagnostic_body.rs")).unwrap();
    // Row::render is a separate private method earlier in this file. Select
    // Diagnostic's implementation before checking its public delivery wrapper.
    let body = &body[body
        .find("impl Diagnostic {")
        .expect("Diagnostic implementation")..];
    boundary(
        body,
        "render",
        ".render_severity(presentation, Severity::Error)",
    );
    boundary(body, "render_severity", ".render_severity_at_width(");
    boundary(
        body,
        "render_severity_at_width",
        "presentation.diagnostic_parts(",
    );
}

#[test]
fn formatted_prose_guard_rejects_data_but_keeps_explicit_literals_and_authored_counts() {
    for source in [
        r#"Text::prose(format!("Could not read '{}'.", display(path)))"#,
        r#"Text::prose(format!("Could not read {path}."))"#,
        r#"text.then_prose(format!("Details: {}", value))"#,
        r#"Text::prose(format!("{}", model.body()))"#,
    ] {
        assert!(!formatted_prose_bypasses(source).is_empty(), "{source}");
    }
    for source in [
        r#"Text::prose("Could not read '").then_literal(display(path).to_string()).then_prose("'.")"#,
        r#"Text::literal(format!("{}: {}", display(path), display(cause)))"#,
        r#"Text::prose(format!("Failed ({} errors).", failure.errors.len()))"#,
        r#"Text::prose(format!("Invalid {kind} reference '")).then_literal(display(reference))"#,
        r#"native_prompt(format!("Name: {}", display(value))); Text::prose("Adjacent prose.")"#,
    ] {
        assert!(formatted_prose_bypasses(source).is_empty(), "{source}");
    }
    let adjacent = r#"native_prompt("Name:"); Text::prose(format!("Failed for {path}."));"#;
    assert!(!formatted_prose_bypasses(adjacent).is_empty());
    boundary(
        "fn render() { self.render_severity(\n presentation,\n /* role */ Severity::Error,\n ); }",
        "render",
        ".render_severity(presentation, Severity::Error)",
    );
    assert!(
        std::panic::catch_unwind(|| {
            boundary(
                r#"fn render() { native(".render_severity(presentation, Severity::Error)"); }"#,
                "render",
                ".render_severity(presentation, Severity::Error)",
            );
        })
        .is_err()
    );
    for source in [
        "fn render_severity_at_width() { presentation.diagnostic_parts(); model.body(); }",
        "fn render_severity_at_width() { presentation.diagnostic(model.body()); }",
    ] {
        assert!(
            std::panic::catch_unwind(|| boundary(
                source,
                "render_severity_at_width",
                "presentation.diagnostic_parts("
            ))
            .is_err()
        );
    }
}

#[test]
fn returned_badge_adapter_boundaries_keep_lexical_separation_and_reject_mutants() {
    let source = r#"
        fn diagnostic(error: &Error) {
            unrelated();
        }
        fn diagnostic_in(error: &Error, paths: &PathContext) {
            // A comment brace must not end this function: }
            if explicit {
                return super::badge_install::diagnostic_in(error, paths,);
            }
            if offline {
                return super::badges::diagnostic_in(error, paths);
            }
            return error.diagnostic_in(paths);
        }
        fn unrelated_after() { model.body(); }
    "#;
    let extracted = function(source, "diagnostic_in");
    assert!(extracted.contains("return super::badge_install::diagnostic_in"));
    assert!(!extracted.contains("unrelated_after"));
    assert!(!extracted.contains("model.body()"));
    for required in [
        "super::badge_install::diagnostic_in(",
        "super::badges::diagnostic_in(",
        ".diagnostic_in(paths)",
    ] {
        boundary(source, "diagnostic_in", required);
    }

    for mutant in [
        // A string/comment cannot stand in for the actual typed adapter call.
        r#"fn diagnostic_in() { native("super::badge_install::diagnostic_in("); }"#,
        "fn diagnostic_in() { /* super::badge_install::diagnostic_in( */ native(); }",
        // A real call in a neighbouring function cannot satisfy this boundary.
        "fn diagnostic() { return super::badge_install::diagnostic_in(error, paths); } fn diagnostic_in() { native(); }",
        "fn diagnostic_in() { return super::badge_install::diagnostic(error, paths); }",
        // Even with the required call present, flattening remains forbidden.
        "fn diagnostic_in() { return super::badge_install::diagnostic_in(error, paths).body(); }",
        "fn diagnostic_in() { let model = super::badge_install::diagnostic_in(error, paths); return model . /* opaque comment */ body (); }",
        "fn diagnostic_in() { let model = super::badge_install::diagnostic_in(error, paths); return presentation.diagnostic(model); }",
    ] {
        assert!(
            std::panic::catch_unwind(|| boundary(
                mutant,
                "diagnostic_in",
                "super::badge_install::diagnostic_in("
            ))
            .is_err(),
            "badge adapter mutant bypassed structured-delivery guard: {mutant}"
        );
    }
}

#[test]
fn synthetic_new_labels_fail_but_narrow_opaque_and_native_boundaries_do_not_mask_neighbors() {
    for source in [
        r#"model.details.push(format!("New context: {}", display(value)));"#,
        r#"model.details.insert(0, "Future field: data".into());"#,
        r#"model.details.row(Row::Prose("Unexpected location: data".into()));"#,
        r#"model.details.push(Text::prose("New context: data"));"#,
        r#"model.details.push(Text::literal("New context: data"));"#,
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
    let headline = style
        .clone()
        .red()
        .apply_to("✕ Error: Ambiguous selection.")
        .to_string();
    let good = format!("{headline}\n\n{row}\n");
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
        let bad = format!("{headline}\n\n{bad_row}\n");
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

#[test]
fn logical_headline_roles_require_every_continuation_without_allowing_severity_in_body() {
    let style = console::Style::new().force_styling(true).red();
    let first = style.apply_to("✕ Error: A known action and").to_string();
    let continuation = style.apply_to("         its known reason.").to_string();
    let tip = diagnostic_style_support::authored_label("Tip:");
    let good = format!("{first}\n{continuation}\n\n  {tip} Take the useful next\n       action.\n");
    diagnostic_style_support::assert_compact_roles(&good, true);
    diagnostic_body_support::assert_compact(&console::strip_ansi_codes(&good));
    diagnostic_body_support::assert_hanging_block(&console::strip_ansi_codes(&good), "Tip:");
    for bad in [
        good.replace(&continuation, "         its known reason."),
        good.replace(
            "       action.",
            &style.apply_to("       action.").to_string(),
        ),
        good.replace(&tip, "Tip:"),
    ] {
        assert!(
            std::panic::catch_unwind(|| {
                diagnostic_style_support::assert_compact_roles(&bad, true);
            })
            .is_err(),
            "{bad:?}"
        );
    }
    let continuation = format!("{}explanation.", " ".repeat(25));
    let field = format!(
        "Error: A problem.\n\n  Retained answer group: 'key': an authored\n{continuation}\n"
    );
    diagnostic_body_support::assert_hanging_block(&field, "Retained answer group:");
    let flat = field.replace(&continuation, "  explanation.");
    assert!(
        std::panic::catch_unwind(|| {
            diagnostic_body_support::assert_hanging_block(&flat, "Retained answer group:");
        })
        .is_err()
    );
}

#[test]
fn authored_comparisons_do_not_hide_changes_inside_spaced_or_escaped_literal_atoms() {
    let literal = r"配置 layer with spaces\n\x1b[31m";
    let expected = format!("Could not remove '{literal}': it is not a dependency.");
    let wrapped = format!("Could not remove\n  '{literal}': it is not\n  a dependency.");
    diagnostic_assert_support::equivalent(&wrapped, &expected, &[literal]);
    for bad in [
        wrapped.replace("layer with", "layer\n  with"),
        wrapped.replace("with spaces", "with  spaces"),
        wrapped.replace(r"\x1b", r"\\x1b"),
    ] {
        assert!(!diagnostic_assert_support::contains(
            &bad,
            &expected,
            &[literal]
        ));
        assert!(
            std::panic::catch_unwind(|| {
                diagnostic_assert_support::equivalent(&bad, &expected, &[literal]);
            })
            .is_err()
        );
    }
    let styled = "Error: A known\n       problem.\n\n  Details: opaque  spacing\n";
    let plain = "Error: A known problem.\n\n  Details: opaque  spacing\n";
    diagnostic_assert_support::same_width_modes(styled, plain, &["opaque  spacing"]);
    let changed_payload = plain.replace("opaque  spacing", "opaque spacing");
    assert!(
        std::panic::catch_unwind(|| {
            diagnostic_assert_support::same_width_modes(styled, &changed_payload, &[]);
        })
        .is_err()
    );
}

#[test]
fn quoted_whitespace_atom_is_distinct_from_hanging_indent_and_cannot_change() {
    let atom = "'   '";
    let expected = "Error: Could not suggest a layer name from directory name '   ': no letters.";
    let wrapped =
        "Error: Could not suggest a layer name\n       from directory name '   ': no letters.";
    diagnostic_assert_support::equivalent(wrapped, expected, &[atom]);
    for replacement in ["'  '", "'    '", "'\n   '", "   "] {
        let bad = wrapped.replace(atom, replacement);
        assert!(!diagnostic_assert_support::contains(
            &bad,
            expected,
            &[atom]
        ));
        assert!(
            std::panic::catch_unwind(|| {
                diagnostic_assert_support::equivalent(&bad, expected, &[atom]);
            })
            .is_err()
        );
    }
}
