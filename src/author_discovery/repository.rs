//! Optional local origin context. No transport, shell, account selection, names,
//! or contacts are obtained here; only accepted membership identities may match.
use std::path::Path;
use std::process::Command;
use std::time::Instant;

use super::{Context, github, process};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Origin {
    host: String,
    owner: String,
}

impl Origin {
    #[cfg(test)]
    pub(super) fn for_tests(host: &str, owner: &str) -> Self {
        effective_origin(
            format!("https://{host}/{owner}/fixture.git\n").as_bytes(),
            host,
        )
        .unwrap()
    }

    pub(super) fn matches(&self, host: &str, login: &str) -> bool {
        self.host.eq_ignore_ascii_case(host) && self.owner.eq_ignore_ascii_case(login)
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Repository {
    host: String,
    owner: String,
    name: String,
}

const ROOT: &[&str] = &[
    "rev-parse",
    "--is-inside-work-tree",
    "--is-bare-repository",
    "--show-toplevel",
];
const CONFIG: &[&str] = &[
    "config",
    "--null",
    "--includes",
    "--get-regexp",
    "^(remote\\.origin\\.url|url\\..*\\.insteadof)$",
];
const URLS: &[&str] = &["remote", "get-url", "--all", "origin"];

pub(super) fn collect(directory: &Path, context: &Context, deadline: Instant) {
    let Some(host) = github::selected_host(std::env::var_os("GH_HOST")) else {
        return;
    };
    let origin = collect_with(directory, &host, |arguments| {
        let mut command = Command::new("git");
        command
            .current_dir(directory)
            .env("GIT_TERMINAL_PROMPT", "0")
            .args(arguments);
        isolate_repository_routing(&mut command);
        process::run(command, context, Some(deadline)).ok()
    });
    if let Some(origin) = origin {
        context.publish_origin(origin);
    }
}

fn isolate_repository_routing(command: &mut Command) {
    // Optional repository relevance belongs to this directory, not a repository
    // selected by the caller's environment. Identity discovery remains unchanged;
    // config selection, command config and includes are deliberately retained.
    for variable in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_IMPLICIT_WORK_TREE",
        "GIT_PREFIX",
        "GIT_CEILING_DIRECTORIES",
        "GIT_DISCOVERY_ACROSS_FILESYSTEM",
    ] {
        command.env_remove(variable);
    }
}

// Each failure ends collection immediately, including Abandoned. In particular,
// no command is attempted after a child/capture failed to acknowledge cleanup.
fn collect_with(
    directory: &Path,
    host: &str,
    mut run: impl FnMut(&[&str]) -> Option<Vec<u8>>,
) -> Option<Origin> {
    // Git can manufacture a working-tree root from GIT_DIR/core.worktree, even
    // without a repository entry here. A local directory or linked-worktree file
    // is necessary, but never sufficient: Git must still confirm the exact root.
    let marker = std::fs::symlink_metadata(directory.join(".git")).ok()?;
    if !(marker.is_dir() || marker.is_file())
        || !valid_host(host)
        || !working_tree_root(directory, &run(ROOT)?)
    {
        return None;
    }
    if !safe_config(&run(CONFIG)?) {
        return None;
    }
    effective_origin(&run(URLS)?, host)
}

fn working_tree_root(directory: &Path, output: &[u8]) -> bool {
    let Some(path) = output
        .strip_prefix(b"true\nfalse\n")
        .and_then(|path| path.strip_suffix(b"\n"))
        .and_then(|path| std::str::from_utf8(path).ok())
    else {
        return false;
    };
    // Ambiguous line framing (including Git's quoted path output) is neutral.
    if path.chars().any(char::is_control) || !Path::new(path).is_absolute() {
        return false;
    }
    match (directory.canonicalize(), Path::new(path).canonicalize()) {
        (Ok(directory), Ok(root)) => directory == root,
        _ => false,
    }
}

fn safe_text(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric()
                || matches!(
                    byte,
                    b'-' | b'_' | b'.' | b':' | b'/' | b'@' | b'[' | b']' | b'+'
                )
        })
}

fn safe_config_text(value: &str) -> bool {
    safe_text(value)
        // Check structural path segments before insteadOf can remove them. Both
        // URL paths and shorthand prefixes use slash/colon boundaries; a partial
        // safe prefix such as https://github.com/ or gh: remains usable.
        && !value.split(['/', ':']).any(|part| matches!(part, "." | ".."))
        && !value.split_once("://").is_some_and(|(scheme, rest)| {
            let authority = rest.split('/').next().unwrap_or_default();
            authority.contains('@')
                && !(scheme.eq_ignore_ascii_case("ssh")
                    && authority.strip_prefix("git@").is_some_and(|host| !host.contains('@')))
        })
}

/// Git's effective URL output has no NUL mode. First inspect every raw URL and
/// every active insteadOf key/value using NUL framing. Reject the whole context
/// on unsafe data, rather than splitting one newline-containing URL into two
/// apparently valid URLs or dropping a bad URL from an otherwise good set.
fn safe_config(output: &[u8]) -> bool {
    let Some(output) = output.strip_suffix(&[0]) else {
        return false;
    };
    let mut urls = 0;
    for record in output.split(|byte| *byte == 0) {
        let Ok(record) = std::str::from_utf8(record) else {
            return false;
        };
        let Some((key, value)) = record.split_once('\n') else {
            return false;
        };
        if !safe_text(key) || !safe_config_text(value) {
            return false;
        }
        if key == "remote.origin.url" {
            urls += 1;
        } else if key
            .strip_prefix("url.")
            .and_then(|key| key.strip_suffix(".insteadof"))
            .is_none_or(|base| !safe_config_text(base))
        {
            return false;
        }
    }
    urls > 0
}

fn effective_origin(output: &[u8], selected_host: &str) -> Option<Origin> {
    let output = std::str::from_utf8(output).ok()?.strip_suffix('\n')?;
    let mut repository = None;
    for url in output.split('\n') {
        let candidate = parse_url(url)?;
        if !candidate.host.eq_ignore_ascii_case(selected_host)
            || repository
                .as_ref()
                .is_some_and(|previous| previous != &candidate)
        {
            return None;
        }
        repository = Some(candidate);
    }
    let repository = repository?;
    Some(Origin {
        host: repository.host,
        owner: repository.owner,
    })
}

fn valid_host(host: &str) -> bool {
    let (hostname, port) = if let Some(rest) = host.strip_prefix('[') {
        let Some((address, suffix)) = rest.split_once(']') else {
            return false;
        };
        if address.parse::<std::net::Ipv6Addr>().is_err() {
            return false;
        }
        if suffix.is_empty() {
            return true;
        }
        let Some(port) = suffix.strip_prefix(':') else {
            return false;
        };
        (None, Some(port))
    } else {
        let (hostname, port) = host
            .split_once(':')
            .map_or((host, None), |(name, port)| (name, Some(port)));
        (Some(hostname), port)
    };
    if hostname.is_some_and(|host| {
        host.is_empty()
            || !host.split('.').all(|label| {
                !label.is_empty()
                    && label.starts_with(|c: char| c.is_ascii_alphanumeric())
                    && label.ends_with(|c: char| c.is_ascii_alphanumeric())
                    && label
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            })
    }) {
        return false;
    }
    port.is_none_or(|port| {
        !port.is_empty()
            && port.bytes().all(|byte| byte.is_ascii_digit())
            && port.parse::<u16>().is_ok_and(|port| port != 0)
    })
}

fn parse_url(url: &str) -> Option<Repository> {
    if !safe_text(url) {
        return None;
    }
    let (host, path) = if let Some(rest) = url.strip_prefix("https://") {
        let (host, path) = rest.split_once('/')?;
        // No credentials, even an empty username/password.
        if host.contains('@') {
            return None;
        }
        (host, path)
    } else if let Some(rest) = url.strip_prefix("ssh://") {
        let (authority, path) = rest.split_once('/')?;
        (authority.strip_prefix("git@").unwrap_or(authority), path)
    } else {
        let rest = url.strip_prefix("git@")?;
        let (host, path) = rest.split_once(':')?;
        (host, path)
    };
    if !valid_host(host) {
        return None;
    }
    let (owner, name) = path.split_once('/')?;
    let name = name.strip_suffix(".git").unwrap_or(name);
    if owner.is_empty()
        || !owner
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        || name.is_empty()
        || matches!(name, "." | "..")
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
    {
        return None;
    }
    Some(Repository {
        host: host.to_ascii_lowercase(),
        owner: owner.to_ascii_lowercase(),
        name: name.to_ascii_lowercase(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::author_discovery::identity::tests::{fixture_output, isolated_git};
    use std::fs;
    use std::time::Duration;

    #[test]
    fn conventional_equivalent_forms_fold_only_repository_identity() {
        for (host, urls) in [
            (
                "GITHUB.COM",
                "https://GitHub.com/Team/Repo.git\nssh://git@github.com/team/repo\ngit@GITHUB.COM:TEAM/REPO.git\nssh://github.com/Team/Repo\n",
            ),
            (
                "work.example:8443",
                "https://work.example:8443/Team/Repo.git\nssh://git@WORK.example:8443/team/repo\n",
            ),
            (
                "[::1]:8443",
                "https://[::1]:8443/Team/Repo.git\nssh://git@[::1]:8443/team/repo\n",
            ),
        ] {
            let origin = effective_origin(urls.as_bytes(), host).unwrap();
            assert!(origin.matches(host, "TEAM"));
            assert!(!origin.matches(host, "another"));
            assert!(!origin.matches("another.example", "team"));
        }
    }

    #[test]
    fn malformed_or_unresolvable_root_paths_cannot_corroborate_a_repository() {
        let directory = tempfile::tempdir().unwrap();
        for output in [
            "true\nfalse\nrelative/root\n".to_owned(),
            format!("true\nfalse\n{}\nextra\n", directory.path().display()),
            format!(
                "true\nfalse\n{}\n",
                directory.path().join("missing").display()
            ),
        ] {
            assert!(
                !working_tree_root(directory.path(), output.as_bytes()),
                "{output:?}"
            );
        }
        let output = format!("true\nfalse\n{}\n", directory.path().display());
        assert!(working_tree_root(directory.path(), output.as_bytes()));
        assert!(!working_tree_root(
            &directory.path().join("missing"),
            output.as_bytes(),
        ));
    }

    #[test]
    fn ipv6_host_validation_requires_an_address_and_unambiguous_port_suffix() {
        assert!(valid_host("[::1]"));
        assert!(valid_host("[2001:db8::1]:8443"));
        for host in [
            "[::1",
            "[not-an-address]",
            "[::1]suffix",
            "[::1]:",
            "[::1]:0",
        ] {
            assert!(!valid_host(host), "{host}");
        }
    }

    #[test]
    fn unsafe_unsupported_and_ambiguous_urls_reject_the_whole_set() {
        let accepted = "https://github.com/team/repo.git\n";
        for url in [
            "",
            " https://github.com/team/repo",
            "https://github.com/team/repo ",
            "http://github.com/team/repo",
            "git://github.com/team/repo",
            "file:///team/repo",
            "ext::command",
            "../team/repo",
            "/team/repo",
            "~/team/repo",
            "github.com:team/repo",
            "git@alias:team/repo",
            "https://other.example/team/repo",
            "https://github.com:443/team/repo",
            "ssh://git@github.com:22/team/repo",
            "ssh://alex@github.com/team/repo",
            "https://user:secret@github.com/team/repo",
            "https://git@github.com/team/repo",
            "https://@github.com/team/repo",
            "https://github.com/team/repo?x",
            "https://github.com/team/repo#x",
            "https://github.com/team/../repo",
            "https://github.com/../repo",
            "https://github.com/team/..",
            "https://github.com/team/.",
            "https://github.com/team/.git",
            "https://github.com/team/repo/",
            "https://github.com//team/repo",
            "https://github.com/team%2frepo/repo",
            "https://github.com/team/repo%2Fnext",
            "https://github.com/team/repo%5cnext",
            "https://github.com/team/%2e%2e",
            "https://github.com/team/repo\\next",
            "https://github.com/team/repo\r",
            "https://github.com/team/repo\u{1b}[31m",
            "https://github.com/team/repo\u{2028}",
            "https://github.com/team/$(touch)",
            "https://github.com/team/repo;command",
            "https://github.com/team/repo|command",
            "https://github.com/team/repo\0",
            "https://github.com/team/repo\n",
            "https://github.com/team/répo",
        ] {
            assert!(
                effective_origin(format!("{url}\n").as_bytes(), "github.com").is_none(),
                "{url:?}"
            );
            assert!(
                effective_origin(format!("{accepted}{url}\n").as_bytes(), "github.com").is_none(),
                "mixed {url:?}"
            );
        }
        assert!(effective_origin(b"https://github.com/team/repo\n\xff\n", "github.com").is_none());
        assert!(effective_origin(b"https://github.com/team/repo", "github.com").is_none());
        for url in ["git@github.com:other/repo", "git@github.com:team/other"] {
            assert!(parse_url(url).is_some());
            assert!(
                effective_origin(format!("{accepted}{url}\n").as_bytes(), "github.com").is_none()
            );
        }
    }

    #[test]
    fn nul_config_proof_rejects_controls_in_raw_urls_and_rewrite_keys_or_values() {
        assert!(safe_config(
            b"remote.origin.url\ngh:team/repo\0url.https://github.com/.insteadof\ngh:\0"
        ));
        assert!(safe_config(b"remote.origin.url\nhttps://github.com/team/repo\0remote.origin.url\ngit@github.com:team/repo.git\0"));
        for config in [
            &b""[..], b"remote.origin.url\nhttps://github.com/team/repo",
            b"remote.origin.url\0", b"remote.origin.url\n\0",
            b"remote.origin.url\nhttps://github.com/team/repo\nhttps://github.com/team/repo\0",
            b"remote.origin.url\nhttps://github.com/team/repo\r\0",
            b"remote.origin.url\ngh:team/repo\0url.https://github.com/\n.insteadof\ngh:\0",
            b"remote.origin.url\ngh:team/repo\0url.https://github.com/.insteadof\ngh:\n\0",
            b"remote.origin.url\ngh:team/repo\0url.https://github.com/\x1b.insteadof\ngh:\0",
            b"remote.origin.url\ngh:team/repo\0url.https://github.com/.insteadof\n\xff\0",
            b"remote.origin.url\n$(command)\0", b"remote.origin.url\nhttps://github.com/team/repo\0\0",
            b"remote.origin.url\nhttps://user:secret@github.com/team/repo\0",
            b"remote.origin.url\ngh:team/repo\0url.https://user:secret@github.com/.insteadof\ngh:\0",
            b"remote.upstream.url\nhttps://github.com/team/repo\0",
        ] {
            assert!(!safe_config(config), "{config:?}");
        }
    }

    #[test]
    fn raw_origin_and_both_rewrite_fields_reject_unsafe_structure_before_expansion() {
        for unsafe_text in [
            "https://github.com/team/../repo",
            "https://github.com/team/./repo",
            "ssh://git@github.com/team/../repo",
            "git@github.com:../team/repo",
            "gh:team/../repo",
            "gh:..",
            "../gh:",
            "https://user:secret@github.com/team/repo",
            "HTTPS://user:secret@github.com/team/repo",
            "ssh://git:secret@github.com/team/repo",
            "https://github.com/team/repo?query",
            "https://github.com/team/repo#fragment",
            "https://github.com/team%2frepo/repo",
            "https://github.com/team/repo%5cnext",
            "https://github.com/team/%2e%2e/repo",
            "https://github.com/team/repo\n",
            "https://github.com/team/repo\u{1b}[31m",
        ] {
            for config in [
                format!("remote.origin.url\n{unsafe_text}\0"),
                format!("remote.origin.url\ngh:team/repo\0url.{unsafe_text}.insteadof\ngh:\0"),
                format!(
                    "remote.origin.url\nhttps://github.com/team/repo\0url.https://github.com/.insteadof\n{unsafe_text}\0"
                ),
            ] {
                assert!(!safe_config(config.as_bytes()), "{config:?}");
            }
        }
        for safe_prefix in [
            "gh:",
            "gh:team/",
            "https://github.com/",
            "ssh://git@github.com/",
            "git@github.com:",
        ] {
            assert!(safe_config_text(safe_prefix), "{safe_prefix:?}");
        }
    }

    struct Fixture {
        root: tempfile::TempDir,
        repo: std::path::PathBuf,
        global: std::path::PathBuf,
    }

    impl Fixture {
        fn new() -> Self {
            let root = tempfile::tempdir().unwrap();
            let repo = root.path().join("repo");
            fs::create_dir(&repo).unwrap();
            let global = root.path().join("global");
            fs::write(&global, "").unwrap();
            let fixture = Self { root, repo, global };
            fixture.git(&fixture.repo, &["init", "--quiet"]);
            fixture
        }

        fn command(&self, directory: &Path, arguments: &[&str]) -> Command {
            let mut command = isolated_git(directory, self.root.path(), &self.global);
            command.args(arguments);
            command
        }

        fn git(&self, directory: &Path, arguments: &[&str]) -> Vec<u8> {
            let output =
                fixture_output(self.command(directory, arguments), Duration::from_secs(10))
                    .unwrap();
            assert!(output.status.success(), "{arguments:?}: {output:?}");
            output.stdout
        }

        fn origin(&self, directory: &Path) -> Option<Origin> {
            self.origin_configured(directory, |_| {})
        }

        fn origin_configured(
            &self,
            directory: &Path,
            configure: impl Fn(&mut Command),
        ) -> Option<Origin> {
            collect_with(directory, "github.com", |arguments| {
                let mut command = self.command(directory, arguments);
                configure(&mut command);
                isolate_repository_routing(&mut command);
                let output = fixture_output(command, Duration::from_secs(10)).unwrap();
                output.status.success().then_some(output.stdout)
            })
        }

        fn config(&self, key: &str, value: &str) {
            self.git(&self.repo, &["config", "--add", key, value]);
        }
    }

    #[test]
    fn real_git_origin_includes_rewrites_all_fetch_urls_and_ignores_push_and_upstream() {
        let fixture = Fixture::new();
        fixture.config("remote.origin.url", "gh:Team/Repo.git");
        fixture.config("remote.origin.url", "git@github.com:team/repo");
        fixture.config(
            "remote.origin.pushurl",
            "https://elsewhere.invalid/unrelated/secret",
        );
        fixture.config("remote.upstream.url", "https://github.com/other/repo");
        let included = fixture.root.path().join("included");
        fs::write(
            &included,
            "[url \"https://github.com/\"]\n insteadOf = gh:\n",
        )
        .unwrap();
        fixture.git(
            &fixture.repo,
            &["config", "include.path", included.to_str().unwrap()],
        );
        assert!(
            fixture
                .origin(&fixture.repo)
                .unwrap()
                .matches("github.com", "team")
        );
        fixture.config("remote.origin.url", "https://github.com/team/different");
        assert!(fixture.origin(&fixture.repo).is_none());
    }

    #[test]
    fn real_git_missing_origin_push_only_and_personal_fork_do_not_substitute_upstream() {
        let fixture = Fixture::new();
        fixture.config("remote.upstream.url", "https://github.com/team/repo");
        assert!(fixture.origin(&fixture.repo).is_none());
        fixture.config("remote.origin.pushurl", "https://github.com/team/repo");
        assert!(fixture.origin(&fixture.repo).is_none());
        fixture.config("remote.origin.url", "https://github.com/person/fork");
        let origin = fixture.origin(&fixture.repo).unwrap();
        assert!(!origin.matches("github.com", "team"));
        assert!(origin.matches("github.com", "person"));
        // Only the already accepted organisation record can use this identity;
        // the parser does not assert that this owner is an organisation.
    }

    #[test]
    fn real_git_global_only_subdirectories_bare_and_environment_selected_other_root_are_neutral() {
        let fixture = Fixture::new();
        fs::write(
            &fixture.global,
            "[remote \"origin\"]\n url = https://github.com/team/repo\n",
        )
        .unwrap();
        assert!(fixture.origin(fixture.root.path()).is_none());
        fixture.config("remote.origin.url", "https://github.com/team/repo");
        assert!(fixture.origin(&fixture.repo).is_some());
        let subdirectory = fixture.repo.join("child");
        fs::create_dir(&subdirectory).unwrap();
        assert!(fixture.origin(&subdirectory).is_none());
        let bare = fixture.root.path().join("bare");
        fixture.git(
            fixture.root.path(),
            &["init", "--bare", "--quiet", bare.to_str().unwrap()],
        );
        assert!(fixture.origin(&bare).is_none());
        let other = fixture.root.path().join("other");
        fs::create_dir(&other).unwrap();
        let origin = collect_with(&fixture.repo, "github.com", |arguments| {
            let mut command = fixture.command(&fixture.repo, arguments);
            command
                .env("GIT_WORK_TREE", &other)
                .env("GIT_DIR", fixture.repo.join(".git"));
            let output = fixture_output(command, Duration::from_secs(10)).unwrap();
            output.status.success().then_some(output.stdout)
        });
        assert!(origin.is_none());
    }

    #[test]
    fn real_git_foreign_git_dir_only_cannot_manufacture_a_repository_in_an_untracked_directory() {
        let fixture = Fixture::new();
        fixture.config("remote.origin.url", "https://github.com/foreign/repo");
        let init = fixture.root.path().join("init");
        fs::create_dir(&init).unwrap();
        assert!(!init.join(".git").exists());

        // Reproduce the original hole exactly: no GIT_WORK_TREE is supplied, yet
        // Git reports this unrelated directory as the foreign repo's tree root.
        let mut inherited = fixture.command(&init, ROOT);
        inherited.env("GIT_DIR", fixture.repo.join(".git"));
        let output = fixture_output(inherited, Duration::from_secs(10)).unwrap();
        assert!(output.status.success());
        assert!(working_tree_root(&init, &output.stdout));
        assert!(
            fixture
                .origin_configured(&init, |command| {
                    command.env("GIT_DIR", fixture.repo.join(".git"));
                })
                .is_none()
        );

        // Global work-tree/remote settings must not replace a local repository
        // entry, even together with an inherited foreign GIT_DIR.
        fs::write(&fixture.global, format!("[core]\n worktree = {}\n[remote \"origin\"]\n url = https://github.com/foreign/repo\n", init.display())).unwrap();
        assert!(
            fixture
                .origin_configured(&init, |command| {
                    command.env("GIT_DIR", fixture.repo.join(".git"));
                })
                .is_none()
        );

        // A marker alone is also insufficient; malformed indirection needs real
        // Git confirmation rather than trusting the entry's mere presence.
        fs::write(init.join(".git"), "not a Git indirection file\n").unwrap();
        assert!(fixture.origin(&init).is_none());
    }

    #[test]
    fn real_git_optional_context_clears_routing_but_retains_config_and_local_repository() {
        let fixture = Fixture::new();
        fixture.config("remote.origin.url", "gh:team/repo");
        fs::write(
            &fixture.global,
            "[url \"https://github.com/\"]\n insteadOf = gh:\n",
        )
        .unwrap();
        let foreign = fixture.root.path().join("foreign");
        fixture.git(
            fixture.root.path(),
            &["init", "--quiet", foreign.to_str().unwrap()],
        );
        fixture.git(
            &foreign,
            &[
                "config",
                "remote.origin.url",
                "https://github.com/foreign/repo",
            ],
        );
        let origin = fixture
            .origin_configured(&fixture.repo, |command| {
                command
                    .env("GIT_DIR", foreign.join(".git"))
                    .env("GIT_COMMON_DIR", foreign.join(".git"))
                    .env("GIT_WORK_TREE", &foreign)
                    .env("GIT_IMPLICIT_WORK_TREE", "0")
                    .env("GIT_PREFIX", "child/")
                    .env("GIT_CEILING_DIRECTORIES", &fixture.repo)
                    .env("GIT_DISCOVERY_ACROSS_FILESYSTEM", "0");
            })
            .unwrap();
        assert!(origin.matches("github.com", "team"));
        assert!(!origin.matches("github.com", "foreign"));
        // Local command-scope configuration and includes are not routing state.
        fs::write(&fixture.global, "").unwrap();
        let origin = fixture
            .origin_configured(&fixture.repo, |command| {
                command
                    .env("GIT_CONFIG_COUNT", "1")
                    .env("GIT_CONFIG_KEY_0", "url.https://github.com/.insteadOf")
                    .env("GIT_CONFIG_VALUE_0", "gh:");
            })
            .unwrap();
        assert!(origin.matches("github.com", "team"));
    }

    #[test]
    fn real_git_linked_worktree_root_uses_git_interpretation_not_directory_marker() {
        let fixture = Fixture::new();
        fixture.config("remote.origin.url", "https://github.com/team/repo");
        fixture.git(
            &fixture.repo,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "--quiet",
                "--allow-empty",
                "-m",
                "fixture",
            ],
        );
        let linked = fixture.root.path().join("linked");
        fixture.git(
            &fixture.repo,
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                "fixture-linked",
                linked.to_str().unwrap(),
            ],
        );
        assert!(linked.join(".git").is_file());
        assert!(
            fixture
                .origin(&linked)
                .unwrap()
                .matches("github.com", "team")
        );
        assert!(
            fixture
                .origin_configured(&linked, |command| {
                    command
                        .env("GIT_DIR", fixture.repo.join(".git"))
                        .env("GIT_WORK_TREE", &fixture.repo)
                        .env("GIT_COMMON_DIR", fixture.root.path().join("nonexistent"));
                })
                .unwrap()
                .matches("github.com", "team")
        );
    }

    #[test]
    fn real_git_instead_of_cannot_launder_raw_origin_traversal_into_a_safe_effective_url() {
        let fixture = Fixture::new();
        let unsafe_url = "https://github.com/team/../repo";
        fixture.config("remote.origin.url", unsafe_url);
        fixture.config("url.https://github.com/team/repo.git.insteadOf", unsafe_url);
        // Prove that this really is laundering, not an unrelated failure: Git's
        // final fetch URL is accepted if the unsafe raw evidence is ignored.
        let effective = fixture.git(&fixture.repo, URLS);
        assert!(
            effective_origin(&effective, "github.com")
                .unwrap()
                .matches("github.com", "team")
        );
        assert!(fixture.origin(&fixture.repo).is_none());
    }

    #[test]
    fn real_git_newlines_cannot_masquerade_as_equivalent_effective_urls() {
        for (key, value) in [
            (
                "remote.origin.url",
                "https://github.com/team/repo\nhttps://github.com/team/repo",
            ),
            ("url.https://github.com/.insteadOf", "gh:\n"),
            ("url.https://github.com/\u{1b}[31m.insteadOf", "gh:"),
        ] {
            let fixture = Fixture::new();
            fixture.config("remote.origin.url", "https://github.com/team/repo");
            fixture.config(key, value);
            assert!(fixture.origin(&fixture.repo).is_none(), "{key:?}");
        }
        // Git itself rejects literal newlines in subsection names. A malformed
        // active rewrite configuration must still fail silently and neutrally.
        let fixture = Fixture::new();
        fs::write(fixture.repo.join(".git/config"), "[core]\n repositoryformatversion = 0\n[remote \"origin\"]\n url = gh:team/repo\n[url \"https://github.com/team/repo\nhttps://github.com/\"]\n insteadOf = gh:\n").unwrap();
        assert!(fixture.origin(&fixture.repo).is_none());
    }

    #[test]
    fn collection_stops_after_every_failure_and_never_reads_unproven_context() {
        let directory = tempfile::tempdir().unwrap();
        fs::create_dir(directory.path().join(".git")).unwrap();
        for failure in 0..3 {
            let mut calls = 0;
            let result = collect_with(directory.path(), "github.com", |arguments| {
                let current = calls;
                calls += 1;
                if current == failure {
                    return None;
                }
                Some(match arguments {
                    ROOT => format!(
                        "true\nfalse\n{}\n",
                        directory.path().canonicalize().unwrap().display()
                    )
                    .into_bytes(),
                    CONFIG => b"remote.origin.url\nhttps://github.com/team/repo\0".to_vec(),
                    _ => panic!("unexpected argv {arguments:?}"),
                })
            });
            assert!(result.is_none());
            assert_eq!(calls, failure + 1);
        }
    }
}
