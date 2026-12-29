use std::path::Path;

use hydragen::layer_manifest::{LayerManifestFormat as F, edit::append_dependencies, parse_source};
use serde_json::json;

fn assert_values_preserved(source: &str) {
    for format in [F::Yaml, F::Yml] {
        for ending in ["\n", "\r\n", "\r"] {
            let source = source.replace('\n', ending);
            let layer = parse_source(Path::new(format.filename()), format, source.clone()).unwrap();
            let mut expected = layer.document.clone();
            expected["dependencies"] = json!(["../new", "../second"]);
            let candidate = append_dependencies(&layer, &["../new", "../second"]).unwrap();
            let after =
                parse_source(Path::new(format.filename()), format, candidate.clone()).unwrap();
            assert_eq!(after.document, expected, "{source:?} => {candidate:?}");
            assert_eq!(layer.source, source);
            assert!(candidate.starts_with(
                "name: app\nhydragen: =0.1.0\ndependencies:\n  - ../new\n  - ../second\n"
            ));
            assert!(candidate.ends_with('\n'));
            assert!(!candidate.contains('\r'));
            assert_eq!(append_dependencies(&after, &[]).unwrap(), candidate);
        }
    }
}

#[test]
fn native_block_output_replaces_flow_layout_and_comments() {
    for format in [F::Yaml, F::Yml] {
        let source = "{answers: {../shared: {enabled: false, count: 0, settings: {theme: dark}}}, dependencies: [../shared], name: app, hydragen: '=0.1.0'} # discarded";
        let layer = parse_source(Path::new(format.filename()), format, source.into()).unwrap();
        assert_eq!(
            append_dependencies(&layer, &[]).unwrap(),
            "name: app\nhydragen: =0.1.0\ndependencies:\n  - ../shared\nanswers:\n  ../shared:\n    count: 0\n    enabled: false\n    settings:\n      theme: dark\n"
        );
    }
}

#[test]
fn root_properties_explicit_keys_nulls_and_collections_remain_accepted_input() {
    for source in [
        "\u{feff}%YAML 1.2\n--- &root !!map\n# Name\nname: app\nhydragen: '=0.1.0'\ncustom: {nested: [one, two]}\n...\n",
        "%TAG !e! tag:yaml.org,2002:\n--- !e!map &root\n  name: app\n  hydragen: '=0.1.0'\n  ? !e!str &key custom\n  : [one, two]\n",
        "&name name: app\nhydragen: '=0.1.0'\n? !!str &key custom\n: *name\n",
        "name: app\nhydragen: '=0.1.0'\nkey: &custom custom\n? *custom\n: [one, two]\n",
        "name: app\nhydragen: '=0.1.0'\ncustom:\n",
        "name: app\nhydragen: '=0.1.0'\n? custom\n",
        "name: app\nhydragen: '=0.1.0'\ncustom: &nothing\n",
        "name: app\nhydragen: '=0.1.0'\ncustom: !!str\n",
        "name: app\nhydragen: '=0.1.0'\ncustom:\n- one\n- nested:\n    value: two\n",
        "name: app\nhydragen: '=0.1.0'\ncustom:\n  ? !!str &key nested\n  : &value\n    - first\n    - second\n",
        "name: app\nhydragen: '=0.1.0'\ncustom:\n  - one\n  -\n",
        "name: app\nhydragen: '=0.1.0'\ncustom:\n- # empty item\n",
        "name: app\nhydragen: '=0.1.0'\ncustom:\n  nested:\n",
    ] {
        assert_values_preserved(source);
    }
}

#[test]
fn multiline_quoted_plain_literal_and_folded_values_survive_whole_document_encoding() {
    for value in [
        "\"first: # not a comment\n  second 💧\"",
        "'first: # not a comment\n  second ''quoted'''",
        "first line\n  second line",
        "&value !!str \"first\n  second\"",
    ] {
        assert_values_preserved(&format!("name: app\nhydragen: '=0.1.0'\ncustom: {value}"));
    }
    for style in [
        "|", "|-", "|+", ">", ">-", ">+", "|2", "|2-", "|+2", ">2", ">2-", ">+2",
    ] {
        for body in [
            "",
            "\n",
            "  \n",
            "  first: value\n  second # string content\n",
            "  first\n\n  last\n\n\n",
            "  first\n    more indented\n\n  last\n  \n",
            "  # Only comment-looking content\n",
            "  text",
            "  text\n    ",
        ] {
            // The established loader's decoded value is the configuration being
            // preserved. Old source-insertion EOF/chomping refusals no longer apply.
            assert_values_preserved(&format!(
                "name: app\nhydragen: '=0.1.0'\ncustom: {style}\n{body}"
            ));
        }
    }
}

#[test]
fn nested_block_scalars_and_terminal_scalar_keys_preserve_decoded_values() {
    for style in ["|", "|-", "|+", ">", ">-", ">+"] {
        for source in [
            format!("name: app\nhydragen: '=0.1.0'\ncustom:\n  nested: {style}\n    text\n\n"),
            format!("name: app\nhydragen: '=0.1.0'\ncustom:\n- nested:\n    - {style}\n      text"),
            format!("name: app\nhydragen: '=0.1.0'\ncustom:\n  - {style}\n    # String content\n"),
            format!("name: app\nhydragen: '=0.1.0'\n? {style}\n  scalar key"),
            format!("name: app\nhydragen: '=0.1.0'\ncustom:\n  ? {style}\n    scalar key"),
        ] {
            assert_values_preserved(&source);
        }
    }
}

#[test]
fn existing_dependency_scalar_content_is_not_trimmed_or_normalized() {
    for format in [F::Yaml, F::Yml] {
        let source = "name: app\nhydragen: '=0.1.0'\ndependencies:\n  - |-2\n    ../old\n      ";
        let layer = parse_source(Path::new(format.filename()), format, source.into()).unwrap();
        assert_eq!(layer.document["dependencies"], json!(["../old\n  "]));
        let candidate = append_dependencies(&layer, &["../new"]).unwrap();
        let after = parse_source(Path::new(format.filename()), format, candidate).unwrap();
        assert_eq!(
            after.document["dependencies"],
            json!(["../old\n  ", "../new"])
        );
    }
}
