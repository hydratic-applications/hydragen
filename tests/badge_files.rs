use std::fs;
use std::path::{Path, PathBuf};

use hydragen::badges::files::{
    self, Failure, MAX_DIRECTORY_ENTRIES, MAX_READMES, MAX_SOURCE_BYTES, ReadmeKind,
    ReplaceOutcome, Resource, StaleReason, UnsafePath, WriteState,
};

fn fixture() -> (tempfile::TempDir, PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    // On macOS the system temp path may contain /var -> /private/var.
    // Resolve this fixture location explicitly, not inside the production policy.
    let root = directory.path().canonicalize().unwrap();
    (directory, root)
}

fn entries(root: &Path) -> Vec<PathBuf> {
    let mut result: Vec<_> = fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    result.sort();
    result
}

#[test]
fn readme_discovery_keeps_all_locations_spelling_and_supported_suffixes() {
    let (_directory, root) = fixture();
    fs::create_dir(root.join(".github")).unwrap();
    fs::create_dir(root.join("docs")).unwrap();
    for name in [
        ".github/ReAdMe.MD",
        "README.markdown",
        "readme.mdown",
        "ReadMe.mkd",
        "README.MKDN",
        "docs/readme.MDWN",
    ] {
        fs::write(root.join(name), b"not parsed").unwrap();
    }
    let candidates = files::discover_readmes(&root).unwrap();
    assert_eq!(candidates.len(), 6);
    assert_eq!(candidates[0].path, root.join(".github/ReAdMe.MD"));
    assert_eq!(candidates[5].path, root.join("docs/readme.MDWN"));
    assert!(
        candidates
            .iter()
            .all(|candidate| candidate.kind == ReadmeKind::SupportedMarkdown)
    );
    assert!(
        candidates[1..5]
            .windows(2)
            .all(|pair| pair[0].path < pair[1].path)
    );
}

#[test]
fn unsupported_readmes_are_occupied_candidates_not_missing_or_competing_files() {
    let (_directory, root) = fixture();
    for name in [
        "README",
        "readme.txt",
        "Readme.rst",
        "README.md.bak",
        "README.",
    ] {
        fs::write(root.join(name), b"untouched").unwrap();
    }
    fs::write(root.join("READMEish.md"), b"not a plain README basename").unwrap();
    fs::write(root.join("not-README.md"), b"not a README").unwrap();
    let before = entries(&root);
    let candidates = files::discover_readmes(&root).unwrap();
    assert_eq!(candidates.len(), 5);
    assert!(
        candidates
            .iter()
            .all(|candidate| candidate.kind == ReadmeKind::Unsupported)
    );
    assert!(!root.join("README.md").exists());
    assert_eq!(entries(&root), before);
}

#[test]
fn discovery_is_immediate_only_and_missing_optional_locations_are_not_errors() {
    let (_directory, root) = fixture();
    fs::create_dir(root.join("unrelated")).unwrap();
    fs::write(root.join("unrelated/README.md"), b"do not recurse").unwrap();
    assert!(files::discover_readmes(&root).unwrap().is_empty());
    fs::create_dir(root.join("docs")).unwrap();
    fs::create_dir(root.join("docs/nested")).unwrap();
    fs::write(root.join("docs/nested/README.md"), b"do not recurse").unwrap();
    assert!(files::discover_readmes(&root).unwrap().is_empty());
}

#[test]
fn discovery_refuses_non_directory_locations_and_nonregular_readmes() {
    let (_directory, root) = fixture();
    fs::write(root.join(".github"), b"occupied").unwrap();
    let error = files::discover_readmes(&root).unwrap_err();
    assert!(matches!(
        error.failure,
        Failure::Unsafe(UnsafePath::NotDirectory)
    ));
    assert_eq!(error.path, root.join(".github"));
    fs::remove_file(root.join(".github")).unwrap();
    fs::create_dir(root.join("README.md")).unwrap();
    let error = files::discover_readmes(&root).unwrap_err();
    assert!(matches!(
        error.failure,
        Failure::Unsafe(UnsafePath::NotRegularFile)
    ));
    assert_eq!(error.path, root.join("README.md"));
}

#[test]
fn discovery_candidate_limit_is_global_including_unsupported_names() {
    let (_directory, root) = fixture();
    fs::create_dir(root.join(".github")).unwrap();
    fs::create_dir(root.join("docs")).unwrap();
    for index in 0..MAX_READMES {
        let parent = match index % 3 {
            0 => root.join(".github"),
            1 => root.clone(),
            _ => root.join("docs"),
        };
        fs::write(parent.join(format!("README.extension-{index}")), b"").unwrap();
    }
    assert_eq!(files::discover_readmes(&root).unwrap().len(), MAX_READMES);
    fs::write(root.join("docs/README.one-too-many"), b"").unwrap();
    let error = files::discover_readmes(&root).unwrap_err();
    assert!(matches!(
        error.failure,
        Failure::Limit {
            resource: Resource::ReadmeCandidates,
            limit: MAX_READMES,
            observed: 33
        }
    ));
}

#[test]
fn discovery_directory_limit_counts_unrelated_entries_before_claiming_absence() {
    let (_directory, root) = fixture();
    for index in 0..MAX_DIRECTORY_ENTRIES {
        fs::write(root.join(format!("unrelated-{index}")), b"").unwrap();
    }
    assert!(files::discover_readmes(&root).unwrap().is_empty());
    fs::write(root.join("extra"), b"").unwrap();
    let error = files::discover_readmes(&root).unwrap_err();
    assert!(matches!(
        error.failure,
        Failure::Limit {
            resource: Resource::DirectoryEntries,
            limit: MAX_DIRECTORY_ENTRIES,
            observed: 513
        }
    ));
    assert_eq!(error.path, root);
}

#[test]
fn snapshots_preserve_binary_bytes_and_resolve_relative_paths_from_the_root() {
    let (_directory, root) = fixture();
    fs::create_dir(root.join("docs")).unwrap();
    let original = b"\xff\0# Title\r\n\r\nuntouched \xe2\x98\x83\r\n";
    let path = root.join("docs/README.md");
    fs::write(&path, original).unwrap();
    let snapshot =
        files::read_snapshot(&root, Path::new("docs/README.md"), MAX_SOURCE_BYTES).unwrap();
    assert_eq!(snapshot.root(), root);
    assert_eq!(snapshot.path(), path);
    assert_eq!(snapshot.bytes(), original);
    assert_eq!(
        snapshot.permissions(),
        fs::metadata(path).unwrap().permissions()
    );
    assert_eq!(snapshot.limit(), MAX_SOURCE_BYTES);
}

#[test]
fn snapshot_metadata_size_limit_accepts_boundary_and_refuses_one_extra_byte() {
    let (_directory, root) = fixture();
    let path = root.join("README.md");
    let bytes = vec![b'x'; MAX_SOURCE_BYTES];
    fs::write(&path, &bytes).unwrap();
    let snapshot = files::read_snapshot(&root, &path, usize::MAX).unwrap();
    assert_eq!(snapshot.bytes(), bytes);
    assert_eq!(snapshot.limit(), MAX_SOURCE_BYTES);
    let file = fs::OpenOptions::new().write(true).open(&path).unwrap();
    file.set_len(MAX_SOURCE_BYTES as u64 + 1).unwrap();
    let error = files::read_snapshot(&root, &path, MAX_SOURCE_BYTES).unwrap_err();
    assert!(matches!(
        error.failure,
        Failure::Limit { resource: Resource::SourceBytes, limit: MAX_SOURCE_BYTES, observed }
            if observed == MAX_SOURCE_BYTES as u64 + 1
    ));
    assert!(error.staging_path.is_none());
    assert_eq!(entries(&root), [path]);
}

#[test]
fn caller_can_narrow_read_limit_including_zero_without_raising_the_ceiling() {
    let (_directory, root) = fixture();
    let path = root.join("layer.json");
    fs::write(&path, b"").unwrap();
    assert!(
        files::read_snapshot(&root, &path, 0)
            .unwrap()
            .bytes()
            .is_empty()
    );
    fs::write(&path, b"four").unwrap();
    assert_eq!(
        files::read_snapshot(&root, &path, 4).unwrap().bytes(),
        b"four"
    );
    let error = files::read_snapshot(&root, &path, 3).unwrap_err();
    assert!(matches!(
        error.failure,
        Failure::Limit {
            resource: Resource::SourceBytes,
            limit: 3,
            observed: 4
        }
    ));
}

#[test]
fn snapshot_rejects_parent_traversal_absolute_escape_root_and_nonregular_target() {
    let (_directory, root) = fixture();
    let (_outside_directory, outside) = fixture();
    fs::write(outside.join("README.md"), b"outside").unwrap();
    let mut traversal_paths = vec![
        PathBuf::from("../README.md"),
        PathBuf::from("docs/../README.md"),
        Path::new("docs").join("..").join("README.md"),
    ];
    #[cfg(windows)]
    traversal_paths.extend([
        PathBuf::from(r"..\README.md"),
        PathBuf::from(r"docs\..\README.md"),
    ]);
    for path in traversal_paths.drain(..) {
        let error = files::read_snapshot(&root, &path, MAX_SOURCE_BYTES).unwrap_err();
        assert!(
            matches!(error.failure, Failure::Unsafe(UnsafePath::ParentTraversal)),
            "{error:?}"
        );
        assert_eq!(error.path, path, "retain the rejected native input");
        assert!(error.staging_path.is_none());
    }
    for path in [outside.join("README.md"), root.clone()] {
        let error = files::read_snapshot(&root, &path, MAX_SOURCE_BYTES).unwrap_err();
        assert!(matches!(
            error.failure,
            Failure::Unsafe(UnsafePath::OutsideRoot)
        ));
    }
    fs::create_dir(root.join("README.md")).unwrap();
    let error = files::read_snapshot(&root, Path::new("README.md"), MAX_SOURCE_BYTES).unwrap_err();
    assert!(matches!(
        error.failure,
        Failure::Unsafe(UnsafePath::NotRegularFile)
    ));
}

#[test]
fn identical_byte_replacement_is_not_the_observed_file_even_for_a_noop_candidate() {
    for candidate in [b"same".as_slice(), b"updated".as_slice()] {
        let (_directory, root) = fixture();
        let path = root.join("README.md");
        let retained = root.join("retained-original");
        fs::write(&path, b"same").unwrap();
        let snapshot = files::read_snapshot(&root, &path, MAX_SOURCE_BYTES).unwrap();
        fs::rename(&path, &retained).unwrap();
        fs::write(&path, b"same").unwrap();
        fs::set_permissions(&path, snapshot.permissions()).unwrap();
        let before = entries(&root);
        let error = files::replace_expected(&snapshot, candidate).unwrap_err();
        assert!(
            matches!(
                error.failure,
                Failure::Stale(StaleReason::IdentityOrMetadata)
            ),
            "{error:?}"
        );
        assert_eq!(error.write_state, WriteState::NotReplaced);
        assert!(
            error.staging_path.is_none(),
            "identity check must precede staging"
        );
        assert_eq!(entries(&root), before);
        assert_eq!(fs::read(&path).unwrap(), b"same");
        assert_eq!(fs::read(&retained).unwrap(), b"same");
    }
}

#[test]
fn missing_files_are_typed_io_errors_not_empty_snapshots() {
    let (_directory, root) = fixture();
    let path = root.join("README.md");
    let error = files::read_snapshot(&root, &path, MAX_SOURCE_BYTES).unwrap_err();
    assert!(
        matches!(error.failure, Failure::Io(ref source) if source.kind() == std::io::ErrorKind::NotFound)
    );
    assert_eq!(error.path, path);
    assert_eq!(error.write_state, WriteState::NotReplaced);
    assert!(error.staging_path.is_none());
    assert!(entries(&root).is_empty());
}

#[test]
fn byte_identical_candidate_is_a_true_noop_without_hidden_sibling() {
    let (_directory, root) = fixture();
    let path = root.join("README.md");
    let bytes = b"# Heading\r\n\r\n[untouched]\r\n";
    fs::write(&path, bytes).unwrap();
    let snapshot = files::read_snapshot(&root, &path, MAX_SOURCE_BYTES).unwrap();
    let before = fs::metadata(&path).unwrap().modified().unwrap();
    assert_eq!(
        files::replace_expected(&snapshot, bytes).unwrap(),
        ReplaceOutcome::Unchanged
    );
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), before);
    assert_eq!(entries(&root), [path]);
}

#[test]
fn replacement_preserves_exact_candidate_bytes_and_leaves_snapshot_immutable() {
    let (_directory, root) = fixture();
    let path = root.join("README.md");
    let original = b"old\r\n\xff\0";
    let candidate = b"new\r\n\xff\0";
    fs::write(&path, original).unwrap();
    let snapshot = files::read_snapshot(&root, &path, MAX_SOURCE_BYTES).unwrap();
    assert_eq!(
        files::replace_expected(&snapshot, candidate).unwrap(),
        ReplaceOutcome::Updated
    );
    assert_eq!(snapshot.bytes(), original);
    assert_eq!(fs::read(&path).unwrap(), candidate);
    assert_eq!(entries(&root), [path]);
}

#[test]
fn stale_bytes_are_refused_even_when_candidate_matches_the_old_snapshot() {
    for no_op in [false, true] {
        let (_directory, root) = fixture();
        let path = root.join("README.md");
        fs::write(&path, b"old").unwrap();
        let snapshot = files::read_snapshot(&root, &path, 16).unwrap();
        fs::write(&path, b"user edit").unwrap();
        let candidate = if no_op {
            b"old".as_slice()
        } else {
            b"candidate".as_slice()
        };
        let error = files::replace_expected(&snapshot, candidate).unwrap_err();
        assert!(matches!(error.failure, Failure::Stale(StaleReason::Bytes)));
        assert_eq!(error.destination.as_deref(), Some(path.as_path()));
        assert_eq!(error.write_state, WriteState::NotReplaced);
        assert!(error.staging_path.is_none());
        assert_eq!(fs::read(&path).unwrap(), b"user edit");
        assert_eq!(entries(&root), [path]);
    }
}

#[test]
fn stale_source_growth_remains_bounded_and_candidate_oversize_does_not_stage() {
    let (_directory, root) = fixture();
    let path = root.join("README.md");
    fs::write(&path, b"old").unwrap();
    let snapshot = files::read_snapshot(&root, &path, 8).unwrap();
    let error = files::replace_expected(&snapshot, b"too large candidate").unwrap_err();
    assert!(matches!(
        error.failure,
        Failure::Limit {
            resource: Resource::SourceBytes,
            ..
        }
    ));
    assert!(error.staging_path.is_none());
    fs::write(&path, b"source grew past limit").unwrap();
    let error = files::replace_expected(&snapshot, b"new").unwrap_err();
    assert!(matches!(
        error.failure,
        Failure::Limit {
            resource: Resource::SourceBytes,
            limit: 8,
            ..
        }
    ));
    assert!(error.staging_path.is_none());
    assert_eq!(fs::read(&path).unwrap(), b"source grew past limit");
    assert_eq!(entries(&root), [path]);
}

#[cfg(unix)]
#[test]
fn readonly_permissions_survive_updates_and_noop_preserves_inode() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    for mode in [0o444, 0o640, 0o755] {
        let (_directory, root) = fixture();
        let path = root.join("README.md");
        fs::write(&path, b"old\r\n").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
        let snapshot = files::read_snapshot(&root, &path, MAX_SOURCE_BYTES).unwrap();
        let inode = fs::metadata(&path).unwrap().ino();
        assert_eq!(
            files::replace_expected(&snapshot, snapshot.bytes()).unwrap(),
            ReplaceOutcome::Unchanged
        );
        assert_eq!(fs::metadata(&path).unwrap().ino(), inode);
        assert_eq!(
            files::replace_expected(&snapshot, b"new\r\n").unwrap(),
            ReplaceOutcome::Updated
        );
        assert_eq!(fs::read(&path).unwrap(), b"new\r\n");
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o7777,
            mode
        );
    }
}

#[cfg(unix)]
#[test]
fn changed_permissions_and_identical_byte_replaced_inodes_are_stale() {
    use std::os::unix::fs::PermissionsExt;
    let (_directory, root) = fixture();
    let path = root.join("README.md");
    fs::write(&path, b"old").unwrap();
    let snapshot = files::read_snapshot(&root, &path, MAX_SOURCE_BYTES).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
    let error = files::replace_expected(&snapshot, b"new").unwrap_err();
    assert!(matches!(
        error.failure,
        Failure::Stale(StaleReason::Permissions)
    ));
    fs::set_permissions(&path, snapshot.permissions()).unwrap();
    let other = root.join("other");
    fs::write(&other, b"old").unwrap();
    fs::set_permissions(&other, snapshot.permissions()).unwrap();
    fs::rename(&other, &path).unwrap();
    let error = files::replace_expected(&snapshot, b"new").unwrap_err();
    assert!(matches!(
        error.failure,
        Failure::Stale(StaleReason::IdentityOrMetadata)
    ));
    assert_eq!(fs::read(path).unwrap(), b"old");
}

#[cfg(unix)]
#[test]
fn symlink_and_dangling_targets_ancestors_and_roots_are_refused() {
    use std::os::unix::fs::symlink;
    let (_directory, root) = fixture();
    let (_outside_directory, outside) = fixture();
    fs::write(outside.join("README.md"), b"outside").unwrap();
    for target in [outside.join("README.md"), outside.join("missing")] {
        let link = root.join("README.md");
        symlink(&target, &link).unwrap();
        let error = files::read_snapshot(&root, &link, MAX_SOURCE_BYTES).unwrap_err();
        assert!(matches!(
            error.failure,
            Failure::Unsafe(UnsafePath::SymlinkOrReparsePoint)
        ));
        let error = files::discover_readmes(&root).unwrap_err();
        assert!(matches!(
            error.failure,
            Failure::Unsafe(UnsafePath::SymlinkOrReparsePoint)
        ));
        fs::remove_file(link).unwrap();
    }
    symlink(&outside, root.join("docs")).unwrap();
    let error =
        files::read_snapshot(&root, Path::new("docs/README.md"), MAX_SOURCE_BYTES).unwrap_err();
    assert!(matches!(
        error.failure,
        Failure::Unsafe(UnsafePath::SymlinkOrReparsePoint)
    ));
    let error = files::discover_readmes(&root).unwrap_err();
    assert!(matches!(
        error.failure,
        Failure::Unsafe(UnsafePath::SymlinkOrReparsePoint)
    ));
    let error = files::discover_readmes(&root.join("docs")).unwrap_err();
    assert!(matches!(
        error.failure,
        Failure::Unsafe(UnsafePath::SymlinkOrReparsePoint)
    ));
    assert_eq!(fs::read(outside.join("README.md")).unwrap(), b"outside");
}

#[cfg(unix)]
#[test]
fn replacement_rejects_target_or_ancestor_changed_to_a_symlink_after_snapshot() {
    use std::os::unix::fs::symlink;
    let (_directory, root) = fixture();
    let (_outside_directory, outside) = fixture();
    fs::write(outside.join("README.md"), b"outside").unwrap();
    fs::create_dir(root.join("docs")).unwrap();
    let path = root.join("docs/README.md");
    fs::write(&path, b"old").unwrap();
    let snapshot = files::read_snapshot(&root, &path, MAX_SOURCE_BYTES).unwrap();
    fs::rename(root.join("docs"), root.join("moved")).unwrap();
    symlink(&outside, root.join("docs")).unwrap();
    let error = files::replace_expected(&snapshot, b"new").unwrap_err();
    assert!(matches!(
        error.failure,
        Failure::Unsafe(UnsafePath::SymlinkOrReparsePoint)
    ));
    assert!(error.staging_path.is_none());
    assert_eq!(fs::read(root.join("moved/README.md")).unwrap(), b"old");
    assert_eq!(fs::read(outside.join("README.md")).unwrap(), b"outside");
    let direct = root.join("README.md");
    fs::write(&direct, b"old").unwrap();
    let snapshot = files::read_snapshot(&root, &direct, MAX_SOURCE_BYTES).unwrap();
    fs::remove_file(&direct).unwrap();
    symlink(outside.join("README.md"), &direct).unwrap();
    let error = files::replace_expected(&snapshot, b"new").unwrap_err();
    assert!(matches!(
        error.failure,
        Failure::Unsafe(UnsafePath::SymlinkOrReparsePoint)
    ));
    assert!(error.staging_path.is_none());
    assert_eq!(fs::read(outside.join("README.md")).unwrap(), b"outside");
}

#[cfg(unix)]
#[test]
fn special_file_is_refused_without_opening_a_blocking_stream() {
    use std::os::unix::net::UnixListener;
    let (_directory, root) = fixture();
    let path = root.join("README.md");
    let _listener = UnixListener::bind(&path).unwrap();
    let error = files::read_snapshot(&root, &path, MAX_SOURCE_BYTES).unwrap_err();
    assert!(matches!(
        error.failure,
        Failure::Unsafe(UnsafePath::NotRegularFile)
    ));
}

#[cfg(unix)]
#[test]
fn unreadable_file_and_directory_keep_io_failures_instead_of_false_missing() {
    use std::os::unix::fs::PermissionsExt;
    // Real permission denial cannot be asserted when running as root.
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let (_directory, root) = fixture();
    let path = root.join("README.md");
    fs::write(&path, b"old").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o0)).unwrap();
    let error = files::read_snapshot(&root, &path, MAX_SOURCE_BYTES).unwrap_err();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    assert!(
        matches!(error.failure, Failure::Io(ref source) if source.kind() == std::io::ErrorKind::PermissionDenied)
    );
    fs::create_dir(root.join(".github")).unwrap();
    fs::set_permissions(root.join(".github"), fs::Permissions::from_mode(0o0)).unwrap();
    let error = files::discover_readmes(&root).unwrap_err();
    fs::set_permissions(root.join(".github"), fs::Permissions::from_mode(0o700)).unwrap();
    assert!(
        matches!(error.failure, Failure::Io(ref source) if source.kind() == std::io::ErrorKind::PermissionDenied)
    );
}

#[cfg(unix)]
#[test]
fn non_utf8_readme_suffix_is_preserved_as_an_unsupported_candidate() {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let (_directory, root) = fixture();
    let name = std::ffi::OsString::from_vec(b"ReadMe.\xff".to_vec());
    let path = root.join(name);
    match fs::write(&path, b"untouched") {
        Ok(()) => {}
        Err(error) if error.raw_os_error() == Some(libc::EILSEQ) => {
            // Some filesystems (including APFS) cannot represent this filename.
            // Only this explicit encoding refusal bypasses the on-disk case;
            // the private readme_kind unit test covers native bytes regardless.
            assert!(entries(&root).is_empty());
            assert!(files::discover_readmes(&root).unwrap().is_empty());
            eprintln!("Filesystem refused the non-UTF-8 fixture filename with EILSEQ.");
            return;
        }
        Err(error) => panic!("Could not create the non-UTF-8 README fixture: {error}"),
    }
    let candidates = files::discover_readmes(&root).unwrap();
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].path, path);
    assert_eq!(
        candidates[0].path.file_name().unwrap().as_bytes(),
        b"ReadMe.\xff"
    );
    assert_eq!(candidates[0].kind, ReadmeKind::Unsupported);
}

#[test]
fn file_diagnostics_escape_paths_and_preserve_the_primary_io_source() {
    use std::error::Error as _;
    let (_directory, root) = fixture();
    let error =
        files::read_snapshot(&root, Path::new("missing\nREADME.md"), MAX_SOURCE_BYTES).unwrap_err();
    assert!(matches!(error.failure, Failure::Io(_)));
    assert!(error.source().unwrap().is::<std::io::Error>());
    let message = error.to_string();
    assert!(!message.contains('\n'));
    assert!(message.contains(r"missing\nREADME.md"));
}
