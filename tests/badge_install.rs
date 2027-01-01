use std::{
    fs,
    path::{Path, PathBuf},
};

use hydragen::{
    self, LayerManifestFormat as Format, Metadata,
    badges::{
        self, PublicSourceUrl, Style, files,
        install::{
            self, Delivery, ExecutionCause, FileState, LayerState, LocalState, ManualAuthority,
            PrepareError, ReadmeVerification, Request, RequireCheck, StoredTextReason,
            VerificationError, VerificationReason,
        },
        placement::{PlacementAuthority, ProjectionPolicy},
        readme, workflow,
    },
};

fn fixture() -> (tempfile::TempDir, PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    (directory, root)
}

#[test]
fn failed_manual_preparation_retains_the_actual_layer_snapshot_before_later_edits() {
    let (_directory, root) = fixture();
    let bytes = layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), "> Introduction.\n").unwrap();
    let release = release();
    let preparation = install::prepare_existing(&root, stored(&release));
    let snapshot = preparation.existing_layer_snapshot().unwrap();
    assert_eq!(snapshot.root(), root);
    assert_eq!(snapshot.path(), root.join("layer.yaml"));
    assert_eq!(snapshot.bytes(), bytes);
    assert!(preparation.layer_manifest_discovery.is_some());
    let Err(PrepareError::ManualRequired(handoff)) = &preparation.result else {
        panic!("expected actual failed aggregate preparation");
    };
    let offer = handoff.try_offer().expect("one supported shape");
    assert_eq!(
        offer.policy(),
        ProjectionPolicy::BeforeOpeningRootBlockquote
    );
    assert_eq!(
        offer.reason(),
        badges::placement::ManualReason::UnsupportedIntroduction
    );
    fs::write(root.join("layer.yaml"), "later invalid edit").unwrap();
    fs::remove_file(root.join("layer.yaml")).unwrap();
    assert_eq!(
        preparation.existing_layer_snapshot().unwrap().bytes(),
        bytes
    );
    assert_eq!(
        fs::read_to_string(root.join("README.md")).unwrap(),
        "> Introduction.\n"
    );
    assert!(!root.join(".github").exists());
}

#[test]
fn successful_preparation_and_plan_share_the_same_snapshot_and_source_bytes() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    let release = release();
    let preparation = install::prepare_existing(&root, stored(&release));
    let snapshot = preparation.existing_layer_snapshot().unwrap();
    let plan_snapshot = preparation
        .result
        .as_ref()
        .unwrap()
        .layer_manifest_snapshot();
    assert!(std::ptr::eq(snapshot, plan_snapshot));
    assert!(std::ptr::eq(
        snapshot.bytes().as_ptr(),
        plan_snapshot.bytes().as_ptr()
    ));
    assert!(!root.join("README.md").exists());
}

#[test]
fn snapshot_is_retained_before_utf8_and_operational_parse_failures() {
    for bytes in [
        vec![0xff, 0xfe],
        b"malformed: [".to_vec(),
        b"name: example-layer\nhydragen: '=999.0.0'\n".to_vec(),
    ] {
        let (_directory, root) = fixture();
        fs::write(root.join("layer.yaml"), &bytes).unwrap();
        let release = release();
        let preparation = install::prepare_existing(&root, stored(&release));
        assert_eq!(
            preparation.existing_layer_snapshot().unwrap().bytes(),
            bytes
        );
        assert!(preparation.layer_manifest_discovery.is_some());
        assert!(preparation.result.is_err());
        assert!(!root.join("README.md").exists());
    }
}

#[test]
fn failed_read_retains_discovery_but_cannot_invent_a_snapshot() {
    let (_directory, root) = fixture();
    fs::create_dir(root.join("layer.yaml")).unwrap();
    let release = release();
    let preparation = install::prepare_existing(&root, stored(&release));
    assert!(preparation.layer_manifest_discovery.is_some());
    assert!(preparation.existing_layer_snapshot().is_none());
    assert!(matches!(preparation.result, Err(PrepareError::File(_))));
}

#[test]
fn prospective_init_has_no_existing_layer_snapshot() {
    let (_directory, root) = fixture();
    let init = hydragen::inspect_init(&root).unwrap().prepare().unwrap();
    let release = release();
    let preparation = install::prepare_init(&init, &metadata(), Format::Yaml, stored(&release));
    assert!(preparation.result.is_ok());
    assert!(preparation.layer_manifest_discovery.is_none());
    assert!(preparation.existing_layer_snapshot().is_none());
    assert_eq!(fs::read_dir(root).unwrap().count(), 0);
}

#[test]
fn aggregate_try_offer_requires_the_only_manual_reason_and_global_complete_recognition() {
    for (other_path, other_content) in [
        ("README.markdown", "# Ambiguous peer\n"),
        ("docs/README.rst", "Unsupported elsewhere"),
        (
            "docs/README.md",
            "<table><tr><td>Unknown</td></tr></table>\n",
        ),
    ] {
        let (_directory, root) = fixture();
        layer(&root, Format::Yaml);
        fs::write(root.join("README.md"), "> Introduction.\n").unwrap();
        if other_path.starts_with("docs/") {
            fs::create_dir(root.join("docs")).unwrap();
        }
        fs::write(root.join(other_path), other_content).unwrap();
        let release = release();
        let Err(PrepareError::ManualRequired(handoff)) =
            install::prepare_existing(&root, stored(&release)).result
        else {
            panic!("expected global manual need for {other_path}");
        };
        assert!(handoff.try_offer().is_none(), "{other_path}");
        assert!(!root.join(".github").exists());
    }
}

#[test]
fn aggregate_other_shapes_fences_mixed_eol_and_title_conflict_have_no_try_offer() {
    for content in [
        "<span>Unknown layout.</span>\n",
        "> Intro.\n\n```md\nclosed\n```\n",
        "> Intro.\n\n```md\nunterminated",
        "> Intro.\r\n\nBody\n",
    ] {
        let (_directory, root) = fixture();
        layer(&root, Format::Yaml);
        fs::write(root.join("README.md"), content).unwrap();
        let release = release();
        let Err(PrepareError::ManualRequired(handoff)) =
            install::prepare_existing(&root, stored(&release)).result
        else {
            panic!("expected manual need for {content:?}");
        };
        assert!(handoff.try_offer().is_none());
    }
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("package.json"), r#"{"name":"one"}"#).unwrap();
    fs::write(root.join("Cargo.toml"), "[package]\nname = 'two'\n").unwrap();
    let release = release();
    let Err(PrepareError::ManualRequired(handoff)) =
        install::prepare_existing(&root, stored(&release)).result
    else {
        panic!("expected title conflict");
    };
    assert!(handoff.try_offer().is_none());
}

#[test]
fn aggregate_offer_never_hides_a_caller_conflict_or_duplicates_a_global_badge() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), "> Introduction.\n").unwrap();
    fs::create_dir_all(root.join(".github/workflows")).unwrap();
    fs::write(root.join(workflow::CALLER_PATH), "unrelated: workflow\n").unwrap();
    let release = release();
    let preparation = install::prepare_existing(&root, stored(&release));
    assert!(preparation.existing_layer_snapshot().is_some());
    assert!(matches!(preparation.result, Err(PrepareError::Caller(_))));

    fs::remove_file(root.join(workflow::CALLER_PATH)).unwrap();
    fs::create_dir(root.join("docs")).unwrap();
    let declaration = format!("={}", hydragen::compatibility::RUNNING_VERSION);
    fs::write(root.join("docs/README.md"), support(&declaration)).unwrap();
    let plan = install::prepare_existing(&root, stored(&release))
        .result
        .unwrap();
    assert!(plan.disclosure().manual.is_none());
    assert!(plan.disclosure().best_effort.is_none());
    assert_eq!(
        plan.disclosure().readme_paths,
        [root.join("docs/README.md")]
    );
}

fn metadata() -> Metadata {
    Metadata {
        name: "example-layer".into(),
        author: None,
        description: None,
    }
}

fn layer(root: &Path, format: Format) -> Vec<u8> {
    let bytes = hydragen::encode_metadata(&metadata(), format).unwrap();
    fs::write(root.join(format.filename()), &bytes).unwrap();
    bytes
}

fn release() -> workflow::ReleaseParameters {
    // Lexical fixture parameters only: no publication or live CI assertion.
    workflow::ReleaseParameters::new("0.1.0", "0.1.0", &"1".repeat(40)).unwrap()
}

fn stored(release: &workflow::ReleaseParameters) -> Request<'_> {
    Request {
        delivery: Delivery::StoredText {
            reason: StoredTextReason::NonPublic,
            release,
        },
        require_check: RequireCheck::Omitted,
        manual: ManualAuthority::AutomaticOnly,
        placement_authority: PlacementAuthority::AutomaticOnly,
        corroborated_repository_name: None,
    }
}

fn source(format: Format) -> PublicSourceUrl {
    PublicSourceUrl::parse_shape(&format!(
        "https://raw.githubusercontent.com/example/project/main/{}",
        format.filename()
    ))
    .unwrap()
}

fn dynamic(source: &PublicSourceUrl, format: Format) -> Request<'_> {
    Request {
        delivery: Delivery::Dynamic { format, source },
        require_check: RequireCheck::Omitted,
        manual: ManualAuthority::AutomaticOnly,
        placement_authority: PlacementAuthority::AutomaticOnly,
        corroborated_repository_name: None,
    }
}

fn support(declaration: &str) -> String {
    format!(
        "[![support]({})]({})",
        badges::stored_text(declaration, Style::FlatSquare)
            .unwrap()
            .as_str(),
        badges::DESTINATION
    )
}

fn dynamic_support(source: &PublicSourceUrl, format: Format) -> String {
    format!(
        "[![support]({})]({})",
        badges::public_dynamic(format, source, Style::Flat)
            .unwrap()
            .as_str(),
        badges::DESTINATION
    )
}

fn fill(root: &Path, count: usize) {
    for index in 0..count {
        fs::write(root.join(format!("unrelated-{index}")), b"").unwrap();
    }
}

fn installed_stored(root: &Path) -> install::Installed {
    layer(root, Format::Yaml);
    let release = release();
    install::execute_existing(
        install::prepare_existing(root, stored(&release))
            .result
            .unwrap(),
    )
    .unwrap()
}

fn try_stored(release: &workflow::ReleaseParameters) -> Request<'_> {
    let mut request = stored(release);
    request.placement_authority = PlacementAuthority::TryAddingAnyway;
    request
}

#[test]
fn executed_manual_view_preserves_original_disclosure_despite_public_mutation() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), "> Manual introduction.\n").unwrap();
    let release = release();
    let mut request = stored(&release);
    request.manual = ManualAuthority::ExplicitManualHandoff;
    let prepared = install::prepare_existing(&root, request).result.unwrap();
    let handoff = prepared.disclosure().manual.unwrap();
    let mut installed = install::execute_existing(prepared).unwrap();
    installed.manual = None;
    installed.ledger.readme.clear();
    installed.ledger.caller = None;
    installed.readme_verification = ReadmeVerification::Verified {
        path: root.join("fake"),
    };
    let view = installed.manual_handoff_view().unwrap();
    assert_eq!(view.repository_root(), root.as_path());
    assert_eq!(view.intended_readme_paths(), handoff.paths);
    assert_eq!(view.snippet(), handoff.snippet.markdown);
    assert_eq!(
        view.checker(),
        install::HandoffChecker::StoredTextConsistency
    );
    assert!(std::ptr::eq(
        view.verification_request(),
        installed.verification_request()
    ));
}

#[test]
fn manual_authority_on_automatic_completion_does_not_mint_handoff_view() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    let release = release();
    let mut request = stored(&release);
    request.manual = ManualAuthority::ExplicitManualHandoff;
    let mut installed =
        install::execute_existing(install::prepare_existing(&root, request).result.unwrap())
            .unwrap();
    assert_eq!(
        installed.manual_handoff_view().err(),
        Some(install::ManualHandoffUnavailable::NotExecutedManual)
    );
    // A writable public disclosure is not the retained execution record.
    let (_other, manual_root) = fixture();
    layer(&manual_root, Format::Yaml);
    fs::write(manual_root.join("README.md"), "> Manual.\n").unwrap();
    let mut request = stored(&release);
    request.manual = ManualAuthority::ExplicitManualHandoff;
    installed.manual = install::prepare_existing(&manual_root, request)
        .result
        .unwrap()
        .disclosure()
        .manual;
    assert_eq!(
        installed.manual_handoff_view().err(),
        Some(install::ManualHandoffUnavailable::NotExecutedManual)
    );
    fs::write(root.join("README.md"), "# Badge removed\n").unwrap();
    installed.local_state = LocalState::Current;
    installed.readme_verification = ReadmeVerification::Verified {
        path: root.join("README.md"),
    };
    installed.ledger.readme.clear();
    assert!(installed.manual.is_some());
    assert!(matches!(
        install::check_managed_readiness(&installed),
        Err(install::ManagedReadinessError::ReadmeUnverified)
    ));
}

#[test]
fn best_effort_completion_with_manual_grant_cannot_enter_manual_ui() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), "> Introduction.\n").unwrap();
    let release = release();
    let mut request = try_stored(&release);
    request.manual = ManualAuthority::ExplicitManualHandoff;
    let installed =
        install::execute_existing(install::prepare_existing(&root, request).result.unwrap())
            .unwrap();
    assert!(matches!(
        installed.readme_attempt(),
        install::ReadmeAttempt::BestEffort(_)
    ));
    assert_eq!(
        installed.manual_handoff_view().err(),
        Some(install::ManualHandoffUnavailable::NotExecutedManual)
    );
}

#[test]
fn dynamic_manual_view_has_no_checker_claim_and_survives_manual_edits() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), "> Manual.\n").unwrap();
    let source = source(Format::Yaml);
    let mut request = dynamic(&source, Format::Yaml);
    request.manual = ManualAuthority::ExplicitManualHandoff;
    let installed =
        install::execute_existing(install::prepare_existing(&root, request).result.unwrap())
            .unwrap();
    let snippet = installed
        .manual_handoff_view()
        .unwrap()
        .snippet()
        .to_owned();
    fs::write(root.join("README.md"), format!("# Edited\n\n{snippet}\n")).unwrap();
    let view = installed.manual_handoff_view().unwrap();
    assert_eq!(view.checker(), install::HandoffChecker::None);
    assert_eq!(view.snippet(), snippet);
    assert!(matches!(
        install::verify_manual(view.verification_request()),
        Ok(ReadmeVerification::Verified { .. })
    ));
    assert!(matches!(
        installed.readme_verification,
        ReadmeVerification::Unverified { .. }
    ));
}

#[test]
fn best_effort_install_discloses_exact_prefix_and_retains_initial_unverified_history() {
    for eol in ["\n", "\r\n"] {
        let (_directory, root) = fixture();
        let layer_bytes = layer(&root, Format::Yaml);
        let original =
            "> Prøject **overview**.\n>\n> > Nested λ.\n\n[guide]: https://example.com \"Kept\"\n"
                .replace('\n', eol);
        fs::write(root.join("README.md"), &original).unwrap();
        let release = release();
        let plan = install::prepare_existing(&root, try_stored(&release))
            .result
            .unwrap();
        let disclosure = plan.disclosure();
        assert!(disclosure.manual.is_none());
        let attempt = disclosure.best_effort.unwrap();
        assert_eq!(attempt.path, root.join("README.md"));
        assert_eq!(
            attempt.projection.policy(),
            ProjectionPolicy::BeforeOpeningRootBlockquote
        );
        assert_eq!(attempt.projection.native_eol(), eol);
        assert!(attempt.projection.duplicate_risk());
        assert!(!root.join(workflow::CALLER_PATH).exists());
        assert_eq!(
            fs::read_to_string(root.join("README.md")).unwrap(),
            original
        );
        let installed = install::execute_existing(plan).unwrap();
        assert_eq!(installed.local_state, LocalState::Partial);
        assert_eq!(installed.ledger.readme[0].state, FileState::Updated);
        assert_eq!(
            installed.ledger.caller.as_ref().unwrap().state,
            FileState::Created
        );
        assert_eq!(
            installed.readme_verification,
            ReadmeVerification::Unverified {
                reason: VerificationReason::BestEffortUnverified(attempt.clone())
            }
        );
        assert_eq!(
            installed.readme_attempt(),
            &install::ReadmeAttempt::BestEffort(attempt.clone())
        );
        assert_eq!(
            fs::read_to_string(root.join("README.md")).unwrap(),
            format!(
                "{}{eol}{eol}{original}",
                attempt.projection.snippet().markdown
            )
        );
        assert_eq!(fs::read(root.join("layer.yaml")).unwrap(), layer_bytes);
        assert!(matches!(
            install::verify_manual(installed.verification_request()).unwrap(),
            ReadmeVerification::Verified { .. }
        ));
        assert_eq!(
            installed.readme_attempt(),
            &install::ReadmeAttempt::BestEffort(attempt)
        );
        // Readiness performs its own fresh check, not a promotion of the initial
        // unverified result or a grant of manual-unverified permission.
        assert!(matches!(
            install::check_managed_readiness(&installed)
                .unwrap()
                .readme_verification(),
            ReadmeVerification::Verified { .. }
        ));
    }
}

#[test]
fn manual_authority_alone_never_grants_a_projection_and_try_does_not_grant_handoff() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), "> Intro.\n").unwrap();
    let release = release();
    assert!(matches!(
        install::prepare_existing(&root, stored(&release)).result,
        Err(PrepareError::ManualRequired(_))
    ));
    let mut request = stored(&release);
    request.manual = ManualAuthority::ExplicitManualHandoff;
    let plan = install::prepare_existing(&root, request).result.unwrap();
    assert!(plan.disclosure().best_effort.is_none());
    assert!(plan.disclosure().manual.is_some());
    let installed = install::execute_existing(plan).unwrap();
    assert_eq!(
        installed.readme_attempt(),
        &install::ReadmeAttempt::ManualHandoff
    );
    assert_eq!(
        fs::read_to_string(root.join("README.md")).unwrap(),
        "> Intro.\n"
    );
    fs::write(
        root.join("README.md"),
        "<span>Other manual layout.</span>\n",
    )
    .unwrap();
    assert!(matches!(
        install::prepare_existing(&root, try_stored(&release)).result,
        Err(PrepareError::ManualRequired(_))
    ));
}

#[test]
fn try_fallback_requires_separate_manual_authority_for_excluded_shapes() {
    for original in [
        "> Intro.\r\n\nBody\n",
        "> Intro.\n\n```md\nunterminated",
        "> Intro.\n\n<!-- unterminated",
        "> Intro.\n\n<table><tr><td>Uninspected</td></tr></table>",
        "<!-- prefix -->\n\n> Intro.\n",
        "---\ntitle: Project\n---\n\n> Intro.\n",
        "[guide]: https://example.com\n\n> Intro.\n",
        "<div>\n\n> Intro.\n\n</div>\n",
    ] {
        let (_directory, root) = fixture();
        layer(&root, Format::Yaml);
        fs::write(root.join("README.md"), original).unwrap();
        let release = release();
        assert!(
            matches!(
                install::prepare_existing(&root, try_stored(&release)).result,
                Err(PrepareError::ManualRequired(_))
            ),
            "{original:?}"
        );
        assert!(!root.join(".github").exists());
        let mut request = try_stored(&release);
        request.manual = ManualAuthority::ExplicitManualHandoff;
        let plan = install::prepare_existing(&root, request).result.unwrap();
        assert!(plan.disclosure().best_effort.is_none());
        assert!(plan.disclosure().manual.is_some());
        assert_eq!(
            fs::read_to_string(root.join("README.md")).unwrap(),
            original
        );
    }
}

#[test]
fn unsupported_or_incomplete_other_readme_blocks_projection_globally() {
    for (other, contents) in [
        ("docs/README.rst", "Unsupported format"),
        ("docs/README.md", "<table><tr><td>Unknown</td></tr></table>"),
        (".github/README.md", "<div>unbalanced"),
    ] {
        let (_directory, root) = fixture();
        layer(&root, Format::Yaml);
        fs::write(root.join("README.md"), "> Intro.\n").unwrap();
        fs::create_dir_all(root.join(other).parent().unwrap()).unwrap();
        fs::write(root.join(other), contents).unwrap();
        let release = release();
        assert!(matches!(
            install::prepare_existing(&root, try_stored(&release)).result,
            Err(PrepareError::ManualRequired(_))
        ));
        assert!(!root.join(workflow::CALLER_PATH).exists());
        assert_eq!(
            fs::read_to_string(root.join("README.md")).unwrap(),
            "> Intro.\n"
        );
    }
}

#[test]
fn try_does_not_choose_ambiguous_filenames_or_conflicting_missing_title() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), "> Intro.\n").unwrap();
    fs::write(root.join("README.markdown"), "> Other.\n").unwrap();
    let release = release();
    let error = install::prepare_existing(&root, try_stored(&release))
        .result
        .unwrap_err();
    assert!(matches!(error, PrepareError::ManualRequired(ref handoff)
        if handoff.reasons.iter().any(|reason| matches!(reason, install::ManualReason::AmbiguousFilenames(_)))));
    assert!(!root.join(".github").exists());

    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("package.json"), r#"{"name":"First project"}"#).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = 'Second project'\n",
    )
    .unwrap();
    let error = install::prepare_existing(&root, try_stored(&release))
        .result
        .unwrap_err();
    assert!(matches!(error, PrepareError::ManualRequired(ref handoff)
        if handoff.reasons.contains(&install::ManualReason::TitleConflict)));
    assert!(!root.join("README.md").exists());
    assert!(!root.join(".github").exists());
}

#[test]
fn known_global_conflicts_are_not_hidden_by_unsupported_candidates_or_try() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::create_dir(root.join(".github")).unwrap();
    fs::create_dir(root.join("docs")).unwrap();
    fs::write(root.join(".github/README.rst"), "Unsupported").unwrap();
    fs::write(root.join("README.md"), "> Intro.\n").unwrap();
    let expected_source = source(Format::Yaml);
    let other_source = PublicSourceUrl::parse_shape(
        "https://raw.githubusercontent.com/example/project/other/layer.yaml",
    )
    .unwrap();
    fs::write(
        root.join("docs/README.md"),
        dynamic_support(&other_source, Format::Yaml),
    )
    .unwrap();
    let mut request = dynamic(&expected_source, Format::Yaml);
    request.placement_authority = PlacementAuthority::TryAddingAnyway;
    assert!(matches!(
        install::prepare_existing(&root, request).result,
        Err(PrepareError::Readme {
            source: hydragen::badges::placement::Error::SourceConflict,
            ..
        })
    ));
    let release = release();
    assert!(matches!(
        install::prepare_existing(&root, try_stored(&release)).result,
        Err(PrepareError::Readme {
            source: hydragen::badges::placement::Error::ModeConflict,
            ..
        })
    ));
    fs::write(root.join("README.md"), support("=1.0.0")).unwrap();
    fs::write(root.join("docs/README.md"), support("=1.0.0")).unwrap();
    assert!(matches!(
        install::prepare_existing(&root, try_stored(&release)).result,
        Err(PrepareError::DuplicateBadges { .. })
    ));
    assert!(!root.join(workflow::CALLER_PATH).exists());
}

#[test]
fn try_reuses_known_current_or_stale_badge_and_never_reports_unknown_global_state_current() {
    let (_directory, root) = fixture();
    let bytes = layer(&root, Format::Yaml);
    let declaration = hydragen::layer_manifest::parse_source(
        &root.join("layer.yaml"),
        Format::Yaml,
        String::from_utf8(bytes).unwrap(),
    )
    .unwrap()
    .compatibility;
    let release = release();
    fs::write(
        root.join("README.md"),
        format!("> Intro.\n\n{}\n", support(&declaration)),
    )
    .unwrap();
    let plan = install::prepare_existing(&root, try_stored(&release))
        .result
        .unwrap();
    assert!(plan.disclosure().best_effort.is_none());
    let installed = install::execute_existing(plan).unwrap();
    assert_eq!(
        installed.readme_attempt(),
        &install::ReadmeAttempt::Automatic
    );
    assert_eq!(
        readme::scan(&fs::read_to_string(root.join("README.md")).unwrap())
            .unwrap()
            .len(),
        1
    );
    fs::write(
        root.join("README.md"),
        format!("> Intro.\n\n{}\n", support("=999.0.0")),
    )
    .unwrap();
    let plan = install::prepare_existing(&root, try_stored(&release))
        .result
        .unwrap();
    assert_eq!(plan.disclosure().initial_state, LocalState::Stale);
    assert!(plan.disclosure().best_effort.is_none());
    assert_eq!(
        install::execute_existing(plan).unwrap().readme_attempt(),
        &install::ReadmeAttempt::Automatic
    );
    fs::create_dir(root.join("docs")).unwrap();
    fs::write(root.join("docs/README.md"), "<table>Unknown</table>").unwrap();
    let mut request = try_stored(&release);
    request.manual = ManualAuthority::ExplicitManualHandoff;
    let installed =
        install::execute_existing(install::prepare_existing(&root, request).result.unwrap())
            .unwrap();
    assert_eq!(installed.local_state, LocalState::Partial);
    assert!(matches!(
        installed.readme_verification,
        ReadmeVerification::Unverified { .. }
    ));
}

#[test]
fn fresh_best_effort_verification_can_become_stale_missing_or_conflicting_without_erasing_history()
{
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    let original = "> Intro.\n";
    fs::write(root.join("README.md"), original).unwrap();
    let release = release();
    let mut installed = install::execute_existing(
        install::prepare_existing(&root, try_stored(&release))
            .result
            .unwrap(),
    )
    .unwrap();
    let history = installed.readme_attempt().clone();
    fs::write(
        root.join("README.md"),
        format!("{}\n\n{original}", support("=999.0.0")),
    )
    .unwrap();
    assert_eq!(
        install::verify_manual(installed.verification_request()).unwrap(),
        ReadmeVerification::Unverified {
            reason: VerificationReason::Stale
        }
    );
    fs::write(root.join("README.md"), original).unwrap();
    assert_eq!(
        install::verify_manual(installed.verification_request()).unwrap(),
        ReadmeVerification::Unverified {
            reason: VerificationReason::Missing
        }
    );
    // Neither try authority nor edited public result fields grants the accepted
    // manual-unverified enforcement exception.
    installed.local_state = LocalState::Current;
    installed.readme_verification = ReadmeVerification::Verified {
        path: root.join("README.md"),
    };
    assert!(matches!(
        install::check_managed_readiness(&installed),
        Err(install::ManagedReadinessError::ReadmeUnverified)
    ));
    fs::write(
        root.join("README.md"),
        dynamic_support(&source(Format::Yaml), Format::Yaml),
    )
    .unwrap();
    assert!(matches!(
        install::verify_manual(installed.verification_request()),
        Err(VerificationError::Preparation(PrepareError::Readme { .. }))
    ));
    assert_eq!(installed.readme_attempt(), &history);
}

#[test]
fn prior_manual_permission_on_automatic_or_try_execution_cannot_allow_unverified_readiness() {
    for best_effort in [false, true] {
        for changed_readme in ["", "=999.0.0", "unsupported"] {
            let (_directory, root) = fixture();
            layer(&root, Format::Yaml);
            if best_effort {
                fs::write(root.join("README.md"), "> Intro.\n").unwrap();
            }
            let release = release();
            let mut request = if best_effort {
                try_stored(&release)
            } else {
                stored(&release)
            };
            request.manual = ManualAuthority::ExplicitManualHandoff;
            let installed = install::execute_existing(
                install::prepare_existing(&root, request).result.unwrap(),
            )
            .unwrap();
            assert_eq!(
                installed.manual_handoff_view().err(),
                Some(install::ManualHandoffUnavailable::NotExecutedManual)
            );
            assert!(matches!(
                (best_effort, installed.readme_attempt()),
                (false, install::ReadmeAttempt::Automatic)
                    | (true, install::ReadmeAttempt::BestEffort(_))
            ));
            // Fresh verification can establish readiness for either executed
            // branch; the permission alone cannot excuse later missing,
            // stale, or uncertain README content.
            assert!(matches!(
                install::check_managed_readiness(&installed)
                    .unwrap()
                    .readme_verification(),
                ReadmeVerification::Verified { .. }
            ));
            let expected = match changed_readme {
                "" => {
                    fs::remove_file(root.join("README.md")).unwrap();
                    VerificationReason::Missing
                }
                "unsupported" => {
                    fs::remove_file(root.join("README.md")).unwrap();
                    fs::write(root.join("README.rst"), "Manual placement needed").unwrap();
                    let ReadmeVerification::Unverified { reason } =
                        install::verify_manual(installed.verification_request()).unwrap()
                    else {
                        panic!("unsupported README must remain unverified");
                    };
                    assert!(matches!(reason, VerificationReason::Manual(_)));
                    reason
                }
                declaration => {
                    fs::write(root.join("README.md"), support(declaration)).unwrap();
                    VerificationReason::Stale
                }
            };
            assert_eq!(
                install::verify_manual(installed.verification_request()).unwrap(),
                ReadmeVerification::Unverified { reason: expected }
            );
            assert!(matches!(
                install::check_managed_readiness(&installed),
                Err(install::ManagedReadinessError::ReadmeUnverified)
            ));
        }
    }
}

#[test]
fn best_effort_uses_stale_governing_inventory_and_caller_checks_before_writes() {
    for change in ["layer", "selection", "readme", "inventory", "caller"] {
        let (_directory, root) = fixture();
        layer(&root, Format::Toml);
        fs::write(root.join("README.md"), "> Intro.\n").unwrap();
        let release = release();
        let plan = install::prepare_existing(&root, try_stored(&release))
            .result
            .unwrap();
        match change {
            "layer" => {
                fs::write(root.join("layer.toml"), "changed").unwrap();
            }
            "selection" => {
                layer(&root, Format::Yaml);
            }
            "readme" => {
                fs::write(root.join("README.md"), "> Human edit.\n").unwrap();
            }
            "inventory" => {
                fs::write(root.join("README.markdown"), "New").unwrap();
            }
            "caller" => {
                fs::create_dir_all(root.join(".github/workflows")).unwrap();
                fs::write(root.join(workflow::CALLER_PATH), "Human workflow").unwrap();
            }
            _ => unreachable!(),
        }
        let error = install::execute_existing(plan).unwrap_err();
        assert_eq!(error.ledger.readme[0].state, FileState::Pending, "{change}");
        assert!(error.ledger.created_directories.is_empty());
        if change != "readme" {
            assert_eq!(
                fs::read_to_string(root.join("README.md")).unwrap(),
                "> Intro.\n"
            );
        }
    }
}

#[test]
fn best_effort_refuses_edited_caller_and_reserves_staging_headroom() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), "> Intro.\n").unwrap();
    fs::create_dir_all(root.join(".github/workflows")).unwrap();
    fs::write(root.join(workflow::CALLER_PATH), "Human workflow").unwrap();
    let release = release();
    assert!(matches!(
        install::prepare_existing(&root, try_stored(&release)).result,
        Err(PrepareError::Caller(_))
    ));
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), "> Intro.\n").unwrap();
    fill(&root, 509); // 511 entries + .github + transient README staging exceeds 512.
    assert!(matches!(
        install::prepare_existing(&root, try_stored(&release)).result,
        Err(PrepareError::File(_))
    ));
    assert!(!root.join(".github").exists());
}

#[cfg(unix)]
#[test]
fn best_effort_refuses_symlink_target_and_preserves_native_permissions() {
    use std::os::unix::{fs::PermissionsExt, fs::symlink};
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("human.md"), "> Human.\n").unwrap();
    symlink("human.md", root.join("README.md")).unwrap();
    let release = release();
    assert!(matches!(
        install::prepare_existing(&root, try_stored(&release)).result,
        Err(PrepareError::File(_))
    ));
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), "> Intro.\r\n").unwrap();
    fs::set_permissions(root.join("README.md"), fs::Permissions::from_mode(0o640)).unwrap();
    install::execute_existing(
        install::prepare_existing(&root, try_stored(&release))
            .result
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        fs::metadata(root.join("README.md"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o640
    );
}

#[test]
fn failed_projection_disclosure_harness_does_not_execute_managed_writes() {
    fn disclose_then_execute(
        plan: install::PreparedExisting,
        disclose: impl FnOnce(&install::Disclosure) -> std::io::Result<()>,
    ) -> Result<install::Installed, Box<dyn std::error::Error>> {
        disclose(&plan.disclosure())?;
        Ok(install::execute_existing(plan)?)
    }
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), "> Intro.\n").unwrap();
    let release = release();
    let plan = install::prepare_existing(&root, try_stored(&release))
        .result
        .unwrap();
    assert!(
        disclose_then_execute(plan, |disclosure| {
            assert!(disclosure.best_effort.is_some());
            Err(std::io::Error::other(
                "injected disclosure delivery failure",
            ))
        })
        .is_err()
    );
    assert!(!root.join(".github").exists());
    assert_eq!(
        fs::read_to_string(root.join("README.md")).unwrap(),
        "> Intro.\n"
    );
}

#[test]
fn prospective_best_effort_all_formats_matches_explicit_disclosure_and_preserves_layer() {
    for format in Format::ALL {
        let (_directory, root) = fixture();
        fs::write(root.join("README.md"), "> Project.\n").unwrap();
        let init = hydragen::inspect_init(&root).unwrap().prepare().unwrap();
        let release = release();
        let plan = install::prepare_init(&init, &metadata(), format, try_stored(&release))
            .result
            .unwrap();
        assert!(plan.disclosure().best_effort.is_some());
        assert!(!root.join(format.filename()).exists());
        assert!(!root.join(".github").exists());
        let created = hydragen::create_init(init, &metadata(), format).unwrap();
        let layer_bytes = fs::read(&created.path).unwrap();
        let explicit = install::prepare_existing(&root, try_stored(&release))
            .result
            .unwrap();
        assert_eq!(
            plan.disclosure().best_effort,
            explicit.disclosure().best_effort
        );
        let installed = install::execute_after_init(plan, &created).unwrap();
        assert_eq!(
            installed.ledger.layer_manifest,
            LayerState::Created(created.path.clone())
        );
        assert_eq!(installed.ledger.readme[0].state, FileState::Updated);
        assert!(matches!(
            installed.readme_verification,
            ReadmeVerification::Unverified {
                reason: VerificationReason::BestEffortUnverified(_)
            }
        ));
        assert_eq!(fs::read(created.path).unwrap(), layer_bytes);
        assert!(matches!(
            install::verify_manual(installed.verification_request()).unwrap(),
            ReadmeVerification::Verified { .. }
        ));
    }
}

#[test]
fn dynamic_best_effort_uses_only_the_existing_readme_and_remains_initially_unverified() {
    let (_directory, root) = fixture();
    let layer_bytes = layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), "> Project.\n").unwrap();
    let source = source(Format::Yaml);
    let mut request = dynamic(&source, Format::Yaml);
    request.placement_authority = PlacementAuthority::TryAddingAnyway;
    let plan = install::prepare_existing(&root, request).result.unwrap();
    assert!(plan.disclosure().best_effort.is_some());
    assert!(plan.disclosure().caller_path.is_none());
    let installed = install::execute_existing(plan).unwrap();
    assert!(installed.ledger.caller.is_none());
    assert!(installed.ledger.created_directories.is_empty());
    assert_eq!(installed.ledger.readme[0].state, FileState::Updated);
    assert_eq!(installed.local_state, LocalState::Partial);
    assert!(matches!(
        installed.readme_attempt(),
        install::ReadmeAttempt::BestEffort(_)
    ));
    assert!(!root.join(".github").exists());
    assert_eq!(fs::read(root.join("layer.yaml")).unwrap(), layer_bytes);
    assert!(matches!(
        install::verify_manual(installed.verification_request()).unwrap(),
        ReadmeVerification::Verified { .. }
    ));
}

#[test]
fn managed_readiness_uses_private_expectations_not_mutable_public_outcomes() {
    let (_directory, root) = fixture();
    let mut installed = installed_stored(&root);
    installed.local_state = LocalState::Missing;
    installed.ledger.readme.clear();
    installed.ledger.caller = None;
    installed.ledger.layer_manifest = LayerState::ReadOnly(root.join("invented.json"));
    installed.readme_verification = ReadmeVerification::Unverified {
        reason: VerificationReason::Missing,
    };
    let readiness = install::check_managed_readiness(&installed).unwrap();
    assert_eq!(readiness.root(), root);
    assert!(matches!(
        readiness.readme_verification(),
        ReadmeVerification::Verified { .. }
    ));
}

#[test]
fn managed_readiness_rechecks_all_layer_formats_without_rewriting_bytes() {
    for format in Format::ALL {
        let (_directory, root) = fixture();
        let bytes = layer(&root, format);
        let release = release();
        let installed = install::execute_existing(
            install::prepare_existing(&root, stored(&release))
                .result
                .unwrap(),
        )
        .unwrap();
        assert!(install::check_managed_readiness(&installed).is_ok());
        assert_eq!(fs::read(root.join(format.filename())).unwrap(), bytes);
    }
}

#[test]
fn managed_readiness_preserves_actually_executed_manual_unverified_authority_privately() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.rst"), "Human placement remains pending").unwrap();
    let release = release();
    let mut request = stored(&release);
    request.manual = ManualAuthority::ExplicitManualHandoff;
    let mut installed =
        install::execute_existing(install::prepare_existing(&root, request).result.unwrap())
            .unwrap();
    assert!(installed.manual_handoff_view().is_ok());
    assert_eq!(
        installed.readme_attempt(),
        &install::ReadmeAttempt::ManualHandoff
    );
    installed.manual = None;
    installed.local_state = LocalState::Current;
    installed.readme_verification = ReadmeVerification::Verified {
        path: root.join("README.md"),
    };
    assert!(installed.manual_handoff_view().is_ok());
    let ready = install::check_managed_readiness(&installed).unwrap();
    assert!(matches!(
        ready.readme_verification(),
        ReadmeVerification::Unverified { .. }
    ));
    assert!(!root.join("README.md").exists());
    fs::remove_file(root.join("README.rst")).unwrap();
    assert_eq!(
        install::check_managed_readiness(&installed)
            .unwrap()
            .readme_verification(),
        &ReadmeVerification::Unverified {
            reason: VerificationReason::Missing
        }
    );
    fs::write(root.join("README.md"), support("=999.0.0")).unwrap();
    assert_eq!(
        install::check_managed_readiness(&installed)
            .unwrap()
            .readme_verification(),
        &ReadmeVerification::Unverified {
            reason: VerificationReason::Stale
        }
    );
}

#[test]
fn public_manual_handoff_cannot_forge_readiness_authority() {
    let (_directory, root) = fixture();
    let mut installed = installed_stored(&root);
    fs::write(root.join("README.md"), "# Badge removed\n").unwrap();
    installed.local_state = LocalState::Current;
    // A real advisory handoff from another preparation still cannot grant this
    // installation private manual authority.
    let (_other_directory, other_root) = fixture();
    layer(&other_root, Format::Yaml);
    fs::write(other_root.join("README.rst"), "Manual only").unwrap();
    let release = release();
    let Err(PrepareError::ManualRequired(mut handoff)) =
        install::prepare_existing(&other_root, stored(&release)).result
    else {
        panic!("expected manual handoff");
    };
    handoff.reasons.clear();
    handoff.paths.clear();
    handoff.snippet = badges::placement::Snippet {
        markdown: "public outcome is not authority".into(),
        html: "public outcome is not authority".into(),
    };
    installed.manual = Some(handoff);
    assert!(matches!(
        install::check_managed_readiness(&installed),
        Err(install::ManagedReadinessError::ReadmeUnverified)
    ));
}

#[test]
fn managed_readiness_refuses_stale_governing_bytes_despite_current_public_state() {
    let (_directory, root) = fixture();
    let installed = installed_stored(&root);
    let mut bytes = fs::read(root.join("layer.yaml")).unwrap();
    bytes.extend_from_slice(b"\n# external edit\n");
    fs::write(root.join("layer.yaml"), bytes).unwrap();
    assert!(matches!(
        install::check_managed_readiness(&installed),
        Err(install::ManagedReadinessError::Verification(
            VerificationError::LayerBytes
        ))
    ));
}

#[test]
fn managed_readiness_refuses_changed_governing_selection() {
    let (_directory, root) = fixture();
    layer(&root, Format::Json);
    let release = release();
    let installed = install::execute_existing(
        install::prepare_existing(&root, stored(&release))
            .result
            .unwrap(),
    )
    .unwrap();
    layer(&root, Format::Yaml);
    assert!(matches!(
        install::check_managed_readiness(&installed),
        Err(install::ManagedReadinessError::Verification(
            VerificationError::LayerSelection
        ))
    ));
}

#[test]
fn managed_readiness_refuses_edited_or_changed_pin_caller() {
    for changed_pin in [false, true] {
        let (_directory, root) = fixture();
        let installed = installed_stored(&root);
        let caller = root.join(workflow::CALLER_PATH);
        let bytes = if changed_pin {
            let other =
                workflow::ReleaseParameters::new("0.1.0", "0.1.0", &"2".repeat(40)).unwrap();
            workflow::render_caller(&other)
        } else {
            "jobs:\n  something: changed\n".to_owned()
        };
        fs::write(caller, bytes).unwrap();
        assert!(install::check_managed_readiness(&installed).is_err());
    }
}

#[test]
fn managed_readiness_manual_authority_does_not_override_global_duplicate_conflict() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.rst"), "Pending").unwrap();
    let release = release();
    let mut request = stored(&release);
    request.manual = ManualAuthority::ExplicitManualHandoff;
    let installed =
        install::execute_existing(install::prepare_existing(&root, request).result.unwrap())
            .unwrap();
    let declaration = install::prepare_existing(&root, {
        let mut request = stored(&release);
        request.manual = ManualAuthority::ExplicitManualHandoff;
        request
    })
    .result
    .unwrap()
    .declaration()
    .to_owned();
    fs::write(
        root.join("README.md"),
        format!(
            "# Duplicate\n{}\n{}\n",
            support(&declaration),
            support(&declaration)
        ),
    )
    .unwrap();
    assert!(install::check_managed_readiness(&installed).is_err());
}

#[test]
fn managed_readiness_refuses_dynamic_even_if_a_caller_happens_to_exist() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    let source = source(Format::Yaml);
    let installed = install::execute_existing(
        install::prepare_existing(&root, dynamic(&source, Format::Yaml))
            .result
            .unwrap(),
    )
    .unwrap();
    fs::create_dir_all(root.join(".github/workflows")).unwrap();
    fs::write(
        root.join(workflow::CALLER_PATH),
        workflow::render_caller(&release()),
    )
    .unwrap();
    assert!(matches!(
        install::check_managed_readiness(&installed),
        Err(install::ManagedReadinessError::Dynamic)
    ));
}

#[cfg(unix)]
#[test]
fn managed_readiness_refuses_symlinked_caller_and_keeps_external_file_unchanged() {
    let (_directory, root) = fixture();
    let installed = installed_stored(&root);
    let external = tempfile::tempdir().unwrap();
    let target = external.path().join("caller.yml");
    let bytes = fs::read(root.join(workflow::CALLER_PATH)).unwrap();
    fs::write(&target, &bytes).unwrap();
    fs::remove_file(root.join(workflow::CALLER_PATH)).unwrap();
    std::os::unix::fs::symlink(&target, root.join(workflow::CALLER_PATH)).unwrap();
    assert!(install::check_managed_readiness(&installed).is_err());
    assert_eq!(fs::read(target).unwrap(), bytes);
}

#[test]
fn stored_installation_all_formats_preserves_layer_bytes_and_verifies_repeat() {
    for format in Format::ALL {
        let (_directory, root) = fixture();
        let original = layer(&root, format);
        let release = release();
        let prepared = install::prepare_existing(&root, stored(&release))
            .result
            .unwrap();
        let declaration = prepared.declaration().to_owned();
        assert_eq!(prepared.disclosure().initial_state, LocalState::Missing);
        assert!(!root.join("README.md").exists());
        let result = install::execute_existing(prepared).unwrap();
        assert_eq!(result.local_state, LocalState::Current);
        assert_eq!(
            result.ledger.layer_manifest,
            LayerState::ReadOnly(root.join(format.filename()))
        );
        assert_eq!(
            result.ledger.caller.as_ref().unwrap().state,
            FileState::Created
        );
        assert_eq!(result.ledger.readme[0].state, FileState::Created);
        assert_eq!(
            result.ledger.created_directories,
            [root.join(".github"), root.join(".github/workflows")]
        );
        readme::check_stored(
            &fs::read_to_string(root.join("README.md")).unwrap(),
            &declaration,
        )
        .unwrap();
        assert!(matches!(
            install::verify_manual(result.verification_request()).unwrap(),
            ReadmeVerification::Verified { .. }
        ));
        assert_eq!(fs::read(root.join(format.filename())).unwrap(), original);
        let again = install::prepare_existing(&root, stored(&release))
            .result
            .unwrap();
        assert_eq!(again.disclosure().initial_state, LocalState::Current);
        let again = install::execute_existing(again).unwrap();
        assert!(again.ledger.created_directories.is_empty());
        assert_eq!(again.ledger.readme[0].state, FileState::Current);
        assert_eq!(again.ledger.caller.unwrap().state, FileState::Current);
    }
}

#[test]
fn dynamic_supported_formats_create_only_readme() {
    for format in [Format::Yaml, Format::Yml, Format::Toml, Format::Json] {
        let (_directory, root) = fixture();
        let original = layer(&root, format);
        let source = source(format);
        let result = install::execute_existing(
            install::prepare_existing(&root, dynamic(&source, format))
                .result
                .unwrap(),
        )
        .unwrap();
        assert!(result.ledger.caller.is_none());
        assert!(result.ledger.created_directories.is_empty());
        assert!(!root.join(".github").exists());
        assert_eq!(fs::read(root.join(format.filename())).unwrap(), original);
        assert_eq!(
            readme::scan(&fs::read_to_string(root.join("README.md")).unwrap())
                .unwrap()
                .len(),
            1
        );
    }
}

#[test]
fn prospective_init_all_formats_matches_explicit_plan_without_prewrite() {
    for format in Format::ALL {
        let (_directory, root) = fixture();
        let init = hydragen::inspect_init(&root).unwrap().prepare().unwrap();
        let release = release();
        let prepared = install::prepare_init(&init, &metadata(), format, stored(&release))
            .result
            .unwrap();
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
        let created = hydragen::create_init(init, &metadata(), format).unwrap();
        let original = fs::read(&created.path).unwrap();
        let result = install::execute_after_init(prepared, &created).unwrap();
        assert_eq!(
            result.ledger.layer_manifest,
            LayerState::Created(created.path.clone())
        );
        assert_eq!(result.local_state, LocalState::Current);
        assert_eq!(fs::read(created.path).unwrap(), original);
        assert_eq!(
            install::prepare_existing(&root, stored(&release))
                .result
                .unwrap()
                .disclosure()
                .initial_state,
            LocalState::Current
        );
    }
}

#[test]
fn prospective_dynamic_initialisation_uses_encoded_declaration_without_workflow() {
    let (_directory, root) = fixture();
    let init = hydragen::inspect_init(&root).unwrap().prepare().unwrap();
    let source = source(Format::Toml);
    let plan = install::prepare_init(
        &init,
        &metadata(),
        Format::Toml,
        dynamic(&source, Format::Toml),
    )
    .result
    .unwrap();
    let created = hydragen::create_init(init, &metadata(), Format::Toml).unwrap();
    let result = install::execute_after_init(plan, &created).unwrap();
    assert_eq!(result.local_state, LocalState::Current);
    assert!(!root.join(".github").exists());
}

#[test]
fn jsonc_dynamic_format_mismatch_and_dynamic_require_check_are_prewrite_refusals() {
    for (format, supplied, require) in [
        (Format::Jsonc, Format::Jsonc, RequireCheck::Omitted),
        (Format::Toml, Format::Json, RequireCheck::Omitted),
        (Format::Yaml, Format::Yaml, RequireCheck::Requested),
    ] {
        let (_directory, root) = fixture();
        layer(&root, format);
        let source = source(supplied);
        let mut request = dynamic(&source, supplied);
        request.require_check = require;
        assert!(matches!(
            install::prepare_existing(&root, request).result,
            Err(PrepareError::DeliveryFormat | PrepareError::DynamicRequireCheck)
        ));
        assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    }
}

#[test]
fn yaml_yml_dynamic_equivalence_matches_existing_primitives() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yml);
    let source = source(Format::Yml);
    let plan = install::prepare_existing(&root, dynamic(&source, Format::Yaml))
        .result
        .unwrap();
    install::execute_existing(plan).unwrap();
}

#[test]
fn public_jsonc_reason_requires_jsonc_and_stored_require_is_only_intent() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    let release = release();
    let mut request = stored(&release);
    request.delivery = Delivery::StoredText {
        reason: StoredTextReason::PublicJsonc,
        release: &release,
    };
    assert!(matches!(
        install::prepare_existing(&root, request).result,
        Err(PrepareError::DeliveryFormat)
    ));
    let mut request = stored(&release);
    request.require_check = RequireCheck::Requested;
    assert_eq!(
        install::execute_existing(install::prepare_existing(&root, request).result.unwrap())
            .unwrap()
            .local_state,
        LocalState::Current
    );
    assert!(workflow::production_distribution().is_none());
}

#[test]
fn operational_loading_rejects_valid_but_unsupported_declaration() {
    let (_directory, root) = fixture();
    fs::write(
        root.join("layer.yaml"),
        "name: example-layer\nhydragen: '=999.0.0'\n",
    )
    .unwrap();
    let release = release();
    let preparation = install::prepare_existing(&root, stored(&release));
    assert!(preparation.layer_manifest_discovery.is_some());
    assert!(matches!(
        preparation.result,
        Err(PrepareError::LayerManifest(_))
    ));
    assert_eq!(fs::read_dir(root).unwrap().count(), 1);
}

#[test]
fn failed_selected_layer_never_falls_back() {
    let (_directory, root) = fixture();
    layer(&root, Format::Toml);
    fs::write(root.join("layer.yaml"), "malformed: [").unwrap();
    let release = release();
    let preparation = install::prepare_existing(&root, stored(&release));
    assert!(
        preparation
            .layer_manifest_discovery
            .unwrap()
            .has_duplicates()
    );
    assert!(matches!(
        preparation.result,
        Err(PrepareError::LayerManifest(_))
    ));
    assert!(!root.join("README.md").exists());
}

#[test]
fn global_target_in_lower_precedence_later_section_prevents_competitor() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::create_dir(root.join(".github")).unwrap();
    fs::write(root.join(".github/README.md"), "# Display\n\nIntro\n").unwrap();
    let release = release();
    let declaration = install::prepare_existing(&root, stored(&release))
        .result
        .unwrap()
        .declaration()
        .to_owned();
    let root_text = format!("# Root\n\n## Later\n\n{}\n", support(&declaration));
    fs::write(root.join("README.md"), &root_text).unwrap();
    let plan = install::prepare_existing(&root, stored(&release))
        .result
        .unwrap();
    assert_eq!(plan.disclosure().readme_paths, [root.join("README.md")]);
    install::execute_existing(plan).unwrap();
    assert_eq!(
        fs::read_to_string(root.join("README.md")).unwrap(),
        root_text
    );
    assert_eq!(
        fs::read_to_string(root.join(".github/README.md")).unwrap(),
        "# Display\n\nIntro\n"
    );
}

#[test]
fn globally_duplicate_badges_refuse_even_manual_authority() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::create_dir(root.join("docs")).unwrap();
    fs::write(root.join("README.md"), support("=1.0.0")).unwrap();
    fs::write(root.join("docs/README.md"), support("=1.0.0")).unwrap();
    let release = release();
    let mut request = stored(&release);
    request.manual = ManualAuthority::ExplicitManualHandoff;
    assert!(matches!(
        install::prepare_existing(&root, request).result,
        Err(PrepareError::DuplicateBadges { .. })
    ));
    assert!(!root.join(".github").exists());
}

#[test]
fn unsupported_candidate_does_not_mask_later_mode_conflict() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::create_dir(root.join(".github")).unwrap();
    fs::write(root.join(".github/README.rst"), "unsupported").unwrap();
    fs::write(
        root.join("README.md"),
        dynamic_support(&source(Format::Yaml), Format::Yaml),
    )
    .unwrap();
    let release = release();
    let mut request = stored(&release);
    request.manual = ManualAuthority::ExplicitManualHandoff;
    assert!(matches!(
        install::prepare_existing(&root, request).result,
        Err(PrepareError::Readme {
            source: badges::placement::Error::ModeConflict,
            ..
        })
    ));
    assert!(!root.join(".github/workflows").exists());
}

#[test]
fn dynamic_source_conflict_does_not_retarget_or_insert() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    let old = PublicSourceUrl::parse_shape("https://example.com/old.yaml").unwrap();
    let text = dynamic_support(&old, Format::Yaml);
    fs::write(root.join("README.md"), &text).unwrap();
    let source = source(Format::Yaml);
    assert!(matches!(
        install::prepare_existing(&root, dynamic(&source, Format::Yaml)).result,
        Err(PrepareError::Readme {
            source: badges::placement::Error::SourceConflict,
            ..
        })
    ));
    assert_eq!(fs::read_to_string(root.join("README.md")).unwrap(), text);
}

#[test]
fn display_precedence_selects_github_then_root_then_docs() {
    for location in [".github", "", "docs"] {
        let (_directory, root) = fixture();
        layer(&root, Format::Yaml);
        if !location.is_empty() {
            fs::create_dir(root.join(location)).unwrap();
        }
        let path = root.join(location).join("ReadMe.MD");
        fs::write(&path, "# Native\n").unwrap();
        if location == ".github" {
            fs::write(root.join("README.md"), "# Other\n").unwrap();
        }
        let source = source(Format::Yaml);
        let plan = install::prepare_existing(&root, dynamic(&source, Format::Yaml))
            .result
            .unwrap();
        assert_eq!(plan.disclosure().readme_paths, [path.clone()]);
        install::execute_existing(plan).unwrap();
        assert_eq!(
            readme::scan(&fs::read_to_string(path).unwrap())
                .unwrap()
                .len(),
            1
        );
    }
}

#[test]
fn unsupported_readme_requires_explicit_manual_grant_without_competitor() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.rst"), b"native unsupported").unwrap();
    let release = release();
    assert!(matches!(
        install::prepare_existing(&root, stored(&release)).result,
        Err(PrepareError::ManualRequired(_))
    ));
    assert!(!root.join(".github").exists());
    let mut request = stored(&release);
    request.manual = ManualAuthority::ExplicitManualHandoff;
    let plan = install::prepare_existing(&root, request).result.unwrap();
    assert!(plan.disclosure().manual.is_some());
    let result = install::execute_existing(plan).unwrap();
    assert_eq!(result.local_state, LocalState::Partial);
    assert_eq!(result.ledger.caller.unwrap().state, FileState::Created);
    assert!(matches!(
        result.readme_verification,
        ReadmeVerification::Unverified { .. }
    ));
    assert!(!root.join("README.md").exists());
    assert_eq!(
        fs::read(root.join("README.rst")).unwrap(),
        b"native unsupported"
    );
}

#[test]
fn same_location_filename_ambiguity_is_manual_not_a_selector() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), "# One\n").unwrap();
    fs::write(root.join("README.markdown"), "# Two\n").unwrap();
    let release = release();
    assert!(matches!(
        install::prepare_existing(&root, stored(&release)).result,
        Err(PrepareError::ManualRequired(_))
    ));
    assert!(!root.join(".github").exists());
}

#[test]
fn project_title_conflict_manual_handoff_never_arbitrarily_chooses_title() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("package.json"), r#"{"name":"One"}"#).unwrap();
    fs::write(root.join("Cargo.toml"), "[package]\nname='Two'\n").unwrap();
    let release = release();
    let mut request = stored(&release);
    request.manual = ManualAuthority::ExplicitManualHandoff;
    let result =
        install::execute_existing(install::prepare_existing(&root, request).result.unwrap())
            .unwrap();
    assert!(!root.join("README.md").exists());
    assert!(
        result
            .manual
            .unwrap()
            .reasons
            .contains(&install::ManualReason::TitleConflict)
    );
}

#[test]
fn explicit_project_title_precedes_repository_name_and_is_literal() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(
        root.join("package.json"),
        r#"{"name":"A [literal] project"}"#,
    )
    .unwrap();
    let source = source(Format::Yaml);
    let mut request = dynamic(&source, Format::Yaml);
    request.corroborated_repository_name = Some("Other");
    install::execute_existing(install::prepare_existing(&root, request).result.unwrap()).unwrap();
    let text = fs::read_to_string(root.join("README.md")).unwrap();
    assert!(text.contains("literal"));
    assert!(!text.contains("# Other"));
}

#[test]
fn existing_readme_does_not_consult_conflicting_project_titles() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), "# Existing\n").unwrap();
    fs::write(root.join("package.json"), r#"{"name":"One"}"#).unwrap();
    fs::write(root.join("Cargo.toml"), "[package]\nname='Two'\n").unwrap();
    let release = release();
    install::execute_existing(
        install::prepare_existing(&root, stored(&release))
            .result
            .unwrap(),
    )
    .unwrap();
}

#[test]
fn strict_caller_preserves_original_yaml_bytes_and_old_pin() {
    let (_directory, root) = fixture();
    layer(&root, Format::Jsonc);
    fs::create_dir_all(root.join(".github/workflows")).unwrap();
    let old = workflow::ReleaseParameters::new("0.1.0", "0.1.0", &"2".repeat(40)).unwrap();
    let original = format!(
        "# User formatting retained\r\n{}",
        workflow::render_caller(&old).replace('\n', "\r\n")
    );
    fs::write(root.join(workflow::CALLER_PATH), &original).unwrap();
    let release = release();
    let plan = install::prepare_existing(&root, stored(&release))
        .result
        .unwrap();
    assert_eq!(
        plan.disclosure().retained_caller_pin.as_deref(),
        Some(old.recipe_sha())
    );
    install::execute_existing(plan).unwrap();
    assert_eq!(
        fs::read_to_string(root.join(workflow::CALLER_PATH)).unwrap(),
        original
    );
}

#[test]
fn edited_caller_is_hard_conflict_even_when_manual_granted() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.rst"), "manual").unwrap();
    fs::create_dir_all(root.join(".github/workflows")).unwrap();
    let release = release();
    let edited = format!("{}\nextra: true\n", workflow::render_caller(&release));
    fs::write(root.join(workflow::CALLER_PATH), &edited).unwrap();
    let mut request = stored(&release);
    request.manual = ManualAuthority::ExplicitManualHandoff;
    assert!(matches!(
        install::prepare_existing(&root, request).result,
        Err(PrepareError::Caller(_))
    ));
    assert_eq!(
        fs::read_to_string(root.join(workflow::CALLER_PATH)).unwrap(),
        edited
    );
}

#[test]
fn dynamic_setup_leaves_unrelated_existing_caller_uninspected_and_unchanged() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::create_dir_all(root.join(".github/workflows")).unwrap();
    fs::write(root.join(workflow::CALLER_PATH), b"unrelated").unwrap();
    let source = source(Format::Yaml);
    let result = install::execute_existing(
        install::prepare_existing(&root, dynamic(&source, Format::Yaml))
            .result
            .unwrap(),
    )
    .unwrap();
    assert!(result.ledger.caller.is_none());
    assert_eq!(
        fs::read(root.join(workflow::CALLER_PATH)).unwrap(),
        b"unrelated"
    );
}

#[test]
fn stale_stored_badge_refreshes_without_reformatting_unrelated_crlf_content() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    let original = format!(
        "# Existing\r\n\r\n{}\r\n\r\nUnrelated α\r\n",
        support("=999.0.0")
    );
    fs::write(root.join("README.md"), &original).unwrap();
    let release = release();
    let plan = install::prepare_existing(&root, stored(&release))
        .result
        .unwrap();
    assert_eq!(plan.disclosure().initial_state, LocalState::Stale);
    let declaration = plan.declaration().to_owned();
    let expected = readme::refresh_stored(&original, &declaration).unwrap();
    let result = install::execute_existing(plan).unwrap();
    assert_eq!(result.ledger.readme[0].state, FileState::Updated);
    let readme::Refresh::Candidate(expected) = expected else {
        panic!("stale");
    };
    assert_eq!(
        fs::read_to_string(root.join("README.md")).unwrap(),
        expected
    );
}

#[test]
fn prepared_readme_bytes_permissions_and_inventory_are_rechecked() {
    for mutation in 0..3 {
        let (_directory, root) = fixture();
        layer(&root, Format::Yaml);
        fs::write(root.join("README.md"), "# Original\n").unwrap();
        let release = release();
        let plan = install::prepare_existing(&root, stored(&release))
            .result
            .unwrap();
        match mutation {
            0 => fs::write(root.join("README.md"), "# New edit\n").unwrap(),
            1 => fs::write(root.join("README.markdown"), "# New candidate\n").unwrap(),
            _ => fs::write(root.join("layer.yaml"), b"changed after planning").unwrap(),
        }
        let failure = install::execute_existing(plan).unwrap_err();
        assert!(matches!(
            failure.cause,
            ExecutionCause::File(_) | ExecutionCause::ReadmeCandidatesChanged { .. }
        ));
        assert!(failure.ledger.created_directories.is_empty());
        assert!(!root.join(".github").exists());
    }
}

#[test]
fn new_higher_priority_selection_refuses_without_retargeting() {
    let (_directory, root) = fixture();
    layer(&root, Format::Toml);
    let release = release();
    let plan = install::prepare_existing(&root, stored(&release))
        .result
        .unwrap();
    fs::write(root.join("layer.yaml"), "invalid but governing").unwrap();
    let error = install::execute_existing(plan).unwrap_err();
    assert!(matches!(error.cause, ExecutionCause::LayerSelection { .. }));
    assert!(!root.join(".github").exists());
}

#[test]
fn lower_priority_duplicate_is_allowed_without_reading_or_changing_it() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    let release = release();
    let plan = install::prepare_existing(&root, stored(&release))
        .result
        .unwrap();
    fs::write(root.join("layer.toml"), "invalid lower priority").unwrap();
    install::execute_existing(plan).unwrap();
    assert_eq!(
        fs::read(root.join("layer.toml")).unwrap(),
        b"invalid lower priority"
    );
}

#[test]
fn after_init_new_higher_priority_selection_retains_created_layer_state() {
    let (_directory, root) = fixture();
    let init = hydragen::inspect_init(&root).unwrap().prepare().unwrap();
    let release = release();
    let plan = install::prepare_init(&init, &metadata(), Format::Toml, stored(&release))
        .result
        .unwrap();
    let created = hydragen::create_init(init, &metadata(), Format::Toml).unwrap();
    fs::write(root.join("layer.yaml"), "new selection").unwrap();
    let error = install::execute_after_init(plan, &created).unwrap_err();
    assert!(matches!(error.cause, ExecutionCause::LayerSelection { .. }));
    assert_eq!(
        error.ledger.layer_manifest,
        LayerState::Created(created.path)
    );
    assert!(root.join("layer.toml").exists());
    assert!(!root.join(".github").exists());
}

#[test]
fn after_init_duplicate_observation_higher_refuses_lower_allows() {
    for (chosen, other, succeeds) in [
        (Format::Yaml, Format::Toml, true),
        (Format::Toml, Format::Yaml, false),
    ] {
        let (_directory, root) = fixture();
        let init = hydragen::inspect_init(&root).unwrap().prepare().unwrap();
        let release = release();
        let plan = install::prepare_init(&init, &metadata(), chosen, stored(&release))
            .result
            .unwrap();
        layer(&root, other);
        // Initial permission remains valid: create_init does not repeat refusal.
        let created = hydragen::create_init(init, &metadata(), chosen).unwrap();
        assert!(created.observation.as_ref().unwrap().has_duplicates());
        assert_eq!(
            install::execute_after_init(plan, &created).is_ok(),
            succeeds
        );
        assert!(created.path.exists());
    }
}

#[test]
fn after_init_failed_observation_path_or_bytes_never_authorises_writes() {
    for mutation in 0..3 {
        let (_directory, root) = fixture();
        let init = hydragen::inspect_init(&root).unwrap().prepare().unwrap();
        let release = release();
        let plan = install::prepare_init(&init, &metadata(), Format::Yaml, stored(&release))
            .result
            .unwrap();
        let mut created = hydragen::create_init(init, &metadata(), Format::Yaml).unwrap();
        match mutation {
            0 => {
                created.observation = Err(hydragen::LayerManifestError::Missing {
                    directory: root.clone(),
                })
            }
            1 => created.path = root.join("layer.toml"),
            _ => fs::write(&created.path, b"different bytes").unwrap(),
        }
        assert!(install::execute_after_init(plan, &created).is_err());
        assert!(root.join("layer.yaml").exists());
        assert!(!root.join(".github").exists());
    }
}

#[test]
fn later_caller_occupant_even_identical_is_not_adopted() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::create_dir_all(root.join(".github/workflows")).unwrap();
    let release = release();
    let plan = install::prepare_existing(&root, stored(&release))
        .result
        .unwrap();
    let caller = workflow::render_caller(&release);
    fs::write(root.join(workflow::CALLER_PATH), &caller).unwrap();
    assert!(install::execute_existing(plan).is_err());
    assert_eq!(
        fs::read_to_string(root.join(workflow::CALLER_PATH)).unwrap(),
        caller
    );
    assert!(!root.join("README.md").exists());
}

#[test]
fn root_footprint_aggregates_own_directory_and_readme_additions_at_boundary() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fill(&root, 509); // 510 existing, plus .github and README = 512.
    let release = release();
    let plan = install::prepare_existing(&root, stored(&release))
        .result
        .unwrap();
    install::execute_existing(plan).unwrap();
    assert_eq!(fs::read_dir(root).unwrap().count(), 512);
}

#[test]
fn root_footprint_refuses_aggregate_overflow_before_any_write() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fill(&root, 510); // Each individual addition would fit, together they do not.
    let release = release();
    assert!(matches!(
        install::prepare_existing(&root, stored(&release)).result,
        Err(PrepareError::File(files::Error {
            failure: files::Failure::Limit { .. },
            ..
        }))
    ));
    assert!(!root.join(".github").exists());
    assert!(!root.join("README.md").exists());
}

#[test]
fn prospective_footprint_counts_init_entry_once_not_twice() {
    let (_directory, root) = fixture();
    fill(&root, 510);
    let init = hydragen::inspect_init(&root).unwrap().prepare().unwrap();
    let source = source(Format::Yaml);
    let plan = install::prepare_init(
        &init,
        &metadata(),
        Format::Yaml,
        dynamic(&source, Format::Yaml),
    )
    .result
    .unwrap();
    let created = hydragen::create_init(init, &metadata(), Format::Yaml).unwrap();
    install::execute_after_init(plan, &created).unwrap();
    assert_eq!(fs::read_dir(root).unwrap().count(), 512);
}

#[test]
fn prospective_overflow_refuses_before_layer_creation() {
    let (_directory, root) = fixture();
    fill(&root, 511);
    let init = hydragen::inspect_init(&root).unwrap().prepare().unwrap();
    let source = source(Format::Yaml);
    assert!(
        install::prepare_init(
            &init,
            &metadata(),
            Format::Yaml,
            dynamic(&source, Format::Yaml)
        )
        .result
        .is_err()
    );
    assert!(!root.join("layer.yaml").exists());
}

#[test]
fn prospective_layer_exceeding_badge_read_limit_refuses_without_changing_init_writer() {
    let (_directory, root) = fixture();
    let init = hydragen::inspect_init(&root).unwrap().prepare().unwrap();
    let mut metadata = metadata();
    metadata.description = Some("x".repeat(files::MAX_SOURCE_BYTES + 1));
    let source = source(Format::Json);
    assert!(matches!(
        install::prepare_init(
            &init,
            &metadata,
            Format::Json,
            dynamic(&source, Format::Json)
        )
        .result,
        Err(PrepareError::File(files::Error {
            failure: files::Failure::Limit { .. },
            ..
        }))
    ));
    assert!(!root.join("layer.json").exists());
}

#[test]
fn replacement_requires_transient_staging_headroom_but_current_does_not() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    let source = source(Format::Yaml);
    fs::write(root.join("README.md"), "# Title\n").unwrap();
    fill(&root, 510);
    assert!(
        install::prepare_existing(&root, dynamic(&source, Format::Yaml))
            .result
            .is_err()
    );
    fs::write(
        root.join("README.md"),
        dynamic_support(&source, Format::Yaml),
    )
    .unwrap();
    let plan = install::prepare_existing(&root, dynamic(&source, Format::Yaml))
        .result
        .unwrap();
    let result = install::execute_existing(plan).unwrap();
    assert_eq!(result.ledger.readme[0].state, FileState::Current);
}

#[test]
fn workflow_directory_headroom_is_bounded_too() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::create_dir_all(root.join(".github/workflows")).unwrap();
    fill(&root.join(".github/workflows"), 512);
    let release = release();
    assert!(
        install::prepare_existing(&root, stored(&release))
            .result
            .is_err()
    );
    assert!(!root.join("README.md").exists());
}

#[test]
fn added_unrelated_entries_are_recounted_before_first_write() {
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fill(&root, 509);
    let release = release();
    let plan = install::prepare_existing(&root, stored(&release))
        .result
        .unwrap();
    fs::write(root.join("late-unrelated"), b"keep").unwrap();
    let failure = install::execute_existing(plan).unwrap_err();
    assert!(failure.ledger.created_directories.is_empty());
    assert!(!root.join(".github").exists());
}

fn manual_fixture() -> (tempfile::TempDir, PathBuf, install::Installed) {
    let (directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), "# One\n").unwrap();
    fs::write(root.join("README.markdown"), "# Two\n").unwrap();
    let release = release();
    let mut request = stored(&release);
    request.manual = ManualAuthority::ExplicitManualHandoff;
    let installed =
        install::execute_existing(install::prepare_existing(&root, request).result.unwrap())
            .unwrap();
    (directory, root, installed)
}

#[test]
fn manual_verification_accepts_current_badge_anywhere_without_changing_human_edits() {
    let (_directory, root, installed) = manual_fixture();
    let snippet = &installed.manual.as_ref().unwrap().snippet.markdown;
    let content = format!("# Human edit\n\n## Later\n\n{snippet}\n");
    fs::write(root.join("README.markdown"), &content).unwrap();
    assert!(matches!(
        install::verify_manual(installed.verification_request()).unwrap(),
        ReadmeVerification::Verified { .. }
    ));
    assert_eq!(
        fs::read_to_string(root.join("README.markdown")).unwrap(),
        content
    );
}

#[test]
fn manual_verification_accepts_reference_and_html_equivalence() {
    for html in [false, true] {
        let (_directory, root, installed) = manual_fixture();
        let snippet = &installed.manual.as_ref().unwrap().snippet;
        let content = if html {
            snippet.html.clone()
        } else {
            let occurrences = readme::scan(&snippet.markdown).unwrap();
            format!(
                "[![support][image]][destination]\n\n[image]: {}\n[destination]: {}\n",
                occurrences[0].image_url,
                badges::DESTINATION
            )
        };
        fs::write(root.join("README.md"), &content).unwrap();
        assert!(matches!(
            install::verify_manual(installed.verification_request()).unwrap(),
            ReadmeVerification::Verified { .. }
        ));
        assert_eq!(fs::read_to_string(root.join("README.md")).unwrap(), content);
    }
}

#[test]
fn manual_stale_badge_is_unverified_not_silently_refreshed() {
    let (_directory, root, installed) = manual_fixture();
    let stale = support("=999.0.0");
    fs::write(root.join("README.md"), &stale).unwrap();
    assert_eq!(
        install::verify_manual(installed.verification_request()).unwrap(),
        ReadmeVerification::Unverified {
            reason: VerificationReason::Stale
        }
    );
    assert_eq!(fs::read_to_string(root.join("README.md")).unwrap(), stale);
}

#[test]
fn manual_code_and_comments_do_not_count_as_badges() {
    let (_directory, root, installed) = manual_fixture();
    let snippet = &installed.manual.as_ref().unwrap().snippet.markdown;
    fs::write(
        root.join("README.md"),
        format!("```\n{snippet}\n```\n\n<!-- {snippet} -->\n"),
    )
    .unwrap();
    assert_eq!(
        install::verify_manual(installed.verification_request()).unwrap(),
        ReadmeVerification::Unverified {
            reason: VerificationReason::Missing
        }
    );
}

#[test]
fn manual_duplicate_and_mode_conflicts_are_typed_errors_not_missing() {
    for duplicate in [false, true] {
        let (_directory, root, installed) = manual_fixture();
        if duplicate {
            let snippet = &installed.manual.as_ref().unwrap().snippet.markdown;
            fs::write(root.join("README.md"), snippet).unwrap();
            fs::write(root.join("README.markdown"), snippet).unwrap();
        } else {
            fs::write(
                root.join("README.md"),
                dynamic_support(&source(Format::Yaml), Format::Yaml),
            )
            .unwrap();
        }
        assert!(matches!(
            install::verify_manual(installed.verification_request()),
            Err(VerificationError::Preparation(_))
        ));
    }
}

#[test]
fn manual_verification_layer_changes_and_resource_failures_are_fatal() {
    for layer_change in [false, true] {
        let (_directory, root, installed) = manual_fixture();
        if layer_change {
            fs::write(root.join("layer.yaml"), "changed").unwrap();
        } else {
            fs::write(
                root.join("README.md"),
                vec![b'x'; files::MAX_SOURCE_BYTES + 1],
            )
            .unwrap();
        }
        assert!(install::verify_manual(installed.verification_request()).is_err());
    }
}

#[cfg(unix)]
#[test]
fn noop_preserves_inode_permissions_and_line_endings() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    let source = source(Format::Yaml);
    let path = root.join("README.md");
    let content = format!(
        "# Native\r\n\r\n{}\r\n",
        dynamic_support(&source, Format::Yaml)
    );
    fs::write(&path, &content).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
    let before = fs::metadata(&path).unwrap();
    install::execute_existing(
        install::prepare_existing(&root, dynamic(&source, Format::Yaml))
            .result
            .unwrap(),
    )
    .unwrap();
    let after = fs::metadata(&path).unwrap();
    assert_eq!(
        (before.dev(), before.ino(), before.mode()),
        (after.dev(), after.ino(), after.mode())
    );
    assert_eq!(fs::read_to_string(path).unwrap(), content);
}

#[cfg(unix)]
#[test]
fn symlinked_layer_readme_and_caller_are_not_followed() {
    use std::os::unix::fs::symlink;
    for target in ["layer.yaml", "README.md", workflow::CALLER_PATH] {
        let (_directory, root) = fixture();
        layer(&root, Format::Toml);
        fs::write(root.join("outside-data"), b"unchanged").unwrap();
        if target == workflow::CALLER_PATH {
            fs::create_dir_all(root.join(".github/workflows")).unwrap();
        }
        symlink(root.join("outside-data"), root.join(target)).unwrap();
        let release = release();
        assert!(
            install::prepare_existing(&root, stored(&release))
                .result
                .is_err()
        );
        assert_eq!(fs::read(root.join("outside-data")).unwrap(), b"unchanged");
    }
}

#[cfg(unix)]
#[test]
fn manual_verification_unsafe_new_candidate_fails_not_missing() {
    use std::os::unix::fs::symlink;
    let (_directory, root, installed) = manual_fixture();
    symlink(root.join("README.md"), root.join("README.mdown")).unwrap();
    assert!(matches!(
        install::verify_manual(installed.verification_request()),
        Err(VerificationError::Preparation(PrepareError::File(_)))
    ));
}

#[cfg(unix)]
#[test]
fn permission_only_change_is_stale_before_managed_writes() {
    use std::os::unix::fs::PermissionsExt;
    let (_directory, root) = fixture();
    layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), "# Native\n").unwrap();
    fs::set_permissions(root.join("README.md"), fs::Permissions::from_mode(0o644)).unwrap();
    let release = release();
    let plan = install::prepare_existing(&root, stored(&release))
        .result
        .unwrap();
    fs::set_permissions(root.join("README.md"), fs::Permissions::from_mode(0o600)).unwrap();
    let failure = install::execute_existing(plan).unwrap_err();
    assert!(failure.ledger.created_directories.is_empty());
}
