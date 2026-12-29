//! Trusted CLI syntax presentation. Clap owns parsing and layout.

use std::fmt::Write as _;

use clap::Command;
use clap::builder::styling::{AnsiColor, Style};
use clap::builder::{StyledStr, Styles};

use crate::presentation::Presentation;

pub const ROOT_HINT: &str =
    "Run hydragen <COMMAND> --help for command-specific options and arguments.";
pub const DOCUMENTATION_URL: &str = "https://github.com/hydratic-applications/hydragen#readme";

enum Block {
    Heading(&'static str),
    Prose(&'static str),
    Example(&'static str),
}

use Block::{Example, Heading, Prose};

const INIT: &[Block] = &[
    Prose(
        "Creates a layer manifest, the file identifying the layer, in the current directory. It will not overwrite an existing layer manifest or create a separate project directory.",
    ),
    Heading("Examples:"),
    Example("hydragen init"),
    Example("hydragen init --name shared-rules"),
    Example(
        "hydragen init \\\n    --name shared-agent-rules \\\n    --author \"Example team\" \\\n    --description \"Shared agent rules.\"",
    ),
    Example("hydragen init --non-interactive"),
    Example("hydragen init --format json"),
    Heading("Input:"),
    Prose(
        "No input flags: guided prompts only when stdin, stdout, and stderr are terminals and CI is disabled.",
    ),
    Prose(
        "Any input flag: flag-only input; no follow-up questions. Input flags are --name, --author, --author-email, --author-url, --description, and --format.",
    ),
    Prose(
        "Name uses a safe suggestion from the current directory name: HT001 becomes ht001, My_Project becomes my-project, and café becomes cafe. Guided input lets you edit it; flag-only input uses the same suggestion.",
    ),
    Prose(
        "Without a suggestion, guided input requires Name; flag-only input requires --name. Author and description are optional and omitted when not supplied.",
    ),
    Prose(
        "Names use lowercase ASCII letters, digits, dots, underscores, and hyphens, optionally as @scope/name (214 characters maximum). Unscoped names and scopes cannot start with a dot or underscore.",
    ),
    Prose(
        "Explicit names are validated unchanged, never rewritten. Suggestions do not rename directories.",
    ),
    Prose("--non-interactive always disables prompts."),
    Heading("Author:"),
    Prose(
        "Author accepts a literal name or npm shorthand: Name <email> (URL), with either contact optional. URLs need an explicit scheme, such as 'https:'. Init always writes an author object; existing string authors remain readable, but older binaries may reject objects.",
    ),
    Prose(
        "--author-email and --author-url require --author. Equal shorthand and flag contacts are accepted once; differing values are errors. Omitted contacts stay absent in flag-only input.",
    ),
    Prose(
        "Guided Author offers project-declared authors first; other suggestions can come from Git, local accounts, and optional GitHub lookups, with grouped source hints. Choose a name, Enter another author, or Skip. With no suggestions or after Enter another author, use an empty optional input; empty text and Skip omit author.",
    ),
    Prose(
        "Guided init asks unresolved Author email, then Author URL. Each offers associated suggestions, custom entry, and Skip, or empty optional text when none exist. Custom authors have no inferred contacts; skipping Author skips both contacts. Shorthand bypasses only supplied contact steps.",
    ),
    Prose(
        "Optional GitHub requests use only existing gh authentication, never login or extra permissions. Offline use and use without gh are supported. Flag-only input performs no author discovery.",
    ),
    Prose(
        "GitHub email suggestions use public profile and organisation email only. Included contacts may become public when the layer manifest is shared, including locally private Git email.",
    ),
    Heading("Format:"),
    Prose(
        "Format defaults to yaml (layer.yaml). --format selects only the newly created layer manifest, not read-time priority.",
    ),
    Heading("Compatibility:"),
    Prose(
        "Init generates the 'hydragen' declaration of supported CLI versions from this executable's version, without another question or flag. See docs/layer-compatibility.md for deliberate support changes.",
    ),
];

const ADD: &[Block] = &[
    Prose(
        "Records which other layers the current layer depends on in its layer manifest. The current layer is identified by the nearest layer manifest in this directory or its parents. Supply one or several local layer directories as sources.",
    ),
    Heading("Examples:"),
    Example("hydragen add ../shared-config"),
    Example("hydragen add ./rules ../shared-tooling"),
    Example("hydragen --non-interactive add \\\n    ../ui"),
    Example("hydragen add ../ui \\\n    --answers answers.json"),
    Example("hydragen add ../ui \\\n    --answers \\\n    '{\"../ui\":{\"variant\":\"primary\"}}'"),
    Heading("Sources:"),
    Prose(
        "Supply explicit local paths: ./, ../, or absolute paths. Local references have no version and are stored unchanged.",
    ),
    Prose(
        "Add searches upward for the nearest layer manifest, through the filesystem root without stopping at Git boundaries.",
    ),
    Prose(
        "Relative arguments resolve from that layer manifest's directory, NOT the invocation directory.",
    ),
    Prose(
        "Adding published references (name@version) is not supported yet. Bare names are not local paths.",
    ),
    Heading("Behaviour:"),
    Prose(
        "Verifies the complete batch and existing direct dependencies before one update. Repeated sources are harmless.",
    ),
    Prose(
        "Records dependencies and supplied answers together; does not copy files from added layers, fetch content, render files, or change Git.",
    ),
    Prose(
        "Reuses valid saved answers. Without --answers, missing answers use native guided prompts only when stdin, stdout, and stderr are terminals, CI is disabled, and --non-interactive is absent.",
    ),
    Prose(
        "Questions are required by default; source questions can declare optional: true. Required answers cannot be empty strings. Empty optional text or a native Skip choice omits that answer; unanswered optionals may be offered on explicit re-add.",
    ),
    Heading("Answers:"),
    Prose(
        "--answers VALUE accepts an inline strict-JSON object or a file containing the same map from answer keys for explicitly requested sources to question/value maps, without an answers wrapper.",
    ),
    Prose(
        "Local keys use the exact stored dependency path. Re-adding by another path keeps the stored key; new aliases use the first supplied path. Published keys use versionless names. Prompts show retained references with declared local names.",
    ),
    Prose(
        "Saved groups must match dependency declarations. Convert legacy local-name keys manually in saved and supplied maps; add does not migrate or fall back to names.",
    ),
    Prose(
        "A leading { after JSON whitespace selects inline JSON; otherwise VALUE is an unchanged native file path. Use ./ before a literal brace-prefixed filename. Invalid inline JSON never falls back to a file.",
    ),
    Prose(
        "Explicit answers are entirely prompt-free: missing required answers or invalid input fail without follow-up questions. Missing optional answers are allowed; provided optional values are still validated.",
    ),
    Prose(
        "Relative answer-file paths use the invocation directory, unlike source paths. Files are read-only. Quote inline JSON for your shell; arguments may appear in shell history and process lists and are size-limited. Prefer files for larger input; neither route is for secrets.",
    ),
];

const REMOVE: &[Block] = &[
    Prose(
        "Removes selected dependencies from the current layer's layer manifest and saved answers proven to belong only to them. The current layer is identified by the nearest layer manifest in this directory or its parents. It does not delete the layers' content.",
    ),
    Heading("Examples:"),
    Example("hydragen remove shared-rules"),
    Example("hydragen remove ../rules-source"),
    Example("hydragen remove @team/rules@1.2.3"),
    Example("hydragen remove shared-rules tooling"),
    Heading("Selection:"),
    Prose(
        "Select a declared layer name or an exact stored dependency reference, including a published name@version.",
    ),
    Prose(
        "Stored paths must match exactly; equivalent path spellings are not matched or resolved.",
    ),
    Prose(
        "A batch of exact references needs no source access. Name lookup reads every direct local source identity, even for a published-name request, and fails if any identity is unavailable or the name is ambiguous; use exact stored references in that case.",
    ),
    Prose(
        "Searches this directory and its parents for the nearest layer manifest. Unknown selections fail the whole batch without changes. Repeated selections are removed once, in first-request order.",
    ),
    Heading("Behaviour:"),
    Prose(
        "Removes declarations and whole saved answer groups proven to belong only to the selected dependencies, then formats the destination layer manifest. Answers shared with surviving dependencies, unmatched groups and uncertain data remain unchanged.",
    ),
    Prose(
        "Unrelated configuration issues do not block a safe removal. After completion, warnings identify selected answer groups whose cleanup was prevented by unresolved surviving ownership. Removal does not validate the remaining configuration.",
    ),
    Prose(
        "Does not delete content, source directories, contributions or project files, fetch layers, render files or change Git.",
    ),
    Prose(
        "Always prompt-free, including in a terminal. --non-interactive may appear before or after remove.",
    ),
];

fn palette() -> Styles {
    let heading = AnsiColor::Cyan.on_default().bold();
    Styles::plain()
        .header(heading)
        .usage(heading)
        .literal(Style::new().bold())
        .placeholder(Style::new().dimmed())
        .context(Style::new().dimmed())
}

fn styles(decorated: bool) -> Styles {
    if decorated {
        palette()
    } else {
        Styles::plain()
    }
}

/// Usage is generated separately, then wrapped through native help content.
/// Literal template text and the native `{usage}` tag do not word-wrap.
pub fn usage_template() -> &'static str {
    "{about-with-newline}\n{before-help}{all-args}{after-help}"
}

fn usage_only(command: &Command, root: bool, decorated: bool) -> StyledStr {
    let styles = styles(decorated);
    let usage = command.clone().styles(styles.clone()).render_usage();
    let secondary = styles.get_placeholder();
    if root {
        format!("{} {secondary}[ARGS]{secondary:#}", usage.ansi()).into()
    } else {
        usage
    }
}

fn usage_content(command: &Command, root: bool, decorated: bool) -> StyledStr {
    let usage = usage_only(command, root, decorated);
    if root {
        format!("{}\n\n{ROOT_HINT}", usage.ansi()).into()
    } else {
        usage
    }
}

/// Constructed only from a catalog's verified static command, never error text.
pub(crate) struct UsageSyntax {
    command: Command,
    root: bool,
}

impl UsageSyntax {
    pub fn new(command: &Command, root: bool) -> Self {
        Self {
            command: command.clone(),
            root,
        }
    }

    pub fn render(&self, decorated: bool, width: usize) -> String {
        self.render_indented(decorated, width, 2)
    }

    pub fn render_indented(&self, decorated: bool, width: usize, indent: usize) -> String {
        // Use styled wrapping in both modes so style boundaries cannot change
        // line breaks. The outer diagnostic supplies two columns of indentation.
        let usage = usage_only(&self.command, self.root, true);
        let document = self
            .command
            .clone()
            .help_template("{before-help}")
            .before_help(usage)
            .term_width(width.saturating_sub(indent).max(1))
            .render_help();
        let rendered = trim_line_ends(document);
        let rendered = rendered.trim_end_matches('\n');
        if decorated {
            rendered.to_owned()
        } else {
            StyledStr::from(rendered.to_owned()).to_string()
        }
    }
}

pub(crate) fn diagnostic_width() -> usize {
    // `size()` supplies console's own default when detection fails. Keep our
    // explicit 100-cell fallback instead of accidentally inheriting that value.
    let width = console::Term::stderr()
        .size_checked()
        .map_or(0, |(_, columns)| columns as usize);
    resolved_diagnostic_width(width)
}

pub(crate) fn resolved_diagnostic_width(width: usize) -> usize {
    if width == 0 { 100 } else { width.min(100) }
}

/// Authored examples are trusted command text, never diagnostic input data.
pub(crate) fn diagnostic_example(text: &'static str, decorated: bool) -> String {
    let styles = styles(decorated);
    let command = styles.get_literal();
    let label = diagnostic_label("Example:", decorated);
    format!("{label} {command}{text}{command:#}")
}

pub(crate) fn diagnostic_label(text: &'static str, decorated: bool) -> String {
    let styles = styles(decorated);
    let heading = styles.get_header();
    format!("{heading}{text}{heading:#}")
}

/// Neutral authored section title with a typed, secondary count. Values never
/// enter the label style; callers choose punctuation after the complete heading.
pub(crate) fn diagnostic_counted_label(
    text: &'static str,
    count: usize,
    decorated: bool,
) -> String {
    let label = diagnostic_label(text, decorated);
    let styles = styles(decorated);
    let secondary = styles.get_placeholder();
    format!("{label} {secondary}({count}){secondary:#}")
}

fn authored(blocks: &[Block], decorated: bool) -> StyledStr {
    let styles = styles(decorated);
    let heading = styles.get_header();
    let example = styles.get_literal();
    let mut output = StyledStr::new();
    for (index, block) in blocks.iter().enumerate() {
        if index != 0 {
            output.push_str(match block {
                Heading(_) => "\n\n",
                _ => "\n",
            });
        }
        match block {
            Heading(text) => write!(output, "{heading}{text}{heading:#}"),
            Prose(text) => write!(output, "  {text}"),
            Example(text) => write!(output, "  {example}{text}{example:#}"),
        }
        .expect("writing help to a string cannot fail");
    }
    if !blocks.is_empty() {
        output.push_str("\n\n");
    }
    write!(
        output,
        "{heading}Documentation:{heading:#}\n  {DOCUMENTATION_URL}"
    )
    .expect("writing help to a string cannot fail");
    output
}

pub fn init() -> StyledStr {
    authored(INIT, false)
}

pub fn add() -> StyledStr {
    authored(ADD, false)
}

pub fn remove() -> StyledStr {
    authored(REMOVE, false)
}

pub fn documentation() -> StyledStr {
    authored(&[], false)
}

/// Build native controls first, then change only their descriptions. Full command
/// paths come from clap's built graph, including future nested commands.
pub fn configure(mut command: Command) -> Command {
    command.build();
    label_controls(command, true)
}

fn label_controls(command: Command, root: bool) -> Command {
    let label = if root {
        "Show general help".to_owned()
    } else {
        format!(
            "Show help for {}",
            command
                .get_bin_name()
                .expect("built canonical command path")
        )
    };
    let has_help = command
        .get_arguments()
        .any(|argument| argument.get_id() == "help");
    let has_version = command
        .get_arguments()
        .any(|argument| argument.get_id() == "version");
    let mut command = command;
    if has_help {
        command = command.mut_arg("help", |argument| {
            argument.help(label.clone()).long_help(label)
        });
    }
    if has_version {
        command = command.mut_arg("version", |argument| {
            argument.help("Show version").long_help("Show version")
        });
    }
    // These complete authored values opt our pages into native usage wrapping.
    // Other command graphs keep their own templates and before-help content.
    if command.get_before_help() == Some(&StyledStr::from(ROOT_HINT)) {
        let content = usage_content(&command, true, false);
        command = command.before_help(content);
    } else if command.get_before_help() == Some(&StyledStr::new()) {
        let content = usage_content(&command, false, false);
        command = command.before_help(content);
    }
    command.mut_subcommands(|child| label_controls(child, false))
}

fn styled(mut command: Command) -> Command {
    // Compare complete authored values, never infer roles from rendered prose.
    if let Some(content) = command.get_after_help() {
        let replacement = if content == &init() {
            Some(authored(INIT, true))
        } else if content == &add() {
            Some(authored(ADD, true))
        } else if content == &remove() {
            Some(authored(REMOVE, true))
        } else if content == &documentation() {
            Some(authored(&[], true))
        } else {
            None
        };
        if let Some(replacement) = replacement {
            command = command.after_help(replacement);
        }
    }
    // Compare the complete unwrapped metadata, not text in a finished help page.
    for root in [true, false] {
        if command.get_before_help() == Some(&usage_content(&command, root, false)) {
            let content = usage_content(&command, root, true);
            command = command.before_help(content);
            break;
        }
    }
    command.styles(palette()).mut_subcommands(styled)
}

#[derive(Clone, Copy)]
enum Variant {
    Short,
    Long,
}

fn render(command: &Command, variant: Variant) -> StyledStr {
    let mut command = command.clone();
    match variant {
        Variant::Short => command.render_help(),
        Variant::Long => command.render_long_help(),
    }
}

/// Native StyledStr wrapping can leave a separator space before a line break
/// when an annotation changes style. Remove only trailing ASCII spaces, keeping
/// all text, line breaks, and ANSI state; this does not reflow or highlight help.
fn trim_line_ends(document: StyledStr) -> String {
    let encoded = document.ansi().to_string();
    let mut output = String::with_capacity(encoded.len());
    for line in encoded.split_inclusive('\n') {
        let (content, newline) = line
            .strip_suffix('\n')
            .map_or((line, ""), |content| (content, "\n"));
        let mut spans = console::AnsiCodeIterator::new(content).collect::<Vec<_>>();
        let mut trailing = true;
        for (text, escape) in spans.iter_mut().rev() {
            if !*escape && trailing {
                *text = text.trim_end_matches(' ');
                trailing = text.is_empty();
            }
        }
        for (text, _) in spans {
            output.push_str(text);
        }
        output.push_str(newline);
    }
    output
}

/// Clap's DisplayHelp error carries the complete help document, but no public
/// target/variant metadata. Match trusted whole documents only. Identical plain
/// candidates collapse only if their styled output is also identical.
fn recover(plain: &str, command: &Command) -> Option<String> {
    fn visit(plain: &str, command: &Command, candidates: &mut Vec<String>) {
        for variant in [Variant::Short, Variant::Long] {
            if render(command, variant).to_string() == plain {
                let candidate = trim_line_ends(render(&styled(command.clone()), variant));
                if !candidates.contains(&candidate) {
                    candidates.push(candidate);
                }
            }
        }
        for child in command.get_subcommands() {
            visit(plain, child, candidates);
        }
    }
    let mut candidates = Vec::new();
    visit(plain, command, &mut candidates);
    if candidates.len() == 1 {
        candidates.pop()
    } else {
        None
    }
}

pub fn explicit(plain: String, command: &Command, presentation: Presentation) -> String {
    match recover(&plain, command) {
        Some(output) if presentation.decorated => output,
        // Share native StyledStr wrapping in both explicit-help modes: separately
        // wrapping unstyled content can differ at native style boundaries.
        // Display strips styles without another wrap; the parsing graph stays plain.
        Some(output) => StyledStr::from(output).to_string(),
        None => plain,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn diagnostic_width_resolution_shares_cap_and_zero_fallback() {
        for (input, expected) in [(0, 100), (1, 1), (40, 40), (80, 80), (100, 100), (200, 100)] {
            assert_eq!(super::resolved_diagnostic_width(input), expected);
        }
    }

    #[test]
    fn neutral_counted_headings_accent_authored_labels_and_dim_only_the_count() {
        for label in ["Added", "Already present", "Removed", "Answers saved"] {
            assert_eq!(
                super::diagnostic_counted_label(label, 3, false),
                format!("{label} (3)")
            );
            let styled = super::diagnostic_counted_label(label, 3, true);
            assert_eq!(console::strip_ansi_codes(&styled), format!("{label} (3)"));
            assert!(styled.contains(&format!("\x1b[1m\x1b[36m{label}\x1b[0m")));
            assert!(styled.ends_with("\x1b[2m(3)\x1b[0m"));
        }
    }

    use super::*;
    use clap::{Arg, ArgAction, CommandFactory};

    fn at_width(command: Command, width: usize) -> Command {
        command
            .term_width(width)
            .mut_subcommands(|child| at_width(child, width))
    }

    fn strip(text: &str) -> String {
        console::strip_ansi_codes(text).into_owned()
    }

    fn prose(text: &str) -> String {
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn usage_only_shares_native_roles_and_wraps_inside_diagnostic_indent() {
        let root = crate::Cli::command();
        for width in [40, 80, 100] {
            for command in std::iter::once(&root).chain(root.get_subcommands()) {
                let root_scope = command.get_name() == "hydragen";
                let syntax = UsageSyntax::new(command, root_scope);
                let plain = syntax.render(false, width);
                let styled = syntax.render(true, width);
                assert_eq!(strip(&styled), plain);
                assert!(!plain.contains(ROOT_HINT));
                assert!(!plain.contains("Documentation:"));
                assert_eq!(plain.contains("[ARGS]"), root_scope);
                assert!(styled.contains("\x1b[36mUsage:"));
                assert!(styled.contains("\x1b[1mhydragen"));
                assert!(styled.contains("\x1b[2m[OPTIONS]"));
                for line in plain.lines() {
                    assert!(
                        console::measure_text_width(line) + 2 <= width,
                        "{width}: {line:?}"
                    );
                }
                let canonical = command.clone().render_usage().to_string();
                let expected = if root_scope {
                    format!("{canonical} [ARGS]")
                } else {
                    canonical
                };
                assert_eq!(prose(&plain), expected);
            }
        }
        let mut future = Command::new("hydragen").subcommand(
            Command::new("parent").subcommand(
                Command::new("child").arg(
                    Arg::new("required")
                        .value_name("PRECISE_SOURCE")
                        .required(true),
                ),
            ),
        );
        future.build();
        let child = future
            .find_subcommand("parent")
            .unwrap()
            .find_subcommand("child")
            .unwrap();
        for width in [40, 80, 100] {
            let rendered = UsageSyntax::new(child, false).render(false, width);
            assert_eq!(prose(&rendered), child.clone().render_usage().to_string());
            assert!(!rendered.contains("[ARGS]"));
            for line in rendered.lines() {
                assert!(console::measure_text_width(line) + 2 <= width, "{line:?}");
            }
        }
    }

    #[test]
    fn native_and_authored_help_share_roles_without_styling_prose() {
        let root = crate::Cli::command();
        let styles = palette();
        let heading = styles.get_header();
        let literal = styles.get_literal();
        let placeholder = styles.get_placeholder();
        for command in std::iter::once(&root).chain(root.get_subcommands()) {
            for variant in [Variant::Short, Variant::Long] {
                let trusted = render(command, variant).to_string();
                let output = recover(&trusted, &root).expect("current help resolves");
                let plain = explicit(
                    trusted,
                    &root,
                    Presentation {
                        decorated: false,
                        basic: false,
                    },
                );
                assert!(output.contains(&format!("{heading}Usage:{heading:#}")));
                assert!(output.contains(&format!("{heading}Options:{heading:#}")));
                assert!(output.contains(&format!("{literal}--help{literal:#}")));
                assert!(output.contains(&format!("{placeholder}[OPTIONS]{placeholder:#}")));
                assert!(output.contains(&format!("{heading}Documentation:{heading:#}")));
                assert!(output.contains(&format!("\n  {DOCUMENTATION_URL}")));
                assert_eq!(strip(&output), plain);
                let blocks = match command.get_name() {
                    "init" => INIT,
                    "add" => ADD,
                    "remove" => REMOVE,
                    _ => &[],
                };
                for block in blocks {
                    match block {
                        Heading(text) => {
                            assert!(output.contains(&format!("{heading}{text}{heading:#}")));
                        }
                        Example(text) => {
                            assert!(output.contains(&format!("{literal}{text}{literal:#}")));
                        }
                        Prose(_) => {}
                    }
                }
                // Normal prose has no leading style and follows native wrapping.
                assert!(output.starts_with(&plain.lines().next().unwrap().to_owned()));
                assert!(!plain.contains('\x1b'));
            }
        }
    }

    #[test]
    fn all_help_content_and_layout_survive_native_wrapping_and_style_removal() {
        for width in [40, 80, 100] {
            let root = at_width(crate::Cli::command(), width);
            for command in std::iter::once(&root).chain(root.get_subcommands()) {
                for variant in [Variant::Short, Variant::Long] {
                    let trusted = render(command, variant).to_string();
                    let output = recover(&trusted, &root).expect("width-specific help resolves");
                    let plain = explicit(
                        trusted,
                        &root,
                        Presentation {
                            decorated: false,
                            basic: false,
                        },
                    );
                    assert_eq!(strip(&output), plain, "{width}: {}", command.get_name());
                    assert_eq!(plain.matches("Documentation:").count(), 1);
                    assert!(plain.ends_with(&format!("  {DOCUMENTATION_URL}\n")));
                    assert!(!plain.starts_with('\n'));
                    for line in plain.lines() {
                        assert!(
                            line.trim() == DOCUMENTATION_URL
                                || console::measure_text_width(line) <= width,
                            "{width}: {line:?}"
                        );
                    }
                    let blocks = match command.get_name() {
                        "init" => INIT,
                        "add" => ADD,
                        "remove" => REMOVE,
                        _ => &[],
                    };
                    let words = prose(&plain);
                    for block in blocks {
                        match block {
                            Prose(text) => assert!(words.contains(&prose(text)), "{text}: {plain}"),
                            Example(text) => {
                                assert!(plain.contains(text), "example changed: {text}: {plain}");
                                for (index, line) in text.lines().enumerate() {
                                    let indent = if index == 0 { 2 } else { 0 };
                                    assert!(
                                        console::measure_text_width(line) + indent <= 40,
                                        "{line:?}"
                                    );
                                }
                            }
                            Heading(_) => {}
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn root_overview_hint_wraps_natively_without_changing_canonical_usage() {
        for width in [40, 80, 100] {
            let root = at_width(crate::Cli::command(), width);
            assert_eq!(
                root.clone().render_usage().to_string(),
                "Usage: hydragen [OPTIONS] <COMMAND>"
            );
            for variant in [Variant::Short, Variant::Long] {
                let help = render(&root, variant).to_string();
                let synopsis = "Usage: hydragen [OPTIONS] <COMMAND> [ARGS]";
                let (before_hint, _) = help.split_once("\n\nRun ").unwrap();
                let usage = &before_hint[before_hint.find("Usage:").unwrap()..];
                assert_eq!(prose(usage), synopsis);
                if width >= synopsis.len() {
                    assert_eq!(usage, synopsis);
                } else {
                    assert!(usage.contains('\n'), "{width}: {help}");
                }
                for line in usage.lines() {
                    assert!(console::measure_text_width(line) <= width, "{line:?}");
                }
                let (before_commands, _) = help.split_once("\nCommands:").unwrap();
                assert!(prose(before_commands).ends_with(ROOT_HINT));
                assert!(prose(&help).starts_with(
                    "A development system for shared code, configuration, and project files."
                ));
                for child in root.get_subcommands() {
                    let help = render(child, variant).to_string();
                    assert!(!help.contains("[ARGS]"));
                    assert!(!help.contains(ROOT_HINT));
                    let native = child.clone().render_usage().to_string();
                    let (_, after_usage) = help.split_once("Usage:").unwrap();
                    let usage = format!("Usage:{}", after_usage.split("\n\n").next().unwrap());
                    assert_eq!(prose(&usage), native);
                    if child.get_name() == "add" && width == 40 {
                        // The pre-existing native add synopsis is 41 columns.
                        // The same native content slot now wraps it, rather
                        // than granting all Usage lines an overflow exception.
                        assert_eq!(native.len(), 41);
                        assert!(usage.contains('\n'));
                    }
                    for line in usage.lines() {
                        assert!(console::measure_text_width(line) <= width, "{line:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn contextual_control_labels_come_from_built_graph_and_keep_native_actions() {
        let graph = configure(
            Command::new("tool")
                .bin_name("canonical")
                .version("1")
                .about("Short root description")
                .long_about("Long root description")
                .disable_help_subcommand(true)
                .subcommand(
                    Command::new("parent")
                        .about("Short parent description")
                        .long_about("Long parent description")
                        .subcommand(
                            Command::new("child")
                                .about("Short child description")
                                .long_about("Long child description")
                                .arg(
                                    Arg::new("value")
                                        .long("value")
                                        .help("Short value description")
                                        .long_help("Long value description"),
                                ),
                        ),
                ),
        );
        let parent = graph.find_subcommand("parent").unwrap();
        let child = parent.find_subcommand("child").unwrap();
        for (command, label) in [
            (&graph, "Show general help"),
            (parent, "Show help for canonical parent"),
            (child, "Show help for canonical parent child"),
        ] {
            let help = command
                .get_arguments()
                .find(|argument| argument.get_id() == "help")
                .unwrap();
            assert_eq!(help.get_help().unwrap().to_string(), label);
            assert_eq!(help.get_long_help().unwrap().to_string(), label);
            assert_eq!(help.get_short(), Some('h'));
            assert_eq!(help.get_long(), Some("help"));
            assert!(matches!(help.get_action(), ArgAction::Help));
            for variant in [Variant::Short, Variant::Long] {
                let output = render(command, variant).to_string();
                assert!(output.contains(label), "{output}");
                assert!(!output.contains("Print help"), "{output}");
                assert_eq!(
                    output.contains("Long "),
                    matches!(variant, Variant::Long),
                    "{output}"
                );
            }
        }
        assert_eq!(
            graph
                .get_arguments()
                .find(|argument| argument.get_id() == "version")
                .unwrap()
                .get_help()
                .unwrap()
                .to_string(),
            "Show version"
        );
        for command in [&graph, parent, child] {
            assert!(command.find_subcommand("help").is_none());
        }
        let root = crate::Cli::command();
        for (name, summary) in [
            ("init", "Set up the current directory as a layer"),
            ("add", "Add one or more layers to the current layer"),
            ("remove", "Remove dependencies from the current layer"),
        ] {
            assert_eq!(
                root.find_subcommand(name)
                    .unwrap()
                    .get_about()
                    .unwrap()
                    .to_string(),
                summary
            );
        }
    }

    #[test]
    fn recovery_retains_native_short_and_long_help_and_safe_fallbacks() {
        let mut graph = Command::new("tool")
            .about("Short introduction")
            .long_about("Long introduction with more detail")
            .arg(
                Arg::new("value")
                    .long("value")
                    .help("Short option")
                    .long_help("Long option with more detail"),
            );
        graph.build();
        for variant in [Variant::Short, Variant::Long] {
            let plain = render(&graph, variant).to_string();
            let output = recover(&plain, &graph).unwrap();
            assert_eq!(strip(&output), plain);
            assert_eq!(
                plain.contains("Long introduction"),
                matches!(variant, Variant::Long)
            );
        }
        assert_eq!(recover("unmatched complete document\n", &graph), None);
        let bold = Style::new().bold();
        let mut ambiguous = Command::new("root")
            .override_help("Identical")
            .subcommand(Command::new("child").override_help(format!("{bold}Identical{bold:#}")));
        ambiguous.build();
        assert_eq!(recover("Identical\n", &ambiguous), None);
        assert_eq!(
            explicit(
                "Identical\n".to_owned(),
                &ambiguous,
                Presentation {
                    decorated: true,
                    basic: false
                }
            ),
            "Identical\n"
        );
        let mut identical = Command::new("root")
            .override_help("Identical")
            .subcommand(Command::new("child").override_help("Identical"));
        identical.build();
        assert_eq!(
            recover("Identical\n", &identical),
            Some("Identical\n".to_owned())
        );
    }

    #[test]
    fn authored_continuations_preserve_the_existing_wrapped_answer_map() {
        let examples = ADD
            .iter()
            .filter_map(|block| match block {
                Example(text) => Some(text.replace("\\\n", "")),
                _ => None,
            })
            .map(|text| prose(&text))
            .collect::<Vec<_>>();
        assert!(examples.contains(&"hydragen add ../shared-config".to_owned()));
        assert!(examples.contains(&"hydragen add ./rules ../shared-tooling".to_owned()));
        assert!(examples.contains(&"hydragen --non-interactive add ../ui".to_owned()));
        assert!(examples.contains(&"hydragen add ../ui --answers answers.json".to_owned()));
        assert!(examples.contains(
            &"hydragen add ../ui --answers '{\"../ui\":{\"variant\":\"primary\"}}'".to_owned()
        ));
    }

    #[test]
    fn native_trailing_space_cleanup_does_not_reflow_or_truncate_content() {
        let dim = Style::new().dimmed();
        let bold = Style::new().bold();
        let input = format!(
            "{dim}values: yaml, {dim:#}\n{bold}a quoted payload{bold:#}  \n  {DOCUMENTATION_URL}\n"
        );
        let output = trim_line_ends(input.into());
        assert_eq!(
            strip(&output),
            format!("values: yaml,\na quoted payload\n  {DOCUMENTATION_URL}\n")
        );
        assert!(output.contains(&format!("{dim}values: yaml,{dim:#}")));
        assert!(output.contains(&format!("{bold}a quoted payload{bold:#}")));
        assert!(output.ends_with(&format!("  {DOCUMENTATION_URL}\n")));
    }

    #[test]
    fn trailing_space_cleanup_preserves_unicode_and_every_escape_byte() {
        let dim = Style::new().dimmed();
        let bold = Style::new().bold();
        let decomposed = "e\u{301}";
        let joined = "👩\u{200d}💻";
        let quoted = format!(
            "\"{} {decomposed} {joined}  \"",
            "long quoted text ".repeat(20)
        );
        for (input, expected) in [
            (format!("{decomposed} \n"), format!("{decomposed}\n")),
            (format!("{joined}  \n"), format!("{joined}\n")),
            (
                format!("{dim}{decomposed} {dim:#} {bold} {bold:#}\n"),
                format!("{dim}{decomposed}{dim:#}{bold}{bold:#}\n"),
            ),
            (
                format!(" {dim} {dim:#}  {bold} {bold:#}\n"),
                format!("{dim}{dim:#}{bold}{bold:#}\n"),
            ),
            (
                format!("inside {dim} {dim:#} text  \n"),
                format!("inside {dim} {dim:#} text\n"),
            ),
            ("   \n\n".to_owned(), "\n\n".to_owned()),
            (" \t  \n".to_owned(), " \t\n".to_owned()),
            (
                format!("{bold}{quoted} {bold:#} "),
                format!("{bold}{quoted}{bold:#}"),
            ),
        ] {
            assert_eq!(trim_line_ends(input.into()).as_bytes(), expected.as_bytes());
        }
    }
}
