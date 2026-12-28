//! Exact declaration-derived keys and document-local checks. No source access.

use std::collections::BTreeMap;
use std::fmt;

use serde_json::Value;

use super::{Error, Reference, Validators, classify_reference};
use crate::diagnostic_text::display;

/// Storage identity, distinct from a source's declared display name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnswerKey(String);

impl AnswerKey {
    /// Validate and classify the declaration using the maintained reference schema.
    pub fn from_reference(reference: &str) -> Result<Self, Error> {
        Ok(Self::from_classified(classify_reference(reference)?))
    }

    fn from_classified(reference: Reference<'_>) -> Self {
        Self(
            match reference {
                Reference::Local(path) => path,
                Reference::Published { name, .. } => name,
            }
            .to_owned(),
        )
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AnswerKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        display(&self.0).fmt(formatter)
    }
}

impl std::borrow::Borrow<str> for AnswerKey {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

/// A zero-based position in the ordered dependency declarations and its original text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    pub index: usize,
    pub reference: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssociationError {
    Collision {
        key: AnswerKey,
        first: Declaration,
        second: Declaration,
    },
    Orphan {
        instance_path: String,
        key: String,
        /// In declaration order, not lexical answer-group order.
        available_keys: Vec<AnswerKey>,
    },
}

impl fmt::Display for AssociationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Collision { key, first, second } => write!(
                formatter,
                "Answer key '{key}' is shared by /dependencies/{} ('{}') and /dependencies/{} ('{}').",
                first.index,
                display(&first.reference),
                second.index,
                display(&second.reference)
            ),
            Self::Orphan {
                instance_path,
                key,
                available_keys,
            } => write!(
                formatter,
                "Answer group '{}' at {} has no dependency declaration. Available answer keys: {}.",
                display(key),
                display(instance_path),
                if available_keys.is_empty() {
                    "(none)".to_owned()
                } else {
                    available_keys
                        .iter()
                        .map(|key| format!("'{key}'"))
                        .collect::<Vec<_>>()
                        .join(", ")
                }
            ),
        }
    }
}

impl std::error::Error for AssociationError {}

impl Validators {
    /// Called only after structural validation; field-only APIs never call this.
    pub(super) fn validate_associations(&self, document: &Value) -> Result<(), Error> {
        let mut declarations: BTreeMap<AnswerKey, Declaration> = BTreeMap::new();
        let mut available_keys = Vec::new();
        if let Some(dependencies) = document.get("dependencies").and_then(Value::as_array) {
            for (index, reference) in dependencies.iter().enumerate() {
                let reference = reference.as_str().ok_or_else(|| {
                    Error::setup("Validated dependency declaration is not a string")
                })?;
                let key = AnswerKey::from_classified(self.classify_reference(reference)?);
                let declaration = Declaration {
                    index,
                    reference: reference.to_owned(),
                };
                if let Some(first) = declarations.get(&key) {
                    return Err(Error::Association(Box::new(AssociationError::Collision {
                        key,
                        first: first.clone(),
                        second: declaration,
                    })));
                }
                available_keys.push(key.clone());
                declarations.insert(key, declaration);
            }
        }
        if let Some(groups) = document.get("answers").and_then(Value::as_object) {
            for key in groups.keys() {
                if !declarations.contains_key(key.as_str()) {
                    return Err(Error::Association(Box::new(AssociationError::Orphan {
                        instance_path: format!(
                            "/answers/{}",
                            key.replace('~', "~0").replace('/', "~1")
                        ),
                        key: key.clone(),
                        available_keys,
                    })));
                }
            }
        }
        Ok(())
    }
}
