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

    pub(super) fn from_classified(reference: Reference<'_>) -> Self {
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

/// Every array occurrence is retained, including entries whose ownership cannot
/// be classified. A missing key is uncertainty, never a guessed textual key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssociationOccurrence {
    pub index: usize,
    pub key: Option<AnswerKey>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssociationObservation {
    pub occurrences: Vec<AssociationOccurrence>,
    pub owners: BTreeMap<AnswerKey, Vec<Declaration>>,
}

impl Validators {
    pub(super) fn observe_associations(
        &self,
        document: &Value,
    ) -> Result<AssociationObservation, Error> {
        let mut result = AssociationObservation::default();
        for (index, value) in document
            .get("dependencies")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let key = if let Some(reference) = value.as_str() {
                match self.classify_reference(reference) {
                    Ok(classified) => Some(AnswerKey::from_classified(classified)),
                    Err(Error::Content(_)) => None,
                    Err(error) => return Err(error),
                }
            } else {
                None
            };
            if let Some(key) = &key {
                result
                    .owners
                    .entry(key.clone())
                    .or_default()
                    .push(Declaration {
                        index,
                        reference: value.as_str().expect("classified string").to_owned(),
                    });
            }
            result
                .occurrences
                .push(AssociationOccurrence { index, key });
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn partial_relation_keeps_unknown_occurrences_and_all_shared_owners() {
        let observation = super::super::observe_associations(&json!({
            "dependencies":["pub@1.0.0",false,"bad","pub@2.0.0","./local","./local"]
        }))
        .unwrap();
        assert_eq!(observation.occurrences.len(), 6);
        assert!(observation.occurrences[1].key.is_none());
        assert!(observation.occurrences[2].key.is_none());
        assert_eq!(
            observation.owners["pub"]
                .iter()
                .map(|owner| owner.index)
                .collect::<Vec<_>>(),
            [0, 3]
        );
        assert_eq!(
            observation.owners["./local"]
                .iter()
                .map(|owner| owner.index)
                .collect::<Vec<_>>(),
            [4, 5]
        );
    }

    #[test]
    fn strict_adapter_keeps_first_collision_order_and_original_orphan_key_order() {
        let collision = super::super::validate_identity_content(&json!({
            "name":"app", "hydragen":"=0.1.0",
            "dependencies":["z@1.0.0","a@1.0.0","a@2.0.0","z@2.0.0"],
            "answers":{"orphan":{}}
        }))
        .unwrap_err();
        assert!(matches!(collision, Error::Association(error) if
            matches!(error.as_ref(), AssociationError::Collision { key, first, second }
                if key.as_str()=="a" && first.index==1 && second.index==2)));
        let orphan = super::super::validate_identity_content(&json!({
            "name":"app", "hydragen":"=0.1.0", "dependencies":["z@1.0.0","a@1.0.0"],
            "answers":{"orphan":{}}
        }))
        .unwrap_err();
        assert!(matches!(orphan, Error::Association(error) if
            matches!(error.as_ref(), AssociationError::Orphan { available_keys, .. }
                if available_keys.iter().map(AnswerKey::as_str).collect::<Vec<_>>()==["z","a"])));
    }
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
        let observation = self.observe_associations(document)?;
        let mut declarations: BTreeMap<AnswerKey, Declaration> = BTreeMap::new();
        let mut available_keys = Vec::new();
        if let Some(dependencies) = document.get("dependencies").and_then(Value::as_array) {
            for (index, reference) in dependencies.iter().enumerate() {
                let reference = reference.as_str().ok_or_else(|| {
                    Error::setup("Validated dependency declaration is not a string")
                })?;
                let key = observation.occurrences[index].key.clone().ok_or_else(|| {
                    Error::setup("Validated dependency declaration has no classified answer key")
                })?;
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
