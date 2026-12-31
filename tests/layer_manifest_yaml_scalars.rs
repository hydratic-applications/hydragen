//! Unsupported YAML tags are rejected before their source type can be lost.

use std::fs;

use hydragen::{LayerManifestError, LayerManifestFormat as Format, discover};
use serde_json::{Value, json};

const YAML_FORMATS: [Format; 2] = [Format::Yaml, Format::Yml];
const CURRENT_SUPPORT: &str = concat!("=", env!("CARGO_PKG_VERSION"));
const BINARY_TAGS: [(&str, &str); 20] = [
    ("", "!!binary"),
    ("", "!<tag:yaml.org,2002:binary>"),
    ("%TAG !b! tag:yaml.org,2002:\n---\n", "!b!binary"),
    ("%TAG !b! tag:yaml.org,2002:bi\n---\n", "!b!nary"),
    ("%TAG !b! tag:yaml.org,\n---\n", "!b!2002:binary"),
    ("%TAG ! tag:yaml.org,2002:\n---\n", "!binary"),
    ("%TAG !! tag:yaml.org,2002:b\n---\n", "!!inary"),
    // Former local/legacy aliases remain rejected, now with migration guidance.
    // Their directive spellings must be checked after parser resolution too.
    ("", "!binary"),
    ("", "!<!binary>"),
    ("", "!<!!binary>"),
    ("", "!<tag:yaml.org,2002:!binary>"),
    ("%TAG !b! !\n---\n", "!b!binary"),
    ("%TAG !b! !bi\n---\n", "!b!nary"),
    ("%TAG !b! !!\n---\n", "!b!binary"),
    ("%TAG !b! !!bi\n---\n", "!b!nary"),
    ("%TAG !b! tag:yaml.org,2002:!\n---\n", "!b!binary"),
    ("%TAG !b! tag:yaml.org,2002:!bi\n---\n", "!b!nary"),
    ("%TAG !b! tag:yaml.org,\n---\n", "!b!2002:%21binary"),
    ("%TAG ! tag:yaml.org,2002:!\n---\n", "!binary"),
    ("%TAG !! !\n---\n", "!!binary"),
];

fn read(format: Format, text: &str) -> Result<Value, LayerManifestError> {
    let directory = tempfile::tempdir().unwrap();
    fs::write(directory.path().join(format.filename()), text).unwrap();
    discover(directory.path())
        .unwrap()
        .load()
        .map(|loaded| loaded.document)
}

fn positions(scalar: &str) -> [(&'static str, bool, String); 9] {
    [
        (
            "/name",
            false,
            format!("hydragen: '{CURRENT_SUPPORT}'\nname: {scalar}"),
        ),
        (
            "/author",
            false,
            format!("hydragen: '{CURRENT_SUPPORT}'\nname: root\nauthor: {scalar}"),
        ),
        (
            "/description",
            false,
            format!("hydragen: '{CURRENT_SUPPORT}'\nname: root\ndescription: {scalar}"),
        ),
        (
            "/extra",
            false,
            format!("hydragen: '{CURRENT_SUPPORT}'\nname: root\nextra: {scalar}"),
        ),
        (
            "/extra/nested",
            false,
            format!("hydragen: '{CURRENT_SUPPORT}'\nname: root\nextra: {{nested: {scalar}}}"),
        ),
        (
            "/extra/nested/0",
            false,
            format!("hydragen: '{CURRENT_SUPPORT}'\nname: root\nextra: {{nested: [{scalar}]}}"),
        ),
        (
            "",
            true,
            format!("hydragen: '{CURRENT_SUPPORT}'\nname: root\n? {scalar}\n: value"),
        ),
        (
            "/extra",
            true,
            format!("hydragen: '{CURRENT_SUPPORT}'\nname: root\nextra:\n  ? {scalar}\n  : value"),
        ),
        (
            "/extra/nested/0",
            true,
            format!(
                "hydragen: '{CURRENT_SUPPORT}'\nname: root\nextra:\n  nested:\n  - ? {scalar}\n    : value"
            ),
        ),
    ]
}

fn assert_binary_rejected(format: Format, text: &str) {
    let error = match read(format, text) {
        Err(error) => error,
        Ok(document) => panic!("{format}: expected binary rejection for {text:?}, got {document}"),
    };
    assert!(
        matches!(error, LayerManifestError::Decode { .. }),
        "{error}"
    );
    let message = error.to_string();
    assert!(message.contains(format.filename()), "{message}");
    assert!(
        message.contains("YAML binary tags are not supported"),
        "{text}\n{message}"
    );
    assert!(
        message.contains("line ") && message.contains("column "),
        "{message}"
    );
    assert!(message.contains("resolved tag "), "{message}");
    assert!(message.contains("!<tag:yaml.org,2002:str>"), "{message}");
}

#[test]
fn yaml_standard_binary_tags_still_decode_upstream_but_are_rejected_by_hydragen() {
    // Only the standard identities in the matrix retain binary semantics in
    // serde-saphyr 3. Hydragen rejects those as data and rejects legacy aliases too.
    for (prefix, tag) in &BINARY_TAGS[..7] {
        let text = format!("{prefix}name: {tag} SGVsbG8=");
        let document: Value = serde_saphyr::from_str(&text).unwrap();
        assert_eq!(document, json!({"name": "Hello"}), "{text}");
        for format in YAML_FORMATS {
            assert_binary_rejected(format, &text);
        }
    }
}

#[test]
fn yaml_binary_tags_reject_utf8_non_utf8_and_invalid_base64_at_every_position() {
    for format in YAML_FORMATS {
        for (prefix, tag) in BINARY_TAGS {
            for payload in [
                "SGVsbG8=", "8J+agA==", "bmFtZQ==", "/w==", "", "!!!", "null", "~",
            ] {
                for scalar in [format!("{tag} '{payload}'"), format!("{tag} \"{payload}\"")] {
                    for (_, _, text) in positions(&scalar) {
                        assert_binary_rejected(format, &format!("{prefix}{text}"));
                    }
                }
            }
            // Plain scalars are distinct from quoted scalars, but the resolved
            // binary tag rejects both. Empty/invalid payloads above stay quoted
            // so their rejection cannot be attributed to YAML syntax instead.
            for payload in ["SGVsbG8=", "8J+agA==", "/w=="] {
                for (_, _, text) in positions(&format!("{tag} {payload}")) {
                    assert_binary_rejected(format, &format!("{prefix}{text}"));
                }
            }
        }
    }
}

#[test]
fn yaml_binary_tags_reject_block_scalars_and_explicit_block_keys() {
    for format in YAML_FORMATS {
        for (prefix, tag) in BINARY_TAGS {
            for payload in ["SGVs\n  bG8=", "/w=="] {
                let scalar = format!("{tag} |\n  {payload}");
                for text in [
                    format!("name: {scalar}\n"),
                    format!("name: root\nauthor: {scalar}\n"),
                    format!("name: root\ndescription: {scalar}\n"),
                    format!("name: root\nextra: {scalar}\n"),
                    format!(
                        "name: root\nextra:\n  nested: {}\n",
                        scalar.replace('\n', "\n  ")
                    ),
                    format!(
                        "name: root\nextra:\n  nested:\n    - {}\n",
                        scalar.replace('\n', "\n    ")
                    ),
                    format!("name: root\n? {scalar}\n: value\n"),
                    format!(
                        "name: root\nextra:\n  ? {}\n  : value\n",
                        scalar.replace('\n', "\n  ")
                    ),
                    format!(
                        "name: root\nextra:\n  nested:\n    - ? {}\n      : value\n",
                        scalar.replace('\n', "\n      ")
                    ),
                ] {
                    assert_binary_rejected(format, &format!("{prefix}{text}"));
                }
            }
        }
    }
}

#[test]
fn yaml_binary_anchors_cannot_hide_tags_in_values_or_keys() {
    for format in YAML_FORMATS {
        for (prefix, tag) in BINARY_TAGS {
            for payload in ["SGVsbG8=", "/w=="] {
                for text in [
                    format!("extra: &data {tag} {payload}\nname: *data"),
                    format!(
                        "name: root\nextra: &data {tag} {payload}\nauthor: *data\ndescription: *data"
                    ),
                    format!("name: root\nextra: &data {tag} {payload}\ncopy: {{nested: [*data]}}"),
                    format!(
                        "name: root\nextra: &data {tag} {payload}\ncopy:\n  ? *data\n  : value"
                    ),
                    format!(
                        "name: root\nextra:\n  ? &data {tag} {payload}\n  : value\ncopy: [*data]"
                    ),
                ] {
                    assert_binary_rejected(format, &format!("{prefix}{text}"));
                }
            }
        }
    }
}

#[test]
fn yaml_binary_tag_rejection_does_not_change_ordinary_or_explicit_strings() {
    for format in YAML_FORMATS {
        for value in [
            "SGVsbG8=",
            "/w==",
            "!!binary SGVsbG8=",
            "tag:yaml.org,2002:binary",
            "!b!nary SGVsbG8=",
            "!binary SGVsbG8=",
            "tag:yaml.org,2002:!binary",
            "!<!!binary> SGVsbG8=",
            "!int 42",
            "!!str 123",
            "!str 123",
        ] {
            for scalar in [
                format!("'{value}'"),
                format!("\"{value}\""),
                format!("!!str '{value}'"),
                format!("!<tag:yaml.org,2002:str> '{value}'"),
                format!("! '{value}'"),
            ] {
                for (pointer, key, text) in positions(&scalar) {
                    // Keep arbitrary-string controls at every non-name position;
                    // at /name, content rejection must happen after decoding.
                    if pointer == "/name" {
                        assert!(
                            matches!(
                                read(format, &text),
                                Err(LayerManifestError::Metadata { .. })
                            ),
                            "{text}"
                        );
                        continue;
                    }
                    let document = read(format, &text).unwrap();
                    if key {
                        assert_eq!(document.pointer(pointer).unwrap()[value], "value");
                    } else {
                        assert_eq!(document.pointer(pointer), Some(&json!(value)));
                    }
                }
            }
        }
        let prefix = "%TAG !b! tag:yaml.org,2002:s\n---\n";
        let document = read(format, &format!("{prefix}hydragen: '{CURRENT_SUPPORT}'\nname: root\nauthor: &data !b!tr SGVsbG8=\ndescription: *data\nextra:\n  ? *data\n  : /w==")).unwrap();
        assert_eq!(
            document,
            json!({"hydragen":CURRENT_SUPPORT, "name":"root", "author":"SGVsbG8=", "description":"SGVsbG8=", "extra":{"SGVsbG8=":"/w=="}})
        );
        let document = read(format, "# !!binary SGVsbG8=\nhydragen: '=0.0.1'\nname: root\nauthor: |-\n  !!binary SGVsbG8=\nextra: >-\n  !<tag:yaml.org,2002:binary> /w==\n").unwrap();
        assert_eq!(document["author"], "!!binary SGVsbG8=");
        assert_eq!(document["extra"], "!<tag:yaml.org,2002:binary> /w==");
        let document = read(
            format,
            "name: root\nextra: |-\n  !int 42\n  !!str 123\nhydragen: '=0.0.1'\n",
        )
        .unwrap();
        assert_eq!(document["extra"], "!int 42\n!!str 123");
    }
}

#[test]
fn yaml_local_and_legacy_integer_tags_require_explicit_migration() {
    let tags = [
        ("", "!int"),
        ("", "!<!int>"),
        ("", "!<!!int>"),
        ("", "!<tag:yaml.org,2002:!int>"),
        ("%TAG !i! !\n---\n", "!i!int"),
        ("%TAG !i! tag:yaml.org,2002:!i\n---\n", "!i!nt"),
    ];
    for format in YAML_FORMATS {
        for (prefix, tag) in tags {
            for scalar in [
                "0X2A",
                "18_446_744_073_709_551_616",
                "-0X8000000000000001",
                "0b10000000000000000000000000000000000000000000000000000000000000000",
            ] {
                for spelling in [format!("{tag} {scalar}"), format!("{tag} '{scalar}'")] {
                    for (_, _, text) in positions(&spelling) {
                        let error = read(format, &format!("{prefix}{text}")).unwrap_err();
                        assert!(
                            matches!(error, LayerManifestError::Decode { .. }),
                            "{error}"
                        );
                        assert!(
                            error.to_string().contains("local or legacy type alias")
                                && error.to_string().contains("!<tag:yaml.org,2002:int>")
                                && error.to_string().contains("line ")
                                && error.to_string().contains("column "),
                            "{error}"
                        );
                    }
                }
            }
            let error = read(
                format,
                &format!("{prefix}extra: &number {tag} '0X10000000000000000'\nname: *number"),
            )
            .unwrap_err();
            assert!(
                matches!(error, LayerManifestError::Decode { .. }),
                "{error}"
            );
            assert!(
                error.to_string().contains("local or legacy type alias"),
                "{error}"
            );
            // Expanded standard tags remain unambiguous under every directive
            // in this migration matrix. Loading never edits the source file.
            let migrated = format!(
                "{prefix}name: root\nextra: !<tag:yaml.org,2002:int> '0X2A'\nhydragen: '{CURRENT_SUPPORT}'\n"
            );
            assert_eq!(read(format, &migrated).unwrap()["extra"], 42);
        }
    }
}

#[test]
fn yaml_known_legacy_types_reject_with_resolved_identity_and_standard_correction() {
    for format in YAML_FORMATS {
        for (kind, payload) in [
            ("str", "'123'"),
            ("int", "'42'"),
            ("bool", "'true'"),
            ("float", "'1.5'"),
            ("null", "'null'"),
            ("timestamp", "'2026-12-28'"),
            ("seq", "[one, two]"),
            ("map", "{key: value}"),
        ] {
            for (prefix, tag, identity) in [
                ("".to_owned(), format!("!{kind}"), format!("!{kind}")),
                ("".to_owned(), format!("!<!{kind}>"), format!("!{kind}")),
                ("".to_owned(), format!("!<!!{kind}>"), format!("!!{kind}")),
                (
                    "".to_owned(),
                    format!("!<tag:yaml.org,2002:!{kind}>"),
                    format!("tag:yaml.org,2002:!{kind}"),
                ),
                (
                    "%TAG !! tag:yaml.org,2002:!\n---\n".to_owned(),
                    format!("!!{kind}"),
                    format!("tag:yaml.org,2002:!{kind}"),
                ),
            ] {
                let text = format!("{prefix}name: root\nextra: {tag} {payload}\n");
                let error = read(format, &text).unwrap_err();
                assert!(
                    matches!(error, LayerManifestError::Decode { .. }),
                    "{error}"
                );
                let message = error.to_string();
                for expected in [
                    format!("YAML tag {identity} is a local or legacy type alias"),
                    format!("!<tag:yaml.org,2002:{kind}>"),
                    format!("at line {}, column ", prefix.lines().count() + 2),
                ] {
                    assert!(message.contains(&expected), "{text}\n{message}");
                }
            }
        }
        // Tags on collection roots are inspected too, before content validation.
        for text in ["!map {name: root}", "name: root\nextra: !seq [one]"] {
            let error = read(format, text).unwrap_err();
            assert!(
                error.to_string().contains("local or legacy type alias"),
                "{error}"
            );
        }
    }
}

#[test]
fn yaml_legacy_string_tags_reject_keys_anchors_and_block_values_without_rewriting() {
    for format in YAML_FORMATS {
        for tag in ["!str", "!<!!str>", "!<tag:yaml.org,2002:!str>"] {
            for (_, _, text) in positions(&format!("{tag} '123'")) {
                let error = read(format, &text).unwrap_err();
                assert!(
                    matches!(error, LayerManifestError::Decode { .. }),
                    "{error}"
                );
                assert!(
                    error.to_string().contains("!<tag:yaml.org,2002:str>"),
                    "{error}"
                );
            }
            for text in [
                format!("name: root\nextra: &text {tag} '123'\nauthor: *text"),
                format!("name: root\nextra: &text {tag} '123'\ncopy: {{ *text: value }}"),
                format!("name: root\nextra: {tag} |-\n  !int 123\n"),
            ] {
                let directory = tempfile::tempdir().unwrap();
                let path = directory.path().join(format.filename());
                fs::write(&path, &text).unwrap();
                let error = discover(directory.path()).unwrap().load().unwrap_err();
                assert!(
                    matches!(error, LayerManifestError::Decode { .. }),
                    "{error}"
                );
                assert!(
                    error.to_string().contains("local or legacy type alias"),
                    "{error}"
                );
                assert_eq!(fs::read_to_string(path).unwrap(), text);
            }
        }
    }
}

#[test]
fn yaml_tag_directives_take_precedence_over_conventional_handle_spellings() {
    for format in YAML_FORMATS {
        for (prefix, int, string) in [
            ("%TAG ! tag:yaml.org,2002:\n---\n", "!int", "!str"),
            ("%TAG !t! tag:yaml.org,2002:\n---\n", "!t!int", "!t!str"),
            (
                "%TAG !i! tag:yaml.org,2002:i\n%TAG !s! tag:yaml.org,2002:s\n---\n",
                "!i!nt",
                "!s!tr",
            ),
            (
                "%TAG !t! tag:yaml.org,\n---\n",
                "!t!2002:int",
                "!t!2002:str",
            ),
        ] {
            let text = format!(
                "{prefix}name: root\nextra: &number {int} '0X2A'\ncopy: [*number]\nauthor: &text {string} 123\ndescription: *text\nkeys:\n  ? {string} 123\n  : value\nhydragen: '{CURRENT_SUPPORT}'\n"
            );
            assert_eq!(
                read(format, &text).unwrap(),
                json!({"name":"root","extra":42,"copy":[42],"author":"123","description":"123","keys":{"123":"value"},"hydragen":CURRENT_SUPPORT})
            );
            let error = read(
                format,
                &format!("{prefix}name: root\nextra: {int} '18446744073709551616'"),
            )
            .unwrap_err();
            assert!(error.to_string().contains("i64/u64 range"), "{error}");
            let error = read(
                format,
                &format!("{prefix}name: root\n? {int} '42'\n: value"),
            )
            .unwrap_err();
            assert!(error.to_string().contains("string object key"), "{error}");
        }
        for prefix in ["%TAG !! !\n---\n", "%TAG !! tag:yaml.org,2002:!\n---\n"] {
            let error =
                read(format, &format!("{prefix}name: root\nextra: !!int '42'")).unwrap_err();
            assert!(
                error.to_string().contains("local or legacy type alias"),
                "{error}"
            );
            assert!(
                error.to_string().contains("!<tag:yaml.org,2002:int>"),
                "{error}"
            );
            // Following the correction works even though `!!` remains rebound.
            let text = format!(
                "{prefix}name: root\nextra: !<tag:yaml.org,2002:int> '42'\nhydragen: '{CURRENT_SUPPORT}'\n"
            );
            assert_eq!(read(format, &text).unwrap()["extra"], 42);
        }
        for (prefix, tag) in [
            ("%TAG !! tag:example.invalid,2026:\n---\n", "!!int"),
            ("%TAG ! tag:example.invalid,2026:\n---\n", "!str"),
            ("", "!custom"),
        ] {
            let error =
                read(format, &format!("{prefix}name: root\nextra: {tag} '42'")).unwrap_err();
            assert!(
                matches!(error, LayerManifestError::Decode { .. }),
                "{error}"
            );
            assert!(error.to_string().contains("unsupported tag"), "{error}");
        }
    }
}

#[test]
fn yaml_scalar_checks_preserve_deep_data_and_parser_limits() {
    for format in YAML_FORMATS {
        let opening = "[{nested: ".repeat(20);
        let closing = "}]".repeat(20);
        let document = read(
            format,
            &format!(
                "hydragen: '{CURRENT_SUPPORT}'\nname: root\nextra: {opening}!!str 0X10000000000000000{closing}"
            ),
        )
        .unwrap();
        let pointer = format!("/extra{}", "/0/nested".repeat(20));
        assert_eq!(
            document.pointer(&pointer),
            Some(&json!("0X10000000000000000"))
        );
        let error = read(
            format,
            &format!("name: root\nextra: {opening}0X10000000000000000{closing}"),
        )
        .unwrap_err();
        assert!(error.to_string().contains("i64/u64 range"), "{error}");
        assert_binary_rejected(
            format,
            &format!("name: root\nextra: {opening}!!binary SGVsbG8={closing}"),
        );

        let depth = serde_saphyr::Budget::default().max_depth + 1;
        let error = read(
            format,
            &format!(
                "name: root\nextra: {}text{}",
                "[".repeat(depth),
                "]".repeat(depth)
            ),
        )
        .unwrap_err();
        assert!(error.to_string().contains("depth"), "{error}");
        assert!(matches!(
            read(
                format,
                "hydragen: '=0.1.0'\nname: root\nextra: &cycle [*cycle]"
            ),
            Err(LayerManifestError::Decode { .. })
        ));
        let excessive_aliases = format!(
            "hydragen: '=0.1.0'\nname: root\ntext: &text quoted\nextra: [{}]",
            vec!["*text"; 101].join(", ")
        );
        assert!(matches!(
            read(format, &excessive_aliases),
            Err(LayerManifestError::Decode { .. })
        ));
    }
}
