use std::ffi::{OsStr, OsString};
use std::process::Command;

use hydragen::layer_manifest::schema;
use serde_json::Value;

use super::{
    ContactField, ContactInput, Context, Source, normalize_candidate, normalize_with, process,
    safe_component,
};

const QUERY: &str = "query($after: String) { viewer { login websiteUrl url organizations(first: 100, after: $after) { nodes { name login email websiteUrl url } pageInfo { hasNextPage endCursor } } } }";
const QUERY_WITH_EMAIL: &str = "query($after: String) { viewer { login email websiteUrl url organizations(first: 100, after: $after) { nodes { name login email websiteUrl url } pageInfo { hasNextPage endCursor } } } }";

type RequestRunner<'a> = dyn FnMut(Command, &Context) -> Result<Vec<u8>, process::Failure> + 'a;

#[cfg(test)]
thread_local! {
    // Scoped to the collecting fixture's worker, never another concurrently
    // scheduled test. Trace only execution facts, not response bodies or stderr.
    static REQUEST_TRACE: std::cell::RefCell<Option<std::sync::mpsc::Sender<String>>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
fn trace_request(context: &Context, arguments: &[&str], phase: &str) {
    REQUEST_TRACE.with(|trace| {
        if let Some(trace) = trace.borrow().as_ref() {
            let _ = trace.send(format!(
                "request={} {phase}; active={} now={:?} deadline={:?}",
                arguments[0],
                context.active(),
                context.now(),
                context.effective_deadline(),
            ));
        }
    });
}

pub(super) fn collect(context: &Context) -> Result<(), schema::Error> {
    let Some(host) = selected_host(std::env::var_os("GH_HOST")) else {
        return Ok(());
    };
    collect_with(context, OsStr::new("gh"), &host, |_| {})
}

pub(super) fn selected_host(value: Option<OsString>) -> Option<String> {
    match value {
        None => Some("github.com".into()),
        Some(host) if host.is_empty() => Some("github.com".into()),
        // An unusable explicit host must not silently send requests elsewhere.
        Some(host) => host.into_string().ok(),
    }
}

fn request(
    context: &Context,
    executable: &OsStr,
    host: &str,
    arguments: &[&str],
    configure: &impl Fn(&mut Command),
    run: &mut RequestRunner<'_>,
) -> Option<Value> {
    serde_json::from_slice(&request_output(
        context, executable, host, arguments, configure, run,
    )?)
    .ok()
}

fn request_output(
    context: &Context,
    executable: &OsStr,
    host: &str,
    arguments: &[&str],
    configure: &impl Fn(&mut Command),
    run: &mut RequestRunner<'_>,
) -> Option<Vec<u8>> {
    if !context.active() {
        #[cfg(test)]
        trace_request(context, arguments, "skipped inactive");
        return None;
    }
    let mut command = Command::new(executable);
    // Inherit gh's selected authentication. Never inspect credentials or ask gh
    // to enumerate/switch accounts. Explicit host prevents repository inference.
    command.args(["api", "--hostname", host]);
    command.args(arguments);
    command
        .env("GH_PROMPT_DISABLED", "1")
        .env("GIT_TERMINAL_PROMPT", "0");
    configure(&mut command);
    #[cfg(test)]
    trace_request(context, arguments, "started");
    let result = run(command, context);
    #[cfg(test)]
    trace_request(
        context,
        arguments,
        &format!("completed result={:?}", result.as_ref().map(Vec::len)),
    );
    result.ok()
}

// GitHub gates even the public GraphQL User.email field on additional token
// scopes. Reuse headers from the existing profile request, never an auth probe
// or a failed-query retry. Unknown/missing scope evidence omits only that field.
fn profile_response(output: &[u8]) -> Option<(Value, bool)> {
    let response = std::str::from_utf8(output).ok()?;
    let (headers, body) = if response.starts_with("HTTP/") {
        response
            .split_once("\r\n\r\n")
            .or_else(|| response.split_once("\n\n"))?
    } else {
        ("", response)
    };
    let public_email_available =
        headers
            .lines()
            .filter_map(|line| line.split_once(':'))
            .any(|(name, value)| {
                name.eq_ignore_ascii_case("x-oauth-scopes")
                    && value
                        .split(',')
                        .any(|scope| matches!(scope.trim(), "user" | "read:user" | "user:email"))
            });
    Some((serde_json::from_str(body).ok()?, public_email_available))
}

fn usable_name(value: &Value) -> Result<Option<String>, schema::Error> {
    if let Some(name) = value.get("name").and_then(Value::as_str)
        && let Some(name) = normalize_candidate(name)?
    {
        return Ok(Some(name));
    }
    match value.get("login").and_then(Value::as_str) {
        Some(login) => normalize_candidate(login),
        None => Ok(None),
    }
}

/// This is a construction-safety boundary, not a second author-URL validator.
/// Only authority/path components that cannot introduce userinfo, a different
/// host, path traversal, escaping, query, or fragment may be concatenated.
fn fallback_profile_url(host: &str, login: &str) -> Option<String> {
    if login.is_empty()
        || !login
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return None;
    }
    let (hostname, port) = if let Some(rest) = host.strip_prefix('[') {
        let (address, suffix) = rest.split_once(']')?;
        address.parse::<std::net::Ipv6Addr>().ok()?;
        (
            None,
            if suffix.is_empty() {
                None
            } else {
                Some(suffix.strip_prefix(':')?)
            },
        )
    } else {
        let (hostname, port) = host
            .split_once(':')
            .map_or((host, None), |(name, port)| (name, Some(port)));
        (Some(hostname), port)
    };
    if let Some(hostname) = hostname
        && (hostname.is_empty()
            || !hostname.split('.').all(|label| {
                !label.is_empty()
                    && label.starts_with(|c: char| c.is_ascii_alphanumeric())
                    && label.ends_with(|c: char| c.is_ascii_alphanumeric())
                    && label
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            }))
    {
        return None;
    }
    if let Some(port) = port
        && (port.is_empty()
            || !port.bytes().all(|byte| byte.is_ascii_digit())
            || port.parse::<u16>().ok()? == 0)
    {
        return None;
    }
    Some(format!("https://{host}/{login}"))
}

fn contacts(
    value: &Value,
    website_key: &str,
    profile_key: &str,
    fallback: Option<String>,
    public_email: bool,
) -> Result<Vec<(ContactField, String)>, schema::Error> {
    let mut contacts = Vec::new();
    if public_email && let Some(email) = value.get("email").and_then(Value::as_str) {
        contacts.push((ContactField::Email, email.to_owned()));
    }
    if let Some(website) = value.get(website_key).and_then(Value::as_str) {
        contacts.push((ContactField::Website, website.to_owned()));
    }
    // REST `url` is an API resource, never a profile contact. The caller supplies
    // `html_url` for REST and the documented profile `url` for GraphQL.
    let profile = value
        .get(profile_key)
        .and_then(Value::as_str)
        .map(|value| normalize_with(value, &|value| schema::validate_field("author.url", value)))
        .transpose()?
        .flatten()
        .or(fallback);
    if let Some(profile) = profile {
        contacts.push((ContactField::ProfileUrl, profile));
    }
    Ok(contacts)
}

fn contact_inputs(contacts: &[(ContactField, String)]) -> Vec<ContactInput<'_>> {
    contacts
        .iter()
        .map(|(field, value)| ContactInput {
            field: *field,
            value,
        })
        .collect()
}

fn collect_with(
    context: &Context,
    executable: &OsStr,
    host: &str,
    configure: impl Fn(&mut Command),
) -> Result<(), schema::Error> {
    // Production always uses the owned runner. Injection happens only after
    // shared command construction, host selection and prompt controls.
    collect_with_runner(
        context,
        executable,
        host,
        configure,
        &mut |command, context| process::run(command, context, None),
    )
}

fn collect_with_runner(
    context: &Context,
    executable: &OsStr,
    host: &str,
    configure: impl Fn(&mut Command),
    run: &mut RequestRunner<'_>,
) -> Result<(), schema::Error> {
    if !safe_component(host) {
        return Ok(());
    }
    let Some((profile, public_email_available)) = request_output(
        context,
        executable,
        host,
        &["user", "--include"],
        &configure,
        run,
    )
    .and_then(|output| profile_response(&output)) else {
        return Ok(());
    };
    let Some(login) = profile
        .get("login")
        .and_then(Value::as_str)
        .filter(|login| safe_component(login))
    else {
        return Ok(());
    };
    let profile_contacts = contacts(
        &profile,
        "blog",
        "html_url",
        fallback_profile_url(host, login),
        false,
    )?;
    if let Some(name) = usable_name(&profile)?
        && !context.publish_contacts(
            &name,
            Source::GithubProfile {
                login: login.into(),
                host: host.into(),
            },
            &contact_inputs(&profile_contacts),
        )?
    {
        return Ok(());
    }
    let mut cursor: Option<String> = None;
    while context.active() {
        let mut arguments = vec!["graphql", "-f", "query", "-F", "after=null"];
        let query = format!(
            "query={}",
            if public_email_available {
                QUERY_WITH_EMAIL
            } else {
                QUERY
            }
        );
        arguments[2] = &query;
        let after;
        if let Some(cursor) = &cursor {
            after = format!("after={cursor}");
            arguments[4] = &after;
            // Use raw -f for cursor strings; typed -F interprets numeric cursors.
            arguments[3] = "-f";
        }
        let Some(page) = request(context, executable, host, &arguments, &configure, run) else {
            break;
        };
        if page
            .get("errors")
            .is_some_and(|errors| !errors.as_array().is_some_and(Vec::is_empty))
        {
            break;
        }
        let Some(viewer) = page.pointer("/data/viewer") else {
            break;
        };
        if viewer.get("login").and_then(Value::as_str) != Some(login) {
            break;
        }
        let viewer_contacts = contacts(viewer, "websiteUrl", "url", None, public_email_available)?;
        if !context.enrich_github_profile(host, login, &contact_inputs(&viewer_contacts))? {
            return Ok(());
        }
        let Some(organizations) = viewer.get("organizations") else {
            break;
        };
        let Some(nodes) = organizations.get("nodes").and_then(Value::as_array) else {
            break;
        };
        // Request and accept no more than 100 entries per page.
        if nodes.len() > 100 {
            break;
        }
        for organization in nodes {
            let Some(org_login) = organization
                .get("login")
                .and_then(Value::as_str)
                .filter(|login| safe_component(login))
            else {
                continue;
            };
            let org_contacts = contacts(
                organization,
                "websiteUrl",
                "url",
                fallback_profile_url(host, org_login),
                true,
            )?;
            if let Some(name) = usable_name(organization)?
                && !context.publish_contacts(
                    &name,
                    Source::GithubOrganization {
                        login: org_login.into(),
                        host: host.into(),
                    },
                    &contact_inputs(&org_contacts),
                )?
            {
                return Ok(());
            }
        }
        let Some(info) = organizations.get("pageInfo") else {
            break;
        };
        if info.get("hasNextPage").and_then(Value::as_bool) != Some(true) {
            break;
        }
        let Some(next) = info
            .get("endCursor")
            .and_then(Value::as_str)
            .filter(|cursor| !cursor.is_empty())
        else {
            break;
        };
        // A broken server repeating its cursor must not create an endless loop.
        if cursor.as_deref() == Some(next) {
            break;
        }
        cursor = Some(next.to_owned());
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn collect_for_tests(
    context: &Context,
    executable: &OsStr,
    host: &str,
    configure: impl Fn(&mut Command),
    trace: std::sync::mpsc::Sender<String>,
) -> Result<(), schema::Error> {
    struct RestoreTrace(Option<std::sync::mpsc::Sender<String>>);
    impl Drop for RestoreTrace {
        fn drop(&mut self) {
            REQUEST_TRACE.with(|trace| {
                trace.replace(self.0.take());
            });
        }
    }
    let _restore = RestoreTrace(REQUEST_TRACE.with(|current| current.replace(Some(trace))));
    collect_with(context, executable, host, configure)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use std::sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc,
    };
    use std::time::{Duration, Instant};

    fn fake(directory: &Path, script: &str) -> std::path::PathBuf {
        let path = directory.join("fake-gh");
        fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        path
    }

    struct Response {
        arguments: Vec<String>,
        outcome: Result<Vec<u8>, process::Failure>,
    }

    impl Response {
        fn profile(outcome: Result<Vec<u8>, process::Failure>) -> Self {
            Self {
                arguments: vec!["user".into(), "--include".into()],
                outcome,
            }
        }

        fn page(
            email: bool,
            cursor: Option<&str>,
            outcome: Result<Vec<u8>, process::Failure>,
        ) -> Self {
            Self {
                arguments: vec![
                    "graphql".into(),
                    "-f".into(),
                    format!("query={}", if email { QUERY_WITH_EMAIL } else { QUERY }),
                    if cursor.is_some() { "-f" } else { "-F" }.into(),
                    format!("after={}", cursor.unwrap_or("null")),
                ],
                outcome,
            }
        }
    }

    // Response-data contracts: no subprocess, pipe capture, or scheduling.
    // Each exchange is explicit; an extra/missing request or mismatched command
    // fails here, rather than becoming an empty optional-discovery result.
    fn run_responses(
        host: &str,
        responses: Vec<Response>,
    ) -> (Vec<super::super::Choice>, String, String) {
        use std::collections::{BTreeMap, VecDeque};
        let now = Instant::now();
        let context = Context::with_clock_for_tests(Arc::new(move || now));
        let mut pending = VecDeque::from(responses);
        let mut requests = Vec::new();
        let mut outcomes = Vec::new();
        let result = collect_with_runner(
            &context,
            OsStr::new("response-fixture-gh"),
            host,
            |_| {},
            &mut |command, context| {
                assert!(context.active());
                assert_eq!(command.get_program(), OsStr::new("response-fixture-gh"));
                assert_eq!(command.get_current_dir(), None);
                let response = pending.pop_front().unwrap_or_else(|| {
                    panic!(
                        "unexpected request: {:?}",
                        command.get_args().collect::<Vec<_>>()
                    )
                });
                let arguments = ["api", "--hostname", host]
                    .into_iter()
                    .map(OsString::from)
                    .chain(response.arguments.iter().map(OsString::from))
                    .collect::<Vec<_>>();
                assert_eq!(
                    command.get_args().collect::<Vec<_>>(),
                    arguments
                        .iter()
                        .map(OsString::as_os_str)
                        .collect::<Vec<_>>(),
                    "request order and exact host/arguments must match",
                );
                let environment = command
                    .get_envs()
                    .map(|(key, value)| (key.to_owned(), value.map(OsStr::to_owned)))
                    .collect::<BTreeMap<_, _>>();
                assert_eq!(
                    environment,
                    BTreeMap::from([
                        (
                            OsString::from("GH_PROMPT_DISABLED"),
                            Some(OsString::from("1"))
                        ),
                        (
                            OsString::from("GIT_TERMINAL_PROMPT"),
                            Some(OsString::from("0"))
                        ),
                    ]),
                    "shared command construction must disable prompts without changing authentication",
                );
                requests.push(
                    arguments
                        .iter()
                        .map(|arg| arg.to_str().unwrap())
                        .collect::<Vec<_>>()
                        .join(" "),
                );
                outcomes.push(format!("{:?}", response.outcome.as_ref().map(Vec::len)));
                response.outcome
            },
        );
        let requests = requests.join("\n");
        let diagnostics = format!(
            "response-data fixture: collection={result:?}; active={}; now={:?}; deadline={:?}; requests={requests:?}; outcomes={outcomes:?}; remaining={}",
            context.active(),
            context.now(),
            context.effective_deadline(),
            pending.len(),
        );
        assert!(
            pending.is_empty(),
            "expected requests were not delivered; {diagnostics}"
        );
        result.unwrap_or_else(|error| panic!("collection failed: {error}; {diagnostics}"));
        let choices = context.choices_for_tests().unwrap();
        (choices, requests, diagnostics)
    }

    fn collect_responses(profile: Value, page: Value) -> (Vec<super::super::Choice>, String) {
        collect_responses_on_host(profile, page, "enterprise.example")
    }

    fn collect_responses_on_host(
        profile: Value,
        page: Value,
        host: &str,
    ) -> (Vec<super::super::Choice>, String) {
        collect_responses_with_headers(
            profile,
            page,
            host,
            "HTTP/2.0 200 OK\r\nX-Oauth-Scopes: read:user\r\n\r\n",
            false,
        )
    }

    fn collect_responses_with_headers(
        profile: Value,
        page: Value,
        host: &str,
        headers: &str,
        reject_viewer_email: bool,
    ) -> (Vec<super::super::Choice>, String) {
        let (choices, requests, _) =
            collect_responses_with_diagnostics(profile, page, host, headers, reject_viewer_email);
        (choices, requests)
    }

    fn collect_responses_with_diagnostics(
        profile: Value,
        page: Value,
        host: &str,
        headers: &str,
        reject_viewer_email: bool,
    ) -> (Vec<super::super::Choice>, String, String) {
        run_responses(
            host,
            vec![
                Response::profile(Ok(format!("{headers}{profile}").into_bytes())),
                Response::page(
                    !reject_viewer_email,
                    None,
                    Ok(page.to_string().into_bytes()),
                ),
            ],
        )
    }

    #[test]
    fn invalid_native_host_stops_both_collectors_without_starting_helpers() {
        use std::os::unix::ffi::OsStringExt;
        const ROLE: &str = "HYDRAGEN_INVALID_NATIVE_HOST_FIXTURE";
        const FILTER: &str = "author_discovery::github::tests::invalid_native_host_stops_both_collectors_without_starting_helpers";
        if std::env::var_os(ROLE).as_deref() == Some(OsStr::new("child")) {
            let directory = std::env::current_dir().unwrap();
            assert!(directory.join(".git").is_dir());
            let host = std::env::var_os("GH_HOST").unwrap();
            assert!(
                host.into_string().is_err(),
                "fixture must supply a native non-UTF-8 host"
            );
            let context = Context::for_tests();
            context.publish("Kept author", Source::AccountName).unwrap();
            let before = context.choices_for_tests().unwrap();
            collect(&context).unwrap();
            super::super::repository::collect(
                &directory,
                &context,
                context.now() + Duration::from_millis(500),
            );
            assert_eq!(context.choices_for_tests().unwrap(), before);
            assert!(context.active());
            assert!(!directory.join("helper-started").exists());
            return;
        }

        let directory = tempfile::tempdir().unwrap();
        fs::create_dir(directory.path().join(".git")).unwrap();
        // If either collector falls back to a host or starts a tool, record it.
        // Absolute shell paths keep these sentinels independent of PATH.
        for tool in ["git", "gh"] {
            let path = directory.path().join(tool);
            fs::write(
                &path,
                "#!/bin/sh\nprintf '%s\\n' \"$0\" >> helper-started\nexit 1\n",
            )
            .unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", FILTER, "--nocapture"])
            .current_dir(directory.path())
            .env(ROLE, "child")
            .env("GH_HOST", OsString::from_vec(vec![0xff]))
            .env("PATH", directory.path());
        // No global environment mutation and no serial execution. Keep the
        // coverage environment inherited for the isolated child as well.
        let output =
            super::super::identity::tests::fixture_output(command, Duration::from_secs(10))
                .unwrap();
        assert!(
            output.status.success(),
            "invalid-host subprocess failed: {output:?}"
        );
        assert!(!directory.path().join("helper-started").exists());
    }

    #[test]
    fn incomplete_pages_stop_without_discarding_the_verified_profile() {
        use serde_json::json;
        let profile = json!({"login": "viewer", "name": "Verified person"});
        let oversized = vec![json!({"login": "must-not-be-accepted"}); 101];
        for page in [
            json!({}),
            json!({"data": {"viewer": {"login": "viewer"}}}),
            json!({"data": {"viewer": {"login": "viewer", "organizations": {}}}}),
            json!({"data": {"viewer": {"login": "viewer", "organizations": {"nodes": oversized}}}}),
            json!({"data": {"viewer": {"login": "viewer", "organizations": {"nodes": []}}}}),
            json!({"data": {"viewer": {"login": "viewer", "organizations": {
                "nodes": [], "pageInfo": {"hasNextPage": true, "endCursor": ""}
            }}}}),
        ] {
            let (choices, requests) = collect_responses(profile.clone(), page.clone());
            assert_eq!(requests.lines().count(), 2, "{page}");
            assert_eq!(choices.len(), 1, "{page}");
            assert_eq!(choices[0].name, "Verified person");
            assert_eq!(
                choices[0].urls[0].value,
                "https://enterprise.example/viewer"
            );
        }
    }

    #[test]
    fn repeated_cursor_stops_after_one_followup_without_repeating_memberships() {
        use serde_json::json;
        let page = json!({"data": {"viewer": {"login": "viewer", "organizations": {
            "nodes": [{"login": "team", "name": "Team"}],
            "pageInfo": {"hasNextPage": true, "endCursor": "same-cursor"}
        }}}})
        .to_string()
        .into_bytes();
        let (choices, requests, _) = run_responses(
            "enterprise.example",
            vec![
                Response::profile(Ok(br#"{"login":"viewer"}"#.to_vec())),
                Response::page(false, None, Ok(page.clone())),
                Response::page(false, Some("same-cursor"), Ok(page)),
            ],
        );
        assert_eq!(requests.lines().count(), 3);
        assert!(
            requests
                .lines()
                .last()
                .unwrap()
                .contains("-f after=same-cursor")
        );
        assert_eq!(choices.len(), 2);
        assert_eq!(choices[1].name, "Team");
        assert_eq!(choices[1].urls.len(), 1);
    }

    #[test]
    fn invalid_profile_login_never_requests_memberships() {
        use serde_json::json;
        for profile in [json!({"name": "No login"}), json!({"login": "bad\nlogin"})] {
            let (choices, requests, _) = run_responses(
                "enterprise.example",
                vec![Response::profile(Ok(profile.to_string().into_bytes()))],
            );
            assert!(choices.is_empty());
            assert_eq!(requests.lines().count(), 1);
            assert!(requests.contains("user --include"));
        }
        assert_eq!(usable_name(&json!({"name": null})).unwrap(), None);
    }

    #[test]
    fn closed_request_does_not_configure_or_spawn_a_helper() {
        let context = Context::for_tests();
        context.close_for_tests();
        assert_eq!(
            request_output(
                &context,
                OsStr::new("/nonexistent/closed-gh"),
                "github.com",
                &["user", "--include"],
                &|_| panic!("closed request must not configure a helper"),
                &mut |_, _| panic!("closed request must not invoke a runner"),
            ),
            None,
        );
        assert!(context.choices_for_tests().unwrap().is_empty());
    }

    #[test]
    fn profile_scope_evidence_is_explicit_and_never_comes_from_body_or_other_headers() {
        let profile = r#"{"login":"alex","email":"private@example.invalid"}"#;
        for scope in [
            "user",
            "read:user",
            "user:email",
            "repo, read:user, read:org",
        ] {
            for newline in ["\r\n", "\n"] {
                let response = format!(
                    "HTTP/2.0 200 OK{newline}x-OAuTh-SCopES: {scope}{newline}{newline}{profile}"
                );
                assert!(profile_response(response.as_bytes()).unwrap().1, "{scope}");
            }
        }
        for headers in [
            "",
            "HTTP/2.0 200 OK\r\n\r\n",
            "HTTP/2.0 200 OK\r\nX-Oauth-Scopes: repo, read:org, gist\r\n\r\n",
            "HTTP/2.0 200 OK\r\nX-Oauth-Scopes: \r\n\r\n",
            "HTTP/2.0 200 OK\r\nX-Oauth-Scopes: not-read:user, user:email:extra\r\n\r\n",
            "HTTP/2.0 200 OK\r\nX-Accepted-Oauth-Scopes: user\r\n\r\n",
        ] {
            let response = format!("{headers}{profile}");
            let (value, allowed) = profile_response(response.as_bytes()).unwrap();
            assert_eq!(value["login"], "alex");
            assert!(!allowed, "{headers:?}");
        }
        let (_, allowed) =
            profile_response(br#"{"login":"alex","X-Oauth-Scopes":"read:user"}"#).unwrap();
        assert!(!allowed);
        assert!(profile_response(b"HTTP/2.0 200 OK\r\nX-Oauth-Scopes: user").is_none());
        assert!(profile_response(b"HTTP/2.0 200 OK\r\n\r\nnot json").is_none());
    }

    #[test]
    fn memberships_and_public_org_contacts_survive_without_optional_user_email_scopes() {
        use serde_json::json;
        for headers in [
            "",
            "HTTP/2.0 200 OK\r\n\r\n",
            "HTTP/2.0 200 OK\r\nX-Oauth-Scopes: admin:public_key, gist, read:org, repo\r\n\r\n",
            "HTTP/2.0 200 OK\r\nX-Accepted-Oauth-Scopes: user:email\r\n\r\n",
        ] {
            let (choices, log) = collect_responses_with_headers(
                json!({"login":"alex","name":"Alex","email":"private@example.invalid","blog":"https://alex.invalid"}),
                json!({"data":{"viewer":{"login":"alex","email":"unrequested@example.invalid","websiteUrl":"https://public.invalid","organizations":{"nodes":[
                    {"login":"team","name":"Team","email":"public-team@example.invalid","websiteUrl":"https://team.invalid"}
                ],"pageInfo":{"hasNextPage":false}}}}}),
                "github.com",
                headers,
                true,
            );
            assert_eq!(
                choices.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
                ["Alex", "Team"]
            );
            assert!(choices[0].emails.is_empty());
            assert!(choices[0].eligible);
            assert!(!choices[1].eligible);
            assert_eq!(choices[1].emails[0].value, "public-team@example.invalid");
            assert_eq!(
                choices[0]
                    .urls
                    .iter()
                    .map(|c| c.value.as_str())
                    .collect::<Vec<_>>(),
                [
                    "https://alex.invalid",
                    "https://public.invalid",
                    "https://github.com/alex"
                ]
            );
            assert_eq!(
                choices[1]
                    .urls
                    .iter()
                    .map(|c| c.value.as_str())
                    .collect::<Vec<_>>(),
                ["https://team.invalid", "https://github.com/team"]
            );
            assert_eq!(
                log.lines().count(),
                2,
                "no probes, retries, or extra lookups"
            );
            assert!(log.contains("user --include"));
            assert!(log.contains("viewer { login websiteUrl url organizations"));
            assert!(!log.contains("viewer { login email"));
            assert!(!format!("{choices:?}").contains("private@example.invalid"));
            assert!(!format!("{choices:?}").contains("unrequested@example.invalid"));
        }
    }

    #[test]
    fn contextual_promotion_preserves_permission_safe_membership_and_contact_evidence() {
        use serde_json::json;
        let (baseline, log, diagnostics) = collect_responses_with_diagnostics(
            json!({"login":"operator","name":"Operator","email":"private@example.invalid"}),
            json!({"data":{"viewer":{"login":"operator","email":"unrequested@example.invalid","organizations":{"nodes":[
                {"login":"team","name":"Team","email":"public-team@example.invalid","websiteUrl":"https://team.invalid"}
            ],"pageInfo":{"hasNextPage":false}}}}}),
            "github.com",
            "HTTP/2.0 200 OK\r\nX-Oauth-Scopes: repo, read:org\r\n\r\n",
            true,
        );
        assert_eq!(
            baseline
                .iter()
                .map(|choice| choice.name.as_str())
                .collect::<Vec<_>>(),
            ["Operator", "Team"],
            "verified profile and membership are required before testing contextual promotion; {diagnostics}",
        );
        let ranked = super::super::contextual_choices(
            baseline
                .iter()
                .flat_map(|choice| choice.records.clone())
                .collect(),
            Some(super::super::repository::Origin::for_tests(
                "github.com",
                "TEAM",
            )),
        );
        assert_eq!(ranked[0].name, "Team");
        assert!(ranked[0].eligible);
        assert_eq!(ranked[0].summary, "GitHub organisation and GitHub remote");
        assert_eq!(ranked[0].emails, baseline[1].emails);
        assert_eq!(ranked[0].urls, baseline[1].urls);
        assert!(ranked[1].emails.is_empty());
        assert!(!format!("{ranked:?}").contains("private@example.invalid"));
        assert!(!format!("{ranked:?}").contains("unrequested@example.invalid"));
        assert_eq!(log.lines().count(), 2);
        assert!(!log.contains("viewer { login email"));
    }

    #[test]
    fn public_contacts_reuse_only_existing_requests_and_preserve_website_profile_alternatives() {
        use serde_json::json;
        let (choices, log) = collect_responses(
            json!({"login":"alex", "name":"Alex", "blog":" https://rest-website.invalid ", "html_url":"https://enterprise.example/alex", "url":"https://api.invalid/users/alex", "email":"private-rest-email@example.invalid"}),
            json!({"data":{"viewer":{"login":"alex", "email":" public@example.invalid ", "websiteUrl":"https://graphql-website.invalid", "url":"https://enterprise.example/alex", "organizations":{"nodes":[
                {"login":"team", "name":"Alex", "email":"org@example.invalid", "websiteUrl":"https://team.invalid", "url":"https://enterprise.example/team"},
                {"login":"other", "name":"Other", "email":null, "websiteUrl":null, "url":null}
            ], "pageInfo":{"hasNextPage":false}}}}}),
        );
        assert_eq!(choices.len(), 2);
        let alex = &choices[0];
        assert_eq!(alex.name, "Alex");
        assert_eq!(alex.records.len(), 2);
        assert_eq!(alex.kind, super::super::AuthorProvenanceKind::Mixed);
        assert_eq!(
            alex.emails
                .iter()
                .map(|c| c.value.as_str())
                .collect::<Vec<_>>(),
            ["public@example.invalid", "org@example.invalid"]
        );
        assert_eq!(
            alex.emails[0].kind,
            super::super::AuthorProvenanceKind::Identity
        );
        assert_eq!(
            alex.emails[1].kind,
            super::super::AuthorProvenanceKind::Organisation
        );
        assert_eq!(
            alex.emails[0].hint,
            "GitHub profile alex on enterprise.example email"
        );
        assert_eq!(
            alex.urls
                .iter()
                .map(|c| c.value.as_str())
                .collect::<Vec<_>>(),
            [
                "https://rest-website.invalid",
                "https://graphql-website.invalid",
                "https://enterprise.example/alex",
                "https://team.invalid",
                "https://enterprise.example/team"
            ]
        );
        assert_eq!(choices[1].urls[0].value, "https://enterprise.example/other");
        assert!(choices[1].emails.is_empty());
        assert_eq!(log.lines().count(), 2);
        assert!(log.contains("viewer { login email websiteUrl url"));
        assert!(log.contains("nodes { name login email websiteUrl url }"));
        for forbidden in [
            "user/emails",
            "orgs/",
            "auth ",
            "private-rest-email",
            "rest-website.invalid",
        ] {
            assert!(!log.contains(forbidden), "unexpected request {forbidden}");
        }
        assert!(!format!("{choices:?}").contains("private-rest-email"));
        assert!(!format!("{choices:?}").contains("api.invalid"));
    }

    #[test]
    fn null_wrong_type_invalid_and_scheme_less_contacts_do_not_erase_names_or_other_fields() {
        use serde_json::json;
        for email in [
            Value::Null,
            json!(42),
            json!("bad"),
            json!("bad\n@example.invalid"),
        ] {
            let (choices, log) = collect_responses(
                json!({"login":"alex", "name":"bad\nname", "blog":"scheme-less.example", "html_url":"relative/path", "url":"https://api.invalid/users/alex"}),
                json!({"data":{"viewer":{"login":"alex", "email":email, "websiteUrl":42, "url":null, "organizations":{"nodes":[
                    {"login":"valid", "name":null, "email":"valid@example.invalid", "websiteUrl":"scheme-less.example", "url":"https://enterprise.example/valid"},
                    {"login":"website", "name":"Website", "email":false, "websiteUrl":"https://website.invalid", "url":false},
                    {"login":"bad\nlogin", "name":"Unsafe", "email":"unsafe@example.invalid"}
                ], "pageInfo":{"hasNextPage":false}}}}}),
            );
            assert_eq!(
                choices.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
                ["alex", "Website", "valid"]
            );
            assert!(choices[0].emails.is_empty());
            assert_eq!(choices[0].urls[0].value, "https://enterprise.example/alex");
            assert_eq!(
                choices[1]
                    .urls
                    .iter()
                    .map(|c| c.value.as_str())
                    .collect::<Vec<_>>(),
                [
                    "https://website.invalid",
                    "https://enterprise.example/website"
                ]
            );
            assert_eq!(choices[2].emails[0].value, "valid@example.invalid");
            assert_eq!(choices[2].urls.len(), 1);
            assert_eq!(log.lines().count(), 2);
        }
    }

    #[test]
    fn mismatched_viewer_or_graphql_errors_cannot_attach_contacts_or_memberships() {
        use serde_json::json;
        for page in [
            json!({"data":{"viewer":{"login":"other", "email":"wrong@example.invalid", "websiteUrl":"https://wrong.invalid", "organizations":{"nodes":[{"login":"wrong", "name":"Wrong"}]}}}}),
            json!({"errors":[{"message":"denied"}], "data":{"viewer":{"login":"alex", "email":"error@example.invalid"}}}),
            json!({"data":{"viewer":null}}),
        ] {
            let (choices, log) = collect_responses(
                json!({"login":"alex", "name":"Alex", "blog":"https://early.invalid", "html_url":"https://enterprise.example/alex"}),
                page,
            );
            assert_eq!(choices.len(), 1);
            assert!(choices[0].emails.is_empty());
            assert_eq!(
                choices[0]
                    .urls
                    .iter()
                    .map(|c| c.value.as_str())
                    .collect::<Vec<_>>(),
                ["https://early.invalid", "https://enterprise.example/alex"]
            );
            assert_eq!(log.lines().count(), 2);
        }
    }

    #[test]
    fn fallback_urls_accept_only_safe_authority_and_single_path_components() {
        for host in [
            "github.com",
            "enterprise.example:8443",
            "127.0.0.1",
            "[2001:db8::1]",
            "[::1]:8443",
        ] {
            assert_eq!(
                fallback_profile_url(host, "alex-team_1"),
                Some(format!("https://{host}/alex-team_1"))
            );
        }
        for host in [
            "",
            "evil@example.invalid",
            "github.com@evil.invalid",
            "github.com/path",
            "github.com?query",
            "github.com#fragment",
            "https://github.com",
            "github.com\\@evil.invalid",
            "github.com%2f.evil.invalid",
            "github.com:bad",
            "github.com:0",
            "github.com:65536",
            "github.com:",
            "github..com",
            ".github.com",
            "github.com.",
            " github.com",
            "github.com\n",
            "[::1]@evil.invalid",
            "[::1]:443/path",
            "::1",
        ] {
            assert_eq!(
                fallback_profile_url(host, "alex"),
                None,
                "unsafe authority {host:?}"
            );
        }
        for login in [
            "",
            "../evil",
            ".",
            "..",
            "//evil.invalid",
            "alex/path",
            "alex?query",
            "alex#fragment",
            "alex@evil.invalid",
            "alex%2f..",
            "alex\\path",
            "alex\n",
            "alex name",
            "水",
        ] {
            assert_eq!(
                fallback_profile_url("github.com", login),
                None,
                "unsafe path {login:?}"
            );
        }
    }

    #[test]
    fn unsafe_url_components_omit_only_constructed_contacts_not_display_safe_names() {
        use serde_json::json;
        for (host, login) in [
            ("github.com@evil.invalid", "alex"),
            ("github.com/path", "alex"),
            ("enterprise.example", "../evil"),
            ("enterprise.example", "alex?query"),
            ("enterprise.example", "alex%2f.."),
        ] {
            let (choices, log) = collect_responses_on_host(
                json!({"login":login, "name":"Kept Name", "url":"https://api.invalid/users/alex"}),
                json!({"data":{"viewer":{"login":login, "email":"public@example.invalid", "organizations":{"nodes":[], "pageInfo":{"hasNextPage":false}}}}}),
                host,
            );
            assert_eq!(choices.len(), 1);
            assert_eq!(choices[0].name, "Kept Name");
            assert!(choices[0].urls.is_empty(), "host={host}, login={login}");
            assert_eq!(choices[0].emails[0].value, "public@example.invalid");
            assert_eq!(log.lines().count(), 2);
        }
    }

    #[test]
    fn file_backed_real_execution_preserves_host_auth_paging_privacy_and_grouping() {
        let directory = tempfile::tempdir().unwrap();
        let log = directory.path().join("log");
        let gh = fake(
            directory.path(),
            r#"
printf '%s\n' "$*" >> "$LOG"
[ "$GH_PROMPT_DISABLED" = 1 ] || exit 9
[ "$GIT_TERMINAL_PROMPT" = 0 ] || exit 9
[ "$SELECTED_TEST_CREDENTIAL" = inherited ] || exit 9
[ "$1 $2 $3" = 'api --hostname enterprise.example' ] || exit 9
case "$4" in
user) printf '%s' '{"login":"alex","name":"bad\nname","company":"Not an org","email":"private@example.invalid"}';;
graphql)
case "$*" in
*after=next*) printf '%s' '{"data":{"viewer":{"login":"alex","email":"unrequested@example.invalid","organizations":{"nodes":[{"login":"a","name":"Alpha"},{"login":"team","name":"Team","email":"team@example.invalid"}],"pageInfo":{"hasNextPage":false}}}}}';;
*) printf '%s' '{"data":{"viewer":{"login":"alex","email":"unrequested@example.invalid","organizations":{"nodes":[{"login":"z","name":"Zulu"},{"login":"fallback","name":"bad\u2028name"}],"pageInfo":{"hasNextPage":true,"endCursor":"next"}}}}}';;
esac;;
*) exit 9;;
esac
"#,
        );
        let now = Instant::now();
        // This test measures file-backed delivery, not preparation expiry.
        let context = Context::with_clock_for_tests(Arc::new(move || now));
        context
            .publish(
                "Team",
                Source::Project {
                    file: super::super::ProjectFile::PackageJson,
                    index: 0,
                },
            )
            .unwrap();
        // Real executable delivery, not the production capture runner: regular
        // files isolate command/response checks from pipe-thread scheduling.
        let query = format!("query={QUERY}");
        let expected = [
            vec![
                "api",
                "--hostname",
                "enterprise.example",
                "user",
                "--include",
            ],
            vec![
                "api",
                "--hostname",
                "enterprise.example",
                "graphql",
                "-f",
                &query,
                "-F",
                "after=null",
            ],
            vec![
                "api",
                "--hostname",
                "enterprise.example",
                "graphql",
                "-f",
                &query,
                "-f",
                "after=next",
            ],
        ];
        let mut delivered = 0;
        collect_with_runner(
            &context,
            gh.as_os_str(),
            "enterprise.example",
            |command| {
                command
                    .env_clear()
                    .env("LOG", &log)
                    .env("SELECTED_TEST_CREDENTIAL", "inherited")
                    .env("GH_PROMPT_DISABLED", "1")
                    .env("GIT_TERMINAL_PROMPT", "0");
            },
            &mut |command, _| {
                assert_eq!(command.get_program(), gh.as_os_str());
                let arguments = expected
                    .get(delivered)
                    .expect("unexpected file-backed request");
                assert_eq!(
                    command.get_args().collect::<Vec<_>>(),
                    arguments.iter().map(OsStr::new).collect::<Vec<_>>(),
                    "exact request arguments and order must match before execution",
                );
                delivered += 1;
                let output =
                    super::super::identity::tests::fixture_output(command, Duration::from_secs(10))
                        .expect("file-backed command failed to execute");
                assert!(
                    output.status.success(),
                    "file-backed command status: {}",
                    output.status
                );
                Ok(output.stdout)
            },
        )
        .unwrap();
        assert_eq!(delivered, expected.len());
        let choices = context.choices_for_tests().unwrap();
        assert_eq!(
            choices
                .iter()
                .map(|choice| choice.name.as_str())
                .collect::<Vec<_>>(),
            ["Team", "alex", "Alpha", "Zulu", "fallback"]
        );
        assert!(choices[0].eligible);
        assert!(
            choices[0]
                .hint
                .contains("GitHub organisation team on enterprise.example")
        );
        assert_eq!(choices[1].hint, "GitHub profile alex on enterprise.example");
        assert!(!choices[2].eligible);
        assert_eq!(choices[0].emails[0].value, "team@example.invalid");
        assert!(choices[1].emails.is_empty());
        assert!(!format!("{choices:?}").contains("private@example.invalid"));
        assert!(!format!("{choices:?}").contains("unrequested@example.invalid"));
        let log = fs::read_to_string(log).unwrap();
        assert_eq!(log.lines().count(), 3);
        assert!(log.contains("user --include"));
        assert!(!log.contains("viewer { login email"));
        assert!(log.contains("organizations(first: 100"));
        assert!(!log.contains("orgs/"));
        assert_eq!(
            log.lines().collect::<Vec<_>>(),
            [
                "api --hostname enterprise.example user --include".to_owned(),
                format!("api --hostname enterprise.example graphql -f query={QUERY} -F after=null"),
                format!("api --hostname enterprise.example graphql -f query={QUERY} -f after=next"),
            ],
        );
    }

    #[test]
    fn production_adapter_owned_runner_delivers_profile_and_graphql() {
        let directory = tempfile::tempdir().unwrap();
        let request_log = directory.path().join("requests");
        let gh = fake(
            directory.path(),
            r#"
printf '%s\n' "$*" >> "$REQUEST_LOG"
[ "$GH_PROMPT_DISABLED" = 1 ] && [ "$GIT_TERMINAL_PROMPT" = 0 ] || exit 9
case "$4" in
user) printf '%s' '{"login":"alex","name":"Alex"}';;
graphql) printf '%s' '{"data":{"viewer":{"login":"alex","websiteUrl":"https://graphql.invalid","organizations":{"nodes":[],"pageInfo":{"hasNextPage":false}}}}}';;
*) exit 9;;
esac
"#,
        );
        // This integration deliberately retains the real clock, owned runner,
        // pipe capture, and cleanup. Unexpected Abandoned is not a passing case.
        let context = Context::for_tests();
        let (trace, events) = mpsc::channel();
        let result = collect_for_tests(
            &context,
            gh.as_os_str(),
            "github.com",
            |command| {
                command.env("REQUEST_LOG", &request_log);
            },
            trace,
        );
        let requests = fs::read_to_string(request_log);
        let diagnostics = format!(
            "production owned-runner integration: collection={result:?}; active={}; now={:?}; deadline={:?}; requests={requests:?}; trace={:#?}",
            context.active(),
            context.now(),
            context.effective_deadline(),
            events.try_iter().collect::<Vec<_>>(),
        );
        eprintln!("{diagnostics:.8192}");
        result.unwrap_or_else(|error| panic!("collection failed: {error}; {diagnostics}"));
        let choices = context.choices_for_tests().unwrap();
        assert_eq!(choices.len(), 1, "{diagnostics}");
        assert_eq!(choices[0].name, "Alex", "{diagnostics}");
        assert_eq!(
            choices[0]
                .urls
                .iter()
                .map(|contact| contact.value.as_str())
                .collect::<Vec<_>>(),
            ["https://graphql.invalid", "https://github.com/alex"],
            "both real requests must deliver usable responses; {diagnostics}",
        );
        let requests = requests.unwrap_or_else(|error| panic!("{error}; {diagnostics}"));
        assert_eq!(
            requests.lines().collect::<Vec<_>>(),
            [
                "api --hostname github.com user --include".to_owned(),
                format!("api --hostname github.com graphql -f query={QUERY} -F after=null"),
            ],
            "{diagnostics}",
        );
    }

    #[test]
    fn later_failure_or_viewer_change_retains_prior_complete_records() {
        for (scenario, later) in [
            ("unavailable", Err(process::Failure::Unavailable)),
            ("abandoned", Err(process::Failure::Abandoned)),
            (
                "viewer change",
                Ok(br#"{"data":{"viewer":{"login":"other","organizations":{"nodes":[{"login":"wrong","name":"Wrong"}],"pageInfo":{"hasNextPage":false}}}}}"#.to_vec()),
            ),
            (
                "GraphQL errors",
                Ok(br#"{"errors":[{"message":"later denied"}]}"#.to_vec()),
            ),
        ] {
            let profile = concat!(
                "HTTP/2.0 200 OK\r\nX-Oauth-Scopes: read:user\r\n\r\n",
                r#"{"login":"alex","name":"Alex","blog":"https://early.invalid","html_url":"https://github.com/alex"}"#,
            );
            let (choices, requests, diagnostics) = run_responses(
                "github.com",
                vec![
                    Response::profile(Ok(profile.as_bytes().to_vec())),
                    Response::page(true, None, Ok(br#"{"data":{"viewer":{"login":"alex","email":"public@example.invalid","organizations":{"nodes":[{"login":"team","name":"Team","email":"team@example.invalid","websiteUrl":"https://team.invalid","url":"https://github.com/team"}],"pageInfo":{"hasNextPage":true,"endCursor":"next"}}}}}"#.to_vec())),
                    Response::page(true, Some("next"), later),
                ],
            );
            let diagnostics = format!("scenario={scenario}; {diagnostics}");
            assert_eq!(
                choices
                    .iter()
                    .map(|choice| choice.name.as_str())
                    .collect::<Vec<_>>(),
                ["Alex", "Team"],
                "{diagnostics}",
            );
            assert_eq!(
                choices[0]
                    .emails
                    .first()
                    .map(|contact| contact.value.as_str()),
                Some("public@example.invalid"),
                "{diagnostics}",
            );
            assert_eq!(
                choices[0]
                    .urls
                    .iter()
                    .map(|c| c.value.as_str())
                    .collect::<Vec<_>>(),
                ["https://early.invalid", "https://github.com/alex"],
                "{diagnostics}",
            );
            assert_eq!(
                choices[1]
                    .emails
                    .first()
                    .map(|contact| contact.value.as_str()),
                Some("team@example.invalid"),
                "{diagnostics}",
            );
            assert_eq!(
                choices[1]
                    .urls
                    .iter()
                    .map(|c| c.value.as_str())
                    .collect::<Vec<_>>(),
                ["https://team.invalid", "https://github.com/team"],
                "{diagnostics}",
            );
            assert_eq!(
                requests.lines().count(),
                3,
                "profile, first page, and exactly one later page are required; {diagnostics}",
            );
        }
    }

    #[test]
    fn failed_profile_skips_organizations_and_unsafe_hints_never_launch() {
        for failure in [process::Failure::Unavailable, process::Failure::Abandoned] {
            let (choices, requests, _) =
                run_responses("github.com", vec![Response::profile(Err(failure))]);
            assert_eq!(requests.lines().count(), 1);
            assert!(choices.is_empty());
        }
        let (choices, requests, _) = run_responses("bad\nhost", vec![]);
        assert!(requests.is_empty());
        assert!(choices.is_empty());
    }

    #[test]
    fn malformed_raw_responses_stop_at_the_failed_exchange_and_keep_prior_records() {
        for malformed in [
            vec![0xff],
            b"not JSON".to_vec(),
            b"HTTP/2.0 200 OK\r\nX-Oauth-Scopes: read:user".to_vec(),
        ] {
            let (choices, requests, _) =
                run_responses("github.com", vec![Response::profile(Ok(malformed))]);
            assert!(choices.is_empty());
            assert_eq!(requests.lines().count(), 1);
        }
        for malformed in [vec![0xff], b"not JSON".to_vec()] {
            let (choices, requests, _) = run_responses(
                "github.com",
                vec![
                    Response::profile(Ok(br#"{"login":"alex","name":"Alex"}"#.to_vec())),
                    Response::page(false, None, Ok(malformed)),
                ],
            );
            assert_eq!(choices.len(), 1);
            assert_eq!(choices[0].name, "Alex");
            assert_eq!(choices[0].urls[0].value, "https://github.com/alex");
            assert_eq!(requests.lines().count(), 2);
        }
    }

    #[test]
    fn effective_deadline_stops_a_stalled_gh_without_starting_next_page() {
        let directory = tempfile::tempdir().unwrap();
        let log = directory.path().join("started");
        let gh = fake(
            directory.path(),
            "printf started > \"$LOG\"; exec /bin/sleep 30",
        );
        let base = Instant::now();
        let elapsed = Arc::new(AtomicU64::new(0));
        let clock = elapsed.clone();
        let context = Context::with_clock_for_tests(Arc::new(move || {
            base + Duration::from_millis(clock.load(Ordering::SeqCst))
        }));
        let owned = context.clone();
        let (done, completion) = mpsc::channel();
        let process_log = log.clone();
        let runner = std::thread::spawn(move || {
            done.send(collect_with(
                &owned,
                gh.as_os_str(),
                "github.com",
                |command| {
                    command.env("LOG", &process_log);
                },
            ))
            .unwrap();
        });
        // Allow bounded OS scheduling/setup time independently of the measured
        // expiry response; the discovery clock remains frozen during startup.
        let startup = Instant::now();
        while !log.exists() && startup.elapsed() < Duration::from_secs(10) {
            std::thread::yield_now();
        }
        assert!(
            log.exists(),
            "fake gh did not signal startup within 10 seconds"
        );
        // Name may take over 1.5 seconds; that must not kill GitHub early.
        elapsed.store(3000, Ordering::SeqCst);
        assert!(context.active());
        assert!(completion.try_recv().is_err());
        let start = Instant::now();
        elapsed.store(15000, Ordering::SeqCst);
        completion
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
            .unwrap();
        while !runner.is_finished() {
            std::thread::yield_now();
        }
        runner.join().unwrap();
        assert!(start.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn host_selection_is_explicit_and_does_not_scan_saved_hosts() {
        assert_eq!(selected_host(None).as_deref(), Some("github.com"));
        assert_eq!(
            selected_host(Some(OsString::new())).as_deref(),
            Some("github.com")
        );
        assert_eq!(
            selected_host(Some("enterprise.example".into())).as_deref(),
            Some("enterprise.example")
        );
        use std::os::unix::ffi::OsStringExt;
        assert_eq!(selected_host(Some(OsString::from_vec(vec![0xff]))), None);
    }
}
