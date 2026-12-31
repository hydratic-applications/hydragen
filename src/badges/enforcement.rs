//! Pure additive required-check planning. No API request, permission inference,
//! mutation, file access, or workflow-run observation happens here.
//!
//! Response constructors check supplied shapes and correlations, not provenance:
//! the later transport must establish host/account authority, actual request
//! scope (including inherited rules), freshness, and response completeness.
//! A creation plan is not evidence that anything has been configured.

use std::{collections::BTreeSet, fmt};

use serde_json::{Value, json};
use url::Url;

pub const RULESET_NAME: &str = "Hydragen badge";
pub const MAX_PAGES: usize = 2;
pub const PAGE_SIZE: usize = 100;
pub const MAX_ENTRIES: usize = 200;
pub const MAX_DETAILS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    Omitted,
    Require,
}

/// Errors deliberately contain no response bodies, URLs, credentials, or server
/// error strings. Refusal and incomplete evidence must never become absence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidScope,
    InvalidContext,
    InvalidApp,
    Malformed(&'static str),
    ScopeMismatch,
    Refused(u16),
    Incomplete(&'static str),
    Limit(&'static str),
    Unsupported(&'static str),
    Conflict(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Badge enforcement evidence: {self:?}")
    }
}

impl std::error::Error for Error {}

/// Request identity supplied by the trusted caller, not discovered from policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scope {
    host: String,
    repository: String,
    owner: String,
}

impl Scope {
    pub fn new(host: &str, owner: &str, repository: &str) -> Result<Self, Error> {
        fn component(text: &str) -> bool {
            !text.is_empty()
                && text != "."
                && text != ".."
                && text
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        }
        if !component(owner)
            || !component(repository)
            || host.is_empty()
            || host.split('.').any(|part| !component(part))
            || host.contains('_')
        {
            return Err(Error::InvalidScope);
        }
        Ok(Self {
            host: host.to_ascii_lowercase(),
            repository: format!("{owner}/{repository}"),
            owner: owner.to_owned(),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionsApp {
    id: u64,
}

impl ActionsApp {
    /// Requires the independently requested app metadata, never a bare ID,
    /// installation ID, check-run observation, or guessed numeric constant.
    pub fn from_response(status: u16, body: &Value) -> Result<Self, Error> {
        success(status)?;
        if body.get("slug").and_then(Value::as_str) != Some("github-actions")
            || body.pointer("/owner/login").and_then(Value::as_str) != Some("github")
        {
            return Err(Error::InvalidApp);
        }
        let id = positive_id(body.get("id")).map_err(|_| Error::InvalidApp)?;
        Ok(Self { id })
    }
}

/// Raw observations are input only; they cannot mark a snapshot complete.
pub struct PageResponse<'a> {
    pub scope: &'a Scope,
    pub page: usize,
    pub status: u16,
    /// Raw HTTP header block, not a caller-computed `has_next` Boolean.
    pub headers: &'a str,
    pub body: &'a Value,
}

pub struct DetailResponse<'a> {
    pub scope: &'a Scope,
    pub status: u16,
    pub body: &'a Value,
}

pub struct ClassicResponse<'a> {
    pub scope: &'a Scope,
    /// Requested branch, correlated against repository metadata.
    pub branch: &'a str,
    pub status: u16,
    pub body: &'a Value,
}

#[derive(Clone, Debug)]
struct Summary {
    id: u64,
    name: String,
    target: String,
    enforcement: String,
    source_type: String,
    source: String,
}

/// Private validated state. There is no unchecked "complete" constructor.
#[derive(Clone, Debug)]
pub struct Snapshot {
    rules: Vec<Value>,
    classic: Option<Value>,
}

impl Snapshot {
    /// The caller supplies responses for `includes_parents=true`, `per_page=100`,
    /// every sequential page, each active branch ruleset's detail, and the
    /// default branch's classic protection. Request provenance remains the
    /// transport's responsibility; data validation cannot authenticate HTTP.
    pub fn from_responses(
        scope: &Scope,
        repository: &Value,
        pages: &[PageResponse<'_>],
        details: &[DetailResponse<'_>],
        classic: ClassicResponse<'_>,
    ) -> Result<Self, Error> {
        if repository.get("full_name").and_then(Value::as_str) != Some(scope.repository.as_str()) {
            return Err(Error::ScopeMismatch);
        }
        let branch = string(repository, "default_branch")?;
        if branch.is_empty() {
            return Err(Error::Malformed("default branch"));
        }
        if pages.is_empty() {
            return Err(Error::Incomplete("ruleset pages"));
        }
        if pages.len() > MAX_PAGES {
            return Err(Error::Limit("ruleset pages"));
        }
        let mut summaries = Vec::new();
        let mut ids = BTreeSet::new();
        for (index, page) in pages.iter().enumerate() {
            if page.scope != scope {
                return Err(Error::ScopeMismatch);
            }
            success(page.status)?;
            if page.page != index + 1 {
                return Err(Error::Incomplete("sequential ruleset pages"));
            }
            let (next, explicit_last) = next_page(scope, page.page, page.headers)?;
            let entries = page
                .body
                .as_array()
                .ok_or(Error::Malformed("ruleset page"))?;
            if entries.len() > PAGE_SIZE {
                return Err(Error::Limit("page entries"));
            }
            if next != (index + 1 < pages.len()) {
                return Err(Error::Incomplete("pagination completion"));
            }
            // A full terminal page without a Link is ambiguous, not absence.
            if !next && entries.len() == PAGE_SIZE && !explicit_last {
                return Err(Error::Incomplete("full terminal page"));
            }
            for entry in entries {
                let summary = summary(scope, entry)?;
                if !ids.insert(summary.id) {
                    return Err(Error::Incomplete("duplicate ruleset"));
                }
                summaries.push(summary);
            }
        }
        if summaries.len() > MAX_ENTRIES {
            return Err(Error::Limit("total entries"));
        }
        let relevant: Vec<_> = summaries
            .iter()
            .filter(|s| {
                (s.target == "branch" && s.enforcement == "active") || s.name == RULESET_NAME
            })
            .collect();
        if relevant.len() > MAX_DETAILS || details.len() > MAX_DETAILS {
            return Err(Error::Limit("relevant details"));
        }
        let mut seen = BTreeSet::new();
        let mut rules = Vec::new();
        for detail in details {
            if detail.scope != scope {
                return Err(Error::ScopeMismatch);
            }
            success(detail.status)?;
            let supplied = summary(scope, detail.body)?;
            let expected = relevant
                .iter()
                .find(|s| s.id == supplied.id)
                .ok_or(Error::ScopeMismatch)?;
            if supplied.name != expected.name
                || supplied.target != expected.target
                || supplied.enforcement != expected.enforcement
                || supplied.source_type != expected.source_type
                || supplied.source != expected.source
            {
                return Err(Error::ScopeMismatch);
            }
            if !seen.insert(supplied.id) {
                return Err(Error::Incomplete("duplicate detail"));
            }
            for actor in array(detail.body, "bypass_actors")? {
                string(actor, "actor_type")?;
                string(actor, "bypass_mode")?;
                match actor.get("actor_id") {
                    Some(Value::Null) => {}
                    Some(value) => {
                        positive_id(Some(value))?;
                    }
                    None => return Err(Error::Malformed("bypass actor ID")),
                }
            }
            for rule in array(detail.body, "rules")? {
                string(rule, "type")?;
                if rule.get("parameters").is_some_and(|v| !v.is_object()) {
                    return Err(Error::Malformed("rule parameters"));
                }
            }
            if !detail.body.get("conditions").is_some_and(Value::is_object) {
                return Err(Error::Malformed("conditions"));
            }
            rules.push(detail.body.clone());
        }
        if seen.len() != relevant.len() {
            return Err(Error::Incomplete("ruleset details"));
        }
        if classic.scope != scope || classic.branch != branch {
            return Err(Error::ScopeMismatch);
        }
        let classic = match classic.status {
            404 => {
                // A caller-correlated not-found response, not a permission proof.
                if classic.body.get("message").and_then(Value::as_str) != Some("Not Found") {
                    return Err(Error::Malformed("classic not-found response"));
                }
                None
            }
            200 => {
                if !classic.body.is_object() {
                    return Err(Error::Malformed("classic protection"));
                }
                let checks = classic
                    .body
                    .get("required_status_checks")
                    .ok_or(Error::Malformed("classic required status checks"))?;
                if !checks.is_null() {
                    array(checks, "checks")?;
                    if let Some(contexts) = checks.get("contexts") {
                        if contexts
                            .as_array()
                            .is_none_or(|values| values.iter().any(|v| !v.is_string()))
                        {
                            return Err(Error::Malformed("classic check contexts"));
                        }
                    }
                    if !checks.get("strict").is_some_and(Value::is_boolean) {
                        return Err(Error::Malformed("classic strict policy"));
                    }
                }
                Some(classic.body.clone())
            }
            status => return Err(Error::Refused(status)),
        };
        Ok(Self { rules, classic })
    }
}

/// A satisfied result records the supplied ruleset ID, not execution success.
#[derive(Clone, Debug, PartialEq)]
pub enum Plan {
    Uninspected,
    Satisfied { ruleset_id: u64 },
    Create { payload: Value },
}

/// Intent is checked before invoking the supplier, even for malformed evidence.
/// The context must come from the maintained workflow identity in the caller.
pub fn plan(
    intent: Intent,
    context: &str,
    evidence: impl FnOnce() -> Result<(ActionsApp, Snapshot), Error>,
) -> Result<Plan, Error> {
    if intent == Intent::Omitted {
        return Ok(Plan::Uninspected);
    }
    if context.is_empty() || context.trim() != context || context.chars().any(char::is_control) {
        return Err(Error::InvalidContext);
    }
    let (app, snapshot) = evidence()?;
    let payload = creation_payload(context, app.id);
    let mut satisfied = None;
    // Do not return early: later conflicting evidence must not be hidden.
    for rule in &snapshot.rules {
        let same_name = string(rule, "name")? == RULESET_NAME;
        let matches = inspect_rule(rule, context, app.id)?;
        if same_name && !exact_policy(rule, &payload) {
            return Err(Error::Conflict("same-name altered ruleset"));
        }
        if matches {
            satisfied.get_or_insert(positive_id(rule.get("id"))?);
        }
    }
    if let Some(classic) = &snapshot.classic {
        let checks = &classic["required_status_checks"];
        if !checks.is_null() {
            let mut bound_context = false;
            for check in array(checks, "checks")? {
                if string(check, "context")? == context {
                    binding(check.get("app_id"), app.id)?;
                    bound_context = true;
                }
            }
            if !bound_context
                && checks
                    .get("contexts")
                    .and_then(Value::as_array)
                    .is_some_and(|values| values.iter().any(|v| v.as_str() == Some(context)))
            {
                return Err(Error::Malformed("badge-check app binding"));
            }
        }
        // Classic literal-branch protection cannot prove durable role coverage.
    }
    Ok(match satisfied {
        Some(ruleset_id) => Plan::Satisfied { ruleset_id },
        None => Plan::Create { payload },
    })
}

fn creation_payload(context: &str, app: u64) -> Value {
    json!({
        "name": RULESET_NAME,
        "target": "branch",
        "enforcement": "active",
        "conditions": {"ref_name": {"include": ["~DEFAULT_BRANCH"], "exclude": []}},
        "bypass_actors": [],
        "rules": [{
            "type": "required_status_checks",
            "parameters": {
                "strict_required_status_checks_policy": false,
                "do_not_enforce_on_create": true,
                "required_status_checks": [{"context": context, "integration_id": app}]
            }
        }]
    })
}

fn exact_policy(rule: &Value, expected: &Value) -> bool {
    expected
        .as_object()
        .expect("maintained payload")
        .iter()
        .all(|(key, value)| rule.get(key) == Some(value))
}

fn inspect_rule(rule: &Value, context: &str, app: u64) -> Result<bool, Error> {
    let mut matched = false;
    let mut exemption = true;
    for requirement in array(rule, "rules")? {
        let kind = string(requirement, "type")?;
        if kind != "required_status_checks" {
            // Unrelated rules are retained, not interpreted or rewritten.
            continue;
        }
        let parameters = requirement
            .get("parameters")
            .ok_or(Error::Malformed("required-check parameters"))?;
        for check in array(parameters, "required_status_checks")? {
            if string(check, "context")? != context {
                continue;
            }
            if requirement.as_object().is_none_or(|object| {
                object
                    .keys()
                    .any(|key| !matches!(key.as_str(), "type" | "parameters"))
            }) {
                return Err(Error::Unsupported("required-check rule semantics"));
            }
            binding(check.get("integration_id"), app)?;
            matched = true;
            let object = parameters
                .as_object()
                .ok_or(Error::Malformed("required-check parameters"))?;
            if object.keys().any(|key| {
                !matches!(
                    key.as_str(),
                    "required_status_checks"
                        | "strict_required_status_checks_policy"
                        | "do_not_enforce_on_create"
                )
            }) || check.as_object().is_none_or(|o| {
                o.keys()
                    .any(|k| !matches!(k.as_str(), "context" | "integration_id"))
            }) {
                return Err(Error::Unsupported("required-check semantics"));
            }
            if !parameters
                .get("strict_required_status_checks_policy")
                .is_some_and(Value::is_boolean)
            {
                return Err(Error::Malformed("strict required-check policy"));
            }
            exemption &= parameters
                .get("do_not_enforce_on_create")
                .and_then(Value::as_bool)
                .ok_or(Error::Malformed("creation exemption"))?;
        }
    }
    if !matched {
        return Ok(false);
    }
    if rule.as_object().is_none_or(|object| {
        object.keys().any(|key| {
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
    }) {
        return Err(Error::Unsupported("ruleset semantics"));
    }
    if string(rule, "target")? != "branch" || string(rule, "enforcement")? != "active" {
        return Ok(false);
    }
    if !array(rule, "bypass_actors")?.is_empty() {
        return Err(Error::Unsupported("badge-check bypass actors"));
    }
    let conditions = rule["conditions"]
        .as_object()
        .ok_or(Error::Malformed("conditions"))?;
    if conditions.len() != 1 || !conditions.contains_key("ref_name") {
        return Err(Error::Unsupported("badge-check conditions"));
    }
    let refs = &conditions["ref_name"];
    let include = array(refs, "include")?;
    let exclude = array(refs, "exclude")?;
    if refs.as_object().is_none_or(|o| o.len() != 2)
        || !exclude.is_empty()
        || include.as_slice() != [json!("~DEFAULT_BRANCH")]
    {
        // Includes ~ALL, globs, literal names and exclusion predicates. We do
        // not invent glob evaluation or silently add a rule on top of ambiguity.
        return Err(Error::Unsupported("durable default-role coverage"));
    }
    if !exemption {
        return Err(Error::Conflict("badge-check creation exemption"));
    }
    Ok(true)
}

fn binding(value: Option<&Value>, expected: u64) -> Result<(), Error> {
    let actual = positive_id(value).map_err(|_| Error::Malformed("badge-check app binding"))?;
    if actual != expected {
        return Err(Error::Conflict("badge-check app binding"));
    }
    Ok(())
}

fn summary(scope: &Scope, body: &Value) -> Result<Summary, Error> {
    if string(body, "name")?.is_empty() {
        return Err(Error::Malformed("ruleset name"));
    }
    let target = string(body, "target")?;
    if !matches!(target, "branch" | "tag" | "push") {
        return Err(Error::Unsupported("ruleset target"));
    }
    let enforcement = string(body, "enforcement")?;
    if !matches!(enforcement, "active" | "disabled" | "evaluate") {
        return Err(Error::Unsupported("ruleset enforcement"));
    }
    let source_type = string(body, "source_type")?;
    let source = string(body, "source")?;
    match source_type {
        "Repository" if source.eq_ignore_ascii_case(&scope.repository) => {}
        "Organization" if source.eq_ignore_ascii_case(&scope.owner) => {}
        _ => return Err(Error::ScopeMismatch),
    }
    Ok(Summary {
        id: positive_id(body.get("id"))?,
        name: string(body, "name")?.to_owned(),
        target: target.to_owned(),
        enforcement: enforcement.to_owned(),
        source_type: source_type.to_owned(),
        source: source.to_owned(),
    })
}

fn success(status: u16) -> Result<(), Error> {
    if status == 200 {
        Ok(())
    } else {
        Err(Error::Refused(status))
    }
}

fn positive_id(value: Option<&Value>) -> Result<u64, Error> {
    value
        .and_then(Value::as_u64)
        .filter(|id| *id > 0)
        .ok_or(Error::Malformed("positive integer ID"))
}

fn string<'a>(value: &'a Value, key: &'static str) -> Result<&'a str, Error> {
    value
        .get(key)
        .and_then(Value::as_str)
        .ok_or(Error::Malformed(key))
}

fn array<'a>(value: &'a Value, key: &'static str) -> Result<&'a Vec<Value>, Error> {
    value
        .get(key)
        .and_then(Value::as_array)
        .ok_or(Error::Malformed(key))
}

fn next_page(scope: &Scope, page: usize, headers: &str) -> Result<(bool, bool), Error> {
    if headers.len() > 32 * 1024 || headers.contains('\0') {
        return Err(Error::Limit("response headers"));
    }
    let mut links = None;
    let mut status_seen = false;
    let mut header_seen = false;
    for line in headers.lines() {
        if line.is_empty() {
            continue;
        }
        // `gh api --include` and equivalent transports may retain the status
        // line. Permit one successful block only, never redirects/interim blocks.
        if line.starts_with("HTTP/") {
            if status_seen
                || header_seen
                || !matches!(
                    line.split_whitespace().collect::<Vec<_>>().as_slice(),
                    ["HTTP/1.0" | "HTTP/1.1" | "HTTP/2" | "HTTP/2.0", "200", ..]
                )
            {
                return Err(Error::Malformed("response status line"));
            }
            status_seen = true;
            continue;
        }
        header_seen = true;
        let (key, value) = line
            .split_once(':')
            .ok_or(Error::Malformed("response headers"))?;
        if key.eq_ignore_ascii_case("link") {
            if links.replace(value.trim()).is_some() {
                return Err(Error::Malformed("duplicate Link header"));
            }
        }
    }
    let Some(links) = links else {
        return Ok((false, false));
    };
    let mut next = false;
    let mut last = None;
    let mut relations = BTreeSet::new();
    for item in links.split(',') {
        let (address, relation) = item
            .trim()
            .split_once(';')
            .ok_or(Error::Malformed("Link header"))?;
        let address = address
            .strip_prefix('<')
            .and_then(|v| v.strip_suffix('>'))
            .ok_or(Error::Malformed("Link address"))?;
        let relation = relation
            .trim()
            .strip_prefix("rel=\"")
            .and_then(|v| v.strip_suffix('"'))
            .ok_or(Error::Malformed("Link relation"))?;
        if !matches!(relation, "next" | "prev" | "first" | "last") || !relations.insert(relation) {
            return Err(Error::Unsupported("Link relation"));
        }
        let url = Url::parse(address).map_err(|_| Error::Malformed("Link URL"))?;
        let api_host = if scope.host == "github.com" {
            "api.github.com"
        } else {
            &scope.host
        };
        let path = if scope.host == "github.com" {
            format!("/repos/{}/rulesets", scope.repository)
        } else {
            format!("/api/v3/repos/{}/rulesets", scope.repository)
        };
        if url.scheme() != "https"
            || url.host_str() != Some(api_host)
            || url.port().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.fragment().is_some()
            || url.path() != path
        {
            return Err(Error::ScopeMismatch);
        }
        let query: Vec<_> = url.query_pairs().collect();
        let lookup = |key: &str| {
            query
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.as_ref())
        };
        if query.len() != 3
            || lookup("per_page") != Some("100")
            || lookup("includes_parents") != Some("true")
        {
            return Err(Error::Incomplete("Link request parameters"));
        }
        let destination: usize = lookup("page")
            .ok_or(Error::Malformed("Link page"))?
            .parse()
            .map_err(|_| Error::Malformed("Link page"))?;
        if destination == 0 || destination > MAX_PAGES {
            return Err(Error::Limit("pagination destination"));
        }
        match relation {
            "next" => {
                if destination != page + 1 {
                    return Err(Error::Incomplete("Link sequence"));
                }
                next = true;
            }
            "prev" if page <= 1 || destination != page - 1 => {
                return Err(Error::Incomplete("previous Link sequence"));
            }
            "first" if destination != 1 => {
                return Err(Error::Incomplete("first Link sequence"));
            }
            "last" => {
                if destination < page {
                    return Err(Error::Incomplete("last Link sequence"));
                }
                last = Some(destination);
            }
            _ => {}
        }
    }
    if last.is_some_and(|destination| (destination > page) != next) {
        return Err(Error::Incomplete("last and next Link disagreement"));
    }
    Ok((next, last == Some(page)))
}
