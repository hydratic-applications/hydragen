//! Offline stored-text badge checks and message-only refresh at a supplied root.
//!
//! The caller must establish the intended repository root; this module does not
//! run Git, search ancestors, contact services, or acquire installation authority.
//! Preparation retains discovery for duplicate diagnostics even on content failure.
//! All source bytes are bounded before UTF-8 conversion or reporting parsing.
//!
//! Check and refresh rediscover the governing layer manifest immediately before
//! rechecking its source. A changed selection or discovery failure refuses the
//! prepared operation without retargeting. Refresh does this immediately before
//! README execution. These are observations, not an atomic transaction across the
//! files: another writer can still change selection or source after its last check.
//! README replacement has the additional identity/path checks and limitations
//! documented in [`super::files`]. The layer manifest is never passed to a writer.

use std::{
    fmt,
    path::{Path, PathBuf},
    str::Utf8Error,
};

use crate::{
    diagnostic_text::display,
    layer_manifest::{self, LayerManifestDiscovery, LayerManifestError, reporting},
};

use super::{
    files::{self, ReadmeKind, SourceSnapshot},
    readme,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind {
    LayerManifest,
    Readme,
}

#[derive(Debug)]
pub enum Error {
    LayerManifest(LayerManifestError),
    /// Rediscovery failed, or its selected candidate differs from preparation.
    /// Successful observations retain every candidate for duplicate diagnostics;
    /// failed observations retain the shared error, not a fabricated selection.
    LayerManifestRecheck {
        expected: LayerManifestDiscovery,
        observed: Result<LayerManifestDiscovery, LayerManifestError>,
    },
    File {
        kind: SourceKind,
        source: files::Error,
    },
    Utf8 {
        kind: SourceKind,
        path: PathBuf,
        source: Utf8Error,
    },
    /// These occupied files cannot be parsed with the supported Markdown grammar,
    /// so the service cannot establish that the repository has just one badge.
    UnsupportedReadmes {
        paths: Vec<PathBuf>,
    },
    MissingBadge {
        readmes: Vec<PathBuf>,
    },
    AmbiguousBadges {
        targets: Vec<Target>,
    },
    ReadmeCandidatesChanged {
        expected: Vec<PathBuf>,
        actual: Vec<files::ReadmeCandidate>,
    },
    Readme {
        path: PathBuf,
        source: readme::Error,
    },
    SourceChanged {
        kind: SourceKind,
        path: PathBuf,
        reason: files::StaleReason,
    },
}

/// One real linked occurrence, not merely a file containing badge-like text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub path: PathBuf,
    pub image_span: std::ops::Range<usize>,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LayerManifest(source) => source.fmt(f),
            Self::LayerManifestRecheck { expected, observed } => {
                match observed {
                    Ok(actual) => {
                        let previous = expected.selected().map_or(
                            expected.directory.as_path(), |candidate| candidate.path.as_path()
                        );
                        if let Some(selected) = actual.selected() {
                            write!(
                                f,
                                "The governing layer manifest selection changed from '{}' to '{}' after preparation; prepare the badge operation again. No file was replaced.",
                                display(previous.display()),
                                display(selected.path.display()),
                            )
                        } else {
                            write!(
                                f,
                                "The prepared layer manifest '{}' is no longer selected because no layer manifest was found in '{}'; prepare the badge operation again. No file was replaced.",
                                display(previous.display()),
                                display(actual.directory.display()),
                            )
                        }
                    },
                    Err(source) => write!(
                        f,
                        "Could not recheck the governing layer manifest selection: {source} Prepare the badge operation again after correcting the discovery failure. No file was replaced."
                    ),
                }
            },
            Self::File { source, .. } => source.fmt(f),
            Self::Utf8 { kind, path, source } => write!(
                f, "The {} '{}' is not UTF-8: {}.",
                source_label(*kind), display(path.display()), source
            ),
            Self::UnsupportedReadmes { .. } => f.write_str(
                "An existing README uses an unsupported format, so a unique badge target cannot be established. Review the README files manually; no file was created or replaced."
            ),
            Self::MissingBadge { .. } => f.write_str(
                "No linked Hydragen support badge was found in the supported README files. Install a badge or add its linked Markdown manually before checking or refreshing."
            ),
            Self::AmbiguousBadges { targets } => write!(
                f, "Found {} linked Hydragen support badges across the README files; keep one unambiguous target before checking or refreshing.", targets.len()
            ),
            Self::ReadmeCandidatesChanged { .. } => f.write_str(
                "The README candidate files changed after preparation; prepare the badge operation again to establish a unique target. No file was replaced."
            ),
            Self::Readme { path, source } => write!(
                f, "Could not assess README '{}': {source}", display(path.display())
            ),
            Self::SourceChanged { kind, path, reason } => write!(
                f, "The {} '{}' changed after preparation ({}); prepare the badge operation again. No file was replaced.",
                source_label(*kind), display(path.display()), files::Failure::Stale(*reason)
            ),
        }
    }
}

fn source_label(kind: SourceKind) -> &'static str {
    match kind {
        SourceKind::LayerManifest => "layer manifest",
        SourceKind::Readme => "README",
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::LayerManifest(source) => Some(source),
            Self::LayerManifestRecheck {
                observed: Err(source),
                ..
            } => Some(source),
            Self::File { source, .. } => Some(source),
            Self::Utf8 { source, .. } => Some(source),
            Self::Readme { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Original preparation discovery survives checking and execution failures.
/// Execution rediscovery refusals carry newer evidence in
/// [`Error::LayerManifestRecheck`] without replacing this original observation.
/// This field is absent only when resolving the supplied path or initial shared
/// discovery itself failed.
#[derive(Debug)]
pub struct Outcome<T> {
    pub layer_manifest_discovery: Option<LayerManifestDiscovery>,
    pub result: Result<T, Error>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checked {
    pub layer_manifest_path: PathBuf,
    pub readme_path: PathBuf,
    pub layer_name: String,
    pub declaration: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefreshOutcome {
    Current(Checked),
    Updated(Checked),
}

/// Validated reporting data and bounded source observations, not operational
/// layer eligibility. Private fields prevent callers from substituting a target,
/// declaration, or arbitrary candidate after the global uniqueness check.
#[derive(Debug)]
pub struct Prepared {
    layer_manifest_discovery: LayerManifestDiscovery,
    layer_manifest: SourceSnapshot,
    report: reporting::ReportedLayerManifest,
    readmes: Vec<SourceSnapshot>,
    selected: usize,
}

impl Prepared {
    pub fn report(&self) -> &reporting::ReportedLayerManifest {
        &self.report
    }

    pub fn readme_path(&self) -> &Path {
        self.readmes[self.selected].path()
    }

    fn checked(&self) -> Checked {
        Checked {
            layer_manifest_path: self.layer_manifest.path().to_owned(),
            readme_path: self.readme_path().to_owned(),
            layer_name: self.report.name.clone(),
            declaration: self.report.compatibility.clone(),
        }
    }

    fn recheck_layer_manifest(&self) -> Result<(), Error> {
        let observed = layer_manifest::discover(&self.layer_manifest_discovery.directory);
        match &observed {
            Ok(actual) if actual.selected() == self.layer_manifest_discovery.selected() => (),
            _ => {
                return Err(Error::LayerManifestRecheck {
                    expected: self.layer_manifest_discovery.clone(),
                    observed,
                });
            }
        }
        // A new lower-priority candidate does not change the governing selection.
        // Never read a newly selected file or fall back to the old selected path.
        recheck(&self.layer_manifest, SourceKind::LayerManifest)
    }

    fn recheck_readmes(&self) -> Result<(), Error> {
        let actual =
            files::discover_readmes(self.layer_manifest.root()).map_err(|source| Error::File {
                kind: SourceKind::Readme,
                source,
            })?;
        if actual.len() != self.readmes.len()
            || actual
                .iter()
                .zip(&self.readmes)
                .any(|(candidate, snapshot)| {
                    candidate.kind != ReadmeKind::SupportedMarkdown
                        || candidate.path != snapshot.path()
                })
        {
            return Err(Error::ReadmeCandidatesChanged {
                expected: self
                    .readmes
                    .iter()
                    .map(|snapshot| snapshot.path().to_owned())
                    .collect(),
                actual,
            });
        }
        for snapshot in &self.readmes {
            recheck(snapshot, SourceKind::Readme)?;
        }
        Ok(())
    }

    /// Assess the prepared sources without staging, writing, or image retrieval.
    /// Refuse observed changes rather than claiming the old snapshot is current.
    pub fn check(&self) -> Result<Checked, Error> {
        self.recheck_readmes()?;
        self.recheck_layer_manifest()?;
        readme::check_stored(
            text(&self.readmes[self.selected], SourceKind::Readme)?,
            &self.report.compatibility,
        )
        .map_err(|source| Error::Readme {
            path: self.readme_path().to_owned(),
            source,
        })?;
        Ok(self.checked())
    }

    /// Build/reparse/prove the pure message patch, then execute expected-byte
    /// replacement. An already-current badge still gets source rechecks but no
    /// staging file. No fallible reporting work follows successful replacement.
    pub fn refresh(self) -> Result<RefreshOutcome, Error> {
        let snapshot = &self.readmes[self.selected];
        let candidate = readme::refresh_stored(
            text(snapshot, SourceKind::Readme)?,
            &self.report.compatibility,
        )
        .map_err(|source| Error::Readme {
            path: snapshot.path().to_owned(),
            source,
        })?;
        let bytes = match &candidate {
            readme::Refresh::Unchanged => snapshot.bytes(),
            readme::Refresh::Candidate(candidate) => candidate.as_bytes(),
        };
        let checked = self.checked();
        self.recheck_readmes()?;
        // Keep this immediately before README execution, including the no-op path.
        self.recheck_layer_manifest()?;
        match files::replace_expected(snapshot, bytes).map_err(|source| Error::File {
            kind: SourceKind::Readme,
            source,
        })? {
            files::ReplaceOutcome::Unchanged => Ok(RefreshOutcome::Current(checked)),
            files::ReplaceOutcome::Updated => Ok(RefreshOutcome::Updated(checked)),
        }
    }
}

fn text(snapshot: &SourceSnapshot, kind: SourceKind) -> Result<&str, Error> {
    std::str::from_utf8(snapshot.bytes()).map_err(|source| Error::Utf8 {
        kind,
        path: snapshot.path().to_owned(),
        source,
    })
}

fn snapshot(root: &Path, path: &Path, kind: SourceKind) -> Result<SourceSnapshot, Error> {
    files::read_snapshot(root, path, files::MAX_SOURCE_BYTES)
        .map_err(|source| Error::File { kind, source })
}

fn recheck(expected: &SourceSnapshot, kind: SourceKind) -> Result<(), Error> {
    let current = snapshot(expected.root(), expected.path(), kind)?;
    let reason = if current.bytes() != expected.bytes() {
        Some(files::StaleReason::Bytes)
    } else if current.permissions() != expected.permissions() {
        Some(files::StaleReason::Permissions)
    } else {
        None
    };
    if let Some(reason) = reason {
        return Err(Error::SourceChanged {
            kind,
            path: expected.path().to_owned(),
            reason,
        });
    }
    Ok(())
}

/// Prepare one globally unique stored-text target across all approved README
/// locations. Display precedence does not hide additional real badge occurrences.
/// Unsupported occupied README formats fail closed rather than count as absence.
pub fn prepare(root: &Path) -> Outcome<Prepared> {
    let root = match std::path::absolute(root) {
        Ok(root) => root,
        Err(source) => {
            return Outcome {
                layer_manifest_discovery: None,
                result: Err(Error::LayerManifest(LayerManifestError::Io {
                    action: "resolve repository root",
                    path: root.to_owned(),
                    source,
                })),
            };
        }
    };
    match layer_manifest::discover(&root) {
        Err(source) => Outcome {
            layer_manifest_discovery: None,
            result: Err(Error::LayerManifest(source)),
        },
        Ok(discovery) => {
            let result = prepare_discovered(&root, &discovery);
            Outcome {
                layer_manifest_discovery: Some(discovery),
                result,
            }
        }
    }
}

fn prepare_discovered(root: &Path, discovery: &LayerManifestDiscovery) -> Result<Prepared, Error> {
    let candidate = discovery.selected().ok_or_else(|| {
        Error::LayerManifest(LayerManifestError::Missing {
            directory: root.to_owned(),
        })
    })?;
    let layer_manifest = snapshot(root, &candidate.path, SourceKind::LayerManifest)?;
    let source = text(&layer_manifest, SourceKind::LayerManifest)?.to_owned();
    let report = reporting::parse_source(&candidate.path, candidate.format, source)
        .map_err(Error::LayerManifest)?;
    let candidates = files::discover_readmes(root).map_err(|source| Error::File {
        kind: SourceKind::Readme,
        source,
    })?;
    let unsupported: Vec<_> = candidates
        .iter()
        .filter(|candidate| candidate.kind == ReadmeKind::Unsupported)
        .map(|candidate| candidate.path.clone())
        .collect();
    if !unsupported.is_empty() {
        return Err(Error::UnsupportedReadmes { paths: unsupported });
    }
    let mut readmes = Vec::new();
    let mut targets = Vec::new();
    let mut selected = 0;
    let mut mode = None;
    for candidate in candidates {
        let snapshot = snapshot(root, &candidate.path, SourceKind::Readme)?;
        let occurrences =
            readme::scan(text(&snapshot, SourceKind::Readme)?).map_err(|source| Error::Readme {
                path: candidate.path.clone(),
                source,
            })?;
        for occurrence in occurrences {
            selected = readmes.len();
            mode = Some(occurrence.mode);
            targets.push(Target {
                path: candidate.path.clone(),
                image_span: occurrence.image_span,
            });
        }
        readmes.push(snapshot);
    }
    match targets.len() {
        0 => {
            return Err(Error::MissingBadge {
                readmes: readmes
                    .iter()
                    .map(|snapshot| snapshot.path().to_owned())
                    .collect(),
            });
        }
        1 => (),
        _ => return Err(Error::AmbiguousBadges { targets }),
    }
    if !matches!(mode, Some(readme::Mode::StoredText)) {
        return Err(Error::Readme {
            path: readmes[selected].path().to_owned(),
            source: readme::Error::DynamicOnly,
        });
    }
    Ok(Prepared {
        layer_manifest_discovery: discovery.clone(),
        layer_manifest,
        report,
        readmes,
        selected,
    })
}

pub fn check(root: &Path) -> Outcome<Checked> {
    let Outcome {
        layer_manifest_discovery,
        result,
    } = prepare(root);
    Outcome {
        layer_manifest_discovery,
        result: result.and_then(|prepared| prepared.check()),
    }
}

pub fn refresh(root: &Path) -> Outcome<RefreshOutcome> {
    let Outcome {
        layer_manifest_discovery,
        result,
    } = prepare(root);
    Outcome {
        layer_manifest_discovery,
        result: result.and_then(Prepared::refresh),
    }
}
