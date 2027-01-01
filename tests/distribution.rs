//! Local release-candidate checks, not evidence of registry or hosted execution.

use hydragen::badges::workflow::{self, ReleaseParameters};

#[test]
fn release_candidate_recipe_is_the_maintained_trusted_template() {
    let version = env!("CARGO_PKG_VERSION");
    // Lexical fixture only; no published recipe SHA is asserted here.
    let parameters =
        ReleaseParameters::new(version, version, "0123456789abcdef0123456789abcdef01234567")
            .unwrap();
    let rendered = workflow::render_recipe(&parameters);
    let candidate = include_str!("../.github/workflows/hydragen-badge-check.yml");
    assert!(candidate.starts_with(&format!(
        "# Reusable recipe release version: {version}\n\
         # Release candidate: publish only after verifying the matching crates.io package.\n"
    )));
    // Only the two authored release comments differ from template metadata.
    // Compare every executable/configuration byte, not a subset of YAML keys.
    let body = |source: &str| source.splitn(3, '\n').nth(2).unwrap().to_owned();
    assert_eq!(body(candidate), body(&rendered));
    assert!(!candidate.contains("@@"));
    assert!(workflow::production_distribution().is_none());
}

#[test]
fn package_metadata_selects_runtime_assets_without_planning_files() {
    let document: toml::Value = toml::from_str(include_str!("../Cargo.toml")).unwrap();
    let package = &document["package"];
    assert_eq!(
        package["repository"].as_str(),
        Some("https://github.com/hydratic-applications/hydragen")
    );
    let includes = package["include"].as_array().unwrap();
    let includes: Vec<_> = includes
        .iter()
        .map(|value| value.as_str().unwrap())
        .collect();
    for required in [
        "/Cargo.lock",
        "/build.rs",
        "/src/**",
        "/schemas/layer-manifest.schema.json",
        "/templates/badges/*.yml",
        "/docs/**",
        "/LICENSE",
        "/THIRD_PARTY_NOTICES.md",
    ] {
        assert!(includes.contains(&required), "{required}");
    }
    assert!(
        !includes
            .iter()
            .any(|path| path.contains("openspec") || path.contains(".opencode") || *path == "/**")
    );
}
