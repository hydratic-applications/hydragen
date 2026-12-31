//! Inactive prospective badge planning, compiled as a child of `badge_install`.
//!
//! The caller supplies local origin inspection and a completed metadata outcome.
//! This module starts no helpers, performs no provider lookup and renders
//! nothing. Its consuming execution boundary preserves the library's binding
//! checks; production availability, pre-create disclosure, exclusive creation
//! and the session lifecycle remain the caller's responsibility.

use std::path::Path;

use hydragen::{CreatedLayerManifest, Metadata, PreparedInit};

use super::{
    DeliveryDisclosure, DeliveryError, Disclosure, ExplicitPublicFallbackAuthority,
    ExplicitReadmeChoice, LayerManifestFormat, OriginalRepositoryIdentity, PreflightError,
    PreflightRefusal, RepositoryDisclosure, SelectedDelivery, badge_provider, badge_repository,
    badges, delivery_failure, install, local_failure, require_metadata_identity, select_delivery,
    workflow,
};

/// Inspection errors retain helper ownership/cancellation evidence that the
/// parent's content/preflight error type does not represent.
#[derive(Debug)]
pub(crate) enum InspectionFailure {
    Preflight(PreflightError),
    Origin(badge_repository::CancellableOriginError),
}

#[derive(Debug)]
pub(crate) struct ProspectiveLocal<'init> {
    init: &'init PreparedInit,
    metadata: &'init Metadata,
    format: LayerManifestFormat,
    origin: badge_repository::GitHubOrigin,
    original_repository: OriginalRepositoryIdentity,
}

#[derive(Debug)]
pub(crate) struct ProspectiveContext<'init> {
    local: ProspectiveLocal<'init>,
    metadata: badge_provider::Metadata,
}

/// Choices borrow their one context; no separate context argument can retarget
/// these grants. Fallback, manual handoff and Try remain independent choices.
pub(crate) struct ProspectiveChoices<'ctx, 'init> {
    context: &'ctx ProspectiveContext<'init>,
    public_fallback: ExplicitPublicFallbackAuthority,
    readme: ExplicitReadmeChoice,
}

pub(crate) struct ProspectiveRequest<'release> {
    /// Lexical release parameters are not evidence of published distribution.
    pub(crate) release: &'release workflow::ReleaseParameters,
}

#[derive(Debug)]
pub(crate) enum ProspectivePreparation {
    Ready(PreparedProspective),
    NeedsPublicFallback { reason: badge_provider::Unknown },
    NeedsReadmeDecision { handoff: install::ManualHandoff },
}

#[derive(Debug)]
pub(crate) struct PreparedProspective {
    /// The library owns the exact expected directory, path, format and encoded
    /// configuration here. Keep this plan intact for later execute_after_init
    /// binding; a disclosure or a fresh plan cannot substitute for it.
    plan: install::PreparedInitInstallation,
    disclosure: Disclosure,
    original_repository: OriginalRepositoryIdentity,
}

impl PreparedProspective {
    pub(crate) fn disclosure(&self) -> &Disclosure {
        &self.disclosure
    }

    pub(crate) fn declaration(&self) -> &str {
        self.plan.declaration()
    }

    pub(crate) fn original_repository(&self) -> &OriginalRepositoryIdentity {
        &self.original_repository
    }

    /// The caller must deliver and flush full disclosure before creating the
    /// layer manifest, then report creation's duplicate observation before this
    /// call. Consume the original bound plan exactly once, without repreparing.
    pub(crate) fn execute_after_init(
        self,
        created: &CreatedLayerManifest,
    ) -> Result<ExecutedProspective, ProspectiveExecutionError> {
        let Self {
            plan,
            disclosure,
            original_repository,
        } = self;
        match install::execute_after_init(plan, created) {
            Ok(installed) => Ok(ExecutedProspective {
                installed,
                disclosure,
                original_repository,
            }),
            Err(source) => Err(ProspectiveExecutionError {
                source,
                disclosure,
                original_repository,
            }),
        }
    }
}

/// Only actual execution can construct this carrier. Decomposition consumes it;
/// no API accepts caller-supplied Installed data to construct execution proof.
#[derive(Debug)]
pub(crate) struct ExecutedProspective {
    installed: install::Installed,
    disclosure: Disclosure,
    original_repository: OriginalRepositoryIdentity,
}

impl ExecutedProspective {
    pub(crate) fn into_parts(self) -> (install::Installed, Disclosure, OriginalRepositoryIdentity) {
        (self.installed, self.disclosure, self.original_repository)
    }
}

#[derive(Debug)]
pub(crate) struct ProspectiveExecutionError {
    source: install::ExecutionError,
    disclosure: Disclosure,
    original_repository: OriginalRepositoryIdentity,
}

impl ProspectiveExecutionError {
    pub(crate) fn into_parts(
        self,
    ) -> (
        install::ExecutionError,
        Disclosure,
        OriginalRepositoryIdentity,
    ) {
        (self.source, self.disclosure, self.original_repository)
    }
}

impl std::fmt::Display for ProspectiveExecutionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.source, formatter)
    }
}

impl std::error::Error for ProspectiveExecutionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

/// Inspect only the already prepared init directory. The supplied inspector must
/// establish its root/origin evidence for this exact path, not another root.
/// No existing layer manifest is loaded or required.
pub(crate) fn inspect_prospective_with<'init>(
    init: &'init PreparedInit,
    metadata: &'init Metadata,
    format: LayerManifestFormat,
    inspect_origin: impl FnOnce(
        &Path,
    ) -> Result<
        badge_repository::GitHubOrigin,
        badge_repository::CancellableOriginError,
    >,
) -> Result<ProspectiveLocal<'init>, InspectionFailure> {
    // This generates/validates the complete init document, including hydragen,
    // through the existing schema-backed init machinery before optional work.
    metadata
        .validate()
        .map_err(install::PrepareError::Init)
        .map_err(local_failure)
        .map_err(InspectionFailure::Preflight)?;
    let origin = inspect_origin(init.directory()).map_err(InspectionFailure::Origin)?;
    let original_repository = OriginalRepositoryIdentity {
        owner: origin.owner().to_owned(),
        repository: origin.repository().to_owned(),
    };
    Ok(ProspectiveLocal {
        init,
        metadata,
        format,
        origin,
        original_repository,
    })
}

impl<'init> ProspectiveLocal<'init> {
    pub(crate) fn origin(&self) -> &badge_repository::GitHubOrigin {
        &self.origin
    }

    /// Bind completed provider data without I/O. Outcome handling intentionally
    /// matches LocalExplicitObservation; identity uses the parent's shared check.
    pub(crate) fn complete_metadata(
        self,
        outcome: badge_provider::MetadataOutcome,
    ) -> Result<ProspectiveContext<'init>, PreflightError> {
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
        Ok(ProspectiveContext {
            local: self,
            metadata,
        })
    }
}

impl<'init> ProspectiveContext<'init> {
    pub(crate) fn automatic_choices<'ctx>(&'ctx self) -> ProspectiveChoices<'ctx, 'init> {
        ProspectiveChoices {
            context: self,
            public_fallback: ExplicitPublicFallbackAuthority::NotGranted,
            readme: ExplicitReadmeChoice::AutomaticOnly,
        }
    }
}

impl ProspectiveChoices<'_, '_> {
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

/// Prepare only local setup. The fixed omitted RequireCheck value is not a
/// decision about any separately retained, later explicit enforcement intent.
pub(crate) fn prepare_prospective(
    request: ProspectiveRequest<'_>,
    choices: ProspectiveChoices<'_, '_>,
) -> Result<ProspectivePreparation, PreflightError> {
    prepare_with(request, choices, install::prepare_init)
}

// Private observation seam for tests of the exact handoff to the maintained
// planner. It is not an execution hook or an alternate production entry point.
fn prepare_with(
    request: ProspectiveRequest<'_>,
    choices: ProspectiveChoices<'_, '_>,
    prepare: impl FnOnce(
        &PreparedInit,
        &Metadata,
        LayerManifestFormat,
        install::Request<'_>,
    ) -> install::Preparation<install::PreparedInitInstallation>,
) -> Result<ProspectivePreparation, PreflightError> {
    let context = choices.context;
    let local = &context.local;
    let metadata = &context.metadata;
    let selected = match select_delivery(
        local.format,
        &local.origin,
        metadata,
        install::RequireCheck::Omitted,
        choices.public_fallback,
    ) {
        Ok(selected) => selected,
        Err(DeliveryError::PublicFallbackConsentRequired { reason }) => {
            return Ok(ProspectivePreparation::NeedsPublicFallback { reason });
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
    // Unlike existing-layer planning, this creates the expected configuration
    // from immutable input, not a filesystem preview or reporting-only load.
    let aggregate = prepare(
        local.init,
        local.metadata,
        local.format,
        install::Request {
            delivery,
            require_check: install::RequireCheck::Omitted,
            manual,
            placement_authority,
            corroborated_repository_name: Some(metadata.display_name()),
        },
    );
    let plan = match aggregate.result {
        Ok(plan) => plan,
        Err(install::PrepareError::ManualRequired(handoff)) => {
            return Ok(ProspectivePreparation::NeedsReadmeDecision { handoff });
        }
        Err(error) => return Err(local_failure(error)),
    };
    let disclosure = Disclosure {
        repository: RepositoryDisclosure {
            owner: metadata.owner().to_owned(),
            repository: metadata.repository().to_owned(),
            visibility: metadata.visibility(),
            metadata_sources: metadata.sources().to_owned(),
        },
        format: local.format,
        delivery: match selected {
            SelectedDelivery::Dynamic {
                source, reference, ..
            } => DeliveryDisclosure::Dynamic { source, reference },
            SelectedDelivery::StoredText { reason } => DeliveryDisclosure::StoredText { reason },
        },
        files: plan.disclosure(),
    };
    Ok(ProspectivePreparation::Ready(PreparedProspective {
        plan,
        disclosure,
        original_repository: local.original_repository.clone(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use hydragen::{Author, layer_manifest};
    use serde_json::json;
    use std::{cell::Cell, fs};

    struct Fixture {
        _directory: tempfile::TempDir,
        init: PreparedInit,
        metadata: Metadata,
    }

    impl Fixture {
        fn new() -> Self {
            let directory = tempfile::tempdir().unwrap();
            let init = hydragen::inspect_init(directory.path())
                .unwrap()
                .prepare()
                .unwrap();
            Self {
                _directory: directory,
                init,
                metadata: Metadata {
                    name: "prospective-layer".into(),
                    author: Some(Author::Object(
                        serde_json::from_value(json!({
                            "name": "  Author Name  ",
                            "email": "author@example.com",
                            "url": "https://example.com/profile",
                            "credit": {"role": "maintainer"}
                        }))
                        .unwrap(),
                    )),
                    description: Some("  Exact description\nwith another line.  ".into()),
                },
            }
        }

        fn root(&self) -> &Path {
            self.init.directory()
        }

        fn local(&self, format: LayerManifestFormat) -> ProspectiveLocal<'_> {
            inspect_prospective_with(&self.init, &self.metadata, format, |directory| {
                assert_eq!(directory, self.root());
                Ok(origin("team", "repo"))
            })
            .unwrap()
        }

        fn context(
            &self,
            format: LayerManifestFormat,
            public: bool,
            branch: Option<&str>,
        ) -> ProspectiveContext<'_> {
            self.local(format)
                .complete_metadata(known("team", "repo", public, branch))
                .unwrap()
        }

        fn assert_empty(&self) {
            assert_eq!(fs::read_dir(self.root()).unwrap().count(), 0);
        }
    }

    fn origin(owner: &str, repository: &str) -> badge_repository::GitHubOrigin {
        badge_repository::fixture_origin(
            format!("https://github.com/{owner}/{repository}.git\n").as_bytes(),
        )
        .unwrap()
    }

    fn known(
        owner: &str,
        repository: &str,
        public: bool,
        branch: Option<&str>,
    ) -> badge_provider::MetadataOutcome {
        let document = json!({
            "data": {"repository": {
                "owner": {"login": owner},
                "name": repository,
                "nameWithOwner": format!("{owner}/{repository}"),
                "visibility": if public { "PUBLIC" } else { "PRIVATE" },
                "isPrivate": !public,
                "isEmpty": false,
                "defaultBranchRef": branch.map(|name| json!({"name": name})),
            }},
        });
        badge_provider::MetadataOutcome::Known(
            badge_provider::fixture_metadata(
                &origin(owner, repository),
                badge_provider::Source::GitHubCli,
                &document.to_string(),
            )
            .unwrap(),
        )
    }

    fn release() -> workflow::ReleaseParameters {
        // Syntax-only fixture identity; no distribution or activation claim.
        workflow::ReleaseParameters::new(
            "0.1.0",
            "0.1.0",
            "1234567890abcdef1234567890abcdef12345678",
        )
        .unwrap()
    }

    fn ready(result: Result<ProspectivePreparation, PreflightError>) -> PreparedProspective {
        match result.unwrap() {
            ProspectivePreparation::Ready(plan) => plan,
            other => panic!("expected a prepared plan, got {other:?}"),
        }
    }

    #[test]
    fn all_formats_prepare_complete_init_content_without_an_existing_layer_or_writes() {
        for format in LayerManifestFormat::ALL {
            let fixture = Fixture::new();
            let context = fixture.context(format, false, None);
            let release = release();
            let calls = Cell::new(0);
            let prepared = ready(prepare_with(
                ProspectiveRequest { release: &release },
                context.automatic_choices(),
                |init, metadata, actual_format, request| {
                    calls.set(calls.get() + 1);
                    assert!(std::ptr::eq(init, &fixture.init));
                    assert!(std::ptr::eq(metadata, &fixture.metadata));
                    assert_eq!(init.directory(), fixture.root());
                    assert_eq!(actual_format, format);
                    assert_eq!(request.require_check, install::RequireCheck::Omitted);
                    assert_eq!(
                        layer_manifest::encode_metadata(metadata, actual_format).unwrap(),
                        layer_manifest::encode_metadata(&fixture.metadata, format).unwrap()
                    );
                    install::prepare_init(init, metadata, actual_format, request)
                },
            ));
            assert_eq!(calls.get(), 1);
            let bytes = layer_manifest::encode_metadata(&fixture.metadata, format).unwrap();
            let loaded = layer_manifest::parse_source(
                &fixture.root().join(format.filename()),
                format,
                String::from_utf8(bytes).unwrap(),
            )
            .unwrap();
            assert_eq!(
                loaded.document,
                layer_manifest::init_document(&fixture.metadata).unwrap()
            );
            assert_eq!(
                prepared.plan.declaration(),
                loaded.document["hydragen"].as_str().unwrap()
            );
            assert_eq!(loaded.document["name"], fixture.metadata.name);
            assert_eq!(
                loaded.document["author"],
                serde_json::to_value(fixture.metadata.author.as_ref().unwrap()).unwrap()
            );
            assert_eq!(
                loaded.document["description"],
                fixture.metadata.description.as_deref().unwrap()
            );
            let disclosure = prepared.disclosure();
            assert_eq!(disclosure.format, format);
            assert_eq!(
                disclosure.files.readme_paths,
                vec![fixture.root().join("README.md")]
            );
            assert_eq!(
                disclosure.files.caller_path,
                Some(fixture.root().join(workflow::CALLER_PATH))
            );
            assert_eq!(prepared.plan.mode(), &badges::readme::Mode::StoredText);
            assert_eq!(prepared.original_repository.owner, "team");
            assert_eq!(prepared.original_repository.repository, "repo");
            fixture.assert_empty();
        }
    }

    #[test]
    fn invalid_metadata_precedes_origin_and_uses_shared_local_failure() {
        let mut fixture = Fixture::new();
        fixture.metadata.name = "UPPERCASE".into();
        let calls = Cell::new(0);
        let error = inspect_prospective_with(
            &fixture.init,
            &fixture.metadata,
            LayerManifestFormat::Yaml,
            |_| {
                calls.set(calls.get() + 1);
                Ok(origin("team", "repo"))
            },
        )
        .unwrap_err();
        assert!(matches!(
            error,
            InspectionFailure::Preflight(PreflightError::Refused(PreflightRefusal::Local(
                install::PrepareError::Init(_)
            )))
        ));
        assert_eq!(calls.get(), 0);
        fixture.assert_empty();
    }

    #[test]
    fn origin_supplier_receives_only_prepared_directory_and_failures_are_retained() {
        let fixture = Fixture::new();
        for cancelled in [false, true] {
            let error = inspect_prospective_with(
                &fixture.init,
                &fixture.metadata,
                LayerManifestFormat::Json,
                |directory| {
                    assert_eq!(directory, fixture.root());
                    Err(if cancelled {
                        badge_repository::CancellableOriginError::Cancelled
                    } else {
                        badge_repository::CancellableOriginError::Origin(
                            badge_repository::Error::Ineligible(
                                badge_repository::Ineligible::MissingOrigin,
                            ),
                        )
                    })
                },
            )
            .unwrap_err();
            assert!(if cancelled {
                matches!(
                    error,
                    InspectionFailure::Origin(badge_repository::CancellableOriginError::Cancelled)
                )
            } else {
                matches!(
                    error,
                    InspectionFailure::Origin(badge_repository::CancellableOriginError::Origin(
                        badge_repository::Error::Ineligible(
                            badge_repository::Ineligible::MissingOrigin
                        )
                    ))
                )
            });
        }
        fixture.assert_empty();
    }

    #[test]
    fn origin_ownership_failure_keeps_its_typed_cause() {
        let fixture = Fixture::new();
        let error = inspect_prospective_with(
            &fixture.init,
            &fixture.metadata,
            LayerManifestFormat::Yaml,
            |_| {
                Err(badge_repository::CancellableOriginError::Inspection {
                    query: crate::badge_root::Query::Root,
                    source: crate::badge_root::CancellableInspectionError::Ownership(
                        crate::badge_interrupt::InterruptSetupFailure::Busy,
                    ),
                })
            },
        )
        .unwrap_err();
        assert!(matches!(
            error,
            InspectionFailure::Origin(badge_repository::CancellableOriginError::Inspection {
                query: crate::badge_root::Query::Root,
                source: crate::badge_root::CancellableInspectionError::Ownership(
                    crate::badge_interrupt::InterruptSetupFailure::Busy
                )
            })
        ));
        fixture.assert_empty();
    }

    #[test]
    fn completion_without_filesystem_access_preserves_original_identity() {
        let fixture = Fixture::new();
        let local = fixture.local(LayerManifestFormat::Yaml);
        assert_eq!(local.origin().owner(), "team");
        // Removing the empty root after inspection demonstrates that completion
        // does not re-inspect a root, load a layer manifest, or prepare files.
        fs::remove_dir(fixture.root()).unwrap();
        let context = local
            .complete_metadata(known("TEAM", "REPO", false, None))
            .unwrap();
        assert_eq!(context.local.original_repository.owner, "team");
        assert_eq!(context.local.original_repository.repository, "repo");
        // The shared origin parser canonicalises GitHub identity; metadata
        // retains that expected identity while preserving the response's name.
        assert_eq!(context.metadata.owner(), "team");
        assert_eq!(context.metadata.repository(), "repo");
        assert_eq!(context.metadata.display_name(), "REPO");
        assert!(!fixture.root().exists());
    }

    #[test]
    fn unknown_expiry_cancellation_and_mismatch_keep_explicit_metadata_policy() {
        let fixture = Fixture::new();
        let unknown = fixture
            .local(LayerManifestFormat::Jsonc)
            .complete_metadata(badge_provider::MetadataOutcome::Unknown(
                badge_provider::Unknown::HttpStatus(404),
            ))
            .unwrap_err();
        assert!(matches!(
            unknown,
            PreflightError::Refused(PreflightRefusal::MetadataUnknown(
                badge_provider::Unknown::HttpStatus(404)
            ))
        ));
        assert!(matches!(
            fixture
                .local(LayerManifestFormat::Jsonc)
                .complete_metadata(badge_provider::MetadataOutcome::Expired),
            Err(PreflightError::Refused(PreflightRefusal::MetadataExpired))
        ));
        assert!(matches!(
            fixture
                .local(LayerManifestFormat::Jsonc)
                .complete_metadata(badge_provider::MetadataOutcome::Cancelled),
            Err(PreflightError::Cancelled)
        ));
        for format in LayerManifestFormat::ALL {
            assert!(matches!(
                fixture
                    .local(format)
                    .complete_metadata(known("other-team", "repo", false, None)),
                Err(PreflightError::Refused(PreflightRefusal::Delivery(
                    DeliveryError::IdentityMismatch
                )))
            ));
        }
        fixture.assert_empty();
    }

    #[test]
    fn delivery_and_disclosure_follow_actual_format_and_positive_visibility() {
        for format in LayerManifestFormat::ALL {
            for public in [false, true] {
                let fixture = Fixture::new();
                let context = fixture.context(format, public, Some("release/next"));
                let release = release();
                let prepared = ready(prepare_prospective(
                    ProspectiveRequest { release: &release },
                    context.automatic_choices(),
                ));
                let disclosure = prepared.disclosure();
                assert_eq!(disclosure.repository.owner, "team");
                assert_eq!(disclosure.repository.repository, "repo");
                assert_eq!(
                    disclosure.repository.metadata_sources,
                    vec![badge_provider::Source::GitHubCli]
                );
                let stored = !public || format == LayerManifestFormat::Jsonc;
                assert_eq!(disclosure.files.caller_path.is_some(), stored);
                match &disclosure.delivery {
                    DeliveryDisclosure::Dynamic { reference, .. } => {
                        assert!(!stored);
                        assert!(matches!(
                            reference,
                            super::super::PublicReference::ObservedDefaultBranch(name)
                                if name == "release/next"
                        ));
                    }
                    DeliveryDisclosure::StoredText { reason } => {
                        assert!(stored);
                        assert_eq!(
                            *reason,
                            if public {
                                install::StoredTextReason::PublicJsonc
                            } else {
                                install::StoredTextReason::NonPublic
                            }
                        );
                    }
                }
                fixture.assert_empty();
            }
        }
    }

    #[test]
    fn fallback_needs_its_own_context_bound_grant_and_does_not_grant_manual() {
        let fixture = Fixture::new();
        fs::write(fixture.root().join("README.md"), "> Introduction.\n").unwrap();
        let context = fixture.context(LayerManifestFormat::Yaml, true, None);
        let release = release();
        for choice in [
            ExplicitReadmeChoice::AutomaticOnly,
            ExplicitReadmeChoice::ManualHandoff,
            ExplicitReadmeChoice::TryAddingAnyway,
        ] {
            assert!(matches!(
                prepare_prospective(
                    ProspectiveRequest { release: &release },
                    context.automatic_choices().with_readme_choice(choice),
                ),
                Ok(ProspectivePreparation::NeedsPublicFallback { .. })
            ));
        }
        let fallback = || {
            context.automatic_choices().with_public_fallback_authority(
                ExplicitPublicFallbackAuthority::GrantedForUnavailableDefaultRef,
            )
        };
        assert!(matches!(
            prepare_prospective(ProspectiveRequest { release: &release }, fallback()),
            Ok(ProspectivePreparation::NeedsReadmeDecision { .. })
        ));
        let prepared = ready(prepare_prospective(
            ProspectiveRequest { release: &release },
            fallback().with_readme_choice(ExplicitReadmeChoice::ManualHandoff),
        ));
        assert!(prepared.disclosure().files.manual.is_some());
        assert!(matches!(
            prepared.disclosure().delivery,
            DeliveryDisclosure::StoredText {
                reason: install::StoredTextReason::ExplicitlyAuthorisedPublicFallback
            }
        ));
        let other = fixture.context(LayerManifestFormat::Yaml, true, None);
        assert_eq!(
            other.automatic_choices().public_fallback,
            ExplicitPublicFallbackAuthority::NotGranted
        );
        assert!(!fixture.root().join(".github").exists());
        assert!(!fixture.root().join("layer.yaml").exists());
        assert_eq!(
            fs::read(fixture.root().join("README.md")).unwrap(),
            b"> Introduction.\n"
        );
    }

    #[test]
    fn manual_and_try_remain_separate_and_try_failure_does_not_escalate() {
        let fixture = Fixture::new();
        let readme = fixture.root().join("README.md");
        fs::write(&readme, "> Introduction.\n").unwrap();
        let context = fixture.context(LayerManifestFormat::Yaml, false, None);
        let release = release();
        for (choice, manual, best_effort) in [
            (ExplicitReadmeChoice::ManualHandoff, true, false),
            (ExplicitReadmeChoice::TryAddingAnyway, false, true),
        ] {
            let prepared = ready(prepare_prospective(
                ProspectiveRequest { release: &release },
                context.automatic_choices().with_readme_choice(choice),
            ));
            assert_eq!(prepared.disclosure().files.manual.is_some(), manual);
            assert_eq!(
                prepared.disclosure().files.best_effort.is_some(),
                best_effort
            );
        }
        fs::write(&readme, "<span>No projection</span>\n").unwrap();
        let result = prepare_prospective(
            ProspectiveRequest { release: &release },
            context
                .automatic_choices()
                .with_readme_choice(ExplicitReadmeChoice::TryAddingAnyway),
        )
        .unwrap();
        let ProspectivePreparation::NeedsReadmeDecision { handoff } = result else {
            panic!("Try must not imply manual authority");
        };
        assert!(handoff.try_offer().is_none());
        assert!(!fixture.root().join(".github").exists());
        assert_eq!(fs::read(&readme).unwrap(), b"<span>No projection</span>\n");
    }

    #[test]
    fn owned_plan_outlives_inputs_without_retargeting_directory_format_or_configuration() {
        fn assert_owned<T: 'static>(_: &T) {}

        for format in LayerManifestFormat::ALL {
            let fixture = Fixture::new();
            let expected_root = fixture.root().to_owned();
            let original_metadata = fixture.metadata.clone();
            let (prepared, mut metadata, init) = {
                let context = fixture.context(format, false, None);
                let release = release();
                let prepared = ready(prepare_prospective(
                    ProspectiveRequest { release: &release },
                    context.automatic_choices(),
                ));
                // End all context, input and release borrows before moving inputs.
                drop(context);
                (prepared, fixture.metadata, fixture.init)
            };
            assert_owned(&prepared);
            let original_bytes =
                layer_manifest::encode_metadata(&original_metadata, format).unwrap();
            metadata.name = "different-layer".into();
            metadata.author = None;
            metadata.description = Some("different description".into());
            let expected = layer_manifest::init_document(&original_metadata).unwrap();
            assert_ne!(expected, layer_manifest::init_document(&metadata).unwrap());
            assert_ne!(
                original_bytes,
                layer_manifest::encode_metadata(&metadata, format).unwrap()
            );
            assert_eq!(
                prepared.plan.declaration(),
                expected["hydragen"].as_str().unwrap()
            );
            assert_eq!(prepared.disclosure().format, format);
            assert_eq!(
                prepared.disclosure().files.readme_paths,
                vec![expected_root.join("README.md")]
            );
            assert_eq!(init.directory(), expected_root);
            // The owned library plan, not these now mutable caller inputs, carries
            // the encoded expectation for a separately reviewed execution phase.
            assert_eq!(fs::read_dir(init.directory()).unwrap().count(), 0);
        }
    }

    #[test]
    fn two_roots_keep_their_disclosures_and_choice_contexts_separate() {
        let first = Fixture::new();
        let second = Fixture::new();
        let first_context = first.context(LayerManifestFormat::Toml, false, None);
        let second_context = second.context(LayerManifestFormat::Json, false, None);
        let release = release();
        for (context, root, format) in [
            (&first_context, first.root(), LayerManifestFormat::Toml),
            (&second_context, second.root(), LayerManifestFormat::Json),
        ] {
            let choices = context.automatic_choices();
            assert_eq!(choices.readme, ExplicitReadmeChoice::AutomaticOnly);
            let prepared = ready(prepare_prospective(
                ProspectiveRequest { release: &release },
                choices,
            ));
            assert_eq!(prepared.disclosure().format, format);
            assert_eq!(
                prepared.disclosure().files.readme_paths,
                vec![root.join("README.md")]
            );
        }
        first.assert_empty();
        second.assert_empty();
    }

    #[test]
    fn local_preflight_failure_is_typed_and_does_not_create_a_layer_or_workflow() {
        let fixture = Fixture::new();
        fs::create_dir(fixture.root().join("README.md")).unwrap();
        let context = fixture.context(LayerManifestFormat::Yaml, false, None);
        let release = release();
        assert!(matches!(
            prepare_prospective(
                ProspectiveRequest { release: &release },
                context.automatic_choices()
            ),
            Err(PreflightError::Refused(PreflightRefusal::Local(_)))
        ));
        assert!(!fixture.root().join("layer.yaml").exists());
        assert!(!fixture.root().join(".github").exists());
        assert!(fixture.root().join("README.md").is_dir());
    }

    #[test]
    fn shared_classifier_preserves_schema_setup_failure_as_fatal() {
        let source = layer_manifest::schema::Error::Setup {
            message: "fixture setup failure".into(),
            detail: None,
        };
        assert!(matches!(
            local_failure(install::PrepareError::Init(hydragen::InitError::Schema(
                source
            ))),
            PreflightError::Fatal(super::super::PreflightFatal::Schema(_))
        ));
    }
}
