//! Pure README placement plans. These values grant no filesystem or remote
//! authority. Global badge reconciliation precedes the deliberately small intro
//! grammar. Ordinary uncertainty yields a snippet; an explicitly requested narrow
//! projection still proves byte/structure preservation, not introductory layout.

use std::{fmt, ops::Range};

use html5gum::{
    Span, Tokenizer,
    emitters::callback::{CallbackEmitter, CallbackEvent},
};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use url::Url;

use super::{ALT_TEXT, DESTINATION, Style, readme};

pub const MAX_WORK_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_EVENTS: usize = 100_000;
pub const MAX_PASSES: usize = 4;

pub enum ReadmeInput<'a> {
    Missing {
        title: Option<&'a str>,
        layer_name: &'a str,
    },
    Existing(&'a str),
}

pub struct Request<'a> {
    pub declaration: &'a str,
    pub mode: readme::Mode,
}

/// Content-level permission only, never filesystem or manual-handoff authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlacementAuthority {
    AutomaticOnly,
    TryAddingAnyway,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectionPolicy {
    BeforeOpeningRootBlockquote,
}

/// Advisory shape evidence only: no candidate, insertion permission, or promise
/// that a later explicitly authorised projection will pass preparation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TryOffer {
    policy: ProjectionPolicy,
    reason: ManualReason,
}

impl TryOffer {
    pub fn policy(&self) -> ProjectionPolicy {
        self.policy
    }

    pub fn reason(&self) -> ManualReason {
        self.reason
    }
}

/// Facts the caller must disclose before executing a best-effort replacement.
/// This is not a consent token or a claim of verified introductory presentation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectionDisclosure {
    policy: ProjectionPolicy,
    reason: ManualReason,
    native_eol: &'static str,
    snippet: Snippet,
}

impl ProjectionDisclosure {
    pub fn policy(&self) -> ProjectionPolicy {
        self.policy
    }
    pub fn reason(&self) -> ManualReason {
        self.reason
    }
    pub fn native_eol(&self) -> &'static str {
        self.native_eol
    }
    pub fn snippet(&self) -> &Snippet {
        &self.snippet
    }
    pub fn duplicate_risk(&self) -> bool {
        true
    }
}

/// One fixed, proved byte insertion with deliberately unverified presentation.
/// Callers cannot supply their own range, replacement, or candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectedInsertion {
    replacement: String,
    candidate: String,
    disclosure: ProjectionDisclosure,
}

impl ProjectedInsertion {
    pub fn range(&self) -> Range<usize> {
        0..0
    }
    pub fn replacement(&self) -> &str {
        &self.replacement
    }
    pub fn candidate(&self) -> &str {
        &self.candidate
    }
    pub fn snippet(&self) -> &Snippet {
        self.disclosure.snippet()
    }
    pub fn style(&self) -> Style {
        Style::Flat
    }
    pub fn reason(&self) -> ManualReason {
        self.disclosure.reason()
    }
    pub fn policy(&self) -> ProjectionPolicy {
        self.disclosure.policy()
    }
    pub fn native_eol(&self) -> &'static str {
        self.disclosure.native_eol()
    }
    pub fn disclosure(&self) -> &ProjectionDisclosure {
        &self.disclosure
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snippet {
    pub markdown: String,
    pub html: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditKind {
    Insert,
    Refresh,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub kind: EditKind,
    pub range: Range<usize>,
    pub replacement: String,
    pub candidate: String,
    pub snippet: Snippet,
    pub style: Style,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManualReason {
    /// Global recognition was incomplete. This does not assert badge absence.
    IncompleteRecognition,
    UnsupportedIntroduction,
    MixedLineEndings,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plan {
    Current {
        style: Style,
        snippet: Snippet,
    },
    Create {
        candidate: String,
        style: Style,
        snippet: Snippet,
    },
    Edit(Edit),
    BestEffort(ProjectedInsertion),
    Manual {
        reason: ManualReason,
        style: Style,
        snippet: Snippet,
        try_offer: Option<TryOffer>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resource {
    WorkBytes,
    Events,
    Passes,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Badge(super::Error),
    Recognition(readme::Error),
    Resource(Resource),
    InvalidTitle,
    ModeConflict,
    SourceConflict,
    Proof,
}

impl From<super::Error> for Error {
    fn from(error: super::Error) -> Self {
        Self::Badge(error)
    }
}

impl From<readme::Error> for Error {
    fn from(error: readme::Error) -> Self {
        Self::Recognition(error)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Badge(error) => error.fmt(f),
            Self::Recognition(error) => error.fmt(f),
            Self::Resource(Resource::WorkBytes) => f.write_str("README placement exceeds its 16 MiB aggregate source-work limit."),
            Self::Resource(Resource::Events) => f.write_str("README placement exceeds its 100,000 additional structural-event limit."),
            Self::Resource(Resource::Passes) => f.write_str("README placement exceeds its four structural-parser-pass limit."),
            Self::InvalidTitle => f.write_str("Supply a non-blank single-line title without control characters."),
            Self::ModeConflict => f.write_str("The existing Hydragen badge uses a different delivery mode or format; review it rather than inserting or retargeting a badge."),
            Self::SourceConflict => f.write_str("The existing dynamic Hydragen badge points to a different source; review it rather than silently retargeting it."),
            Self::Proof => f.write_str("The proposed README placement could not be proved to preserve existing content and structure; no edit was accepted."),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Badge(error) => Some(error),
            Self::Recognition(error) => Some(error),
            _ => None,
        }
    }
}

#[derive(Default)]
struct Work {
    bytes: usize,
    events: usize,
    passes: usize,
}

impl Work {
    fn bytes(&mut self, count: usize) -> Result<(), Error> {
        self.bytes = self.bytes.saturating_add(count);
        if self.bytes > MAX_WORK_BYTES {
            Err(Error::Resource(Resource::WorkBytes))
        } else {
            Ok(())
        }
    }
    fn event(&mut self) -> Result<(), Error> {
        self.events += 1;
        if self.events > MAX_EVENTS {
            Err(Error::Resource(Resource::Events))
        } else {
            Ok(())
        }
    }
    fn pass(&mut self, bytes: usize) -> Result<(), Error> {
        self.passes += 1;
        if self.passes > MAX_PASSES {
            return Err(Error::Resource(Resource::Passes));
        }
        self.bytes(bytes)
    }
}

fn html_escape(text: &str) -> String {
    let mut result = String::new();
    for character in text.chars() {
        match character {
            '&' => result.push_str("&amp;"),
            '"' => result.push_str("&quot;"),
            '\'' => result.push_str("&#39;"),
            '<' => result.push_str("&lt;"),
            '>' => result.push_str("&gt;"),
            _ => result.push(character),
        }
    }
    result
}

fn snippet(request: &Request<'_>, style: Style, work: &mut Work) -> Result<Snippet, Error> {
    let image = match &request.mode {
        readme::Mode::StoredText => super::stored_text(request.declaration, style)?,
        readme::Mode::Dynamic { format, source } => super::public_dynamic(*format, source, style)?,
    };
    work.bytes(image.as_str().len() * 3 + ALT_TEXT.len() * 2 + DESTINATION.len() * 2)?;
    let markdown = format!("[![{ALT_TEXT}]({})]({DESTINATION})", image.as_str());
    let html = format!(
        "<a href=\"{DESTINATION}\"><img src=\"{}\" alt=\"{ALT_TEXT}\"></a>",
        html_escape(image.as_str())
    );
    work.bytes(markdown.len() + html.len())?;
    Ok(Snippet { markdown, html })
}

fn format_identity(format: crate::LayerManifestFormat) -> crate::LayerManifestFormat {
    if format == crate::LayerManifestFormat::Yml {
        crate::LayerManifestFormat::Yaml
    } else {
        format
    }
}

/// Only URI-equivalent escape spelling is normalized: unreserved ASCII and hex
/// case. Reserved escapes remain escapes; a ref containing %2F is not a slash.
/// Query order and literal '+' remain significant for arbitrary source servers.
fn uri_identity(url: &Url, work: &mut Work) -> Result<String, Error> {
    let bytes = url.as_str().as_bytes();
    work.bytes(bytes.len() * 2)?;
    let mut output = String::with_capacity(bytes.len());
    let mut offset = 0;
    while offset < bytes.len() {
        if bytes[offset] == b'%' && offset + 2 < bytes.len() {
            let hex = &url.as_str()[offset + 1..offset + 3];
            let byte = u8::from_str_radix(hex, 16).map_err(|_| Error::Proof)?;
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                output.push(byte as char);
            } else {
                output.push('%');
                output.push((bytes[offset + 1] as char).to_ascii_uppercase());
                output.push((bytes[offset + 2] as char).to_ascii_uppercase());
            }
            offset += 3;
        } else {
            output.push(bytes[offset] as char);
            offset += 1;
        }
    }
    Ok(output)
}

fn require_mode(
    actual: &readme::Mode,
    expected: &readme::Mode,
    work: &mut Work,
) -> Result<(), Error> {
    match (actual, expected) {
        (readme::Mode::StoredText, readme::Mode::StoredText) => Ok(()),
        (
            readme::Mode::Dynamic {
                format: a,
                source: x,
            },
            readme::Mode::Dynamic {
                format: b,
                source: y,
            },
        ) => {
            if format_identity(*a) != format_identity(*b) {
                return Err(Error::ModeConflict);
            }
            if uri_identity(x.as_url(), work)? != uri_identity(y.as_url(), work)? {
                return Err(Error::SourceConflict);
            }
            Ok(())
        }
        _ => Err(Error::ModeConflict),
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Root,
    Md(Tag<'static>),
    Atom(Event<'static>),
    Html {
        name: String,
        attributes: Vec<(String, String)>,
    },
    HtmlText(String),
    Comment(String),
}

struct Node {
    kind: Kind,
    span: Range<usize>,
    open_end: usize,
    parent: Option<usize>,
    children: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Definition {
    span: Range<usize>,
    label: String,
    destination: String,
    title: Option<String>,
}

struct Document {
    nodes: Vec<Node>,
    definitions: Vec<Definition>,
    eol: Option<&'static str>,
}

enum Token {
    Open(Kind, Range<usize>),
    CloseMd(TagEnd),
    CloseHtml(String),
    Leaf(Kind, Range<usize>),
}

struct Positioned {
    position: usize,
    priority: u8,
    token: Token,
}

fn is_void(name: &str) -> bool {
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

fn structural_options() -> Options {
    Options::ENABLE_YAML_STYLE_METADATA_BLOCKS | Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS
}

fn semantic_bytes(event: &Event<'_>) -> usize {
    match event {
        Event::Start(
            Tag::Link {
                dest_url,
                title,
                id,
                ..
            }
            | Tag::Image {
                dest_url,
                title,
                id,
                ..
            },
        ) => dest_url.len() + title.len() + id.len(),
        Event::Text(text)
        | Event::Code(text)
        | Event::Html(text)
        | Event::InlineHtml(text)
        | Event::InlineMath(text)
        | Event::DisplayMath(text) => text.len(),
        Event::Start(Tag::Heading {
            id, classes, attrs, ..
        }) => {
            id.as_ref().map_or(0, |id| id.len())
                + classes.iter().map(|class| class.len()).sum::<usize>()
                + attrs
                    .iter()
                    .map(|(key, value)| key.len() + value.as_ref().map_or(0, |value| value.len()))
                    .sum::<usize>()
        }
        Event::Start(Tag::CodeBlock(pulldown_cmark::CodeBlockKind::Fenced(info))) => info.len(),
        _ => 0,
    }
}

fn kind_bytes(kind: &Kind) -> usize {
    match kind {
        Kind::Root => 0,
        Kind::Md(tag) => match tag {
            Tag::Link {
                dest_url,
                title,
                id,
                ..
            }
            | Tag::Image {
                dest_url,
                title,
                id,
                ..
            } => dest_url.len() + title.len() + id.len(),
            Tag::Heading {
                id, classes, attrs, ..
            } => {
                id.as_ref().map_or(0, |id| id.len())
                    + classes.iter().map(|class| class.len()).sum::<usize>()
                    + attrs
                        .iter()
                        .map(|(key, value)| {
                            key.len() + value.as_ref().map_or(0, |value| value.len())
                        })
                        .sum::<usize>()
            }
            Tag::CodeBlock(pulldown_cmark::CodeBlockKind::Fenced(info)) => info.len(),
            _ => 0,
        },
        Kind::Atom(event) => semantic_bytes(event),
        Kind::Html { name, attributes } => {
            name.len()
                + attributes
                    .iter()
                    .map(|(key, value)| key.len() + value.len())
                    .sum::<usize>()
        }
        Kind::HtmlText(text) | Kind::Comment(text) => text.len(),
    }
}

enum ParseFailure {
    Fatal(Error),
    Structure,
}
impl From<Error> for ParseFailure {
    fn from(error: Error) -> Self {
        Self::Fatal(error)
    }
}

fn document(source: &str, work: &mut Work) -> Result<Document, ParseFailure> {
    work.pass(source.len())?;
    let parser = Parser::new_ext(source, structural_options());
    let mut definitions = Vec::new();
    for (label, definition) in parser.reference_definitions().iter() {
        work.event()?;
        work.bytes(
            label.len()
                + definition.dest.len()
                + definition.title.as_ref().map_or(0, |title| title.len()),
        )?;
        definitions.push(Definition {
            span: definition.span.clone(),
            label: label.to_owned(),
            destination: definition.dest.to_string(),
            title: definition.title.as_ref().map(ToString::to_string),
        });
    }
    definitions.sort_by_key(|definition| definition.span.start);
    work.bytes(source.len())?;
    let mut masked = vec![b' '; source.len()];
    let mut lf = false;
    let mut crlf = false;
    let mut bare_cr = false;
    for (offset, byte) in source.bytes().enumerate() {
        if byte == b'\n' {
            if offset > 0 && source.as_bytes()[offset - 1] == b'\r' {
                crlf = true;
            } else {
                lf = true;
            }
            masked[offset] = byte;
        } else if byte == b'\r' {
            if source.as_bytes().get(offset + 1) != Some(&b'\n') {
                bare_cr = true;
            }
            masked[offset] = byte;
        }
    }
    let eol = if bare_cr || (lf && crlf) {
        None
    } else if crlf {
        Some("\r\n")
    } else {
        Some("\n")
    };
    let mut tokens = Vec::new();
    let mut image_depth = 0usize;
    for (event, span) in parser.into_offset_iter() {
        work.event()?;
        work.bytes(span.len())?;
        work.bytes(semantic_bytes(&event))?;
        match event {
            Event::Start(Tag::HtmlBlock) | Event::End(TagEnd::HtmlBlock) => {}
            Event::Start(tag) => {
                if matches!(tag, Tag::Image { .. }) {
                    image_depth += 1;
                }
                tokens.push(Positioned {
                    position: span.start,
                    priority: 2,
                    token: Token::Open(Kind::Md(tag.into_static()), span),
                });
            }
            Event::End(tag) => {
                if tag == TagEnd::Image {
                    image_depth = image_depth.saturating_sub(1);
                }
                tokens.push(Positioned {
                    position: span.end,
                    priority: 1,
                    token: Token::CloseMd(tag),
                });
            }
            Event::Html(_) | Event::InlineHtml(_) if image_depth == 0 => {
                work.bytes(span.len())?;
                masked[span.clone()].copy_from_slice(&source.as_bytes()[span]);
            }
            event => tokens.push(Positioned {
                position: span.start,
                priority: 4,
                token: Token::Leaf(Kind::Atom(event.into_static()), span),
            }),
        }
    }
    let masked = String::from_utf8(masked).map_err(|_| ParseFailure::Structure)?;
    work.pass(source.len())?;
    let mut pending: Option<(String, Vec<(String, String)>, usize)> = None;
    let mut attribute: Option<usize> = None;
    let mut emitter = CallbackEmitter::new(|event: CallbackEvent<'_>, span: Span<usize>| {
        if let Err(error) = work.event() {
            return Some(Err(ParseFailure::Fatal(error)));
        }
        let result: Result<Option<Positioned>, ParseFailure> = (|| {
            Ok(match event {
                CallbackEvent::OpenStartTag { name } => {
                    work.bytes(name.len())?;
                    pending = Some((
                        String::from_utf8_lossy(name).into_owned(),
                        Vec::new(),
                        span.start,
                    ));
                    attribute = None;
                    None
                }
                CallbackEvent::AttributeName { name } => {
                    if let Some((_, attributes, _)) = pending.as_mut() {
                        work.bytes(name.len())?;
                        attributes
                            .push((String::from_utf8_lossy(name).into_owned(), String::new()));
                        attribute = Some(attributes.len() - 1);
                    }
                    None
                }
                CallbackEvent::AttributeValue { value } => {
                    if let (Some((_, attributes, _)), Some(index)) = (pending.as_mut(), attribute) {
                        work.bytes(value.len())?;
                        attributes[index].1 = String::from_utf8_lossy(value).into_owned();
                    }
                    None
                }
                CallbackEvent::CloseStartTag { .. } => {
                    let (name, mut attributes, start) =
                        pending.take().ok_or(ParseFailure::Structure)?;
                    attributes.sort();
                    let leaf = is_void(&name);
                    let kind = Kind::Html { name, attributes };
                    Some(Positioned {
                        position: start,
                        priority: 3,
                        token: if leaf {
                            Token::Leaf(kind, start..span.end)
                        } else {
                            Token::Open(kind, start..span.end)
                        },
                    })
                }
                CallbackEvent::EndTag { name } => {
                    work.bytes(name.len())?;
                    Some(Positioned {
                        position: span.end,
                        priority: 0,
                        token: Token::CloseHtml(String::from_utf8_lossy(name).into_owned()),
                    })
                }
                CallbackEvent::String { value } => {
                    work.bytes(value.len() + span.end.saturating_sub(span.start))?;
                    let raw = masked
                        .get(span.start..span.end)
                        .ok_or(ParseFailure::Structure)?;
                    let trimmed = raw.trim_matches(|c: char| c.is_ascii_whitespace());
                    if trimmed.is_empty() {
                        None
                    } else {
                        let start = span.start + raw.len()
                            - raw
                                .trim_start_matches(|c: char| c.is_ascii_whitespace())
                                .len();
                        let end = start + trimmed.len();
                        let value = String::from_utf8_lossy(value)
                            .trim_matches(|c: char| c.is_ascii_whitespace())
                            .to_owned();
                        Some(Positioned {
                            position: start,
                            priority: 4,
                            token: Token::Leaf(Kind::HtmlText(value), start..end),
                        })
                    }
                }
                CallbackEvent::Comment { value } => {
                    work.bytes(value.len())?;
                    Some(Positioned {
                        position: span.start,
                        priority: 4,
                        token: Token::Leaf(
                            Kind::Comment(String::from_utf8_lossy(value).into_owned()),
                            span.start..span.end,
                        ),
                    })
                }
                CallbackEvent::Error(
                    html5gum::Error::UnexpectedCharacterInUnquotedAttributeValue
                    | html5gum::Error::UnknownNamedCharacterReference,
                ) => None,
                CallbackEvent::Error(_) => return Err(ParseFailure::Structure),
                CallbackEvent::Doctype { .. } | CallbackEvent::ProcessingInstruction { .. } => {
                    return Err(ParseFailure::Structure);
                }
            })
        })();
        match result {
            Ok(value) => value.map(Ok),
            Err(error) => Some(Err(error)),
        }
    });
    emitter.naively_switch_states(true);
    for token in Tokenizer::new_with_emitter(masked.as_str(), emitter) {
        tokens.push(token.map_err(|_| ParseFailure::Structure)??);
    }
    tokens.sort_by_key(|token| (token.position, token.priority));
    let mut nodes = vec![Node {
        kind: Kind::Root,
        span: 0..source.len(),
        open_end: 0,
        parent: None,
        children: Vec::new(),
    }];
    let mut stack = vec![0usize];
    for positioned in tokens {
        match positioned.token {
            Token::Open(kind, span) | Token::Leaf(kind, span) => {
                let open = matches!(kind, Kind::Md(_))
                    || matches!(&kind, Kind::Html { name, .. } if !is_void(name));
                let parent = *stack.last().ok_or(ParseFailure::Structure)?;
                let index = nodes.len();
                nodes.push(Node {
                    kind,
                    open_end: span.end,
                    span,
                    parent: Some(parent),
                    children: Vec::new(),
                });
                nodes[parent].children.push(index);
                if open {
                    stack.push(index);
                }
            }
            Token::CloseMd(end) => {
                let index = stack
                    .pop()
                    .filter(|index| *index != 0)
                    .ok_or(ParseFailure::Structure)?;
                if !matches!(&nodes[index].kind, Kind::Md(tag) if tag.to_end() == end) {
                    return Err(ParseFailure::Structure);
                }
            }
            Token::CloseHtml(name) => {
                let index = stack
                    .pop()
                    .filter(|index| *index != 0)
                    .ok_or(ParseFailure::Structure)?;
                if !matches!(&nodes[index].kind, Kind::Html { name: open, .. } if *open == name) {
                    return Err(ParseFailure::Structure);
                }
                nodes[index].span.end = positioned.position;
            }
        }
    }
    if stack != [0] {
        return Err(ParseFailure::Structure);
    }
    Ok(Document {
        nodes,
        definitions,
        eol,
    })
}

fn trivia(node: &Node) -> bool {
    matches!(&node.kind, Kind::Comment(_))
        || matches!(&node.kind, Kind::Atom(Event::Text(text)) if text.chars().all(char::is_whitespace))
        || matches!(&node.kind, Kind::HtmlText(text) if text.chars().all(char::is_whitespace))
}

fn html_name(node: &Node, expected: &str) -> bool {
    matches!(&node.kind, Kind::Html { name, .. } if name == expected)
}

fn h1(node: &Node) -> bool {
    matches!(
        &node.kind,
        Kind::Md(Tag::Heading {
            level: HeadingLevel::H1,
            ..
        })
    ) || html_name(node, "h1")
}

fn attribute<'a>(node: &'a Node, expected: &str) -> Option<&'a str> {
    match &node.kind {
        Kind::Html { attributes, .. } => attributes
            .iter()
            .find(|(name, _)| name == expected)
            .map(|(_, value)| value.as_str()),
        _ => None,
    }
}

fn is_link(node: &Node) -> bool {
    matches!(&node.kind, Kind::Md(Tag::Link { .. })) || html_name(node, "a")
}

fn image_source(node: &Node) -> Option<&str> {
    match &node.kind {
        Kind::Md(Tag::Image { dest_url, .. }) => Some(dest_url.as_ref()),
        Kind::Html { name, .. } if name == "img" && attribute(node, "srcset").is_none() => {
            attribute(node, "src")
        }
        _ => None,
    }
}

fn image_only(
    document: &Document,
    index: usize,
    sources: &mut Vec<String>,
    work: &mut Work,
) -> Result<bool, Error> {
    let node = &document.nodes[index];
    if let Some(source) = image_source(node) {
        work.bytes(source.len() * 2)?;
        sources.push(source.to_owned());
        return Ok(true);
    }
    if trivia(node) {
        return Ok(true);
    }
    if matches!(&node.kind, Kind::Md(Tag::Paragraph)) {
        for child in &node.children {
            if !image_only(document, *child, sources, work)? {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    Ok(false)
}

fn linked_group(
    document: &Document,
    index: usize,
    links: &mut Vec<usize>,
    sources: &mut Vec<String>,
    work: &mut Work,
) -> Result<bool, Error> {
    work.event()?;
    let node = &document.nodes[index];
    if trivia(node)
        || html_name(node, "br")
        || matches!(&node.kind, Kind::Atom(Event::SoftBreak | Event::HardBreak))
    {
        return Ok(true);
    }
    if is_link(node) {
        let old = sources.len();
        for child in &node.children {
            if !image_only(document, *child, sources, work)? {
                return Ok(false);
            }
        }
        if sources.len() == old {
            return Ok(false);
        }
        links.push(index);
        return Ok(true);
    }
    if html_name(node, "p")
        || html_name(node, "div")
        || matches!(&node.kind, Kind::Md(Tag::Paragraph))
    {
        for child in &node.children {
            if !linked_group(document, *child, links, sources, work)? {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    Ok(false)
}

fn infer_style(sources: &[String], work: &mut Work) -> Result<Style, Error> {
    let mut styles = Vec::new();
    let mut uncertain = false;
    for source in sources {
        work.bytes(source.len())?;
        if source.len() > super::MAX_URL_BYTES {
            return Err(super::Error::Resource(super::ResourceLimit::UrlBytes).into());
        }
        let Ok(url) = Url::parse(source) else {
            continue;
        };
        if url.scheme() != "https" || url.host_str() != Some("img.shields.io") {
            continue;
        }
        match super::parse_url(source) {
            Ok(url) => {
                let style = url
                    .query_pairs()
                    .find(|(name, _)| name == "style")
                    .map_or(Some(Style::Flat), |(_, value)| Style::parse(&value));
                if let Some(style) = style {
                    if !styles.contains(&style) {
                        styles.push(style);
                    }
                } else {
                    uncertain = true;
                }
            }
            Err(error @ super::Error::Resource(_)) => return Err(error.into()),
            Err(_) => uncertain = true,
        }
    }
    Ok(if !uncertain && styles.len() == 1 {
        styles[0]
    } else {
        Style::Flat
    })
}

struct Intro {
    title: Option<usize>,
    scope: usize,
    fallback: usize,
    links: Vec<usize>,
    sources: Vec<String>,
}

fn ordinary_markdown_prose(
    document: &Document,
    index: usize,
    work: &mut Work,
) -> Result<bool, Error> {
    let mut pending = vec![index];
    while let Some(index) = pending.pop() {
        work.event()?;
        let node = &document.nodes[index];
        if let Kind::Html { name, .. } = &node.kind {
            if !matches!(name.as_str(), "a" | "img" | "br") {
                return Ok(false);
            }
        }
        pending.extend(node.children.iter().copied());
    }
    Ok(true)
}

fn introduction(document: &Document, work: &mut Work) -> Result<Option<Intro>, Error> {
    let mut scope = 0;
    let mut fallback = 0;
    loop {
        let mut first = None;
        for child in &document.nodes[scope].children {
            let node = &document.nodes[*child];
            work.event()?;
            if trivia(node) || matches!(&node.kind, Kind::Md(Tag::MetadataBlock(_))) {
                fallback = node.span.end;
            } else {
                first = Some(*child);
                break;
            }
        }
        if let Some(index) = first {
            if html_name(&document.nodes[index], "div") {
                scope = index;
                fallback = document.nodes[index].open_end;
                continue;
            }
        }
        break;
    }
    let children = &document.nodes[scope].children;
    let mut cursor = 0;
    while cursor < children.len()
        && (trivia(&document.nodes[children[cursor]])
            || matches!(
                &document.nodes[children[cursor]].kind,
                Kind::Md(Tag::MetadataBlock(_))
            ))
    {
        cursor += 1;
    }
    let title = children
        .get(cursor)
        .copied()
        .filter(|index| h1(&document.nodes[*index]));
    if title.is_some() {
        cursor += 1;
    }
    let mut links = Vec::new();
    let mut sources = Vec::new();
    for child in &children[cursor..] {
        let node = &document.nodes[*child];
        if trivia(node) {
            continue;
        }
        let mut child_links = Vec::new();
        let mut child_sources = Vec::new();
        if linked_group(document, *child, &mut child_links, &mut child_sources, work)?
            && !child_links.is_empty()
        {
            links.extend(child_links);
            sources.extend(child_sources);
        } else if html_name(node, "br") && !links.is_empty() {
            continue;
        } else {
            // Ordinary prose/headings/code delimit the intro. Unknown nested
            // containers are not a licence to search further into the document.
            let paragraph = matches!(&node.kind, Kind::Md(Tag::Paragraph));
            let known_boundary = (paragraph && ordinary_markdown_prose(document, *child, work)?)
                || matches!(
                    &node.kind,
                    Kind::Md(Tag::Heading { .. } | Tag::CodeBlock(_))
                )
                || matches!(&node.kind, Kind::HtmlText(_))
                || html_name(node, "p")
                || matches!(&node.kind, Kind::Html { name, .. } if matches!(name.as_str(), "h1" | "h2" | "h3" | "h4" | "h5" | "h6"));
            if links.is_empty() && !known_boundary {
                return Ok(None);
            }
            break;
        }
    }
    Ok(Some(Intro {
        title,
        scope,
        fallback,
        links,
        sources,
    }))
}

fn indent_after_last_newline(text: &str) -> &str {
    let tail = text.rsplit('\n').next().unwrap_or(text);
    if tail.bytes().all(|byte| byte == b' ' || byte == b'\t') {
        tail
    } else {
        ""
    }
}

fn separator(
    source: &str,
    document: &Document,
    intro: &Intro,
    eol: &str,
    work: &mut Work,
) -> Result<String, Error> {
    let last = *intro.links.last().ok_or(Error::Proof)?;
    let last_node = &document.nodes[last];
    if intro.links.len() >= 2 {
        let previous = &document.nodes[intro.links[intro.links.len() - 2]];
        let gap = source
            .get(previous.span.end..last_node.span.start)
            .ok_or(Error::Proof)?;
        work.bytes(gap.len())?;
        if previous.parent != last_node.parent && !html_name(last_node, "a") {
            return Ok(if gap.bytes().all(|byte| byte.is_ascii_whitespace()) {
                gap.to_owned()
            } else {
                format!("{eol}{eol}")
            });
        }
        // Copy only the proved separator, never another badge, comment or URL.
        let mut br = None;
        if previous.parent == last_node.parent {
            for node in &document.nodes {
                work.event()?;
                if html_name(node, "br")
                    && node.span.start >= previous.span.end
                    && node.span.end <= last_node.span.start
                {
                    br = Some(node);
                    break;
                }
            }
        }
        if let Some(br) = br {
            let raw = &source[br.span.clone()];
            work.bytes(raw.len())?;
            return Ok(if gap.contains('\n') {
                format!("{raw}{eol}{}", indent_after_last_newline(gap))
            } else {
                format!("{raw} ")
            });
        }
        if previous.parent == last_node.parent && gap.contains('\n') {
            return Ok(if gap.bytes().all(|byte| byte.is_ascii_whitespace()) {
                gap.to_owned()
            } else {
                format!("{eol}{}", indent_after_last_newline(gap))
            });
        }
    }
    if let Some(parent) = last_node.parent {
        let node = &document.nodes[parent];
        if matches!(&node.kind, Kind::Html { .. }) {
            let prefix = source
                .get(node.open_end..last_node.span.start)
                .ok_or(Error::Proof)?;
            work.bytes(prefix.len())?;
            if prefix.contains('\n') {
                return Ok(format!("{eol}{}", indent_after_last_newline(prefix)));
            }
        }
    }
    Ok(" ".into())
}

fn line_breaks_before(text: &str, eol: &str) -> usize {
    let mut remaining = text;
    let mut count = 0;
    while let Some(prefix) = remaining.strip_suffix(eol) {
        count += 1;
        remaining = prefix;
        if count == 2 {
            break;
        }
    }
    count
}

fn line_breaks_after(text: &str, eol: &str) -> usize {
    let mut remaining = text;
    let mut count = 0;
    while let Some(suffix) = remaining.strip_prefix(eol) {
        count += 1;
        remaining = suffix;
        if count == 2 {
            break;
        }
    }
    count
}

fn insertion(
    source: &str,
    document: &Document,
    intro: &Intro,
    snippet: &Snippet,
    work: &mut Work,
) -> Result<(usize, String), Error> {
    let eol = document.eol.ok_or(Error::Proof)?;
    if let Some(last) = intro.links.last() {
        let node = &document.nodes[*last];
        let new_badge = if html_name(node, "a") {
            &snippet.html
        } else {
            &snippet.markdown
        };
        let replacement = format!(
            "{}{new_badge}",
            separator(source, document, intro, eol, work)?
        );
        return Ok((node.span.end, replacement));
    }
    let title = intro.title.map(|index| &document.nodes[index]);
    let offset = title.map_or(intro.fallback, |node| node.span.end);
    let html = intro.scope != 0 || title.is_some_and(|node| html_name(node, "h1"));
    if html {
        let replacement = format!("{eol}<p>{}</p>", snippet.html);
        return Ok((offset, replacement));
    }
    let before = &source[..offset];
    let after = &source[offset..];
    let leading = if before.is_empty() {
        0
    } else {
        2 - line_breaks_before(before, eol)
    };
    let trailing = if after.is_empty() {
        1
    } else {
        2 - line_breaks_after(after, eol)
    };
    Ok((
        offset,
        format!(
            "{}{}{}",
            eol.repeat(leading),
            snippet.markdown,
            eol.repeat(trailing)
        ),
    ))
}

fn project(
    span: &Range<usize>,
    edit: &Range<usize>,
    replacement: usize,
) -> Result<Option<Range<usize>>, Error> {
    if span.end <= edit.start {
        return Ok(Some(span.clone()));
    }
    let inserted_end = edit.start.checked_add(replacement).ok_or(Error::Proof)?;
    if span.start >= inserted_end {
        let start = span
            .start
            .checked_sub(replacement)
            .and_then(|x| x.checked_add(edit.len()))
            .ok_or(Error::Proof)?;
        let end = span
            .end
            .checked_sub(replacement)
            .and_then(|x| x.checked_add(edit.len()))
            .ok_or(Error::Proof)?;
        return Ok(Some(start..end));
    }
    if span.start >= edit.start && span.end <= inserted_end {
        return Ok(None);
    }
    Err(Error::Proof)
}

fn insignificant(document: &Document, index: usize, work: &mut Work) -> Result<bool, Error> {
    let node = &document.nodes[index];
    if !trivia(node) || matches!(node.kind, Kind::Comment(_)) {
        return Ok(false);
    }
    let mut parent = node.parent;
    while let Some(index) = parent {
        work.event()?;
        if matches!(
            &document.nodes[index].kind,
            Kind::Md(Tag::CodeBlock(_) | Tag::MetadataBlock(_))
        ) {
            return Ok(false);
        }
        parent = document.nodes[index].parent;
    }
    Ok(true)
}

fn container(node: &Node) -> bool {
    matches!(&node.kind, Kind::Md(_))
        || matches!(&node.kind, Kind::Html { name, .. } if !is_void(name))
}

fn original_start(
    position: usize,
    edit: &Range<usize>,
    replacement: usize,
) -> Result<Option<usize>, Error> {
    if position < edit.start {
        return Ok(Some(position));
    }
    if position >= edit.start + replacement {
        return Ok(Some(
            position
                .checked_sub(replacement)
                .and_then(|x| x.checked_add(edit.len()))
                .ok_or(Error::Proof)?,
        ));
    }
    Ok(None)
}

fn parents_match(
    before: &Document,
    mut a: Option<usize>,
    after: &Document,
    mut b: Option<usize>,
    edit: &Range<usize>,
    replacement: usize,
    work: &mut Work,
) -> Result<bool, Error> {
    loop {
        match (a, b) {
            (None, None) => return Ok(true),
            (Some(x), Some(y)) => {
                work.event()?;
                let x = &before.nodes[x];
                let y = &after.nodes[y];
                work.bytes(kind_bytes(&x.kind) + kind_bytes(&y.kind))?;
                if x.kind != y.kind {
                    return Ok(false);
                }
                if !matches!(x.kind, Kind::Root) {
                    if original_start(y.span.start, edit, replacement)? != Some(x.span.start) {
                        return Ok(false);
                    }
                }
                a = x.parent;
                b = y.parent;
            }
            _ => return Ok(false),
        }
    }
}

fn preserve_meaning(
    before: &Document,
    after: &Document,
    edit: &Range<usize>,
    replacement: usize,
    work: &mut Work,
) -> Result<(), Error> {
    let mut old = Vec::new();
    let mut old_containers = Vec::new();
    for (index, node) in before.nodes.iter().enumerate() {
        work.event()?;
        if index == 0 {
            continue;
        }
        if container(node) {
            old_containers.push(node);
        } else if !insignificant(before, index, work)? {
            old.push(node);
        }
    }
    let mut cursor = 0;
    let mut container_cursor = 0;
    for (index, node) in after.nodes.iter().enumerate() {
        work.event()?;
        if index == 0 {
            continue;
        }
        if container(node) {
            let Some(start) = original_start(node.span.start, edit, replacement)? else {
                continue;
            };
            let original = old_containers.get(container_cursor).ok_or(Error::Proof)?;
            work.bytes(kind_bytes(&original.kind) + kind_bytes(&node.kind))?;
            if original.kind != node.kind
                || original.span.start != start
                || !parents_match(
                    before,
                    original.parent,
                    after,
                    node.parent,
                    edit,
                    replacement,
                    work,
                )?
            {
                return Err(Error::Proof);
            }
            container_cursor += 1;
            continue;
        }
        if insignificant(after, index, work)? {
            continue;
        }
        let Some(span) = project(&node.span, edit, replacement)? else {
            continue;
        };
        let Some(original) = old.get(cursor) else {
            return Err(Error::Proof);
        };
        work.bytes(kind_bytes(&original.kind) + kind_bytes(&node.kind))?;
        if original.kind != node.kind
            || original.span != span
            || !parents_match(
                before,
                original.parent,
                after,
                node.parent,
                edit,
                replacement,
                work,
            )?
        {
            return Err(Error::Proof);
        }
        cursor += 1;
    }
    if cursor != old.len() || container_cursor != old_containers.len() {
        return Err(Error::Proof);
    }
    if before.definitions.len() != after.definitions.len() {
        return Err(Error::Proof);
    }
    for (a, b) in before.definitions.iter().zip(&after.definitions) {
        work.event()?;
        work.bytes(a.label.len() + a.destination.len() + a.title.as_ref().map_or(0, String::len))?;
        if project(&b.span, edit, replacement)? != Some(a.span.clone())
            || a.label != b.label
            || a.destination != b.destination
            || a.title != b.title
        {
            return Err(Error::Proof);
        }
    }
    Ok(())
}

fn verify_target(candidate: &str, request: &Request<'_>, work: &mut Work) -> Result<(), Error> {
    let found = readme::scan(candidate)?;
    if found.len() != 1 {
        return Err(Error::Proof);
    }
    require_mode(&found[0].mode, &request.mode, work).map_err(|error| match error {
        Error::ModeConflict | Error::SourceConflict => Error::Proof,
        error => error,
    })?;
    if matches!(request.mode, readme::Mode::StoredText)
        && found[0].declaration.as_deref() != Some(request.declaration)
    {
        return Err(Error::Proof);
    }
    Ok(())
}

fn apply(
    source: &str,
    range: Range<usize>,
    replacement: &str,
    work: &mut Work,
) -> Result<String, Error> {
    if range.start > range.end || source.get(range.clone()).is_none() {
        return Err(Error::Proof);
    }
    let length = source.len() - range.len() + replacement.len();
    if length > readme::MAX_SOURCE_BYTES {
        return Err(readme::Error::Resource(readme::Resource::SourceBytes).into());
    }
    work.bytes(length)?;
    let mut candidate = String::with_capacity(length);
    candidate.push_str(&source[..range.start]);
    candidate.push_str(replacement);
    candidate.push_str(&source[range.end..]);
    work.bytes(source.len() - range.len())?;
    if candidate[..range.start] != source[..range.start]
        || candidate[range.start + replacement.len()..] != source[range.end..]
    {
        return Err(Error::Proof);
    }
    Ok(candidate)
}

fn manual(reason: ManualReason, request: &Request<'_>, work: &mut Work) -> Result<Plan, Error> {
    Ok(Plan::Manual {
        reason,
        style: Style::Flat,
        snippet: snippet(request, Style::Flat, work)?,
        try_offer: None,
    })
}

/// Literal text suitability only; candidate escaping and structural proof remain
/// placement's responsibility. Accepted text is never trimmed or normalised.
pub(crate) fn usable_literal_title(title: &str) -> bool {
    !title.trim().is_empty()
        && !title
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
}

fn new_title(title: &str, work: &mut Work) -> Result<String, Error> {
    work.bytes(title.len().saturating_mul(3))?;
    if !usable_literal_title(title) {
        return Err(Error::InvalidTitle);
    }
    let mut escaped = String::new();
    for character in title.chars() {
        if character == ' ' {
            escaped.push_str("&#32;");
        } else {
            if character.is_ascii_punctuation() {
                escaped.push('\\');
            }
            escaped.push(character);
        }
    }
    work.bytes(escaped.len())?;
    Ok(escaped)
}

/// Prepare a pure plan. A Manual result contains no edit range or candidate, and
/// in particular never treats incomplete global recognition as badge absence.
/// Four full structural parser passes (Markdown/HTML before and after) and all
/// additional source/copy work are bounded independently of the shared scanner.
pub fn plan(input: ReadmeInput<'_>, request: &Request<'_>) -> Result<Plan, Error> {
    plan_with_authority(input, request, PlacementAuthority::AutomaticOnly)
}

/// The ordinary pipeline and its original work budget also own the one optional
/// projection. Declining ordinary placement never restarts parsing or budgets.
pub fn plan_with_authority(
    input: ReadmeInput<'_>,
    request: &Request<'_>,
    authority: PlacementAuthority,
) -> Result<Plan, Error> {
    let mut work = Work::default();
    plan_with_work(input, request, authority, &mut work)
}

fn plan_with_work(
    input: ReadmeInput<'_>,
    request: &Request<'_>,
    authority: PlacementAuthority,
    work: &mut Work,
) -> Result<Plan, Error> {
    work.bytes(request.declaration.len())?;
    crate::compatibility::Requirement::parse(request.declaration).map_err(super::Error::from)?;
    // Validate delivery even when global recognition needs manual intervention.
    let initial = snippet(request, Style::Flat, work)?;
    let source = match input {
        ReadmeInput::Missing { title, layer_name } => {
            let literal = match title {
                Some(title) => title,
                None => {
                    crate::layer_manifest::schema::validate_field("name", layer_name)
                        .map_err(super::Error::from)?;
                    layer_name
                }
            };
            let escaped = new_title(literal, work)?;
            let candidate = format!("# {escaped}\n\n{}\n", initial.markdown);
            if candidate.len() > readme::MAX_SOURCE_BYTES {
                return Err(readme::Error::Resource(readme::Resource::SourceBytes).into());
            }
            work.bytes(candidate.len())?;
            verify_target(&candidate, request, work)?;
            let parsed = document(&candidate, work).map_err(|failure| match failure {
                ParseFailure::Fatal(error) => error,
                ParseFailure::Structure => Error::Proof,
            })?;
            let headings: Vec<_> = parsed
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, node)| h1(node))
                .collect();
            if headings.len() != 1 {
                return Err(Error::Proof);
            }
            let mut text = String::new();
            for child in &headings[0].1.children {
                if let Kind::Atom(Event::Text(value)) = &parsed.nodes[*child].kind {
                    text.push_str(value);
                } else {
                    return Err(Error::Proof);
                }
            }
            if text != literal {
                return Err(Error::Proof);
            }
            return Ok(Plan::Create {
                candidate,
                style: Style::Flat,
                snippet: initial,
            });
        }
        ReadmeInput::Existing(source) => source,
    };
    let existing = match readme::scan(source) {
        Ok(existing) => existing,
        Err(readme::Error::Conflict(readme::Conflict::HtmlStructure)) => {
            return Ok(Plan::Manual {
                reason: ManualReason::IncompleteRecognition,
                style: Style::Flat,
                snippet: initial,
                try_offer: None,
            });
        }
        Err(error) => return Err(error.into()),
    };
    if existing.len() > 1 {
        return Err(readme::Error::Ambiguous {
            count: existing.len(),
        }
        .into());
    }
    if let Some(target) = existing.first() {
        require_mode(&target.mode, &request.mode, work)?;
        let style = target.style;
        let snippet = snippet(request, style, work)?;
        if matches!(target.mode, readme::Mode::Dynamic { .. }) {
            return Ok(Plan::Current { style, snippet });
        }
        return match readme::refresh_stored(source, request.declaration)? {
            readme::Refresh::Unchanged => Ok(Plan::Current { style, snippet }),
            readme::Refresh::Candidate(candidate) => {
                let range = target.message_span.clone().ok_or(Error::Proof)?;
                let replacement_len = candidate
                    .len()
                    .checked_add(range.len())
                    .and_then(|length| length.checked_sub(source.len()))
                    .ok_or(Error::Proof)?;
                let replacement = candidate
                    .get(range.start..range.start + replacement_len)
                    .ok_or(Error::Proof)?
                    .to_owned();
                work.bytes(source.len() + candidate.len() + replacement.len())?;
                if apply(source, range.clone(), &replacement, work)? != candidate {
                    return Err(Error::Proof);
                }
                verify_target(&candidate, request, work)?;
                Ok(Plan::Edit(Edit {
                    kind: EditKind::Refresh,
                    range,
                    replacement,
                    candidate,
                    snippet,
                    style,
                }))
            }
        };
    }
    let before = match document(source, work) {
        Ok(document) => document,
        Err(ParseFailure::Fatal(error)) => return Err(error),
        Err(ParseFailure::Structure) => {
            return manual(ManualReason::UnsupportedIntroduction, request, work);
        }
    };
    if before.eol.is_none() {
        return manual(ManualReason::MixedLineEndings, request, work);
    }
    let Some(intro) = introduction(&before, work)? else {
        // Both advisory offers and authorised attempts use this one parsed
        // predicate and the current work budget. An offer never builds a candidate.
        let try_offer = opening_root_blockquote(&before, work)?.then_some(TryOffer {
            policy: ProjectionPolicy::BeforeOpeningRootBlockquote,
            reason: ManualReason::UnsupportedIntroduction,
        });
        if authority == PlacementAuthority::TryAddingAnyway && try_offer.is_some() {
            return project_before_blockquote(source, &before, request, work);
        }
        return Ok(Plan::Manual {
            reason: ManualReason::UnsupportedIntroduction,
            style: Style::Flat,
            snippet: initial,
            try_offer,
        });
    };
    let style = infer_style(&intro.sources, work)?;
    let snippet = snippet(request, style, work)?;
    let (offset, replacement) = insertion(source, &before, &intro, &snippet, work)?;
    work.bytes(replacement.len())?;
    let range = offset..offset;
    let candidate = apply(source, range.clone(), &replacement, work)?;
    verify_target(&candidate, request, work)?;
    let after = document(&candidate, work).map_err(|failure| match failure {
        ParseFailure::Fatal(error) => error,
        ParseFailure::Structure => Error::Proof,
    })?;
    preserve_meaning(&before, &after, &range, replacement.len(), work)?;
    Ok(Plan::Edit(Edit {
        kind: EditKind::Insert,
        range,
        replacement,
        candidate,
        snippet,
        style,
    }))
}

fn opening_root_blockquote(document: &Document, work: &mut Work) -> Result<bool, Error> {
    let Some(first) = document.nodes[0].children.first() else {
        return Ok(false);
    };
    let node = &document.nodes[*first];
    if node.span.start != 0 || !matches!(node.kind, Kind::Md(Tag::BlockQuote(_))) {
        return Ok(false);
    }
    // CommonMark closes fences implicitly at EOF. This first projection does not
    // infer physical termination: fenced examples remain manual, even if closed.
    for node in &document.nodes {
        work.event()?;
        if matches!(
            node.kind,
            Kind::Md(Tag::CodeBlock(pulldown_cmark::CodeBlockKind::Fenced(_)))
        ) {
            return Ok(false);
        }
    }
    Ok(true)
}

fn project_before_blockquote(
    source: &str,
    before: &Document,
    request: &Request<'_>,
    work: &mut Work,
) -> Result<Plan, Error> {
    let eol = before.eol.ok_or(Error::Proof)?;
    let snippet = snippet(request, Style::Flat, work)?;
    let replacement = format!("{}{eol}{eol}", snippet.markdown);
    work.bytes(replacement.len())?;
    let range = 0..0;
    let candidate = apply(source, range.clone(), &replacement, work)?;
    verify_target(&candidate, request, work)?;
    let after = document(&candidate, work).map_err(|failure| match failure {
        ParseFailure::Fatal(error) => error,
        ParseFailure::Structure => Error::Proof,
    })?;
    preserve_meaning(before, &after, &range, replacement.len(), work)?;
    Ok(Plan::BestEffort(ProjectedInsertion {
        replacement,
        candidate,
        disclosure: ProjectionDisclosure {
            policy: ProjectionPolicy::BeforeOpeningRootBlockquote,
            reason: ManualReason::UnsupportedIntroduction,
            native_eol: eol,
            snippet,
        },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placement_work_bytes_have_an_inclusive_limit() {
        let mut work = Work::default();
        work.bytes(MAX_WORK_BYTES).unwrap();
        assert_eq!(work.bytes(1), Err(Error::Resource(Resource::WorkBytes)));
    }

    #[test]
    fn additional_structural_events_have_an_inclusive_limit() {
        let mut work = Work::default();
        for _ in 0..MAX_EVENTS {
            work.event().unwrap();
        }
        assert_eq!(work.event(), Err(Error::Resource(Resource::Events)));
    }

    #[test]
    fn at_most_four_full_structural_parser_passes_are_available() {
        let mut work = Work::default();
        for _ in 0..MAX_PASSES {
            work.pass(0).unwrap();
        }
        assert_eq!(work.pass(0), Err(Error::Resource(Resource::Passes)));
    }

    #[test]
    fn exact_outside_bytes_do_not_prove_an_unchanged_setext_heading() {
        let source = "Project\n=======\n\nBody\n";
        let range = "Project\n".len().."Project\n".len();
        let replacement = "\nInserted text\n\n";
        let mut work = Work::default();
        let candidate = apply(source, range.clone(), replacement, &mut work).unwrap();
        let before = document(source, &mut work).ok().unwrap();
        let after = document(&candidate, &mut work).ok().unwrap();
        assert_eq!(
            preserve_meaning(&before, &after, &range, replacement.len(), &mut work),
            Err(Error::Proof)
        );
    }

    #[test]
    fn coherent_paragraph_parentage_is_part_of_the_proof() {
        let source = "First.\n\nSecond.\n";
        let range = "First.".len().."First.\n\n".len();
        let replacement = " ";
        let mut work = Work::default();
        let candidate = apply(source, range.clone(), replacement, &mut work).unwrap();
        let before = document(source, &mut work).ok().unwrap();
        let after = document(&candidate, &mut work).ok().unwrap();
        assert_eq!(
            preserve_meaning(&before, &after, &range, replacement.len(), &mut work),
            Err(Error::Proof)
        );
    }

    fn projected_with(work: &mut Work) -> Result<Plan, Error> {
        plan_with_work(
            ReadmeInput::Existing(
                "> **Original** and [reference][ref].\n\n[ref]: https://example.com\n",
            ),
            &Request {
                declaration: "=1.0.0",
                mode: readme::Mode::StoredText,
            },
            PlacementAuthority::TryAddingAnyway,
            work,
        )
    }

    #[test]
    fn projection_consumes_exactly_the_original_four_structural_passes() {
        let mut work = Work::default();
        assert!(matches!(
            projected_with(&mut work).unwrap(),
            Plan::BestEffort(_)
        ));
        assert_eq!(work.passes, MAX_PASSES);
        let mut precharged = Work {
            passes: 1,
            ..Work::default()
        };
        assert_eq!(
            projected_with(&mut precharged),
            Err(Error::Resource(Resource::Passes))
        );
        assert_eq!(precharged.passes, MAX_PASSES + 1);
    }

    #[test]
    fn offer_reuses_the_ordinary_parse_without_candidate_passes_or_resetting_work() {
        let request = Request {
            declaration: "=1.0.0",
            mode: readme::Mode::StoredText,
        };
        let input = ReadmeInput::Existing("> Introduction.\n");
        let mut work = Work::default();
        assert!(matches!(
            plan_with_work(
                input,
                &request,
                PlacementAuthority::AutomaticOnly,
                &mut work
            )
            .unwrap(),
            Plan::Manual {
                try_offer: Some(_),
                ..
            }
        ));
        // document() owns the Markdown and masked-HTML passes; projection/proof's
        // candidate passes have not happened merely to advertise the shape.
        assert_eq!(work.passes, 2);
        let mut exact = Work {
            bytes: MAX_WORK_BYTES - work.bytes,
            events: MAX_EVENTS - work.events,
            passes: MAX_PASSES - 2,
        };
        assert!(matches!(
            plan_with_work(
                ReadmeInput::Existing("> Introduction.\n"),
                &request,
                PlacementAuthority::AutomaticOnly,
                &mut exact,
            )
            .unwrap(),
            Plan::Manual {
                try_offer: Some(_),
                ..
            }
        ));
        assert_eq!(exact.bytes, MAX_WORK_BYTES);
        assert_eq!(exact.events, MAX_EVENTS);
        assert_eq!(exact.passes, MAX_PASSES);
        let mut exhausted = Work {
            events: MAX_EVENTS - work.events + 1,
            ..Work::default()
        };
        assert_eq!(
            plan_with_work(
                ReadmeInput::Existing("> Introduction.\n"),
                &request,
                PlacementAuthority::AutomaticOnly,
                &mut exhausted,
            ),
            Err(Error::Resource(Resource::Events))
        );
    }

    #[test]
    fn projection_does_not_reset_precharged_work_or_events_and_keeps_inclusive_limits() {
        let mut used = Work::default();
        projected_with(&mut used).unwrap();
        let mut exact = Work {
            bytes: MAX_WORK_BYTES - used.bytes,
            events: MAX_EVENTS - used.events,
            passes: 0,
        };
        projected_with(&mut exact).unwrap();
        assert_eq!(exact.bytes, MAX_WORK_BYTES);
        assert_eq!(exact.events, MAX_EVENTS);
        for (bytes, events, expected) in [
            (MAX_WORK_BYTES - used.bytes + 1, 0, Resource::WorkBytes),
            (0, MAX_EVENTS - used.events + 1, Resource::Events),
        ] {
            let mut work = Work {
                bytes,
                events,
                passes: 0,
            };
            assert_eq!(projected_with(&mut work), Err(Error::Resource(expected)));
        }
    }

    #[test]
    fn projection_structural_proof_failure_is_not_a_manual_success() {
        let source = "> Original.\n";
        let mut work = Work::default();
        let mut before = document(source, &mut work).ok().unwrap();
        let leaf = before
            .nodes
            .iter_mut()
            .find(|node| matches!(node.kind, Kind::Atom(Event::Text(_))))
            .unwrap();
        leaf.kind = Kind::Atom(Event::Text("Different meaning".into()));
        assert_eq!(
            project_before_blockquote(
                source,
                &before,
                &Request {
                    declaration: "=1.0.0",
                    mode: readme::Mode::StoredText
                },
                &mut work,
            ),
            Err(Error::Proof)
        );
    }
}
