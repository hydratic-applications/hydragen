//! Bounded raw/decoded mapping, restricted to parser-established destination or
//! attribute-value spans. A decoded offset is never treated as a source offset.

use std::ops::Range;

use html5gum::{
    Span, Tokenizer,
    emitters::callback::{CallbackEmitter, CallbackEvent},
};
use pulldown_cmark::{Event, Parser};

use super::readme::{Budget, Conflict, Error};

#[derive(Clone, Copy)]
pub(super) enum Encoding {
    Markdown,
    Html,
}

pub(super) struct Mapped {
    pub text: String,
    boundaries: Vec<Option<usize>>,
}

impl Mapped {
    pub fn physical(&self, range: Range<usize>) -> Result<Range<usize>, Error> {
        let start = self.boundaries.get(range.start).copied().flatten();
        let end = self.boundaries.get(range.end).copied().flatten();
        match (start, end) {
            (Some(start), Some(end)) if start <= end => Ok(start..end),
            _ => Err(Error::Conflict(Conflict::SourceMapping)),
        }
    }
}

fn entity(atom: &str, encoding: Encoding, budget: &mut Budget) -> Result<String, Error> {
    match encoding {
        Encoding::Markdown => {
            let mut text = String::new();
            for event in Parser::new(atom) {
                budget.token()?;
                if let Event::Text(value) = event {
                    text.push_str(&value);
                }
            }
            Ok(text)
        }
        Encoding::Html => {
            let input = format!("<a v=\"{atom}\">");
            let mut decoded = None;
            let mut failure = None;
            let emitter = CallbackEmitter::new(|event: CallbackEvent<'_>, _: Span<usize>| {
                if let Err(error) = budget.token() {
                    failure = Some(error);
                }
                if let CallbackEvent::AttributeValue { value } = event {
                    decoded = String::from_utf8(value.to_vec()).ok();
                }
                None::<std::convert::Infallible>
            });
            Tokenizer::new_with_emitter(input.as_str(), emitter)
                .finish()
                .map_err(|_| Error::Conflict(Conflict::SourceMapping))?;
            if let Some(error) = failure {
                return Err(error);
            }
            decoded.ok_or(Error::Conflict(Conflict::SourceMapping))
        }
    }
}

pub(super) fn map(
    source: &str,
    span: Range<usize>,
    encoding: Encoding,
    budget: &mut Budget,
) -> Result<Mapped, Error> {
    let raw = source
        .get(span.clone())
        .ok_or(Error::Conflict(Conflict::SourceMapping))?;
    budget.mapping(raw.len())?;
    let mut text = String::new();
    let mut boundaries = vec![Some(span.start)];
    let mut offset = 0;
    while offset < raw.len() {
        let start = offset;
        let character = raw[offset..].chars().next().expect("nonempty remainder");
        let mut atom = character.to_string();
        offset += character.len_utf8();
        if matches!(encoding, Encoding::Markdown)
            && character == '\\'
            && raw
                .as_bytes()
                .get(offset)
                .is_some_and(u8::is_ascii_punctuation)
        {
            atom = (raw.as_bytes()[offset] as char).to_string();
            offset += 1;
        } else if character == '&' {
            // All CommonMark references and the supported HTML references end in
            // a semicolon. Charge the searched bytes to the aggregate mapping
            // budget rather than adding a second entity-length grammar. Agreement
            // with the real parser refuses other interpretations.
            let bytes = &raw.as_bytes()[start + 1..];
            let terminator = bytes.iter().position(|byte| *byte == b';');
            budget.mapping(terminator.map_or(bytes.len(), |length| length + 1))?;
            if let Some(length) = terminator {
                let end = start + length + 2;
                let body = &raw.as_bytes()[start + 1..end - 1];
                if !body.is_empty()
                    && body
                        .iter()
                        .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'#')
                {
                    atom = entity(&raw[start..end], encoding, budget)?;
                    offset = end;
                }
            }
        }
        text.push_str(&atom);
        boundaries.extend((0..atom.len()).map(|_| None));
        *boundaries.last_mut().expect("one initial boundary") = Some(span.start + offset);
    }
    Ok(Mapped { text, boundaries })
}

fn destination(source: &str, mut offset: usize, end: usize) -> Option<Range<usize>> {
    let bytes = source.as_bytes();
    while offset < end && bytes[offset].is_ascii_whitespace() {
        offset += 1;
    }
    let angle = bytes.get(offset) == Some(&b'<');
    if angle {
        offset += 1;
    }
    let start = offset;
    let mut depth = 0;
    while offset < end {
        match bytes[offset] {
            b'\\' if offset + 1 < end && bytes[offset + 1].is_ascii_punctuation() => offset += 2,
            b'>' if angle => return Some(start..offset),
            byte if angle && (byte == b'<' || byte == b'\n' || byte == b'\r') => return None,
            byte if !angle && byte.is_ascii_whitespace() => return Some(start..offset),
            b'(' if !angle => {
                depth += 1;
                if depth > 32 {
                    return None;
                }
                offset += 1;
            }
            b')' if !angle && depth == 0 => return Some(start..offset),
            b')' if !angle => {
                depth -= 1;
                offset += 1;
            }
            _ => offset += 1,
        }
    }
    if !angle && depth == 0 {
        Some(start..offset)
    } else {
        None
    }
}

/// Locate destination syntax only inside the image/reference span supplied by
/// CommonMark. Multiple agreeing locations are ambiguous, never first-match wins.
pub(super) fn markdown(
    source: &str,
    span: Range<usize>,
    definition: bool,
    interpreted: &str,
    budget: &mut Budget,
) -> Result<(Range<usize>, Mapped), Error> {
    let raw = source
        .get(span.clone())
        .ok_or(Error::Conflict(Conflict::SourceMapping))?;
    budget.mapping(raw.len())?;
    let mut found = None;
    let mut offset = 0;
    while offset + 1 < raw.len() {
        let byte = raw.as_bytes()[offset];
        if byte == b'\\'
            && raw
                .as_bytes()
                .get(offset + 1)
                .is_some_and(u8::is_ascii_punctuation)
        {
            offset += 2;
            continue;
        }
        let delimiter = if definition { b':' } else { b'(' };
        if byte == b']' && raw.as_bytes()[offset + 1] == delimiter {
            budget.mapping(span.end - (span.start + offset + 2))?;
            if let Some(candidate) = destination(source, span.start + offset + 2, span.end) {
                let mapped = map(source, candidate.clone(), Encoding::Markdown, budget)?;
                if mapped.text == interpreted {
                    if found.is_some() {
                        return Err(Error::Conflict(Conflict::SourceMapping));
                    }
                    found = Some((candidate, mapped));
                }
            }
        }
        offset += 1;
    }
    found.ok_or(Error::Conflict(Conflict::SourceMapping))
}
