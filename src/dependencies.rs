//! Read-only direct-dependency verification and ordered local-add preparation.
//!
//! No operation here edits files, stages output, writes terminal messages, consults
//! a registry. New local edges receive a bounded reachability check. A plan is an observation, not
//! a lock or a promise that the filesystem will remain unchanged.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::diagnostic_text::display;
use crate::layer_manifest::schema::{self, Reference};
use crate::layer_manifest::{
    self, LayerManifestDiscovery, LayerManifestError, LoadedLayerManifest,
};

/// Indexes are zero-based, relative to the original declaration list or argument list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceOrigin {
    Current,
    Existing { index: usize, reference: String },
    Argument { index: usize, reference: String },
}

impl fmt::Display for SourceOrigin {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Current => formatter.write_str("the current layer"),
            Self::Existing { index, reference } => {
                write!(
                    formatter,
                    "existing dependency {} ('{}')",
                    index + 1,
                    display(reference)
                )
            }
            Self::Argument { index, reference } => {
                write!(
                    formatter,
                    "source argument {} ('{}')",
                    index + 1,
                    display(reference)
                )
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DependencySource {
    /// Canonical directory identity, separate from the unchanged reference text.
    Local { directory: PathBuf },
    /// Syntax-checked only; no existence or availability claim is made.
    Published { version: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclaredDependency {
    pub name: String,
    pub reference: String,
    pub source: DependencySource,
    pub origin: SourceOrigin,
}

/// A verified batch. Existing declarations and both outcome groups retain their
/// order. Already-present entries retain the original stored reference, not an alias
/// supplied in this invocation. Repeated new arguments occur only in `added`.
#[derive(Debug)]
pub struct AddPlan {
    current: Arc<LoadedLayerManifest>,
    directory: PathBuf,
    existing: Vec<DeclaredDependency>,
    added: Vec<DeclaredDependency>,
    already_present: Vec<DeclaredDependency>,
    discoveries: Vec<LayerManifestDiscovery>,
    requested_sources: Vec<RequestedSource>,
}

/// Frozen, deduplicated explicit requests, independently of completion groups.
#[derive(Debug)]
pub struct RequestedSource {
    /// The declaration retained after successful conflict and alias checks.
    pub dependency: DeclaredDependency,
    /// Storage identity derived from that retained declaration, not the argument.
    pub answer_key: schema::AnswerKey,
    pub argument_origin: SourceOrigin,
    pub layer: Arc<LoadedLayerManifest>,
}

impl AddPlan {
    pub fn requested_sources(&self) -> &[RequestedSource] {
        &self.requested_sources
    }
    pub fn current(&self) -> &LoadedLayerManifest {
        &self.current
    }

    /// The base used for both supplied paths and stored local references.
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    pub fn existing(&self) -> &[DeclaredDependency] {
        &self.existing
    }

    pub fn added(&self) -> &[DeclaredDependency] {
        &self.added
    }

    pub fn already_present(&self) -> &[DeclaredDependency] {
        &self.already_present
    }

    /// One observation per canonical directory, in first-observation order.
    pub fn discoveries(&self) -> &[LayerManifestDiscovery] {
        &self.discoveries
    }

    /// Only these strings should be passed to the source-preserving editor.
    pub fn new_references(&self) -> impl ExactSizeIterator<Item = &str> {
        self.added.iter().map(|entry| entry.reference.as_str())
    }

    pub fn is_noop(&self) -> bool {
        self.added.is_empty()
    }
}

#[derive(Debug)]
pub struct DependencyFailure {
    pub origin: SourceOrigin,
    pub error: DependencyError,
}

/// Verification failed before any mutation. Current prerequisites fail alone;
/// otherwise existing-entry failures precede supplied-source failures in input order.
#[derive(Debug)]
pub struct AddFailure {
    pub directory: Option<PathBuf>,
    pub discoveries: Vec<LayerManifestDiscovery>,
    pub errors: Vec<DependencyFailure>,
}

impl fmt::Display for AddFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Dependency verification failed ({} error(s)).",
            self.errors.len()
        )
    }
}

impl std::error::Error for AddFailure {}

#[derive(Debug)]
pub enum DependencyError {
    SelfDependency {
        directory: PathBuf,
    },
    LocalCycle {
        source: String,
        destination: String,
        chain: Vec<CycleLayer>,
    },
    LocalCheckIncomplete {
        source: String,
        destination: String,
        edge: Option<Box<LocalEdge>>,
        cause: Box<DependencyError>,
    },
    GraphBudget {
        resource: &'static str,
        limit: usize,
    },
    Schema(schema::Error),
    LayerManifest(Arc<LayerManifestError>),
    Io {
        action: &'static str,
        path: PathBuf,
        source: io::Error,
    },
    NotDirectory {
        path: PathBuf,
    },
    MissingCurrent {
        invocation: PathBuf,
    },
    CurrentSymlink {
        path: PathBuf,
    },
    /// A host-interpretation refusal, not a portable schema-validity failure.
    UnsupportedPath {
        reference: String,
        reason: &'static str,
    },
    PublishedAdditionUnsupported {
        name: String,
        version: String,
    },
    NameConflict {
        name: String,
        previous: SourceOrigin,
        previous_directory: Option<PathBuf>,
        directory: Option<PathBuf>,
    },
}

impl fmt::Display for DependencyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SelfDependency { .. } => {
                formatter.write_str("A layer cannot be added to itself.")
            }
            Self::LocalCycle {
                source,
                destination,
                chain,
            } => {
                write!(
                    formatter,
                    "Adding {} to {} would create a circular dependency. Cycle: ",
                    display(source),
                    display(destination)
                )?;
                for (index, layer) in chain.iter().enumerate() {
                    if index > 0 {
                        formatter.write_str(" -> ")?;
                    }
                    write!(
                        formatter,
                        "{} ({})",
                        display(&layer.name),
                        display(layer.directory.display())
                    )?;
                }
                Ok(())
            }
            Self::LocalCheckIncomplete {
                source,
                destination,
                cause,
                ..
            } => write!(
                formatter,
                "Could not complete the local dependency check for adding {} to {}: {cause}",
                display(source),
                display(destination)
            ),
            Self::GraphBudget { resource, limit } => write!(
                formatter,
                "Local dependency check reached its {resource} work budget ({limit})."
            ),
            Self::Schema(error) => error.fmt(formatter),
            Self::LayerManifest(error) => error.fmt(formatter),
            Self::Io {
                action,
                path,
                source,
            } => write!(
                formatter,
                "Could not {action} '{}': {}",
                display(path.display()),
                display(source)
            ),
            Self::NotDirectory { path } => write!(
                formatter,
                "Local source '{}' must be a directory containing a layer manifest.",
                display(path.display())
            ),
            Self::MissingCurrent { invocation } => write!(
                formatter,
                "No layer manifest found in '{}' or its parents through the filesystem root. Run 'hydragen init' in the intended layer directory first.",
                display(invocation.display())
            ),
            Self::CurrentSymlink { path } => write!(
                formatter,
                "Cannot edit symlinked current layer manifest '{}'. Use a regular layer manifest file instead; the link and its target have not been changed.",
                display(path.display())
            ),
            Self::UnsupportedPath { reference, reason } => write!(
                formatter,
                "Cannot resolve local path '{}' on this host: {reason}. Supply an explicit native path without translating the stored reference.",
                display(reference)
            ),
            Self::PublishedAdditionUnsupported { name, version } => write!(
                formatter,
                "Adding published layers is not supported yet ('{}@{}'). Supply an explicit local path instead.",
                display(name),
                display(version)
            ),
            Self::NameConflict {
                name,
                previous,
                previous_directory,
                directory,
            } => {
                write!(
                    formatter,
                    "Layer name '{}' conflicts with {previous}",
                    display(name)
                )?;
                if let Some(path) = previous_directory {
                    write!(formatter, " in '{}'", display(path.display()))?;
                }
                if let Some(path) = directory {
                    write!(
                        formatter,
                        "; the incoming layer is in '{}'",
                        display(path.display())
                    )?;
                }
                formatter.write_str(". Each direct dependency must have a unique name, different from the current layer; existing declarations are not replaced.")
            }
        }
    }
}

impl std::error::Error for DependencyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Schema(error) => Some(error),
            Self::LayerManifest(error) => Some(error.as_ref()),
            Self::Io { source, .. } => Some(source),
            Self::LocalCheckIncomplete { cause, .. } => Some(cause.as_ref()),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CycleLayer {
    pub name: String,
    pub directory: PathBuf,
}

/// Inner graph context is independent of the outer requested-source origin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalEdge {
    pub directory: PathBuf,
    pub reference: String,
    pub index: usize,
    pub target: Option<PathBuf>,
    pub selected_file: Option<PathBuf>,
}

#[derive(Clone, Copy)]
struct GraphLimits {
    directories: usize,
    references: usize,
}

impl Default for GraphLimits {
    fn default() -> Self {
        Self {
            directories: 4096,
            references: 32768,
        }
    }
}

struct GraphWork {
    limits: GraphLimits,
    admitted: HashSet<PathBuf>,
    references: usize,
}

impl GraphWork {
    fn admit(&mut self, directory: &Path) -> Result<(), DependencyError> {
        if !self.admitted.contains(directory) {
            if self.admitted.len() == self.limits.directories {
                return Err(DependencyError::GraphBudget {
                    resource: "directory",
                    limit: self.limits.directories,
                });
            }
            self.admitted.insert(directory.to_owned());
        }
        Ok(())
    }

    fn reference(&mut self) -> Result<(), DependencyError> {
        if self.references == self.limits.references {
            return Err(DependencyError::GraphBudget {
                resource: "reference",
                limit: self.limits.references,
            });
        }
        self.references += 1;
        Ok(())
    }
}

fn check_new_edge(
    entry: &DeclaredDependency,
    destination: &LoadedLayerManifest,
    directory: &Path,
    cache: &mut DirectoryCache,
    work: &mut GraphWork,
) -> Result<(), DependencyError> {
    let DependencySource::Local { directory: root } = &entry.source else {
        unreachable!("only new local edges are checked");
    };
    let incomplete = |edge: Option<LocalEdge>, cause| DependencyError::LocalCheckIncomplete {
        source: entry.name.clone(),
        destination: destination.metadata.name.clone(),
        edge: edge.map(Box::new),
        cause: Box::new(cause),
    };
    work.admit(root).map_err(|cause| incomplete(None, cause))?;
    let loaded = cache.load(root).map_err(|cause| incomplete(None, cause))?;
    let mut stack = vec![(root.clone(), loaded, 0usize)];
    let mut visited = HashSet::from([root.clone()]);
    let mut predecessors: HashMap<PathBuf, PathBuf> = HashMap::new();
    let mut names = HashMap::from([(root.clone(), entry.name.clone())]);
    let mut first_incomplete = None;
    while let Some((base, loaded, index)) = stack.last_mut() {
        let references = loaded
            .document
            .get("dependencies")
            .and_then(|value| value.as_array());
        let Some(reference) = references.and_then(|values| values.get(*index)) else {
            stack.pop();
            continue;
        };
        let reference = reference.as_str().expect("validated dependency string");
        let mut edge = LocalEdge {
            directory: base.clone(),
            reference: reference.to_owned(),
            index: *index,
            target: None,
            selected_file: None,
        };
        *index += 1;
        if let Err(cause) = work.reference() {
            first_incomplete.get_or_insert_with(|| incomplete(Some(edge), cause));
            break; // Every remaining edge would require the same exhausted counter.
        }
        let result = (|| {
            let reference = match schema::classify_reference(reference)? {
                Reference::Published { .. } => return Ok(None),
                Reference::Local(reference) => reference,
            };
            let target = directory_identity(&local_path(base, reference)?)?;
            edge.target = Some(target.clone());
            work.admit(&target)?;
            let result = cache.load(&target);
            edge.selected_file = cache
                .directories
                .get(&target)
                .and_then(|cached| cached.discovery.as_ref().ok())
                .and_then(|discovery| discovery.selected())
                .map(|selected| selected.path.clone());
            let loaded = result?;
            Ok::<_, DependencyError>(Some((target, loaded)))
        })();
        match result {
            Err(cause) => {
                first_incomplete.get_or_insert_with(|| incomplete(Some(edge), cause));
            }
            Ok(None) => {}
            Ok(Some((target, next))) => {
                if target == directory {
                    let mut path = vec![base.clone()];
                    while path.last().unwrap() != root {
                        path.push(predecessors[path.last().unwrap()].clone());
                    }
                    path.reverse();
                    let mut chain = vec![CycleLayer {
                        name: destination.metadata.name.clone(),
                        directory: directory.to_owned(),
                    }];
                    chain.extend(path.into_iter().map(|directory| CycleLayer {
                        name: names[&directory].clone(),
                        directory,
                    }));
                    chain.push(chain[0].clone());
                    return Err(DependencyError::LocalCycle {
                        source: entry.name.clone(),
                        destination: destination.metadata.name.clone(),
                        chain,
                    });
                }
                if visited.insert(target.clone()) {
                    predecessors.insert(target.clone(), base.clone());
                    names.insert(target.clone(), next.metadata.name.clone());
                    stack.push((target, next, 0));
                }
            }
        }
    }
    first_incomplete.map_or(Ok(()), Err)
}

impl From<schema::Error> for DependencyError {
    fn from(error: schema::Error) -> Self {
        Self::Schema(error)
    }
}

pub(crate) fn directory_identity(path: &Path) -> Result<PathBuf, DependencyError> {
    directory_identity_inspecting(path, |directory| fs::metadata(directory))
}

fn directory_identity_inspecting(
    path: &Path,
    inspect: impl FnOnce(&Path) -> io::Result<fs::Metadata>,
) -> Result<PathBuf, DependencyError> {
    // Do not lexically simplify first: symlink/.. resolution belongs to the OS.
    let directory = fs::canonicalize(path).map_err(|source| DependencyError::Io {
        action: "resolve local directory",
        path: path.to_owned(),
        source,
    })?;
    let metadata = inspect(&directory).map_err(|source| DependencyError::Io {
        action: "inspect local directory",
        path: directory.clone(),
        source,
    })?;
    if !metadata.is_dir() {
        return Err(DependencyError::NotDirectory {
            path: path.to_owned(),
        });
    }
    Ok(directory)
}

/// Find the nearest directory with any occupied supported filename. This does not
/// load it, try lower-priority files, or stop at Git markers. Shared `discover`
/// remains a single-directory operation.
pub fn discover_current(invocation: &Path) -> Result<LayerManifestDiscovery, DependencyError> {
    let directory = directory_identity(invocation)?;
    search_ancestors(&directory, layer_manifest::discover)
}

fn search_ancestors(
    directory: &Path,
    mut discover: impl FnMut(&Path) -> Result<LayerManifestDiscovery, LayerManifestError>,
) -> Result<LayerManifestDiscovery, DependencyError> {
    for ancestor in directory.ancestors() {
        let discovery =
            discover(ancestor).map_err(|error| DependencyError::LayerManifest(Arc::new(error)))?;
        if discovery.selected().is_some() {
            return Ok(discovery);
        }
    }
    Err(DependencyError::MissingCurrent {
        invocation: directory.to_owned(),
    })
}

/// Interpret only schema-classified local text for this host. The checks below
/// recognise OS path conventions; they do not define name, version, or portable
/// reference validity. In particular, no filesystem-dependent published fallback exists.
pub(crate) fn local_path(base: &Path, reference: &str) -> Result<PathBuf, DependencyError> {
    let drive =
        reference.as_bytes().get(1) == Some(&b':') && reference.as_bytes()[0].is_ascii_alphabetic();
    let drive_absolute = drive && matches!(reference.as_bytes().get(2), Some(b'/' | b'\\'));
    let reason = if drive && !drive_absolute {
        Some("drive-relative paths depend on an implicit drive working directory")
    } else if !cfg!(windows)
        && (drive
            || reference.starts_with('\\')
            || reference.starts_with(".\\")
            || reference.starts_with("..\\"))
    {
        Some("Windows drive or backslash paths are not native here")
    } else if cfg!(windows)
        && !Path::new(reference).is_absolute()
        && (reference.starts_with('/') || reference.starts_with('\\'))
    {
        Some("root-relative paths do not specify a drive")
    } else {
        None
    };
    if let Some(reason) = reason {
        return Err(DependencyError::UnsupportedPath {
            reference: reference.to_owned(),
            reason,
        });
    }
    Ok(base.join(reference))
}

type LoadedResult = Result<Arc<LoadedLayerManifest>, Arc<LayerManifestError>>;

struct CachedDirectory {
    discovery: Result<LayerManifestDiscovery, Arc<LayerManifestError>>,
    loaded: Option<LoadedResult>,
}

#[derive(Default)]
struct DirectoryCache {
    directories: HashMap<PathBuf, CachedDirectory>,
    discoveries: Vec<LayerManifestDiscovery>,
}

impl DirectoryCache {
    fn insert(
        &mut self,
        directory: PathBuf,
        discovery: Result<LayerManifestDiscovery, LayerManifestError>,
    ) {
        if let Ok(observation) = &discovery {
            self.discoveries.push(observation.clone());
        }
        self.directories.insert(
            directory,
            CachedDirectory {
                discovery: discovery.map_err(Arc::new),
                loaded: None,
            },
        );
    }

    fn load(&mut self, directory: &Path) -> Result<Arc<LoadedLayerManifest>, DependencyError> {
        if !self.directories.contains_key(directory) {
            self.insert(directory.to_owned(), layer_manifest::discover(directory));
        }
        let cached = self
            .directories
            .get_mut(directory)
            .expect("directory inserted above");
        let discovery = cached
            .discovery
            .as_ref()
            .map_err(|error| DependencyError::LayerManifest(Arc::clone(error)))?;
        cached
            .loaded
            .get_or_insert_with(|| discovery.load().map(Arc::new).map_err(Arc::new))
            .clone()
            .map_err(DependencyError::LayerManifest)
    }

    fn local(
        &mut self,
        base: &Path,
        reference: &str,
        origin: SourceOrigin,
    ) -> Result<DeclaredDependency, DependencyError> {
        let path = local_path(base, reference)?;
        let directory = directory_identity(&path)?;
        let loaded = self.load(&directory)?;
        Ok(DeclaredDependency {
            name: loaded.metadata.name.clone(),
            reference: reference.to_owned(),
            source: DependencySource::Local { directory },
            origin,
        })
    }
}

#[derive(Clone)]
struct NameClaim {
    origin: SourceOrigin,
    directory: Option<PathBuf>,
}

impl NameClaim {
    fn dependency(entry: &DeclaredDependency) -> Self {
        Self {
            origin: entry.origin.clone(),
            directory: match &entry.source {
                DependencySource::Local { directory } => Some(directory.clone()),
                DependencySource::Published { .. } => None,
            },
        }
    }

    fn conflict(&self, entry: &DeclaredDependency) -> DependencyError {
        DependencyError::NameConflict {
            name: entry.name.clone(),
            previous: self.origin.clone(),
            previous_directory: self.directory.clone(),
            directory: Self::dependency(entry).directory,
        }
    }
}

/// Verify the current layer, every existing direct declaration, and a complete
/// supplied batch. An empty source slice performs the same read-only checks for
/// other callers. The current selected file must be regular rather than a symlink;
/// dependency layer manifest symlinks remain readable. No staging or writes occur.
pub fn prepare_add(invocation: &Path, sources: &[String]) -> Result<AddPlan, AddFailure> {
    prepare_add_inspecting_current(invocation, sources, |path| fs::symlink_metadata(path))
}

// Private inspection seams let tests remove an observed entry at the actual
// race boundary. Production still performs the same native metadata calls.
fn prepare_add_inspecting_current(
    invocation: &Path,
    sources: &[String],
    inspect: impl FnOnce(&Path) -> io::Result<fs::Metadata>,
) -> Result<AddPlan, AddFailure> {
    prepare_add_with_limits(invocation, sources, inspect, GraphLimits::default())
}

fn prepare_add_with_limits(
    invocation: &Path,
    sources: &[String],
    inspect: impl FnOnce(&Path) -> io::Result<fs::Metadata>,
    limits: GraphLimits,
) -> Result<AddPlan, AddFailure> {
    crate::compatibility::ensure_ready().map_err(|error| AddFailure {
        directory: None,
        discoveries: Vec::new(),
        errors: vec![DependencyFailure {
            origin: SourceOrigin::Current,
            error: DependencyError::Schema(error),
        }],
    })?;
    let mut cache = DirectoryCache::default();
    let discovery = discover_current(invocation).map_err(|error| AddFailure {
        directory: None,
        discoveries: Vec::new(),
        errors: vec![DependencyFailure {
            origin: SourceOrigin::Current,
            error,
        }],
    })?;
    let directory = discovery.directory.clone();
    let path = discovery
        .selected()
        .expect("ancestor search found an occupied entry")
        .path
        .clone();
    cache.insert(directory.clone(), Ok(discovery));
    let current = (|| {
        let metadata = inspect(&path).map_err(|source| DependencyError::Io {
            action: "inspect current layer manifest",
            path: path.clone(),
            source,
        })?;
        if metadata.file_type().is_symlink() {
            return Err(DependencyError::CurrentSymlink { path });
        }
        cache.load(&directory)
    })();
    let current = match current {
        Ok(current) => current,
        Err(error) => {
            return Err(AddFailure {
                directory: Some(directory),
                discoveries: cache.discoveries,
                errors: vec![DependencyFailure {
                    origin: SourceOrigin::Current,
                    error,
                }],
            });
        }
    };

    let mut claims = HashMap::from([(
        current.metadata.name.clone(),
        NameClaim {
            origin: SourceOrigin::Current,
            directory: Some(directory.clone()),
        },
    )]);
    let mut existing = Vec::new();
    let mut errors = Vec::new();
    // The guarded decoder and complete schema validation already establish shape.
    let references = current
        .document
        .get("dependencies")
        .and_then(|value| value.as_array());
    for (index, value) in references.into_iter().flatten().enumerate() {
        let reference = value.as_str().expect("validated dependency string");
        let origin = SourceOrigin::Existing {
            index,
            reference: reference.to_owned(),
        };
        let entry = match schema::classify_reference(reference) {
            Ok(Reference::Local(local)) => cache.local(&directory, local, origin.clone()),
            Ok(Reference::Published { name, version }) => Ok(DeclaredDependency {
                name: name.to_owned(),
                reference: reference.to_owned(),
                source: DependencySource::Published {
                    version: version.to_owned(),
                },
                origin: origin.clone(),
            }),
            Err(error) => Err(DependencyError::Schema(error)),
        };
        match entry {
            Ok(entry) => {
                if matches!(&entry.source, DependencySource::Local { directory: target } if target == &directory)
                {
                    errors.push(DependencyFailure {
                        origin,
                        error: DependencyError::SelfDependency {
                            directory: directory.clone(),
                        },
                    });
                    continue;
                }
                if let Some(previous) = claims.get(&entry.name) {
                    errors.push(DependencyFailure {
                        origin,
                        error: previous.conflict(&entry),
                    });
                } else {
                    claims.insert(entry.name.clone(), NameClaim::dependency(&entry));
                }
                existing.push(entry);
            }
            Err(error) => errors.push(DependencyFailure { origin, error }),
        }
    }

    let mut added = Vec::new();
    let mut already_present = Vec::new();
    let mut reported_present = HashSet::new();
    let mut requested_sources = Vec::new();
    let mut requested_names = HashSet::new();
    for (index, reference) in sources.iter().enumerate() {
        let origin = SourceOrigin::Argument {
            index,
            reference: reference.clone(),
        };
        let entry = match schema::classify_reference(reference) {
            Ok(Reference::Local(local)) => cache.local(&directory, local, origin.clone()),
            Ok(Reference::Published { name, version }) => {
                Err(DependencyError::PublishedAdditionUnsupported {
                    name: name.to_owned(),
                    version: version.to_owned(),
                })
            }
            Err(error) => Err(DependencyError::Schema(error)),
        };
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                errors.push(DependencyFailure { origin, error });
                continue;
            }
        };
        if matches!(&entry.source, DependencySource::Local { directory: target } if target == &directory)
        {
            errors.push(DependencyFailure {
                origin,
                error: DependencyError::SelfDependency {
                    directory: directory.clone(),
                },
            });
            continue;
        }
        let effective = if let Some(previous) = claims.get(&entry.name) {
            let incoming = NameClaim::dependency(&entry);
            if previous.origin != SourceOrigin::Current && previous.directory == incoming.directory
            {
                if matches!(previous.origin, SourceOrigin::Existing { .. })
                    && reported_present.insert(entry.name.clone())
                {
                    let SourceOrigin::Existing { reference, .. } = &previous.origin else {
                        unreachable!("existing claim checked above");
                    };
                    already_present.push(DeclaredDependency {
                        name: entry.name.clone(),
                        reference: reference.clone(),
                        source: entry.source.clone(),
                        origin: previous.origin.clone(),
                    });
                }
                // A repeat of a new entry stays exclusively in Added.
                existing
                    .iter()
                    .chain(&added)
                    .find(|retained| retained.name == entry.name)
                    .expect("successful claim has a retained declaration")
                    .clone()
            } else {
                errors.push(DependencyFailure {
                    origin: origin.clone(),
                    error: previous.conflict(&entry),
                });
                continue;
            }
        } else {
            claims.insert(entry.name.clone(), NameClaim::dependency(&entry));
            added.push(entry.clone());
            entry
        };
        // Freeze storage identity only after successful conflict/dedup decisions.
        // Keep the incoming argument separately for source-question attribution.
        if requested_names.insert(effective.name.clone()) {
            let answer_key = match schema::AnswerKey::from_reference(&effective.reference) {
                Ok(key) => key,
                Err(error) => {
                    errors.push(DependencyFailure {
                        origin,
                        error: DependencyError::Schema(error),
                    });
                    continue;
                }
            };
            let DependencySource::Local { directory: target } = &effective.source else {
                unreachable!("published additions are refused above");
            };
            let loaded = cache
                .load(target)
                .expect("successful local request is cached");
            requested_sources.push(RequestedSource {
                dependency: effective,
                answer_key,
                argument_origin: origin,
                layer: loaded,
            });
        }
    }
    let mut work = GraphWork {
        limits,
        admitted: HashSet::new(),
        references: 0,
    };
    for entry in &added {
        if let Err(error) = check_new_edge(entry, &current, &directory, &mut cache, &mut work) {
            errors.push(DependencyFailure {
                origin: entry.origin.clone(),
                error,
            });
        }
    }
    errors.sort_by_key(|failure| match failure.origin {
        SourceOrigin::Current => (0, 0),
        SourceOrigin::Existing { index, .. } => (1, index),
        SourceOrigin::Argument { index, .. } => (2, index),
    });
    if !errors.is_empty() {
        return Err(AddFailure {
            directory: Some(directory),
            discoveries: cache.discoveries,
            errors,
        });
    }
    Ok(AddPlan {
        current,
        directory,
        existing,
        added,
        already_present,
        discoveries: cache.discoveries,
        requested_sources,
    })
}

#[cfg(test)]
mod coverage_contracts {
    use super::*;
    use std::error::Error;

    #[test]
    fn conflict_display_propagates_opening_and_incoming_directory_output_failures() {
        use std::fmt::Write as _;

        struct LimitedOutput {
            text: String,
            limit: usize,
            failures: usize,
        }
        impl fmt::Write for LimitedOutput {
            fn write_str(&mut self, text: &str) -> fmt::Result {
                if self.text.len() + text.len() > self.limit {
                    self.failures += 1;
                    return Err(fmt::Error);
                }
                self.text.push_str(text);
                Ok(())
            }
        }

        let error = DependencyError::NameConflict {
            name: "shared".into(),
            previous: SourceOrigin::Current,
            previous_directory: Some("old\npath".into()),
            directory: Some("new\tpath".into()),
        };
        let before_incoming = r"Layer name 'shared' conflicts with the current layer in 'old\npath'; the incoming layer is in '";
        let complete = error.to_string();
        assert!(complete.starts_with(before_incoming));
        assert!(complete.contains(r"new\tpath"));
        for prefix in ["", before_incoming] {
            let mut output = LimitedOutput {
                text: String::new(),
                limit: prefix.len(),
                failures: 0,
            };
            assert!(write!(&mut output, "{error}").is_err());
            assert_eq!(output.text, prefix);
            assert_eq!(
                output.failures, 1,
                "formatting must stop at the first failure"
            );
            assert!(
                !output
                    .text
                    .contains("existing declarations are not replaced")
            );
            assert_eq!(error.to_string(), complete);
            let DependencyError::NameConflict {
                name,
                previous,
                previous_directory,
                directory,
            } = &error
            else {
                panic!("formatting must not change the structured conflict");
            };
            assert_eq!(name, "shared");
            assert_eq!(previous, &SourceOrigin::Current);
            assert_eq!(previous_directory.as_deref(), Some(Path::new("old\npath")));
            assert_eq!(directory.as_deref(), Some(Path::new("new\tpath")));
        }
    }

    #[cfg(windows)]
    #[test]
    fn windows_root_relative_references_are_refused_without_assuming_a_drive() {
        let base = Path::new(r"C:\project");
        for reference in ["/rules", r"\rules"] {
            let error = local_path(base, reference).unwrap_err();
            let DependencyError::UnsupportedPath {
                reference: retained,
                reason,
            } = &error
            else {
                panic!("root-relative paths must not acquire an implicit drive");
            };
            assert_eq!(retained, reference);
            assert_eq!(*reason, "root-relative paths do not specify a drive");
            assert!(error.to_string().contains(reference));
            assert!(error.source().is_none());
        }
        for reference in [r"C:\rules", "C:/rules"] {
            assert_eq!(
                local_path(base, reference).unwrap(),
                PathBuf::from(reference)
            );
        }
        assert_eq!(local_path(base, r".\rules").unwrap(), base.join(r".\rules"));
    }

    #[test]
    fn disappearing_canonical_directory_keeps_the_actual_inspection_cause() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("vanishing");
        fs::create_dir(&path).unwrap();
        let canonical = fs::canonicalize(&path).unwrap();
        let error = directory_identity_inspecting(&path, |directory| {
            assert_eq!(directory, canonical);
            fs::remove_dir(directory).unwrap();
            fs::metadata(directory)
        })
        .unwrap_err();
        let DependencyError::Io {
            action,
            path,
            source,
        } = error
        else {
            panic!("a post-resolution disappearance must remain an inspection error");
        };
        assert_eq!(action, "inspect local directory");
        assert_eq!(path, canonical);
        assert_eq!(source.kind(), io::ErrorKind::NotFound);
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
    }

    #[test]
    fn disappearing_selected_current_retains_discovery_without_lower_priority_fallback() {
        let root = tempfile::tempdir().unwrap();
        let yaml = root.path().join("layer.yaml");
        let json = root.path().join("layer.json");
        fs::write(&yaml, "name: selected\nhydragen: '=0.1.0'\n").unwrap();
        fs::write(&json, r#"{"name":"fallback","hydragen":"=0.1.0"}"#).unwrap();
        let failure = prepare_add_inspecting_current(root.path(), &[], |path| {
            assert_eq!(path.file_name().unwrap(), "layer.yaml");
            fs::remove_file(path).unwrap();
            fs::symlink_metadata(path)
        })
        .unwrap_err();
        assert_eq!(failure.errors.len(), 1);
        assert_eq!(failure.errors[0].origin, SourceOrigin::Current);
        assert_eq!(failure.discoveries.len(), 1);
        assert!(failure.discoveries[0].has_duplicates());
        assert_eq!(
            failure.discoveries[0].selected().unwrap().format,
            crate::layer_manifest::LayerManifestFormat::Yaml
        );
        let DependencyError::Io {
            action,
            path,
            source,
        } = &failure.errors[0].error
        else {
            panic!("selected-path disappearance must not become a fallback load");
        };
        assert_eq!(*action, "inspect current layer manifest");
        assert_eq!(path.file_name().unwrap(), "layer.yaml");
        assert_eq!(source.kind(), io::ErrorKind::NotFound);
        assert_eq!(
            fs::read_to_string(&json).unwrap(),
            r#"{"name":"fallback","hydragen":"=0.1.0"}"#
        );
        assert!(!yaml.exists());
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }

    #[test]
    fn origins_and_failure_counts_retain_order_and_escape_reference_text() {
        assert_eq!(SourceOrigin::Current.to_string(), "the current layer");
        assert_eq!(
            SourceOrigin::Existing {
                index: 1,
                reference: "../a\nb".into(),
            }
            .to_string(),
            r"existing dependency 2 ('../a\nb')"
        );
        let failure = AddFailure {
            directory: None,
            discoveries: Vec::new(),
            errors: vec![DependencyFailure {
                origin: SourceOrigin::Current,
                error: DependencyError::MissingCurrent {
                    invocation: "/absent".into(),
                },
            }],
        };
        assert_eq!(
            failure.to_string(),
            "Dependency verification failed (1 error(s))."
        );
        assert!(failure.source().is_none());
    }

    #[test]
    fn dependency_error_wrappers_preserve_display_and_typed_cause() {
        let schema = schema::classify_reference("not-a-reference").unwrap_err();
        let expected = schema.to_string();
        let error = DependencyError::Schema(schema);
        assert_eq!(error.to_string(), expected);
        assert!(error.source().unwrap().is::<schema::Error>());

        let error = DependencyError::LayerManifest(Arc::new(LayerManifestError::Missing {
            directory: "missing\nlayer".into(),
        }));
        assert_eq!(error.to_string(), error.source().unwrap().to_string());
        assert!(error.source().unwrap().is::<LayerManifestError>());
        assert!(error.to_string().contains(r"missing\nlayer"));

        let error = DependencyError::Io {
            action: "inspect local directory",
            path: "a\nb".into(),
            source: io::Error::other("failed\tinspection"),
        };
        assert_eq!(
            error.to_string(),
            r"Could not inspect local directory 'a\nb': failed\tinspection"
        );
        assert_eq!(
            error
                .source()
                .unwrap()
                .downcast_ref::<io::Error>()
                .unwrap()
                .kind(),
            io::ErrorKind::Other
        );
    }

    #[test]
    fn published_refusal_and_conflict_show_both_sources_without_replacement_claims() {
        let published = DependencyError::PublishedAdditionUnsupported {
            name: "shared\nlayer".into(),
            version: "1.0.0\tbuild".into(),
        };
        assert_eq!(
            published.to_string(),
            r"Adding published layers is not supported yet ('shared\nlayer@1.0.0\tbuild'). Supply an explicit local path instead."
        );
        assert!(published.source().is_none());
        for (previous_directory, directory, locations) in [
            (None, None, ""),
            (
                Some(PathBuf::from("old\npath")),
                Some(PathBuf::from("new\tpath")),
                r" in 'old\npath'; the incoming layer is in 'new\tpath'",
            ),
        ] {
            let error = DependencyError::NameConflict {
                name: "shared".into(),
                previous: SourceOrigin::Current,
                previous_directory,
                directory,
            };
            assert_eq!(
                error.to_string(),
                format!(
                    "Layer name 'shared' conflicts with the current layer{locations}. Each direct dependency must have a unique name, different from the current layer; existing declarations are not replaced."
                )
            );
            assert!(error.source().is_none());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layer_manifest::{LayerManifestCandidate, LayerManifestFormat};
    use serde_json::json;

    fn write_layer(directory: &Path, name: &str, extra: serde_json::Value) -> String {
        fs::create_dir_all(directory).unwrap();
        let mut document = json!({
            "name": name,
            "hydragen": crate::compatibility::init_requirement().unwrap()
        });
        document
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let text = document.to_string();
        fs::write(directory.join("layer.json"), &text).unwrap();
        text
    }

    #[test]
    fn retained_alias_readds_preserve_answer_keys_without_transitive_audit_or_graph_charge() {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        let source = root.path().join("source");
        write_layer(
            &source,
            "source",
            json!({"dependencies":["../unavailable"]}),
        );
        let before = write_layer(
            &app,
            "app",
            json!({
                "dependencies":["../source"],
                "answers":{"../source":{"saved":false}}
            }),
        );
        let plan = prepare_add_with_limits(
            &app,
            &[".././source".into(), "../source".into()],
            |path| fs::symlink_metadata(path),
            GraphLimits {
                directories: 0,
                references: 0,
            },
        )
        .unwrap();
        assert!(plan.added().is_empty());
        assert_eq!(plan.already_present().len(), 1);
        let [requested] = plan.requested_sources() else {
            panic!("aliases must retain one requested source");
        };
        assert_eq!(requested.dependency.reference, "../source");
        assert_eq!(requested.answer_key.as_str(), "../source");
        assert!(matches!(&requested.dependency.origin,
            SourceOrigin::Existing { index: 0, reference } if reference == "../source"));
        assert!(matches!(&requested.argument_origin,
            SourceOrigin::Argument { index: 0, reference } if reference == ".././source"));
        assert_eq!(plan.discoveries().len(), 2);
        assert_eq!(fs::read_to_string(app.join("layer.json")).unwrap(), before);
    }

    #[test]
    fn repeated_new_aliases_freeze_first_reference_and_run_one_new_edge_check() {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        write_layer(&app, "app", json!({}));
        write_layer(&root.path().join("source"), "source", json!({}));
        let plan = prepare_add_with_limits(
            &app,
            &[".././source".into(), "../source".into()],
            |path| fs::symlink_metadata(path),
            GraphLimits {
                directories: 1,
                references: 0,
            },
        )
        .unwrap();
        assert_eq!(plan.added().len(), 1);
        assert!(plan.already_present().is_empty());
        let [requested] = plan.requested_sources() else {
            panic!("repeated new aliases must share the first retained declaration");
        };
        assert_eq!(requested.dependency.reference, ".././source");
        assert_eq!(requested.answer_key.as_str(), ".././source");
        assert!(matches!(&requested.dependency.origin,
            SourceOrigin::Argument { index: 0, reference } if reference == ".././source"));
    }

    #[test]
    fn duplicate_declaration_keys_remain_invalid_before_graph_work() {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        let source = root.path().join("source");
        write_layer(&app, "app", json!({}));
        write_layer(
            &source,
            "source",
            json!({"dependencies":["../leaf","../leaf"]}),
        );
        write_layer(&root.path().join("leaf"), "leaf", json!({}));
        let failure = prepare_add(&app, &["../source".into()]).unwrap_err();
        assert!(matches!(&failure.errors[0].error,
        DependencyError::LayerManifest(error)
            if matches!(error.as_ref(), LayerManifestError::Metadata {
                source: layer_manifest::MetadataError::Schema(schema::Error::Association(_)), ..
            })));
        assert_eq!(failure.discoveries.len(), 2);
    }

    #[test]
    fn exhausted_node_budget_preserves_a_later_admitted_return_path_and_blocks_a_new_root() {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        write_layer(&app, "app", json!({}));
        write_layer(
            &root.path().join("b"),
            "b",
            json!({"dependencies":["../app"]}),
        );
        write_layer(
            &root.path().join("c"),
            "c",
            json!({"dependencies":["../d", "../b"]}),
        );
        write_layer(&root.path().join("d"), "d", json!({}));
        write_layer(&root.path().join("e"), "e", json!({}));
        let failure = prepare_add_with_limits(
            &app,
            &["../b".into(), "../c".into(), "../e".into()],
            |path| fs::symlink_metadata(path),
            GraphLimits {
                directories: 3,
                references: 10,
            },
        )
        .unwrap_err();
        assert_eq!(failure.errors.len(), 3);
        for (index, error) in failure.errors.iter().enumerate() {
            assert!(
                matches!(error.origin, SourceOrigin::Argument { index: actual, .. } if actual == index)
            );
        }
        let DependencyError::LocalCycle { chain, .. } = &failure.errors[0].error else {
            panic!("first root admits the destination while proving its cycle");
        };
        assert_eq!(
            chain
                .iter()
                .map(|layer| layer.name.as_str())
                .collect::<Vec<_>>(),
            ["app", "b", "app"]
        );
        let DependencyError::LocalCycle { chain, .. } = &failure.errors[1].error else {
            panic!("C's unresolved D branch must not hide the admitted B-to-app proof");
        };
        assert_eq!(
            chain
                .iter()
                .map(|layer| layer.name.as_str())
                .collect::<Vec<_>>(),
            ["app", "c", "b", "app"]
        );
        assert!(matches!(&failure.errors[2].error,
            DependencyError::LocalCheckIncomplete { edge: None, cause, .. }
            if matches!(cause.as_ref(), DependencyError::GraphBudget { resource: "directory", limit: 3 })));
        // E's direct-cache hit still needs admission. D is not even discovered
        // after its graph admission is refused.
        assert!(
            !failure
                .discoveries
                .iter()
                .any(|discovery| discovery.directory
                    == root.path().join("d").canonicalize().unwrap())
        );
    }

    #[test]
    fn graph_work_limits_charge_roots_cache_hits_replays_and_share_across_sources() {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        let b = root.path().join("b");
        let c = root.path().join("c");
        write_layer(&app, "app", json!({}));
        write_layer(
            &b,
            "b",
            // Distinct declaration-derived keys may resolve to the same local
            // identity. Exact duplicate keys are rejected by strict loading.
            json!({"dependencies":["../c", "opaque@1.0.0", ".././c"]}),
        );
        write_layer(&c, "c", json!({}));
        let run = |sources: &[&str], directories, references| {
            prepare_add_with_limits(
                &app,
                &sources
                    .iter()
                    .map(|value| (*value).to_owned())
                    .collect::<Vec<_>>(),
                |path| fs::symlink_metadata(path),
                GraphLimits {
                    directories,
                    references,
                },
            )
        };
        assert!(run(&["../b"], 2, 3).is_ok()); // exact limits allowed
        for (directories, references, resource) in [
            (1, 3, "directory"),
            (2, 2, "reference"),
            (0, 3, "directory"),
        ] {
            let failure = run(&["../b"], directories, references).unwrap_err();
            assert!(matches!(&failure.errors[0].error,
                DependencyError::LocalCheckIncomplete { cause, .. }
                if matches!(cause.as_ref(), DependencyError::GraphBudget { resource: actual, .. } if *actual == resource)));
        }
        // C was already loaded directly, but still counts when admitted to B's graph.
        assert!(run(&["../c", "../b"], 2, 3).is_ok());
        assert!(run(&["../c", "../b"], 1, 3).is_err());
        let d = root.path().join("d");
        write_layer(&d, "d", json!({"dependencies":["../b"]}));
        // The second root replays B's stored occurrences; cache hits are not free work.
        assert!(run(&["../b", "../d"], 3, 7).is_ok());
        let failure = run(&["../b", "../d"], 3, 6).unwrap_err();
        assert_eq!(failure.errors.len(), 1);
        assert!(matches!(
            failure.errors[0].origin,
            SourceOrigin::Argument { index: 1, .. }
        ));
        // A later already-admitted leaf needs no new charged operation, even
        // after another source exhausted the shared reference allowance.
        let failure = run(&["../b", "../d", "../c"], 3, 3).unwrap_err();
        assert_eq!(failure.errors.len(), 1);
        assert!(matches!(
            failure.errors[0].origin,
            SourceOrigin::Argument { index: 1, .. }
        ));
        // Re-adds incur no graph charge even with zero budgets.
        write_layer(&app, "app", json!({"dependencies":["../b"]}));
        assert!(run(&["../b"], 0, 0).is_ok());
    }

    #[test]
    fn compatibility_checks_cover_current_existing_requested_and_repeat_before_any_staging() {
        for failing in ["current", "existing", "requested", "repeat"] {
            let root = tempfile::tempdir().unwrap();
            let app = root.path().join("app");
            let stored = root.path().join("stored");
            let requested = root.path().join("requested");
            let stored_extra = if matches!(failing, "existing" | "repeat") {
                json!({"hydragen":"=99.0.0"})
            } else {
                json!({})
            };
            let stored_before = write_layer(&stored, "stored", stored_extra);
            let requested_before = write_layer(
                &requested,
                "requested",
                if failing == "requested" {
                    json!({"hydragen":"=99.0.0"})
                } else {
                    json!({})
                },
            );
            let mut extra = json!({"dependencies":["../stored"]});
            if failing == "current" {
                extra["hydragen"] = json!("=99.0.0");
            }
            let app_before = write_layer(&app, "app", extra);
            let sources = if failing == "repeat" {
                vec!["../stored".into()]
            } else {
                vec!["../requested".into()]
            };
            let failure = prepare_add(&app, &sources).unwrap_err();
            assert!(!failure.errors.is_empty());
            assert!(failure.errors.iter().all(|failure| matches!(
                &failure.error,
                DependencyError::LayerManifest(error)
                    if matches!(error.as_ref(), LayerManifestError::Compatibility {
                        source: crate::compatibility::Error::Unsupported { .. }, ..
                    })
            )));
            assert_eq!(
                matches!(failure.errors[0].origin, SourceOrigin::Current),
                failing == "current"
            );
            for (directory, before) in [
                (&app, &app_before),
                (&stored, &stored_before),
                (&requested, &requested_before),
            ] {
                assert_eq!(
                    &fs::read_to_string(directory.join("layer.json")).unwrap(),
                    before
                );
                assert_eq!(fs::read_dir(directory).unwrap().count(), 1);
            }
        }
    }

    #[test]
    fn independent_unsupported_and_incomplete_batch_sources_stay_ordered() {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        write_layer(&app, "app", json!({}));
        for name in ["first", "last"] {
            write_layer(&root.path().join(name), name, json!({"hydragen":"=99.0.0"}));
        }
        write_layer(
            &root.path().join("supported"),
            "supported",
            json!({
                "dependencies":["../absent", "published@1.2.3"],
            }),
        );
        let failure = prepare_add(&app, &["../supported".into()]).unwrap_err();
        assert!(matches!(
            failure.errors[0].error,
            DependencyError::LocalCheckIncomplete { .. }
        ));
        let failure = prepare_add(
            &app,
            &["../first".into(), "../supported".into(), "../last".into()],
        )
        .unwrap_err();
        assert_eq!(failure.errors.len(), 3);
        assert!(matches!(
            failure.errors[0].origin,
            SourceOrigin::Argument { index: 0, .. }
        ));
        assert!(matches!(
            failure.errors[2].origin,
            SourceOrigin::Argument { index: 2, .. }
        ));
        assert_eq!(fs::read_dir(&app).unwrap().count(), 1);
        assert!(!root.path().join("absent").exists());
    }

    #[test]
    fn directory_cache_reuses_success_and_discovery_failure_without_rechecking() {
        let temporary = tempfile::tempdir().unwrap();
        let directory = fs::canonicalize(temporary.path()).unwrap();
        let path = directory.join("layer.yaml");
        fs::write(&path, "name: before\nhydragen: '=0.1.0'\n").unwrap();
        let mut cache = DirectoryCache::default();
        let first = cache.load(&directory).unwrap();
        fs::write(&path, "name: after\nhydragen: '=0.1.0'\n").unwrap();
        let second = cache.load(&directory).unwrap();
        assert!(Arc::ptr_eq(&first, &second));
        assert_eq!(second.source, "name: before\nhydragen: '=0.1.0'\n");
        assert_eq!(cache.discoveries.len(), 1);

        let inaccessible = directory.join("inaccessible");
        cache.insert(
            inaccessible.clone(),
            Err(LayerManifestError::Io {
                action: "inspect layer manifest path",
                path: inaccessible.join("layer.yaml"),
                source: io::ErrorKind::PermissionDenied.into(),
            }),
        );
        let first = cache.load(&inaccessible).unwrap_err();
        let second = cache.load(&inaccessible).unwrap_err();
        let (DependencyError::LayerManifest(first), DependencyError::LayerManifest(second)) =
            (first, second)
        else {
            panic!("expected original inspection failure");
        };
        assert!(Arc::ptr_eq(&first, &second));
        assert!(
            matches!(first.as_ref(), LayerManifestError::Io { source, .. } if source.kind() == io::ErrorKind::PermissionDenied)
        );
        // Earlier observations survive a later directory's inspection failure.
        assert_eq!(cache.discoveries.len(), 1);
    }

    #[test]
    fn search_visits_filesystem_root_and_preserves_inspection_errors() {
        let start = fs::canonicalize(std::env::temp_dir()).unwrap();
        let expected: Vec<_> = start.ancestors().map(Path::to_owned).collect();
        let root = expected.last().unwrap();
        let mut visited = Vec::new();
        let result = search_ancestors(&start, |directory| {
            visited.push(directory.to_owned());
            Ok(LayerManifestDiscovery {
                directory: directory.to_owned(),
                candidates: if directory == root {
                    vec![LayerManifestCandidate {
                        path: directory.join("layer.yaml"),
                        format: LayerManifestFormat::Yaml,
                    }]
                } else {
                    Vec::new()
                },
            })
        })
        .unwrap();
        assert_eq!(visited, expected);
        assert_eq!(&result.directory, root);
        let mut visited = Vec::new();
        let error = search_ancestors(&start, |directory| {
            visited.push(directory.to_owned());
            Err(LayerManifestError::Io {
                action: "inspect layer manifest path",
                path: directory.join("layer.yaml"),
                source: io::ErrorKind::PermissionDenied.into(),
            })
        })
        .unwrap_err();
        assert_eq!(visited, std::slice::from_ref(&start));
        assert!(matches!(error, DependencyError::LayerManifest(_)));
        let mut visited = Vec::new();
        let error = search_ancestors(&start, |directory| {
            visited.push(directory.to_owned());
            Ok(LayerManifestDiscovery {
                directory: directory.to_owned(),
                candidates: Vec::new(),
            })
        })
        .unwrap_err();
        assert_eq!(visited, expected);
        assert!(matches!(error, DependencyError::MissingCurrent { .. }));
    }
}
