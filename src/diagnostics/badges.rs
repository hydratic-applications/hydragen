//! Badge command failures join the same compact, typed diagnostic composition.
use crate::{
    badge_cli::Error,
    badge_root,
    diagnostic_body::{Diagnostic, DiagnosticText as Text},
    diagnostic_paths::{PathContext, PathRole},
};
use hydragen::{
    badges::{files, readme, service},
    diagnostic_text::display,
};

pub(crate) fn diagnostic(error: &Error) -> Diagnostic {
    diagnostic_in(error, &PathContext::default())
}

pub(crate) fn diagnostic_in(error: &Error, paths: &PathContext) -> Diagnostic {
    match error {
        Error::InstallUnavailable => {
            let mut model = Diagnostic::new(Text::prose(
                "Support badge installation is not yet available in this build.",
            ));
            model.correction = Some(
                Text::prose(
                    "Add a linked support badge manually. Existing stored-text badges can use '",
                )
                .then_literal("hydragen repo refresh badge")
                .then_prose("' and '")
                .then_literal("hydragen repo check badge")
                .then_prose("'."),
            );
            model.state = Some(Text::prose(
                "No repository was inspected and no files or remote settings were changed.",
            ));
            model
        }
        Error::InstallFrontendIncomplete => {
            let mut model = Diagnostic::new(Text::prose(
                "Support badge installation is not yet available in this build.",
            ));
            model.correction = Some(Text::prose("The guided installation flow is incomplete. Add a linked support badge manually; existing stored-text badges can use '").then_literal("hydragen repo refresh badge").then_prose("' and '").then_literal("hydragen repo check badge").then_prose("'."));
            model.state = Some(Text::prose(
                "No repository was inspected and no files or remote settings were changed.",
            ));
            model
        }
        Error::CurrentDirectory(source) => super::operations::current_directory(source),
        Error::Root { directory, reason } => {
            let mut model = Diagnostic::new(Text::prose(
                "Could not confirm the current directory as a Git working-tree root.",
            ));
            model
                .details
                .field("Directory:", paths.path(directory, PathRole::FileSystem));
            let cause = match reason {
                badge_root::Error::UnsafeMarker => {
                    "A local non-symlink .git file or directory is required; nested directories and non-Git directories are not redirected."
                }
                badge_root::Error::Unavailable => {
                    "The read-only Git root query could not complete successfully."
                }
                badge_root::Error::Timeout => {
                    "The Git root query exceeded its 500 ms execution or bounded cleanup wait."
                }
                badge_root::Error::Overflow => {
                    "The Git root query exceeded the shared 64 KiB stdout/stderr limit."
                }
                badge_root::Error::Cleanup => {
                    "The Git root query did not acknowledge process or pipe cleanup within 100 ms."
                }
                badge_root::Error::Malformed => {
                    "Git returned unsupported or malformed working-tree root evidence."
                }
                badge_root::Error::NotRoot => {
                    "Git identified a different working-tree root; this invocation will not be redirected."
                }
            };
            model.details.push(Text::prose(cause));
            model.correction = Some(Text::prose(
                "Run the command at an ordinary or linked Git working-tree root with Git available; correct the reported root-query problem before retrying.",
            ));
            model.state = Some(Text::prose("No files were changed."));
            model
        }
        Error::Service {
            layer_manifest_discovery,
            source,
            ..
        } => {
            let mut model = service_diagnostic(source, paths);
            if matches!(
                source,
                service::Error::MissingBadge { .. }
                    | service::Error::AmbiguousBadges { .. }
                    | service::Error::UnsupportedReadmes { .. }
            ) && let Some(candidate) =
                layer_manifest_discovery.as_ref().and_then(|d| d.selected())
            {
                model.details.prepend_field(
                    "Layer manifest:",
                    paths.path(&candidate.path, PathRole::FileSystem),
                );
            }
            model
        }
        Error::Completion {
            updated,
            path,
            source,
            ..
        } => {
            let mut model =
                Diagnostic::new(Text::prose("Could not report the support badge result."));
            model.details.field("Cause:", display(source).to_string());
            model.state = Some(if *updated {
                Text::prose("README '")
                    .then_literal(paths.path(path, PathRole::FileSystem))
                    .then_prose("' was already updated. The layer manifest was not changed.")
            } else {
                Text::prose("README '")
                    .then_literal(paths.path(path, PathRole::FileSystem))
                    .then_prose("' was not updated.")
            });
            model.correction = Some(Text::prose(
                "Check the output destination before retrying; inspect the README for the completed result.",
            ));
            model
        }
    }
}

fn service_diagnostic(error: &service::Error, paths: &PathContext) -> Diagnostic {
    if let service::Error::LayerManifest(error) = error {
        return super::operations::load_in(error, paths);
    }
    let mut model = match error {
        service::Error::Readme {
            path,
            source: readme::Error::Mismatch { expected, actual },
        } => {
            let mut model = Diagnostic::new(Text::prose(
                "The support badge does not match the layer declaration.",
            ));
            model
                .details
                .field("README:", paths.path(path, PathRole::FileSystem));
            model
                .details
                .field("Badge declaration:", display(actual).to_string());
            model
                .details
                .field("Layer declaration:", display(expected).to_string());
            model.correction = Some(
                Text::prose("Run '")
                    .then_literal("hydragen repo refresh badge")
                    .then_prose("' at the Git working-tree root, then review the README change."),
            );
            model
        }
        service::Error::MissingBadge { readmes } => {
            let mut model = Diagnostic::new(Text::prose(
                "No linked Hydragen support badge was found in the supported README files.",
            ));
            for path in readmes {
                model
                    .details
                    .field("README:", paths.path(path, PathRole::FileSystem));
            }
            model.correction = Some(Text::prose(
                "Add a linked support badge manually before checking or refreshing; installation is not yet available in this build.",
            ));
            model
        }
        service::Error::UnsupportedReadmes { paths: readmes } => {
            let mut model = Diagnostic::new(Text::prose(
                "A README uses an unsupported format, so a unique badge target cannot be established.",
            ));
            for path in readmes {
                model
                    .details
                    .field("README:", paths.path(path, PathRole::FileSystem));
            }
            model.correction = Some(Text::prose(
                "Review these README files manually; do not create a competing README to bypass them.",
            ));
            model
        }
        service::Error::AmbiguousBadges { targets } => {
            let mut model = Diagnostic::new(
                Text::prose("Found ")
                    .then_literal(targets.len().to_string())
                    .then_prose(" linked Hydragen support badges."),
            );
            for target in targets {
                model
                    .details
                    .field("README:", paths.path(&target.path, PathRole::FileSystem));
            }
            model.correction = Some(Text::prose(
                "Keep one unambiguous linked support badge before checking or refreshing.",
            ));
            model
        }
        service::Error::File { source, .. } => file_diagnostic(source, paths),
        service::Error::Utf8 { kind, path, source } => {
            let mut model = Diagnostic::new(Text::prose("The badge source is not valid UTF-8."));
            model
                .details
                .field(source_label(*kind), paths.path(path, PathRole::FileSystem));
            model.details.field("Cause:", source.to_string());
            model
        }
        service::Error::Readme { path, source } => {
            let mut model = match source {
                readme::Error::Badge(source) => badge_error(source),
                // Path-free maintained grammar diagnostics are opaque payloads.
                _ => Diagnostic::new(Text::literal(source.to_string())),
            };
            model
                .details
                .prepend_field("README:", paths.path(path, PathRole::FileSystem));
            model
        }
        service::Error::LayerManifestRecheck { expected, observed } => {
            let mut model = Diagnostic::new(Text::prose(
                "Could not confirm the governing layer manifest after preparation.",
            ));
            if let Some(candidate) = expected.selected() {
                model.details.field(
                    "Prepared layer manifest:",
                    paths.path(&candidate.path, PathRole::FileSystem),
                );
            }
            match observed {
                Ok(discovery) => {
                    if let Some(candidate) = discovery.selected() {
                        model.details.field(
                            "Observed layer manifest:",
                            paths.path(&candidate.path, PathRole::FileSystem),
                        );
                    } else {
                        model.details.field(
                            "Directory without a layer manifest:",
                            paths.path(&discovery.directory, PathRole::FileSystem),
                        );
                    }
                }
                Err(source) => {
                    let nested = super::operations::load_in(source, paths);
                    model.details.push(nested.summary);
                    model.details.extend(nested.details);
                }
            }
            model.correction = Some(Text::prose(
                "Prepare the badge operation again after reviewing the layer manifest selection.",
            ));
            model
        }
        service::Error::ReadmeCandidatesChanged { expected, actual } => {
            let mut model = Diagnostic::new(Text::prose(
                "The README candidate files changed after preparation.",
            ));
            for path in expected {
                model
                    .details
                    .field("Prepared README:", paths.path(path, PathRole::FileSystem));
            }
            for candidate in actual {
                model.details.field(
                    "Observed README:",
                    paths.path(&candidate.path, PathRole::FileSystem),
                );
            }
            model.correction = Some(Text::prose(
                "Prepare the badge operation again to establish a unique target.",
            ));
            model
        }
        service::Error::SourceChanged { kind, path, reason } => {
            let mut model =
                Diagnostic::new(Text::prose("The badge source changed after preparation."));
            model
                .details
                .field(source_label(*kind), paths.path(path, PathRole::FileSystem));
            model.details.field(
                "Cause:",
                Text::prose(files::Failure::Stale(*reason).to_string()),
            );
            model.correction = Some(Text::prose("Prepare the badge operation again."));
            model
        }
        service::Error::LayerManifest(_) => unreachable!("adapted above"),
    };
    // File errors already describe destination and cleanup state precisely.
    if !matches!(error, service::Error::File { .. }) {
        model.state = Some(Text::prose("No files were changed."));
    }
    model
}

fn source_label(kind: service::SourceKind) -> &'static str {
    match kind {
        service::SourceKind::LayerManifest => "Layer manifest:",
        service::SourceKind::Readme => "README:",
    }
}

pub(super) fn badge_error(error: &hydragen::badges::Error) -> Diagnostic {
    use hydragen::{badges::Error, layer_manifest::schema};
    match error {
        Error::Association(source) => {
            let mut model = Diagnostic::new(Text::prose(
                "Invalid answer association in the badge's layer declaration.",
            ));
            super::content::schema_details(&schema::Error::Association(source.clone()), &mut model);
            model
        }
        Error::Content(source) => {
            let mut model = Diagnostic::new(Text::prose("The badge declaration is invalid."));
            super::content::schema_details(&schema::Error::Content(source.clone()), &mut model);
            model
        }
        Error::Setup(source) => {
            let mut model = Diagnostic::new(Text::prose(
                "Could not prepare Hydragen's bundled validation machinery.",
            ));
            super::content::schema_details(source, &mut model);
            model
        }
        Error::Delivery(hydragen::badges::DeliveryError::DuplicateQueryKey(key)) => {
            let mut model =
                Diagnostic::new(Text::prose("The badge URL repeats a query parameter."));
            model
                .details
                .field("Query parameter:", display(key).to_string());
            model.correction = Some(Text::prose("Keep only one value for this query parameter."));
            model
        }
        // Remaining variants have only closed enum facts, without paths or
        // external payloads. Their maintained text is not interpreted for roles.
        Error::Delivery(_) | Error::Resource(_) => Diagnostic::new(Text::prose(error.to_string())),
    }
}

pub(super) fn file_diagnostic(error: &files::Error, paths: &PathContext) -> Diagnostic {
    let mut model = Diagnostic::new(
        Text::prose("Could not ")
            .then_prose(error.operation.to_string())
            .then_prose(" for the support badge."),
    );
    model
        .details
        .field("Path:", paths.path(&error.path, PathRole::FileSystem));
    file_cause(&error.failure, &mut model);
    if let Some(destination) = &error.destination {
        model.details.field(
            "Destination:",
            paths.path(destination, PathRole::FileSystem),
        );
    }
    if let Some(staging) = &error.staging_path {
        model
            .details
            .field("Staging file:", paths.path(staging, PathRole::Recovery));
    }
    if let Some(cleanup) = &error.cleanup {
        model.details.field(
            "Cleanup path:",
            paths.path(&cleanup.path, PathRole::Recovery),
        );
        model.details.field(
            "Cleanup failure:",
            Text::literal(cleanup.failure.to_string()),
        );
    }
    model.state = Some(Text::prose("The destination file was not replaced."));
    model
}

fn file_cause(source: &files::Failure, model: &mut Diagnostic) {
    match source {
        files::Failure::Io(source) => model.details.field("Cause:", display(source).to_string()),
        _ => model
            .details
            .field("Cause:", Text::prose(source.to_string())),
    }
}

pub(super) fn creation_diagnostic(error: &files::CreationError, paths: &PathContext) -> Diagnostic {
    let mut model = Diagnostic::new(Text::prose(
        "Could not complete support badge file creation.",
    ));
    model
        .details
        .field("Path:", paths.path(&error.path, PathRole::FileSystem));
    model.details.field(
        "Destination:",
        paths.path(&error.destination, PathRole::FileSystem),
    );
    file_cause(&error.failure, &mut model);
    for path in &error.created_directories {
        model.details.field(
            "Directory already created:",
            paths.path(path, PathRole::FileSystem),
        );
    }
    model.state = Some(Text::prose(match error.state {
        files::CreationState::NotCreated => "The target file was not created.",
        files::CreationState::Partial => {
            "The target file was created but writing, synchronising, or closing it did not complete."
        }
        files::CreationState::Created => "The target file was already created.",
    }));
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presentation::Presentation;
    use std::{io, path::PathBuf};

    #[test]
    fn badge_association_failures_use_shared_facts_not_setup_classification() {
        use hydragen::layer_manifest::schema;
        for document in [
            serde_json::json!({
                "name": "app", "hydragen": "=0.1.0",
                "dependencies": ["@team/ui@1.0.0", "@team/ui@2.0.0"]
            }),
            serde_json::json!({
                "name": "app", "hydragen": "=0.1.0",
                "answers": {"../orphan\nliteral": {}}
            }),
        ] {
            let error = schema::validate(&document).unwrap_err();
            assert!(matches!(&error, schema::Error::Association(_)));
            let badge = hydragen::badges::Error::from(error.clone());
            let mut expected = Diagnostic::default();
            super::super::content::schema_details(&error, &mut expected);
            let actual = badge_error(&badge);
            assert_eq!(actual.details, expected.details);
            assert_eq!(actual.correction, expected.correction);
            assert!(actual.summary.to_string().contains("answer association"));
            assert!(!actual.body().contains("bundled validation"));
            assert!(!actual.body().contains("Internal"));
        }
    }

    #[test]
    fn badge_file_rows_keep_roles_root_relative_paths_and_cleanup_state() {
        let root = PathBuf::from("/fixture/repository");
        let error = files::Error {
            operation: files::Operation::Rename,
            path: root.join(".badge staging"),
            failure: files::Failure::Io(io::Error::other("opaque\ncause")),
            destination: Some(root.join("README.md")),
            staging_path: Some(root.join(".badge staging")),
            cleanup: Some(files::CleanupFailure {
                path: root.join(".badge staging"),
                failure: files::Failure::Io(io::Error::other("cleanup\nfailure")),
            }),
            write_state: files::WriteState::NotReplaced,
        };
        let model = file_diagnostic(
            &error,
            &PathContext::new(Some(&root), Some(&root.join("sub"))),
        );
        let plain = model.body();
        assert!(plain.contains("Path: .badge staging"), "{plain}");
        assert!(plain.contains("Destination: README.md"), "{plain}");
        assert!(plain.contains("Cleanup path: .badge staging"), "{plain}");
        assert!(plain.contains("opaque\\ncause"), "{plain}");
        assert!(!plain.contains("/fixture"), "{plain}");
        assert!(plain.contains("not replaced"), "{plain}");
        let styled = model.render_severity_at_width(
            Presentation {
                decorated: true,
                basic: false,
            },
            crate::presentation::Severity::Error,
            40,
        );
        assert!(styled.contains("\x1b["), "{styled}");
        let stripped = console::strip_ansi_codes(&styled);
        assert!(stripped.contains(".badge staging"), "{stripped}");
        assert!(stripped.contains("Cleanup path:"), "{stripped}");
    }

    #[test]
    fn cloned_badge_diagnostics_preserve_every_typed_role_and_layout_run() {
        use crate::diagnostic_body::{SourceGroup, SourceHeading, Supporting};
        let mut model = Diagnostic::new(
            Text::prose("A long authored explanation before '")
                .then_literal("literal with spaces")
                .then_prose("' must wrap without changing the literal."),
        );
        model.details.field("Path:", "README with spaces.md");
        model
            .details
            .source(SourceHeading::new("Source:", Some("unchanged/ref".into())));
        model.groups.push(SourceGroup {
            label: SourceHeading::new("Dependency:", Some("./same spelling".into())),
            summary: Text::prose("A source-specific explanation."),
            details: Supporting::default(),
            correction: Some(Text::prose("Inspect the source.")),
        });
        model.state = Some(Text::prose("Already updated."));
        let copy = model.clone();
        assert_eq!(model.body(), copy.body());
        for width in [40, 80, 100] {
            for decorated in [false, true] {
                let presentation = Presentation {
                    decorated,
                    basic: false,
                };
                assert_eq!(
                    model.render_severity_at_width(
                        presentation,
                        crate::presentation::Severity::Error,
                        width
                    ),
                    copy.render_severity_at_width(
                        presentation,
                        crate::presentation::Severity::Error,
                        width
                    ),
                );
            }
        }
    }
}
