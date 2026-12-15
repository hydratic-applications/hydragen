use std::ffi::OsStr;
use std::io::{self, IsTerminal};

use console::Style;

// The blank braille cells, including the two-cell visible inset, are intentional.
const MOTIF: [&str; 8] = [
    "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀",
    "⠀⠀⢠⣶⣿⣿⣶⡄⠀⠀⠀⠀⠀⠀⠀⠀",
    "⠀⠀⣿⣿⡁⠈⠻⣿⠀⠀⠀⠀⠀⠀⠀⠀",
    "⠀⠀⠘⠿⣿⣦⢀⣴⣄⠀⠀⠀⠀⠀⠀⠀",
    "⠀⠀⠀⠀⠀⠀⠀⠙⠟⠁⠻⣿⣶⡄⠀⠀",
    "⠀⠀⠀⠀⠀⠀⠀⠀⣿⣦⡀⢈⣿⣿⠀⠀",
    "⠀⠀⠀⠀⠀⠀⠀⠀⠘⠿⣿⣿⠿⠃⠀⠀",
    "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀",
];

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

    pub fn init_header(self, width: Option<usize>, version: &str) -> String {
        self.header(width, version, "INIT", "Initialise a layer")
    }

    pub fn add_header(self, width: Option<usize>, version: &str) -> String {
        self.header(width, version, "ADD", "Answer layer questions")
    }

    fn header(
        self,
        width: Option<usize>,
        version: &str,
        operation: &str,
        description: &str,
    ) -> String {
        let identity = format!(
            "{}  {}",
            self.style().bold().apply_to("Hydragen"),
            self.style().dim().apply_to(format!("v{version}"))
        );
        let operation = self.style().cyan().bold().apply_to(operation).to_string();
        let text = [identity, operation, description.to_owned()];
        let needed = 17
            + text
                .iter()
                .map(|line| console::measure_text_width(line))
                .max()
                .unwrap_or(0);
        if self.basic || width.is_none_or(|width| width < needed) {
            return format!("{}\n\n{}\n{}\n", text[0], text[1], text[2]);
        }
        let mut header = String::new();
        for (row, motif) in MOTIF.iter().enumerate() {
            header.push_str(&self.style().cyan().apply_to(motif).to_string());
            if let Some(line) = match row {
                2 => Some(&text[0]),
                4 => Some(&text[1]),
                5 => Some(&text[2]),
                _ => None,
            } {
                header.push(' ');
                header.push_str(line);
            }
            header.push('\n');
        }
        header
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

    /// A successfully completed add can have a neutral, informational no-op result.
    pub fn add_completion(
        self,
        plan: &hydragen::dependencies::AddPlan,
        answers: &hydragen::questions::AnswerAdditions,
    ) -> String {
        use hydragen::questions::ChangeKind;
        let changes = answers.changes(plan);
        if changes.new_answers == 0 {
            return self.add_success(plan);
        }
        let destination = &plan.current().metadata.name;
        let saved = answers.saved_layers();
        let green = self.style().green();
        if changes.kind == ChangeKind::AnswersOnly && plan.requested_sources().len() == 1 {
            return format!(
                "{}{}{}{}{}\n",
                green.apply_to(if self.decorated {
                    "✓ Saved answers for "
                } else {
                    "Saved answers for "
                }),
                green.clone().bold().apply_to(saved[0]),
                green.apply_to(" in "),
                green.clone().bold().apply_to(destination),
                green.apply_to(".")
            );
        }
        let mut output = if changes.kind == ChangeKind::AnswersOnly {
            let prefix = if self.decorated {
                "✓ Dependencies updated for "
            } else {
                "Dependencies updated for "
            };
            let mut output = format!(
                "{}{}{}",
                green.apply_to(prefix),
                green.clone().bold().apply_to(destination),
                green.apply_to(".")
            );
            let names: Vec<_> = plan
                .already_present()
                .iter()
                .map(|entry| entry.name.as_str())
                .collect();
            self.add_group(&mut output, "Already present", &names);
            output
        } else {
            // Actual dependency additions already use the green legacy layout.
            self.add_success(plan).trim_end_matches('\n').to_owned()
        };
        self.add_group(&mut output, "Answers saved", &saved);
        output.push('\n');
        output
    }

    fn add_group(self, output: &mut String, label: &str, names: &[&str]) {
        if names.is_empty() {
            return;
        }
        output.push_str(&format!(
            "\n\n{} {}",
            self.style().bold().apply_to(label),
            self.style().dim().apply_to(format!("({})", names.len()))
        ));
        for name in names {
            output.push_str("\n  ");
            output.push_str(name);
        }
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
    Info,
    Warning,
    Error,
}

impl Severity {
    fn label(self) -> Option<&'static str> {
        match self {
            Self::Info => None,
            Self::Warning => Some("Warning"),
            Self::Error => Some("Error"),
        }
    }

    fn headline_style(self, presentation: Presentation) -> Style {
        match self {
            Self::Info => presentation.style().blue(),
            Self::Warning => presentation.style().yellow(),
            Self::Error => presentation.style().red(),
        }
    }

    fn symbol(self) -> &'static str {
        match self {
            Self::Info => "ℹ",
            Self::Warning => "▲",
            Self::Error => "✕",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            serde_json::json!({"name": "@example/app", "dependencies": existing}).to_string(),
        )
        .unwrap();
        for directory in ["rules", "tooling", "other"] {
            let path = root.path().join(directory);
            std::fs::create_dir(&path).unwrap();
            std::fs::write(
                path.join("layer.yaml"),
                format!("name: '@example/{directory}'\n"),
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
    fn answer_only_and_combined_completions_are_green_without_exposing_payloads() {
        for repeat in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let app = root.path().join("app");
            let rules = root.path().join("rules");
            std::fs::create_dir(&app).unwrap();
            std::fs::create_dir(&rules).unwrap();
            std::fs::write(
                rules.join("layer.json"),
                r#"{"name":"rules","questions":{"q":true}}"#,
            )
            .unwrap();
            std::fs::write(
                app.join("layer.json"),
                if repeat {
                    r#"{"name":"app","dependencies":["../rules"]}"#
                } else {
                    r#"{"name":"app"}"#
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
                "Saved answers for rules in app.\n"
            } else {
                "Added rules to app.\n\nAnswers saved (1)\n  rules\n"
            };
            assert_eq!(
                presentation(false).add_completion(&plan, &answers),
                expected
            );
            let styled = presentation(true).add_completion(&plan, &answers);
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
    fn motif_and_text_preserve_the_selected_grid() {
        assert!(MOTIF.iter().all(|row| row.chars().count() == 16));
        let header = presentation(false).init_header(Some(80), "12.34.56");
        let rows = header.lines().collect::<Vec<_>>();
        assert_eq!(rows.len(), 8);
        for (index, row) in rows.iter().enumerate() {
            assert!(row.starts_with(MOTIF[index]));
        }
        assert_eq!(rows[2], format!("{} Hydragen  v12.34.56", MOTIF[2]));
        assert_eq!(rows[4], format!("{} INIT", MOTIF[4]));
        assert_eq!(rows[5], format!("{} Initialise a layer", MOTIF[5]));
    }

    #[test]
    fn guided_add_header_reuses_identity_without_init_wording_at_normal_and_narrow_widths() {
        for width in [Some(40), Some(80), None] {
            let header = presentation(false).add_header(width, "1.2.3");
            assert_eq!(header.matches("Hydragen").count(), 1);
            assert!(header.contains("ADD"));
            assert!(header.contains("Answer layer questions"));
            assert!(!header.contains("INIT"));
            assert!(!header.contains("Initialise"));
        }
    }

    #[test]
    fn motif_preserves_visible_bounds_and_rotational_symmetry() {
        let offsets = [
            (0, 0),
            (0, 1),
            (0, 2),
            (1, 0),
            (1, 1),
            (1, 2),
            (0, 3),
            (1, 3),
        ];
        let mut dots = Vec::new();
        for (row, cells) in MOTIF.iter().enumerate() {
            for (column, cell) in cells.chars().enumerate() {
                let bits = cell as u32 - 0x2800;
                for (bit, (x, y)) in offsets.iter().enumerate() {
                    if bits & (1 << bit) != 0 {
                        dots.push((column * 2 + x, row * 4 + y));
                    }
                }
            }
        }
        assert_eq!(dots.iter().map(|(x, _)| *x).min(), Some(4));
        assert_eq!(dots.iter().map(|(x, _)| *x).max(), Some(27));
        assert_eq!(dots.iter().map(|(_, y)| *y).min(), Some(4));
        assert_eq!(dots.iter().map(|(_, y)| *y).max(), Some(27));
        for (x, y) in &dots {
            assert!(dots.contains(&(31 - x, 31 - y)));
        }
    }

    #[test]
    fn header_fit_uses_actual_visible_version_and_conservative_fallbacks() {
        let policy = presentation(true);
        let version = "1.2.3-a-very-long-version";
        let full = policy.init_header(Some(100), version);
        let needed = full.lines().map(console::measure_text_width).max().unwrap();
        assert!(policy.init_header(Some(needed), version).contains(MOTIF[1]));
        for width in [None, Some(needed - 1)] {
            let fallback = policy.init_header(width, version);
            assert!(!fallback.contains('⠀'));
            assert!(
                console::strip_ansi_codes(&fallback).contains(&format!("Hydragen  v{version}"))
            );
        }
        assert!(
            !Presentation {
                basic: true,
                ..policy
            }
            .init_header(Some(100), version)
            .contains('⠀')
        );
        let description = full.lines().nth(5).unwrap().split_once(' ').unwrap().1;
        assert_eq!(description, "Initialise a layer");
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
