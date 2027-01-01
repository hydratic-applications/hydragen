//! Source-independent exact selection and conservative direct-name removal.
//!
//! Plans freeze an observation, not a lock. Only application mutates the selected
//! destination. Selection reads sources only when a request needs a name; after
//! candidate proof, selected local sources may supply optional display names.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::dependencies::{self, DependencyError, SourceOrigin};
use crate::diagnostic_text::display;
use crate::layer_manifest::schema::{self, AnswerKey, AssociationObservation, Reference};
use crate::layer_manifest::{
    self, DecodedLayerManifest, LayerManifestDiscovery, LayerManifestError, MetadataError,
};

/// A declaration selected once, in first-request order. Selection `name` remains
/// absent for exact-selected locals in all-exact batches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovalSelection {
    /// First occurrence, retained for useful single-location attribution.
    pub index: usize,
    /// All identical raw-reference occurrences, in original array order.
    pub indices: Vec<usize>,
    pub reference: String,
    pub answer_key: Option<AnswerKey>,
    pub name: Option<String>,
    /// Optional local name for completion only, never selection or mutation proof.
    pub display_name: Option<String>,
    pub request: SourceOrigin,
}

#[derive(Debug)]
pub struct RemovePlan {
    current: DecodedLayerManifest,
    directory: PathBuf,
    selected: Vec<RemovalSelection>,
    discoveries: Vec<LayerManifestDiscovery>,
    destination: RemovalDestination,
    associations: AssociationObservation,
    answer_deletions: Vec<AnswerKey>,
    retentions: Vec<AnswerRetention>,
    expected: serde_json::Value,
    candidate: String,
    cleanup_limitations: Vec<SelectedCleanupLimitation>,
}

impl RemovePlan {
    pub fn current(&self) -> &DecodedLayerManifest {
        &self.current
    }
    pub fn directory(&self) -> &Path {
        &self.directory
    }
    pub fn selected(&self) -> &[RemovalSelection] {
        &self.selected
    }
    pub fn discoveries(&self) -> &[LayerManifestDiscovery] {
        &self.discoveries
    }
    pub fn destination(&self) -> &RemovalDestination {
        &self.destination
    }
    pub fn associations(&self) -> &AssociationObservation {
        &self.associations
    }
    pub fn answer_deletions(&self) -> &[AnswerKey] {
        &self.answer_deletions
    }
    pub fn retentions(&self) -> &[AnswerRetention] {
        &self.retentions
    }
    pub fn expected_document(&self) -> &serde_json::Value {
        &self.expected
    }
    pub fn candidate(&self) -> &str {
        &self.candidate
    }
    pub fn cleanup_limitations(&self) -> &[SelectedCleanupLimitation] {
        &self.cleanup_limitations
    }
    pub fn state(&self) -> RemovalState {
        RemovalState::Prepared
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemovalDestination {
    Name(String),
    LayerManifest(PathBuf),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemovalState {
    Prepared,
    Replaced,
}

/// Independent of validity findings: cleanup may have been deliberately withheld
/// even when the final document no longer has a key collision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnswerRetentionReason {
    OpaqueContainer,
    UnknownSurvivingDeclarations { indices: Vec<usize> },
    SharedWithSurvivors { indices: Vec<usize> },
    Unmatched,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnswerRetention {
    /// None identifies the complete opaque answers container.
    pub key: Option<String>,
    pub reason: AnswerRetentionReason,
}

/// An existing canonical answer member whose otherwise permitted deletion is
/// withheld solely because surviving declarations have unresolved ownership.
/// Contains original declaration indices, never saved answer payloads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedCleanupLimitation {
    /// Canonical schema-derived key of an existing answers-object member.
    pub key: AnswerKey,
    /// Every proven owner, all selected, in original zero-based declaration order.
    pub selected_owner_indices: Vec<usize>,
    /// Unclassified surviving declarations, in original zero-based array order.
    pub unknown_survivor_indices: Vec<usize>,
}

impl SelectedCleanupLimitation {
    pub fn location(&self) -> String {
        format!(
            "/answers/{}",
            self.key.as_str().replace('~', "~0").replace('/', "~1")
        )
    }
}

impl AnswerRetention {
    pub fn location(&self) -> String {
        self.key.as_ref().map_or_else(
            || "/answers".into(),
            |key| format!("/answers/{}", key.replace('~', "~0").replace('/', "~1")),
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovalMatch {
    pub index: usize,
    pub reference: String,
    pub name: String,
}

#[derive(Debug)]
pub enum RemovalError {
    /// Current-layer or bundled-schema prerequisites, before speculative selection.
    Prerequisite(DependencyError),
    /// CLI parsing prevents this; direct library callers must also select something.
    EmptyRequests,
    Unknown,
    Uninterpretable {
        path: PathBuf,
        container: RemovalContainer,
    },
    UnclassifiedDeclaration {
        index: usize,
    },
    Candidate(layer_manifest::edit::EditError),
    Ambiguous {
        matches: Vec<RemovalMatch>,
    },
    /// Attributed to an existing declaration, not guessed to be a non-match.
    UnavailableIdentity {
        cause: DependencyError,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemovalContainer {
    Root,
    Dependencies,
}

#[derive(Debug)]
pub struct RemovalFailure {
    pub origin: SourceOrigin,
    pub error: RemovalError,
}

#[derive(Debug)]
pub struct RemoveFailure {
    pub directory: Option<PathBuf>,
    pub discoveries: Vec<LayerManifestDiscovery>,
    pub errors: Vec<RemovalFailure>,
}

impl fmt::Display for RemovalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Prerequisite(error) => error.fmt(f),
            Self::EmptyRequests => f.write_str("Removal requires at least one layer."),
            Self::Unknown => {
                f.write_str("No direct dependency matches this name or exact stored reference.")
            }
            Self::Uninterpretable { path, container } => write!(
                f,
                "Cannot interpret {} in layer manifest '{}' for removal.",
                match container {
                    RemovalContainer::Root => "the object root",
                    RemovalContainer::Dependencies => "the dependencies array",
                },
                display(path.display())
            ),
            Self::UnclassifiedDeclaration { index } => write!(
                f,
                "Cannot establish the identity of /dependencies/{index}. Select exact stored references instead."
            ),
            Self::Candidate(error) => error.fmt(f),
            Self::Ambiguous { matches } => {
                f.write_str("The name matches multiple direct declarations: ")?;
                for (i, entry) in matches.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "'{}'", display(&entry.reference))?;
                }
                f.write_str(". Select an exact stored reference instead.")
            }
            Self::UnavailableIdentity { cause } => write!(
                f,
                "Cannot establish a direct dependency's identity: {cause} Select exact stored references for source-independent removal."
            ),
        }
    }
}

impl std::error::Error for RemovalError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Prerequisite(error) | Self::UnavailableIdentity { cause: error } => Some(error),
            Self::Candidate(error) => Some(error),
            _ => None,
        }
    }
}

impl fmt::Display for RemoveFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Removal verification failed ({} error(s)).",
            self.errors.len()
        )
    }
}
impl std::error::Error for RemoveFailure {}

fn is_setup(error: &DependencyError) -> bool {
    matches!(error, DependencyError::Schema(schema::Error::Setup { .. }))
        || matches!(error, DependencyError::LayerManifest(error)
        if matches!(error.as_ref(), LayerManifestError::Metadata {
            source: MetadataError::Schema(schema::Error::Setup { .. }), ..
        } | LayerManifestError::Compatibility {
            source: crate::compatibility::Error::Schema(schema::Error::Setup { .. }), ..
        }))
}

#[derive(Default)]
struct IdentityCache {
    layers: HashMap<PathBuf, Result<String, Arc<LayerManifestError>>>,
}

impl IdentityCache {
    fn observe(
        &mut self,
        base: &Path,
        reference: &str,
        discoveries: &mut Vec<LayerManifestDiscovery>,
        current: &DecodedLayerManifest,
    ) -> Result<String, DependencyError> {
        let path = dependencies::local_path(base, reference)?;
        let directory = dependencies::directory_identity(&path)?;
        let result = self.layers.entry(directory.clone()).or_insert_with(|| {
            let discovery = layer_manifest::discover(&directory).map_err(Arc::new)?;
            // A source can be the destination itself. Keep one warning observation
            // per directory without reserving the current layer's declared name.
            if !discoveries.iter().any(|entry| entry.directory == directory) {
                discoveries.push(discovery.clone());
            }
            let observed = if discovery
                .selected()
                .is_some_and(|entry| entry.path == current.path)
            {
                current.clone()
            } else {
                layer_manifest::observe(&discovery).map_err(Arc::new)?
            };
            layer_manifest::check_observed_compatibility(&observed).map_err(Arc::new)?;
            projected_name(&observed).map_err(Arc::new)
        });
        result
            .as_ref()
            .cloned()
            .map_err(|error| DependencyError::LayerManifest(Arc::clone(error)))
    }
}

fn projected_name(observed: &DecodedLayerManifest) -> Result<String, LayerManifestError> {
    let name = (|| {
        let object = observed
            .document
            .as_object()
            .ok_or(MetadataError::NotObject)?;
        let value = object
            .get("name")
            .ok_or(MetadataError::MissingField { field: "name" })?;
        schema::validate_value("name", value).map_err(MetadataError::from)?;
        value
            .as_str()
            .map(str::to_owned)
            .ok_or(MetadataError::NotString { field: "name" })
    })();
    name.map_err(|source| LayerManifestError::Metadata {
        path: observed.path.clone(),
        source,
    })
}

/// Verify all selections before preparing or writing anything. Exact matches are
/// computed for the entire batch before any dependency path is interpreted.
pub fn prepare_remove(invocation: &Path, requests: &[String]) -> Result<RemovePlan, RemoveFailure> {
    let mut cache = IdentityCache::default();
    let mut plan = prepare_with(
        invocation,
        requests,
        |base, reference, discoveries, current| {
            cache.observe(base, reference, discoveries, current)
        },
    )?;
    enrich_display_names(&mut plan, &mut cache);
    Ok(plan)
}

fn enrich_display_names(plan: &mut RemovePlan, cache: &mut IdentityCache) {
    for entry in &mut plan.selected {
        if !matches!(
            schema::classify_reference(&entry.reference),
            Ok(Reference::Local(_))
        ) {
            continue;
        }
        entry.display_name = entry.name.clone().or_else(|| {
            // Display-only observations must not join the operation's warnings.
            cache
                .observe(
                    &plan.directory,
                    &entry.reference,
                    &mut Vec::new(),
                    &plan.current,
                )
                .ok()
        });
    }
}

fn prepare_with(
    invocation: &Path,
    requests: &[String],
    mut identity: impl FnMut(
        &Path,
        &str,
        &mut Vec<LayerManifestDiscovery>,
        &DecodedLayerManifest,
    ) -> Result<String, DependencyError>,
) -> Result<RemovePlan, RemoveFailure> {
    let prerequisite = |directory, discoveries, origin, error| RemoveFailure {
        directory,
        discoveries,
        errors: vec![RemovalFailure {
            origin,
            error: RemovalError::Prerequisite(error),
        }],
    };
    crate::compatibility::ensure_ready().map_err(|source| {
        prerequisite(
            None,
            Vec::new(),
            SourceOrigin::Current,
            DependencyError::Schema(source),
        )
    })?;
    let discovery = dependencies::discover_current(invocation)
        .map_err(|error| prerequisite(None, Vec::new(), SourceOrigin::Current, error))?;
    let directory = discovery.directory.clone();
    let path = &discovery
        .selected()
        .expect("occupied current directory")
        .path;
    let mut discoveries = vec![discovery.clone()];
    let current = (|| {
        let metadata = fs::symlink_metadata(path).map_err(|source| DependencyError::Io {
            action: "inspect current layer manifest",
            path: path.clone(),
            source,
        })?;
        if metadata.file_type().is_symlink() {
            return Err(DependencyError::CurrentSymlink { path: path.clone() });
        }
        let current = layer_manifest::observe(&discovery)
            .map_err(|error| DependencyError::LayerManifest(Arc::new(error)))?;
        layer_manifest::check_observed_compatibility(&current)
            .map_err(|error| DependencyError::LayerManifest(Arc::new(error)))?;
        Ok(current)
    })()
    .map_err(|error| {
        prerequisite(
            Some(directory.clone()),
            discoveries.clone(),
            SourceOrigin::Current,
            error,
        )
    })?;
    if requests.is_empty() {
        return Err(RemoveFailure {
            directory: Some(directory),
            discoveries,
            errors: vec![RemovalFailure {
                origin: SourceOrigin::Current,
                error: RemovalError::EmptyRequests,
            }],
        });
    }
    let uninterpretable = |container| RemoveFailure {
        directory: Some(directory.clone()),
        discoveries: discoveries.clone(),
        errors: vec![RemovalFailure {
            origin: SourceOrigin::Current,
            error: RemovalError::Uninterpretable {
                path: current.path.clone(),
                container,
            },
        }],
    };
    let object = current
        .document
        .as_object()
        .ok_or_else(|| uninterpretable(RemovalContainer::Root))?;
    let references = match object.get("dependencies") {
        None => &[][..],
        Some(value) => value
            .as_array()
            .map(Vec::as_slice)
            .ok_or_else(|| uninterpretable(RemovalContainer::Dependencies))?,
    };
    let associations = schema::observe_associations(&current.document).map_err(|error| {
        prerequisite(
            Some(directory.clone()),
            discoveries.clone(),
            SourceOrigin::Current,
            DependencyError::Schema(error),
        )
    })?;
    let destination = match projected_name(&current) {
        Ok(name) => RemovalDestination::Name(name),
        Err(
            error @ LayerManifestError::Metadata {
                source: MetadataError::Schema(schema::Error::Setup { .. }),
                ..
            },
        ) => {
            return Err(prerequisite(
                Some(directory),
                discoveries,
                SourceOrigin::Current,
                DependencyError::LayerManifest(Arc::new(error)),
            ));
        }
        Err(_) => RemovalDestination::LayerManifest(current.path.clone()),
    };
    let exact: Vec<Option<usize>> = requests
        .iter()
        .map(|request| {
            references
                .iter()
                .position(|reference| reference.as_str() == Some(request.as_str()))
        })
        .collect();
    let needs_names = exact.iter().any(Option::is_none);
    let mut names = vec![None; references.len()];
    let mut errors = Vec::new();
    for (index, value) in references.iter().enumerate() {
        let Some(reference) = value.as_str() else {
            if needs_names {
                errors.push(RemovalFailure {
                    origin: SourceOrigin::Current,
                    error: RemovalError::UnclassifiedDeclaration { index },
                });
            }
            continue;
        };
        let origin = SourceOrigin::Existing {
            index,
            reference: reference.into(),
        };
        let classified = match schema::classify_reference(reference) {
            Ok(classified) => classified,
            Err(schema::Error::Content(_)) => {
                if needs_names {
                    errors.push(RemovalFailure {
                        origin,
                        error: RemovalError::UnclassifiedDeclaration { index },
                    });
                }
                continue;
            }
            Err(error) => {
                return Err(prerequisite(
                    Some(directory),
                    discoveries,
                    origin,
                    DependencyError::Schema(error),
                ));
            }
        };
        match classified {
            Reference::Published { name, .. } => names[index] = Some(name.into()),
            Reference::Local(_) if needs_names => {
                match identity(&directory, reference, &mut discoveries, &current) {
                    Ok(name) => names[index] = Some(name),
                    Err(error) if is_setup(&error) => {
                        return Err(prerequisite(Some(directory), discoveries, origin, error));
                    }
                    Err(cause) => errors.push(RemovalFailure {
                        origin,
                        error: RemovalError::UnavailableIdentity { cause },
                    }),
                }
            }
            Reference::Local(_) => {}
        }
    }
    // Any unavailable identity blocks ALL name resolution, including published
    // requests and names of entries also selected by exact reference.
    if !errors.is_empty() {
        return Err(RemoveFailure {
            directory: Some(directory),
            discoveries,
            errors,
        });
    }
    let mut selected = Vec::new();
    let mut seen = HashSet::new();
    for (request_index, (request, exact_index)) in requests.iter().zip(exact).enumerate() {
        let origin = SourceOrigin::Argument {
            index: request_index,
            reference: request.clone(),
        };
        let index = if let Some(index) = exact_index {
            index
        } else {
            let mut matched_references = HashSet::new();
            let matches: Vec<_> = names
                .iter()
                .enumerate()
                .filter(|(_, name)| name.as_deref() == Some(request.as_str()))
                .filter(|(index, _)| matched_references.insert(references[*index].as_str()))
                .map(|(index, name)| RemovalMatch {
                    index,
                    reference: references[index].as_str().expect("known name").into(),
                    name: name.clone().expect("matching name"),
                })
                .collect();
            match matches.as_slice() {
                [entry] => entry.index,
                [] => {
                    errors.push(RemovalFailure {
                        origin,
                        error: RemovalError::Unknown,
                    });
                    continue;
                }
                _ => {
                    errors.push(RemovalFailure {
                        origin,
                        error: RemovalError::Ambiguous { matches },
                    });
                    continue;
                }
            }
        };
        let reference = references[index].as_str().expect("selected string");
        if seen.insert(reference) {
            selected.push(RemovalSelection {
                index,
                indices: references
                    .iter()
                    .enumerate()
                    .filter(|(_, value)| value.as_str() == Some(reference))
                    .map(|(index, _)| index)
                    .collect(),
                reference: reference.into(),
                answer_key: associations.occurrences[index].key.clone(),
                name: names[index].clone(),
                display_name: None,
                request: origin,
            });
        }
    }
    if !errors.is_empty() {
        return Err(RemoveFailure {
            directory: Some(directory),
            discoveries,
            errors,
        });
    }
    let selected_indices: HashSet<_> = selected
        .iter()
        .flat_map(|entry| entry.indices.iter().copied())
        .collect();
    let (answer_deletions, retentions) =
        plan_answers(&current.document, &associations, &selected_indices);
    let cleanup_limitations =
        selected_cleanup_limitations(&current.document, &associations, &selected_indices);
    let mut plan = RemovePlan {
        current,
        directory,
        selected,
        discoveries,
        destination,
        associations,
        answer_deletions,
        retentions,
        expected: serde_json::Value::Null,
        candidate: String::new(),
        cleanup_limitations,
    };
    plan.expected = expected_document(&plan).map_err(|error| candidate_failure(&plan, error))?;
    plan.candidate = layer_manifest::edit::remove_dependencies(&plan)
        .map_err(|error| candidate_failure(&plan, error))?;
    Ok(plan)
}

fn selected_cleanup_limitations(
    document: &serde_json::Value,
    associations: &AssociationObservation,
    selected: &HashSet<usize>,
) -> Vec<SelectedCleanupLimitation> {
    let Some(groups) = document
        .get("answers")
        .and_then(serde_json::Value::as_object)
    else {
        return Vec::new();
    };
    let unknown_survivor_indices: Vec<_> = associations
        .occurrences
        .iter()
        .filter(|entry| entry.key.is_none() && !selected.contains(&entry.index))
        .map(|entry| entry.index)
        .collect();
    if unknown_survivor_indices.is_empty() {
        return Vec::new();
    }
    groups
        .keys()
        .filter_map(|key| {
            let (canonical, owners) = associations.owners.get_key_value(key.as_str())?;
            if owners.is_empty() || owners.iter().any(|owner| !selected.contains(&owner.index)) {
                return None;
            }
            Some(SelectedCleanupLimitation {
                key: canonical.clone(),
                selected_owner_indices: owners.iter().map(|owner| owner.index).collect(),
                unknown_survivor_indices: unknown_survivor_indices.clone(),
            })
        })
        .collect()
}

fn candidate_failure(plan: &RemovePlan, error: layer_manifest::edit::EditError) -> RemoveFailure {
    RemoveFailure {
        directory: Some(plan.directory.clone()),
        discoveries: plan.discoveries.clone(),
        errors: vec![RemovalFailure {
            origin: SourceOrigin::Current,
            error: RemovalError::Candidate(error),
        }],
    }
}

fn plan_answers(
    document: &serde_json::Value,
    associations: &AssociationObservation,
    selected: &HashSet<usize>,
) -> (Vec<AnswerKey>, Vec<AnswerRetention>) {
    let mut deletions = Vec::new();
    let mut retentions = Vec::new();
    let Some(answers) = document.get("answers") else {
        return (deletions, retentions);
    };
    let Some(groups) = answers.as_object() else {
        retentions.push(AnswerRetention {
            key: None,
            reason: AnswerRetentionReason::OpaqueContainer,
        });
        return (deletions, retentions);
    };
    let unknown_survivors: Vec<_> = associations
        .occurrences
        .iter()
        .filter(|entry| entry.key.is_none() && !selected.contains(&entry.index))
        .map(|entry| entry.index)
        .collect();
    let cleanup_uncertain = !unknown_survivors.is_empty();
    if cleanup_uncertain {
        retentions.push(AnswerRetention {
            key: None,
            reason: AnswerRetentionReason::UnknownSurvivingDeclarations {
                indices: unknown_survivors,
            },
        });
    }
    for key in groups.keys() {
        match associations.owners.get_key_value(key.as_str()) {
            None if !cleanup_uncertain => retentions.push(AnswerRetention {
                key: Some(key.clone()),
                reason: AnswerRetentionReason::Unmatched,
            }),
            None => {}
            Some((canonical, owners)) => {
                let any_selected = owners.iter().any(|owner| selected.contains(&owner.index));
                let survivors: Vec<_> = owners
                    .iter()
                    .filter(|owner| !selected.contains(&owner.index))
                    .map(|owner| owner.index)
                    .collect();
                if any_selected && survivors.is_empty() && !cleanup_uncertain {
                    deletions.push(canonical.clone());
                } else if any_selected && !survivors.is_empty() {
                    retentions.push(AnswerRetention {
                        key: Some(key.clone()),
                        reason: AnswerRetentionReason::SharedWithSurvivors { indices: survivors },
                    });
                }
            }
        }
    }
    (deletions, retentions)
}

/// Re-prove the frozen mutation against the immutable original, not by resolving
/// requests against a candidate in which selected declarations no longer exist.
pub(crate) fn expected_document(
    plan: &RemovePlan,
) -> Result<serde_json::Value, layer_manifest::edit::EditError> {
    layer_manifest::check_observed_compatibility(&plan.current).map_err(|source| {
        layer_manifest::edit::EditError::InvalidCandidate {
            path: plan.current.path.clone(),
            format: plan.current.format,
            source,
        }
    })?;
    let refusal = || layer_manifest::edit::EditError::UnintendedChange {
        path: plan.current.path.clone(),
        format: plan.current.format,
        reason: "Frozen removal plan does not match its original observation.".into(),
    };
    let original = plan.current.document.as_object().ok_or_else(refusal)?;
    let original_dependencies = original
        .get("dependencies")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(refusal)?;
    let mut indices = HashSet::new();
    let mut references = HashSet::new();
    for entry in &plan.selected {
        if !references.insert(&entry.reference)
            || entry.indices.is_empty()
            || entry.index != entry.indices[0]
        {
            return Err(refusal());
        }
        let all: Vec<_> = original_dependencies
            .iter()
            .enumerate()
            .filter(|(_, value)| value.as_str() == Some(entry.reference.as_str()))
            .map(|(index, _)| index)
            .collect();
        if all != entry.indices {
            return Err(refusal());
        }
        if entry.answer_key != plan.associations.occurrences[entry.index].key {
            return Err(refusal());
        }
        indices.extend(entry.indices.iter().copied());
    }
    if indices.is_empty() {
        return Err(refusal());
    }
    let associations = schema::observe_associations(&plan.current.document).map_err(|source| {
        layer_manifest::edit::EditError::InvalidCandidate {
            path: plan.current.path.clone(),
            format: plan.current.format,
            source: LayerManifestError::Metadata {
                path: plan.current.path.clone(),
                source: source.into(),
            },
        }
    })?;
    if associations != plan.associations {
        return Err(refusal());
    }
    let (deletions, retentions) = plan_answers(&plan.current.document, &associations, &indices);
    if deletions != plan.answer_deletions
        || retentions != plan.retentions
        || selected_cleanup_limitations(&plan.current.document, &associations, &indices)
            != plan.cleanup_limitations
    {
        return Err(refusal());
    }
    let mut expected = plan.current.document.clone();
    let object = expected.as_object_mut().expect("proven object");
    let dependencies = object
        .get_mut("dependencies")
        .and_then(serde_json::Value::as_array_mut)
        .expect("proven array");
    let mut index = 0;
    dependencies.retain(|_| {
        let keep = !indices.contains(&index);
        index += 1;
        keep
    });
    if dependencies.is_empty() {
        object.remove("dependencies");
    }
    if let Some(groups) = object
        .get_mut("answers")
        .and_then(serde_json::Value::as_object_mut)
    {
        for key in &deletions {
            groups.remove(key.as_str());
        }
        if !deletions.is_empty() && groups.is_empty() {
            object.remove("answers");
        }
    }
    Ok(expected)
}

#[derive(Debug)]
pub enum RemoveApplicationError {
    Preparation(Box<layer_manifest::edit::EditError>),
    Replacement(crate::replacement::ReplaceLayerManifestError),
}

impl fmt::Display for RemoveApplicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Preparation(error) => error.fmt(f),
            Self::Replacement(error) => error.fmt(f),
        }
    }
}
impl std::error::Error for RemoveApplicationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Preparation(error) => Some(error.as_ref()),
            Self::Replacement(error) => Some(error),
        }
    }
}

/// Successful return means replacement completed. Subsequent reporting failures
/// must retain that updated state; no reporting or fallible callback happens here.
pub fn apply_remove(plan: &RemovePlan) -> Result<RemovalOutcome<'_>, RemoveApplicationError> {
    apply_remove_with(plan, layer_manifest::edit::remove_dependencies)
}

// Keep the actual preparation-to-replacement boundary in one implementation.
// The private seam permits preparation faults without replacing the writer.
fn apply_remove_with(
    plan: &RemovePlan,
    prepare: impl FnOnce(&RemovePlan) -> Result<String, layer_manifest::edit::EditError>,
) -> Result<RemovalOutcome<'_>, RemoveApplicationError> {
    let candidate =
        prepare(plan).map_err(|error| RemoveApplicationError::Preparation(Box::new(error)))?;
    crate::replacement::replace_layer_manifest(&plan.current.path, candidate.as_bytes())
        .map_err(RemoveApplicationError::Replacement)?;
    Ok(RemovalOutcome { plan })
}

/// Constructed only after successful atomic replacement. Reporting must use this
/// token, not the prepared plan, for claims that removal completed.
#[derive(Debug)]
pub struct RemovalOutcome<'a> {
    plan: &'a RemovePlan,
}

impl<'a> RemovalOutcome<'a> {
    pub fn plan(&self) -> &'a RemovePlan {
        self.plan
    }
    pub fn state(&self) -> RemovalState {
        RemovalState::Replaced
    }
}

#[cfg(test)]
#[path = "../tests/support/removal_core_tests.rs"]
mod core_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn boxed_preparation_preserves_concrete_error_source_identity() {
        use std::error::Error;

        let source = Box::new(layer_manifest::edit::EditError::InvalidCandidate {
            path: "layer.json".into(),
            format: layer_manifest::LayerManifestFormat::Json,
            source: LayerManifestError::Missing {
                directory: "missing".into(),
            },
        });
        let pointer = source.as_ref() as *const layer_manifest::edit::EditError;
        let expected = source.to_string();
        let error = RemoveApplicationError::Preparation(source);
        assert_eq!(error.to_string(), expected);
        let concrete = error
            .source()
            .unwrap()
            .downcast_ref::<layer_manifest::edit::EditError>()
            .expect("preparation exposes EditError, not its Box");
        assert!(std::ptr::eq(concrete, pointer));
        assert!(concrete.source().unwrap().is::<LayerManifestError>());
    }

    fn requests(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).into()).collect()
    }

    #[test]
    fn all_exact_batch_never_enters_dependency_path_or_identity_seam() {
        let root = tempfile::tempdir().unwrap();
        fs::write(
            root.path().join("layer.json"),
            json!({
                "name": "app",
                "hydragen": concat!("=", env!("CARGO_PKG_VERSION")),
                "dependencies": ["../missing", "./invalid", r"C:\foreign", "@team/ui@1.2.3"],
                "answers": {"../missing": {"legacy": null}}
            })
            .to_string(),
        )
        .unwrap();
        let plan = prepare_with(
            root.path(),
            &requests(&["../missing", r"C:\foreign", "../missing", "@team/ui@1.2.3"]),
            |_, _, _, _| panic!("no path interpretation/canonicalization/discovery/read"),
        )
        .unwrap();
        assert_eq!(
            plan.selected()
                .iter()
                .map(|entry| entry.index)
                .collect::<Vec<_>>(),
            [0, 2, 3]
        );
        assert_eq!(plan.discoveries().len(), 1);
        assert!(plan.selected()[0].name.is_none());
        assert_eq!(plan.selected()[2].name.as_deref(), Some("@team/ui"));
        assert_eq!(
            plan.selected()[2].answer_key.as_ref().unwrap().as_str(),
            "@team/ui"
        );
    }

    #[test]
    fn completion_reuses_selection_names_without_a_second_source_read() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        fs::create_dir(&source).unwrap();
        let source_path = source.join("layer.json");
        fs::write(&source_path, r#"{"name":"rules","hydragen":"=0.0.1"}"#).unwrap();
        fs::write(
            root.path().join("layer.json"),
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["./source"]}"#,
        )
        .unwrap();
        let mut cache = IdentityCache::default();
        let mut reads = 0;
        let mut plan = prepare_with(
            root.path(),
            &requests(&["rules"]),
            |base, reference, discoveries, current| {
                reads += 1;
                cache.observe(base, reference, discoveries, current)
            },
        )
        .unwrap();
        assert_eq!(reads, 1);
        let selected = plan.selected.clone();
        let candidate = plan.candidate.clone();
        let expected = plan.expected.clone();
        let discoveries = plan.discoveries.len();
        fs::remove_file(source_path).unwrap();
        // An empty cache makes accidental repeated projection lose the name.
        enrich_display_names(&mut plan, &mut IdentityCache::default());
        assert_eq!(plan.selected[0].display_name.as_deref(), Some("rules"));
        let mut without_display = plan.selected.clone();
        without_display[0].display_name = None;
        assert_eq!(without_display, selected);
        assert_eq!(plan.candidate, candidate);
        assert_eq!(expected_document(&plan).unwrap(), expected);
        assert_eq!(plan.discoveries.len(), discoveries);
    }

    #[test]
    fn completion_reuses_cached_identity_for_exact_selection_and_ignores_display_in_proof() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        fs::create_dir(&source).unwrap();
        let source_path = source.join("layer.json");
        fs::write(&source_path, r#"{"name":"rules","hydragen":"=0.0.1"}"#).unwrap();
        fs::write(
            root.path().join("layer.json"),
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["./source"]}"#,
        )
        .unwrap();
        let mut plan = prepare_with(root.path(), &requests(&["./source"]), |_, _, _, _| {
            panic!("exact selection does not need identity")
        })
        .unwrap();
        let mut cache = IdentityCache::default();
        cache
            .observe(root.path(), "./source", &mut Vec::new(), &plan.current)
            .unwrap();
        fs::remove_file(source_path).unwrap();
        enrich_display_names(&mut plan, &mut cache);
        assert!(plan.selected[0].name.is_none());
        assert_eq!(plan.selected[0].display_name.as_deref(), Some("rules"));
        let expected = plan.expected.clone();
        plan.selected[0].display_name = Some("different-display-only-name".into());
        assert_eq!(expected_document(&plan).unwrap(), expected);
        assert_eq!(
            layer_manifest::edit::remove_dependencies(&plan).unwrap(),
            plan.candidate
        );
        apply_remove(&plan).unwrap();
    }

    #[test]
    fn every_declaration_is_observed_before_any_name_selection_including_exact_entries() {
        let root = tempfile::tempdir().unwrap();
        fs::write(
            root.path().join("layer.json"),
            json!({
                "name": "app", "hydragen": concat!("=", env!("CARGO_PKG_VERSION")),
                "dependencies": ["./first", "./second", "pub@1.0.0"]
            })
            .to_string(),
        )
        .unwrap();
        let mut visited = Vec::new();
        let failure = prepare_with(
            root.path(),
            &requests(&["./first", "pub", "shared"]),
            |_, reference, _, _| {
                visited.push(reference.to_owned());
                if reference == "./first" {
                    Err(DependencyError::NotDirectory {
                        path: "first".into(),
                    })
                } else {
                    Ok("shared".into())
                }
            },
        )
        .unwrap_err();
        assert_eq!(visited, ["./first", "./second"]);
        assert_eq!(failure.errors.len(), 1);
        assert!(matches!(
            failure.errors[0].origin,
            SourceOrigin::Existing { index: 0, .. }
        ));
        assert!(matches!(
            failure.errors[0].error,
            RemovalError::UnavailableIdentity { .. }
        ));
    }

    #[test]
    fn schema_setup_is_not_reported_as_unavailable_source_or_unknown_name() {
        let root = tempfile::tempdir().unwrap();
        fs::write(
            root.path().join("layer.json"),
            r#"{"name":"app","hydragen":"=0.0.1","dependencies":["./source"]}"#,
        )
        .unwrap();
        let failure = prepare_with(root.path(), &requests(&["name"]), |_, _, _, _| {
            Err(DependencyError::LayerManifest(Arc::new(
                LayerManifestError::Metadata {
                    path: "source/layer.json".into(),
                    source: MetadataError::Schema(schema::Error::Setup {
                        message: "injected".into(),
                        detail: None,
                    }),
                },
            )))
        })
        .unwrap_err();
        assert!(matches!(
            failure.errors[0].error,
            RemovalError::Prerequisite(_)
        ));
        assert_eq!(failure.discoveries.len(), 1);
    }

    #[test]
    fn unrepresentable_candidate_is_refused_before_staging_or_replacement() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("layer.toml");
        let original = "name = 'app'\nhydragen = '=0.0.1'\ndependencies = ['./missing']\n";
        fs::write(&path, original).unwrap();
        let mut plan = prepare_remove(root.path(), &requests(&["./missing"])).unwrap();
        // Simulate an unrepresentable intended value at the preparation boundary.
        // Such a JSON null cannot originate from ordinary TOML loading.
        plan.current.document["extra"] = serde_json::Value::Null;
        let error = apply_remove(&plan).unwrap_err();
        assert!(matches!(error, RemoveApplicationError::Preparation(_)));
        assert_eq!(fs::read_to_string(path).unwrap(), original);
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }

    #[test]
    fn unavailable_identities_retain_independent_source_order_and_actual_causes() {
        let root = tempfile::tempdir().unwrap();
        fs::write(
            root.path().join("layer.json"),
            json!({
                "name":"app", "hydragen":concat!("=", env!("CARGO_PKG_VERSION")), "dependencies":["./a","./b"]
            })
            .to_string(),
        )
        .unwrap();
        let failure = prepare_with(
            root.path(),
            &requests(&["unknown"]),
            |base, reference, _, _| {
                Err(DependencyError::Io {
                    action: "read source identity",
                    path: base.join(reference),
                    source: std::io::Error::new(
                        std::io::ErrorKind::PermissionDenied,
                        reference.to_owned(),
                    ),
                })
            },
        )
        .unwrap_err();
        assert_eq!(failure.errors.len(), 2);
        for (index, entry) in failure.errors.iter().enumerate() {
            assert!(
                matches!(entry.origin, SourceOrigin::Existing { index: actual, .. } if actual == index)
            );
            assert!(matches!(&entry.error, RemovalError::UnavailableIdentity {
                cause: DependencyError::Io { source, .. }
            } if source.kind() == std::io::ErrorKind::PermissionDenied));
        }
    }
}
