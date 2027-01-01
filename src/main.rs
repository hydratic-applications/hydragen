mod author_discovery;
mod badge_cli;
mod badge_clipboard;
mod badge_enforcement;
mod badge_install;
mod badge_install_command;
mod badge_install_execute;
mod badge_interrupt;
mod badge_preparation;
mod badge_process;
mod badge_provider;
mod badge_repository;
mod badge_root;
mod diagnostic_body;
mod diagnostic_layout;
mod diagnostic_paths;
mod diagnostics;
mod help;
mod interaction;
mod name_suggestion;
mod presentation;
mod question_prompts;
mod repository_identity;
mod usage_errors;

use std::error::Error;
use std::io::{self, Write};
use std::process::ExitCode;

use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand};
use hydragen::{LayerManifestFormat, Metadata, create_init, inspect_init};
use interaction::Mode;
use name_suggestion::NameSuggestion;

#[derive(Args)]
#[command(
    name = "hydragen",
    bin_name = "hydragen",
    version,
    color = clap::ColorChoice::Never,
    styles = clap::builder::Styles::plain(),
    max_term_width = 100,
    about = "A development system for shared code, configuration, and project files.",
    disable_help_subcommand = true,
    help_template = help::usage_template(),
    before_help = help::ROOT_HINT,
    after_help = help::documentation()
)]
struct Cli {
    /// Run without asking questions
    #[arg(long, global = true)]
    non_interactive: bool,

    #[command(subcommand)]
    command: Command,
}

// Keep one command factory for normal parsing, trusted diagnostic metadata, and
// explicit help. Args still derives clap's field grammar and FromArgMatches.
impl CommandFactory for Cli {
    fn command() -> clap::Command {
        help::configure(Self::augment_args(clap::Command::new("hydragen")))
    }

    fn command_for_update() -> clap::Command {
        help::configure(Self::augment_args_for_update(clap::Command::new(
            "hydragen",
        )))
    }
}

impl Parser for Cli {}

#[derive(Subcommand)]
enum Command {
    /// Set up the current directory as a layer
    Init(InitArgs),
    /// Add one or more layers to the current layer
    Add(AddArgs),
    /// Remove dependencies from the current layer
    Remove(RemoveArgs),
    /// Maintain repository support badges
    Repo(RepoArgs),
}

#[derive(Args)]
#[command(subcommand_required = true, after_help = help::documentation())]
struct RepoArgs {
    #[command(subcommand)]
    command: RepoCommand,
}

#[derive(Subcommand)]
enum RepoCommand {
    /// Install repository integrations (not yet available)
    Install(InstallArgs),
    /// Refresh stored repository metadata
    Refresh(RefreshArgs),
    /// Check stored repository metadata without edits
    Check(CheckArgs),
}

#[derive(Args)]
#[command(subcommand_required = true, after_help = help::documentation())]
struct InstallArgs {
    #[command(subcommand)]
    command: InstallCommand,
}

#[derive(Subcommand)]
enum InstallCommand {
    /// Install a support badge (not yet available)
    #[command(after_help = help::badge_install())]
    Badge {
        /// Request required-check enforcement after installation (not yet available)
        #[arg(long)]
        require_check: bool,
    },
}

#[derive(Args)]
#[command(subcommand_required = true, after_help = help::documentation())]
struct RefreshArgs {
    #[command(subcommand)]
    command: RefreshCommand,
}

#[derive(Subcommand)]
enum RefreshCommand {
    /// Refresh an existing stored-text support badge from the layer declaration
    #[command(after_help = help::badge_refresh())]
    Badge,
}

#[derive(Args)]
#[command(subcommand_required = true, after_help = help::documentation())]
struct CheckArgs {
    #[command(subcommand)]
    command: CheckCommand,
}

#[derive(Subcommand)]
enum CheckCommand {
    /// Check that a stored-text support badge matches the layer declaration
    #[command(after_help = help::badge_check())]
    Badge,
}

#[derive(Args)]
#[command(
    next_line_help = true,
    help_template = help::usage_template(),
    before_help = "",
    after_help = help::remove()
)]
struct RemoveArgs {
    /// Select declared layer names or exact stored dependency references
    #[arg(value_name = "LAYER", required = true, num_args = 1..)]
    layers: Vec<String>,
}

#[derive(Args)]
#[command(
    next_line_help = true,
    help_template = help::usage_template(),
    before_help = "",
    after_help = help::add()
)]
struct AddArgs {
    /// Supply local layer directories, relative to the current layer manifest's directory
    #[arg(value_name = "SOURCE", required = true, num_args = 1..)]
    sources: Vec<String>,

    /// Supply answers as a JSON object or from a file, without prompts
    #[arg(long, value_name = "VALUE")]
    answers: Option<std::path::PathBuf>,
}

#[derive(Args)]
#[command(
    next_line_help = true,
    help_template = help::usage_template(),
    before_help = "",
    after_help = help::init()
)]
struct InitArgs {
    /// Set the layer name (otherwise uses a safe directory-name suggestion)
    #[arg(short = 'n', long)]
    name: Option<String>,

    /// Credit a person or organisation: a name or Name <email> (URL); contacts optional
    #[arg(short = 'a', long)]
    author: Option<String>,

    /// Include an author email address (requires --author)
    #[arg(long, requires = "author")]
    author_email: Option<String>,

    /// Include an author URL with its scheme (requires --author)
    #[arg(long, requires = "author")]
    author_url: Option<String>,

    /// Describe what the layer provides or is used for
    #[arg(short = 'd', long)]
    description: Option<String>,

    /// Choose the layer manifest format (defaults to yaml, creating layer.yaml)
    #[arg(short = 'f', long, value_parser = ["yaml", "yml", "toml", "json", "jsonc"])]
    format: Option<String>,
}

fn main() -> ExitCode {
    let invocation = presentation::InvocationOutput::detect();
    let presentation = presentation::Presentation::detect();
    presentation.configure();
    let cli = match parse_cli(std::env::args_os(), presentation) {
        Ok(cli) => cli,
        Err(output) => {
            // Every parsing outcome returns here, before even resolving current_dir.
            let exit_code = if output.stderr {
                output.write_with(&invocation, &mut io::stderr().lock())
            } else {
                output.write_with(&invocation, &mut io::stdout().lock())
            };
            return ExitCode::from(exit_code);
        }
    };
    match run(cli, presentation, &invocation) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // Borrow through typed layer-context wrappers without dropping the
            // error that owns the badge session and interrupt registration.
            let original = diagnostics::original_error(error.as_ref());
            if let Some(install) = original.downcast_ref::<badge_install_command::InvocationError>()
            {
                install.warn_preparation_duplicates(presentation, &invocation);
            }
            if !interaction::is_reported_cancellation(original)
                && !original
                    .downcast_ref::<badge_install_command::InvocationError>()
                    .is_some_and(badge_install_command::InvocationError::is_reported_cancellation)
                && !original
                    .downcast_ref::<badge_install_command::init::InvocationError>()
                    .is_some_and(
                        badge_install_command::init::InvocationError::is_reported_cancellation,
                    )
            {
                let mut stderr = io::stderr().lock();
                let _ = invocation.begin(&mut stderr).and_then(|()| {
                    write!(
                        stderr,
                        "{}",
                        diagnostics::render_error(error.as_ref(), presentation)
                    )
                });
            }
            ExitCode::FAILURE
        }
    }
}

#[derive(Debug)]
struct ParseOutput {
    text: String,
    stderr: bool,
    exit_code: u8,
    fail_on_write_error: bool,
}

impl ParseOutput {
    #[cfg(test)]
    fn write_to(&self, output: &mut impl Write) -> u8 {
        self.write_with(&presentation::InvocationOutput::new(false), output)
    }

    fn write_with(
        &self,
        invocation: &presentation::InvocationOutput,
        output: &mut impl Write,
    ) -> u8 {
        if invocation
            .begin(output)
            .and_then(|()| output.write_all(self.text.as_bytes()))
            .is_err()
            && self.fail_on_write_error
        {
            1
        } else {
            self.exit_code
        }
    }
}

fn parse_cli<I, T>(
    arguments: I,
    presentation: presentation::Presentation,
) -> Result<Cli, ParseOutput>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    // Keep the built static definition: error adaptation needs its argument metadata.
    let mut command = Cli::command();
    command.build();
    command
        .try_get_matches_from_mut(arguments)
        .and_then(|mut matches| Cli::from_arg_matches_mut(&mut matches))
        .map_err(|error| {
            // Capture these before the renderer consumes the error. Help-on-missing-
            // input is not DisplayHelp: clap deliberately keeps it stderr/status 2.
            let stderr = error.use_stderr();
            let exit_code = u8::try_from(error.exit_code()).expect("clap exit code fits in u8");
            let fail_on_write_error = error.kind() == clap::error::ErrorKind::DisplayVersion;
            let text = match error.kind() {
                clap::error::ErrorKind::DisplayHelp => {
                    help::explicit(error.render().to_string(), &command, presentation)
                }
                clap::error::ErrorKind::DisplayVersion => {
                    format!("{}\n", env!("CARGO_PKG_VERSION"))
                }
                _ => usage_errors::render(error, &command, presentation),
            };
            ParseOutput {
                text,
                stderr,
                exit_code,
                fail_on_write_error,
            }
        })
}

fn run(
    cli: Cli,
    presentation: presentation::Presentation,
    invocation: &presentation::InvocationOutput,
) -> Result<(), Box<dyn Error>> {
    if let Command::Repo(RepoArgs {
        command:
            RepoCommand::Install(InstallArgs {
                command: InstallCommand::Badge { require_check },
            }),
    }) = &cli.command
    {
        return run_badge_install(
            *require_check,
            cli.non_interactive,
            presentation,
            invocation,
            std::env::current_dir,
        );
    }
    // Keep command-specific control flow and carry typed facts to shared composition.
    let directory = match &cli.command {
        Command::Add(_) => {
            std::env::current_dir().map_err(diagnostics::AddCommandError::CurrentDirectory)?
        }
        Command::Remove(arguments) => std::env::current_dir().map_err(|source| {
            diagnostics::RemoveCommandError::CurrentDirectory {
                source,
                requests: arguments.layers.clone(),
            }
        })?,
        Command::Init(_) => std::env::current_dir()
            .map_err(|source| diagnostics::CliIoError::CurrentDirectory { source }.into_io())?,
        Command::Repo(_) => std::env::current_dir().map_err(badge_cli::Error::CurrentDirectory)?,
    };
    run_in_with(
        cli,
        &directory,
        presentation,
        invocation,
        Mode::detect,
        author_discovery::Preparation::start,
        interaction::collect_init_input,
    )
}

fn run_badge_install(
    require_check: bool,
    non_interactive: bool,
    presentation: presentation::Presentation,
    invocation: &presentation::InvocationOutput,
    directory: impl FnOnce() -> io::Result<std::path::PathBuf>,
) -> Result<(), Box<dyn Error>> {
    // None, and the still-closed Some frontend gate, precede registration, cwd,
    // any local/provider helper, and every native control. No fixture selector.
    let release = badge_install::require_production_frontend().map_err(badge_cli::Error::from)?;
    badge_install_command::run_available(
        &release,
        require_check,
        non_interactive,
        presentation,
        invocation,
        directory,
    )
    .map_err(|error| Box::new(error) as Box<dyn Error>)
}

// The same boundary is injected in tests to observe *all* discovery startup,
// including file/account work that a fake git/gh executable cannot see.
#[cfg(test)]
fn run_in(
    cli: Cli,
    directory: &std::path::Path,
    presentation: presentation::Presentation,
    select_mode: impl FnOnce(bool, bool) -> Mode,
    start: impl FnOnce(&std::path::Path) -> io::Result<author_discovery::Preparation>,
    collect: impl FnOnce(
        Option<&str>,
        &interaction::GuidedSession,
        &author_discovery::Preparation,
    ) -> io::Result<interaction::InitInput>,
) -> Result<(), Box<dyn Error>> {
    run_in_with(
        cli,
        directory,
        presentation,
        &presentation::InvocationOutput::new(false),
        select_mode,
        start,
        collect,
    )
}

fn run_in_with(
    cli: Cli,
    directory: &std::path::Path,
    presentation: presentation::Presentation,
    invocation: &presentation::InvocationOutput,
    select_mode: impl FnOnce(bool, bool) -> Mode,
    start: impl FnOnce(&std::path::Path) -> io::Result<author_discovery::Preparation>,
    collect: impl FnOnce(
        Option<&str>,
        &interaction::GuidedSession,
        &author_discovery::Preparation,
    ) -> io::Result<interaction::InitInput>,
) -> Result<(), Box<dyn Error>> {
    let init_target = matches!(&cli.command, Command::Init(_));
    let result = (|| {
        match cli.command {
            Command::Remove(arguments) => {
                let mut delivery = OperationDelivery {
                    output: &mut io::stdout().lock(),
                    root: None,
                };
                let result = run_remove_delivering(
                    directory,
                    &arguments.layers,
                    presentation,
                    invocation,
                    &mut delivery,
                );
                return result.map_err(|error| match &delivery.root {
                    Some(root) => diagnostics::in_layer(Box::new(error), root, directory),
                    None => Box::new(error) as Box<dyn Error>,
                });
            }
            Command::Init(arguments) => {
                let input_flags = arguments.name.is_some()
                    || arguments.author.is_some()
                    || arguments.author_email.is_some()
                    || arguments.author_url.is_some()
                    || arguments.description.is_some()
                    || arguments.format.is_some();
                let mode = select_mode(input_flags, cli.non_interactive);
                let inspection = inspect_init(directory)?;
                diagnostics::warn_duplicates_in(
                    inspection.discovery(),
                    Some(directory),
                    directory,
                    presentation,
                    invocation,
                );
                let prepared = inspection.prepare()?;
                // Only an enabled guided badge route owns OS interrupts, and it
                // must do so before author workers can start. Ordinary routes
                // retain the injected input/discovery boundary.
                hydragen::compatibility::ensure_ready()?;
                if let Some(route) = badge_install_command::init::route(mode)? {
                    return badge_install_command::init::run(
                        route,
                        prepared,
                        presentation,
                        invocation,
                        start,
                    )
                    .map_err(|error| Box::new(error) as Box<dyn Error>);
                }
                let author = prepare_author(
                    mode,
                    directory,
                    hydragen::compatibility::ensure_ready,
                    start,
                )?;
                // Keep the theme through selection, writing, and the guided outro;
                // dropping it resets cliclack on every success or error path.
                let session = (mode == Mode::Guided)
                    .then(|| interaction::GuidedSession::install_with(presentation, invocation));
                let interaction::InitInput { metadata, format } = if mode == Mode::Guided {
                    let (default_name, preparation) = author.as_ref().expect("guided preparation");
                    collect(
                        default_name.as_deref(),
                        session.as_ref().expect("guided mode installs its theme"),
                        preparation,
                    )?
                } else {
                    let format = arguments.format.as_deref().map_or_else(
                        LayerManifestFormat::default,
                        |extension| {
                            LayerManifestFormat::ALL
                                .into_iter()
                                .find(|format| format.extension() == extension)
                                .expect("clap validates format choices")
                        },
                    );
                    interaction::InitInput {
                        metadata: flag_metadata(arguments, directory)?,
                        format,
                    }
                };
                let created = create_init(prepared, &metadata, format).inspect_err(|failure| {
                    if let Some(discovery) = &failure.discovery {
                        diagnostics::warn_duplicates_in(
                            discovery,
                            Some(directory),
                            directory,
                            presentation,
                            invocation,
                        );
                    }
                })?;
                complete_then_warn(
                    || interaction::finish(mode, &created.path, presentation, invocation),
                    || diagnostics::report_observation(&created, presentation, invocation),
                )?;
            }
            Command::Add(arguments) => {
                let mut delivery = OperationDelivery {
                    output: &mut io::stdout().lock(),
                    root: None,
                };
                let result = run_add_delivering(
                    directory,
                    &arguments.sources,
                    arguments.answers.as_deref(),
                    cli.non_interactive,
                    presentation,
                    invocation,
                    &mut delivery,
                );
                return result.map_err(|error| match &delivery.root {
                    Some(root) => diagnostics::in_layer(Box::new(error), root, directory),
                    None => Box::new(error) as Box<dyn Error>,
                });
            }
            Command::Repo(arguments) => {
                let refresh = match arguments.command {
                    RepoCommand::Install(InstallArgs {
                        command: InstallCommand::Badge { require_check },
                    }) => {
                        // Direct-directory callers retain the earliest gate and
                        // owned error lifetime; no registration can precede it.
                        return run_badge_install(
                            require_check,
                            cli.non_interactive,
                            presentation,
                            invocation,
                            || Ok(directory.to_owned()),
                        );
                    }
                    RepoCommand::Refresh(RefreshArgs {
                        command: RefreshCommand::Badge,
                    }) => true,
                    RepoCommand::Check(CheckArgs {
                        command: CheckCommand::Badge,
                    }) => false,
                };
                badge_cli::run(
                    directory,
                    refresh,
                    presentation,
                    invocation,
                    &mut io::stdout().lock(),
                )?;
            }
        }
        Ok(())
    })();
    if init_target {
        result.map_err(|source| diagnostics::in_layer(source, directory, directory))
    } else {
        result
    }
}

struct OperationDelivery<'a, W> {
    output: &'a mut W,
    root: Option<std::path::PathBuf>,
}

#[cfg(test)]
fn run_remove(
    directory: &std::path::Path,
    requests: &[String],
    presentation: presentation::Presentation,
    output: &mut impl Write,
) -> Result<(), diagnostics::RemoveCommandError> {
    run_remove_with(
        directory,
        requests,
        presentation,
        &presentation::InvocationOutput::new(false),
        output,
    )
}

#[cfg(test)]
fn run_remove_with(
    directory: &std::path::Path,
    requests: &[String],
    presentation: presentation::Presentation,
    invocation: &presentation::InvocationOutput,
    output: &mut impl Write,
) -> Result<(), diagnostics::RemoveCommandError> {
    run_remove_delivering(
        directory,
        requests,
        presentation,
        invocation,
        &mut OperationDelivery { output, root: None },
    )
}

fn run_remove_delivering(
    directory: &std::path::Path,
    requests: &[String],
    presentation: presentation::Presentation,
    invocation: &presentation::InvocationOutput,
    delivery: &mut OperationDelivery<'_, impl Write>,
) -> Result<(), diagnostics::RemoveCommandError> {
    use diagnostics::RemoveCommandError;
    let plan = hydragen::removal::prepare_remove(directory, requests).map_err(|failure| {
        for discovery in &failure.discoveries {
            diagnostics::warn_duplicates_in(
                discovery,
                failure.directory.as_deref(),
                directory,
                presentation,
                invocation,
            );
        }
        RemoveCommandError::Verification {
            failure,
            invocation: directory.to_owned(),
            requests: requests.to_vec(),
        }
    })?;
    delivery.root = plan.current().path.parent().map(std::path::Path::to_owned);
    for discovery in plan.discoveries() {
        diagnostics::warn_duplicates_in(
            discovery,
            plan.current().path.parent(),
            directory,
            presentation,
            invocation,
        );
    }
    let outcome =
        hydragen::removal::apply_remove(&plan).map_err(|source| RemoveCommandError::Apply {
            source,
            requests: requests.to_vec(),
        })?;
    let output = &mut *delivery.output;
    // A successful apply has committed replacement. Both write and flush failures
    // must retain that state rather than claim that removal changed nothing.
    complete_then_warn(
        || {
            invocation
                .begin(output)
                .and_then(|()| {
                    output.write_all(
                        presentation
                            .remove_completion_in(
                                &plan,
                                &crate::diagnostic_paths::PathContext::new(
                                    plan.current().path.parent(),
                                    Some(directory),
                                ),
                            )
                            .as_bytes(),
                    )
                })
                .and_then(|()| output.flush())
                .map_err(|source| RemoveCommandError::Completion {
                    layer: match plan.destination() {
                        hydragen::removal::RemovalDestination::Name(name) => name.clone(),
                        hydragen::removal::RemovalDestination::LayerManifest(path) => {
                            crate::diagnostic_paths::PathContext::selected(path)
                                .value(path, crate::diagnostic_paths::PathRole::FileSystem)
                                .display()
                                .to_string()
                        }
                    },
                    path: plan.current().path.clone(),
                    source,
                })
        },
        || {
            diagnostics::removal::report_completed_in(
                &outcome,
                presentation,
                invocation,
                &crate::diagnostic_paths::PathContext::new(
                    plan.current().path.parent(),
                    Some(directory),
                ),
                &mut io::stderr().lock(),
            )
        },
    )
}

/// Completion is fallible; routine warning delivery is best effort and cannot
/// run after a returned prefix, body or flush failure.
fn complete_then_warn<E>(
    completion: impl FnOnce() -> Result<(), E>,
    warning: impl FnOnce(),
) -> Result<(), E> {
    completion()?;
    warning();
    Ok(())
}

fn prepare_author(
    mode: Mode,
    directory: &std::path::Path,
    ready: impl FnOnce() -> Result<(), hydragen::layer_manifest::schema::Error>,
    start: impl FnOnce(&std::path::Path) -> io::Result<author_discovery::Preparation>,
) -> io::Result<Option<(NameSuggestion, author_discovery::Preparation)>> {
    ready().map_err(io::Error::other)?;
    if mode == Mode::FlagOnly {
        return Ok(None);
    }
    let default_name = name_suggestion::from_directory(directory).map_err(io::Error::other)?;
    let preparation = start(directory)?;
    Ok(Some((default_name, preparation)))
}

#[cfg(test)]
fn run_add(
    directory: &std::path::Path,
    sources: &[String],
    answer_file: Option<&std::path::Path>,
    non_interactive: bool,
    presentation: presentation::Presentation,
    output: &mut impl Write,
) -> Result<(), diagnostics::AddCommandError> {
    run_add_with(
        directory,
        sources,
        answer_file,
        non_interactive,
        presentation,
        &presentation::InvocationOutput::new(false),
        output,
    )
}

#[cfg(test)]
fn run_add_with(
    directory: &std::path::Path,
    sources: &[String],
    answer_file: Option<&std::path::Path>,
    non_interactive: bool,
    presentation: presentation::Presentation,
    invocation: &presentation::InvocationOutput,
    output: &mut impl Write,
) -> Result<(), diagnostics::AddCommandError> {
    run_add_delivering(
        directory,
        sources,
        answer_file,
        non_interactive,
        presentation,
        invocation,
        &mut OperationDelivery { output, root: None },
    )
}

fn run_add_delivering(
    directory: &std::path::Path,
    sources: &[String],
    answer_file: Option<&std::path::Path>,
    non_interactive: bool,
    presentation: presentation::Presentation,
    invocation: &presentation::InvocationOutput,
    delivery: &mut OperationDelivery<'_, impl Write>,
) -> Result<(), diagnostics::AddCommandError> {
    use diagnostics::{AddCommandError, AddCompletionState};
    let plan = hydragen::dependencies::prepare_add(directory, sources).map_err(|failure| {
        for discovery in &failure.discoveries {
            diagnostics::warn_duplicates_in(
                discovery,
                failure.directory.as_deref(),
                directory,
                presentation,
                invocation,
            );
        }
        AddCommandError::Verification {
            failure,
            invocation: directory.to_owned(),
        }
    })?;
    delivery.root = plan.current().path.parent().map(std::path::Path::to_owned);
    for discovery in plan.discoveries() {
        diagnostics::warn_duplicates_in(
            discovery,
            plan.current().path.parent(),
            directory,
            presentation,
            invocation,
        );
    }
    // Freeze and check saved answers before interpreting optional explicit input. Neither
    // route stages anything until required answers and all provided values are valid.
    let questions =
        hydragen::questions::prepare_questions(&plan).map_err(AddCommandError::Questions)?;
    let (session, supplied) = add_input(
        directory,
        &questions,
        answer_file,
        || Mode::detect(false, non_interactive),
        |questions| {
            let session =
                interaction::GuidedSession::install_answers_with(presentation, invocation);
            let values = question_prompts::collect(questions, &session, &plan)?;
            Ok((session, values))
        },
    )?;
    let answers =
        questions
            .complete(&supplied)
            .map_err(|failure| AddCommandError::AnswerInput {
                failure,
                origin: supplied.origin().clone(),
            })?;
    let candidate = hydragen::layer_manifest::edit::append_dependencies_and_answers(
        plan.current(),
        &plan.new_references().collect::<Vec<_>>(),
        &answers,
    )
    .map_err(|source| AddCommandError::Edit(Box::new(source)))?;
    let state = if candidate.as_bytes() == plan.current().source.as_bytes() {
        AddCompletionState::Unchanged
    } else {
        hydragen::replacement::replace_layer_manifest(&plan.current().path, candidate.as_bytes())
            .map_err(AddCommandError::Replacement)?;
        AddCompletionState::Updated
    };
    // Replacement has already committed before any completion bytes are sent.
    // Flush too: buffered writers can fail after accepting the whole message.
    let message = presentation.add_completion(&plan, &answers, state);
    deliver_add_completion_with(
        &message,
        session.is_some(),
        invocation,
        delivery.output,
        |message| cliclack::outro(message),
    )
    .map_err(|source| AddCommandError::Completion {
        state,
        layer: plan.current().metadata.name.clone(),
        path: plan.current().path.clone(),
        source,
    })
}

/// Explicit input and complete saved input bypass even guided-session installation.
/// The narrow callback seam exercises route selection without opening a terminal.
fn add_input(
    directory: &std::path::Path,
    questions: &hydragen::questions::QuestionPlan,
    file: Option<&std::path::Path>,
    mode: impl FnOnce() -> Mode,
    collect: impl FnOnce(
        &hydragen::questions::QuestionPlan,
    ) -> io::Result<(
        interaction::GuidedSession,
        hydragen::questions::SuppliedAnswers,
    )>,
) -> Result<
    (
        Option<interaction::GuidedSession>,
        hydragen::questions::SuppliedAnswers,
    ),
    diagnostics::AddCommandError,
> {
    if let Some(path) = file {
        return hydragen::questions::decode_answer_argument(directory, path)
            .map(|answers| (None, answers))
            .map_err(|error| match error {
                hydragen::questions::AnswerArgumentError::File(error) => {
                    diagnostics::AddCommandError::AnswerFile(*error)
                }
                hydragen::questions::AnswerArgumentError::Inline(error) => {
                    diagnostics::AddCommandError::AnswerInline(error)
                }
            });
    }
    if !questions.missing().is_empty() && mode() == Mode::Guided {
        return collect(questions)
            .map(|(session, answers)| (Some(session), answers))
            .map_err(diagnostics::AddCommandError::Input);
    }
    Ok((None, hydragen::questions::SuppliedAnswers::empty()))
}

#[cfg(test)]
fn deliver_add_completion(
    message: &str,
    guided: bool,
    output: &mut impl Write,
    outro: impl FnOnce(&str) -> io::Result<()>,
) -> io::Result<()> {
    deliver_add_completion_with(
        message,
        guided,
        &presentation::InvocationOutput::new(false),
        output,
        outro,
    )
}

fn deliver_add_completion_with(
    message: &str,
    guided: bool,
    invocation: &presentation::InvocationOutput,
    output: &mut impl Write,
    outro: impl FnOnce(&str) -> io::Result<()>,
) -> io::Result<()> {
    if guided {
        invocation.begin(&mut io::stderr().lock())?;
        outro(message.trim_end_matches('\n'))
    } else {
        invocation.begin(output)?;
        output
            .write_all(message.as_bytes())
            .and_then(|()| output.flush())
    }
}

fn flag_metadata(
    arguments: InitArgs,
    directory: &std::path::Path,
) -> Result<Metadata, Box<dyn Error>> {
    // Resolve defaults after mode selection: an inferred name is not a supplied flag.
    let name = match arguments.name {
        Some(name) => name,
        None => match name_suggestion::from_directory(directory)? {
            NameSuggestion::Suggested(name) => name,
            NameSuggestion::Unavailable(reason) => {
                return Err(diagnostics::CliIoError::DirectoryName {
                    directory: directory.to_owned(),
                    reason,
                }
                .into_io()
                .into());
            }
        },
    };
    let author = arguments
        .author
        .as_deref()
        .map(|text| {
            let mut author = hydragen::author::interpret(text).map_err(|source| {
                diagnostics::AuthorInputError::Invalid {
                    flag: "--author",
                    source,
                }
            })?;
            for (field, flag, explicit, captured) in [
                (
                    "author.email",
                    "--author-email",
                    arguments.author_email,
                    &mut author.email,
                ),
                (
                    "author.url",
                    "--author-url",
                    arguments.author_url,
                    &mut author.url,
                ),
            ] {
                if let Some(value) = explicit {
                    hydragen::layer_manifest::schema::validate_field(field, &value).map_err(
                        |source| diagnostics::AuthorInputError::Invalid { flag, source },
                    )?;
                    if captured.as_ref().is_some_and(|previous| previous != &value) {
                        return Err(diagnostics::AuthorInputError::Conflict { flag, field });
                    }
                    *captured = Some(value);
                }
            }
            Ok(hydragen::Author::Object(author))
        })
        .transpose()?;
    let metadata = Metadata {
        name,
        author,
        description: arguments.description,
    };
    metadata.validate()?;
    Ok(metadata)
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;
    use std::path::Path;

    fn parse_output(arguments: &[&str], decorated: bool) -> ParseOutput {
        match parse_cli(
            arguments,
            presentation::Presentation {
                decorated,
                basic: false,
            },
        ) {
            Err(output) => output,
            Ok(_) => panic!("expected a parser outcome, not operational input"),
        }
    }

    #[test]
    fn badge_graph_has_required_namespaces_recursive_help_and_no_help_commands() {
        let paths: &[&[&str]] = &[
            &["repo"],
            &["repo", "install"],
            &["repo", "refresh"],
            &["repo", "check"],
            &["repo", "install", "badge"],
            &["repo", "refresh", "badge"],
            &["repo", "check", "badge"],
        ];
        for decorated in [false, true] {
            for path in paths {
                let mut arguments = vec!["hydragen"];
                arguments.extend_from_slice(path);
                for flag in ["--help", "-h"] {
                    let mut help_args = arguments.clone();
                    help_args.push(flag);
                    let output = parse_output(&help_args, decorated);
                    let plain = console::strip_ansi_codes(&output.text);
                    assert_eq!(output.exit_code, 0, "{help_args:?}: {plain}");
                    assert!(!output.stderr);
                    assert!(
                        plain.contains(&format!("hydragen {}", path.join(" "))),
                        "{plain}"
                    );
                    assert_eq!(output.text.contains('\x1b'), decorated);
                }
                let mut invalid = arguments.clone();
                invalid.push("--unknown");
                let output = parse_output(&invalid, decorated);
                assert_eq!(output.exit_code, 2);
                assert!(output.stderr);
                assert!(!console::strip_ansi_codes(&output.text).contains("subcommand"));
                assert!(
                    console::strip_ansi_codes(&output.text)
                        .contains(&format!("hydragen {}", path.join(" ")))
                );
                if path.len() < 3 {
                    let output = parse_output(&arguments, decorated);
                    assert_eq!(output.exit_code, 2);
                    assert!(output.stderr);
                    assert!(output.text.contains("command"));
                }
                let mut invalid = arguments;
                invalid.push("help");
                assert_eq!(parse_output(&invalid, decorated).exit_code, 2);
            }
        }
        fn inspect(command: &clap::Command) {
            assert!(command.find_subcommand("help").is_none());
            for child in command.get_subcommands() {
                inspect(child);
            }
        }
        inspect(&Cli::command());
    }

    #[test]
    fn badge_authority_is_install_only_and_interaction_control_is_global() {
        for task in ["install", "refresh", "check"] {
            let base = ["hydragen", "repo", task, "badge"];
            for position in 1..=base.len() {
                let mut arguments = base.to_vec();
                arguments.insert(position, "--non-interactive");
                let cli = Cli::try_parse_from(arguments).unwrap();
                assert!(cli.non_interactive);
            }
            let mut require = base.to_vec();
            require.push("--require-check");
            if task == "install" {
                assert!(Cli::try_parse_from(require).is_ok());
            } else {
                let output = parse_output(&require, false);
                assert_eq!(output.exit_code, 2);
                assert!(output.stderr);
            }
            let mut retired = base.to_vec();
            retired.push("--refresh-only");
            assert_eq!(parse_output(&retired, false).exit_code, 2);
        }
        for args in [
            vec!["hydragen", "repo", "--require-check", "install", "badge"],
            vec!["hydragen", "repo", "install", "--require-check", "badge"],
        ] {
            assert_eq!(parse_output(&args, false).exit_code, 2);
        }
    }

    #[test]
    fn install_availability_refuses_before_cwd_and_interrupt_registration() {
        for require_check in [false, true] {
            let error = run_badge_install(
                require_check,
                false,
                presentation::Presentation {
                    decorated: false,
                    basic: false,
                },
                &presentation::InvocationOutput::new(false),
                || panic!("closed availability must precede cwd"),
            )
            .unwrap_err();
            assert!(error.is::<badge_cli::Error>());
            assert!(
                diagnostics::error_message(error.as_ref()).contains("No repository was inspected")
            );
        }
    }

    #[test]
    fn interim_badge_installation_refuses_without_any_operational_callback() {
        for enforcement in [false, true] {
            let mut arguments = vec!["hydragen", "repo", "install", "badge"];
            if enforcement {
                arguments.push("--require-check");
            }
            let cli = Cli::try_parse_from(arguments).unwrap();
            let error = run_in(
                cli,
                Path::new("/does-not-exist/invalid-layer"),
                presentation::Presentation {
                    decorated: false,
                    basic: false,
                },
                |_, _| panic!("install must not select prompts"),
                |_| panic!("install must not prepare author discovery"),
                |_, _, _| panic!("install must not collect input"),
            )
            .unwrap_err();
            assert!(error.is::<badge_cli::Error>());
            let text = diagnostics::error_message(error.as_ref());
            assert!(text.contains("not yet available"));
            assert!(text.contains("No repository was inspected"));
        }
    }

    #[test]
    fn root_missing_input_and_explicit_help_keep_distinct_streams_and_statuses() {
        for decorated in [false, true] {
            let root = parse_output(&["hydragen"], decorated);
            assert_eq!(root.exit_code, 2);
            assert!(root.stderr);
            assert!(
                root.text.contains("Error: A command is required."),
                "{}",
                root.text
            );
            for detail in [
                "Usage: hydragen",
                "Commands:",
                "init",
                "add",
                "remove",
                "repo",
                "--help",
            ] {
                assert!(
                    console::strip_ansi_codes(&root.text).contains(detail),
                    "{detail}: {}",
                    root.text
                );
            }
            let global_only = parse_output(&["hydragen", "--non-interactive"], decorated);
            assert_eq!(global_only.exit_code, 2);
            assert!(global_only.stderr);
            assert!(global_only.text.contains("requires a command"));
            assert!(console::strip_ansi_codes(&global_only.text).contains("Usage: hydragen"));
            assert!(!global_only.text.contains("Could not parse"));

            for arguments in [
                vec!["hydragen", "--help"],
                vec!["hydragen", "-h"],
                vec!["hydragen", "init", "--help"],
                vec!["hydragen", "init", "-h"],
                vec!["hydragen", "add", "--help"],
                vec!["hydragen", "add", "-h"],
                vec!["hydragen", "remove", "--help"],
                vec!["hydragen", "remove", "-h"],
                vec!["hydragen", "--non-interactive", "--help"],
                vec!["hydragen", "init", "--non-interactive", "-h"],
                vec!["hydragen", "--non-interactive", "add", "--help"],
                vec!["hydragen", "--version"],
                vec!["hydragen", "-V"],
            ] {
                let output = parse_output(&arguments, decorated);
                assert_eq!(output.exit_code, 0, "{arguments:?}");
                assert!(!output.stderr, "{arguments:?}");
                assert!(!output.text.contains("Error:"));
                if arguments
                    .iter()
                    .any(|argument| ["--version", "-V"].contains(argument))
                {
                    assert_eq!(output.text, format!("{}\n", env!("CARGO_PKG_VERSION")));
                } else {
                    assert!(output.text.contains("hydragen"));
                    assert_eq!(output.text.contains('\x1b'), decorated);
                }
                assert!(output.text.ends_with('\n'));
            }
        }
    }

    #[test]
    fn command_context_never_uses_untrusted_argv_zero() {
        for tail in [
            vec![],
            vec!["--help"],
            vec!["--version"],
            vec!["--non-interactive"],
            vec!["init", "--nme"],
            vec!["add"],
            vec!["add", "--unknown"],
        ] {
            let mut arguments = vec!["untrusted\x1b[2J\nname"];
            arguments.extend(tail.iter().copied());
            let output = parse_output(&arguments, false);
            assert!(!output.text.contains("untrusted"), "{}", output.text);
            assert!(!output.text.contains('\x1b'));
            if tail == ["--version"] {
                assert_eq!(output.text, format!("{}\n", env!("CARGO_PKG_VERSION")));
            } else {
                assert!(output.text.contains("hydragen"));
            }
        }
    }

    #[test]
    fn removed_help_commands_follow_the_shared_parser_failure_route() {
        for decorated in [false, true] {
            for arguments in [
                vec!["hydragen", "help"],
                vec!["hydragen", "help", "add"],
                vec!["hydragen", "help", "init"],
            ] {
                let output = parse_output(&arguments, decorated);
                let plain = console::strip_ansi_codes(&output.text);
                assert_eq!(output.exit_code, 2);
                assert!(output.stderr);
                assert!(plain.contains("Unrecognized command 'help'"), "{plain}");
                assert!(plain.contains("Usage: hydragen [OPTIONS] <COMMAND>"));
                assert!(plain.contains("[ARGS]"));
                assert!(!plain.contains("Documentation:"));
                assert!(!plain.contains(help::DOCUMENTATION_URL));
                assert!(plain.ends_with("'hydragen --help'.\n"));
            }
        }
        let mut command = Cli::command();
        assert!(command.find_subcommand("help").is_none());
        assert_eq!(
            command
                .try_get_matches_from_mut(["hydragen", "add"])
                .unwrap_err()
                .kind(),
            clap::error::ErrorKind::MissingRequiredArgument,
        );
        assert!(Cli::try_parse_from(["hydragen", "init"]).is_ok());
        assert!(Cli::try_parse_from(["hydragen", "init", "unexpected"]).is_err());
    }

    #[test]
    fn unknown_commands_retain_actual_tokens_streams_and_status_with_familiar_wording() {
        for decorated in [false, true] {
            for token in ["notreal", "render", "ad", "bad\x1b[2J\ncommand"] {
                let output = parse_output(&["hydragen", token], decorated);
                let plain = console::strip_ansi_codes(&output.text);
                let escaped = hydragen::diagnostic_text::display(token);
                assert!(
                    plain.contains(&format!("Unrecognized command '{escaped}'.")),
                    "{plain}"
                );
                assert!(!plain.contains("subcommand"), "{plain}");
                assert_eq!(output.exit_code, 2);
                assert!(output.stderr);
                assert_eq!(output.text.contains('\x1b'), decorated);
                assert!(plain.contains("Usage: hydragen [OPTIONS] <COMMAND>"));
                assert!(plain.ends_with("'hydragen --help'.\n"));
                if token == "ad" {
                    assert!(plain.contains("Tip: Did you mean 'add'?"));
                }
            }
        }
    }

    #[test]
    fn successful_parse_does_not_rewrite_argument_values() {
        let raw = "./配置 🦀\\literal\\n\x1b[2J\npath";
        let cli = parse_cli(
            ["hydragen", "add", raw],
            presentation::Presentation {
                decorated: false,
                basic: false,
            },
        )
        .unwrap_or_else(|error| panic!("{}", error.text));
        assert!(matches!(cli.command, Command::Add(AddArgs { sources, .. }) if sources == [raw]));
        let cli = parse_cli(
            ["hydragen", "remove", raw],
            presentation::Presentation {
                decorated: false,
                basic: false,
            },
        )
        .unwrap_or_else(|error| panic!("{}", error.text));
        assert!(matches!(cli.command, Command::Remove(RemoveArgs { layers }) if layers == [raw]));
    }

    #[test]
    fn answer_file_option_is_long_only_add_scoped_and_parser_first() {
        let cli = Cli::try_parse_from([
            "hydragen",
            "add",
            "../rules",
            "--answers",
            "raw file.json",
            "--non-interactive",
        ])
        .unwrap();
        assert!(cli.non_interactive);
        let Command::Add(args) = cli.command else {
            panic!("expected add")
        };
        assert_eq!(args.sources, ["../rules"]);
        assert_eq!(args.answers.as_deref(), Some(Path::new("raw file.json")));
        let mut root = Cli::command();
        root.build();
        let add = root.find_subcommand("add").unwrap();
        let option = add
            .get_arguments()
            .find(|arg| arg.get_id() == "answers")
            .unwrap();
        assert_eq!(option.get_short(), None);
        assert!(!option.is_global_set());
        for arguments in [
            vec!["hydragen", "add", "../rules", "--answers"],
            vec!["hydragen", "add", "--answers", "missing.json"],
            vec!["hydragen", "init", "--answers", "missing.json"],
            vec!["hydragen", "--answers", "missing.json", "add", "../rules"],
            vec!["hydragen", "add", "../rules", "--answers-json", "{}"],
            vec!["hydragen", "add", "--answers", "{malformed"],
            vec![
                "hydragen",
                "add",
                "../rules",
                "--answers",
                "one",
                "--answers",
                "two",
            ],
        ] {
            let output = parse_output(&arguments, false);
            assert_eq!(output.exit_code, 2, "{arguments:?}: {}", output.text);
            assert!(output.stderr);
            assert!(!output.text.contains("Could not read"));
            assert!(!output.text.contains("No files were changed"));
        }
        let output = parse_output(
            &["hydragen", "add", "--answers", "missing.json", "--help"],
            false,
        );
        assert_eq!(output.exit_code, 0);
        assert!(!output.stderr);
        assert!(output.text.contains("--answers <VALUE>"));
        let raw = " \t\r\n {\"rules\":{\"q\":\" value \"}}\n";
        let cli = Cli::try_parse_from(["hydragen", "add", "../rules", "--answers", raw]).unwrap();
        let Command::Add(args) = cli.command else {
            panic!("expected add");
        };
        assert_eq!(args.answers.unwrap().as_os_str(), std::ffi::OsStr::new(raw));
    }

    #[test]
    fn init_short_options_populate_the_existing_fields_and_mix_with_long_options() {
        for (short, long, value) in [
            ("-n", "--name", "example"),
            ("-a", "--author", "  Équipe 🦀  "),
            ("-d", "--description", "  Shared \"setup\"\n  "),
            ("-f", "--format", "toml"),
        ] {
            let parse = |flag| {
                let cli = Cli::try_parse_from(["hydragen", "init", flag, value]).unwrap();
                let Command::Init(arguments) = cli.command else {
                    panic!("expected init");
                };
                (
                    arguments.name,
                    arguments.author,
                    arguments.description,
                    arguments.format,
                )
            };
            assert_eq!(parse(short), parse(long), "{short}");
        }
        let cli = Cli::try_parse_from([
            "hydragen",
            "init",
            "-n",
            "example",
            "--author",
            "Alex",
            "-d",
            "Shared setup",
            "--format",
            "toml",
        ])
        .unwrap();
        let Command::Init(arguments) = cli.command else {
            panic!("expected init");
        };
        assert_eq!(arguments.name.as_deref(), Some("example"));
        assert_eq!(arguments.author.as_deref(), Some("Alex"));
        assert_eq!(arguments.description.as_deref(), Some("Shared setup"));
        assert_eq!(arguments.format.as_deref(), Some("toml"));

        let cli = Cli::try_parse_from([
            "hydragen",
            "init",
            "-a",
            "Alex",
            "--author-email",
            "alex@example.com",
            "--author-url",
            "https://example.com",
        ])
        .unwrap();
        assert!(matches!(cli.command, Command::Init(arguments)
            if arguments.author.as_deref() == Some("Alex")
            && arguments.author_email.as_deref() == Some("alex@example.com")
            && arguments.author_url.as_deref() == Some("https://example.com")));
    }

    #[test]
    fn init_short_options_keep_clap_value_repeat_and_scope_rules() {
        use clap::error::ErrorKind;
        for (short, long, value) in [
            ("-n", "--name", "example"),
            ("-a", "--author", "Alex"),
            ("-d", "--description", "Shared setup"),
            ("-f", "--format", "toml"),
        ] {
            for flag in [short, long] {
                assert_eq!(
                    Cli::try_parse_from(["hydragen", "init", flag])
                        .err()
                        .unwrap()
                        .kind(),
                    ErrorKind::InvalidValue,
                );
                for other in [short, long] {
                    assert_eq!(
                        Cli::try_parse_from(["hydragen", "init", flag, value, other, value])
                            .err()
                            .unwrap()
                            .kind(),
                        ErrorKind::ArgumentConflict,
                    );
                }
            }
            for arguments in [
                vec!["hydragen", short, value],
                vec!["hydragen", "add", short, value],
            ] {
                assert_eq!(
                    Cli::try_parse_from(arguments).err().unwrap().kind(),
                    ErrorKind::UnknownArgument,
                );
            }
        }
        assert_eq!(
            Cli::try_parse_from(["hydragen", "init", "-f", "invalid"])
                .err()
                .unwrap()
                .kind(),
            ErrorKind::InvalidValue,
        );
        for (flag, value) in [
            ("--author-email", "alex@example.com"),
            ("--author-url", "https://example.com"),
        ] {
            assert_eq!(
                Cli::try_parse_from(["hydragen", "init", flag, value])
                    .err()
                    .unwrap()
                    .kind(),
                ErrorKind::MissingRequiredArgument,
            );
        }
    }

    #[test]
    fn contact_and_interaction_controls_remain_long_only_and_lowercase_v_is_unsupported() {
        let mut root = Cli::command();
        root.build();
        let init = root.find_subcommand("init").unwrap();
        for id in ["author_email", "author_url", "non_interactive"] {
            let argument = init.get_arguments().find(|arg| arg.get_id() == id).unwrap();
            assert_eq!(argument.get_short(), None, "{id}");
            assert!(
                argument
                    .get_all_short_aliases()
                    .unwrap_or_default()
                    .is_empty()
            );
        }
        let output = parse_output(&["hydragen", "-v"], false);
        assert_eq!(output.exit_code, 2);
        assert!(output.stderr);
        assert!(output.text.contains("'-v'"));
    }

    #[cfg(unix)]
    #[test]
    fn invalid_utf8_is_a_parser_outcome_not_an_args_unicode_panic() {
        use std::os::unix::ffi::OsStringExt;
        let arguments = [
            std::ffi::OsString::from("hydragen"),
            std::ffi::OsString::from("add"),
            std::ffi::OsString::from_vec(vec![b'.', b'/', 0xff]),
        ];
        let output = match parse_cli(
            arguments,
            presentation::Presentation {
                decorated: false,
                basic: false,
            },
        ) {
            Err(output) => output,
            Ok(_) => panic!("String-valued sources must reject invalid UTF-8"),
        };
        assert!(output.stderr);
        assert_eq!(output.exit_code, 2);
        assert!(
            output.text.starts_with("Error: Invalid UTF-8"),
            "{}",
            output.text
        );
        assert!(output.text.contains("Usage: hydragen add"));
    }

    struct FailingOutput {
        remaining: usize,
        fail_flush: bool,
    }

    #[test]
    fn version_output_write_failure_returns_failure_without_changing_other_parse_statuses() {
        for (arguments, expected) in [
            (vec!["hydragen", "--version"], 1),
            (vec!["hydragen", "-V"], 1),
            (vec!["hydragen", "--help"], 0),
            (vec!["hydragen", "add"], 2),
        ] {
            let output = parse_output(&arguments, false);
            assert_eq!(
                output.write_to(&mut FailingOutput {
                    remaining: 0,
                    fail_flush: false
                }),
                expected,
                "{arguments:?}"
            );
            assert_eq!(output.write_to(&mut Vec::new()), output.exit_code);
            let invocation = presentation::InvocationOutput::new(true);
            assert_eq!(
                output.write_with(
                    &invocation,
                    &mut FailingOutput {
                        remaining: 0,
                        fail_flush: false
                    }
                ),
                expected
            );
            let mut fallback = Vec::new();
            invocation.begin(&mut fallback).unwrap();
            assert!(fallback.is_empty());
        }
    }

    impl Write for FailingOutput {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.remaining == 0 {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            let count = bytes.len().min(self.remaining);
            self.remaining -= count;
            Ok(count)
        }

        fn flush(&mut self) -> io::Result<()> {
            if self.fail_flush {
                Err(io::ErrorKind::BrokenPipe.into())
            } else {
                Ok(())
            }
        }
    }

    #[test]
    fn init_completion_prefix_body_and_flush_failures_suppress_observation_warning() {
        for (remaining, fail_flush) in [(0, false), (12, false), (usize::MAX, true)] {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join("layer.yaml");
            std::fs::write(&path, "name: app\n").unwrap();
            let created = hydragen::CreatedLayerManifest {
                path: path.clone(),
                observation: Err(hydragen::LayerManifestError::Io {
                    action: "inspect layer manifest path",
                    path: path.clone(),
                    source: io::ErrorKind::PermissionDenied.into(),
                }),
            };
            let invocation = presentation::InvocationOutput::new(true);
            let presentation = presentation::Presentation {
                decorated: false,
                basic: false,
            };
            let mut warnings = Vec::new();
            let error = complete_then_warn(
                || {
                    interaction::write_init_completion(
                        &path,
                        &presentation.success("layer.yaml"),
                        &invocation,
                        &mut FailingOutput {
                            remaining,
                            fail_flush,
                        },
                    )
                },
                || {
                    diagnostics::report_observation_to(
                        &created,
                        presentation,
                        &invocation,
                        &mut warnings,
                    )
                },
            )
            .unwrap_err();
            assert!(
                warnings.is_empty(),
                "routine warnings must not follow failed completion"
            );
            assert!(diagnostics::error_message(&error).contains("was already created"));
            let mut fallback = Vec::new();
            invocation.begin(&mut fallback).unwrap();
            assert!(
                fallback.is_empty(),
                "one opening attempt even after partial failure"
            );
            assert_eq!(std::fs::read_to_string(path).unwrap(), "name: app\n");
        }
    }

    #[test]
    fn removal_completion_failure_suppresses_a_proven_cleanup_warning() {
        for (remaining, fail_flush) in [(0, false), (12, false), (usize::MAX, true)] {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join("layer.json");
            std::fs::write(&path,
                r#"{"name":"app","hydragen":"=0.0.1","dependencies":["./absent",false],"answers":{"./absent":{"secret":"private"}}}"#,
            ).unwrap();
            let plan =
                hydragen::removal::prepare_remove(root.path(), &["./absent".into()]).unwrap();
            assert_eq!(plan.cleanup_limitations().len(), 1);
            let outcome = hydragen::removal::apply_remove(&plan).unwrap();
            let invocation = presentation::InvocationOutput::new(true);
            let presentation = presentation::Presentation {
                decorated: false,
                basic: false,
            };
            let mut warnings = Vec::new();
            let mut output = FailingOutput {
                remaining,
                fail_flush,
            };
            let result = complete_then_warn(
                || {
                    invocation
                        .begin(&mut output)
                        .and_then(|()| {
                            output.write_all(presentation.remove_completion(&plan).as_bytes())
                        })
                        .and_then(|()| output.flush())
                },
                || {
                    diagnostics::removal::report_completed(
                        &outcome,
                        presentation,
                        &invocation,
                        &mut warnings,
                    )
                },
            );
            assert!(result.is_err());
            assert!(warnings.is_empty());
            assert_eq!(outcome.state(), hydragen::removal::RemovalState::Replaced);
            let saved: serde_json::Value =
                serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
            assert_eq!(saved["dependencies"], serde_json::json!([false]));
            assert_eq!(saved["answers"]["./absent"]["secret"], "private");
        }
    }

    #[test]
    fn shared_completion_gate_flushes_before_best_effort_warning_on_the_same_invocation() {
        use std::cell::RefCell;
        use std::rc::Rc;
        struct Events {
            name: &'static str,
            events: Rc<RefCell<Vec<&'static str>>>,
            bytes: Vec<u8>,
        }
        impl Write for Events {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                self.events.borrow_mut().push(self.name);
                self.bytes.extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                assert_eq!(self.name, "completion", "warnings must not add a flush");
                self.events.borrow_mut().push("flush");
                Ok(())
            }
        }
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("layer.json");
        std::fs::write(
            &path,
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["./absent",false],"answers":{"./absent":{}}}"#,
        )
        .unwrap();
        let plan = hydragen::removal::prepare_remove(root.path(), &["./absent".into()]).unwrap();
        let outcome = hydragen::removal::apply_remove(&plan).unwrap();
        let invocation = presentation::InvocationOutput::new(true);
        let presentation = presentation::Presentation {
            decorated: false,
            basic: false,
        };
        let events = Rc::new(RefCell::new(Vec::new()));
        let mut output = Events {
            name: "completion",
            events: events.clone(),
            bytes: Vec::new(),
        };
        let mut warning = Events {
            name: "warning",
            events: events.clone(),
            bytes: Vec::new(),
        };
        complete_then_warn(
            || {
                invocation
                    .begin(&mut output)
                    .and_then(|()| {
                        output.write_all(presentation.remove_completion(&plan).as_bytes())
                    })
                    .and_then(|()| output.flush())
            },
            || {
                diagnostics::removal::report_completed(
                    &outcome,
                    presentation,
                    &invocation,
                    &mut warning,
                )
            },
        )
        .unwrap();
        let events = events.borrow();
        assert!(
            events.iter().position(|event| *event == "flush").unwrap()
                < events.iter().position(|event| *event == "warning").unwrap()
        );
        assert_eq!(output.bytes, b"\nRemoved ./absent from app.\n");
        let warning = String::from_utf8(warning.bytes).unwrap();
        assert!(warning.starts_with("Warning: Removal completed;"));
        assert!(warning.contains("unresolved surviving"));
        assert_eq!(warning.matches("layer.json").count(), 1);
        assert!(!warning.contains("private"));
    }

    #[test]
    fn remove_completion_write_and_flush_failures_retain_already_updated_state() {
        for (remaining, fail_flush) in [(0, false), (12, false), (usize::MAX, true)] {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join("layer.yaml");
            std::fs::write(&path,
                "name: app\nhydragen: =0.0.1\ndependencies: [../absent]\nanswers:\n  ../absent:\n    obsolete: false\n"
            ).unwrap();
            let error = run_remove(
                root.path(),
                &["../absent".into()],
                presentation::Presentation {
                    decorated: false,
                    basic: false,
                },
                &mut FailingOutput {
                    remaining,
                    fail_flush,
                },
            )
            .unwrap_err();
            assert!(matches!(&error,
                diagnostics::RemoveCommandError::Completion { source, .. }
                if source.kind() == io::ErrorKind::BrokenPipe
            ));
            let message = diagnostics::error_message(&error);
            assert!(message.contains("was already updated"), "{message}");
            assert!(message.contains("'layer.yaml' was already updated"));
            assert!(!message.contains("No files were changed"));
            assert!(!message.contains("cancel"));
            assert_eq!(
                std::fs::read_to_string(path).unwrap(),
                "name: app\nhydragen: =0.0.1\n"
            );
            assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
        }
    }

    #[test]
    fn remove_delivery_shares_one_opening_attempt_even_when_prefix_output_fails() {
        for fail_prefix in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join("layer.yaml");
            std::fs::write(
                &path,
                "name: app\nhydragen: =0.0.1\ndependencies: [../absent]\n",
            )
            .unwrap();
            let invocation = presentation::InvocationOutput::new(true);
            let presentation = presentation::Presentation {
                decorated: false,
                basic: false,
            };
            if fail_prefix {
                let error = run_remove_with(
                    root.path(),
                    &["../absent".into()],
                    presentation,
                    &invocation,
                    &mut FailingOutput {
                        remaining: 0,
                        fail_flush: false,
                    },
                )
                .unwrap_err();
                assert!(diagnostics::error_message(&error).contains("was already updated"));
            } else {
                let mut output = Vec::new();
                run_remove_with(
                    root.path(),
                    &["../absent".into()],
                    presentation,
                    &invocation,
                    &mut output,
                )
                .unwrap();
                assert_eq!(output, b"\nRemoved ../absent from app.\n");
            }
            let mut fallback = Vec::new();
            invocation.begin(&mut fallback).unwrap();
            assert!(
                fallback.is_empty(),
                "later diagnostics must not repeat the gap"
            );
            assert_eq!(
                std::fs::read_to_string(path).unwrap(),
                "name: app\nhydragen: =0.0.1\n"
            );
        }
    }

    #[test]
    fn remove_syntax_and_help_return_before_any_operational_callback() {
        for arguments in [
            vec!["hydragen", "remove"],
            vec!["hydragen", "remove", "--force"],
            vec!["hydragen", "remove", "-h"],
            vec!["hydragen", "remove", "--help"],
            vec!["hydragen", "help", "remove"],
        ] {
            let parsed = parse_cli(
                arguments.clone(),
                presentation::Presentation {
                    decorated: false,
                    basic: false,
                },
            );
            let Err(output) = parsed else {
                panic!("unexpected operational route");
            };
            assert_eq!(
                output.stderr,
                arguments.len() < 3
                    || arguments.contains(&"--force")
                    || arguments.contains(&"help")
            );
            assert!(!output.text.contains('\x1b'));
            if arguments.contains(&"help") {
                assert!(output.text.contains("Unrecognized command 'help'"));
                assert!(output.text.contains("[ARGS]"));
            } else {
                assert!(output.text.contains("hydragen remove"));
            }
        }
    }

    #[test]
    fn remove_dispatch_never_selects_interaction_or_starts_author_work() {
        for arguments in [
            vec!["hydragen", "remove", "../absent"],
            vec!["hydragen", "--non-interactive", "remove", "../absent"],
            vec!["hydragen", "remove", "../absent", "--non-interactive"],
        ] {
            let root = tempfile::tempdir().unwrap();
            // A failure exercises dispatch without writing completion to test stdout.
            std::fs::write(
                root.path().join("layer.yaml"),
                "name: app\nhydragen: =0.0.1\n",
            )
            .unwrap();
            let cli = Cli::try_parse_from(arguments).unwrap();
            let error = run_in(
                cli,
                root.path(),
                presentation::Presentation {
                    decorated: false,
                    basic: false,
                },
                |_, _| panic!("remove cannot select a guided mode"),
                |_| panic!("remove cannot start author preparation"),
                |_, _, _| panic!("remove cannot collect input"),
            )
            .unwrap_err();
            let body = diagnostics::error_message(error.as_ref());
            assert!(
                body.starts_with(
                    "Could not remove '../absent': it is not a dependency of this layer."
                ),
                "{body}"
            );
            assert!(
                body.contains(
                    "Tip: Check the name, or copy an entry from dependencies in 'layer.yaml'."
                ),
                "{body}"
            );
            assert_eq!(body.matches("No files were changed.").count(), 1);
            assert_eq!(
                std::fs::read_to_string(root.path().join("layer.yaml")).unwrap(),
                "name: app\nhydragen: =0.0.1\n"
            );
        }
    }

    #[test]
    fn add_completion_failures_retain_committed_or_noop_state() {
        for kind in ["added", "formatted", "noop"] {
            for (remaining, fail_flush) in [(0, false), (12, false), (usize::MAX, true)] {
                let root = tempfile::tempdir().unwrap();
                let app = root.path().join("app");
                let dependency = root.path().join("rules");
                std::fs::create_dir(&app).unwrap();
                std::fs::create_dir(&dependency).unwrap();
                std::fs::write(
                    dependency.join("layer.yaml"),
                    "name: rules\nhydragen: '=0.0.1'\n",
                )
                .unwrap();
                let path = app.join("layer.yaml");
                let original = match kind {
                    "noop" => "name: app\nhydragen: =0.0.1\ndependencies:\n  - ../rules\n",
                    "formatted" => {
                        "name: app\nhydragen: '=0.0.1'\ndependencies: [../rules] # normalize\n"
                    }
                    _ => "name: app\nhydragen: '=0.0.1'\n",
                };
                std::fs::write(&path, original).unwrap();
                let invocation = presentation::InvocationOutput::new(true);
                let failure = run_add_with(
                    &app,
                    &["../rules".into()],
                    None,
                    false,
                    presentation::Presentation {
                        decorated: false,
                        basic: false,
                    },
                    &invocation,
                    &mut FailingOutput {
                        remaining,
                        fail_flush,
                    },
                )
                .unwrap_err();
                let mut fallback = Vec::new();
                invocation.begin(&mut fallback).unwrap();
                assert!(
                    fallback.is_empty(),
                    "completion prefix/partial/flush failure must not start another gap"
                );
                let diagnostics::AddCommandError::Completion { state, source, .. } = &failure
                else {
                    panic!("unexpected error: {failure}");
                };
                assert_eq!(source.kind(), io::ErrorKind::BrokenPipe);
                let message = failure.to_string();
                if kind == "noop" {
                    assert_eq!(*state, diagnostics::AddCompletionState::Unchanged);
                    assert!(message.contains("was not updated"));
                    assert!(!message.contains("was already updated"));
                    assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
                } else {
                    assert_eq!(*state, diagnostics::AddCompletionState::Updated);
                    assert!(message.contains("was already updated"));
                    assert!(message.contains("'layer.yaml' was already updated"));
                    assert!(!message.contains("No files were changed"));
                    let loaded = hydragen::discover(&app).unwrap().load().unwrap();
                    assert_eq!(loaded.document["dependencies"][0], "../rules");
                    assert_eq!(
                        std::fs::read_to_string(&path).unwrap(),
                        "name: app\nhydragen: =0.0.1\ndependencies:\n  - ../rules\n"
                    );
                }
                assert_eq!(
                    std::fs::read_to_string(dependency.join("layer.yaml")).unwrap(),
                    "name: rules\nhydragen: '=0.0.1'\n"
                );
                assert_eq!(std::fs::read_dir(&app).unwrap().count(), 1);
            }
        }
    }

    #[test]
    fn answer_completion_write_and_flush_failures_preserve_combined_answer_only_and_noop_state() {
        for kind in ["combined", "answer-only", "formatted", "noop"] {
            for (remaining, fail_flush) in [(0, false), (12, false), (usize::MAX, true)] {
                let root = tempfile::tempdir().unwrap();
                let app = root.path().join("app");
                let rules = root.path().join("rules");
                std::fs::create_dir(&app).unwrap();
                std::fs::create_dir(&rules).unwrap();
                std::fs::write(
                    rules.join("layer.json"),
                    r#"{"name":"rules","hydragen":"=0.0.1","questions":{"q":{"type":"boolean"}}}"#,
                )
                .unwrap();
                let mut document = serde_json::json!({"name":"app","hydragen":concat!("=", env!("CARGO_PKG_VERSION"))});
                if kind != "combined" {
                    document["dependencies"] = serde_json::json!(["../rules"]);
                }
                if matches!(kind, "formatted" | "noop") {
                    document["answers"] = serde_json::json!({"../rules":{"q":false}});
                }
                let path = app.join("layer.json");
                let original = if kind == "noop" {
                    "{\n  \"name\": \"app\",\n  \"hydragen\": \"=0.0.1\",\n  \"dependencies\": [\n    \"../rules\"\n  ],\n  \"answers\": {\n    \"../rules\": {\n      \"q\": false\n    }\n  }\n}\n".to_owned()
                } else {
                    document.to_string()
                };
                std::fs::write(&path, &original).unwrap();
                let input = root.path().join("answers.json");
                std::fs::write(&input, r#"{"../rules":{"q":false}}"#).unwrap();
                let error = run_add(
                    &app,
                    &["../rules".into()],
                    Some(&input),
                    false,
                    presentation::Presentation {
                        decorated: false,
                        basic: false,
                    },
                    &mut FailingOutput {
                        remaining,
                        fail_flush,
                    },
                )
                .unwrap_err();
                let diagnostics::AddCommandError::Completion { state, source, .. } = &error else {
                    panic!("unexpected error: {error}");
                };
                assert_eq!(source.kind(), io::ErrorKind::BrokenPipe);
                assert_eq!(
                    *state,
                    if kind == "noop" {
                        diagnostics::AddCompletionState::Unchanged
                    } else {
                        diagnostics::AddCompletionState::Updated
                    }
                );
                let message = error.to_string();
                assert_eq!(
                    message.contains("was already updated"),
                    kind != "noop",
                    "{message}"
                );
                assert!(!message.contains("No files were changed"));
                if kind == "noop" {
                    assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
                }
                let saved = hydragen::discover(&app).unwrap().load().unwrap().document;
                assert_eq!(saved["answers"]["../rules"]["q"], false);
                assert_eq!(saved["dependencies"], serde_json::json!(["../rules"]));
                assert_eq!(
                    std::fs::read_to_string(&input).unwrap(),
                    r#"{"../rules":{"q":false}}"#
                );
                assert_eq!(
                    std::fs::read_to_string(rules.join("layer.json")).unwrap(),
                    r#"{"name":"rules","hydragen":"=0.0.1","questions":{"q":{"type":"boolean"}}}"#
                );
                assert_eq!(std::fs::read_dir(&app).unwrap().count(), 1);
            }
        }
    }

    #[test]
    fn add_input_only_collects_missing_no_file_answers_under_shared_eligibility() {
        use std::cell::Cell;
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        let rules = root.path().join("rules");
        std::fs::create_dir(&app).unwrap();
        std::fs::create_dir(&rules).unwrap();
        std::fs::write(
            app.join("layer.json"),
            r#"{"name":"app","hydragen":"=0.0.1"}"#,
        )
        .unwrap();
        std::fs::write(
            rules.join("layer.json"),
            r#"{"name":"rules","hydragen":"=0.0.1","questions":{"q":{"type":"boolean"}}}"#,
        )
        .unwrap();
        let plan = hydragen::dependencies::prepare_add(&app, &["../rules".into()]).unwrap();
        let questions = hydragen::questions::prepare_questions(&plan).unwrap();
        for non_interactive in [false, true] {
            for mask in 0..8 {
                for ci in [
                    None,
                    Some(std::ffi::OsStr::new("true")),
                    Some(std::ffi::OsStr::new("false")),
                ] {
                    let collects = Cell::new(0);
                    let mode = Mode::select(
                        false,
                        non_interactive,
                        [mask & 1 != 0, mask & 2 != 0, mask & 4 != 0],
                        ci,
                    );
                    let result = add_input(
                        &app,
                        &questions,
                        None,
                        || mode,
                        |frozen| {
                            assert_eq!(frozen.missing().len(), 1);
                            collects.set(collects.get() + 1);
                            // Observe the route before installing a theme or reading input.
                            Err(io::Error::other("observed collector"))
                        },
                    );
                    assert_eq!(collects.get(), usize::from(mode == Mode::Guided));
                    assert_eq!(result.is_err(), mode == Mode::Guided);
                    if let Err(error) = &result {
                        assert!(matches!(error, diagnostics::AddCommandError::Input(_)));
                        let body = diagnostics::error_message(error);
                        assert!(body.starts_with("Could not complete the command."));
                        assert!(body.contains("Cause: observed collector"));
                        assert!(body.contains("Check the reported cause before retrying"));
                    }
                    assert_eq!(
                        std::fs::read_to_string(app.join("layer.json")).unwrap(),
                        r#"{"name":"app","hydragen":"=0.0.1"}"#
                    );
                    assert_eq!(std::fs::read_dir(&app).unwrap().count(), 1);
                }
            }
        }
        let input = root.path().join("answers.json");
        for content in ["{}", r#"{"../rules":{"q":false}}"#, "bad JSON"] {
            std::fs::write(&input, content).unwrap();
            let result = add_input(
                &app,
                &questions,
                Some(&input),
                || panic!("file input must not even select guided eligibility"),
                |_| panic!("file input must never install a session"),
            );
            if content != "bad JSON" {
                let (session, supplied) = result.unwrap();
                assert!(session.is_none());
                assert_eq!(questions.complete(&supplied).is_ok(), content != "{}");
            } else {
                assert!(matches!(
                    result,
                    Err(diagnostics::AddCommandError::AnswerFile(_))
                ));
            }
        }
        for content in ["{}", r#"{"../rules":{"q":false}}"#, "{bad JSON"] {
            let result = add_input(
                &app,
                &questions,
                Some(Path::new(content)),
                || panic!("inline input must not select guided eligibility"),
                |_| panic!("inline input must never install a session"),
            );
            if content != "{bad JSON" {
                let (session, supplied) = result.unwrap();
                assert!(session.is_none());
                assert_eq!(
                    supplied.origin(),
                    &hydragen::questions::SuppliedAnswerOrigin::Inline
                );
                assert_eq!(questions.complete(&supplied).is_ok(), content != "{}");
            } else {
                assert!(matches!(
                    result,
                    Err(diagnostics::AddCommandError::AnswerInline(_))
                ));
            }
        }
        std::fs::write(
            app.join("layer.json"),
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["../rules"],"answers":{"../rules":{"q":false}}}"#,
        )
        .unwrap();
        let plan = hydragen::dependencies::prepare_add(&app, &["../rules".into()]).unwrap();
        let questions = hydragen::questions::prepare_questions(&plan).unwrap();
        let (session, answers) = add_input(
            &app,
            &questions,
            None,
            || panic!("complete saved answers need no input-mode selection"),
            |_| panic!("complete saved answers must never install a session"),
        )
        .unwrap();
        assert!(session.is_none());
        assert!(questions.complete(&answers).is_ok());
    }

    #[test]
    fn guided_add_completion_uses_only_the_outro_and_preserves_returned_io_failures() {
        let message = "Saved answers for ../rules (rules) to app.\n";
        let mut stdout = Vec::new();
        let mut deliveries = 0;
        deliver_add_completion(message, true, &mut stdout, |actual| {
            deliveries += 1;
            assert_eq!(actual, "Saved answers for ../rules (rules) to app.");
            Ok(())
        })
        .unwrap();
        assert!(stdout.is_empty());
        assert_eq!(deliveries, 1);
        let source = deliver_add_completion(message, true, &mut stdout, |_| {
            Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "outro write failed",
            ))
        })
        .unwrap_err();
        let error = diagnostics::AddCommandError::Completion {
            state: diagnostics::AddCompletionState::Updated,
            layer: "app".into(),
            path: "/app/layer.yaml".into(),
            source,
        };
        assert!(!interaction::is_reported_cancellation(&error));
        assert!(error.to_string().contains("was already updated"));
        assert!(!error.to_string().contains("No files were changed"));
        assert!(stdout.is_empty());
        deliver_add_completion(message, false, &mut stdout, |_| {
            panic!("compact execution has no outro")
        })
        .unwrap();
        assert_eq!(stdout, message.as_bytes());
    }

    #[test]
    fn compact_completion_accepts_successful_write_and_flush_before_later_failure() {
        let message = "Added rules to app.\n";
        let mut output = FailingOutput {
            remaining: message.len(),
            fail_flush: false,
        };
        let guided_calls = std::cell::Cell::new(0);
        let outro = |_: &str| -> io::Result<()> {
            guided_calls.set(guided_calls.get() + 1);
            Ok(())
        };
        deliver_add_completion(message, false, &mut output, outro).unwrap();
        assert_eq!(output.remaining, 0);
        assert_eq!(guided_calls.get(), 0);
        // Guided delivery can still succeed with an exhausted stdout writer:
        // it must use the supplied terminal callback instead.
        deliver_add_completion(message, true, &mut output, outro).unwrap();
        assert_eq!(guided_calls.get(), 1);
        // The writer has now exhausted its allowance: a new delivery must retain
        // the output cause rather than claim the previous delivery did not commit.
        let source = deliver_add_completion(message, false, &mut output, outro).unwrap_err();
        assert_eq!(
            guided_calls.get(),
            1,
            "failed compact completion must not fall back to guided feedback"
        );
        let error = diagnostics::AddCommandError::Completion {
            state: diagnostics::AddCompletionState::Updated,
            layer: "app".into(),
            path: "/app/layer.yaml".into(),
            source,
        };
        assert_eq!(
            error
                .source()
                .unwrap()
                .downcast_ref::<io::Error>()
                .unwrap()
                .kind(),
            io::ErrorKind::BrokenPipe
        );
        let body = diagnostics::error_message(&error);
        assert!(body.starts_with("Could not report completion for 'app'."));
        assert!(body.contains("was already updated"));
        assert!(!body.contains("No files were changed"));
    }

    #[test]
    fn add_verification_carries_invocation_context_without_changing_the_library_failure() {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        let nested = app.join("nested");
        let target = root.path().join("layer-b");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::create_dir(&target).unwrap();
        std::fs::write(app.join("layer.yaml"), "name: app\nhydragen: '=0.0.1'\n").unwrap();
        let mut output = Vec::new();
        let error = run_add(
            &nested,
            &["../layer-b".into()],
            None,
            false,
            presentation::Presentation {
                decorated: false,
                basic: false,
            },
            &mut output,
        )
        .unwrap_err();
        let diagnostics::AddCommandError::Verification {
            failure,
            invocation,
        } = &error
        else {
            panic!("unexpected error: {error}");
        };
        assert_eq!(invocation, &nested);
        assert_eq!(
            failure.directory.as_deref(),
            Some(app.canonicalize().unwrap().as_path())
        );
        assert!(
            error
                .source()
                .unwrap()
                .downcast_ref::<hydragen::dependencies::AddFailure>()
                .is_some()
        );
        let text = error.to_string();
        assert!(text.starts_with("No layer manifest found in '../layer-b'."));
        assert!(text.contains(&format!(
            "Paths are relative to layer root '{}'.",
            hydragen::diagnostic_text::display(failure.directory.as_ref().unwrap().display())
        )));
        assert!(output.is_empty());
        assert_eq!(
            std::fs::read_to_string(app.join("layer.yaml")).unwrap(),
            "name: app\nhydragen: '=0.0.1'\n"
        );
        assert_eq!(std::fs::read_dir(&target).unwrap().count(), 0);
    }

    #[test]
    fn add_help_wraps_and_usage_requires_sources_without_path_flag() {
        for width in [40, 80, 100] {
            let mut command = Cli::command();
            command.build();
            let help = command
                .find_subcommand("add")
                .unwrap()
                .clone()
                .term_width(width)
                .render_long_help()
                .to_string();
            for line in help.lines() {
                assert!(
                    line.trim() == help::DOCUMENTATION_URL || line.len() <= width,
                    "width {width}: {line:?}"
                );
            }
            let prose = help.split_whitespace().collect::<Vec<_>>().join(" ");
            for phrase in [
                "./, ../, or absolute paths",
                "not the directory where you run the command",
                "without stopping at Git boundaries",
                "stored unchanged",
                "without prompts",
                "Relative answer-file paths",
                "not supported yet",
                "Comments are not retained",
            ] {
                assert!(prose.contains(phrase), "{phrase}: {help}");
            }
            assert!(!help.contains("--path"));
            assert!(!help.contains('\x1b'));
        }
        assert!(Cli::try_parse_from(["hydragen", "add"]).is_err());
        for arguments in [
            vec!["hydragen", "--non-interactive", "add", "../rules"],
            vec!["hydragen", "add", "../rules", "--non-interactive"],
        ] {
            let cli = Cli::try_parse_from(arguments).unwrap();
            assert!(cli.non_interactive);
            assert!(
                matches!(cli.command, Command::Add(AddArgs { sources, .. }) if sources == ["../rules"])
            );
        }
    }

    fn help_at_width(width: usize, init: bool, long: bool) -> String {
        let mut root = Cli::command();
        root.build();
        let mut command = if init {
            root.find_subcommand("init").unwrap().clone()
        } else {
            root
        }
        .term_width(width);
        if long {
            command.render_long_help().to_string()
        } else {
            command.render_help().to_string()
        }
    }

    #[test]
    fn remove_help_wraps_plain_prose_with_next_line_arguments_and_no_answer_tutorial() {
        for width in [40, 80, 100] {
            let mut root = Cli::command();
            root.build();
            let mut command = root
                .find_subcommand("remove")
                .unwrap()
                .clone()
                .term_width(width);
            let help = command.render_long_help().to_string();
            for line in help.lines() {
                assert!(
                    line.trim() == help::DOCUMENTATION_URL
                        || console::measure_text_width(line) <= width,
                    "width {width}: {line:?}"
                );
            }
            let prose = help.split_whitespace().collect::<Vec<_>>().join(" ");
            for phrase in [
                "match exactly",
                "sources are unavailable or names are ambiguous",
                "whole batch without changes",
                "saved answer groups belonging only to them",
                "Source directories and content files are left alone",
                "always prompt-free",
                "comments are not retained",
            ] {
                assert!(prose.contains(phrase), "{phrase}: {help}");
            }
            assert!(help.contains("<LAYER>...\n"));
            assert!(help.contains("  hydragen remove shared-rules tooling\n"));
            assert!(!help.contains("--answers"));
            assert!(!help.contains('\x1b'));
        }
    }

    #[test]
    fn help_wraps_prose_and_preserves_content_at_review_widths() {
        for width in [40, 80, 100] {
            for init in [false, true] {
                for long in [false, true] {
                    let help = help_at_width(width, init, long);
                    for line in help.lines() {
                        assert!(
                            line.trim() == help::DOCUMENTATION_URL
                                || console::measure_text_width(line) <= width,
                            "width {width}: {line:?}"
                        );
                    }
                    assert!(!help.contains('\x1b'));
                    assert!(help.contains("Usage:"));
                    let prose = help.split_whitespace().collect::<Vec<_>>().join(" ");
                    assert!(prose.contains("--non-interactive"));
                    if init {
                        for phrase in [
                            "Choose the layer manifest format (defaults to yaml, creating layer.yaml)",
                            "Set the layer name",
                            "current directory name",
                            "With no input flags, init asks for the layer details.",
                            "With any input flag, init runs without follow-up questions:",
                            "--name, --author, --author-email, --author-url, --description, or --format.",
                            "Prompts require stdin, stdout, and stderr to be terminals.",
                            "CI or --non-interactive disables prompts.",
                            "Without a suggestion, enter a name at the prompt or supply --name.",
                            "Explicit names are kept unchanged.",
                            "Author and description are optional.",
                            "omitted metadata stays absent.",
                            "a name or Name <email> (URL); contacts optional",
                            "requires --author",
                            "defaults to yaml (layer.yaml)",
                        ] {
                            assert!(prose.contains(phrase), "{phrase}: {help}");
                        }
                        for retired in [
                            "Included contacts may become public",
                            "older binaries",
                            "GitHub email suggestions",
                            "214 characters",
                        ] {
                            assert!(!prose.contains(retired), "{retired}: {help}");
                        }
                        assert!(help.contains("-n, --name <NAME>\n"));
                        assert!(help.contains("-a, --author <AUTHOR>\n"));
                        assert!(help.contains("--author-email <AUTHOR_EMAIL>\n"));
                        assert!(help.contains("--author-url <AUTHOR_URL>\n"));
                        assert!(help.contains("-d, --description <DESCRIPTION>\n"));
                        assert!(help.contains("-f, --format <FORMAT>\n"));
                        assert!(prose.contains("yaml, yml, toml, json, jsonc"));
                        let authored = help::init().to_string();
                        let examples = authored
                            .split("Examples:")
                            .nth(1)
                            .unwrap()
                            .split("\n\nInput:")
                            .next()
                            .unwrap();
                        assert!(help.contains(examples), "examples changed: {help}");
                    }
                }
            }
        }
    }

    #[test]
    fn help_keeps_an_unbreakable_token_without_exempting_other_prose() {
        let token = "x".repeat(60);
        let help = clap::Command::new("test")
            .term_width(40)
            .after_help(format!(
                "Short words before {token} and ordinary words after it."
            ))
            .render_help()
            .to_string();
        assert!(help.contains(&token), "{help}");
        for line in help.lines().filter(|line| line.len() > 40) {
            assert_eq!(line.trim(), token);
        }
    }

    #[test]
    fn explicit_names_bypass_directory_defaults_but_still_validate() {
        let arguments = |name: &str| InitArgs {
            name: Some(name.to_owned()),
            author: None,
            author_email: None,
            author_url: None,
            description: None,
            format: None,
        };
        assert_eq!(
            flag_metadata(arguments("explicit"), Path::new("/"))
                .unwrap()
                .name,
            "explicit"
        );
        assert!(flag_metadata(arguments(""), Path::new("valid-directory")).is_err());
        assert_eq!(
            flag_metadata(
                arguments("@example/_config"),
                Path::new("Invalid Directory")
            )
            .unwrap()
            .name,
            "@example/_config"
        );
        for name in ["Shared-Config", " shared-config ", "配置", "_config"] {
            let error = flag_metadata(arguments(name), Path::new("valid-directory")).unwrap_err();
            assert!(error.to_string().contains("--name"));
        }
    }

    #[test]
    fn production_route_starts_no_discovery_for_flags_or_disabled_interaction() {
        use std::cell::Cell;
        for arguments in [
            vec!["hydragen", "init"],
            vec!["hydragen", "init", "--name", "explicit"],
            vec!["hydragen", "init", "--author", " Explicit author "],
            vec![
                "hydragen",
                "init",
                "--author",
                "Explicit author",
                "--author-email",
                "a@example.com",
            ],
            vec![
                "hydragen",
                "init",
                "--author",
                "Explicit author",
                "--author-url",
                "https://example.com",
            ],
            vec!["hydragen", "init", "--description", "description"],
            vec!["hydragen", "init", "--format", "json"],
            vec!["hydragen", "init", "-n", "explicit"],
            vec!["hydragen", "init", "-a", " Explicit author "],
            vec!["hydragen", "init", "-d", "description"],
            vec!["hydragen", "init", "-f", "yaml"],
        ] {
            for non_interactive in [false, true] {
                for terminals in [
                    [true; 3],
                    [false, true, true],
                    [true, false, true],
                    [true, true, false],
                ] {
                    for ci in [None, Some(std::ffi::OsStr::new("true"))] {
                        let parent = tempfile::tempdir().unwrap();
                        let directory = tempfile::Builder::new()
                            .prefix("layer")
                            .rand_bytes(0)
                            .tempdir_in(parent.path())
                            .unwrap();
                        let starts = Cell::new(0);
                        let mut cli = Cli::try_parse_from(&arguments).unwrap();
                        cli.non_interactive = non_interactive;
                        let guided = arguments.len() == 2
                            && !non_interactive
                            && terminals == [true; 3]
                            && ci.is_none();
                        let result = run_in(
                            cli,
                            directory.path(),
                            presentation::Presentation {
                                decorated: false,
                                basic: true,
                            },
                            |flags, non_interactive| {
                                Mode::select(flags, non_interactive, terminals, ci)
                            },
                            |actual| {
                                assert_eq!(actual, directory.path());
                                starts.set(starts.get() + 1);
                                Err(io::Error::other("observed discovery startup"))
                            },
                            |_, _, _| panic!("injected startup never returns a handle"),
                        );
                        assert_eq!(
                            starts.get(),
                            usize::from(guided),
                            "{arguments:?}, {terminals:?}, {ci:?}"
                        );
                        if guided {
                            let error = result.unwrap_err();
                            let body = diagnostics::error_message(error.as_ref());
                            assert!(body.starts_with("Could not complete the command."));
                            assert!(body.contains("Cause: observed discovery startup"));
                            assert!(body.contains("Check the reported cause before retrying"));
                            assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 0);
                        } else {
                            result.unwrap();
                            assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn early_exit_boundaries_never_start_discovery() {
        use std::cell::Cell;
        let starts = Cell::new(0);
        let parent = tempfile::tempdir().unwrap();
        let directory = tempfile::Builder::new()
            .prefix("layer")
            .rand_bytes(0)
            .tempdir_in(parent.path())
            .unwrap();
        for arguments in [
            vec!["hydragen", "--help"],
            vec!["hydragen", "init", "--help"],
            vec!["hydragen", "add", "--help"],
            vec!["hydragen", "help"],
            vec!["hydragen", "help", "add"],
            vec!["hydragen", "notreal"],
            vec!["hydragen", "render"],
            vec!["hydragen", "remove", "--help"],
            vec!["hydragen", "help", "remove"],
            vec!["hydragen", "--version"],
            vec!["hydragen", "init", "--unknown"],
            vec!["hydragen", "init", "--format", "invalid"],
            vec!["hydragen", "init", "--author-email", "a@example.com"],
            vec!["hydragen", "init", "--author-url", "https://example.com"],
            vec!["hydragen", "add"],
            vec!["hydragen", "add", "--unknown"],
            vec!["hydragen", "remove"],
            vec!["hydragen", "remove", "--unknown"],
        ] {
            let dispatched = parse_cli(
                arguments,
                presentation::Presentation {
                    decorated: false,
                    basic: true,
                },
            )
            .map(|cli| {
                run_in(
                    cli,
                    directory.path(),
                    presentation::Presentation {
                        decorated: false,
                        basic: true,
                    },
                    |_, _| Mode::Guided,
                    |_| {
                        starts.set(starts.get() + 1);
                        Err(io::Error::other("unexpected discovery startup"))
                    },
                    |_, _, _| panic!("early argument exits cannot prompt"),
                )
            });
            assert!(dispatched.is_err());
        }
        std::fs::write(directory.path().join("layer.json"), "occupied").unwrap();
        let error = run_in(
            Cli::try_parse_from(["hydragen", "init"]).unwrap(),
            directory.path(),
            presentation::Presentation {
                decorated: false,
                basic: true,
            },
            |_, _| Mode::Guided,
            |_| {
                starts.set(starts.get() + 1);
                panic!("preflight must precede startup")
            },
            |_, _, _| panic!("preflight must precede input"),
        )
        .unwrap_err();
        let body = diagnostics::error_message(error.as_ref());
        assert!(body.starts_with("This directory already has a layer manifest (layer.json)."));
        assert!(body.contains("it won’t overwrite an existing one"));
        let error = prepare_author(
            Mode::Guided,
            Path::new("valid-directory"),
            || {
                Err(hydragen::layer_manifest::schema::Error::Setup {
                    message: "injected readiness failure".into(),
                    detail: None,
                })
            },
            |_| {
                starts.set(starts.get() + 1);
                panic!("schema readiness must precede startup")
            },
        )
        .err()
        .expect("injected readiness failure");
        let body = diagnostics::error_message(&error);
        assert!(body.starts_with("Internal layer manifest schema error."));
        assert!(body.contains("injected readiness failure"));
        assert!(body.contains("changing valid input will not resolve it"));
        assert_eq!(body.matches("No files were changed.").count(), 1);
        assert_eq!(starts.get(), 0);
        assert_eq!(
            std::fs::read_to_string(directory.path().join("layer.json")).unwrap(),
            "occupied"
        );
    }

    #[test]
    fn add_dispatch_bypasses_init_mode_selection_preparation_and_prompts() {
        let directory = tempfile::tempdir().unwrap();
        let result = run_in(
            Cli::try_parse_from(["hydragen", "add", "../source"]).unwrap(),
            directory.path(),
            presentation::Presentation {
                decorated: false,
                basic: true,
            },
            |_, _| panic!("add must not select an init input route"),
            |_| panic!("add must not start author discovery"),
            |_, _, _| panic!("add must not collect init input"),
        );
        let error = result.unwrap_err();
        assert!(matches!(
            error.downcast_ref::<diagnostics::AddCommandError>(),
            Some(diagnostics::AddCommandError::Verification { .. })
        ));
        assert!(
            diagnostics::error_message(error.as_ref())
                .starts_with("No layer manifest found in this directory or its parents.")
        );
        assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 0);
    }

    #[test]
    fn guided_preparation_starts_once_with_or_without_a_directory_suggestion() {
        use std::cell::Cell;
        for (name, expected) in [
            ("Uppercase", Some("uppercase")),
            (" layer ", Some("layer")),
            ("配置", None),
            (".tmp-layer", None),
            ("/", None),
        ] {
            let starts = Cell::new(0);
            let error = prepare_author(
                Mode::Guided,
                Path::new(name),
                || Ok(()),
                |directory| {
                    assert_eq!(directory, Path::new(name));
                    starts.set(starts.get() + 1);
                    Err(io::Error::other("observed startup"))
                },
            )
            .err()
            .expect("the injected preparation fails");
            assert_eq!(error.to_string(), "observed startup");
            assert_eq!(starts.get(), 1);
            assert_eq!(
                name_suggestion::from_directory(Path::new(name))
                    .unwrap()
                    .as_deref(),
                expected
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn guided_route_passes_the_actual_optional_default_without_blocking_collection() {
        use std::cell::Cell;
        use std::sync::Arc;
        use std::time::Instant;

        for (name, expected) in [("HT001", Some("ht001")), (".hidden", None)] {
            let parent = tempfile::tempdir().unwrap();
            let directory = parent.path().join(name);
            std::fs::create_dir(&directory).unwrap();
            let starts = Cell::new(0);
            let collections = Cell::new(0);
            let error = run_in(
                Cli::try_parse_from(["hydragen", "init"]).unwrap(),
                &directory,
                presentation::Presentation {
                    decorated: false,
                    basic: true,
                },
                |_, _| Mode::Guided,
                |_| {
                    starts.set(starts.get() + 1);
                    author_discovery::testing::start(
                        Arc::new(Instant::now),
                        [Box::new(|_| Ok(())), Box::new(|_| Ok(()))],
                    )
                },
                |default, _, _| {
                    assert_eq!(default, expected);
                    collections.set(collections.get() + 1);
                    Err(io::Error::other("observed Name collection"))
                },
            )
            .unwrap_err();
            assert_eq!(error.to_string(), "observed Name collection");
            let underlying = error.source().unwrap().downcast_ref::<io::Error>().unwrap();
            assert_eq!(underlying.kind(), io::ErrorKind::Other);
            assert_eq!(underlying.to_string(), "observed Name collection");
            assert_eq!((starts.get(), collections.get()), (1, 1));
            assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 0);
        }
    }

    #[test]
    fn flag_metadata_preserves_arbitrary_author_and_description_with_a_valid_name() {
        for value in ["  Équipe 配置 🦀  ", "quoted \"value\"", "\u{feff}"] {
            let metadata = flag_metadata(
                InitArgs {
                    name: Some("@example/shared-config".into()),
                    author: Some(value.into()),
                    author_email: None,
                    author_url: None,
                    description: Some(value.into()),
                    format: None,
                },
                Path::new("Invalid Directory"),
            )
            .unwrap();
            assert_eq!(metadata.name, "@example/shared-config");
            assert_eq!(
                metadata.author.as_ref().map(hydragen::Author::name),
                Some(value)
            );
            assert_eq!(metadata.description.as_deref(), Some(value));
        }
    }
}
