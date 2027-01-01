use std::{
    fs,
    path::{Path, PathBuf},
};

use hydragen::{
    LayerManifestFormat as Format,
    badges::{
        self, PublicSourceUrl, Style,
        files::{Failure, MAX_SOURCE_BYTES, Resource, StaleReason, UnsafePath},
        readme,
        service::{self, Error, RefreshOutcome, SourceKind},
    },
    layer_manifest::{self, LayerManifestError, MetadataError, schema},
};
use serde_json::{Value, json};

const DECLARATION: &str = "=999999999999999999999999999999999.0.0";

fn fixture() -> (tempfile::TempDir, PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    (directory, root)
}

fn source_for(format: Format, document: &Value) -> String {
    match format {
        Format::Yaml | Format::Yml => serde_saphyr::to_string(document).unwrap(),
        Format::Toml => toml::to_string(document).unwrap(),
        Format::Json => serde_json::to_string_pretty(document).unwrap(),
        Format::Jsonc => format!("/* retained source */\r\n{document}\r\n"),
    }
}

fn write_layer(root: &Path, format: Format) -> Vec<u8> {
    let document = json!({
        "name": "example",
        "hydragen": DECLARATION,
        // Reporting must not resolve dependencies or ask questions.
        "dependencies": ["./does-not-exist"],
        "questions": {"required": {"type": "string", "prompt": "Never ask"}},
        "extra": {"prompt": "literal", "choices": ["literal"]}
    });
    let source = source_for(format, &document).into_bytes();
    fs::write(root.join(format.filename()), &source).unwrap();
    source
}

fn badge(declaration: &str, style: Style) -> String {
    format!(
        "[![Declared Hydragen support]({})]({})",
        badges::stored_text(declaration, style).unwrap().as_str(),
        badges::DESTINATION,
    )
}

fn entries(root: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<_> = fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    entries.sort();
    entries
}

#[test]
fn all_five_formats_refresh_and_check_without_running_version_eligibility() {
    for format in Format::ALL {
        let (_directory, root) = fixture();
        let original = write_layer(&root, format);
        let path = root.join("README.md");
        fs::write(&path, badge("=1.0.0", Style::Flat)).unwrap();
        let prepared = service::prepare(&root);
        assert_eq!(
            prepared
                .layer_manifest_discovery
                .as_ref()
                .unwrap()
                .selected()
                .unwrap()
                .format,
            format
        );
        let prepared = prepared.result.unwrap();
        assert_eq!(prepared.report().compatibility, DECLARATION);
        assert_eq!(
            prepared.report().document["questions"]["required"]["prompt"],
            "Never ask"
        );
        assert!(matches!(
            prepared.refresh().unwrap(),
            RefreshOutcome::Updated(_)
        ));
        let checked = service::check(&root).result.unwrap();
        assert_eq!(checked.layer_name, "example");
        assert_eq!(checked.readme_path, path);
        assert_eq!(checked.declaration, DECLARATION);
        assert_eq!(fs::read(root.join(format.filename())).unwrap(), original);
        assert_eq!(entries(&root).len(), 2);
    }
}

#[test]
fn stale_check_is_typed_and_read_only_with_discovery_retained() {
    let (_directory, root) = fixture();
    let layer = write_layer(&root, Format::Jsonc);
    fs::write(
        root.join("layer.json"),
        source_for(
            Format::Json,
            &json!({
                "name": "example", "hydragen": DECLARATION
            }),
        ),
    )
    .unwrap();
    let source = badge("=1.0.0", Style::Plastic);
    fs::write(root.join("README.md"), &source).unwrap();
    let before = entries(&root);
    let outcome = service::check(&root);
    assert!(outcome.layer_manifest_discovery.unwrap().has_duplicates());
    assert!(matches!(outcome.result, Err(Error::Readme {
        source: readme::Error::Mismatch { expected, actual }, ..
    }) if expected == DECLARATION && actual == "=1.0.0"));
    assert_eq!(fs::read(root.join("README.md")).unwrap(), source.as_bytes());
    assert_eq!(fs::read(root.join("layer.jsonc")).unwrap(), layer);
    assert_eq!(entries(&root), before);
}

#[test]
fn refresh_preserves_crlf_unicode_html_presentation_and_permissions_only_message_changes() {
    let (_directory, root) = fixture();
    write_layer(&root, Format::Yaml);
    let path = root.join("README.markdown");
    let url = badges::stored_text("=1.0.0", Style::Social).unwrap();
    let image = url.as_str().replace('&', "&amp;");
    let original = format!(
        "# Prøject\r\n\r\n<p align=\"center\"><a href=\"{}\"><img alt=\"Support\" src=\"{image}\"></a><br></p>\r\nUnrelated λ.\r\n",
        badges::DESTINATION
    );
    fs::write(&path, &original).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
    }
    let permissions = fs::metadata(&path).unwrap().permissions();
    let expected_message = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("message", DECLARATION)
        .finish();
    let expected = original.replace("message=%3D1.0.0", &expected_message);
    assert!(matches!(
        service::refresh(&root).result.unwrap(),
        RefreshOutcome::Updated(_)
    ));
    assert_eq!(fs::read(&path).unwrap(), expected.as_bytes());
    assert_eq!(fs::metadata(&path).unwrap().permissions(), permissions);
    service::check(&root).result.unwrap();
}

#[test]
fn already_current_refresh_is_a_real_no_op_without_staging_or_replacement() {
    let (_directory, root) = fixture();
    write_layer(&root, Format::Yaml);
    let path = root.join("README.md");
    let source = format!("{}\r\n", badge(DECLARATION, Style::ForTheBadge));
    fs::write(&path, &source).unwrap();
    let before = fs::metadata(&path).unwrap();
    let names = entries(&root);
    assert!(matches!(
        service::refresh(&root).result.unwrap(),
        RefreshOutcome::Current(_)
    ));
    let after = fs::metadata(&path).unwrap();
    assert_eq!(before.modified().unwrap(), after.modified().unwrap());
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert_eq!(before.ino(), after.ino());
    }
    assert_eq!(entries(&root), names);
    assert_eq!(fs::read(path).unwrap(), source.as_bytes());
}

#[test]
fn no_readme_or_only_examples_is_missing_not_an_insertion_request() {
    let (_directory, root) = fixture();
    write_layer(&root, Format::Yaml);
    assert!(
        matches!(service::refresh(&root).result, Err(Error::MissingBadge { readmes }) if readmes.is_empty())
    );
    assert!(!root.join("README.md").exists());
    let source = format!(
        "```md\n{}\n```\n<!-- {} -->\n",
        badge(DECLARATION, Style::Flat),
        badge(DECLARATION, Style::Flat)
    );
    fs::write(root.join("README.md"), &source).unwrap();
    assert!(
        matches!(service::check(&root).result, Err(Error::MissingBadge { readmes }) if readmes.len() == 1)
    );
    assert_eq!(fs::read_to_string(root.join("README.md")).unwrap(), source);
}

#[test]
fn multiple_real_occurrences_in_one_file_are_ambiguous() {
    let (_directory, root) = fixture();
    write_layer(&root, Format::Yaml);
    let source = format!(
        "{}\n{}\n",
        badge(DECLARATION, Style::Flat),
        badge("=1.0.0", Style::Social)
    );
    fs::write(root.join("README.md"), &source).unwrap();
    assert!(
        matches!(service::refresh(&root).result, Err(Error::AmbiguousBadges { targets }) if targets.len() == 2 && targets[0].path == targets[1].path)
    );
    assert_eq!(fs::read_to_string(root.join("README.md")).unwrap(), source);
}

#[test]
fn multiple_files_cannot_hide_badges_behind_display_precedence() {
    let (_directory, root) = fixture();
    write_layer(&root, Format::Yaml);
    fs::create_dir(root.join(".github")).unwrap();
    fs::create_dir(root.join("docs")).unwrap();
    for path in [".github/README.md", "README.markdown", "docs/readme.MDWN"] {
        fs::write(root.join(path), badge(DECLARATION, Style::Flat)).unwrap();
    }
    let Err(Error::AmbiguousBadges { targets }) = service::check(&root).result else {
        panic!("must reject all three real targets");
    };
    assert_eq!(targets.len(), 3);
    assert_eq!(targets[0].path, root.join(".github/README.md"));
    assert_eq!(targets[2].path, root.join("docs/readme.MDWN"));
}

#[test]
fn one_target_is_selected_across_all_locations_and_other_readmes_remain_untouched() {
    for location in [".github/readme.MKDN", "README.mdown", "docs/ReadMe.mkd"] {
        let (_directory, root) = fixture();
        write_layer(&root, Format::Yaml);
        fs::create_dir(root.join(".github")).unwrap();
        fs::create_dir(root.join("docs")).unwrap();
        for path in [".github/readme.MKDN", "README.mdown", "docs/ReadMe.mkd"] {
            let source = if path == location {
                badge("=1.0.0", Style::FlatSquare)
            } else {
                "# No badge\r\n".into()
            };
            fs::write(root.join(path), source).unwrap();
        }
        let RefreshOutcome::Updated(checked) = service::refresh(&root).result.unwrap() else {
            panic!("expected updated target");
        };
        assert_eq!(checked.readme_path, root.join(location));
        for path in [".github/readme.MKDN", "README.mdown", "docs/ReadMe.mkd"] {
            if path != location {
                assert_eq!(fs::read(root.join(path)).unwrap(), b"# No badge\r\n");
            }
        }
    }
}

#[test]
fn unsupported_occupied_readmes_prevent_a_false_unique_success_or_creation() {
    for location in [
        "README",
        "readme.txt",
        ".github/README.rst",
        "docs/README.html",
    ] {
        let (_directory, root) = fixture();
        write_layer(&root, Format::Yaml);
        fs::create_dir(root.join(".github")).unwrap();
        fs::create_dir(root.join("docs")).unwrap();
        fs::write(root.join(location), badge(DECLARATION, Style::Flat)).unwrap();
        fs::write(root.join("README.md"), badge(DECLARATION, Style::Flat)).unwrap();
        let names = entries(&root);
        assert!(
            matches!(service::refresh(&root).result, Err(Error::UnsupportedReadmes { paths }) if paths == [root.join(location)])
        );
        assert_eq!(entries(&root), names);
    }
}

#[test]
fn dynamic_mode_is_not_replaced_or_checked_as_stored_text() {
    let (_directory, root) = fixture();
    write_layer(&root, Format::Yaml);
    let source_url = PublicSourceUrl::parse_shape(
        "https://raw.githubusercontent.com/example/project/main/layer.yaml",
    )
    .unwrap();
    let image = badges::public_dynamic(Format::Yaml, &source_url, Style::Plastic).unwrap();
    let source = format!("[![Support]({})]({})", image.as_str(), badges::DESTINATION);
    fs::write(root.join("README.md"), &source).unwrap();
    for outcome in [
        service::check(&root).result.map(|_| ()),
        service::refresh(&root).result.map(|_| ()),
    ] {
        assert!(matches!(
            outcome,
            Err(Error::Readme {
                source: readme::Error::DynamicOnly,
                ..
            })
        ));
    }
    assert_eq!(fs::read_to_string(root.join("README.md")).unwrap(), source);
}

#[test]
fn selected_invalid_layer_manifest_never_falls_back_and_retains_duplicate_discovery() {
    let (_directory, root) = fixture();
    write_layer(&root, Format::Json);
    fs::write(root.join("layer.yaml"), "name: [\n").unwrap();
    fs::write(root.join("README.md"), badge(DECLARATION, Style::Flat)).unwrap();
    let outcome = service::refresh(&root);
    let discovery = outcome.layer_manifest_discovery.unwrap();
    assert!(discovery.has_duplicates());
    assert_eq!(discovery.selected().unwrap().format, Format::Yaml);
    assert!(matches!(
        outcome.result,
        Err(Error::LayerManifest(LayerManifestError::Decode {
            format: Format::Yaml,
            ..
        }))
    ));
}

#[test]
fn selected_nonregular_layer_manifest_refuses_with_duplicate_observation() {
    let (_directory, root) = fixture();
    write_layer(&root, Format::Json);
    fs::create_dir(root.join("layer.yaml")).unwrap();
    let outcome = service::check(&root);
    assert!(outcome.layer_manifest_discovery.unwrap().has_duplicates());
    assert!(matches!(
        outcome.result,
        Err(Error::File {
            kind: SourceKind::LayerManifest,
            source: badges::files::Error {
                failure: Failure::Unsafe(UnsafePath::NotRegularFile),
                ..
            },
        })
    ));
}

#[test]
fn readme_discovery_limits_propagate_as_typed_file_refusals() {
    let (_directory, root) = fixture();
    write_layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), badge(DECLARATION, Style::Flat)).unwrap();
    for index in 0..badges::files::MAX_READMES {
        fs::write(
            root.join(format!("README.unrecognised-{index}")),
            "occupied",
        )
        .unwrap();
    }
    assert!(matches!(
        service::check(&root).result,
        Err(Error::File {
            kind: SourceKind::Readme,
            source: badges::files::Error {
                failure: Failure::Limit {
                    resource: Resource::ReadmeCandidates,
                    ..
                },
                ..
            },
        })
    ));
}

#[test]
fn missing_root_layer_manifest_does_not_search_ancestors() {
    let (_directory, root) = fixture();
    write_layer(&root, Format::Yaml);
    let child = root.join("child");
    fs::create_dir(&child).unwrap();
    fs::write(child.join("README.md"), badge(DECLARATION, Style::Flat)).unwrap();
    let outcome = service::check(&child);
    assert!(
        outcome
            .layer_manifest_discovery
            .unwrap()
            .candidates
            .is_empty()
    );
    assert!(
        matches!(outcome.result, Err(Error::LayerManifest(LayerManifestError::Missing { directory })) if directory == child)
    );
}

#[test]
fn complete_content_and_question_failures_remain_shared_typed_failures() {
    for document in [
        json!({"name": "example", "hydragen": DECLARATION, "author": {"name": "Team", "email": "invalid"}}),
        json!({"name": "example", "hydragen": DECLARATION, "dependencies": ["bare-name"]}),
        json!({"name": "example", "hydragen": DECLARATION, "questions": {"broken": {"type": "not-a-json-schema-type"}}}),
        json!({"name": "example", "hydragen": DECLARATION, "questions": {"external": {"$ref": "https://unretrieved.invalid/schema"}}}),
        json!({"name": "example", "hydragen": ">=2.0.0 <1.0.0"}),
    ] {
        let (_directory, root) = fixture();
        fs::write(root.join("layer.json"), document.to_string()).unwrap();
        let source = badge(DECLARATION, Style::Flat);
        fs::write(root.join("README.md"), &source).unwrap();
        assert!(matches!(
            service::refresh(&root).result,
            Err(Error::LayerManifest(LayerManifestError::Metadata { .. }))
        ));
        assert_eq!(fs::read_to_string(root.join("README.md")).unwrap(), source);
    }
}

#[test]
fn question_schema_failure_is_not_flattened_to_a_decode_or_file_error() {
    let (_directory, root) = fixture();
    fs::write(
        root.join("layer.json"),
        json!({
            "name": "example", "hydragen": DECLARATION,
            "questions": {"broken": {"type": "not-a-json-schema-type"}}
        })
        .to_string(),
    )
    .unwrap();
    let Err(Error::LayerManifest(LayerManifestError::Metadata {
        source: MetadataError::Schema(schema::Error::Content(violation)),
        ..
    })) = service::prepare(&root).result
    else {
        panic!("expected an attributed source-question content failure");
    };
    assert!(matches!(
        violation.kind,
        schema::ViolationKind::QuestionDefinition(_)
    ));
}

#[test]
fn layer_manifest_and_all_supported_readmes_are_byte_bounded_before_utf8() {
    for kind in [SourceKind::LayerManifest, SourceKind::Readme] {
        let (_directory, root) = fixture();
        write_layer(&root, Format::Yaml);
        fs::write(root.join("README.md"), badge(DECLARATION, Style::Flat)).unwrap();
        let path = match kind {
            SourceKind::LayerManifest => root.join("layer.yaml"),
            SourceKind::Readme => {
                fs::create_dir(root.join("docs")).unwrap();
                root.join("docs/README.md")
            }
        };
        // Not UTF-8, but the byte limit must win before a conversion is attempted.
        fs::write(&path, vec![0xff; MAX_SOURCE_BYTES + 1]).unwrap();
        assert!(
            matches!(service::check(&root).result, Err(Error::File { kind: actual,
            source: badges::files::Error { failure: Failure::Limit { resource: Resource::SourceBytes, .. }, .. }
        }) if actual == kind)
        );
    }
}

#[test]
fn invalid_utf8_is_typed_for_each_source_kind() {
    for kind in [SourceKind::LayerManifest, SourceKind::Readme] {
        let (_directory, root) = fixture();
        write_layer(&root, Format::Yaml);
        fs::write(root.join("README.md"), badge(DECLARATION, Style::Flat)).unwrap();
        let path = root.join(if kind == SourceKind::LayerManifest {
            "layer.yaml"
        } else {
            "README.md"
        });
        fs::write(&path, [0xff]).unwrap();
        assert!(
            matches!(service::check(&root).result, Err(Error::Utf8 { kind: actual, path: actual_path, .. }) if actual == kind && actual_path == path)
        );
    }
}

#[test]
fn manifest_change_after_preparation_refuses_refresh_before_readme_execution() {
    let (_directory, root) = fixture();
    write_layer(&root, Format::Yaml);
    let original = badge("=1.0.0", Style::Flat);
    fs::write(root.join("README.md"), &original).unwrap();
    let prepared = service::prepare(&root).result.unwrap();
    fs::write(
        root.join("layer.yaml"),
        "name: example\nhydragen: '=2.0.0'\n",
    )
    .unwrap();
    assert!(matches!(
        prepared.refresh(),
        Err(Error::SourceChanged {
            kind: SourceKind::LayerManifest,
            reason: StaleReason::Bytes,
            ..
        })
    ));
    assert_eq!(
        fs::read_to_string(root.join("README.md")).unwrap(),
        original
    );
    assert_eq!(entries(&root).len(), 2);
}

fn newly_governing_layer_manifest_refuses_prepared_operations(kind: &str) {
    // Exercise both a previously matching badge and a stale badge that refresh
    // would otherwise rewrite using the cached declaration.
    for badge_declaration in ["=1.0.0", "=0.9.0"] {
        let (_directory, root) = fixture();
        let (_outside_directory, outside) = fixture();
        let original_layer = b"{\"name\":\"example\",\"hydragen\":\"=1.0.0\"}\r\n";
        fs::write(root.join("layer.json"), original_layer).unwrap();
        let original_readme = format!("{}\r\n", badge(badge_declaration, Style::Flat));
        fs::write(root.join("README.md"), &original_readme).unwrap();
        let for_check = service::prepare(&root);
        let for_refresh = service::prepare(&root);
        let prepared_check = for_check.result.unwrap();
        let prepared_refresh = for_refresh.result.unwrap();
        let original_discovery = for_check.layer_manifest_discovery.as_ref().unwrap();
        assert_eq!(
            original_discovery.selected().unwrap().path,
            root.join("layer.json")
        );
        let higher_priority = root.join("layer.yaml");
        let new_layer = match kind {
            "valid" => Some(b"name: example\nhydragen: '=2.0.0'\n".as_slice()),
            "invalid" => Some(b"name: [\n".as_slice()),
            "directory" | "symlink" => None,
            _ => panic!("unknown fixture kind"),
        };
        let outside_layer = outside.join("layer.yaml");
        fs::write(&outside_layer, b"name: outside\nhydragen: '=2.0.0'\n").unwrap();
        if let Some(source) = new_layer {
            fs::write(&higher_priority, source).unwrap();
        } else if kind == "directory" {
            fs::create_dir(&higher_priority).unwrap();
            fs::write(higher_priority.join("user-work"), b"preserve").unwrap();
        } else {
            #[cfg(unix)]
            std::os::unix::fs::symlink(&outside_layer, &higher_priority).unwrap();
            #[cfg(not(unix))]
            panic!("the symlink fixture must only be invoked on Unix");
        }
        let before_entries = entries(&root);
        let check_error = prepared_check.check().unwrap_err();
        let refresh_error = prepared_refresh.refresh().unwrap_err();
        for error in [check_error, refresh_error] {
            let Error::LayerManifestRecheck { expected, observed } = error else {
                panic!("must refuse selection changes before reading or decoding the new source");
            };
            assert_eq!(&expected, original_discovery);
            let observed = observed.unwrap();
            assert_eq!(observed.selected().unwrap().path, higher_priority);
            assert_eq!(observed.selected().unwrap().format, Format::Yaml);
            assert_eq!(observed.candidates.len(), 2);
            assert_eq!(observed.candidates[1].path, root.join("layer.json"));
            assert!(observed.has_duplicates());
        }
        // The outer preparation observations must not be replaced by rediscovery.
        assert_eq!(
            for_refresh.layer_manifest_discovery.as_ref(),
            for_check.layer_manifest_discovery.as_ref()
        );
        assert_eq!(original_discovery.candidates.len(), 1);
        assert_eq!(fs::read(root.join("layer.json")).unwrap(), original_layer);
        assert_eq!(
            fs::read(root.join("README.md")).unwrap(),
            original_readme.as_bytes()
        );
        assert_eq!(entries(&root), before_entries);
        if let Some(source) = new_layer {
            assert_eq!(fs::read(&higher_priority).unwrap(), source);
        } else if kind == "directory" {
            assert_eq!(
                entries(&higher_priority),
                [higher_priority.join("user-work")]
            );
            assert_eq!(
                fs::read(higher_priority.join("user-work")).unwrap(),
                b"preserve"
            );
        } else {
            assert!(
                fs::symlink_metadata(&higher_priority)
                    .unwrap()
                    .file_type()
                    .is_symlink()
            );
            assert_eq!(fs::read_link(&higher_priority).unwrap(), outside_layer);
        }
        assert_eq!(
            fs::read(&outside_layer).unwrap(),
            b"name: outside\nhydragen: '=2.0.0'\n"
        );
        assert_eq!(
            layer_manifest::discover(&root)
                .unwrap()
                .selected()
                .unwrap()
                .path,
            higher_priority
        );
    }
}

#[test]
fn new_valid_higher_priority_layer_manifest_refuses_prepared_check_and_refresh() {
    newly_governing_layer_manifest_refuses_prepared_operations("valid");
}

#[test]
fn new_invalid_higher_priority_layer_manifest_refuses_prepared_check_and_refresh() {
    newly_governing_layer_manifest_refuses_prepared_operations("invalid");
}

#[test]
fn new_directory_at_higher_priority_layer_manifest_refuses_prepared_check_and_refresh() {
    newly_governing_layer_manifest_refuses_prepared_operations("directory");
}

#[cfg(unix)]
#[test]
fn new_symlink_at_higher_priority_layer_manifest_refuses_prepared_check_and_refresh() {
    newly_governing_layer_manifest_refuses_prepared_operations("symlink");
}

#[test]
fn lower_priority_addition_does_not_refuse_unchanged_governing_selection() {
    for badge_declaration in [DECLARATION, "=1.0.0"] {
        let (_directory, root) = fixture();
        let original_layer = write_layer(&root, Format::Yaml);
        let original_readme = badge(badge_declaration, Style::Flat);
        fs::write(root.join("README.md"), &original_readme).unwrap();
        let for_check = service::prepare(&root);
        let for_refresh = service::prepare(&root);
        // This newly occupied file is not selected and must not be decoded.
        fs::write(root.join("layer.json"), b"invalid lower-priority content").unwrap();
        let check_result = for_check.result.unwrap().check();
        if badge_declaration == DECLARATION {
            assert_eq!(check_result.unwrap().declaration, DECLARATION);
        } else {
            assert!(matches!(
                check_result,
                Err(Error::Readme {
                    source: readme::Error::Mismatch { .. },
                    ..
                })
            ));
        }
        let refreshed = for_refresh.result.unwrap().refresh().unwrap();
        if badge_declaration == DECLARATION {
            assert!(matches!(refreshed, RefreshOutcome::Current(_)));
            assert_eq!(
                fs::read(root.join("README.md")).unwrap(),
                original_readme.as_bytes()
            );
        } else {
            assert!(matches!(refreshed, RefreshOutcome::Updated(_)));
            readme::check_stored(
                &fs::read_to_string(root.join("README.md")).unwrap(),
                DECLARATION,
            )
            .unwrap();
        }
        assert_eq!(fs::read(root.join("layer.yaml")).unwrap(), original_layer);
        assert_eq!(
            fs::read(root.join("layer.json")).unwrap(),
            b"invalid lower-priority content"
        );
        assert_eq!(entries(&root).len(), 3);
    }
}

#[test]
fn removed_governing_layer_manifest_refuses_instead_of_falling_back() {
    for keep_lower_priority in [false, true] {
        let (_directory, root) = fixture();
        write_layer(&root, Format::Yaml);
        if keep_lower_priority {
            write_layer(&root, Format::Json);
        }
        let original_readme = badge(DECLARATION, Style::Flat);
        fs::write(root.join("README.md"), &original_readme).unwrap();
        let for_check = service::prepare(&root).result.unwrap();
        let for_refresh = service::prepare(&root).result.unwrap();
        fs::remove_file(root.join("layer.yaml")).unwrap();
        let before = entries(&root);
        for error in [
            for_check.check().unwrap_err(),
            for_refresh.refresh().unwrap_err(),
        ] {
            let Error::LayerManifestRecheck { expected, observed } = error else {
                panic!("the disappeared governing source must require fresh preparation");
            };
            assert_eq!(expected.selected().unwrap().format, Format::Yaml);
            let observed = observed.unwrap();
            assert_eq!(
                observed.selected().map(|candidate| candidate.format),
                keep_lower_priority.then_some(Format::Json)
            );
        }
        assert_eq!(entries(&root), before);
        assert_eq!(
            fs::read(root.join("README.md")).unwrap(),
            original_readme.as_bytes()
        );
        assert!(!root.join("layer.yaml").exists());
    }
}

#[test]
fn readme_change_after_preparation_refuses_refresh_and_preserves_new_user_bytes() {
    let (_directory, root) = fixture();
    write_layer(&root, Format::Yaml);
    fs::write(root.join("README.md"), badge("=1.0.0", Style::Flat)).unwrap();
    let prepared = service::prepare(&root).result.unwrap();
    fs::write(root.join("README.md"), "new user work\n").unwrap();
    assert!(matches!(
        prepared.refresh(),
        Err(Error::SourceChanged {
            kind: SourceKind::Readme,
            ..
        })
    ));
    assert_eq!(
        fs::read(root.join("README.md")).unwrap(),
        b"new user work\n"
    );
    assert_eq!(entries(&root).len(), 2);
}

#[test]
fn changed_other_readme_cannot_invalidate_prepared_uniqueness_unnoticed() {
    let (_directory, root) = fixture();
    write_layer(&root, Format::Yaml);
    fs::create_dir(root.join("docs")).unwrap();
    fs::write(root.join("README.md"), badge("=1.0.0", Style::Flat)).unwrap();
    fs::write(root.join("docs/README.md"), "# More docs\n").unwrap();
    let prepared = service::prepare(&root).result.unwrap();
    fs::write(root.join("docs/README.md"), badge(DECLARATION, Style::Flat)).unwrap();
    assert!(matches!(
        prepared.check(),
        Err(Error::SourceChanged {
            kind: SourceKind::Readme,
            ..
        })
    ));
}

#[test]
fn new_readme_candidates_require_fresh_global_selection() {
    for name in ["README.rst", "README.markdown"] {
        let (_directory, root) = fixture();
        write_layer(&root, Format::Yaml);
        let original = badge("=1.0.0", Style::Flat);
        fs::write(root.join("README.md"), &original).unwrap();
        let prepared = service::prepare(&root).result.unwrap();
        fs::write(root.join(name), badge(DECLARATION, Style::Flat)).unwrap();
        assert!(matches!(
            prepared.refresh(),
            Err(Error::ReadmeCandidatesChanged { .. })
        ));
        assert_eq!(
            fs::read_to_string(root.join("README.md")).unwrap(),
            original
        );
    }
}

#[cfg(unix)]
#[test]
fn symlinked_manifest_readme_and_location_are_refused_without_following() {
    use std::os::unix::fs::symlink;
    for kind in ["layer", "readme", "location"] {
        let (_directory, root) = fixture();
        let (_outside, outside) = fixture();
        write_layer(&root, Format::Yaml);
        fs::write(root.join("README.md"), badge(DECLARATION, Style::Flat)).unwrap();
        match kind {
            "layer" => {
                fs::rename(root.join("layer.yaml"), outside.join("layer.yaml")).unwrap();
                symlink(outside.join("layer.yaml"), root.join("layer.yaml")).unwrap();
            }
            "readme" => {
                fs::rename(root.join("README.md"), outside.join("README.md")).unwrap();
                symlink(outside.join("README.md"), root.join("README.md")).unwrap();
            }
            _ => symlink(&outside, root.join("docs")).unwrap(),
        }
        assert!(matches!(
            service::refresh(&root).result,
            Err(Error::File {
                source: badges::files::Error {
                    failure: Failure::Unsafe(UnsafePath::SymlinkOrReparsePoint),
                    ..
                },
                ..
            })
        ));
    }
}
