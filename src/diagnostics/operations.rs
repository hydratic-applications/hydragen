//! Typed adapters for the remaining compact operation and interaction failures.

use std::error::Error;
use std::io;
use std::path::Path;

use hydragen::diagnostic_text::display;
use hydragen::layer_manifest::{EncodeError, LayerManifestError, MetadataError, schema};
use hydragen::{InitCreationError, InitCreationState, InitError};

use super::content::{metadata_details, metadata_diagnostic, schema_details};
use super::{AddCommandError, AddCompletionState, AuthorInputError, CliIoError, CompletionChannel};
use crate::diagnostic_body::{Diagnostic, DiagnosticText as Text};
use crate::diagnostic_paths::{PathContext, PathRole};
use crate::name_suggestion::Unavailability;

fn unchanged(mut model: Diagnostic) -> Diagnostic {
    model.state = Some(Text::prose("No files were changed."));
    model
}

pub(super) fn diagnostic(error: &(dyn Error + 'static)) -> Diagnostic {
    if let Some(contextual) = error.downcast_ref::<super::LayerContextError>() {
        let mut model = diagnostic_in(super::original_error(error), &contextual.paths);
        contextual.paths.explain(&mut model);
        return model;
    }
    // Unwrapped badge command errors retain their confirmed repository/selected
    // layer root. Explicit CLI context above remains authoritative when present.
    let root = if let Some(error) =
        error.downcast_ref::<crate::badge_install_command::InvocationError>()
    {
        error.diagnostic_root()
    } else if let Some(error) =
        error.downcast_ref::<crate::badge_install_command::init::InvocationError>()
    {
        error.diagnostic_root()
    } else if let Some(error) = error.downcast_ref::<crate::badge_cli::Error>() {
        error.diagnostic_root()
    } else {
        None
    };
    diagnostic_in(error, &PathContext::new(root, root))
}

fn diagnostic_in(error: &(dyn Error + 'static), paths: &PathContext) -> Diagnostic {
    if let Some(error) = error.downcast_ref::<crate::badge_install_command::InvocationError>() {
        return super::badge_install::diagnostic_in(error, paths);
    }
    if let Some(error) = error.downcast_ref::<crate::badge_install_command::init::InvocationError>()
    {
        return error.diagnostic_in(paths);
    }
    if let Some(error) = error.downcast_ref::<crate::badge_cli::Error>() {
        return super::badges::diagnostic_in(error, paths);
    }
    if let Some(error) = error.downcast_ref::<AuthorInputError>() {
        return author_input(error);
    }
    if let Some(error) = error.downcast_ref::<AddCommandError>() {
        return add_in(error, paths);
    }
    if let Some(error) = error.downcast_ref::<super::RemoveCommandError>() {
        return super::removal::diagnostic(error);
    }
    if let Some(error) = error.downcast_ref::<InitCreationError>() {
        return creation_in(error, paths);
    }
    if let Some(error) = error.downcast_ref::<InitError>() {
        return init_in(error, paths);
    }
    if let Some(error) = error.downcast_ref::<CliIoError>() {
        return io_context(error);
    }
    if let Some(error) = error.downcast_ref::<schema::Error>() {
        return unchanged(schema_error(error));
    }
    if let Some(error) = error.downcast_ref::<MetadataError>() {
        if let MetadataError::Schema(source @ schema::Error::Setup { .. }) = error {
            return unchanged(schema_error(source));
        }
        let mut model = Diagnostic::new(Text::prose("Invalid layer metadata."));
        metadata_details(error, &mut model);
        return unchanged(model);
    }
    if let Some(error) = error.downcast_ref::<LayerManifestError>() {
        return load_in(error, paths);
    }
    if let Some(error) = error.downcast_ref::<EncodeError>() {
        return encoding(error);
    }
    if let Some(error) = error.downcast_ref::<io::Error>()
        && let Some(source) = error.get_ref()
        && (source.is::<CliIoError>()
            || source.is::<InitError>()
            || source.is::<schema::Error>()
            || source.is::<AddCommandError>())
    {
        return diagnostic_in(source, paths);
    }
    let mut model = Diagnostic::new(Text::prose("Could not complete the command."));
    model.details.field("Cause:", display(error).to_string());
    model.correction = Some(Text::prose(
        "Check the reported cause before retrying. Report this error if it persists.",
    ));
    model
}

pub(super) fn author_input(error: &AuthorInputError) -> Diagnostic {
    let model = match error {
        AuthorInputError::Invalid {
            flag,
            source: source @ schema::Error::Content(violation),
        } => {
            let mut model = Diagnostic::new(
                Text::prose("Invalid value for '")
                    .then_literal(display(flag).to_string())
                    .then_prose("'."),
            );
            let nonblank = violation.kind == schema::ViolationKind::NonBlank;
            if nonblank {
                model.summary = Text::prose("Invalid value for '")
                    .then_literal(display(flag).to_string())
                    .then_prose("': the value must contain at least one non-whitespace character.");
                model
                    .details
                    .field("Field:", display(&violation.instance_path).to_string());
            } else {
                schema_details(source, &mut model);
            }
            model.correction = Some(match &violation.kind {
                schema::ViolationKind::NonBlank => Text::prose("Supply a non-blank value for '")
                    .then_literal(display(flag).to_string())
                    .then_prose("', or omit this optional flag."),
                schema::ViolationKind::Format { format } if format == "email" => {
                    Text::prose("Correct the email in '")
                        .then_literal(display(flag).to_string())
                        .then_prose("'; use an address such as ")
                        .then_literal("alex@example.com")
                        .then_prose(", or omit this optional flag.")
                }
                schema::ViolationKind::Format { format } if format == "uri" => {
                    Text::prose("Correct the URL in '")
                        .then_literal(display(flag).to_string())
                        .then_prose("'; include an explicit scheme such as '")
                        .then_literal("https:")
                        .then_prose("', or omit this optional flag.")
                }
                _ => Text::prose("Correct '")
                    .then_literal(display(flag).to_string())
                    .then_prose("' using the constraint above, or omit this optional flag."),
            });
            model
        }
        AuthorInputError::Invalid { source, .. } => schema_error(source),
        AuthorInputError::Conflict { flag, field } => {
            let mut model = Diagnostic::new(
                Text::prose("Conflicting values in '")
                    .then_literal("--author")
                    .then_prose("' and '")
                    .then_literal(display(flag).to_string())
                    .then_prose("'."),
            );
            model.details.field("Field:", display(field).to_string());
            model.correction = Some(
                Text::prose("Supply the same contact in both flags, or omit '")
                    .then_literal(display(flag).to_string())
                    .then_prose("' to use the shorthand contact."),
            );
            model
        }
    };
    unchanged(model)
}

pub(super) fn current_directory(source: &io::Error) -> Diagnostic {
    let mut model = Diagnostic::new(Text::prose("Could not determine the current directory."));
    model.details.field("Cause:", display(source).to_string());
    model.correction = Some(Text::prose(
        "Check that the working directory still exists and is accessible, or run the command from another accessible directory.",
    ));
    unchanged(model)
}

pub(super) fn io_context(error: &CliIoError) -> Diagnostic {
    match error {
        CliIoError::CurrentDirectory { source } => current_directory(source),
        CliIoError::DirectoryName { directory, reason } => {
            if let Unavailability::InvalidCandidate(InitError::Schema(
                error @ schema::Error::Setup { .. },
            )) = reason
            {
                return unchanged(schema_error(error));
            }
            let summary = match directory.file_name() {
                Some(name) => Text::prose("Could not suggest a layer name from directory name '")
                    .then_literal(display(Path::new(name).display()).to_string())
                    .then_prose("'"),
                None => Text::prose("Could not suggest a layer name from this directory"),
            };
            let reason_clause = match reason {
                Unavailability::MissingComponent => {
                    ": the directory path has no final name component."
                }
                Unavailability::InvalidEncoding => ": the directory name is not valid UTF-8 text.",
                Unavailability::UnsupportedCharacters => {
                    ": the directory name contains characters that cannot be converted safely."
                }
                Unavailability::NoLettersOrDigits => {
                    ": the converted name contains no ASCII letters or digits."
                }
                Unavailability::InvalidCandidate(_) => {
                    ": the converted name does not satisfy the layer-name rules."
                }
            };
            let mut model = Diagnostic::new(summary.then_prose(reason_clause));
            if let Unavailability::InvalidCandidate(source) = reason {
                match source {
                    InitError::InvalidName { guidance } => model
                        .details
                        .push(Text::literal(display(guidance).to_string())),
                    InitError::InvalidMetadata { .. } => model.details.push(Text::prose(
                        "The directory name must contain at least one non-whitespace character.",
                    )),
                    InitError::Schema(error) => schema_details(error, &mut model),
                    other => {
                        let cause = init(other);
                        model.details.push(cause.summary);
                        model.details.extend(cause.details);
                    }
                }
            }
            model.correction = Some(Text::prose("Supply ").then_literal("--name").then_prose(
                " explicitly with a valid layer name; the directory itself is not renamed.",
            ));
            unchanged(model)
        }
        CliIoError::Input { source } => {
            // Internal validation payloads retained by PromptValidation are typed,
            // not raw I/O prose. Do not escape their completed layout a second time.
            if let Some(inner) = source.get_ref()
                && (inner.is::<InitError>()
                    || inner.is::<schema::Error>()
                    || inner.is::<CliIoError>())
            {
                let mut model = diagnostic(inner);
                if model.state.is_none() {
                    model.state = Some(Text::prose("No files were changed."));
                }
                return model;
            }
            let mut model = Diagnostic::new(Text::prose("Could not collect initialisation input."));
            model.details.field("Cause:", display(source).to_string());
            model.correction = Some(Text::prose(
                "Check the terminal and input stream, or supply input flags to run without questions.",
            ));
            unchanged(model)
        }
        CliIoError::CancellationFeedback { source } => {
            let mut model = Diagnostic::new(Text::prose(
                "Initialisation was cancelled, but cancellation feedback failed.",
            ));
            model.details.field("Cause:", display(source).to_string());
            model.correction = Some(Text::prose(
                "Check the terminal output destination before retrying.",
            ));
            unchanged(model)
        }
        CliIoError::AddInput { source } => {
            if let Some(inner) = source.get_ref()
                && inner.is::<AddCommandError>()
            {
                return diagnostic(inner);
            }
            let mut model = Diagnostic::new(Text::prose("Could not collect layer answers."));
            model.details.field("Cause:", display(source).to_string());
            model.correction = Some(Text::prose("Check the terminal and input stream, or supply a complete strict-JSON map with ").then_literal("--answers VALUE").then_prose("."));
            unchanged(model)
        }
        CliIoError::AddCancellationFeedback { source } => {
            let mut model = Diagnostic::new(Text::prose(
                "Layer addition was cancelled, but cancellation feedback failed.",
            ));
            model.details.field("Cause:", display(source).to_string());
            model.correction = Some(Text::prose(
                "Check the terminal output destination before retrying.",
            ));
            unchanged(model)
        }
        CliIoError::InitCompletion {
            path,
            channel,
            source,
        } => {
            let mut model = Diagnostic::new(Text::prose(match channel {
                CompletionChannel::Output => "Could not report initialisation completion.",
                CompletionChannel::Terminal => {
                    "Could not show the initialisation result in the terminal."
                }
            }));
            model.details.field("Cause:", display(source).to_string());
            model.correction = Some(Text::prose(
                "Check the output destination before running the command again.",
            ));
            model.state = Some(
                Text::prose("Layer manifest '")
                    .then_literal(PathContext::selected(path).path(path, PathRole::FileSystem))
                    .then_prose("' was already created; do not assume initialisation failed."),
            );
            model
        }
    }
}

fn schema_error(error: &schema::Error) -> Diagnostic {
    let mut model = Diagnostic::new(Text::prose(match error {
        schema::Error::Setup { .. } => "Internal layer manifest schema error.",
        schema::Error::Content(_) => "Layer metadata does not satisfy the schema.",
        schema::Error::Association(_) => "Invalid dependency answer association.",
    }));
    schema_details(error, &mut model);
    if let schema::Error::Content(violation) = error {
        let flag = match violation.instance_path.as_str() {
            "/name" => Some("--name"),
            "/author" => Some("--author"),
            "/description" => Some("--description"),
            _ => None,
        };
        if let Some(flag) = flag {
            model.details.prepend_field("Input flag:", flag);
        }
    }
    model
}

pub(super) fn init(error: &InitError) -> Diagnostic {
    init_in(error, &PathContext::default())
}

pub(super) fn init_in(error: &InitError, paths: &PathContext) -> Diagnostic {
    let mut model = match error {
        InitError::InvalidMetadata { field } => {
            let flag = format!("--{}", display(field));
            let mut model = Diagnostic::new(
                Text::prose("Invalid value for '")
                    .then_literal(&flag)
                    .then_prose("': the value must contain at least one non-whitespace character."),
            );
            model.correction = Some(if *field == "name" {
                Text::prose("Supply a non-blank value for '")
                    .then_literal("--name")
                    .then_prose("'.")
            } else {
                Text::prose("Supply a non-blank value for '")
                    .then_literal(&flag)
                    .then_prose("', or omit this optional flag.")
            });
            model
        }
        InitError::InvalidName { guidance } => {
            let mut model = Diagnostic::new(
                Text::prose("Invalid value for '")
                    .then_literal("--name")
                    .then_prose("'."),
            );
            // The upstream guidance is escaped once and retained as an opaque payload.
            model
                .details
                .push(Text::literal(display(guidance).to_string()));
            model.correction =
                Some(Text::prose("Correct '").then_literal("--name").then_prose(
                    "' using the guidance above; names are not rewritten automatically.",
                ));
            model
        }
        InitError::Schema(source) => schema_error(source),
        InitError::NestedRepository { root } => {
            let mut model = Diagnostic::new(Text::prose(
                "Cannot initialise a layer below the repository root.",
            ));
            model.correction = Some(
                Text::prose("Run '")
                    .then_literal("hydragen init")
                    .then_prose("' from the repository root '")
                    .then_literal(display(root.display()).to_string())
                    .then_prose("', not a subdirectory."),
            );
            model
        }
        InitError::ExistingLayerManifest { path } => {
            let name = path.file_name().map_or_else(
                || display(path.display()).to_string(),
                |name| display(Path::new(name).display()).to_string(),
            );
            let mut model = Diagnostic::new(
                Text::prose("This directory already has a layer manifest (")
                    .then_literal(name)
                    .then_prose(")."),
            );
            model.details.push(Text::prose(
                "Initialisation creates a new layer manifest; it won’t overwrite an existing one.",
            ));
            // The approved collision explanation already says exactly what was
            // refused. Do not add deletion advice or assume valid contents.
            return model;
        }
        InitError::Io {
            action,
            path,
            source,
        } => io_failure_in(action, path, source, paths),
        InitError::Serialization(source) => {
            let mut model = Diagnostic::new(Text::prose("Could not serialise layer metadata."));
            model.details.field("Cause:", display(source).to_string());
            model.correction = Some(Text::prose(
                "Report this metadata-encoding error before retrying.",
            ));
            model
        }
        InitError::Encoding(source) => encoding(source),
        InitError::Discovery(source) => load_in(source, paths),
    };
    model.state = Some(Text::prose("No files were changed."));
    model
}

pub(super) fn creation(error: &InitCreationError) -> Diagnostic {
    creation_in(error, &PathContext::default())
}

pub(super) fn creation_in(error: &InitCreationError, paths: &PathContext) -> Diagnostic {
    match error.state {
        InitCreationState::NotCreated => init_in(&error.error, paths),
        InitCreationState::PossiblyPartial => {
            let mut model = if let InitError::Io { path, source, .. } = &error.error {
                io_failure_in("write layer manifest", path, source, paths)
            } else {
                init_in(&error.error, paths)
            };
            // The actual write-error headline already names the exact target.
            model.state = Some(Text::prose(
                "An empty or partially written layer manifest may remain; this command did not remove it.",
            ));
            model.correction = Some(Text::prose(
                "Inspect the newly created file and resolve the reported write failure before retrying.",
            ));
            model
        }
    }
}

fn encoding(error: &EncodeError) -> Diagnostic {
    match error {
        EncodeError::Metadata(source) => {
            if let MetadataError::Schema(error @ schema::Error::Setup { .. }) = source {
                return schema_error(error);
            }
            let mut model = Diagnostic::new(Text::prose("Could not encode layer metadata."));
            metadata_details(source, &mut model);
            model
        }
        EncodeError::Serialization { format, message } => {
            let mut model = Diagnostic::new(
                Text::prose("Could not serialise ")
                    .then_literal(format.to_string())
                    .then_prose(" layer metadata."),
            );
            model.details.field("Cause:", display(message).to_string());
            model.correction = Some(Text::prose(
                "Report this metadata-encoding error before retrying.",
            ));
            model
        }
    }
}

pub(super) fn io_failure_in(
    action: &str,
    path: &Path,
    source: &io::Error,
    paths: &PathContext,
) -> Diagnostic {
    // Library action clauses stay opaque; only this adapter's connective prose wraps.
    let mut model = Diagnostic::new(
        Text::prose("Could not ")
            .then_literal(display(action).to_string())
            .then_prose(" '")
            .then_literal(paths.path(path, PathRole::FileSystem))
            .then_prose("'."),
    );
    model.details.field("Cause:", display(source).to_string());
    model.correction = Some(Text::prose(match source.kind() {
        io::ErrorKind::NotFound => {
            "Check that the reported path and its parent directories exist and are accessible."
        }
        io::ErrorKind::PermissionDenied => {
            "Check access permissions for the reported path and its parent directories before retrying."
        }
        _ => "Check the reported path and operating-system cause before retrying.",
    }));
    model
}

#[cfg(test)]
pub(super) fn load(error: &LayerManifestError) -> Diagnostic {
    load_in(error, &PathContext::default())
}

pub(super) fn load_in(error: &LayerManifestError, paths: &PathContext) -> Diagnostic {
    match error {
        LayerManifestError::Compatibility { path, name, source } => {
            super::content::compatibility_diagnostic(
                source,
                name.as_deref(),
                &paths.path(path, PathRole::FileSystem),
            )
        }
        LayerManifestError::Missing { directory } => {
            let mut model = Diagnostic::new(
                Text::prose("No layer manifest found in '")
                    .then_literal(paths.path(directory, PathRole::FileSystem))
                    .then_prose("'."),
            );
            model.correction = Some(Text::prose(
                "Check the directory path and choose an existing layer directory containing its own layer manifest.",
            ));
            model
        }
        LayerManifestError::Io {
            action,
            path,
            source,
        } => {
            let mut model = io_failure_in(action, path, source, paths);
            if source.kind() == io::ErrorKind::InvalidData {
                model.correction = Some(Text::prose(
                    "Check that the selected layer manifest is readable UTF-8 text.",
                ));
            }
            model
        }
        LayerManifestError::NotRegular { path } => {
            let mut model = Diagnostic::new(
                Text::prose("Could not read layer manifest '")
                    .then_literal(paths.path(path, PathRole::FileSystem))
                    .then_prose("': the selected path is not a regular file."),
            );
            model.details.push(Text::prose(
                "The selected path must be a regular file (or a symlink to one).",
            ));
            model.correction = Some(Text::prose(
                "Use a regular layer manifest file at the selected path; lower-priority files and parent layers are not fallbacks.",
            ));
            model
        }
        LayerManifestError::Decode {
            path,
            format,
            message,
        } => {
            let mut model = Diagnostic::new(
                Text::prose("Could not decode ")
                    .then_literal(format.to_string())
                    .then_prose(" layer manifest '")
                    .then_literal(paths.path(path, PathRole::FileSystem))
                    .then_prose("'."),
            );
            model
                .details
                .field("Details:", display(message).to_string());
            model.correction = Some(Text::prose("Correct the ").then_literal(format.to_string()).then_prose(" syntax in the selected layer manifest; lower-priority files and parent layers are not fallbacks."));
            model
        }
        LayerManifestError::Metadata { path, source } => {
            metadata_diagnostic(source, &paths.path(path, PathRole::FileSystem))
        }
    }
}

pub(super) fn add(error: &AddCommandError) -> Diagnostic {
    add_in(error, &PathContext::default())
}

fn add_in(error: &AddCommandError, paths: &PathContext) -> Diagnostic {
    match error {
        AddCommandError::CurrentDirectory(source) => current_directory(source),
        AddCommandError::Verification {
            failure,
            invocation,
        } => super::add_verification::diagnostic(failure, invocation),
        AddCommandError::Edit(source) => edit(source),
        AddCommandError::Questions(source) => super::questions::failure_in(source, paths),
        AddCommandError::AnswerInput { failure, origin } => {
            super::questions::input_failure_in(failure, origin, paths)
        }
        AddCommandError::Input(source) => diagnostic_in(source, paths),
        AddCommandError::AnswerFile(source) => super::questions::file_in(source, paths),
        AddCommandError::AnswerInline(source) => super::questions::inline(source),
        AddCommandError::Replacement(source) => replacement_parts(
            source.operation(),
            source.layer_manifest_path(),
            source.path(),
            source.io_error(),
            source.staging_path(),
            source.cleanup_error(),
        ),
        AddCommandError::Completion {
            state,
            layer,
            path,
            source,
        } => {
            let mut model = Diagnostic::new(match state {
                AddCompletionState::Updated => Text::prose("Could not report completion for '")
                    .then_literal(display(layer).to_string())
                    .then_prose("'."),
                AddCompletionState::Unchanged => {
                    Text::prose("Could not report the no-change result for '")
                        .then_literal(display(layer).to_string())
                        .then_prose("'.")
                }
            });
            model
                .details
                .field("Completion output failed:", display(source).to_string());
            model.correction = Some(Text::prose(
                "Check the output destination before running the command again.",
            ));
            model.state = Some(match state {
                AddCompletionState::Updated => Text::prose("The layer manifest '")
                    .then_literal(PathContext::selected(path).path(path, PathRole::FileSystem))
                    .then_prose("' was already updated; do not assume the update failed."),
                AddCompletionState::Unchanged => Text::prose(
                    "The requested dependencies were already present; the layer manifest was not updated.",
                ),
            });
            model
        }
    }
}

pub(super) fn edit(error: &hydragen::layer_manifest::edit::EditError) -> Diagnostic {
    use hydragen::layer_manifest::edit::EditError;
    let path = match error {
        EditError::UnsupportedEdit { path, .. }
        | EditError::InvalidCandidate { path, .. }
        | EditError::UnintendedChange { path, .. } => path,
    };
    let paths = PathContext::selected(path);
    let mut model = match error {
        EditError::UnsupportedEdit {
            path,
            format,
            reason,
        } => {
            let mut model = Diagnostic::new(
                Text::prose("Could not safely edit ")
                    .then_literal(format.to_string())
                    .then_prose(" layer manifest '")
                    .then_literal(paths.path(path, PathRole::FileSystem))
                    .then_prose("'."),
            );
            model.details.field("Details:", display(reason).to_string());
            model.correction = Some(Text::prose("Edit '").then_literal(paths.path(path, PathRole::FileSystem)).then_prose("' to address the reported formatting or value limitation without changing the configuration's intended meaning."));
            model
        }
        EditError::InvalidCandidate {
            path,
            format,
            source,
        } => {
            let mut model = Diagnostic::new(
                if matches!(
                    source,
                    LayerManifestError::Metadata {
                        source: MetadataError::Schema(schema::Error::Setup { .. }),
                        ..
                    } | LayerManifestError::Compatibility {
                        source: hydragen::compatibility::Error::Schema(schema::Error::Setup { .. }),
                        ..
                    }
                ) {
                    Text::prose("Could not validate the prepared ")
                        .then_literal(format.to_string())
                        .then_prose(" layer manifest '")
                        .then_literal(paths.path(path, PathRole::FileSystem))
                        .then_prose("'.")
                } else {
                    Text::prose("Prepared ")
                        .then_literal(format.to_string())
                        .then_prose(" layer manifest '")
                        .then_literal(paths.path(path, PathRole::FileSystem))
                        .then_prose("' is invalid.")
                },
            );
            let cause = load_in(source, &paths);
            model.details.push(cause.summary);
            model.details.extend(cause.details);
            model.correction = Some(Text::prose(
                "The prepared edit failed its safety checks; report this error. The original layer manifest has been retained.",
            ));
            model
        }
        EditError::UnintendedChange {
            path,
            format,
            reason,
        } => {
            let mut model = Diagnostic::new(
                Text::prose("Refused unsafe edit to ")
                    .then_literal(format.to_string())
                    .then_prose(" layer manifest '")
                    .then_literal(paths.path(path, PathRole::FileSystem))
                    .then_prose("'."),
            );
            model.details.field("Details:", display(reason).to_string());
            model.correction = Some(Text::prose(
                "Report this edit-safety failure; the original layer manifest has been retained.",
            ));
            model
        }
    };
    model.state = Some(Text::prose("No files were changed."));
    model
}

pub(super) fn replacement_parts(
    operation: hydragen::replacement::ReplaceLayerManifestOperation,
    destination: &Path,
    path: &Path,
    source: &io::Error,
    staging: Option<&Path>,
    cleanup: Option<&io::Error>,
) -> Diagnostic {
    let paths = PathContext::selected(destination);
    // This closed operation enum supplies only authored action clauses, unlike
    // the open action strings on library I/O failures.
    let mut model = Diagnostic::new(
        Text::prose("Could not ")
            .then_prose(operation.to_string())
            .then_prose(" at '")
            .then_literal(paths.path(path, PathRole::Recovery))
            .then_prose("'."),
    );
    model.details.field("Cause:", display(source).to_string());
    if let Some(cleanup) = cleanup {
        match staging {
            Some(path) => model.details.push(
                Text::prose("Could not remove staging file '")
                    .then_literal(paths.path(path, PathRole::Recovery))
                    .then_prose("': ")
                    .then_literal(display(cleanup).to_string()),
            ),
            None => {
                model
                    .details
                    .field("Staging-file cleanup failed:", display(cleanup).to_string());
            }
        }
        model.correction = Some(Text::prose(
            "Inspect the reported staging path before removing anything, then resolve the cleanup failure before retrying.",
        ));
    } else {
        if let Some(staging) = staging
            && staging != path
        {
            model.details.field(
                "Staging file:",
                Text::prose("'")
                    .then_literal(paths.path(staging, PathRole::Recovery))
                    .then_prose("' (cleanup completed)."),
            );
        }
        model.correction = Some(Text::prose(match operation {
            hydragen::replacement::ReplaceLayerManifestOperation::InspectTarget => {
                "Check that the selected layer manifest exists, is accessible, and is a regular file rather than a symlink."
            }
            hydragen::replacement::ReplaceLayerManifestOperation::CreateStaging => {
                "Check directory access and available space before retrying."
            }
            hydragen::replacement::ReplaceLayerManifestOperation::WriteStaging
            | hydragen::replacement::ReplaceLayerManifestOperation::PreservePermissions
            | hydragen::replacement::ReplaceLayerManifestOperation::SyncStaging
            | hydragen::replacement::ReplaceLayerManifestOperation::Rename => {
                "Check directory access, file permissions, and available space before retrying."
            }
        }));
    }
    let destination_state = if path == destination {
        Text::prose("The selected layer manifest was not replaced.")
    } else {
        Text::prose("The selected layer manifest '")
            .then_literal(paths.path(destination, PathRole::FileSystem))
            .then_prose("' was not replaced.")
    };
    model.state = Some(if cleanup.is_some() {
        destination_state
            .line_break()
            .then_prose("A staging file may remain.")
    } else {
        destination_state
    });
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presentation::Presentation;
    use hydragen::LayerManifestFormat;

    const RAW: &str = "配置\\literal\x1b[2J\n\r\t\u{9b}\u{202e}";

    fn assert_family(model: &Diagnostic) {
        let body = model.body();
        assert!(body.lines().next().unwrap().ends_with('.'), "{body}");
        assert!(!body.contains("\n\n\n"), "{body}");
        assert!(
            body.chars().all(|ch| !ch.is_control() || ch == '\n'),
            "{body:?}"
        );
        assert!(!body.contains('\u{202e}'), "{body:?}");
        assert!(!body.contains("Usage:"), "{body}");
        let plain = model.render_at_width(
            Presentation {
                decorated: false,
                basic: false,
            },
            100,
        );
        let styled = model.render_at_width(
            Presentation {
                decorated: true,
                basic: false,
            },
            100,
        );
        let unstyled = console::strip_ansi_codes(&styled);
        assert!(plain.starts_with("Error: "));
        assert!(unstyled.starts_with("✕ Error: "));
        for (output, prefix) in [
            (plain.as_str(), "Error: "),
            (unstyled.as_ref(), "✕ Error: "),
        ] {
            let headline = output
                .split_once("\n\n")
                .map_or(output.trim_end(), |(headline, _)| headline);
            let continuation = format!("\n{}", " ".repeat(console::measure_text_width(prefix)));
            assert_eq!(
                headline
                    .strip_prefix(prefix)
                    .unwrap()
                    .replace(&continuation, " "),
                model.summary.to_string()
            );
        }
        // The visible icon consumes two extra cells in the logical headline.
        // Supporting layout has identical prefix costs in both modes.
        assert_eq!(
            unstyled.split_once("\n\n").map(|(_, body)| body),
            plain.split_once("\n\n").map(|(_, body)| body)
        );
        crate::diagnostic_body::assert_neutral_supporting(&styled);
    }

    fn violation() -> schema::Violation {
        schema::Violation {
            instance_path: "/author".into(),
            schema_path: "/future/pattern".into(),
            keyword: "pattern".into(),
            message: RAW.into(),
            kind: schema::ViolationKind::Other,
        }
    }

    fn setup() -> schema::Error {
        schema::Error::Setup {
            message: RAW.into(),
            detail: Some(Box::new(violation())),
        }
    }

    #[test]
    fn current_directory_recovery_offers_an_alternative_and_preserves_cause_and_state() {
        let model = current_directory(&io::Error::other(RAW));
        assert_family(&model);
        assert_eq!(
            model.correction.as_ref().unwrap().to_string(),
            "Check that the working directory still exists and is accessible, or run the command from another accessible directory."
        );
        let body = model.body();
        assert!(body.contains(&format!("Cause: {}", display(RAW))));
        assert_eq!(body.matches("No files were changed.").count(), 1);
    }

    #[test]
    fn direct_metadata_loading_and_encoding_errors_dispatch_without_losing_recovery() {
        let metadata = MetadataError::NotObject;
        let model = diagnostic(&metadata);
        assert_family(&model);
        assert!(model.body().starts_with("Invalid layer metadata."));
        assert!(model.body().contains("Use one object/mapping document"));
        assert_eq!(
            model.state.as_ref().map(ToString::to_string).as_deref(),
            Some("No files were changed.")
        );
        let model = diagnostic(&MetadataError::Schema(setup()));
        assert_family(&model);
        assert!(
            model
                .summary
                .to_string()
                .starts_with("Internal layer manifest schema error.")
        );
        assert!(
            model
                .body()
                .contains("changing valid input will not resolve it")
        );

        for (kind, correction) in [
            (
                io::ErrorKind::NotFound,
                "parent directories exist and are accessible",
            ),
            (io::ErrorKind::InvalidData, "readable UTF-8 text"),
        ] {
            let error = LayerManifestError::Io {
                action: "read layer manifest",
                path: Path::new(RAW).join("layer.yaml"),
                source: io::Error::new(kind, RAW),
            };
            let model = diagnostic(&error);
            assert_family(&model);
            assert!(
                model
                    .summary
                    .to_string()
                    .starts_with("Could not read layer manifest")
            );
            assert!(model.body().contains(correction));
            assert!(model.body().contains(&display(RAW).to_string()));
            assert!(
                model.state.is_none(),
                "loading alone does not claim write state"
            );
        }
        let model = diagnostic(&EncodeError::Serialization {
            format: LayerManifestFormat::Toml,
            message: RAW.into(),
        });
        assert_family(&model);
        assert_eq!(
            model.summary.to_string(),
            "Could not serialise toml layer metadata."
        );
        assert!(model.body().contains("Report this metadata-encoding error"));
        assert!(model.state.is_none());
    }

    #[test]
    fn schema_dispatch_uses_only_known_flag_locations_and_generic_author_constraint_recovery() {
        for (path, flag) in [("/description", Some("--description")), ("/future", None)] {
            let mut detail = violation();
            detail.instance_path = path.into();
            let source = schema::Error::Content(Box::new(detail));
            let model = diagnostic(&source);
            assert_family(&model);
            assert_eq!(model.body().contains("Input flag:"), flag.is_some());
            if let Some(flag) = flag {
                assert!(model.body().contains(flag));
            }
            assert!(model.body().contains(path));
            assert!(model.body().contains("/future/pattern"));
            assert_eq!(
                model.state.as_ref().map(ToString::to_string).as_deref(),
                Some("No files were changed.")
            );
            let error = AuthorInputError::Invalid {
                flag: "--author",
                source,
            };
            let model = diagnostic(&error);
            assert_family(&model);
            assert!(
                model
                    .body()
                    .contains("Correct '--author' using the constraint above")
            );
            assert!(!model.body().contains("non-blank"));
        }
    }

    #[test]
    fn directory_candidate_failures_retain_typed_causes_and_explicit_name_recovery() {
        for (source, detail) in [
            (
                InitError::InvalidMetadata { field: "name" },
                "The directory name must contain at least one non-whitespace character.",
            ),
            (
                InitError::Schema(schema::Error::Content(Box::new(violation()))),
                "Schema rule: '/future/pattern'",
            ),
            (
                InitError::NestedRepository {
                    root: "/repository".into(),
                },
                "Cannot initialise a layer below the repository root.",
            ),
        ] {
            let model = diagnostic(&CliIoError::DirectoryName {
                directory: "/project/candidate".into(),
                reason: Unavailability::InvalidCandidate(source),
            });
            assert_family(&model);
            let body = model.body();
            assert!(
                body.starts_with("Could not suggest a layer name from directory name 'candidate': the converted name does not satisfy the layer-name rules.")
            );
            assert!(body.contains(detail), "{body}");
            assert!(body.contains("Supply --name explicitly"));
            assert!(body.contains("directory itself is not renamed"));
            assert_eq!(body.matches("No files were changed.").count(), 1);
        }
    }

    #[test]
    fn nested_input_errors_preserve_existing_diagnostics_and_add_missing_write_state() {
        let inner = CliIoError::InitCompletion {
            path: "/app/layer.yaml".into(),
            channel: CompletionChannel::Terminal,
            source: io::Error::other("outro failed"),
        };
        let expected = diagnostic(&inner).body();
        let model = diagnostic(&CliIoError::Input {
            source: inner.into_io(),
        });
        assert_eq!(model.body(), expected);
        assert!(!model.body().contains("No files were changed"));

        // A schema error nested in input already supplies its own no-change state.
        let model = diagnostic(&CliIoError::Input {
            source: io::Error::other(setup()),
        });
        assert_family(&model);
        assert_eq!(model.body().matches("No files were changed.").count(), 1);

        // A nested creation collision has no state block; input adds one exactly once.
        let model = diagnostic(&CliIoError::Input {
            source: io::Error::other(InitError::ExistingLayerManifest { path: "/".into() }),
        });
        assert_family(&model);
        assert!(model.summary.to_string().contains("layer manifest (/)"));
        assert_eq!(model.body().matches("No files were changed.").count(), 1);

        let inner = AddCommandError::Completion {
            state: AddCompletionState::Updated,
            layer: "app".into(),
            path: "/app/layer.yaml".into(),
            source: io::Error::other("outro failed"),
        };
        let expected = diagnostic(&inner).body();
        let model = diagnostic(&CliIoError::AddInput {
            source: io::Error::other(inner),
        });
        assert_eq!(model.body(), expected);
        assert!(model.body().contains("was already updated"));
        assert!(!model.body().contains("No files were changed"));
    }

    #[test]
    fn partial_creation_with_a_non_io_cause_never_claims_no_changes() {
        let model = diagnostic(&InitCreationError {
            error: InitError::Encoding(EncodeError::Serialization {
                format: LayerManifestFormat::Json,
                message: "encoding failed after creation".into(),
            }),
            discovery: None,
            state: InitCreationState::PossiblyPartial,
        });
        assert_family(&model);
        assert!(
            model
                .summary
                .to_string()
                .starts_with("Could not serialise json")
        );
        assert!(
            model
                .body()
                .contains("empty or partially written layer manifest may remain")
        );
        assert!(model.body().contains("Inspect the newly created file"));
        assert!(!model.body().contains("No files were changed"));
    }

    #[test]
    fn init_flags_and_defaults_keep_route_specific_corrections_without_blame_for_setup() {
        for field in ["name", "author", "description"] {
            let model = init(&InitError::InvalidMetadata { field });
            assert_family(&model);
            let text = model.body();
            assert!(text.starts_with(&format!("Invalid value for '--{field}':")));
            assert!(text.contains("non-whitespace character"));
            assert_eq!(text.contains("omit this optional flag"), field != "name");
            assert!(!text.contains("Enter"));
            assert!(!text.contains("clear the field"));
            assert_eq!(text.matches("No files were changed.").count(), 1);
        }
        let model = init(&InitError::InvalidName {
            guidance: RAW.into(),
        });
        assert_family(&model);
        assert!(model.body().contains(&display(RAW).to_string()));
        assert!(model.body().contains("Correct '--name'"));
        let source = InitError::InvalidName {
            guidance: "approved lowercase policy".into(),
        };
        let model = io_context(&CliIoError::DirectoryName {
            directory: RAW.into(),
            reason: Unavailability::InvalidCandidate(source),
        });
        assert_family(&model);
        assert!(model.body().contains("approved lowercase policy"));
        assert!(model.body().contains("Supply --name explicitly"));
        assert!(!model.body().contains("Invalid value for '--name'"));
        let model = io_context(&CliIoError::DirectoryName {
            directory: RAW.into(),
            reason: Unavailability::InvalidEncoding,
        });
        assert!(model.body().contains("not valid UTF-8 text"));
        let model = io_context(&CliIoError::DirectoryName {
            directory: RAW.into(),
            reason: Unavailability::InvalidCandidate(InitError::Schema(setup())),
        });
        assert_family(&model);
        assert!(model.summary.to_string().starts_with("Internal"));
        assert!(!model.body().contains("Supply --name"));
    }

    #[test]
    fn approved_name_failures_replace_raw_regex_dump_but_keep_locations() {
        for name in ["HT001", "two words", &"A".repeat(215)] {
            let source = schema::validate_field("name", name).unwrap_err();
            let model = schema_error(&source);
            assert_family(&model);
            let text = model.body();
            assert!(text.contains("Input flag: --name"));
            assert!(text.contains("Field: /name\nConstraint: (pattern):"));
            assert!(text.contains("Schema rule: '/$defs/layerNameSyntax/pattern'"));
            for raw in ["does not match", "^(?:", "[a-z0-9", "optionally as"] {
                assert!(!text.contains(raw), "{text}");
            }
            let expected = match source {
                schema::Error::Content(violation) => match violation.kind {
                    schema::ViolationKind::Name { guidance } => guidance,
                    other => panic!("expected name guidance: {other:?}"),
                },
                other => panic!("expected content rejection: {other:?}"),
            };
            assert_eq!(text.matches(&expected).count(), 1, "{text}");
        }
    }

    #[test]
    fn suggestion_unavailability_retains_reason_basename_and_no_write_state() {
        for (reason, detail) in [
            (Unavailability::MissingComponent, "no final name component"),
            (Unavailability::InvalidEncoding, "not valid UTF-8 text"),
            (
                Unavailability::UnsupportedCharacters,
                "cannot be converted safely",
            ),
            (
                Unavailability::NoLettersOrDigits,
                "no ASCII letters or digits",
            ),
        ] {
            let error = CliIoError::DirectoryName {
                directory: Path::new("/private/parent").join(RAW),
                reason,
            };
            assert!(std::error::Error::source(&error).is_none());
            let io = error.into_io();
            assert_eq!(io.kind(), io::ErrorKind::InvalidInput);
            let model = diagnostic(&io);
            assert_family(&model);
            let text = model.body();
            let component = Path::new(RAW).file_name().unwrap();
            assert!(text.contains(&display(component.to_string_lossy()).to_string()));
            assert!(text.contains(detail), "{text}");
            assert!(!text.contains("/private/parent"));
            assert!(text.contains("Supply --name explicitly"));
            assert_eq!(text.matches("No files were changed.").count(), 1);
        }
        let missing = io_context(&CliIoError::DirectoryName {
            directory: "/".into(),
            reason: Unavailability::MissingComponent,
        });
        assert_eq!(
            missing.summary.to_string(),
            "Could not suggest a layer name from this directory: the directory path has no final name component."
        );
        let error = CliIoError::DirectoryName {
            directory: "/private/parent/.hidden".into(),
            reason: Unavailability::InvalidCandidate(
                hydragen::validate_metadata_value("name", ".hidden").unwrap_err(),
            ),
        };
        assert!(std::error::Error::source(&error).unwrap().is::<InitError>());
        let text = error.to_string();
        assert!(text.contains("directory name '.hidden'"));
        assert!(text.contains("cannot start with a dot or underscore"));
        assert!(!text.contains("/private/parent"));
    }

    #[test]
    fn author_input_failures_share_compact_composition_and_keep_actual_input_sources() {
        for (flag, field, value) in [
            ("--author", "author.email", RAW),
            ("--author-email", "author.email", "not-an-email"),
            ("--author-url", "author.url", "relative/path"),
        ] {
            let source = schema::validate_field(field, value).unwrap_err();
            let error = AuthorInputError::Invalid { flag, source };
            let model = diagnostic(&error);
            assert_family(&model);
            assert!(model.summary.to_string().contains(flag));
            assert!(model.body().contains(&field.replace('.', "/")));
            assert!(model.body().contains("Schema rule:"));
            assert_eq!(model.body().matches("No files were changed.").count(), 1);
            assert_eq!(model.body(), error.to_string());
            assert!(!model.body().contains("Enter"));
        }
        for (flag, field) in [
            ("--author-email", "author.email"),
            ("--author-url", "author.url"),
        ] {
            let error = AuthorInputError::Conflict { flag, field };
            let model = diagnostic(&error);
            assert_family(&model);
            assert!(
                model.summary.to_string().contains("'--author'")
                    && model.summary.to_string().contains(flag)
            );
            assert!(model.body().contains(field));
            assert!(model.body().contains("same contact"));
            assert_eq!(model.body(), error.to_string());
        }
        let model = diagnostic(&AuthorInputError::Invalid {
            flag: "--author-email",
            source: setup(),
        });
        assert_family(&model);
        assert!(model.summary.to_string().starts_with("Internal"));
        assert!(!model.body().contains("--author-email"));
        assert!(
            model
                .body()
                .contains("changing valid input will not resolve it")
        );
    }

    #[test]
    fn unknown_schema_constraints_keep_flags_fields_locations_and_rules_without_blank_relabelling()
    {
        let model = init(&InitError::Schema(schema::Error::Content(Box::new(
            violation(),
        ))));
        assert_family(&model);
        let body = model.body();
        for fact in [
            "Input flag: --author",
            "Field: /author\nConstraint: (pattern):",
            "/future/pattern",
            &display(RAW).to_string(),
        ] {
            assert!(body.contains(fact), "{body}");
        }
        assert!(!body.contains("non-blank"));
        for source in [
            InitError::Schema(setup()),
            InitError::Encoding(EncodeError::Metadata(MetadataError::Schema(setup()))),
        ] {
            let model = init(&source);
            assert_family(&model);
            assert!(
                model
                    .summary
                    .to_string()
                    .starts_with("Internal layer manifest schema error.")
            );
            assert!(model.body().contains("Report this internal error"));
            for wrong in [
                "Input flag:",
                "Correct '--name'",
                "non-blank",
                "retry valid",
            ] {
                assert!(!model.body().contains(wrong));
            }
            assert!(model.body().contains("/future/pattern"));
        }
    }

    #[test]
    fn init_creation_uses_typed_state_not_the_io_action_text() {
        for state in [
            InitCreationState::NotCreated,
            InitCreationState::PossiblyPartial,
        ] {
            let error = InitCreationError {
                state,
                discovery: None,
                error: InitError::Io {
                    action: "opaque action without lifecycle hints",
                    path: Path::new(RAW).join("layer.yaml"),
                    source: io::Error::other(RAW.to_owned()),
                },
            };
            let model = creation(&error);
            assert_family(&model);
            let text = model.body();
            assert!(text.contains(&display(RAW).to_string()));
            if state == InitCreationState::PossiblyPartial {
                assert!(
                    model
                        .summary
                        .to_string()
                        .starts_with("Could not write layer manifest")
                );
                assert!(text.contains("An empty or partially written layer manifest may remain;"));
                assert!(text.contains("this command did not remove it"));
                let InitError::Io { path, .. } = &error.error else {
                    panic!("expected target path");
                };
                assert_eq!(
                    text.matches(&display(path.display()).to_string()).count(),
                    1
                );
                assert!(text.contains("Inspect the newly created file"));
                assert!(!text.contains("No files were changed"));
            } else {
                assert!(
                    model
                        .summary
                        .to_string()
                        .starts_with("Could not opaque action without lifecycle hints")
                );
                assert_eq!(text.matches("No files were changed.").count(), 1);
                assert!(!text.contains("partially written"));
            }
            assert_eq!(diagnostic(&error).body(), text);
            assert!(std::error::Error::source(&error).unwrap().is::<InitError>());
        }
    }

    #[test]
    fn partial_creation_recovery_is_cause_neutral_and_retains_limit_permission_and_opaque_failures()
    {
        for (kind, cause) in [
            (
                io::ErrorKind::FileTooLarge,
                "process file-size limit exceeded",
            ),
            (io::ErrorKind::PermissionDenied, "write permission denied"),
            (io::ErrorKind::Other, RAW),
        ] {
            let error = InitCreationError {
                state: InitCreationState::PossiblyPartial,
                discovery: None,
                error: InitError::Io {
                    action: "write layer manifest (a partial file may remain)",
                    path: "/work/layer.yaml".into(),
                    source: io::Error::new(kind, cause),
                },
            };
            let model = creation(&error);
            assert_family(&model);
            assert_eq!(
                model
                    .correction
                    .as_ref()
                    .map(ToString::to_string)
                    .as_deref(),
                Some(
                    "Inspect the newly created file and resolve the reported write failure before retrying."
                )
            );
            let correction = model.correction.as_ref().unwrap().to_string();
            for prescription in ["directory access", "available space", "permissions"] {
                assert!(!correction.contains(prescription));
            }
            let text = model.body();
            assert!(text.contains(&format!("Cause: {}", display(cause))));
            assert!(text.contains("Could not write layer manifest '/work/layer.yaml'."));
            assert!(text.contains("An empty or partially written layer manifest may remain; this command did not remove it."));
            assert!(!text.contains("No files were changed"));
            assert_eq!(error.state, InitCreationState::PossiblyPartial);
            let InitError::Io { source, .. } = &error.error else {
                panic!("expected I/O cause");
            };
            assert_eq!(source.kind(), kind);
            assert_eq!(source.to_string(), cause);
        }
    }

    #[test]
    fn repository_io_encoding_and_all_load_variants_have_safe_complete_bodies() {
        let path = Path::new(RAW).join("layer.yaml");
        let errors = [
            InitError::NestedRepository { root: RAW.into() },
            InitError::Io {
                action: "inspect repository marker",
                path: path.clone(),
                source: io::Error::other(RAW.to_owned()),
            },
            InitError::Serialization(serde_json::from_str::<serde_json::Value>("[").unwrap_err()),
            InitError::Encoding(EncodeError::Serialization {
                format: LayerManifestFormat::Toml,
                message: RAW.into(),
            }),
            InitError::Encoding(EncodeError::Metadata(MetadataError::InvalidName {
                guidance: RAW.into(),
            })),
            InitError::Discovery(LayerManifestError::Missing {
                directory: RAW.into(),
            }),
            InitError::Discovery(LayerManifestError::Io {
                action: "inspect layer manifest path",
                path: path.clone(),
                source: io::Error::new(io::ErrorKind::PermissionDenied, RAW),
            }),
            InitError::Discovery(LayerManifestError::NotRegular { path: path.clone() }),
            InitError::Discovery(LayerManifestError::Decode {
                path: path.clone(),
                format: LayerManifestFormat::Yaml,
                message: format!("line 3 column 2 {RAW}"),
            }),
            InitError::Discovery(LayerManifestError::Metadata {
                path,
                source: MetadataError::Schema(schema::Error::Content(Box::new(violation()))),
            }),
        ];
        for error in errors {
            let model = init(&error);
            assert_family(&model);
            assert_eq!(model.body().matches("No files were changed.").count(), 1);
            assert!(model.body().contains("Tip:"));
            assert_eq!(diagnostic(&error).body(), model.body());
        }
        let decoded = load(&LayerManifestError::Decode {
            path: "/work/layer.toml".into(),
            format: LayerManifestFormat::Toml,
            message: "line 9 column 5: /external/cause\nretained".into(),
        });
        assert!(
            decoded
                .body()
                .contains(r"line 9 column 5: /external/cause\nretained")
        );
        assert!(!decoded.body().contains("hydragen init"));
        let missing = load(&LayerManifestError::Missing {
            directory: "/diagnostic-only/missing".into(),
        });
        assert!(missing.body().contains("Check the directory path"));
        assert!(!missing.body().contains("hydragen init"));
    }

    #[test]
    fn every_edit_variant_preserves_source_facts_and_does_not_blame_original_for_internal_candidate_errors()
     {
        use hydragen::layer_manifest::edit::EditError;
        let path = Path::new(RAW).join("layer.jsonc");
        let errors = [
            EditError::UnsupportedEdit {
                path: path.clone(),
                format: LayerManifestFormat::Jsonc,
                reason: RAW.into(),
            },
            EditError::UnintendedChange {
                path: path.clone(),
                format: LayerManifestFormat::Jsonc,
                reason: RAW.into(),
            },
            EditError::InvalidCandidate {
                path: path.clone(),
                format: LayerManifestFormat::Jsonc,
                source: LayerManifestError::Decode {
                    path: path.clone(),
                    format: LayerManifestFormat::Jsonc,
                    message: format!("line 2 column 4 {RAW}"),
                },
            },
            EditError::InvalidCandidate {
                path: path.clone(),
                format: LayerManifestFormat::Jsonc,
                source: LayerManifestError::Metadata {
                    path,
                    source: MetadataError::Schema(setup()),
                },
            },
        ];
        for error in errors {
            let model = edit(&error);
            assert_family(&model);
            assert!(model.body().contains(&display(RAW).to_string()));
            assert_eq!(model.body().matches("No files were changed.").count(), 1);
            if matches!(
                error,
                EditError::InvalidCandidate {
                    source: LayerManifestError::Metadata { .. },
                    ..
                }
            ) {
                assert!(
                    model
                        .summary
                        .to_string()
                        .starts_with("Could not validate the prepared")
                );
                assert!(!model.summary.to_string().contains("is invalid"));
                assert!(
                    model
                        .body()
                        .contains("Internal layer manifest schema error")
                );
                assert!(model.body().contains("/future/pattern"));
            }
        }
    }

    #[test]
    fn all_replacement_operations_preserve_primary_secondary_and_exact_staging_paths_with_truthful_state()
     {
        use hydragen::replacement::ReplaceLayerManifestOperation as O;
        let destination = Path::new(RAW).join("layer.yaml");
        let staging = Path::new(RAW).join(".exact-staging-name");
        let source = io::Error::other(format!("primary {RAW}"));
        let cleanup = io::Error::other(format!("secondary {RAW}"));
        for operation in [
            O::InspectTarget,
            O::CreateStaging,
            O::WriteStaging,
            O::PreservePermissions,
            O::SyncStaging,
            O::Rename,
        ] {
            for failed_cleanup in [false, true] {
                let path = match operation {
                    O::CreateStaging => destination.parent().unwrap(),
                    O::WriteStaging | O::PreservePermissions | O::SyncStaging => &staging,
                    _ => &destination,
                };
                let model = replacement_parts(
                    operation,
                    &destination,
                    path,
                    &source,
                    Some(&staging),
                    failed_cleanup.then_some(&cleanup),
                );
                assert_family(&model);
                let text = model.body();
                assert!(text.contains(&format!("Cause: primary {}", display(RAW))));
                assert!(text.contains("'layer.yaml'"));
                assert_eq!(text.matches("'layer.yaml'").count(), 1);
                assert!(text.contains("'.exact-staging-name'"));
                assert!(text.contains("was not replaced."));
                assert!(!text.contains("No files were changed"));
                assert!(!text.contains("already updated"));
                if failed_cleanup {
                    let line = format!(
                        "Could not remove staging file '.exact-staging-name': secondary {}",
                        display(RAW)
                    );
                    assert!(text.contains(&line), "{text}");
                    assert!(text.find("primary").unwrap() < text.find("secondary").unwrap());
                    assert!(
                        text.contains("Inspect the reported staging path before removing anything")
                    );
                    assert!(text.contains("A staging file may remain"));
                } else {
                    assert!(!text.contains("secondary"));
                    assert!(!text.contains("A staging file may remain"));
                }
            }
        }
        let model = replacement_parts(
            O::InspectTarget,
            &destination,
            &destination,
            &source,
            None,
            Some(&cleanup),
        );
        assert!(
            model
                .body()
                .contains("Staging-file cleanup failed: secondary")
        );
    }

    #[test]
    fn completion_states_never_become_cancellation_or_no_files_changed_and_escape_names_too() {
        for state in [AddCompletionState::Updated, AddCompletionState::Unchanged] {
            let model = add(&AddCommandError::Completion {
                state,
                layer: RAW.into(),
                path: Path::new(RAW).join("layer.yaml"),
                source: io::Error::other(RAW.to_owned()),
            });
            assert_family(&model);
            assert!(model.body().contains(&display(RAW).to_string()));
            assert!(!model.body().contains("No files were changed"));
            assert!(!model.body().contains("cancelled"));
            assert_eq!(
                model.body().contains("was already updated"),
                state == AddCompletionState::Updated
            );
            assert_eq!(
                model.body().contains("was not updated"),
                state == AddCompletionState::Unchanged
            );
        }
        for channel in [CompletionChannel::Output, CompletionChannel::Terminal] {
            let context = CliIoError::InitCompletion {
                path: Path::new(RAW).join("layer.toml"),
                channel,
                source: io::Error::new(io::ErrorKind::Interrupted, RAW),
            };
            let error = context.into_io();
            assert_eq!(error.kind(), io::ErrorKind::Interrupted);
            let model = diagnostic(&error);
            assert_family(&model);
            assert!(model.body().contains("was already created"));
            assert!(!model.body().contains("No files were changed"));
            assert!(!crate::interaction::is_reported_cancellation(&error));
            assert_eq!(model.body(), error.to_string());
        }
    }

    #[test]
    fn typed_io_preserves_os_error_kind_cause_and_context_without_escaping_its_layout_twice() {
        let error = CliIoError::CurrentDirectory {
            source: io::Error::from_raw_os_error(2),
        }
        .into_io();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        let payload = error
            .get_ref()
            .unwrap()
            .downcast_ref::<CliIoError>()
            .unwrap();
        let original = std::error::Error::source(payload)
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap();
        assert_eq!(original.raw_os_error(), Some(2));
        let model = diagnostic(&error);
        assert_family(&model);
        assert!(
            model
                .summary
                .to_string()
                .starts_with("Could not determine the current directory")
        );
        let nested = CliIoError::Input {
            source: io::Error::other(InitError::Schema(setup())),
        }
        .into_io();
        let model = diagnostic(&nested);
        assert_family(&model);
        assert!(model.summary.to_string().starts_with("Internal"));
        assert_eq!(model.body().matches("No files were changed.").count(), 1);
        assert!(model.body().contains("\n\n"));
        assert!(!model.body().contains(r"\n\n"));
        assert!(model.body().contains(&display(RAW).to_string()));
    }

    #[test]
    fn a_typed_input_wrapper_does_not_overwrite_known_completed_state() {
        let completion = CliIoError::InitCompletion {
            path: "/work/layer.yaml".into(),
            channel: CompletionChannel::Terminal,
            source: io::ErrorKind::BrokenPipe.into(),
        }
        .into_io();
        let wrapped = CliIoError::Input { source: completion }.into_io();
        let model = diagnostic(&wrapped);
        assert_family(&model);
        assert!(model.body().contains("was already created"));
        assert!(!model.body().contains("No files were changed"));
        assert!(!crate::interaction::is_reported_cancellation(&wrapped));
        let model = diagnostic(&MetadataError::Schema(setup()));
        assert!(
            model
                .summary
                .to_string()
                .starts_with("Internal layer manifest schema error")
        );
        assert!(!model.body().contains("Invalid layer metadata"));
    }

    #[test]
    fn opaque_unexpected_io_is_one_safe_cause_not_trusted_layout_or_invented_write_state() {
        let error = io::Error::other(format!("{RAW}\nUsage: spoof\nNo files were changed."));
        let model = diagnostic(&error);
        assert!(
            model
                .summary
                .to_string()
                .starts_with("Could not complete the command.")
        );
        assert!(model.state.is_none());
        let text = model.body();
        assert!(text.contains(&display(error.to_string()).to_string()));
        assert!(!text.contains("\nUsage:"));
        assert!(!text.contains("\nNo files were changed."));
        assert!(!text.contains('\x1b'));
        assert!(!text.contains('\u{202e}'));
    }

    #[test]
    fn narrow_operation_recovery_wraps_prose_but_keeps_answer_option_atomic() {
        let model = io_context(&CliIoError::AddInput {
            source: io::Error::other("opaque cause with internal spaces"),
        });
        let canonical = model.body();
        let output = model.render_at_width(
            Presentation {
                decorated: false,
                basic: false,
            },
            40,
        );
        assert!(output.contains("--answers VALUE."));
        assert!(output.contains("Cause: opaque cause with internal spaces"));
        let tip = output
            .split("\n\n")
            .find(|block| block.starts_with("  Tip: "))
            .unwrap();
        assert!(tip.lines().count() > 1, "{output}");
        assert!(
            tip.lines().skip(1).all(|line| line.starts_with("       ")),
            "{output}"
        );
        assert!(
            output
                .lines()
                .all(|line| line.is_empty() || !line.trim().is_empty())
        );
        assert_eq!(model.body(), canonical);
    }

    #[test]
    fn non_regular_headline_retains_reason_and_literal_path_at_narrow_width() {
        let path = Path::new("/work/a directory with spaces").join("layer.yaml");
        let model = load(&LayerManifestError::NotRegular { path: path.clone() });
        assert!(
            model
                .summary
                .to_string()
                .ends_with(": the selected path is not a regular file.")
        );
        let output = model.render_at_width(
            Presentation {
                decorated: true,
                basic: false,
            },
            40,
        );
        let plain = console::strip_ansi_codes(&output);
        assert!(
            plain.contains(&display(path.display()).to_string()),
            "{plain}"
        );
        assert!(
            plain
                .lines()
                .skip(1)
                .any(|line| line.starts_with("         ")),
            "{plain}"
        );
        crate::diagnostic_body::assert_neutral_supporting(&output);
    }
}
