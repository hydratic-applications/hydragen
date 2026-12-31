//! Prompt-free offline command delivery, separate from shared file services.
use crate::{
    badge_root, diagnostics,
    presentation::{InvocationOutput, Presentation, Severity},
};
use hydragen::badges::service;
use std::{
    fmt,
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Debug)]
pub enum Error {
    InstallUnavailable,
    InstallFrontendIncomplete,
    CurrentDirectory(io::Error),
    Root {
        directory: PathBuf,
        reason: badge_root::Error,
    },
    Service {
        confirmed_root: PathBuf,
        layer_manifest_discovery: Option<hydragen::LayerManifestDiscovery>,
        source: service::Error,
    },
    Completion {
        confirmed_root: PathBuf,
        updated: bool,
        path: PathBuf,
        source: io::Error,
    },
}

impl From<crate::badge_install::AvailabilityError> for Error {
    fn from(error: crate::badge_install::AvailabilityError) -> Self {
        match error {
            crate::badge_install::AvailabilityError::DistributionUnavailable => {
                Self::InstallUnavailable
            }
            crate::badge_install::AvailabilityError::FrontendIncomplete => {
                Self::InstallFrontendIncomplete
            }
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&diagnostics::badge_diagnostic(self).body())
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::CurrentDirectory(e) | Self::Completion { source: e, .. } => Some(e),
            Self::Service { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl Error {
    /// Retained only after the command's root confirmation succeeded.
    pub(crate) fn diagnostic_root(&self) -> Option<&Path> {
        match self {
            Self::Service { confirmed_root, .. } | Self::Completion { confirmed_root, .. } => {
                Some(confirmed_root)
            }
            _ => None,
        }
    }
}

pub fn run(
    directory: &Path,
    refresh: bool,
    presentation: Presentation,
    invocation: &InvocationOutput,
    output: &mut impl Write,
) -> Result<(), Error> {
    badge_root::confirm(directory).map_err(|reason| Error::Root {
        directory: directory.into(),
        reason,
    })?;
    run_confirmed(directory, refresh, presentation, invocation, output)
}

fn run_confirmed(
    directory: &Path,
    refresh: bool,
    presentation: Presentation,
    invocation: &InvocationOutput,
    output: &mut impl Write,
) -> Result<(), Error> {
    let outcome = if refresh {
        service::refresh(directory)
    } else {
        let outcome = service::check(directory);
        service::Outcome {
            layer_manifest_discovery: outcome.layer_manifest_discovery,
            result: outcome.result.map(service::RefreshOutcome::Current),
        }
    };
    for discovery in warning_observations(
        outcome.layer_manifest_discovery.as_ref(),
        outcome.result.as_ref().err(),
    ) {
        diagnostics::warn_duplicates_in(
            discovery,
            Some(directory),
            directory,
            presentation,
            invocation,
        );
    }
    let result = outcome.result.map_err(|source| Error::Service {
        confirmed_root: directory.to_owned(),
        layer_manifest_discovery: outcome.layer_manifest_discovery,
        source,
    })?;
    let (updated, checked) = match result {
        service::RefreshOutcome::Current(checked) => (false, checked),
        service::RefreshOutcome::Updated(checked) => (true, checked),
    };
    let message = completion(&checked, updated, refresh, presentation);
    invocation
        .begin(output)
        .and_then(|()| writeln!(output, "{message}"))
        .and_then(|()| output.flush())
        .map_err(|source| Error::Completion {
            confirmed_root: directory.to_owned(),
            updated,
            path: checked.readme_path,
            source,
        })
}

// Prefer the latest successful observation of the same directory, so a newly
// observed duplicate is not hidden by preparation; warn at most once per directory.
fn warning_observations<'a>(
    prepared: Option<&'a hydragen::LayerManifestDiscovery>,
    error: Option<&'a service::Error>,
) -> Vec<&'a hydragen::LayerManifestDiscovery> {
    let mut observations = Vec::new();
    if let Some(prepared) = prepared {
        observations.push(prepared);
    }
    if let Some(service::Error::LayerManifestRecheck { expected, observed }) = error {
        for next in std::iter::once(expected).chain(observed.as_ref().ok()) {
            if let Some(index) = observations
                .iter()
                .position(|old| old.directory == next.directory)
            {
                // Never discard earlier duplicate evidence when a later snapshot
                // has none; both snapshots remain retained in the typed failure.
                if next.has_duplicates() {
                    observations[index] = next;
                }
            } else {
                observations.push(next);
            }
        }
    }
    observations
}

fn completion(
    checked: &service::Checked,
    updated: bool,
    refresh: bool,
    presentation: Presentation,
) -> String {
    let layer = presentation
        .style()
        .bold()
        .apply_to(hydragen::diagnostic_text::display(&checked.layer_name))
        .to_string();
    let text = if updated {
        format!("Refreshed support badge for {layer}.")
    } else if refresh {
        format!("No changes needed: support badge for {layer} is current.")
    } else {
        format!("Support badge for {layer} matches the layer declaration.")
    };
    presentation.diagnostic_parts(
        if updated {
            Severity::Success
        } else {
            Severity::Info
        },
        &[text],
        "",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plain() -> Presentation {
        Presentation {
            decorated: false,
            basic: false,
        }
    }
    fn fixture(declaration: &str, message: &str) -> (tempfile::TempDir, String) {
        // The file service intentionally refuses symlinked ancestors. Create the
        // fixture under the physical temporary directory rather than a platform
        // alias such as /var; do not relax production path checks for this test.
        let parent = std::env::temp_dir().canonicalize().unwrap();
        let root = tempfile::tempdir_in(parent).unwrap();
        assert_eq!(root.path(), root.path().canonicalize().unwrap());
        std::fs::write(
            root.path().join("layer.yaml"),
            format!("name: example\nhydragen: '{declaration}'\n"),
        )
        .unwrap();
        let url = hydragen::badges::stored_text(message, hydragen::badges::Style::Flat).unwrap();
        let readme = format!(
            "# Example\r\n\r\n[![Hydragen support]({})]({})\r\nunchanged 🦀\r\n",
            url.as_str(),
            hydragen::badges::DESTINATION
        );
        std::fs::write(root.path().join("README.md"), &readme).unwrap();
        (root, readme)
    }

    #[test]
    fn actual_dispatch_keeps_confirmed_root_for_refresh_and_check_service_failures() {
        for refresh in [false, true] {
            let (root, _) = fixture("=9.0.0", "=8.0.0");
            std::fs::write(root.path().join("README.md"), "# Example\n\nNo badge.\n").unwrap();
            let mut output = Vec::new();
            let error = run_confirmed(
                root.path(),
                refresh,
                plain(),
                &InvocationOutput::new(false),
                &mut output,
            )
            .unwrap_err();
            assert!(
                matches!(
                    &error,
                    Error::Service {
                        source: service::Error::MissingBadge { .. },
                        ..
                    }
                ),
                "{error:?}"
            );
            assert_eq!(error.diagnostic_root(), Some(root.path()));
            assert!(output.is_empty());
            let unwrapped = diagnostics::render_error(&error, plain());
            assert!(
                unwrapped.contains("Layer manifest: layer.yaml"),
                "{unwrapped}"
            );
            assert!(unwrapped.contains("README: README.md"), "{unwrapped}");
            assert!(
                !unwrapped.contains(&root.path().display().to_string()),
                "{unwrapped}"
            );
            let styled = diagnostics::render_error(
                &error,
                Presentation {
                    decorated: true,
                    basic: false,
                },
            );
            assert!(styled.contains("\x1b["), "{styled}");
            assert!(console::strip_ansi_codes(&styled).contains("README: README.md"));
            let wrapped = diagnostics::in_layer(Box::new(error), root.path(), root.path());
            assert_eq!(
                diagnostics::render_error(wrapped.as_ref(), plain()),
                unwrapped
            );
        }
    }

    #[test]
    fn actual_dispatch_preserves_raw_association_references_and_preroot_paths() {
        let (root, _) = fixture("=9.0.0", "=8.0.0");
        let reference = "./raw stored ref/../source";
        let orphan = "../unmatched raw/group";
        std::fs::write(
            root.path().join("layer.yaml"),
            format!("name: example\nhydragen: '=9.0.0'\ndependencies: ['{reference}']\nanswers:\n  '{orphan}': {{}}\n"),
        ).unwrap();
        for refresh in [false, true] {
            let error = run_confirmed(
                root.path(),
                refresh,
                plain(),
                &InvocationOutput::new(false),
                &mut Vec::new(),
            )
            .unwrap_err();
            let rendered = diagnostics::render_error(&error, plain());
            assert!(rendered.contains("layer.yaml"), "{rendered}");
            assert!(rendered.contains(orphan), "{rendered}");
            assert!(rendered.contains(reference), "{rendered}");
            assert!(
                !rendered.contains(&root.path().display().to_string()),
                "{rendered}"
            );
            if let Error::Service {
                source:
                    service::Error::LayerManifest(hydragen::LayerManifestError::Metadata {
                        source:
                            hydragen::MetadataError::Schema(
                                hydragen::layer_manifest::schema::Error::Association(_),
                            ),
                        ..
                    }),
                ..
            } = &error
            {
                // The retained manifest bytes, including the path spelling,
                // remain unchanged; diagnostics do not normalise references.
                assert!(
                    std::fs::read_to_string(root.path().join("layer.yaml"))
                        .unwrap()
                        .contains(reference)
                );
            } else {
                panic!("expected the original typed association cause: {error:?}");
            }
        }
        let error = Error::Root {
            directory: PathBuf::from("/unconfirmed/raw/../directory"),
            reason: badge_root::Error::NotRoot,
        };
        assert!(error.diagnostic_root().is_none());
        let rendered = diagnostics::render_error(&error, plain());
        assert!(
            rendered.contains("Directory: /unconfirmed/raw/../directory"),
            "{rendered}"
        );
        assert!(!rendered.contains("Paths are relative"), "{rendered}");
    }
    #[test]
    fn stale_check_is_read_only_refresh_changes_only_message_and_repeat_is_info() {
        let (root, original) = fixture("=9.0.0", "=8.0.0");
        let invocation = InvocationOutput::new(false);
        let mut output = Vec::new();
        let error =
            run_confirmed(root.path(), false, plain(), &invocation, &mut output).unwrap_err();
        assert!(
            matches!(
                &error,
                Error::Service {
                    source: service::Error::Readme {
                        source: hydragen::badges::readme::Error::Mismatch { expected, actual },
                        ..
                    },
                    ..
                } if expected == "=9.0.0" && actual == "=8.0.0"
            ),
            "Expected the stale fixture to reach declaration comparison; actual typed error: {error:#?}\nDiagnostic: {error}"
        );
        assert!(
            error.to_string().contains("hydragen repo refresh badge"),
            "Stale diagnostic lost its complete refresh command: {error:#?}\nDiagnostic: {error}"
        );
        assert!(output.is_empty());
        assert_eq!(
            std::fs::read_to_string(root.path().join("README.md")).unwrap(),
            original
        );
        run_confirmed(root.path(), true, plain(), &invocation, &mut output).unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "Refreshed support badge for example.\n"
        );
        let after = std::fs::read_to_string(root.path().join("README.md")).unwrap();
        assert_eq!(after, original.replace("%3D8.0.0", "%3D9.0.0"));
        assert_eq!(
            std::fs::read_to_string(root.path().join("layer.yaml")).unwrap(),
            "name: example\nhydragen: '=9.0.0'\n"
        );
        let mut output = Vec::new();
        run_confirmed(root.path(), true, plain(), &invocation, &mut output).unwrap();
        assert!(
            String::from_utf8(output)
                .unwrap()
                .starts_with("No changes needed:")
        );
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 2);
        run_confirmed(root.path(), false, plain(), &invocation, &mut Vec::new()).unwrap();
    }
    struct Broken {
        flush_only: bool,
    }
    impl Write for Broken {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.flush_only {
                Ok(bytes.len())
            } else {
                Err(io::ErrorKind::BrokenPipe.into())
            }
        }
        fn flush(&mut self) -> io::Result<()> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
    }
    #[test]
    fn output_failure_retains_actual_write_state_and_opening_attempt() {
        for stale in [false, true] {
            for flush_only in [false, true] {
                let (root, _) = fixture("=9.0.0", if stale { "=8.0.0" } else { "=9.0.0" });
                let invocation = InvocationOutput::new(true);
                let error = run_confirmed(
                    root.path(),
                    true,
                    plain(),
                    &invocation,
                    &mut Broken { flush_only },
                )
                .unwrap_err();
                assert!(
                    matches!(&error, Error::Completion { updated, source, .. }
                        if *updated == stale && source.kind() == io::ErrorKind::BrokenPipe),
                    "Expected completion failure (stale={stale}, flush_only={flush_only}); actual typed error: {error:#?}\nDiagnostic: {error}"
                );
                assert_eq!(
                    error.to_string().contains("was already updated"),
                    stale,
                    "Wrong committed-write diagnostic (stale={stale}, flush_only={flush_only}): {error:#?}\nDiagnostic: {error}"
                );
                let mut fallback = Vec::new();
                invocation.begin(&mut fallback).unwrap();
                assert!(fallback.is_empty());
            }
        }
    }

    #[test]
    fn latest_duplicate_observation_is_warned_once_without_losing_old_evidence() {
        let (root, _) = fixture("=9.0.0", "=9.0.0");
        let expected = hydragen::discover(root.path()).unwrap();
        std::fs::write(root.path().join("layer.json"), "{}").unwrap();
        let observed = hydragen::discover(root.path()).unwrap();
        let error = service::Error::LayerManifestRecheck {
            expected: expected.clone(),
            observed: Ok(observed.clone()),
        };
        let warnings = warning_observations(Some(&expected), Some(&error));
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].candidates, observed.candidates);
        let error = service::Error::LayerManifestRecheck {
            expected: observed.clone(),
            observed: Ok(expected),
        };
        let warnings = warning_observations(Some(&observed), Some(&error));
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].has_duplicates());
    }

    #[test]
    fn completion_styles_use_information_for_checks_and_noops_and_success_for_updates() {
        let checked = service::Checked {
            layer_manifest_path: "layer.yaml".into(),
            readme_path: "README.md".into(),
            layer_name: "example".into(),
            declaration: "=9.0.0".into(),
        };
        let styled = Presentation {
            decorated: true,
            basic: false,
        };
        for refresh in [false, true] {
            let info = completion(&checked, false, refresh, styled);
            assert!(info.contains('ℹ'));
            assert!(info.contains("\x1b[34m"));
            assert!(!info.contains("Info:"));
        }
        let success = completion(&checked, true, true, styled);
        assert!(success.contains('✓'));
        assert!(success.contains("\x1b[32m"));
    }
}
