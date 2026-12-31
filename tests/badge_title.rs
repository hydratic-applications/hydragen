use hydragen::badges::{
    files,
    title::{self, Evidence, Observation, Source, Unavailable},
};
use std::{fs, path::PathBuf};

fn fixture() -> (tempfile::TempDir, PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    (directory, root)
}

fn metadata(source: Source, value: &str) -> String {
    match source {
        Source::PackageJson => serde_json::json!({"name": value}).to_string(),
        Source::CargoToml => format!("[package]\nname={}", toml::Value::String(value.into())),
        Source::PyprojectToml => format!("[project]\nname={}", toml::Value::String(value.into())),
    }
}

#[test]
fn all_source_subsets_corroborate_exact_literal_names() {
    let sources = [
        Source::PackageJson,
        Source::CargoToml,
        Source::PyprojectToml,
    ];
    for mask in 1..8 {
        let (_directory, root) = fixture();
        let mut expected = Vec::new();
        for (index, source) in sources.iter().enumerate() {
            if mask & (1 << index) != 0 {
                fs::write(
                    root.join(source.filename()),
                    metadata(*source, " @scope/literal_name "),
                )
                .unwrap();
                expected.push(*source);
            }
        }
        let resolved = title::resolve(&root, Some("repository"), "layer").unwrap();
        assert_eq!(resolved.value, " @scope/literal_name ");
        match resolved.evidence {
            Evidence::Project(title) => assert_eq!(title.sources, expected),
            _ => panic!("explicit project evidence expected"),
        }
        assert_eq!(resolved.observations.len(), 3);
    }
}

#[test]
fn every_pair_of_differing_names_conflicts_without_fallback() {
    let sources = [
        Source::PackageJson,
        Source::CargoToml,
        Source::PyprojectToml,
    ];
    for a in 0..3 {
        for b in a + 1..3 {
            let (_directory, root) = fixture();
            fs::write(
                root.join(sources[a].filename()),
                metadata(sources[a], "first"),
            )
            .unwrap();
            fs::write(
                root.join(sources[b].filename()),
                metadata(sources[b], "second"),
            )
            .unwrap();
            let title::Error::Conflict {
                titles,
                observations,
            } = title::resolve(&root, Some("repository"), "layer").unwrap_err()
            else {
                panic!("conflict expected")
            };
            assert_eq!(titles.len(), 2);
            assert_eq!(observations.len(), 3);
        }
    }
}

#[test]
fn conflicting_groups_retain_all_corroborating_provenance() {
    let (_directory, root) = fixture();
    fs::write(
        root.join("package.json"),
        metadata(Source::PackageJson, "same"),
    )
    .unwrap();
    fs::write(
        root.join("Cargo.toml"),
        metadata(Source::CargoToml, "other"),
    )
    .unwrap();
    fs::write(
        root.join("pyproject.toml"),
        metadata(Source::PyprojectToml, "same"),
    )
    .unwrap();
    let title::Error::Conflict { titles, .. } =
        title::resolve(&root, Some("fallback"), "layer").unwrap_err()
    else {
        panic!("conflict expected")
    };
    assert_eq!(titles.len(), 2);
    assert_eq!(
        titles[0].sources,
        [Source::PackageJson, Source::PyprojectToml]
    );
    assert_eq!(titles[1].sources, [Source::CargoToml]);
}

#[test]
fn duplicate_json_keys_are_unavailable_without_selecting_a_title() {
    for input in [
        r#"{"name":"first","name":"second"}"#,
        r#"{"name":"same","name":"same"}"#,
        r#"{"name":"otherwise-usable","nested":{"key":1,"key":2}}"#,
    ] {
        let (_directory, root) = fixture();
        fs::write(root.join("package.json"), input).unwrap();
        let resolved = title::resolve(&root, None, "layer").unwrap();
        assert_eq!(resolved.evidence, Evidence::Layer);
        assert!(matches!(
            resolved.observations[0],
            Observation::Unavailable {
                source: Source::PackageJson,
                reason: Unavailable::Malformed,
            }
        ));
    }
}

#[test]
fn each_optional_parser_records_malformed_wrong_type_and_invalid_utf8() {
    for source in [
        Source::PackageJson,
        Source::CargoToml,
        Source::PyprojectToml,
    ] {
        for input in [
            b"\xff".as_slice(),
            b"[[[",
            match source {
                Source::PackageJson => b"{\"name\":false}".as_slice(),
                Source::CargoToml => b"[package]\nname=false".as_slice(),
                Source::PyprojectToml => b"[project]\nname=false".as_slice(),
            },
        ] {
            let (_directory, root) = fixture();
            fs::write(root.join(source.filename()), input).unwrap();
            let resolved = title::resolve(&root, None, "layer").unwrap();
            assert_eq!(resolved.evidence, Evidence::Layer);
            assert!(resolved.observations.iter().any(|observation|
                matches!(observation, Observation::Unavailable { source: actual, .. } if *actual == source)));
        }
    }
}

#[test]
fn exact_equality_is_not_trimmed_or_case_folded() {
    for other in ["Name", "name ", " name"] {
        let (_directory, root) = fixture();
        fs::write(
            root.join("package.json"),
            metadata(Source::PackageJson, "name"),
        )
        .unwrap();
        fs::write(root.join("Cargo.toml"), metadata(Source::CargoToml, other)).unwrap();
        assert!(matches!(
            title::resolve(&root, None, "layer"),
            Err(title::Error::Conflict { .. })
        ));
    }
}

#[test]
fn optional_sources_fail_independently_and_do_not_hide_usable_evidence() {
    let (_directory, root) = fixture();
    fs::write(root.join("package.json"), b"{invalid").unwrap();
    fs::write(root.join("Cargo.toml"), b"\xff").unwrap();
    fs::write(root.join("pyproject.toml"), "[project]\nname='usable'").unwrap();
    let resolved = title::resolve(&root, None, "layer").unwrap();
    assert_eq!(resolved.value, "usable");
    assert!(matches!(
        resolved.observations[0],
        Observation::Unavailable {
            reason: Unavailable::Malformed,
            ..
        }
    ));
    assert!(matches!(
        resolved.observations[1],
        Observation::Unavailable {
            reason: Unavailable::InvalidUtf8,
            ..
        }
    ));
}

#[test]
fn absent_inherited_dynamic_and_wrong_types_use_only_allowed_fallbacks() {
    let (_directory, root) = fixture();
    fs::write(
        root.join("package.json"),
        r#"{"name":42,"scripts":{"name":"touch marker"}}"#,
    )
    .unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace.package]\nname='inherited'\n[package]\nname.workspace=true",
    )
    .unwrap();
    fs::write(
        root.join("pyproject.toml"),
        "[project]\nname='not-static'\ndynamic=['name']\n[tool.test]\nscript='touch marker'",
    )
    .unwrap();
    let resolved = title::resolve(&root, Some(" repo_name "), "@scope/layer_name").unwrap();
    assert_eq!(resolved.value, " repo_name ");
    assert_eq!(resolved.evidence, Evidence::Repository);
    let resolved = title::resolve(&root, None, "@scope/layer_name").unwrap();
    assert_eq!(resolved.value, "@scope/layer_name");
    assert_eq!(resolved.evidence, Evidence::Layer);
    assert!(!root.join("marker").exists());
}

#[test]
fn blank_control_and_line_injection_are_unavailable_not_sanitised() {
    for value in [
        "",
        " \u{2003}",
        "line\nnext",
        "line\rnext",
        "tab\ttext",
        "nul\0text",
        "line\u{2028}next",
        "line\u{2029}next",
    ] {
        let (_directory, root) = fixture();
        fs::write(
            root.join("package.json"),
            metadata(Source::PackageJson, value),
        )
        .unwrap();
        let resolved = title::resolve(&root, Some(value), "layer").unwrap();
        assert_eq!(resolved.value, "layer");
        assert!(matches!(
            resolved.observations[0],
            Observation::Unavailable {
                reason: Unavailable::NoUsableDirectName,
                ..
            }
        ));
    }
}

#[test]
fn layer_fallback_is_schema_backed_and_classified_separately() {
    let (_directory, root) = fixture();
    assert!(matches!(
        title::resolve(&root, None, "UPPERCASE"),
        Err(title::Error::Schema(
            hydragen::layer_manifest::schema::Error::Content(_)
        ))
    ));
    // An unused fallback is not allowed to replace valid direct evidence.
    fs::write(root.join("package.json"), r#"{"name":"Literal_Name"}"#).unwrap();
    assert_eq!(
        title::resolve(&root, None, "UPPERCASE").unwrap().value,
        "Literal_Name"
    );
}

#[test]
fn metadata_ceiling_is_per_source_and_fallback_retains_limit_observation() {
    let (_directory, root) = fixture();
    let base = r#"{"name":"exact"}"#;
    let mut exact = base.as_bytes().to_vec();
    exact.resize(files::MAX_SOURCE_BYTES, b' ');
    fs::write(root.join("package.json"), exact).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        vec![b' '; files::MAX_SOURCE_BYTES + 1],
    )
    .unwrap();
    let resolved = title::resolve(&root, None, "layer").unwrap();
    assert_eq!(resolved.value, "exact");
    assert!(matches!(
        resolved.observations[1],
        Observation::Unavailable {
            reason: Unavailable::File(files::Error {
                failure: files::Failure::Limit { .. },
                ..
            }),
            ..
        }
    ));
}

#[cfg(unix)]
#[test]
fn unsafe_optional_metadata_is_never_followed() {
    use std::os::unix::fs::symlink;
    let (_directory, root) = fixture();
    fs::write(root.join("other"), r#"{"name":"must-not-read"}"#).unwrap();
    symlink(root.join("other"), root.join("package.json")).unwrap();
    symlink(root.join("absent"), root.join("Cargo.toml")).unwrap();
    fs::create_dir(root.join("pyproject.toml")).unwrap();
    let resolved = title::resolve(&root, None, "layer").unwrap();
    assert_eq!(resolved.evidence, Evidence::Layer);
    for observation in resolved.observations {
        assert!(matches!(
            observation,
            Observation::Unavailable {
                reason: Unavailable::File(_),
                ..
            }
        ));
    }
}

#[test]
fn selected_literal_still_passes_through_placement_proof() {
    use hydragen::badges::{placement, readme};
    let (_directory, root) = fixture();
    let value = " @scope/literal_name <text> ";
    fs::write(
        root.join("package.json"),
        metadata(Source::PackageJson, value),
    )
    .unwrap();
    let title = title::resolve(&root, None, "layer").unwrap();
    let plan = placement::plan(
        placement::ReadmeInput::Missing {
            title: Some(&title.value),
            layer_name: "layer",
        },
        &placement::Request {
            declaration: "=0.1.0",
            mode: readme::Mode::StoredText,
        },
    )
    .unwrap();
    assert!(matches!(plan, placement::Plan::Create { .. }));
}
