//! Inactive, binary-private additive badge enforcement runtime.
//!
//! Stock gh is a trusted existing authenticated helper: the limits below bound
//! explicit dispatches and admitted pipe bytes, NOT helper heap, network bodies,
//! internal redirects, wire requests, or exactly-once server delivery. Endpoints
//! are constructed here, never followed from returned URLs. No authentication
//! probe, login, account change, permission request, or automatic retry exists.
use crate::{
    badge_interrupt::{
        EnforcementPhase, EnforcementStopObservation, InterruptDisposition, InterruptSetupFailure,
        ReadOnlyHelperPhase, SignalRequest,
    },
    badge_process::{self, CLEANUP, Failure, Stream},
    badge_repository::{self, GitHubOrigin},
};
use hydragen::{
    badges::{
        enforcement::{
            self, ActionsApp, ClassicResponse, DetailResponse, PageResponse, Scope, Snapshot,
        },
        install::{self, Installed, ManagedReadinessError, ReadmeVerification},
        workflow,
    },
    layer_manifest::decode_json_value,
};
use serde_json::Value;
use std::{
    io::{self, Read},
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU8, AtomicU64, AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

mod ownership;
pub(crate) use ownership::{
    EnforcementRuntimeEnrollment, EnforcementRuntimeStopObservation, EnforcementRuntimeStopState,
};

const LIFETIME: Duration = Duration::from_secs(30);
const REQUEST_TIME: Duration = Duration::from_secs(5);
const TAIL_TIME: Duration = Duration::from_millis(15_100);
const BODY: usize = 512 * 1024;
const HEADERS: usize = 32 * 1024;
const STDERR: usize = 16 * 1024;
const RESPONSE_CAPTURE: usize = BODY + HEADERS + STDERR;
const AGGREGATE: usize = 8 * 1024 * 1024;
// Approved conservative headroom (slightly above three maximum admitted
// body/header/stderr captures). Do not reduce it to the arithmetic minimum.
const TAIL_CAPTURE: usize = 1728 * 1024;
const DISPATCHES: usize = 16;
const INPUT: usize = 64 * 1024;
const API_VERSION: &str = "2026-03-10";
static INVOCATION: AtomicU64 = AtomicU64::new(1);

pub(crate) struct Control {
    cancelled: Arc<AtomicBool>,
    deadline: Instant,
    identity: Arc<()>,
    enrollment: Mutex<Option<EnforcementRuntimeEnrollment>>,
}

impl Control {
    pub(crate) fn new() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
            deadline: Instant::now() + LIFETIME,
            identity: Arc::new(()),
            enrollment: Mutex::new(None),
        }
    }

    pub(crate) fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    /// Called only by the invocation's exclusive enforcement phase. The supplied
    /// identity is private phase provenance, not repository or mutation authority.
    /// A control is permanently bound once; completion never permits rebinding.
    pub(crate) fn enroll_for_phase(
        &self,
        phase: Arc<()>,
        signal: SignalRequest,
    ) -> Result<EnforcementRuntimeEnrollment, InterruptSetupFailure> {
        let mut slot = self.enrollment.lock().unwrap();
        if slot.is_some() {
            return Err(InterruptSetupFailure::Busy);
        }
        if self.cancelled.load(Ordering::Acquire) || signal.is_requested() {
            return Err(InterruptSetupFailure::Cancelled);
        }
        let enrollment =
            EnforcementRuntimeEnrollment::new(phase, self.identity.clone(), signal, self.deadline);
        *slot = Some(enrollment.clone());
        Ok(enrollment)
    }

    fn enrolled(&self) -> Option<EnforcementRuntimeEnrollment> {
        self.enrollment.lock().unwrap().clone()
    }

    fn cancellation_requested(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
            || self.enrolled().is_some_and(|work| work.signal_requested())
    }

    fn check(&self) -> Result<(), EnforcementFailure> {
        if self.cancellation_requested() {
            Err(EnforcementFailure::Cancelled)
        } else if Instant::now() + CLEANUP >= self.deadline {
            Err(EnforcementFailure::Budget("phase lifetime"))
        } else if let Some(work) = self.enrolled() {
            work.check_open()
        } else {
            Ok(())
        }
    }
}

/// Previously validated disclosed facts, not authentication or historical
/// numeric-repository-ID proof. Only the fresh matching origin supplies API scope.
pub(crate) struct DisclosedEnforcementTarget {
    root: PathBuf,
    owner: String,
    repository: String,
}

impl DisclosedEnforcementTarget {
    pub(crate) fn new(root: PathBuf, owner: String, repository: String) -> Self {
        Self {
            root,
            owner,
            repository,
        }
    }

    fn bind_root(&self, root: &Path) -> Result<(), EnforcementEntryFailure> {
        if self.root != root {
            return Err(EnforcementEntryFailure::RootChanged {
                expected: self.root.clone(),
                observed: root.to_owned(),
            });
        }
        Ok(())
    }

    fn bind_origin(&self, origin: &GitHubOrigin) -> Result<(), EnforcementEntryFailure> {
        // GitHub owner/repository identity is ASCII case-insensitive. This does
        // not rewrite metadata or prove that a historical numeric ID is unchanged.
        if !self.owner.eq_ignore_ascii_case(origin.owner())
            || !self.repository.eq_ignore_ascii_case(origin.repository())
        {
            return Err(EnforcementEntryFailure::TargetChanged {
                expected_owner: self.owner.clone(),
                expected_repository: self.repository.clone(),
                observed_owner: origin.owner().to_owned(),
                observed_repository: origin.repository().to_owned(),
            });
        }
        Ok(())
    }
}

#[derive(Debug)]
pub(crate) enum EnforcementEntryFailure {
    Ownership(InterruptSetupFailure),
    OriginStop(InterruptDisposition),
    RootChanged {
        expected: PathBuf,
        observed: PathBuf,
    },
    Origin(badge_repository::CancellableOriginError),
    TargetChanged {
        expected_owner: String,
        expected_repository: String,
        observed_owner: String,
        observed_repository: String,
    },
}

pub(crate) struct EnforcementPhaseReport {
    pub(crate) outcome: Result<EnforcementOutcome, EnforcementEntryFailure>,
    pub(crate) stopped: EnforcementStopObservation,
}

/// The origin supplier is trusted invocation code and must perform the fresh
/// cancellable inspection it is given, not return a cached identity. Origin-only
/// enrollment is enforced by the phase; API requests cannot use that read lane.
pub(crate) fn ensure_in_phase<'installed>(
    intent: enforcement::Intent,
    installed: impl FnOnce() -> Result<&'installed Installed, LocalSetupFailure>,
    target: &DisclosedEnforcementTarget,
    origin: impl FnOnce(
        &Path,
        &ReadOnlyHelperPhase<'_>,
    ) -> Result<GitHubOrigin, badge_repository::CancellableOriginError>,
    phase: &mut EnforcementPhase<'_>,
    control: &Control,
) -> EnforcementPhaseReport {
    ensure_in_phase_with(
        intent,
        installed,
        target,
        origin,
        phase,
        control,
        run_managed,
    )
}

// One private invocation seam keeps entry/ownership checks identical for scripted
// transports. It does not expose a provider, command, or release override.
fn ensure_in_phase_with<'installed>(
    intent: enforcement::Intent,
    installed: impl FnOnce() -> Result<&'installed Installed, LocalSetupFailure>,
    target: &DisclosedEnforcementTarget,
    origin: impl FnOnce(
        &Path,
        &ReadOnlyHelperPhase<'_>,
    ) -> Result<GitHubOrigin, badge_repository::CancellableOriginError>,
    phase: &mut EnforcementPhase<'_>,
    control: &Control,
    run_remote: impl FnOnce(
        RepositoryKey,
        &Control,
        ReadmeVerification,
        &Installed,
    ) -> EnforcementOutcome,
) -> EnforcementPhaseReport {
    // Even cancellation and a previously used control do not cause omitted
    // intent to inspect local/provider state or claim another runtime enrollment.
    if intent == enforcement::Intent::Omitted {
        return EnforcementPhaseReport {
            outcome: Ok(EnforcementOutcome::Uninspected),
            stopped: phase.stop_observation(None),
        };
    }
    let work = match phase.enroll_runtime(control) {
        Ok(work) => work,
        Err(error) => {
            return EnforcementPhaseReport {
                outcome: Err(EnforcementEntryFailure::Ownership(error)),
                stopped: phase.stop_observation(None),
            };
        }
    };
    let outcome = (|| {
        if let Err(cause) = control.check() {
            return Ok(EnforcementOutcome::RefusedBeforeMutation { cause });
        }
        let installed = match installed() {
            Ok(installed) => installed,
            Err(cause) => return Ok(EnforcementOutcome::PendingLocal { cause }),
        };
        let ready = match install::check_managed_readiness(installed) {
            Ok(ready) => ready,
            Err(error) => {
                return Ok(EnforcementOutcome::PendingLocal {
                    cause: LocalSetupFailure::Managed(error),
                });
            }
        };
        target.bind_root(ready.root())?;
        if let Err(cause) = control.check() {
            return Ok(EnforcementOutcome::RefusedBeforeMutation { cause });
        }
        let reader = phase
            .origin_reader()
            .map_err(EnforcementEntryFailure::Ownership)?;
        let observed = origin(ready.root(), reader);
        let stop = reader.stop_observation();
        let disposition = phase.seal_origin(stop);
        // Keep the concrete inspection cause if it failed, even if cleanup was
        // uncertain too: the separate phase proof retains that uncertainty.
        let origin = observed.map_err(EnforcementEntryFailure::Origin)?;
        if disposition != InterruptDisposition::Ready {
            return Err(EnforcementEntryFailure::OriginStop(disposition));
        }
        target.bind_origin(&origin)?;
        if let Err(cause) = control.check() {
            return Ok(EnforcementOutcome::RefusedBeforeMutation { cause });
        }
        let key = RepositoryKey {
            owner: origin.owner().to_owned(),
            name: origin.repository().to_owned(),
        };
        if let Err(cause) = work.open_dispatch(&key) {
            return Ok(EnforcementOutcome::RefusedBeforeMutation { cause });
        }
        Ok(run_remote(
            key,
            control,
            ready.readme_verification().clone(),
            installed,
        ))
    })();
    work.close_dispatch();
    let runtime_stop = work.stop_observation();
    EnforcementPhaseReport {
        outcome,
        stopped: phase.stop_observation(Some(&runtime_stop)),
    }
}

#[derive(Debug)]
pub(crate) enum LocalSetupFailure {
    /// The caller retains its original local error and actual write ledger.
    NotCompleted,
    Managed(ManagedReadinessError),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EnforcementFailure {
    Context(badge_repository::Error),
    Evidence(enforcement::Error),
    Budget(&'static str),
    Cancelled,
    HelperUnavailable,
    Transport,
    Cleanup,
    Http,
    Json,
    Status(u16),
    Repository,
    ClassicIncomplete,
    Readback,
    Provenance,
    LocalChanged,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ConfigurationChange {
    AlreadyConfigured,
    Created,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ExecutionUnverified;

#[derive(Debug)]
pub(crate) enum EnforcementOutcome {
    Uninspected,
    PendingLocal {
        cause: LocalSetupFailure,
    },
    /// No configured change was made: either preflight stopped, or a complete
    /// HTTP 4xx response explicitly refused the single mutation request. This
    /// does not assert that no HTTP request was dispatched.
    RefusedBeforeMutation {
        cause: EnforcementFailure,
    },
    Configured {
        ruleset_id: u64,
        change: ConfigurationChange,
        readme: ReadmeVerification,
        execution: ExecutionUnverified,
    },
    CreationAcknowledgedUnverified {
        ruleset_id: Option<u64>,
        cause: EnforcementFailure,
        readme: ReadmeVerification,
    },
    MutationUncertain {
        cause: EnforcementFailure,
        readme: ReadmeVerification,
    },
}

/// Borrow the successful installation so its real local ledger remains owned by
/// the caller. Omission invokes neither supplier, even when they would fail.
/// The trusted origin supplier must inspect this installation's confirmed root;
/// an origin value does not itself carry a filesystem-root provenance capability.
/// Future frontend integration must retain the separate production-distribution
/// gate. This internal runtime does not establish publication from lexical pins.
pub(crate) fn ensure<'a>(
    intent: enforcement::Intent,
    installed: impl FnOnce() -> Result<&'a Installed, LocalSetupFailure>,
    origin: impl FnOnce() -> Result<GitHubOrigin, badge_repository::Error>,
    control: &Control,
) -> EnforcementOutcome {
    if intent == enforcement::Intent::Omitted {
        return EnforcementOutcome::Uninspected;
    }
    if let Err(cause) = control.check() {
        return EnforcementOutcome::RefusedBeforeMutation { cause };
    }
    let installed = match installed() {
        Ok(installed) => installed,
        Err(cause) => return EnforcementOutcome::PendingLocal { cause },
    };
    let ready = match install::check_managed_readiness(installed) {
        Ok(ready) => ready,
        Err(error) => {
            return EnforcementOutcome::PendingLocal {
                cause: LocalSetupFailure::Managed(error),
            };
        }
    };
    if let Err(cause) = control.check() {
        return EnforcementOutcome::RefusedBeforeMutation { cause };
    }
    let origin = match origin() {
        Ok(origin) => origin,
        Err(error) => {
            return EnforcementOutcome::RefusedBeforeMutation {
                cause: EnforcementFailure::Context(error),
            };
        }
    };
    let key = RepositoryKey {
        owner: origin.owner().to_owned(),
        name: origin.repository().to_owned(),
    };
    run_managed(key, control, ready.readme_verification().clone(), installed)
}

fn run_managed(
    key: RepositoryKey,
    control: &Control,
    readme: ReadmeVerification,
    installed: &Installed,
) -> EnforcementOutcome {
    let mut transport = GhTransport { key: key.clone() };
    run(key, control, &mut transport, readme, || {
        install::check_managed_readiness(installed)
            .map(|ready| ready.readme_verification().clone())
            .map_err(|_| EnforcementFailure::LocalChanged)
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RepositoryKey {
    owner: String,
    name: String,
}

impl RepositoryKey {
    fn same_identity(&self, other: &Self) -> bool {
        self.owner.eq_ignore_ascii_case(&other.owner) && self.name.eq_ignore_ascii_case(&other.name)
    }

    fn path(&self) -> String {
        format!("repos/{}/{}", self.owner, self.name)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Request {
    App,
    Repository,
    Rulesets { page: usize },
    Detail { id: u64 },
    Classic { branch: String },
    Branch { branch: String },
    Create { input: Vec<u8> },
    Readback { id: u64 },
}

impl Request {
    fn path(&self, key: &RepositoryKey) -> String {
        let base = key.path();
        match self {
            Self::App => "apps/github-actions".into(),
            Self::Repository => base,
            Self::Rulesets { page } => {
                format!("{base}/rulesets?includes_parents=true&per_page=100&page={page}")
            }
            Self::Detail { id } | Self::Readback { id } => {
                format!("{base}/rulesets/{id}?includes_parents=true")
            }
            Self::Classic { branch } => {
                format!("{base}/branches/{}/protection", encode_segment(branch))
            }
            Self::Branch { branch } => format!("{base}/branches/{}", encode_segment(branch)),
            Self::Create { .. } => format!("{base}/rulesets"),
        }
    }
}

fn encode_segment(text: &str) -> String {
    let mut encoded = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            use std::fmt::Write;
            write!(&mut encoded, "%{byte:02X}").expect("writing to String");
        }
    }
    encoded
}

/// No external constructor or serde implementation. Only the private dispatch
/// path can attach request provenance; JSON fields never supply it.
struct Observation {
    invocation: u64,
    sequence: usize,
    key: RepositoryKey,
    request: Request,
    started: Instant,
    finished: Instant,
    cleanup_acknowledged: bool,
    status: u16,
    headers: String,
    body: Value,
}

struct Dispatch {
    invocation: u64,
    sequence: usize,
    key: RepositoryKey,
    request: Request,
    started: Instant,
    deadline: Instant,
    captured: Arc<AtomicUsize>,
    cancelled: Arc<AtomicBool>,
    signal: Option<SignalRequest>,
    ownership: Option<ownership::RequestOwnership>,
}

impl Dispatch {
    fn cancellation_requested(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
            || self
                .signal
                .as_ref()
                .is_some_and(SignalRequest::is_requested)
    }
}

struct TransportFailure {
    cause: EnforcementFailure,
    /// Conservative possible-spawn evidence, not completed stdin delivery.
    possible_dispatch: bool,
}

trait Transport {
    fn exchange(&mut self, dispatch: Dispatch) -> Result<Observation, TransportFailure>;
}

struct Budget {
    invocation: u64,
    dispatched: usize,
    captured: Arc<AtomicUsize>,
}

impl Budget {
    fn new() -> Self {
        Self {
            invocation: INVOCATION.fetch_add(1, Ordering::Relaxed),
            dispatched: 0,
            captured: Arc::new(AtomicUsize::new(0)),
        }
    }

    fn reserve_tail(&self, control: &Control) -> Result<(), EnforcementFailure> {
        control.check()?;
        if DISPATCHES.saturating_sub(self.dispatched) < 3 {
            return Err(EnforcementFailure::Budget("mutation-tail dispatches"));
        }
        if control.deadline.saturating_duration_since(Instant::now()) < TAIL_TIME {
            return Err(EnforcementFailure::Budget("mutation-tail lifetime"));
        }
        if AGGREGATE.saturating_sub(self.captured.load(Ordering::Acquire)) < TAIL_CAPTURE {
            return Err(EnforcementFailure::Budget("mutation-tail capture"));
        }
        Ok(())
    }

    fn request(
        &mut self,
        key: &RepositoryKey,
        request: Request,
        collecting: bool,
        control: &Control,
        transport: &mut impl Transport,
    ) -> Result<Observation, TransportFailure> {
        let refuse = |cause| TransportFailure {
            cause,
            possible_dispatch: false,
        };
        control.check().map_err(refuse)?;
        if collecting {
            self.reserve_tail(control).map_err(refuse)?;
        }
        let spare_slots = if collecting { 3 } else { 0 };
        let spare_bytes = if collecting { TAIL_CAPTURE } else { 0 };
        if self.dispatched + 1 + spare_slots > DISPATCHES {
            return Err(refuse(EnforcementFailure::Budget("dispatches")));
        }
        if self.captured.load(Ordering::Acquire) + RESPONSE_CAPTURE + spare_bytes > AGGREGATE {
            return Err(refuse(EnforcementFailure::Budget("aggregate capture")));
        }
        let started = Instant::now();
        let phase_end = if collecting {
            control.deadline - TAIL_TIME
        } else {
            control.deadline
        };
        let deadline = (started + REQUEST_TIME).min(phase_end);
        if started + CLEANUP >= deadline {
            return Err(refuse(EnforcementFailure::Budget("request lifetime")));
        }
        self.dispatched += 1;
        let sequence = self.dispatched;
        let enrollment = control.enrolled();
        let mut dispatch = Dispatch {
            invocation: self.invocation,
            sequence,
            key: key.clone(),
            request: request.clone(),
            started,
            deadline,
            captured: self.captured.clone(),
            cancelled: control.cancelled.clone(),
            signal: enrollment
                .as_ref()
                .and_then(EnforcementRuntimeEnrollment::signal_token),
            ownership: None,
        };
        if let Some(work) = &enrollment {
            dispatch.ownership = Some(work.register(&dispatch).map_err(refuse)?);
        }
        let watch = dispatch.ownership.as_ref().map(|owned| owned.watch.clone());
        let result = transport.exchange(dispatch);
        if let Some(watch) = watch
            && !watch.acknowledged()
        {
            // A decoded/finished transport result cannot certify owner cleanup.
            watch.cleanup_uncertain();
            if result.is_ok() {
                return Err(TransportFailure {
                    cause: EnforcementFailure::Cleanup,
                    possible_dispatch: true,
                });
            }
        }
        let observation = result?;
        if observation.invocation != self.invocation
            || observation.sequence != sequence
            || observation.key != *key
            || observation.request != request
            || observation.started != started
            || observation.finished < started
            || observation.finished > deadline
            || !observation.cleanup_acknowledged
        {
            return Err(TransportFailure {
                cause: EnforcementFailure::Provenance,
                possible_dispatch: true,
            });
        }
        Ok(observation)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Repository {
    id: u64,
    key: RepositoryKey,
    branch: String,
}

// Repository admin evidence is necessary context, not proof of every token grant.
// The endpoint can still refuse creation; no auth/scope probe attempts to fix it.
fn repository(
    key: &RepositoryKey,
    observation: &Observation,
) -> Result<Repository, EnforcementFailure> {
    status(observation, 200)?;
    let body = &observation.body;
    let owner = body.pointer("/owner/login").and_then(Value::as_str);
    let name = body.get("name").and_then(Value::as_str);
    let full = body.get("full_name").and_then(Value::as_str);
    let branch = body.get("default_branch").and_then(Value::as_str);
    let id = body.get("id").and_then(Value::as_u64).filter(|id| *id > 0);
    let (Some(owner), Some(name), Some(full), Some(branch), Some(id)) =
        (owner, name, full, branch, id)
    else {
        return Err(EnforcementFailure::Repository);
    };
    if !owner.eq_ignore_ascii_case(&key.owner)
        || !name.eq_ignore_ascii_case(&key.name)
        || full != format!("{owner}/{name}")
        || branch.is_empty()
        || branch.chars().any(char::is_control)
        || branch
            .split('/')
            .any(|component| component.is_empty() || matches!(component, "." | ".."))
        || body.pointer("/permissions/admin").and_then(Value::as_bool) != Some(true)
    {
        return Err(EnforcementFailure::Repository);
    }
    Ok(Repository {
        id,
        key: RepositoryKey {
            owner: owner.into(),
            name: name.into(),
        },
        branch: branch.into(),
    })
}

fn status(observation: &Observation, expected: u16) -> Result<(), EnforcementFailure> {
    if observation.status == expected {
        Ok(())
    } else {
        Err(EnforcementFailure::Status(observation.status))
    }
}

struct Evidence {
    app: ActionsApp,
    snapshot: Snapshot,
    repository: Repository,
}

fn collect(
    key: &RepositoryKey,
    control: &Control,
    budget: &mut Budget,
    transport: &mut impl Transport,
) -> Result<Evidence, EnforcementFailure> {
    budget.reserve_tail(control)?;
    let repo_observed = budget
        .request(key, Request::Repository, true, control, transport)
        .map_err(|error| error.cause)?;
    let repository = repository(key, &repo_observed)?;
    let scope = Scope::new("github.com", &repository.key.owner, &repository.key.name)
        .map_err(EnforcementFailure::Evidence)?;
    // Use the positively matched canonical spelling for inventory requests and
    // their Link scope, without changing the original repository identity.
    let mut get = |request| {
        budget
            .request(&repository.key, request, true, control, transport)
            .map_err(|error| error.cause)
    };
    let app = get(Request::App)?;
    let app =
        ActionsApp::from_response(app.status, &app.body).map_err(EnforcementFailure::Evidence)?;
    let mut pages = Vec::new();
    for page in 1..=enforcement::MAX_PAGES {
        let observed = get(Request::Rulesets { page })?;
        status(&observed, 200)?;
        let next = has_next(&observed.headers)?;
        pages.push(observed);
        if !next {
            break;
        }
        if page == enforcement::MAX_PAGES {
            return Err(EnforcementFailure::Budget("ruleset pages"));
        }
    }
    let mut details = Vec::new();
    for page in &pages {
        let entries = page.body.as_array().ok_or(EnforcementFailure::Json)?;
        if entries.len() > enforcement::PAGE_SIZE {
            return Err(EnforcementFailure::Budget("ruleset entries"));
        }
        for entry in entries {
            let relevant = (entry.get("target").and_then(Value::as_str) == Some("branch")
                && entry.get("enforcement").and_then(Value::as_str) == Some("active"))
                || entry.get("name").and_then(Value::as_str) == Some(enforcement::RULESET_NAME);
            if relevant {
                if details.len() >= enforcement::MAX_DETAILS {
                    return Err(EnforcementFailure::Budget("relevant details"));
                }
                let id = entry
                    .get("id")
                    .and_then(Value::as_u64)
                    .filter(|id| *id > 0)
                    .ok_or(EnforcementFailure::Json)?;
                details.push(get(Request::Detail { id })?);
            }
        }
    }
    let classic = get(Request::Classic {
        branch: repository.branch.clone(),
    })?;
    if classic.status == 404 {
        let branch = get(Request::Branch {
            branch: repository.branch.clone(),
        })?;
        if branch.status != 200
            || branch.body.get("name").and_then(Value::as_str) != Some(repository.branch.as_str())
            || branch.body.get("protected").and_then(Value::as_bool) != Some(false)
        {
            return Err(EnforcementFailure::ClassicIncomplete);
        }
        // The pure constructor's accepted supplied shape is NOT permission proof.
        // Preserve the actual body; malformed/other 404 bodies still refuse.
    }
    let page_responses: Vec<_> = pages
        .iter()
        .enumerate()
        .map(|(index, observed)| PageResponse {
            scope: &scope,
            page: index + 1,
            status: observed.status,
            headers: &observed.headers,
            body: &observed.body,
        })
        .collect();
    let detail_responses: Vec<_> = details
        .iter()
        .map(|observed| DetailResponse {
            scope: &scope,
            status: observed.status,
            body: &observed.body,
        })
        .collect();
    let snapshot = Snapshot::from_responses(
        &scope,
        &repo_observed.body,
        &page_responses,
        &detail_responses,
        ClassicResponse {
            scope: &scope,
            branch: &repository.branch,
            status: classic.status,
            body: &classic.body,
        },
    )
    .map_err(EnforcementFailure::Evidence)?;
    Ok(Evidence {
        app,
        snapshot,
        repository,
    })
}

/// Routing only: the pure Snapshot separately validates complete Link semantics,
/// fixed scope, sequential pages, limits and terminal-page evidence. No URL here
/// is executed. Malformed routing never turns a page into absence.
fn has_next(headers: &str) -> Result<bool, EnforcementFailure> {
    let mut link = None;
    for line in headers.lines() {
        if let Some((key, value)) = line.split_once(':')
            && key.eq_ignore_ascii_case("link")
            && link.replace(value).is_some()
        {
            return Err(EnforcementFailure::Http);
        }
    }
    let Some(link) = link else { return Ok(false) };
    let mut next = false;
    for item in link.split(',') {
        let (_, relation) = item
            .trim()
            .split_once(';')
            .ok_or(EnforcementFailure::Http)?;
        let relation = relation
            .trim()
            .strip_prefix("rel=\"")
            .and_then(|value| value.strip_suffix('"'))
            .ok_or(EnforcementFailure::Http)?;
        if relation == "next" {
            if next {
                return Err(EnforcementFailure::Http);
            }
            next = true;
        }
    }
    Ok(next)
}

/// Pure planning output retained inside this invocation, not dispatch authority.
struct CreateCandidate {
    repository: Repository,
    payload: Value,
    input: Vec<u8>,
}

/// Minted only after the reserved final repository and local rechecks. It is
/// invocation-bound, non-cloneable, and consumed by the single dispatch below.
struct AuthorizedCreate {
    invocation: u64,
    payload: Value,
    input: Vec<u8>,
}

fn run(
    key: RepositoryKey,
    control: &Control,
    transport: &mut impl Transport,
    readme: ReadmeVerification,
    mut fresh_local: impl FnMut() -> Result<ReadmeVerification, EnforcementFailure>,
) -> EnforcementOutcome {
    let mut budget = Budget::new();
    let prepared = (|| {
        let evidence = collect(&key, control, &mut budget, transport)?;
        // Preserve the full tail before consulting the planner; incomplete or
        // over-budget inventory cannot yield mutation authority.
        budget.reserve_tail(control)?;
        let repo = evidence.repository;
        let plan = enforcement::plan(
            enforcement::Intent::Require,
            workflow::REQUIRED_CONTEXT,
            || Ok((evidence.app, evidence.snapshot)),
        )
        .map_err(EnforcementFailure::Evidence)?;
        match plan {
            enforcement::Plan::Satisfied { ruleset_id } => Ok(Ok(ruleset_id)),
            enforcement::Plan::Create { payload } => {
                let input = serde_json::to_vec(&payload).map_err(|_| EnforcementFailure::Json)?;
                if input.len() > INPUT {
                    return Err(EnforcementFailure::Budget("creation input"));
                }
                budget.reserve_tail(control)?;
                Ok(Err(CreateCandidate {
                    repository: repo,
                    payload,
                    input,
                }))
            }
            enforcement::Plan::Uninspected => Err(EnforcementFailure::Provenance),
        }
    })();
    let candidate = match prepared {
        Ok(Ok(ruleset_id)) => {
            return EnforcementOutcome::Configured {
                ruleset_id,
                change: ConfigurationChange::AlreadyConfigured,
                readme,
                execution: ExecutionUnverified,
            };
        }
        Ok(Err(candidate)) => candidate,
        Err(cause) => return EnforcementOutcome::RefusedBeforeMutation { cause },
    };
    let final_checks = (|| {
        budget.reserve_tail(control)?;
        let observed = budget
            .request(&key, Request::Repository, false, control, transport)
            .map_err(|error| error.cause)?;
        let current = repository(&key, &observed)?;
        if current != candidate.repository {
            return Err(EnforcementFailure::Repository);
        }
        let fresh_readme = fresh_local()?;
        control.check()?;
        // Final local checking consumes real time too. Never POST without enough
        // time/capture/slots left for the two remaining maximum-size requests.
        if control.deadline.saturating_duration_since(Instant::now()) < REQUEST_TIME * 2 + CLEANUP
            || budget.dispatched + 2 > DISPATCHES
            || budget.captured.load(Ordering::Acquire) + RESPONSE_CAPTURE * 2 > AGGREGATE
        {
            return Err(EnforcementFailure::Budget("creation/readback reserve"));
        }
        Ok(fresh_readme)
    })();
    let readme = match final_checks {
        Ok(readme) => readme,
        Err(cause) => return EnforcementOutcome::RefusedBeforeMutation { cause },
    };
    // Consume private authority. A possible spawn is uncertain even if stdin
    // writing fails before all payload bytes are delivered.
    let authority = AuthorizedCreate {
        invocation: budget.invocation,
        payload: candidate.payload,
        input: candidate.input,
    };
    let AuthorizedCreate {
        invocation,
        payload,
        input,
    } = authority;
    if invocation != budget.invocation {
        return EnforcementOutcome::RefusedBeforeMutation {
            cause: EnforcementFailure::Provenance,
        };
    }
    let created = match budget.request(&key, Request::Create { input }, false, control, transport) {
        Ok(created) => created,
        Err(error) if error.possible_dispatch => {
            return EnforcementOutcome::MutationUncertain {
                cause: error.cause,
                readme,
            };
        }
        Err(error) => return EnforcementOutcome::RefusedBeforeMutation { cause: error.cause },
    };
    if created.status != 201 {
        return if (400..500).contains(&created.status) {
            EnforcementOutcome::RefusedBeforeMutation {
                cause: EnforcementFailure::Status(created.status),
            }
        } else {
            EnforcementOutcome::MutationUncertain {
                cause: EnforcementFailure::Status(created.status),
                readme,
            }
        };
    }
    let id = created
        .body
        .get("id")
        .and_then(Value::as_u64)
        .filter(|id| *id > 0);
    let Some(id) = id else {
        return EnforcementOutcome::CreationAcknowledgedUnverified {
            ruleset_id: None,
            cause: EnforcementFailure::Readback,
            readme,
        };
    };
    let verified = budget
        .request(&key, Request::Readback { id }, false, control, transport)
        .map_err(|error| error.cause)
        .and_then(|observed| {
            verify_readback(&observed, id, &authority_repository_name(&key), &payload)
        });
    match verified {
        Ok(()) => EnforcementOutcome::Configured {
            ruleset_id: id,
            change: ConfigurationChange::Created,
            readme,
            execution: ExecutionUnverified,
        },
        Err(cause) => EnforcementOutcome::CreationAcknowledgedUnverified {
            ruleset_id: Some(id),
            cause,
            readme,
        },
    }
}

fn authority_repository_name(key: &RepositoryKey) -> String {
    format!("{}/{}", key.owner, key.name)
}

fn verify_readback(
    observed: &Observation,
    id: u64,
    repository: &str,
    payload: &Value,
) -> Result<(), EnforcementFailure> {
    status(observed, 200)?;
    let body = &observed.body;
    if body.get("id").and_then(Value::as_u64) != Some(id)
        || body.get("source_type").and_then(Value::as_str) != Some("Repository")
        || !body
            .get("source")
            .and_then(Value::as_str)
            .is_some_and(|source| source.eq_ignore_ascii_case(repository))
        || !payload.as_object().is_some_and(|fields| {
            fields
                .iter()
                .all(|(key, value)| body.get(key) == Some(value))
        })
        || body.as_object().is_none_or(|fields| {
            fields.keys().any(|key| {
                !matches!(
                    key.as_str(),
                    "id" | "node_id"
                        | "name"
                        | "target"
                        | "source_type"
                        | "source"
                        | "enforcement"
                        | "conditions"
                        | "bypass_actors"
                        | "rules"
                        | "created_at"
                        | "updated_at"
                        | "_links"
                        | "current_user_can_bypass"
                )
            })
        })
    {
        return Err(EnforcementFailure::Readback);
    }
    Ok(())
}

struct GhTransport {
    key: RepositoryKey,
}

fn command(key: &RepositoryKey, request: &Request) -> Command {
    let mut command = Command::new("gh");
    command.args(["api", "--hostname", "github.com", "--include", "--method"]);
    command.arg(if matches!(request, Request::Create { .. }) {
        "POST"
    } else {
        "GET"
    });
    command.arg(request.path(key));
    command.args([
        "--header",
        "Accept: application/vnd.github+json",
        "--header",
        "Accept-Encoding: identity",
        "--header",
        &format!("X-GitHub-Api-Version: {API_VERSION}"),
    ]);
    if matches!(request, Request::Create { .. }) {
        command.args(["--input", "-"]);
    }
    command
        .env("GH_HOST", "github.com")
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .env("GH_NO_EXTENSION_UPDATE_NOTIFIER", "1")
        .env("GH_PAGER", "")
        .env("PAGER", "")
        .env("GH_FORCE_TTY", "")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("NO_COLOR", "1")
        .env("CLICOLOR", "0")
        .env_remove("GH_DEBUG")
        .env_remove("DEBUG")
        .env_remove("GH_HTTP_UNIX_SOCKET");
    command
}

impl Transport for GhTransport {
    fn exchange(&mut self, dispatch: Dispatch) -> Result<Observation, TransportFailure> {
        if !self.key.owner.eq_ignore_ascii_case(&dispatch.key.owner)
            || !self.key.name.eq_ignore_ascii_case(&dispatch.key.name)
        {
            return Err(TransportFailure {
                cause: EnforcementFailure::Provenance,
                possible_dispatch: false,
            });
        }
        let command = command(&dispatch.key, &dispatch.request);
        exchange_process(command, dispatch)
    }
}

struct HttpResponse {
    status: u16,
    headers: String,
    body: Vec<u8>,
}

/// Incremental single-block decoder. No unbounded read_to_end, duplicate header
/// ambiguity, response URL dispatch, error-body logging or permissive JSON parser.
struct Decoder {
    headers: Vec<u8>,
    body: Vec<u8>,
    status: Option<u16>,
    length: Option<usize>,
}

impl Decoder {
    fn new() -> Self {
        Self {
            headers: Vec::new(),
            body: Vec::new(),
            status: None,
            length: None,
        }
    }

    fn feed(&mut self, bytes: &[u8]) -> Result<(), EnforcementFailure> {
        for &byte in bytes {
            if self.status.is_none() {
                if self.headers.len() >= HEADERS {
                    return Err(EnforcementFailure::Budget("response headers"));
                }
                self.headers.push(byte);
                if self.headers.ends_with(b"\r\n\r\n") || self.headers.ends_with(b"\n\n") {
                    let (status, length) = parse_headers(&self.headers)?;
                    self.status = Some(status);
                    self.length = length;
                }
            } else {
                if self.body.len() >= BODY {
                    return Err(EnforcementFailure::Budget("response body"));
                }
                self.body.push(byte);
            }
        }
        Ok(())
    }

    fn finish(self) -> Result<HttpResponse, EnforcementFailure> {
        if self.length.is_some_and(|length| length != self.body.len()) {
            return Err(EnforcementFailure::Http);
        }
        Ok(HttpResponse {
            status: self.status.ok_or(EnforcementFailure::Http)?,
            headers: String::from_utf8(self.headers).map_err(|_| EnforcementFailure::Http)?,
            body: self.body,
        })
    }
}

fn parse_headers(bytes: &[u8]) -> Result<(u16, Option<usize>), EnforcementFailure> {
    let text = std::str::from_utf8(bytes).map_err(|_| EnforcementFailure::Http)?;
    let mut lines = text.lines();
    let line = lines.next().ok_or(EnforcementFailure::Http)?;
    if line.chars().any(char::is_control) {
        return Err(EnforcementFailure::Http);
    }
    let mut fields = line.split_whitespace();
    if !matches!(
        fields.next(),
        Some("HTTP/1.0" | "HTTP/1.1" | "HTTP/2" | "HTTP/2.0")
    ) {
        return Err(EnforcementFailure::Http);
    }
    let status = fields
        .next()
        .filter(|text| text.len() == 3 && text.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|text| text.parse::<u16>().ok())
        .filter(|code| (200..600).contains(code))
        .ok_or(EnforcementFailure::Http)?;
    let mut length = None;
    let mut link_seen = false;
    for line in lines.filter(|line| !line.is_empty()) {
        let (key, value) = line.split_once(':').ok_or(EnforcementFailure::Http)?;
        if key.is_empty()
            || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || value.bytes().any(|b| b.is_ascii_control() && b != b'\t')
        {
            return Err(EnforcementFailure::Http);
        }
        if key.eq_ignore_ascii_case("content-length") {
            let value = value.trim();
            if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
                return Err(EnforcementFailure::Http);
            }
            let value = value
                .parse::<usize>()
                .map_err(|_| EnforcementFailure::Http)?;
            if length.replace(value).is_some() {
                return Err(EnforcementFailure::Http);
            }
            if value > BODY {
                return Err(EnforcementFailure::Budget("response body"));
            }
        }
        if key.eq_ignore_ascii_case("link") {
            if link_seen {
                return Err(EnforcementFailure::Http);
            }
            link_seen = true;
        }
        // gh presents a decoded stream; reject a declared compressed encoding
        // rather than interpret a Content-Length with ambiguous representation.
        if key.eq_ignore_ascii_case("content-encoding") && value.trim() != "identity" {
            return Err(EnforcementFailure::Http);
        }
    }
    Ok((status, length))
}

enum Capture {
    Http(HttpResponse),
    Discarded,
}

fn publish(problem: &AtomicU8, cause: &EnforcementFailure) {
    if matches!(cause, EnforcementFailure::Budget(_)) {
        problem.store(1, Ordering::Release);
    } else {
        let _ = problem.compare_exchange(0, 2, Ordering::AcqRel, Ordering::Acquire);
    }
}

fn capture(
    mut pipe: Box<dyn Read + Send>,
    stream: Stream,
    aggregate: Arc<AtomicUsize>,
    problem: Arc<AtomicU8>,
) -> io::Result<thread::JoinHandle<io::Result<Capture>>> {
    thread::Builder::new()
        .name("badge-enforcement-capture".into())
        .spawn(move || {
            let mut decoder = Decoder::new();
            let mut stderr = 0usize;
            let mut buffer = [0u8; 4096];
            let result = (|| {
                loop {
                    let count = match pipe.read(&mut buffer) {
                        Ok(0) => break,
                        Ok(count) => count,
                        Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                        Err(_) => return Err(EnforcementFailure::Transport),
                    };
                    if aggregate
                        .fetch_add(count, Ordering::AcqRel)
                        .saturating_add(count)
                        > AGGREGATE
                    {
                        return Err(EnforcementFailure::Budget("aggregate capture"));
                    }
                    match stream {
                        Stream::Stdout => decoder.feed(&buffer[..count])?,
                        Stream::Stderr => {
                            stderr += count;
                            if stderr > STDERR {
                                return Err(EnforcementFailure::Budget("stderr"));
                            }
                        }
                    }
                }
                match stream {
                    Stream::Stdout => decoder.finish().map(Capture::Http),
                    Stream::Stderr => Ok(Capture::Discarded),
                }
            })();
            result.map_err(|cause| {
                publish(&problem, &cause);
                io::Error::other("enforcement capture refused")
            })
        })
}

fn exchange_process(
    command: Command,
    mut dispatch: Dispatch,
) -> Result<Observation, TransportFailure> {
    let fail = |cause, possible_dispatch| TransportFailure {
        cause,
        possible_dispatch,
    };
    if let Some(owned) = &dispatch.ownership
        && !owned.matches(&dispatch)
    {
        owned.owner.cleanup_uncertain();
        return Err(fail(EnforcementFailure::Provenance, false));
    }
    let (owner, watch) = match dispatch.ownership.take() {
        Some(owned) => (Some(Arc::new(owned.owner)), Some(owned.watch)),
        None => (None, None),
    };
    if dispatch.cancellation_requested() || Instant::now() + CLEANUP >= dispatch.deadline {
        if let Some(owner) = &owner {
            owner.acknowledge_no_owner_started();
        }
        return Err(fail(EnforcementFailure::Cancelled, false));
    }
    if watch.as_ref().is_some_and(|watch| watch.stop_requested()) {
        if let Some(owner) = &owner {
            owner.acknowledge_no_owner_started();
        }
        return Err(fail(EnforcementFailure::Cleanup, false));
    }
    let possible_spawn = Arc::new(AtomicBool::new(false));
    let possible_owner = possible_spawn.clone();
    let abort = Arc::new(AtomicBool::new(false));
    let owner_abort = abort.clone();
    let problem = Arc::new(AtomicU8::new(0));
    let owner_problem = problem.clone();
    let interrupted = Arc::new(AtomicBool::new(false));
    let owner_interrupted = interrupted.clone();
    let aggregate = dispatch.captured.clone();
    let cancel = dispatch.cancelled.clone();
    let signal = dispatch.signal.clone();
    let worker_owner = owner.clone();
    let worker_watch = watch.clone();
    let deadline = dispatch.deadline;
    let input = match &dispatch.request {
        Request::Create { input } => Some(input.clone()),
        _ => None,
    };
    let (send, receive) = mpsc::sync_channel(1);
    thread::Builder::new()
        .name("badge-enforcement-owner".into())
        .spawn(move || {
            let stop = || {
                if owner_abort.load(Ordering::Acquire)
                    || worker_watch
                        .as_ref()
                        .is_some_and(|watch| watch.stop_requested())
                {
                    return Some(Failure::Cleanup);
                }
                if owner_problem.load(Ordering::Acquire) != 0 {
                    return Some(Failure::Limit);
                }
                if cancel.load(Ordering::Acquire)
                    || signal.as_ref().is_some_and(SignalRequest::is_requested)
                {
                    owner_interrupted.store(true, Ordering::Release);
                    return Some(Failure::Cancelled);
                }
                if Instant::now() + CLEANUP >= deadline {
                    owner_interrupted.store(true, Ordering::Release);
                    return Some(Failure::Timeout);
                }
                None
            };
            // Conservative boundary: from here spawning may have happened. Do not
            // infer no dispatch from a subsequent broken pipe or helper error.
            possible_owner.store(true, Ordering::Release);
            let output =
                |pipe, stream| capture(pipe, stream, aggregate.clone(), owner_problem.clone());
            let result = match input {
                Some(input) => badge_process::owned_with_input(command, input, stop, output),
                None => badge_process::owned(command, stop, output),
            };
            if let Some(owner) = &worker_owner {
                if matches!(&result, Err(Failure::Cleanup)) {
                    owner.cleanup_uncertain();
                } else {
                    // The actual owned-runner boundary, before publication, is
                    // the sole source of request-owner acknowledgement.
                    owner.acknowledge_runner_return();
                }
            }
            let _ = send.send(result);
        })
        .map_err(|_| {
            if let Some(owner) = &owner {
                // Thread creation failed; its closure could not start an owner.
                owner.acknowledge_no_owner_started();
            }
            fail(EnforcementFailure::HelperUnavailable, false)
        })?;
    let mut cancel_deadline = None;
    let completed = loop {
        if dispatch.cancellation_requested() && cancel_deadline.is_none() {
            let until = (Instant::now() + CLEANUP).min(deadline);
            cancel_deadline = Some(until);
            if let Some(watch) = &watch {
                watch.tighten_cutoff(until);
            }
        }
        let until = cancel_deadline.unwrap_or(deadline);
        if Instant::now() >= until {
            abort.store(true, Ordering::Release);
            if let Some(watch) = &watch {
                watch.cleanup_uncertain();
            }
            return Err(fail(
                EnforcementFailure::Cleanup,
                possible_spawn.load(Ordering::Acquire),
            ));
        }
        match receive.recv_timeout(
            Duration::from_millis(1).min(until.saturating_duration_since(Instant::now())),
        ) {
            Ok(result) => break result,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                abort.store(true, Ordering::Release);
                if let Some(watch) = &watch {
                    watch.cleanup_uncertain();
                }
                return Err(fail(
                    EnforcementFailure::Cleanup,
                    possible_spawn.load(Ordering::Acquire),
                ));
            }
            Err(mpsc::RecvTimeoutError::Timeout) => (),
        }
    };
    let possible = possible_spawn.load(Ordering::Acquire);
    if matches!(&completed, Err(Failure::Cleanup)) {
        return Err(fail(EnforcementFailure::Cleanup, possible));
    }
    if problem.load(Ordering::Acquire) == 1 {
        return Err(fail(EnforcementFailure::Budget("capture"), possible));
    }
    if interrupted.load(Ordering::Acquire) {
        let cause = if dispatch.cancellation_requested() {
            EnforcementFailure::Cancelled
        } else {
            EnforcementFailure::Budget("request lifetime")
        };
        return Err(fail(cause, possible));
    }
    if problem.load(Ordering::Acquire) != 0 {
        return Err(fail(EnforcementFailure::Http, possible));
    }
    let completed = completed.map_err(|error| {
        fail(
            match error {
                Failure::Unavailable => EnforcementFailure::Transport,
                Failure::Timeout => EnforcementFailure::Budget("request lifetime"),
                Failure::Cancelled => EnforcementFailure::Cancelled,
                Failure::Limit => EnforcementFailure::Budget("capture"),
                Failure::Cleanup => EnforcementFailure::Cleanup,
            },
            possible,
        )
    })?;
    let response = completed
        .outputs
        .into_iter()
        .find_map(|output| match output {
            Capture::Http(response) => Some(response),
            Capture::Discarded => None,
        })
        .ok_or_else(|| fail(EnforcementFailure::Http, possible))?;
    // gh exits nonzero for real HTTP errors. Retain their sanitized structured
    // status/body rather than lose refusal evidence as a generic process error.
    if !completed.status.success() && response.status < 400 {
        return Err(fail(EnforcementFailure::Transport, possible));
    }
    observed_response(dispatch, response)
}

fn observed_response(
    dispatch: Dispatch,
    response: HttpResponse,
) -> Result<Observation, TransportFailure> {
    let decoded = std::str::from_utf8(&response.body)
        .ok()
        .and_then(|body| decode_json_value(body).ok());
    let body = match decoded {
        Some(body) => body,
        // A complete 201 response acknowledges creation even when its body cannot
        // supply a trustworthy ID. Error statuses remain useful without admitting
        // malformed error-body data. Null cannot pass any evidence/ID check.
        None if response.status == 201 || response.status >= 400 => Value::Null,
        None => {
            return Err(TransportFailure {
                cause: EnforcementFailure::Json,
                possible_dispatch: true,
            });
        }
    };
    Ok(Observation {
        invocation: dispatch.invocation,
        sequence: dispatch.sequence,
        key: dispatch.key,
        request: dispatch.request,
        started: dispatch.started,
        finished: Instant::now(),
        cleanup_acknowledged: true,
        status: response.status,
        headers: response.headers,
        body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::badge_interrupt::InvocationInterruptOwner;
    use serde_json::json;
    use std::collections::VecDeque;

    fn installed_fixture(manual: bool) -> (tempfile::TempDir, Installed) {
        let parent = std::env::temp_dir().canonicalize().unwrap();
        let directory = tempfile::tempdir_in(parent).unwrap();
        let bytes = hydragen::layer_manifest::encode_metadata(
            &hydragen::Metadata {
                name: "runtime-fixture".into(),
                author: None,
                description: None,
            },
            hydragen::LayerManifestFormat::Yaml,
        )
        .unwrap();
        std::fs::write(directory.path().join("layer.yaml"), bytes).unwrap();
        if manual {
            std::fs::write(
                directory.path().join("README.rst"),
                "Human insertion pending",
            )
            .unwrap();
        }
        let release = workflow::ReleaseParameters::new("0.1.0", "0.1.0", &"1".repeat(40)).unwrap();
        let prepared = install::prepare_existing(
            directory.path(),
            install::Request {
                delivery: install::Delivery::StoredText {
                    reason: install::StoredTextReason::NonPublic,
                    release: &release,
                },
                require_check: install::RequireCheck::Omitted,
                manual: if manual {
                    install::ManualAuthority::ExplicitManualHandoff
                } else {
                    install::ManualAuthority::AutomaticOnly
                },
                placement_authority: hydragen::badges::placement::PlacementAuthority::AutomaticOnly,
                corroborated_repository_name: Some("repo"),
            },
        )
        .result
        .unwrap();
        let installed = install::execute_existing(prepared).unwrap();
        (directory, installed)
    }

    fn origin_fixture() -> GitHubOrigin {
        badge_repository::fixture_origin(b"https://github.com/team/repo.git\n").unwrap()
    }

    fn key() -> RepositoryKey {
        RepositoryKey {
            owner: "team".into(),
            name: "repo".into(),
        }
    }

    fn repo() -> Value {
        json!({"id":12,"name":"repo","full_name":"team/repo","owner":{"login":"team"},
            "default_branch":"release/Next","permissions":{"admin":true}})
    }

    fn app() -> Value {
        json!({"id":99,"slug":"github-actions","owner":{"login":"github"}})
    }

    fn payload() -> Value {
        json!({
            "name":"Hydragen badge","target":"branch","enforcement":"active",
            "conditions":{"ref_name":{"include":["~DEFAULT_BRANCH"],"exclude":[]}},
            "bypass_actors":[],
            "rules":[{"type":"required_status_checks","parameters":{
                "strict_required_status_checks_policy":false,"do_not_enforce_on_create":true,
                "required_status_checks":[{"context":workflow::REQUIRED_CONTEXT,"integration_id":99}]
            }}]
        })
    }

    fn rule() -> Value {
        let mut body = payload();
        body["id"] = json!(44);
        body["source_type"] = json!("Repository");
        body["source"] = json!("team/repo");
        body
    }

    fn classic_request() -> Request {
        Request::Classic {
            branch: "release/Next".into(),
        }
    }

    fn branch_request() -> Request {
        Request::Branch {
            branch: "release/Next".into(),
        }
    }

    fn create_request() -> Request {
        Request::Create {
            input: serde_json::to_vec(&payload()).unwrap(),
        }
    }

    enum Reply {
        Http(Vec<u8>),
        Failure(EnforcementFailure, bool),
    }

    fn http(code: u16, body: Value) -> Reply {
        raw_http(code, "", &body.to_string())
    }

    fn raw_http(code: u16, headers: &str, body: &str) -> Reply {
        Reply::Http(format!("HTTP/2 {code}\r\n{headers}\r\n{body}").into_bytes())
    }

    struct Fixture {
        steps: VecDeque<(Request, Reply)>,
        seen: Vec<Request>,
        corrupt_observation: bool,
    }

    impl Fixture {
        fn empty_policy() -> Self {
            Self {
                steps: [
                    (Request::Repository, http(200, repo())),
                    (Request::App, http(200, app())),
                    (Request::Rulesets { page: 1 }, http(200, json!([]))),
                    (classic_request(), http(404, json!({"message":"Not Found"}))),
                    (
                        branch_request(),
                        http(200, json!({"name":"release/Next","protected":false})),
                    ),
                    (Request::Repository, http(200, repo())),
                    (create_request(), http(201, json!({"id":44}))),
                    (Request::Readback { id: 44 }, http(200, rule())),
                ]
                .into(),
                seen: Vec::new(),
                corrupt_observation: false,
            }
        }

        fn replace(&mut self, request: &Request, reply: Reply) {
            self.steps
                .iter_mut()
                .find(|(kind, _)| kind == request)
                .unwrap()
                .1 = reply;
        }

        fn posts(&self) -> usize {
            self.seen
                .iter()
                .filter(|request| matches!(request, Request::Create { .. }))
                .count()
        }

        fn execute(&mut self) -> EnforcementOutcome {
            run(key(), &Control::new(), self, readme_unverified(), || {
                Ok(readme_unverified())
            })
        }
    }

    impl Transport for Fixture {
        fn exchange(&mut self, dispatch: Dispatch) -> Result<Observation, TransportFailure> {
            let (expected, reply) = self.steps.pop_front().expect("unexpected extra request");
            assert_eq!(dispatch.request, expected);
            self.seen.push(dispatch.request.clone());
            match reply {
                Reply::Failure(cause, possible_dispatch) => Err(TransportFailure {
                    cause,
                    possible_dispatch,
                }),
                Reply::Http(raw) => {
                    dispatch.captured.fetch_add(raw.len(), Ordering::AcqRel);
                    let mut decoder = Decoder::new();
                    // Actual incremental HTTP and duplicate-safe JSON decoding,
                    // not prevalidated JSON observation injection.
                    for chunk in raw.chunks(3) {
                        decoder.feed(chunk).map_err(|cause| TransportFailure {
                            cause,
                            possible_dispatch: true,
                        })?;
                    }
                    let response = decoder.finish().map_err(|cause| TransportFailure {
                        cause,
                        possible_dispatch: true,
                    })?;
                    let mut observed = observed_response(dispatch, response)?;
                    if self.corrupt_observation {
                        observed.invocation += 1;
                    }
                    Ok(observed)
                }
            }
        }
    }

    fn readme_unverified() -> ReadmeVerification {
        ReadmeVerification::Unverified {
            reason: install::VerificationReason::Missing,
        }
    }

    #[test]
    fn disclosed_target_requires_the_exact_original_root_without_io_or_redirection() {
        let target = DisclosedEnforcementTarget::new(
            PathBuf::from("/original"),
            "team".into(),
            "repo".into(),
        );
        assert!(target.bind_root(Path::new("/original")).is_ok());
        assert!(matches!(
            target.bind_root(Path::new("/another")),
            Err(EnforcementEntryFailure::RootChanged { expected, observed })
                if expected == Path::new("/original") && observed == Path::new("/another")
        ));
        // Even a plausibly equivalent spelling is not a fresh readiness proof.
        assert!(target.bind_root(Path::new("/parent/../original")).is_err());
    }

    #[test]
    fn omitted_phase_intent_proves_zero_work_without_claiming_even_a_cancelled_control() {
        let owner = InvocationInterruptOwner::fixture();
        let mut phase = owner.begin_enforcement().unwrap();
        let control = Control::new();
        control.cancel();
        owner.fixture_request_signal();
        let target = DisclosedEnforcementTarget::new(
            PathBuf::from("/not-read"),
            "unused".into(),
            "unused".into(),
        );
        let report = ensure_in_phase_with(
            enforcement::Intent::Omitted,
            || panic!("omission must not invoke local supplier"),
            &target,
            |_, _| panic!("omission must not inspect origin"),
            &mut phase,
            &control,
            |_, _, _, _| panic!("omission must not start API runtime"),
        );
        assert!(matches!(
            report.outcome,
            Ok(EnforcementOutcome::Uninspected)
        ));
        assert!(control.enrolled().is_none());
        assert_eq!(
            phase.finish_after_stop(report.stopped),
            InterruptDisposition::Cancelled
        );
        assert!(owner.signal_requested());
    }

    #[test]
    fn phase_local_failure_starts_no_origin_or_api_and_retains_clean_zero_request_stop() {
        let owner = InvocationInterruptOwner::fixture();
        let mut phase = owner.begin_enforcement().unwrap();
        let control = Control::new();
        let target = DisclosedEnforcementTarget::new(
            PathBuf::from("/not-read"),
            "team".into(),
            "repo".into(),
        );
        let report = ensure_in_phase_with(
            enforcement::Intent::Require,
            || Err(LocalSetupFailure::NotCompleted),
            &target,
            |_, _| panic!("failed local setup must not inspect origin"),
            &mut phase,
            &control,
            |_, _, _, _| panic!("failed local setup must not start API runtime"),
        );
        assert!(matches!(
            report.outcome,
            Ok(EnforcementOutcome::PendingLocal {
                cause: LocalSetupFailure::NotCompleted,
            })
        ));
        assert_eq!(
            phase.finish_after_stop(report.stopped),
            InterruptDisposition::Ready
        );
    }

    #[test]
    fn changed_readiness_root_refuses_before_origin_or_any_api_request() {
        let (directory, installed) = installed_fixture(false);
        let owner = InvocationInterruptOwner::fixture();
        let mut phase = owner.begin_enforcement().unwrap();
        let target = DisclosedEnforcementTarget::new(
            directory.path().join("another-root"),
            "team".into(),
            "repo".into(),
        );
        let report = ensure_in_phase_with(
            enforcement::Intent::Require,
            || Ok(&installed),
            &target,
            |_, _| panic!("root mismatch must precede origin supplier"),
            &mut phase,
            &Control::new(),
            |_, _, _, _| panic!("root mismatch must precede all API requests"),
        );
        assert!(matches!(
            report.outcome,
            Err(EnforcementEntryFailure::RootChanged { .. })
        ));
        assert_eq!(
            phase.finish_after_stop(report.stopped),
            InterruptDisposition::Ready
        );
    }

    #[test]
    fn changed_disclosed_repository_refuses_before_app_metadata_and_other_api_requests() {
        let (directory, installed) = installed_fixture(false);
        let owner = InvocationInterruptOwner::fixture();
        let mut phase = owner.begin_enforcement().unwrap();
        let target = DisclosedEnforcementTarget::new(
            directory.path().to_owned(),
            "team".into(),
            "repo".into(),
        );
        let report = ensure_in_phase_with(
            enforcement::Intent::Require,
            || Ok(&installed),
            &target,
            |root, reader| {
                assert_eq!(root, directory.path());
                assert!(
                    reader
                        .register_lookup(&crate::badge_provider::Cancellation::new())
                        .is_err()
                );
                Ok(
                    badge_repository::fixture_origin(b"https://github.com/team/another.git\n")
                        .unwrap(),
                )
            },
            &mut phase,
            &Control::new(),
            |_, _, _, _| panic!("changed target must precede Repository AND App requests"),
        );
        assert!(matches!(
            report.outcome,
            Err(EnforcementEntryFailure::TargetChanged { observed_repository, .. })
                if observed_repository == "another"
        ));
        assert_eq!(
            phase.finish_after_stop(report.stopped),
            InterruptDisposition::Ready
        );
    }

    #[test]
    fn phase_uses_matched_case_identity_and_allows_explicit_manual_unverified_readiness() {
        for manual in [false, true] {
            let (directory, installed) = installed_fixture(manual);
            let owner = InvocationInterruptOwner::fixture();
            let mut phase = owner.begin_enforcement().unwrap();
            let target = DisclosedEnforcementTarget::new(
                directory.path().to_owned(),
                "TEAM".into(),
                "RePo".into(),
            );
            let mut fixture = AcknowledgingFixture {
                inner: Fixture::empty_policy(),
                uncertain_create: false,
            };
            let report = ensure_in_phase_with(
                enforcement::Intent::Require,
                || Ok(&installed),
                &target,
                |root, _| {
                    assert_eq!(root, directory.path());
                    Ok(origin_fixture())
                },
                &mut phase,
                &Control::new(),
                |key, control, readme, actual| {
                    assert!(std::ptr::eq(actual, &installed));
                    assert_eq!(
                        matches!(readme, ReadmeVerification::Unverified { .. }),
                        manual
                    );
                    run(key, control, &mut fixture, readme, || {
                        install::check_managed_readiness(actual)
                            .map(|ready| ready.readme_verification().clone())
                            .map_err(|_| EnforcementFailure::LocalChanged)
                    })
                },
            );
            assert!(matches!(
                report.outcome,
                Ok(EnforcementOutcome::Configured { .. })
            ));
            assert_eq!(fixture.inner.posts(), 1);
            assert_eq!(
                phase.finish_after_stop(report.stopped),
                InterruptDisposition::Ready
            );
        }
    }

    #[test]
    fn unacknowledged_origin_lane_never_admits_the_api_runtime() {
        let (directory, installed) = installed_fixture(false);
        let owner = InvocationInterruptOwner::fixture();
        let mut phase = owner.begin_enforcement().unwrap();
        let target = DisclosedEnforcementTarget::new(
            directory.path().to_owned(),
            "team".into(),
            "repo".into(),
        );
        let report = ensure_in_phase_with(
            enforcement::Intent::Require,
            || Ok(&installed),
            &target,
            |_, reader| {
                let _unacknowledged = reader
                    .register_origin(Instant::now() + Duration::from_secs(1))
                    .unwrap();
                Ok(origin_fixture())
            },
            &mut phase,
            &Control::new(),
            |_, _, _, _| panic!("incomplete origin stop cannot start even app metadata"),
        );
        assert!(matches!(
            report.outcome,
            Err(EnforcementEntryFailure::OriginStop(
                InterruptDisposition::Uncertain
            ))
        ));
        assert_eq!(
            phase.finish_after_stop(report.stopped),
            InterruptDisposition::Uncertain
        );
        assert!(matches!(
            owner.begin_enforcement(),
            Err(InterruptSetupFailure::Poisoned)
        ));
    }

    #[test]
    fn os_latch_and_local_cancel_independently_stop_enrolled_admission_without_latch_writes() {
        for os in [false, true] {
            let (directory, installed) = installed_fixture(false);
            let owner = InvocationInterruptOwner::fixture();
            let mut phase = owner.begin_enforcement().unwrap();
            let target = DisclosedEnforcementTarget::new(
                directory.path().to_owned(),
                "team".into(),
                "repo".into(),
            );
            let control = Control::new();
            let mut fixture = AcknowledgingFixture {
                inner: Fixture::empty_policy(),
                uncertain_create: false,
            };
            let report = ensure_in_phase_with(
                enforcement::Intent::Require,
                || Ok(&installed),
                &target,
                |_, _| Ok(origin_fixture()),
                &mut phase,
                &control,
                |key, control, readme, _| {
                    if os {
                        owner.fixture_request_signal();
                    } else {
                        control.cancel();
                    }
                    run(key, control, &mut fixture, readme, || {
                        Ok(readme_unverified())
                    })
                },
            );
            assert!(matches!(
                report.outcome,
                Ok(EnforcementOutcome::RefusedBeforeMutation {
                    cause: EnforcementFailure::Cancelled,
                })
            ));
            assert!(fixture.inner.seen.is_empty());
            assert_eq!(owner.signal_requested(), os);
            assert_eq!(
                phase.finish_after_stop(report.stopped),
                if os {
                    InterruptDisposition::Cancelled
                } else {
                    InterruptDisposition::Ready
                },
            );
        }
    }

    #[test]
    fn enrolled_control_and_request_observe_the_same_read_only_os_token_without_local_latch_writes()
    {
        let owner = InvocationInterruptOwner::fixture();
        let mut phase = owner.begin_enforcement().unwrap();
        let control = Control::new();
        let work = phase.enroll_runtime(&control).unwrap();
        let mut dispatch = Dispatch {
            invocation: 1,
            sequence: 1,
            key: key(),
            request: Request::Repository,
            started: Instant::now(),
            deadline: Instant::now() + REQUEST_TIME,
            captured: Arc::new(AtomicUsize::new(0)),
            cancelled: control.cancelled.clone(),
            signal: work.signal_token(),
            ownership: None,
        };
        assert!(!dispatch.cancellation_requested());
        assert!(control.check().is_ok());
        owner.fixture_request_signal();
        assert!(dispatch.cancellation_requested());
        assert_eq!(control.check(), Err(EnforcementFailure::Cancelled));
        assert!(!dispatch.cancelled.load(Ordering::Acquire));
        // Even a missing per-dispatch token cannot evade registry cancellation.
        dispatch.signal = None;
        assert!(!dispatch.cancellation_requested());
        assert!(matches!(
            work.register(&dispatch),
            Err(EnforcementFailure::Cancelled)
        ));
        work.close_dispatch();
        let runtime = work.stop_observation();
        assert_eq!(runtime.state(), EnforcementRuntimeStopState::Acknowledged);
        let stop = phase.stop_observation(Some(&runtime));
        assert_eq!(
            phase.finish_after_stop(stop),
            InterruptDisposition::Cancelled
        );
    }

    #[test]
    fn disclosed_target_uses_github_case_identity_but_never_retargets_another_repository() {
        let target = DisclosedEnforcementTarget::new(
            PathBuf::from("/original"),
            "TEAM".into(),
            "RePo".into(),
        );
        let matching =
            badge_repository::fixture_origin(b"https://github.com/team/repo.git\n").unwrap();
        assert!(target.bind_origin(&matching).is_ok());
        for (url, expected_owner, expected_repository) in [
            (
                b"https://github.com/other/repo.git\n".as_slice(),
                "other",
                "repo",
            ),
            (
                b"https://github.com/team/other.git\n".as_slice(),
                "team",
                "other",
            ),
        ] {
            let origin = badge_repository::fixture_origin(url).unwrap();
            assert!(matches!(
                target.bind_origin(&origin),
                Err(EnforcementEntryFailure::TargetChanged {
                    expected_owner: owner,
                    expected_repository: repository,
                    observed_owner,
                    observed_repository,
                }) if owner == "TEAM" && repository == "RePo"
                    && observed_owner == expected_owner
                    && observed_repository == expected_repository
            ));
        }
        assert_eq!(target.owner, "TEAM");
        assert_eq!(target.repository, "RePo");
    }

    // Pure protocol actor. Its acknowledgement is explicitly scripted at a fake
    // owner boundary; this is not native/helper cleanup evidence.
    struct AcknowledgingFixture {
        inner: Fixture,
        uncertain_create: bool,
    }

    impl Transport for AcknowledgingFixture {
        fn exchange(&mut self, mut dispatch: Dispatch) -> Result<Observation, TransportFailure> {
            let owned = dispatch.ownership.take().expect("fixture must be enrolled");
            if self.uncertain_create && matches!(&dispatch.request, Request::Create { .. }) {
                owned.owner.cleanup_uncertain();
            } else {
                owned.owner.acknowledge_runner_return();
            }
            self.inner.exchange(dispatch)
        }
    }

    #[test]
    fn semantic_response_cannot_acknowledge_an_enrolled_request_owner() {
        let control = Control::new();
        let work = EnforcementRuntimeEnrollment::fixture_for_control(&control);
        work.open_dispatch(&key()).unwrap();
        let mut fixture = Fixture::empty_policy();
        assert_eq!(
            refused(run(
                key(),
                &control,
                &mut fixture,
                readme_unverified(),
                || { Ok(readme_unverified()) }
            )),
            EnforcementFailure::Cleanup,
        );
        assert_eq!(fixture.seen, [Request::Repository]);
        assert_eq!(fixture.posts(), 0);
        work.close_dispatch();
        assert_eq!(
            work.stop_observation().state(),
            EnforcementRuntimeStopState::Uncertain
        );
    }

    #[test]
    fn configured_outcome_and_acknowledged_stop_are_separate_fixture_observations() {
        let control = Control::new();
        let work = EnforcementRuntimeEnrollment::fixture_for_control(&control);
        work.open_dispatch(&key()).unwrap();
        let mut fixture = AcknowledgingFixture {
            inner: Fixture::empty_policy(),
            uncertain_create: false,
        };
        let outcome = run(key(), &control, &mut fixture, readme_unverified(), || {
            Ok(readme_unverified())
        });
        assert!(matches!(outcome, EnforcementOutcome::Configured { .. }));
        assert_eq!(fixture.inner.posts(), 1);
        work.close_dispatch();
        assert_eq!(
            work.stop_observation().state(),
            EnforcementRuntimeStopState::Acknowledged
        );
        assert!(matches!(
            control.check(),
            Err(EnforcementFailure::Provenance)
        ));
    }

    #[test]
    fn enrolled_protocol_admits_canonical_followups_without_changing_request_provenance() {
        struct CaseFixture {
            inner: Fixture,
            keys: Vec<RepositoryKey>,
        }
        impl Transport for CaseFixture {
            fn exchange(
                &mut self,
                mut dispatch: Dispatch,
            ) -> Result<Observation, TransportFailure> {
                self.keys.push(dispatch.key.clone());
                let owned = dispatch.ownership.take().expect("must be enrolled");
                assert!(owned.matches(&dispatch));
                owned.owner.acknowledge_runner_return();
                self.inner.exchange(dispatch)
            }
        }
        let original = RepositoryKey {
            owner: "TEAM".into(),
            name: "Repo".into(),
        };
        let control = Control::new();
        let work = EnforcementRuntimeEnrollment::fixture_for_control(&control);
        work.open_dispatch(&original).unwrap();
        let mut fixture = CaseFixture {
            inner: Fixture::empty_policy(),
            keys: Vec::new(),
        };
        assert!(matches!(
            run(
                original.clone(),
                &control,
                &mut fixture,
                readme_unverified(),
                || { Ok(readme_unverified()) }
            ),
            EnforcementOutcome::Configured { .. }
        ));
        assert_eq!(fixture.keys[0], original);
        assert_eq!(fixture.keys[1], key()); // canonical spelling on the App request
        assert_eq!(fixture.inner.seen[1], Request::App);
        assert_eq!(fixture.inner.posts(), 1);
        work.close_dispatch();
        assert_eq!(
            work.stop_observation().state(),
            EnforcementRuntimeStopState::Acknowledged
        );
    }

    #[test]
    fn cancellation_after_possible_post_stays_mutation_uncertain_even_when_owner_stopped() {
        let control = Control::new();
        let work = EnforcementRuntimeEnrollment::fixture_for_control(&control);
        work.open_dispatch(&key()).unwrap();
        let mut fixture = AcknowledgingFixture {
            inner: Fixture::empty_policy(),
            uncertain_create: false,
        };
        fixture.inner.replace(
            &create_request(),
            Reply::Failure(EnforcementFailure::Cancelled, true),
        );
        assert!(matches!(
            run(key(), &control, &mut fixture, readme_unverified(), || {
                Ok(readme_unverified())
            }),
            EnforcementOutcome::MutationUncertain {
                cause: EnforcementFailure::Cancelled,
                ..
            }
        ));
        assert_eq!(fixture.inner.posts(), 1);
        assert_eq!(fixture.inner.seen.last(), Some(&create_request()));
        work.close_dispatch();
        assert_eq!(
            work.stop_observation().state(),
            EnforcementRuntimeStopState::Acknowledged
        );
    }

    #[test]
    fn uncertain_post_cleanup_never_claims_a_clean_phase_or_blindly_retries() {
        let control = Control::new();
        let work = EnforcementRuntimeEnrollment::fixture_for_control(&control);
        work.open_dispatch(&key()).unwrap();
        let mut fixture = AcknowledgingFixture {
            inner: Fixture::empty_policy(),
            uncertain_create: true,
        };
        fixture.inner.replace(
            &create_request(),
            Reply::Failure(EnforcementFailure::Cleanup, true),
        );
        assert!(matches!(
            run(key(), &control, &mut fixture, readme_unverified(), || {
                Ok(readme_unverified())
            }),
            EnforcementOutcome::MutationUncertain {
                cause: EnforcementFailure::Cleanup,
                ..
            }
        ));
        assert_eq!(fixture.inner.posts(), 1);
        work.close_dispatch();
        assert_eq!(
            work.stop_observation().state(),
            EnforcementRuntimeStopState::Uncertain
        );
    }

    fn refused(outcome: EnforcementOutcome) -> EnforcementFailure {
        match outcome {
            EnforcementOutcome::RefusedBeforeMutation { cause } => cause,
            other => panic!("expected refusal, got {other:?}"),
        }
    }

    #[test]
    fn omitted_intent_never_evaluates_either_supplier_even_when_cancelled() {
        let control = Control::new();
        control.cancel();
        assert!(matches!(
            ensure(
                enforcement::Intent::Omitted,
                || panic!("local supplier must remain lazy"),
                || panic!("origin supplier must remain lazy"),
                &control
            ),
            EnforcementOutcome::Uninspected
        ));
    }

    #[test]
    fn failed_local_supplier_never_evaluates_origin() {
        assert!(matches!(
            ensure(
                enforcement::Intent::Require,
                || Err(LocalSetupFailure::NotCompleted),
                || panic!("origin must not be inspected"),
                &Control::new()
            ),
            EnforcementOutcome::PendingLocal { .. }
        ));
    }

    #[test]
    fn complete_empty_inventory_creates_once_then_immediately_reads_back() {
        let mut fixture = Fixture::empty_policy();
        assert!(matches!(
            fixture.execute(),
            EnforcementOutcome::Configured {
                ruleset_id: 44,
                change: ConfigurationChange::Created,
                readme: ReadmeVerification::Unverified { .. },
                execution: ExecutionUnverified,
            }
        ));
        assert_eq!(fixture.posts(), 1);
        assert_eq!(
            fixture.seen[fixture.seen.len() - 2..],
            [create_request(), Request::Readback { id: 44 }]
        );
        assert!(fixture.steps.is_empty());
    }

    #[test]
    fn satisfied_ruleset_reuses_configuration_without_post_or_final_mutation_checks() {
        let mut fixture = Fixture::empty_policy();
        fixture.replace(&Request::Rulesets { page: 1 }, http(200, json!([rule()])));
        fixture
            .steps
            .insert(3, (Request::Detail { id: 44 }, http(200, rule())));
        assert!(matches!(
            fixture.execute(),
            EnforcementOutcome::Configured {
                change: ConfigurationChange::AlreadyConfigured,
                execution: ExecutionUnverified,
                ..
            }
        ));
        assert_eq!(fixture.posts(), 0);
        assert_eq!(fixture.seen.len(), 6);
    }

    #[test]
    fn later_explicit_invocation_inspects_first_after_uncertain_creation() {
        let mut first = Fixture::empty_policy();
        first.replace(
            &create_request(),
            Reply::Failure(EnforcementFailure::Transport, true),
        );
        assert!(matches!(
            first.execute(),
            EnforcementOutcome::MutationUncertain { .. }
        ));
        assert_eq!(first.posts(), 1);
        let mut later = Fixture::empty_policy();
        later.replace(&Request::Rulesets { page: 1 }, http(200, json!([rule()])));
        later
            .steps
            .insert(3, (Request::Detail { id: 44 }, http(200, rule())));
        assert!(matches!(
            later.execute(),
            EnforcementOutcome::Configured {
                change: ConfigurationChange::AlreadyConfigured,
                ..
            }
        ));
        assert_eq!(later.seen[0], Request::Repository);
        assert_eq!(later.posts(), 0);
    }

    #[test]
    fn independent_app_metadata_failure_stops_before_policy_and_mutation() {
        for body in [
            json!({"id":99}),
            json!({"id":99,"slug":"other","owner":{"login":"github"}}),
        ] {
            let mut fixture = Fixture::empty_policy();
            fixture.replace(&Request::App, http(200, body));
            assert!(matches!(
                refused(fixture.execute()),
                EnforcementFailure::Evidence(_)
            ));
            assert_eq!(fixture.seen.len(), 2);
        }
    }

    #[test]
    fn matching_positive_repository_authority_is_required() {
        for (field, value) in [
            ("id", json!(0)),
            ("full_name", json!("team/other")),
            ("default_branch", json!("")),
            ("permissions", json!({"admin":false})),
        ] {
            let mut body = repo();
            body[field] = value;
            let mut fixture = Fixture::empty_policy();
            fixture.replace(&Request::Repository, http(200, body));
            assert_eq!(refused(fixture.execute()), EnforcementFailure::Repository);
            assert_eq!(fixture.seen.len(), 1);
        }
    }

    #[test]
    fn canonical_case_from_matching_repository_is_used_for_pure_scope() {
        let mut fixture = Fixture::empty_policy();
        let mut body = repo();
        body["owner"]["login"] = json!("Team");
        body["name"] = json!("Repo");
        body["full_name"] = json!("Team/Repo");
        fixture.steps[0].1 = http(200, body.clone());
        fixture.steps[5].1 = http(200, body);
        assert!(matches!(
            fixture.execute(),
            EnforcementOutcome::Configured { .. }
        ));
    }

    #[test]
    fn final_repository_recheck_refuses_changed_id_default_name_or_admin() {
        for (field, value) in [
            ("id", json!(13)),
            ("default_branch", json!("other")),
            ("name", json!("other")),
            ("permissions", json!({"admin":false})),
        ] {
            let mut fixture = Fixture::empty_policy();
            let mut body = repo();
            body[field] = value;
            fixture.steps[5].1 = http(200, body);
            assert!(matches!(
                refused(fixture.execute()),
                EnforcementFailure::Repository
            ));
            assert_eq!(fixture.posts(), 0);
        }
    }

    #[test]
    fn fresh_local_failure_after_final_repository_read_never_posts() {
        let mut fixture = Fixture::empty_policy();
        let outcome = run(
            key(),
            &Control::new(),
            &mut fixture,
            readme_unverified(),
            || Err(EnforcementFailure::LocalChanged),
        );
        assert_eq!(refused(outcome), EnforcementFailure::LocalChanged);
        assert_eq!(fixture.seen.last(), Some(&Request::Repository));
        assert_eq!(fixture.posts(), 0);
    }

    #[test]
    fn cancellation_during_final_local_check_prevents_post() {
        let control = Control::new();
        let mut fixture = Fixture::empty_policy();
        let outcome = run(key(), &control, &mut fixture, readme_unverified(), || {
            control.cancel();
            Ok(readme_unverified())
        });
        assert_eq!(refused(outcome), EnforcementFailure::Cancelled);
        assert_eq!(fixture.posts(), 0);
    }

    #[test]
    fn response_urls_are_opaque_data_and_never_request_destinations() {
        let mut body = rule();
        body["_links"] = json!({"self":{"href":"https://evil.invalid/admin"}});
        let mut fixture = Fixture::empty_policy();
        fixture.replace(&Request::Readback { id: 44 }, http(200, body));
        assert!(matches!(
            fixture.execute(),
            EnforcementOutcome::Configured {
                change: ConfigurationChange::Created,
                ..
            }
        ));
        assert_eq!(fixture.seen.len(), 8);
        for request in &fixture.seen {
            assert!(!request.path(&key()).contains("evil.invalid"));
        }
    }

    #[test]
    fn concealed_classic_404_needs_exact_fresh_unprotected_branch() {
        for body in [
            json!({"name":"release/Next","protected":true}),
            json!({"name":"other","protected":false}),
            json!({"name":"release/Next"}),
            Value::Null,
        ] {
            let mut fixture = Fixture::empty_policy();
            fixture.replace(&branch_request(), http(200, body));
            assert_eq!(
                refused(fixture.execute()),
                EnforcementFailure::ClassicIncomplete
            );
            assert_eq!(fixture.posts(), 0);
        }
        for code in [403, 404, 500] {
            let mut fixture = Fixture::empty_policy();
            fixture.replace(
                &branch_request(),
                http(code, json!({"message":"Not Found"})),
            );
            assert_eq!(
                refused(fixture.execute()),
                EnforcementFailure::ClassicIncomplete
            );
        }
    }

    #[test]
    fn classic_200_explicit_no_checks_needs_no_absence_corroboration() {
        let mut fixture = Fixture::empty_policy();
        fixture.replace(
            &classic_request(),
            http(200, json!({"required_status_checks":null})),
        );
        fixture.steps.remove(4);
        assert!(matches!(
            fixture.execute(),
            EnforcementOutcome::Configured { .. }
        ));
        assert!(
            !fixture
                .seen
                .iter()
                .any(|request| matches!(request, Request::Branch { .. }))
        );
    }

    #[test]
    fn classic_conflicting_binding_blocks_even_with_satisfied_ruleset() {
        let mut fixture = Fixture::empty_policy();
        fixture.replace(&Request::Rulesets { page: 1 }, http(200, json!([rule()])));
        fixture
            .steps
            .insert(3, (Request::Detail { id: 44 }, http(200, rule())));
        fixture.replace(
            &classic_request(),
            http(
                200,
                json!({"required_status_checks":{
            "strict":false,"contexts":[workflow::REQUIRED_CONTEXT],
            "checks":[{"context":workflow::REQUIRED_CONTEXT,"app_id":98}]}}),
            ),
        );
        assert!(matches!(
            refused(fixture.execute()),
            EnforcementFailure::Evidence(enforcement::Error::Conflict(_))
        ));
        assert_eq!(fixture.posts(), 0);
    }

    #[test]
    fn inherited_rules_use_fixed_repository_detail_endpoint_and_require_bypass_evidence() {
        let mut inherited = rule();
        inherited["source_type"] = json!("Organization");
        inherited["source"] = json!("team");
        inherited["name"] = json!("Organisation required check");
        inherited["conditions"]["repository_name"] = json!({"include":["repo"],"exclude":[]});
        inherited.as_object_mut().unwrap().remove("bypass_actors");
        let mut fixture = Fixture::empty_policy();
        fixture.replace(
            &Request::Rulesets { page: 1 },
            http(200, json!([inherited.clone()])),
        );
        fixture
            .steps
            .insert(3, (Request::Detail { id: 44 }, http(200, inherited)));
        assert!(matches!(
            refused(fixture.execute()),
            EnforcementFailure::Evidence(enforcement::Error::Malformed("bypass_actors"))
        ));
        assert_eq!(fixture.posts(), 0);
        assert_eq!(
            Request::Detail { id: 44 }.path(&key()),
            "repos/team/repo/rulesets/44?includes_parents=true"
        );
    }

    #[test]
    fn missing_creation_exemption_is_not_a_default() {
        let mut missing = rule();
        missing["rules"][0]["parameters"]
            .as_object_mut()
            .unwrap()
            .remove("do_not_enforce_on_create");
        let mut fixture = Fixture::empty_policy();
        fixture.replace(
            &Request::Rulesets { page: 1 },
            http(200, json!([missing.clone()])),
        );
        fixture
            .steps
            .insert(3, (Request::Detail { id: 44 }, http(200, missing)));
        assert!(matches!(
            refused(fixture.execute()),
            EnforcementFailure::Evidence(_)
        ));
        assert_eq!(fixture.posts(), 0);
    }

    #[test]
    fn same_name_disabled_or_altered_policy_is_not_overwritten() {
        for field in ["enforcement", "bypass_actors"] {
            let mut altered = rule();
            altered[field] = if field == "enforcement" {
                json!("disabled")
            } else {
                json!([{"actor_type":"RepositoryRole","actor_id":5,"bypass_mode":"always"}])
            };
            let mut fixture = Fixture::empty_policy();
            fixture.replace(
                &Request::Rulesets { page: 1 },
                http(200, json!([altered.clone()])),
            );
            fixture
                .steps
                .insert(3, (Request::Detail { id: 44 }, http(200, altered)));
            assert!(matches!(
                refused(fixture.execute()),
                EnforcementFailure::Evidence(_)
            ));
            assert_eq!(fixture.posts(), 0);
        }
    }

    #[test]
    fn policy_http_refusal_never_becomes_empty_inventory() {
        for code in [401, 403, 404, 429, 500] {
            let mut fixture = Fixture::empty_policy();
            fixture.replace(
                &Request::Rulesets { page: 1 },
                http(code, json!({"message":"Not Found"})),
            );
            assert_eq!(refused(fixture.execute()), EnforcementFailure::Status(code));
            assert_eq!(fixture.posts(), 0);
        }
    }

    #[test]
    fn unsupported_inherited_source_remains_a_refusal_not_absence() {
        let mut enterprise = rule();
        enterprise["source_type"] = json!("Enterprise");
        enterprise["source"] = json!("enterprise");
        enterprise["enforcement"] = json!("disabled");
        enterprise["name"] = json!("other");
        let mut fixture = Fixture::empty_policy();
        fixture.replace(
            &Request::Rulesets { page: 1 },
            http(200, json!([enterprise])),
        );
        assert!(matches!(
            refused(fixture.execute()),
            EnforcementFailure::Evidence(enforcement::Error::ScopeMismatch)
        ));
        assert_eq!(fixture.posts(), 0);
    }

    #[test]
    fn corroborated_classic_404_does_not_rewrite_unrecognised_body_for_pure_core() {
        let mut fixture = Fixture::empty_policy();
        fixture.replace(
            &classic_request(),
            http(404, json!({"message":"some other not-found shape"})),
        );
        assert!(matches!(
            refused(fixture.execute()),
            EnforcementFailure::Evidence(enforcement::Error::Malformed(_))
        ));
        assert_eq!(fixture.posts(), 0);
    }

    #[test]
    fn complete_second_page_is_requested_locally_not_via_returned_url() {
        let mut fixture = Fixture::empty_policy();
        fixture.replace(&Request::Rulesets { page:1 }, raw_http(200,
            "Link: <https://api.github.com/repos/team/repo/rulesets?includes_parents=true&per_page=100&page=2>; rel=\"next\"\r\n", "[]"));
        fixture
            .steps
            .insert(3, (Request::Rulesets { page: 2 }, http(200, json!([]))));
        assert!(matches!(
            fixture.execute(),
            EnforcementOutcome::Configured { .. }
        ));
    }

    #[test]
    fn unexpected_link_scope_and_full_terminal_page_are_not_complete() {
        let mut fixture = Fixture::empty_policy();
        fixture.replace(
            &Request::Rulesets { page: 1 },
            raw_http(
                200,
                "Link: <https://evil.invalid/whatever>; rel=\"last\"\r\n",
                "[]",
            ),
        );
        assert!(matches!(
            refused(fixture.execute()),
            EnforcementFailure::Evidence(_)
        ));
        assert_eq!(fixture.posts(), 0);
        let mut fixture = Fixture::empty_policy();
        let entries: Vec<_> = (1..=100)
            .map(|id| {
                json!({"id":id,"name":"other","target":"tag",
            "source_type":"Repository","source":"team/repo","enforcement":"disabled"})
            })
            .collect();
        fixture.replace(&Request::Rulesets { page: 1 }, http(200, json!(entries)));
        assert!(matches!(
            refused(fixture.execute()),
            EnforcementFailure::Evidence(enforcement::Error::Incomplete(_))
        ));
    }

    #[test]
    fn more_than_two_pages_refuses_without_fetching_third() {
        let mut fixture = Fixture::empty_policy();
        let next = |page| {
            raw_http(
                200,
                &format!(
                    "Link: <https://api.github.com/repos/team/repo/rulesets?includes_parents=true&per_page=100&page={page}>; rel=\"next\"\r\n"
                ),
                "[]",
            )
        };
        fixture.replace(&Request::Rulesets { page: 1 }, next(2));
        fixture
            .steps
            .insert(3, (Request::Rulesets { page: 2 }, next(3)));
        assert_eq!(
            refused(fixture.execute()),
            EnforcementFailure::Budget("ruleset pages")
        );
        assert_eq!(fixture.posts(), 0);
    }

    #[test]
    fn ninth_relevant_detail_refuses_without_ninth_request() {
        let mut fixture = Fixture::empty_policy();
        let rules: Vec<_> = (1..=9)
            .map(|id| {
                let mut body = rule();
                body["id"] = json!(id);
                body["name"] = json!(format!("other-{id}"));
                body
            })
            .collect();
        fixture.replace(&Request::Rulesets { page: 1 }, http(200, json!(rules)));
        for id in (1..=8).rev() {
            let mut body = rule();
            body["id"] = json!(id);
            body["name"] = json!(format!("other-{id}"));
            fixture
                .steps
                .insert(3, (Request::Detail { id }, http(200, body)));
        }
        assert_eq!(
            refused(fixture.execute()),
            EnforcementFailure::Budget("relevant details")
        );
        assert_eq!(fixture.posts(), 0);
    }

    #[test]
    fn worst_inventory_plus_corroboration_refuses_reserved_dispatch_budget() {
        let mut fixture = Fixture::empty_policy();
        let rules: Vec<_> = (1..=8)
            .map(|id| {
                let mut body = rule();
                body["id"] = json!(id);
                body["name"] = json!(format!("other-{id}"));
                body
            })
            .collect();
        fixture.replace(&Request::Rulesets { page:1 },raw_http(200,
            "Link: <https://api.github.com/repos/team/repo/rulesets?includes_parents=true&per_page=100&page=2>; rel=\"next\"\r\n",
            &json!(rules).to_string()));
        fixture
            .steps
            .insert(3, (Request::Rulesets { page: 2 }, http(200, json!([]))));
        for id in (1..=8).rev() {
            let mut body = rule();
            body["id"] = json!(id);
            body["name"] = json!(format!("other-{id}"));
            fixture
                .steps
                .insert(4, (Request::Detail { id }, http(200, body)));
        }
        assert_eq!(
            refused(fixture.execute()),
            EnforcementFailure::Budget("dispatches")
        );
        assert_eq!(fixture.seen.len(), 13);
        assert_eq!(fixture.posts(), 0);
    }

    #[test]
    fn private_observation_correlation_cannot_be_supplied_by_json() {
        let mut fixture = Fixture::empty_policy();
        fixture.corrupt_observation = true;
        assert_eq!(refused(fixture.execute()), EnforcementFailure::Provenance);
        assert_eq!(fixture.posts(), 0);
    }

    #[test]
    fn lost_collection_cleanup_stops_before_any_later_request() {
        let mut fixture = Fixture::empty_policy();
        fixture.replace(
            &Request::App,
            Reply::Failure(EnforcementFailure::Cleanup, true),
        );
        assert_eq!(refused(fixture.execute()), EnforcementFailure::Cleanup);
        assert_eq!(fixture.seen, [Request::Repository, Request::App]);
        assert_eq!(fixture.posts(), 0);
    }

    #[test]
    fn sealed_observation_checks_sequence_scope_kind_time_and_cleanup() {
        struct Corrupt(u8);
        impl Transport for Corrupt {
            fn exchange(&mut self, dispatch: Dispatch) -> Result<Observation, TransportFailure> {
                let deadline = dispatch.deadline;
                let mut observed = observed_response(
                    dispatch,
                    HttpResponse {
                        status: 200,
                        headers: "HTTP/2 200\r\n\r\n".into(),
                        body: b"{}".to_vec(),
                    },
                )?;
                match self.0 {
                    0 => observed.sequence += 1,
                    1 => observed.key.name = "other".into(),
                    2 => observed.request = Request::App,
                    3 => observed.started += Duration::from_millis(1),
                    4 => observed.finished = deadline + Duration::from_millis(1),
                    _ => observed.cleanup_acknowledged = false,
                }
                Ok(observed)
            }
        }
        for kind in 0..6 {
            let result = Budget::new().request(
                &key(),
                Request::Repository,
                true,
                &Control::new(),
                &mut Corrupt(kind),
            );
            assert!(matches!(
                result,
                Err(TransportFailure {
                    cause: EnforcementFailure::Provenance,
                    ..
                })
            ));
        }
    }

    #[test]
    fn all_tail_dimensions_are_checked_without_dispatch() {
        let mut budget = Budget::new();
        budget.dispatched = 14;
        assert_eq!(
            budget.reserve_tail(&Control::new()),
            Err(EnforcementFailure::Budget("mutation-tail dispatches"))
        );
        budget.dispatched = 0;
        budget
            .captured
            .store(AGGREGATE - TAIL_CAPTURE + 1, Ordering::Release);
        assert_eq!(
            budget.reserve_tail(&Control::new()),
            Err(EnforcementFailure::Budget("mutation-tail capture"))
        );
        budget.captured.store(0, Ordering::Release);
        let mut control = Control::new();
        control.deadline = Instant::now() + TAIL_TIME - Duration::from_millis(1);
        assert_eq!(
            budget.reserve_tail(&control),
            Err(EnforcementFailure::Budget("mutation-tail lifetime"))
        );
    }

    #[test]
    fn deadline_and_cancellation_refuse_before_any_observation() {
        for cancelled in [false, true] {
            let mut control = Control::new();
            if cancelled {
                control.cancel();
            } else {
                control.deadline = Instant::now();
            }
            let mut fixture = Fixture::empty_policy();
            assert!(matches!(
                run(key(), &control, &mut fixture, readme_unverified(), || Ok(
                    readme_unverified()
                )),
                EnforcementOutcome::RefusedBeforeMutation { .. }
            ));
            assert!(fixture.seen.is_empty());
        }
    }

    #[test]
    fn acknowledged_creation_failed_readback_does_not_retry_or_claim_configured() {
        let mut fixture = Fixture::empty_policy();
        fixture.replace(
            &Request::Readback { id: 44 },
            Reply::Failure(EnforcementFailure::Cleanup, true),
        );
        assert!(matches!(
            fixture.execute(),
            EnforcementOutcome::CreationAcknowledgedUnverified {
                ruleset_id: Some(44),
                ..
            }
        ));
        assert_eq!(fixture.posts(), 1);
        assert!(fixture.steps.is_empty());
    }

    #[test]
    fn malformed_or_duplicate_201_id_is_acknowledged_but_not_configured() {
        for body in ["{", "{\"id\":44,\"id\":45}", "{\"id\":0}"] {
            let mut fixture = Fixture::empty_policy();
            fixture.replace(&create_request(), raw_http(201, "", body));
            assert!(matches!(
                fixture.execute(),
                EnforcementOutcome::CreationAcknowledgedUnverified {
                    ruleset_id: None,
                    ..
                }
            ));
            assert_eq!(fixture.posts(), 1);
            assert!(
                !fixture
                    .seen
                    .iter()
                    .any(|request| matches!(request, Request::Readback { .. }))
            );
        }
    }

    #[test]
    fn wrong_or_incomplete_readback_policy_never_establishes_success() {
        for field in ["id", "source", "bypass_actors", "rules", "conditions"] {
            let mut fixture = Fixture::empty_policy();
            let mut body = rule();
            body[field] = Value::Null;
            fixture.replace(&Request::Readback { id: 44 }, http(200, body));
            assert!(matches!(
                fixture.execute(),
                EnforcementOutcome::CreationAcknowledgedUnverified { .. }
            ));
            assert_eq!(fixture.posts(), 1);
        }
    }

    #[test]
    fn readback_unknown_semantics_and_extra_payload_fields_do_not_pass_exact_policy() {
        let mut body = rule();
        body["new_semantic_policy"] = json!(true);
        let mut fixture = Fixture::empty_policy();
        fixture.replace(&Request::Readback { id: 44 }, http(200, body));
        assert!(matches!(
            fixture.execute(),
            EnforcementOutcome::CreationAcknowledgedUnverified { .. }
        ));
        let mut body = rule();
        body["rules"][0]["parameters"]["extra"] = json!(true);
        let mut fixture = Fixture::empty_policy();
        fixture.replace(&Request::Readback { id: 44 }, http(200, body));
        assert!(matches!(
            fixture.execute(),
            EnforcementOutcome::CreationAcknowledgedUnverified { .. }
        ));
    }

    #[test]
    fn possible_spawn_failures_never_retry_even_before_stdin_finishes() {
        for cause in [
            EnforcementFailure::Transport,
            EnforcementFailure::Cleanup,
            EnforcementFailure::Cancelled,
            EnforcementFailure::Budget("request lifetime"),
        ] {
            let mut fixture = Fixture::empty_policy();
            fixture.replace(&create_request(), Reply::Failure(cause, true));
            assert!(matches!(
                fixture.execute(),
                EnforcementOutcome::MutationUncertain { .. }
            ));
            assert_eq!(fixture.posts(), 1);
        }
        let mut fixture = Fixture::empty_policy();
        fixture.replace(
            &create_request(),
            Reply::Failure(EnforcementFailure::HelperUnavailable, false),
        );
        assert!(matches!(
            fixture.execute(),
            EnforcementOutcome::RefusedBeforeMutation { .. }
        ));
        assert_eq!(fixture.posts(), 1);
    }

    #[test]
    fn definite_http_refusal_and_server_uncertainty_remain_distinct() {
        for code in [401, 403, 404, 422, 429] {
            let mut fixture = Fixture::empty_policy();
            fixture.replace(
                &create_request(),
                http(code, json!({"message":"private raw detail"})),
            );
            let outcome = fixture.execute();
            assert!(!format!("{outcome:?}").contains("private raw detail"));
            assert_eq!(refused(outcome), EnforcementFailure::Status(code));
            assert_eq!(fixture.posts(), 1);
        }
        let mut fixture = Fixture::empty_policy();
        fixture.replace(&create_request(), http(500, json!({})));
        assert!(matches!(
            fixture.execute(),
            EnforcementOutcome::MutationUncertain { .. }
        ));
    }

    #[test]
    fn duplicate_json_never_reaches_snapshot_or_post() {
        let mut fixture = Fixture::empty_policy();
        fixture.replace(
            &Request::Repository,
            raw_http(200, "", r#"{"id":12,"id":13}"#),
        );
        assert_eq!(refused(fixture.execute()), EnforcementFailure::Json);
        assert_eq!(fixture.posts(), 0);
    }

    #[test]
    fn fixed_commands_pin_version_encode_branch_and_keep_post_payload_off_argv() {
        let request = create_request();
        let cmd = command(&key(), &request);
        let args: Vec<_> = cmd.get_args().map(|arg| arg.to_str().unwrap()).collect();
        assert!(
            args.windows(2)
                .any(|pair| pair == ["--header", "X-GitHub-Api-Version: 2026-03-10"])
        );
        assert!(args.windows(2).any(|pair| pair == ["--input", "-"]));
        assert!(!args.iter().any(|arg| arg.contains("integration_id")));
        for forbidden in [
            "auth",
            "login",
            "status",
            "--paginate",
            "--cache",
            "--field",
            "--raw-field",
        ] {
            assert!(!args.contains(&forbidden));
        }
        assert_eq!(
            classic_request().path(&key()),
            "repos/team/repo/branches/release%2FNext/protection"
        );
        assert_eq!(encode_segment("日本+next"), "%E6%97%A5%E6%9C%AC%2Bnext");
        assert_eq!(Request::App.path(&key()), "apps/github-actions");
    }

    #[test]
    fn http_decoder_caps_chunks_and_rejects_duplicate_headers_and_truncation() {
        for text in [
            "HTTP/2 200\r\nContent-Length: 2\r\nContent-Length: 2\r\n\r\n{}",
            "HTTP/2 200\r\nLink: x\r\nLink: y\r\n\r\n{}",
            "HTTP/2 200\r\nContent-Encoding: gzip\r\n\r\n{}",
            "HTTP/2 302\r\nLocation: https://evil.invalid\r\n\r\nHTTP/2 200\r\n\r\n{}",
        ] {
            let mut decoder = Decoder::new();
            let result = decoder
                .feed(text.as_bytes())
                .and_then(|()| decoder.finish().map(|_| ()));
            // Redirect blocks cannot decode as a JSON body even if framing itself
            // is syntactically one block; requests never execute Location.
            if text.starts_with("HTTP/2 302") {
                assert!(result.is_ok());
            } else {
                assert!(result.is_err());
            }
        }
        let mut decoder = Decoder::new();
        decoder
            .feed(b"HTTP/2 200\r\nContent-Length: 3\r\n\r\n{}")
            .unwrap();
        assert!(matches!(decoder.finish(), Err(EnforcementFailure::Http)));
        let mut decoder = Decoder::new();
        assert!(matches!(
            decoder.feed(&vec![b'x'; HEADERS + 1]),
            Err(EnforcementFailure::Budget(_))
        ));
        let mut decoder = Decoder::new();
        decoder.feed(b"HTTP/2 200\r\n\r\n").unwrap();
        decoder.feed(&vec![b'x'; BODY]).unwrap();
        assert!(matches!(
            decoder.feed(b"x"),
            Err(EnforcementFailure::Budget(_))
        ));
        assert_eq!(decoder.body.len(), BODY);
    }

    #[test]
    fn aggregate_stderr_limits_and_limit_priority_are_incremental() {
        for (bytes, initial) in [(STDERR + 1, 0), (1, AGGREGATE)] {
            let total = Arc::new(AtomicUsize::new(initial));
            let problem = Arc::new(AtomicU8::new(2));
            let capture = capture(
                Box::new(io::Cursor::new(vec![b'x'; bytes])),
                Stream::Stderr,
                total.clone(),
                problem.clone(),
            )
            .unwrap();
            assert!(capture.join().unwrap().is_err());
            assert_eq!(problem.load(Ordering::Acquire), 1);
        }
    }

    #[cfg(unix)]
    fn process_dispatch(request: Request) -> Dispatch {
        Dispatch {
            invocation: 1,
            sequence: 1,
            key: key(),
            request,
            started: Instant::now(),
            deadline: Instant::now() + Duration::from_secs(2),
            captured: Arc::new(AtomicUsize::new(0)),
            cancelled: Arc::new(AtomicBool::new(false)),
            signal: None,
            ownership: None,
        }
    }

    #[cfg(unix)]
    fn shell(script: &str) -> Command {
        let mut cmd = Command::new("/bin/sh");
        cmd.args(["-c", script]);
        cmd
    }

    #[cfg(unix)]
    #[test]
    fn fake_helper_nonzero_exit_retains_sanitized_http_refusal() {
        let observed=exchange_process(shell("printf 'HTTP/2 403\\r\\n\\r\\n{\"message\":\"raw secret\"}'; printf 'secret stderr' >&2; exit 1"),
            process_dispatch(Request::Repository)).unwrap_or_else(|_|panic!("expected HTTP refusal"));
        assert_eq!(observed.status, 403);
        assert!(matches!(
            status(&observed, 200),
            Err(EnforcementFailure::Status(403))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn fake_helper_nonzero_plain_error_body_still_retains_http_refusal_status() {
        let observed = exchange_process(
            shell("printf 'HTTP/2 403\\r\\n\\r\\nraw provider error'; exit 1"),
            process_dispatch(Request::Repository),
        )
        .unwrap_or_else(|_| panic!("expected HTTP refusal"));
        assert_eq!(observed.status, 403);
        assert!(observed.body.is_null());
    }

    #[cfg(unix)]
    #[test]
    fn fake_helper_nonzero_success_status_does_not_supply_evidence() {
        let result = exchange_process(
            shell("printf 'HTTP/2 200\\r\\n\\r\\n{}'; exit 1"),
            process_dispatch(Request::Repository),
        );
        assert!(matches!(
            result,
            Err(TransportFailure {
                cause: EnforcementFailure::Transport,
                ..
            })
        ));
    }

    #[cfg(unix)]
    #[test]
    fn fake_helper_exact_stdin_gets_no_extra_newline() {
        let input = b"{\"value\":\"exact\"}".to_vec();
        let result = exchange_process(
            shell("body=$(cat); printf 'HTTP/2 201\\r\\n\\r\\n%s' \"$body\""),
            process_dispatch(Request::Create { input }),
        );
        let observed = result.unwrap_or_else(|_| panic!("expected exact payload"));
        assert_eq!(observed.body, json!({"value":"exact"}));
    }

    #[cfg(unix)]
    #[test]
    fn fake_blocked_stdin_and_descendant_cleanup_returns_bounded_uncertainty() {
        let mut dispatch = process_dispatch(Request::Create {
            input: vec![b'x'; INPUT],
        });
        dispatch.deadline = Instant::now() + Duration::from_millis(400);
        let start = Instant::now();
        let result = exchange_process(shell("sleep 10 & wait"), dispatch);
        assert!(start.elapsed() < Duration::from_secs(2));
        assert!(matches!(
            result,
            Err(TransportFailure {
                possible_dispatch: true,
                ..
            })
        ));
    }

    #[cfg(unix)]
    #[test]
    fn fake_process_cancel_before_dispatch_never_spawns() {
        let dispatch = process_dispatch(create_request());
        dispatch.cancelled.store(true, Ordering::Release);
        let result = exchange_process(shell("exit 77"), dispatch);
        assert!(matches!(
            result,
            Err(TransportFailure {
                possible_dispatch: false,
                cause: EnforcementFailure::Cancelled
            })
        ));
    }

    #[cfg(unix)]
    #[test]
    fn enrolled_os_cancel_before_owner_start_records_actual_no_owner_evidence() {
        let owner = InvocationInterruptOwner::fixture();
        let mut phase = owner.begin_enforcement().unwrap();
        let control = Control::new();
        let work = phase.enroll_runtime(&control).unwrap();
        let origin = phase.origin_reader().unwrap().stop_observation();
        assert_eq!(phase.seal_origin(origin), InterruptDisposition::Ready);
        work.open_dispatch(&key()).unwrap();
        let mut dispatch = process_dispatch(create_request());
        dispatch.cancelled = control.cancelled.clone();
        dispatch.signal = work.signal_token();
        dispatch.ownership = Some(work.register(&dispatch).unwrap());
        owner.fixture_request_signal(); // no OS signal or handler registration
        assert!(matches!(
            exchange_process(shell("exit 77"), dispatch),
            Err(TransportFailure {
                possible_dispatch: false,
                cause: EnforcementFailure::Cancelled,
            })
        ));
        work.close_dispatch();
        let runtime = work.stop_observation();
        assert_eq!(runtime.state(), EnforcementRuntimeStopState::Acknowledged);
        let stop = phase.stop_observation(Some(&runtime));
        assert_eq!(
            phase.finish_after_stop(stop),
            InterruptDisposition::Cancelled
        );
    }

    #[cfg(unix)]
    #[test]
    fn actual_fake_process_owner_ack_is_retained_before_response_delivery() {
        let owner = InvocationInterruptOwner::fixture();
        let mut phase = owner.begin_enforcement().unwrap();
        let control = Control::new();
        let work = phase.enroll_runtime(&control).unwrap();
        let origin = phase.origin_reader().unwrap().stop_observation();
        assert_eq!(phase.seal_origin(origin), InterruptDisposition::Ready);
        work.open_dispatch(&key()).unwrap();
        let mut dispatch = process_dispatch(Request::Repository);
        dispatch.cancelled = control.cancelled.clone();
        dispatch.signal = work.signal_token();
        dispatch.ownership = Some(work.register(&dispatch).unwrap());
        let watch = dispatch.ownership.as_ref().unwrap().watch.clone();
        let observed = exchange_process(shell("printf 'HTTP/2 200\\r\\n\\r\\n{}'"), dispatch)
            .unwrap_or_else(|error| panic!("fake owner exchange failed: {:?}", error.cause));
        assert_eq!(observed.status, 200);
        assert!(watch.acknowledged());
        work.close_dispatch();
        let runtime = work.stop_observation();
        assert_eq!(runtime.state(), EnforcementRuntimeStopState::Acknowledged);
        let stop = phase.stop_observation(Some(&runtime));
        assert_eq!(phase.finish_after_stop(stop), InterruptDisposition::Ready);
    }
}
