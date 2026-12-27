use std::path::Path;

use hydragen::layer_manifest::{edit::append_dependencies, encode_document, parse_source};
use hydragen::{Author, AuthorObject, LayerManifestFormat as F, Metadata, encode_metadata};
use serde_json::{Value, json};

fn position(format: F, text: &str, key: &str) -> usize {
    let marker = match format {
        F::Json | F::Jsonc => format!("  \"{key}\":"),
        F::Yaml | F::Yml => format!("{key}:"),
        F::Toml => {
            if key == "$schema" {
                "\"$schema\" =".into()
            } else {
                format!("{key} =")
            }
        }
    };
    text.lines()
        .position(|line| line.starts_with(&marker))
        .unwrap_or_else(|| panic!("missing {key} in {text}"))
}

fn assert_order(format: F, text: &str, fields: &[&str]) {
    let positions: Vec<_> = fields
        .iter()
        .map(|field| position(format, text, field))
        .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{text}");
}

#[test]
fn metadata_and_complete_encoder_share_order_omissions_and_exact_strings() {
    for format in F::ALL {
        for author in [
            None,
            Some(Author::from("  配置 🦀 \\team  ")),
            Some(AuthorObject::new("  配置 🦀 \\team  ").into()),
        ] {
            for description in [
                None,
                Some("  author: \"name\" and dependencies: []  ".into()),
            ] {
                let metadata = Metadata {
                    name: "app".into(),
                    author: author.clone(),
                    description,
                };
                let document = serde_json::to_value(&metadata).unwrap();
                let bytes = encode_metadata(&metadata, format).unwrap();
                assert_eq!(bytes, encode_document(&document, format).unwrap());
                let text = String::from_utf8(bytes).unwrap();
                let parsed =
                    parse_source(Path::new(format.filename()), format, text.clone()).unwrap();
                assert_eq!(parsed.document, document);
                assert_eq!(parsed.metadata, metadata);
                assert!(text.ends_with('\n'));
                let mut keys = vec!["name"];
                let table_author = format == F::Toml && document["author"].is_object();
                if metadata.author.is_some() && !table_author {
                    keys.push("author");
                }
                if metadata.description.is_some() {
                    keys.push("description");
                }
                assert_order(format, &text, &keys);
                if table_author {
                    assert!(text.contains("[author]\nname = "));
                    assert!(text.find("[author]").unwrap() > text.find("name =").unwrap());
                }
                let result = append_dependencies(&parsed, &["../shared"]).unwrap();
                let mut expected = document;
                expected["dependencies"] = json!(["../shared"]);
                assert_eq!(
                    parse_source(Path::new(format.filename()), format, result.clone())
                        .unwrap()
                        .document,
                    expected
                );
                keys.push("dependencies");
                assert_order(format, &result, &keys);
            }
        }
    }
}

#[test]
fn preferred_root_order_and_lexical_extras_apply_to_complete_output() {
    let document = json!({
        "zulu":false, "answers":{}, "questions":{}, "dependencies":["../z","../a"],
        "description":"root description", "author":"Team", "name":"app",
        "$schema":"https://example.invalid/schema", "alpha":0
    });
    for format in F::ALL {
        let text = String::from_utf8(encode_document(&document, format).unwrap()).unwrap();
        let fields = if format == F::Toml {
            vec![
                "$schema",
                "name",
                "author",
                "description",
                "dependencies",
                "alpha",
                "zulu",
            ]
        } else {
            vec![
                "$schema",
                "name",
                "author",
                "description",
                "dependencies",
                "questions",
                "answers",
                "alpha",
                "zulu",
            ]
        };
        assert_order(format, &text, &fields);
        if format == F::Toml {
            assert!(text.find("[questions]").unwrap() < text.find("[answers]").unwrap());
            assert!(text.find("zulu =").unwrap() < text.find("[questions]").unwrap());
        }
        let parsed = parse_source(Path::new(format.filename()), format, text).unwrap();
        assert_eq!(parsed.document["dependencies"], json!(["../z", "../a"]));
    }
}

#[test]
fn alternative_root_orders_are_accepted_read_only_but_updates_converge() {
    for (format, variants) in [
        (
            F::Yaml,
            vec![
                "dependencies: ['../old']\ncustom: true\nname: app",
                "name: app\ncustom: true\ndependencies:\n- ../old",
            ],
        ),
        (
            F::Yml,
            vec![
                "{dependencies: ['../old'], custom: true, name: app}",
                "{name: app, dependencies: ['../old'], custom: true}",
            ],
        ),
        (
            F::Toml,
            vec![
                "dependencies=['../old']\ncustom=true\nname='app'",
                "name='app'\ncustom=true\ndependencies=['../old']",
            ],
        ),
        (
            F::Json,
            vec![
                r#"{"dependencies":["../old"],"custom":true,"name":"app"}"#,
                r#"{"name":"app","custom":true,"dependencies":["../old"]}"#,
            ],
        ),
        (
            F::Jsonc,
            vec![
                r#"{"dependencies":["../old"],"custom":true,"name":"app",}"#,
                "// comment\n{\"name\":\"app\",\"custom\":true,\"dependencies\":[\"../old\"]}",
            ],
        ),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(format.filename());
        let mut canonical = None;
        for source in variants {
            std::fs::write(&path, source).unwrap();
            let layer = hydragen::discover(directory.path())
                .unwrap()
                .load()
                .unwrap();
            assert_eq!(
                layer.document,
                json!({"name":"app","dependencies":["../old"],"custom":true})
            );
            assert_eq!(layer.source, source);
            assert_eq!(std::fs::read_to_string(&path).unwrap(), source);
            let candidate = append_dependencies(&layer, &["../new"]).unwrap();
            assert_order(format, &candidate, &["name", "dependencies", "custom"]);
            if let Some(expected) = &canonical {
                assert_eq!(&candidate, expected);
            }
            canonical = Some(candidate);
            assert_eq!(std::fs::read_to_string(&path).unwrap(), source);
            assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
        }
    }
}

#[test]
fn flexible_order_does_not_relax_invalid_content_duplicates_or_syntax() {
    for (format, sources) in [
        (
            F::Yaml,
            vec![
                "dependencies: []\nname: Invalid-Name",
                "dependencies: ['shared@latest']\nname: app",
                "description: '  '\nname: app",
                "name: app\nname: other",
                "dependencies: [\nname: app",
            ],
        ),
        (
            F::Yml,
            vec!["{name: app, name: other}", "{description: '  ', name: app}"],
        ),
        (
            F::Toml,
            vec![
                "dependencies=[]\nname='Invalid-Name'",
                "dependencies=['shared@latest']\nname='app'",
                "description='  '\nname='app'",
                "name='app'\nname='other'",
                "dependencies=[]\n[layer]\nname='nested-not-root'",
            ],
        ),
        (
            F::Json,
            vec![
                r#"{"dependencies":[],"name":"Invalid-Name"}"#,
                r#"{"description":"  ","name":"app"}"#,
                r#"{"name":"app","name":"other"}"#,
                r#"{"dependencies":[] "name":"app"}"#,
            ],
        ),
        (
            F::Jsonc,
            vec![
                r#"{"dependencies":["shared@latest"],"name":"app"}"#,
                r#"{"name":"app","name":"other"}"#,
            ],
        ),
    ] {
        for source in sources {
            assert!(
                parse_source(Path::new(format.filename()), format, source.into()).is_err(),
                "{source}"
            );
        }
    }
    let invalid: Value = json!({"dependencies":["shared@latest"],"name":"app"});
    for format in F::ALL {
        assert!(encode_document(&invalid, format).is_err());
    }
}
