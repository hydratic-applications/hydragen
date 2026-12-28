use std::fs;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use hydragen::LayerManifestFormat as F;
use serde_json::{Value, json};

// File-backed captures cannot deadlock on pipe capacity. The bound and Drop
// guard reap a child even if a regression unexpectedly waits for input.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn run_file_add(app: &Path, input: &Path) -> Output {
    let stdout = tempfile::NamedTempFile::new().unwrap();
    let stderr = tempfile::NamedTempFile::new().unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_hydragen"));
    command
        .current_dir(app)
        .args(["add", "../z", "../a", "--answers"])
        .arg(input)
        .stdin(Stdio::null())
        .stdout(stdout.reopen().unwrap())
        .stderr(stderr.reopen().unwrap())
        .env("CI", "1");
    for key in [
        "NO_COLOR",
        "CLICOLOR",
        "CLICOLOR_FORCE",
        "FORCE_COLOR",
        "TERM",
    ] {
        command.env_remove(key);
    }
    let mut child = Running(command.spawn().unwrap());
    let deadline = Instant::now() + Duration::from_secs(10);
    let status = loop {
        if let Some(status) = child.0.try_wait().unwrap() {
            break status;
        }
        assert!(Instant::now() < deadline, "file-only add timed out");
        std::thread::sleep(Duration::from_millis(10));
    };
    Output {
        status,
        stdout: fs::read(stdout.path()).unwrap(),
        stderr: fs::read(stderr.path()).unwrap(),
    }
}

fn encode_fixture(format: F, document: &Value) -> String {
    match format {
        F::Json => document.to_string(),
        F::Jsonc => format!("// retained fixture comment\n{document}\n"),
        F::Toml => toml::to_string(document).unwrap(),
        F::Yaml | F::Yml => serde_saphyr::to_string(document).unwrap(),
    }
}

fn assert_permissions(before: &fs::Metadata, after: &fs::Metadata) {
    assert_eq!(
        after.permissions().readonly(),
        before.permissions().readonly()
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            after.permissions().mode() & 0o7777,
            before.permissions().mode() & 0o7777
        );
    }
}

fn assert_committed(
    app: &Path,
    path: &Path,
    expected: &Value,
    before: &fs::Metadata,
    output: &Output,
) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        hydragen::discover(app).unwrap().load().unwrap().document,
        *expected
    );
    assert_eq!(
        fs::read_dir(app).unwrap().count(),
        1,
        "no staging sibling may remain"
    );
    let after = fs::metadata(path).unwrap();
    assert_permissions(before, &after);
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert_ne!(
            after.ino(),
            before.ino(),
            "actual update must replace, not truncate, the selected file"
        );
    }
}

#[test]
fn complete_file_combined_answer_only_and_noop_persistence_preserve_metadata_in_five_formats() {
    for format in F::ALL {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        fs::create_dir(&app).unwrap();
        let definitions = [
            ("old", json!({"hydragen":"=0.1.0", "name":"old"})),
            (
                "z",
                json!({
                    "hydragen":"=0.1.0", "name":"@team/zulu",
                    "questions":{
                        "saved":{"type":"object"},
                        "config":{"type":"object"},
                        "zero":{"type":"integer"},
                        "flag":{"type":"boolean"},
                        "empty":{"type":"string","optional":true},
                        "mixed":{"type":"array"}
                    }
                }),
            ),
            (
                "a",
                json!({"hydragen":"=0.1.0", "name":"@team/alpha","questions":{"settings":{"type":"object"}}}),
            ),
        ];
        let mut source_snapshots = Vec::new();
        for (directory, document) in definitions {
            let directory = root.path().join(directory);
            fs::create_dir(&directory).unwrap();
            let path = directory.join("layer.json");
            let bytes = document.to_string().into_bytes();
            fs::write(&path, &bytes).unwrap();
            source_snapshots.push((path, bytes));
        }
        let original = json!({
            "hydragen":"=0.1.0", "name":"app","author":"Fixture team","description":"Preserve metadata",
            "dependencies":["../old"],
            "answers":{"@team/zulu":{"saved":{"enabled":true},"stale":"keep"}},
            "custom":{"keep":[true,"literal"]}
        });
        let path = app.join(format.filename());
        fs::write(&path, encode_fixture(format, &original)).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        }
        let supplied = json!({
            "@team/zulu":{
                "saved":{"enabled":true},
                "config":{"label":"raw text","enabled":false},
                "zero":0,"flag":false,"empty":"",
                "mixed":[true,1,"x",{"nested":[false]}]
            },
            "@team/alpha":{"settings":{"enabled":false,"ratio":1.25}}
        });
        let input = root.path().join("answers.json");
        let input_bytes = supplied.to_string().into_bytes();
        fs::write(&input, &input_bytes).unwrap();
        let expected = json!({
            "hydragen":"=0.1.0", "name":"app","author":"Fixture team","description":"Preserve metadata",
            "dependencies":["../old","../z","../a"],
            "answers":{
                "@team/zulu":{
                    "saved":{"enabled":true},"stale":"keep",
                    "config":{"label":"raw text","enabled":false},
                    "zero":0,"flag":false,"empty":"",
                    "mixed":[true,1,"x",{"nested":[false]}]
                },
                "@team/alpha":{"settings":{"enabled":false,"ratio":1.25}}
            },
            "custom":{"keep":[true,"literal"]}
        });

        // Both new references and all missing answers must be in the committed
        // result, with the established permission-preserving replacement path.
        let before = fs::metadata(&path).unwrap();
        let output = run_file_add(&app, &input);
        assert_committed(&app, &path, &expected, &before, &output);

        // A fixture-owned edit removes one answer while retaining every
        // reference. The next invocation must commit an answer-only update.
        let mut missing_one = expected.clone();
        missing_one["answers"]["@team/zulu"]
            .as_object_mut()
            .unwrap()
            .remove("empty");
        fs::write(&path, encode_fixture(format, &missing_one)).unwrap();
        let before = fs::metadata(&path).unwrap();
        let output = run_file_add(&app, &input);
        assert_committed(&app, &path, &expected, &before, &output);
        assert!(!String::from_utf8_lossy(&output.stdout).contains("No changes needed"));

        // All values are recorded, but an authored layout change still requires
        // a formatting-only atomic replacement on the explicit answer-file route.
        let canonical = fs::read(&path).unwrap();
        let authored = format!(
            "\r\n{}",
            encode_fixture(format, &expected).replace('\n', "\r\n")
        );
        fs::write(&path, authored).unwrap();
        let before = fs::metadata(&path).unwrap();
        let output = run_file_add(&app, &input);
        assert_committed(&app, &path, &expected, &before, &output);
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            "Formatted layer manifest for app.\n"
        );
        assert_eq!(fs::read(&path).unwrap(), canonical);

        // Equal complete file input against canonical bytes must bypass
        // replacement and retain the inode, mtime, and permissions.
        let before = fs::metadata(&path).unwrap();
        let bytes = fs::read(&path).unwrap();
        let output = run_file_add(&app, &input);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        assert!(String::from_utf8_lossy(&output.stdout).contains("No changes needed"));
        let after = fs::metadata(&path).unwrap();
        assert_eq!(fs::read(&path).unwrap(), bytes);
        assert_eq!(after.modified().unwrap(), before.modified().unwrap());
        assert_permissions(&before, &after);
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(after.ino(), before.ino());
        }
        assert_eq!(fs::read_dir(&app).unwrap().count(), 1);
        assert_eq!(fs::read(&input).unwrap(), input_bytes);
        for (source, bytes) in source_snapshots {
            assert_eq!(fs::read(source).unwrap(), bytes);
        }
    }
}
