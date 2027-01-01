//! The approved JSONC limit counts containers, not object-property frames.

use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use hydragen::layer_manifest::schema;
use hydragen::{
    LayerManifestError, LayerManifestFormat, LoadedLayerManifest, compatibility, discover,
};
use serde_json::Value;

#[derive(Clone, Copy)]
enum Container {
    Array,
    Object,
}

fn containers(count: usize, shape: usize) -> Vec<Container> {
    (0..count)
        .map(|index| match shape {
            0 => Container::Array,
            1 => Container::Object,
            _ if index % 2 == 0 => Container::Array,
            _ => Container::Object,
        })
        .collect()
}

/// Build source directly, without recursive Value construction or serialization.
/// Return the opening byte position of every container for location assertions.
fn nested_source(kinds: &[Container], empty: bool) -> (String, Vec<usize>) {
    let mut text = String::new();
    let mut openings = Vec::new();
    for (index, kind) in kinds.iter().enumerate() {
        openings.push(text.len());
        text.push_str(match kind {
            Container::Array => "[",
            Container::Object if empty && index + 1 == kinds.len() => "{",
            Container::Object => "{\"k\":",
        });
    }
    if !empty {
        text.push_str("42");
    }
    for kind in kinds.iter().rev() {
        text.push(match kind {
            Container::Array => ']',
            Container::Object => '}',
        });
    }
    (text, openings)
}

fn manifest_source(kinds: &[Container], empty: bool) -> (String, usize) {
    let prefix = concat!(
        "// containers include the root\n{\"name\":\"depth\",\"hydragen\":\"=",
        env!("CARGO_PKG_VERSION"),
        "\",\n\"extra\":"
    );
    let (nested, openings) = nested_source(kinds, empty);
    let last_opening = prefix.len() + openings.last().unwrap();
    (format!("{prefix}{nested}}}\n"), last_opening)
}

fn load_unchanged(text: &str) -> Result<LoadedLayerManifest, LayerManifestError> {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("layer.jsonc");
    fs::write(&path, text).unwrap();
    let result = discover(directory.path()).unwrap().load();
    assert_eq!(fs::read_to_string(&path).unwrap(), text);
    result
}

/// Keep test-only inspection and destruction off the recursive serde Value path.
fn discard_document(document: Value) {
    let mut pending = vec![document];
    while let Some(value) = pending.pop() {
        match value {
            Value::Array(values) => pending.extend(values),
            Value::Object(values) => pending.extend(values.into_values()),
            _ => {}
        }
    }
}

fn assert_accepted(text: &str, kinds: &[Container], empty: bool) {
    let mut loaded = load_unchanged(text).expect("containers within the limit must load");
    assert_eq!(loaded.metadata.name, "depth");
    assert_eq!(loaded.source, text);
    assert_payload(loaded.document.get("extra").unwrap(), kinds, empty);
    discard_document(std::mem::take(&mut loaded.document));
}

fn assert_payload(mut value: &Value, kinds: &[Container], empty: bool) {
    for (index, kind) in kinds.iter().enumerate() {
        let empty_leaf = empty && index + 1 == kinds.len();
        match kind {
            Container::Array => {
                let array = value.as_array().expect("array type must be preserved");
                assert_eq!(array.len(), usize::from(!empty_leaf));
                if !empty_leaf {
                    value = &array[0];
                }
            }
            Container::Object => {
                let object = value.as_object().expect("object type must be preserved");
                assert_eq!(object.len(), usize::from(!empty_leaf));
                if !empty_leaf {
                    value = object.get("k").unwrap();
                }
            }
        }
    }
    if !empty {
        assert_eq!(value.as_u64(), Some(42));
    }
}

fn rejected(text: &str) -> LayerManifestError {
    match load_unchanged(text) {
        Err(error) => error,
        Ok(mut loaded) => {
            discard_document(std::mem::take(&mut loaded.document));
            panic!("expected rejection, not a successfully loaded layer manifest");
        }
    }
}

fn assert_depth_error(text: &str, opening: usize) {
    let LayerManifestError::Decode {
        path,
        format,
        message,
    } = rejected(text)
    else {
        panic!("excess containers must fail decoding, not content validation");
    };
    assert_eq!(path.file_name().unwrap(), "layer.jsonc");
    assert_eq!(format, LayerManifestFormat::Jsonc);
    let preceding = &text[..opening];
    let line = preceding.bytes().filter(|byte| *byte == b'\n').count() + 1;
    let column = preceding.rsplit('\n').next().unwrap().chars().count() + 1;
    assert!(
        message.contains("Maximum nesting depth exceeded"),
        "{message}"
    );
    assert!(
        message.contains(&format!("on line {line} column {column}")),
        "{message}"
    );
}

fn on_loader_stack(test: impl FnOnce() + Send + 'static) {
    // The library still recursively converts the bounded parser AST. Give that
    // work an explicit stack; fixture generation, assertions and Value cleanup
    // above stay iterative rather than adding their own recursion at depth 512.
    std::thread::Builder::new()
        .name("jsonc-depth-loader".into())
        .stack_size(8 * 1024 * 1024)
        .spawn(test)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn jsonc_depth_scalar_leaves_count_arrays_objects_and_mixed_containers() {
    on_loader_stack(|| {
        for shape in 0..3 {
            let kinds = containers(511, shape); // Root plus descendants is 512.
            let (text, _) = manifest_source(&kinds, false);
            assert_accepted(&text, &kinds, false);
            let (text, opening) = manifest_source(&containers(512, shape), false);
            assert_depth_error(&text, opening);
        }
    });
}

#[test]
fn jsonc_depth_empty_leaves_use_the_same_512_container_boundary() {
    on_loader_stack(|| {
        for shape in 0..3 {
            let kinds = containers(511, shape);
            let (text, _) = manifest_source(&kinds, true);
            assert_accepted(&text, &kinds, true);
            let (text, opening) = manifest_source(&containers(512, shape), true);
            assert_depth_error(&text, opening);
        }
    });
}

#[test]
fn jsonc_depth_object_properties_do_not_spend_container_depth() {
    on_loader_stack(|| {
        // The old range-stack accounting rejected this 257-container layer
        // manifest: root/property frames plus 256 {"k":...} pairs exceeded 512.
        let kinds = containers(256, 1);
        let (text, _) = manifest_source(&kinds, false);
        assert_accepted(&text, &kinds, false);
    });
}

#[test]
fn jsonc_depth_invalid_roots_remain_rejected_with_stage_specific_attribution() {
    on_loader_stack(|| {
        for empty in [false, true] {
            let (text, _) = nested_source(&containers(512, 0), empty);
            let LayerManifestError::Compatibility {
                path,
                source: compatibility::Error::Schema(schema::Error::Content(violation)),
                ..
            } = rejected(&text)
            else {
                panic!(
                    "an in-budget array root must fail the early compatibility-envelope type check"
                );
            };
            assert_eq!(path.file_name().unwrap(), "layer.jsonc");
            assert_eq!(violation.instance_path, "");
            assert_eq!(violation.keyword, "type");
            assert_eq!(violation.kind, schema::ViolationKind::Type);
            let (text, openings) = nested_source(&containers(513, 0), empty);
            assert_depth_error(&text, *openings.last().unwrap());
        }
    });
}

fn bounded_cli_add(destination: &Path, capture: &Path) -> Output {
    let stdout_path = capture.join("stdout");
    let stderr_path = capture.join("stderr");
    // File-backed capture cannot fill a pipe while the parent polls. These
    // fixed, questionless invocations produce only compact results/diagnostics.
    let mut child = Command::new(env!("CARGO_BIN_EXE_hydragen"))
        .args(["--non-interactive", "add", "../source"])
        .current_dir(destination)
        .env("CI", "true")
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .stdout(fs::File::create(&stdout_path).unwrap())
        .stderr(fs::File::create(&stderr_path).unwrap())
        .spawn()
        .expect("start the real CLI with its normal process stack");
    let deadline = Instant::now() + Duration::from_secs(10);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(10));
            }
            result => {
                let kill = child.kill();
                let reaped = child.wait();
                panic!(
                    "CLI exceeded its deadline or could not be polled: {result:?}; kill={kill:?}; reap={reaped:?}"
                );
            }
        }
    };
    Output {
        status,
        stdout: fs::read(stdout_path).unwrap(),
        stderr: fs::read(stderr_path).unwrap(),
    }
}

fn directory_entries(directory: &Path) -> Vec<std::ffi::OsString> {
    let mut entries: Vec<_> = fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    entries.sort();
    entries
}

#[test]
fn jsonc_depth_real_cli_add_uses_the_default_stack_at_512_and_rejects_513_without_writes() {
    // Unlike the library tests above, the CLI is a normal executable child:
    // no larger-stack worker, stack-size setting, or shell stack adjustment.
    for (shape, empty) in [(1, false), (2, true)] {
        for depth in [512, 513] {
            let directory = tempfile::tempdir().unwrap();
            let destination = directory.path().join("app");
            let source = directory.path().join("source");
            fs::create_dir(&destination).unwrap();
            fs::create_dir(&source).unwrap();
            let destination_path = destination.join("layer.json");
            let original_destination = b"{\"name\":\"app\",\"hydragen\":\"=0.0.1\"}\n";
            fs::write(&destination_path, original_destination).unwrap();
            let (text, _) = manifest_source(&containers(depth - 1, shape), empty);
            let source_path = source.join("layer.jsonc");
            fs::write(&source_path, &text).unwrap();
            let original_destination_entries = directory_entries(&destination);
            let original_source_entries = directory_entries(&source);

            let output = bounded_cli_add(&destination, directory.path());
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(
                fs::read(&source_path).unwrap(),
                text.as_bytes(),
                "source changed: shape={shape}, empty={empty}, depth={depth}"
            );
            if depth == 512 {
                assert_eq!(
                    output.status.code(),
                    Some(0),
                    "default-stack CLI failed or crashed: shape={shape}, empty={empty}, depth={depth}, status={:?}\nstdout={stdout}\nstderr={stderr}",
                    output.status
                );
                assert!(
                    stdout.contains("Added ../source (depth) to app."),
                    "{stdout}"
                );
                let document: Value =
                    serde_json::from_slice(&fs::read(&destination_path).unwrap()).unwrap();
                assert_eq!(
                    document,
                    serde_json::json!({"name":"app","hydragen":"=0.0.1","dependencies":["../source"]})
                );
            } else {
                // A normal usage failure is required, not a signal/abort or
                // platform crash exit code disguised as an expected error.
                assert_eq!(
                    output.status.code(),
                    Some(1),
                    "default-stack CLI did not report a normal decode failure: shape={shape}, empty={empty}, status={:?}\nstdout={stdout}\nstderr={stderr}",
                    output.status
                );
                assert!(output.stdout.is_empty(), "{stdout}");
                for expected in [
                    "layer.jsonc",
                    "Maximum nesting depth exceeded",
                    "line ",
                    "column ",
                ] {
                    assert!(stderr.contains(expected), "{stderr}");
                }
                assert_eq!(
                    fs::read(&destination_path).unwrap(),
                    original_destination.as_slice(),
                    "excess-depth failure changed the destination"
                );
                assert_eq!(
                    directory_entries(&destination),
                    original_destination_entries,
                    "excess-depth failure left destination artifacts"
                );
                assert_eq!(
                    directory_entries(&source),
                    original_source_entries,
                    "excess-depth failure left source artifacts"
                );
            }
        }
    }
}

#[test]
fn jsonc_depth_real_cli_add_canonicalizes_deep_destinations_on_the_default_stack() {
    for (shape, empty) in [(1, false), (2, true)] {
        for depth in [512, 513] {
            let directory = tempfile::tempdir().unwrap();
            let destination = directory.path().join("app");
            let source = directory.path().join("source");
            fs::create_dir(&destination).unwrap();
            fs::create_dir(&source).unwrap();
            let destination_path = destination.join("layer.jsonc");
            let kinds = containers(depth - 1, shape);
            let (original_destination, _) = manifest_source(&kinds, empty);
            fs::write(&destination_path, &original_destination).unwrap();
            let source_path = source.join("layer.json");
            let original_source = b"{\"name\":\"dependency\",\"hydragen\":\"=0.0.1\"}\n";
            fs::write(&source_path, original_source).unwrap();
            let original_destination_entries = directory_entries(&destination);
            let original_source_entries = directory_entries(&source);

            let output = bounded_cli_add(&destination, directory.path());
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(fs::read(&source_path).unwrap(), original_source.as_slice());
            let written = fs::read(&destination_path).unwrap();
            if depth == 512 {
                assert_eq!(
                    output.status.code(),
                    Some(0),
                    "default-stack CLI failed or crashed while updating a deep destination: shape={shape}, empty={empty}, status={:?}\nstdout={stdout}\nstderr={stderr}",
                    output.status
                );
                assert!(
                    stdout.contains("Added ../source (dependency) to depth."),
                    "{stdout}"
                );
                assert_ne!(written, original_destination.as_bytes());
                // Only the verification loader uses the larger test stack.
                // The completed child above already had to load, validate,
                // serialize, reparse, replace and drop its own deep data using
                // the executable's normal stack, without a retry or override.
                on_loader_stack(move || {
                    let mut loaded = discover(&destination)
                        .unwrap()
                        .load()
                        .expect("the CLI must write a valid destination");
                    assert_eq!(loaded.metadata.name, "depth");
                    assert_eq!(
                        loaded.document["dependencies"],
                        serde_json::json!(["../source"])
                    );
                    assert_payload(loaded.document.get("extra").unwrap(), &kinds, empty);
                    discard_document(std::mem::take(&mut loaded.document));
                });
            } else {
                assert_eq!(
                    output.status.code(),
                    Some(1),
                    "deep destination must produce a normal decode error, not a crash: shape={shape}, empty={empty}, status={:?}\nstdout={stdout}\nstderr={stderr}",
                    output.status
                );
                assert!(output.stdout.is_empty(), "{stdout}");
                for expected in [
                    "layer.jsonc",
                    "Maximum nesting depth exceeded",
                    "line ",
                    "column ",
                ] {
                    assert!(stderr.contains(expected), "{stderr}");
                }
                assert_eq!(written, original_destination.as_bytes());
                assert_eq!(
                    directory_entries(&destination),
                    original_destination_entries,
                    "excess-depth failure left destination artifacts"
                );
                assert_eq!(
                    directory_entries(&source),
                    original_source_entries,
                    "excess-depth failure left source artifacts"
                );
            }
        }
    }
}
