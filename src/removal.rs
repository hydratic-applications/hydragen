//! Source-independent exact selection and conservative direct-name removal.
//!
//! Plans freeze an observation, not a lock. Only application mutates the selected
//! destination; sources are read solely when at least one request needs a name.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::dependencies::{self, DependencyError, SourceOrigin};
use crate::diagnostic_text::display;
use crate::layer_manifest::schema::{self, AnswerKey, Reference};
use crate::layer_manifest::{
    self, LayerIdentity, LayerManifestDiscovery, LayerManifestError, LoadedLayerManifest,
    MetadataError,
};

/// A declaration selected once, in first-request order. No display-only lookups
/// are performed: `name` is absent for exact-selected locals in all-exact batches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovalSelection {
    pub index: usize,
    pub reference: String,
    pub answer_key: AnswerKey,
    pub name: Option<String>,
    pub request: SourceOrigin,
}

#[derive(Debug)]
pub struct RemovePlan {
    current: LoadedLayerManifest,
    directory: PathBuf,
    selected: Vec<RemovalSelection>,
    discoveries: Vec<LayerManifestDiscovery>,
}

impl RemovePlan {
    pub fn current(&self) -> &LoadedLayerManifest {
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
    Ambiguous {
        matches: Vec<RemovalMatch>,
    },
    /// Attributed to an existing declaration, not guessed to be a non-match.
    UnavailableIdentity {
        cause: DependencyError,
    },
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
        }))
}

#[derive(Default)]
struct IdentityCache {
    layers: HashMap<PathBuf, Result<LayerIdentity, Arc<LayerManifestError>>>,
}

impl IdentityCache {
    fn observe(
        &mut self,
        base: &Path,
        reference: &str,
        discoveries: &mut Vec<LayerManifestDiscovery>,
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
            layer_manifest::load_identity(&discovery).map_err(Arc::new)
        });
        result
            .as_ref()
            .map(|identity| identity.name.clone())
            .map_err(|error| DependencyError::LayerManifest(Arc::clone(error)))
    }
}

/// Verify all selections before preparing or writing anything. Exact matches are
/// computed for the entire batch before any dependency path is interpreted.
pub fn prepare_remove(invocation: &Path, requests: &[String]) -> Result<RemovePlan, RemoveFailure> {
    let mut cache = IdentityCache::default();
    prepare_with(invocation, requests, |base, reference, discoveries| {
        cache.observe(base, reference, discoveries)
    })
}

fn prepare_with(
    invocation: &Path,
    requests: &[String],
    mut identity: impl FnMut(
        &Path,
        &str,
        &mut Vec<LayerManifestDiscovery>,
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
        discovery
            .load()
            .map_err(|error| DependencyError::LayerManifest(Arc::new(error)))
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
    let references: Vec<&str> = current.document["dependencies"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|value| value.as_str().expect("validated reference"))
        .collect();
    let exact: Vec<Option<usize>> = requests
        .iter()
        .map(|request| {
            references
                .iter()
                .position(|reference| *reference == request)
        })
        .collect();
    let needs_names = exact.iter().any(Option::is_none);
    let mut names = vec![None; references.len()];
    let mut errors = Vec::new();
    let mut keys = Vec::with_capacity(references.len());
    for (index, reference) in references.iter().enumerate() {
        let origin = SourceOrigin::Existing {
            index,
            reference: (*reference).into(),
        };
        let key = AnswerKey::from_reference(reference).map_err(|error| {
            prerequisite(
                Some(directory.clone()),
                discoveries.clone(),
                origin.clone(),
                DependencyError::Schema(error),
            )
        })?;
        keys.push(key);
        let classified = schema::classify_reference(reference).map_err(|error| {
            prerequisite(
                Some(directory.clone()),
                discoveries.clone(),
                origin.clone(),
                DependencyError::Schema(error),
            )
        })?;
        match classified {
            Reference::Published { name, .. } => names[index] = Some(name.into()),
            Reference::Local(_) if needs_names => {
                match identity(&directory, reference, &mut discoveries) {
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
            let matches: Vec<_> = names
                .iter()
                .enumerate()
                .filter(|(_, name)| name.as_deref() == Some(request.as_str()))
                .map(|(index, name)| RemovalMatch {
                    index,
                    reference: references[index].into(),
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
        if seen.insert(index) {
            selected.push(RemovalSelection {
                index,
                reference: references[index].into(),
                answer_key: keys[index].clone(),
                name: names[index].clone(),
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
    Ok(RemovePlan {
        current,
        directory,
        selected,
        discoveries,
    })
}

#[derive(Debug)]
pub enum RemoveApplicationError {
    Preparation(layer_manifest::edit::EditError),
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
            Self::Preparation(error) => Some(error),
            Self::Replacement(error) => Some(error),
        }
    }
}

/// Successful return means replacement completed. Subsequent reporting failures
/// must retain that updated state; no reporting or fallible callback happens here.
pub fn apply_remove(plan: &RemovePlan) -> Result<(), RemoveApplicationError> {
    let candidate = layer_manifest::edit::remove_dependencies(plan)
        .map_err(RemoveApplicationError::Preparation)?;
    crate::replacement::replace_layer_manifest(&plan.current.path, candidate.as_bytes())
        .map_err(RemoveApplicationError::Replacement)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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
                "dependencies": ["../missing", "./invalid", r"C:\foreign", "@team/ui@1.2.3"],
                "answers": {"../missing": {"legacy": null}}
            })
            .to_string(),
        )
        .unwrap();
        let plan = prepare_with(
            root.path(),
            &requests(&["../missing", r"C:\foreign", "../missing", "@team/ui@1.2.3"]),
            |_, _, _| panic!("no path interpretation/canonicalization/discovery/read"),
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
        assert_eq!(plan.selected()[2].answer_key.as_str(), "@team/ui");
    }

    #[test]
    fn every_declaration_is_observed_before_any_name_selection_including_exact_entries() {
        let root = tempfile::tempdir().unwrap();
        fs::write(
            root.path().join("layer.json"),
            json!({
                "name": "app", "dependencies": ["./first", "./second", "pub@1.0.0"]
            })
            .to_string(),
        )
        .unwrap();
        let mut visited = Vec::new();
        let failure = prepare_with(
            root.path(),
            &requests(&["./first", "pub", "shared"]),
            |_, reference, _| {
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
            r#"{"name":"app","dependencies":["./source"]}"#,
        )
        .unwrap();
        let failure = prepare_with(root.path(), &requests(&["name"]), |_, _, _| {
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
        let original = "name = 'app'\ndependencies = ['./missing']\n";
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
                "name":"app", "dependencies":["./a","./b"]
            })
            .to_string(),
        )
        .unwrap();
        let failure = prepare_with(
            root.path(),
            &requests(&["unknown"]),
            |base, reference, _| {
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
