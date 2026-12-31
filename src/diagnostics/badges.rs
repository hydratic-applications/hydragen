//! Badge command failures join the same compact, typed diagnostic composition.
use crate::{badge_cli::Error, badge_root, diagnostic_body::Diagnostic};
use hydragen::{
    badges::{readme, service},
    diagnostic_text::display,
};

pub(crate) fn diagnostic(error: &Error) -> Diagnostic {
    match error {
        Error::InstallUnavailable => {
            let mut model =
                Diagnostic::new("Support badge installation is not yet available in this build.");
            model.correction = Some("Add a linked support badge manually. Existing stored-text badges can use 'hydragen repo refresh badge' and 'hydragen repo check badge'.".into());
            model.state = Some(
                "No repository was inspected and no files or remote settings were changed.".into(),
            );
            model
        }
        Error::InstallFrontendIncomplete => {
            let mut model =
                Diagnostic::new("Support badge installation is not yet available in this build.");
            model.correction = Some("The guided installation flow is incomplete. Add a linked support badge manually; existing stored-text badges can use 'hydragen repo refresh badge' and 'hydragen repo check badge'.".into());
            model.state = Some(
                "No repository was inspected and no files or remote settings were changed.".into(),
            );
            model
        }
        Error::CurrentDirectory(source) => super::operations::current_directory(source),
        Error::Root { directory, reason } => {
            let mut model = Diagnostic::new(
                "Could not confirm the current directory as a Git working-tree root.",
            );
            model
                .details
                .push(format!("Directory: {}", display(directory.display())));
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
            model.details.push(cause.into());
            model.correction = Some("Run the command at an ordinary or linked Git working-tree root with Git available; correct the reported root-query problem before retrying.".into());
            model.state = Some("No files were changed.".into());
            model
        }
        Error::Service {
            layer_manifest_discovery,
            source,
        } => {
            let mut model = service_diagnostic(source);
            if matches!(
                source,
                service::Error::MissingBadge { .. }
                    | service::Error::AmbiguousBadges { .. }
                    | service::Error::UnsupportedReadmes { .. }
            ) && let Some(candidate) =
                layer_manifest_discovery.as_ref().and_then(|d| d.selected())
            {
                model.details.insert(
                    0,
                    format!("Layer manifest: {}", display(candidate.path.display())),
                );
            }
            model
        }
        Error::Completion {
            updated,
            path,
            source,
        } => {
            let mut model = Diagnostic::new("Could not report the support badge result.");
            model.details.push(format!("Cause: {}", display(source)));
            model.state = Some(if *updated {
                format!(
                    "README '{}' was already updated. The layer manifest was not changed.",
                    display(path.display())
                )
            } else {
                format!("README '{}' was not updated.", display(path.display()))
            });
            model.correction = Some("Check the output destination before retrying; inspect the README for the completed result.".into());
            model
        }
    }
}

fn service_diagnostic(error: &service::Error) -> Diagnostic {
    if let service::Error::LayerManifest(error) = error {
        return super::operations::load(error);
    }
    let mut model = match error {
        service::Error::Readme {
            path,
            source: readme::Error::Mismatch { expected, actual },
        } => {
            let mut model =
                Diagnostic::new("The support badge does not match the layer declaration.");
            model
                .details
                .push(format!("README: {}", display(path.display())));
            model
                .details
                .push(format!("Badge declaration: {}", display(actual)));
            model
                .details
                .push(format!("Layer declaration: {}", display(expected)));
            model.correction = Some("Run 'hydragen repo refresh badge' at the Git working-tree root, then review the README change.".into());
            model
        }
        service::Error::MissingBadge { readmes } => {
            let mut model = Diagnostic::new(
                "No linked Hydragen support badge was found in the supported README files.",
            );
            for path in readmes {
                model
                    .details
                    .push(format!("README: {}", display(path.display())));
            }
            model.correction = Some("Add a linked support badge manually before checking or refreshing; installation is not yet available in this build.".into());
            model
        }
        service::Error::UnsupportedReadmes { paths } => {
            let mut model = Diagnostic::new(
                "A README uses an unsupported format, so a unique badge target cannot be established.",
            );
            for path in paths {
                model
                    .details
                    .push(format!("README: {}", display(path.display())));
            }
            model.correction = Some("Review these README files manually; do not create a competing README to bypass them.".into());
            model
        }
        service::Error::AmbiguousBadges { targets } => {
            let mut model = Diagnostic::new(format!(
                "Found {} linked Hydragen support badges.",
                targets.len()
            ));
            for target in targets {
                model
                    .details
                    .push(format!("README: {}", display(target.path.display())));
            }
            model.correction = Some(
                "Keep one unambiguous linked support badge before checking or refreshing.".into(),
            );
            model
        }
        // These maintained Display implementations escape their data leaves and
        // retain typed source/write/cleanup facts; never Debug or parse their prose.
        _ => Diagnostic::new(error.to_string()),
    };
    // File errors already describe destination and cleanup state precisely.
    if !matches!(error, service::Error::File { .. }) {
        model.state = Some("No files were changed.".into());
    }
    model
}
