use std::error::Error;
use std::path::Path;

use hydragen::layer_manifest::edit::{EditError, append_dependencies};
use hydragen::layer_manifest::{
    LayerManifestError, LayerManifestFormat as F, LoadedLayerManifest, parse_source,
};
use serde_json::json;

fn loaded(format: F, source: &str) -> LoadedLayerManifest {
    parse_source(
        &Path::new("/diagnostic-only/app").join(format.filename()),
        format,
        source.into(),
    )
    .unwrap_or_else(|error| panic!("invalid {format} fixture: {error}\n{source}"))
}

fn assert_append(format: F, source: &str, references: &[&str]) -> String {
    let layer = loaded(format, source);
    let mut expected = layer.document.clone();
    if !references.is_empty() {
        expected
            .as_object_mut()
            .unwrap()
            .entry("dependencies")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .extend(references.iter().map(|reference| json!(reference)));
    }
    let result = append_dependencies(&layer, references).unwrap();
    assert_eq!(
        loaded(format, &result).document,
        expected,
        "{format}: {result}"
    );
    assert_eq!(
        layer.source, source,
        "preparation must not mutate its input"
    );
    assert!(result.ends_with('\n'));
    assert!(!result.contains('\r'));
    assert_eq!(
        append_dependencies(&loaded(format, &result), &[]).unwrap(),
        result,
        "canonical repeat must be identical"
    );
    result
}

#[test]
fn dependency_updates_have_independent_full_native_output_expectations() {
    for (format, source, expected) in [
        (
            F::Yaml,
            "# discard layout\ncustom: {keep: true}\ndependencies: ['../old']\nname: app\nhydragen: '=0.1.0'",
            "name: app\nhydragen: =0.1.0\ndependencies:\n  - ../old\n  - ../new\ncustom:\n  keep: true\n",
        ),
        (
            F::Yml,
            "{custom: {keep: true}, name: app, hydragen: '=0.1.0', dependencies: ['../old']} # discarded",
            "name: app\nhydragen: =0.1.0\ndependencies:\n  - ../old\n  - ../new\ncustom:\n  keep: true\n",
        ),
        (
            F::Json,
            r#"{"custom":{"keep":true},"dependencies":["..\/old"],"name":"app","hydragen":"=0.1.0"}"#,
            "{\n  \"name\": \"app\",\n  \"hydragen\": \"=0.1.0\",\n  \"dependencies\": [\n    \"../old\",\n    \"../new\"\n  ],\n  \"custom\": {\n    \"keep\": true\n  }\n}\n",
        ),
        (
            F::Jsonc,
            "{\"custom\":{\"keep\":true},\"dependencies\":[\"../old\" /* discarded */],\"name\":\"app\",\"hydragen\":\"=0.1.0\",}",
            "{\n  \"name\": \"app\",\n  \"hydragen\": \"=0.1.0\",\n  \"dependencies\": [\n    \"../old\",\n    \"../new\"\n  ],\n  \"custom\": {\n    \"keep\": true\n  }\n}\n",
        ),
        (
            F::Toml,
            "custom.keep=true\ndependencies=['../old'] # discarded\nname='app'\nhydragen='=0.1.0'",
            "name = \"app\"\nhydragen = \"=0.1.0\"\ndependencies = [\n    \"../old\",\n    \"../new\",\n]\n\n[custom]\nkeep = true\n",
        ),
    ] {
        assert_eq!(assert_append(format, source, &["../new"]), expected);
    }
}

#[test]
fn absent_empty_and_existing_declarations_preserve_data_and_reference_order() {
    for format in F::ALL {
        for dependencies in [None, Some(json!([])), Some(json!(["../old", "old@1.2.0"]))] {
            let mut document = json!({
                "hydragen":"=0.1.0", "name":"app", "description":"配置 🦀 and \"quoted\"",
                "custom":{"dependencies":[false],"mixed":[true,7,{}]}
            });
            if let Some(dependencies) = dependencies {
                document["dependencies"] = dependencies;
            }
            let source = match format {
                F::Json | F::Jsonc => document.to_string(),
                F::Toml => toml::to_string(&document).unwrap(),
                _ => serde_saphyr::to_string(&document).unwrap(),
            };
            assert_append(
                format,
                &source,
                &[
                    "../Space 配置 @literal/./",
                    "../quote\"and\\slash\nand\ttab",
                    "@scope/shared@1.2.3-beta.1+build.07",
                ],
            );
        }
    }
}

#[test]
fn author_representations_extra_values_and_root_scope_survive_canonicalization() {
    for (format, source) in [
        (
            F::Yaml,
            "name: app\nhydragen: '=0.1.0'\nauthor: '  Alex <bad> (legacy)  ' # discarded\n",
        ),
        (
            F::Yml,
            "name: app\nhydragen: '=0.1.0'\nauthor: {url: 'https://example.invalid', extra: {values: [false, 7, null]}, name: Alex}\n",
        ),
        (
            F::Json,
            r#"{"name":"app","hydragen":"=0.1.0","author":{"url":"https://example.invalid","extra":{"values":[null,true,7]},"name":"  配置 🦀  ","email":"Alex@example.invalid"}}"#,
        ),
        (
            F::Jsonc,
            "{\"name\":\"app\",\"hydragen\":\"=0.1.0\",\"author\":\"  Alex <bad>  \" // discarded\n}",
        ),
        (
            F::Toml,
            "name='app'\nhydragen='=0.1.0'\nauthor={url='https://example.invalid',name='  配置 🦀  ',email='Alex@example.invalid',extra={values=[true,7]}}\ndescription='root description'\n",
        ),
        (
            F::Toml,
            "name='app'\nhydragen='=0.1.0'\ndescription='root description'\n[author]\nname='Alex'\n[author.extra]\nvalues=[true,7]\n",
        ),
        (
            F::Toml,
            "author.url='https://example.invalid'\nname='app'\nhydragen='=0.1.0'\nauthor.name='Alex'\nauthor.extra.values=[true,7]\ndescription='root description'\n",
        ),
    ] {
        let before = loaded(format, source);
        let candidate = assert_append(format, source, &["../new"]);
        let after = loaded(format, &candidate);
        assert_eq!(after.metadata, before.metadata);
        assert_eq!(after.document["author"], before.document["author"]);
    }
}

#[test]
fn toml_tables_arrays_and_dotted_keys_cannot_absorb_root_dependencies() {
    for tail in [
        "[custom]\nkeep=true\ndependencies=['nested-not-root']\n",
        "[[custom]]\nkeep=true\n[[custom]]\nkeep=false\n",
        "[custom.deep]\nkeep=true\n",
    ] {
        let result = assert_append(
            F::Toml,
            &format!("name='app'\nhydragen='=0.1.0'\n{tail}"),
            &["../new"],
        );
        assert!(result.find("dependencies =").unwrap() < result.find('[').unwrap());
    }
    assert_append(
        F::Toml,
        "name='app'\nhydragen='=0.1.0'\ncustom.z='last'\n'dependencies'=['../old']\ncustom.a='first'\n[other]\nkeep=true",
        &["../new"],
    );
}

#[test]
fn newline_and_comment_differences_converge_even_for_empty_updates() {
    for (format, source) in [
        (
            F::Yaml,
            "# discard\ncustom: true\nname: app\nhydragen: '=0.1.0'\n",
        ),
        (
            F::Yml,
            "{custom: true, name: app, hydragen: '=0.1.0'} # discard\n",
        ),
        (
            F::Toml,
            "# discard\ncustom=true\nname='app'\nhydragen='=0.1.0'\n",
        ),
        (
            F::Json,
            "{\"custom\":true,\"name\":\"app\",\"hydragen\":\"=0.1.0\"}\n",
        ),
        (
            F::Jsonc,
            "{\"custom\":true,\"name\":\"app\",\"hydragen\":\"=0.1.0\"} // discard\n",
        ),
    ] {
        let canonical = assert_append(format, source, &[]);
        for ending in ["\n", "\r\n"] {
            for final_newline in [false, true] {
                let source = format!(
                    "{}{}",
                    source.trim_end_matches('\n'),
                    if final_newline { "\n" } else { "" }
                )
                .replace('\n', ending);
                assert_eq!(assert_append(format, &source, &[]), canonical);
            }
        }
    }
}

#[test]
fn decoded_keys_and_alias_copies_are_values_not_source_edit_boundaries() {
    for format in [F::Json, F::Jsonc] {
        assert_append(
            format,
            r#"{"name":"app","hydragen":"=0.1.0","depend\u0065ncies":["../old"],"custom":{"dependencies":[false]}}"#,
            &["../new"],
        );
    }
    for source in [
        "name: app\nhydragen: '=0.1.0'\ncustom: &shared ['../old']\ndependencies: *shared",
        "name: app\nhydragen: '=0.1.0'\ndependencies: &shared ['../old']\ncustom: *shared",
    ] {
        for format in [F::Yaml, F::Yml] {
            let result = assert_append(format, source, &["../new"]);
            let document = loaded(format, &result).document;
            assert_eq!(document["custom"], json!(["../old"]));
            assert_eq!(document["dependencies"], json!(["../old", "../new"]));
        }
    }
}

#[test]
fn invalid_supplied_references_fail_the_maintained_schema_with_error_sources() {
    for format in F::ALL {
        let source = match format {
            F::Yaml | F::Yml => "name: app\nhydragen: '=0.1.0'\ndependencies: ['../old']",
            F::Toml => "name='app'\nhydragen='=0.1.0'\ndependencies=['../old']",
            _ => r#"{"name":"app","hydragen":"=0.1.0","dependencies":["../old"]}"#,
        };
        for invalid in [
            "",
            "bare-name",
            "shared@latest",
            "shared@^1.2.3",
            "shared@01.2.3",
        ] {
            let layer = loaded(format, source);
            let error = append_dependencies(&layer, &["../valid", invalid]).unwrap_err();
            let EditError::InvalidCandidate {
                path,
                format: actual_format,
                source: cause,
            } = &error
            else {
                panic!("expected schema failure: {error:?}");
            };
            assert_eq!(path, &layer.path);
            assert_eq!(*actual_format, format);
            assert!(matches!(cause, LayerManifestError::Metadata { .. }));
            assert!(error.source().is_some());
            assert!(cause.source().is_some());
            assert!(error.to_string().contains("/dependencies/2"), "{error}");
            assert_eq!(layer.source, source);
        }
    }
}

#[test]
fn invalid_reference_is_not_hidden_by_alias_source_layout() {
    let layer = loaded(
        F::Yaml,
        "name: app\nhydragen: '=0.1.0'\ncustom: &shared ['../old']\ndependencies: *shared",
    );
    assert!(matches!(
        append_dependencies(&layer, &["bare-name"]),
        Err(EditError::InvalidCandidate { .. })
    ));
}
