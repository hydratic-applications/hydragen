//! Bounded, offline standard-schema compilation. No filesystem or terminal access.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::io::{self, Write};
use std::sync::Arc;

use jsonschema::{Draft, PatternOptions, Registry, Retrieve, Uri, Validator};
use serde_json::Value;

use crate::layer_manifest::schema;

const MAPS: &[&str] = &[
    "$defs",
    "definitions",
    "properties",
    "patternProperties",
    "dependentSchemas",
];
const ARRAYS: &[&str] = &["allOf", "anyOf", "oneOf", "prefixItems"];
const SINGLES: &[&str] = &[
    "additionalProperties",
    "unevaluatedProperties",
    "propertyNames",
    "items",
    "contains",
    "unevaluatedItems",
    "not",
    "if",
    "then",
    "else",
    "contentSchema",
];
// A hierarchical in-memory base also permits standard relative root `$id`.
// It is never retrieved; each question has a separate deny-retrieval registry.
const BASE: &str = "https://hydragen.invalid/question";

pub const SCHEMA_BYTES: usize = 256 * 1024;
pub const SCHEMA_DEPTH: usize = 32;
pub const SCHEMA_NODES: usize = 2048;
pub const EXPANDED_NODES: usize = 4096;
pub const ANSWER_BYTES: usize = 64 * 1024;
pub const ANSWER_DEPTH: usize = 64;
pub const ANSWER_NODES: usize = 4096;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefinitionErrorKind {
    AliasConflict { canonical_path: String },
    InvalidSchema,
    UnsupportedProfile,
    Resource { limit: usize, observed: usize },
    Setup,
}

/// Compilation returns question-relative paths. The layer manifest adapter
/// prefixes both paths with the authored `/questions/<escaped ID>` location.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefinitionError {
    pub path: String,
    pub keyword: String,
    pub message: String,
    pub kind: DefinitionErrorKind,
}

impl fmt::Display for DefinitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} ({}): {}",
            crate::diagnostic_text::display(&self.path),
            crate::diagnostic_text::display(&self.keyword),
            crate::diagnostic_text::display(&self.message)
        )
    }
}
impl std::error::Error for DefinitionError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnswerValidationError {
    RequiredEmpty(Box<schema::Violation>),
    Rejected(Box<schema::Violation>),
    Resource {
        path: String,
        metric: &'static str,
        limit: usize,
        observed: usize,
    },
    Evaluation(Box<schema::Violation>),
}

impl AnswerValidationError {
    /// Only normal constraint rejection is editable input. Resource/evaluation
    /// failures must leave the interaction instead of starting an endless retry.
    pub fn is_retryable(&self) -> bool {
        matches!(self, Self::RequiredEmpty(_) | Self::Rejected(_))
    }
}

impl fmt::Display for AnswerValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RequiredEmpty(v) | Self::Rejected(v) | Self::Evaluation(v) => v.fmt(f),
            Self::Resource {
                path,
                metric,
                limit,
                observed,
            } => write!(
                f,
                "{}: answer {metric} exceeds limit {limit} (observed {observed})",
                crate::diagnostic_text::display(path)
            ),
        }
    }
}
impl std::error::Error for AnswerValidationError {}

#[derive(Clone, Debug)]
pub struct QuestionSchema {
    canonical: Value,
    validator: Validator,
    required_answer: Validator,
    optional: bool,
    /// Canonical keyword pointer -> original alias pointer.
    aliases: BTreeMap<String, String>,
}

impl QuestionSchema {
    pub fn optional(&self) -> bool {
        self.optional
    }
    pub fn canonical(&self) -> &Value {
        &self.canonical
    }
    pub fn title(&self) -> Option<&str> {
        self.canonical.get("title").and_then(Value::as_str)
    }
    pub fn description(&self) -> Option<&str> {
        self.canonical.get("description").and_then(Value::as_str)
    }
    pub fn authored_path(&self, canonical: &str) -> String {
        for (key, alias) in &self.aliases {
            if canonical == key
                || canonical
                    .strip_prefix(key)
                    .is_some_and(|s| s.starts_with('/'))
            {
                return format!("{alias}{}", &canonical[key.len()..]);
            }
        }
        canonical.to_owned()
    }

    pub fn validate(&self, value: &Value) -> Result<(), AnswerValidationError> {
        check_value(value, ANSWER_BYTES, ANSWER_DEPTH, ANSWER_NODES).map_err(
            |(path, metric, limit, observed)| AnswerValidationError::Resource {
                path,
                metric,
                limit,
                observed,
            },
        )?;
        if !self.optional {
            self.required_answer.validate(value).map_err(|error| {
                AnswerValidationError::RequiredEmpty(Box::new(schema::Violation::standard(error)))
            })?;
        }
        self.validator.validate(value).map_err(|error| {
            let evaluation = evaluation_failure(error.kind());
            let mut violation = schema::Violation::standard(error);
            violation.schema_path = self.authored_path(&violation.schema_path);
            if evaluation {
                AnswerValidationError::Evaluation(Box::new(violation))
            } else {
                AnswerValidationError::Rejected(Box::new(violation))
            }
        })
    }
}

fn evaluation_failure(kind: &jsonschema::error::ValidationErrorKind) -> bool {
    use jsonschema::error::ValidationErrorKind as K;
    match kind {
        K::BacktrackLimitExceeded { .. } | K::RegexEngineFailure { .. } | K::Referencing(_) => true,
        K::AnyOf { context } | K::OneOfNotValid { context } | K::OneOfMultipleValid { context } => {
            context
                .iter()
                .flatten()
                .any(|e| evaluation_failure(e.kind()))
        }
        K::PropertyNames { error } => evaluation_failure(error.kind()),
        _ => false,
    }
}

pub(crate) fn escape(value: &str) -> String {
    value.replace('~', "~0").replace('/', "~1")
}

fn fail(
    path: &str,
    keyword: &str,
    message: impl Into<String>,
    kind: DefinitionErrorKind,
) -> DefinitionError {
    DefinitionError {
        path: path.into(),
        keyword: keyword.into(),
        message: message.into(),
        kind,
    }
}

/// Tree counts include *all* JSON values, including enum/default/extension data.
/// The root is depth one. Counting uses a bounded explicit stack.
fn check_value(
    value: &Value,
    bytes: usize,
    depth: usize,
    nodes: usize,
) -> Result<(), (String, &'static str, usize, usize)> {
    let mut stack = vec![(value, 1, String::new())];
    let mut count = 0;
    while let Some((value, level, path)) = stack.pop() {
        count += 1;
        if count > nodes {
            return Err((path, "nodes", nodes, count));
        }
        if level > depth {
            return Err((path, "depth", depth, level));
        }
        match value {
            Value::Object(map) => {
                if count.saturating_add(stack.len()).saturating_add(map.len()) > nodes {
                    return Err((path, "nodes", nodes, nodes + 1));
                }
                for (key, child) in map.iter().rev() {
                    stack.push((child, level + 1, format!("{path}/{}", escape(key))));
                }
            }
            Value::Array(array) => {
                if count
                    .saturating_add(stack.len())
                    .saturating_add(array.len())
                    > nodes
                {
                    return Err((path, "nodes", nodes, nodes + 1));
                }
                for (i, child) in array.iter().enumerate().rev() {
                    stack.push((child, level + 1, format!("{path}/{i}")));
                }
            }
            _ => {}
        }
    }
    struct Counter {
        used: usize,
        limit: usize,
    }
    impl Write for Counter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.used = self.used.saturating_add(buf.len());
            if self.used > self.limit {
                return Err(io::Error::other("JSON byte limit exceeded"));
            }
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut counter = Counter {
        used: 0,
        limit: bytes,
    };
    if serde_json::to_writer(&mut counter, value).is_err() {
        return Err((String::new(), "bytes", bytes, counter.used));
    }
    Ok(())
}

struct NoRetrieval;
impl Retrieve for NoRetrieval {
    fn retrieve(
        &self,
        uri: &Uri<String>,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        Err(format!("External question schema retrieval is disabled: {uri}").into())
    }
}

fn children(value: &Value, path: &str) -> Vec<String> {
    let mut result = Vec::new();
    for key in MAPS {
        if let Some(map) = value.get(*key).and_then(Value::as_object) {
            result.extend(
                map.keys()
                    .map(|name| format!("{path}/{key}/{}", escape(name))),
            );
        }
    }
    for key in ARRAYS {
        if let Some(array) = value.get(*key).and_then(Value::as_array) {
            result.extend((0..array.len()).map(|i| format!("{path}/{key}/{i}")));
        }
    }
    for key in SINGLES {
        if value.get(*key).is_some() {
            result.push(format!("{path}/{key}"));
        }
    }
    result
}

#[derive(Clone, Copy)]
enum CopyPosition {
    Schema,
    SchemaMap,
    SchemaArray,
    Literal,
}

/// Account for the *canonical* tree while copying it. No source-sized clone or
/// serialization precedes this limit: a large string/key is rejected by its
/// byte-length lower bound before the serializer scans or copies its contents.
struct CanonicalBudget {
    bytes: usize,
    nodes: usize,
}

impl CanonicalBudget {
    fn resource(path: &str, metric: &str, limit: usize, observed: usize) -> DefinitionError {
        fail(
            path,
            metric,
            format!("Schema {metric} limit {limit} exceeded (observed {observed})"),
            DefinitionErrorKind::Resource { limit, observed },
        )
    }

    fn reserve(&mut self, amount: usize, path: &str) -> Result<(), DefinitionError> {
        if amount > SCHEMA_BYTES - self.bytes {
            return Err(Self::resource(
                path,
                "bytes",
                SCHEMA_BYTES,
                SCHEMA_BYTES + 1,
            ));
        }
        self.bytes += amount;
        Ok(())
    }

    fn encoded(
        &mut self,
        value: &impl serde::Serialize,
        minimum: usize,
        path: &str,
    ) -> Result<(), DefinitionError> {
        let remaining = SCHEMA_BYTES - self.bytes;
        if minimum > remaining {
            return Err(Self::resource(
                path,
                "bytes",
                SCHEMA_BYTES,
                SCHEMA_BYTES + 1,
            ));
        }
        struct Counter {
            bytes: usize,
            limit: usize,
        }
        impl Write for Counter {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                self.bytes = self.bytes.saturating_add(buf.len()).min(self.limit + 1);
                if self.bytes > self.limit {
                    return Err(io::Error::other("canonical schema byte limit"));
                }
                Ok(buf.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let mut counter = Counter {
            bytes: 0,
            limit: remaining,
        };
        serde_json::to_writer(&mut counter, value)
            .map_err(|_| Self::resource(path, "bytes", SCHEMA_BYTES, SCHEMA_BYTES + 1))?;
        self.reserve(counter.bytes, path)
    }

    fn copy(
        &mut self,
        value: &Value,
        position: CopyPosition,
        depth: usize,
        path: &str,
        aliases: &mut BTreeMap<String, String>,
    ) -> Result<Value, DefinitionError> {
        self.nodes += 1;
        if self.nodes > SCHEMA_NODES {
            return Err(Self::resource(path, "nodes", SCHEMA_NODES, self.nodes));
        }
        if depth > SCHEMA_DEPTH {
            return Err(Self::resource(path, "depth", SCHEMA_DEPTH, depth));
        }
        match value {
            Value::Object(map) => {
                self.reserve(2, path)?; // braces
                let mut copied = serde_json::Map::new();
                for (key, child) in map {
                    let schema = matches!(position, CopyPosition::Schema);
                    let canonical_key = if schema {
                        match key.as_str() {
                            "prompt" if map.contains_key("title") => continue,
                            "choices" if map.contains_key("enum") => continue,
                            "prompt" => "title",
                            "choices" => "enum",
                            _ => key,
                        }
                    } else {
                        key
                    };
                    if !copied.is_empty() {
                        self.reserve(1, path)?;
                    } // comma
                    self.encoded(&canonical_key, canonical_key.len().saturating_add(2), path)?;
                    self.reserve(1, path)?; // colon
                    let child_path = format!("{path}/{}", escape(key));
                    let child_position = match position {
                        CopyPosition::Schema if MAPS.contains(&key.as_str()) => {
                            CopyPosition::SchemaMap
                        }
                        CopyPosition::Schema if ARRAYS.contains(&key.as_str()) => {
                            CopyPosition::SchemaArray
                        }
                        CopyPosition::Schema if SINGLES.contains(&key.as_str()) => {
                            CopyPosition::Schema
                        }
                        CopyPosition::SchemaMap => CopyPosition::Schema,
                        _ => CopyPosition::Literal,
                    };
                    let child =
                        self.copy(child, child_position, depth + 1, &child_path, aliases)?;
                    copied.insert(canonical_key.to_owned(), child);
                    if canonical_key != key.as_str() {
                        aliases.insert(format!("{path}/{canonical_key}"), child_path);
                    }
                }
                if matches!(position, CopyPosition::Schema) {
                    // Only compare duplicate aliases after their retained
                    // canonical payload is known to fit the byte/node budget.
                    for (alias, canonical) in [("prompt", "title"), ("choices", "enum")] {
                        if let (Some(a), Some(c)) = (map.get(alias), map.get(canonical))
                            && a != c
                        {
                            return Err(fail(
                                &format!("{path}/{alias}"),
                                alias,
                                format!("Alias conflicts with {path}/{canonical}"),
                                DefinitionErrorKind::AliasConflict {
                                    canonical_path: format!("{path}/{canonical}"),
                                },
                            ));
                        }
                    }
                }
                Ok(Value::Object(copied))
            }
            Value::Array(array) => {
                self.reserve(2, path)?; // brackets
                let mut copied = Vec::new();
                for (index, child) in array.iter().enumerate() {
                    if index > 0 {
                        self.reserve(1, path)?;
                    }
                    let child_position = if matches!(position, CopyPosition::SchemaArray) {
                        CopyPosition::Schema
                    } else {
                        CopyPosition::Literal
                    };
                    copied.push(self.copy(
                        child,
                        child_position,
                        depth + 1,
                        &format!("{path}/{index}"),
                        aliases,
                    )?);
                }
                Ok(Value::Array(copied))
            }
            Value::String(text) => {
                self.encoded(text, text.len().saturating_add(2), path)?;
                Ok(Value::String(text.clone()))
            }
            _ => {
                self.encoded(value, 0, path)?;
                Ok(value.clone())
            }
        }
    }
}

/// Compile using the standard engine after the explicit, bounded support profile.
pub fn compile(authored: &Value) -> Result<QuestionSchema, DefinitionError> {
    let mut aliases = BTreeMap::new();
    let mut canonical = CanonicalBudget { bytes: 0, nodes: 0 }.copy(
        authored,
        CopyPosition::Schema,
        1,
        "",
        &mut aliases,
    )?;
    let mut anchors = BTreeMap::new();
    let mut paths = Vec::new();
    let mut pending = vec![String::new()];
    while let Some(path) = pending.pop() {
        let value = canonical
            .pointer_mut(&path)
            .expect("paths originate in the same tree");
        let definition = if path.is_empty() {
            "questionRootSchema"
        } else {
            "questionSchema"
        };
        schema::validate_definition(definition, value).map_err(|e| match e {
            schema::Error::Content(v) => fail(
                &format!("{path}{}", v.instance_path),
                &v.keyword,
                v.message,
                DefinitionErrorKind::InvalidSchema,
            ),
            schema::Error::Setup { message, .. } => {
                fail(&path, "schema", message, DefinitionErrorKind::Setup)
            }
        })?;
        if let Some(map) = value.as_object_mut() {
            if map
                .get("$schema")
                .and_then(Value::as_str)
                .is_some_and(|uri| Draft::from_schema_uri(uri) != Draft::Draft202012)
            {
                return Err(fail(
                    &format!("{path}/$schema"),
                    "$schema",
                    "Only JSON Schema Draft 2020-12 is supported",
                    DefinitionErrorKind::UnsupportedProfile,
                ));
            }
            if !path.is_empty() && map.contains_key("$id") {
                return Err(fail(
                    &format!("{path}/$id"),
                    "$id",
                    "Nested schema resources are not supported; use one resource per question",
                    DefinitionErrorKind::UnsupportedProfile,
                ));
            }
            for key in ["$anchor", "$dynamicAnchor"] {
                if let Some(name) = map.get(key).and_then(Value::as_str) {
                    if let Some(previous) = anchors.get(name) {
                        if previous != &path {
                            return Err(fail(
                                &format!("{path}/{key}"),
                                key,
                                format!(
                                    "Anchor {name:?} also identifies schema position {previous}"
                                ),
                                DefinitionErrorKind::UnsupportedProfile,
                            ));
                        }
                    } else {
                        anchors.insert(name.to_owned(), path.clone());
                    }
                }
            }
            for key in ["$ref", "$dynamicRef"] {
                if let Some(reference) = map.get(key).and_then(Value::as_str)
                    && !reference.starts_with('#')
                {
                    return Err(fail(
                        &format!("{path}/{key}"),
                        key,
                        "Only fragment references within this question are supported",
                        DefinitionErrorKind::UnsupportedProfile,
                    ));
                }
            }
        }
        pending.extend(children(value, &path));
        paths.push(path);
    }
    check_value(&canonical, SCHEMA_BYTES, SCHEMA_DEPTH, SCHEMA_NODES).map_err(
        |(path, metric, limit, observed)| {
            fail(
                &path,
                metric,
                format!("Schema {metric} limit {limit} exceeded (observed {observed})"),
                DefinitionErrorKind::Resource { limit, observed },
            )
        },
    )?;
    let remap = |path: &str| {
        aliases
            .iter()
            .find_map(|(key, alias)| {
                (path == key || path.strip_prefix(key).is_some_and(|s| s.starts_with('/')))
                    .then(|| format!("{alias}{}", &path[key.len()..]))
            })
            .unwrap_or_else(|| path.to_owned())
    };
    jsonschema::draft202012::meta::validate(&canonical).map_err(|e| {
        fail(
            &remap(e.instance_path().as_str()),
            e.kind().keyword(),
            e.to_string(),
            DefinitionErrorKind::InvalidSchema,
        )
    })?;
    let registry = Registry::new()
        .draft(Draft::Draft202012)
        .retriever(NoRetrieval)
        .add(BASE, canonical.clone())
        .and_then(|r| r.prepare())
        .map_err(|e| {
            fail(
                "",
                "$ref",
                e.to_string(),
                DefinitionErrorKind::InvalidSchema,
            )
        })?;
    let root = registry.resolver(Uri::parse(BASE.to_owned()).expect("constant URI"));
    let resource = root
        .lookup("")
        .map_err(|e| fail("", "$id", e.to_string(), DefinitionErrorKind::InvalidSchema))?;
    let base = resource.contents().get("$id").and_then(Value::as_str);
    // Lookup the root's registered identity through the library, including relative IDs.
    let resource = if let Some(id) = base {
        root.lookup(id).map_err(|e| {
            fail(
                "/$id",
                "$id",
                e.to_string(),
                DefinitionErrorKind::InvalidSchema,
            )
        })?
    } else {
        resource
    };
    if resource.contents() != &canonical {
        return Err(fail(
            "/$id",
            "$id",
            "Question identity did not resolve to its own schema resource",
            DefinitionErrorKind::UnsupportedProfile,
        ));
    }
    let resolver = resource.resolver();
    let indexed: HashMap<usize, usize> = paths
        .iter()
        .enumerate()
        .map(|(i, p)| {
            (
                resource.contents().pointer(p).expect("indexed schema") as *const Value as usize,
                i,
            )
        })
        .collect();
    let positions: HashMap<&str, usize> = paths
        .iter()
        .enumerate()
        .map(|(i, p)| (p.as_str(), i))
        .collect();
    let mut edges = vec![Vec::new(); paths.len()];
    for (i, path) in paths.iter().enumerate() {
        let value = resource.contents().pointer(path).expect("indexed schema");
        edges[i].extend(children(value, path).iter().map(|p| positions[p.as_str()]));
        for key in ["$ref", "$dynamicRef"] {
            if let Some(reference) = value.get(key).and_then(Value::as_str) {
                let target = resolver.lookup(reference).map_err(|e| {
                    fail(
                        &format!("{path}/{key}"),
                        key,
                        e.to_string(),
                        DefinitionErrorKind::UnsupportedProfile,
                    )
                })?;
                let identity = target.contents() as *const Value as usize;
                let Some(&index) = indexed.get(&identity) else {
                    return Err(fail(
                        &format!("{path}/{key}"),
                        key,
                        "Reference target is not a recognized schema position",
                        DefinitionErrorKind::UnsupportedProfile,
                    ));
                };
                edges[i].push(index);
            }
        }
    }
    // Bounded dynamic programming over the graph. Counts include containment and
    // every repeated reference visit; definitions are inspected even if unused.
    fn visits(
        i: usize,
        edges: &[Vec<usize>],
        state: &mut [u8],
        counts: &mut [usize],
    ) -> Result<usize, usize> {
        if state[i] == 1 {
            return Err(i);
        }
        if state[i] == 2 {
            return Ok(counts[i]);
        }
        state[i] = 1;
        let mut count = 1usize;
        for &child in &edges[i] {
            count = count
                .saturating_add(visits(child, edges, state, counts)?)
                .min(EXPANDED_NODES + 1);
        }
        state[i] = 2;
        counts[i] = count;
        Ok(count)
    }
    let mut state = vec![0; paths.len()];
    let mut counts = vec![0; paths.len()];
    let root_index = positions[""];
    let expanded = visits(root_index, &edges, &mut state, &mut counts).map_err(|i| {
        fail(
            &paths[i],
            "$ref",
            "Recursive schema-reference graphs are not supported",
            DefinitionErrorKind::UnsupportedProfile,
        )
    })?;
    if expanded > EXPANDED_NODES {
        return Err(fail(
            "",
            "expanded nodes",
            format!(
                "Expanded schema traversal limit {EXPANDED_NODES} exceeded (observed {expanded})"
            ),
            DefinitionErrorKind::Resource {
                limit: EXPANDED_NODES,
                observed: expanded,
            },
        ));
    }
    let required_answer = schema::required_answer_validator().map_err(|error| {
        fail(
            "",
            "requiredAnswerValue",
            error.to_string(),
            DefinitionErrorKind::Setup,
        )
    })?;
    let optional = canonical
        .get("optional")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let validator = jsonschema::options()
        .with_draft(Draft::Draft202012)
        .should_validate_formats(true)
        .offline()
        .with_registry(&registry)
        .with_pattern_options(PatternOptions::fancy_regex().backtrack_limit(10_000))
        .with_base_uri(BASE)
        .build(&canonical)
        .map_err(|e| {
            fail(
                &remap(e.schema_path().as_str()),
                e.kind().keyword(),
                e.to_string(),
                DefinitionErrorKind::InvalidSchema,
            )
        })?;
    Ok(QuestionSchema {
        canonical,
        validator,
        required_answer,
        optional,
        aliases,
    })
}

pub type CompiledQuestions = BTreeMap<String, Arc<QuestionSchema>>;

pub(crate) fn compile_map(document: &Value) -> Result<CompiledQuestions, schema::Error> {
    let mut result = BTreeMap::new();
    for (id, value) in document
        .get("questions")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        let compiled = compile(value).map_err(|mut e| {
            if e.kind == DefinitionErrorKind::Setup {
                return schema::Error::Setup {
                    message: e.message,
                    detail: None,
                };
            }
            let prefix = format!("/questions/{}", escape(id));
            e.path = format!("{prefix}{}", e.path);
            if let DefinitionErrorKind::AliasConflict { canonical_path } = &mut e.kind {
                *canonical_path = format!("{prefix}{canonical_path}");
            }
            schema::Error::Content(Box::new(schema::Violation {
                instance_path: e.path.clone(),
                schema_path: e.path.clone(),
                keyword: e.keyword.clone(),
                message: e.message.clone(),
                kind: schema::ViolationKind::QuestionDefinition(Box::new(e)),
            }))
        })?;
        result.insert(id.clone(), Arc::new(compiled));
    }
    Ok(result)
}
