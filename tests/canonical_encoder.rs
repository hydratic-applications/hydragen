use std::path::Path;

use hydragen::layer_manifest::{
    EncodeError, LayerManifestFormat as F, encode_document, parse_source,
};
use serde_json::{Value, json};

fn encode(document: &Value, format: F) -> String {
    let text = String::from_utf8(encode_document(document, format).unwrap()).unwrap();
    let loaded = parse_source(Path::new(format.filename()), format, text.clone()).unwrap();
    assert_eq!(loaded.document, *document, "{format}: {text}");
    assert_eq!(
        encode_document(&loaded.document, format).unwrap(),
        text.as_bytes()
    );
    assert!(text.ends_with('\n'));
    assert!(!text.contains('\r'));
    text
}

#[test]
fn yaml_layer_answers_use_visibly_nested_native_blocks() {
    let document = json!({
        "hydragen":"=0.0.1", "name":"app",
        "dependencies":["../layer-a"],
        "answers":{"../layer-a":{"button_variant":"primary"}}
    });
    for format in [F::Yaml, F::Yml] {
        assert_eq!(
            encode(&document, format),
            "name: app\nhydragen: =0.0.1\ndependencies:\n  - ../layer-a\nanswers:\n  ../layer-a:\n    button_variant: primary\n"
        );
    }
}

#[test]
fn root_author_order_is_special_but_nested_author_named_objects_are_lexical() {
    let document = json!({
        "hydragen":"=0.0.1", "name":"app",
        "author":{
            "name":"Alex", "email":"a@example.invalid", "url":"urn:example:author",
            "zeta":false, "alpha":0
        },
        "extra":{"author":{"name":true,"email":false,"url":0},"z":1,"a":2}
    });
    assert_eq!(
        encode(&document, F::Json),
        "{\n  \"name\": \"app\",\n  \"author\": {\n    \"name\": \"Alex\",\n    \"email\": \"a@example.invalid\",\n    \"url\": \"urn:example:author\",\n    \"alpha\": 0,\n    \"zeta\": false\n  },\n  \"hydragen\": \"=0.0.1\",\n  \"extra\": {\n    \"a\": 2,\n    \"author\": {\n      \"email\": false,\n      \"name\": true,\n      \"url\": 0\n    },\n    \"z\": 1\n  }\n}\n"
    );
    assert_eq!(
        encode(&document, F::Yaml),
        "name: app\nauthor:\n  name: Alex\n  email: a@example.invalid\n  url: urn:example:author\n  alpha: 0\n  zeta: false\nhydragen: =0.0.1\nextra:\n  a: 2\n  author:\n    email: false\n    name: true\n    url: 0\n  z: 1\n"
    );
    assert_eq!(
        encode(&document, F::Toml),
        "name = \"app\"\nhydragen = \"=0.0.1\"\n\n[author]\nname = \"Alex\"\nemail = \"a@example.invalid\"\nurl = \"urn:example:author\"\nalpha = 0\nzeta = false\n\n[extra]\na = 2\nz = 1\n\n[extra.author]\nemail = false\nname = true\nurl = 0\n"
    );
}

#[test]
fn source_schema_aliases_literal_keys_and_array_order_are_data_not_normalization_targets() {
    let document = json!({
        "$schema":"https://example.invalid/no-fetch",
        "hydragen":"=0.0.1",
        "name":"app",
        "dependencies":["source@1.0.0"],
        "questions":{
            "variant":{
                "prompt":"Choose a variant", "choices":["zulu","alpha"],
                "default":"zulu", "optional":true,
                "examples":[{"prompt":"literal","choices":[false,true],"optional":"literal"}]
            }
        },
        "answers":{"source":{"value":{"prompt":"literal","choices":[3,1],"optional":false}}},
        "extra":{"author":{"url":false,"name":0},"values":[{"z":0,"a":1},false,{},[]]}
    });
    for format in F::ALL {
        encode(&document, format);
    }
}

#[test]
fn native_scalar_escaping_preserves_falsy_empty_multiline_special_keys_and_controls() {
    let mut values = json!({
        "false":false, "zero":0, "fraction":1.25, "empty string":"",
        "empty map":{}, "empty list":[], "null":null,
        "mixed":[null,false,0,1.25,"",{},[],{"a":[true,"x"]}],
        "looks typed":["true","false","null","~","123","1.25","2026-12-26","yes","no"],
        "multiline":"line one\nline two\n\n",
        "crlf payload":"one\r\ntwo\rthree\n",
        "punctuation":"quotes \" ' and \\slash : # [ ] { }",
        "scoped/key.with spaces":"配置 🦀",
        "author":{"name":"literal name","email":"not contact metadata","url":"relative"}
    });
    let controls =
        "\0\u{1}\u{7}\t\n\r\u{1f}\u{7f}\u{85}\u{9f}\u{2028}\u{2029}\u{feff}\u{fffe}\u{ffff}";
    values["controls"] = json!(controls);
    values[controls] = json!("control key");
    for format in [F::Yaml, F::Yml, F::Json, F::Jsonc] {
        encode(
            &json!({"hydragen":"=0.0.1", "name":"app","dependencies":["source@1.0.0"],"answers":{"source":{"value":values}}}),
            format,
        );
    }
}

#[test]
fn toml_native_tables_keep_description_dependencies_and_extra_scalars_at_root() {
    let document = json!({
        "hydragen":"=0.0.1", "name":"app", "author":{"url":"urn:example:author","name":"Alex","email":"a@example.invalid"},
        "description":"root description", "dependencies":["../z","../a"],
        "questions":{}, "answers":{"../z":{"empty":{},"mixed":[false,1,"",{},[1.5,true]]}},
        "extra":true, "items":[{"nested":{}},{"nested":{"flag":false}}]
    });
    let text = encode(&document, F::Toml);
    assert!(text.starts_with(
        "name = \"app\"\ndescription = \"root description\"\nhydragen = \"=0.0.1\"\ndependencies = [\n    \"../z\",\n    \"../a\",\n]\nextra = true\n\n[author]\nname = \"Alex\"\nemail = \"a@example.invalid\"\nurl = \"urn:example:author\"\n"
    ), "{text}");
    assert!(text.contains("[questions]\n"));
    assert!(text.contains("[answers.\"../z\".empty]\n"));
    assert!(text.contains("[[items]]\n"));
    assert!(!text.contains("author = {"));
}

#[test]
fn toml_standard_pretty_handles_empty_singleton_mixed_nested_and_object_arrays() {
    for value in [
        json!([]),
        json!([false]),
        json!([true, false]),
        json!([{}, {}]),
        json!([[{}], [], [1, true]]),
        json!([false, 1, "", {}, [1.5, true]]),
        json!({"empty":{},"arrays":[[],{},[{"empty":{}}]]}),
        json!({"multiline":"a\nb\n","control":"a\0\u{85}\u{2028}b","crlf":"a\r\nb"}),
    ] {
        encode(
            &json!({"hydragen":"=0.0.1", "name":"app","dependencies":["source@1.0.0"],"answers":{"source":{"value":value}}}),
            F::Toml,
        );
    }
}

#[test]
fn numeric_boundaries_preserve_exact_json_number_representations() {
    let mut numbers = vec![json!(i64::MIN), json!(i64::MAX)];
    for number in [
        f64::MAX,
        f64::MIN,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
        -f64::from_bits(1),
        0.0,
        -0.0,
    ] {
        numbers.push(Value::Number(
            serde_json::Number::from_f64(number).expect("finite f64 is JSON-representable"),
        ));
    }
    for format in F::ALL {
        for number in &numbers {
            let text = encode(
                &json!({"hydragen":"=0.0.1", "name":"app","extra":number}),
                format,
            );
            let decoded = parse_source(Path::new(format.filename()), format, text).unwrap();
            assert_eq!(&decoded.document["extra"], number, "{format}: {number}");
            // Number equality alone does not distinguish the sign of zero.
            // Preserve the exact floating-point bits, including signed zero.
            if number.as_number().unwrap().is_f64() {
                assert_eq!(
                    decoded.document["extra"].as_f64().unwrap().to_bits(),
                    number.as_f64().unwrap().to_bits(),
                    "{format}: {number}"
                );
            }
        }
    }
    for format in [F::Yaml, F::Yml, F::Json, F::Jsonc] {
        encode(
            &json!({"hydragen":"=0.0.1", "name":"app","extra":u64::MAX}),
            format,
        );
    }
    assert!(matches!(
        encode_document(
            &json!({"hydragen":"=0.0.1", "name":"app","extra":u64::MAX}),
            F::Toml
        ),
        Err(EncodeError::Serialization {
            format: F::Toml,
            ..
        })
    ));
}

#[test]
fn unsupported_toml_values_fail_without_coercion_or_partial_candidates() {
    for value in [Value::Null, json!({"nested":[null]}), json!(u64::MAX)] {
        assert!(matches!(
            encode_document(
                &json!({"hydragen":"=0.0.1", "name":"app","extra":value}),
                F::Toml
            ),
            Err(EncodeError::Serialization {
                format: F::Toml,
                ..
            })
        ));
    }
}

#[test]
fn complete_validation_precedes_serialization_and_compiles_authored_questions() {
    for document in [
        json!({"hydragen":"=0.1.0", "name":"Invalid-Name","extra":null}),
        json!({"hydragen":"=0.1.0", "name":"app","dependencies":["bare-name"]}),
        json!({"hydragen":"=0.1.0", "name":"app","author":{"name":"Alex","email":"invalid"}}),
        json!({"hydragen":"=0.1.0", "name":"app","questions":{"q":{"type":"not-a-json-schema-type"}}}),
    ] {
        for format in F::ALL {
            assert!(matches!(
                encode_document(&document, format),
                Err(EncodeError::Metadata(_))
            ));
        }
    }
}
