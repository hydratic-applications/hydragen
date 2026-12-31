//! Canonical whole-document serialization. Libraries own native syntax and escaping.

use serde::ser::{Serialize, SerializeMap, SerializeSeq, Serializer};
use serde_json::Value;

use super::{EncodeError, LayerManifestFormat, MetadataError, decode, schema};

const ROOT_FIELDS: &[&str] = &[
    "$schema",
    "name",
    "author",
    "description",
    "hydragen",
    "dependencies",
    "questions",
    "answers",
];
const AUTHOR_FIELDS: &[&str] = &["name", "email", "url"];

/// Validate and encode a complete layer manifest without accessing the filesystem.
///
/// Source comments and layout are not retained. Every decoded value must survive
/// the selected format's established decoder exactly before a candidate is returned.
/// This is content-only encoding, not operational eligibility. Guarded init and
/// verified add check running-version support before creating or replacing files.
pub fn encode_document(
    document: &Value,
    format: LayerManifestFormat,
) -> Result<Vec<u8>, EncodeError> {
    schema::validate(document)
        .map_err(|error| EncodeError::Metadata(MetadataError::from(error)))?;
    let (bytes, decoded) = canonical_roundtrip(document, format)?;
    // Strict callers still certify content on both sides of serialization.
    schema::validate(&decoded)
        .map_err(|source| EncodeError::Metadata(MetadataError::from(source)))?;
    Ok(bytes)
}

/// Private syntax primitive, not a public unchecked encoder. Callers must prove
/// operation prerequisites and the complete intended mutation independently.
pub(super) fn canonical_roundtrip(
    document: &Value,
    format: LayerManifestFormat,
) -> Result<(Vec<u8>, Value), EncodeError> {
    canonical_roundtrip_with(document, format, std::convert::identity)
}

// Local serializer-fault seam: production passes identity. The native serializer,
// guarded decoder and complete equality check always run; this cannot supply a
// decoded value or bypass the parser's acceptance rules.
pub(super) fn canonical_roundtrip_with(
    document: &Value,
    format: LayerManifestFormat,
    serialized: impl FnOnce(String) -> String,
) -> Result<(Vec<u8>, Value), EncodeError> {
    let error = |message| EncodeError::Serialization { format, message };
    let ordered = OrderedValue {
        value: document,
        context: Context::Root,
    };
    let text = match format {
        LayerManifestFormat::Yaml | LayerManifestFormat::Yml => {
            let mut options = serde_saphyr::SerializerOptions::default();
            options.indent_step = 2;
            options.compact_list_indent = false;
            serde_saphyr::to_string_with_options(&ordered, options)
                .map_err(|source| error(source.to_string()))?
        }
        LayerManifestFormat::Toml => {
            toml::to_string_pretty(&ordered).map_err(|source| error(source.to_string()))?
        }
        LayerManifestFormat::Json | LayerManifestFormat::Jsonc => {
            serde_json::to_string_pretty(&ordered).map_err(|source| error(source.to_string()))?
        }
    };
    let mut text = serialized(text);
    // Native serializers use LF and escape carriage returns inside values. Never
    // normalize the serialized text: that could change a multiline string payload.
    if !text.ends_with('\n') {
        text.push('\n');
    }
    let decoded = decode::document(&text, format).map_err(error)?;
    if decoded != *document {
        return Err(error(
            "The complete document cannot roundtrip with its exact JSON types and data.".into(),
        ));
    }
    Ok((text.into_bytes(), decoded))
}

#[derive(Clone, Copy)]
enum Context {
    Root,
    Author,
    Generic,
}

struct OrderedValue<'a> {
    value: &'a Value,
    context: Context,
}

impl Serialize for OrderedValue<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.value {
            Value::Object(values) => {
                let known = match self.context {
                    Context::Root => ROOT_FIELDS,
                    Context::Author => AUTHOR_FIELDS,
                    Context::Generic => &[],
                };
                let mut map = serializer.serialize_map(Some(values.len()))?;
                let mut keys: Vec<_> = values.keys().map(String::as_str).collect();
                keys.sort_unstable();
                let keys = known
                    .iter()
                    .copied()
                    .filter(|key| values.contains_key(*key))
                    .chain(keys.into_iter().filter(|key| !known.contains(key)));
                for key in keys {
                    let context = if matches!(self.context, Context::Root) && key == "author" {
                        Context::Author
                    } else {
                        Context::Generic
                    };
                    map.serialize_entry(
                        key,
                        &OrderedValue {
                            value: &values[key],
                            context,
                        },
                    )?;
                }
                map.end()
            }
            Value::Array(values) => {
                let mut sequence = serializer.serialize_seq(Some(values.len()))?;
                for value in values {
                    sequence.serialize_element(&OrderedValue {
                        value,
                        context: Context::Generic,
                    })?;
                }
                sequence.end()
            }
            value => value.serialize(serializer),
        }
    }
}
