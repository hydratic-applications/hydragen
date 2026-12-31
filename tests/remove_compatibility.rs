//! Compatibility is a removal prerequisite, not an unrelated metadata audit.
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use hydragen::LayerManifestFormat;
use serde_json::{Value, json};

const CURRENT_SUPPORT: &str = concat!("=", env!("CARGO_PKG_VERSION"));

fn run(directory: &Path, selection: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hydragen"))
        .current_dir(directory)
        .args(["remove", selection])
        .env("CI", "true")
        .env("FORCE_COLOR", "1")
        .output()
        .unwrap()
}

fn write(directory: &Path, document: &Value) {
    fs::create_dir_all(directory).unwrap();
    fs::write(directory.join("layer.json"), document.to_string()).unwrap();
}

#[test]
fn exact_selection_cannot_bypass_current_eligibility_or_interpret_later_content() {
    for declaration in [None, Some(json!("=99.0.0"))] {
        let root = tempfile::tempdir().unwrap();
        let mut document = json!({
            "name": false,
            "dependencies": ["./missing"],
            "questions": {"must-not-compile": {"$ref": "https://unavailable.invalid/schema"}},
            "answers": {"private": "do-not-print"}
        });
        if let Some(declaration) = declaration {
            document["hydragen"] = declaration;
        }
        write(root.path(), &document);
        let path = root.path().join("layer.json");
        let before = fs::read(&path).unwrap();
        let metadata = fs::metadata(&path).unwrap();

        let output = run(root.path(), "./missing");
        let error = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(1), "{error}");
        assert!(output.stdout.is_empty());
        assert!(error.contains("hydragen"), "{error}");
        assert!(error.contains("No files were changed."), "{error}");
        for absent in [
            "not an array",
            "must-not-compile",
            "do-not-print",
            "could not resolve",
            "Warning:",
            "Removed ",
        ] {
            assert!(!error.contains(absent), "{error}");
        }
        assert_eq!(fs::read(&path).unwrap(), before);
        assert_eq!(
            fs::metadata(&path).unwrap().modified().unwrap(),
            metadata.modified().unwrap()
        );
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }
}

#[test]
fn required_name_lookup_refuses_unsupported_source_but_exact_display_is_optional() {
    for selection in ["rules", "pub"] {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        let source_document = json!({
            "name": "rules", "hydragen": "=99.0.0",
            "questions": {"must-not-compile": {"type": "invalid"}}
        });
        write(&source, &source_document);
        let document = json!({
            "name": "app", "hydragen": CURRENT_SUPPORT,
            "dependencies": ["./source", "pub@1.0.0"],
            "answers": {"./source": {"q": "private"}}
        });
        write(root.path(), &document);
        let path = root.path().join("layer.json");
        let before = fs::read(&path).unwrap();
        let source_before = fs::read(source.join("layer.json")).unwrap();

        let refused = run(root.path(), selection);
        let error = String::from_utf8(refused.stderr).unwrap();
        assert_eq!(refused.status.code(), Some(1), "{error}");
        assert!(refused.stdout.is_empty());
        assert!(
            error.contains(&Path::new("source").join("layer.json").display().to_string()),
            "{error}"
        );
        assert!(error.contains("hydragen"), "{error}");
        assert!(error.contains("No files were changed."), "{error}");
        assert!(!error.contains("must-not-compile"), "{error}");
        assert_eq!(fs::read(&path).unwrap(), before);

        let removed = run(root.path(), "./source");
        assert!(removed.status.success(), "{removed:?}");
        assert!(removed.stderr.is_empty(), "{removed:?}");
        assert_eq!(removed.stdout, b"Removed ./source from app.\n");
        let actual: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(
            actual,
            json!({
                "name": "app", "hydragen": CURRENT_SUPPORT, "dependencies": ["pub@1.0.0"]
            })
        );
        assert_eq!(fs::read(source.join("layer.json")).unwrap(), source_before);
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 2);
    }
}

#[test]
fn compatible_removal_preserves_actual_declaration_and_unrelated_invalid_values() {
    for format in LayerManifestFormat::ALL {
        let root = tempfile::tempdir().unwrap();
        let document = json!({
            "name": false,
            "author": 42,
            "hydragen": ">=0.0.1 <0.2.0",
            "dependencies": ["./missing", "pub@1.0.0"],
            "questions": {"invalid": {"type": "not-a-type"}},
            "answers": {"legacy": {"private": [false, 0, ""]}},
            "extra": {"hydragen": "=99.0.0", "compatibility": "literal"}
        });
        // This deliberately invalid metadata must not pass through the strict
        // encoder merely to prepare the operation-specific removal fixture.
        let source = match format {
            LayerManifestFormat::Yaml | LayerManifestFormat::Yml => {
                serde_saphyr::to_string(&document).unwrap()
            }
            LayerManifestFormat::Toml => toml::to_string_pretty(&document).unwrap(),
            LayerManifestFormat::Json | LayerManifestFormat::Jsonc => document.to_string(),
        };
        let path = root.path().join(format.filename());
        fs::write(&path, source).unwrap();
        let output = run(root.path(), "./missing");
        assert!(output.status.success(), "{format}: {output:?}");
        assert!(output.stderr.is_empty(), "{format}: {output:?}");
        let written = fs::read_to_string(&path).unwrap();
        let observed: Value = match format {
            LayerManifestFormat::Yaml | LayerManifestFormat::Yml => {
                serde_saphyr::from_str(&written).unwrap()
            }
            LayerManifestFormat::Toml => {
                serde_json::to_value(toml::from_str::<toml::Value>(&written).unwrap()).unwrap()
            }
            LayerManifestFormat::Json | LayerManifestFormat::Jsonc => {
                serde_json::from_str(&written).unwrap()
            }
        };
        let mut expected = document;
        expected["dependencies"] = json!(["pub@1.0.0"]);
        assert_eq!(observed, expected, "{format}");
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }
}
