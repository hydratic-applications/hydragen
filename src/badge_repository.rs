//! Local read-only GitHub.com origin evidence, not installation or visibility.
//! At most three fixed Git queries; no transport, provider, account, or ref lookup.
//! Raw configuration is proved before effective URLs are interpreted. Observations
//! are not an atomic configuration snapshot. Errors never retain raw URL evidence.

use crate::{
    badge_root::{self, Captured, InspectionContext, Query},
    repository_identity::{self, ConfigError},
};
use std::{fmt, path::Path};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GitHubOrigin {
    owner: String,
    repository: String,
}

impl GitHubOrigin {
    pub(crate) fn owner(&self) -> &str {
        &self.owner
    }
    pub(crate) fn repository(&self) -> &str {
        &self.repository
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ineligible {
    MissingOrigin,
    UnsupportedHost,
    UnsupportedForm,
    UnsafeEvidence,
    ConflictingOrigins,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Inspection {
    Root(badge_root::Error),
    Runner {
        query: Query,
        source: badge_root::Error,
    },
    Process {
        query: Query,
        exit_code: Option<i32>,
    },
    Framing {
        query: Query,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Error {
    Ineligible(Ineligible),
    Inspection(Inspection),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Ineligible(Ineligible::MissingOrigin) => {
                "No origin fetch repository was declared."
            }
            Self::Ineligible(Ineligible::UnsupportedHost) => {
                "The origin is not a supported GitHub.com repository."
            }
            Self::Ineligible(Ineligible::UnsupportedForm) => {
                "The origin does not use a supported HTTPS, SSH URL, or git@host:path form."
            }
            Self::Ineligible(Ineligible::UnsafeEvidence) => {
                "The raw or effective origin evidence contains unsafe structure."
            }
            Self::Ineligible(Ineligible::ConflictingOrigins) => {
                "The origin fetch URLs identify different repositories."
            }
            Self::Inspection(Inspection::Root(_)) => {
                "The invocation directory could not be confirmed as a safe Git working-tree root."
            }
            Self::Inspection(Inspection::Runner {
                source: badge_root::Error::Timeout,
                ..
            }) => "Local origin inspection exceeded its shared execution or cleanup wait budget.",
            Self::Inspection(Inspection::Runner {
                source: badge_root::Error::Overflow,
                ..
            }) => "Local origin inspection exceeded its shared 64 KiB output budget.",
            Self::Inspection(Inspection::Runner {
                source: badge_root::Error::Cleanup,
                ..
            }) => "Local origin inspection did not acknowledge process or pipe cleanup.",
            Self::Inspection(Inspection::Runner { .. }) => {
                "A local read-only origin query could not be executed."
            }
            Self::Inspection(Inspection::Process { .. }) => {
                "A local read-only origin query returned an unexpected exit status."
            }
            Self::Inspection(Inspection::Framing { .. }) => {
                "A local read-only origin query returned malformed output framing."
            }
        })
    }
}
impl std::error::Error for Error {}

/// No caller-supplied host, executable, deadline, visibility, credentials or URL.
/// The returned owner/repository can be constructed only after the local proof.
pub(crate) fn inspect(directory: &Path) -> Result<GitHubOrigin, Error> {
    let mut context = InspectionContext::new();
    inspect_using(directory, |query| context.query(directory, query))
}

#[derive(Debug)]
pub(crate) enum CancellableOriginError {
    Cancelled,
    Origin(Error),
    Inspection {
        query: Query,
        source: badge_root::CancellableInspectionError,
    },
}

pub(crate) fn inspect_cancellable(
    directory: &Path,
    phase: &crate::badge_interrupt::ReadOnlyHelperPhase<'_>,
) -> Result<GitHubOrigin, CancellableOriginError> {
    if phase.cancellation_requested() {
        return Err(CancellableOriginError::Cancelled);
    }
    let mut context = InspectionContext::new();
    let mut failure = None;
    // Reuse all existing marker/root/raw/rewrite/origin validation. Preserve the
    // typed cancellable runner failure alongside its temporary adapter sentinel.
    let result = inspect_using(directory, |query| {
        context
            .query_cancellable(directory, query, phase)
            .map_err(|error| {
                failure = Some((query, error));
                badge_root::Error::Unavailable
            })
    });
    if let Some((query, error)) = failure {
        return Err(match error {
            badge_root::CancellableInspectionError::Cancelled => CancellableOriginError::Cancelled,
            error => CancellableOriginError::Inspection {
                query,
                source: error,
            },
        });
    }
    if result.is_ok() && phase.cancellation_requested() {
        return Err(CancellableOriginError::Cancelled);
    }
    result.map_err(CancellableOriginError::Origin)
}

fn inspect_using(
    directory: &Path,
    mut run: impl FnMut(Query) -> Result<Captured, badge_root::Error>,
) -> Result<GitHubOrigin, Error> {
    badge_root::check_marker(directory)
        .map_err(|source| Error::Inspection(Inspection::Root(source)))?;
    let root = run(Query::Root).map_err(|source| runner(Query::Root, source))?;
    require_success(Query::Root, &root)?;
    badge_root::validate(directory, &root.stdout)
        .map_err(|source| Error::Inspection(Inspection::Root(source)))?;

    let config = run(Query::OriginConfig).map_err(|source| runner(Query::OriginConfig, source))?;
    if config.status.code() == Some(1) && config.stdout.is_empty() && config.stderr_empty {
        // Git config --get-regexp documents status 1 for no matching candidates.
        // Only the empty, otherwise successfully captured observation means
        // omission; never classify stderr English or ignore a failed capture.
        return Err(Error::Ineligible(Ineligible::MissingOrigin));
    }
    require_success(Query::OriginConfig, &config)?;
    let has_origin =
        repository_identity::config_has_origin(&config.stdout).map_err(|error| match error {
            ConfigError::Framing => Error::Inspection(Inspection::Framing {
                query: Query::OriginConfig,
            }),
            ConfigError::Unsafe => Error::Ineligible(Ineligible::UnsafeEvidence),
        })?;
    if !has_origin {
        return Err(Error::Ineligible(Ineligible::MissingOrigin));
    }
    // No effective query runs before the complete raw URL/rewrite proof.
    let effective =
        run(Query::EffectiveOrigin).map_err(|source| runner(Query::EffectiveOrigin, source))?;
    require_success(Query::EffectiveOrigin, &effective)?;
    effective_origin(&effective.stdout)
}

fn runner(query: Query, source: badge_root::Error) -> Error {
    Error::Inspection(Inspection::Runner { query, source })
}

fn require_success(query: Query, captured: &Captured) -> Result<(), Error> {
    if captured.status.success() {
        Ok(())
    } else {
        Err(Error::Inspection(Inspection::Process {
            query,
            exit_code: captured.status.code(),
        }))
    }
}

#[cfg(test)]
pub(crate) fn fixture_origin(output: &[u8]) -> Result<GitHubOrigin, Error> {
    effective_origin(output)
}

fn effective_origin(output: &[u8]) -> Result<GitHubOrigin, Error> {
    let output = std::str::from_utf8(output)
        .ok()
        .and_then(|output| output.strip_suffix('\n'))
        .ok_or(Error::Inspection(Inspection::Framing {
            query: Query::EffectiveOrigin,
        }))?;
    let mut repository = None;
    for url in output.split('\n') {
        if !repository_identity::safe_config_text(url) {
            return Err(Error::Ineligible(Ineligible::UnsafeEvidence));
        }
        let candidate = repository_identity::parse_url(url)
            .ok_or(Error::Ineligible(Ineligible::UnsupportedForm))?;
        if candidate.host != "github.com" {
            return Err(Error::Ineligible(Ineligible::UnsupportedHost));
        }
        if repository
            .as_ref()
            .is_some_and(|previous| previous != &candidate)
        {
            return Err(Error::Ineligible(Ineligible::ConflictingOrigins));
        }
        repository = Some(candidate);
    }
    let repository = repository.ok_or(Error::Ineligible(Ineligible::MissingOrigin))?;
    Ok(GitHubOrigin {
        owner: repository.owner,
        repository: repository.name,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        io::{self, Read},
        process::Command,
        sync::mpsc,
        thread,
        time::{Duration, Instant},
    };

    struct Fixture {
        directory: tempfile::TempDir,
        repo: std::path::PathBuf,
        global: std::path::PathBuf,
    }

    impl Fixture {
        fn new() -> Self {
            let parent = std::env::temp_dir();
            // Preserve Unix physical-root fixtures without passing Windows
            // canonicalize's \\?\ form through Git's HOME/config environment.
            #[cfg(not(windows))]
            let parent = parent.canonicalize().unwrap();
            let directory = tempfile::tempdir_in(parent).unwrap();
            let repo = directory.path().join("repo");
            fs::create_dir(&repo).unwrap();
            let global = directory.path().join("global");
            fs::write(&global, "").unwrap();
            let fixture = Self {
                directory,
                repo,
                global,
            };
            fixture.git(&fixture.repo, &["init", "--quiet"]);
            fixture
        }

        fn configure(&self, command: &mut Command) {
            command
                .env("HOME", self.directory.path())
                .env("XDG_CONFIG_HOME", self.directory.path().join("xdg"))
                .env("GIT_CONFIG_GLOBAL", &self.global)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env_remove("GIT_CONFIG")
                .env_remove("GIT_CONFIG_COUNT")
                .env_remove("GIT_CONFIG_PARAMETERS")
                .env_remove("GIT_TEMPLATE_DIR")
                .env_remove("GIT_AUTHOR_NAME")
                .env_remove("GIT_AUTHOR_EMAIL")
                .env_remove("GIT_COMMITTER_NAME")
                .env_remove("GIT_COMMITTER_EMAIL");
        }

        // Fixture setup may mutate only this temporary repository/configuration.
        // It has its own finite setup budget, never the product's inspection one.
        fn git(&self, directory: &Path, arguments: &[&str]) {
            let mut command = Command::new("git");
            command.current_dir(directory).args(arguments);
            self.configure(&mut command);
            for key in [
                "GIT_DIR",
                "GIT_WORK_TREE",
                "GIT_COMMON_DIR",
                "GIT_INDEX_FILE",
                "GIT_OBJECT_DIRECTORY",
                "GIT_ALTERNATE_OBJECT_DIRECTORIES",
            ] {
                command.env_remove(key);
            }
            let output = setup_capture(command);
            assert!(
                output.status.success(),
                "fixture Git command failed: {arguments:?}; status: {}; stderr: {}",
                output.status,
                String::from_utf8_lossy(&output.outputs[1]),
            );
        }

        fn inspect(&self, directory: &Path) -> Result<GitHubOrigin, Error> {
            let mut context = InspectionContext::new();
            inspect_using(directory, |query| {
                let mut command = badge_root::command(directory, query);
                self.configure(&mut command);
                context.query_fixture(query, command)
            })
        }

        fn origin(&self, value: &str) {
            self.git(&self.repo, &["config", "--add", "remote.origin.url", value]);
        }
    }

    // Use the existing owned runner, but retain stderr for setup failures rather
    // than reducing it to root inspection's stderr_empty flag. The owner remains
    // isolated with finite setup/cleanup and 64 KiB-per-stream output limits.
    fn setup_capture(command: Command) -> crate::badge_process::Completed<Vec<u8>> {
        let deadline = Instant::now() + Duration::from_secs(5);
        let (send, receive) = mpsc::sync_channel(1);
        thread::spawn(move || {
            let result = crate::badge_process::owned(
                command,
                || (Instant::now() >= deadline).then_some(crate::badge_process::Failure::Timeout),
                |pipe, _| {
                    thread::Builder::new().spawn(move || {
                        let mut bytes = Vec::new();
                        pipe.take(64 * 1024 + 1).read_to_end(&mut bytes)?;
                        if bytes.len() > 64 * 1024 {
                            return Err(io::Error::other("fixture Git output exceeded 64 KiB"));
                        }
                        Ok(bytes)
                    })
                },
            );
            let _ = send.send(result);
        });
        receive
            .recv_timeout(
                deadline.saturating_duration_since(Instant::now()) + crate::badge_process::CLEANUP,
            )
            .expect("bounded local fixture setup acknowledgement")
            .expect("bounded local fixture setup")
    }

    #[test]
    fn fixture_setup_retains_actual_git_stderr_on_failure() {
        let fixture = Fixture::new();
        let mut command = Command::new("git");
        command.current_dir(&fixture.repo).arg("--not-a-git-option");
        fixture.configure(&mut command);
        let output = setup_capture(command);
        assert!(!output.status.success());
        assert!(
            String::from_utf8_lossy(&output.outputs[1]).contains("--not-a-git-option"),
            "Git's actual stderr must survive the setup capture",
        );
    }

    #[cfg(windows)]
    #[test]
    fn fixture_configuration_uses_ordinary_windows_paths() {
        let fixture = Fixture::new();
        for path in [
            fixture.directory.path(),
            fixture.repo.as_path(),
            fixture.global.as_path(),
        ] {
            assert!(
                path.is_absolute()
                    && !matches!(
                        path.components().next(),
                        Some(std::path::Component::Prefix(prefix))
                            if matches!(
                                prefix.kind(),
                                std::path::Prefix::Verbatim(_)
                                    | std::path::Prefix::VerbatimDisk(_)
                                    | std::path::Prefix::VerbatimUNC(..)
                            )
                    ),
                "fixture Git paths must be ordinary absolute paths: {path:?}",
            );
        }
    }

    #[test]
    fn real_git_equivalent_all_fetch_urls_fold_to_one_private_identity() {
        let fixture = Fixture::new();
        for value in [
            "https://GitHub.com/Team/Repo.git",
            "ssh://git@github.com/team/repo",
            "git@GITHUB.COM:TEAM/REPO.git",
            "ssh://github.com/Team/Repo",
        ] {
            fixture.origin(value);
        }
        let origin = fixture.inspect(&fixture.repo).unwrap();
        assert_eq!(origin.owner(), "team");
        assert_eq!(origin.repository(), "repo");
    }

    #[test]
    fn real_git_conflicting_fetch_urls_are_not_reduced_to_the_first_one() {
        for other in ["https://github.com/other/repo", "git@github.com:team/other"] {
            let fixture = Fixture::new();
            fixture.origin("https://github.com/team/repo");
            fixture.origin(other);
            assert_eq!(
                fixture.inspect(&fixture.repo),
                Err(Error::Ineligible(Ineligible::ConflictingOrigins))
            );
        }
    }

    #[test]
    fn real_git_includes_and_instead_of_preserve_ordinary_configuration() {
        let fixture = Fixture::new();
        fixture.origin("gh:Team/Repo.git");
        let included = fixture.directory.path().join("included");
        fs::write(
            &included,
            "[url \"https://github.com/\"]\n\tinsteadOf = gh:\n",
        )
        .unwrap();
        // Let Git encode native path backslashes/quoting rather than embedding
        // an unescaped Windows path in configuration syntax.
        fixture.git(
            &fixture.repo,
            &[
                "config",
                "--file",
                fixture.global.to_str().unwrap(),
                "include.path",
                included.to_str().unwrap(),
            ],
        );
        assert_eq!(fixture.inspect(&fixture.repo).unwrap().repository(), "repo");
    }

    #[test]
    fn real_git_raw_laundering_is_refused_before_safe_effective_url() {
        for unsafe_prefix in [
            "https://user:secret@github.com/",
            "gh:team/../",
            "gh:team/%2e%2e/",
            "gh:team/\n",
            "gh:team/\u{1b}",
        ] {
            let fixture = Fixture::new();
            fixture.origin(&format!("{unsafe_prefix}repo"));
            fixture.git(
                &fixture.repo,
                &[
                    "config",
                    "--add",
                    "url.https://github.com/team/.insteadOf",
                    unsafe_prefix,
                ],
            );
            let error = fixture.inspect(&fixture.repo).unwrap_err();
            assert_eq!(error, Error::Ineligible(Ineligible::UnsafeEvidence));
            assert!(!format!("{error:?} {error}").contains("secret"));
        }
    }

    #[test]
    fn real_git_unused_unsafe_rewrite_is_not_ignored() {
        let fixture = Fixture::new();
        fixture.origin("https://github.com/team/repo");
        fixture.git(
            &fixture.repo,
            &[
                "config",
                "--add",
                "url.https://user:secret@github.com/.insteadOf",
                "unused:",
            ],
        );
        assert_eq!(
            fixture.inspect(&fixture.repo),
            Err(Error::Ineligible(Ineligible::UnsafeEvidence))
        );
    }

    #[test]
    fn real_git_missing_push_only_and_upstream_do_not_supply_origin_fetch_identity() {
        for kind in ["missing", "push-only", "upstream", "rewrite-only"] {
            let fixture = Fixture::new();
            match kind {
                "push-only" => fixture.git(
                    &fixture.repo,
                    &[
                        "config",
                        "remote.origin.pushurl",
                        "https://github.com/team/repo",
                    ],
                ),
                "upstream" => fixture.git(
                    &fixture.repo,
                    &[
                        "config",
                        "remote.upstream.url",
                        "https://github.com/team/repo",
                    ],
                ),
                "rewrite-only" => fixture.git(
                    &fixture.repo,
                    &["config", "url.https://github.com/.insteadOf", "gh:"],
                ),
                _ => (),
            }
            assert_eq!(
                fixture.inspect(&fixture.repo),
                Err(Error::Ineligible(Ineligible::MissingOrigin)),
                "{kind}"
            );
        }
    }

    #[test]
    fn real_git_other_hosts_and_unsupported_forms_are_distinct() {
        for (url, expected) in [
            ("https://gitlab.com/team/repo", Ineligible::UnsupportedHost),
            (
                "git@enterprise.example:team/repo",
                Ineligible::UnsupportedHost,
            ),
            (
                "https://github.com:443/team/repo",
                Ineligible::UnsupportedHost,
            ),
            (
                "ssh://git@github.com:22/team/repo",
                Ineligible::UnsupportedHost,
            ),
            ("http://github.com/team/repo", Ineligible::UnsupportedForm),
            ("git://github.com/team/repo", Ineligible::UnsupportedForm),
            ("file:///team/repo", Ineligible::UnsupportedForm),
            ("../team/repo", Ineligible::UnsafeEvidence),
        ] {
            let fixture = Fixture::new();
            fixture.origin(url);
            assert_eq!(
                fixture.inspect(&fixture.repo),
                Err(Error::Ineligible(expected)),
                "{url}"
            );
        }
    }

    #[test]
    fn real_git_nested_and_non_git_locations_do_not_redirect() {
        let fixture = Fixture::new();
        fixture.origin("https://github.com/team/repo");
        let nested = fixture.repo.join("nested");
        fs::create_dir(&nested).unwrap();
        for directory in [nested.as_path(), fixture.directory.path()] {
            assert_eq!(
                fixture.inspect(directory),
                Err(Error::Inspection(Inspection::Root(
                    badge_root::Error::UnsafeMarker
                )))
            );
        }
    }

    #[test]
    fn real_git_linked_worktree_uses_its_own_confirmed_root() {
        let fixture = Fixture::new();
        fixture.origin("https://github.com/team/repo");
        fixture.git(
            &fixture.repo,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.com",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "--allow-empty",
                "--no-verify",
                "--quiet",
                "-m",
                "fixture",
            ],
        );
        let linked = fixture.directory.path().join("linked");
        fixture.git(
            &fixture.repo,
            &[
                "worktree",
                "add",
                "--quiet",
                "--detach",
                linked.to_str().unwrap(),
            ],
        );
        assert_eq!(fixture.inspect(&linked).unwrap().owner(), "team");
    }

    #[cfg(unix)]
    #[test]
    fn unsafe_git_marker_refuses_before_any_query() {
        let fixture = Fixture::new();
        let unsafe_root = fixture.directory.path().join("unsafe");
        fs::create_dir(&unsafe_root).unwrap();
        std::os::unix::fs::symlink(fixture.repo.join(".git"), unsafe_root.join(".git")).unwrap();
        let result = inspect_using(&unsafe_root, |_| {
            panic!("unsafe marker must not start a query")
        });
        assert_eq!(
            result,
            Err(Error::Inspection(Inspection::Root(
                badge_root::Error::UnsafeMarker
            )))
        );
    }

    // Child-only environment exercises the actual public inspection function,
    // without unsafe process-global environment edits in parallel Rust tests.
    #[test]
    fn inspection_fixture() {
        let Some(directory) = std::env::var_os("HYDRAGEN_BADGE_REPOSITORY_FIXTURE") else {
            return;
        };
        let origin =
            inspect(Path::new(&directory)).expect("actual inspection must isolate routing");
        assert_eq!((origin.owner(), origin.repository()), ("team", "repo"));
    }

    #[test]
    fn actual_inspection_ignores_inherited_repository_routing() {
        let fixture = Fixture::new();
        fixture.origin("https://github.com/team/repo");
        let other = fixture.directory.path().join("other");
        fs::create_dir(&other).unwrap();
        fixture.git(&other, &["init", "--quiet"]);
        fixture.git(
            &other,
            &[
                "config",
                "remote.origin.url",
                "https://github.com/wrong/other",
            ],
        );
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.args([
            "--exact",
            "badge_repository::tests::inspection_fixture",
            "--nocapture",
        ]);
        fixture.configure(&mut command);
        command
            .env("HYDRAGEN_BADGE_REPOSITORY_FIXTURE", &fixture.repo)
            .env("GIT_DIR", other.join(".git"))
            .env("GIT_WORK_TREE", &other)
            .env("GIT_COMMON_DIR", other.join(".git"))
            .env("GIT_PREFIX", "wrong/");
        let output =
            badge_root::fixture_capture(command, Instant::now() + Duration::from_secs(5)).unwrap();
        assert!(output.status.success(), "routing fixture failed");
    }

    #[test]
    fn effective_framing_and_unsafe_evidence_do_not_retain_raw_payloads() {
        for bytes in [b"https://github.com/team/repo".as_slice(), b"\xff\n"] {
            assert_eq!(
                effective_origin(bytes),
                Err(Error::Inspection(Inspection::Framing {
                    query: Query::EffectiveOrigin
                }))
            );
        }
        for url in [
            "https://user:secret@github.com/team/repo",
            "ssh://alex@github.com/team/repo",
            "https://github.com/team/../repo",
            "https://github.com/team/repo%2fnext",
            "https://github.com/team/repo\r",
        ] {
            let error = effective_origin(format!("{url}\n").as_bytes()).unwrap_err();
            assert_eq!(error, Error::Ineligible(Ineligible::UnsafeEvidence));
            assert!(!format!("{error:?} {error}").contains("secret"));
        }
    }

    #[cfg(any(unix, windows))]
    fn captured(code: i32, stdout: Vec<u8>, stderr_empty: bool) -> Captured {
        #[cfg(unix)]
        let status = {
            use std::os::unix::process::ExitStatusExt;
            std::process::ExitStatus::from_raw(code << 8)
        };
        #[cfg(windows)]
        let status = {
            use std::os::windows::process::ExitStatusExt;
            std::process::ExitStatus::from_raw(code as u32)
        };
        Captured {
            status,
            stdout,
            stderr_empty,
        }
    }

    fn mock_root() -> tempfile::TempDir {
        let root = tempfile::tempdir_in(std::env::temp_dir().canonicalize().unwrap()).unwrap();
        fs::create_dir(root.path().join(".git")).unwrap();
        root
    }

    fn root_output(root: &Path) -> Vec<u8> {
        format!("true\nfalse\n{}\n", root.display()).into_bytes()
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn only_empty_clean_config_status_one_means_no_candidates() {
        for (code, bytes, stderr_empty, expected) in [
            (
                1,
                Vec::new(),
                true,
                Error::Ineligible(Ineligible::MissingOrigin),
            ),
            (
                1,
                b"unexpected".to_vec(),
                true,
                Error::Inspection(Inspection::Process {
                    query: Query::OriginConfig,
                    exit_code: Some(1),
                }),
            ),
            (
                1,
                Vec::new(),
                false,
                Error::Inspection(Inspection::Process {
                    query: Query::OriginConfig,
                    exit_code: Some(1),
                }),
            ),
            (
                2,
                Vec::new(),
                true,
                Error::Inspection(Inspection::Process {
                    query: Query::OriginConfig,
                    exit_code: Some(2),
                }),
            ),
            (
                0,
                b"remote.origin.url\nhttps://github.com/team/repo".to_vec(),
                true,
                Error::Inspection(Inspection::Framing {
                    query: Query::OriginConfig,
                }),
            ),
            (
                0,
                b"url.https://github.com/.insteadof\ngh:\0".to_vec(),
                true,
                Error::Ineligible(Ineligible::MissingOrigin),
            ),
        ] {
            let root = mock_root();
            let mut calls = Vec::new();
            let result = inspect_using(root.path(), |query| {
                calls.push(query);
                match query {
                    Query::Root => Ok(captured(0, root_output(root.path()), true)),
                    Query::OriginConfig => Ok(captured(code, bytes.clone(), stderr_empty)),
                    Query::EffectiveOrigin => {
                        panic!("failed/missing raw observation must not query effective URLs")
                    }
                }
            });
            assert_eq!(result, Err(expected));
            assert_eq!(calls, [Query::Root, Query::OriginConfig]);
        }
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn unsafe_raw_proof_precedes_effective_urls_and_errors_never_store_secrets() {
        for bytes in [
            b"remote.origin.url\nhttps://user:secret@github.com/team/repo\0".as_slice(),
            b"remote.origin.url\ngh:team/../repo\0",
            b"remote.origin.url\ngh:team/repo\0url.https://user:secret@github.com/.insteadof\ngh:\0",
            b"remote.origin.url\ngh:team/repo\0url.https://github.com/.insteadof\ngh:\n\0",
        ] {
            let root = mock_root();
            let result = inspect_using(root.path(), |query| match query {
                Query::Root => Ok(captured(0, root_output(root.path()), true)),
                Query::OriginConfig => Ok(captured(0, bytes.to_vec(), true)),
                Query::EffectiveOrigin => panic!("unsafe raw evidence must not reach effective URL inspection"),
            });
            let error = result.unwrap_err();
            assert_eq!(error, Error::Ineligible(Ineligible::UnsafeEvidence));
            assert!(!format!("{error:?} {error}").contains("secret"));
        }
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn timeout_overflow_unavailable_and_incomplete_cleanup_end_the_query_sequence() {
        for failed_query in [Query::Root, Query::OriginConfig, Query::EffectiveOrigin] {
            for source in [
                badge_root::Error::Timeout,
                badge_root::Error::Overflow,
                badge_root::Error::Unavailable,
                badge_root::Error::Cleanup,
            ] {
                let root = mock_root();
                let mut calls = Vec::new();
                let result = inspect_using(root.path(), |query| {
                    calls.push(query);
                    if query == failed_query {
                        return Err(source);
                    }
                    match query {
                        Query::Root => Ok(captured(0, root_output(root.path()), true)),
                        Query::OriginConfig => Ok(captured(
                            0,
                            b"remote.origin.url\nhttps://github.com/team/repo\0".to_vec(),
                            true,
                        )),
                        Query::EffectiveOrigin => panic!("failure must have ended inspection"),
                    }
                });
                assert_eq!(result, Err(runner(failed_query, source)));
                assert_eq!(calls.last(), Some(&failed_query));
                assert_eq!(
                    calls.len(),
                    match failed_query {
                        Query::Root => 1,
                        Query::OriginConfig => 2,
                        Query::EffectiveOrigin => 3,
                    }
                );
            }
        }
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn malformed_root_and_effective_status_fail_without_fallback() {
        let root = mock_root();
        let mut calls = Vec::new();
        let result = inspect_using(root.path(), |query| {
            calls.push(query);
            Ok(captured(0, b"true\nfalse\nrelative\n".to_vec(), true))
        });
        assert_eq!(
            result,
            Err(Error::Inspection(Inspection::Root(
                badge_root::Error::Malformed
            )))
        );
        assert_eq!(calls, [Query::Root]);
        let result = inspect_using(root.path(), |query| match query {
            Query::Root => Ok(captured(0, root_output(root.path()), true)),
            Query::OriginConfig => Ok(captured(
                0,
                b"remote.origin.url\nhttps://github.com/team/repo\0".to_vec(),
                true,
            )),
            Query::EffectiveOrigin => Ok(captured(7, Vec::new(), false)),
        });
        assert_eq!(
            result,
            Err(Error::Inspection(Inspection::Process {
                query: Query::EffectiveOrigin,
                exit_code: Some(7)
            }))
        );
    }

    #[cfg(unix)]
    mod scripts {
        use super::*;

        fn command(root: &Path, query: Query, before_root: &str, before_config: &str) -> Command {
            let script = format!(
                "printf '%s\\n' \"$1\" >> \"$LOG\"\ncase \"$1\" in\nroot) {before_root}\nprintf 'true\\nfalse\\n%s\\n' \"$ROOT\";;\nconfig) {before_config}\nprintf 'remote.origin.url\\nhttps://github.com/team/repo\\000';;\norigin) printf 'https://github.com/team/repo\\n';;\nesac"
            );
            let mut command = Command::new("/bin/sh");
            command
                .args([
                    "-c",
                    &script,
                    "badge-query-fixture",
                    match query {
                        Query::Root => "root",
                        Query::OriginConfig => "config",
                        Query::EffectiveOrigin => "origin",
                    },
                ])
                .env("ROOT", root)
                .env("LOG", root.join("queries"));
            command
        }

        #[test]
        fn execution_deadline_is_shared_across_queries_not_restarted() {
            let root = mock_root();
            let mut context = InspectionContext::new();
            let start = Instant::now();
            let result = inspect_using(root.path(), |query| {
                context.query_fixture(
                    query,
                    command(root.path(), query, "/bin/sleep 0.30", "/bin/sleep 0.30"),
                )
            });
            assert_eq!(
                result,
                Err(runner(Query::OriginConfig, badge_root::Error::Timeout))
            );
            assert!(start.elapsed() < Duration::from_secs(2));
            assert_eq!(
                fs::read_to_string(root.path().join("queries")).unwrap(),
                "root\nconfig\n"
            );
        }

        #[test]
        fn combined_capture_limit_spans_queries_and_both_streams() {
            let root = mock_root();
            let flood = "i=0; while [ \"$i\" -lt 1000 ]; do printf '0123456789012345678901234567890123456789' >&2; i=$((i+1)); done";
            // Each query on its own is below 64 KiB; only the shared observation
            // budget rejects their combined stdout/stderr bytes.
            for query in [Query::Root, Query::OriginConfig] {
                let captured = badge_root::fixture_capture(
                    command(root.path(), query, flood, flood),
                    Instant::now() + Duration::from_secs(5),
                )
                .unwrap();
                assert!(captured.status.success());
                assert!(!captured.stderr_empty);
            }
            fs::write(root.path().join("queries"), "").unwrap();
            let mut context = InspectionContext::new();
            let result = inspect_using(root.path(), |query| {
                context.query_fixture(query, command(root.path(), query, flood, flood))
            });
            assert_eq!(
                result,
                Err(runner(Query::OriginConfig, badge_root::Error::Overflow))
            );
            assert_eq!(
                fs::read_to_string(root.path().join("queries")).unwrap(),
                "root\nconfig\n"
            );
            let next = context.query_fixture(
                Query::EffectiveOrigin,
                command(root.path(), Query::EffectiveOrigin, "", ""),
            );
            assert!(matches!(next, Err(badge_root::Error::Unavailable)));
            assert_eq!(
                fs::read_to_string(root.path().join("queries")).unwrap(),
                "root\nconfig\n"
            );
        }

        #[test]
        fn unexpected_status_poisons_context_before_another_command_can_start() {
            let root = mock_root();
            let mut context = InspectionContext::new();
            let result = inspect_using(root.path(), |query| {
                context.query_fixture(query, command(root.path(), query, "exit 7", ""))
            });
            assert_eq!(
                result,
                Err(Error::Inspection(Inspection::Process {
                    query: Query::Root,
                    exit_code: Some(7)
                }))
            );
            let next = context.query_fixture(
                Query::OriginConfig,
                command(root.path(), Query::OriginConfig, "", ""),
            );
            assert!(matches!(next, Err(badge_root::Error::Unavailable)));
            assert_eq!(
                fs::read_to_string(root.path().join("queries")).unwrap(),
                "root\n"
            );
        }

        #[test]
        fn unavailable_executable_is_a_typed_inspection_failure() {
            let root = mock_root();
            let mut context = InspectionContext::new();
            let result = inspect_using(root.path(), |query| {
                context.query_fixture(query, Command::new(root.path().join("missing-git")))
            });
            assert_eq!(
                result,
                Err(runner(Query::Root, badge_root::Error::Unavailable))
            );
            assert!(!root.path().join("queries").exists());
        }
    }
}
