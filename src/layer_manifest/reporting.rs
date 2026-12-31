//! Read-only declaration reporting, not permission to operationally process a layer.
//!
//! These APIs validate the complete content with the maintained schema, ordered
//! declaration bounds, offline answer associations, and source-question
//! compilation/resource checks.
//! They deliberately do not match the declaration against the running version.
//! Unknown or invalid content still fails; reporting is not a validation bypass.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{
    LayerManifestDiscovery, LayerManifestError, LayerManifestFormat, MetadataError, observe_source,
    read_selected, schema, validate_content,
};

/// Content validated for reporting only. Unlike `LoadedLayerManifest`, this result
/// does not establish running-version eligibility and cannot be used by operational
/// edit/planning APIs. There is intentionally no conversion to that operational type.
///
/// ```compile_fail
/// use hydragen::layer_manifest::{LoadedLayerManifest, reporting};
///
/// fn operational_input(reported: reporting::ReportedLayerManifest) -> LoadedLayerManifest {
///     reported
/// }
/// ```
#[derive(Debug)]
pub struct ReportedLayerManifest {
    pub path: PathBuf,
    pub format: LayerManifestFormat,
    /// The accepted layer name, never inferred from a directory or dependency.
    pub name: String,
    /// The complete decoded `hydragen` string, including accepted spaces and case.
    pub compatibility: String,
    /// Complete decoded content, including extra fields and authored question data.
    pub document: Value,
    /// Original UTF-8 bytes as text; comments, layout, and line endings are untouched.
    pub source: String,
}

/// Load only the selected candidate from shared single-directory discovery.
///
/// No ancestor search, lower-priority fallback, dependency traversal, writes,
/// prompts, or network access occurs. The discovery observation remains available
/// to the caller for duplicate warnings, including when loading fails. As with the
/// shared loader, regular files and symlinks to regular files can be read; callers
/// enforcing repository-root/symlink policy must establish it separately.
pub fn load(
    discovery: &LayerManifestDiscovery,
) -> Result<ReportedLayerManifest, LayerManifestError> {
    ensure_ready(
        discovery
            .selected()
            .map_or(discovery.directory.as_path(), |candidate| {
                candidate.path.as_path()
            }),
    )?;
    let (candidate, source) = read_selected(discovery)?;
    parse_source(&candidate.path, candidate.format, source)
}

/// Decode and fully validate reporting content without running-version matching.
///
/// `path` supplies diagnostic attribution only; parsing never accesses that path.
/// Errors retain the shared decode/I/O/content/setup classifications. Invalid
/// declarations are content errors, not claims of operational incompatibility.
pub fn parse_source(
    path: &Path,
    format: LayerManifestFormat,
    source: String,
) -> Result<ReportedLayerManifest, LayerManifestError> {
    ensure_ready(path)?;
    let observed = observe_source(path, format, source)?;
    let document = observed.document;
    let (metadata, _questions) = validate_content(path, &document)?;
    Ok(ReportedLayerManifest {
        path: path.to_owned(),
        format,
        name: metadata.name,
        compatibility: document["hydragen"]
            .as_str()
            .expect("validated hydragen declaration")
            .to_owned(),
        document,
        source: observed.source,
    })
}

fn ensure_ready(path: &Path) -> Result<(), LayerManifestError> {
    schema::ensure_ready().map_err(|source| LayerManifestError::Metadata {
        path: path.to_owned(),
        source: MetadataError::Schema(source),
    })
}
