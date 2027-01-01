//! Bounded metadata preparation, not installation or an authentication client.
//!
//! TRUST EXCEPTION: stock gh is an existing authenticated helper. These limits
//! bound bytes admitted from its pipes, NOT gh's heap, network response body or
//! internal redirect chain. Anonymous curl has the separate strict policy below.
//! Neither helper's stderr, tokens, response URLs nor arbitrary error text escape.
use crate::{
    badge_process::{self, CLEANUP, Failure, Stream},
    badge_repository::GitHubOrigin,
};
use serde_json::Value;
use std::{
    io::{self, Read},
    process::Command,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

const BODY: usize = 256 * 1024;
const HEADERS: usize = 32 * 1024;
const STDERR: usize = 16 * 1024;
const AGGREGATE: usize = 1024 * 1024;
const REQUEST: Duration = Duration::from_secs(3);
pub(crate) const LIFETIME: Duration = Duration::from_secs(15);
pub(crate) const FOREGROUND: Duration = Duration::from_secs(5);
const QUERY: &str = "query($owner:String!,$name:String!){repository(owner:$owner,name:$name,followRenames:false){name nameWithOwner owner{login} visibility isPrivate isEmpty defaultBranchRef{name}}}";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Visibility {
    Public,
    NonPublic,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    GitHubCli,
    AnonymousRest,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unknown {
    HelperUnavailable,
    Transport,
    Timeout,
    Cleanup,
    CaptureLimit,
    MalformedHttp,
    HttpStatus(u16),
    Json,
    GraphQlErrors,
    Identity,
    Visibility,
    Reference,
    ConflictingEvidence,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RefEvidence {
    Observed(String),
    /// Repository-configured target; branch existence was not verified.
    ConfiguredFuture(String),
    Unavailable(Unknown),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Metadata {
    owner: String,
    repository: String,
    display_name: String,
    visibility: Visibility,
    reference: RefEvidence,
    empty: Option<bool>,
    sources: Vec<Source>,
}
impl Metadata {
    pub(crate) fn owner(&self) -> &str {
        &self.owner
    }
    pub(crate) fn repository(&self) -> &str {
        &self.repository
    }
    pub(crate) fn display_name(&self) -> &str {
        &self.display_name
    }
    pub(crate) fn visibility(&self) -> Visibility {
        self.visibility
    }
    pub(crate) fn reference(&self) -> &RefEvidence {
        &self.reference
    }
    pub(crate) fn empty(&self) -> Option<bool> {
        self.empty
    }
    pub(crate) fn sources(&self) -> &[Source] {
        &self.sources
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum MetadataOutcome {
    Known(Metadata),
    Unknown(Unknown),
    Cancelled,
    Expired,
}

struct State {
    cancelled: AtomicBool,
    lifetime: Instant,
    foreground: Mutex<Option<Instant>>,
    work: Mutex<LookupWork>,
}

// Separate facts from metadata selection: a terminal outcome may intentionally
// replace Unknown::Cleanup, but must not manufacture owner acknowledgement.
#[derive(Default)]
struct LookupWork {
    closed: bool,
    requests: Vec<Option<Instant>>,
    cutoff: Option<Instant>,
    missed: bool,
    phase: Option<Arc<()>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LookupStopState {
    Pending,
    Acknowledged,
    Uncertain,
}

#[derive(Clone)]
pub(crate) struct LookupStopObservation {
    identity: Cancellation,
    state: LookupStopState,
}

impl LookupStopObservation {
    pub(crate) fn state(&self) -> LookupStopState {
        self.state
    }
    pub(crate) fn belongs_to(&self, control: &Cancellation) -> bool {
        Arc::ptr_eq(&self.identity.0, &control.0)
    }
}

impl std::fmt::Debug for LookupStopObservation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LookupStopObservation")
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
pub(crate) fn fixture_lookup(command: Command, cancellation: &Cancellation) -> MetadataOutcome {
    let _close = CloseLookup(cancellation.clone());
    let _ = request(command, cancellation, Arc::new(AtomicUsize::new(0)));
    lookup_terminal(cancellation).unwrap_or(MetadataOutcome::Unknown(Unknown::Transport))
}

#[cfg(test)]
pub(crate) fn fixture_outcome_without_ack(control: &Cancellation) -> MetadataOutcome {
    let _request = control.register_request().unwrap();
    control.close_dispatch();
    MetadataOutcome::Unknown(Unknown::Transport)
}

struct RequestOwner {
    control: Cancellation,
    index: usize,
}

impl RequestOwner {
    // Called only at the actual owned-runner return boundary, or after a
    // definite failure to create the owner thread (hence no possible child).
    fn acknowledge(&self) {
        let mut work = self.control.0.work.lock().unwrap();
        let acknowledged_at = Instant::now();
        if work.cutoff.is_some_and(|until| acknowledged_at > until) {
            work.missed = true;
        }
        work.requests[self.index] = Some(acknowledged_at);
    }
}

struct CloseLookup(Cancellation);
impl Drop for CloseLookup {
    fn drop(&mut self) {
        self.0.0.work.lock().unwrap().closed = true;
    }
}
#[derive(Clone)]
pub(crate) struct Cancellation(Arc<State>);
impl Cancellation {
    pub(crate) fn new() -> Self {
        Self::with_lifetime(LIFETIME)
    }
    fn with_lifetime(lifetime: Duration) -> Self {
        Self(Arc::new(State {
            cancelled: AtomicBool::new(false),
            lifetime: Instant::now() + lifetime,
            foreground: Mutex::new(None),
            work: Mutex::new(LookupWork::default()),
        }))
    }
    #[cfg(test)]
    pub(crate) fn test_bounds(lifetime: Duration, foreground: Option<Duration>) -> Self {
        let control = Self::with_lifetime(lifetime);
        *control.0.foreground.lock().unwrap() = foreground.map(|d| Instant::now() + d);
        control
    }
    pub(crate) fn cancel(&self) {
        self.0.cancelled.store(true, Ordering::Release);
    }
    fn register_request(&self) -> Result<RequestOwner, Unknown> {
        let mut work = self.0.work.lock().unwrap();
        // This is the existing one GraphQL + one anonymous request, not a queue.
        if work.closed || work.requests.len() == 2 {
            return Err(Unknown::Cleanup);
        }
        let index = work.requests.len();
        work.requests.push(None);
        Ok(RequestOwner {
            control: self.clone(),
            index,
        })
    }

    pub(crate) fn close_dispatch(&self) {
        self.0.work.lock().unwrap().closed = true;
    }
    fn cleanup_uncertain(&self) {
        self.0.work.lock().unwrap().missed = true;
    }

    pub(crate) fn stop_observation(&self, cutoff: Instant) -> LookupStopObservation {
        let mut work = self.0.work.lock().unwrap();
        let until = *work.cutoff.get_or_insert(cutoff);
        // A closed, temporarily empty lookup is safe; an open one is not.
        let acknowledged = work.closed && work.requests.iter().all(Option::is_some);
        // A first observation can happen after the cutoff: actual timestamps,
        // not observation time or a boolean, prove timely acknowledgement.
        if work.requests.iter().flatten().any(|ack| *ack > until) {
            work.missed = true;
        }
        if !acknowledged && Instant::now() >= until {
            work.missed = true;
        }
        let state = if work.missed {
            LookupStopState::Uncertain
        } else if acknowledged {
            LookupStopState::Acknowledged
        } else {
            LookupStopState::Pending
        };
        LookupStopObservation {
            identity: self.clone(),
            state,
        }
    }

    pub(crate) fn claim_phase(&self, phase: &Arc<()>) -> bool {
        let mut work = self.0.work.lock().unwrap();
        if let Some(existing) = &work.phase {
            Arc::ptr_eq(existing, phase)
        } else {
            work.phase = Some(phase.clone());
            true
        }
    }
    #[cfg(test)]
    pub(crate) fn expire_fixture(&self) {
        *self.0.foreground.lock().unwrap() = Some(Instant::now());
    }
    pub(crate) fn existing_stop_observation(&self) -> Option<LookupStopObservation> {
        let cutoff = self.0.work.lock().unwrap().cutoff?;
        Some(self.stop_observation(cutoff))
    }
    pub(crate) fn begin_foreground_wait(&self) {
        let mut deadline = self.0.foreground.lock().unwrap();
        if deadline.is_none() {
            *deadline = Some(Instant::now() + FOREGROUND);
        }
    }
    pub(crate) fn hard_deadline(&self) -> Instant {
        self.0
            .foreground
            .lock()
            .unwrap()
            .map_or(self.0.lifetime, |f| f.min(self.0.lifetime))
    }
    pub(crate) fn terminal(&self) -> Option<MetadataOutcome> {
        if self.0.cancelled.load(Ordering::Acquire) {
            Some(MetadataOutcome::Cancelled)
        } else if Instant::now() >= self.hard_deadline() {
            Some(MetadataOutcome::Expired)
        } else {
            None
        }
    }
    fn execution_stopped(&self) -> Option<Failure> {
        if self.0.cancelled.load(Ordering::Acquire) {
            Some(Failure::Cancelled)
        } else if Instant::now() + CLEANUP >= self.hard_deadline() {
            Some(Failure::Timeout)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy)]
enum RequestKind {
    GraphQl,
    Rest,
}
#[derive(Clone, Copy)]
struct Expected<'a> {
    owner: &'a str,
    repository: &'a str,
}

pub(crate) fn lookup(origin: &GitHubOrigin, cancellation: &Cancellation) -> MetadataOutcome {
    let expected = Expected {
        owner: origin.owner(),
        repository: origin.repository(),
    };
    lookup_using(expected, cancellation, |kind| {
        request_command(expected, kind)
    })
}

fn lookup_using(
    expected: Expected<'_>,
    cancellation: &Cancellation,
    mut command: impl FnMut(RequestKind) -> Command,
) -> MetadataOutcome {
    let total = Arc::new(AtomicUsize::new(0));
    lookup_requests(expected, cancellation, |kind| {
        request(command(kind), cancellation, total.clone())
    })
}

fn lookup_requests(
    expected: Expected<'_>,
    cancellation: &Cancellation,
    mut run: impl FnMut(RequestKind) -> Result<Response, Unknown>,
) -> MetadataOutcome {
    let _close_dispatch = CloseLookup(cancellation.clone());
    if let Some(terminal) = lookup_terminal(cancellation) {
        return terminal;
    }
    let first = run(RequestKind::GraphQl).and_then(|r| decode(expected, Source::GitHubCli, r));
    if let Some(terminal) = lookup_terminal(cancellation) {
        return terminal;
    }
    let retained = match first {
        Ok(metadata)
            if metadata.visibility == Visibility::NonPublic
                || matches!(metadata.reference, RefEvidence::Observed(_)) =>
        {
            return MetadataOutcome::Known(metadata);
        }
        Ok(metadata) => Some(metadata),
        Err(Unknown::Cleanup) => return MetadataOutcome::Unknown(Unknown::Cleanup),
        Err(reason @ (Unknown::Identity | Unknown::Visibility | Unknown::ConflictingEvidence)) => {
            return MetadataOutcome::Unknown(reason);
        }
        Err(_) => None,
    };
    if let Some(terminal) = lookup_terminal(cancellation) {
        return terminal;
    }
    // Exactly one fallback, always the original fixed API endpoint, never a
    // response URL, another account, authentication probe, retry, or source fetch.
    let second = run(RequestKind::Rest).and_then(|r| decode(expected, Source::AnonymousRest, r));
    if let Some(terminal) = lookup_terminal(cancellation) {
        return terminal;
    }
    match (retained, second) {
        (Some(mut earlier), Ok(later)) if earlier.visibility == later.visibility => {
            earlier.reference = later.reference;
            earlier.sources.push(Source::AnonymousRest);
            MetadataOutcome::Known(earlier)
        }
        (Some(_), Ok(_)) => MetadataOutcome::Unknown(Unknown::ConflictingEvidence),
        (Some(mut earlier), Err(reason)) => {
            earlier.reference = RefEvidence::Unavailable(reason);
            MetadataOutcome::Known(earlier)
        }
        (None, Ok(metadata)) => MetadataOutcome::Known(metadata),
        (None, Err(reason)) => MetadataOutcome::Unknown(reason),
    }
}

fn lookup_terminal(cancellation: &Cancellation) -> Option<MetadataOutcome> {
    match cancellation.execution_stopped() {
        Some(Failure::Cancelled) => Some(MetadataOutcome::Cancelled),
        Some(_) => Some(MetadataOutcome::Expired),
        None => None,
    }
}

fn request_command(expected: Expected<'_>, kind: RequestKind) -> Command {
    let mut command = match kind {
        RequestKind::GraphQl => {
            let mut command = Command::new("gh");
            command
                .args([
                    "api",
                    "--hostname",
                    "github.com",
                    "graphql",
                    "--method",
                    "POST",
                    "--include",
                ])
                .args([
                    "--raw-field",
                    &format!("query={QUERY}"),
                    "--raw-field",
                    &format!("owner={}", expected.owner),
                    "--raw-field",
                    &format!("name={}", expected.repository),
                ])
                .env("GH_HOST", "github.com")
                .env("GH_PROMPT_DISABLED", "1")
                .env("GH_NO_UPDATE_NOTIFIER", "1")
                .env("GH_NO_EXTENSION_UPDATE_NOTIFIER", "1")
                .env("GH_PAGER", "")
                .env("PAGER", "")
                .env("GH_FORCE_TTY", "")
                .env_remove("GH_DEBUG")
                .env_remove("GH_HTTP_UNIX_SOCKET")
                .env_remove("DEBUG");
            command
        }
        RequestKind::Rest => {
            let mut command = Command::new("curl");
            command
                .args([
                    "--disable",
                    "--proto",
                    "=https",
                    "--proto-redir",
                    "=https",
                    "--no-location",
                    "--max-redirs",
                    "0",
                    "--retry",
                    "0",
                    "--connect-timeout",
                    "1",
                    "--max-time",
                    "3",
                    "--max-filesize",
                    "262144",
                    "--include",
                    "--suppress-connect-headers",
                    "--silent",
                    "--show-error",
                    "--header",
                    "Accept: application/vnd.github+json",
                    "--header",
                    "Accept-Encoding: identity",
                    "--header",
                    "X-GitHub-Api-Version: 2022-11-28",
                    "--user-agent",
                    "Hydragen",
                    "--url",
                    &format!(
                        "https://api.github.com/repos/{}/{}",
                        expected.owner, expected.repository
                    ),
                ])
                .env_remove("GH_TOKEN")
                .env_remove("GITHUB_TOKEN")
                .env_remove("GH_ENTERPRISE_TOKEN")
                .env_remove("GITHUB_ENTERPRISE_TOKEN");
            command
        }
    };
    command
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("NO_COLOR", "1")
        .env("CLICOLOR", "0");
    command
}

struct Response {
    status: u16,
    body: Vec<u8>,
}
enum Capture {
    Response(Response),
    Discarded,
}
struct Decoder {
    header: Vec<u8>,
    body: Vec<u8>,
    status: Option<u16>,
    expected_body: Option<usize>,
}
impl Decoder {
    fn new() -> Self {
        Self {
            header: Vec::new(),
            body: Vec::new(),
            status: None,
            expected_body: None,
        }
    }
    fn feed(&mut self, bytes: &[u8]) -> Result<(), Unknown> {
        for &byte in bytes {
            if self.status.is_none() {
                if self.header.len() >= HEADERS {
                    return Err(Unknown::CaptureLimit);
                }
                self.header.push(byte);
                if self.header.ends_with(b"\r\n\r\n") || self.header.ends_with(b"\n\n") {
                    let (status, length) = parse_headers(&self.header)?;
                    self.status = Some(status);
                    self.expected_body = length;
                }
            } else {
                if self.body.len() >= BODY {
                    return Err(Unknown::CaptureLimit);
                }
                self.body.push(byte);
            }
        }
        Ok(())
    }
    fn finish(self) -> Result<Response, Unknown> {
        if self
            .expected_body
            .is_some_and(|length| length != self.body.len())
        {
            return Err(Unknown::MalformedHttp);
        }
        Ok(Response {
            status: self.status.ok_or(Unknown::MalformedHttp)?,
            body: self.body,
        })
    }
}

fn parse_headers(bytes: &[u8]) -> Result<(u16, Option<usize>), Unknown> {
    let text = std::str::from_utf8(bytes).map_err(|_| Unknown::MalformedHttp)?;
    let mut lines = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l));
    let first = lines.next().ok_or(Unknown::MalformedHttp)?;
    if first.bytes().any(|b| b.is_ascii_control()) {
        return Err(Unknown::MalformedHttp);
    }
    let mut status = first.split_whitespace();
    if !matches!(
        status.next(),
        Some("HTTP/1.0" | "HTTP/1.1" | "HTTP/2" | "HTTP/2.0" | "HTTP/3")
    ) {
        return Err(Unknown::MalformedHttp);
    }
    let code = status
        .next()
        .filter(|c| c.len() == 3 && c.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|c| c.parse::<u16>().ok())
        .filter(|c| (100..600).contains(c))
        .ok_or(Unknown::MalformedHttp)?;
    let mut length = None;
    for line in lines.filter(|l| !l.is_empty()) {
        let (key, value) = line.split_once(':').ok_or(Unknown::MalformedHttp)?;
        if key.is_empty()
            || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || value.bytes().any(|b| b.is_ascii_control() && b != b'\t')
        {
            return Err(Unknown::MalformedHttp);
        }
        if key.eq_ignore_ascii_case("content-length") {
            let value = value.trim();
            if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
                return Err(Unknown::MalformedHttp);
            }
            let n = value.parse::<u64>().map_err(|_| Unknown::MalformedHttp)?;
            if length.replace(n).is_some() {
                return Err(Unknown::MalformedHttp);
            }
            if n > BODY as u64 {
                return Err(Unknown::CaptureLimit);
            }
        }
    }
    Ok((code, length.map(|n| n as usize)))
}

fn capture(
    mut reader: Box<dyn Read + Send>,
    stream: Stream,
    total: Arc<AtomicUsize>,
    problem: Arc<AtomicU8>,
) -> io::Result<thread::JoinHandle<io::Result<Capture>>> {
    thread::Builder::new()
        .name("badge-metadata-capture".into())
        .spawn(move || {
            let mut decoder = Decoder::new();
            let mut stderr = 0usize;
            let mut buffer = [0; 4096];
            let result = (|| {
                loop {
                    let count = match reader.read(&mut buffer) {
                        Ok(0) => break,
                        Ok(count) => count,
                        Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                        Err(_) => return Err(Unknown::Transport),
                    };
                    if total
                        .fetch_add(count, Ordering::AcqRel)
                        .saturating_add(count)
                        > AGGREGATE
                    {
                        return Err(Unknown::CaptureLimit);
                    }
                    match stream {
                        Stream::Stdout => decoder.feed(&buffer[..count])?,
                        Stream::Stderr => {
                            stderr += count;
                            if stderr > STDERR {
                                return Err(Unknown::CaptureLimit);
                            }
                        }
                    }
                }
                match stream {
                    Stream::Stdout => decoder.finish().map(Capture::Response),
                    Stream::Stderr => Ok(Capture::Discarded),
                }
            })();
            result.map_err(|reason| {
                publish_capture_problem(&problem, reason);
                io::Error::other("metadata capture refused")
            })
        })
}

fn publish_capture_problem(problem: &AtomicU8, reason: Unknown) {
    if reason == Unknown::CaptureLimit {
        // A real limit refusal supersedes earlier EOF/transport diagnostics,
        // including ones published while another stream is still draining.
        // Non-limit publishers only replace zero, so they cannot overwrite it.
        problem.store(1, Ordering::Release);
    } else {
        let code = if reason == Unknown::MalformedHttp {
            2
        } else {
            3
        };
        let _ = problem.compare_exchange(0, code, Ordering::AcqRel, Ordering::Acquire);
    }
}

fn request(
    command: Command,
    cancellation: &Cancellation,
    total: Arc<AtomicUsize>,
) -> Result<Response, Unknown> {
    let request_hard = Instant::now() + REQUEST;
    if cancellation.execution_stopped().is_some() {
        return Err(Unknown::Timeout);
    }
    // Registration precedes possible thread/child spawn and serializes with close.
    let owner_work = cancellation.register_request()?;
    let control = cancellation.clone();
    let abort = Arc::new(AtomicBool::new(false));
    let abort_owner = abort.clone();
    let problem = Arc::new(AtomicU8::new(0));
    let problem_owner = problem.clone();
    // Capture EOF after deliberate termination can itself be malformed HTTP.
    // Retain the owner's observed stop reason independently of decoder failures.
    // This records why termination began, not a later inference from the clock.
    let interrupted = Arc::new(AtomicBool::new(false));
    let interrupted_owner = interrupted.clone();
    let (send, receive) = mpsc::sync_channel(1);
    let no_spawn = cancellation.clone();
    let no_spawn_index = owner_work.index;
    thread::Builder::new()
        .name("badge-metadata-owner".into())
        .spawn(move || {
            let result = badge_process::owned(
                command,
                || {
                    if abort_owner.load(Ordering::Acquire) {
                        return Some(Failure::Cleanup);
                    }
                    if problem_owner.load(Ordering::Acquire) != 0 {
                        return Some(Failure::Limit);
                    }
                    if let Some(reason) = control.execution_stopped() {
                        interrupted_owner.store(true, Ordering::Release);
                        return Some(reason);
                    }
                    if Instant::now() + CLEANUP >= request_hard {
                        interrupted_owner.store(true, Ordering::Release);
                        return Some(Failure::Timeout);
                    }
                    None
                },
                |pipe, stream| capture(pipe, stream, total.clone(), problem_owner.clone()),
            );
            if !matches!(&result, Err(Failure::Cleanup)) {
                owner_work.acknowledge();
            }
            let _ = send.send(result);
        })
        .map_err(|_| {
            RequestOwner {
                control: no_spawn,
                index: no_spawn_index,
            }
            .acknowledge();
            Unknown::HelperUnavailable
        })?;
    let completed = loop {
        match receive.recv_timeout(Duration::from_millis(1)) {
            Ok(result) => break result,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                cancellation.cleanup_uncertain();
                return Err(Unknown::Cleanup);
            }
            Err(mpsc::RecvTimeoutError::Timeout) => (),
        }
        if Instant::now() >= request_hard.min(cancellation.hard_deadline()) {
            abort.store(true, Ordering::Release);
            cancellation.cleanup_uncertain();
            return Err(Unknown::Cleanup);
        }
        // Explicit cancellation can happen before either hard cutoff. Reserve
        // at most 100 ms for acknowledgement, not another request's budget.
        if cancellation.0.cancelled.load(Ordering::Acquire) {
            let until = (Instant::now() + CLEANUP)
                .min(request_hard)
                .min(cancellation.hard_deadline());
            match receive.recv_timeout(until.saturating_duration_since(Instant::now())) {
                Ok(result) => break result,
                Err(_) => {
                    abort.store(true, Ordering::Release);
                    cancellation.cleanup_uncertain();
                    return Err(Unknown::Cleanup);
                }
            }
        }
    };
    // A capture refusal must never conceal unacknowledged cleanup and permit
    // the second helper to start while the first lane remains uncertain.
    if matches!(&completed, Err(Failure::Cleanup)) {
        cancellation.cleanup_uncertain();
        return Err(Unknown::Cleanup);
    }
    // A returned owner result means its child reaping and capture completion
    // were acknowledged, except for the explicit Cleanup case handled above.
    // Empty/truncated HTTP caused by our timeout/cancellation is not a preceding
    // protocol failure. An actual byte-limit refusal remains a limit failure,
    // including if the reader detects it while draining after termination.
    if let Some(reason) = capture_refusal(
        problem.load(Ordering::Acquire),
        interrupted.load(Ordering::Acquire),
    ) {
        return Err(reason);
    }
    let completed = completed.map_err(|failure| match failure {
        Failure::Unavailable => Unknown::HelperUnavailable,
        Failure::Timeout | Failure::Cancelled => Unknown::Timeout,
        Failure::Limit => Unknown::CaptureLimit,
        Failure::Cleanup => Unknown::Cleanup,
    })?;
    if !completed.status.success() {
        return Err(Unknown::Transport);
    }
    completed
        .outputs
        .into_iter()
        .find_map(|c| match c {
            Capture::Response(r) => Some(r),
            _ => None,
        })
        .ok_or(Unknown::MalformedHttp)
}

fn capture_refusal(problem: u8, interrupted: bool) -> Option<Unknown> {
    match (problem, interrupted) {
        (1, _) => Some(Unknown::CaptureLimit),
        (_, true) => Some(Unknown::Timeout),
        (2, false) => Some(Unknown::MalformedHttp),
        (3, false) => Some(Unknown::Transport),
        _ => None,
    }
}

fn decode(expected: Expected<'_>, source: Source, response: Response) -> Result<Metadata, Unknown> {
    if response.status != 200 {
        return Err(Unknown::HttpStatus(response.status));
    }
    let text = std::str::from_utf8(&response.body).map_err(|_| Unknown::Json)?;
    let document = hydragen::layer_manifest::decode_json_value(text).map_err(|_| Unknown::Json)?;
    if let Some(errors) = document.get("errors")
        && !errors.as_array().is_some_and(|e| e.is_empty())
    {
        return Err(Unknown::GraphQlErrors);
    }
    let repository = match source {
        Source::GitHubCli => document
            .pointer("/data/repository")
            .filter(|v| v.is_object())
            .ok_or(Unknown::Json)?,
        Source::AnonymousRest => &document,
    };
    let owner = repository
        .pointer("/owner/login")
        .and_then(Value::as_str)
        .ok_or(Unknown::Identity)?;
    let name = repository
        .get("name")
        .and_then(Value::as_str)
        .ok_or(Unknown::Identity)?;
    if !owner.eq_ignore_ascii_case(expected.owner)
        || !name.eq_ignore_ascii_case(expected.repository)
    {
        return Err(Unknown::Identity);
    }
    for field in ["nameWithOwner", "full_name"] {
        if let Some(value) = repository.get(field)
            && !value
                .as_str()
                .is_some_and(|s| s.eq_ignore_ascii_case(&format!("{owner}/{name}")))
        {
            return Err(Unknown::Identity);
        }
    }
    let visibility = repository
        .get("visibility")
        .and_then(Value::as_str)
        .ok_or(Unknown::Visibility)?;
    let private = repository
        .get(match source {
            Source::GitHubCli => "isPrivate",
            Source::AnonymousRest => "private",
        })
        .and_then(Value::as_bool)
        .ok_or(Unknown::Visibility)?;
    let visibility = match (visibility, private, source) {
        ("PUBLIC", false, Source::GitHubCli) | ("public", false, Source::AnonymousRest) => {
            Visibility::Public
        }
        ("PRIVATE" | "INTERNAL", true, Source::GitHubCli)
        | ("private" | "internal", true, Source::AnonymousRest) => Visibility::NonPublic,
        _ => return Err(Unknown::Visibility),
    };
    let empty = match (source, repository.get("isEmpty")) {
        (Source::GitHubCli, Some(Value::Bool(empty))) => Some(*empty),
        (Source::GitHubCli, None | Some(Value::Null)) | (Source::AnonymousRest, _) => None,
        _ => return Err(Unknown::Json),
    };
    let reference = match source {
        Source::GitHubCli => repository
            .pointer("/defaultBranchRef/name")
            .and_then(Value::as_str)
            .filter(|s| valid_ref(s))
            .map(|s| RefEvidence::Observed(s.to_owned())),
        Source::AnonymousRest => repository
            .get("default_branch")
            .and_then(Value::as_str)
            .filter(|s| valid_ref(s))
            .map(|s| RefEvidence::ConfiguredFuture(s.to_owned())),
    }
    .unwrap_or(RefEvidence::Unavailable(Unknown::Reference));
    if empty == Some(true) && matches!(reference, RefEvidence::Observed(_)) {
        return Err(Unknown::ConflictingEvidence);
    }
    Ok(Metadata {
        owner: expected.owner.to_owned(),
        repository: expected.repository.to_owned(),
        display_name: name.to_owned(),
        visibility,
        reference,
        empty,
        sources: vec![source],
    })
}

fn valid_ref(name: &str) -> bool {
    !name.is_empty()
        && name != "@"
        && !name.ends_with('.')
        && !name.contains("..")
        && !name.contains("@{")
        && !name
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || "~^:?*[\\".contains(c))
        && name
            .split('/')
            .all(|part| !part.is_empty() && !part.starts_with('.') && !part.ends_with(".lock"))
}

/// Fixture access to the real metadata decoder, never a production input route.
#[cfg(test)]
pub(crate) fn fixture_metadata(
    origin: &GitHubOrigin,
    source: Source,
    body: &str,
) -> Result<Metadata, Unknown> {
    decode(
        Expected {
            owner: origin.owner(),
            repository: origin.repository(),
        },
        source,
        Response {
            status: 200,
            body: body.as_bytes().to_vec(),
        },
    )
}

#[cfg(test)]
mod stop_evidence_tests {
    use super::*;

    #[test]
    fn open_empty_is_not_acknowledged() {
        let control = Cancellation::new();
        assert_eq!(
            control.stop_observation(Instant::now() + CLEANUP).state(),
            LookupStopState::Pending
        );
    }

    #[test]
    fn closed_empty_proves_no_owned_work() {
        let control = Cancellation::new();
        control.close_dispatch();
        assert_eq!(
            control.stop_observation(Instant::now()).state(),
            LookupStopState::Acknowledged
        );
        assert!(control.register_request().is_err());
    }

    #[test]
    fn completed_metadata_and_dispatch_close_do_not_acknowledge_request() {
        let control = Cancellation::new();
        let _owner = control.register_request().unwrap();
        control.close_dispatch();
        assert_eq!(
            control.stop_observation(Instant::now() + CLEANUP).state(),
            LookupStopState::Pending
        );
    }

    #[test]
    fn acknowledgement_before_delivery_survives_cancellation() {
        let control = Cancellation::new();
        let owner = control.register_request().unwrap();
        owner.acknowledge();
        control.cancel();
        control.close_dispatch();
        assert_eq!(control.terminal(), Some(MetadataOutcome::Cancelled));
        assert_eq!(
            control.stop_observation(Instant::now()).state(),
            LookupStopState::Acknowledged
        );
    }

    #[test]
    fn missed_cutoff_is_sticky_after_late_actual_ack() {
        let control = Cancellation::new();
        let owner = control.register_request().unwrap();
        control.close_dispatch();
        assert_eq!(
            control.stop_observation(Instant::now()).state(),
            LookupStopState::Uncertain
        );
        owner.acknowledge();
        assert_eq!(
            control.stop_observation(Instant::now() + LIFETIME).state(),
            LookupStopState::Uncertain
        );
        assert!(
            control.0.work.lock().unwrap().requests[0].is_some(),
            "actual fact retained"
        );
    }

    #[test]
    fn first_observation_after_cutoff_checks_actual_ack_timestamp() {
        let control = Cancellation::new();
        let owner = control.register_request().unwrap();
        let cutoff = Instant::now() - Duration::from_millis(1);
        owner.acknowledge();
        control.close_dispatch();
        assert_eq!(
            control.stop_observation(cutoff).state(),
            LookupStopState::Uncertain
        );
    }

    #[test]
    fn cancelled_outcome_does_not_conceal_unacknowledged_cleanup() {
        let control = Cancellation::new();
        let outcome = lookup_requests(
            Expected {
                owner: "owner",
                repository: "repo",
            },
            &control,
            |_| {
                let _request = control.register_request().unwrap();
                control.cleanup_uncertain();
                control.cancel();
                Err(Unknown::Cleanup)
            },
        );
        assert_eq!(outcome, MetadataOutcome::Cancelled);
        assert_eq!(
            control.stop_observation(Instant::now()).state(),
            LookupStopState::Uncertain
        );
    }

    #[test]
    fn expired_outcome_does_not_conceal_unacknowledged_cleanup() {
        let control = Cancellation::new();
        let outcome = lookup_requests(
            Expected {
                owner: "owner",
                repository: "repo",
            },
            &control,
            |_| {
                let _request = control.register_request().unwrap();
                control.cleanup_uncertain();
                *control.0.foreground.lock().unwrap() = Some(Instant::now());
                Err(Unknown::Cleanup)
            },
        );
        assert_eq!(outcome, MetadataOutcome::Expired);
        assert_eq!(
            control.stop_observation(Instant::now()).state(),
            LookupStopState::Uncertain
        );
    }

    #[test]
    fn receiver_abandonment_uncertainty_survives_late_owner_completion() {
        let control = Cancellation::new();
        let owner = control.register_request().unwrap();
        let (send, receive) = mpsc::sync_channel(1);
        drop(receive);
        control.cleanup_uncertain();
        control.close_dispatch();
        owner.acknowledge();
        assert!(send.send(()).is_err());
        assert_eq!(
            control.stop_observation(Instant::now()).state(),
            LookupStopState::Uncertain
        );
    }

    #[test]
    fn panicked_request_owner_is_not_acknowledged() {
        let control = Cancellation::new();
        let owner = control.register_request().unwrap();
        assert!(
            thread::spawn(move || {
                let _owner = owner;
                panic!("fixture request-owner panic before acknowledgement");
            })
            .join()
            .is_err()
        );
        control.close_dispatch();
        assert_eq!(
            control.stop_observation(Instant::now()).state(),
            LookupStopState::Uncertain
        );
    }

    #[test]
    fn register_and_close_share_one_boundary_no_hidden_future_spawn() {
        for _ in 0..16 {
            let control = Cancellation::new();
            let worker = control.clone();
            let registration = thread::spawn(move || worker.register_request());
            control.close_dispatch();
            match registration.join().unwrap() {
                Ok(owner) => {
                    assert_eq!(
                        control.stop_observation(Instant::now() + CLEANUP).state(),
                        LookupStopState::Pending
                    );
                    owner.acknowledge();
                    assert_eq!(
                        control.stop_observation(Instant::now() + CLEANUP).state(),
                        LookupStopState::Acknowledged
                    );
                }
                Err(Unknown::Cleanup) => {
                    assert_eq!(
                        control.stop_observation(Instant::now()).state(),
                        LookupStopState::Acknowledged
                    );
                }
                Err(other) => panic!("unexpected registration failure {other:?}"),
            }
        }
    }

    #[test]
    fn foreign_lookup_identity_never_matches() {
        let a = Cancellation::new();
        let b = Cancellation::new();
        a.close_dispatch();
        assert!(!a.stop_observation(Instant::now()).belongs_to(&b));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn expected() -> Expected<'static> {
        Expected {
            owner: "team",
            repository: "repo",
        }
    }
    fn graph(visibility: &str, private: bool, reference: Option<&str>) -> Value {
        json!({"data":{"repository":{"owner":{"login":"Team"},"name":"RePo","nameWithOwner":"Team/RePo",
            "visibility":visibility,"isPrivate":private,"isEmpty":false,
            "defaultBranchRef":reference.map(|r| json!({"name":r}))}}})
    }
    fn rest() -> Value {
        json!({"owner":{"login":"TEAM"},"name":"RePo","full_name":"TEAM/RePo",
            "visibility":"public","private":false,"default_branch":"trunk"})
    }
    fn response(value: &Value) -> Response {
        Response {
            status: 200,
            body: value.to_string().into_bytes(),
        }
    }
    fn http(value: &Value) -> String {
        format!("HTTP/2 200\r\nContent-Type: application/json\r\n\r\n{value}")
    }
    #[test]
    fn matched_identity_keeps_display_spelling_and_observed_ref_separate() {
        let metadata = decode(
            expected(),
            Source::GitHubCli,
            response(&graph("PUBLIC", false, Some("release/Next"))),
        )
        .unwrap();
        assert_eq!(
            (
                metadata.owner(),
                metadata.repository(),
                metadata.display_name()
            ),
            ("team", "repo", "RePo")
        );
        assert_eq!(metadata.visibility(), Visibility::Public);
        assert_eq!(
            metadata.reference(),
            &RefEvidence::Observed("release/Next".into())
        );
        assert_eq!(metadata.empty(), Some(false));
        assert_eq!(metadata.sources(), &[Source::GitHubCli]);
    }
    #[test]
    fn positive_nonpublic_and_ref_absence_are_not_a_private_fallback_guess() {
        for visibility in ["PRIVATE", "INTERNAL"] {
            let metadata = decode(
                expected(),
                Source::GitHubCli,
                response(&graph(visibility, true, None)),
            )
            .unwrap();
            assert_eq!(metadata.visibility(), Visibility::NonPublic);
            assert!(matches!(
                metadata.reference(),
                RefEvidence::Unavailable(Unknown::Reference)
            ));
        }
        let metadata = decode(expected(), Source::AnonymousRest, response(&rest())).unwrap();
        assert_eq!(
            metadata.reference(),
            &RefEvidence::ConfiguredFuture("trunk".into())
        );
        assert_eq!(metadata.empty(), None);
    }
    #[test]
    fn empty_public_repo_requires_a_configured_ref_not_an_invented_main() {
        let mut value = graph("PUBLIC", false, None);
        value["data"]["repository"]["isEmpty"] = json!(true);
        let metadata = decode(expected(), Source::GitHubCli, response(&value)).unwrap();
        assert_eq!(metadata.empty(), Some(true));
        assert!(matches!(metadata.reference(), RefEvidence::Unavailable(_)));
        value["data"]["repository"]["defaultBranchRef"] = json!({"name":"main"});
        assert_eq!(
            decode(expected(), Source::GitHubCli, response(&value)),
            Err(Unknown::ConflictingEvidence)
        );
        let mut value = rest();
        value["default_branch"] = Value::Null;
        assert!(matches!(
            decode(expected(), Source::AnonymousRest, response(&value))
                .unwrap()
                .reference(),
            RefEvidence::Unavailable(_)
        ));
    }
    #[test]
    fn errors_identity_mismatch_and_inconsistent_visibility_are_typed() {
        let mut value = graph("PUBLIC", false, Some("main"));
        value["errors"] = json!([{"message":"raw secret provider text"}]);
        assert_eq!(
            decode(expected(), Source::GitHubCli, response(&value)),
            Err(Unknown::GraphQlErrors)
        );
        for field in ["visibility", "isPrivate"] {
            let mut value = graph("PUBLIC", false, None);
            value["data"]["repository"][field] = json!("unexpected");
            assert_eq!(
                decode(expected(), Source::GitHubCli, response(&value)),
                Err(Unknown::Visibility)
            );
        }
        let mut value = graph("PUBLIC", false, None);
        value["data"]["repository"]["name"] = json!("another");
        assert_eq!(
            decode(expected(), Source::GitHubCli, response(&value)),
            Err(Unknown::Identity)
        );
        for status in [301, 403, 404, 500] {
            assert_eq!(
                decode(
                    expected(),
                    Source::AnonymousRest,
                    Response {
                        status,
                        body: Vec::new()
                    }
                ),
                Err(Unknown::HttpStatus(status))
            );
        }
    }
    #[test]
    fn malformed_json_and_ref_values_do_not_supply_metadata_or_main() {
        assert_eq!(
            decode(
                expected(),
                Source::GitHubCli,
                Response {
                    status: 200,
                    body: b"{bad".to_vec()
                }
            ),
            Err(Unknown::Json)
        );
        for body in [
            r#"{"owner":{"login":"team","login":"other"},"name":"repo","visibility":"public","private":false}"#,
            r#"{"owner":{"login":"team"},"name":"repo","visibility":"private","visibility":"public","private":false}"#,
            r#"{"data":{"repository":{"name":"repo","name":"other"}}}"#,
        ] {
            assert_eq!(
                decode(
                    expected(),
                    Source::AnonymousRest,
                    Response {
                        status: 200,
                        body: body.as_bytes().to_vec()
                    }
                ),
                Err(Unknown::Json)
            );
        }
        for name in [
            "",
            "../main",
            "refs//main",
            "main\nnext",
            "main.lock",
            "https://example.com/ref",
            "@{x}",
        ] {
            assert!(!valid_ref(name), "{name:?}");
        }
        for name in ["main", "release/Next", "release+build", "日本語"] {
            assert!(valid_ref(name));
        }
    }
    #[test]
    fn command_arguments_fix_host_raw_fields_and_anonymous_curl_policy() {
        let gh = request_command(expected(), RequestKind::GraphQl);
        let args: Vec<_> = gh.get_args().map(|s| s.to_str().unwrap()).collect();
        assert!(args.windows(2).any(|w| w == ["--hostname", "github.com"]));
        assert!(args.iter().any(|s| s.contains("followRenames:false")));
        assert!(args.windows(2).any(|w| w == ["--raw-field", "owner=team"]));
        assert!(
            !args
                .iter()
                .any(|s| ["auth", "login", "status", "--paginate"].contains(s))
        );
        let curl = request_command(expected(), RequestKind::Rest);
        let args: Vec<_> = curl.get_args().map(|s| s.to_str().unwrap()).collect();
        assert_eq!(args[0], "--disable");
        for pair in [
            ["--proto", "=https"],
            ["--proto-redir", "=https"],
            ["--max-redirs", "0"],
            ["--retry", "0"],
            ["--connect-timeout", "1"],
            ["--max-time", "3"],
            ["--max-filesize", "262144"],
        ] {
            assert!(args.windows(2).any(|w| w == pair));
        }
        assert!(args.contains(&"--no-location"));
        assert!(args.contains(&"--suppress-connect-headers"));
        assert!(args.contains(&"Accept-Encoding: identity"));
        assert_eq!(args.last(), Some(&"https://api.github.com/repos/team/repo"));
        for forbidden in [
            "--compressed",
            "--netrc",
            "--cookie",
            "--user",
            "--location",
            "--oauth2-bearer",
        ] {
            assert!(!args.contains(&forbidden));
        }
    }
    #[test]
    fn partial_reads_keep_headers_and_body_caps_distinct() {
        let text = http(&rest());
        let mut decoder = Decoder::new();
        for byte in text.as_bytes() {
            decoder.feed(&[*byte]).unwrap();
        }
        assert_eq!(
            decoder.finish().unwrap().body,
            rest().to_string().into_bytes()
        );
        let mut decoder = Decoder::new();
        assert_eq!(
            decoder.feed(&vec![b'x'; HEADERS + 1]),
            Err(Unknown::CaptureLimit)
        );
        assert_eq!(decoder.header.len(), HEADERS);
        let mut decoder = Decoder::new();
        decoder.feed(b"HTTP/1.1 200 OK\r\n\r\n").unwrap();
        decoder.feed(&vec![b'x'; BODY]).unwrap();
        assert_eq!(decoder.feed(b"x"), Err(Unknown::CaptureLimit));
        assert_eq!(decoder.body.len(), BODY);
        let mut decoder = Decoder::new();
        assert_eq!(
            decoder.feed(b"HTTP/2 200\r\nContent-Length: 262145\r\n\r\n"),
            Err(Unknown::CaptureLimit)
        );
        let mut decoder = Decoder::new();
        decoder
            .feed(b"HTTP/2 200\r\nContent-Length: 3\r\n\r\n{}")
            .unwrap();
        assert!(matches!(decoder.finish(), Err(Unknown::MalformedHttp)));
    }
    #[test]
    fn stderr_and_aggregate_limits_are_incremental_and_never_return_raw_stderr() {
        for (length, aggregate) in [(STDERR + 1, 0), (1, AGGREGATE)] {
            let total = Arc::new(AtomicUsize::new(aggregate));
            let problem = Arc::new(AtomicU8::new(0));
            let capture = capture(
                Box::new(io::Cursor::new(vec![b'x'; length])),
                Stream::Stderr,
                total.clone(),
                problem.clone(),
            )
            .unwrap();
            assert!(capture.join().unwrap().is_err());
            assert_eq!(problem.load(Ordering::Acquire), 1);
            assert!(total.load(Ordering::Acquire) > aggregate);
        }
    }
    #[test]
    fn actual_capture_limit_supersedes_prior_nonlimit_and_cannot_be_downgraded() {
        struct FailedReader;
        impl Read for FailedReader {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("synthetic fixture read failure"))
            }
        }
        for initial in [2, 3] {
            let problem = Arc::new(AtomicU8::new(0));
            let total = Arc::new(AtomicUsize::new(0));
            let reader: Box<dyn Read + Send> = if initial == 2 {
                Box::new(io::Cursor::new(Vec::<u8>::new()))
            } else {
                Box::new(FailedReader)
            };
            assert!(
                capture(reader, Stream::Stdout, total.clone(), problem.clone())
                    .unwrap()
                    .join()
                    .unwrap()
                    .is_err()
            );
            assert_eq!(problem.load(Ordering::Acquire), initial);

            assert!(
                capture(
                    Box::new(io::Cursor::new(vec![b'x'; STDERR + 1])),
                    Stream::Stderr,
                    total.clone(),
                    problem.clone()
                )
                .unwrap()
                .join()
                .unwrap()
                .is_err()
            );
            assert_eq!(problem.load(Ordering::Acquire), 1);

            for reader in [
                Box::new(io::Cursor::new(Vec::<u8>::new())) as Box<dyn Read + Send>,
                Box::new(FailedReader) as Box<dyn Read + Send>,
            ] {
                assert!(
                    capture(reader, Stream::Stdout, total.clone(), problem.clone())
                        .unwrap()
                        .join()
                        .unwrap()
                        .is_err()
                );
                assert_eq!(problem.load(Ordering::Acquire), 1);
            }
        }
    }
    #[test]
    fn malformed_http_headers_are_not_provider_visibility_evidence() {
        for bytes in [
            b"not http\r\n\r\n".as_slice(),
            b"HTTP/2 200\r\nContent-Length: 1\r\nContent-Length: 1\r\n\r\n",
            b"HTTP/2 nope\r\n\r\n",
            b"HTTP/2 200\r\nX: unsafe\0value\r\n\r\n",
        ] {
            let mut decoder = Decoder::new();
            assert_eq!(decoder.feed(bytes), Err(Unknown::MalformedHttp));
        }
    }
    #[test]
    fn termination_eof_does_not_mask_timeout_or_real_capture_limits() {
        assert_eq!(capture_refusal(0, false), None);
        assert_eq!(capture_refusal(0, true), Some(Unknown::Timeout));
        assert_eq!(capture_refusal(2, true), Some(Unknown::Timeout));
        assert_eq!(capture_refusal(3, true), Some(Unknown::Timeout));
        assert_eq!(capture_refusal(2, false), Some(Unknown::MalformedHttp));
        assert_eq!(capture_refusal(3, false), Some(Unknown::Transport));
        for interrupted in [false, true] {
            assert_eq!(capture_refusal(1, interrupted), Some(Unknown::CaptureLimit));
        }
    }
    #[test]
    fn uncertain_cleanup_forbids_fallback_and_never_consumes_a_third_request() {
        let mut calls = 0;
        let result = lookup_requests(expected(), &Cancellation::new(), |_| {
            calls += 1;
            Err(Unknown::Cleanup)
        });
        assert_eq!(calls, 1);
        assert_eq!(result, MetadataOutcome::Unknown(Unknown::Cleanup));
        let mut calls = 0;
        let result = lookup_requests(expected(), &Cancellation::new(), |_| {
            calls += 1;
            Err(if calls == 1 {
                Unknown::HelperUnavailable
            } else {
                Unknown::Cleanup
            })
        });
        assert_eq!(calls, 2);
        assert_eq!(result, MetadataOutcome::Unknown(Unknown::Cleanup));
    }

    #[cfg(unix)]
    mod processes {
        use super::*;
        fn fake(text: &str, exit: i32) -> Command {
            // Data is passed as a positional argument, never interpolated into shell syntax.
            let mut command = Command::new("/bin/sh");
            command.args([
                "-c",
                "printf '%s' \"$1\"; exit \"$2\"",
                "badge-provider-fixture",
                text,
                &exit.to_string(),
            ]);
            command
        }
        #[test]
        fn gh_success_nonpublic_and_observed_public_stop_after_one_child() {
            for value in [
                graph("PRIVATE", true, None),
                graph("PUBLIC", false, Some("trunk")),
            ] {
                let mut calls = 0;
                let result = lookup_using(expected(), &Cancellation::new(), |_| {
                    calls += 1;
                    fake(&http(&value), 0)
                });
                assert!(matches!(result, MetadataOutcome::Known(_)));
                assert_eq!(calls, 1);
            }
        }
        #[test]
        fn public_ref_absence_gets_one_fixed_future_target_fallback() {
            let mut calls = Vec::new();
            let result = lookup_using(expected(), &Cancellation::new(), |kind| {
                calls.push(matches!(kind, RequestKind::Rest));
                fake(
                    &http(&match kind {
                        RequestKind::GraphQl => graph("PUBLIC", false, None),
                        RequestKind::Rest => rest(),
                    }),
                    0,
                )
            });
            let MetadataOutcome::Known(metadata) = result else {
                panic!("expected matched public metadata: {result:?}");
            };
            assert_eq!(calls, [false, true]);
            assert_eq!(
                metadata.reference(),
                &RefEvidence::ConfiguredFuture("trunk".into())
            );
            assert_eq!(metadata.display_name(), "RePo");
            assert_eq!(
                metadata.sources(),
                &[Source::GitHubCli, Source::AnonymousRest]
            );
        }
        #[test]
        fn failures_never_mean_private_and_positive_public_survives_missing_ref() {
            let mut calls = 0;
            let result = lookup_using(expected(), &Cancellation::new(), |_| {
                calls += 1;
                fake("HTTP/2 404\r\n\r\n{}", 0)
            });
            assert_eq!(calls, 2);
            assert_eq!(result, MetadataOutcome::Unknown(Unknown::HttpStatus(404)));
            let result = lookup_using(expected(), &Cancellation::new(), |kind| match kind {
                RequestKind::GraphQl => fake(&http(&graph("PUBLIC", false, None)), 0),
                RequestKind::Rest => fake("HTTP/2 404\r\n\r\n{}", 0),
            });
            let MetadataOutcome::Known(metadata) = result else {
                panic!("lost positive visibility");
            };
            assert_eq!(metadata.visibility(), Visibility::Public);
            assert_eq!(
                metadata.reference(),
                &RefEvidence::Unavailable(Unknown::HttpStatus(404))
            );
        }
        #[test]
        fn identity_mismatch_never_uses_fallback_or_another_repository() {
            let mut value = graph("PUBLIC", false, Some("main"));
            value["data"]["repository"]["name"] = json!("other");
            let mut calls = 0;
            let result = lookup_using(expected(), &Cancellation::new(), |_| {
                calls += 1;
                fake(&http(&value), 0)
            });
            assert_eq!(result, MetadataOutcome::Unknown(Unknown::Identity));
            assert_eq!(calls, 1);
        }
        #[test]
        fn cancellation_and_expiry_start_no_helpers() {
            let control = Cancellation::new();
            control.cancel();
            let result = lookup_using(expected(), &control, |_| {
                panic!("cancelled work must not select a helper")
            });
            assert_eq!(result, MetadataOutcome::Cancelled);
            let control = Cancellation::test_bounds(Duration::ZERO, None);
            let result = lookup_using(expected(), &control, |_| {
                panic!("expired work must not select a helper")
            });
            assert_eq!(result, MetadataOutcome::Expired);
        }
        #[test]
        fn timed_child_is_killed_within_remaining_foreground_budget() {
            struct ChildGuard(std::path::PathBuf);
            impl ChildGuard {
                fn pid(&self) -> libc::pid_t {
                    std::fs::read_to_string(&self.0)
                        .expect("timeout fixture must have started the actual child")
                        .parse()
                        .expect("fixture must record its direct child PID")
                }
                fn absent(pid: libc::pid_t) -> bool {
                    (unsafe { libc::kill(pid, 0) }) == -1
                        && io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
                }
            }
            impl Drop for ChildGuard {
                fn drop(&mut self) {
                    let Ok(text) = std::fs::read_to_string(&self.0) else {
                        return;
                    };
                    let Ok(pid) = text.parse::<libc::pid_t>() else {
                        return;
                    };
                    if pid <= 1 || Self::absent(pid) {
                        return;
                    }
                    unsafe {
                        libc::kill(pid, libc::SIGKILL);
                    }
                    // Leave reaping to the product owner; stealing its waitpid
                    // result here could strand that owner's acknowledgement.
                    let until = Instant::now() + Duration::from_secs(1);
                    while !Self::absent(pid) && Instant::now() < until {
                        thread::sleep(Duration::from_millis(1));
                    }
                    if !thread::panicking() {
                        assert!(
                            Self::absent(pid),
                            "fixture child {pid} survived bounded cleanup"
                        );
                    } else if !Self::absent(pid) {
                        eprintln!("fixture child {pid} did not acknowledge bounded cleanup");
                    }
                }
            }
            let directory = tempfile::tempdir().unwrap();
            let guard = ChildGuard(directory.path().join("pid"));
            let mut command = Command::new("/bin/sh");
            command
                .args([
                    "-c",
                    "printf '%s' \"$$\" > \"$1\"; exec /bin/sleep 30",
                    "badge-timeout-fixture",
                ])
                .arg(&guard.0);
            let control =
                Cancellation::test_bounds(Duration::from_secs(1), Some(Duration::from_millis(200)));
            let start = Instant::now();
            let result = request(command, &control, Arc::new(AtomicUsize::new(0)));
            assert!(
                matches!(&result, Err(Unknown::Timeout | Unknown::Cleanup)),
                "Expected deadline/cleanup refusal; actual typed outcome (success shown only as HTTP status): {:?}",
                result.as_ref().map(|response| response.status)
            );
            assert!(start.elapsed() < Duration::from_secs(1));
            let pid = guard.pid();
            let until = Instant::now() + Duration::from_secs(1);
            while !ChildGuard::absent(pid) && Instant::now() < until {
                thread::sleep(Duration::from_millis(1));
            }
            assert!(
                ChildGuard::absent(pid),
                "timed-out fixture child {pid} is still present, including a possible zombie"
            );
            let mut status = 0;
            assert_eq!(
                unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG) },
                -1,
                "direct child must already have been reaped by its owner"
            );
            assert_eq!(
                io::Error::last_os_error().raw_os_error(),
                Some(libc::ECHILD)
            );
        }

        #[test]
        fn fake_helpers_enforce_each_pipe_cap_before_accepting_a_response() {
            let block = "x".repeat(1024);
            for (prefix, count, output) in [
                ("printf 'HTTP/2 200\\r\\n\\r\\n'", 257, "stdout"),
                ("printf 'HTTP/2 200\\r\\nX: '", 33, "stdout"),
                ("printf 'HTTP/2 200\\r\\n\\r\\n{}'", 17, "stderr"),
            ] {
                let redirect = if output == "stderr" { ">&2" } else { "" };
                let script = format!(
                    "{prefix}; i=0; while [ \"$i\" -lt \"$2\" ]; do printf '%s' \"$1\" {redirect}; i=$((i+1)); done"
                );
                let mut command = Command::new("/bin/sh");
                command.args([
                    "-c",
                    &script,
                    "badge-cap-fixture",
                    &block,
                    &count.to_string(),
                ]);
                assert!(matches!(
                    request(command, &Cancellation::new(), Arc::new(AtomicUsize::new(0))),
                    Err(Unknown::CaptureLimit)
                ));
            }
        }

        #[test]
        fn cancelling_a_live_fake_helper_cleans_up_and_starts_no_fallback() {
            let directory = tempfile::tempdir().unwrap();
            let marker = directory.path().join("started");
            let control = Cancellation::new();
            let cancel = control.clone();
            let observed = marker.clone();
            let (finished_send, finished) = mpsc::sync_channel(1);
            thread::spawn(move || {
                let until = Instant::now() + Duration::from_secs(1);
                while !observed.exists() && Instant::now() < until {
                    thread::sleep(Duration::from_millis(1));
                }
                cancel.cancel();
                let _ = finished_send.send(());
            });
            let start = Instant::now();
            let mut calls = 0;
            let result = lookup_using(expected(), &control, |_| {
                calls += 1;
                let mut command = Command::new("/bin/sh");
                command
                    .args([
                        "-c",
                        "printf ready > \"$1\"; exec /bin/sleep 30",
                        "badge-cancel-fixture",
                    ])
                    .arg(&marker);
                command
            });
            assert_eq!(result, MetadataOutcome::Cancelled);
            assert_eq!(calls, 1);
            assert!(start.elapsed() < Duration::from_secs(2));
            finished.recv_timeout(Duration::from_secs(1)).unwrap();
        }
    }
}
