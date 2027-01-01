//! Unactivated local installation coordination and read-only decision context.
//!
//! Completed provider observations are supplied by the caller. No lookup, worker,
//! terminal, clipboard, init or enforcement operation starts here. Lexical release
//! inputs permit fixture preparation, not a claim of published distribution.
//! Production dispatch must call `require_production_frontend` before even cwd.
//! The lower private seams exist so local correctness can be tested while that
//! gate stays closed; they are not an argv/environment activation route.

use std::{
    error::Error,
    io,
    path::{Path, PathBuf},
};

use hydragen::{
    LayerManifestDiscovery, LayerManifestFormat,
    badges::{self, files, install, workflow},
    layer_manifest::{self, schema},
};

use crate::{badge_provider, badge_repository};

#[path = "badge_init_plan.rs"]
pub(crate) mod init_plan;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AvailabilityError {
    DistributionUnavailable,
    FrontendIncomplete,
}

pub(crate) fn require_production_frontend() -> Result<workflow::ReleaseParameters, AvailabilityError>
{
    frontend_availability(workflow::production_distribution())
}

// Not a publication-proof constructor. Production callers obtain release
// parameters only from workflow::production_distribution().
fn frontend_availability(
    distribution: Option<workflow::ReleaseParameters>,
) -> Result<workflow::ReleaseParameters, AvailabilityError> {
    match distribution {
        None => Err(AvailabilityError::DistributionUnavailable),
        Some(release) => Ok(release),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExplicitPublicFallbackAuthority {
    NotGranted,
    GrantedForUnavailableDefaultRef,
}

pub(crate) struct AutomaticRequest<'a> {
    pub(crate) release: &'a workflow::ReleaseParameters,
    pub(crate) require_check: install::RequireCheck,
    pub(crate) public_fallback: ExplicitPublicFallbackAuthority,
}

pub(crate) struct ExplicitRequest<'a> {
    pub(crate) release: &'a workflow::ReleaseParameters,
    pub(crate) require_check: install::RequireCheck,
}

/// Original intent target, retained independently of later origin observations.
/// Neither identity data nor cached metadata is authentication or write authority.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OriginalRepositoryIdentity {
    owner: String,
    repository: String,
}

impl OriginalRepositoryIdentity {
    pub(crate) fn owner(&self) -> &str {
        &self.owner
    }

    pub(crate) fn repository(&self) -> &str {
        &self.repository
    }
}

#[derive(Debug)]
pub(crate) struct LocalExplicitObservation {
    root: PathBuf,
    origin: badge_repository::GitHubOrigin,
    preview: ExistingLayerPreview,
    original_repository: OriginalRepositoryIdentity,
}

#[derive(Debug)]
pub(crate) struct ExplicitReadOnlyContext {
    local: LocalExplicitObservation,
    metadata: badge_provider::Metadata,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExplicitReadmeChoice {
    AutomaticOnly,
    ManualHandoff,
    TryAddingAnyway,
}

pub(crate) struct ExplicitChoices<'ctx> {
    context: &'ctx ExplicitReadOnlyContext,
    public_fallback: ExplicitPublicFallbackAuthority,
    readme: ExplicitReadmeChoice,
}

impl ExplicitReadOnlyContext {
    pub(crate) fn automatic_choices(&self) -> ExplicitChoices<'_> {
        ExplicitChoices {
            context: self,
            public_fallback: ExplicitPublicFallbackAuthority::NotGranted,
            readme: ExplicitReadmeChoice::AutomaticOnly,
        }
    }
}

impl ExplicitChoices<'_> {
    pub(crate) fn with_public_fallback_authority(
        mut self,
        authority: ExplicitPublicFallbackAuthority,
    ) -> Self {
        self.public_fallback = authority;
        self
    }

    pub(crate) fn with_readme_choice(mut self, choice: ExplicitReadmeChoice) -> Self {
        self.readme = choice;
        self
    }
}

impl LocalExplicitObservation {
    pub(crate) fn origin(&self) -> &badge_repository::GitHubOrigin {
        &self.origin
    }

    /// Bind a finished provider outcome. This performs no I/O and starts no work.
    pub(crate) fn complete_metadata(
        self,
        outcome: badge_provider::MetadataOutcome,
    ) -> Result<ExplicitReadOnlyContext, PreflightError> {
        let metadata = match outcome {
            badge_provider::MetadataOutcome::Known(metadata) => metadata,
            badge_provider::MetadataOutcome::Unknown(reason) => {
                return Err(PreflightError::Refused(PreflightRefusal::MetadataUnknown(
                    reason,
                )));
            }
            badge_provider::MetadataOutcome::Expired => {
                return Err(PreflightError::Refused(PreflightRefusal::MetadataExpired));
            }
            badge_provider::MetadataOutcome::Cancelled => return Err(PreflightError::Cancelled),
        };
        require_metadata_identity(&self.origin, &metadata).map_err(delivery_failure)?;
        Ok(ExplicitReadOnlyContext {
            local: self,
            metadata,
        })
    }
}

#[derive(Debug)]
pub(crate) struct Observation<T, E> {
    /// Keep every successful discovery, even on failure or if a later observation
    /// no longer shows a duplicate. Rendering/deduplication belongs to the caller.
    pub(crate) discoveries: Vec<LayerManifestDiscovery>,
    pub(crate) result: Result<T, E>,
}

#[derive(Debug)]
pub(crate) struct ExistingLayerPreview {
    root: PathBuf,
    discovery: LayerManifestDiscovery,
    snapshot: files::SourceSnapshot,
    loaded: layer_manifest::LoadedLayerManifest,
}

#[derive(Debug)]
pub(crate) enum PreviewError {
    Schema(schema::Error),
    Discovery(layer_manifest::LayerManifestError),
    File(files::Error),
    Utf8 { path: PathBuf },
    Load(layer_manifest::LayerManifestError),
}

pub(crate) fn inspect_existing_layer(
    root: &Path,
) -> Observation<ExistingLayerPreview, PreviewError> {
    let mut discoveries = Vec::new();
    let result = (|| {
        hydragen::compatibility::ensure_ready().map_err(PreviewError::Schema)?;
        let discovery = layer_manifest::discover(root).map_err(PreviewError::Discovery)?;
        discoveries.push(discovery.clone());
        let candidate = discovery.selected().ok_or_else(|| {
            PreviewError::Discovery(layer_manifest::LayerManifestError::Missing {
                directory: discovery.directory.clone(),
            })
        })?;
        let snapshot = files::read_snapshot(root, &candidate.path, files::MAX_SOURCE_BYTES)
            .map_err(PreviewError::File)?;
        let source = std::str::from_utf8(snapshot.bytes()).map_err(|_| PreviewError::Utf8 {
            path: snapshot.path().to_owned(),
        })?;
        let loaded =
            layer_manifest::parse_source(snapshot.path(), candidate.format, source.to_owned())
                .map_err(PreviewError::Load)?;
        Ok(ExistingLayerPreview {
            root: snapshot.root().to_owned(),
            discovery,
            snapshot,
            loaded,
        })
    })();
    Observation {
        discoveries,
        result,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PublicReference {
    ObservedDefaultBranch(String),
    ConfiguredFutureDefaultBranch(String),
}

impl PublicReference {
    fn name(&self) -> &str {
        match self {
            Self::ObservedDefaultBranch(name) | Self::ConfiguredFutureDefaultBranch(name) => name,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SourceSafety {
    EmptySegment,
    Traversal,
    ConcealedSeparator,
    ControlOrBackslash,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SourceResource {
    UrlBytes,
    DecodePasses,
    WorkBytes,
}

#[derive(Debug)]
pub(crate) enum DeliveryError {
    IdentityMismatch,
    DynamicRequireCheck,
    PublicFallbackConsentRequired { reason: badge_provider::Unknown },
    SourceSafety(SourceSafety),
    Resource(SourceResource),
    Source(badges::Error),
}

#[derive(Debug)]
pub(crate) enum SelectedDelivery {
    Dynamic {
        format: LayerManifestFormat,
        source: badges::PublicSourceUrl,
        reference: PublicReference,
    },
    StoredText {
        reason: install::StoredTextReason,
    },
}

pub(crate) fn select_delivery(
    format: LayerManifestFormat,
    origin: &badge_repository::GitHubOrigin,
    metadata: &badge_provider::Metadata,
    require_check: install::RequireCheck,
    fallback: ExplicitPublicFallbackAuthority,
) -> Result<SelectedDelivery, DeliveryError> {
    require_metadata_identity(origin, metadata)?;
    select_matched_delivery(format, metadata, require_check, fallback)
}

fn require_metadata_identity(
    origin: &badge_repository::GitHubOrigin,
    metadata: &badge_provider::Metadata,
) -> Result<(), DeliveryError> {
    if !origin.owner().eq_ignore_ascii_case(metadata.owner())
        || !origin
            .repository()
            .eq_ignore_ascii_case(metadata.repository())
    {
        return Err(DeliveryError::IdentityMismatch);
    }
    Ok(())
}

fn select_matched_delivery(
    format: LayerManifestFormat,
    metadata: &badge_provider::Metadata,
    require_check: install::RequireCheck,
    fallback: ExplicitPublicFallbackAuthority,
) -> Result<SelectedDelivery, DeliveryError> {
    let reason = if metadata.visibility() == badge_provider::Visibility::NonPublic {
        Some(install::StoredTextReason::NonPublic)
    } else if format == LayerManifestFormat::Jsonc {
        Some(install::StoredTextReason::PublicJsonc)
    } else {
        None
    };
    if let Some(reason) = reason {
        return Ok(SelectedDelivery::StoredText { reason });
    }
    let reference = match metadata.reference() {
        badge_provider::RefEvidence::Observed(name) => {
            PublicReference::ObservedDefaultBranch(name.clone())
        }
        badge_provider::RefEvidence::ConfiguredFuture(name) => {
            PublicReference::ConfiguredFutureDefaultBranch(name.clone())
        }
        badge_provider::RefEvidence::Unavailable(reason) => {
            return match fallback {
                ExplicitPublicFallbackAuthority::NotGranted => {
                    Err(DeliveryError::PublicFallbackConsentRequired { reason: *reason })
                }
                ExplicitPublicFallbackAuthority::GrantedForUnavailableDefaultRef => {
                    Ok(SelectedDelivery::StoredText {
                        reason: install::StoredTextReason::ExplicitlyAuthorisedPublicFallback,
                    })
                }
            };
        }
    };
    if require_check == install::RequireCheck::Requested {
        return Err(DeliveryError::DynamicRequireCheck);
    }
    let source = github_public_source(metadata.owner(), metadata.repository(), &reference, format)?;
    Ok(SelectedDelivery::Dynamic {
        format,
        source,
        reference,
    })
}

const SOURCE_PASSES: usize = 32;
const SOURCE_WORK_BYTES: usize = 2 * 1024 * 1024;

#[derive(Default)]
struct SourceWork {
    bytes: usize,
}

impl SourceWork {
    // Byte-oriented recursive inspection. The original string, not this inspected
    // projection, is encoded for output. Never use lossy UTF-8 decoding.
    fn check_segment(&mut self, original: &[u8]) -> Result<(), DeliveryError> {
        if original.is_empty() {
            return Err(DeliveryError::SourceSafety(SourceSafety::EmptySegment));
        }
        let mut current = original.to_vec();
        for pass in 0..SOURCE_PASSES {
            self.bytes = self.bytes.saturating_add(current.len());
            if self.bytes > SOURCE_WORK_BYTES {
                return Err(DeliveryError::Resource(SourceResource::WorkBytes));
            }
            if current == b"." || current == b".." {
                return Err(DeliveryError::SourceSafety(SourceSafety::Traversal));
            }
            if current
                .iter()
                .any(|byte| byte.is_ascii_control() || *byte == b'\\')
            {
                return Err(DeliveryError::SourceSafety(
                    SourceSafety::ControlOrBackslash,
                ));
            }
            if current.contains(&b'/')
                || (pass != 0 && current.iter().any(|byte| matches!(byte, b'?' | b'#')))
            {
                return Err(DeliveryError::SourceSafety(
                    SourceSafety::ConcealedSeparator,
                ));
            }
            let mut decoded = Vec::with_capacity(current.len());
            let mut index = 0;
            let mut changed = false;
            while index < current.len() {
                if current[index] == b'%'
                    && let (Some(high), Some(low)) = (
                        current.get(index + 1).and_then(|byte| hex(*byte)),
                        current.get(index + 2).and_then(|byte| hex(*byte)),
                    )
                {
                    decoded.push(high * 16 + low);
                    index += 3;
                    changed = true;
                } else {
                    decoded.push(current[index]);
                    index += 1;
                }
            }
            if !changed {
                return Ok(());
            }
            current = decoded;
        }
        Err(DeliveryError::Resource(SourceResource::DecodePasses))
    }
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn github_public_source(
    owner: &str,
    repository: &str,
    reference: &PublicReference,
    format: LayerManifestFormat,
) -> Result<badges::PublicSourceUrl, DeliveryError> {
    // Source URL route follows GitHub's github-mcp-server raw client construction
    // (pkg/raw/raw.go and its mocked raw_test.go), preserving slash-separated refs.
    // Those sources establish construction evidence, NOT live Unicode/percent
    // routing, branch existence, pushed files, anonymous service or image proof.
    let raw_len = owner
        .len()
        .saturating_add(repository.len())
        .saturating_add(reference.name().len())
        .saturating_add(format.filename().len())
        .saturating_add("https://raw.githubusercontent.com///refs/heads/".len());
    if raw_len > badges::MAX_URL_BYTES {
        return Err(DeliveryError::Resource(SourceResource::UrlBytes));
    }
    let mut work = SourceWork::default();
    work.check_segment(owner.as_bytes())?;
    work.check_segment(repository.as_bytes())?;
    for segment in reference.name().split('/') {
        work.check_segment(segment.as_bytes())?;
    }
    work.check_segment(format.filename().as_bytes())?;
    let mut url = url::Url::parse("https://raw.githubusercontent.com/")
        .expect("fixed public source base is a hierarchical HTTPS URL");
    {
        let mut path = url.path_segments_mut().expect("fixed HTTPS base");
        path.pop_if_empty()
            .push(owner)
            .push(repository)
            .push("refs")
            .push("heads");
        for segment in reference.name().split('/') {
            path.push(segment);
        }
        path.push(format.filename());
    }
    if url.as_str().len() > badges::MAX_URL_BYTES {
        return Err(DeliveryError::Resource(SourceResource::UrlBytes));
    }
    badges::PublicSourceUrl::parse_shape(url.as_str()).map_err(DeliveryError::Source)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChangedComponent {
    Root,
    SelectedPath,
    Format,
    Bytes,
    Declaration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MissingObservation {
    Discovery,
    ExistingLayerSnapshot,
}

#[derive(Debug)]
pub(crate) enum PreflightRefusal {
    Origin(badge_repository::Error),
    Layer(PreviewError),
    MetadataUnknown(badge_provider::Unknown),
    MetadataExpired,
    Delivery(DeliveryError),
    Local(install::PrepareError),
    /// Keep the attributed hard cause as well as the failed observation binding.
    LocalWithObservation {
        source: install::PrepareError,
        observation: Box<PreflightError>,
    },
    ChangedObservation {
        component: ChangedComponent,
    },
    MissingObservation {
        component: MissingObservation,
    },
}

#[derive(Debug)]
pub(crate) enum PreflightFatal {
    Schema(schema::Error),
    Invariant(&'static str),
}

#[derive(Debug)]
pub(crate) enum PreflightError {
    Refused(PreflightRefusal),
    Fatal(PreflightFatal),
    Cancelled,
}

// Follow typed sources, not rendered English. These are maintained, finite error
// chains; preserve the full original refusal unless a bundled setup error exists.
fn setup_cause(mut error: &(dyn Error + 'static)) -> Option<schema::Error> {
    loop {
        if let Some(error @ schema::Error::Setup { .. }) = error.downcast_ref::<schema::Error>() {
            return Some(error.clone());
        }
        error = error.source()?;
    }
}

fn preview_failure(error: PreviewError) -> PreflightError {
    let setup = match &error {
        PreviewError::Schema(error) => setup_cause(error),
        PreviewError::Discovery(error) | PreviewError::Load(error) => setup_cause(error),
        PreviewError::File(error) => setup_cause(error),
        PreviewError::Utf8 { .. } => None,
    };
    match setup {
        Some(error) => PreflightError::Fatal(PreflightFatal::Schema(error)),
        None => PreflightError::Refused(PreflightRefusal::Layer(error)),
    }
}

fn local_failure(error: install::PrepareError) -> PreflightError {
    match setup_cause(&error) {
        Some(error) => PreflightError::Fatal(PreflightFatal::Schema(error)),
        None => PreflightError::Refused(PreflightRefusal::Local(error)),
    }
}

fn delivery_failure(error: DeliveryError) -> PreflightError {
    if let DeliveryError::Source(source) = &error
        && let Some(error) = setup_cause(source)
    {
        return PreflightError::Fatal(PreflightFatal::Schema(error));
    }
    PreflightError::Refused(PreflightRefusal::Delivery(error))
}

fn changed(component: ChangedComponent) -> PreflightError {
    PreflightError::Refused(PreflightRefusal::ChangedObservation { component })
}

#[derive(Debug)]
pub(crate) struct RepositoryDisclosure {
    pub(crate) owner: String,
    pub(crate) repository: String,
    pub(crate) visibility: badge_provider::Visibility,
    pub(crate) metadata_sources: Vec<badge_provider::Source>,
}

#[derive(Debug)]
pub(crate) enum DeliveryDisclosure {
    /// Shields will read this public layer manifest. Its user-managed source
    /// must be committed/pushed for the image to reflect local edits; neither
    /// the source file nor image was fetched here, and caching can delay updates.
    Dynamic {
        source: badges::PublicSourceUrl,
        reference: PublicReference,
    },
    /// Only requirement/icon/style parameters, never private source or source
    /// credentials, reach Shields. The caller is a read-only consistency check:
    /// authors refresh locally; installed files prove no CI execution.
    StoredText { reason: install::StoredTextReason },
}

#[derive(Debug)]
pub(crate) struct Disclosure {
    pub(crate) repository: RepositoryDisclosure,
    pub(crate) format: LayerManifestFormat,
    pub(crate) delivery: DeliveryDisclosure,
    /// Exact paths/preserved pin and initial state, not blanket write authority.
    pub(crate) files: install::Disclosure,
}

#[derive(Debug)]
pub(crate) struct PreparedAutomatic {
    plan: install::PreparedExisting,
    disclosure: Disclosure,
}

#[derive(Debug)]
pub(crate) struct PreparedExplicit {
    plan: install::PreparedExisting,
    disclosure: Disclosure,
    original_repository: OriginalRepositoryIdentity,
}

impl PreparedExplicit {
    pub(crate) fn root(&self) -> &Path {
        self.plan.layer_manifest_snapshot().root()
    }

    pub(crate) fn disclosure(&self) -> &Disclosure {
        &self.disclosure
    }
    pub(crate) fn original_repository(&self) -> &OriginalRepositoryIdentity {
        &self.original_repository
    }
    pub(crate) fn into_parts(
        self,
    ) -> (
        install::PreparedExisting,
        Disclosure,
        OriginalRepositoryIdentity,
    ) {
        (self.plan, self.disclosure, self.original_repository)
    }
}

#[derive(Debug)]
pub(crate) enum ExplicitPreparation {
    Ready(PreparedExplicit),
    NeedsPublicFallback { reason: badge_provider::Unknown },
    NeedsReadmeDecision { handoff: install::ManualHandoff },
}

impl PreparedAutomatic {
    pub(crate) fn disclosure(&self) -> &Disclosure {
        &self.disclosure
    }
}

fn bind_discovery(
    preview: &ExistingLayerPreview,
    aggregate: &LayerManifestDiscovery,
) -> Result<(), PreflightError> {
    if preview.discovery.directory != preview.root
        || preview.snapshot.root() != preview.root
        || aggregate.directory != preview.root
    {
        return Err(changed(ChangedComponent::Root));
    }
    let earlier = preview.discovery.selected();
    let later = aggregate.selected();
    if earlier.map(|value| &value.path) != later.map(|value| &value.path)
        || later.map(|value| value.path.as_path()) != Some(preview.snapshot.path())
        || preview.loaded.path != preview.snapshot.path()
    {
        return Err(changed(ChangedComponent::SelectedPath));
    }
    if earlier.map(|value| value.format) != later.map(|value| value.format)
        || later.map(|value| value.format) != Some(preview.loaded.format)
    {
        return Err(changed(ChangedComponent::Format));
    }
    Ok(())
}

fn bind_preview(
    preview: &ExistingLayerPreview,
    plan: &install::PreparedExisting,
) -> Result<(), PreflightError> {
    bind_discovery(preview, plan.layer_manifest_discovery())?;
    if plan.layer_manifest_snapshot().root() != preview.root {
        return Err(changed(ChangedComponent::Root));
    }
    if plan.layer_manifest_snapshot().path() != preview.snapshot.path() {
        return Err(changed(ChangedComponent::SelectedPath));
    }
    if plan.layer_manifest_snapshot().bytes() != preview.snapshot.bytes()
        || preview.loaded.source.as_bytes() != preview.snapshot.bytes()
    {
        return Err(changed(ChangedComponent::Bytes));
    }
    if plan.declaration() != preview.loaded.compatibility {
        return Err(changed(ChangedComponent::Declaration));
    }
    Ok(())
}

fn missing(component: MissingObservation) -> PreflightError {
    PreflightError::Refused(PreflightRefusal::MissingObservation { component })
}

fn bind_aggregate_observation<T>(
    local: &LocalExplicitObservation,
    aggregate: &install::Preparation<T>,
) -> Result<(), PreflightError> {
    // A real setup failure always wins, including when evidence is missing.
    if let Err(error) = &aggregate.result
        && let Some(error) = setup_cause(error)
    {
        return Err(PreflightError::Fatal(PreflightFatal::Schema(error)));
    }
    let preview = &local.preview;
    if local.root != preview.root || local.root != preview.snapshot.root() {
        return Err(changed(ChangedComponent::Root));
    }
    let discovery = aggregate
        .layer_manifest_discovery
        .as_ref()
        .ok_or_else(|| missing(MissingObservation::Discovery))?;
    let snapshot = aggregate
        .existing_layer_snapshot()
        .ok_or_else(|| missing(MissingObservation::ExistingLayerSnapshot))?;
    bind_discovery(preview, discovery)?;
    if snapshot.root() != local.root {
        return Err(changed(ChangedComponent::Root));
    }
    if snapshot.path() != preview.snapshot.path()
        || discovery.selected().map(|selected| selected.path.as_path()) != Some(snapshot.path())
    {
        return Err(changed(ChangedComponent::SelectedPath));
    }
    if snapshot.bytes() != preview.snapshot.bytes()
        || preview.loaded.source.as_bytes() != preview.snapshot.bytes()
    {
        return Err(changed(ChangedComponent::Bytes));
    }
    Ok(())
}

pub(crate) fn inspect_explicit_local_with(
    root: &Path,
    inspect_origin: impl FnOnce(
        &Path,
    ) -> Result<badge_repository::GitHubOrigin, badge_repository::Error>,
    inspect_layer: impl FnOnce(&Path) -> Observation<ExistingLayerPreview, PreviewError>,
) -> Observation<LocalExplicitObservation, PreflightError> {
    // Suppliers concern this exact root. Validated origin data alone does not
    // prove that an arbitrary layer belongs to that repository.
    let mut discoveries = Vec::new();
    let result = (|| {
        let origin = inspect_origin(root)
            .map_err(|error| PreflightError::Refused(PreflightRefusal::Origin(error)))?;
        let observed = inspect_layer(root);
        discoveries.extend(observed.discoveries);
        let preview = observed.result.map_err(preview_failure)?;
        if preview.root != preview.snapshot.root() || preview.root != root {
            return Err(PreflightError::Fatal(PreflightFatal::Invariant(
                "The operational preview belongs to a different repository directory.",
            )));
        }
        // Also refuse inconsistent supplier-owned selection/format/bytes before
        // a later caller could start metadata preparation for this observation.
        bind_discovery(&preview, &preview.discovery)?;
        if preview.loaded.source.as_bytes() != preview.snapshot.bytes() {
            return Err(changed(ChangedComponent::Bytes));
        }
        let original_repository = OriginalRepositoryIdentity {
            owner: origin.owner().to_owned(),
            repository: origin.repository().to_owned(),
        };
        Ok(LocalExplicitObservation {
            root: root.to_owned(),
            origin,
            preview,
            original_repository,
        })
    })();
    Observation {
        discoveries,
        result,
    }
}

pub(crate) fn prepare_existing_with(
    root: &Path,
    request: AutomaticRequest<'_>,
    inspect_origin: impl FnOnce(
        &Path,
    ) -> Result<badge_repository::GitHubOrigin, badge_repository::Error>,
    inspect_layer: impl FnOnce(&Path) -> Observation<ExistingLayerPreview, PreviewError>,
    completed_metadata: impl FnOnce(&badge_repository::GitHubOrigin) -> badge_provider::MetadataOutcome,
) -> Observation<PreparedAutomatic, PreflightError> {
    let observed = inspect_explicit_local_with(root, inspect_origin, inspect_layer);
    let mut discoveries = observed.discoveries;
    let result = (|| {
        let local = observed.result?;
        let metadata = completed_metadata(local.origin());
        let context = local.complete_metadata(metadata)?;
        let prepared = prepare_explicit(
            ExplicitRequest {
                release: request.release,
                require_check: request.require_check,
            },
            context
                .automatic_choices()
                .with_public_fallback_authority(request.public_fallback),
        );
        discoveries.extend(prepared.discoveries);
        match prepared.result? {
            ExplicitPreparation::Ready(prepared) => Ok(PreparedAutomatic {
                plan: prepared.plan,
                disclosure: prepared.disclosure,
            }),
            ExplicitPreparation::NeedsPublicFallback { reason } => Err(delivery_failure(
                DeliveryError::PublicFallbackConsentRequired { reason },
            )),
            ExplicitPreparation::NeedsReadmeDecision { handoff } => Err(local_failure(
                install::PrepareError::ManualRequired(handoff),
            )),
        }
    })();
    Observation {
        discoveries,
        result,
    }
}

pub(crate) fn prepare_explicit(
    request: ExplicitRequest<'_>,
    choices: ExplicitChoices<'_>,
) -> Observation<ExplicitPreparation, PreflightError> {
    let context = choices.context;
    let local = &context.local;
    let preview = &local.preview;
    let metadata = &context.metadata;
    let mut discoveries = Vec::new();
    let result = (|| {
        let selected = match select_delivery(
            preview.loaded.format,
            &local.origin,
            metadata,
            request.require_check,
            choices.public_fallback,
        ) {
            Ok(selected) => selected,
            Err(DeliveryError::PublicFallbackConsentRequired { reason }) => {
                return Ok(ExplicitPreparation::NeedsPublicFallback { reason });
            }
            Err(error) => return Err(delivery_failure(error)),
        };
        let delivery = match &selected {
            SelectedDelivery::Dynamic { format, source, .. } => install::Delivery::Dynamic {
                format: *format,
                source,
            },
            SelectedDelivery::StoredText { reason } => install::Delivery::StoredText {
                reason: *reason,
                release: request.release,
            },
        };
        let (manual, placement_authority) = match choices.readme {
            ExplicitReadmeChoice::AutomaticOnly => (
                install::ManualAuthority::AutomaticOnly,
                badges::placement::PlacementAuthority::AutomaticOnly,
            ),
            ExplicitReadmeChoice::ManualHandoff => (
                install::ManualAuthority::ExplicitManualHandoff,
                badges::placement::PlacementAuthority::AutomaticOnly,
            ),
            ExplicitReadmeChoice::TryAddingAnyway => (
                install::ManualAuthority::AutomaticOnly,
                badges::placement::PlacementAuthority::TryAddingAnyway,
            ),
        };
        let aggregate = install::prepare_existing(
            &local.root,
            install::Request {
                delivery,
                require_check: request.require_check,
                manual,
                placement_authority,
                corroborated_repository_name: Some(metadata.display_name()),
            },
        );
        if let Some(discovery) = &aggregate.layer_manifest_discovery {
            discoveries.push(discovery.clone());
        }
        finish_explicit_preparation(context, selected, aggregate)
    })();
    Observation {
        discoveries,
        result,
    }
}

fn finish_explicit_preparation(
    context: &ExplicitReadOnlyContext,
    selected: SelectedDelivery,
    aggregate: install::Preparation<install::PreparedExisting>,
) -> Result<ExplicitPreparation, PreflightError> {
    let binding = bind_aggregate_observation(&context.local, &aggregate);
    // Fatal setup wins over all ordinary hard causes or observation mismatches.
    if matches!(&binding, Err(PreflightError::Fatal(_))) {
        return Err(binding.unwrap_err());
    }
    let plan = match aggregate.result {
        Ok(plan) => {
            binding?;
            bind_preview(&context.local.preview, &plan)?;
            plan
        }
        Err(install::PrepareError::ManualRequired(handoff)) => {
            binding?;
            return Ok(ExplicitPreparation::NeedsReadmeDecision { handoff });
        }
        Err(source) => {
            return Err(match binding {
                Ok(()) => local_failure(source),
                Err(observation) => {
                    PreflightError::Refused(PreflightRefusal::LocalWithObservation {
                        source,
                        observation: Box::new(observation),
                    })
                }
            });
        }
    };
    let metadata = &context.metadata;
    let disclosure = Disclosure {
        repository: RepositoryDisclosure {
            owner: metadata.owner().to_owned(),
            repository: metadata.repository().to_owned(),
            visibility: metadata.visibility(),
            metadata_sources: metadata.sources().to_owned(),
        },
        format: context.local.preview.loaded.format,
        delivery: match selected {
            SelectedDelivery::Dynamic {
                source, reference, ..
            } => DeliveryDisclosure::Dynamic { source, reference },
            SelectedDelivery::StoredText { reason } => DeliveryDisclosure::StoredText { reason },
        },
        files: plan.disclosure(),
    };
    Ok(ExplicitPreparation::Ready(PreparedExplicit {
        plan,
        disclosure,
        original_repository: context.local.original_repository.clone(),
    }))
}

#[derive(Debug)]
pub(crate) struct AutomaticCompletion {
    pub(crate) installed: install::Installed,
    pub(crate) disclosure: Disclosure,
}

#[derive(Debug)]
pub(crate) enum ExecutionFailure {
    /// No managed write was attempted by this coordinator.
    Disclosure { source: io::Error },
    /// The original aggregate failure includes its actual, possibly partial ledger.
    Local(install::ExecutionError),
}

pub(crate) fn execute_automatic(
    prepared: PreparedAutomatic,
    disclose: impl FnOnce(&Disclosure) -> io::Result<()>,
) -> Result<AutomaticCompletion, ExecutionFailure> {
    disclose(&prepared.disclosure).map_err(|source| ExecutionFailure::Disclosure { source })?;
    complete_execution(
        prepared.disclosure,
        install::execute_existing(prepared.plan),
    )
}

fn complete_execution(
    disclosure: Disclosure,
    result: Result<install::Installed, install::ExecutionError>,
) -> Result<AutomaticCompletion, ExecutionFailure> {
    let installed = result.map_err(ExecutionFailure::Local)?;
    Ok(AutomaticCompletion {
        installed,
        disclosure,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::{cell::Cell, fs};

    // The origin helper must use the existing private effective-origin parser.
    // No fixture below invokes Git, gh, curl, clipboard or a project executable.
    fn origin_for(owner: &str, repository: &str) -> badge_repository::GitHubOrigin {
        badge_repository::fixture_origin(
            format!("https://github.com/{owner}/{repository}.git\n").as_bytes(),
        )
        .unwrap()
    }

    fn origin() -> badge_repository::GitHubOrigin {
        origin_for("team", "repo")
    }

    fn metadata(
        owner: &str,
        repository: &str,
        public: bool,
        branch: Option<&str>,
        source: badge_provider::Source,
    ) -> badge_provider::Metadata {
        let origin = origin_for(owner, repository);
        let document = match source {
            badge_provider::Source::GitHubCli => json!({
                "data": {"repository": {
                    "owner": {"login": owner},
                    "name": repository,
                    "nameWithOwner": format!("{owner}/{repository}"),
                    "visibility": if public { "PUBLIC" } else { "PRIVATE" },
                    "isPrivate": !public,
                    "isEmpty": false,
                    "defaultBranchRef": branch.map(|name| json!({"name": name})),
                }},
            }),
            badge_provider::Source::AnonymousRest => json!({
                "owner": {"login": owner},
                "name": repository,
                "full_name": format!("{owner}/{repository}"),
                "visibility": if public { "public" } else { "private" },
                "private": !public,
                "default_branch": branch,
            }),
        };
        badge_provider::fixture_metadata(&origin, source, &document.to_string()).unwrap()
    }

    fn known(public: bool, branch: Option<&str>) -> badge_provider::MetadataOutcome {
        badge_provider::MetadataOutcome::Known(metadata(
            "team",
            "repo",
            public,
            branch,
            badge_provider::Source::GitHubCli,
        ))
    }

    fn release() -> workflow::ReleaseParameters {
        // Lexical fixture parameters only. No publication/tag availability claim.
        workflow::ReleaseParameters::new(
            "0.1.0",
            "0.1.0",
            "1234567890abcdef1234567890abcdef12345678",
        )
        .unwrap()
    }

    fn request(release: &workflow::ReleaseParameters) -> AutomaticRequest<'_> {
        AutomaticRequest {
            release,
            require_check: install::RequireCheck::Omitted,
            public_fallback: ExplicitPublicFallbackAuthority::NotGranted,
        }
    }

    fn explicit_request(release: &workflow::ReleaseParameters) -> ExplicitRequest<'_> {
        ExplicitRequest {
            release,
            require_check: install::RequireCheck::Omitted,
        }
    }

    fn local(fixture: &Fixture) -> LocalExplicitObservation {
        inspect_explicit_local_with(fixture.root(), |_| Ok(origin()), inspect_existing_layer)
            .result
            .unwrap()
    }

    fn context(fixture: &Fixture, public: bool, branch: Option<&str>) -> ExplicitReadOnlyContext {
        local(fixture)
            .complete_metadata(known(public, branch))
            .unwrap()
    }

    fn stored_aggregate(
        fixture: &Fixture,
        release: &workflow::ReleaseParameters,
    ) -> install::Preparation<install::PreparedExisting> {
        install::prepare_existing(
            fixture.root(),
            install::Request {
                delivery: install::Delivery::StoredText {
                    reason: install::StoredTextReason::NonPublic,
                    release,
                },
                require_check: install::RequireCheck::Omitted,
                manual: install::ManualAuthority::AutomaticOnly,
                placement_authority: badges::placement::PlacementAuthority::AutomaticOnly,
                corroborated_repository_name: Some("repo"),
            },
        )
    }

    fn stored_selection() -> SelectedDelivery {
        SelectedDelivery::StoredText {
            reason: install::StoredTextReason::NonPublic,
        }
    }

    struct Fixture {
        directory: tempfile::TempDir,
        format: LayerManifestFormat,
        original_layer: Vec<u8>,
    }

    impl Fixture {
        fn new(format: LayerManifestFormat) -> Self {
            // Safe-path APIs deliberately reject platform aliases such as /var.
            let parent = std::env::temp_dir().canonicalize().unwrap();
            let directory = tempfile::tempdir_in(parent).unwrap();
            let original_layer = layer_manifest::encode_metadata(
                &hydragen::Metadata {
                    name: "example".into(),
                    author: None,
                    description: None,
                },
                format,
            )
            .unwrap();
            fs::write(directory.path().join(format.filename()), &original_layer).unwrap();
            fs::write(
                directory.path().join("README.md"),
                "# Example\n\nOrdinary prose.\n",
            )
            .unwrap();
            Self {
                directory,
                format,
                original_layer,
            }
        }

        fn root(&self) -> &Path {
            self.directory.path()
        }

        fn layer(&self) -> PathBuf {
            self.root().join(self.format.filename())
        }

        fn prepare(
            &self,
            request: AutomaticRequest<'_>,
            outcome: badge_provider::MetadataOutcome,
        ) -> Observation<PreparedAutomatic, PreflightError> {
            prepare_existing_with(
                self.root(),
                request,
                |_| Ok(origin()),
                inspect_existing_layer,
                |_| outcome,
            )
        }

        fn assert_layer_unchanged(&self) {
            assert_eq!(fs::read(self.layer()).unwrap(), self.original_layer);
        }

        fn assert_no_badge_writes(&self) {
            self.assert_layer_unchanged();
            assert_eq!(
                fs::read_to_string(self.root().join("README.md")).unwrap(),
                "# Example\n\nOrdinary prose.\n"
            );
            assert!(!self.root().join(workflow::CALLER_PATH).exists());
            assert!(!self.root().join(".github").exists());
        }
    }

    fn expect_changed(
        result: Result<PreparedAutomatic, PreflightError>,
        component: ChangedComponent,
    ) {
        assert!(
            matches!(
                &result,
                Err(PreflightError::Refused(PreflightRefusal::ChangedObservation {
                    component: actual,
                })) if *actual == component
            ),
            "expected ChangedObservation({component:?}), got {result:?}"
        );
    }

    #[test]
    fn production_gate_rejects_actual_none_and_preserves_supplied_release() {
        assert!(matches!(
            require_production_frontend(),
            Err(AvailabilityError::DistributionUnavailable)
        ));
        assert!(matches!(
            frontend_availability(None),
            Err(AvailabilityError::DistributionUnavailable)
        ));
        let expected = release();
        assert_eq!(frontend_availability(Some(expected.clone())), Ok(expected));
        let callbacks = Cell::new(0);
        let result = require_production_frontend().map(|_| {
            callbacks.set(callbacks.get() + 1);
            panic!("cwd/operational callbacks must not run");
        });
        assert!(result.is_err());
        assert_eq!(callbacks.get(), 0);
    }

    #[test]
    fn all_formats_select_from_positive_visibility_not_origin_transport() {
        let origin = origin();
        for format in LayerManifestFormat::ALL {
            for public in [false, true] {
                let metadata = metadata(
                    "TEAM",
                    "REPO",
                    public,
                    Some("release/Next"),
                    badge_provider::Source::GitHubCli,
                );
                let selected = select_delivery(
                    format,
                    &origin,
                    &metadata,
                    install::RequireCheck::Omitted,
                    ExplicitPublicFallbackAuthority::NotGranted,
                )
                .unwrap();
                match selected {
                    SelectedDelivery::StoredText { reason } if !public => {
                        assert_eq!(reason, install::StoredTextReason::NonPublic);
                    }
                    SelectedDelivery::StoredText { reason } => {
                        assert_eq!(format, LayerManifestFormat::Jsonc);
                        assert_eq!(reason, install::StoredTextReason::PublicJsonc);
                    }
                    SelectedDelivery::Dynamic {
                        format: actual,
                        source,
                        reference,
                    } => {
                        assert!(public);
                        assert_ne!(format, LayerManifestFormat::Jsonc);
                        assert_eq!(actual, format);
                        assert_eq!(
                            reference,
                            PublicReference::ObservedDefaultBranch("release/Next".into())
                        );
                        assert_eq!(
                            source.as_url().as_str(),
                            format!(
                                "https://raw.githubusercontent.com/team/repo/refs/heads/release/Next/{}",
                                format.filename()
                            )
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn mismatched_metadata_identity_refuses_even_private_or_jsonc() {
        for (owner, repo) in [("different", "repo"), ("team", "different")] {
            for format in LayerManifestFormat::ALL {
                let metadata =
                    metadata(owner, repo, false, None, badge_provider::Source::GitHubCli);
                assert!(matches!(
                    select_delivery(
                        format,
                        &origin(),
                        &metadata,
                        install::RequireCheck::Omitted,
                        ExplicitPublicFallbackAuthority::GrantedForUnavailableDefaultRef,
                    ),
                    Err(DeliveryError::IdentityMismatch)
                ));
            }
        }
    }

    #[test]
    fn configured_future_ref_remains_distinct_and_no_default_is_invented() {
        let metadata = metadata(
            "team",
            "repo",
            true,
            Some("new/default"),
            badge_provider::Source::AnonymousRest,
        );
        assert!(matches!(
            select_delivery(
                LayerManifestFormat::Yaml,
                &origin(),
                &metadata,
                install::RequireCheck::Omitted,
                ExplicitPublicFallbackAuthority::NotGranted,
            ),
            Ok(SelectedDelivery::Dynamic {
                reference: PublicReference::ConfiguredFutureDefaultBranch(name), ..
            }) if name == "new/default"
        ));
        let no_ref = metadata_for_missing_ref();
        assert!(matches!(
            select_delivery(
                LayerManifestFormat::Json,
                &origin(),
                &no_ref,
                install::RequireCheck::Omitted,
                ExplicitPublicFallbackAuthority::NotGranted,
            ),
            Err(DeliveryError::PublicFallbackConsentRequired {
                reason: badge_provider::Unknown::Reference,
            })
        ));
    }

    fn metadata_for_missing_ref() -> badge_provider::Metadata {
        metadata(
            "team",
            "repo",
            true,
            None,
            badge_provider::Source::GitHubCli,
        )
    }

    #[test]
    fn public_fallback_needs_its_own_grant_and_cannot_override_usable_dynamic() {
        for require_check in [
            install::RequireCheck::Omitted,
            install::RequireCheck::Requested,
        ] {
            assert!(matches!(
                select_delivery(
                    LayerManifestFormat::Yaml,
                    &origin(),
                    &metadata_for_missing_ref(),
                    require_check,
                    ExplicitPublicFallbackAuthority::NotGranted,
                ),
                Err(DeliveryError::PublicFallbackConsentRequired { .. })
            ));
            assert!(matches!(
                select_delivery(
                    LayerManifestFormat::Yaml,
                    &origin(),
                    &metadata_for_missing_ref(),
                    require_check,
                    ExplicitPublicFallbackAuthority::GrantedForUnavailableDefaultRef,
                ),
                Ok(SelectedDelivery::StoredText {
                    reason: install::StoredTextReason::ExplicitlyAuthorisedPublicFallback,
                })
            ));
        }
        let metadata = metadata(
            "team",
            "repo",
            true,
            Some("trunk"),
            badge_provider::Source::GitHubCli,
        );
        assert!(matches!(
            select_delivery(
                LayerManifestFormat::Yaml,
                &origin(),
                &metadata,
                install::RequireCheck::Omitted,
                ExplicitPublicFallbackAuthority::GrantedForUnavailableDefaultRef,
            ),
            Ok(SelectedDelivery::Dynamic { .. })
        ));
        assert!(matches!(
            select_delivery(
                LayerManifestFormat::Yaml,
                &origin(),
                &metadata,
                install::RequireCheck::Requested,
                ExplicitPublicFallbackAuthority::GrantedForUnavailableDefaultRef,
            ),
            Err(DeliveryError::DynamicRequireCheck)
        ));
    }

    #[test]
    fn source_route_preserves_slashes_unicode_case_percent_and_delimiters() {
        let reference =
            PublicReference::ObservedDefaultBranch("release/é%literal?#/Next+build".into());
        for format in LayerManifestFormat::ALL {
            let source = github_public_source("Team", "RePo", &reference, format).unwrap();
            assert_eq!(
                source.as_url().as_str(),
                format!(
                    "https://raw.githubusercontent.com/Team/RePo/refs/heads/release/%C3%A9%25literal%3F%23/Next+build/{}",
                    format.filename()
                )
            );
            assert!(source.as_url().query().is_none());
            assert!(source.as_url().fragment().is_none());
            assert!(source.as_url().username().is_empty());
            if format != LayerManifestFormat::Jsonc {
                let badge = badges::public_dynamic(format, &source, badges::Style::Flat).unwrap();
                let embedded = badge
                    .as_url()
                    .query_pairs()
                    .find(|(key, _)| key == "url")
                    .unwrap()
                    .1
                    .into_owned();
                assert_eq!(embedded, source.as_url().as_str());
                assert!(badge.as_str().contains("%25C3%25A9%2525literal%253F%2523"));
            }
        }
    }

    #[test]
    fn source_inspection_refuses_recursive_traversal_and_concealed_separators() {
        for branch in [
            ".",
            "..",
            "part/../next",
            "%2e%2E",
            "%252e%252e",
            "part%2Fnext",
            "part%252fnext",
            "part%5cnext",
            "part%00next",
            "part%250anext",
            "part%3fnext",
            "part%23next",
            "/leading",
            "trailing/",
            "empty//segment",
        ] {
            let result = github_public_source(
                "team",
                "repo",
                &PublicReference::ObservedDefaultBranch(branch.into()),
                LayerManifestFormat::Yaml,
            );
            assert!(
                matches!(result, Err(DeliveryError::SourceSafety(_))),
                "{branch}: {result:?}"
            );
        }
    }

    #[test]
    fn recursive_inspection_is_byte_oriented_and_does_not_rewrite_output() {
        let reference = PublicReference::ObservedDefaultBranch("%FF/%41".into());
        let source =
            github_public_source("team", "repo", &reference, LayerManifestFormat::Yaml).unwrap();
        assert_eq!(
            source.as_url().path(),
            "/team/repo/refs/heads/%25FF/%2541/layer.yaml"
        );
        let composed = github_public_source(
            "team",
            "repo",
            &PublicReference::ObservedDefaultBranch("é".into()),
            LayerManifestFormat::Yaml,
        )
        .unwrap();
        let decomposed = github_public_source(
            "team",
            "repo",
            &PublicReference::ObservedDefaultBranch("e\u{301}".into()),
            LayerManifestFormat::Yaml,
        )
        .unwrap();
        assert_ne!(composed, decomposed, "Unicode spelling is never normalised");
    }

    #[test]
    fn source_decode_pass_work_and_url_budgets_are_typed() {
        let deeply_escaped = format!("%{}41", "25".repeat(SOURCE_PASSES));
        assert!(matches!(
            github_public_source(
                "team",
                "repo",
                &PublicReference::ObservedDefaultBranch(deeply_escaped),
                LayerManifestFormat::Yaml,
            ),
            Err(DeliveryError::Resource(SourceResource::DecodePasses))
        ));
        // Direct budget seam establishes aggregate accounting without inventing
        // a Git or layer validity limit or requiring giant real provider input.
        let mut work = SourceWork {
            bytes: SOURCE_WORK_BYTES - 1,
        };
        assert!(matches!(
            work.check_segment(b"ab"),
            Err(DeliveryError::Resource(SourceResource::WorkBytes))
        ));
        for branch in ["a".repeat(badges::MAX_URL_BYTES), "é".repeat(20_000)] {
            assert!(matches!(
                github_public_source(
                    "team",
                    "repo",
                    &PublicReference::ObservedDefaultBranch(branch),
                    LayerManifestFormat::Yaml,
                ),
                Err(DeliveryError::Resource(SourceResource::UrlBytes))
            ));
        }
    }

    #[test]
    fn recursive_inspection_accepts_its_last_complete_pass_without_rewriting() {
        let mut segment = "A".to_owned();
        for _ in 0..SOURCE_PASSES - 1 {
            segment = segment.replace('%', "%25");
            if !segment.starts_with('%') {
                segment = "%41".into();
            }
        }
        let reference = PublicReference::ObservedDefaultBranch(segment.clone());
        let source =
            github_public_source("team", "repo", &reference, LayerManifestFormat::Yaml).unwrap();
        assert!(
            source
                .as_url()
                .path()
                .contains(&segment.replace('%', "%25"))
        );
        let mut work = SourceWork {
            bytes: SOURCE_WORK_BYTES - 2,
        };
        work.check_segment(b"ab").unwrap();
        assert_eq!(work.bytes, SOURCE_WORK_BYTES);
    }

    #[test]
    fn origin_refusal_never_invokes_layer_or_metadata_callbacks() {
        let release = release();
        let observation = prepare_existing_with(
            Path::new("/never-read"),
            request(&release),
            |_| {
                Err(badge_repository::Error::Ineligible(
                    badge_repository::Ineligible::MissingOrigin,
                ))
            },
            |_| panic!("origin failure must precede layer callback"),
            |_| panic!("origin failure must precede metadata callback"),
        );
        assert!(observation.discoveries.is_empty());
        assert!(matches!(
            observation.result,
            Err(PreflightError::Refused(PreflightRefusal::Origin(_)))
        ));
    }

    #[test]
    fn operational_preview_failure_precedes_metadata_and_retains_duplicates() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        fs::write(fixture.layer(), "name: example\nhydragen: '=99.0.0'\n").unwrap();
        fs::write(fixture.root().join("layer.json"), "not parsed").unwrap();
        let release = release();
        let observation = prepare_existing_with(
            fixture.root(),
            request(&release),
            |_| Ok(origin()),
            inspect_existing_layer,
            |_| panic!("unsupported operational layer must not acquire metadata"),
        );
        assert_eq!(observation.discoveries.len(), 1);
        assert!(observation.discoveries[0].has_duplicates());
        assert!(matches!(
            observation.result,
            Err(PreflightError::Refused(PreflightRefusal::Layer(
                PreviewError::Load(layer_manifest::LayerManifestError::Compatibility { .. })
            )))
        ));
    }

    #[test]
    fn preview_is_selected_only_strict_utf8_and_bounded() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        fs::write(fixture.root().join("layer.json"), b"{ broken").unwrap();
        assert!(inspect_existing_layer(fixture.root()).result.is_ok());
        fs::write(fixture.layer(), [0xff, 0xfe]).unwrap();
        assert!(matches!(
            inspect_existing_layer(fixture.root()).result,
            Err(PreviewError::Utf8 { .. })
        ));
        fs::write(fixture.layer(), vec![b'a'; files::MAX_SOURCE_BYTES + 1]).unwrap();
        assert!(matches!(
            inspect_existing_layer(fixture.root()).result,
            Err(PreviewError::File(files::Error {
                failure: files::Failure::Limit { .. },
                ..
            }))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn preview_refuses_selected_symlink_without_reading_target() {
        use std::os::unix::fs::symlink;
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        let target = fixture.root().join("target");
        fs::rename(fixture.layer(), &target).unwrap();
        symlink(&target, fixture.layer()).unwrap();
        assert!(matches!(
            inspect_existing_layer(fixture.root()).result,
            Err(PreviewError::File(files::Error {
                failure: files::Failure::Unsafe(_),
                ..
            }))
        ));
        assert_eq!(fs::read(target).unwrap(), fixture.original_layer);
    }

    #[test]
    fn unknown_expired_and_cancelled_metadata_never_get_stored_fallback() {
        let release = release();
        for outcome in [
            badge_provider::MetadataOutcome::Unknown(badge_provider::Unknown::HttpStatus(404)),
            badge_provider::MetadataOutcome::Expired,
            badge_provider::MetadataOutcome::Cancelled,
        ] {
            let fixture = Fixture::new(LayerManifestFormat::Yaml);
            let mut request = request(&release);
            request.public_fallback =
                ExplicitPublicFallbackAuthority::GrantedForUnavailableDefaultRef;
            let observation = fixture.prepare(request, outcome.clone());
            assert_eq!(observation.discoveries.len(), 1);
            match outcome {
                badge_provider::MetadataOutcome::Unknown(reason) => assert!(matches!(
                    observation.result,
                    Err(PreflightError::Refused(PreflightRefusal::MetadataUnknown(actual)))
                        if actual == reason
                )),
                badge_provider::MetadataOutcome::Expired => assert!(matches!(
                    observation.result,
                    Err(PreflightError::Refused(PreflightRefusal::MetadataExpired))
                )),
                badge_provider::MetadataOutcome::Cancelled => {
                    assert!(matches!(observation.result, Err(PreflightError::Cancelled)));
                }
                _ => unreachable!(),
            }
            fixture.assert_no_badge_writes();
        }
    }

    #[test]
    fn requested_enforcement_refuses_dynamic_but_prepares_stored_setup_read_only() {
        let release = release();
        for (format, public, dynamic) in [
            (LayerManifestFormat::Yaml, true, true),
            (LayerManifestFormat::Yaml, false, false),
            (LayerManifestFormat::Jsonc, true, false),
        ] {
            let fixture = Fixture::new(format);
            let mut request = request(&release);
            request.require_check = install::RequireCheck::Requested;
            let observation = fixture.prepare(request, known(public, Some("trunk")));
            if dynamic {
                assert!(matches!(
                    observation.result,
                    Err(PreflightError::Refused(PreflightRefusal::Delivery(
                        DeliveryError::DynamicRequireCheck
                    )))
                ));
            } else {
                assert!(observation.result.is_ok());
            }
            fixture.assert_no_badge_writes();
        }
    }

    #[test]
    fn explicit_positive_public_fallback_executes_only_with_separate_grant() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        let release = release();
        let refused = fixture.prepare(request(&release), known(true, None));
        assert!(matches!(
            refused.result,
            Err(PreflightError::Refused(PreflightRefusal::Delivery(
                DeliveryError::PublicFallbackConsentRequired { .. }
            )))
        ));
        fixture.assert_no_badge_writes();
        let mut request = request(&release);
        request.public_fallback = ExplicitPublicFallbackAuthority::GrantedForUnavailableDefaultRef;
        let prepared = fixture.prepare(request, known(true, None)).result.unwrap();
        assert!(matches!(
            prepared.disclosure().delivery,
            DeliveryDisclosure::StoredText {
                reason: install::StoredTextReason::ExplicitlyAuthorisedPublicFallback,
            }
        ));
        let completion = execute_automatic(prepared, |_| Ok(())).unwrap();
        assert!(completion.installed.ledger.caller.is_some());
        fixture.assert_layer_unchanged();
    }

    #[test]
    fn duplicate_badges_and_different_public_sources_remain_hard_refusals() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        let release = release();
        let declaration = format!("={}", hydragen::compatibility::RUNNING_VERSION);
        let image = badges::stored_text(&declaration, badges::Style::Flat).unwrap();
        let badge = format!(
            "[![Hydragen support]({})]({})\n",
            image.as_str(),
            badges::DESTINATION
        );
        let duplicate = format!("# Example\n\n{badge}\n{badge}");
        fs::write(fixture.root().join("README.md"), &duplicate).unwrap();
        assert!(matches!(
            fixture
                .prepare(request(&release), known(false, None))
                .result,
            Err(PreflightError::Refused(PreflightRefusal::Local(
                install::PrepareError::DuplicateBadges { .. }
            )))
        ));
        assert_eq!(
            fs::read_to_string(fixture.root().join("README.md")).unwrap(),
            duplicate
        );
        let other = github_public_source(
            "different",
            "repo",
            &PublicReference::ObservedDefaultBranch("trunk".into()),
            LayerManifestFormat::Yaml,
        )
        .unwrap();
        let image =
            badges::public_dynamic(LayerManifestFormat::Yaml, &other, badges::Style::Flat).unwrap();
        let conflict = format!(
            "# Example\n\n[![Hydragen support]({})]({})\n",
            image.as_str(),
            badges::DESTINATION
        );
        fs::write(fixture.root().join("README.md"), &conflict).unwrap();
        assert!(matches!(
            fixture
                .prepare(request(&release), known(true, Some("trunk")))
                .result,
            Err(PreflightError::Refused(PreflightRefusal::Local(
                install::PrepareError::Readme {
                    source: badges::placement::Error::SourceConflict,
                    ..
                }
            )))
        ));
        assert_eq!(
            fs::read_to_string(fixture.root().join("README.md")).unwrap(),
            conflict
        );
        assert!(!fixture.root().join(".github").exists());
        fixture.assert_layer_unchanged();
    }

    #[test]
    fn preview_from_another_root_is_a_fatal_supplier_error() {
        let first = Fixture::new(LayerManifestFormat::Yaml);
        let second = Fixture::new(LayerManifestFormat::Yaml);
        let release = release();
        let observation = prepare_existing_with(
            first.root(),
            request(&release),
            |_| Ok(origin()),
            |_| inspect_existing_layer(second.root()),
            |_| panic!("wrong-root preview must not acquire metadata"),
        );
        assert_eq!(observation.discoveries.len(), 1);
        assert!(matches!(
            observation.result,
            Err(PreflightError::Fatal(PreflightFatal::Invariant(_)))
        ));
        first.assert_no_badge_writes();
        second.assert_no_badge_writes();
    }

    #[test]
    fn manual_required_and_workflow_conflicts_are_prewrite_refusals() {
        let release = release();
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        fs::remove_file(fixture.root().join("README.md")).unwrap();
        fs::write(fixture.root().join("README.rst"), "An unsupported README").unwrap();
        let observation = fixture.prepare(request(&release), known(false, None));
        assert_eq!(observation.discoveries.len(), 2);
        assert!(matches!(
            observation.result,
            Err(PreflightError::Refused(PreflightRefusal::Local(
                install::PrepareError::ManualRequired(_)
            )))
        ));
        assert!(!fixture.root().join(".github").exists());
        assert!(!fixture.root().join("README.md").exists());
        fixture.assert_layer_unchanged();

        let fixture = Fixture::new(LayerManifestFormat::Json);
        fs::create_dir_all(fixture.root().join(".github/workflows")).unwrap();
        fs::write(
            fixture.root().join(workflow::CALLER_PATH),
            "unrelated: workflow\n",
        )
        .unwrap();
        let observation = fixture.prepare(request(&release), known(false, None));
        assert!(matches!(
            observation.result,
            Err(PreflightError::Refused(PreflightRefusal::Local(
                install::PrepareError::Caller(_)
            )))
        ));
        assert_eq!(
            fs::read_to_string(fixture.root().join(workflow::CALLER_PATH)).unwrap(),
            "unrelated: workflow\n"
        );
        fixture.assert_layer_unchanged();
    }

    fn setup() -> schema::Error {
        schema::Error::Setup {
            message: "fixture bundled setup failure".into(),
            detail: None,
        }
    }

    #[test]
    fn nested_schema_setup_is_fatal_and_never_classified_by_english() {
        let path = PathBuf::from("/fixture/layer.yaml");
        let errors = [
            install::PrepareError::Init(hydragen::InitError::Schema(setup())),
            install::PrepareError::Init(hydragen::InitError::Encoding(
                layer_manifest::EncodeError::Metadata(layer_manifest::MetadataError::Schema(
                    setup(),
                )),
            )),
            install::PrepareError::LayerManifest(layer_manifest::LayerManifestError::Metadata {
                path: path.clone(),
                source: layer_manifest::MetadataError::Schema(setup()),
            }),
            install::PrepareError::LayerManifest(
                layer_manifest::LayerManifestError::Compatibility {
                    path: path.clone(),
                    name: None,
                    source: hydragen::compatibility::Error::Schema(setup()),
                },
            ),
            install::PrepareError::Readme {
                path: PathBuf::from("/fixture/README.md"),
                source: badges::placement::Error::Badge(badges::Error::Setup(setup())),
            },
        ];
        for error in errors {
            assert!(matches!(
                local_failure(error),
                PreflightError::Fatal(PreflightFatal::Schema(schema::Error::Setup { .. }))
            ));
        }
        let preview = PreviewError::Load(layer_manifest::LayerManifestError::Compatibility {
            path,
            name: None,
            source: hydragen::compatibility::Error::Schema(setup()),
        });
        assert!(matches!(
            preview_failure(preview),
            PreflightError::Fatal(PreflightFatal::Schema(_))
        ));
        assert!(matches!(
            delivery_failure(DeliveryError::Source(badges::Error::Setup(setup()))),
            PreflightError::Fatal(PreflightFatal::Schema(_))
        ));
        // Text resembling a setup failure does not become a setup failure.
        let decode = PreviewError::Load(layer_manifest::LayerManifestError::Decode {
            path: PathBuf::from("/fixture/layer.yaml"),
            format: LayerManifestFormat::Yaml,
            message: "fixture bundled setup failure".into(),
        });
        assert!(matches!(
            preview_failure(decode),
            PreflightError::Refused(PreflightRefusal::Layer(_))
        ));
    }

    #[test]
    fn fatal_preview_retains_observations_and_never_calls_metadata() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        let release = release();
        let observation = prepare_existing_with(
            fixture.root(),
            request(&release),
            |_| Ok(origin()),
            |root| Observation {
                discoveries: vec![layer_manifest::discover(root).unwrap()],
                result: Err(PreviewError::Schema(setup())),
            },
            |_| panic!("fatal setup stops before completed metadata supplier"),
        );
        assert_eq!(observation.discoveries.len(), 1);
        assert!(matches!(
            observation.result,
            Err(PreflightError::Fatal(PreflightFatal::Schema(_)))
        ));
        fixture.assert_no_badge_writes();
    }

    #[test]
    fn changed_selection_retains_both_discoveries_and_never_retargets() {
        let fixture = Fixture::new(LayerManifestFormat::Json);
        let release = release();
        let new_layer = format!(
            "name: changed\nhydragen: '={}'\n",
            hydragen::compatibility::RUNNING_VERSION
        );
        let observation = prepare_existing_with(
            fixture.root(),
            request(&release),
            |_| Ok(origin()),
            inspect_existing_layer,
            |_| {
                fs::write(fixture.root().join("layer.yaml"), &new_layer).unwrap();
                known(true, Some("trunk"))
            },
        );
        assert_eq!(observation.discoveries.len(), 2);
        assert!(!observation.discoveries[0].has_duplicates());
        assert!(observation.discoveries[1].has_duplicates());
        for discovery in &observation.discoveries {
            assert_eq!(discovery.directory, fixture.root());
        }
        assert_eq!(
            observation.discoveries[0].candidates,
            [hydragen::layer_manifest::LayerManifestCandidate {
                path: fixture.layer(),
                format: LayerManifestFormat::Json,
            }]
        );
        assert_eq!(
            observation.discoveries[1].candidates,
            [
                hydragen::layer_manifest::LayerManifestCandidate {
                    path: fixture.root().join("layer.yaml"),
                    format: LayerManifestFormat::Yaml,
                },
                hydragen::layer_manifest::LayerManifestCandidate {
                    path: fixture.layer(),
                    format: LayerManifestFormat::Json,
                },
            ]
        );
        // The JSON preview's dynamic delivery cannot be applied to the new YAML
        // selection. Preserve that hard cause AND the failed selection binding.
        assert!(
            matches!(
                &observation.result,
                Err(PreflightError::Refused(PreflightRefusal::LocalWithObservation {
                    source: install::PrepareError::DeliveryFormat,
                    observation,
                })) if matches!(
                    observation.as_ref(),
                    PreflightError::Refused(PreflightRefusal::ChangedObservation {
                        component: ChangedComponent::SelectedPath,
                    })
                )
            ),
            "expected DeliveryFormat plus ChangedObservation(SelectedPath), got {:?}",
            observation.result
        );
        fixture.assert_no_badge_writes();
        assert_eq!(
            fs::read(fixture.root().join("layer.yaml")).unwrap(),
            new_layer.as_bytes()
        );
    }

    #[test]
    fn changed_comments_or_layout_are_not_semantic_permission_to_continue() {
        let release = release();
        for format in [LayerManifestFormat::Yaml, LayerManifestFormat::Json] {
            let fixture = Fixture::new(format);
            let observation = prepare_existing_with(
                fixture.root(),
                request(&release),
                |_| Ok(origin()),
                inspect_existing_layer,
                |_| {
                    let mut bytes = fixture.original_layer.clone();
                    if format == LayerManifestFormat::Yaml {
                        bytes.extend_from_slice(b"# external comment\n");
                    } else {
                        bytes.extend_from_slice(b" \n");
                    }
                    fs::write(fixture.layer(), &bytes).unwrap();
                    known(false, None)
                },
            );
            assert_eq!(observation.discoveries.len(), 2);
            expect_changed(observation.result, ChangedComponent::Bytes);
            assert!(!fixture.root().join(workflow::CALLER_PATH).exists());
            assert_eq!(
                fs::read_to_string(fixture.root().join("README.md")).unwrap(),
                "# Example\n\nOrdinary prose.\n"
            );
        }
    }

    #[test]
    fn binding_checks_every_component_even_when_other_facts_match() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        let release = release();
        for component in [
            ChangedComponent::SelectedPath,
            ChangedComponent::Format,
            ChangedComponent::Bytes,
            ChangedComponent::Declaration,
        ] {
            let mut preview = inspect_existing_layer(fixture.root()).result.unwrap();
            let prepared = fixture
                .prepare(request(&release), known(false, None))
                .result
                .unwrap();
            match component {
                ChangedComponent::Root => {
                    unreachable!("root is covered by aggregate binding tests")
                }
                ChangedComponent::SelectedPath => {
                    preview.loaded.path = fixture.root().join("not-the-selected-layer.yaml");
                }
                ChangedComponent::Format => {
                    preview.loaded.format = LayerManifestFormat::Json;
                }
                ChangedComponent::Bytes => preview.loaded.source.push(' '),
                ChangedComponent::Declaration => {
                    preview.loaded.compatibility = "=99.0.0".into();
                }
            }
            assert!(matches!(
                bind_preview(&preview, &prepared.plan),
                Err(PreflightError::Refused(PreflightRefusal::ChangedObservation {
                    component: actual,
                })) if actual == component
            ));
        }
        fixture.assert_no_badge_writes();
    }

    #[test]
    fn aggregate_failure_retains_earlier_duplicate_evidence() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        fs::write(fixture.root().join("layer.json"), "not selected").unwrap();
        let release = release();
        let observation = prepare_existing_with(
            fixture.root(),
            request(&release),
            |_| Ok(origin()),
            inspect_existing_layer,
            |_| {
                fs::remove_file(fixture.root().join("layer.json")).unwrap();
                fs::create_dir_all(fixture.root().join(".github/workflows")).unwrap();
                fs::write(
                    fixture.root().join(workflow::CALLER_PATH),
                    "edited: caller\n",
                )
                .unwrap();
                known(false, None)
            },
        );
        assert_eq!(observation.discoveries.len(), 2);
        assert!(observation.discoveries[0].has_duplicates());
        assert!(!observation.discoveries[1].has_duplicates());
        assert!(matches!(
            observation.result,
            Err(PreflightError::Refused(PreflightRefusal::Local(
                install::PrepareError::Caller(_)
            )))
        ));
        fixture.assert_layer_unchanged();
    }

    #[test]
    fn disclosure_failure_precedes_all_managed_writes_and_retains_io_cause() {
        let fixture = Fixture::new(LayerManifestFormat::Jsonc);
        let release = release();
        let plan = fixture
            .prepare(request(&release), known(true, None))
            .result
            .unwrap();
        let result = execute_automatic(plan, |disclosure| {
            assert_eq!(disclosure.format, LayerManifestFormat::Jsonc);
            assert!(matches!(
                disclosure.delivery,
                DeliveryDisclosure::StoredText {
                    reason: install::StoredTextReason::PublicJsonc
                }
            ));
            fixture.assert_no_badge_writes();
            Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "fixture disclosure failed",
            ))
        });
        assert!(matches!(
            result,
            Err(ExecutionFailure::Disclosure { source })
                if source.kind() == io::ErrorKind::BrokenPipe
        ));
        fixture.assert_no_badge_writes();
    }

    #[test]
    fn automatic_execution_all_formats_preserves_layer_and_discloses_correct_footprint() {
        let release = release();
        for format in LayerManifestFormat::ALL {
            for public in [false, true] {
                let fixture = Fixture::new(format);
                let prepared = fixture
                    .prepare(request(&release), known(public, Some("release/Next")))
                    .result
                    .unwrap();
                let stored = !public || format == LayerManifestFormat::Jsonc;
                let disclosure_count = Cell::new(0);
                let completion = execute_automatic(prepared, |disclosure| {
                    disclosure_count.set(disclosure_count.get() + 1);
                    assert_eq!(disclosure.repository.owner, "team");
                    assert_eq!(disclosure.repository.repository, "repo");
                    assert_eq!(
                        disclosure.repository.visibility,
                        if public {
                            badge_provider::Visibility::Public
                        } else {
                            badge_provider::Visibility::NonPublic
                        }
                    );
                    assert_eq!(
                        disclosure.repository.metadata_sources,
                        [badge_provider::Source::GitHubCli]
                    );
                    assert_eq!(disclosure.files.caller_path.is_some(), stored);
                    assert_eq!(
                        disclosure.files.readme_paths,
                        [fixture.root().join("README.md")]
                    );
                    assert!(disclosure.files.manual.is_none());
                    fixture.assert_no_badge_writes();
                    Ok(())
                })
                .unwrap();
                assert_eq!(disclosure_count.get(), 1);
                assert_eq!(
                    completion.installed.local_state,
                    install::LocalState::Current
                );
                assert!(matches!(
                    completion.installed.readme_verification,
                    install::ReadmeVerification::Verified { .. }
                ));
                assert_eq!(completion.disclosure.format, format);
                assert_eq!(fixture.root().join(workflow::CALLER_PATH).exists(), stored);
                fixture.assert_layer_unchanged();
            }
        }
    }

    #[test]
    fn complete_repeat_is_byte_identical_and_retains_original_caller_pin() {
        let fixture = Fixture::new(LayerManifestFormat::Toml);
        let first_release = release();
        let prepared = fixture
            .prepare(request(&first_release), known(false, None))
            .result
            .unwrap();
        execute_automatic(prepared, |_| Ok(())).unwrap();
        let readme = fs::read(fixture.root().join("README.md")).unwrap();
        let caller = fs::read(fixture.root().join(workflow::CALLER_PATH)).unwrap();
        #[cfg(unix)]
        let inode = {
            use std::os::unix::fs::MetadataExt;
            fs::metadata(fixture.root().join("README.md"))
                .unwrap()
                .ino()
        };
        let another_release = workflow::ReleaseParameters::new(
            "0.2.0",
            "0.2.0",
            "abcdef1234567890abcdef1234567890abcdef12",
        )
        .unwrap();
        let prepared = fixture
            .prepare(request(&another_release), known(false, None))
            .result
            .unwrap();
        assert_eq!(
            prepared.disclosure().files.initial_state,
            install::LocalState::Current
        );
        assert_eq!(
            prepared.disclosure().files.retained_caller_pin.as_deref(),
            Some(first_release.recipe_sha())
        );
        let completion = execute_automatic(prepared, |_| Ok(())).unwrap();
        assert!(completion.installed.ledger.created_directories.is_empty());
        assert_eq!(fs::read(fixture.root().join("README.md")).unwrap(), readme);
        assert_eq!(
            fs::read(fixture.root().join(workflow::CALLER_PATH)).unwrap(),
            caller
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(
                fs::metadata(fixture.root().join("README.md"))
                    .unwrap()
                    .ino(),
                inode
            );
        }
        fixture.assert_layer_unchanged();
    }

    #[test]
    fn changed_readme_after_preparation_is_execution_failure_not_optional_skip() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        let release = release();
        let prepared = fixture
            .prepare(request(&release), known(false, None))
            .result
            .unwrap();
        let result = execute_automatic(prepared, |_| {
            fs::write(fixture.root().join("README.md"), "manual edit stays\n")?;
            Ok(())
        });
        assert!(matches!(
            result,
            Err(ExecutionFailure::Local(install::ExecutionError { .. }))
        ));
        assert_eq!(
            fs::read_to_string(fixture.root().join("README.md")).unwrap(),
            "manual edit stays\n"
        );
        fixture.assert_layer_unchanged();
    }

    #[test]
    fn supplied_partial_execution_failure_keeps_exact_ledger_and_typed_cause() {
        // Exercise only the coordinator mapping seam. Actual per-write fault
        // injection/execution coverage belongs to the aggregate install tests.
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        let release = release();
        let prepared = fixture
            .prepare(request(&release), known(false, None))
            .result
            .unwrap();
        let ledger = install::Ledger {
            layer_manifest: install::LayerState::ReadOnly(fixture.layer()),
            created_directories: vec![fixture.root().join(".github")],
            caller: Some(install::FileRecord {
                path: fixture.root().join(workflow::CALLER_PATH),
                state: install::FileState::Created,
            }),
            readme: vec![install::FileRecord {
                path: fixture.root().join("README.md"),
                state: install::FileState::Pending,
            }],
        };
        let error = install::ExecutionError {
            cause: install::ExecutionCause::LayerBytes,
            ledger: ledger.clone(),
        };
        let result = complete_execution(prepared.disclosure, Err(error));
        assert!(matches!(
            result,
            Err(ExecutionFailure::Local(install::ExecutionError {
                cause: install::ExecutionCause::LayerBytes,
                ledger: actual,
            })) if actual == ledger
        ));
        fixture.assert_no_badge_writes();
    }

    #[test]
    fn local_observation_precedes_metadata_and_binding_finished_metadata_performs_no_io() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        let origin_calls = Cell::new(0);
        let layer_calls = Cell::new(0);
        let observation = inspect_explicit_local_with(
            fixture.root(),
            |_| {
                assert_eq!(layer_calls.get(), 0);
                origin_calls.set(origin_calls.get() + 1);
                Ok(origin())
            },
            |root| {
                assert_eq!(origin_calls.get(), 1);
                layer_calls.set(layer_calls.get() + 1);
                inspect_existing_layer(root)
            },
        );
        assert_eq!(observation.discoveries.len(), 1);
        let local = observation.result.unwrap();
        assert_eq!(local.origin().owner(), "team");
        // No read is needed merely to bind already completed facts.
        fs::remove_file(fixture.layer()).unwrap();
        let context = local.complete_metadata(known(false, None)).unwrap();
        assert_eq!(context.local.original_repository.owner, "team");
        assert_eq!(context.local.original_repository.repository, "repo");
        assert_eq!(origin_calls.get(), 1);
        assert_eq!(layer_calls.get(), 1);
    }

    #[test]
    fn completed_unknown_expired_cancelled_and_mismatched_metadata_never_mint_context() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        for outcome in [
            badge_provider::MetadataOutcome::Unknown(badge_provider::Unknown::Visibility),
            badge_provider::MetadataOutcome::Expired,
            badge_provider::MetadataOutcome::Cancelled,
            badge_provider::MetadataOutcome::Known(metadata(
                "another",
                "repo",
                false,
                None,
                badge_provider::Source::GitHubCli,
            )),
        ] {
            let observation = inspect_explicit_local_with(
                fixture.root(),
                |_| Ok(origin()),
                inspect_existing_layer,
            );
            let result = observation
                .result
                .unwrap()
                .complete_metadata(outcome.clone());
            assert_eq!(observation.discoveries.len(), 1);
            match outcome {
                badge_provider::MetadataOutcome::Unknown(reason) => assert!(matches!(
                    result,
                    Err(PreflightError::Refused(PreflightRefusal::MetadataUnknown(actual)))
                        if actual == reason
                )),
                badge_provider::MetadataOutcome::Expired => assert!(matches!(
                    result,
                    Err(PreflightError::Refused(PreflightRefusal::MetadataExpired))
                )),
                badge_provider::MetadataOutcome::Cancelled => {
                    assert!(matches!(result, Err(PreflightError::Cancelled)))
                }
                badge_provider::MetadataOutcome::Known(_) => assert!(matches!(
                    result,
                    Err(PreflightError::Refused(PreflightRefusal::Delivery(
                        DeliveryError::IdentityMismatch
                    )))
                )),
            }
        }
        fixture.assert_no_badge_writes();
    }

    #[test]
    fn cached_context_reprepares_without_restarting_origin_layer_preview_or_metadata() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        fs::write(fixture.root().join("README.md"), "> Introduction.\n").unwrap();
        let origin_calls = Cell::new(0);
        let preview_calls = Cell::new(0);
        let metadata_calls = Cell::new(0);
        let observed = inspect_explicit_local_with(
            fixture.root(),
            |_| {
                origin_calls.set(origin_calls.get() + 1);
                Ok(origin())
            },
            |root| {
                preview_calls.set(preview_calls.get() + 1);
                inspect_existing_layer(root)
            },
        );
        let local = observed.result.unwrap();
        let completed_metadata = |origin: &badge_repository::GitHubOrigin| {
            assert_eq!(origin.owner(), "team");
            assert_eq!(origin.repository(), "repo");
            metadata_calls.set(metadata_calls.get() + 1);
            known(true, None)
        };
        let outcome = completed_metadata(local.origin());
        let context = local.complete_metadata(outcome).unwrap();
        let release = release();
        assert!(matches!(
            prepare_explicit(explicit_request(&release), context.automatic_choices()).result,
            Ok(ExplicitPreparation::NeedsPublicFallback {
                reason: badge_provider::Unknown::Reference
            })
        ));
        let fallback = || {
            context.automatic_choices().with_public_fallback_authority(
                ExplicitPublicFallbackAuthority::GrantedForUnavailableDefaultRef,
            )
        };
        let observed = prepare_explicit(explicit_request(&release), fallback());
        assert_eq!(observed.discoveries.len(), 1);
        let Ok(ExplicitPreparation::NeedsReadmeDecision { handoff }) = observed.result else {
            panic!("granting fallback does not grant README insertion");
        };
        assert!(handoff.try_offer().is_some());
        let Ok(ExplicitPreparation::Ready(prepared)) = prepare_explicit(
            explicit_request(&release),
            fallback().with_readme_choice(ExplicitReadmeChoice::ManualHandoff),
        )
        .result
        else {
            panic!("separately supplied manual authority should prepare only managed setup");
        };
        assert!(prepared.disclosure().files.manual.is_some());
        assert!(prepared.disclosure().files.best_effort.is_none());
        assert_eq!(
            prepared.original_repository,
            context.local.original_repository
        );
        assert_eq!(
            (
                origin_calls.get(),
                preview_calls.get(),
                metadata_calls.get()
            ),
            (1, 1, 1)
        );
        assert!(!fixture.root().join(".github").exists());
        assert_eq!(
            fs::read_to_string(fixture.root().join("README.md")).unwrap(),
            "> Introduction.\n"
        );
        fixture.assert_layer_unchanged();
    }

    #[test]
    fn choices_borrow_exactly_one_context_and_facts_supply_only_automatic_defaults() {
        let first = Fixture::new(LayerManifestFormat::Yaml);
        let second = Fixture::new(LayerManifestFormat::Jsonc);
        let first_context = context(&first, false, None);
        let second_context = context(&second, true, None);
        let choices = first_context.automatic_choices();
        assert!(std::ptr::eq(choices.context, &first_context));
        assert_eq!(
            choices.public_fallback,
            ExplicitPublicFallbackAuthority::NotGranted
        );
        assert_eq!(choices.readme, ExplicitReadmeChoice::AutomaticOnly);
        let choices = choices
            .with_readme_choice(ExplicitReadmeChoice::TryAddingAnyway)
            .with_public_fallback_authority(
                ExplicitPublicFallbackAuthority::GrantedForUnavailableDefaultRef,
            );
        assert!(std::ptr::eq(choices.context, &first_context));
        assert!(!std::ptr::eq(choices.context, &second_context));
        let release = release();
        let Ok(ExplicitPreparation::Ready(prepared)) =
            prepare_explicit(explicit_request(&release), choices).result
        else {
            panic!("ordinary insertion remains available; Try is not force");
        };
        assert_eq!(prepared.disclosure().format, LayerManifestFormat::Yaml);
        assert_eq!(
            prepared.disclosure().files.readme_paths,
            [first.root().join("README.md")]
        );
        // No separate context argument exists to apply first_context's grants to second.
        let second_choices = second_context.automatic_choices();
        assert_eq!(
            second_choices.public_fallback,
            ExplicitPublicFallbackAuthority::NotGranted
        );
        assert_eq!(second_choices.readme, ExplicitReadmeChoice::AutomaticOnly);
        first.assert_no_badge_writes();
        second.assert_no_badge_writes();
    }

    #[test]
    fn manual_and_try_choices_prepare_distinct_plans_without_execution_or_escalation() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        fs::write(fixture.root().join("README.md"), "> Introduction.\n").unwrap();
        let context = context(&fixture, false, None);
        let release = release();
        for (choice, manual, projected) in [
            (ExplicitReadmeChoice::AutomaticOnly, false, false),
            (ExplicitReadmeChoice::ManualHandoff, true, false),
            (ExplicitReadmeChoice::TryAddingAnyway, false, true),
        ] {
            let result = prepare_explicit(
                explicit_request(&release),
                context.automatic_choices().with_readme_choice(choice),
            )
            .result
            .unwrap();
            if choice == ExplicitReadmeChoice::AutomaticOnly {
                let ExplicitPreparation::NeedsReadmeDecision { handoff } = result else {
                    panic!("automatic authority must still require a decision");
                };
                assert!(handoff.try_offer().is_some());
            } else {
                let ExplicitPreparation::Ready(prepared) = result else {
                    panic!("explicit choice must prepare its own branch");
                };
                assert_eq!(prepared.disclosure().files.manual.is_some(), manual);
                assert_eq!(prepared.disclosure().files.best_effort.is_some(), projected);
            }
        }
        fs::write(
            fixture.root().join("README.md"),
            "<span>No projection</span>\n",
        )
        .unwrap();
        let result = prepare_explicit(
            explicit_request(&release),
            context
                .automatic_choices()
                .with_readme_choice(ExplicitReadmeChoice::TryAddingAnyway),
        )
        .result
        .unwrap();
        let ExplicitPreparation::NeedsReadmeDecision { handoff } = result else {
            panic!("Try must not silently grant manual authority when its shape is unavailable");
        };
        assert!(handoff.try_offer().is_none());
        assert!(!fixture.root().join(".github").exists());
        fixture.assert_layer_unchanged();
    }

    #[test]
    fn every_retry_binds_exact_bytes_to_original_context_not_previous_attempt() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        fs::write(fixture.root().join("README.md"), "> Introduction.\n").unwrap();
        let context = context(&fixture, false, None);
        let release = release();
        assert!(matches!(
            prepare_explicit(explicit_request(&release), context.automatic_choices()).result,
            Ok(ExplicitPreparation::NeedsReadmeDecision { .. })
        ));
        let mut changed_bytes = fixture.original_layer.clone();
        changed_bytes.extend_from_slice(b"# concurrent comment\n");
        fs::write(fixture.layer(), &changed_bytes).unwrap();
        for choice in [
            ExplicitReadmeChoice::AutomaticOnly,
            ExplicitReadmeChoice::ManualHandoff,
            ExplicitReadmeChoice::TryAddingAnyway,
        ] {
            assert!(matches!(
                prepare_explicit(
                    explicit_request(&release),
                    context.automatic_choices().with_readme_choice(choice),
                )
                .result,
                Err(PreflightError::Refused(
                    PreflightRefusal::ChangedObservation {
                        component: ChangedComponent::Bytes,
                    }
                ))
            ));
        }
        assert_eq!(
            context.local.preview.snapshot.bytes(),
            fixture.original_layer
        );
        assert_eq!(fs::read(fixture.layer()).unwrap(), changed_bytes);
        assert!(!fixture.root().join(".github").exists());
    }

    #[test]
    fn changed_governing_selection_refuses_even_a_manual_decision_failure() {
        let fixture = Fixture::new(LayerManifestFormat::Json);
        fs::write(fixture.root().join("README.md"), "> Introduction.\n").unwrap();
        let context = context(&fixture, false, None);
        fs::write(
            fixture.root().join("layer.yaml"),
            format!(
                "name: different\nhydragen: '={}'\n",
                hydragen::compatibility::RUNNING_VERSION
            ),
        )
        .unwrap();
        let release = release();
        let observed = prepare_explicit(explicit_request(&release), context.automatic_choices());
        assert!(observed.discoveries[0].has_duplicates());
        assert!(matches!(
            observed.result,
            Err(PreflightError::Refused(
                PreflightRefusal::ChangedObservation {
                    component: ChangedComponent::SelectedPath,
                }
            ))
        ));
        assert!(!fixture.root().join(".github").exists());
    }

    #[test]
    fn failed_manual_aggregate_binding_checks_context_preview_discovery_paths_and_format() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        fs::write(fixture.root().join("README.md"), "> Introduction.\n").unwrap();
        let release = release();
        for case in 0..9 {
            let mut local = local(&fixture);
            let mut aggregate = stored_aggregate(&fixture, &release);
            assert!(matches!(
                &aggregate.result,
                Err(install::PrepareError::ManualRequired(_))
            ));
            let component = match case {
                0 => {
                    local.root = fixture.root().join("different");
                    ChangedComponent::Root
                }
                1 => {
                    local.preview.root = fixture.root().join("different");
                    ChangedComponent::Root
                }
                2 => {
                    local.preview.discovery.directory = fixture.root().join("different");
                    ChangedComponent::Root
                }
                3 => {
                    aggregate
                        .layer_manifest_discovery
                        .as_mut()
                        .unwrap()
                        .directory = fixture.root().join("different");
                    ChangedComponent::Root
                }
                4 => {
                    local.preview.loaded.path = fixture.root().join("other.yaml");
                    ChangedComponent::SelectedPath
                }
                5 => {
                    aggregate
                        .layer_manifest_discovery
                        .as_mut()
                        .unwrap()
                        .candidates[0]
                        .path = fixture.root().join("other.yaml");
                    ChangedComponent::SelectedPath
                }
                6 => {
                    local.preview.loaded.format = LayerManifestFormat::Json;
                    ChangedComponent::Format
                }
                7 => {
                    aggregate
                        .layer_manifest_discovery
                        .as_mut()
                        .unwrap()
                        .candidates[0]
                        .format = LayerManifestFormat::Json;
                    ChangedComponent::Format
                }
                8 => {
                    local.preview.loaded.source.push(' ');
                    ChangedComponent::Bytes
                }
                _ => unreachable!(),
            };
            assert!(
                matches!(
                    bind_aggregate_observation(&local, &aggregate),
                    Err(PreflightError::Refused(PreflightRefusal::ChangedObservation {
                        component: actual,
                    })) if actual == component
                ),
                "case {case}"
            );
        }
    }

    #[test]
    fn aggregate_snapshot_root_and_path_are_bound_not_just_discovery_labels() {
        let first = Fixture::new(LayerManifestFormat::Yaml);
        let second = Fixture::new(LayerManifestFormat::Yaml);
        let local = local(&first);
        let release = release();
        let mut aggregate = stored_aggregate(&second, &release);
        // Relabelling public discovery does not relabel the actual read snapshot.
        aggregate.layer_manifest_discovery = Some(local.preview.discovery.clone());
        assert!(matches!(
            bind_aggregate_observation(&local, &aggregate),
            Err(PreflightError::Refused(
                PreflightRefusal::ChangedObservation {
                    component: ChangedComponent::Root,
                }
            ))
        ));

        // The root can match while the actual selected snapshot path differs.
        // Public discovery labels still cannot substitute for that snapshot.
        fs::rename(first.layer(), first.root().join("layer.yml")).unwrap();
        let mut other_path = stored_aggregate(&first, &release);
        other_path.layer_manifest_discovery = Some(local.preview.discovery.clone());
        assert!(matches!(
            bind_aggregate_observation(&local, &other_path),
            Err(PreflightError::Refused(
                PreflightRefusal::ChangedObservation {
                    component: ChangedComponent::SelectedPath,
                }
            ))
        ));
        fs::rename(first.root().join("layer.yml"), first.layer()).unwrap();

        fs::write(first.root().join("layer.json"), b"not selected").unwrap();
        let mut other = stored_aggregate(&first, &release);
        other.layer_manifest_discovery = None;
        assert!(matches!(
            bind_aggregate_observation(&local, &other),
            Err(PreflightError::Refused(
                PreflightRefusal::MissingObservation {
                    component: MissingObservation::Discovery,
                }
            ))
        ));
    }

    #[test]
    fn missing_actual_snapshot_refuses_a_supplied_manual_decision_without_rereading() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        fs::write(fixture.root().join("README.md"), "> Introduction.\n").unwrap();
        let context = context(&fixture, false, None);
        let release = release();
        let handoff = match stored_aggregate(&fixture, &release).result {
            Err(install::PrepareError::ManualRequired(handoff)) => handoff,
            _ => panic!("expected manual"),
        };
        fs::remove_file(fixture.layer()).unwrap();
        let mut aggregate = stored_aggregate(&fixture, &release);
        assert!(aggregate.existing_layer_snapshot().is_none());
        aggregate.layer_manifest_discovery = Some(context.local.preview.discovery.clone());
        aggregate.result = Err(install::PrepareError::ManualRequired(handoff));
        // Restoring the file cannot supply evidence absent from that attempt.
        fs::write(fixture.layer(), &fixture.original_layer).unwrap();
        assert!(matches!(
            finish_explicit_preparation(&context, stored_selection(), aggregate),
            Err(PreflightError::Refused(
                PreflightRefusal::MissingObservation {
                    component: MissingObservation::ExistingLayerSnapshot,
                }
            ))
        ));
        assert!(!fixture.root().join(".github").exists());
    }

    #[test]
    fn success_still_binds_declaration_after_exact_source_and_selection_agreement() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        let mut context = context(&fixture, false, None);
        context.local.preview.loaded.compatibility = "=99.0.0".into();
        let release = release();
        assert!(matches!(
            finish_explicit_preparation(
                &context,
                stored_selection(),
                stored_aggregate(&fixture, &release),
            ),
            Err(PreflightError::Refused(
                PreflightRefusal::ChangedObservation {
                    component: ChangedComponent::Declaration,
                }
            ))
        ));
        fixture.assert_no_badge_writes();
    }

    #[test]
    fn nested_setup_is_fatal_before_missing_or_changed_aggregate_observations() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        let mut context = context(&fixture, false, None);
        context.local.root = fixture.root().join("changed");
        let release = release();
        for source in [
            install::PrepareError::Init(hydragen::InitError::Encoding(
                layer_manifest::EncodeError::Metadata(layer_manifest::MetadataError::Schema(
                    setup(),
                )),
            )),
            install::PrepareError::Readme {
                path: fixture.root().join("README.md"),
                source: badges::placement::Error::Badge(badges::Error::Setup(setup())),
            },
        ] {
            let mut aggregate = stored_aggregate(&fixture, &release);
            aggregate.layer_manifest_discovery = None;
            aggregate.result = Err(source);
            assert!(matches!(
                finish_explicit_preparation(&context, stored_selection(), aggregate),
                Err(PreflightError::Fatal(PreflightFatal::Schema(
                    schema::Error::Setup { .. }
                )))
            ));
        }
        fixture.assert_no_badge_writes();
    }

    #[test]
    fn hard_caller_failure_and_changed_bytes_are_both_retained_never_a_decision() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        fs::write(fixture.root().join("README.md"), "> Introduction.\n").unwrap();
        let context = context(&fixture, false, None);
        let release = release();
        let mut changed_bytes = fixture.original_layer.clone();
        changed_bytes.extend_from_slice(b"# concurrent edit\n");
        fs::write(fixture.layer(), &changed_bytes).unwrap();
        fs::create_dir_all(fixture.root().join(".github/workflows")).unwrap();
        fs::write(
            fixture.root().join(workflow::CALLER_PATH),
            "unrelated: workflow\n",
        )
        .unwrap();
        assert!(matches!(
            prepare_explicit(explicit_request(&release), context.automatic_choices()).result,
            Err(PreflightError::Refused(PreflightRefusal::LocalWithObservation {
                source: install::PrepareError::Caller(_),
                observation,
            })) if matches!(*observation,
                PreflightError::Refused(PreflightRefusal::ChangedObservation {
                    component: ChangedComponent::Bytes,
                })
            )
        ));
        assert_eq!(
            fs::read_to_string(fixture.root().join("README.md")).unwrap(),
            "> Introduction.\n"
        );
        assert_eq!(fs::read(fixture.layer()).unwrap(), changed_bytes);
    }

    #[test]
    fn explicit_requested_enforcement_preserves_delivery_and_fallback_consent() {
        let release = release();
        for (format, public, branch) in [
            (LayerManifestFormat::Yaml, true, Some("trunk")),
            (LayerManifestFormat::Yaml, true, None),
            (LayerManifestFormat::Yaml, false, None),
            (LayerManifestFormat::Jsonc, true, None),
        ] {
            let fixture = Fixture::new(format);
            fs::write(fixture.root().join("README.md"), "> Introduction.\n").unwrap();
            let context = context(&fixture, public, branch);
            for fallback in [
                ExplicitPublicFallbackAuthority::NotGranted,
                ExplicitPublicFallbackAuthority::GrantedForUnavailableDefaultRef,
            ] {
                let result = prepare_explicit(
                    ExplicitRequest {
                        release: &release,
                        require_check: install::RequireCheck::Requested,
                    },
                    context
                        .automatic_choices()
                        .with_public_fallback_authority(fallback)
                        .with_readme_choice(ExplicitReadmeChoice::ManualHandoff),
                )
                .result;
                if public && format == LayerManifestFormat::Yaml && branch.is_some() {
                    assert!(matches!(
                        result,
                        Err(PreflightError::Refused(PreflightRefusal::Delivery(
                            DeliveryError::DynamicRequireCheck
                        )))
                    ));
                } else if public
                    && format == LayerManifestFormat::Yaml
                    && fallback == ExplicitPublicFallbackAuthority::NotGranted
                {
                    assert!(matches!(
                        result,
                        Ok(ExplicitPreparation::NeedsPublicFallback { .. })
                    ));
                } else {
                    assert!(matches!(result, Ok(ExplicitPreparation::Ready(_))));
                }
            }
            assert!(!fixture.root().join(".github").exists());
            fixture.assert_layer_unchanged();
        }
    }

    #[test]
    fn automatic_adapter_exposes_no_choice_and_keeps_the_original_fallback_refusal() {
        let fixture = Fixture::new(LayerManifestFormat::Yaml);
        let release = release();
        let result = fixture.prepare(request(&release), known(true, None));
        assert_eq!(result.discoveries.len(), 1);
        assert!(matches!(
            result.result,
            Err(PreflightError::Refused(PreflightRefusal::Delivery(
                DeliveryError::PublicFallbackConsentRequired { .. }
            )))
        ));
        fs::write(fixture.root().join("README.md"), "> Introduction.\n").unwrap();
        let result = fixture.prepare(request(&release), known(false, None));
        assert_eq!(result.discoveries.len(), 2);
        let Err(PreflightError::Refused(PreflightRefusal::Local(
            install::PrepareError::ManualRequired(handoff),
        ))) = result.result
        else {
            panic!("automatic adapter must not grant Try or manual authority");
        };
        assert!(handoff.try_offer().is_some());
        assert!(!fixture.root().join(".github").exists());
    }
}
