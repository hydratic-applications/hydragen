use hydragen::badges::files::{
    self, CreationState, MAX_SOURCE_BYTES, execute_creation, execute_workflow_directories,
    prepare_creation, prepare_workflow_directories,
};
use std::{fs, path::PathBuf};

fn fixture() -> (tempfile::TempDir, PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    (directory, root)
}

#[test]
fn exact_creation_reports_completed_bytes_without_staging() {
    let (_directory, root) = fixture();
    let plan = prepare_creation(&root, "README.md".as_ref(), b"# Literal\n").unwrap();
    assert_eq!(plan.candidate(), b"# Literal\n");
    assert!(!plan.path().exists());
    let outcome = execute_creation(plan).unwrap();
    assert_eq!(outcome.state, CreationState::Created);
    assert_eq!(outcome.bytes_written, 10);
    assert!(outcome.synced);
    assert!(outcome.created_directories.is_empty());
    assert_eq!(fs::read(outcome.path).unwrap(), b"# Literal\n");
    assert_eq!(fs::read_dir(root).unwrap().count(), 1);
}

#[test]
fn later_regular_occupant_is_never_adopted_even_with_identical_bytes() {
    let (_directory, root) = fixture();
    let plan = prepare_creation(&root, "README.md".as_ref(), b"same").unwrap();
    fs::write(plan.path(), b"same").unwrap();
    let error = execute_creation(plan).unwrap_err();
    assert_eq!(error.state, CreationState::NotCreated);
    assert_eq!(fs::read(error.destination).unwrap(), b"same");
}

#[test]
fn limit_is_inclusive_and_refusal_precedes_creation() {
    let (_directory, root) = fixture();
    let bytes = vec![b'x'; MAX_SOURCE_BYTES];
    execute_creation(prepare_creation(&root, "exact".as_ref(), &bytes).unwrap()).unwrap();
    let error =
        prepare_creation(&root, "large".as_ref(), &vec![0; MAX_SOURCE_BYTES + 1]).unwrap_err();
    assert_eq!(error.state, CreationState::NotCreated);
    assert!(matches!(error.failure, files::Failure::Limit { .. }));
    assert!(!root.join("large").exists());
}

#[test]
fn unsafe_or_missing_parents_and_occupied_targets_refuse() {
    let (_directory, root) = fixture();
    fs::write(root.join("file"), b"unchanged").unwrap();
    fs::create_dir(root.join("directory")).unwrap();
    for target in [
        "../outside",
        "missing/README.md",
        "file/README.md",
        "directory",
        "file",
    ] {
        assert_eq!(
            prepare_creation(&root, target.as_ref(), b"new")
                .unwrap_err()
                .state,
            CreationState::NotCreated
        );
    }
    assert_eq!(fs::read(root.join("file")).unwrap(), b"unchanged");
}

#[test]
fn only_exact_workflow_parents_are_created_and_repeats_are_read_only() {
    let (_directory, root) = fixture();
    let first = execute_workflow_directories(prepare_workflow_directories(&root).unwrap()).unwrap();
    assert_eq!(
        first.created_directories,
        [root.join(".github"), root.join(".github/workflows")]
    );
    let repeat =
        execute_workflow_directories(prepare_workflow_directories(&root).unwrap()).unwrap();
    assert!(repeat.created_directories.is_empty());
    assert_eq!(fs::read_dir(root).unwrap().count(), 1);
}

#[test]
fn later_workflow_directory_is_not_adopted() {
    let (_directory, root) = fixture();
    let plan = prepare_workflow_directories(&root).unwrap();
    fs::create_dir(root.join(".github")).unwrap();
    fs::write(root.join(".github/user-file"), b"keep").unwrap();
    let error = execute_workflow_directories(plan).unwrap_err();
    assert!(error.created_directories.is_empty());
    assert_eq!(fs::read(root.join(".github/user-file")).unwrap(), b"keep");
    assert!(!root.join(".github/workflows").exists());
}

#[cfg(unix)]
#[test]
fn changed_parent_inode_is_not_a_safe_equivalent() {
    let (_directory, root) = fixture();
    fs::create_dir(root.join("docs")).unwrap();
    let plan = prepare_creation(&root, "docs/README.md".as_ref(), b"new").unwrap();
    fs::rename(root.join("docs"), root.join("old-docs")).unwrap();
    fs::create_dir(root.join("docs")).unwrap();
    let error = execute_creation(plan).unwrap_err();
    assert!(matches!(error.failure, files::Failure::Stale(_)));
    assert!(!root.join("docs/README.md").exists());
    assert!(!root.join("old-docs/README.md").exists());
}

#[cfg(unix)]
#[test]
fn links_dangling_links_and_fifo_are_never_creation_targets() {
    use std::{
        ffi::CString,
        os::unix::{ffi::OsStrExt, fs::symlink},
    };
    let (_directory, root) = fixture();
    fs::write(root.join("original"), b"keep").unwrap();
    symlink(root.join("original"), root.join("link")).unwrap();
    symlink(root.join("missing"), root.join("dangling")).unwrap();
    let fifo = CString::new(root.join("fifo").as_os_str().as_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
    for name in ["link", "dangling", "fifo"] {
        assert_eq!(
            prepare_creation(&root, name.as_ref(), b"new")
                .unwrap_err()
                .state,
            CreationState::NotCreated
        );
    }
    let plan = prepare_creation(&root, "later".as_ref(), b"new").unwrap();
    symlink(root.join("original"), root.join("later")).unwrap();
    assert_eq!(
        execute_creation(plan).unwrap_err().state,
        CreationState::NotCreated
    );
    assert_eq!(fs::read(root.join("original")).unwrap(), b"keep");
}

#[cfg(unix)]
#[test]
fn symlinked_parent_refuses_without_following_it() {
    use std::os::unix::fs::symlink;
    let (_directory, root) = fixture();
    fs::create_dir(root.join("docs")).unwrap();
    fs::create_dir(root.join("other")).unwrap();
    let plan = prepare_creation(&root, "docs/README.md".as_ref(), b"new").unwrap();
    fs::rename(root.join("docs"), root.join("old-docs")).unwrap();
    symlink(root.join("other"), root.join("docs")).unwrap();
    assert_eq!(
        execute_creation(plan).unwrap_err().state,
        CreationState::NotCreated
    );
    assert!(!root.join("other/README.md").exists());
}

#[cfg(unix)]
#[test]
fn existing_directory_permissions_are_unchanged() {
    use std::os::unix::fs::PermissionsExt;
    let (_directory, root) = fixture();
    fs::create_dir(root.join(".github")).unwrap();
    fs::set_permissions(root.join(".github"), fs::Permissions::from_mode(0o750)).unwrap();
    fs::create_dir(root.join(".github/workflows")).unwrap();
    fs::set_permissions(
        root.join(".github/workflows"),
        fs::Permissions::from_mode(0o710),
    )
    .unwrap();
    execute_workflow_directories(prepare_workflow_directories(&root).unwrap()).unwrap();
    execute_creation(
        prepare_creation(&root, ".github/workflows/new.yml".as_ref(), b"fixture").unwrap(),
    )
    .unwrap();
    assert_eq!(
        fs::metadata(root.join(".github"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o750
    );
    assert_eq!(
        fs::metadata(root.join(".github/workflows"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o710
    );
}
