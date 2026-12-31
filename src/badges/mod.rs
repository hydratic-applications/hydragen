//! Pure support-badge URL construction. No filesystem, network, or running-version
//! eligibility checks occur here. Dynamic source publicity and ref correctness
//! must be established by the caller, not inferred from a URL's shape.

use std::{collections::HashSet, fmt};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use url::Url;

use crate::{LayerManifestFormat, compatibility::Requirement, layer_manifest::schema};

pub mod enforcement;
pub mod files;
pub mod install;
pub mod placement;
pub mod readme;
pub mod service;
mod source_spans;
pub mod title;
pub mod workflow;

pub const DESTINATION: &str = "https://github.com/hydratic-applications/hydragen";
pub const LABEL: &str = "Hydragen";
pub const ALT_TEXT: &str = "Declared Hydragen support";
pub const BACKGROUND: &str = "20262e";
pub const ICON: &[u8] = include_bytes!("../../docs/assets/hydragen-icon.svg");
pub const MAX_URL_BYTES: usize = 64 * 1024;
pub const MAX_QUERY_PAIRS: usize = 32;

/// Native Shields styles. ForTheBadge uppercases the displayed label and message,
/// including case-sensitive prerelease identifiers. Social retains its native
/// light layout; neither style changes the supplied icon bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Flat,
    FlatSquare,
    Plastic,
    ForTheBadge,
    Social,
}

impl Style {
    /// Interpret only a supported native Shields style.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|style| style.as_str() == text)
    }

    pub const ALL: [Self; 5] = [
        Self::Flat,
        Self::FlatSquare,
        Self::Plastic,
        Self::ForTheBadge,
        Self::Social,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Flat => "flat",
            Self::FlatSquare => "flat-square",
            Self::Plastic => "plastic",
            Self::ForTheBadge => "for-the-badge",
            Self::Social => "social",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResourceLimit {
    UrlBytes,
    QueryPairs,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeliveryError {
    InvalidUrl,
    UnsafeSource,
    UnsupportedDynamicFormat,
    DuplicateQueryKey(String),
    InvalidQueryEncoding,
}

/// Declaration content failures and bundled-schema setup failures are distinct
/// from delivery/resource refusals; none of the latter changes schema validity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Content(Box<schema::Violation>),
    Association(Box<schema::AssociationError>),
    Setup(schema::Error),
    Delivery(DeliveryError),
    Resource(ResourceLimit),
}

impl From<schema::Error> for Error {
    fn from(error: schema::Error) -> Self {
        match error {
            schema::Error::Content(violation) => Self::Content(violation),
            schema::Error::Association(error) => Self::Association(error),
            error @ schema::Error::Setup { .. } => Self::Setup(error),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Content(violation) => write!(
                formatter,
                "The badge declaration is invalid: {}",
                crate::diagnostic_text::display(&violation.message)
            ),
            Self::Setup(error) => error.fmt(formatter),
            Self::Association(error) => error.fmt(formatter),
            Self::Delivery(DeliveryError::InvalidUrl) => {
                formatter.write_str("The badge URL is not a valid encoded URL.")
            }
            Self::Delivery(DeliveryError::UnsafeSource) => formatter
                .write_str("The badge source URL does not have a supported safe HTTPS shape."),
            Self::Delivery(DeliveryError::UnsupportedDynamicFormat) => formatter.write_str(
                "JSONC does not support native dynamic badge delivery; use a stored-text badge.",
            ),
            Self::Delivery(DeliveryError::DuplicateQueryKey(key)) => write!(
                formatter,
                "The badge URL repeats the {} query parameter; keep only one value.",
                crate::diagnostic_text::display(key)
            ),
            Self::Delivery(DeliveryError::InvalidQueryEncoding) => formatter.write_str(
                "The badge URL contains invalid percent encoding or non-UTF-8 query data.",
            ),
            Self::Resource(ResourceLimit::UrlBytes) => {
                formatter.write_str("The encoded badge URL exceeds the 64 KiB delivery limit.")
            }
            Self::Resource(ResourceLimit::QueryPairs) => {
                formatter.write_str("The badge URL exceeds the 32-query-pair delivery limit.")
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Setup(error) => Some(error),
            Self::Association(error) => Some(error.as_ref()),
            _ => None,
        }
    }
}

fn bounded(text: &str) -> Result<(), Error> {
    if text.len() > MAX_URL_BYTES {
        Err(Error::Resource(ResourceLimit::UrlBytes))
    } else {
        Ok(())
    }
}

/// Parse with bounded allocation and strict percent escapes. This is a structural
/// helper, not badge recognition: callers must still check identity and route.
/// Query pairs remain available in their original order. Duplicate identity, presentation, message,
/// and source keys are refused even when their percent-encoded spellings differ.
pub fn parse_url(text: &str) -> Result<Url, Error> {
    bounded(text)?;
    if !text.is_ascii()
        || text
            .bytes()
            .any(|byte| byte.is_ascii_control() || byte == b' ' || byte == b'\\')
    {
        return Err(Error::Delivery(DeliveryError::InvalidUrl));
    }
    for (offset, byte) in text.bytes().enumerate() {
        if byte == b'%' {
            let suffix = &text.as_bytes()[offset + 1..];
            if suffix.len() < 2 || !suffix[..2].iter().all(u8::is_ascii_hexdigit) {
                return Err(Error::Delivery(DeliveryError::InvalidQueryEncoding));
            }
        }
    }
    let url = Url::parse(text).map_err(|_| Error::Delivery(DeliveryError::InvalidUrl))?;
    bounded(url.as_str())?;
    let mut seen = HashSet::new();
    for (index, (key, value)) in url.query_pairs().enumerate() {
        if index >= MAX_QUERY_PAIRS {
            return Err(Error::Resource(ResourceLimit::QueryPairs));
        }
        if key.contains('\u{fffd}') || value.contains('\u{fffd}') {
            return Err(Error::Delivery(DeliveryError::InvalidQueryEncoding));
        }
        if matches!(
            key.as_ref(),
            "label"
                | "message"
                | "url"
                | "source"
                | "query"
                | "logo"
                | "style"
                | "color"
                | "labelColor"
                | "logoColor"
                | "link"
        ) && !seen.insert(key.to_string())
        {
            return Err(Error::Delivery(DeliveryError::DuplicateQueryKey(
                key.into_owned(),
            )));
        }
    }
    Ok(url)
}

/// A bounded HTTPS source with no userinfo, fragment, non-default port, or literal
/// IP address. This validates shape only, not anonymous availability, ownership,
/// repository/ref identity, or absence of secrets in arbitrary path/query data.
/// The URL library normalizes an explicit HTTPS port 443 to the default port.
/// The caller must supply a public raw URL, never a private or signed access URL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicSourceUrl(Url);

impl PublicSourceUrl {
    pub fn parse_shape(text: &str) -> Result<Self, Error> {
        let url = parse_url(text)?;
        let host = url.host_str().unwrap_or_default();
        // URL parsing normalizes dot segments; do not let that hide a different
        // caller-supplied source path. Encoded dots are conservatively refused.
        let raw_path = text
            .split_once("://")
            .and_then(|(_, rest)| rest.find('/').map(|offset| &rest[offset..]))
            .unwrap_or("/")
            .split(['?', '#'])
            .next()
            .unwrap_or("/");
        let unsafe_path = raw_path.to_ascii_lowercase().contains("%2e")
            || raw_path
                .split('/')
                .any(|segment| segment == "." || segment == "..")
            || url::form_urlencoded::parse(raw_path.as_bytes()).any(|(key, value)| {
                key.chars().chain(value.chars()).any(|character| {
                    character.is_control() || character == '\\' || character == '\u{fffd}'
                })
            });
        let sensitive_query = url.query_pairs().any(|(key, value)| {
            if key.chars().chain(value.chars()).any(char::is_control) {
                return true;
            }
            let key = key.to_ascii_lowercase();
            key.contains("token")
                || key.contains("signature")
                || key.contains("credential")
                || key == "authorization"
                || key == "sig"
                || key == "key"
                || key.starts_with("x-amz-")
                || key.starts_with("x-goog-")
        });
        if url.scheme() != "https"
            || !url.username().is_empty()
            || url.password().is_some()
            || url.fragment().is_some()
            || url.port().is_some()
            || !matches!(url.host(), Some(url::Host::Domain(_)))
            || !host.contains('.')
            || host.ends_with('.')
            || host.ends_with(".localhost")
            || host.ends_with(".local")
            || unsafe_path
            || sensitive_query
        {
            return Err(Error::Delivery(DeliveryError::UnsafeSource));
        }
        Ok(Self(url))
    }

    pub fn as_url(&self) -> &Url {
        &self.0
    }
}

/// Complete image target, with a fixed trusted destination and descriptive alt
/// text supplied separately for Markdown/HTML serializers to escape as needed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadgeUrl(Url);

impl BadgeUrl {
    pub fn as_url(&self) -> &Url {
        &self.0
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

fn finish(mut url: Url, style: Style) -> Result<BadgeUrl, Error> {
    let logo = format!("data:image/svg+xml;base64,{}", STANDARD.encode(ICON));
    url.query_pairs_mut()
        .append_pair("label", LABEL)
        .append_pair("style", style.as_str())
        .append_pair("labelColor", BACKGROUND)
        .append_pair("color", BACKGROUND)
        .append_pair("logo", &logo);
    // form_urlencoded serializes spaces as '+'. Use explicit percent escapes so
    // raw spans are unambiguous to Markdown/HTML consumers as well as Shields.
    let encoded = url.as_str().replace('+', "%20");
    Ok(BadgeUrl(parse_url(&encoded)?))
}

/// Encode a schema-validated complete declaration unchanged. This deliberately
/// does not ask whether it includes the executing Hydragen version.
pub fn stored_text(declaration: &str, style: Style) -> Result<BadgeUrl, Error> {
    bounded(declaration)?;
    Requirement::parse(declaration)?;
    let mut url = Url::parse("https://img.shields.io/static/v1").expect("constant Shields URL");
    url.query_pairs_mut().append_pair("message", declaration);
    finish(url, style)
}

/// Select only native supported dynamic routes. JSONC is a delivery error, never
/// silently treated as strict JSON or switched to stored-text mode.
pub fn public_dynamic(
    format: LayerManifestFormat,
    source: &PublicSourceUrl,
    style: Style,
) -> Result<BadgeUrl, Error> {
    let route = match format {
        LayerManifestFormat::Yaml | LayerManifestFormat::Yml => "yaml",
        LayerManifestFormat::Toml => "toml",
        LayerManifestFormat::Json => "json",
        LayerManifestFormat::Jsonc => {
            return Err(Error::Delivery(DeliveryError::UnsupportedDynamicFormat));
        }
    };
    let mut url = Url::parse(&format!("https://img.shields.io/badge/dynamic/{route}"))
        .expect("constant Shields route");
    url.query_pairs_mut()
        .append_pair("url", source.as_url().as_str())
        .append_pair("query", "$.hydragen");
    finish(url, style)
}
