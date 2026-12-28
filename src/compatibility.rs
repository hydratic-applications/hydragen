//! Offline compatibility interpretation. The maintained schema owns all syntax;
//! this module extracts validated components and evaluates SemVer precedence.

use std::cmp::Ordering;
use std::fmt;
use std::sync::OnceLock;

use serde_json::Value;

use crate::diagnostic_text::display;
use crate::layer_manifest::schema;

/// The executable's package identity, never a runtime-configurable override.
pub const RUNNING_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Schema(schema::Error),
    Unsupported {
        requirement: String,
        running: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Schema(source) => source.fmt(formatter),
            Self::Unsupported {
                requirement,
                running,
            } => write!(
                formatter,
                "The layer does not declare support for Hydragen {} (hydragen: {}).",
                display(running),
                display(requirement)
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Schema(source) => Some(source),
            Self::Unsupported { .. } => None,
        }
    }
}

impl From<schema::Error> for Error {
    fn from(source: schema::Error) -> Self {
        Self::Schema(source)
    }
}

fn setup(message: impl Into<String>) -> schema::Error {
    schema::Error::Setup {
        message: message.into(),
        detail: None,
    }
}

/// Validated precedence components. Numeric components deliberately remain digit
/// strings: SemVer imposes no machine-integer limit. Build metadata is not precedence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version<'a> {
    core: [&'a str; 3],
    prerelease: Option<&'a str>,
}

impl<'a> Version<'a> {
    pub fn parse(text: &'a str) -> Result<Self, schema::Error> {
        schema::validate_definition("exactVersion", &Value::String(text.to_owned()))?;
        Self::extract(text)
    }

    fn extract(text: &'a str) -> Result<Self, schema::Error> {
        let precedence = text.split_once('+').map_or(text, |(version, _)| version);
        let (core, prerelease) = precedence
            .split_once('-')
            .map_or((precedence, None), |(core, pre)| (core, Some(pre)));
        let mut components = core.split('.');
        let core = [components.next(), components.next(), components.next()];
        match core {
            [Some(major), Some(minor), Some(patch)] if components.next().is_none() => Ok(Self {
                core: [major, minor, patch],
                prerelease,
            }),
            _ => Err(setup(
                "The maintained version schema no longer guarantees three version components",
            )),
        }
    }
}

fn digits(left: &str, right: &str) -> Ordering {
    left.len().cmp(&right.len()).then_with(|| left.cmp(right))
}

impl Ord for Version<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        for (left, right) in self.core.iter().zip(other.core.iter()) {
            let order = digits(left, right);
            if order != Ordering::Equal {
                return order;
            }
        }
        match (self.prerelease, other.prerelease) {
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
            (Some(left), Some(right)) => {
                let mut left = left.split('.');
                let mut right = right.split('.');
                loop {
                    let order = match (left.next(), right.next()) {
                        (None, None) => return Ordering::Equal,
                        (None, Some(_)) => return Ordering::Less,
                        (Some(_), None) => return Ordering::Greater,
                        (Some(left), Some(right)) => {
                            match (
                                left.bytes().all(|byte| byte.is_ascii_digit()),
                                right.bytes().all(|byte| byte.is_ascii_digit()),
                            ) {
                                (true, true) => digits(left, right),
                                (true, false) => Ordering::Less,
                                (false, true) => Ordering::Greater,
                                (false, false) => left.cmp(right),
                            }
                        }
                    };
                    if order != Ordering::Equal {
                        return order;
                    }
                }
            }
        }
    }
}

impl PartialOrd for Version<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Requirement<'a> {
    Exact(Version<'a>),
    Bounded {
        lower: Version<'a>,
        upper: Version<'a>,
    },
}

impl<'a> Requirement<'a> {
    /// Content-only validation: syntax and ordered bounds, not running-version support.
    pub fn parse(text: &'a str) -> Result<Self, schema::Error> {
        schema::validate_definition("compatibility", &Value::String(text.to_owned()))?;
        if let Some(exact) = text.strip_prefix('=') {
            return Ok(Self::Exact(Version::parse(exact)?));
        }
        let (lower, upper) = text
            .strip_prefix(">=")
            .and_then(|range| range.split_once(' '))
            .and_then(|(lower, rest)| {
                // Consume only the already-validated clause separator, never
                // normalize the declaration or decide acceptance by trimming.
                rest.trim_start_matches(' ')
                    .strip_prefix('<')
                    .map(|upper| (lower, upper))
            })
            .ok_or_else(|| {
                setup("The maintained compatibility schema no longer guarantees extractable bounds")
            })?;
        for endpoint in [lower, upper] {
            schema::validate_definition("releaseVersion", &Value::String(endpoint.to_owned()))?;
        }
        let lower = Version::extract(lower)?;
        let upper = Version::extract(upper)?;
        if lower >= upper {
            return Err(schema::Error::Content(Box::new(schema::Violation {
                instance_path: "/hydragen".into(),
                schema_path: "/$defs/compatibility".into(),
                keyword: "orderedBounds".into(),
                message: "The inclusive lower bound must precede the exclusive upper bound.".into(),
                kind: schema::ViolationKind::CompatibilityBounds,
            })));
        }
        Ok(Self::Bounded { lower, upper })
    }

    pub fn matches(&self, version: &Version<'_>) -> bool {
        match self {
            Self::Exact(exact) => exact == version,
            Self::Bounded { lower, upper } => {
                version.prerelease.is_none() && lower <= version && version < upper
            }
        }
    }
}

struct Runtime {
    version: Version<'static>,
    init_requirement: String,
}

static RUNTIME: OnceLock<Result<Runtime, schema::Error>> = OnceLock::new();

fn runtime() -> Result<&'static Runtime, schema::Error> {
    RUNTIME
        .get_or_init(|| {
            schema::ensure_ready()?;
            let version = Version::parse(RUNNING_VERSION).map_err(|error| {
                setup(format!(
                    "Could not interpret the executable's package version: {error}"
                ))
            })?;
            let init_requirement = default_for_version(RUNNING_VERSION)?;
            Ok(Runtime {
                version,
                init_requirement,
            })
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// Prepare bundled schema and build identity before operational discovery or prompts.
pub fn ensure_ready() -> Result<(), schema::Error> {
    runtime().map(|_| ())
}

/// The same generated baseline is used by guided, flag-only, and library init.
pub fn init_requirement() -> Result<&'static str, schema::Error> {
    runtime().map(|runtime| runtime.init_requirement.as_str())
}

fn increment(component: &str) -> String {
    let mut bytes = component.as_bytes().to_vec();
    for byte in bytes.iter_mut().rev() {
        if *byte != b'9' {
            *byte += 1;
            return String::from_utf8(bytes).expect("validated ASCII digits");
        }
        *byte = b'0';
    }
    bytes.insert(0, b'1');
    String::from_utf8(bytes).expect("validated ASCII digits")
}

// Pure generation also exercises future stable builds without a production override.
fn default_for_version(text: &str) -> Result<String, schema::Error> {
    let version = Version::parse(text).map_err(|error| {
        setup(format!(
            "Could not interpret the executable's package version: {error}"
        ))
    })?;
    let requirement = if version.core[0] == "0" || version.prerelease.is_some() {
        format!("={text}")
    } else {
        format!(
            ">={} <{}.0.0",
            version.core.join("."),
            increment(version.core[0])
        )
    };
    let parsed = Requirement::parse(&requirement).map_err(|error| {
        setup(format!(
            "Could not generate the executable's compatibility baseline: {error}"
        ))
    })?;
    if !parsed.matches(&version) {
        return Err(setup(
            "The generated compatibility baseline excludes the executable",
        ));
    }
    Ok(requirement)
}

/// Early operational eligibility only. No metadata interpretation, source-question
/// compilation, normalization, filesystem access, or network access occurs here.
pub fn check_document(document: &Value) -> Result<(), Error> {
    let runtime = runtime()?;
    schema::validate_definition("compatibilityEnvelope", document)?;
    let text = document["hydragen"]
        .as_str()
        .ok_or_else(|| setup("Validated 'hydragen' declaration cannot be extracted as a string"))?;
    if !Requirement::parse(text)?.matches(&runtime.version) {
        return Err(Error::Unsupported {
            requirement: text.to_owned(),
            running: RUNNING_VERSION.to_owned(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn syntax_and_order_are_schema_backed_without_normalization() {
        for valid in [
            "=0.1.0",
            "=1.0.0-rc.1+build.007",
            ">=0.0.0 <1.0.0",
            ">=1.4.2   <3.0.0",
        ] {
            Requirement::parse(valid).unwrap();
        }
        for invalid in [
            "",
            "1.2.3",
            "=1",
            "=1.2",
            "=v1.2.3",
            "=01.2.3",
            "=1.02.3",
            "=1.2.03",
            "=1.2.3-01",
            "=1.2.3-a..b",
            "=1.2.3+",
            "=1.2.3\n",
            " =1.2.3",
            "=1.2.3 ",
            "^1.2.3",
            "~1.2.3",
            "*",
            "latest",
            ">=1.2.3<2.0.0",
            ">=1.2.3\t<2.0.0",
            ">=1.2.3\n<2.0.0",
            ">=1.2.3 \u{a0}<2.0.0",
            ">=1.2.3 <2.0.0 ",
            ">=1.2.3-rc.1 <2.0.0",
            ">=1.2.3 <2.0.0+build",
            ">=1.2.3, <2.0.0",
            "=1.2.3 || =2.0.0",
            ">=2.0.0 <2.0.0",
            ">=3.0.0 <2.0.0",
        ] {
            assert!(
                matches!(Requirement::parse(invalid), Err(schema::Error::Content(_))),
                "{invalid:?}"
            );
        }
        for invalid in [Value::Null, json!(1), json!([]), json!({})] {
            assert!(check_document(&json!({"hydragen": invalid})).is_err());
        }
    }

    #[test]
    fn precedence_matches_semver_with_unbounded_numbers_and_ignored_builds() {
        let ordered = [
            "0.9.9",
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-beta.2",
            "1.0.0-beta.11",
            "1.0.0-rc.1",
            "1.0.0",
            "1.0.10",
            "1.0.100000000000000000000000000000000",
            "1.10.0",
            "2.0.0",
            "999999999999999999999999999999999.0.0",
        ];
        for pair in ordered.windows(2) {
            assert!(
                Version::parse(pair[0]).unwrap() < Version::parse(pair[1]).unwrap(),
                "{pair:?}"
            );
        }
        assert!(
            Version::parse("1.0.0-99999999999999999999999999999999").unwrap()
                < Version::parse("1.0.0-100000000000000000000000000000000").unwrap()
        );
        for (requirement, version, expected) in [
            ("=1.4.2+build.7", "1.4.2+build.8", true),
            ("=1.0.0-rc.1", "1.0.0-rc.1+local", true),
            ("=1.0.0-rc.1", "1.0.0-rc.2", false),
            ("=1.0.0-rc.1", "1.0.0", false),
            (">=1.4.2 <2.0.0", "1.4.2", true),
            (">=1.4.2 <2.0.0", "1.4.1", false),
            (">=1.4.2 <2.0.0", "2.0.0", false),
            (">=1.4.2 <2.0.0", "1.5.0-beta.1", false),
            (">=1.4.2  <3.0.0", "2.9.0+build", true),
        ] {
            assert_eq!(
                Requirement::parse(requirement)
                    .unwrap()
                    .matches(&Version::parse(version).unwrap()),
                expected
            );
        }
    }

    #[test]
    fn generated_defaults_cover_development_prerelease_stable_and_unbounded_next_major() {
        for (version, expected) in [
            ("0.4.2", "=0.4.2"),
            ("0.4.2+build.7", "=0.4.2+build.7"),
            ("1.0.0-rc.1", "=1.0.0-rc.1"),
            ("2.0.0-beta.1+build.7", "=2.0.0-beta.1+build.7"),
            ("1.4.2+build.7", ">=1.4.2 <2.0.0"),
            ("2.1.0", ">=2.1.0 <3.0.0"),
            (
                "999999999999999999999999999999.8.7",
                ">=999999999999999999999999999999.8.7 <1000000000000000000000000000000.0.0",
            ),
        ] {
            assert_eq!(default_for_version(version).unwrap(), expected);
        }
        for invalid in ["1.2", "01.2.3", "1.2.3\n"] {
            assert!(matches!(
                default_for_version(invalid),
                Err(schema::Error::Setup { .. })
            ));
        }
        ensure_ready().unwrap();
        assert_eq!(
            init_requirement().unwrap(),
            default_for_version(RUNNING_VERSION).unwrap()
        );
    }
}
