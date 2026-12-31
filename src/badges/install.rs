//! Aggregate local installation over supplied delivery facts. No Git, provider,
//! terminal, clipboard or remote operation is performed here. The caller must
//! establish the repository root, visibility and public source/ref, and enforce
//! the separate production distribution gate. Lexical release parameters are not
//! evidence that a package or recipe was published.
//!
//! Plans are observations, not locks or transactions. Dependencies are rechecked
//! between managed writes; a concurrent writer can still race a final observation.
//! Failures retain all work already done, without rollback.

use std::{
    fmt,
    path::{Path, PathBuf},
    sync::Arc,
};

use crate::{
    CreatedLayerManifest, LayerManifestDiscovery, LayerManifestFormat, Metadata, PreparedInit,
    layer_manifest,
};

use super::{PublicSourceUrl, files, placement, readme, title, workflow};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequireCheck {
    Omitted,
    Requested,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManualAuthority {
    AutomaticOnly,
    ExplicitManualHandoff,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoredTextReason {
    NonPublic,
    PublicJsonc,
    ExplicitlyAuthorisedPublicFallback,
}

/// Caller-established delivery facts, not authenticated evidence or publication
/// proof. Public source URLs must already name the intended layer and ref.
pub enum Delivery<'a> {
    Dynamic {
        format: LayerManifestFormat,
        source: &'a PublicSourceUrl,
    },
    StoredText {
        reason: StoredTextReason,
        release: &'a workflow::ReleaseParameters,
    },
}

pub struct Request<'a> {
    pub delivery: Delivery<'a>,
    pub require_check: RequireCheck,
    pub manual: ManualAuthority,
    pub placement_authority: placement::PlacementAuthority,
    pub corroborated_repository_name: Option<&'a str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalState {
    Missing,
    Partial,
    Stale,
    Current,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManualReason {
    UnsupportedReadmes(Vec<PathBuf>),
    IncompleteRecognition(Vec<PathBuf>),
    AmbiguousFilenames(Vec<PathBuf>),
    TitleConflict,
    Placement(placement::ManualReason),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManualHandoff {
    pub reasons: Vec<ManualReason>,
    pub paths: Vec<PathBuf>,
    pub snippet: placement::Snippet,
    try_offer: Option<placement::TryOffer>,
}

impl ManualHandoff {
    /// Supported shape evidence, not authority to attempt an insertion.
    pub fn try_offer(&self) -> Option<&placement::TryOffer> {
        self.try_offer.as_ref()
    }
}

#[derive(Debug)]
pub enum PrepareError {
    Init(crate::InitError),
    LayerManifest(layer_manifest::LayerManifestError),
    File(files::Error),
    Creation(files::CreationError),
    Utf8 {
        path: PathBuf,
    },
    DeliveryFormat,
    DynamicRequireCheck,
    Caller(workflow::CallerConflict),
    Readme {
        path: PathBuf,
        source: placement::Error,
    },
    DuplicateBadges {
        paths: Vec<PathBuf>,
    },
    ManualRequired(ManualHandoff),
}

impl From<files::Error> for PrepareError {
    fn from(error: files::Error) -> Self {
        Self::File(error)
    }
}
impl From<files::CreationError> for PrepareError {
    fn from(error: files::CreationError) -> Self {
        Self::Creation(error)
    }
}

impl fmt::Display for PrepareError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Init(error) => error.fmt(f),
            Self::LayerManifest(error) => error.fmt(f),
            Self::File(error) => error.fmt(f),
            Self::Creation(error) => error.fmt(f),
            Self::Caller(error) => error.fmt(f),
            Self::Readme { path, source } => write!(f, "Could not assess README '{}': {source}",
                crate::diagnostic_text::display(path.display())),
            Self::Utf8 { path } => write!(f, "'{}' is not UTF-8.",
                crate::diagnostic_text::display(path.display())),
            Self::DeliveryFormat => f.write_str("The supplied badge delivery does not match the layer manifest format."),
            Self::DynamicRequireCheck => f.write_str("Dynamic badges have no consistency checker; required-check installation cannot use dynamic delivery."),
            Self::DuplicateBadges { .. } => f.write_str("Multiple Hydragen support badges were found; keep one unambiguous badge before installing."),
            Self::ManualRequired(_) => f.write_str("README placement needs an explicit manual handoff before any managed badge writes."),
        }
    }
}
impl std::error::Error for PrepareError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Init(error) => Some(error),
            Self::LayerManifest(error) => Some(error),
            Self::File(error) => Some(error),
            Self::Creation(error) => Some(error),
            Self::Caller(error) => Some(error),
            Self::Readme { source, .. } => Some(source),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct Preparation<T> {
    pub layer_manifest_discovery: Option<LayerManifestDiscovery>,
    pub result: Result<T, PrepareError>,
    existing_layer_snapshot: Option<Arc<files::SourceSnapshot>>,
}

impl<T> Preparation<T> {
    /// The actual existing-layer read, retained even if later preparation failed.
    /// This observation is not a reservation or an operational eligibility token.
    pub fn existing_layer_snapshot(&self) -> Option<&files::SourceSnapshot> {
        self.existing_layer_snapshot.as_deref()
    }
}

#[derive(Debug)]
struct ExpectedLayer {
    path: PathBuf,
    format: LayerManifestFormat,
    bytes: Vec<u8>,
}

#[derive(Debug)]
enum ReadmeAction {
    Current(usize),
    Create(files::PreparedCreation),
    Replace {
        index: usize,
        candidate: Vec<u8>,
    },
    BestEffortReplace {
        index: usize,
        projection: placement::ProjectedInsertion,
    },
    Manual(ManualHandoff),
}

#[derive(Debug)]
enum CallerAction {
    None,
    Current {
        snapshot: files::SourceSnapshot,
        pin: String,
    },
    Create {
        directories: files::PreparedWorkflowDirectories,
        projected: files::PreparedProjectedCreation,
        candidate: Vec<u8>,
    },
}

#[derive(Debug)]
struct Readmes {
    candidates: Vec<files::ReadmeCandidate>,
    snapshots: Vec<files::SourceSnapshot>,
}

#[derive(Debug)]
struct Core {
    root: PathBuf,
    expected: ExpectedLayer,
    declaration: String,
    mode: readme::Mode,
    readmes: Readmes,
    readme: ReadmeAction,
    caller: CallerAction,
    footprint: files::PreparedFootprint,
    initial: LocalState,
    manual_authority: ManualAuthority,
    caller_pin: Option<String>,
}

#[derive(Debug)]
pub struct PreparedExisting {
    core: Core,
    discovery: LayerManifestDiscovery,
    layer: Arc<files::SourceSnapshot>,
}

#[derive(Debug)]
pub struct PreparedInitInstallation {
    core: Core,
}

/// Read-only disclosure. Paths describe the exact planned footprint; they do not
/// grant authority to mutate any other file or remote setting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Disclosure {
    pub initial_state: LocalState,
    pub readme_paths: Vec<PathBuf>,
    pub caller_path: Option<PathBuf>,
    pub retained_caller_pin: Option<String>,
    pub manual: Option<ManualHandoff>,
    /// Must be delivered, including the duplicate risk, before executing this
    /// projection. Merely requesting installation is not try authority.
    pub best_effort: Option<BestEffortDisclosure>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BestEffortDisclosure {
    pub path: PathBuf,
    pub projection: placement::ProjectionDisclosure,
}

impl Core {
    fn disclosure(&self) -> Disclosure {
        Disclosure {
            initial_state: self.initial,
            readme_paths: match &self.readme {
                ReadmeAction::Current(index)
                | ReadmeAction::Replace { index, .. }
                | ReadmeAction::BestEffortReplace { index, .. } => {
                    vec![self.readmes.snapshots[*index].path().to_owned()]
                }
                ReadmeAction::Create(plan) => vec![plan.path().to_owned()],
                ReadmeAction::Manual(handoff) => handoff.paths.clone(),
            },
            caller_path: (!matches!(self.caller, CallerAction::None))
                .then(|| self.root.join(workflow::CALLER_PATH)),
            retained_caller_pin: match &self.caller {
                CallerAction::Current { pin, .. } => Some(pin.clone()),
                _ => None,
            },
            manual: match &self.readme {
                ReadmeAction::Manual(handoff) => Some(handoff.clone()),
                _ => None,
            },
            best_effort: match &self.readme {
                ReadmeAction::BestEffortReplace { index, projection } => {
                    Some(BestEffortDisclosure {
                        path: self.readmes.snapshots[*index].path().to_owned(),
                        projection: projection.disclosure().clone(),
                    })
                }
                _ => None,
            },
        }
    }
}

impl PreparedExisting {
    /// The retained operational layer manifest input, for read-only agreement
    /// checks by callers that prepared delivery from an earlier observation.
    /// This is an observation, not a reservation or proof of provider identity.
    pub fn layer_manifest_snapshot(&self) -> &files::SourceSnapshot {
        &self.layer
    }

    pub fn disclosure(&self) -> Disclosure {
        self.core.disclosure()
    }
    pub fn layer_manifest_discovery(&self) -> &LayerManifestDiscovery {
        &self.discovery
    }
    pub fn mode(&self) -> &readme::Mode {
        &self.core.mode
    }
    pub fn declaration(&self) -> &str {
        &self.core.declaration
    }
}
impl PreparedInitInstallation {
    pub fn disclosure(&self) -> Disclosure {
        self.core.disclosure()
    }
    pub fn mode(&self) -> &readme::Mode {
        &self.core.mode
    }
    pub fn declaration(&self) -> &str {
        &self.core.declaration
    }
}

fn text(snapshot: &files::SourceSnapshot) -> Result<&str, PrepareError> {
    std::str::from_utf8(snapshot.bytes()).map_err(|_| PrepareError::Utf8 {
        path: snapshot.path().to_owned(),
    })
}

fn delivery(
    format: LayerManifestFormat,
    request: &Request<'_>,
) -> Result<readme::Mode, PrepareError> {
    let canonical = |format| {
        if format == LayerManifestFormat::Yml {
            LayerManifestFormat::Yaml
        } else {
            format
        }
    };
    match &request.delivery {
        Delivery::Dynamic {
            format: supplied,
            source,
        } => {
            if format == LayerManifestFormat::Jsonc || canonical(format) != canonical(*supplied) {
                return Err(PrepareError::DeliveryFormat);
            }
            if request.require_check == RequireCheck::Requested {
                return Err(PrepareError::DynamicRequireCheck);
            }
            Ok(readme::Mode::Dynamic {
                format: *supplied,
                source: (*source).clone(),
            })
        }
        Delivery::StoredText {
            reason: StoredTextReason::PublicJsonc,
            ..
        } if format != LayerManifestFormat::Jsonc => Err(PrepareError::DeliveryFormat),
        Delivery::StoredText { .. } => Ok(readme::Mode::StoredText),
    }
}

fn read_readmes(root: &Path) -> Result<Readmes, PrepareError> {
    let candidates = files::discover_readmes(root)?;
    let mut snapshots = Vec::new();
    for candidate in &candidates {
        // Unsupported data is not parsed, but is still snapshotted so manual
        // permission never becomes permission to ignore stale/unsafe files.
        snapshots.push(files::read_snapshot(
            root,
            &candidate.path,
            files::MAX_SOURCE_BYTES,
        )?);
    }
    Ok(Readmes {
        candidates,
        snapshots,
    })
}

/// Global identity reconciliation precedes display selection. Ordinary uncertainty
/// is collected while other candidates are still checked for definite conflicts.
fn reconcile(
    readmes: &Readmes,
    declaration: &str,
    mode: &readme::Mode,
) -> Result<(Option<(usize, placement::Plan)>, Vec<ManualReason>), PrepareError> {
    let mut reasons = Vec::new();
    let mut targets = Vec::new();
    let mut matched = None;
    for (index, (candidate, snapshot)) in readmes
        .candidates
        .iter()
        .zip(&readmes.snapshots)
        .enumerate()
    {
        if candidate.kind == files::ReadmeKind::Unsupported {
            reasons.push(ManualReason::UnsupportedReadmes(vec![
                candidate.path.clone(),
            ]));
            continue;
        }
        let source = text(snapshot)?;
        let occurrences = match readme::scan(source) {
            Ok(occurrences) => occurrences,
            Err(readme::Error::Conflict(
                readme::Conflict::HtmlStructure | readme::Conflict::SourceMapping,
            )) => {
                reasons.push(ManualReason::IncompleteRecognition(vec![
                    candidate.path.clone(),
                ]));
                continue;
            }
            Err(source) => {
                return Err(PrepareError::Readme {
                    path: candidate.path.clone(),
                    source: placement::Error::Recognition(source),
                });
            }
        };
        if occurrences.is_empty() {
            continue;
        }
        for _ in &occurrences {
            targets.push(candidate.path.clone());
        }
        if occurrences.len() > 1 {
            continue;
        }
        let plan = placement::plan(
            placement::ReadmeInput::Existing(source),
            &placement::Request {
                declaration,
                mode: mode.clone(),
            },
        )
        .map_err(|source| PrepareError::Readme {
            path: candidate.path.clone(),
            source,
        })?;
        matched = Some((index, plan));
    }
    if targets.len() > 1 {
        return Err(PrepareError::DuplicateBadges { paths: targets });
    }
    Ok((matched, reasons))
}

fn default_snippet(
    declaration: &str,
    mode: &readme::Mode,
    name: &str,
) -> Result<placement::Snippet, PrepareError> {
    let plan = placement::plan(
        placement::ReadmeInput::Missing {
            title: None,
            layer_name: name,
        },
        &placement::Request {
            declaration,
            mode: mode.clone(),
        },
    )
    .map_err(|source| PrepareError::Readme {
        path: PathBuf::from("README.md"),
        source,
    })?;
    match plan {
        placement::Plan::Create { snippet, .. } => Ok(snippet),
        _ => unreachable!("missing README with valid layer name produces a candidate"),
    }
}

fn title_value(
    root: &Path,
    repository: Option<&str>,
    name: &str,
) -> Result<Option<String>, PrepareError> {
    let (value, observations) = match title::resolve(root, repository, name) {
        Ok(resolution) => (Some(resolution.value), resolution.observations),
        Err(title::Error::Conflict { observations, .. }) => (None, observations),
        Err(title::Error::Schema(error)) => {
            return Err(PrepareError::Init(crate::InitError::from(error)));
        }
    };
    // Optional malformed/missing metadata remains unavailable, not fatal. Unsafe
    // paths and resource refusals must not be hidden by a fallback title.
    for observation in observations {
        if let title::Observation::Unavailable {
            reason: title::Unavailable::File(error),
            ..
        } = observation
            && matches!(
                error.failure,
                files::Failure::Unsafe(_) | files::Failure::Limit { .. }
            )
        {
            return Err(PrepareError::File(error));
        }
    }
    Ok(value)
}

fn prepare_core(
    root: &Path,
    loaded: layer_manifest::LoadedLayerManifest,
    request: Request<'_>,
    prospective: bool,
) -> Result<Core, PrepareError> {
    let root = root.to_owned();
    let mode = delivery(loaded.format, &request)?;
    let readmes = read_readmes(&root)?;
    let (target, mut reasons) = reconcile(&readmes, &loaded.compatibility, &mode)?;
    let had_target = target.is_some();
    let stale = matches!(&target, Some((_, placement::Plan::Edit(edit)))
        if edit.kind == placement::EditKind::Refresh);
    let mut selected = target;
    if selected.is_none() && reasons.is_empty() {
        if let Some(first) = readmes.candidates.first() {
            let location = first.path.parent();
            let peers: Vec<_> = readmes
                .candidates
                .iter()
                .filter(|candidate| candidate.path.parent() == location)
                .map(|candidate| candidate.path.clone())
                .collect();
            if peers.len() > 1 {
                reasons.push(ManualReason::AmbiguousFilenames(peers));
            } else {
                selected = Some((
                    0,
                    placement::plan_with_authority(
                        placement::ReadmeInput::Existing(text(&readmes.snapshots[0])?),
                        &placement::Request {
                            declaration: &loaded.compatibility,
                            mode: mode.clone(),
                        },
                        request.placement_authority,
                    )
                    .map_err(|source| PrepareError::Readme {
                        path: first.path.clone(),
                        source,
                    })?,
                ));
            }
        }
    }
    let missing_plan = if readmes.candidates.is_empty() {
        match title_value(
            &root,
            request.corroborated_repository_name,
            &loaded.metadata.name,
        )? {
            Some(title) => Some(
                placement::plan(
                    placement::ReadmeInput::Missing {
                        title: Some(&title),
                        layer_name: &loaded.metadata.name,
                    },
                    &placement::Request {
                        declaration: &loaded.compatibility,
                        mode: mode.clone(),
                    },
                )
                .map_err(|source| PrepareError::Readme {
                    path: root.join("README.md"),
                    source,
                })?,
            ),
            None => {
                reasons.push(ManualReason::TitleConflict);
                None
            }
        }
    } else {
        None
    };
    if let Some((_, placement::Plan::Manual { reason, .. })) = &selected {
        reasons.push(ManualReason::Placement(*reason));
    }
    let mut additions = Vec::new();
    let mut transient = Vec::new();
    let readme = if !reasons.is_empty() {
        let try_offer = match (&selected, reasons.as_slice()) {
            (
                Some((_, placement::Plan::Manual { try_offer, .. })),
                [ManualReason::Placement(placement::ManualReason::UnsupportedIntroduction)],
            ) if !had_target => *try_offer,
            _ => None,
        };
        let handoff = ManualHandoff {
            reasons,
            paths: if readmes.candidates.is_empty() {
                vec![root.join("README.md")]
            } else {
                readmes
                    .candidates
                    .iter()
                    .map(|candidate| candidate.path.clone())
                    .collect()
            },
            snippet: default_snippet(&loaded.compatibility, &mode, &loaded.metadata.name)?,
            try_offer,
        };
        // Still preflight the caller below before returning a manual refusal, so
        // explicit manual authority cannot conceal a workflow conflict.
        ReadmeAction::Manual(handoff)
    } else if let Some((index, plan)) = selected {
        match plan {
            placement::Plan::Current { .. } => ReadmeAction::Current(index),
            placement::Plan::Edit(edit) => {
                files::check_candidate_size(readmes.snapshots[index].path(), edit.candidate.len())?;
                transient.push(
                    readmes.snapshots[index]
                        .path()
                        .parent()
                        .expect("parent")
                        .to_owned(),
                );
                ReadmeAction::Replace {
                    index,
                    candidate: edit.candidate.into_bytes(),
                }
            }
            placement::Plan::BestEffort(projection) => {
                files::check_candidate_size(
                    readmes.snapshots[index].path(),
                    projection.candidate().len(),
                )?;
                transient.push(
                    readmes.snapshots[index]
                        .path()
                        .parent()
                        .expect("parent")
                        .to_owned(),
                );
                ReadmeAction::BestEffortReplace { index, projection }
            }
            _ => unreachable!("existing input yields current, edit or manual"),
        }
    } else {
        match missing_plan.expect("missing input has candidate or manual reason") {
            placement::Plan::Create { candidate, .. } => {
                let plan =
                    files::prepare_creation(&root, Path::new("README.md"), candidate.as_bytes())?;
                additions.push(plan.path().to_owned());
                ReadmeAction::Create(plan)
            }
            _ => unreachable!("missing input produces create"),
        }
    };
    let caller = match request.delivery {
        Delivery::Dynamic { .. } => CallerAction::None,
        Delivery::StoredText { release, .. } => {
            match files::optional_snapshot(
                &root,
                Path::new(workflow::CALLER_PATH),
                workflow::MAX_CALLER_BYTES,
            )? {
                Some(snapshot) => {
                    let recognized = workflow::recognize_caller(text(&snapshot)?)
                        .map_err(PrepareError::Caller)?;
                    CallerAction::Current {
                        snapshot,
                        pin: recognized.recipe_sha().to_owned(),
                    }
                }
                None => {
                    let directories = files::prepare_workflow_directories(&root)?;
                    let candidate = workflow::render_caller(release).into_bytes();
                    let projected = files::prepare_projected_creation(
                        &directories,
                        Path::new(workflow::CALLER_PATH),
                        &candidate,
                    )?;
                    additions.extend(directories.additions());
                    additions.push(root.join(workflow::CALLER_PATH));
                    CallerAction::Create {
                        directories,
                        projected,
                        candidate,
                    }
                }
            }
        }
    };
    if let ReadmeAction::Manual(handoff) = &readme
        && request.manual == ManualAuthority::AutomaticOnly
    {
        return Err(PrepareError::ManualRequired(handoff.clone()));
    }
    if prospective {
        additions.push(loaded.path.clone());
    }
    let footprint = files::prepare_footprint(&root, &additions, &transient)?;
    let initial = if stale {
        LocalState::Stale
    } else if matches!(readme, ReadmeAction::Current(_))
        && matches!(caller, CallerAction::None | CallerAction::Current { .. })
    {
        LocalState::Current
    } else if had_target || matches!(caller, CallerAction::Current { .. }) {
        LocalState::Partial
    } else {
        LocalState::Missing
    };
    let caller_pin = match &caller {
        CallerAction::None => None,
        CallerAction::Current { pin, .. } => Some(pin.clone()),
        CallerAction::Create { candidate, .. } => Some(
            workflow::recognize_caller(
                std::str::from_utf8(candidate).expect("maintained caller is UTF-8"),
            )
            .map_err(PrepareError::Caller)?
            .recipe_sha()
            .to_owned(),
        ),
    };
    Ok(Core {
        root,
        expected: ExpectedLayer {
            path: loaded.path,
            format: loaded.format,
            bytes: loaded.source.into_bytes(),
        },
        declaration: loaded.compatibility,
        mode,
        readmes,
        readme,
        caller,
        footprint,
        initial,
        manual_authority: request.manual,
        caller_pin,
    })
}

pub fn prepare_existing(root: &Path, request: Request<'_>) -> Preparation<PreparedExisting> {
    if let Err(error) = crate::compatibility::ensure_ready() {
        return Preparation {
            layer_manifest_discovery: None,
            result: Err(PrepareError::Init(crate::InitError::from(error))),
            existing_layer_snapshot: None,
        };
    }
    let root = match files::prepare_root(root) {
        Ok(root) => root,
        Err(error) => {
            return Preparation {
                layer_manifest_discovery: None,
                result: Err(PrepareError::File(error)),
                existing_layer_snapshot: None,
            };
        }
    };
    let discovery = match layer_manifest::discover(&root) {
        Ok(discovery) => discovery,
        Err(error) => {
            return Preparation {
                layer_manifest_discovery: None,
                result: Err(PrepareError::LayerManifest(error)),
                existing_layer_snapshot: None,
            };
        }
    };
    let mut existing_layer_snapshot = None;
    let result = (|| {
        let candidate = discovery.selected().ok_or_else(|| {
            PrepareError::LayerManifest(layer_manifest::LayerManifestError::Missing {
                directory: discovery.directory.clone(),
            })
        })?;
        let layer = Arc::new(files::read_snapshot(
            &discovery.directory,
            &candidate.path,
            files::MAX_SOURCE_BYTES,
        )?);
        // Retain this very read before UTF-8 decoding, operational parsing, or
        // aggregate preparation. No second read or source-byte copy is needed.
        existing_layer_snapshot = Some(Arc::clone(&layer));
        let loaded = layer_manifest::parse_source(
            &candidate.path,
            candidate.format,
            text(&layer)?.to_owned(),
        )
        .map_err(PrepareError::LayerManifest)?;
        let core = prepare_core(layer.root(), loaded, request, false)?;
        Ok(PreparedExisting {
            core,
            discovery: discovery.clone(),
            layer,
        })
    })();
    Preparation {
        layer_manifest_discovery: Some(discovery),
        result,
        existing_layer_snapshot,
    }
}

pub fn prepare_init(
    init: &PreparedInit,
    metadata: &Metadata,
    format: LayerManifestFormat,
    request: Request<'_>,
) -> Preparation<PreparedInitInstallation> {
    let result = (|| {
        metadata.validate().map_err(PrepareError::Init)?;
        let bytes = layer_manifest::encode_metadata(metadata, format)
            .map_err(|error| PrepareError::Init(crate::InitError::Encoding(error)))?;
        let path = init.directory().join(format.filename());
        files::check_candidate_size(&path, bytes.len())?;
        let source = String::from_utf8(bytes).expect("metadata encoder emits UTF-8");
        let loaded = layer_manifest::parse_source(&path, format, source)
            .map_err(PrepareError::LayerManifest)?;
        prepare_core(init.directory(), loaded, request, true)
            .map(|core| PreparedInitInstallation { core })
    })();
    Preparation {
        layer_manifest_discovery: None,
        result,
        existing_layer_snapshot: None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileState {
    Pending,
    Current,
    Created,
    Updated,
    Partial,
    Manual,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileRecord {
    pub path: PathBuf,
    pub state: FileState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayerState {
    ReadOnly(PathBuf),
    Created(PathBuf),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ledger {
    pub layer_manifest: LayerState,
    pub created_directories: Vec<PathBuf>,
    pub caller: Option<FileRecord>,
    pub readme: Vec<FileRecord>,
}

#[derive(Debug)]
pub enum ExecutionCause {
    Preparation(PrepareError),
    LayerSelection {
        expected: PathBuf,
        observed: Result<LayerManifestDiscovery, layer_manifest::LayerManifestError>,
    },
    InitBinding,
    LayerBytes,
    ReadmeCandidatesChanged {
        expected: Vec<files::ReadmeCandidate>,
        actual: Vec<files::ReadmeCandidate>,
    },
    File(files::Error),
    Creation(files::CreationError),
}

#[derive(Debug)]
pub struct ExecutionError {
    pub cause: ExecutionCause,
    pub ledger: Ledger,
}

impl fmt::Display for ExecutionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.cause {
            ExecutionCause::Preparation(error) => error.fmt(f),
            ExecutionCause::File(error) => error.fmt(f),
            ExecutionCause::Creation(error) => error.fmt(f),
            ExecutionCause::LayerSelection { .. } => f.write_str(
                "The governing layer manifest selection changed or could not be rechecked.",
            ),
            ExecutionCause::InitBinding => f.write_str(
                "The init creation result does not match the prepared badge installation.",
            ),
            ExecutionCause::LayerBytes => {
                f.write_str("The layer manifest bytes changed after badge preparation.")
            }
            ExecutionCause::ReadmeCandidatesChanged { .. } => {
                f.write_str("The README candidate set changed after badge preparation.")
            }
        }?;
        f.write_str(" Already completed work remains; inspect the installation ledger before retrying explicit installation.")
    }
}
impl std::error::Error for ExecutionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.cause {
            ExecutionCause::Preparation(error) => Some(error),
            ExecutionCause::File(error) => Some(error),
            ExecutionCause::Creation(error) => Some(error),
            ExecutionCause::LayerSelection {
                observed: Err(error),
                ..
            } => Some(error),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct Installed {
    pub ledger: Ledger,
    pub local_state: LocalState,
    pub readme_verification: ReadmeVerification,
    pub manual: Option<ManualHandoff>,
    verification: VerificationRequest,
    readme_attempt: ReadmeAttempt,
    executed_manual: Option<ExecutedManualHandoff>,
}

/// Immutable execution history, not a live filesystem or CI observation.
#[derive(Debug)]
struct ExecutedManualHandoff {
    paths: Vec<PathBuf>,
    snippet: String,
    checker: HandoffChecker,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandoffChecker {
    None,
    StoredTextConsistency,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManualHandoffUnavailable {
    NotExecutedManual,
}

/// Available only for the actually executed manual branch. Public outcome fields
/// and a request's manual authority cannot manufacture this view.
pub struct ManualHandoffView<'a> {
    record: &'a ExecutedManualHandoff,
    verification: &'a VerificationRequest,
}

impl ManualHandoffView<'_> {
    pub fn repository_root(&self) -> &Path {
        &self.verification.root
    }
    pub fn intended_readme_paths(&self) -> &[PathBuf] {
        &self.record.paths
    }
    pub fn snippet(&self) -> &str {
        &self.record.snippet
    }
    pub fn verification_request(&self) -> &VerificationRequest {
        self.verification
    }
    pub fn checker(&self) -> HandoffChecker {
        self.record.checker
    }
}

/// Original execution provenance, independent of mutable public outcome fields
/// and of any later fresh read-only verification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadmeAttempt {
    Automatic,
    ManualHandoff,
    BestEffort(BestEffortDisclosure),
}

impl Installed {
    pub fn manual_handoff_view(&self) -> Result<ManualHandoffView<'_>, ManualHandoffUnavailable> {
        self.executed_manual
            .as_ref()
            .map(|record| ManualHandoffView {
                record,
                verification: &self.verification,
            })
            .ok_or(ManualHandoffUnavailable::NotExecutedManual)
    }
    pub fn verification_request(&self) -> &VerificationRequest {
        &self.verification
    }
    pub fn readme_attempt(&self) -> &ReadmeAttempt {
        &self.readme_attempt
    }
}

#[derive(Debug)]
pub struct VerificationRequest {
    root: PathBuf,
    expected: ExpectedLayer,
    declaration: String,
    mode: readme::Mode,
    manual_authority: ManualAuthority,
    caller_pin: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VerificationReason {
    Missing,
    Stale,
    Manual(Vec<ManualReason>),
    BestEffortUnverified(BestEffortDisclosure),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadmeVerification {
    Verified { path: PathBuf },
    Unverified { reason: VerificationReason },
}

#[derive(Debug)]
pub enum VerificationError {
    Preparation(PrepareError),
    LayerSelection,
    LayerBytes,
    CandidatesChanged,
}

impl fmt::Display for VerificationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Preparation(error) => error.fmt(f),
            Self::LayerSelection => f.write_str("The expected layer manifest no longer governs this README verification."),
            Self::LayerBytes => f.write_str("The layer manifest changed; prepare a new installation before verifying its README."),
            Self::CandidatesChanged => f.write_str("The README candidate set changed during verification; check the edited README again."),
        }
    }
}
impl std::error::Error for VerificationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Preparation(error) => Some(error),
            _ => None,
        }
    }
}

fn selection(root: &Path, expected: &ExpectedLayer) -> Result<(), ExecutionCause> {
    let observed = layer_manifest::discover(root);
    if matches!(&observed, Ok(discovery) if discovery.selected().is_some_and(|candidate|
        candidate.path == expected.path && candidate.format == expected.format))
    {
        Ok(())
    } else {
        Err(ExecutionCause::LayerSelection {
            expected: expected.path.clone(),
            observed,
        })
    }
}

fn initial_ledger(core: &Core, layer_manifest: LayerState) -> Ledger {
    Ledger {
        layer_manifest,
        created_directories: Vec::new(),
        caller: match &core.caller {
            CallerAction::None => None,
            CallerAction::Current { .. } => Some(FileRecord {
                path: core.root.join(workflow::CALLER_PATH),
                state: FileState::Current,
            }),
            CallerAction::Create { .. } => Some(FileRecord {
                path: core.root.join(workflow::CALLER_PATH),
                state: FileState::Pending,
            }),
        },
        readme: core
            .disclosure()
            .readme_paths
            .into_iter()
            .map(|path| FileRecord {
                path,
                state: match core.readme {
                    ReadmeAction::Current(_) => FileState::Current,
                    ReadmeAction::Manual(_) => FileState::Manual,
                    _ => FileState::Pending,
                },
            })
            .collect(),
    }
}

fn recheck_dependencies(
    core: &Core,
    layer: &files::SourceSnapshot,
    owned: &[PathBuf],
    created_caller: Option<&files::SourceSnapshot>,
) -> Result<(), ExecutionCause> {
    selection(&core.root, &core.expected)?;
    files::recheck_snapshot(layer).map_err(ExecutionCause::File)?;
    let actual = files::discover_readmes(&core.root).map_err(ExecutionCause::File)?;
    if actual != core.readmes.candidates {
        return Err(ExecutionCause::ReadmeCandidatesChanged {
            expected: core.readmes.candidates.clone(),
            actual,
        });
    }
    for snapshot in &core.readmes.snapshots {
        files::recheck_snapshot(snapshot).map_err(ExecutionCause::File)?;
    }
    if let CallerAction::Current { snapshot, .. } = &core.caller {
        files::recheck_snapshot(snapshot).map_err(ExecutionCause::File)?;
    }
    if let Some(snapshot) = created_caller {
        files::recheck_snapshot(snapshot).map_err(ExecutionCause::File)?;
    }
    core.footprint.recheck(owned).map_err(ExecutionCause::File)
}

/// The caller must successfully deliver `plan.disclosure()` before execution,
/// including any best-effort projection facts and duplicate warning. This core
/// performs no terminal I/O and does not infer consent from manual authority.
pub fn execute_existing(plan: PreparedExisting) -> Result<Installed, ExecutionError> {
    let ledger = initial_ledger(
        &plan.core,
        LayerState::ReadOnly(plan.core.expected.path.clone()),
    );
    execute(plan.core, plan.layer, ledger, Vec::new())
}

/// Shares `execute_existing`'s pre-write disclosure obligation.
pub fn execute_after_init(
    plan: PreparedInitInstallation,
    created: &CreatedLayerManifest,
) -> Result<Installed, ExecutionError> {
    let core = plan.core;
    let ledger = initial_ledger(&core, LayerState::Created(created.path.clone()));
    let bind = (|| {
        if created.path != core.expected.path
            || !matches!(&created.observation, Ok(discovery) if
                discovery.directory == core.root &&
                discovery.selected().is_some_and(|candidate|
                    candidate.path == core.expected.path && candidate.format == core.expected.format))
        {
            return Err(ExecutionCause::InitBinding);
        }
        selection(&core.root, &core.expected)?;
        let snapshot = files::read_snapshot(&core.root, &created.path, files::MAX_SOURCE_BYTES)
            .map_err(ExecutionCause::File)?;
        if snapshot.bytes() != core.expected.bytes {
            return Err(ExecutionCause::LayerBytes);
        }
        Ok(snapshot)
    })();
    let layer = match bind {
        Ok(layer) => layer,
        Err(cause) => return Err(ExecutionError { cause, ledger }),
    };
    let owned = vec![created.path.clone()];
    execute(core, Arc::new(layer), ledger, owned)
}

fn execute(
    core: Core,
    layer: Arc<files::SourceSnapshot>,
    ledger: Ledger,
    owned: Vec<PathBuf>,
) -> Result<Installed, ExecutionError> {
    execute_with(core, layer, ledger, owned, |_| Ok(()))
}

// Deterministic dependency-change seam, private so callers cannot inject work
// between verification and file execution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Directories,
    Caller,
    Readme,
}

fn execute_with(
    core: Core,
    layer: Arc<files::SourceSnapshot>,
    ledger: Ledger,
    owned: Vec<PathBuf>,
    before: impl FnMut(Step) -> Result<(), ExecutionCause>,
) -> Result<Installed, ExecutionError> {
    execute_operations(
        core,
        layer,
        ledger,
        owned,
        before,
        files::execute_creation,
        files::replace_expected,
    )
}

fn execute_operations(
    mut core: Core,
    layer: Arc<files::SourceSnapshot>,
    mut ledger: Ledger,
    mut owned: Vec<PathBuf>,
    mut before: impl FnMut(Step) -> Result<(), ExecutionCause>,
    mut create: impl FnMut(
        files::PreparedCreation,
    ) -> Result<files::CreationOutcome, files::CreationError>,
    mut replace: impl FnMut(
        &files::SourceSnapshot,
        &[u8],
    ) -> Result<files::ReplaceOutcome, files::Error>,
) -> Result<Installed, ExecutionError> {
    let result = (|| {
        recheck_dependencies(&core, &layer, &owned, None)?;
        let mut created_caller = None;
        let mut directory_receipt = None;
        // Keep existing caller snapshots in core for every later dependency check.
        if matches!(core.caller, CallerAction::Create { .. }) {
            before(Step::Directories)?;
            recheck_dependencies(&core, &layer, &owned, None)?;
            let action = std::mem::replace(&mut core.caller, CallerAction::None);
            let CallerAction::Create {
                directories,
                projected,
                candidate,
            } = action
            else {
                unreachable!()
            };
            let mut dependency_failure = None;
            let outcome = files::execute_workflow_directories_checked(directories, |directories| {
                let mut completed = owned.clone();
                completed.extend_from_slice(directories);
                match recheck_dependencies(&core, &layer, &completed, None) {
                    Ok(()) => Ok(()),
                    Err(cause) => {
                        dependency_failure = Some(cause);
                        // Original aggregate cause is retained below; this is only
                        // a typed stop signal for the scoped directory executor.
                        Err(files::dependency_changed(&core.root))
                    }
                }
            });
            let outcome = match outcome {
                Ok(outcome) => outcome,
                Err(error) => {
                    ledger
                        .created_directories
                        .extend(error.created_directories.clone());
                    return Err(dependency_failure.unwrap_or(ExecutionCause::Creation(error)));
                }
            };
            ledger
                .created_directories
                .extend(outcome.created_directories.clone());
            owned.extend(outcome.created_directories.iter().cloned());
            before(Step::Caller)?;
            recheck_dependencies(&core, &layer, &owned, None)?;
            let plan = files::bind_projected_creation(projected, &outcome)
                .map_err(ExecutionCause::Creation)?;
            match create(plan) {
                Ok(_) => {
                    ledger.caller.as_mut().expect("planned caller").state = FileState::Created;
                    owned.push(core.root.join(workflow::CALLER_PATH));
                }
                Err(error) => {
                    ledger.caller.as_mut().expect("planned caller").state = match error.state {
                        files::CreationState::NotCreated => FileState::Pending,
                        files::CreationState::Partial => FileState::Partial,
                        files::CreationState::Created => FileState::Created,
                    };
                    return Err(ExecutionCause::Creation(error));
                }
            }
            let snapshot = files::read_snapshot(
                &core.root,
                Path::new(workflow::CALLER_PATH),
                workflow::MAX_CALLER_BYTES,
            )
            .map_err(ExecutionCause::File)?;
            if snapshot.bytes() != candidate {
                return Err(ExecutionCause::File(files::dependency_changed(
                    snapshot.path(),
                )));
            }
            created_caller = Some(snapshot);
            directory_receipt = Some(outcome);
        }
        before(Step::Readme)?;
        recheck_dependencies(&core, &layer, &owned, created_caller.as_ref())?;
        if let Some(receipt) = &directory_receipt {
            files::recheck_workflow_receipt(receipt).map_err(ExecutionCause::File)?;
        }
        // Build all result data before the final potentially committing operation.
        let verification = VerificationRequest {
            root: core.root.clone(),
            expected: ExpectedLayer {
                path: core.expected.path.clone(),
                format: core.expected.format,
                bytes: core.expected.bytes.clone(),
            },
            declaration: core.declaration.clone(),
            mode: core.mode.clone(),
            manual_authority: core.manual_authority,
            caller_pin: core.caller_pin.clone(),
        };
        let manual = match &core.readme {
            ReadmeAction::Manual(handoff) => Some(handoff.clone()),
            _ => None,
        };
        let executed_manual = manual.as_ref().map(|handoff| ExecutedManualHandoff {
            paths: handoff.paths.clone(),
            snippet: handoff.snippet.markdown.clone(),
            checker: if core.caller_pin.is_some() {
                HandoffChecker::StoredTextConsistency
            } else {
                HandoffChecker::None
            },
        });
        let best_effort = core.disclosure().best_effort;
        let readme_attempt = if let Some(disclosure) = &best_effort {
            ReadmeAttempt::BestEffort(disclosure.clone())
        } else if manual.is_some() {
            ReadmeAttempt::ManualHandoff
        } else {
            ReadmeAttempt::Automatic
        };
        let readme_verification = if let Some(disclosure) = best_effort {
            ReadmeVerification::Unverified {
                reason: VerificationReason::BestEffortUnverified(disclosure),
            }
        } else if let Some(handoff) = &manual {
            ReadmeVerification::Unverified {
                reason: VerificationReason::Manual(handoff.reasons.clone()),
            }
        } else {
            ReadmeVerification::Verified {
                path: ledger.readme[0].path.clone(),
            }
        };
        match core.readme {
            ReadmeAction::Current(_) | ReadmeAction::Manual(_) => (),
            ReadmeAction::Create(plan) => match create(plan) {
                Ok(_) => ledger.readme[0].state = FileState::Created,
                Err(error) => {
                    ledger.readme[0].state = match error.state {
                        files::CreationState::NotCreated => FileState::Pending,
                        files::CreationState::Partial => FileState::Partial,
                        files::CreationState::Created => FileState::Created,
                    };
                    return Err(ExecutionCause::Creation(error));
                }
            },
            ReadmeAction::Replace { index, candidate } => {
                match replace(&core.readmes.snapshots[index], &candidate)
                    .map_err(ExecutionCause::File)?
                {
                    files::ReplaceOutcome::Updated => ledger.readme[0].state = FileState::Updated,
                    files::ReplaceOutcome::Unchanged => ledger.readme[0].state = FileState::Current,
                }
            }
            ReadmeAction::BestEffortReplace { index, projection } => {
                match replace(
                    &core.readmes.snapshots[index],
                    projection.candidate().as_bytes(),
                )
                .map_err(ExecutionCause::File)?
                {
                    files::ReplaceOutcome::Updated => ledger.readme[0].state = FileState::Updated,
                    files::ReplaceOutcome::Unchanged => ledger.readme[0].state = FileState::Current,
                }
            }
        }
        Ok((
            verification,
            manual,
            readme_verification,
            readme_attempt,
            executed_manual,
        ))
    })();
    match result {
        Ok((verification, manual, readme_verification, readme_attempt, executed_manual)) => {
            Ok(Installed {
                local_state: if matches!(readme_verification, ReadmeVerification::Unverified { .. })
                {
                    LocalState::Partial
                } else {
                    LocalState::Current
                },
                ledger,
                manual,
                readme_verification,
                verification,
                readme_attempt,
                executed_manual,
            })
        }
        Err(cause) => Err(ExecutionError { cause, ledger }),
    }
}

/// Fresh read-only verification permits manual edits anywhere, not only in the
/// introduction. A refresh candidate is stale, never evidence of currentness.
pub fn verify_manual(
    expected: &VerificationRequest,
) -> Result<ReadmeVerification, VerificationError> {
    selection(&expected.root, &expected.expected).map_err(|_| VerificationError::LayerSelection)?;
    let layer = files::read_snapshot(
        &expected.root,
        &expected.expected.path,
        files::MAX_SOURCE_BYTES,
    )
    .map_err(|error| VerificationError::Preparation(PrepareError::File(error)))?;
    if layer.bytes() != expected.expected.bytes {
        return Err(VerificationError::LayerBytes);
    }
    let readmes = read_readmes(&expected.root).map_err(VerificationError::Preparation)?;
    let (target, reasons) = reconcile(&readmes, &expected.declaration, &expected.mode)
        .map_err(VerificationError::Preparation)?;
    // Reconciliation is not permission to report a stale snapshot as current.
    // Manual edits between separate calls are allowed; edits during one check
    // refuse that observation rather than accepting an obsolete badge.
    selection(&expected.root, &expected.expected).map_err(|_| VerificationError::LayerSelection)?;
    files::recheck_snapshot(&layer)
        .map_err(|error| VerificationError::Preparation(PrepareError::File(error)))?;
    let actual = files::discover_readmes(&expected.root)
        .map_err(|error| VerificationError::Preparation(PrepareError::File(error)))?;
    if actual != readmes.candidates {
        return Err(VerificationError::CandidatesChanged);
    }
    for snapshot in &readmes.snapshots {
        files::recheck_snapshot(snapshot)
            .map_err(|error| VerificationError::Preparation(PrepareError::File(error)))?;
    }
    if !reasons.is_empty() {
        return Ok(ReadmeVerification::Unverified {
            reason: VerificationReason::Manual(reasons),
        });
    }
    Ok(match target {
        Some((index, placement::Plan::Current { .. })) => ReadmeVerification::Verified {
            path: readmes.snapshots[index].path().to_owned(),
        },
        Some((_, placement::Plan::Edit(edit))) if edit.kind == placement::EditKind::Refresh => {
            ReadmeVerification::Unverified {
                reason: VerificationReason::Stale,
            }
        }
        Some((_, placement::Plan::Manual { reason, .. })) => ReadmeVerification::Unverified {
            reason: VerificationReason::Manual(vec![ManualReason::Placement(reason)]),
        },
        _ => ReadmeVerification::Unverified {
            reason: VerificationReason::Missing,
        },
    })
}

/// A fresh local observation, not a reservation or authenticated provider proof.
/// Public installation outcome fields are deliberately not consulted.
#[derive(Debug)]
pub struct ManagedReadiness {
    root: PathBuf,
    readme_verification: ReadmeVerification,
}

impl ManagedReadiness {
    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn readme_verification(&self) -> &ReadmeVerification {
        &self.readme_verification
    }
}

#[derive(Debug)]
pub enum ManagedReadinessError {
    Verification(VerificationError),
    Preparation(PrepareError),
    Dynamic,
    CallerPinChanged,
    ReadmeUnverified,
}

impl fmt::Display for ManagedReadinessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Verification(error) => error.fmt(f),
            Self::Preparation(error) => error.fmt(f),
            Self::Dynamic => f.write_str("Dynamic badges have no managed consistency checker."),
            Self::CallerPinChanged => f.write_str("The managed badge caller pin changed after installation."),
            Self::ReadmeUnverified => f.write_str("The README is unverified and this installation did not execute an authorised manual handoff."),
        }
    }
}

impl std::error::Error for ManagedReadinessError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Verification(error) => Some(error),
            Self::Preparation(error) => Some(error),
            _ => None,
        }
    }
}

/// Check actual managed setup against private original installation expectations.
/// An actually executed, explicitly authorised manual handoff may remain unverified;
/// genuine global badge conflicts, changed governing bytes, unsafe paths and invalid
/// callers fail. Prior manual permission alone does not grant this exception.
pub fn check_managed_readiness(
    installed: &Installed,
) -> Result<ManagedReadiness, ManagedReadinessError> {
    use ManagedReadinessError as Error;
    let expected = installed.verification_request();
    if expected.mode != readme::Mode::StoredText {
        return Err(Error::Dynamic);
    }
    let root = files::prepare_root(&expected.root)
        .map_err(|error| Error::Preparation(PrepareError::File(error)))?;
    if root != expected.root {
        return Err(Error::Verification(VerificationError::LayerSelection));
    }
    selection(&root, &expected.expected)
        .map_err(|_| Error::Verification(VerificationError::LayerSelection))?;
    let layer = files::read_snapshot(&root, &expected.expected.path, files::MAX_SOURCE_BYTES)
        .map_err(|error| Error::Preparation(PrepareError::File(error)))?;
    if layer.bytes() != expected.expected.bytes {
        return Err(Error::Verification(VerificationError::LayerBytes));
    }
    layer_manifest::parse_source(
        &expected.expected.path,
        expected.expected.format,
        text(&layer).map_err(Error::Preparation)?.to_owned(),
    )
    .map_err(|error| Error::Preparation(PrepareError::LayerManifest(error)))?;
    let caller = files::read_snapshot(
        &root,
        Path::new(workflow::CALLER_PATH),
        workflow::MAX_CALLER_BYTES,
    )
    .map_err(|error| Error::Preparation(PrepareError::File(error)))?;
    let recognized = workflow::recognize_caller(text(&caller).map_err(Error::Preparation)?)
        .map_err(|error| Error::Preparation(PrepareError::Caller(error)))?;
    if expected.caller_pin.as_deref() != Some(recognized.recipe_sha()) {
        return Err(Error::CallerPinChanged);
    }
    let readme_verification = verify_manual(expected).map_err(Error::Verification)?;
    if matches!(readme_verification, ReadmeVerification::Unverified { .. })
        && (expected.manual_authority != ManualAuthority::ExplicitManualHandoff
            || installed.manual_handoff_view().is_err())
    {
        return Err(Error::ReadmeUnverified);
    }
    selection(&root, &expected.expected)
        .map_err(|_| Error::Verification(VerificationError::LayerSelection))?;
    for snapshot in [&layer, &caller] {
        files::recheck_snapshot(snapshot)
            .map_err(|error| Error::Preparation(PrepareError::File(error)))?;
    }
    Ok(ManagedReadiness {
        root,
        readme_verification,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io};

    fn prepared(existing: bool) -> (tempfile::TempDir, PreparedExisting) {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        let metadata = Metadata {
            name: "example-layer".into(),
            author: None,
            description: None,
        };
        fs::write(
            root.join("layer.yaml"),
            layer_manifest::encode_metadata(&metadata, LayerManifestFormat::Yaml).unwrap(),
        )
        .unwrap();
        if existing {
            fs::write(root.join("README.md"), "# Project\n").unwrap();
        }
        let release = workflow::ReleaseParameters::new("0.1.0", "0.1.0", &"1".repeat(40)).unwrap();
        let plan = prepare_existing(
            &root,
            Request {
                delivery: Delivery::StoredText {
                    reason: StoredTextReason::NonPublic,
                    release: &release,
                },
                manual: ManualAuthority::AutomaticOnly,
                placement_authority: placement::PlacementAuthority::AutomaticOnly,
                require_check: RequireCheck::Omitted,
                corroborated_repository_name: None,
            },
        )
        .result
        .unwrap();
        (directory, plan)
    }

    fn ledger(plan: &PreparedExisting) -> Ledger {
        initial_ledger(
            &plan.core,
            LayerState::ReadOnly(plan.core.expected.path.clone()),
        )
    }

    #[test]
    fn caller_then_readme_dependency_failure_retains_created_caller_and_directories() {
        let (_directory, plan) = prepared(true);
        let root = plan.core.root.clone();
        let initial = ledger(&plan);
        let error = execute_with(plan.core, plan.layer, initial, Vec::new(), |step| {
            if step == Step::Readme {
                fs::write(root.join("README.md"), "# Human changed it\n").unwrap();
            }
            Ok(())
        })
        .unwrap_err();
        assert!(matches!(error.cause, ExecutionCause::File(_)));
        assert_eq!(error.ledger.caller.unwrap().state, FileState::Created);
        assert_eq!(error.ledger.readme[0].state, FileState::Pending);
        assert_eq!(error.ledger.created_directories.len(), 2);
        assert!(root.join(workflow::CALLER_PATH).exists());
        assert_eq!(
            fs::read(root.join("README.md")).unwrap(),
            b"# Human changed it\n"
        );
    }

    #[test]
    fn layer_change_after_directories_stops_before_caller_and_keeps_dirs() {
        let (_directory, plan) = prepared(false);
        let root = plan.core.root.clone();
        let initial = ledger(&plan);
        let error = execute_with(plan.core, plan.layer, initial, Vec::new(), |step| {
            if step == Step::Caller {
                fs::write(root.join("layer.yaml"), "changed").unwrap();
            }
            Ok(())
        })
        .unwrap_err();
        assert_eq!(error.ledger.created_directories.len(), 2);
        assert_eq!(error.ledger.caller.unwrap().state, FileState::Pending);
        assert!(!root.join(workflow::CALLER_PATH).exists());
        assert!(!root.join("README.md").exists());
    }

    #[test]
    fn directory_additions_are_accounted_before_caller_then_readme_headroom_recheck() {
        let (_directory, plan) = prepared(false);
        let root = plan.core.root.clone();
        // Reprepare after filling to exact aggregate boundary.
        for index in 0..509 {
            fs::write(root.join(format!("file-{index}")), b"").unwrap();
        }
        let release = workflow::ReleaseParameters::new("0.1.0", "0.1.0", &"1".repeat(40)).unwrap();
        let plan = prepare_existing(
            &root,
            Request {
                delivery: Delivery::StoredText {
                    reason: StoredTextReason::NonPublic,
                    release: &release,
                },
                manual: ManualAuthority::AutomaticOnly,
                placement_authority: placement::PlacementAuthority::AutomaticOnly,
                require_check: RequireCheck::Omitted,
                corroborated_repository_name: None,
            },
        )
        .result
        .unwrap();
        let initial = ledger(&plan);
        let error = execute_with(plan.core, plan.layer, initial, Vec::new(), |step| {
            if step == Step::Readme {
                fs::write(root.join("late-external"), b"").unwrap();
            }
            Ok(())
        })
        .unwrap_err();
        assert!(matches!(
            error.cause,
            ExecutionCause::File(files::Error {
                failure: files::Failure::Limit { .. },
                ..
            })
        ));
        assert_eq!(error.ledger.caller.unwrap().state, FileState::Created);
        assert_eq!(error.ledger.created_directories.len(), 2);
        assert!(!root.join("README.md").exists());
    }

    #[test]
    fn partial_readme_creation_retains_byte_sync_evidence_and_prior_completed_caller() {
        let (_directory, plan) = prepared(false);
        let initial = ledger(&plan);
        let root = plan.core.root.clone();
        let error = execute_operations(
            plan.core,
            plan.layer,
            initial,
            Vec::new(),
            |_| Ok(()),
            |creation| {
                if creation.path().file_name().unwrap() != "README.md" {
                    return files::execute_creation(creation);
                }
                fs::write(creation.path(), &creation.candidate()[..2]).unwrap();
                Err(files::CreationError {
                    operation: files::CreationOperation::Sync,
                    path: creation.path().to_owned(),
                    destination: creation.path().to_owned(),
                    failure: files::Failure::Io(io::Error::other("injected sync failure")),
                    state: files::CreationState::Partial,
                    bytes_written: 2,
                    synced: false,
                    created_directories: Vec::new(),
                })
            },
            files::replace_expected,
        )
        .unwrap_err();
        assert_eq!(error.ledger.caller.unwrap().state, FileState::Created);
        assert_eq!(error.ledger.readme[0].state, FileState::Partial);
        assert_eq!(error.ledger.created_directories.len(), 2);
        let ExecutionCause::Creation(failure) = error.cause else {
            panic!("creation error");
        };
        assert_eq!(failure.bytes_written, 2);
        assert!(!failure.synced);
        assert_eq!(fs::read(root.join("README.md")).unwrap().len(), 2);
    }

    #[test]
    fn replacement_cleanup_failure_keeps_original_typed_paths_and_prior_caller() {
        let (_directory, plan) = prepared(true);
        let initial = ledger(&plan);
        let root = plan.core.root.clone();
        let staging = root.join(".owned-stage");
        let error = execute_operations(
            plan.core,
            plan.layer,
            initial,
            Vec::new(),
            |_| Ok(()),
            files::execute_creation,
            |snapshot, _| {
                fs::write(&staging, b"partial").unwrap();
                Err(files::Error {
                    operation: files::Operation::WriteStaging,
                    path: staging.clone(),
                    destination: Some(snapshot.path().to_owned()),
                    failure: files::Failure::Io(io::Error::other("injected write")),
                    staging_path: Some(staging.clone()),
                    cleanup: Some(files::CleanupFailure {
                        path: staging.clone(),
                        failure: files::Failure::Io(io::Error::other("injected cleanup")),
                    }),
                    write_state: files::WriteState::NotReplaced,
                })
            },
        )
        .unwrap_err();
        assert_eq!(error.ledger.caller.unwrap().state, FileState::Created);
        assert_eq!(error.ledger.readme[0].state, FileState::Pending);
        let ExecutionCause::File(failure) = error.cause else {
            panic!("file error");
        };
        assert_eq!(failure.staging_path, Some(staging.clone()));
        assert_eq!(failure.cleanup.unwrap().path, staging);
        assert_eq!(fs::read(root.join("README.md")).unwrap(), b"# Project\n");
    }

    #[test]
    fn identical_late_readme_occupant_is_not_adopted_after_caller_creation() {
        let (_directory, plan) = prepared(false);
        let initial = ledger(&plan);
        let root = plan.core.root.clone();
        let candidate = match &plan.core.readme {
            ReadmeAction::Create(plan) => plan.candidate().to_owned(),
            _ => panic!("new README"),
        };
        let error = execute_with(plan.core, plan.layer, initial, Vec::new(), |step| {
            if step == Step::Readme {
                fs::write(root.join("README.md"), &candidate).unwrap();
            }
            Ok(())
        })
        .unwrap_err();
        assert_eq!(error.ledger.caller.unwrap().state, FileState::Created);
        assert_eq!(fs::read(root.join("README.md")).unwrap(), candidate);
        assert!(matches!(
            error.cause,
            ExecutionCause::ReadmeCandidatesChanged { .. }
        ));
    }

    #[test]
    fn replaced_created_ancestor_refuses_even_when_caller_identity_survives() {
        let (_directory, plan) = prepared(false);
        let initial = ledger(&plan);
        let root = plan.core.root.clone();
        let error = execute_with(plan.core, plan.layer, initial, Vec::new(), |step| {
            if step == Step::Readme {
                fs::rename(root.join(".github"), root.join(".retained-github")).unwrap();
                fs::create_dir(root.join(".github")).unwrap();
                fs::rename(
                    root.join(".retained-github/workflows"),
                    root.join(".github/workflows"),
                )
                .unwrap();
            }
            Ok(())
        })
        .unwrap_err();
        assert!(matches!(error.cause, ExecutionCause::File(_)));
        assert_eq!(error.ledger.caller.unwrap().state, FileState::Created);
        assert!(!root.join("README.md").exists());
        assert!(root.join(workflow::CALLER_PATH).exists());
        assert!(root.join(".retained-github").exists());
    }

    fn prepared_projection() -> (tempfile::TempDir, PreparedExisting) {
        let (directory, plan) = prepared(true);
        let root = plan.core.root.clone();
        fs::write(root.join("README.md"), "> Intro.\n").unwrap();
        let release = workflow::ReleaseParameters::new("0.1.0", "0.1.0", &"1".repeat(40)).unwrap();
        let plan = prepare_existing(
            &root,
            Request {
                delivery: Delivery::StoredText {
                    reason: StoredTextReason::NonPublic,
                    release: &release,
                },
                require_check: RequireCheck::Omitted,
                manual: ManualAuthority::AutomaticOnly,
                placement_authority: placement::PlacementAuthority::TryAddingAnyway,
                corroborated_repository_name: None,
            },
        )
        .result
        .unwrap();
        assert!(matches!(
            plan.core.readme,
            ReadmeAction::BestEffortReplace { .. }
        ));
        (directory, plan)
    }

    #[test]
    fn projection_interwrite_readme_change_retains_completed_caller_and_human_bytes() {
        let (_directory, plan) = prepared_projection();
        let root = plan.core.root.clone();
        let initial = ledger(&plan);
        let error = execute_with(plan.core, plan.layer, initial, Vec::new(), |step| {
            if step == Step::Readme {
                fs::write(root.join("README.md"), "> Human changed it.\n").unwrap();
            }
            Ok(())
        })
        .unwrap_err();
        assert!(matches!(error.cause, ExecutionCause::File(_)));
        assert_eq!(error.ledger.caller.unwrap().state, FileState::Created);
        assert_eq!(error.ledger.created_directories.len(), 2);
        assert_eq!(error.ledger.readme[0].state, FileState::Pending);
        assert_eq!(
            fs::read_to_string(root.join("README.md")).unwrap(),
            "> Human changed it.\n"
        );
    }

    #[test]
    fn projection_interwrite_headroom_change_refuses_staging_after_caller_creation() {
        let (_directory, old) = prepared_projection();
        let root = old.core.root.clone();
        for index in 0..508 {
            fs::write(root.join(format!("file-{index}")), b"").unwrap();
        }
        let release = workflow::ReleaseParameters::new("0.1.0", "0.1.0", &"1".repeat(40)).unwrap();
        let plan = prepare_existing(
            &root,
            Request {
                delivery: Delivery::StoredText {
                    reason: StoredTextReason::NonPublic,
                    release: &release,
                },
                require_check: RequireCheck::Omitted,
                manual: ManualAuthority::AutomaticOnly,
                placement_authority: placement::PlacementAuthority::TryAddingAnyway,
                corroborated_repository_name: None,
            },
        )
        .result
        .unwrap();
        let initial = ledger(&plan);
        let error = execute_with(plan.core, plan.layer, initial, Vec::new(), |step| {
            if step == Step::Readme {
                fs::write(root.join("external-growth"), b"").unwrap();
            }
            Ok(())
        })
        .unwrap_err();
        assert!(matches!(
            error.cause,
            ExecutionCause::File(files::Error {
                failure: files::Failure::Limit { .. },
                ..
            })
        ));
        assert_eq!(error.ledger.caller.unwrap().state, FileState::Created);
        assert_eq!(error.ledger.readme[0].state, FileState::Pending);
        assert_eq!(error.ledger.created_directories.len(), 2);
        assert_eq!(
            fs::read_to_string(root.join("README.md")).unwrap(),
            "> Intro.\n"
        );
    }

    #[test]
    fn projection_replacement_failure_retains_original_cleanup_evidence_and_prior_writes() {
        let (_directory, plan) = prepared_projection();
        let root = plan.core.root.clone();
        let staging = root.join(".projection-stage");
        let initial = ledger(&plan);
        let error = execute_operations(
            plan.core,
            plan.layer,
            initial,
            Vec::new(),
            |_| Ok(()),
            files::execute_creation,
            |snapshot, candidate| {
                assert!(candidate.ends_with(b"> Intro.\n"));
                fs::write(&staging, b"partial").unwrap();
                Err(files::Error {
                    operation: files::Operation::WriteStaging,
                    path: staging.clone(),
                    destination: Some(snapshot.path().to_owned()),
                    failure: files::Failure::Io(io::Error::other("injected projection write")),
                    staging_path: Some(staging.clone()),
                    cleanup: Some(files::CleanupFailure {
                        path: staging.clone(),
                        failure: files::Failure::Io(io::Error::other("injected cleanup")),
                    }),
                    write_state: files::WriteState::NotReplaced,
                })
            },
        )
        .unwrap_err();
        assert_eq!(error.ledger.caller.unwrap().state, FileState::Created);
        assert_eq!(error.ledger.created_directories.len(), 2);
        assert_eq!(error.ledger.readme[0].state, FileState::Pending);
        let ExecutionCause::File(error) = error.cause else {
            panic!("file error")
        };
        assert_eq!(error.staging_path, Some(staging.clone()));
        assert_eq!(error.cleanup.unwrap().path, staging);
        assert_eq!(
            fs::read_to_string(root.join("README.md")).unwrap(),
            "> Intro.\n"
        );
    }

    #[test]
    fn projection_candidate_still_requires_scoped_directory_receipt_identity() {
        let (_directory, plan) = prepared_projection();
        let root = plan.core.root.clone();
        let initial = ledger(&plan);
        let error = execute_with(plan.core, plan.layer, initial, Vec::new(), |step| {
            if step == Step::Readme {
                fs::rename(root.join(".github"), root.join(".retained-github")).unwrap();
                fs::create_dir(root.join(".github")).unwrap();
                fs::rename(
                    root.join(".retained-github/workflows"),
                    root.join(".github/workflows"),
                )
                .unwrap();
            }
            Ok(())
        })
        .unwrap_err();
        assert!(matches!(error.cause, ExecutionCause::File(_)));
        assert_eq!(error.ledger.caller.unwrap().state, FileState::Created);
        assert_eq!(error.ledger.readme[0].state, FileState::Pending);
        assert_eq!(
            fs::read_to_string(root.join("README.md")).unwrap(),
            "> Intro.\n"
        );
    }
}
