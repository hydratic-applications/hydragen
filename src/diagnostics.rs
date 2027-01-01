use std::fmt;
use std::io::{self, Write};
use std::path::PathBuf;

#[cfg(test)]
use hydragen::diagnostic_text::display;
use hydragen::{CreatedLayerManifest, LayerManifestDiscovery, LayerManifestFormat};

use crate::diagnostic_body::DiagnosticText as Text;
use crate::diagnostic_paths::{PathContext, PathRole};
use crate::presentation::{Presentation, Severity};

/// CLI-only context carried beside, rather than substituted into, typed errors.
#[derive(Debug)]
pub(crate) struct LayerContextError {
    source: Box<dyn std::error::Error>,
    paths: PathContext,
}

impl fmt::Display for LayerContextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Context affects CLI adaptation, not the wrapped error's own Display
        // contract or typed source chain.
        fmt::Display::fmt(self.source.as_ref(), formatter)
    }
}

impl std::error::Error for LayerContextError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.source.as_ref())
    }
}

/// Inspect the underlying command error without discarding its owning wrapper.
/// Only this module's typed context wrappers are peeled, never arbitrary source
/// chains (which may contain independently meaningful failure or ownership data).
pub(crate) fn original_error<'a>(
    mut error: &'a (dyn std::error::Error + 'static),
) -> &'a (dyn std::error::Error + 'static) {
    while let Some(contextual) = error.downcast_ref::<LayerContextError>() {
        error = contextual.source.as_ref();
    }
    error
}

pub(crate) fn in_layer(
    source: Box<dyn std::error::Error>,
    root: &std::path::Path,
    invocation: &std::path::Path,
) -> Box<dyn std::error::Error> {
    if crate::interaction::is_reported_cancellation(source.as_ref()) {
        return source;
    }
    if matches!(
        source.downcast_ref::<AddCommandError>(),
        Some(AddCommandError::Verification { .. })
    ) || matches!(
        source.downcast_ref::<RemoveCommandError>(),
        Some(RemoveCommandError::Verification { .. })
    ) {
        // Verification already owns its established root and invocation facts.
        return source;
    }
    Box::new(LayerContextError {
        source,
        paths: PathContext::new(Some(root), Some(invocation)),
    })
}

mod add_verification;
mod badge_install;
pub(crate) use badge_install::ledger_details as badge_ledger_details;
pub(crate) use badge_install::preflight_in as badge_install_preflight_in;
pub(crate) use badge_install::{
    execution_diagnostic as badge_execution_diagnostic,
    verification_diagnostic as badge_verification_diagnostic,
};
mod badges;
mod content;
mod io_context;
mod operations;
mod questions;
pub(crate) mod removal;

pub(crate) use removal::RemoveCommandError;

pub(crate) use badge_install::diagnostic as badge_install_invocation;
pub(crate) use badge_install::preflight as badge_install_preflight;
pub(crate) use badges::diagnostic as badge_diagnostic;
pub(crate) use io_context::{CliIoError, CompletionChannel};

#[derive(Debug)]
pub enum AuthorInputError {
    Invalid {
        flag: &'static str,
        source: hydragen::layer_manifest::schema::Error,
    },
    Conflict {
        flag: &'static str,
        field: &'static str,
    },
}

impl fmt::Display for AuthorInputError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&operations::author_input(self).body())
    }
}

impl std::error::Error for AuthorInputError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Invalid { source, .. } => Some(source),
            Self::Conflict { .. } => None,
        }
    }
}

/// The state of the layer manifest when completion reporting starts, not an
/// inference from the error text or a fresh filesystem observation.
/// Updated includes formatting-only replacement; semantic additions are tracked
/// separately by the question/dependency plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddCompletionState {
    Updated,
    Unchanged,
}

#[derive(Debug)]
pub enum AddCommandError {
    CurrentDirectory(io::Error),
    Verification {
        failure: hydragen::dependencies::AddFailure,
        invocation: PathBuf,
    },
    Edit(Box<hydragen::layer_manifest::edit::EditError>),
    Questions(hydragen::questions::QuestionFailure),
    AnswerInput {
        failure: hydragen::questions::QuestionFailure,
        origin: hydragen::questions::SuppliedAnswerOrigin,
    },
    Input(io::Error),
    AnswerFile(hydragen::questions::AnswerFileError),
    AnswerInline(Box<hydragen::questions::InlineAnswerError>),
    Replacement(hydragen::replacement::ReplaceLayerManifestError),
    Completion {
        state: AddCompletionState,
        layer: String,
        path: PathBuf,
        source: io::Error,
    },
}

impl fmt::Display for AddCommandError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&operations::add(self).body())
    }
}

impl std::error::Error for AddCommandError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(match self {
            Self::CurrentDirectory(source) | Self::Completion { source, .. } => source,
            Self::Verification { failure, .. } => failure,
            Self::Edit(source) => source.as_ref(),
            Self::Questions(source) => source,
            Self::AnswerInput { failure, .. } => failure,
            Self::Input(source) => source,
            Self::AnswerFile(source) => source,
            Self::AnswerInline(source) => source.as_ref(),
            Self::Replacement(source) => source,
        })
    }
}

#[cfg(test)]
pub fn error_message(error: &(dyn std::error::Error + 'static)) -> String {
    operations::diagnostic(error).body()
}

/// Init badge integration retains this structured creation state before moving
/// its owner into the invocation error. Do not flatten and reparse the body.
pub(crate) fn init_creation(
    error: &hydragen::InitCreationError,
) -> crate::diagnostic_body::Diagnostic {
    operations::creation(error)
}

pub(crate) fn init_creation_in(
    error: &hydragen::InitCreationError,
    paths: &PathContext,
) -> crate::diagnostic_body::Diagnostic {
    operations::creation_in(error, paths)
}

/// Keep roles intact through the terminal boundary; Display/body is plain only.
pub fn render_error(
    error: &(dyn std::error::Error + 'static),
    presentation: Presentation,
) -> String {
    operations::diagnostic(error).render(presentation)
}

/// Shared by init and future layer manifest readers, before refusing or loading a candidate.
#[cfg(test)]
fn duplicate_warning(
    discovery: &LayerManifestDiscovery,
) -> Option<crate::diagnostic_body::Diagnostic> {
    duplicate_warning_in(discovery, &PathContext::default())
}

fn duplicate_warning_in(
    discovery: &LayerManifestDiscovery,
    paths: &PathContext,
) -> Option<crate::diagnostic_body::Diagnostic> {
    if !discovery.has_duplicates() {
        return None;
    }
    let selected = discovery.selected()?.format.filename();
    let mut priority = Text::default();
    for (index, format) in LayerManifestFormat::ALL.iter().enumerate() {
        if index != 0 {
            priority = priority.then_prose(" > ");
        }
        priority = priority.then_literal(format.filename());
    }
    let mut summary = Text::prose("Multiple layer manifests found in '")
        .then_literal(paths.path(&discovery.directory, PathRole::FileSystem))
        .then_prose("': ");
    for (index, candidate) in discovery.candidates.iter().enumerate() {
        summary = summary.then_prose(
            hydragen::inline_list::Conjunction::And.separator(index, discovery.candidates.len()),
        );
        summary = summary.then_literal(candidate.format.filename());
    }
    let mut model = crate::diagnostic_body::Diagnostic::new(summary.then_prose("."));
    model.details.push(
        Text::literal(selected)
            .then_prose(" takes priority (priority: ")
            .then(priority)
            .then_prose(")."),
    );
    model.correction = Some(Text::prose(
        "Layer manifests are not merged; keep only the intended layer manifest.",
    ));
    Some(model)
}

pub(crate) fn warn_duplicates_in(
    discovery: &LayerManifestDiscovery,
    root: Option<&std::path::Path>,
    directory: &std::path::Path,
    presentation: Presentation,
    invocation: &crate::presentation::InvocationOutput,
) {
    let paths = PathContext::new(root, Some(directory));
    if let Some(mut warning) = duplicate_warning_in(discovery, &paths) {
        paths.explain(&mut warning);
        report_warning(&warning, presentation, invocation);
    }
}

fn observation_warning(
    created: &CreatedLayerManifest,
) -> Option<crate::diagnostic_body::Diagnostic> {
    let paths = PathContext::selected(&created.path);
    match &created.observation {
        Ok(discovery) => duplicate_warning_in(discovery, &paths),
        Err(error) => {
            let mut model = crate::diagnostic_body::Diagnostic::new(
                Text::prose("Layer manifest '")
                    .then_literal(paths.path(&created.path, PathRole::FileSystem))
                    .then_prose("' was created, but duplicate checking failed."),
            );
            let cause = operations::load_in(error, &paths);
            model.details.push(cause.summary);
            model.details.extend(cause.details);
            model.correction = if matches!(
                error,
                hydragen::LayerManifestError::Io { .. }
                    | hydragen::LayerManifestError::Metadata {
                        source: hydragen::MetadataError::Schema(
                            hydragen::layer_manifest::schema::Error::Setup { .. }
                        ),
                        ..
                    }
                    | hydragen::LayerManifestError::Compatibility {
                        source: hydragen::compatibility::Error::Schema(
                            hydragen::layer_manifest::schema::Error::Setup { .. }
                        ),
                        ..
                    }
            ) {
                cause.correction
            } else {
                Some(Text::prose(
                    "Inspect the reported paths and resolve the duplicate-checking failure; the layer manifest was already created.",
                ))
            };
            Some(model)
        }
    }
}

pub fn report_observation(
    created: &CreatedLayerManifest,
    presentation: Presentation,
    invocation: &crate::presentation::InvocationOutput,
) {
    report_observation_to(created, presentation, invocation, &mut io::stderr().lock());
}

/// The production stderr boundary, with an injected writer for bounded delivery
/// tests. It neither re-observes the filesystem nor changes creation state.
pub(crate) fn report_observation_to(
    created: &CreatedLayerManifest,
    presentation: Presentation,
    invocation: &crate::presentation::InvocationOutput,
    stderr: &mut impl Write,
) {
    if let Some(warning) = observation_warning(created) {
        report_warning_to(&warning, presentation, invocation, stderr);
    }
}

fn report_warning(
    warning: &crate::diagnostic_body::Diagnostic,
    presentation: Presentation,
    invocation: &crate::presentation::InvocationOutput,
) {
    report_warning_to(warning, presentation, invocation, &mut io::stderr().lock());
}

fn report_warning_to(
    warning: &crate::diagnostic_body::Diagnostic,
    presentation: Presentation,
    invocation: &crate::presentation::InvocationOutput,
    stderr: &mut impl Write,
) {
    // Warning delivery is deliberately best effort, including a failed opening
    // gap. Do not convert a completed creation into failure or retry its prefix.
    let _ = invocation.begin(stderr).and_then(|()| {
        write!(
            stderr,
            "{}",
            warning.render_severity(presentation, Severity::Warning)
        )
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use hydragen::{InitCreationError, InitError};
    use std::fs;

    #[test]
    fn original_error_peels_only_owned_layer_context_not_arbitrary_sources() {
        #[derive(Debug)]
        struct Retained(io::Error);
        impl fmt::Display for Retained {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Display::fmt(&self.0, f)
            }
        }
        impl std::error::Error for Retained {
            fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
                Some(&self.0)
            }
        }
        let retained: Box<dyn std::error::Error> = Box::new(Retained(io::Error::other("original")));
        let first = in_layer(
            retained,
            std::path::Path::new("/repo"),
            std::path::Path::new("/repo/sub"),
        );
        let second = in_layer(
            first,
            std::path::Path::new("/repo"),
            std::path::Path::new("/repo/sub"),
        );
        let original = original_error(second.as_ref());
        assert!(original.is::<Retained>());
        assert!(original.source().unwrap().is::<io::Error>());
        assert!(
            second.is::<LayerContextError>(),
            "inspection does not consume the owning context"
        );
    }

    fn failed_observation(path: PathBuf) -> CreatedLayerManifest {
        use hydragen::layer_manifest::schema;
        CreatedLayerManifest {
            path: path.clone(),
            observation: Err(hydragen::LayerManifestError::Metadata {
                path,
                source: hydragen::MetadataError::Schema(schema::Error::Setup {
                    message: "配置\\literal\x1b[2J\nsetup".into(),
                    detail: Some(Box::new(schema::Violation {
                        instance_path: "/name\nfield".into(),
                        keyword: "type".into(),
                        schema_path: "/$defs/name/type".into(),
                        message: "opaque\x1b[2J\nconstraint".into(),
                        kind: schema::ViolationKind::Other,
                    })),
                }),
            }),
        }
    }

    #[test]
    fn failed_observation_delivery_keeps_roles_blocks_stderr_and_one_shared_opening_gap() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("layer.yaml");
        let bytes = b"name: app\n";
        fs::write(&path, bytes).unwrap();
        let created = failed_observation(path.clone());
        for decorated in [false, true] {
            for stdout_first in [false, true] {
                let presentation = Presentation {
                    decorated,
                    basic: false,
                };
                let invocation = crate::presentation::InvocationOutput::new(true);
                let mut stdout = Vec::new();
                if stdout_first {
                    invocation.begin(&mut stdout).unwrap();
                    writeln!(stdout, "Layer initialised.").unwrap();
                }
                let before_warning = stdout.clone();
                let mut stderr = Vec::new();
                report_observation_to(&created, presentation, &invocation, &mut stderr);
                assert_eq!(
                    stdout, before_warning,
                    "warnings use only their stderr writer"
                );
                let delivered = String::from_utf8(stderr).unwrap();
                assert_eq!(delivered.starts_with('\n'), !stdout_first);
                let delivered = delivered.strip_prefix('\n').unwrap_or(&delivered);
                let plain = console::strip_ansi_codes(delivered);
                let prefix = if decorated {
                    "▲ Warning:"
                } else {
                    "Warning:"
                };
                assert!(plain.starts_with(prefix));
                assert_eq!(plain.matches("Warning:").count(), 1);
                assert!(plain.contains("was created, but duplicate checking failed."));
                assert!(plain.contains(
                    "\n\n  Details: 配置\\literal\\x1b[2J\\nsetup\n\n  Field: /name\\nfield\n  Constraint: (type): opaque\\x1b[2J\\nconstraint\n\n  Schema rule: '/$defs/name/type'\n\n  Tip:"
                ), "{plain}");
                let mut previous = 0;
                for label in [
                    "Layer manifest:",
                    "Details:",
                    "Field:",
                    "Constraint:",
                    "Schema rule:",
                    "Tip:",
                ] {
                    let at = plain.find(label).unwrap();
                    assert!(at > previous, "{plain}");
                    previous = at;
                    if decorated {
                        assert!(delivered.contains(&crate::help::diagnostic_label(label, true)));
                    }
                }
                assert!(!plain.contains("No files were changed"));
                assert!(!plain.contains("\n\n\n"));
                assert!(
                    plain
                        .lines()
                        .all(|line| line.is_empty() || !line.chars().all(char::is_whitespace))
                );
                assert!(!delivered.contains("\x1b[2J"));
                crate::diagnostic_body::assert_neutral_supporting(delivered);
                invocation.begin(&mut stdout).unwrap();
                writeln!(stdout, "Completion remains successful.").unwrap();
                let stdout = String::from_utf8(stdout).unwrap();
                assert!(!stdout.contains("Warning:"));
                assert_eq!(stdout.starts_with('\n'), stdout_first);
                assert!(!stdout.contains("\n\n"));
                assert_eq!(created.path, path);
                assert!(created.observation.is_err());
                assert_eq!(fs::read(&path).unwrap(), bytes);
            }
        }
    }

    #[test]
    fn failed_observation_delivery_is_best_effort_even_when_gap_or_body_writes_fail() {
        struct FailingStderr {
            budget: usize,
            bytes: Vec<u8>,
            calls: usize,
        }
        impl Write for FailingStderr {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                self.calls += 1;
                if self.budget == 0 {
                    return Err(io::ErrorKind::BrokenPipe.into());
                }
                let count = self.budget.min(bytes.len());
                self.bytes.extend_from_slice(&bytes[..count]);
                self.budget -= count;
                Ok(count)
            }
            fn flush(&mut self) -> io::Result<()> {
                panic!("warning delivery must not add a flush or recovery probe");
            }
        }
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("layer.yaml");
        fs::write(&path, b"name: app\n").unwrap();
        let created = failed_observation(path.clone());
        for budget in [0, 1, 40] {
            let invocation = crate::presentation::InvocationOutput::new(true);
            let mut stderr = FailingStderr {
                budget,
                bytes: Vec::new(),
                calls: 0,
            };
            // The actual report boundary returns (), not an error that could
            // change the completed operation's status.
            report_observation_to(
                &created,
                Presentation {
                    decorated: true,
                    basic: false,
                },
                &invocation,
                &mut stderr,
            );
            assert!(stderr.calls > 0);
            assert_eq!(stderr.bytes.len(), budget);
            let mut stdout = Vec::new();
            invocation.begin(&mut stdout).unwrap();
            writeln!(stdout, "Completion remains successful.").unwrap();
            assert_eq!(
                stdout, b"Completion remains successful.\n",
                "a failed warning attempt still owns the opening gap"
            );
            assert_eq!(created.path, path);
            assert!(created.observation.is_err());
            assert_eq!(fs::read(&path).unwrap(), b"name: app\n");
        }
    }

    #[test]
    fn terminal_error_delivery_retains_authored_roles_and_plain_display_is_unstyled() {
        let error = AuthorInputError::Conflict {
            flag: "--author-email",
            field: "author.email",
        };
        let presentation = Presentation {
            decorated: true,
            basic: false,
        };
        let styled = render_error(&error, presentation);
        let label = crate::help::diagnostic_label("Field:", true);
        assert!(styled.contains(&format!("{label} author.email\n\n")));
        assert!(styled.contains(&crate::help::diagnostic_label("Tip:", true)));
        assert!(!styled.contains("\x1b[36mauthor.email"));
        assert_eq!(
            console::strip_ansi_codes(&styled),
            format!(
                "✕ {}",
                render_error(
                    &error,
                    Presentation {
                        decorated: false,
                        basic: false
                    }
                )
            )
        );
        assert!(!error.to_string().contains('\x1b'));
        assert_eq!(styled.matches("No files were changed.").count(), 1);
        crate::diagnostic_body::assert_neutral_supporting(&styled);
    }

    #[test]
    fn structured_observation_warning_keeps_neutral_context_and_completed_write_state() {
        let raw = "配置\\literal\x1b[2J\n\u{202e}";
        let created = CreatedLayerManifest {
            path: "/app/layer.yaml".into(),
            observation: Err(hydragen::LayerManifestError::Io {
                action: "inspect layer manifest path",
                path: "/app/layer.yaml".into(),
                source: io::Error::other(raw),
            }),
        };
        let model = observation_warning(&created).unwrap();
        let styled = model.render_severity(
            Presentation {
                decorated: true,
                basic: false,
            },
            Severity::Warning,
        );
        assert!(styled.starts_with("\x1b[33m▲ Warning:"));
        assert!(styled.contains(&format!(
            "{} {}",
            crate::help::diagnostic_label("Cause:", true),
            display(raw)
        )));
        assert!(styled.contains(&crate::help::diagnostic_label("Tip:", true)));
        assert!(!styled.contains("\x1b[2J"));
        assert_eq!(
            console::strip_ansi_codes(&styled),
            format!(
                "▲ {}",
                model.render_severity(
                    Presentation {
                        decorated: false,
                        basic: false
                    },
                    Severity::Warning
                )
            )
        );
        assert!(styled.contains("was created"));
        assert!(!styled.contains("No files were changed"));
        crate::diagnostic_body::assert_neutral_supporting(&styled);
    }

    fn verification(failure: hydragen::dependencies::AddFailure) -> AddCommandError {
        AddCommandError::Verification {
            failure,
            invocation: "/work/app".into(),
        }
    }

    #[test]
    fn author_error_sources_preserve_validation_facts_and_conflicts_have_no_cause() {
        use hydragen::layer_manifest::schema;
        use std::error::Error;
        let source = schema::validate_field("author.name", "").unwrap_err();
        let invalid = AuthorInputError::Invalid {
            flag: "--author",
            source: source.clone(),
        };
        assert_eq!(
            invalid.source().unwrap().downcast_ref::<schema::Error>(),
            Some(&source)
        );
        let body = invalid.to_string();
        assert_eq!(error_message(&invalid), body);
        assert!(body.starts_with(
            "Invalid value for '--author': the value must contain at least one non-whitespace character."
        ));
        assert!(body.contains("non-blank"));
        assert_eq!(body.matches("No files were changed.").count(), 1);
        let conflict = AuthorInputError::Conflict {
            flag: "--author-email",
            field: "author.email",
        };
        assert!(conflict.source().is_none());
        assert_eq!(error_message(&conflict), conflict.to_string());
        assert!(
            conflict
                .to_string()
                .contains("Supply the same contact in both flags")
        );
    }

    #[test]
    fn add_error_sources_retain_the_typed_failure_and_display_dispatch_contract() {
        use hydragen::layer_manifest::{edit::EditError, schema};
        use hydragen::questions::{AnswerFileError, InlineAnswerError, QuestionFailure};
        use std::error::Error;
        let setup = || schema::Error::Setup {
            message: "validator unavailable".into(),
            detail: None,
        };
        let missing = || QuestionFailure {
            issues: vec![hydragen::questions::QuestionIssue {
                layer_name: "rules".into(),
                dependency: Some(hydragen::dependencies::DeclaredDependency {
                    name: "rules".into(),
                    reference: "../rules".into(),
                    source: hydragen::dependencies::DependencySource::Local {
                        directory: "/rules".into(),
                    },
                    origin: hydragen::dependencies::SourceOrigin::Current,
                }),
                answer_key: "../rules".into(),
                question_id: Some("q".into()),
                source_path: Some("/rules/layer.yaml".into()),
                origin: None,
                error: hydragen::questions::QuestionError::Missing,
            }],
        };
        let root = tempfile::tempdir().unwrap();
        let replacement = hydragen::replacement::replace_layer_manifest(
            &root.path().join("missing.yaml"),
            b"name: app\n",
        )
        .unwrap_err();
        let cases = [
            (
                AddCommandError::CurrentDirectory(io::Error::other("directory unavailable")),
                "Could not determine the current directory.",
            ),
            (
                verification(hydragen::dependencies::AddFailure {
                    directory: None,
                    discoveries: vec![],
                    errors: vec![hydragen::dependencies::DependencyFailure {
                        origin: hydragen::dependencies::SourceOrigin::Current,
                        error: hydragen::dependencies::DependencyError::MissingCurrent {
                            invocation: "/work/app".into(),
                        },
                    }],
                }),
                "No layer manifest found in this directory or its parents.",
            ),
            (
                AddCommandError::Edit(Box::new(EditError::UnintendedChange {
                    path: "/app/layer.yaml".into(),
                    format: LayerManifestFormat::Yaml,
                    reason: "unexpected answer removal".into(),
                })),
                "Refused unsafe edit",
            ),
            (
                AddCommandError::Questions(missing()),
                "Missing answer for layer '../rules (rules)', question 'q'.",
            ),
            (
                AddCommandError::AnswerInput {
                    failure: missing(),
                    origin: hydragen::questions::SuppliedAnswerOrigin::Inline,
                },
                "Missing answer for layer '../rules (rules)', question 'q'.",
            ),
            (
                AddCommandError::Input(io::Error::other("input unavailable")),
                "Could not complete the command.",
            ),
            (
                AddCommandError::AnswerFile(AnswerFileError::Shape {
                    path: "/app/answers.json".into(),
                    source: setup(),
                }),
                "Internal layer manifest schema error.",
            ),
            (
                AddCommandError::AnswerInline(Box::new(InlineAnswerError::Shape {
                    source: Box::new(setup()),
                })),
                "Internal layer manifest schema error.",
            ),
            (
                AddCommandError::Replacement(replacement),
                "Could not inspect the selected layer manifest",
            ),
            (
                AddCommandError::Completion {
                    state: AddCompletionState::Updated,
                    layer: "app".into(),
                    path: "/app/layer.yaml".into(),
                    source: io::Error::other("output unavailable"),
                },
                "Could not report completion for 'app'.",
            ),
        ];
        for (error, headline) in cases {
            let source = error.source().expect("every add failure retains its cause");
            match &error {
                AddCommandError::CurrentDirectory(expected)
                | AddCommandError::Input(expected)
                | AddCommandError::Completion {
                    source: expected, ..
                } => {
                    assert!(std::ptr::eq(
                        source.downcast_ref::<io::Error>().unwrap(),
                        expected
                    ));
                }
                AddCommandError::Verification {
                    failure: expected, ..
                } => {
                    assert!(std::ptr::eq(
                        source
                            .downcast_ref::<hydragen::dependencies::AddFailure>()
                            .unwrap(),
                        expected
                    ));
                }
                AddCommandError::Edit(expected) => {
                    assert!(std::ptr::eq(
                        source.downcast_ref::<EditError>().unwrap(),
                        expected.as_ref()
                    ));
                }
                AddCommandError::Questions(expected)
                | AddCommandError::AnswerInput {
                    failure: expected, ..
                } => {
                    assert!(std::ptr::eq(
                        source.downcast_ref::<QuestionFailure>().unwrap(),
                        expected
                    ));
                }
                AddCommandError::AnswerFile(expected) => {
                    assert!(std::ptr::eq(
                        source.downcast_ref::<AnswerFileError>().unwrap(),
                        expected
                    ));
                }
                AddCommandError::AnswerInline(expected) => {
                    assert!(std::ptr::eq(
                        source.downcast_ref::<InlineAnswerError>().unwrap(),
                        expected.as_ref()
                    ));
                }
                AddCommandError::Replacement(expected) => {
                    assert!(std::ptr::eq(
                        source
                            .downcast_ref::<hydragen::replacement::ReplaceLayerManifestError>()
                            .unwrap(),
                        expected
                    ));
                }
            }
            let body = error.to_string();
            assert!(body.starts_with(headline), "{body}");
            assert_eq!(error_message(&error), body);
            if matches!(
                error,
                AddCommandError::AnswerFile(_) | AddCommandError::AnswerInline(_)
            ) {
                assert!(body.contains("validator unavailable"));
                assert!(body.contains("changing valid input will not resolve it"));
                assert_eq!(body.matches("No files were changed.").count(), 1);
                assert!(!body.contains("correct the reported field"));
            }
        }
    }

    #[test]
    fn observation_setup_failure_reports_internal_recovery_after_creation() {
        let created = CreatedLayerManifest {
            path: "/app/layer.yaml".into(),
            observation: Err(hydragen::LayerManifestError::Metadata {
                path: "/app/layer.yaml".into(),
                source: hydragen::MetadataError::Schema(
                    hydragen::layer_manifest::schema::Error::Setup {
                        message: "validator unavailable".into(),
                        detail: None,
                    },
                ),
            }),
        };
        let warning = observation_warning(&created).unwrap().body();
        assert!(warning.starts_with("Layer manifest 'layer.yaml' was created"));
        assert!(warning.contains("Internal layer manifest schema error."));
        assert!(warning.contains("changing valid input will not resolve it"));
        assert!(!warning.contains("No files were changed"));
        assert!(!warning.contains("Inspect the reported paths"));
    }

    #[test]
    fn supplied_missing_layer_manifest_uses_the_approved_direct_body() {
        use hydragen::dependencies::{
            AddFailure, DependencyError, DependencyFailure, SourceOrigin,
        };
        let failure = AddFailure {
            directory: Some("/work/app".into()),
            discoveries: vec![],
            errors: vec![DependencyFailure {
                origin: SourceOrigin::Argument {
                    index: 0,
                    reference: "../layer-b".into(),
                },
                error: DependencyError::LayerManifest(std::sync::Arc::new(
                    hydragen::LayerManifestError::Missing {
                        directory: "/work/layer-b".into(),
                    },
                )),
            }],
        };
        assert_eq!(
            verification(failure).to_string(),
            concat!(
                "No layer manifest found in '../layer-b'.\n\n",
                "Tip: Choose an existing layer directory, or run 'hydragen init' ",
                "in '../layer-b' to initialise it as a layer.\n\n",
                "No files were changed."
            )
        );
    }

    #[test]
    fn missing_current_layer_is_a_direct_prerequisite_without_path_or_batch_wrapper() {
        use hydragen::dependencies::{
            AddFailure, DependencyError, DependencyFailure, SourceOrigin,
        };
        let invocation = PathBuf::from("/work/private\u{1b}[2J\n/project");
        let failure = AddFailure {
            directory: None,
            discoveries: Vec::new(),
            errors: vec![DependencyFailure {
                origin: SourceOrigin::Current,
                error: DependencyError::MissingCurrent {
                    invocation: invocation.clone(),
                },
            }],
        };
        let expected = concat!(
            "No layer manifest found in this directory or its parents.\n\n",
            "Tip: Run this command from an existing layer directory, or run ",
            "'hydragen init' in the directory you want to use as a layer.\n\n",
            "No files were changed."
        );
        assert_eq!(verification(failure).to_string(), expected);

        // Do not discard path/source details from other origins or a batch.
        for (origin, extra_failure) in [
            (
                SourceOrigin::Argument {
                    index: 0,
                    reference: "../source".into(),
                },
                false,
            ),
            (SourceOrigin::Current, true),
        ] {
            let mut errors = vec![DependencyFailure {
                origin,
                error: DependencyError::MissingCurrent {
                    invocation: invocation.clone(),
                },
            }];
            if extra_failure {
                errors.push(DependencyFailure {
                    origin: SourceOrigin::Argument {
                        index: 1,
                        reference: "../missing".into(),
                    },
                    error: DependencyError::NotDirectory {
                        path: "/work/missing".into(),
                    },
                });
            }
            let message = verification(AddFailure {
                directory: None,
                discoveries: Vec::new(),
                errors,
            })
            .to_string();
            assert!(message.starts_with(if extra_failure {
                "Dependency checks failed"
            } else {
                "No layer manifest found"
            }));
            assert!(message.contains(&display(invocation.display()).to_string()));
            if extra_failure {
                assert!(message.contains("Source '../missing'"));
            }
            assert!(!message.contains('\u{1b}'));
            assert_eq!(message.matches("No files were changed.").count(), 1);
        }
    }

    #[test]
    fn completion_and_current_directory_errors_escape_data_but_preserve_state_and_style() {
        let raw = "bad\u{1b}[2J\r\n\t\u{9b}\u{202e}";
        let escaped = r"bad\x1b[2J\r\n\t\u{9b}\u{202e}";
        for state in [AddCompletionState::Updated, AddCompletionState::Unchanged] {
            let error = AddCommandError::Completion {
                state,
                layer: "app".into(),
                path: std::path::Path::new(raw).join("layer.json"),
                source: io::Error::other(raw.to_owned()),
            };
            let message = error.to_string();
            assert!(
                message.contains(&format!("\nCompletion output failed: {escaped}\n")),
                "{message:?}"
            );
            assert!(
                !message.chars().any(|ch| ch.is_control() && ch != '\n'),
                "{message:?}"
            );
            assert!(!message.contains('\u{202e}'));
            assert!(!message.contains("No files were changed"));
            match state {
                AddCompletionState::Updated => {
                    assert!(message.contains("'layer.json' was already updated"))
                }
                AddCompletionState::Unchanged => assert!(message.contains("was not updated")),
            }
            let presentation = Presentation {
                decorated: true,
                basic: false,
            };
            let styled = render_error(&error, presentation);
            assert!(styled.contains("\u{1b}[31m"), "{styled:?}");
            assert!(!styled.contains("\u{1b}[2J"), "{styled:?}");
            let plain = console::strip_ansi_codes(&styled);
            assert!(plain.starts_with("✕ Error: Could not report"));
            assert!(
                plain.contains(&format!("\n  Completion output failed: {escaped}\n")),
                "{plain:?}"
            );
        }
        let error = AddCommandError::CurrentDirectory(io::Error::other(raw.to_owned()));
        let message = error.to_string();
        assert!(
            message.contains(&format!("Cause: {escaped}\n")),
            "{message:?}"
        );
    }

    #[test]
    fn observation_warning_escapes_raw_data_without_escaping_structured_layout() {
        let raw = "bad\u{1b}[2J\n\t";
        let escaped = r"bad\x1b[2J\n\t";
        let path = std::path::Path::new(raw).join("layer.json");
        let created = CreatedLayerManifest {
            path: path.clone(),
            observation: Err(hydragen::LayerManifestError::Io {
                action: "inspect layer manifest path",
                path,
                source: io::Error::other(raw.to_owned()),
            }),
        };
        let warning = observation_warning(&created).unwrap().body();
        assert_eq!(warning.matches(escaped).count(), 1, "{warning:?}");
        assert!(warning.contains("'layer.json' was created"));
        assert!(warning.contains("\n\n"), "{warning:?}");
        assert!(warning.contains("Tip:"), "{warning:?}");
        assert!(!warning.contains('\u{1b}'), "{warning:?}");
        assert!(!warning.contains("No files were changed"));
    }

    #[test]
    fn replacement_failure_preserves_primary_error_without_unconditional_no_files_claim() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("missing-layer.yaml");
        let error =
            hydragen::replacement::replace_layer_manifest(&path, b"name: app\n").unwrap_err();
        let cause = error.io_error().to_string();
        let message = AddCommandError::Replacement(error).to_string();
        assert!(message.starts_with("Could not inspect the selected layer manifest at '"));
        assert!(message.contains(&cause));
        assert!(message.contains("was not replaced."));
        assert!(message.contains("'missing-layer.yaml'"));
        assert!(!message.contains("No files were changed"));
        assert!(!message.contains("already updated"));
    }

    #[test]
    fn current_directory_collisions_name_the_file_for_preflight_and_creation() {
        for format in LayerManifestFormat::ALL {
            let path = std::path::Path::new("/a/long/project/directory").join(format.filename());
            let error = InitError::ExistingLayerManifest { path: path.clone() };
            let message = error_message(&error);
            assert_eq!(
                message,
                format!(
                    "This directory already has a layer manifest ({}).\n\nInitialisation creates a new layer manifest; it won’t overwrite an existing one.",
                    format.filename()
                )
            );
            assert!(!message.contains(&path.display().to_string()));
            assert!(error.to_string().contains(&path.display().to_string()));
            let creation_error = InitCreationError::from(error);
            assert_eq!(error_message(&creation_error), message);
        }
    }

    #[test]
    fn other_init_errors_retain_their_full_diagnostic_paths() {
        let path = std::path::Path::new("/another/project/directory");
        for error in [
            InitError::NestedRepository {
                root: path.to_owned(),
            },
            InitError::Io {
                action: "inspect layer manifest path",
                path: path.join("layer.yaml"),
                source: io::ErrorKind::PermissionDenied.into(),
            },
        ] {
            let message = error_message(&error);
            assert!(message.contains(&path.display().to_string()));
            assert!(message.contains("Tip:"));
            assert_eq!(message.matches("No files were changed.").count(), 1);
        }
    }

    #[test]
    fn warning_survives_load_failure_and_precedes_the_error() {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("layer.json"), "{}").unwrap();
        fs::write(directory.path().join("layer.yaml"), "[").unwrap();
        let discovery = hydragen::discover(directory.path()).unwrap();
        let warning_model = duplicate_warning(&discovery).unwrap();
        let warning = warning_model.body();
        assert!(warning.contains("layer.yaml and layer.json."));
        assert!(warning.contains("layer.yaml takes priority"));
        let error = discovery.load().unwrap_err();
        let output = format!(
            "{}Error: {error}\n",
            warning_model.render_severity(
                Presentation {
                    decorated: false,
                    basic: false
                },
                Severity::Warning
            )
        );
        assert!(output.starts_with("Warning: Multiple layer manifests"));
        assert!(output.contains("layer.yaml and layer.json."));
        assert!(output.contains("layer.yaml takes priority"));
        assert!(
            output
                .contains("Layer manifests are not merged; keep only the intended layer manifest.")
        );
        assert_eq!(output.matches("Warning:").count(), 1);
        assert!(!output.contains("Using"));
        assert!(!output.contains('\x1b'));
    }

    #[test]
    fn duplicate_filename_inventory_uses_oxford_comma_without_changing_priority_syntax() {
        let directory = tempfile::tempdir().unwrap();
        for name in ["layer.yaml", "layer.toml", "layer.json"] {
            fs::write(directory.path().join(name), "").unwrap();
        }
        let discovery = hydragen::discover(directory.path()).unwrap();
        let warning = duplicate_warning(&discovery).unwrap().body();
        assert!(warning.contains(": layer.yaml, layer.toml, and layer.json."));
        assert!(warning.contains("layer.yaml > layer.yml > layer.toml > layer.json > layer.jsonc"));
    }

    #[test]
    fn no_duplicates_means_no_warning() {
        let directory = tempfile::tempdir().unwrap();
        assert!(duplicate_warning(&hydragen::discover(directory.path()).unwrap()).is_none());
        fs::create_dir(directory.path().join("layer.yaml")).unwrap();
        assert!(duplicate_warning(&hydragen::discover(directory.path()).unwrap()).is_none());
    }

    #[test]
    fn failed_observation_names_the_already_created_path() {
        let path = std::path::PathBuf::from("/project/layer.jsonc");
        let created = CreatedLayerManifest {
            path: path.clone(),
            observation: Err(hydragen::LayerManifestError::Io {
                action: "inspect layer manifest path",
                path,
                source: io::ErrorKind::PermissionDenied.into(),
            }),
        };
        let warning = observation_warning(&created).unwrap().body();
        assert!(warning.contains("Layer manifest 'layer.jsonc' was created"));
        assert!(warning.contains("duplicate checking failed"));
        assert!(!warning.contains("No files were changed"));
    }

    #[test]
    fn unexpected_observation_causes_remain_safe_and_do_not_recommend_reinitialising_a_completed_write()
     {
        let created = CreatedLayerManifest {
            path: "/project/layer.yaml".into(),
            observation: Err(hydragen::LayerManifestError::Missing {
                directory: "/project".into(),
            }),
        };
        let warning_model = observation_warning(&created).unwrap();
        let warning = warning_model.body();
        assert!(warning.contains("was created, but duplicate checking failed."));
        assert!(warning.contains("No layer manifest found in '.'."));
        assert!(warning.contains("Inspect the reported paths"));
        assert!(!warning.contains("hydragen init"));
        assert!(!warning.contains("No files were changed"));
        for decorated in [false, true] {
            let output = warning_model.render_severity(
                Presentation {
                    decorated,
                    basic: false,
                },
                Severity::Warning,
            );
            assert_eq!(output.matches("Warning:").count(), 1);
            assert!(output.contains(&crate::help::diagnostic_label("Tip:", decorated)));
            crate::diagnostic_body::assert_neutral_supporting(&output);
        }
    }

    #[test]
    fn successful_observation_warns_about_priority_not_the_created_format() {
        for created_format in [LayerManifestFormat::Yaml, LayerManifestFormat::Json] {
            let directory = tempfile::tempdir().unwrap();
            let prepared = hydragen::inspect_init(directory.path())
                .unwrap()
                .prepare()
                .unwrap();
            let appeared = if created_format == LayerManifestFormat::Yaml {
                LayerManifestFormat::Json
            } else {
                LayerManifestFormat::Yaml
            };
            fs::write(directory.path().join(appeared.filename()), "untouched").unwrap();
            let created = hydragen::create_init(
                prepared,
                &hydragen::Metadata {
                    name: "example".into(),
                    author: None,
                    description: None,
                },
                created_format,
            )
            .unwrap();
            let warning = observation_warning(&created).unwrap().body();
            assert!(warning.contains("layer.yaml and layer.json."));
            assert!(warning.contains("layer.yaml takes priority"));
            assert_eq!(warning.matches("Multiple layer manifests found").count(), 1);
            assert!(!warning.contains("another process"));
            assert_eq!(created.path.file_name().unwrap(), created_format.filename());
            assert_eq!(
                fs::read_to_string(directory.path().join(appeared.filename())).unwrap(),
                "untouched"
            );
        }
    }
}
