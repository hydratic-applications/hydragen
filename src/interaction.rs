use std::cell::RefCell;
use std::ffi::OsStr;
use std::io::{self, IsTerminal, Write};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use hydragen::diagnostic_text::display;
use hydragen::layer_manifest::schema;
use hydragen::{
    Author, AuthorObject, InitError, LayerManifestFormat, Metadata, validate_metadata_value,
};

use crate::author_discovery::{Choice, ContactChoice, Preparation};
use crate::diagnostics::{CliIoError, CompletionChannel};
use crate::presentation::{self, Presentation};

#[cfg(all(test, unix))]
#[path = "interaction/author_terminal.rs"]
mod author_tests;
mod author_wait;
// Deliberately inactive until separately reviewed frontend integration.
#[allow(dead_code)]
pub(crate) mod badge_enforcement_choice;
#[allow(dead_code)]
pub(crate) mod badge_handoff;
#[allow(dead_code)]
pub(crate) mod badge_init_flow;
#[allow(dead_code)]
pub(crate) mod badge_install_flow;
#[allow(dead_code)]
pub(crate) mod badge_install_handoff;
mod foreground_wait;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AuthorAction {
    Candidate(usize),
    EnterAnother,
    Skip,
}

struct AuthorSelectorTheme {
    // Theme hooks receive labels/hints, not selector values. Keep their exact
    // display identities mapped to typed actions; never interpret a name as an action.
    rows: Vec<(String, String, AuthorAction)>,
    summaries: Vec<String>,
    selected: AuthorAction,
}

type AuthorThemeState = Arc<Mutex<Option<AuthorSelectorTheme>>>;

struct AuthorThemeScope<'a>(&'a AuthorThemeState);

impl Drop for AuthorThemeScope<'_> {
    fn drop(&mut self) {
        *self.0.lock().unwrap() = None;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AnswerAction {
    Value(usize),
    Skip,
}

struct QuestionDisplay {
    label: String,
    layer: String,
    id: Option<String>,
    optional: bool,
    rows: Vec<(String, String, AnswerAction)>,
}

type QuestionThemeState = Arc<Mutex<Option<QuestionDisplay>>>;

pub(crate) struct QuestionThemeScope<'a>(&'a QuestionThemeState);

impl Drop for QuestionThemeScope<'_> {
    fn drop(&mut self) {
        *self.0.lock().unwrap() = None;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActionCompletion {
    ReadmeCheckRequested,
}

type ActionCompletionState = Arc<Mutex<Option<ActionCompletion>>>;

struct ActionCompletionScope<'a> {
    state: &'a ActionCompletionState,
    previous: Option<ActionCompletion>,
}

impl<'a> ActionCompletionScope<'a> {
    fn enter(state: &'a ActionCompletionState, action: ActionCompletion) -> Self {
        let previous = state.lock().unwrap().replace(action);
        Self { state, previous }
    }
}

impl Drop for ActionCompletionScope<'_> {
    fn drop(&mut self) {
        *self.state.lock().unwrap() = self.previous;
    }
}

fn optional_label(label: &str, style: console::Style) -> String {
    format!("{label} {}", style.dim().apply_to("(optional)"))
}

fn skipped(style: console::Style) -> String {
    style.dim().italic().apply_to("Skipped").to_string()
}

struct InitTheme {
    presentation: Presentation,
    cancelled: Arc<AtomicBool>,
    author: AuthorThemeState,
    answers: bool,
    question: QuestionThemeState,
    action_completion: ActionCompletionState,
}

impl cliclack::Theme for InitTheme {
    fn error_symbol(&self) -> String {
        self.presentation.style().red().apply_to("✕").to_string()
    }

    fn format_log(&self, text: &str, symbol: &str) -> String {
        if self.answers && symbol == self.error_symbol() {
            let state = cliclack::ThemeState::Error(format!("Answer rejected: {text}"));
            return self.format_header(&state, "Answer rejected")
                + &self.format_footer_with_message(&state, "");
        }
        self.format_log_with_spacing(text, symbol, true)
    }

    fn format_input(
        &self,
        state: &cliclack::ThemeState,
        cursor: &cliclack::StringCursor,
    ) -> String {
        if let Some(completed) = self.completed_action(state) {
            return completed;
        }
        if self.answers {
            return self.answer_input(state, cursor);
        }
        // Retain cliclack's input layout for init, including multiline values.
        let style = self.input_style(state);
        let mut input = match state {
            cliclack::ThemeState::Active | cliclack::ThemeState::Error(_) => {
                self.cursor_with_style(cursor, &style)
            }
            _ => cursor.to_string(),
        };
        if input.ends_with('\n') {
            input.push('\n');
        }
        input
            .lines()
            .map(|line| {
                format!(
                    "{}  {}\n",
                    self.bar_color(state).apply_to("│"),
                    style.apply_to(line)
                )
            })
            .collect()
    }

    fn bar_color(&self, state: &cliclack::ThemeState) -> console::Style {
        let style = self.presentation.style();
        match state {
            cliclack::ThemeState::Active => style.cyan(),
            cliclack::ThemeState::Cancel | cliclack::ThemeState::Error(_) => style.red(),
            cliclack::ThemeState::Submit => style.dim(),
        }
    }

    fn state_symbol_color(&self, state: &cliclack::ThemeState) -> console::Style {
        self.bar_color(state)
    }

    fn state_symbol(&self, state: &cliclack::ThemeState) -> String {
        let symbol = match state {
            cliclack::ThemeState::Active => "◆",
            cliclack::ThemeState::Cancel => "■",
            cliclack::ThemeState::Submit => "◇",
            cliclack::ThemeState::Error(_) => "✕",
        };
        self.state_symbol_color(state).apply_to(symbol).to_string()
    }

    fn format_header(&self, state: &cliclack::ThemeState, prompt: &str) -> String {
        if self.hide_author_transition(state) {
            return String::new();
        }
        let label_style = match state {
            cliclack::ThemeState::Active | cliclack::ThemeState::Error(_) => {
                self.presentation.style().bold()
            }
            _ => self.presentation.style(),
        };
        if let Some(context) = self.question.lock().unwrap().as_ref() {
            let label = label_style.apply_to(&context.label).to_string();
            let label = if context.optional {
                optional_label(&label, self.presentation.style())
            } else {
                label
            };
            let layer = self.presentation.style().dim().apply_to(&context.layer);
            let id = context.id.as_ref().map_or(String::new(), |id| {
                self.presentation
                    .style()
                    .dim()
                    .apply_to(format!(" · {id}"))
                    .to_string()
            });
            return format!(
                "{}  {label}\n{}  {layer}{id}\n",
                self.state_symbol(state),
                self.bar_color(state).apply_to("│")
            );
        }
        prompt
            .lines()
            .enumerate()
            .map(|(index, line)| {
                let marker = if index == 0 {
                    self.state_symbol(state)
                } else {
                    self.bar_color(state).apply_to("│").to_string()
                };
                format!("{marker}  {}\n", label_style.apply_to(line))
            })
            .collect()
    }

    fn format_intro(&self, title: &str) -> String {
        title.to_owned()
    }

    fn format_outro(&self, message: &str) -> String {
        format!(
            "{}  {message}\n",
            self.presentation.style().dim().apply_to("└")
        )
    }

    fn format_outro_cancel(&self, message: &str) -> String {
        format!(
            "{}\n",
            self.presentation
                .style()
                .red()
                .apply_to(format!("└  {message}"))
        )
    }

    fn format_footer_with_message(&self, state: &cliclack::ThemeState, message: &str) -> String {
        if self.hide_author_transition(state) {
            return String::new();
        }
        let footer = match state {
            cliclack::ThemeState::Active => format!("└  {message}"),
            cliclack::ThemeState::Submit => "│".to_owned(),
            cliclack::ThemeState::Error(error) => format!("└  {error}"),
            cliclack::ThemeState::Cancel => {
                // This observes cancellation, not successful frame delivery. The
                // application reports its reason through an explicit fallible outro.
                self.cancelled.store(true, Ordering::Relaxed);
                return String::new();
            }
        };
        format!("{}\n", self.bar_color(state).apply_to(footer))
    }

    fn radio_symbol(&self, state: &cliclack::ThemeState, selected: bool) -> String {
        match state {
            cliclack::ThemeState::Active if selected => {
                self.presentation.style().cyan().apply_to("●").to_string()
            }
            cliclack::ThemeState::Active => {
                self.presentation.style().dim().apply_to("○").to_string()
            }
            _ => String::new(),
        }
    }

    fn radio_item(
        &self,
        state: &cliclack::ThemeState,
        selected: bool,
        label: &str,
        hint: &str,
    ) -> String {
        if matches!(
            state,
            cliclack::ThemeState::Cancel | cliclack::ThemeState::Submit
        ) && !selected
        {
            return String::new();
        }
        let author_row = {
            let mut context = self.author.lock().unwrap();
            context.as_mut().and_then(|context| {
                let action = context
                    .rows
                    .iter()
                    .find_map(|(row_label, row_hint, action)| {
                        (label == row_label && hint == row_hint).then_some(*action)
                    });
                if selected && let Some(action) = action {
                    context.selected = action;
                }
                action.map(|action| {
                    let summary = match action {
                        AuthorAction::Candidate(index) => context.summaries[index].clone(),
                        _ => String::new(),
                    };
                    (action, summary)
                })
            })
        };
        let author_action = author_row.as_ref().map(|(action, _)| *action);
        if matches!(state, cliclack::ThemeState::Submit) {
            let answer_skip = self
                .question
                .lock()
                .unwrap()
                .as_ref()
                .is_some_and(|context| {
                    context.rows.iter().any(|(row_label, row_hint, action)| {
                        label == row_label && hint == row_hint && *action == AnswerAction::Skip
                    })
                });
            if answer_skip {
                return skipped(self.presentation.style());
            }
            match author_action {
                Some(AuthorAction::Skip) => {
                    return skipped(self.presentation.style());
                }
                Some(AuthorAction::EnterAnother) => return String::new(),
                _ => {}
            }
        }
        let style = match state {
            cliclack::ThemeState::Active if selected => self.presentation.style().cyan(),
            cliclack::ThemeState::Submit | cliclack::ThemeState::Cancel => {
                self.presentation.style().dim()
            }
            _ => self.presentation.style(),
        };
        let symbol = self.radio_symbol(state, selected);
        let gap = if symbol.is_empty() { "" } else { " " };
        let detail = match author_row {
            Some((AuthorAction::Candidate(_), summary))
                if matches!(state, cliclack::ThemeState::Active) && !summary.is_empty() =>
            {
                format!(" ({summary})")
            }
            Some(_) => String::new(),
            None if !hint.is_empty() => format!(" ({hint})"),
            None => String::new(),
        };
        let detail = if detail.is_empty() {
            detail
        } else {
            self.presentation.style().dim().apply_to(detail).to_string()
        };
        format!("{symbol}{gap}{}{detail}", style.apply_to(label))
    }

    fn format_select_item(
        &self,
        state: &cliclack::ThemeState,
        selected: bool,
        label: &str,
        hint: &str,
    ) -> String {
        if (matches!(
            state,
            cliclack::ThemeState::Cancel | cliclack::ThemeState::Submit
        ) && !selected)
            || self.hide_author_transition(state)
        {
            return String::new();
        }
        // Leave natural terminal wrapping and redraw to cliclack, as for other
        // selectors; do not insert a separate source-detail line.
        format!(
            "{}  {}\n",
            self.bar_color(state).apply_to("│"),
            self.radio_item(state, selected, label, hint)
        )
    }

    fn format_placeholder(
        &self,
        state: &cliclack::ThemeState,
        cursor: &cliclack::StringCursor,
    ) -> String {
        if let Some(completed) = self.completed_action(state) {
            return completed;
        }
        // Cliclack passes the placeholder cursor here, not the actual empty
        // input. Optional blank submission must not complete with its hint text.
        let optional_answer = self
            .question
            .lock()
            .unwrap()
            .as_ref()
            .is_some_and(|context| context.optional);
        if self.answers && !optional_answer {
            return self.answer_input(state, cursor);
        }
        if matches!(state, cliclack::ThemeState::Submit) && (optional_answer || cursor.is_empty()) {
            let skipped = skipped(self.presentation.style());
            format!("{}  {skipped}\n", self.bar_color(state).apply_to("│"))
        } else {
            let style = self.placeholder_style(state);
            let placeholder = match state {
                cliclack::ThemeState::Active | cliclack::ThemeState::Error(_) => {
                    self.cursor_with_style(cursor, &style)
                }
                cliclack::ThemeState::Cancel => String::new(),
                cliclack::ThemeState::Submit => cursor.to_string(),
            };
            placeholder
                .lines()
                .map(|line| {
                    format!(
                        "{}  {}\n",
                        self.bar_color(state).apply_to("│"),
                        style.apply_to(line)
                    )
                })
                .collect()
        }
    }
}

impl InitTheme {
    fn completed_action(&self, state: &cliclack::ThemeState) -> Option<String> {
        if !matches!(state, cliclack::ThemeState::Submit) {
            return None;
        }
        let action = (*self.action_completion.lock().unwrap())?;
        let label = match action {
            ActionCompletion::ReadmeCheckRequested => "Check requested",
        };
        Some(format!(
            "{}  {}\n",
            cliclack::Theme::bar_color(self, state).apply_to("│"),
            self.presentation.style().dim().apply_to(label)
        ))
    }

    fn answer_input(
        &self,
        state: &cliclack::ThemeState,
        cursor: &cliclack::StringCursor,
    ) -> String {
        let style = self.presentation.style();
        let value = match state {
            cliclack::ThemeState::Active | cliclack::ThemeState::Error(_) => {
                let (left, current, right) = cursor.split();
                format!(
                    "{}{}{}",
                    style.apply_to(display(left)),
                    style.clone().reverse().apply_to(display(current)),
                    style.apply_to(display(right))
                )
            }
            cliclack::ThemeState::Submit if cursor.is_empty() => {
                if self
                    .question
                    .lock()
                    .unwrap()
                    .as_ref()
                    .is_some_and(|context| context.optional)
                {
                    skipped(style)
                } else {
                    style.dim().apply_to("\"\"").to_string()
                }
            }
            cliclack::ThemeState::Submit => style.dim().apply_to(display(cursor)).to_string(),
            cliclack::ThemeState::Cancel => style
                .dim()
                .strikethrough()
                .apply_to(display(cursor))
                .to_string(),
        };
        format!(
            "{}  {value}\n",
            cliclack::Theme::bar_color(self, state).apply_to("│")
        )
    }

    fn hide_author_transition(&self, state: &cliclack::ThemeState) -> bool {
        matches!(state, cliclack::ThemeState::Submit)
            && self
                .author
                .lock()
                .unwrap()
                .as_ref()
                .is_some_and(|context| context.selected == AuthorAction::EnterAnother)
    }
}

pub struct GuidedSession {
    invocation: crate::presentation::InvocationOutput,
    presentation: Presentation,
    cancelled: Arc<AtomicBool>,
    author: AuthorThemeState,
    question: QuestionThemeState,
    action_completion: ActionCompletionState,
}

impl GuidedSession {
    fn action_completion(&self, action: ActionCompletion) -> ActionCompletionScope<'_> {
        ActionCompletionScope::enter(&self.action_completion, action)
    }

    /// Each native control owns a fresh observation, not a delivered report.
    fn begin_handoff_control(&mut self) {
        self.cancelled.store(false, Ordering::Relaxed);
    }

    fn handoff_cancel_observed(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }
    #[cfg(test)]
    pub fn install(presentation: Presentation) -> Self {
        Self::install_with(
            presentation,
            &crate::presentation::InvocationOutput::new(false),
        )
    }

    pub fn install_with(
        presentation: Presentation,
        invocation: &crate::presentation::InvocationOutput,
    ) -> Self {
        Self::install_for(presentation, false, invocation)
    }

    pub fn install_answers_with(
        presentation: Presentation,
        invocation: &crate::presentation::InvocationOutput,
    ) -> Self {
        Self::install_for(presentation, true, invocation)
    }

    fn install_for(
        presentation: Presentation,
        answers: bool,
        invocation: &crate::presentation::InvocationOutput,
    ) -> Self {
        let cancelled = Arc::new(AtomicBool::new(false));
        let author = Arc::new(Mutex::new(None));
        let question = Arc::new(Mutex::new(None));
        let action_completion = Arc::new(Mutex::new(None));
        cliclack::set_theme(InitTheme {
            presentation,
            cancelled: cancelled.clone(),
            author: author.clone(),
            answers,
            question: question.clone(),
            action_completion: action_completion.clone(),
        });
        Self {
            invocation: invocation.clone(),
            presentation,
            cancelled,
            author,
            question,
            action_completion,
        }
    }

    pub(crate) fn question<'a>(
        &'a self,
        question: &hydragen::questions::PendingQuestion,
        label: String,
    ) -> QuestionThemeScope<'a> {
        *self.question.lock().unwrap() = Some(QuestionDisplay {
            label,
            layer: crate::presentation::declared_dependency_label(&question.dependency),
            id: (question.title() != question.id).then(|| display(&question.id).to_string()),
            optional: question.optional(),
            rows: vec![],
        });
        QuestionThemeScope(&self.question)
    }

    pub(crate) fn answer_rows(&self, rows: Vec<(String, String, AnswerAction)>) {
        if let Some(context) = self.question.lock().unwrap().as_mut() {
            context.rows = rows;
        }
    }

    pub fn open_add(&self, plan: &hydragen::dependencies::AddPlan) -> io::Result<()> {
        open_guided(&self.presentation.add_introduction(plan), &self.invocation)
    }

    pub fn finish_add_input<T>(&self, result: io::Result<T>) -> io::Result<T> {
        finish_operation_input(
            result,
            self.cancelled.load(Ordering::Relaxed),
            InputOperation::Add,
            || cliclack::outro_cancel(InputOperation::Add.cancellation()),
        )
    }
}

impl Drop for GuidedSession {
    fn drop(&mut self) {
        cliclack::reset_theme();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Guided,
    FlagOnly,
}

impl Mode {
    pub fn detect(input_flags: bool, non_interactive: bool) -> Self {
        Self::select(
            input_flags,
            non_interactive,
            [
                io::stdin().is_terminal(),
                io::stdout().is_terminal(),
                io::stderr().is_terminal(),
            ],
            std::env::var_os("CI").as_deref(),
        )
    }

    pub(crate) fn select(
        input_flags: bool,
        non_interactive: bool,
        terminals: [bool; 3],
        ci: Option<&OsStr>,
    ) -> Self {
        let ci_enabled = presentation::ci_enabled(ci);
        if input_flags || non_interactive || !terminals.into_iter().all(|value| value) || ci_enabled
        {
            Self::FlagOnly
        } else {
            Self::Guided
        }
    }
}

fn validate_answer(field: &'static str, value: &str, optional: bool) -> Result<(), InitError> {
    if optional && value.is_empty() {
        Ok(())
    } else if field == "author" {
        hydragen::author::interpret(value)
            .map(|_| ())
            .map_err(InitError::from)
    } else if field.starts_with("author.") {
        schema::validate_field(field, value).map_err(InitError::from)
    } else {
        validate_metadata_value(field, value)
    }
}

fn answer_error_message(error: InitError, optional: bool) -> String {
    match error {
        InitError::InvalidName { guidance } => display(guidance).to_string(),
        InitError::InvalidMetadata { field } if optional => {
            format!(
                "Enter a non-blank {}, or clear the field and press Enter to skip.",
                display(field)
            )
        }
        InitError::InvalidMetadata { field } => format!("Enter a non-blank {}.", display(field)),
        other => other.to_string(),
    }
}

fn optional_input(field: &'static str, label: &str) -> io::Result<Option<String>> {
    let label = optional_label(label, console::Style::new().for_stderr());
    let value = metadata_input(field, &label, None, true)?;
    Ok(if value.is_empty() { None } else { Some(value) })
}

// Cliclack's validation callback can only retry. Keep unexpected internal errors
// out of that channel and return them immediately after the submitted input.
#[derive(Clone, Default)]
struct PromptValidation(Rc<RefCell<Option<InitError>>>);

impl PromptValidation {
    fn check(&self, result: Result<(), InitError>, optional: bool) -> Result<(), String> {
        match result {
            Ok(()) => Ok(()),
            Err(error @ (InitError::InvalidMetadata { .. } | InitError::InvalidName { .. })) => {
                Err(answer_error_message(error, optional))
            }
            Err(InitError::Schema(schema::Error::Content(violation))) => {
                let field = match violation.instance_path.as_str() {
                    "/author/name" => "author",
                    "/author/email" => "author email",
                    "/author/url" => "author URL",
                    _ => return Err(violation.to_string()),
                };
                let correction = match &violation.kind {
                    schema::ViolationKind::NonBlank => format!("Enter a non-blank {field}"),
                    schema::ViolationKind::Format { format } if format == "email" => {
                        format!("Enter a valid {field} address, such as alex@example.com")
                    }
                    schema::ViolationKind::Format { format } if format == "uri" => {
                        format!("Enter a valid {field} with an explicit scheme, such as 'https:'")
                    }
                    schema::ViolationKind::Format { format } => {
                        format!("Enter a valid {field} in {} format", display(format))
                    }
                    _ => format!("Correct {field}: {violation}"),
                };
                Err(if optional {
                    format!("{correction}, or clear the field and press Enter to skip.")
                } else {
                    format!("{correction}.")
                })
            }
            Err(error) => {
                *self.0.borrow_mut() = Some(error);
                Ok(())
            }
        }
    }

    fn finish(&self, result: io::Result<String>) -> io::Result<String> {
        match self.0.borrow_mut().take() {
            Some(error) => Err(io::Error::other(error)),
            None => result,
        }
    }
}

fn metadata_input(
    field: &'static str,
    label: &str,
    default: Option<&str>,
    optional: bool,
) -> io::Result<String> {
    let validation = PromptValidation::default();
    let callback = validation.clone();
    let mut input = cliclack::input(label)
        .required(!optional)
        .validate(move |value: &String| {
            callback.check(validate_answer(field, value, optional), optional)
        });
    if let Some(default) = default {
        input = input.default_input(default);
    }
    validation.finish(input.interact())
}

pub struct InitInput {
    pub metadata: Metadata,
    pub format: LayerManifestFormat,
}

pub fn collect_init_input(
    default_name: Option<&str>,
    session: &GuidedSession,
    preparation: &Preparation,
) -> io::Result<InitInput> {
    collect_init_input_ready(hydragen::compatibility::ensure_ready, || {
        collect_ready_input(default_name, session, preparation)
    })
}

fn collect_init_input_ready(
    ready: impl FnOnce() -> Result<(), schema::Error>,
    collect: impl FnOnce() -> io::Result<InitInput>,
) -> io::Result<InitInput> {
    ready().map_err(io::Error::other)?;
    collect()
}

/// Claim the invocation opening only when the introduction is ready to print.
fn open_guided(
    introduction: &str,
    invocation: &crate::presentation::InvocationOutput,
) -> io::Result<()> {
    invocation.begin(&mut io::stderr().lock())?;
    cliclack::log::info(introduction)
}

fn collect_ready_input(
    default_name: Option<&str>,
    session: &GuidedSession,
    preparation: &Preparation,
) -> io::Result<InitInput> {
    let result = (|| {
        let metadata = collect_init_metadata(default_name, session, preparation)?;
        let format = collect_init_format()?;
        Ok(InitInput { metadata, format })
    })();
    if result.is_err() {
        // Close before any cancellation/error feedback, including errors at
        // Name. Reporting must not keep optional lookups active in the meantime.
        let _ = preparation.close_and_snapshot();
    }
    finish_input(result, session.cancelled.load(Ordering::Relaxed), || {
        cliclack::outro_cancel("Layer initialisation cancelled. No files were changed.")
    })
}

// Shared by the ordinary collector and inactive badge input. Keep the existing
// introduction and metadata order together; neither helper completes a session.
fn collect_init_metadata(
    default_name: Option<&str>,
    session: &GuidedSession,
    preparation: &Preparation,
) -> io::Result<Metadata> {
    open_guided("Initialise a layer", &session.invocation)?;
    let name = metadata_input("name", "Name", default_name, false)?;
    let choices =
        author_wait::snapshot(preparation, &session.cancelled, session.presentation.basic)?;
    let author = collect_author(&choices, session)?;
    let description = optional_input("description", "Description")?;
    Ok(Metadata {
        name,
        author: author.map(Author::Object),
        description,
    })
}

fn collect_init_format() -> io::Result<LayerManifestFormat> {
    let mut selector = cliclack::select("Layer manifest format");
    for format in LayerManifestFormat::ALL {
        selector = selector.item(format, format.extension(), "");
    }
    selector
        .initial_value(LayerManifestFormat::default())
        .interact()
}

fn author_initial(choices: &[Choice]) -> AuthorAction {
    choices
        .iter()
        .position(|choice| choice.eligible)
        .map_or(AuthorAction::EnterAnother, AuthorAction::Candidate)
}

fn collect_author(choices: &[Choice], session: &GuidedSession) -> io::Result<Option<AuthorObject>> {
    let (mut author, group) = match select_author(choices, session)? {
        SelectedAuthor::Omitted => return Ok(None),
        SelectedAuthor::Group(index) => {
            (AuthorObject::new(choices[index].name.clone()), Some(index))
        }
        SelectedAuthor::Custom(author) => (author, None),
    };
    if author.email.is_none() {
        author.email = collect_contact(
            "author.email",
            "Author email",
            "Enter another email",
            group.map_or(&[], |index| choices[index].emails.as_slice()),
            session,
        )?;
    }
    if author.url.is_none() {
        author.url = collect_contact(
            "author.url",
            "Author URL",
            "Enter another URL",
            group.map_or(&[], |index| choices[index].urls.as_slice()),
            session,
        )?;
    }
    Ok(Some(author))
}

enum SelectedAuthor {
    Omitted,
    // Snapshot identity survives selection; custom text must never regain it by name.
    Group(usize),
    Custom(AuthorObject),
}

fn custom_author() -> io::Result<SelectedAuthor> {
    optional_input("author", "Author")?.map_or(Ok(SelectedAuthor::Omitted), |value| {
        hydragen::author::interpret(&value)
            .map(SelectedAuthor::Custom)
            .map_err(io::Error::other)
    })
}

fn select_author(choices: &[Choice], session: &GuidedSession) -> io::Result<SelectedAuthor> {
    if choices.is_empty() {
        return custom_author();
    }
    let initial = author_initial(choices);
    let mut rows: Vec<_> = choices
        .iter()
        .enumerate()
        .map(|(index, choice)| {
            (
                choice.name.clone(),
                choice.hint.clone(),
                AuthorAction::Candidate(index),
            )
        })
        .collect();
    rows.push((
        "Enter another author".into(),
        String::new(),
        AuthorAction::EnterAnother,
    ));
    rows.push(("Skip".into(), String::new(), AuthorAction::Skip));
    let mut selector = cliclack::select("Author (optional)")
        .max_rows(7)
        .initial_value(initial);
    for (label, hint, action) in &rows {
        selector = selector.item(*action, label, hint);
    }
    let action = {
        *session.author.lock().unwrap() = Some(AuthorSelectorTheme {
            rows,
            summaries: choices
                .iter()
                .map(|choice| choice.summary.clone())
                .collect(),
            selected: initial,
        });
        let _scope = AuthorThemeScope(&session.author);
        selector.interact()?
    };
    match action {
        AuthorAction::Candidate(index) => Ok(SelectedAuthor::Group(index)),
        AuthorAction::EnterAnother => custom_author(),
        AuthorAction::Skip => Ok(SelectedAuthor::Omitted),
    }
}

fn collect_contact(
    field: &'static str,
    label: &str,
    custom: &str,
    choices: &[ContactChoice],
    session: &GuidedSession,
) -> io::Result<Option<String>> {
    if choices.is_empty() {
        return optional_input(field, label);
    }
    let initial = AuthorAction::Candidate(0);
    let mut rows: Vec<_> = choices
        .iter()
        .enumerate()
        .map(|(index, choice)| {
            (
                choice.value.clone(),
                choice.hint.clone(),
                AuthorAction::Candidate(index),
            )
        })
        .collect();
    rows.push((custom.into(), String::new(), AuthorAction::EnterAnother));
    rows.push(("Skip".into(), String::new(), AuthorAction::Skip));
    let mut selector = cliclack::select(format!("{label} (optional)"))
        .max_rows(7)
        .initial_value(initial);
    for (label, hint, action) in &rows {
        selector = selector.item(*action, label, hint);
    }
    let action = {
        *session.author.lock().unwrap() = Some(AuthorSelectorTheme {
            rows,
            summaries: choices
                .iter()
                .map(|choice| choice.summary.clone())
                .collect(),
            selected: initial,
        });
        let _scope = AuthorThemeScope(&session.author);
        selector.interact()?
    };
    match action {
        AuthorAction::Candidate(index) => Ok(Some(choices[index].value.clone())),
        AuthorAction::EnterAnother => optional_input(field, label),
        AuthorAction::Skip => Ok(None),
    }
}

#[derive(Debug)]
struct ReportedCancellation(&'static str);

impl std::fmt::Display for ReportedCancellation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.0)
    }
}

impl std::error::Error for ReportedCancellation {}

pub fn is_reported_cancellation(error: &(dyn std::error::Error + 'static)) -> bool {
    if let Some(crate::diagnostics::AddCommandError::Input(source)) =
        error.downcast_ref::<crate::diagnostics::AddCommandError>()
    {
        return is_reported_cancellation(source);
    }
    error
        .downcast_ref::<io::Error>()
        .and_then(io::Error::get_ref)
        .is_some_and(|cause| cause.is::<ReportedCancellation>())
}

fn finish_input<T>(
    result: io::Result<T>,
    cancelled: bool,
    report: impl FnOnce() -> io::Result<()>,
) -> io::Result<T> {
    finish_operation_input(result, cancelled, InputOperation::Init, report)
}

#[derive(Clone, Copy)]
enum InputOperation {
    Init,
    Add,
}

impl InputOperation {
    fn cancellation(self) -> &'static str {
        match self {
            Self::Init => "Layer initialisation cancelled. No files were changed.",
            Self::Add => "Layer addition cancelled. No files were changed.",
        }
    }
}

fn finish_operation_input<T>(
    result: io::Result<T>,
    cancelled: bool,
    operation: InputOperation,
    report: impl FnOnce() -> io::Result<()>,
) -> io::Result<T> {
    result.map_err(|error| {
        // Cliclack's public API cannot distinguish a bare Interrupted from a
        // terminal write of that same kind after rendering Cancel. Do not infer
        // cancellation from Interrupted alone or discard OS/custom error causes.
        if cancelled
            && error.kind() == io::ErrorKind::Interrupted
            && error.raw_os_error().is_none()
            && error.get_ref().is_none()
        {
            return match report() {
                Ok(()) => io::Error::new(
                    io::ErrorKind::Interrupted,
                    ReportedCancellation(operation.cancellation()),
                ),
                Err(source) => match operation {
                    InputOperation::Init => CliIoError::CancellationFeedback { source },
                    InputOperation::Add => CliIoError::AddCancellationFeedback { source },
                }
                .into_io(),
            };
        }
        match operation {
            InputOperation::Init => CliIoError::Input { source: error },
            InputOperation::Add => CliIoError::AddInput { source: error },
        }
        .into_io()
    })
}

pub fn finish(
    mode: Mode,
    layer_manifest: &Path,
    presentation: Presentation,
    invocation: &crate::presentation::InvocationOutput,
) -> io::Result<()> {
    let filename = layer_manifest
        .file_name()
        .unwrap_or(layer_manifest.as_os_str())
        .to_string_lossy();
    let message = presentation.success(&filename);
    if mode == Mode::Guided {
        finish_guided(layer_manifest, &message, |message| {
            invocation.begin(&mut io::stderr().lock())?;
            cliclack::outro(message)
        })
    } else {
        write_init_completion(
            layer_manifest,
            &message,
            invocation,
            &mut io::stdout().lock(),
        )
    }
}

pub(crate) fn write_init_completion(
    layer_manifest: &Path,
    message: &str,
    invocation: &crate::presentation::InvocationOutput,
    output: &mut impl Write,
) -> io::Result<()> {
    finish_output(layer_manifest, message, |message| {
        invocation.begin(output)?;
        writeln!(output, "{message}").and_then(|()| output.flush())
    })
}

fn finish_guided(
    layer_manifest: &Path,
    message: &str,
    outro: impl FnOnce(&str) -> io::Result<()>,
) -> io::Result<()> {
    outro(message).map_err(|source| {
        CliIoError::InitCompletion {
            path: layer_manifest.to_owned(),
            channel: CompletionChannel::Terminal,
            source,
        }
        .into_io()
    })
}

fn finish_output(
    layer_manifest: &Path,
    message: &str,
    write: impl FnOnce(&str) -> io::Result<()>,
) -> io::Result<()> {
    write(message).map_err(|source| {
        CliIoError::InitCompletion {
            path: layer_manifest.to_owned(),
            channel: CompletionChannel::Output,
            source,
        }
        .into_io()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::author_discovery::AuthorProvenanceKind;
    use cliclack::{StringCursor, Theme, ThemeState};

    fn theme() -> InitTheme {
        InitTheme {
            presentation: Presentation {
                decorated: false,
                basic: false,
            },
            cancelled: Arc::new(AtomicBool::new(false)),
            author: Arc::new(Mutex::new(None)),
            answers: false,
            question: Arc::new(Mutex::new(None)),
            action_completion: Arc::new(Mutex::new(None)),
        }
    }

    #[test]
    fn readme_check_action_completes_both_native_hooks_with_a_request_not_a_skip() {
        for answers in [false, true] {
            let mut theme = theme();
            theme.answers = answers;
            let _scope = ActionCompletionScope::enter(
                &theme.action_completion,
                ActionCompletion::ReadmeCheckRequested,
            );
            for value in ["", "ignored input"] {
                let mut cursor = StringCursor::default();
                cursor.extend(value);
                assert_eq!(
                    theme.format_placeholder(&ThemeState::Submit, &cursor),
                    "│  Check requested\n"
                );
                assert_eq!(
                    theme.format_input(&ThemeState::Submit, &cursor),
                    "│  Check requested\n"
                );
                assert_eq!(cursor.to_string(), value);
            }
        }
    }

    #[test]
    fn readme_check_action_leaves_active_error_and_cancel_frames_unchanged() {
        for answers in [false, true] {
            let mut theme = theme();
            theme.answers = answers;
            for state in [
                ThemeState::Active,
                ThemeState::Error("fixture correction".into()),
                ThemeState::Cancel,
            ] {
                for value in ["", "typed input"] {
                    let mut cursor = StringCursor::default();
                    cursor.extend(value);
                    let input = theme.format_input(&state, &cursor);
                    let placeholder = theme.format_placeholder(&state, &cursor);
                    let _scope = ActionCompletionScope::enter(
                        &theme.action_completion,
                        ActionCompletion::ReadmeCheckRequested,
                    );
                    assert_eq!(theme.format_input(&state, &cursor), input);
                    assert_eq!(theme.format_placeholder(&state, &cursor), placeholder);
                }
            }
        }
    }

    #[test]
    fn action_completion_scope_clears_on_early_return_and_restores_optional_skip_semantics() {
        for question in [false, true] {
            let mut theme = theme();
            theme.answers = question;
            if question {
                *theme.question.lock().unwrap() = Some(QuestionDisplay {
                    label: "Optional fixture".into(),
                    layer: "fixture".into(),
                    id: None,
                    optional: true,
                    rows: vec![],
                });
            }
            let cursor = StringCursor::default();
            let before = theme.format_placeholder(&ThemeState::Submit, &cursor);
            assert!(before.contains("Skipped"));
            let failed: io::Result<()> = (|| {
                let _scope = ActionCompletionScope::enter(
                    &theme.action_completion,
                    ActionCompletion::ReadmeCheckRequested,
                );
                assert!(
                    !theme
                        .format_placeholder(&ThemeState::Submit, &cursor)
                        .contains("Skipped")
                );
                Err(io::ErrorKind::Interrupted.into())
            })();
            assert!(failed.is_err());
            assert!(theme.action_completion.lock().unwrap().is_none());
            assert_eq!(
                theme.format_placeholder(&ThemeState::Submit, &cursor),
                before
            );
        }
    }

    #[test]
    fn nested_action_completion_scope_restores_its_previous_context() {
        let theme = theme();
        {
            let _outer = ActionCompletionScope::enter(
                &theme.action_completion,
                ActionCompletion::ReadmeCheckRequested,
            );
            {
                let _inner = ActionCompletionScope::enter(
                    &theme.action_completion,
                    ActionCompletion::ReadmeCheckRequested,
                );
            }
            assert_eq!(
                *theme.action_completion.lock().unwrap(),
                Some(ActionCompletion::ReadmeCheckRequested)
            );
        }
        assert!(theme.action_completion.lock().unwrap().is_none());
    }

    #[test]
    fn native_init_multiline_frames_preserve_trailing_blank_lines_and_prompt_context() {
        let theme = theme();
        assert_eq!(
            theme.format_intro("Initialise a layer"),
            "Initialise a layer"
        );
        assert_eq!(
            theme.format_header(&ThemeState::Active, "Author\nDeclared in project metadata"),
            "◆  Author\n│  Declared in project metadata\n"
        );
        let mut cursor = StringCursor::default();
        cursor.extend("first\nsecond\n");
        for state in [ThemeState::Submit, ThemeState::Cancel] {
            assert_eq!(
                theme.format_input(&state, &cursor),
                "│  first\n│  second\n│  \n"
            );
            assert_eq!(cursor.to_string(), "first\nsecond\n");
        }
    }

    #[test]
    fn optional_answer_empty_input_is_skipped_without_using_the_placeholder_payload() {
        let mut theme = theme();
        theme.answers = true;
        *theme.question.lock().unwrap() = Some(QuestionDisplay {
            label: "Optional answer".into(),
            layer: "rules".into(),
            id: None,
            optional: true,
            rows: vec![],
        });
        let cursor = StringCursor::default();
        assert_eq!(
            theme.format_input(&ThemeState::Submit, &cursor),
            "│  Skipped\n"
        );
        assert!(cursor.is_empty());
        theme.question.lock().unwrap().as_mut().unwrap().optional = false;
        assert_eq!(
            theme.format_input(&ThemeState::Submit, &cursor),
            "│  \"\"\n"
        );
    }

    #[test]
    fn prompt_fallback_feedback_preserves_the_actual_error_and_required_contact_correction() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("missing");
        let source = std::fs::File::open(&path).unwrap_err();
        let error = InitError::Io {
            action: "read layer manifest",
            path,
            source,
        };
        let expected = error.to_string();
        assert_eq!(answer_error_message(error, true), expected);
        for (field, value, expected) in [
            (
                "author.email",
                "bad",
                "Enter a valid author email address, such as alex@example.com.",
            ),
            (
                "author.url",
                "relative/path",
                "Enter a valid author URL with an explicit scheme, such as 'https:'.",
            ),
        ] {
            let validation = PromptValidation::default();
            assert_eq!(
                validation
                    .check(validate_answer(field, value, false), false)
                    .unwrap_err(),
                expected
            );
            assert_eq!(
                validation.finish(Ok("corrected".into())).unwrap(),
                "corrected"
            );
        }
    }

    #[test]
    fn nested_type_failures_keep_schema_facts_instead_of_claiming_nonblank_or_format() {
        let validation = PromptValidation::default();
        let error = schema::validate_value("author.email", &serde_json::json!(42)).unwrap_err();
        let schema::Error::Content(violation) = error else {
            panic!("expected a content failure")
        };
        assert_eq!(violation.instance_path, "/author/email");
        assert_eq!(violation.kind, schema::ViolationKind::Type);
        let expected = format!("Correct author email: {violation}.");
        assert_eq!(
            validation
                .check(
                    Err(InitError::Schema(schema::Error::Content(violation))),
                    false
                )
                .unwrap_err(),
            expected
        );
        assert_eq!(
            validation.finish(Ok("corrected".into())).unwrap(),
            "corrected"
        );
    }

    #[test]
    fn generic_author_format_feedback_uses_typed_format_facts_and_optional_recovery() {
        // Current contact definitions use email/uri. Exercise the compatibility
        // fallback with an explicit typed diagnostic, not a changed acceptance
        // schema or a claim that today's contact validator emits this format.
        for format in ["date-time", "future\x1b[2J\n\u{202e}"] {
            for optional in [false, true] {
                let validation = PromptValidation::default();
                let violation = schema::Violation {
                    instance_path: "/author/url".into(),
                    schema_path: "/$defs/authorUrl/format".into(),
                    keyword: "format".into(),
                    message: "the value does not match its declared format".into(),
                    kind: schema::ViolationKind::Format {
                        format: format.into(),
                    },
                };
                let feedback = validation
                    .check(
                        Err(InitError::Schema(schema::Error::Content(Box::new(
                            violation,
                        )))),
                        optional,
                    )
                    .unwrap_err();
                let suffix = if optional {
                    ", or clear the field and press Enter to skip."
                } else {
                    "."
                };
                assert_eq!(
                    feedback,
                    format!(
                        "Enter a valid author URL in {} format{suffix}",
                        display(format)
                    )
                );
                assert!(!feedback.contains(['\x1b', '\n', '\u{202e}']));
                assert!(!feedback.contains("--author"));
                assert_eq!(
                    validation.finish(Ok("corrected".into())).unwrap(),
                    "corrected"
                );
            }
        }
    }

    #[test]
    fn failed_guided_completion_reports_the_created_layer_manifest_not_cancellation() {
        let layer_manifest = Path::new("/project/shared-rules/layer.jsonc");
        let message = "Layer initialised, layer manifest created at: layer.jsonc";
        for kind in [io::ErrorKind::Interrupted, io::ErrorKind::BrokenPipe] {
            let error = finish_guided(layer_manifest, message, |delivered| {
                assert_eq!(delivered, message);
                Err(io::Error::new(kind, "outro delivery failed"))
            })
            .unwrap_err();
            assert_eq!(error.kind(), kind);
            let text = crate::diagnostics::error_message(&error);
            assert!(text.starts_with("Could not show the initialisation result in the terminal."));
            assert!(text.contains("Cause: outro delivery failed"));
            assert!(text.contains("Layer manifest 'layer.jsonc' was already created"));
            assert_eq!(text, error.to_string());
            assert!(!error.to_string().contains("No files were changed"));
            assert!(!is_reported_cancellation(&error));
        }
    }

    #[test]
    fn guided_completion_failure_escapes_its_path_and_io_detail_only() {
        let raw = "bad\u{1b}[H\r\n\t";
        let escaped = r"bad\x1b[H\r\n\t";
        let path = Path::new(raw).join("layer.json");
        let error = finish_guided(&path, "Completed", |_| {
            Err(io::Error::other(raw.to_owned()))
        })
        .unwrap_err();
        let message = error.to_string();
        assert!(
            !message.chars().any(|ch| ch.is_control() && ch != '\n'),
            "{message:?}"
        );
        assert_eq!(message.matches(escaped).count(), 1, "{message:?}");
        assert!(message.contains("Cause: bad\\x1b[H\\r\\n\\t"));
        assert!(message.contains("Layer manifest 'layer.json' was already created"));
        assert!(message.contains("was already created"));
        assert!(message.contains("Could not show the initialisation result in the terminal"));
        assert!(!message.contains("No files were changed"));
        assert!(!is_reported_cancellation(&error));
    }

    #[test]
    fn initialisation_prefix_and_partial_completion_failures_preserve_created_state_and_claim() {
        struct Bounded(usize);
        impl Write for Bounded {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                if self.0 == 0 {
                    return Err(io::ErrorKind::BrokenPipe.into());
                }
                let written = bytes.len().min(self.0);
                self.0 -= written;
                Ok(written)
            }
            fn flush(&mut self) -> io::Result<()> {
                panic!("a failed completion write must not be flushed")
            }
        }
        for remaining in [0, 1, 4] {
            let invocation = crate::presentation::InvocationOutput::new(true);
            let error = write_init_completion(
                Path::new("/project/layer.yaml"),
                "Completed",
                &invocation,
                &mut Bounded(remaining),
            )
            .unwrap_err();
            let text = crate::diagnostics::error_message(&error);
            assert!(text.contains("was already created"), "{text}");
            assert!(!text.contains("No files were changed"));
            let mut fallback = Vec::new();
            invocation.begin(&mut fallback).unwrap();
            assert!(fallback.is_empty());
        }
    }

    #[test]
    fn flag_completion_adapter_retains_created_state_without_retrying_a_failed_write() {
        let path = Path::new("/project/layer.yaml");
        let mut writes = 0;
        let error = finish_output(path, "Completed", |message| {
            writes += 1;
            assert_eq!(message, "Completed");
            Err(io::Error::from(io::ErrorKind::BrokenPipe))
        })
        .unwrap_err();
        assert_eq!(writes, 1);
        assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
        let context = error
            .get_ref()
            .unwrap()
            .downcast_ref::<CliIoError>()
            .unwrap();
        let CliIoError::InitCompletion {
            path: affected,
            channel,
            source,
        } = context
        else {
            panic!("expected typed completion");
        };
        assert_eq!(affected, path);
        assert_eq!(*channel, CompletionChannel::Output);
        assert_eq!(source.kind(), io::ErrorKind::BrokenPipe);
        assert_eq!(source.raw_os_error(), None);
        let text = crate::diagnostics::error_message(&error);
        assert!(text.starts_with("Could not report initialisation completion."));
        assert!(text.contains("'layer.yaml' was already created"));
        assert!(!text.contains("No files were changed"));
        assert!(!is_reported_cancellation(&error));
    }

    #[test]
    fn flag_completion_failure_preserves_a_native_error_code_without_assuming_its_kind() {
        let directory = tempfile::tempdir().unwrap();
        let source = std::fs::File::open(directory.path().join("missing")).unwrap_err();
        let code = source.raw_os_error();
        let kind = source.kind();
        assert!(code.is_some());
        let error = finish_output(Path::new("/project/layer.yaml"), "Completed", |_| {
            Err(source)
        })
        .unwrap_err();
        assert_eq!(error.kind(), kind);
        let context = error
            .get_ref()
            .unwrap()
            .downcast_ref::<CliIoError>()
            .unwrap();
        let CliIoError::InitCompletion { source, .. } = context else {
            panic!("expected completion context")
        };
        assert_eq!(source.raw_os_error(), code);
        assert_eq!(source.kind(), kind);
    }

    #[test]
    fn input_and_cancellation_feedback_failures_retain_typed_original_causes_and_escape_data() {
        let raw = "failure\x1b[2J\n\r\t\u{202e}";
        for cancelled in [false, true] {
            let error = if cancelled {
                finish_input::<()>(Err(io::ErrorKind::Interrupted.into()), true, || {
                    Err(io::Error::new(io::ErrorKind::BrokenPipe, raw))
                })
            } else {
                finish_input::<()>(
                    Err(io::Error::new(io::ErrorKind::UnexpectedEof, raw)),
                    false,
                    || panic!("not cancelled"),
                )
            }
            .unwrap_err();
            let context = error
                .get_ref()
                .unwrap()
                .downcast_ref::<CliIoError>()
                .unwrap();
            let source = match context {
                CliIoError::Input { source } if !cancelled => source,
                CliIoError::CancellationFeedback { source } if cancelled => source,
                other => panic!("unexpected context: {other:?}"),
            };
            assert_eq!(source.to_string(), raw);
            assert_eq!(source.kind(), error.kind());
            let body = crate::diagnostics::error_message(&error);
            assert!(body.contains(&display(raw).to_string()));
            assert!(!body.contains('\x1b'));
            assert!(!body.contains('\u{202e}'));
            assert_eq!(body.matches("No files were changed.").count(), 1);
            assert!(!is_reported_cancellation(&error));
        }
    }

    #[test]
    fn submitted_empty_inputs_show_skipped_without_changing_the_value() {
        let cursor = StringCursor::default();
        let rendered = theme().format_placeholder(&ThemeState::Submit, &cursor);
        assert!(console::strip_ansi_codes(&rendered).contains("Skipped"));
        assert!(cursor.is_empty());
    }

    #[test]
    fn answer_theme_preserves_empty_values_and_escapes_cursor_display_without_editing_it() {
        let mut answer_theme = theme();
        answer_theme.answers = true;
        let cursor = StringCursor::default();
        let submitted = answer_theme.format_placeholder(&ThemeState::Submit, &cursor);
        assert!(submitted.contains("\"\""));
        assert!(!submitted.contains("Skipped"));
        for raw in ["a\x1b[2J\n\u{202e}", "\\literal", "配置 🦀"] {
            let mut cursor = StringCursor::default();
            cursor.extend(raw);
            for state in [
                ThemeState::Active,
                ThemeState::Submit,
                ThemeState::Cancel,
                ThemeState::Error("Correct value".into()),
            ] {
                let rendered = answer_theme.format_input(&state, &cursor);
                assert!(!rendered.contains(['\x1b', '\u{202e}']));
                assert!(rendered.contains(&display(raw).to_string()), "{rendered:?}");
                assert_eq!(cursor.to_string(), raw);
            }
        }
        let mut init = theme();
        init.answers = false;
        assert!(
            init.format_placeholder(&ThemeState::Submit, &StringCursor::default())
                .contains("Skipped")
        );
    }

    #[test]
    fn question_context_is_dim_not_question_bold_or_active_selection_cyan() {
        let mut theme = theme();
        theme.answers = true;
        theme.presentation.decorated = true;
        *theme.question.lock().unwrap() = Some(QuestionDisplay {
            label: "Which variant?".into(),
            layer: "../shared-ui (rules)".into(),
            id: Some("variant".into()),
            optional: false,
            rows: vec![],
        });
        for state in [
            ThemeState::Active,
            ThemeState::Error("Correct answer".into()),
            ThemeState::Submit,
            ThemeState::Cancel,
        ] {
            let header = theme.format_header(&state, "not parsed");
            assert!(
                header.contains("\x1b[2m../shared-ui (rules)\x1b[0m"),
                "{header:?}"
            );
            assert!(header.contains("\x1b[2m · variant\x1b[0m"), "{header:?}");
            assert!(!header.contains("\x1b[1m../shared-ui"), "{header:?}");
            assert!(!header.contains("\x1b[36m../shared-ui"), "{header:?}");
        }
        let active = theme.format_header(&ThemeState::Active, "not parsed");
        assert!(
            active.contains("\x1b[1mWhich variant?\x1b[0m"),
            "{active:?}"
        );
        let selected = theme.radio_item(&ThemeState::Active, true, "primary", "");
        assert!(selected.contains("\x1b[36m"), "{selected:?}");
        theme.question.lock().unwrap().as_mut().unwrap().id = None;
        let header = theme.format_header(&ThemeState::Active, "not parsed");
        let plain = console::strip_ansi_codes(&header);
        assert!(plain.ends_with("\n│  ../shared-ui (rules)\n"), "{plain}");
        assert!(!plain.contains(['[', ']', '·']), "{plain}");
    }

    #[test]
    fn question_headers_keep_title_context_and_optional_omission_scoped() {
        let mut theme = theme();
        theme.answers = true;
        *theme.question.lock().unwrap() = Some(QuestionDisplay {
            label: display("Which variant?\x1b[2J").to_string(),
            layer: display("rules\n").to_string(),
            id: Some(display("variant\u{202e}").to_string()),
            optional: true,
            rows: vec![
                ("Skip".into(), String::new(), AnswerAction::Value(0)),
                ("Skip".into(), "Leave unanswered".into(), AnswerAction::Skip),
            ],
        });
        {
            let _scope = QuestionThemeScope(&theme.question);
            for state in [
                ThemeState::Active,
                ThemeState::Error("Correct answer".into()),
                ThemeState::Submit,
                ThemeState::Cancel,
            ] {
                let header = theme.format_header(&state, "not parsed");
                assert!(
                    header.contains("Which variant?\\x1b[2J (optional)"),
                    "{header}"
                );
                assert!(
                    header.contains("│  rules\\n · variant\\u{202e}"),
                    "{header}"
                );
                assert!(!header.contains(['\x1b', '\u{202e}', '—']));
            }
            let mut hint = StringCursor::default();
            hint.extend("Clear the field and press Enter to skip.");
            assert!(
                theme
                    .format_placeholder(&ThemeState::Submit, &hint)
                    .contains("Skipped")
            );
            for state in [
                ThemeState::Active,
                ThemeState::Error("Correct".into()),
                ThemeState::Cancel,
            ] {
                assert!(!theme.format_placeholder(&state, &hint).contains("Skipped"));
            }
            let mut explicit = StringCursor::default();
            explicit.extend("\"\"");
            let completed = theme.format_input(&ThemeState::Submit, &explicit);
            assert!(completed.contains("\"\""));
            assert!(!completed.contains("Skipped"));
            assert_eq!(
                theme.radio_item(&ThemeState::Submit, true, "Skip", ""),
                "Skip"
            );
            assert_eq!(
                theme.radio_item(&ThemeState::Submit, true, "Skip", "Leave unanswered"),
                "Skipped"
            );
        }
        assert!(theme.question.lock().unwrap().is_none());
        assert!(
            !theme
                .format_header(&ThemeState::Active, "Name")
                .contains("rules")
        );
    }

    #[test]
    fn boolean_retry_feedback_uses_the_shared_red_error_frame_not_warning_or_command_error() {
        let mut theme = theme();
        theme.answers = true;
        theme.presentation.decorated = true;
        let message = "rules / enabled: the value must be true";
        let rendered = theme.format_log(message, &theme.error_symbol());
        assert!(rendered.contains("\x1b[31m✕"));
        assert!(rendered.contains("\x1b[31m└"));
        assert!(rendered.contains("Answer rejected"));
        assert!(rendered.contains(message));
        assert!(!rendered.contains("Error:"));
        assert!(!rendered.contains('▲'));
    }

    #[test]
    fn add_cancellation_is_reported_only_after_observed_bare_interruption_and_delivered_outro() {
        let error = finish_operation_input::<()>(
            Err(io::ErrorKind::Interrupted.into()),
            true,
            InputOperation::Add,
            || Ok(()),
        )
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            "Layer addition cancelled. No files were changed."
        );
        let wrapped = crate::diagnostics::AddCommandError::Input(error);
        assert!(is_reported_cancellation(&wrapped));
        for cancelled in [false, true] {
            for error in [
                io::Error::new(io::ErrorKind::Interrupted, "custom interruption"),
                io::Error::from_raw_os_error(4),
                io::ErrorKind::UnexpectedEof.into(),
                io::ErrorKind::BrokenPipe.into(),
            ] {
                let error = finish_operation_input::<()>(
                    Err(error),
                    cancelled,
                    InputOperation::Add,
                    || panic!("not deliberate cancellation"),
                )
                .unwrap_err();
                assert!(!is_reported_cancellation(&error));
                let text = crate::diagnostics::error_message(&error);
                assert!(text.contains("Could not collect layer answers"), "{text}");
                assert!(!text.contains("initialisation"));
                assert_eq!(text.matches("No files were changed.").count(), 1);
            }
        }
        let error = finish_operation_input::<()>(
            Err(io::ErrorKind::Interrupted.into()),
            true,
            InputOperation::Add,
            || {
                Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "cancel outro failed",
                ))
            },
        )
        .unwrap_err();
        assert!(!is_reported_cancellation(&error));
        let text = crate::diagnostics::error_message(&error);
        assert!(text.contains("Layer addition was cancelled, but cancellation feedback failed."));
        assert!(text.contains("cancel outro failed"));
        assert_eq!(text.matches("No files were changed.").count(), 1);
    }

    #[test]
    fn unfinished_or_cancelled_inputs_do_not_show_skipped() {
        for state in [
            ThemeState::Active,
            ThemeState::Cancel,
            ThemeState::Error("Invalid".into()),
        ] {
            let cursor = StringCursor::default();
            assert!(
                !theme()
                    .format_placeholder(&state, &cursor)
                    .contains("Skipped")
            );
        }
    }

    #[test]
    fn non_empty_defaults_keep_the_default_value_visible() {
        let mut cursor = StringCursor::default();
        cursor.extend("my-layer (default)");
        for state in [ThemeState::Active, ThemeState::Submit] {
            assert!(
                console::strip_ansi_codes(&theme().format_placeholder(&state, &cursor))
                    .contains("my-layer (default)")
            );
        }
    }

    fn setup_failure() -> schema::Error {
        schema::validate_field("unknown", "valid").unwrap_err()
    }

    #[test]
    fn setup_failure_returns_before_the_guided_ui_is_started() {
        let expected = setup_failure();
        let error =
            collect_init_input_ready(|| Err(expected.clone()), || panic!("UI must not start"))
                .err()
                .unwrap();
        assert_eq!(error.kind(), io::ErrorKind::Other);
        assert_eq!(error.to_string(), expected.to_string());
        assert!(!error.to_string().contains("Could not collect"));
    }

    #[test]
    fn only_content_failures_request_inline_retry() {
        let validation = PromptValidation::default();
        let retry = validation
            .check(validate_metadata_value("name", "\u{85}"), false)
            .unwrap_err();
        assert_eq!(retry, "Enter a non-blank name.");
        assert!(validation.finish(Ok("corrected".into())).is_ok());

        let expected = setup_failure();
        assert!(
            validation
                .check(Err(InitError::from(expected.clone())), false)
                .is_ok()
        );
        let error = validation.finish(Ok("not accepted".into())).unwrap_err();
        assert_eq!(error.to_string(), expected.to_string());
        assert!(!error.to_string().contains("non-whitespace"));
    }

    #[test]
    fn nested_author_feedback_uses_structured_rules_and_optional_recovery_not_flags() {
        for (field, value, label, rule) in [
            ("author", "Alex <bad>", "author email", "email address"),
            (
                "author",
                "Alex (https://bad host)",
                "author URL",
                "explicit scheme",
            ),
            ("author.email", "bad", "author email", "email address"),
            (
                "author.url",
                "relative/path",
                "author URL",
                "explicit scheme",
            ),
            ("author.email", " ", "author email", "non-blank"),
            ("author.url", " ", "author URL", "non-blank"),
        ] {
            let message = PromptValidation::default()
                .check(validate_answer(field, value, true), true)
                .unwrap_err();
            for fact in [label, rule, "clear the field and press Enter to skip"] {
                assert!(message.contains(fact), "{message}");
            }
            assert!(!message.contains("--author"));
            if rule != "non-blank" {
                assert!(!message.contains("non-blank"));
            }
        }
        for field in ["author.email", "author.url"] {
            assert!(validate_answer(field, "", true).is_ok());
        }
    }

    #[test]
    fn generic_schema_content_feedback_keeps_its_rule_and_can_retry() {
        let validation = PromptValidation::default();
        let error =
            schema::validate(&serde_json::json!({"name": 42, "hydragen": "=0.1.0"})).unwrap_err();
        let expected = error.to_string();
        assert_eq!(
            validation
                .check(Err(InitError::from(error)), false)
                .unwrap_err(),
            expected
        );
        assert!(expected.contains("/name (type)"));
        assert!(!expected.contains("non-blank"));
        assert!(validation.finish(Ok("corrected".into())).is_ok());
    }

    #[test]
    fn mode_selection_covers_flags_terminals_overrides_and_ci() {
        for metadata_flags in [false, true] {
            for non_interactive in [false, true] {
                for mask in 0..8 {
                    let terminals = [mask & 1 != 0, mask & 2 != 0, mask & 4 != 0];
                    for (ci, enabled) in [
                        (None, false),
                        (Some(""), false),
                        (Some("0"), false),
                        (Some("false"), false),
                        (Some("FaLsE"), false),
                        (Some("1"), true),
                        (Some("TRUE"), true),
                        (Some("other"), true),
                    ] {
                        let expected =
                            if !metadata_flags && !non_interactive && mask == 7 && !enabled {
                                Mode::Guided
                            } else {
                                Mode::FlagOnly
                            };
                        assert_eq!(
                            Mode::select(
                                metadata_flags,
                                non_interactive,
                                terminals,
                                ci.map(OsStr::new)
                            ),
                            expected
                        );
                    }
                }
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn non_unicode_ci_values_disable_interaction() {
        use std::os::unix::ffi::OsStrExt;
        assert_eq!(
            Mode::select(false, false, [true; 3], Some(OsStr::from_bytes(b"\xff"))),
            Mode::FlagOnly
        );
    }

    #[test]
    fn only_empty_optional_answers_are_skipped() {
        assert!(validate_answer("name", "", false).is_err());
        assert!(validate_answer("author", "", true).is_ok());
        for value in [" ", "\t", "\u{2003}", "\u{85}"] {
            assert!(validate_answer("name", value, false).is_err());
            assert!(validate_answer("author", value, true).is_err());
        }
        for value in [" name ", "quoted \"value\"", "配置 🦀", "\u{feff}"] {
            assert!(validate_answer("name", value, false).is_err());
            assert!(validate_answer("author", value, true).is_ok());
            assert!(validate_answer("description", value, true).is_ok());
        }
        for value in ["shared-config", "@example/.config", "@example/_config"] {
            assert!(validate_answer("name", value, false).is_ok());
        }
    }

    #[test]
    fn invalid_answers_explain_prompt_recovery_without_changing_flag_errors() {
        for field in ["name", "author", "description"] {
            let optional = field != "name";
            let message = PromptValidation::default()
                .check(validate_answer(field, " \t", optional), optional)
                .unwrap_err();
            assert!(message.contains(field));
            assert!(message.contains("non-blank"));
            assert!(!message.contains("--"));
            assert_eq!(
                message.contains("clear the field and press Enter to skip"),
                optional
            );
            let flag_error = validate_metadata_value(field, " \t")
                .unwrap_err()
                .to_string();
            assert!(flag_error.contains(&format!("--{field}")));
        }
    }

    #[test]
    fn guided_name_policy_errors_explain_correction_without_flags() {
        for (name, cause) in [
            ("Uppercase", "uppercase"),
            (" name ", "spaces"),
            ("_config", "start"),
            (&"a".repeat(215), "214"),
        ] {
            let retry = PromptValidation::default()
                .check(validate_answer("name", name, false), false)
                .unwrap_err();
            assert!(retry.to_ascii_lowercase().contains("name"), "{retry}");
            assert!(retry.contains(cause), "{retry}");
            assert!(!retry.contains("--name"));
            assert!(!retry.contains("non-blank"));
            assert!(!retry.contains("skip"));
            let flag = validate_metadata_value("name", name)
                .unwrap_err()
                .to_string();
            assert!(flag.contains("--name"));
        }
    }

    #[test]
    fn typed_names_are_not_converted_and_uppercase_feedback_stays_relevant() {
        let retry = PromptValidation::default()
            .check(validate_answer("name", "HT001", false), false)
            .unwrap_err();
        assert_eq!(
            retry,
            "Name contains uppercase letters. Use lowercase letters."
        );
        assert!(retry.contains("uppercase"), "{retry}");
        assert!(retry.contains("lowercase"), "{retry}");
        assert!(!retry.contains("Name is invalid"), "{retry}");
        for unrelated in ["digits", "scope", "214", "dot", "hyphen", "--name"] {
            assert!(!retry.contains(unrelated), "{retry}");
        }
        for rejected in ["Café", "My_Project", " My Project "] {
            assert!(validate_answer("name", rejected, false).is_err());
        }
        for unchanged in ["my_project", "@scope/_config", "---"] {
            assert!(validate_answer("name", unchanged, false).is_ok());
        }
    }

    #[test]
    fn unrelated_validation_errors_keep_their_original_diagnostic() {
        let error = InitError::Io {
            action: "inspect layer manifest path",
            path: Path::new("example/layer.json").to_owned(),
            source: io::Error::from(io::ErrorKind::PermissionDenied),
        };
        let expected = error.to_string();
        let validation = PromptValidation::default();
        assert!(validation.check(Err(error), true).is_ok());
        assert_eq!(
            validation
                .finish(Ok("not accepted".into()))
                .unwrap_err()
                .to_string(),
            expected
        );
    }

    #[test]
    fn only_observed_bare_cancellation_with_delivered_feedback_is_reported() {
        let mut delivered = false;
        let error = finish_input::<()>(Err(io::ErrorKind::Interrupted.into()), true, || {
            delivered = true;
            Ok(())
        })
        .unwrap_err();
        assert!(delivered);
        assert!(is_reported_cancellation(&error));
        assert_eq!(
            error.to_string(),
            "Layer initialisation cancelled. No files were changed."
        );
        let error = finish_input::<()>(Err(io::ErrorKind::Interrupted.into()), true, || {
            Err(io::Error::new(io::ErrorKind::BrokenPipe, "footer failed"))
        })
        .unwrap_err();
        assert!(!is_reported_cancellation(&error));
        assert!(error.to_string().contains("cancellation feedback failed."));
        assert!(error.to_string().contains("Cause: footer failed"));
        assert!(error.to_string().contains("No files were changed"));
    }

    #[test]
    fn unrelated_interruption_eof_and_io_causes_are_not_suppressed() {
        for cancelled in [false, true] {
            let errors = [
                io::Error::new(io::ErrorKind::Interrupted, "custom input failure"),
                io::Error::from_raw_os_error(4),
                io::ErrorKind::UnexpectedEof.into(),
                io::ErrorKind::BrokenPipe.into(),
            ];
            for error in errors {
                let cause = error.to_string();
                let error = finish_input::<()>(Err(error), cancelled, || {
                    panic!("must not report cancellation")
                })
                .unwrap_err();
                assert!(!is_reported_cancellation(&error));
                assert!(error.to_string().contains(&cause));
                assert!(
                    error
                        .to_string()
                        .contains("Could not collect initialisation input")
                );
                assert!(error.to_string().contains("No files were changed"));
            }
        }
        let error = finish_input::<()>(Err(io::ErrorKind::Interrupted.into()), false, || {
            panic!("no cancellation observed")
        })
        .unwrap_err();
        assert!(!is_reported_cancellation(&error));
        assert!(error.to_string().contains("Could not collect"));
    }

    #[test]
    fn theme_uses_its_own_red_cross_and_tracks_cancel_without_claiming_delivery() {
        let mut theme = theme();
        theme.presentation.decorated = true;
        let state = ThemeState::Error("Correct this answer".into());
        let header = theme.format_header(&state, "Author");
        assert!(header.contains("\x1b[31m✕"));
        assert!(!header.contains('▲'));
        let footer = theme.format_footer_with_message(&state, "");
        assert!(footer.contains("\x1b[31m└  Correct this answer"));
        assert!(
            theme
                .format_header(&ThemeState::Active, "Name")
                .contains("\x1b[1mName")
        );
        assert!(
            theme
                .format_footer_with_message(&ThemeState::Cancel, "")
                .is_empty()
        );
        assert!(theme.cancelled.load(Ordering::Relaxed));
        let bare = io::Error::from(io::ErrorKind::Interrupted);
        assert!(!is_reported_cancellation(&bare));
        assert!(
            theme
                .state_symbol(&ThemeState::Cancel)
                .contains("\x1b[31m■")
        );
        assert!(
            theme
                .radio_item(&ThemeState::Active, true, "yaml", "")
                .contains("\x1b[36myaml")
        );
    }

    #[test]
    fn author_defaults_use_eligibility_not_name_or_entity_spelling() {
        let choices = vec![
            Choice {
                name: "Membership".into(),
                hint: "membership".into(),
                summary: "GitHub organisation".into(),
                eligible: false,
                kind: AuthorProvenanceKind::Organisation,
                emails: Vec::new(),
                urls: Vec::new(),
                records: Vec::new(),
            },
            Choice {
                name: "Declared organisation".into(),
                hint: "project".into(),
                summary: "project metadata".into(),
                eligible: true,
                kind: AuthorProvenanceKind::Unspecified,
                emails: Vec::new(),
                urls: Vec::new(),
                records: Vec::new(),
            },
        ];
        assert_eq!(author_initial(&choices), AuthorAction::Candidate(1));
        assert_eq!(author_initial(&choices[..1]), AuthorAction::EnterAnother);
        assert_eq!(author_initial(&[]), AuthorAction::EnterAnother);

        #[cfg(unix)]
        {
            use crate::author_discovery::{GitKey, GitScope, ProjectFile, Source, Status, testing};
            use std::sync::Arc;
            use std::time::{Duration, Instant};

            let records = [
                (
                    "Declared organisation",
                    Source::Project {
                        file: ProjectFile::PackageJson,
                        index: 0,
                    },
                ),
                (
                    "Corroborated organisation",
                    Source::GithubOrganization {
                        host: "github.com".into(),
                        login: "team".into(),
                    },
                ),
                (
                    "Git identity",
                    Source::Git {
                        key: GitKey::User,
                        scope: GitScope::Local,
                        index: 0,
                    },
                ),
                (
                    "Profile identity",
                    Source::GithubProfile {
                        host: "github.com".into(),
                        login: "person".into(),
                    },
                ),
                ("Account identity", Source::AccountName),
                (
                    "Membership",
                    Source::GithubOrganization {
                        host: "github.com".into(),
                        login: "other".into(),
                    },
                ),
            ];
            for first in 0..=records.len() {
                let supplied = records[first..].to_vec();
                let base = Instant::now();
                let preparation = testing::start(
                    Arc::new(move || base),
                    [
                        Box::new(move |publisher| {
                            for (name, source) in supplied {
                                assert!(publisher.publish_contacts(name, source, &[])?);
                            }
                            assert!(publisher.corroborate_origin("github.com", "team"));
                            Ok(())
                        }),
                        Box::new(|_| Ok(())),
                    ],
                )
                .unwrap();
                let until = Instant::now() + Duration::from_secs(2);
                while preparation.status() == Status::Pending && Instant::now() < until {
                    std::thread::yield_now();
                }
                let choices = testing::ready_choices(&preparation).unwrap();
                assert_eq!(
                    choices
                        .iter()
                        .map(|choice| choice.name.as_str())
                        .collect::<Vec<_>>(),
                    records[first..]
                        .iter()
                        .map(|(name, _)| *name)
                        .collect::<Vec<_>>()
                );
                assert_eq!(
                    author_initial(&choices),
                    if first < 5 {
                        AuthorAction::Candidate(0)
                    } else {
                        AuthorAction::EnterAnother
                    },
                    "first evidence tier {first}"
                );
                assert_eq!(preparation.close_and_snapshot().unwrap(), choices);
            }
        }
    }

    #[test]
    fn author_theme_uses_typed_actions_and_resets_without_changing_format_selector() {
        let theme = theme();
        *theme.author.lock().unwrap() = Some(AuthorSelectorTheme {
            rows: vec![
                (
                    "Skip".into(),
                    "package.json author".into(),
                    AuthorAction::Candidate(0),
                ),
                (
                    "Enter another author".into(),
                    "Git local user.name".into(),
                    AuthorAction::Candidate(1),
                ),
                (
                    "Enter another author".into(),
                    String::new(),
                    AuthorAction::EnterAnother,
                ),
                ("Skip".into(), String::new(), AuthorAction::Skip),
            ],
            summaries: vec!["project metadata".into(), "Git".into()],
            selected: AuthorAction::Candidate(0),
        });
        let scope = AuthorThemeScope(&theme.author);
        assert_eq!(
            theme.radio_item(&ThemeState::Submit, true, "Skip", "package.json author"),
            "Skip"
        );
        assert_eq!(
            theme.radio_item(
                &ThemeState::Submit,
                true,
                "Enter another author",
                "Git local user.name"
            ),
            "Enter another author"
        );
        assert_eq!(
            theme.radio_item(&ThemeState::Submit, true, "Skip", ""),
            "Skipped"
        );
        assert!(
            !theme
                .radio_item(&ThemeState::Submit, true, "Skip", "package.json author")
                .contains("package.json")
        );
        assert_eq!(
            theme.radio_item(&ThemeState::Active, true, "Skip", "package.json author"),
            "● Skip (project metadata)"
        );
        drop(scope);
        assert!(theme.author.lock().unwrap().is_none());
        assert_eq!(
            theme.radio_item(&ThemeState::Submit, true, "yaml", ""),
            "yaml"
        );
        assert_eq!(
            theme.radio_item(&ThemeState::Submit, true, "Skip", ""),
            "Skip"
        );
    }

    fn author_theme() -> InitTheme {
        let theme = theme();
        *theme.author.lock().unwrap() = Some(AuthorSelectorTheme {
            rows: vec![
                (
                    "Alex".into(),
                    "package.json author and Git local user.name".into(),
                    AuthorAction::Candidate(0),
                ),
                (
                    "Morgan".into(),
                    "system account name".into(),
                    AuthorAction::Candidate(1),
                ),
                (
                    "No source".into(),
                    String::new(),
                    AuthorAction::Candidate(2),
                ),
                (
                    "Enter another author".into(),
                    String::new(),
                    AuthorAction::EnterAnother,
                ),
                ("Skip".into(), String::new(), AuthorAction::Skip),
            ],
            summaries: vec![
                "project metadata and Git".into(),
                "local account".into(),
                String::new(),
            ],
            selected: AuthorAction::Candidate(0),
        });
        theme
    }

    #[test]
    fn active_author_summaries_stay_visible_and_unchanged_on_focus() {
        let theme = author_theme();
        let first_hint = "package.json author and Git local user.name";
        let render = |selected, label, hint| {
            theme.format_select_item(&ThemeState::Active, selected, label, hint)
        };
        assert_eq!(
            render(true, "Alex", first_hint),
            "│  ● Alex (project metadata and Git)\n"
        );
        assert_eq!(
            render(false, "Alex", first_hint),
            "│  ○ Alex (project metadata and Git)\n"
        );
        assert_eq!(
            render(true, "Morgan", "system account name"),
            "│  ● Morgan (local account)\n"
        );
        for label in ["Enter another author", "Skip", "No source"] {
            assert_eq!(render(true, label, ""), format!("│  ● {label}\n"));
        }
        theme.author.lock().unwrap().as_mut().unwrap().rows[4].1 = "action hint".into();
        assert_eq!(render(true, "Skip", "action hint"), "│  ● Skip\n");
        // Lookup is the exact label/hint pair, not a candidate-like label alone.
        assert_eq!(
            render(true, "Alex", "unmapped hint"),
            "│  ● Alex (unmapped hint)\n"
        );
    }

    #[test]
    fn author_details_never_leak_into_submit_cancel_or_error_rows() {
        let theme = author_theme();
        let hint = "package.json author and Git local user.name";
        for state in [ThemeState::Submit, ThemeState::Cancel] {
            assert_eq!(theme.radio_item(&state, true, "Alex", hint), "Alex");
            assert_eq!(
                theme.format_select_item(&state, true, "Alex", hint),
                "│  Alex\n"
            );
            assert!(
                theme
                    .format_select_item(&state, false, "Alex", hint)
                    .is_empty()
            );
        }
        assert_eq!(
            theme.format_select_item(&ThemeState::Error("Invalid".into()), true, "Alex", hint,),
            "│  Alex\n"
        );
        for label in ["Enter another author", "Skip"] {
            let cancelled = theme.format_select_item(&ThemeState::Cancel, true, label, "");
            assert!(!cancelled.contains('('));
        }
    }

    #[test]
    fn active_author_details_are_dim_and_other_selectors_keep_their_layout() {
        let mut author = author_theme();
        author.presentation.decorated = true;
        for selected in [false, true] {
            let rendered = author.format_select_item(
                &ThemeState::Active,
                selected,
                "Morgan",
                "system account name",
            );
            assert!(rendered.contains("\x1b[2m (local account)"));
            assert_eq!(
                console::strip_ansi_codes(&rendered),
                format!(
                    "│  {} Morgan (local account)\n",
                    if selected { "●" } else { "○" }
                )
            );
        }

        let ordinary = theme();
        for state in [ThemeState::Active, ThemeState::Submit, ThemeState::Cancel] {
            for selected in [false, true] {
                assert_eq!(
                    console::strip_ansi_codes(
                        &author.format_select_item(&state, selected, "yaml", "")
                    ),
                    ordinary.format_select_item(&state, selected, "yaml", "")
                );
            }
        }
        assert_eq!(
            ordinary.format_select_item(&ThemeState::Active, true, "toml", "ordinary hint",),
            "│  ● toml (ordinary hint)\n"
        );
    }

    #[test]
    fn inline_sources_preserve_complete_text_without_forced_line_breaks() {
        for hint in [
            "package.json author, Cargo.toml package.authors, and Git local user.name".to_owned(),
            "long-token-".repeat(24),
            "界e\u{301}".repeat(60),
        ] {
            let theme = author_theme();
            theme.author.lock().unwrap().as_mut().unwrap().rows[0].1 = hint.clone();
            theme.author.lock().unwrap().as_mut().unwrap().summaries[0] = hint.clone();
            for selected in [false, true] {
                let rendered =
                    theme.format_select_item(&ThemeState::Active, selected, "Alex", &hint);
                assert_eq!(
                    rendered,
                    format!("│  {} Alex ({hint})\n", if selected { "●" } else { "○" })
                );
                assert_eq!(rendered.lines().count(), 1);
            }
        }
    }

    #[test]
    fn stable_author_summaries_keep_names_aligned_and_completed_values_undecorated() {
        let variants = [
            (AuthorAction::Candidate(0), "Git"),
            (AuthorAction::Candidate(0), "GitHub organisation"),
            (AuthorAction::Candidate(0), "Git and GitHub organisation"),
            (AuthorAction::Candidate(0), "project metadata"),
            (AuthorAction::EnterAnother, ""),
            (AuthorAction::Skip, ""),
        ];
        for basic in [false, true] {
            for decorated in [false, true] {
                for (action, summary) in variants {
                    let mut theme = author_theme();
                    theme.presentation.basic = basic;
                    theme.presentation.decorated = decorated;
                    let (label, hint) = {
                        let mut context = theme.author.lock().unwrap();
                        let context = context.as_mut().unwrap();
                        context.summaries[0] = summary.to_owned();
                        let (label, hint, _) = context
                            .rows
                            .iter()
                            .find(|(_, _, row_action)| *row_action == action)
                            .unwrap();
                        (label.clone(), hint.clone())
                    };
                    for selected in [false, true] {
                        let output =
                            theme.format_select_item(&ThemeState::Active, selected, &label, &hint);
                        if !decorated {
                            assert!(!output.contains('\x1b'), "{output:?}");
                        }
                        let plain = console::strip_ansi_codes(&output);
                        let mut lines = plain.lines();
                        let row = lines.next().unwrap();
                        let (before_name, _) = row.split_once(&label).unwrap();
                        let name_column = console::measure_text_width(before_name);
                        assert_eq!(name_column, 5);
                        let expected_hint = if matches!(action, AuthorAction::Candidate(_)) {
                            format!(" ({summary})")
                        } else {
                            String::new()
                        };
                        assert_eq!(
                            row,
                            format!(
                                "│  {} {label}{expected_hint}",
                                if selected { "●" } else { "○" }
                            )
                        );
                        assert!(lines.next().is_none());
                    }
                    // Rendering decorates neither the raw label/hint identity
                    // nor its accepted or cancelled answer.
                    for state in [ThemeState::Submit, ThemeState::Cancel] {
                        let summary = theme.radio_item(&state, true, &label, &hint);
                        let plain = console::strip_ansi_codes(&summary);
                        let expected = match (&state, action) {
                            (ThemeState::Submit, AuthorAction::Skip) => "Skipped",
                            (ThemeState::Submit, AuthorAction::EnterAnother) => "",
                            _ => label.as_str(),
                        };
                        assert_eq!(plain, expected);
                    }
                    let context = theme.author.lock().unwrap();
                    assert!(
                        context
                            .as_ref()
                            .unwrap()
                            .rows
                            .iter()
                            .any(|row| { row == &(label.clone(), hint.clone(), action) })
                    );
                }
            }
        }
    }
}
