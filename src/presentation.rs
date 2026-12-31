use std::ffi::OsStr;
use std::io::{self, IsTerminal};

use console::Style;
use hydragen::inline_list::Conjunction::And;

/// One invocation's first output attempt, shared explicitly with guided delivery.
/// This is independent of colour and never writes until a caller has output.
#[derive(Clone, Debug)]
pub struct InvocationOutput {
    opening_gap: bool,
    attempted: std::rc::Rc<std::cell::Cell<bool>>,
}

impl InvocationOutput {
    pub fn new(opening_gap: bool) -> Self {
        Self {
            opening_gap,
            attempted: Default::default(),
        }
    }

    pub fn detect() -> Self {
        Self::select(
            [
                io::stdin().is_terminal(),
                io::stdout().is_terminal(),
                io::stderr().is_terminal(),
            ],
            std::env::var_os("CI").as_deref(),
        )
    }

    fn select(terminals: [bool; 3], ci: Option<&OsStr>) -> Self {
        Self::new(terminals.into_iter().all(|terminal| terminal) && !ci_enabled(ci))
    }

    pub fn begin(&self, output: &mut impl io::Write) -> io::Result<()> {
        // Claim before writing: partial/failed prefix delivery must not prefix a
        // fallback on another stream again.
        if !self.attempted.replace(true) && self.opening_gap {
            output.write_all(b"\n")?;
        }
        Ok(())
    }
}

pub fn ci_enabled(value: Option<&OsStr>) -> bool {
    value.is_some_and(|value| {
        let value = value.to_string_lossy();
        !value.is_empty() && value != "0" && !value.eq_ignore_ascii_case("false")
    })
}

#[derive(Clone, Copy, Debug)]
pub struct Presentation {
    pub decorated: bool,
    pub basic: bool,
}

impl Presentation {
    pub fn detect() -> Self {
        Self::select(
            [
                io::stdin().is_terminal(),
                io::stdout().is_terminal(),
                io::stderr().is_terminal(),
            ],
            std::env::var_os("CI").as_deref(),
            std::env::var_os("TERM").as_deref(),
            std::env::var_os("NO_COLOR").as_deref(),
            std::env::var_os("CLICOLOR").as_deref(),
        )
    }

    fn select(
        terminals: [bool; 3],
        ci: Option<&OsStr>,
        term: Option<&OsStr>,
        no_color: Option<&OsStr>,
        clicolor: Option<&OsStr>,
    ) -> Self {
        let basic = term == Some(OsStr::new("dumb"));
        let disabled =
            no_color.is_some_and(|value| !value.is_empty()) || clicolor == Some(OsStr::new("0"));
        Self {
            decorated: terminals.into_iter().all(|terminal| terminal)
                && !ci_enabled(ci)
                && !basic
                && !disabled,
            basic,
        }
    }

    pub fn configure(self) {
        // Some cliclack defaults use stdout styles even though prompts use stderr.
        // Explicit decisions also prevent force variables bypassing our stream gate.
        console::set_colors_enabled(self.decorated);
        console::set_colors_enabled_stderr(self.decorated);
    }

    pub fn style(self) -> Style {
        Style::new().force_styling(self.decorated)
    }

    pub fn add_introduction(self, plan: &hydragen::dependencies::AddPlan) -> String {
        let names: Vec<_> = plan
            .requested_sources()
            .iter()
            .map(|source| {
                self.style()
                    .bold()
                    .apply_to(hydragen::diagnostic_text::display(&source.dependency.name))
                    .to_string()
            })
            .collect();
        format!(
            "Add {} to {}",
            And.join(&names),
            self.style()
                .bold()
                .apply_to(hydragen::diagnostic_text::display(
                    &plan.current().metadata.name
                ))
        )
    }

    pub fn success(self, filename: &str) -> String {
        let message = format!(
            "Layer initialised, layer manifest created at: {}",
            self.style().bold().apply_to(filename)
        );
        if self.decorated {
            self.style()
                .green()
                .apply_to(format!("✓ {message}"))
                .to_string()
        } else {
            message
        }
    }

    pub fn diagnostic(self, severity: Severity, message: &str) -> String {
        let mut lines = message.lines();
        let summary = lines.next().unwrap_or("");
        let headline = match severity.label() {
            Some(label) => format!("{label}: {summary}"),
            None => summary.to_owned(),
        };
        let mut output = if self.decorated {
            severity
                .headline_style(self)
                .apply_to(format!("{} {headline}", severity.symbol()))
                .to_string()
        } else {
            headline
        };
        for line in lines {
            output.push('\n');
            if !line.is_empty() {
                output.push_str("  ");
            }
            output.push_str(line);
        }
        output
    }

    /// Completion reflects committed bytes separately from semantic additions.
    pub fn add_completion(
        self,
        plan: &hydragen::dependencies::AddPlan,
        answers: &hydragen::questions::AnswerAdditions,
        state: crate::diagnostics::AddCompletionState,
    ) -> String {
        use hydragen::questions::ChangeKind;
        let changes = answers.changes(plan);
        if state == crate::diagnostics::AddCompletionState::Updated
            && changes.kind == ChangeKind::Unchanged
        {
            let green = self.style().green();
            return format!(
                "{}{}{}\n",
                green.apply_to(if self.decorated {
                    "✓ Formatted layer manifest for "
                } else {
                    "Formatted layer manifest for "
                }),
                green.clone().bold().apply_to(&plan.current().metadata.name),
                green.apply_to(".")
            );
        }
        if changes.kind != ChangeKind::AnswersOnly {
            return self.add_success(plan);
        }
        let destination = &plan.current().metadata.name;
        let green = self.style().green();
        let saved = answers
            .saved_layers()
            .into_iter()
            .map(|name| green.clone().bold().apply_to(name).to_string())
            .collect::<Vec<_>>();
        let saved = And.join_with(&saved, |text| green.apply_to(text).to_string());
        format!(
            "{}{}{}{}{}\n",
            green.apply_to(if self.decorated {
                "✓ Saved answers for "
            } else {
                "Saved answers for "
            }),
            saved,
            green.apply_to(" to "),
            green.clone().bold().apply_to(destination),
            green.apply_to(".")
        )
    }

    pub fn add_success(self, plan: &hydragen::dependencies::AddPlan) -> String {
        let name = &plan.current().metadata.name;
        let (symbol, headline_style) = if plan.is_noop() {
            (Severity::Info.symbol(), Severity::Info.headline_style(self))
        } else {
            ("✓", self.style().green())
        };
        let single = match (plan.added(), plan.already_present()) {
            ([entry], []) => Some(("Added ", &entry.name, " to ")),
            ([], [entry]) => Some((
                "No changes needed: ",
                &entry.name,
                " is already a dependency of ",
            )),
            _ => None,
        };
        if let Some((prefix, dependency, relation)) = single {
            let text = headline_style;
            let names = text.clone().bold();
            let prefix = if self.decorated {
                format!("{symbol} {prefix}")
            } else {
                prefix.to_owned()
            };
            return format!(
                "{}{}{}{}{}\n",
                text.apply_to(prefix),
                names.apply_to(dependency),
                text.apply_to(relation),
                names.apply_to(name),
                text.apply_to(".")
            );
        }
        let headline = if plan.is_noop() {
            format!("No changes needed for {name}.")
        } else {
            format!("Dependencies updated for {name}.")
        };
        let mut output = if self.decorated {
            let prefix = if plan.is_noop() {
                "No changes needed for "
            } else {
                "Dependencies updated for "
            };
            format!(
                "{}{}{}",
                headline_style.apply_to(format!("{symbol} {prefix}")),
                headline_style.clone().bold().apply_to(name),
                headline_style.apply_to(".")
            )
        } else {
            headline
        };
        for (label, entries) in [
            ("Added", plan.added()),
            ("Already present", plan.already_present()),
        ] {
            if entries.is_empty() {
                continue;
            }
            output.push_str(&format!(
                "\n\n{} {}",
                self.style().bold().apply_to(label),
                self.style().dim().apply_to(format!("({})", entries.len()))
            ));
            for entry in entries {
                output.push_str("\n  ");
                output.push_str(&entry.name);
            }
        }
        output.push('\n');
        output
    }
}

#[derive(Clone, Copy)]
pub enum Severity {
    Success,
    Info,
    Warning,
    Error,
}

impl Severity {
    fn label(self) -> Option<&'static str> {
        match self {
            Self::Info | Self::Success => None,
            Self::Warning => Some("Warning"),
            Self::Error => Some("Error"),
        }
    }

    fn headline_style(self, presentation: Presentation) -> Style {
        match self {
            Self::Success => presentation.style().green(),
            Self::Info => presentation.style().blue(),
            Self::Warning => presentation.style().yellow(),
            Self::Error => presentation.style().red(),
        }
    }

    fn symbol(self) -> &'static str {
        match self {
            Self::Success => "✓",
            Self::Info => "ℹ",
            Self::Warning => "▲",
            Self::Error => "✕",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invocation_gap_is_once_across_streams_and_claimed_before_any_failed_attempt() {
        for gap in [false, true] {
            for first_stderr in [false, true] {
                let invocation = InvocationOutput::new(gap);
                let mut stdout = Vec::new();
                let mut stderr = Vec::new();
                // Creating/copying presentation or a guided delivery handle is silent.
                let guided = invocation.clone();
                assert!(stdout.is_empty() && stderr.is_empty());
                let (first, second) = if first_stderr {
                    (&mut stderr, &mut stdout)
                } else {
                    (&mut stdout, &mut stderr)
                };
                invocation.begin(first).unwrap();
                std::io::Write::write_all(first, b"first\n").unwrap();
                guided.begin(second).unwrap();
                std::io::Write::write_all(second, b"second\n").unwrap();
                assert_eq!(
                    first,
                    if gap {
                        b"\nfirst\n".as_slice()
                    } else {
                        b"first\n".as_slice()
                    }
                );
                assert_eq!(second, b"second\n");
            }
        }
        struct Fail;
        impl io::Write for Fail {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::ErrorKind::BrokenPipe.into())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let invocation = InvocationOutput::new(true);
        assert!(invocation.begin(&mut Fail).is_err());
        let mut fallback = Vec::new();
        invocation.begin(&mut fallback).unwrap();
        assert!(
            fallback.is_empty(),
            "failed prefix must not restart on fallback"
        );
    }

    #[test]
    fn spacing_gate_covers_every_redirect_mask_and_ci_value_without_colour_inputs() {
        for mask in 0..8 {
            for (ci, enabled) in [
                (None, false),
                (Some(""), false),
                (Some("0"), false),
                (Some("FaLsE"), false),
                (Some("true"), true),
                (Some("1"), true),
            ] {
                let invocation = InvocationOutput::select(
                    [mask & 1 != 0, mask & 2 != 0, mask & 4 != 0],
                    ci.map(OsStr::new),
                );
                let mut first = Vec::new();
                invocation.begin(&mut first).unwrap();
                assert_eq!(
                    first,
                    if mask == 7 && !enabled {
                        b"\n".as_slice()
                    } else {
                        b"".as_slice()
                    }
                );
            }
        }
    }

    fn presentation(decorated: bool) -> Presentation {
        Presentation {
            decorated,
            basic: false,
        }
    }

    fn add_plan(existing: &[&str], requested: &[&str]) -> hydragen::dependencies::AddPlan {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app-directory");
        std::fs::create_dir(&app).unwrap();
        std::fs::write(
            app.join("layer.json"),
            serde_json::json!({"name": "@example/app", "hydragen":"=0.1.0", "dependencies": existing}).to_string(),
        )
        .unwrap();
        for directory in ["rules", "tooling", "other"] {
            let path = root.path().join(directory);
            std::fs::create_dir(&path).unwrap();
            std::fs::write(
                path.join("layer.yaml"),
                format!("name: '@example/{directory}'\nhydragen: '=0.1.0'\n"),
            )
            .unwrap();
        }
        hydragen::dependencies::prepare_add(
            &app,
            &requested
                .iter()
                .map(|value| (*value).into())
                .collect::<Vec<_>>(),
        )
        .unwrap()
    }

    #[test]
    fn add_introductions_use_verified_deduplicated_requests_not_paths_or_unrequested_layers() {
        for decorated in [false, true] {
            for (requested, expected) in [
                (
                    vec!["../rules", "../rules/./"],
                    "Add @example/rules to @example/app",
                ),
                (
                    vec!["../tooling", "../rules"],
                    "Add @example/tooling and @example/rules to @example/app",
                ),
                (
                    vec!["../tooling", "../rules", "../other", "../tooling"],
                    "Add @example/tooling, @example/rules, and @example/other to @example/app",
                ),
            ] {
                let plan = add_plan(&["../other"], &requested);
                let introduction = presentation(decorated).add_introduction(&plan);
                assert_eq!(console::strip_ansi_codes(&introduction), expected);
                assert!(!introduction.contains("Hydragen"));
                assert!(!introduction.contains("../"));
                if !requested.contains(&"../other") {
                    assert!(!introduction.contains("other"));
                }
            }
            let repeat = add_plan(&["../rules"], &["../rules"]);
            assert_eq!(
                console::strip_ansi_codes(&presentation(decorated).add_introduction(&repeat)),
                "Add @example/rules to @example/app"
            );
        }
    }

    #[test]
    fn single_add_results_use_verified_names_and_effective_outcome_cardinality() {
        for existing in [&[][..], &["../other"][..]] {
            for requested in [
                vec!["../rules"],
                vec!["../rules", "../rules"],
                vec!["../rules/./", "../rules"],
            ] {
                for already_present in [false, true] {
                    let mut existing = existing.to_vec();
                    if already_present {
                        existing.push("../rules");
                    }
                    let plan = add_plan(&existing, &requested);
                    let expected = if already_present {
                        "No changes needed: @example/rules is already a dependency of @example/app.\n"
                    } else {
                        "Added @example/rules to @example/app.\n"
                    };
                    assert_eq!(presentation(false).add_success(&plan), expected);
                    let styled = presentation(true).add_success(&plan);
                    let symbol = if already_present { "ℹ" } else { "✓" };
                    assert_eq!(
                        console::strip_ansi_codes(&styled),
                        format!("{symbol} {expected}")
                    );
                    let names = if already_present {
                        presentation(true).style().blue().bold()
                    } else {
                        presentation(true).style().green().bold()
                    };
                    for name in ["@example/rules", "@example/app"] {
                        assert!(
                            styled.contains(&names.apply_to(name).to_string()),
                            "{styled:?}"
                        );
                    }
                    assert_eq!(styled.lines().count(), 1);
                    assert!(styled.ends_with('\n'));
                }
            }
        }
    }

    #[test]
    fn multiple_mixed_and_internal_empty_add_results_keep_wording_and_group_layout() {
        let style = presentation(true).style();
        for (existing, requested, headline, groups) in [
            (
                vec![],
                vec!["../tooling", "../rules", "../tooling"],
                "Dependencies updated for ",
                vec![("Added", vec!["@example/tooling", "@example/rules"])],
            ),
            (
                vec!["../rules", "../tooling", "../other"],
                vec!["../tooling", "../rules", "../tooling"],
                "No changes needed for ",
                vec![(
                    "Already present",
                    vec!["@example/tooling", "@example/rules"],
                )],
            ),
            (
                vec!["../rules", "../other"],
                vec!["../tooling", "../rules"],
                "Dependencies updated for ",
                vec![
                    ("Added", vec!["@example/tooling"]),
                    ("Already present", vec!["@example/rules"]),
                ],
            ),
            (vec![], vec![], "No changes needed for ", vec![]),
        ] {
            let plan = add_plan(&existing, &requested);
            let mut plain = format!("{headline}@example/app.");
            let (symbol, headline_style) = if plan.is_noop() {
                ("ℹ", style.clone().blue())
            } else {
                ("✓", style.clone().green())
            };
            let mut styled = format!(
                "{}{}{}",
                headline_style.apply_to(format!("{symbol} {headline}")),
                headline_style.clone().bold().apply_to("@example/app"),
                headline_style.apply_to(".")
            );
            for (label, entries) in groups {
                let count = format!("({})", entries.len());
                plain.push_str(&format!("\n\n{label} {count}"));
                styled.push_str(&format!(
                    "\n\n{} {}",
                    style.clone().bold().apply_to(label),
                    style.clone().dim().apply_to(count)
                ));
                for name in entries {
                    plain.push_str(&format!("\n  {name}"));
                    styled.push_str(&format!("\n  {name}"));
                }
            }
            plain.push('\n');
            styled.push('\n');
            assert_eq!(presentation(false).add_success(&plan), plain);
            assert_eq!(presentation(true).add_success(&plan), styled);
        }
    }

    #[test]
    fn actual_write_state_distinguishes_formatting_from_semantically_identical_noop() {
        use crate::diagnostics::AddCompletionState;
        let plan = add_plan(&["../rules"], &["../rules", "../rules/./"]);
        let questions = hydragen::questions::prepare_questions(&plan).unwrap();
        let answers = questions
            .complete(&hydragen::questions::SuppliedAnswers::empty())
            .unwrap();
        assert_eq!(
            answers.changes(&plan).kind,
            hydragen::questions::ChangeKind::Unchanged
        );
        for (state, expected, symbol) in [
            (
                AddCompletionState::Updated,
                "Formatted layer manifest for @example/app.\n",
                "✓",
            ),
            (
                AddCompletionState::Unchanged,
                "No changes needed: @example/rules is already a dependency of @example/app.\n",
                "ℹ",
            ),
        ] {
            assert_eq!(
                presentation(false).add_completion(&plan, &answers, state),
                expected
            );
            let styled = presentation(true).add_completion(&plan, &answers, state);
            assert_eq!(
                console::strip_ansi_codes(&styled),
                format!("{symbol} {expected}")
            );
            let style = presentation(true).style();
            let style = match state {
                AddCompletionState::Updated => style.green(),
                AddCompletionState::Unchanged => style.blue(),
            };
            assert!(styled.contains(&style.bold().apply_to("@example/app").to_string()));
        }
    }

    #[test]
    fn answer_only_and_combined_completions_are_green_without_exposing_payloads() {
        for repeat in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let app = root.path().join("app");
            let rules = root.path().join("rules");
            std::fs::create_dir(&app).unwrap();
            std::fs::create_dir(&rules).unwrap();
            std::fs::write(
                rules.join("layer.json"),
                r#"{"name":"rules","hydragen":"=0.1.0","questions":{"q":true}}"#,
            )
            .unwrap();
            std::fs::write(
                app.join("layer.json"),
                if repeat {
                    r#"{"name":"app","hydragen":"=0.1.0","dependencies":["../rules"]}"#
                } else {
                    r#"{"name":"app","hydragen":"=0.1.0"}"#
                },
            )
            .unwrap();
            let plan = hydragen::dependencies::prepare_add(&app, &["../rules".into()]).unwrap();
            let questions = hydragen::questions::prepare_questions(&plan).unwrap();
            let supplied = hydragen::questions::SuppliedAnswers::from_value(
                serde_json::json!({"rules":{"q":"payload-not-in-completion"}}),
                None,
            )
            .unwrap();
            let answers = questions.complete(&supplied).unwrap();
            let expected = if repeat {
                "Saved answers for rules to app.\n"
            } else {
                "Added rules to app.\n"
            };
            assert_eq!(
                presentation(false).add_completion(
                    &plan,
                    &answers,
                    crate::diagnostics::AddCompletionState::Updated,
                ),
                expected
            );
            let styled = presentation(true).add_completion(
                &plan,
                &answers,
                crate::diagnostics::AddCompletionState::Updated,
            );
            assert_eq!(console::strip_ansi_codes(&styled), format!("✓ {expected}"));
            assert!(!styled.contains("\x1b[34m"));
            assert!(!styled.contains("payload"));
            assert!(
                styled.contains(
                    &presentation(true)
                        .style()
                        .green()
                        .bold()
                        .apply_to("app")
                        .to_string()
                )
            );
            if repeat {
                assert!(
                    styled.contains(
                        &presentation(true)
                            .style()
                            .green()
                            .bold()
                            .apply_to("rules")
                            .to_string()
                    )
                );
            }
        }
    }

    #[test]
    fn answer_only_completion_names_only_receiving_layers_in_deduplicated_request_order() {
        for scoped in [false, true] {
            for subset in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let app = root.path().join("app");
                let name = |name: &str| {
                    if scoped {
                        format!("@example/{name}")
                    } else {
                        name.to_owned()
                    }
                };
                let destination = name("app");
                let rules = name("rules");
                let tooling = name("tooling");
                std::fs::create_dir(&app).unwrap();
                let mut document = serde_json::json!({
                    "name": destination, "hydragen":"=0.1.0",
                    "dependencies":["../rules","../tooling"]
                });
                if subset {
                    document["answers"] = serde_json::json!({
                        (rules.clone()): {"q": "private-rules-answer", "r": false}
                    });
                }
                std::fs::write(app.join("layer.json"), document.to_string()).unwrap();
                for directory in ["rules", "tooling"] {
                    let source = root.path().join(directory);
                    std::fs::create_dir(&source).unwrap();
                    std::fs::write(
                        source.join("layer.json"),
                        serde_json::json!({
                            "name": name(directory), "hydragen":"=0.1.0",
                            "questions": {"q": true, "r": true}
                        })
                        .to_string(),
                    )
                    .unwrap();
                }
                let plan = hydragen::dependencies::prepare_add(
                    &app,
                    &[
                        "../tooling".into(),
                        "../rules".into(),
                        "../tooling/./".into(),
                    ],
                )
                .unwrap();
                let questions = hydragen::questions::prepare_questions(&plan).unwrap();
                let supplied = hydragen::questions::SuppliedAnswers::from_value(
                    serde_json::json!({
                        (rules.clone()): {"q": "private-rules-answer", "r": false},
                        (tooling.clone()): {"q": "private-tooling-answer", "r": 0}
                    }),
                    None,
                )
                .unwrap();
                let answers = questions.complete(&supplied).unwrap();
                assert_eq!(
                    answers.changes(&plan).kind,
                    hydragen::questions::ChangeKind::AnswersOnly
                );
                let receiving = if subset {
                    vec![tooling.as_str()]
                } else {
                    vec![tooling.as_str(), rules.as_str()]
                };
                for decorated in [false, true] {
                    let presentation = presentation(decorated);
                    let output = presentation.add_completion(
                        &plan,
                        &answers,
                        crate::diagnostics::AddCompletionState::Updated,
                    );
                    assert_eq!(
                        console::strip_ansi_codes(&output),
                        format!(
                            "{}Saved answers for {} to {destination}.\n",
                            if decorated { "✓ " } else { "" },
                            if subset {
                                tooling.clone()
                            } else {
                                format!("{tooling} and {rules}")
                            }
                        )
                    );
                    assert!(!output.contains("private-"));
                    assert!(!output.contains("No changes needed"));
                    assert!(!output.contains("\x1b[34m"));
                    for name in receiving.iter().copied().chain([destination.as_str()]) {
                        assert!(
                            output.contains(
                                &presentation
                                    .style()
                                    .green()
                                    .bold()
                                    .apply_to(name)
                                    .to_string()
                            )
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn answer_list_punctuation_has_status_colour_without_name_emphasis() {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        std::fs::create_dir(&app).unwrap();
        std::fs::write(
            app.join("layer.json"),
            r#"{"name":"app","hydragen":"=0.1.0","dependencies":["../tooling","../rules","../ui"]}"#,
        ).unwrap();
        for name in ["tooling", "rules", "ui"] {
            let source = root.path().join(name);
            std::fs::create_dir(&source).unwrap();
            std::fs::write(
                source.join("layer.json"),
                serde_json::json!({
                    "name":name, "hydragen":"=0.1.0", "questions":{"q":true}
                })
                .to_string(),
            )
            .unwrap();
        }
        let plan = hydragen::dependencies::prepare_add(
            &app,
            &["../tooling".into(), "../rules".into(), "../ui".into()],
        )
        .unwrap();
        let supplied = hydragen::questions::SuppliedAnswers::from_value(
            serde_json::json!({
                "tooling":{"q":false}, "rules":{"q":0}, "ui":{"q":null}
            }),
            None,
        )
        .unwrap();
        let answers = hydragen::questions::prepare_questions(&plan)
            .unwrap()
            .complete(&supplied)
            .unwrap();
        let styled = presentation(true).add_completion(
            &plan,
            &answers,
            crate::diagnostics::AddCompletionState::Updated,
        );
        assert_eq!(
            console::strip_ansi_codes(&styled),
            "✓ Saved answers for tooling, rules, and ui to app.\n"
        );
        let green = presentation(true).style().green();
        for separator in [", ", ", and "] {
            assert!(styled.contains(&green.apply_to(separator).to_string()));
            assert!(!styled.contains(&green.clone().bold().apply_to(separator).to_string()));
        }
        for name in ["tooling", "rules", "ui", "app"] {
            assert!(styled.contains(&green.clone().bold().apply_to(name).to_string()));
        }
    }

    #[test]
    fn decoration_requires_every_terminal_and_respects_explicit_disables() {
        for mask in 0..8 {
            for (ci, ci_on) in [
                (None, false),
                (Some(""), false),
                (Some("FaLsE"), false),
                (Some("0"), false),
                (Some("1"), true),
            ] {
                for term in [None, Some("xterm-256color"), Some("dumb")] {
                    for no_color in [None, Some(""), Some("1")] {
                        for clicolor in [None, Some("0"), Some("1")] {
                            // Force is deliberately not an input: it cannot bypass a gate.
                            let policy = Presentation::select(
                                [mask & 1 != 0, mask & 2 != 0, mask & 4 != 0],
                                ci.map(OsStr::new),
                                term.map(OsStr::new),
                                no_color.map(OsStr::new),
                                clicolor.map(OsStr::new),
                            );
                            assert_eq!(
                                policy.decorated,
                                mask == 7
                                    && !ci_on
                                    && term != Some("dumb")
                                    && no_color != Some("1")
                                    && clicolor != Some("0")
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn shared_info_has_no_label_and_only_colours_the_headline() {
        let message = "No changes needed.\nThe requested layers were already present.";
        let plain = presentation(false).diagnostic(Severity::Info, message);
        assert_eq!(
            plain,
            "No changes needed.\n  The requested layers were already present."
        );
        let styled = presentation(true).diagnostic(Severity::Info, message);
        assert_eq!(
            styled,
            format!(
                "{}\n  The requested layers were already present.",
                presentation(true)
                    .style()
                    .blue()
                    .apply_to("ℹ No changes needed.")
            )
        );
        assert_eq!(console::strip_ansi_codes(&styled), format!("ℹ {plain}"));
        assert!(!styled.contains("Info:"));
        assert!(!styled.contains('✓'));
    }

    #[test]
    fn diagnostic_block_separators_are_empty_without_trimming_supporting_text() {
        let message = "Headline.\n\nRecovery with trailing spaces  \n\n  Group detail.";
        for (severity, label, icon) in [
            (Severity::Info, "", "ℹ "),
            (Severity::Warning, "Warning: ", "▲ "),
            (Severity::Error, "Error: ", "✕ "),
        ] {
            let plain = presentation(false).diagnostic(severity, message);
            assert_eq!(
                plain,
                format!(
                    "{label}Headline.\n\n  Recovery with trailing spaces  \n\n    Group detail."
                )
            );
            let styled = presentation(true).diagnostic(severity, message);
            assert_eq!(console::strip_ansi_codes(&styled), format!("{icon}{plain}"));
            assert!(styled.lines().skip(1).all(|line| !line.contains('\x1b')));
            assert_eq!(plain.lines().filter(|line| line.is_empty()).count(), 2);
        }
    }

    #[test]
    fn statuses_share_wording_and_colour_only_the_headline() {
        for severity in [Severity::Info, Severity::Warning, Severity::Error] {
            let plain = presentation(false).diagnostic(severity, "Headline\nRecovery /full/path");
            let styled = presentation(true).diagnostic(severity, "Headline\nRecovery /full/path");
            assert!(!plain.contains('\x1b'));
            assert!(styled.starts_with('\x1b'));
            assert_eq!(styled.lines().nth(1).unwrap(), "  Recovery /full/path");
            assert!(console::strip_ansi_codes(&styled).ends_with(&plain));
        }
        for format in hydragen::LayerManifestFormat::ALL {
            let plain = presentation(false).success(format.filename());
            assert_eq!(
                plain,
                format!(
                    "Layer initialised, layer manifest created at: {}",
                    format.filename()
                )
            );
            assert_eq!(
                console::strip_ansi_codes(&presentation(true).success(format.filename())),
                format!("✓ {plain}")
            );
        }
    }
}
