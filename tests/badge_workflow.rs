//! Fixture-only workflow contracts. No GitHub execution or publication evidence.
use hydragen::badges::workflow::{
    self, CallerConflict, ParameterError, ReleaseParameters, VersionField,
};
use serde_json::{Value, json};

const FIXTURE_SHA: &str = "0123456789abcdef0123456789abcdef01234567";
const RETAINED_FIXTURE_SHA: &str = "fedcba9876543210fedcba9876543210fedcba98";

fn parameters() -> ReleaseParameters {
    ReleaseParameters::new("0.1.0-fixture.1", "0.2.0-fixture.2", FIXTURE_SHA).unwrap()
}

fn caller() -> String {
    workflow::render_caller(&parameters())
}

fn recipe() -> Value {
    let options = serde_saphyr::options! {
        strict_booleans: true,
        duplicate_keys: serde_saphyr::DuplicateKeyPolicy::Error,
        merge_keys: serde_saphyr::MergeKeyPolicy::Error,
    };
    serde_saphyr::from_str_with_options(&workflow::render_recipe(&parameters()), options).unwrap()
}

#[test]
fn production_distribution_is_not_established_by_fixture_parameters() {
    assert!(workflow::production_distribution().is_none());
    let _ = parameters();
    assert!(workflow::production_distribution().is_none());
}

#[test]
fn explicit_parameters_preserve_each_lexical_value_without_publication_claims() {
    let p = ReleaseParameters::new(
        "1.2.3-rc.1+ToolCase",
        "4.5.6+RecipeCase",
        &FIXTURE_SHA.to_uppercase(),
    )
    .unwrap();
    assert_eq!(p.tool_version(), "1.2.3-rc.1+ToolCase");
    assert_eq!(p.recipe_tag_version(), "4.5.6+RecipeCase");
    assert_eq!(p.recipe_sha(), FIXTURE_SHA.to_uppercase());
}

#[test]
fn both_versions_use_shared_exact_version_policy() {
    for invalid in ["1.2", "v1.2.3", "=1.2.3", "^1.2.3", "1.02.3", "1.2.3\n"] {
        assert!(matches!(
            ReleaseParameters::new(invalid, "1.2.3", FIXTURE_SHA),
            Err(ParameterError::Version {
                field: VersionField::Tool,
                ..
            })
        ));
        assert!(matches!(
            ReleaseParameters::new("1.2.3", invalid, FIXTURE_SHA),
            Err(ParameterError::Version {
                field: VersionField::RecipeTag,
                ..
            })
        ));
    }
}

#[test]
fn fixture_pins_are_full_nonzero_sha_values_and_preserve_case() {
    for pin in [
        FIXTURE_SHA.to_owned(),
        RETAINED_FIXTURE_SHA.to_owned(),
        FIXTURE_SHA.to_uppercase(),
        "0123456789aBcDeF0123456789aBcDeF01234567".to_owned(),
    ] {
        assert_eq!(
            pin.len(),
            40,
            "fixture pins must exercise full SHA acceptance"
        );
        assert!(pin.bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert!(pin.bytes().any(|byte| byte != b'0'));
        let parameters = ReleaseParameters::new("1.2.3", "1.2.3", &pin).unwrap();
        assert_eq!(parameters.recipe_sha(), pin);
        let rendered = workflow::render_caller(&parameters);
        assert_eq!(
            workflow::recognize_caller(&rendered).unwrap().recipe_sha(),
            pin
        );
    }
}

#[test]
fn full_sha_requires_forty_hex_digits_and_nonzero_value() {
    for invalid in [
        "",
        "main",
        "v1.2.3",
        "1234567",
        "0000000000000000000000000000000000000000",
        "g123456789abcdef0123456789abcdef01234567",
    ] {
        assert!(matches!(
            ReleaseParameters::new("1.2.3", "1.2.3", invalid),
            Err(ParameterError::InvalidSha)
        ));
    }
    // Isolate length from character validity: these are nonzero hexadecimal
    // inputs on either side of the exact full-SHA boundary.
    for length in [39, 41] {
        assert!(matches!(
            ReleaseParameters::new("1.2.3", "1.2.3", &"a".repeat(length)),
            Err(ParameterError::InvalidSha)
        ));
    }
}

#[test]
fn maintained_paths_names_and_context_are_explicit() {
    assert_eq!(
        workflow::CALLER_PATH,
        ".github/workflows/hydragen-badge.yml"
    );
    assert_eq!(
        workflow::RECIPE_PATH,
        ".github/workflows/hydragen-badge-check.yml"
    );
    assert_eq!(workflow::CALLER_JOB_NAME, "Hydragen badge");
    assert_eq!(workflow::RECIPE_JOB_NAME, "Check declaration");
    assert_eq!(
        workflow::REQUIRED_CONTEXT,
        "Hydragen badge / Check declaration"
    );
    assert_eq!(workflow::TOOLCHAIN, "1.89.0");
    assert_eq!(
        workflow::CHECKOUT_SHA,
        "3d3c42e5aac5ba805825da76410c181273ba90b1"
    );
}

#[test]
fn caller_has_exact_official_recipe_and_no_tool_input_or_tag_reference() {
    let rendered = caller();
    let expected = format!(
        "{}/{}@{FIXTURE_SHA}",
        hydragen::badges::DESTINATION
            .strip_prefix("https://github.com/")
            .unwrap(),
        workflow::RECIPE_PATH
    );
    assert!(rendered.contains(&expected));
    assert!(!rendered.contains("@@"));
    assert!(!rendered.contains("0.1.0-fixture"));
    assert!(!rendered.contains("0.2.0-fixture"));
    assert_eq!(
        workflow::recognize_caller(&rendered).unwrap().recipe_sha(),
        FIXTURE_SHA
    );
}

#[test]
fn semantic_flow_layout_quoted_on_crlf_comments_and_event_order_are_accepted() {
    let reference = format!(
        "hydratic-applications/hydragen/{}@{FIXTURE_SHA}",
        workflow::RECIPE_PATH
    );
    let text = format!(
        "# Alternate YAML layout\r\n\
         jobs: {{badge: {{uses: '{reference}', name: 'Hydragen badge'}}}}\r\n\
         permissions: {{contents: read}}\r\n\
         'on': {{merge_group: {{}}, push: null, workflow_dispatch: {{}}, pull_request: null}}\r\n\
         name: \"Hydragen badge\"\r\n"
    );
    assert_eq!(
        workflow::recognize_caller(&text).unwrap().recipe_sha(),
        FIXTURE_SHA
    );
}

#[test]
fn native_yaml_twelve_on_is_string_not_boolean_and_sequences_are_equivalent() {
    let text = caller().replace(
        "on:\n  pull_request:\n  push:\n  workflow_dispatch:\n  merge_group:",
        "on: [merge_group, workflow_dispatch, push, pull_request]",
    );
    assert_eq!(
        workflow::recognize_caller(&text).unwrap().recipe_sha(),
        FIXTURE_SHA
    );
}

#[test]
fn repeats_retain_arbitrary_immutable_existing_pin_without_upgrade() {
    let old = caller().replace(FIXTURE_SHA, RETAINED_FIXTURE_SHA);
    assert_eq!(
        workflow::recognize_caller(&old).unwrap().recipe_sha(),
        RETAINED_FIXTURE_SHA
    );
    assert!(!old.contains(FIXTURE_SHA));
    // This is lexical recognition only: neither fixture pin is claimed published.
    assert!(workflow::production_distribution().is_none());
}

#[test]
fn caller_rejects_moving_short_wrong_repository_and_wrong_recipe_references() {
    for changed in [
        caller().replace(FIXTURE_SHA, "main"),
        caller().replace(FIXTURE_SHA, "v1.2.3"),
        caller().replace(FIXTURE_SHA, "1234567"),
        caller().replace(FIXTURE_SHA, &"0".repeat(40)),
        caller().replace("hydratic-applications/hydragen/", "another/project/"),
        caller().replace("hydragen-badge-check.yml", "another.yml"),
        caller().replace(FIXTURE_SHA, &format!("{FIXTURE_SHA}/extra")),
    ] {
        assert!(matches!(
            workflow::recognize_caller(&changed),
            Err(CallerConflict::RecipeReference)
        ));
    }
}

#[test]
fn all_four_unfiltered_trigger_families_are_required() {
    for event in ["pull_request", "push", "workflow_dispatch", "merge_group"] {
        let missing = caller().replace(&format!("  {event}:\n"), "");
        assert!(workflow::recognize_caller(&missing).is_err(), "{event}");
    }
    for replacement in [
        "pull_request_target:",
        "pull_request:\n    paths: ['layer.yaml']",
        "pull_request:\n    paths-ignore: ['docs/**']",
        "pull_request:\n    branches: [main]",
        "pull_request:\n    types: [opened]",
    ] {
        assert!(
            workflow::recognize_caller(&caller().replace("pull_request:", replacement)).is_err()
        );
    }
}

#[test]
fn default_branch_push_coverage_is_not_tied_to_literal_branch_or_path() {
    for extra in [
        "branches: [main]",
        "branches-ignore: [next]",
        "paths: [README.md]",
        "paths-ignore: ['**']",
        "tags: ['v*']",
    ] {
        let changed = caller().replace("  push:\n", &format!("  push:\n    {extra}\n"));
        assert!(workflow::recognize_caller(&changed).is_err());
    }
}

#[test]
fn caller_refuses_permissions_secrets_inputs_conditions_and_other_jobs() {
    for changed in [
        caller().replace("contents: read", "contents: write"),
        caller().replace("contents: read", "contents: read\n  actions: read"),
        caller().replace(
            "    name: Hydragen badge",
            "    name: Hydragen badge\n    secrets: inherit",
        ),
        caller().replace(
            "    name: Hydragen badge",
            "    name: Hydragen badge\n    if: github.event_name == 'push'",
        ),
        caller().replace(
            "    name: Hydragen badge",
            "    name: Hydragen badge\n    with: {version: latest}",
        ),
        caller().replace(
            "jobs:\n",
            "jobs:\n  unrelated: {runs-on: ubuntu-latest, steps: []}\n",
        ),
        format!("{}env: {{RUSTC_WRAPPER: ./untrusted}}\n", caller()),
        format!("{}concurrency: badge\n", caller()),
    ] {
        assert!(workflow::recognize_caller(&changed).is_err());
    }
}

#[test]
fn caller_rejects_changed_names_ids_and_unrelated_workflows() {
    for changed in [
        caller().replace("name: Hydragen badge", "name: Another check"),
        caller().replace("  badge:\n", "  another:\n"),
        "name: Hydragen badge\non: push\njobs: {}\n".to_owned(),
        "{}".to_owned(),
        "".to_owned(),
    ] {
        assert!(workflow::recognize_caller(&changed).is_err());
    }
}

#[test]
fn recursive_duplicate_keys_are_never_normalized_away() {
    for changed in [
        format!("{}name: Hydragen badge\n", caller()),
        caller().replace("on:\n", "on: {push: null}\non:\n"),
        caller().replace("contents: read", "contents: write\n  contents: read"),
        caller().replace(
            "    name: Hydragen badge",
            "    name: attacker\n    name: Hydragen badge",
        ),
        caller().replace("  badge:\n", "  badge: {}\n  badge:\n"),
        caller().replace("  push:\n", "  push:\n  push:\n"),
    ] {
        assert_eq!(
            workflow::recognize_caller(&changed),
            Err(CallerConflict::UnsupportedYaml)
        );
    }
}

#[test]
fn true_false_and_numeric_keys_do_not_coerce_into_workflow_strings() {
    for changed in [
        caller().replace("on:\n", "true:\n"),
        caller().replace("on:\n", "false:\n"),
        caller().replace("on:\n", "1:\n"),
        caller().replace("name: Hydragen badge", "name: true"),
        caller().replace("contents: read", "contents: false"),
    ] {
        assert_eq!(
            workflow::recognize_caller(&changed),
            Err(CallerConflict::UnsupportedYaml)
        );
    }
}

#[test]
fn yaml_aliases_merges_tags_multiple_documents_and_malformed_data_refuse() {
    for changed in [
        caller().replace(
            "permissions:\n  contents: read",
            "permissions: &p {contents: read, <<: *p}",
        ),
        caller().replace("name: Hydragen badge", "name: !!str Hydragen badge"),
        caller().replace(
            "name: Hydragen badge",
            "name: !!binary SHlkcmFnZW4gYmFkZ2U=",
        ),
        caller().replace("name: Hydragen badge", "name: !custom Hydragen badge"),
        format!("{}---\n{{}}\n", caller()),
        caller().replace("contents: read", "contents: ["),
        caller().replace("contents: read", "contents: .inf"),
    ] {
        assert_eq!(
            workflow::recognize_caller(&changed),
            Err(CallerConflict::UnsupportedYaml)
        );
    }
}

#[test]
fn duplicate_event_sequence_and_extra_event_are_conflicts() {
    for events in [
        "[pull_request, push, merge_group, workflow_dispatch, push]",
        "[pull_request, push, merge_group, workflow_dispatch, release]",
    ] {
        let changed = caller().replace(
            "on:\n  pull_request:\n  push:\n  workflow_dispatch:\n  merge_group:",
            &format!("on: {events}"),
        );
        assert!(workflow::recognize_caller(&changed).is_err());
    }
}

#[test]
fn caller_input_is_bounded_before_parsing() {
    assert_eq!(
        workflow::recognize_caller(&" ".repeat(workflow::MAX_CALLER_BYTES + 1)),
        Err(CallerConflict::ResourceLimit)
    );
}

#[test]
fn recipe_has_only_one_unconditional_read_only_job_and_three_steps() {
    let r = recipe();
    assert_eq!(r["on"], json!({"workflow_call": null}));
    assert_eq!(r["permissions"], json!({"contents": "read"}));
    assert_eq!(r["jobs"].as_object().unwrap().len(), 1);
    let job = &r["jobs"]["check"];
    assert_eq!(job["name"], workflow::RECIPE_JOB_NAME);
    assert!(job.get("if").is_none());
    let steps = job["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 3);
    for step in steps {
        assert!(step.get("if").is_none());
        assert!(step.get("continue-on-error").is_none());
    }
    assert!(r.get("secrets").is_none());
    assert!(r.get("env").is_none());
    assert!(job.get("env").is_none());
}

#[test]
fn recipe_installs_exact_published_package_once_before_checkout_not_from_checkout() {
    let r = recipe();
    let steps = r["jobs"]["check"]["steps"].as_array().unwrap();
    let install = &steps[0];
    let command = install["run"].as_str().unwrap();
    assert_eq!(install["working-directory"], "${{ runner.temp }}");
    assert!(command.contains("toolchain install 1.89.0 --profile minimal --no-self-update"));
    assert!(
        command.contains(
            "install hydragen --version '=0.1.0-fixture.1' --locked --bin hydragen --root"
        )
    );
    assert_eq!(command.matches("install hydragen ").count(), 1);
    for forbidden in [
        "--path",
        "--git",
        "cargo run",
        "github.workspace",
        "actions/",
        "./",
    ] {
        assert!(!command.contains(forbidden), "{forbidden}");
    }
    assert!(steps[1].get("uses").is_some());
    assert!(steps[2].get("uses").is_none());
}

#[test]
fn recipe_uses_fresh_isolated_toolchain_cargo_target_and_install_roots() {
    let r = recipe();
    let command = r["jobs"]["check"]["steps"][0]["run"].as_str().unwrap();
    assert!(command.contains("/usr/bin/mktemp -d \"${RUNNER_TEMP}/hydragen-badge."));
    assert_eq!(command.matches("/usr/bin/env -i ").count(), 2);
    assert_eq!(
        command
            .matches("HOME=\"$root/home\" PATH=/usr/bin:/bin")
            .count(),
        2
    );
    assert_eq!(
        command
            .matches("RUSTUP_HOME=\"$root/rustup\" CARGO_HOME=\"$root/cargo\"")
            .count(),
        2
    );
    assert!(command.contains("CARGO_TARGET_DIR=\"$root/target\""));
    assert!(command.contains("RUSTC=\"$toolchain/rustc\" RUSTDOC=\"$toolchain/rustdoc\""));
    assert!(command.contains("/home/runner/.cargo/bin/rustup"));
    assert!(command.contains("\"$toolchain/cargo\" install"));
    assert!(command.contains("--root \"$root/install\""));
    for forbidden in [
        "RUSTC_WRAPPER=",
        "RUSTC_WORKSPACE_WRAPPER=",
        "RUSTFLAGS=",
        "CARGO_ENCODED_RUSTFLAGS=",
        "RUSTUP_TOOLCHAIN=",
        "actions/cache",
        "github.event",
        "inputs.",
        "secrets.",
        "eval ",
    ] {
        assert!(!command.contains(forbidden), "{forbidden}");
    }
}

#[test]
fn recipe_pins_only_checkout_and_reads_same_event_commit_without_credentials() {
    let r = recipe();
    let steps = r["jobs"]["check"]["steps"].as_array().unwrap();
    assert_eq!(
        steps[1]["uses"],
        format!("actions/checkout@{}", workflow::CHECKOUT_SHA)
    );
    assert_eq!(
        steps[1]["with"],
        json!({
            "ref": "${{ github.sha }}", "persist-credentials": false
        })
    );
    assert_eq!(steps.iter().filter(|s| s.get("uses").is_some()).count(), 1);
}

#[test]
fn recipe_executes_only_absolute_installed_tool_with_clean_runtime_environment() {
    let r = recipe();
    let check = &r["jobs"]["check"]["steps"][2];
    assert_eq!(check["working-directory"], "${{ github.workspace }}");
    assert_eq!(
        check["env"],
        json!({
            "HYDRAGEN_TRUSTED_ROOT": "${{ steps.install.outputs.root }}"
        })
    );
    let command = check["run"].as_str().unwrap();
    assert!(
        command.contains("/usr/bin/env -i HOME=\"$HYDRAGEN_TRUSTED_ROOT/home\" PATH=/usr/bin:/bin")
    );
    assert!(command.contains(
        "\"$HYDRAGEN_TRUSTED_ROOT/install/bin/hydragen\" --non-interactive repo check badge"
    ));
    assert_eq!(command.matches("repo check badge").count(), 1);
    for forbidden in [
        "cargo ",
        "./",
        "refresh",
        "git ",
        "commit",
        "push",
        "github.event",
        "secrets.",
    ] {
        assert!(!command.contains(forbidden), "{forbidden}");
    }
    for step in r["jobs"]["check"]["steps"].as_array().unwrap() {
        if step.get("run").is_some() {
            assert_eq!(step["shell"], "bash --noprofile --norc -euo pipefail {0}");
        }
    }
}

#[test]
fn recipe_metadata_and_templates_are_inactive_and_contain_no_fixture_pin() {
    let rendered = workflow::render_recipe(&parameters());
    assert!(rendered.contains("# Reusable recipe release version: 0.2.0-fixture.2"));
    assert!(!rendered.contains("@@"));
    assert!(!rendered.contains(FIXTURE_SHA));
    let caller_template = include_str!("../templates/badges/caller.yml");
    let recipe_template = include_str!("../templates/badges/check.yml");
    assert!(caller_template.contains("@@RECIPE_SHA@@"));
    assert!(recipe_template.contains("@@TOOL_VERSION@@"));
    for template in [caller_template, recipe_template] {
        assert!(!template.contains(FIXTURE_SHA));
        assert!(!template.contains(RETAINED_FIXTURE_SHA));
    }
}
