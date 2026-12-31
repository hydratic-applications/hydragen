//! Structural, offline README recognition and message-only refresh.
//!
//! CommonMark establishes Markdown destinations and reference definitions;
//! html5gum establishes HTML attribute-value spans. Raw spans are proved against
//! the interpreted URL before editing. This module performs no insertion or I/O.
//! HTML uses an explicitly balanced subset rather than pretending a tokenizer is
//! a browser tree builder. Ambiguous/malformed structures require manual repair.

use std::{
    collections::{HashMap, HashSet},
    fmt,
    ops::Range,
};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use html5gum::{
    Span, Tokenizer,
    emitters::callback::{CallbackEmitter, CallbackEvent},
};
use pulldown_cmark::{Event, LinkType, Options, Parser, Tag, TagEnd};
use url::Url;

use super::source_spans::{self, Encoding};
use super::{DESTINATION, ICON, LABEL, PublicSourceUrl, Style};

pub const MAX_SOURCE_BYTES: usize = 1024 * 1024;
pub const MAX_HTML_DEPTH: usize = 64;
pub const MAX_TOKENS: usize = 100_000;
/// Aggregate bytes examined while locating/mapping destinations. This also
/// bounds adversarial repeated candidate delimiters inside one Markdown image.
pub const MAX_MAPPING_BYTES: usize = 8 * MAX_SOURCE_BYTES;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    StoredText,
    Dynamic {
        format: crate::LayerManifestFormat,
        source: PublicSourceUrl,
    },
}

/// Byte offsets always refer to the original UTF-8 source, including CRLF and
/// entities. A reference image's URL/message spans point into its definition,
/// not its use site. Occurrences are ordered by the image's physical position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Occurrence {
    pub mode: Mode,
    pub image_url: Url,
    pub destination: Url,
    pub declaration: Option<String>,
    pub style: Style,
    pub image_span: Range<usize>,
    pub url_span: Range<usize>,
    pub message_span: Option<Range<usize>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resource {
    SourceBytes,
    HtmlDepth,
    Tokens,
    MappingWork,
    ReferenceExpansion,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Conflict {
    SourceMapping,
    SharedReference,
    DuplicateReference,
    DuplicateAttribute,
    HtmlStructure,
    Identity,
    CandidateProof,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Badge(super::Error),
    Resource(Resource),
    Conflict(Conflict),
    Missing,
    Ambiguous { count: usize },
    DynamicOnly,
    Mismatch { expected: String, actual: String },
}

impl From<super::Error> for Error {
    fn from(error: super::Error) -> Self {
        Self::Badge(error)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Badge(error) => error.fmt(formatter),
            Self::Resource(Resource::SourceBytes) =>
                formatter.write_str("The README exceeds the 1 MiB source limit."),
            Self::Resource(Resource::HtmlDepth) =>
                formatter.write_str("The README exceeds the supported HTML nesting limit of 64."),
            Self::Resource(Resource::Tokens) =>
                formatter.write_str("The README exceeds the 100,000 structural-token limit."),
            Self::Resource(Resource::MappingWork) =>
                formatter.write_str("The README requires more than 8 MiB of aggregate destination mapping; simplify the badge destination syntax."),
            Self::Resource(Resource::ReferenceExpansion) =>
                formatter.write_str("The README exceeds the Markdown parser's reference-expansion budget; reduce repeated large references."),
            Self::Conflict(Conflict::SourceMapping) =>
                formatter.write_str("The badge URL cannot be mapped unambiguously to its original source bytes; use a plain encoded destination."),
            Self::Conflict(Conflict::SharedReference) =>
                formatter.write_str("The badge image reference is shared with another use; give the badge its own reference before refreshing."),
            Self::Conflict(Conflict::DuplicateReference) =>
                formatter.write_str("The README has duplicate reference definitions; make the badge references unambiguous before continuing."),
            Self::Conflict(Conflict::DuplicateAttribute) =>
                formatter.write_str("The README contains an HTML tag with duplicate attributes; remove the duplicates before continuing."),
            Self::Conflict(Conflict::HtmlStructure) =>
                formatter.write_str("The README contains unsupported or unbalanced HTML; use balanced ordinary HTML around the badge."),
            Self::Conflict(Conflict::Identity) =>
                formatter.write_str("A linked Hydragen badge has conflicting artwork, presentation, or source parameters; review the badge URL manually."),
            Self::Conflict(Conflict::CandidateProof) =>
                formatter.write_str("The proposed badge refresh could not be proved to preserve the badge and unrelated source; no candidate was accepted."),
            Self::Missing =>
                formatter.write_str("No linked Hydragen support badge was found outside code, comments, and front matter."),
            Self::Ambiguous { count } =>
                write!(formatter, "Found {count} linked Hydragen support badges; keep one unambiguous target before checking or refreshing."),
            Self::DynamicOnly =>
                formatter.write_str("This badge reads a dynamic public source; stored-text checking and refresh do not apply."),
            Self::Mismatch { expected, actual } => write!(
                formatter,
                "The badge declares {} but the layer declares {}; refresh the stored-text badge.",
                crate::diagnostic_text::display(actual),
                crate::diagnostic_text::display(expected),
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Badge(error) => Some(error),
            _ => None,
        }
    }
}

/// A complete candidate, not a write operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refresh {
    Unchanged,
    Candidate(String),
}

pub(super) struct Budget {
    tokens: usize,
    mapping_bytes: usize,
}

impl Budget {
    pub(super) fn token(&mut self) -> Result<(), Error> {
        self.tokens += 1;
        if self.tokens > MAX_TOKENS {
            Err(Error::Resource(Resource::Tokens))
        } else {
            Ok(())
        }
    }

    pub(super) fn mapping(&mut self, bytes: usize) -> Result<(), Error> {
        self.mapping_bytes = self.mapping_bytes.saturating_add(bytes);
        if self.mapping_bytes > MAX_MAPPING_BYTES {
            Err(Error::Resource(Resource::MappingWork))
        } else {
            Ok(())
        }
    }
}

fn options() -> Options {
    Options::ENABLE_YAML_STYLE_METADATA_BLOCKS | Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS
}

#[derive(Clone)]
struct Image {
    interpreted: String,
    span: Range<usize>,
    definition: Option<Range<usize>>,
    attribute: Option<Range<usize>>,
}

type DefinitionId = (usize, usize);
type LinkContext = (String, Option<DefinitionId>);

enum ActionKind {
    LinkStart {
        destination: String,
        definition: Option<DefinitionId>,
    },
    LinkEnd,
    Image(Image),
    HtmlStart(HtmlTag),
    HtmlEnd(String),
}

struct Action {
    position: usize,
    kind: ActionKind,
}

struct MarkdownActions {
    actions: Vec<Action>,
    html: String,
    uses: HashMap<DefinitionId, usize>,
    duplicates: HashSet<DefinitionId>,
}

#[derive(Default)]
struct Attribute {
    value: String,
    span: Option<Range<usize>>,
}

#[derive(Default)]
struct HtmlTag {
    name: String,
    attributes: HashMap<String, Attribute>,
    span: Range<usize>,
    self_closing: bool,
}

/// Tokenize only source spans CommonMark classified as HTML, with other bytes
/// masked in place. One continuous tokenizer preserves script/style state across
/// adjacent Markdown events; physical offsets never change.
fn html_actions(masked: &str, budget: &mut Budget) -> Result<Vec<Action>, Error> {
    let mut pending: Option<HtmlTag> = None;
    let mut last_attribute = None;
    let mut emitter = CallbackEmitter::new(|event: CallbackEvent<'_>, span: Span<usize>| {
        if let Err(error) = budget.token() {
            return Some(Err(error));
        }
        let action = match event {
            CallbackEvent::OpenStartTag { name } => {
                pending = Some(HtmlTag {
                    name: String::from_utf8_lossy(name).into_owned(),
                    span: span.start..span.end,
                    ..HtmlTag::default()
                });
                last_attribute = None;
                None
            }
            CallbackEvent::AttributeName { name } => {
                if let Some(tag) = pending.as_mut() {
                    let name = String::from_utf8_lossy(name).into_owned();
                    if tag
                        .attributes
                        .insert(name.clone(), Attribute::default())
                        .is_some()
                    {
                        return Some(Err(Error::Conflict(Conflict::DuplicateAttribute)));
                    }
                    last_attribute = Some(name);
                }
                None
            }
            CallbackEvent::AttributeValue { value } => {
                if let (Some(tag), Some(name)) = (pending.as_mut(), last_attribute.as_ref()) {
                    let attribute = tag.attributes.get_mut(name).expect("observed attribute");
                    attribute.value = String::from_utf8_lossy(value).into_owned();
                    attribute.span = Some(span.start..span.end);
                }
                None
            }
            CallbackEvent::CloseStartTag { self_closing } => {
                let Some(mut tag) = pending.take() else {
                    return Some(Err(Error::Conflict(Conflict::HtmlStructure)));
                };
                tag.span.end = span.end;
                tag.self_closing = self_closing;
                Some(Action {
                    position: tag.span.start,
                    kind: ActionKind::HtmlStart(tag),
                })
            }
            CallbackEvent::EndTag { name } => Some(Action {
                position: span.start,
                kind: ActionKind::HtmlEnd(String::from_utf8_lossy(name).into_owned()),
            }),
            // HTML permits these characters in the tokenized value even though
            // their unquoted spelling is a conformance error. Real-parser value
            // agreement and candidate reparse still govern editing.
            CallbackEvent::Error(
                html5gum::Error::UnexpectedCharacterInUnquotedAttributeValue
                | html5gum::Error::UnknownNamedCharacterReference,
            ) => None,
            CallbackEvent::Error(_) => return Some(Err(Error::Conflict(Conflict::HtmlStructure))),
            _ => None,
        };
        action.map(Ok)
    });
    emitter.naively_switch_states(true);
    let mut actions = Vec::new();
    for result in Tokenizer::new_with_emitter(masked, emitter) {
        let action = result.map_err(|_| Error::Conflict(Conflict::HtmlStructure))??;
        actions.push(action);
    }
    if pending.is_some() {
        return Err(Error::Conflict(Conflict::HtmlStructure));
    }
    Ok(actions)
}

fn mask(span: Range<usize>, bytes: &mut [u8]) {
    for byte in &mut bytes[span] {
        if *byte != b'\r' && *byte != b'\n' {
            *byte = b' ';
        }
    }
}

fn markdown_actions(source: &str, budget: &mut Budget) -> Result<MarkdownActions, Error> {
    let parser = Parser::new_ext(source, options());
    let mut second_source = source.as_bytes().to_vec();
    for (_, definition) in parser.reference_definitions().iter() {
        mask(definition.span.clone(), &mut second_source);
    }
    let second_source = String::from_utf8(second_source).expect("masked complete UTF-8 spans");
    // A second first pass with the accepted definitions hidden reveals duplicate
    // definitions. No line-oriented URL search or independent reference grammar.
    let second_parser = Parser::new_ext(&second_source, options());
    let duplicates = second_parser
        .reference_definitions()
        .iter()
        .filter_map(|(label, _)| {
            parser
                .reference_definitions()
                .get(label)
                .map(|definition| (definition.span.start, definition.span.end))
        })
        .collect();
    let mut actions = Vec::new();
    let mut html = source.as_bytes().to_vec();
    mask(0..html.len(), &mut html);
    let mut excluded = 0usize;
    let mut image_depth = 0usize;
    let mut uses = HashMap::new();
    let mut reference_expansion = 0usize;
    let mut events = parser.into_offset_iter();
    while let Some((event, span)) = events.next() {
        budget.token()?;
        match event {
            Event::Start(Tag::CodeBlock(_) | Tag::MetadataBlock(_)) => {
                excluded += 1;
            }
            Event::End(TagEnd::CodeBlock | TagEnd::MetadataBlock(_)) => {
                excluded = excluded.saturating_sub(1);
            }
            _ if excluded != 0 => {}
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                id,
                title,
            }) => {
                let referenced = !matches!(
                    link_type,
                    LinkType::Inline | LinkType::Autolink | LinkType::Email
                );
                let mut reference_definition = None;
                if referenced {
                    reference_expansion += dest_url.len() + title.len();
                    if let Some(definition) = events.reference_definitions().get(id.as_ref()) {
                        reference_definition = Some((definition.span.start, definition.span.end));
                        *uses
                            .entry((definition.span.start, definition.span.end))
                            .or_insert(0) += 1;
                    }
                }
                // Links in image descriptions still resolve references and
                // consume parser fuel, even though they cannot enclose badges.
                // Account for those uses above, but never create link context.
                if image_depth == 0 {
                    actions.push(Action {
                        position: span.start,
                        kind: ActionKind::LinkStart {
                            destination: dest_url.into_string(),
                            definition: reference_definition,
                        },
                    });
                }
            }
            Event::End(TagEnd::Link) if image_depth == 0 => actions.push(Action {
                position: span.end,
                kind: ActionKind::LinkEnd,
            }),
            Event::Start(Tag::Image {
                link_type,
                dest_url,
                id,
                title,
            }) => {
                let definition = if matches!(link_type, LinkType::Inline) {
                    None
                } else {
                    events
                        .reference_definitions()
                        .get(id.as_ref())
                        .map(|definition| definition.span.clone())
                };
                if let Some(definition) = definition.as_ref() {
                    reference_expansion += dest_url.len() + title.len();
                    *uses.entry((definition.start, definition.end)).or_insert(0) += 1;
                }
                if image_depth == 0 {
                    actions.push(Action {
                        position: span.start,
                        kind: ActionKind::Image(Image {
                            interpreted: dest_url.into_string(),
                            span,
                            definition,
                            attribute: None,
                        }),
                    });
                }
                image_depth += 1;
            }
            Event::End(TagEnd::Image) => {
                image_depth = image_depth.saturating_sub(1);
            }
            Event::Html(_) | Event::InlineHtml(_) if image_depth == 0 => {
                html[span.clone()].copy_from_slice(&source.as_bytes()[span])
            }
            _ => {}
        }
        if reference_expansion >= source.len().max(100_000) {
            return Err(Error::Resource(Resource::ReferenceExpansion));
        }
    }
    Ok(MarkdownActions {
        actions,
        html: String::from_utf8(html).expect("whole parser spans"),
        uses,
        duplicates,
    })
}

fn official(destination: &str) -> Option<Url> {
    let url = super::parse_url(destination).ok()?;
    if url.as_str() == DESTINATION || url.as_str() == format!("{DESTINATION}/") {
        Some(url)
    } else {
        None
    }
}

fn query_value(url: &Url, key: &str) -> Option<String> {
    url.query_pairs()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.into_owned())
}

fn message_range(interpreted: &str) -> Result<Range<usize>, Error> {
    let query_start = interpreted
        .find('?')
        .ok_or(Error::Conflict(Conflict::SourceMapping))?
        + 1;
    let query_end = interpreted[query_start..]
        .find('#')
        .map_or(interpreted.len(), |end| query_start + end);
    let mut offset = query_start;
    let mut result = None;
    for pair in interpreted[query_start..query_end].split('&') {
        if let Some((key, _)) = pair.split_once('=') {
            let decoded = url::form_urlencoded::parse(format!("{key}=").as_bytes())
                .next()
                .map(|(key, _)| key.into_owned());
            if decoded.as_deref() == Some("message") {
                if result.is_some() {
                    return Err(Error::Conflict(Conflict::SourceMapping));
                }
                result = Some(offset + key.len() + 1..offset + pair.len());
            }
        }
        offset += pair.len() + 1;
    }
    result.ok_or(Error::Conflict(Conflict::SourceMapping))
}

fn occurrence(
    source: &str,
    image: Image,
    destination: Url,
    uses: &HashMap<DefinitionId, usize>,
    duplicates: &HashSet<DefinitionId>,
    budget: &mut Budget,
) -> Result<Option<Occurrence>, Error> {
    if image.interpreted.len() > super::MAX_URL_BYTES {
        return Err(super::Error::Resource(super::ResourceLimit::UrlBytes).into());
    }
    let Ok(preliminary) = Url::parse(&image.interpreted) else {
        return Ok(None);
    };
    if preliminary.scheme() != "https" || preliminary.host_str() != Some("img.shields.io") {
        return Ok(None);
    }
    let url = match super::parse_url(&image.interpreted) {
        Ok(url) => url,
        Err(error) => return Err(error.into()),
    };
    if url.scheme() != "https" || url.host_str() != Some("img.shields.io") {
        return Ok(None);
    }
    let format = match url.path() {
        "/static/v1" => None,
        "/badge/dynamic/yaml" => Some(crate::LayerManifestFormat::Yaml),
        "/badge/dynamic/toml" => Some(crate::LayerManifestFormat::Toml),
        "/badge/dynamic/json" => Some(crate::LayerManifestFormat::Json),
        _ => return Ok(None),
    };
    if query_value(&url, "label").as_deref() != Some(LABEL) {
        return Ok(None);
    }
    if !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
        || url.port().is_some()
    {
        return Err(Error::Conflict(Conflict::Identity));
    }
    let style = match query_value(&url, "style") {
        Some(style) => Style::parse(&style).ok_or(Error::Conflict(Conflict::Identity))?,
        None => Style::default(),
    };
    let logo = query_value(&url, "logo").ok_or(Error::Conflict(Conflict::Identity))?;
    let valid_logo = logo
        .strip_prefix("data:image/svg+xml;base64,")
        .and_then(|encoded| STANDARD.decode(encoded).ok())
        .is_some_and(|bytes| bytes == ICON);
    if !valid_logo || query_value(&url, "logoColor").is_some() {
        return Err(Error::Conflict(Conflict::Identity));
    }
    let (mode, declaration) = if let Some(format) = format {
        if query_value(&url, "message").is_some()
            || query_value(&url, "query").as_deref() != Some("$.hydragen")
        {
            return Err(Error::Conflict(Conflict::Identity));
        }
        let source = query_value(&url, "url").ok_or(Error::Conflict(Conflict::Identity))?;
        (
            Mode::Dynamic {
                format,
                source: PublicSourceUrl::parse_shape(&source)?,
            },
            None,
        )
    } else {
        if query_value(&url, "url").is_some() || query_value(&url, "query").is_some() {
            return Err(Error::Conflict(Conflict::Identity));
        }
        let declaration =
            query_value(&url, "message").ok_or(Error::Conflict(Conflict::Identity))?;
        super::stored_text(&declaration, style)?;
        (Mode::StoredText, Some(declaration))
    };
    if let Some(definition) = image.definition.as_ref() {
        if duplicates.contains(&(definition.start, definition.end)) {
            return Err(Error::Conflict(Conflict::DuplicateReference));
        }
        if uses.get(&(definition.start, definition.end)).copied() != Some(1) {
            return Err(Error::Conflict(Conflict::SharedReference));
        }
    }
    let (url_span, mapped) = if let Some(attribute) = image.attribute {
        let mapped = source_spans::map(source, attribute.clone(), Encoding::Html, budget)?;
        if mapped.text != image.interpreted {
            return Err(Error::Conflict(Conflict::SourceMapping));
        }
        (attribute, mapped)
    } else {
        source_spans::markdown(
            source,
            image
                .definition
                .clone()
                .unwrap_or_else(|| image.span.clone()),
            image.definition.is_some(),
            &image.interpreted,
            budget,
        )?
    };
    let message_span = if declaration.is_some() {
        Some(mapped.physical(message_range(&mapped.text)?)?)
    } else {
        None
    };
    Ok(Some(Occurrence {
        mode,
        image_url: url,
        destination,
        declaration,
        style,
        image_span: image.span,
        url_span,
        message_span,
    }))
}

fn void(name: &str) -> bool {
    matches!(
        name,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

fn excluded(name: &str) -> bool {
    matches!(
        name,
        "script" | "style" | "code" | "pre" | "textarea" | "title"
    )
}

fn phrasing(name: &str) -> bool {
    matches!(
        name,
        "a" | "span"
            | "b"
            | "strong"
            | "em"
            | "i"
            | "s"
            | "del"
            | "small"
            | "sub"
            | "sup"
            | "kbd"
            | "samp"
            | "code"
            | "img"
            | "br"
    )
}

fn heading(name: &str) -> bool {
    matches!(name, "h1" | "h2" | "h3" | "h4" | "h5" | "h6")
}

fn supported_html(name: &str) -> bool {
    phrasing(name)
        || heading(name)
        || matches!(
            name,
            "div"
                | "p"
                | "center"
                | "blockquote"
                | "details"
                | "summary"
                | "section"
                | "header"
                | "footer"
                | "main"
                | "article"
                | "aside"
                | "figure"
                | "figcaption"
                | "ul"
                | "ol"
                | "li"
                | "hr"
                | "pre"
                | "script"
                | "style"
                | "textarea"
                | "title"
        )
}

/// Find real linked support badges anywhere in a README (not insertion positions).
/// Shared image definitions, duplicate references, and unsafe HTML are explicit
/// conflicts. Missing targets are represented by an empty successful scan.
///
/// Supported HTML is balanced ordinary README containers, headings, phrasing
/// tags, lists, details, and linked `img` elements without `srcset`. Table/form/
/// foreign/custom parsing contexts and implicit closing are deliberately refused:
/// a tokenizer alone cannot prove the browser's anchor/image relationship there.
pub fn scan(source: &str) -> Result<Vec<Occurrence>, Error> {
    if source.len() > MAX_SOURCE_BYTES {
        return Err(Error::Resource(Resource::SourceBytes));
    }
    let mut budget = Budget {
        tokens: 0,
        mapping_bytes: 0,
    };
    let MarkdownActions {
        mut actions,
        html,
        uses,
        duplicates,
    } = markdown_actions(source, &mut budget)?;
    actions.extend(html_actions(&html, &mut budget)?);
    actions.sort_by_key(|action| action.position);
    let mut stack: Vec<(String, Option<String>)> = Vec::new();
    let mut markdown_link: Option<LinkContext> = None;
    let mut result = Vec::new();
    for action in actions {
        let hidden = stack.iter().any(|(name, _)| excluded(name));
        match action.kind {
            ActionKind::LinkStart {
                destination,
                definition,
            } if !hidden => {
                if markdown_link.is_some() || stack.iter().any(|(name, _)| name == "a") {
                    return Err(Error::Conflict(Conflict::HtmlStructure));
                }
                markdown_link = Some((destination, definition));
            }
            ActionKind::LinkEnd if !hidden => {
                markdown_link = None;
            }
            ActionKind::Image(image) if !hidden => {
                let destination = markdown_link
                    .as_ref()
                    .map(|(destination, _)| destination.as_str())
                    .or_else(|| {
                        stack.iter().rev().find_map(|(name, destination)| {
                            if name == "a" {
                                destination.as_deref()
                            } else {
                                None
                            }
                        })
                    });
                if let Some(destination) = destination.and_then(official) {
                    if let Some(badge) =
                        occurrence(source, image, destination, &uses, &duplicates, &mut budget)?
                    {
                        if markdown_link
                            .as_ref()
                            .and_then(|(_, definition)| *definition)
                            .is_some_and(|definition| duplicates.contains(&definition))
                        {
                            return Err(Error::Conflict(Conflict::DuplicateReference));
                        }
                        result.push(badge);
                    }
                }
            }
            ActionKind::HtmlStart(tag) => {
                if !supported_html(&tag.name)
                    || (stack.iter().any(|(name, _)| name == "p" || heading(name))
                        && !phrasing(&tag.name))
                    || (tag.name == "li"
                        && !stack
                            .last()
                            .is_some_and(|(name, _)| name == "ul" || name == "ol"))
                    || (stack
                        .last()
                        .is_some_and(|(name, _)| name == "ul" || name == "ol")
                        && tag.name != "li")
                {
                    return Err(Error::Conflict(Conflict::HtmlStructure));
                }
                if tag.name == "img" && !hidden {
                    let destination = markdown_link
                        .as_ref()
                        .map(|(destination, _)| destination.as_str())
                        .or_else(|| {
                            stack.iter().rev().find_map(|(name, destination)| {
                                if name == "a" {
                                    destination.as_deref()
                                } else {
                                    None
                                }
                            })
                        });
                    if let Some(destination) = destination.and_then(official) {
                        if tag.attributes.contains_key("srcset") {
                            return Err(Error::Conflict(Conflict::Identity));
                        }
                        if let Some(attribute) = tag
                            .attributes
                            .get("src")
                            .filter(|attribute| !attribute.value.is_empty())
                        {
                            let span = attribute
                                .span
                                .clone()
                                .ok_or(Error::Conflict(Conflict::SourceMapping))?;
                            let image = Image {
                                interpreted: attribute.value.clone(),
                                span: tag.span.clone(),
                                definition: None,
                                attribute: Some(span),
                            };
                            if let Some(badge) = occurrence(
                                source,
                                image,
                                destination,
                                &uses,
                                &duplicates,
                                &mut budget,
                            )? {
                                if markdown_link
                                    .as_ref()
                                    .and_then(|(_, definition)| *definition)
                                    .is_some_and(|definition| duplicates.contains(&definition))
                                {
                                    return Err(Error::Conflict(Conflict::DuplicateReference));
                                }
                                result.push(badge);
                            }
                        }
                    }
                }
                if !void(&tag.name) {
                    if tag.self_closing {
                        return Err(Error::Conflict(Conflict::HtmlStructure));
                    }
                    if tag.name == "a"
                        && (markdown_link.is_some() || stack.iter().any(|(name, _)| name == "a"))
                    {
                        return Err(Error::Conflict(Conflict::HtmlStructure));
                    }
                    if stack.len() >= MAX_HTML_DEPTH {
                        return Err(Error::Resource(Resource::HtmlDepth));
                    }
                    let destination = tag
                        .attributes
                        .get("href")
                        .map(|attribute| attribute.value.clone());
                    stack.push((tag.name, destination));
                }
            }
            ActionKind::HtmlEnd(name) => {
                if stack.pop().is_none_or(|(open, _)| open != name) {
                    return Err(Error::Conflict(Conflict::HtmlStructure));
                }
            }
            _ => {}
        }
    }
    if !stack.is_empty() || markdown_link.is_some() {
        return Err(Error::Conflict(Conflict::HtmlStructure));
    }
    Ok(result)
}

fn unique(source: &str) -> Result<Occurrence, Error> {
    let mut occurrences = scan(source)?;
    if occurrences.is_empty() {
        return Err(Error::Missing);
    }
    if occurrences.len() != 1 {
        return Err(Error::Ambiguous {
            count: occurrences.len(),
        });
    }
    let occurrence = occurrences.remove(0);
    if !matches!(occurrence.mode, Mode::StoredText) {
        return Err(Error::DynamicOnly);
    }
    Ok(occurrence)
}

pub fn check_stored(source: &str, declaration: &str) -> Result<(), Error> {
    super::stored_text(declaration, Style::default())?;
    let occurrence = unique(source)?;
    let actual = occurrence
        .declaration
        .expect("unique stored-text occurrence");
    if actual == declaration {
        Ok(())
    } else {
        Err(Error::Mismatch {
            expected: declaration.into(),
            actual,
        })
    }
}

fn other_parameters(url: &Url) -> Vec<(String, String)> {
    url.query_pairs()
        .filter(|(key, _)| key != "message")
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect()
}

/// Produce a candidate only after a fresh structural scan proves one identical
/// stored-text badge, the exact new declaration, and unchanged other parameters.
/// Prefix/suffix byte proof preserves query order, delimiters/entities, quotes,
/// reference titles, CRLF, and every unrelated UTF-8 byte.
pub fn refresh_stored(source: &str, declaration: &str) -> Result<Refresh, Error> {
    let encoded = super::stored_text(declaration, Style::default())?;
    let before = unique(source)?;
    if before.declaration.as_deref() == Some(declaration) {
        return Ok(Refresh::Unchanged);
    }
    let span = before
        .message_span
        .clone()
        .ok_or(Error::Conflict(Conflict::SourceMapping))?;
    let replacement = &encoded.as_str()[message_range(encoded.as_str())?];
    let length = source.len() - span.len() + replacement.len();
    if length > MAX_SOURCE_BYTES {
        return Err(Error::Resource(Resource::SourceBytes));
    }
    let mut candidate = String::with_capacity(length);
    candidate.push_str(&source[..span.start]);
    candidate.push_str(replacement);
    candidate.push_str(&source[span.end..]);
    let after = unique(&candidate).map_err(|error| match error {
        Error::Resource(_) | Error::Badge(super::Error::Resource(_)) => error,
        _ => Error::Conflict(Conflict::CandidateProof),
    })?;
    if before.mode != after.mode
        || before.style != after.style
        || before.destination != after.destination
        || before.image_url.origin() != after.image_url.origin()
        || before.image_url.path() != after.image_url.path()
        || other_parameters(&before.image_url) != other_parameters(&after.image_url)
        || after.declaration.as_deref() != Some(declaration)
        || after.message_span != Some(span.start..span.start + replacement.len())
        || candidate[..span.start] != source[..span.start]
        || candidate[span.start + replacement.len()..] != source[span.end..]
    {
        return Err(Error::Conflict(Conflict::CandidateProof));
    }
    Ok(Refresh::Candidate(candidate))
}
