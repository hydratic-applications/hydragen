#[path = "terminal_identity_fixture.rs"]
mod fixture;
pub use fixture::{DEFAULT_AUTHOR, IdentityFixture};

#[cfg(test)]
mod tests {
    use super::*;
    use portable_pty::CommandBuilder;
    use std::ffi::OsString;
    use std::fs;
    use std::os::unix::ffi::OsStringExt;
    use std::process::Command;
    use std::time::{Duration, Instant};

    #[test]
    fn profile_forwarding_is_verbatim_and_keeps_terminal_identity_isolated() {
        let fixture = IdentityFixture::new();
        for profile in [
            Some(OsString::from_vec(
                b"/profiles/raw-\xff-%p-%m.profraw".to_vec(),
            )),
            Some(OsString::new()),
            None,
        ] {
            let mut command = CommandBuilder::new("unused");
            command.env("GH_TOKEN", "inherited-private-token");
            command.env("GITHUB_TOKEN", "inherited-private-token");
            command.env("GH_CONFIG_DIR", "/private/gh-config");
            command.env("GIT_CONFIG_GLOBAL", "/private/git-config");
            command.env("GIT_CONFIG_COUNT", "1");
            command.env("LLVM_PROFILE_FILE", "inherited-profile-must-be-cleared");
            fixture.apply_with_profile(&mut command, profile.clone());
            assert_eq!(command.get_env("LLVM_PROFILE_FILE"), profile.as_deref());
            for key in ["GH_TOKEN", "GITHUB_TOKEN", "GIT_CONFIG_COUNT"] {
                assert_eq!(command.get_env(key), None, "{key}");
            }
            assert_eq!(
                command.get_env("GH_CONFIG_DIR"),
                Some(fixture.path().join("gh").as_os_str())
            );
            assert_eq!(
                command.get_env("GIT_CONFIG_GLOBAL"),
                Some(fixture.path().join("gitconfig").as_os_str())
            );
            assert_eq!(
                command.get_env("PATH"),
                Some(fixture.path().join("bin").as_os_str())
            );
        }
    }

    #[test]
    fn instrumented_terminal_child_writes_forwarded_profile_outside_init_target() {
        let fixture = IdentityFixture::new();
        let target = fixture.path().join("init-target");
        let profiles = fixture.path().join("profiles");
        fs::create_dir(&target).unwrap();
        fs::create_dir(&profiles).unwrap();
        let source = fixture.path().join("profile_probe.rs");
        let executable = fixture.path().join("profile-probe");
        fs::write(
            &source,
            r#"fn main() {
    assert_eq!(std::env::var_os("LLVM_PROFILE_FILE"), std::env::args_os().nth(1));
    assert!(std::env::var_os("GH_TOKEN").is_none());
    assert!(std::env::var_os("GITHUB_TOKEN").is_none());
    assert!(std::env::var_os("GIT_CONFIG_COUNT").is_none());
}"#,
        )
        .unwrap();
        let compiled = Command::new("rustc")
            .args(["-C", "instrument-coverage"])
            .arg(&source)
            .arg("-o")
            .arg(&executable)
            .output()
            .unwrap();
        assert!(compiled.status.success(), "{compiled:?}");
        let profile = profiles.join("terminal-%p-%m.profraw").into_os_string();
        let mut command = CommandBuilder::new(&executable);
        command.arg(&profile);
        command.cwd(&target);
        command.env("GH_TOKEN", "inherited-private-token");
        command.env("GITHUB_TOKEN", "inherited-private-token");
        command.env("GIT_CONFIG_COUNT", "1");
        fixture.apply_with_profile(&mut command, Some(profile.clone()));
        assert_eq!(
            command.get_env("LLVM_PROFILE_FILE"),
            Some(profile.as_os_str())
        );
        let _session = crate::TERMINAL_SESSION
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let terminal = portable_pty::native_pty_system()
            .openpty(portable_pty::PtySize::default())
            .unwrap();
        let mut child = terminal.slave.spawn_command(command).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            if Instant::now() >= deadline {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("instrumented terminal child did not exit");
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        assert!(status.success(), "{status:?}");
        let files: Vec<_> = fs::read_dir(&profiles).unwrap().collect();
        assert_eq!(files.len(), 1);
        let output = files[0].as_ref().unwrap();
        let filename = output.file_name().into_string().unwrap();
        assert!(filename.starts_with("terminal-") && filename.ends_with(".profraw"));
        assert!(!filename.contains('%'), "{filename}");
        let bytes = output.metadata().unwrap().len();
        assert!(bytes > 0);
        assert_eq!(fs::read_dir(&target).unwrap().count(), 0);
        println!(
            "Terminal forwarding proof: {bytes} profile bytes outside init target; no default profile in target"
        );
    }
}
