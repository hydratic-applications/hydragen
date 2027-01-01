//! Bounded local badge-file discovery, snapshots, and expected-byte replacement.
//!
//! These are byte-oriented I/O policies, not layer manifest acceptance rules.
//! Paths are checked before reading/staging and again before commit. Unix final
//! opens use no-follow/nonblocking flags; Windows opens the reparse point itself.
//! Windows identity observations require a successful handle-based FileIdInfo
//! query (volume serial number plus the complete 128-bit file ID). Unsupported
//! queries are errors, never timestamp-based or missing-identity matches.
//! Path-based ancestor observations cannot eliminate all concurrent rename races.
//! Rereading expected bytes is not atomic compare-and-swap: a concurrent writer
//! can still change the destination between the final check and native rename.
//!
//! No locks, merges, copy fallback, multi-file transaction, or rollback are offered.
//! Abrupt termination can leave staging files. File sync plus rename does not
//! promise unconditional power-loss durability or preservation of ownership, ACLs,
//! extended attributes, hard-link aliases, or already-open handles.

use std::fmt;
use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

use tempfile::{Builder, TempPath};

use crate::diagnostic_text::display;

#[cfg(not(windows))]
type Metadata = fs::Metadata;

/// Windows identity and ordinary metadata observed from the same open handle.
/// Creation times are metadata, not file identity: replacement can preserve them.
#[cfg(windows)]
#[derive(Clone, Debug)]
struct Metadata {
    native: fs::Metadata,
    volume: u64,
    file_id: [u8; 16],
}

#[cfg(windows)]
impl std::ops::Deref for Metadata {
    type Target = fs::Metadata;

    fn deref(&self) -> &Self::Target {
        &self.native
    }
}

#[cfg(windows)]
fn windows_metadata(
    native: fs::Metadata,
    identity: io::Result<windows_sys::Win32::Storage::FileSystem::FILE_ID_INFO>,
) -> io::Result<Metadata> {
    let identity = identity?;
    Ok(Metadata {
        native,
        volume: identity.VolumeSerialNumber,
        file_id: identity.FileId.Identifier,
    })
}

fn handle_metadata(file: &File, path: &Path) -> Result<Metadata, Error> {
    let native = file
        .metadata()
        .map_err(|source| io_error(Operation::InspectPath, path, source))?;
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_ID_INFO, FileIdInfo, GetFileInformationByHandleEx,
        };
        let mut information = std::mem::MaybeUninit::<FILE_ID_INFO>::uninit();
        // SAFETY: file owns a live handle throughout the call. The output buffer
        // has the exact FILE_ID_INFO size and alignment required by FileIdInfo;
        // it is read only after Windows reports successful initialization.
        let success = unsafe {
            GetFileInformationByHandleEx(
                file.as_raw_handle(),
                FileIdInfo,
                information.as_mut_ptr().cast(),
                std::mem::size_of::<FILE_ID_INFO>() as u32,
            )
        };
        let identity = if success == 0 {
            Err(io::Error::last_os_error())
        } else {
            // SAFETY: successful FileIdInfo query initialized this exact structure.
            Ok(unsafe { information.assume_init() })
        };
        windows_metadata(native, identity)
            .map_err(|source| io_error(Operation::InspectPath, path, source))
    }
    #[cfg(not(windows))]
    Ok(native)
}

pub const MAX_SOURCE_BYTES: usize = 1024 * 1024;
pub const MAX_READMES: usize = 32;
pub const MAX_DIRECTORY_ENTRIES: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadmeKind {
    SupportedMarkdown,
    Unsupported,
}

/// A candidate is occupied, not necessarily usable UTF-8 or unambiguous content.
/// All locations are retained; callers, not discovery, decide display/ambiguity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadmeCandidate {
    pub path: PathBuf,
    pub kind: ReadmeKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    InspectPath,
    EnumerateDirectory,
    OpenSource,
    ReadSource,
    CheckExpected,
    CreateStaging,
    WriteStaging,
    PreservePermissions,
    SyncStaging,
    CheckBeforeCommit,
    Rename,
}

impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InspectPath => "inspect the file path",
            Self::EnumerateDirectory => "enumerate README candidates",
            Self::OpenSource => "open the source file",
            Self::ReadSource => "read the source file",
            Self::CheckExpected => "check the planned source",
            Self::CreateStaging => "create a sibling staging file",
            Self::WriteStaging => "write the staging file",
            Self::PreservePermissions => "preserve file permissions",
            Self::SyncStaging => "synchronise the staging file",
            Self::CheckBeforeCommit => "recheck the planned source before replacement",
            Self::Rename => "replace the selected file",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnsafePath {
    ParentTraversal,
    OutsideRoot,
    SymlinkOrReparsePoint,
    NotDirectory,
    NotRegularFile,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resource {
    SourceBytes,
    ReadmeCandidates,
    DirectoryEntries,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StaleReason {
    Bytes,
    IdentityOrMetadata,
    Permissions,
}

#[derive(Debug)]
pub enum Failure {
    Io(io::Error),
    Unsafe(UnsafePath),
    Limit {
        resource: Resource,
        limit: usize,
        /// Observed length/count, or the first refused sentinel.
        observed: u64,
    },
    Stale(StaleReason),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "{}", display(error)),
            Self::Unsafe(reason) => f.write_str(match reason {
                UnsafePath::ParentTraversal => "parent-directory traversal is not allowed",
                UnsafePath::OutsideRoot => "the path is outside the selected repository directory",
                UnsafePath::SymlinkOrReparsePoint => {
                    "symlinks and reparse points are not supported"
                }
                UnsafePath::NotDirectory => "a required path component is not a directory",
                UnsafePath::NotRegularFile => "the target is not an existing regular file",
            }),
            Self::Limit {
                resource,
                limit,
                observed,
            } => {
                let subject = match resource {
                    Resource::SourceBytes => "source byte",
                    Resource::ReadmeCandidates => "README candidate",
                    Resource::DirectoryEntries => "directory entry",
                };
                write!(
                    f,
                    "the {subject} limit of {limit} was exceeded (observed {observed})"
                )
            }
            Self::Stale(reason) => f.write_str(match reason {
                StaleReason::Bytes => "the source bytes changed after planning",
                StaleReason::IdentityOrMetadata => {
                    "the source identity or metadata changed during preparation"
                }
                StaleReason::Permissions => "the source permissions changed after planning",
            }),
        }
    }
}

/// An error never means that successful rename was undone. Every error produced
/// here precedes rename success; other processes may independently change files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteState {
    NotReplaced,
}

#[derive(Debug)]
pub struct CleanupFailure {
    pub path: PathBuf,
    pub failure: Failure,
}

#[derive(Debug)]
pub struct Error {
    pub operation: Operation,
    /// Actual failing path: ancestor, source, directory, or staging file.
    pub path: PathBuf,
    pub failure: Failure,
    /// Present for replacement failures, independent of the failing path.
    pub destination: Option<PathBuf>,
    /// Retained even after successful handled cleanup.
    pub staging_path: Option<PathBuf>,
    pub cleanup: Option<CleanupFailure>,
    pub write_state: WriteState,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Could not {} at '{}': {}.",
            self.operation,
            display(self.path.display()),
            self.failure
        )?;
        if let Some(destination) = &self.destination {
            write!(
                f,
                " The selected file '{}' was not replaced.",
                display(destination.display())
            )?;
        }
        if let Some(cleanup) = &self.cleanup {
            write!(
                f,
                " Could not remove staging file '{}': {}. A staging file may remain; inspect this path before removing it.",
                display(cleanup.path.display()),
                cleanup.failure
            )?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.failure {
            Failure::Io(error) => Some(error),
            _ => None,
        }
    }
}

fn error(operation: Operation, path: &Path, failure: Failure) -> Error {
    Error {
        operation,
        path: path.to_owned(),
        failure,
        destination: None,
        staging_path: None,
        cleanup: None,
        write_state: WriteState::NotReplaced,
    }
}

fn io_error(operation: Operation, path: &Path, source: io::Error) -> Error {
    error(operation, path, Failure::Io(source))
}

fn reject_parent_traversal(path: &Path) -> Result<(), Error> {
    if path
        .components()
        .any(|component| component == Component::ParentDir)
    {
        return Err(error(
            Operation::InspectPath,
            path,
            Failure::Unsafe(UnsafePath::ParentTraversal),
        ));
    }
    Ok(())
}

fn absolute(path: &Path) -> Result<PathBuf, Error> {
    reject_parent_traversal(path)?;
    std::path::absolute(path).map_err(|source| io_error(Operation::InspectPath, path, source))
}

fn root_and_path(root: &Path, path: &Path) -> Result<(PathBuf, PathBuf), Error> {
    let root = absolute(root)?;
    // Joining onto a Windows verbatim root can normalize parent components.
    // Reject them in the original native input before constructing the target.
    reject_parent_traversal(path)?;
    let path = absolute(&if path.is_absolute() {
        path.to_owned()
    } else {
        root.join(path)
    })?;
    if !path.starts_with(&root) || path == root {
        return Err(error(
            Operation::InspectPath,
            &path,
            Failure::Unsafe(UnsafePath::OutsideRoot),
        ));
    }
    Ok((root, path))
}

fn is_link(metadata: &Metadata) -> bool {
    if metadata.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // FILE_ATTRIBUTE_REPARSE_POINT also covers junctions, not only symlinks.
        return metadata.file_attributes() & 0x400 != 0;
    }
    #[cfg(not(windows))]
    false
}

fn inspect(path: &Path) -> Result<Metadata, Error> {
    #[cfg(not(windows))]
    let metadata = fs::symlink_metadata(path)
        .map_err(|source| io_error(Operation::InspectPath, path, source))?;
    #[cfg(windows)]
    let metadata = {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES,
        };
        // Metadata-only access admits directories without requesting their data.
        // Open the final reparse point itself; the handle's metadata below must
        // reject it rather than following it. Ancestor races remain as documented.
        let file = OpenOptions::new()
            .access_mode(FILE_READ_ATTRIBUTES)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
            .map_err(|source| io_error(Operation::InspectPath, path, source))?;
        handle_metadata(&file, path)?
    };
    if is_link(&metadata) {
        return Err(error(
            Operation::InspectPath,
            path,
            Failure::Unsafe(UnsafePath::SymlinkOrReparsePoint),
        ));
    }
    Ok(metadata)
}

/// Inspect every absolute ancestor without canonicalizing through symlinks.
fn check_directory(path: &Path) -> Result<(), Error> {
    let mut current = PathBuf::new();
    for component in path.components() {
        current.push(component.as_os_str());
        if matches!(component, Component::Prefix(_)) {
            continue;
        }
        let metadata = inspect(&current)?;
        if !metadata.is_dir() {
            return Err(error(
                Operation::InspectPath,
                &current,
                Failure::Unsafe(UnsafePath::NotDirectory),
            ));
        }
    }
    Ok(())
}

fn check_target(root: &Path, path: &Path) -> Result<Metadata, Error> {
    // Root containment was established when constructing the internal paths.
    check_directory(root)?;
    check_directory(path.parent().expect("contained file has a parent"))?;
    let metadata = inspect(path)?;
    if !metadata.is_file() {
        return Err(error(
            Operation::InspectPath,
            path,
            Failure::Unsafe(UnsafePath::NotRegularFile),
        ));
    }
    Ok(metadata)
}

fn readme_kind(name: &std::ffi::OsStr) -> Option<ReadmeKind> {
    let bytes = name.as_encoded_bytes();
    if bytes.len() < 6 || !bytes[..6].eq_ignore_ascii_case(b"readme") {
        return None;
    }
    if bytes.len() == 6 {
        return Some(ReadmeKind::Unsupported);
    }
    if bytes[6] != b'.' {
        return None;
    }
    let suffix = &bytes[7..];
    Some(
        if [
            b"md".as_slice(),
            b"markdown",
            b"mdown",
            b"mkd",
            b"mkdn",
            b"mdwn",
        ]
        .iter()
        .any(|extension| suffix.eq_ignore_ascii_case(extension))
        {
            ReadmeKind::SupportedMarkdown
        } else {
            ReadmeKind::Unsupported
        },
    )
}

/// Enumerate immediate entries in `.github/`, the root, then `docs/`.
/// Returned paths are absolute and retain actual filename spelling. Every
/// candidate (including bare README/unsupported suffixes) is retained, sorted
/// within its location; no winner is silently chosen. Missing optional directories
/// are ordinary absence; unreadable/unsafe/over-budget locations are errors.
/// The supplied root and its ancestors must not be symlinks/reparse points,
/// including system path aliases; no canonicalization silently follows them.
pub fn discover_readmes(root: &Path) -> Result<Vec<ReadmeCandidate>, Error> {
    let root = absolute(root)?;
    check_directory(&root)?;
    let mut candidates = Vec::new();
    for location in [root.join(".github"), root.clone(), root.join("docs")] {
        match fs::symlink_metadata(&location) {
            Err(source) if source.kind() == io::ErrorKind::NotFound && location != root => continue,
            Err(source) => return Err(io_error(Operation::InspectPath, &location, source)),
            Ok(_) => check_directory(&location)?,
        }
        let entries = fs::read_dir(&location)
            .map_err(|source| io_error(Operation::EnumerateDirectory, &location, source))?;
        let start = candidates.len();
        for (index, entry) in entries.enumerate() {
            if index >= MAX_DIRECTORY_ENTRIES {
                return Err(error(
                    Operation::EnumerateDirectory,
                    &location,
                    Failure::Limit {
                        resource: Resource::DirectoryEntries,
                        limit: MAX_DIRECTORY_ENTRIES,
                        observed: (index + 1) as u64,
                    },
                ));
            }
            let entry = entry
                .map_err(|source| io_error(Operation::EnumerateDirectory, &location, source))?;
            if let Some(kind) = readme_kind(&entry.file_name()) {
                let path = entry.path();
                check_target(&root, &path)?;
                if candidates.len() == MAX_READMES {
                    return Err(error(
                        Operation::EnumerateDirectory,
                        &location,
                        Failure::Limit {
                            resource: Resource::ReadmeCandidates,
                            limit: MAX_READMES,
                            observed: (MAX_READMES + 1) as u64,
                        },
                    ));
                }
                candidates.push(ReadmeCandidate { path, kind });
            }
        }
        candidates[start..].sort_by(|left, right| left.path.cmp(&right.path));
        check_directory(&location)?;
    }
    check_directory(&root)?;
    Ok(candidates)
}

/// Constructed only by a bounded read. Fields are private so arbitrary caller
/// bytes, paths, or permissions cannot masquerade as an observed source.
#[derive(Debug)]
pub struct SourceSnapshot {
    root: PathBuf,
    path: PathBuf,
    original: Vec<u8>,
    metadata: Metadata,
    limit: usize,
}

impl SourceSnapshot {
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn bytes(&self) -> &[u8] {
        &self.original
    }
    pub fn permissions(&self) -> Permissions {
        self.metadata.permissions()
    }
    pub fn limit(&self) -> usize {
        self.limit
    }
}

fn same_identity(left: &Metadata, right: &Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        left.dev() == right.dev() && left.ino() == right.ino()
    }
    #[cfg(windows)]
    {
        left.volume == right.volume && left.file_id == right.file_id
    }
    #[cfg(not(any(unix, windows)))]
    {
        // Portable observations are deliberately not described as immutable
        // handle identity. Final-open reparse checks and repeated bytes still apply.
        left.created().ok() == right.created().ok()
    }
}

fn same_metadata(left: &Metadata, right: &Metadata) -> bool {
    same_identity(left, right)
        && left.len() == right.len()
        && left.modified().ok() == right.modified().ok()
        && left.permissions() == right.permissions()
}

fn bounded_bytes(reader: impl Read, path: &Path, limit: usize) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();
    reader
        .take((limit + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|source| io_error(Operation::ReadSource, path, source))?;
    if bytes.len() > limit {
        return Err(error(
            Operation::ReadSource,
            path,
            Failure::Limit {
                resource: Resource::SourceBytes,
                limit,
                observed: bytes.len() as u64,
            },
        ));
    }
    Ok(bytes)
}

fn open_source(path: &Path) -> Result<File, Error> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_FLAG_OPEN_REPARSE_POINT: inspect a swapped-in reparse point
        // itself, never read through it. The handle metadata below rejects it.
        options.custom_flags(0x0020_0000);
    }
    options
        .open(path)
        .map_err(|source| io_error(Operation::OpenSource, path, source))
}

/// Read binary bytes without normalization. Relative `path` is relative to `root`,
/// never the invocation directory; absolute paths must be contained by `root`.
/// `limit` can narrow, but never raise, the 1 MiB badge I/O ceiling. Metadata is
/// checked before opening/allocation, followed by a `take(limit + 1)` sentinel
/// read, handle checks, and repeated ancestor/target observations.
pub fn read_snapshot(root: &Path, path: &Path, limit: usize) -> Result<SourceSnapshot, Error> {
    let (root, path) = root_and_path(root, path)?;
    let limit = limit.min(MAX_SOURCE_BYTES);
    let before = check_target(&root, &path)?;
    if before.len() > limit as u64 {
        return Err(error(
            Operation::ReadSource,
            &path,
            Failure::Limit {
                resource: Resource::SourceBytes,
                limit,
                observed: before.len(),
            },
        ));
    }
    let mut file = open_source(&path)?;
    let opened = handle_metadata(&file, &path)?;
    if is_link(&opened) || !opened.is_file() || !same_metadata(&before, &opened) {
        return Err(error(
            Operation::ReadSource,
            &path,
            Failure::Stale(StaleReason::IdentityOrMetadata),
        ));
    }
    let original = bounded_bytes(&mut file, &path, limit)?;
    let after = handle_metadata(&file, &path)?;
    let current = check_target(&root, &path)?;
    if !same_metadata(&opened, &after)
        || !same_metadata(&after, &current)
        || original.len() as u64 != after.len()
    {
        return Err(error(
            Operation::ReadSource,
            &path,
            Failure::Stale(StaleReason::IdentityOrMetadata),
        ));
    }
    Ok(SourceSnapshot {
        root,
        path,
        original,
        metadata: after,
        limit,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplaceOutcome {
    Unchanged,
    Updated,
}

fn verify_expected(snapshot: &SourceSnapshot) -> Result<(), Error> {
    let current = read_snapshot(&snapshot.root, &snapshot.path, snapshot.limit)?;
    if current.original != snapshot.original {
        return Err(error(
            Operation::CheckExpected,
            &snapshot.path,
            Failure::Stale(StaleReason::Bytes),
        ));
    }
    if current.metadata.permissions() != snapshot.metadata.permissions() {
        return Err(error(
            Operation::CheckExpected,
            &snapshot.path,
            Failure::Stale(StaleReason::Permissions),
        ));
    }
    if !same_identity(&current.metadata, &snapshot.metadata) {
        return Err(error(
            Operation::CheckExpected,
            &snapshot.path,
            Failure::Stale(StaleReason::IdentityOrMetadata),
        ));
    }
    Ok(())
}

/// Reuse the same byte, permission and identity checks as replacement without
/// acquiring write authority.
pub(super) fn recheck_snapshot(snapshot: &SourceSnapshot) -> Result<(), Error> {
    verify_expected(snapshot)
}

pub(super) fn prepare_root(root: &Path) -> Result<PathBuf, Error> {
    let root = absolute(root)?;
    check_directory(&root)?;
    Ok(root)
}

pub(super) fn dependency_changed(path: &Path) -> Error {
    error(
        Operation::CheckExpected,
        path,
        Failure::Stale(StaleReason::IdentityOrMetadata),
    )
}

pub(super) fn check_candidate_size(path: &Path, size: usize) -> Result<(), Error> {
    if size > MAX_SOURCE_BYTES {
        return Err(error(
            Operation::CheckExpected,
            path,
            Failure::Limit {
                resource: Resource::SourceBytes,
                limit: MAX_SOURCE_BYTES,
                observed: size as u64,
            },
        ));
    }
    Ok(())
}

/// Optional files still use the normal safe ancestor policy. Only genuine
/// absence is optional; symlinks, inaccessible ancestors and special files fail.
pub(super) fn optional_snapshot(
    root: &Path,
    path: &Path,
    limit: usize,
) -> Result<Option<SourceSnapshot>, Error> {
    let (root, path) = root_and_path(root, path)?;
    check_directory(&root)?;
    let mut ancestor = root.clone();
    for component in path
        .strip_prefix(&root)
        .expect("contained path")
        .components()
    {
        ancestor.push(component.as_os_str());
        match fs::symlink_metadata(&ancestor) {
            Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(io_error(Operation::InspectPath, &ancestor, source)),
            Ok(_) if ancestor != path => check_directory(&ancestor)?,
            Ok(_) => return read_snapshot(&root, &path, limit).map(Some),
        }
    }
    unreachable!("contained file has a leaf")
}

/// Recheck the observed source, skip byte-identical candidates without staging,
/// or exclusively create a hidden sibling, write all bytes, copy snapshot
/// permissions, sync, close, bounded-reread the destination, and atomically rename.
/// Every `Err` precedes successful rename. After rename, no fallible work is run.
/// Callers own content validation and must retain `Updated` if later output fails.
pub fn replace_expected(
    snapshot: &SourceSnapshot,
    candidate: &[u8],
) -> Result<ReplaceOutcome, Error> {
    replace_with(snapshot, candidate, |_, _| Ok(()), TempPath::close)
}

// Private deterministic seams exercise partial staging, final stale checks, and
// cleanup failures without adding a public mutation/fault-injection interface.
fn replace_with(
    snapshot: &SourceSnapshot,
    candidate: &[u8],
    mut before: impl FnMut(Operation, &Path) -> io::Result<()>,
    cleanup: impl FnOnce(TempPath) -> io::Result<()>,
) -> Result<ReplaceOutcome, Error> {
    let attach = |mut error: Error| {
        error.destination = Some(snapshot.path.clone());
        error
    };
    before(Operation::CheckExpected, &snapshot.path)
        .map_err(|source| attach(io_error(Operation::CheckExpected, &snapshot.path, source)))?;
    verify_expected(snapshot).map_err(&attach)?;
    if candidate.len() > snapshot.limit {
        return Err(attach(error(
            Operation::CheckExpected,
            &snapshot.path,
            Failure::Limit {
                resource: Resource::SourceBytes,
                limit: snapshot.limit,
                observed: candidate.len() as u64,
            },
        )));
    }
    if candidate == snapshot.bytes() {
        return Ok(ReplaceOutcome::Unchanged);
    }
    let parent = snapshot.path.parent().expect("snapshot path has a parent");
    before(Operation::CreateStaging, parent)
        .map_err(|source| attach(io_error(Operation::CreateStaging, parent, source)))?;
    // Re-observe after any preparation immediately before creating a sibling.
    verify_expected(snapshot).map_err(&attach)?;
    let mut staged = Builder::new()
        .prefix(".hydragen-badge-")
        .tempfile_in(parent)
        .map_err(|source| attach(io_error(Operation::CreateStaging, parent, source)))?;
    let staging_path = staged.path().to_owned();
    let prepared = (|| {
        for operation in [
            Operation::WriteStaging,
            Operation::PreservePermissions,
            Operation::SyncStaging,
        ] {
            before(operation, &staging_path)
                .map_err(|source| io_error(operation, &staging_path, source))?;
            let result = match operation {
                Operation::WriteStaging => staged.write_all(candidate),
                Operation::PreservePermissions => staged
                    .as_file()
                    .set_permissions(snapshot.metadata.permissions()),
                Operation::SyncStaging => staged.as_file().sync_all(),
                _ => unreachable!(),
            };
            result.map_err(|source| io_error(operation, &staging_path, source))?;
        }
        handle_metadata(staged.as_file(), &staging_path)
    })();
    let mut staged = staged.into_temp_path();
    let result = prepared.and_then(|prepared_metadata| {
        before(Operation::CheckBeforeCommit, &snapshot.path)
            .map_err(|source| io_error(Operation::CheckBeforeCommit, &snapshot.path, source))?;
        before(Operation::Rename, &snapshot.path)
            .map_err(|source| io_error(Operation::Rename, &snapshot.path, source))?;
        let staged_source = read_snapshot(&snapshot.root, &staging_path, snapshot.limit)?;
        if staged_source.bytes() != candidate
            || !same_metadata(&staged_source.metadata, &prepared_metadata)
        {
            return Err(error(
                Operation::CheckBeforeCommit,
                &staging_path,
                Failure::Stale(StaleReason::IdentityOrMetadata),
            ));
        }
        verify_expected(snapshot).map_err(|mut error| {
            error.operation = Operation::CheckBeforeCommit;
            error
        })?;
        fs::rename(&staged, &snapshot.path)
            .map_err(|source| io_error(Operation::Rename, &snapshot.path, source))
    });
    if let Err(error) = result {
        let mut error = attach(error);
        error.staging_path = Some(staging_path.clone());
        // Do not unlink through a parent now observed to be unsafe. Disarm Drop
        // as well: it would otherwise retry the same path-based removal. This
        // remains an observation, not complete ancestor-race elimination.
        let cleanup_failure = match check_directory(parent) {
            Ok(()) => cleanup(staged).err().map(Failure::Io),
            Err(problem) => {
                staged.disable_cleanup(true);
                Some(problem.failure)
            }
        };
        error.cleanup = cleanup_failure.map(|failure| CleanupFailure {
            path: staging_path,
            failure,
        });
        return Err(error);
    }
    staged.disable_cleanup(true);
    Ok(ReplaceOutcome::Updated)
}

/// State of the exact new target, independent of any directories already created.
/// Partial includes an empty exclusively-created file or an unconfirmed close.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreationState {
    NotCreated,
    Partial,
    Created,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreationOperation {
    Prepare,
    Recheck,
    CreateDirectory,
    CreateFile,
    Write,
    Sync,
    Close,
}

#[derive(Debug)]
pub struct CreationError {
    pub operation: CreationOperation,
    pub path: PathBuf,
    pub destination: PathBuf,
    pub failure: Failure,
    pub state: CreationState,
    pub bytes_written: usize,
    pub synced: bool,
    /// Only directories exclusively created by this execution, in creation order.
    /// They are retained on failure, never recursively cleaned up.
    pub created_directories: Vec<PathBuf>,
}

impl fmt::Display for CreationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Could not complete badge-file creation at '{}': {}. ",
            display(self.path.display()),
            self.failure
        )?;
        f.write_str(match self.state {
            CreationState::NotCreated => "The target file was not created.",
            CreationState::Partial => "The target file was created but writing, synchronising, or closing it did not complete.",
            CreationState::Created => "The target file was already created.",
        })?;
        if !self.created_directories.is_empty() {
            f.write_str(" Previously created workflow directories remain.")?;
        }
        Ok(())
    }
}

impl std::error::Error for CreationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.failure {
            Failure::Io(error) => Some(error),
            _ => None,
        }
    }
}

fn creation_error(
    operation: CreationOperation,
    destination: &Path,
    problem: Error,
) -> CreationError {
    CreationError {
        operation,
        path: problem.path,
        destination: destination.to_owned(),
        failure: problem.failure,
        state: CreationState::NotCreated,
        bytes_written: 0,
        synced: false,
        created_directories: Vec::new(),
    }
}

fn creation_io(operation: CreationOperation, path: &Path, source: io::Error) -> CreationError {
    creation_error(
        operation,
        path,
        io_error(Operation::InspectPath, path, source),
    )
}

fn require_absent(path: &Path) -> Result<(), Error> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(io_error(Operation::InspectPath, path, source)),
        Ok(_) => Err(io_error(
            Operation::InspectPath,
            path,
            io::Error::new(
                io::ErrorKind::AlreadyExists,
                "the planned absent target is occupied",
            ),
        )),
    }
}

fn recheck_parent(path: &Path, expected: &Metadata) -> Result<(), Error> {
    check_directory(path)?;
    if !same_identity(&inspect(path)?, expected) {
        return Err(error(
            Operation::InspectPath,
            path,
            Failure::Stale(StaleReason::IdentityOrMetadata),
        ));
    }
    Ok(())
}

/// An absent target and bounded owned candidate. Private fields prevent callers
/// from substituting arbitrary paths, parent observations or unbounded bytes.
/// Preparation neither reserves the target nor creates directories.
#[derive(Debug)]
pub struct PreparedCreation {
    root: PathBuf,
    path: PathBuf,
    parent: Metadata,
    candidate: Vec<u8>,
}

impl PreparedCreation {
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn candidate(&self) -> &[u8] {
        &self.candidate
    }
}

#[derive(Debug)]
pub struct CreationOutcome {
    pub path: PathBuf,
    pub state: CreationState,
    pub bytes_written: usize,
    pub synced: bool,
    pub created_directories: Vec<PathBuf>,
}

/// All parent directories must already exist. Workflow-directory preparation is
/// deliberately separate; callers can disclose/retain that partial work.
pub fn prepare_creation(
    root: &Path,
    path: &Path,
    candidate: &[u8],
) -> Result<PreparedCreation, CreationError> {
    let (root, path) = root_and_path(root, path)
        .map_err(|problem| creation_error(CreationOperation::Prepare, path, problem))?;
    let attach = |problem| creation_error(CreationOperation::Prepare, &path, problem);
    if candidate.len() > MAX_SOURCE_BYTES {
        return Err(attach(error(
            Operation::InspectPath,
            &path,
            Failure::Limit {
                resource: Resource::SourceBytes,
                limit: MAX_SOURCE_BYTES,
                observed: candidate.len() as u64,
            },
        )));
    }
    check_directory(&root).map_err(&attach)?;
    let parent_path = path.parent().expect("contained target has a parent");
    check_directory(parent_path).map_err(&attach)?;
    let parent = inspect(parent_path).map_err(&attach)?;
    require_absent(&path).map_err(&attach)?;
    Ok(PreparedCreation {
        root,
        path,
        parent,
        candidate: candidate.to_owned(),
    })
}

#[cfg(unix)]
fn close_created(file: File) -> io::Result<()> {
    use std::os::fd::IntoRawFd;
    // Do not retry close: after EINTR descriptor ownership can be uncertain and
    // retrying could close a reused descriptor.
    if unsafe { libc::close(file.into_raw_fd()) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(windows)]
fn close_created(file: File) -> io::Result<()> {
    use std::os::windows::io::IntoRawHandle;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
    }
    if unsafe { CloseHandle(file.into_raw_handle()) } != 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(not(any(unix, windows)))]
fn close_created(file: File) -> io::Result<()> {
    drop(file);
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "explicit file-close confirmation is unavailable on this platform",
    ))
}

/// Exclusively create the exact planned path. Any later occupant, even a safe
/// regular file with identical bytes, is refused. No partial target is removed.
/// Path observations reduce races but are not reservations or atomic parent-CAS.
pub fn execute_creation(plan: PreparedCreation) -> Result<CreationOutcome, CreationError> {
    create_with(
        plan,
        |_, _| Ok(()),
        |file, bytes| file.write(bytes),
        close_created,
    )
}

fn create_with(
    plan: PreparedCreation,
    mut before: impl FnMut(CreationOperation, &Path) -> io::Result<()>,
    mut write: impl FnMut(&mut File, &[u8]) -> io::Result<usize>,
    close: impl FnOnce(File) -> io::Result<()>,
) -> Result<CreationOutcome, CreationError> {
    let attach = |problem| creation_error(CreationOperation::Recheck, &plan.path, problem);
    before(CreationOperation::Recheck, &plan.path)
        .map_err(|source| creation_io(CreationOperation::Recheck, &plan.path, source))?;
    // Re-establish containment through the shared path API, not a second grammar.
    root_and_path(&plan.root, &plan.path).map_err(&attach)?;
    check_directory(&plan.root).map_err(&attach)?;
    let parent = plan.path.parent().expect("prepared target has a parent");
    recheck_parent(parent, &plan.parent).map_err(&attach)?;
    require_absent(&plan.path).map_err(&attach)?;
    before(CreationOperation::CreateFile, &plan.path)
        .map_err(|source| creation_io(CreationOperation::CreateFile, &plan.path, source))?;
    recheck_parent(parent, &plan.parent).map_err(&attach)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let mut file = options
        .open(&plan.path)
        .map_err(|source| creation_io(CreationOperation::CreateFile, &plan.path, source))?;
    let mut written = 0;
    let mut synced = false;
    let mut operation = CreationOperation::Write;
    let result = (|| {
        before(operation, &plan.path)?;
        while written < plan.candidate.len() {
            match write(&mut file, &plan.candidate[written..]) {
                Ok(0) => {
                    return Err(io::Error::new(
                        io::ErrorKind::WriteZero,
                        "could not write the new target",
                    ));
                }
                Ok(count) => written += count,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
        operation = CreationOperation::Sync;
        before(operation, &plan.path)?;
        file.sync_all()?;
        synced = true;
        Ok(())
    })();
    if let Err(source) = result {
        // Closing on this path does not erase the original write/sync failure.
        let _ = close(file);
        let mut error = creation_io(operation, &plan.path, source);
        error.state = CreationState::Partial;
        error.bytes_written = written;
        error.synced = synced;
        return Err(error);
    }
    let close_result = before(CreationOperation::Close, &plan.path);
    let actual_close = close(file);
    if let Err(source) = close_result.and(actual_close) {
        let mut error = creation_io(CreationOperation::Close, &plan.path, source);
        error.state = CreationState::Partial;
        error.bytes_written = written;
        error.synced = synced;
        return Err(error);
    }
    Ok(CreationOutcome {
        path: plan.path,
        state: CreationState::Created,
        bytes_written: written,
        synced,
        created_directories: Vec::new(),
    })
}

#[derive(Debug)]
struct PlannedDirectory {
    path: PathBuf,
    existing: Option<Metadata>,
}

/// Only the exact two workflow parents are supported, never arbitrary mkdir -p.
#[derive(Debug)]
pub struct PreparedWorkflowDirectories {
    root: PathBuf,
    root_metadata: Metadata,
    directories: Vec<PlannedDirectory>,
    association: std::sync::Arc<()>,
}

#[derive(Debug)]
pub struct WorkflowDirectoriesOutcome {
    pub path: PathBuf,
    pub created_directories: Vec<PathBuf>,
    receipt: DirectoryReceipt,
}

#[derive(Debug)]
struct DirectoryReceipt {
    association: std::sync::Arc<()>,
    parent: Metadata,
    root: (PathBuf, Metadata),
    directories: Vec<(PathBuf, Metadata)>,
}

impl PreparedWorkflowDirectories {
    pub(super) fn additions(&self) -> Vec<PathBuf> {
        self.directories
            .iter()
            .filter(|entry| entry.existing.is_none())
            .map(|entry| entry.path.clone())
            .collect()
    }
}

pub fn prepare_workflow_directories(
    root: &Path,
) -> Result<PreparedWorkflowDirectories, CreationError> {
    let root = absolute(root)
        .map_err(|problem| creation_error(CreationOperation::Prepare, root, problem))?;
    let destination = root.join(".github/workflows");
    let attach = |problem| creation_error(CreationOperation::Prepare, &destination, problem);
    check_directory(&root).map_err(&attach)?;
    let root_metadata = inspect(&root).map_err(&attach)?;
    let mut directories = Vec::new();
    let mut absent_parent = false;
    for path in [root.join(".github"), destination.clone()] {
        let existing = if absent_parent {
            None
        } else {
            match fs::symlink_metadata(&path) {
                Err(source) if source.kind() == io::ErrorKind::NotFound => None,
                Err(source) => return Err(attach(io_error(Operation::InspectPath, &path, source))),
                Ok(_) => {
                    check_directory(&path).map_err(&attach)?;
                    Some(inspect(&path).map_err(&attach)?)
                }
            }
        };
        absent_parent = existing.is_none();
        directories.push(PlannedDirectory { path, existing });
    }
    Ok(PreparedWorkflowDirectories {
        root,
        root_metadata,
        directories,
        association: std::sync::Arc::new(()),
    })
}

pub fn execute_workflow_directories(
    plan: PreparedWorkflowDirectories,
) -> Result<WorkflowDirectoriesOutcome, CreationError> {
    directories_with(plan, |_, _| Ok(()))
}

fn directories_with(
    plan: PreparedWorkflowDirectories,
    mut before: impl FnMut(CreationOperation, &Path) -> io::Result<()>,
) -> Result<WorkflowDirectoriesOutcome, CreationError> {
    directories_checked(plan, &mut before, |_| Ok(()))
}

/// The aggregate installer checks its other dependencies before each directory
/// step, with the exact additions already made by this execution.
pub(super) fn execute_workflow_directories_checked(
    plan: PreparedWorkflowDirectories,
    check: impl FnMut(&[PathBuf]) -> Result<(), Error>,
) -> Result<WorkflowDirectoriesOutcome, CreationError> {
    directories_checked(plan, |_, _| Ok(()), check)
}

fn directories_checked(
    plan: PreparedWorkflowDirectories,
    mut before: impl FnMut(CreationOperation, &Path) -> io::Result<()>,
    mut check: impl FnMut(&[PathBuf]) -> Result<(), Error>,
) -> Result<WorkflowDirectoriesOutcome, CreationError> {
    let destination = plan.root.join(".github/workflows");
    let mut created = Vec::new();
    let root_receipt = (plan.root.clone(), plan.root_metadata.clone());
    let mut directory_receipts = Vec::new();
    let mut parent_path = plan.root.clone();
    let mut parent_metadata = plan.root_metadata;
    for directory in plan.directories {
        let result = (|| {
            check(&created)?;
            before(CreationOperation::Recheck, &directory.path)
                .map_err(|source| io_error(Operation::InspectPath, &directory.path, source))?;
            root_and_path(&plan.root, &directory.path)?;
            recheck_parent(&parent_path, &parent_metadata)?;
            if let Some(existing) = directory.existing {
                recheck_parent(&directory.path, &existing)?;
            } else {
                require_absent(&directory.path)?;
                before(CreationOperation::CreateDirectory, &directory.path)
                    .map_err(|source| io_error(Operation::InspectPath, &directory.path, source))?;
                recheck_parent(&parent_path, &parent_metadata)?;
                // create_dir is exclusive. AlreadyExists is never adopted.
                fs::create_dir(&directory.path)
                    .map_err(|source| io_error(Operation::InspectPath, &directory.path, source))?;
                created.push(directory.path.clone());
                check_directory(&directory.path)?;
            }
            inspect(&directory.path)
        })();
        match result {
            Ok(metadata) => {
                directory_receipts.push((directory.path.clone(), metadata.clone()));
                parent_path = directory.path;
                parent_metadata = metadata;
            }
            Err(problem) => {
                let mut error =
                    creation_error(CreationOperation::CreateDirectory, &destination, problem);
                error.created_directories = created;
                return Err(error);
            }
        }
    }
    Ok(WorkflowDirectoriesOutcome {
        path: destination,
        created_directories: created,
        receipt: DirectoryReceipt {
            association: plan.association,
            parent: parent_metadata,
            root: root_receipt,
            directories: directory_receipts,
        },
    })
}

/// A candidate for the one dedicated caller, fixed before any missing workflow
/// parents are created. This cannot be executed without its directory receipt.
#[derive(Debug)]
pub(super) struct PreparedProjectedCreation {
    root: PathBuf,
    path: PathBuf,
    candidate: Vec<u8>,
    association: std::sync::Arc<()>,
}

pub(super) fn prepare_projected_creation(
    directories: &PreparedWorkflowDirectories,
    path: &Path,
    candidate: &[u8],
) -> Result<PreparedProjectedCreation, CreationError> {
    let expected = directories.root.join(super::workflow::CALLER_PATH);
    let attach = |problem| creation_error(CreationOperation::Prepare, &expected, problem);
    let (_, path) = root_and_path(&directories.root, path).map_err(&attach)?;
    if path != expected {
        return Err(attach(error(
            Operation::InspectPath,
            &path,
            Failure::Unsafe(UnsafePath::OutsideRoot),
        )));
    }
    if candidate.len() > MAX_SOURCE_BYTES {
        return Err(attach(error(
            Operation::InspectPath,
            &path,
            Failure::Limit {
                resource: Resource::SourceBytes,
                limit: MAX_SOURCE_BYTES,
                observed: candidate.len() as u64,
            },
        )));
    }
    recheck_parent(&directories.root, &directories.root_metadata).map_err(&attach)?;
    for directory in &directories.directories {
        if let Some(metadata) = &directory.existing {
            recheck_parent(&directory.path, metadata).map_err(&attach)?;
        } else {
            require_absent(&directory.path).map_err(&attach)?;
            break;
        }
    }
    if directories
        .directories
        .iter()
        .all(|entry| entry.existing.is_some())
    {
        require_absent(&path).map_err(&attach)?;
    }
    Ok(PreparedProjectedCreation {
        root: directories.root.clone(),
        path,
        candidate: candidate.to_owned(),
        association: directories.association.clone(),
    })
}

pub(super) fn bind_projected_creation(
    projected: PreparedProjectedCreation,
    executed: &WorkflowDirectoriesOutcome,
) -> Result<PreparedCreation, CreationError> {
    let attach = |problem| creation_error(CreationOperation::Recheck, &projected.path, problem);
    let parent = projected.path.parent().expect("fixed caller parent");
    if !std::sync::Arc::ptr_eq(&projected.association, &executed.receipt.association)
        || parent != executed.path
    {
        return Err(attach(error(
            Operation::CheckExpected,
            &projected.path,
            Failure::Stale(StaleReason::IdentityOrMetadata),
        )));
    }
    recheck_workflow_receipt(executed).map_err(&attach)?;
    recheck_parent(parent, &executed.receipt.parent).map_err(&attach)?;
    require_absent(&projected.path).map_err(&attach)?;
    Ok(PreparedCreation {
        root: projected.root,
        path: projected.path,
        parent: executed.receipt.parent.clone(),
        candidate: projected.candidate,
    })
}

pub(super) fn recheck_workflow_receipt(outcome: &WorkflowDirectoriesOutcome) -> Result<(), Error> {
    recheck_parent(&outcome.receipt.root.0, &outcome.receipt.root.1)?;
    for (path, metadata) in &outcome.receipt.directories {
        recheck_parent(path, metadata)?;
    }
    Ok(())
}

#[derive(Debug)]
struct FootprintLocation {
    path: PathBuf,
    existing: Option<Metadata>,
}

/// Counts and absence checks remain in this module, alongside their path policy.
/// Owned additions are supplied only by the aggregate executor's actual ledger.
#[derive(Debug)]
pub(super) struct PreparedFootprint {
    root: PathBuf,
    additions: Vec<PathBuf>,
    transient_parents: Vec<PathBuf>,
    locations: Vec<FootprintLocation>,
}

fn directory_count(path: &Path) -> Result<usize, Error> {
    check_directory(path)?;
    let entries = fs::read_dir(path)
        .map_err(|source| io_error(Operation::EnumerateDirectory, path, source))?;
    let mut count = 0;
    for entry in entries {
        entry.map_err(|source| io_error(Operation::EnumerateDirectory, path, source))?;
        count += 1;
        if count > MAX_DIRECTORY_ENTRIES {
            return Err(directory_limit(path, count));
        }
    }
    Ok(count)
}

fn directory_limit(path: &Path, count: usize) -> Error {
    error(
        Operation::EnumerateDirectory,
        path,
        Failure::Limit {
            resource: Resource::DirectoryEntries,
            limit: MAX_DIRECTORY_ENTRIES,
            observed: count as u64,
        },
    )
}

fn optional_directory(root: &Path, path: &Path) -> Result<Option<Metadata>, Error> {
    check_directory(root)?;
    let mut current = root.to_owned();
    for part in path
        .strip_prefix(root)
        .expect("contained directory")
        .components()
    {
        current.push(part.as_os_str());
        match fs::symlink_metadata(&current) {
            Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(io_error(Operation::InspectPath, &current, source)),
            Ok(_) => check_directory(&current)?,
        }
    }
    inspect(path).map(Some)
}

pub(super) fn prepare_footprint(
    root: &Path,
    additions: &[PathBuf],
    transient_parents: &[PathBuf],
) -> Result<PreparedFootprint, Error> {
    let root = absolute(root)?;
    check_directory(&root)?;
    let mut paths = vec![root.clone(), root.join(".github"), root.join("docs")];
    let mut unique = Vec::new();
    for path in additions {
        let (_, path) = root_and_path(&root, path)?;
        if !unique.contains(&path) {
            unique.push(path.clone());
        }
        let parent = path.parent().expect("contained target").to_owned();
        if !paths.contains(&parent) {
            paths.push(parent);
        }
    }
    let mut transient = Vec::new();
    for parent in transient_parents {
        let parent = absolute(parent)?;
        if !parent.starts_with(&root) {
            return Err(error(
                Operation::InspectPath,
                &parent,
                Failure::Unsafe(UnsafePath::OutsideRoot),
            ));
        }
        if !paths.contains(&parent) {
            paths.push(parent.clone());
        }
        if !transient.contains(&parent) {
            transient.push(parent);
        }
    }
    let mut locations = Vec::new();
    for path in paths {
        locations.push(FootprintLocation {
            existing: optional_directory(&root, &path)?,
            path,
        });
    }
    let plan = PreparedFootprint {
        root,
        additions: unique,
        transient_parents: transient,
        locations,
    };
    plan.recheck(&[])?;
    Ok(plan)
}

impl PreparedFootprint {
    pub(super) fn recheck(&self, owned: &[PathBuf]) -> Result<(), Error> {
        for path in &self.additions {
            if !owned.contains(path) {
                // A missing prepared ancestor makes this absence implied. Never
                // follow a newly introduced symlink while checking it.
                if optional_directory(&self.root, path.parent().expect("parent"))?.is_some() {
                    require_absent(path)?;
                }
            }
        }
        for location in &self.locations {
            let actual = optional_directory(&self.root, &location.path)?;
            match (&location.existing, &actual) {
                (Some(expected), Some(_)) => recheck_parent(&location.path, expected)?,
                (None, Some(_)) if owned.contains(&location.path) => (),
                (None, None) => (),
                _ => {
                    return Err(error(
                        Operation::CheckExpected,
                        &location.path,
                        Failure::Stale(StaleReason::IdentityOrMetadata),
                    ));
                }
            }
            let count = if actual.is_some() {
                directory_count(&location.path)?
            } else {
                0
            };
            let remaining = self
                .additions
                .iter()
                .filter(|path| {
                    path.parent() == Some(location.path.as_path()) && !owned.contains(path)
                })
                .count();
            let transient = usize::from(self.transient_parents.contains(&location.path));
            if count + remaining + transient > MAX_DIRECTORY_ENTRIES {
                return Err(directory_limit(
                    &location.path,
                    count + remaining + transient,
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod aggregate_tests {
    use super::*;

    fn fixture() -> (tempfile::TempDir, PathBuf) {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        (directory, root)
    }

    #[test]
    fn projected_creation_rejects_other_plan_receipt_even_same_path() {
        let (_directory, root) = fixture();
        let first = prepare_workflow_directories(&root).unwrap();
        let second = prepare_workflow_directories(&root).unwrap();
        let projected = prepare_projected_creation(
            &first,
            Path::new(super::super::workflow::CALLER_PATH),
            b"candidate",
        )
        .unwrap();
        let executed = execute_workflow_directories(second).unwrap();
        let error = bind_projected_creation(projected, &executed).unwrap_err();
        assert!(matches!(error.failure, Failure::Stale(_)));
        assert!(!root.join(super::super::workflow::CALLER_PATH).exists());
    }

    #[test]
    fn projected_creation_binds_only_exact_scoped_caller_and_bounded_candidate() {
        let (_directory, root) = fixture();
        let directories = prepare_workflow_directories(&root).unwrap();
        for path in ["README.md", ".github/workflows/other.yml", "../outside"] {
            assert!(prepare_projected_creation(&directories, Path::new(path), b"bytes").is_err());
        }
        let path = Path::new(super::super::workflow::CALLER_PATH);
        assert!(
            prepare_projected_creation(&directories, path, &vec![0; MAX_SOURCE_BYTES + 1]).is_err()
        );
        assert!(!root.join(".github").exists());
        let projected = prepare_projected_creation(&directories, path, b"bytes").unwrap();
        let executed = execute_workflow_directories(directories).unwrap();
        let plan = bind_projected_creation(projected, &executed).unwrap();
        assert_eq!(plan.candidate(), b"bytes");
        execute_creation(plan).unwrap();
        assert_eq!(fs::read(root.join(path)).unwrap(), b"bytes");
    }

    #[test]
    fn projected_binding_refuses_replaced_parent_not_adopts_new_matching_path() {
        let (_directory, root) = fixture();
        let directories = prepare_workflow_directories(&root).unwrap();
        let projected = prepare_projected_creation(
            &directories,
            Path::new(super::super::workflow::CALLER_PATH),
            b"bytes",
        )
        .unwrap();
        let executed = execute_workflow_directories(directories).unwrap();
        fs::rename(
            root.join(".github/workflows"),
            root.join(".github/retained-workflows"),
        )
        .unwrap();
        fs::create_dir(root.join(".github/workflows")).unwrap();
        assert!(bind_projected_creation(projected, &executed).is_err());
        assert!(!root.join(super::super::workflow::CALLER_PATH).exists());
        assert!(root.join(".github/retained-workflows").exists());
    }

    #[test]
    fn projected_binding_refuses_later_occupant_even_identical_bytes() {
        let (_directory, root) = fixture();
        let directories = prepare_workflow_directories(&root).unwrap();
        let projected = prepare_projected_creation(
            &directories,
            Path::new(super::super::workflow::CALLER_PATH),
            b"bytes",
        )
        .unwrap();
        let executed = execute_workflow_directories(directories).unwrap();
        fs::write(root.join(super::super::workflow::CALLER_PATH), b"bytes").unwrap();
        assert!(bind_projected_creation(projected, &executed).is_err());
    }

    #[test]
    fn scoped_directory_dependency_failure_retains_first_created_directory() {
        let (_directory, root) = fixture();
        let directories = prepare_workflow_directories(&root).unwrap();
        let failure = execute_workflow_directories_checked(directories, |created| {
            if created.is_empty() {
                Ok(())
            } else {
                Err(dependency_changed(&root))
            }
        })
        .unwrap_err();
        assert_eq!(failure.created_directories, [root.join(".github")]);
        assert!(root.join(".github").is_dir());
        assert!(!root.join(".github/workflows").exists());
    }

    #[test]
    fn footprint_deduplicates_additions_and_accounts_only_completed_owned_paths() {
        let (_directory, root) = fixture();
        for index in 0..511 {
            fs::write(root.join(format!("file-{index}")), b"").unwrap();
        }
        let target = root.join("README.md");
        let footprint = prepare_footprint(&root, &[target.clone(), target.clone()], &[]).unwrap();
        fs::write(&target, b"created by this invocation").unwrap();
        assert!(footprint.recheck(&[]).is_err()); // not an authorised owned addition
        footprint.recheck(&[target]).unwrap();
    }

    #[test]
    fn footprint_counts_transient_staging_and_rechecks_external_growth() {
        let (_directory, root) = fixture();
        for index in 0..511 {
            fs::write(root.join(format!("file-{index}")), b"").unwrap();
        }
        let footprint = prepare_footprint(&root, &[], &[root.clone()]).unwrap();
        fs::write(root.join("external"), b"").unwrap();
        assert!(matches!(
            footprint.recheck(&[]).unwrap_err().failure,
            Failure::Limit { .. }
        ));
    }

    #[test]
    fn optional_snapshot_refuses_unsafe_parent_and_distinguishes_missing_parent() {
        let (_directory, root) = fixture();
        assert!(
            optional_snapshot(&root, Path::new("absent/file"), 32)
                .unwrap()
                .is_none()
        );
        fs::write(root.join("not-a-directory"), b"unchanged").unwrap();
        assert!(optional_snapshot(&root, Path::new("not-a-directory/file"), 32).is_err());
        assert!(optional_snapshot(&root, Path::new("../outside"), 32).is_err());
        assert_eq!(
            fs::read(root.join("not-a-directory")).unwrap(),
            b"unchanged"
        );
    }

    #[test]
    fn aggregate_snapshot_recheck_preserves_identity_and_permission_checks() {
        let (_directory, root) = fixture();
        let path = root.join("README.md");
        fs::write(&path, b"same").unwrap();
        let snapshot = read_snapshot(&root, &path, 32).unwrap();
        fs::rename(&path, root.join("retained")).unwrap();
        fs::write(&path, b"same").unwrap();
        assert!(matches!(
            recheck_snapshot(&snapshot).unwrap_err().failure,
            Failure::Stale(_)
        ));
    }

    #[cfg(windows)]
    #[test]
    fn windows_identity_uses_volume_and_all_file_id_bytes_not_identical_metadata() {
        use windows_sys::Win32::Storage::FileSystem::{FILE_ID_128, FILE_ID_INFO};
        let (_directory, root) = fixture();
        let path = root.join("README.md");
        fs::write(&path, b"same").unwrap();
        let native = fs::metadata(&path).unwrap();
        let observed = |volume, file_id| {
            windows_metadata(
                native.clone(),
                Ok(FILE_ID_INFO {
                    VolumeSerialNumber: volume,
                    FileId: FILE_ID_128 {
                        Identifier: file_id,
                    },
                }),
            )
            .unwrap()
        };
        let original = observed(7, [1; 16]);
        assert!(same_identity(&original, &observed(7, [1; 16])));
        assert!(same_metadata(&original, &observed(7, [1; 16])));
        assert!(!same_identity(&original, &observed(8, [1; 16])));
        for index in 0..16 {
            let mut changed_id = [1; 16];
            changed_id[index] = 2;
            let replacement = observed(7, changed_id);
            assert_eq!(original.created().unwrap(), replacement.created().unwrap());
            assert_eq!(original.permissions(), replacement.permissions());
            assert!(!same_identity(&original, &replacement));
            assert!(!same_metadata(&original, &replacement));
        }
    }

    #[cfg(windows)]
    #[test]
    fn failed_windows_identity_query_has_no_timestamp_or_missing_identity_fallback() {
        let (_directory, root) = fixture();
        let path = root.join("README.md");
        fs::write(&path, b"same").unwrap();
        for code in [50, 5] {
            // ERROR_NOT_SUPPORTED and ERROR_ACCESS_DENIED.
            let native = fs::metadata(&path).unwrap();
            let source =
                windows_metadata(native, Err(io::Error::from_raw_os_error(code))).unwrap_err();
            assert_eq!(source.raw_os_error(), Some(code));
            let failure = io_error(Operation::InspectPath, &path, source);
            assert_eq!(failure.path, path);
            assert!(
                matches!(failure.failure, Failure::Io(ref source) if source.raw_os_error() == Some(code))
            );
            assert!(failure.staging_path.is_none());
            assert_eq!(fs::read(&path).unwrap(), b"same");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn creation_fixture() -> (tempfile::TempDir, PathBuf, PreparedCreation) {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        let plan = prepare_creation(&root, Path::new("README.md"), b"candidate\n").unwrap();
        (directory, root, plan)
    }

    #[test]
    fn creation_preopen_failures_have_no_owned_file_or_cleanup() {
        for failure in [CreationOperation::Recheck, CreationOperation::CreateFile] {
            let (_directory, root, plan) = creation_fixture();
            let error = create_with(
                plan,
                |operation, _| {
                    if operation == failure {
                        Err(io::Error::other("injected setup failure"))
                    } else {
                        Ok(())
                    }
                },
                |_, _| panic!("no writing"),
                |_| panic!("no owned handle"),
            )
            .unwrap_err();
            assert_eq!(error.state, CreationState::NotCreated);
            assert_eq!(error.bytes_written, 0);
            assert!(!error.synced);
            assert!(error.created_directories.is_empty());
            assert_eq!(fs::read_dir(root).unwrap().count(), 0);
        }
    }

    #[test]
    fn occupant_after_last_absence_check_is_refused_by_native_exclusivity() {
        let (_directory, root, plan) = creation_fixture();
        let error = create_with(
            plan,
            |operation, path| {
                if operation == CreationOperation::CreateFile {
                    fs::write(path, b"user-owned")?;
                }
                Ok(())
            },
            |_, _| panic!("must not write occupant"),
            |_| panic!("no owned handle"),
        )
        .unwrap_err();
        assert_eq!(error.state, CreationState::NotCreated);
        assert_eq!(error.operation, CreationOperation::CreateFile);
        assert_eq!(fs::read(root.join("README.md")).unwrap(), b"user-owned");
    }

    #[test]
    fn real_partial_write_retains_exact_written_count_and_target() {
        let (_directory, root, plan) = creation_fixture();
        let closed = Cell::new(false);
        let calls = Cell::new(0);
        let error = create_with(
            plan,
            |_, _| Ok(()),
            |file, bytes| {
                calls.set(calls.get() + 1);
                if calls.get() == 1 {
                    file.write(&bytes[..3])
                } else {
                    Err(io::Error::new(
                        io::ErrorKind::StorageFull,
                        "injected disk full",
                    ))
                }
            },
            |file| {
                closed.set(true);
                close_created(file)
            },
        )
        .unwrap_err();
        assert_eq!(error.state, CreationState::Partial);
        assert_eq!(error.operation, CreationOperation::Write);
        assert_eq!(error.bytes_written, 3);
        assert!(!error.synced);
        assert!(closed.get());
        assert_eq!(fs::read(root.join("README.md")).unwrap(), b"can");
        assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    }

    #[test]
    fn zero_write_and_write_setup_refusals_retain_empty_owned_target() {
        for zero in [true, false] {
            let (_directory, root, plan) = creation_fixture();
            let error = create_with(
                plan,
                |operation, _| {
                    if !zero && operation == CreationOperation::Write {
                        Err(io::Error::other("injected write refusal"))
                    } else {
                        Ok(())
                    }
                },
                |_, _| Ok(0),
                close_created,
            )
            .unwrap_err();
            assert_eq!(error.state, CreationState::Partial);
            assert_eq!(error.bytes_written, 0);
            assert_eq!(fs::read(root.join("README.md")).unwrap(), b"");
        }
    }

    #[test]
    fn sync_and_close_failures_never_claim_completed_creation_or_no_changes() {
        for failure in [CreationOperation::Sync, CreationOperation::Close] {
            let (_directory, root, plan) = creation_fixture();
            let error = create_with(
                plan,
                |operation, _| {
                    if operation == failure {
                        Err(io::Error::other("injected completion failure"))
                    } else {
                        Ok(())
                    }
                },
                |file, bytes| file.write(bytes),
                close_created,
            )
            .unwrap_err();
            assert_eq!(error.operation, failure);
            assert_eq!(error.state, CreationState::Partial);
            assert_eq!(error.bytes_written, b"candidate\n".len());
            assert_eq!(error.synced, failure == CreationOperation::Close);
            assert_eq!(fs::read(root.join("README.md")).unwrap(), b"candidate\n");
            assert!(!error.to_string().contains("was not created"));
        }
    }

    #[test]
    fn actual_close_result_is_not_hidden_by_successful_sync() {
        let (_directory, root, plan) = creation_fixture();
        let error = create_with(
            plan,
            |_, _| Ok(()),
            |file, bytes| file.write(bytes),
            |file| {
                close_created(file)?;
                Err(io::Error::other("injected close result"))
            },
        )
        .unwrap_err();
        assert_eq!(error.operation, CreationOperation::Close);
        assert_eq!(error.state, CreationState::Partial);
        assert!(error.synced);
        assert_eq!(fs::read(root.join("README.md")).unwrap(), b"candidate\n");
    }

    #[test]
    fn workflow_partial_failure_retains_owned_directory_and_unknown_contents() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        let plan = prepare_workflow_directories(&root).unwrap();
        let error = directories_with(plan, |operation, path| {
            if operation == CreationOperation::CreateDirectory && path.ends_with("workflows") {
                fs::write(
                    path.parent().unwrap().join("user-file"),
                    b"unknown contents",
                )?;
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "injected mkdir refusal",
                ));
            }
            Ok(())
        })
        .unwrap_err();
        assert_eq!(error.state, CreationState::NotCreated);
        assert_eq!(error.created_directories, [root.join(".github")]);
        assert_eq!(error.path, root.join(".github/workflows"));
        assert_eq!(
            fs::read(root.join(".github/user-file")).unwrap(),
            b"unknown contents"
        );
        assert!(!root.join(".github/workflows").exists());
    }

    #[test]
    fn missing_workflow_directory_race_is_not_adopted() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        let plan = prepare_workflow_directories(&root).unwrap();
        let error = directories_with(plan, |operation, path| {
            if operation == CreationOperation::CreateDirectory && path.ends_with("workflows") {
                fs::create_dir(path)?;
                fs::write(path.join("user-file"), b"keep")?;
            }
            Ok(())
        })
        .unwrap_err();
        assert_eq!(error.created_directories, [root.join(".github")]);
        assert_eq!(
            fs::read(root.join(".github/workflows/user-file")).unwrap(),
            b"keep"
        );
    }

    #[cfg(unix)]
    #[test]
    fn final_creation_parent_identity_recheck_refuses_safe_directory_substitution() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        fs::create_dir(root.join("docs")).unwrap();
        let plan = prepare_creation(&root, Path::new("docs/README.md"), b"candidate").unwrap();
        let error = create_with(
            plan,
            |operation, _| {
                if operation == CreationOperation::CreateFile {
                    fs::rename(root.join("docs"), root.join("old-docs"))?;
                    fs::create_dir(root.join("docs"))?;
                }
                Ok(())
            },
            |_, _| panic!("no write"),
            |_| panic!("no handle"),
        )
        .unwrap_err();
        assert_eq!(error.state, CreationState::NotCreated);
        assert!(matches!(error.failure, Failure::Stale(_)));
        assert!(!root.join("docs/README.md").exists());
        assert!(!root.join("old-docs/README.md").exists());
    }

    #[cfg(unix)]
    #[test]
    fn existing_workflow_parent_is_reinspected_without_following_swapped_symlink() {
        use std::os::unix::fs::symlink;
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        fs::create_dir(root.join(".github")).unwrap();
        fs::create_dir(root.join("other")).unwrap();
        let plan = prepare_workflow_directories(&root).unwrap();
        let error = directories_with(plan, |operation, path| {
            if operation == CreationOperation::Recheck && path.ends_with(".github") {
                fs::rename(path, root.join("old-github"))?;
                symlink(root.join("other"), path)?;
            }
            Ok(())
        })
        .unwrap_err();
        assert!(matches!(
            error.failure,
            Failure::Unsafe(UnsafePath::SymlinkOrReparsePoint)
        ));
        assert!(error.created_directories.is_empty());
        assert!(!root.join("other/workflows").exists());
    }

    #[cfg(unix)]
    #[test]
    fn readme_kind_preserves_non_utf8_native_suffixes_as_unsupported() {
        use std::os::unix::ffi::OsStrExt;

        for bytes in [b"ReadMe.\xff".as_slice(), b"README.\xff.md"] {
            let name = std::ffi::OsStr::from_bytes(bytes);
            assert!(name.to_str().is_none());
            assert_eq!(readme_kind(name), Some(ReadmeKind::Unsupported));
            assert_eq!(name.as_bytes(), bytes);
        }
        assert_eq!(
            readme_kind(std::ffi::OsStr::from_bytes(b"READMEish.\xff")),
            None
        );
    }

    fn fixture() -> (tempfile::TempDir, PathBuf, SourceSnapshot) {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        let path = root.join("README.md");
        fs::write(&path, b"old\r\n").unwrap();
        let snapshot = read_snapshot(&root, &path, MAX_SOURCE_BYTES).unwrap();
        (directory, root, snapshot)
    }

    #[test]
    fn sentinel_read_stops_at_limit_plus_one_even_when_source_grows() {
        let consumed = Cell::new(0);
        struct Growing<'a>(&'a Cell<usize>);
        impl Read for Growing<'_> {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                buffer.fill(b'x');
                self.0.set(self.0.get() + buffer.len());
                Ok(buffer.len())
            }
        }
        let error = bounded_bytes(Growing(&consumed), Path::new("README.md"), 17).unwrap_err();
        assert_eq!(consumed.get(), 18);
        assert!(matches!(
            error.failure,
            Failure::Limit {
                resource: Resource::SourceBytes,
                limit: 17,
                observed: 18
            }
        ));
    }

    #[test]
    fn bounded_read_retains_primary_partial_read_error() {
        struct Failed(bool);
        impl Read for Failed {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                if !self.0 {
                    self.0 = true;
                    let count = buffer.len().min(3);
                    buffer[..count].fill(b'x');
                    return Ok(count);
                }
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "injected read refusal",
                ))
            }
        }
        let error = bounded_bytes(Failed(false), Path::new("source"), 17).unwrap_err();
        assert_eq!(error.operation, Operation::ReadSource);
        assert!(
            matches!(error.failure, Failure::Io(ref source) if source.kind() == io::ErrorKind::PermissionDenied)
        );
    }

    #[test]
    fn all_precommit_failures_retain_destination_and_cleanup_the_owned_stage() {
        for failure in [
            Operation::CheckExpected,
            Operation::CreateStaging,
            Operation::WriteStaging,
            Operation::PreservePermissions,
            Operation::SyncStaging,
            Operation::CheckBeforeCommit,
            Operation::Rename,
        ] {
            let (_directory, root, snapshot) = fixture();
            let cleanup_called = Cell::new(false);
            let error = replace_with(
                &snapshot,
                b"new\r\n",
                |operation, _| {
                    if operation == failure {
                        Err(io::Error::other("injected primary failure"))
                    } else {
                        Ok(())
                    }
                },
                |staged| {
                    cleanup_called.set(true);
                    staged.close()
                },
            )
            .unwrap_err();
            assert_eq!(error.operation, failure);
            assert_eq!(error.destination.as_deref(), Some(snapshot.path()));
            assert_eq!(error.write_state, WriteState::NotReplaced);
            assert!(error.cleanup.is_none());
            let created = !matches!(failure, Operation::CheckExpected | Operation::CreateStaging);
            assert_eq!(error.staging_path.is_some(), created);
            assert_eq!(cleanup_called.get(), created);
            if let Some(stage) = &error.staging_path {
                assert!(!stage.exists());
            }
            assert_eq!(fs::read(snapshot.path()).unwrap(), snapshot.bytes());
            assert_eq!(fs::read_dir(root).unwrap().count(), 1);
        }
    }

    #[test]
    fn final_bounded_recheck_refuses_stale_edits_and_growth_and_cleans_stage() {
        let grown = vec![b'x'; MAX_SOURCE_BYTES + 1];
        for edit in [b"user edit".as_slice(), grown.as_slice()] {
            let (_directory, root, snapshot) = fixture();
            let error = replace_with(
                &snapshot,
                b"new\r\n",
                |operation, path| {
                    if operation == Operation::CheckBeforeCommit {
                        fs::write(path, edit)?;
                    }
                    Ok(())
                },
                TempPath::close,
            )
            .unwrap_err();
            assert_eq!(error.operation, Operation::CheckBeforeCommit);
            assert!(matches!(
                error.failure,
                Failure::Stale(_)
                    | Failure::Limit {
                        resource: Resource::SourceBytes,
                        ..
                    }
            ));
            assert!(error.staging_path.is_some());
            assert!(error.cleanup.is_none());
            assert_eq!(fs::read(snapshot.path()).unwrap(), edit);
            assert_eq!(fs::read_dir(root).unwrap().count(), 1);
        }
    }

    #[test]
    fn cleanup_failure_keeps_primary_stage_and_real_removal_error() {
        let (_directory, _root, snapshot) = fixture();
        let error = replace_with(
            &snapshot,
            b"new\r\n",
            |operation, _| {
                if operation == Operation::Rename {
                    Err(io::Error::other("injected rename failure"))
                } else {
                    Ok(())
                }
            },
            |staged| {
                // A real remove_file failure; TempPath consumes ownership and does
                // not silently turn this into an apparently successful cleanup.
                fs::remove_file(&staged)?;
                fs::create_dir(&staged)?;
                staged.close()
            },
        )
        .unwrap_err();
        assert_eq!(error.operation, Operation::Rename);
        assert!(
            matches!(error.failure, Failure::Io(ref source) if source.to_string() == "injected rename failure")
        );
        let cleanup = error.cleanup.as_ref().unwrap();
        assert_eq!(Some(&cleanup.path), error.staging_path.as_ref());
        assert!(cleanup.path.is_dir());
        assert_eq!(error.write_state, WriteState::NotReplaced);
        assert!(error.to_string().contains("was not replaced"));
        assert!(error.to_string().contains("A staging file may remain"));
        assert_eq!(fs::read(snapshot.path()).unwrap(), snapshot.bytes());
        fs::remove_dir(&cleanup.path).unwrap();
    }

    #[test]
    fn successful_commit_has_no_fallible_callback_or_cleanup_after_rename() {
        let (_directory, root, snapshot) = fixture();
        let mut operations = Vec::new();
        let outcome = replace_with(
            &snapshot,
            b"new\r\n",
            |operation, path| {
                operations.push(operation);
                assert_eq!(fs::read(snapshot.path())?, snapshot.bytes());
                if operation == Operation::WriteStaging {
                    assert_eq!(path.parent(), Some(root.as_path()));
                    assert!(
                        path.file_name()
                            .unwrap()
                            .to_str()
                            .unwrap()
                            .starts_with(".hydragen-badge-")
                    );
                    assert_eq!(
                        OpenOptions::new()
                            .write(true)
                            .create_new(true)
                            .open(path)
                            .unwrap_err()
                            .kind(),
                        io::ErrorKind::AlreadyExists
                    );
                }
                Ok(())
            },
            |_| panic!("cleanup must not run after commit"),
        )
        .unwrap();
        assert_eq!(outcome, ReplaceOutcome::Updated);
        assert_eq!(operations.last(), Some(&Operation::Rename));
        assert_eq!(fs::read(snapshot.path()).unwrap(), b"new\r\n");
        assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    }

    #[test]
    fn partial_staging_write_failure_never_truncates_the_destination() {
        let (_directory, root, snapshot) = fixture();
        let error = replace_with(
            &snapshot,
            b"new\r\n",
            |operation, path| {
                if operation == Operation::WriteStaging {
                    fs::write(path, b"partial")?;
                    return Err(io::Error::new(
                        io::ErrorKind::StorageFull,
                        "injected disk full",
                    ));
                }
                Ok(())
            },
            TempPath::close,
        )
        .unwrap_err();
        assert_eq!(error.operation, Operation::WriteStaging);
        assert!(error.staging_path.is_some());
        assert!(error.cleanup.is_none());
        assert_eq!(fs::read(snapshot.path()).unwrap(), snapshot.bytes());
        assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    }

    #[test]
    fn stale_recheck_immediately_before_staging_refuses_without_a_stage() {
        let (_directory, root, snapshot) = fixture();
        let error = replace_with(
            &snapshot,
            b"new\r\n",
            |operation, _| {
                if operation == Operation::CreateStaging {
                    fs::write(snapshot.path(), b"edited before stage creation")?;
                }
                Ok(())
            },
            |_| panic!("no stage was created"),
        )
        .unwrap_err();
        assert!(matches!(error.failure, Failure::Stale(StaleReason::Bytes)));
        assert!(error.staging_path.is_none());
        assert_eq!(
            fs::read(snapshot.path()).unwrap(),
            b"edited before stage creation"
        );
        assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn observed_parent_symlink_refuses_commit_and_cleanup_without_unlinking_outside_root() {
        use std::os::unix::fs::symlink;
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        fs::create_dir(root.join("docs")).unwrap();
        fs::create_dir(root.join("outside")).unwrap();
        let path = root.join("docs/README.md");
        fs::write(&path, b"old\r\n").unwrap();
        let snapshot = read_snapshot(&root, &path, MAX_SOURCE_BYTES).unwrap();
        let mut stage_name = None;
        let error = replace_with(
            &snapshot,
            b"new\r\n",
            |operation, path| {
                if operation == Operation::SyncStaging {
                    stage_name = Some(path.file_name().unwrap().to_owned());
                }
                if operation == Operation::CheckBeforeCommit {
                    fs::rename(root.join("docs"), root.join("moved"))?;
                    symlink(root.join("outside"), root.join("docs"))?;
                    fs::write(
                        root.join("outside").join(stage_name.as_ref().unwrap()),
                        b"not owned",
                    )?;
                }
                Ok(())
            },
            |_| panic!("unsafe parent must not be passed to path-based cleanup"),
        )
        .unwrap_err();
        assert!(matches!(
            error.failure,
            Failure::Unsafe(UnsafePath::SymlinkOrReparsePoint)
        ));
        assert!(matches!(
            error.cleanup.as_ref().unwrap().failure,
            Failure::Unsafe(UnsafePath::SymlinkOrReparsePoint)
        ));
        let name = stage_name.unwrap();
        assert_eq!(
            fs::read(root.join("outside").join(&name)).unwrap(),
            b"not owned"
        );
        assert!(root.join("moved").join(name).is_file());
        assert_eq!(fs::read(root.join("moved/README.md")).unwrap(), b"old\r\n");
    }

    #[cfg(unix)]
    #[test]
    fn native_source_open_refuses_a_final_symlink_without_reading_through_it() {
        use std::os::unix::fs::symlink;
        let (_directory, root, snapshot) = fixture();
        let link = root.join("link");
        symlink(snapshot.path(), &link).unwrap();
        let error = open_source(&link).unwrap_err();
        assert!(
            matches!(error.failure, Failure::Io(ref source) if source.raw_os_error() == Some(libc::ELOOP))
        );
        assert_eq!(fs::read(snapshot.path()).unwrap(), snapshot.bytes());
    }

    #[cfg(unix)]
    #[test]
    fn swapped_stage_symlink_is_rejected_and_not_followed_or_committed() {
        use std::os::unix::fs::symlink;
        let (_directory, root, snapshot) = fixture();
        let outside = root.join("unrelated");
        fs::write(&outside, b"untouched").unwrap();
        let mut staging_path = None;
        let error = replace_with(
            &snapshot,
            b"new\r\n",
            |operation, path| {
                if operation == Operation::SyncStaging {
                    staging_path = Some(path.to_owned());
                }
                if operation == Operation::CheckBeforeCommit {
                    let staged = staging_path.as_ref().unwrap();
                    fs::remove_file(staged)?;
                    symlink(&outside, staged)?;
                }
                Ok(())
            },
            TempPath::close,
        )
        .unwrap_err();
        assert!(matches!(
            error.failure,
            Failure::Unsafe(UnsafePath::SymlinkOrReparsePoint)
        ));
        assert!(error.cleanup.is_none());
        assert_eq!(fs::read(&outside).unwrap(), b"untouched");
        assert_eq!(fs::read(snapshot.path()).unwrap(), snapshot.bytes());
    }
}
