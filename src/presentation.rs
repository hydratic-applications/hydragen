use std::ffi::OsStr;
use std::io::{self, IsTerminal};

use console::Style;
use hydragen::inline_list::Conjunction::And;

/// Compose an unstyled CLI label, escaping each raw leaf exactly once.
pub(crate) fn dependency_label(reference: &str, local_name: Option<&str>) -> String {
    use hydragen::diagnostic_text::display;
    let reference = display(reference);
    match local_name {
        Some(name) => format!("{reference} ({})", display(name)),
        None => reference.to_string(),
    }
}

pub(crate) fn declared_dependency_label(
    dependency: &hydragen::dependencies::DeclaredDependency,
) -> String {
    let local_name = match &dependency.source {
        hydragen::dependencies::DependencySource::Local { .. } => Some(dependency.name.as_str()),
        hydragen::dependencies::DependencySource::Published { .. } => None,
    };
    dependency_label(&dependency.reference, local_name)
}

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
                    .apply_to(declared_dependency_label(&source.dependency))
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

    pub(crate) fn diagnostic_prefix(self, severity: Severity) -> String {
        let symbol = if self.decorated {
            format!("{} ", severity.symbol())
        } else {
            String::new()
        };
        match severity.label() {
            Some(label) => format!("{symbol}{label}: "),
            None => symbol,
        }
    }

    /// The compositor supplies physical headline lines and an already-indented
    /// supporting body separately. No text is inspected to recover semantic roles.
    pub(crate) fn diagnostic_parts(
        self,
        severity: Severity,
        headline: &[String],
        supporting: &str,
    ) -> String {
        let prefix = self.diagnostic_prefix(severity);
        let continuation = " ".repeat(console::measure_text_width(&prefix));
        let mut output = headline
            .iter()
            .enumerate()
            .map(|(index, line)| {
                if line.is_empty() && index != 0 {
                    return String::new();
                }
                let text = format!("{}{line}", if index == 0 { &prefix } else { &continuation });
                if self.decorated {
                    severity.headline_style(self).apply_to(text).to_string()
                } else {
                    text
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        if !supporting.is_empty() {
            output.push_str("\n\n");
            output.push_str(supporting);
        }
        output
    }

    #[cfg(test)]
    pub fn remove_completion(self, plan: &hydragen::removal::RemovePlan) -> String {
        self.remove_completion_in(
            plan,
            &crate::diagnostic_paths::PathContext::selected(&plan.current().path),
        )
    }

    pub(crate) fn remove_completion_in(
        self,
        plan: &hydragen::removal::RemovePlan,
        paths: &crate::diagnostic_paths::PathContext,
    ) -> String {
        use hydragen::diagnostic_text::display;
        let labels: Vec<String> = plan
            .selected()
            .iter()
            .map(|entry| dependency_label(&entry.reference, entry.display_name.as_deref()))
            .collect();
        let destination = match plan.destination() {
            hydragen::removal::RemovalDestination::Name(name) => display(name).to_string(),
            hydragen::removal::RemovalDestination::LayerManifest(path) => {
                format!(
                    "layer manifest '{}'",
                    crate::diagnostic_paths::PathContext::selected(path)
                        .path(path, crate::diagnostic_paths::PathRole::FileSystem)
                )
            }
        };
        let green = self.style().green();
        let prefix = if self.decorated {
            "✓ Removed "
        } else {
            "Removed "
        };
        let mut output = if let [label] = labels.as_slice() {
            format!(
                "{}{}{}{}{}\n",
                green.apply_to(prefix),
                green.clone().bold().apply_to(label),
                green.apply_to(" from "),
                green.clone().bold().apply_to(destination),
                green.apply_to(".")
            )
        } else {
            let mut output = format!(
                "{}{}{}\n\n{}{}",
                green.apply_to(format!("{prefix}layers from ")),
                green.clone().bold().apply_to(destination),
                green.apply_to("."),
                crate::help::diagnostic_counted_label("Removed", labels.len(), self.decorated),
                crate::help::diagnostic_label(":", self.decorated)
            );
            for label in labels {
                output.push_str("\n  ");
                output.push_str(&label);
            }
            output.push('\n');
            output
        };
        if matches!(
            plan.destination(),
            hydragen::removal::RemovalDestination::LayerManifest(_)
        ) && let Some(root) = paths.base_context()
        {
            output.push_str(&format!(
                "\n  {} {}\n",
                crate::help::diagnostic_label("Layer root:", self.decorated),
                display(root.display()),
            ));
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
        let saved: Vec<_> = plan
            .requested_sources()
            .iter()
            .filter(|source| {
                answers
                    .entries()
                    .iter()
                    .any(|entry| entry.answer_key == source.answer_key)
            })
            .map(|source| {
                self.style()
                    .green()
                    .bold()
                    .apply_to(declared_dependency_label(&source.dependency))
                    .to_string()
            })
            .collect();
        let green = self.style().green();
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
            ([entry], []) => Some(("Added ", declared_dependency_label(entry), " to ")),
            ([], [entry]) => Some((
                "No changes needed: ",
                declared_dependency_label(entry),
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
                "\n\n{}",
                crate::help::diagnostic_counted_label(label, entries.len(), self.decorated)
            ));
            for entry in entries {
                output.push_str("\n  ");
                output.push_str(&declared_dependency_label(entry));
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
    fn dependency_labels_escape_raw_leaves_once_without_style_or_source_inference() {
        let reference = "./配置 with spaces\\literal\n\u{1b}[2J\u{202e}";
        let name = "name\t\u{85}";
        assert_eq!(
            dependency_label(reference, Some(name)),
            r"./配置 with spaces\literal\n\x1b[2J\u{202e} (name\t\u{85})"
        );
        assert_eq!(
            dependency_label(reference, None),
            r"./配置 with spaces\literal\n\x1b[2J\u{202e}"
        );
        let published = hydragen::dependencies::DeclaredDependency {
            name: "@scope/rules".into(),
            reference: "@scope/rules@1.2.3-beta.1+build.7".into(),
            source: hydragen::dependencies::DependencySource::Published {
                version: "1.2.3-beta.1+build.7".into(),
            },
            origin: hydragen::dependencies::SourceOrigin::Argument {
                index: 0,
                reference: "@scope/rules@1.2.3-beta.1+build.7".into(),
            },
        };
        assert_eq!(
            declared_dependency_label(&published),
            "@scope/rules@1.2.3-beta.1+build.7"
        );
    }

    #[test]
    fn removal_reference_labels_preserve_single_success_emphasis_and_plain_batch_rows() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("source")).unwrap();
        std::fs::write(
            root.path().join("source/layer.json"),
            r#"{"name":"rules","hydragen":"=0.0.1"}"#,
        )
        .unwrap();
        for batch in [false, true] {
            std::fs::write(
                root.path().join("layer.json"),
                r#"{"name":"app","hydragen":"=0.0.1","dependencies":["./source","pub@1.2.3"]}"#,
            )
            .unwrap();
            let requests = if batch {
                vec!["./source".into(), "pub@1.2.3".into()]
            } else {
                vec!["./source".into()]
            };
            let plan = hydragen::removal::prepare_remove(root.path(), &requests).unwrap();
            for decorated in [false, true] {
                let presentation = Presentation {
                    decorated,
                    basic: false,
                };
                let output = presentation.remove_completion(&plan);
                let prefix = if decorated { "✓ " } else { "" };
                if batch {
                    assert_eq!(
                        console::strip_ansi_codes(&output),
                        format!(
                            "{prefix}Removed layers from app.\n\nRemoved (2):\n  ./source (rules)\n  pub@1.2.3\n"
                        )
                    );
                    assert!(output.ends_with("\n  ./source (rules)\n  pub@1.2.3\n"));
                } else {
                    let green = presentation.style().green();
                    assert_eq!(
                        output,
                        format!(
                            "{}{}{}{}{}\n",
                            green.apply_to(format!("{prefix}Removed ")),
                            green.clone().bold().apply_to("./source (rules)"),
                            green.apply_to(" from "),
                            green.clone().bold().apply_to("app"),
                            green.apply_to(".")
                        )
                    );
                }
            }
        }
    }

    #[test]
    fn fallback_completion_context_is_neutral_typed_and_only_added_for_nested_unnamed_layers() {
        let root = tempfile::tempdir().unwrap();
        let nested = root.path().join("src");
        std::fs::create_dir(&nested).unwrap();
        for name in [serde_json::json!(false), serde_json::json!("app")] {
            let path = root.path().join("layer.json");
            std::fs::write(
                &path,
                serde_json::json!({
                    "name": name, "hydragen": concat!("=", env!("CARGO_PKG_VERSION")), "dependencies": ["./absent"]
                })
                .to_string(),
            )
            .unwrap();
            let plan =
                hydragen::removal::prepare_remove(root.path(), &["./absent".into()]).unwrap();
            for decorated in [false, true] {
                let presentation = Presentation {
                    decorated,
                    basic: false,
                };
                let paths = crate::diagnostic_paths::PathContext::new(
                    plan.current().path.parent(),
                    Some(&nested),
                );
                let output = presentation.remove_completion_in(&plan, &paths);
                let plain = console::strip_ansi_codes(&output);
                if name == false {
                    let shown_root = hydragen::diagnostic_text::display(
                        plan.current().path.parent().unwrap().display(),
                    )
                    .to_string();
                    let label = crate::help::diagnostic_label("Layer root:", decorated);
                    assert!(
                        output.contains(&format!("\n\n  {label} {shown_root}\n")),
                        "{output:?}"
                    );
                    assert_eq!(plain.matches("Layer root:").count(), 1);
                    assert!(plain.contains("from layer manifest 'layer.json'."));
                    crate::diagnostic_body::assert_neutral_supporting(&output);
                    assert!(
                        !presentation
                            .remove_completion(&plan)
                            .contains("Layer root:")
                    );
                } else {
                    assert!(!plain.contains("Layer root:"));
                    assert!(plain.ends_with("Removed ./absent from app.\n"));
                }
            }
        }
    }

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
            serde_json::json!({"name": "@example/app", "hydragen":concat!("=", env!("CARGO_PKG_VERSION")), "dependencies": existing}).to_string(),
        )
        .unwrap();
        for directory in ["rules", "tooling", "other"] {
            let path = root.path().join(directory);
            std::fs::create_dir(&path).unwrap();
            std::fs::write(
                path.join("layer.yaml"),
                format!("name: '@example/{directory}'\nhydragen: '=0.0.1'\n"),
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
    fn add_introductions_use_retained_deduplicated_labels_not_unrequested_layers() {
        for decorated in [false, true] {
            for (requested, expected) in [
                (
                    vec!["../rules", "../rules/./"],
                    "Add ../rules (@example/rules) to @example/app",
                ),
                (
                    vec!["../tooling", "../rules"],
                    "Add ../tooling (@example/tooling) and ../rules (@example/rules) to @example/app",
                ),
                (
                    vec!["../tooling", "../rules", "../other", "../tooling"],
                    "Add ../tooling (@example/tooling), ../rules (@example/rules), and ../other (@example/other) to @example/app",
                ),
            ] {
                let plan = add_plan(&["../other"], &requested);
                let introduction = presentation(decorated).add_introduction(&plan);
                assert_eq!(console::strip_ansi_codes(&introduction), expected);
                assert!(!introduction.contains("Hydragen"));
                if !requested.contains(&"../other") {
                    assert!(!introduction.contains("other"));
                }
            }
            let repeat = add_plan(&["../rules"], &["../rules"]);
            assert_eq!(
                console::strip_ansi_codes(&presentation(decorated).add_introduction(&repeat)),
                "Add ../rules (@example/rules) to @example/app"
            );
        }
    }

    #[test]
    fn single_add_results_use_retained_labels_and_effective_outcome_cardinality() {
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
                    let reference = if already_present {
                        "../rules"
                    } else {
                        requested[0]
                    };
                    let dependency = format!("{reference} (@example/rules)");
                    let expected = if already_present {
                        format!(
                            "No changes needed: {dependency} is already a dependency of @example/app.\n"
                        )
                    } else {
                        format!("Added {dependency} to @example/app.\n")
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
                    for name in [dependency.as_str(), "@example/app"] {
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
                vec![(
                    "Added",
                    vec!["../tooling (@example/tooling)", "../rules (@example/rules)"],
                )],
            ),
            (
                vec!["../rules", "../tooling", "../other"],
                vec!["../tooling", "../rules", "../tooling"],
                "No changes needed for ",
                vec![(
                    "Already present",
                    vec!["../tooling (@example/tooling)", "../rules (@example/rules)"],
                )],
            ),
            (
                vec!["../rules", "../other"],
                vec!["../tooling", "../rules"],
                "Dependencies updated for ",
                vec![
                    ("Added", vec!["../tooling (@example/tooling)"]),
                    ("Already present", vec!["../rules (@example/rules)"]),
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
                    "\n\n{}",
                    crate::help::diagnostic_counted_label(label, entries.len(), true)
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
                "No changes needed: ../rules (@example/rules) is already a dependency of @example/app.\n",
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
                r#"{"name":"rules","hydragen":"=0.0.1","questions":{"q":true}}"#,
            )
            .unwrap();
            std::fs::write(
                app.join("layer.json"),
                if repeat {
                    r#"{"name":"app","hydragen":"=0.0.1","dependencies":["../rules"]}"#
                } else {
                    r#"{"name":"app","hydragen":"=0.0.1"}"#
                },
            )
            .unwrap();
            let plan = hydragen::dependencies::prepare_add(&app, &["../rules".into()]).unwrap();
            let questions = hydragen::questions::prepare_questions(&plan).unwrap();
            let supplied = hydragen::questions::SuppliedAnswers::from_value(
                serde_json::json!({"../rules":{"q":"payload-not-in-completion"}}),
                None,
            )
            .unwrap();
            let answers = questions.complete(&supplied).unwrap();
            let expected = if repeat {
                "Saved answers for ../rules (rules) to app.\n"
            } else {
                "Added ../rules (rules) to app.\n"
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
                            .apply_to("../rules (rules)")
                            .to_string()
                    )
                );
            }
        }
    }

    #[test]
    fn references_added_omit_answer_summary_even_for_existing_sources_with_new_answers() {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        std::fs::create_dir(&app).unwrap();
        std::fs::write(
            app.join("layer.json"),
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["../rules"]}"#,
        )
        .unwrap();
        for name in ["rules", "tooling"] {
            let source = root.path().join(name);
            std::fs::create_dir(&source).unwrap();
            std::fs::write(
                source.join("layer.json"),
                serde_json::json!({
                    "name": name, "hydragen": concat!("=", env!("CARGO_PKG_VERSION")), "questions": {"q": true}
                })
                .to_string(),
            )
            .unwrap();
        }
        let plan =
            hydragen::dependencies::prepare_add(&app, &["../tooling".into(), "../rules".into()])
                .unwrap();
        let supplied = hydragen::questions::SuppliedAnswers::from_value(
            serde_json::json!({
                "../tooling": {"q": "private-tooling"},
                "../rules": {"q": "private-rules"}
            }),
            None,
        )
        .unwrap();
        let answers = hydragen::questions::prepare_questions(&plan)
            .unwrap()
            .complete(&supplied)
            .unwrap();
        assert_eq!(answers.changes(&plan).sources_with_new_answers, 2);
        for decorated in [false, true] {
            let presentation = presentation(decorated);
            let output = presentation.add_completion(
                &plan,
                &answers,
                crate::diagnostics::AddCompletionState::Updated,
            );
            assert_eq!(output, presentation.add_success(&plan));
            assert_eq!(
                console::strip_ansi_codes(&output),
                format!(
                    "{}Dependencies updated for app.\n\nAdded (1)\n  ../tooling (tooling)\n\nAlready present (1)\n  ../rules (rules)\n",
                    if decorated { "✓ " } else { "" },
                ),
            );
            assert!(!output.contains("Saved answers"));
            assert!(!output.contains("Answers saved"));
            assert!(!output.contains("private-"));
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
                    "name": destination, "hydragen":concat!("=", env!("CARGO_PKG_VERSION")),
                    "dependencies":["../rules","../tooling"]
                });
                if subset {
                    document["answers"] = serde_json::json!({
                        "../rules": {"q": "private-rules-answer", "r": false}
                    });
                }
                std::fs::write(app.join("layer.json"), document.to_string()).unwrap();
                for directory in ["rules", "tooling"] {
                    let source = root.path().join(directory);
                    std::fs::create_dir(&source).unwrap();
                    std::fs::write(
                        source.join("layer.json"),
                        serde_json::json!({
                            "name": name(directory), "hydragen":concat!("=", env!("CARGO_PKG_VERSION")),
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
                        "../rules": {"q": "private-rules-answer", "r": false},
                        "../tooling": {"q": "private-tooling-answer", "r": 0}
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
                    vec![format!("../tooling ({tooling})")]
                } else {
                    vec![
                        format!("../tooling ({tooling})"),
                        format!("../rules ({rules})"),
                    ]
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
                            And.join(&receiving)
                        )
                    );
                    assert!(!output.contains("private-"));
                    assert!(!output.contains("No changes needed"));
                    assert!(!output.contains("\x1b[34m"));
                    for name in receiving
                        .iter()
                        .map(String::as_str)
                        .chain([destination.as_str()])
                    {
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
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["../tooling","../rules","../ui"]}"#,
        ).unwrap();
        for name in ["tooling", "rules", "ui"] {
            let source = root.path().join(name);
            std::fs::create_dir(&source).unwrap();
            std::fs::write(
                source.join("layer.json"),
                serde_json::json!({
                    "name":name, "hydragen":concat!("=", env!("CARGO_PKG_VERSION")), "questions":{"q":true}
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
                "../tooling":{"q":false}, "../rules":{"q":0}, "../ui":{"q":null}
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
            "✓ Saved answers for ../tooling (tooling), ../rules (rules), and ../ui (ui) to app.\n"
        );
        let green = presentation(true).style().green();
        for separator in [", ", ", and "] {
            assert!(styled.contains(&green.apply_to(separator).to_string()));
            assert!(!styled.contains(&green.clone().bold().apply_to(separator).to_string()));
        }
        for name in [
            "../tooling (tooling)",
            "../rules (rules)",
            "../ui (ui)",
            "app",
        ] {
            assert!(styled.contains(&green.clone().bold().apply_to(name).to_string()));
        }
    }

    #[test]
    fn saved_result_labels_include_only_recorded_requested_sources_once_in_request_order() {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        std::fs::create_dir(&app).unwrap();
        std::fs::write(
            app.join("layer.json"),
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["../rules/./","../empty","../tools"],"answers":{"../rules/./":{"saved":false}}}"#,
        ).unwrap();
        for (directory, document) in [
            (
                "rules",
                serde_json::json!({"name":"design-system","hydragen":concat!("=", env!("CARGO_PKG_VERSION")),"questions":{"saved":true,"a":true,"b":true}}),
            ),
            (
                "empty",
                serde_json::json!({"name":"empty","hydragen":concat!("=", env!("CARGO_PKG_VERSION"))}),
            ),
            (
                "tools",
                serde_json::json!({"name":"tooling","hydragen":concat!("=", env!("CARGO_PKG_VERSION")),"questions":{"q":true}}),
            ),
        ] {
            let source = root.path().join(directory);
            std::fs::create_dir(&source).unwrap();
            std::fs::write(source.join("layer.json"), document.to_string()).unwrap();
        }
        let plan = hydragen::dependencies::prepare_add(
            &app,
            &[
                "../empty".into(),
                "../tools/.".into(),
                "../rules".into(),
                "../rules/./".into(),
            ],
        )
        .unwrap();
        let questions = hydragen::questions::prepare_questions(&plan).unwrap();
        let supplied = hydragen::questions::decode_inline_answers(
            r#"{"../rules/./":{"a":null,"b":0},"../tools":{"q":true}}"#,
        )
        .unwrap();
        let answers = questions.complete(&supplied).unwrap();
        assert_eq!(answers.answer_count(), 3);
        assert_eq!(answers.saved_layers(), vec!["tooling", "design-system"]);
        assert_eq!(answers.changes(&plan).sources_with_new_answers, 2);
        for decorated in [false, true] {
            let output = presentation(decorated).add_completion(
                &plan,
                &answers,
                crate::diagnostics::AddCompletionState::Updated,
            );
            assert_eq!(
                console::strip_ansi_codes(&output),
                format!(
                    "{}Saved answers for ../tools (tooling) and ../rules/./ (design-system) to app.\n",
                    if decorated { "✓ " } else { "" },
                ),
            );
            assert!(!output.contains("saved\":"));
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
        use crate::diagnostic_body::{Diagnostic, DiagnosticText};

        let mut diagnostic = Diagnostic::new(DiagnosticText::prose("No changes needed."));
        diagnostic.details.push(DiagnosticText::prose(
            "The requested layers were already present.",
        ));
        let plain = diagnostic.render_severity(presentation(false), Severity::Info);
        assert_eq!(
            plain,
            "No changes needed.\n\n  The requested layers were already present.\n"
        );
        let styled = diagnostic.render_severity(presentation(true), Severity::Info);
        assert_eq!(
            styled,
            format!(
                "{}\n\n  The requested layers were already present.\n",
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
        use crate::diagnostic_body::{Diagnostic, DiagnosticText};

        let mut diagnostic = Diagnostic::new(DiagnosticText::prose("Headline."));
        // Opaque values deliberately retain their trailing and leading spaces.
        // Block boundaries are supplied separately, not inferred from that text.
        diagnostic
            .details
            .push(DiagnosticText::literal("Recovery with trailing spaces  "));
        diagnostic
            .details
            .push(DiagnosticText::literal("  Group detail."));
        for (severity, label, icon) in [
            (Severity::Info, "", "ℹ "),
            (Severity::Warning, "Warning: ", "▲ "),
            (Severity::Error, "Error: ", "✕ "),
        ] {
            let plain = diagnostic.render_severity(presentation(false), severity);
            assert_eq!(
                plain,
                format!(
                    "{label}Headline.\n\n  Recovery with trailing spaces  \n\n    Group detail.\n"
                )
            );
            let styled = diagnostic.render_severity(presentation(true), severity);
            assert_eq!(console::strip_ansi_codes(&styled), format!("{icon}{plain}"));
            assert!(styled.lines().skip(1).all(|line| !line.contains('\x1b')));
            assert_eq!(plain.lines().filter(|line| line.is_empty()).count(), 2);
        }
    }

    #[test]
    fn statuses_share_wording_and_colour_only_the_headline() {
        use crate::diagnostic_body::{Diagnostic, DiagnosticText};

        let mut diagnostic = Diagnostic::new(DiagnosticText::prose("Headline"));
        diagnostic
            .details
            .push(DiagnosticText::prose("Recovery ").then_literal("/full/path"));
        for (severity, headline) in [
            (Severity::Success, "✓ Headline"),
            (Severity::Info, "ℹ Headline"),
            (Severity::Warning, "▲ Warning: Headline"),
            (Severity::Error, "✕ Error: Headline"),
        ] {
            let plain = diagnostic.render_severity(presentation(false), severity);
            let styled = diagnostic.render_severity(presentation(true), severity);
            assert!(!plain.contains('\x1b'));
            assert!(styled.starts_with('\x1b'));
            let style = match severity {
                Severity::Success => presentation(true).style().green(),
                Severity::Info => presentation(true).style().blue(),
                Severity::Warning => presentation(true).style().yellow(),
                Severity::Error => presentation(true).style().red(),
            };
            assert_eq!(
                styled,
                format!("{}\n\n  Recovery /full/path\n", style.apply_to(headline)),
            );
            assert_eq!(styled.lines().nth(2).unwrap(), "  Recovery /full/path");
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
            let named = presentation(true)
                .style()
                .bold()
                .apply_to(format.filename())
                .to_string();
            assert_eq!(
                presentation(true).success(format.filename()),
                presentation(true)
                    .style()
                    .green()
                    .apply_to(format!(
                        "✓ Layer initialised, layer manifest created at: {named}"
                    ))
                    .to_string(),
            );
        }
    }
}
