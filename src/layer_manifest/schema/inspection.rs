//! Advisory inspection reuses authoritative engines, but never authorises edits.
//! Payload-bearing validator messages are deliberately absent from this API.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{Error, SCHEMA, VALIDATORS, Validators, Violation, ViolationKind, cached};
use crate::questions::schema::{DefinitionError, DefinitionErrorKind, compile};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InspectionPhase {
    Original,
    Remaining,
    Source,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SchemaRule {
    NonBlank,
    Name,
    Type,
    Format,
    Required,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FindingReason {
    Schema {
        keyword: String,
        rule: SchemaRule,
    },
    SharedAnswerKey {
        key: super::AnswerKey,
        indices: Vec<usize>,
    },
    UnmatchedAnswer {
        key: String,
        ownership_uncertain: bool,
    },
    QuestionDefinition,
    QuestionProfile,
    QuestionResource,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub path: PathBuf,
    pub phase: InspectionPhase,
    pub location: String,
    pub reason: FindingReason,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InspectionLimit {
    Budget,
    QuestionInspection,
    /// Source identity requires no compilation of dynamic source questions.
    SourceQuestionsNotInspected,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InspectionLimitation {
    pub path: PathBuf,
    pub phase: InspectionPhase,
    pub reason: InspectionLimit,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InspectionReport {
    pub findings: Vec<Finding>,
    pub limitations: Vec<InspectionLimitation>,
}

impl InspectionReport {
    pub fn is_complete(&self) -> bool {
        self.limitations.is_empty()
    }

    /// Only remaining destination and unchanged-source facts belong in completed
    /// warnings. Original findings are evidence, not claims about the final file.
    pub fn remaining_findings(&self) -> impl Iterator<Item = &Finding> {
        self.findings
            .iter()
            .filter(|finding| finding.phase != InspectionPhase::Original)
    }

    pub fn remaining_limitations(&self) -> impl Iterator<Item = &InspectionLimitation> {
        self.limitations
            .iter()
            .filter(|limitation| limitation.phase != InspectionPhase::Original)
    }

    fn limited(&mut self, path: &Path, phase: InspectionPhase, reason: InspectionLimit) {
        let limitation = InspectionLimitation {
            path: path.into(),
            phase,
            reason,
        };
        if !self.limitations.contains(&limitation) {
            self.limitations.push(limitation);
        }
    }
}

/// One invocation-wide advisory budget. A question inspection costs one unit even
/// when successful, so many valid schemas cannot cause unbounded optional work.
/// Selection, ownership, decoding and preservation never use this budget.
#[derive(Debug)]
pub struct InspectionBudget {
    remaining: usize,
    report: InspectionReport,
}

impl Default for InspectionBudget {
    fn default() -> Self {
        Self {
            remaining: 32,
            report: InspectionReport::default(),
        }
    }
}

impl InspectionBudget {
    pub fn finish(self) -> InspectionReport {
        self.report
    }

    fn take(&mut self, path: &Path, phase: InspectionPhase) -> bool {
        if self.remaining == 0 {
            self.report.limited(path, phase, InspectionLimit::Budget);
            false
        } else {
            self.remaining -= 1;
            true
        }
    }

    fn push(
        &mut self,
        path: &Path,
        phase: InspectionPhase,
        location: String,
        reason: FindingReason,
    ) {
        self.report.findings.push(Finding {
            path: path.into(),
            phase,
            location,
            reason,
        });
    }

    /// Explicitly request bounded advisory inspection of an already-decoded value.
    ///
    /// Calls share this budget; reported limitations can mean inspection is
    /// incomplete. Findings neither certify validity nor authorize an edit.
    /// `own_questions` enables question-definition compilation, not evaluation
    /// of saved answers. Bundled schema-machinery setup failures return errors.
    ///
    /// The path and phase attribute findings; they do not verify filesystem
    /// identity. No file access, traversal, migration or mutation occurs.
    /// Routine removal does not invoke this advisory operation.
    pub fn inspect(
        &mut self,
        path: &Path,
        phase: InspectionPhase,
        document: &Value,
        own_questions: bool,
    ) -> Result<(), Error> {
        self.inspect_with(
            path,
            phase,
            document,
            own_questions,
            || cached(&VALIDATORS, SCHEMA),
            |authored| compile(authored).map(|_| ()),
        )
    }

    // Local engine seam, with the same bundled validators and question compiler
    // in production. Tests can fail readiness/compilation without global hooks
    // or modifying the maintained schema or authored document.
    fn inspect_with<'a>(
        &mut self,
        path: &Path,
        phase: InspectionPhase,
        document: &Value,
        own_questions: bool,
        ready: impl FnOnce() -> Result<&'a Validators, Error>,
        mut compile_question: impl FnMut(&Value) -> Result<(), DefinitionError>,
    ) -> Result<(), Error> {
        let validators = ready()?;
        if self.remaining == 0 {
            self.report.limited(path, phase, InspectionLimit::Budget);
            return Ok(());
        }
        let mut errors = validators.root.iter_errors(document);
        while self.remaining > 0 {
            let Some(error) = errors.next() else { break };
            self.take(path, phase);
            let violation = Violation::from_error(
                error,
                None,
                validators.approved_nonblank_pattern.as_deref(),
                validators.approved_name_max_length,
            );
            let location = match &violation.kind {
                ViolationKind::Required { property } => {
                    format!("{}/{}", violation.instance_path, escape(property))
                }
                _ => violation.instance_path,
            };
            if location == "/questions" || location.starts_with("/questions/") {
                self.report
                    .limited(path, phase, InspectionLimit::QuestionInspection);
            }
            let rule = match violation.kind {
                ViolationKind::NonBlank => SchemaRule::NonBlank,
                ViolationKind::Name { .. } => SchemaRule::Name,
                ViolationKind::Type => SchemaRule::Type,
                ViolationKind::Format { .. } => SchemaRule::Format,
                ViolationKind::Required { .. } => SchemaRule::Required,
                _ => SchemaRule::Other,
            };
            self.push(
                path,
                phase,
                location,
                FindingReason::Schema {
                    keyword: violation.keyword,
                    rule,
                },
            );
        }
        if self.remaining == 0 {
            self.report.limited(path, phase, InspectionLimit::Budget);
            return Ok(());
        }
        let associations = validators.observe_associations(document)?;
        for (key, owners) in &associations.owners {
            if owners.len() > 1 {
                if !self.take(path, phase) {
                    return Ok(());
                }
                self.push(
                    path,
                    phase,
                    "/dependencies".into(),
                    FindingReason::SharedAnswerKey {
                        key: key.clone(),
                        indices: owners.iter().map(|owner| owner.index).collect(),
                    },
                );
            }
        }
        if let Some(groups) = document.get("answers").and_then(Value::as_object) {
            for key in groups.keys() {
                if !associations.owners.contains_key(key.as_str()) {
                    if !self.take(path, phase) {
                        return Ok(());
                    }
                    self.push(
                        path,
                        phase,
                        format!("/answers/{}", escape(key)),
                        FindingReason::UnmatchedAnswer {
                            key: key.clone(),
                            ownership_uncertain: associations
                                .occurrences
                                .iter()
                                .any(|entry| entry.key.is_none()),
                        },
                    );
                }
            }
        }
        if !own_questions {
            if document.get("questions").is_some() {
                self.report
                    .limited(path, phase, InspectionLimit::SourceQuestionsNotInspected);
            }
            return Ok(());
        }
        if let Some(questions) = document.get("questions").and_then(Value::as_object) {
            for (id, authored) in questions {
                if !self.take(path, phase) {
                    return Ok(());
                }
                match compile_question(authored) {
                    Ok(_) => {}
                    Err(error) if error.kind == DefinitionErrorKind::Setup => {
                        return Err(Error::Setup {
                            message: error.message,
                            detail: None,
                        });
                    }
                    Err(error) => {
                        let reason = match error.kind {
                            DefinitionErrorKind::UnsupportedProfile => {
                                FindingReason::QuestionProfile
                            }
                            DefinitionErrorKind::Resource { .. } => FindingReason::QuestionResource,
                            _ => FindingReason::QuestionDefinition,
                        };
                        self.push(
                            path,
                            phase,
                            format!("/questions/{}{}", escape(id), error.path),
                            reason,
                        );
                        self.report
                            .limited(path, phase, InspectionLimit::QuestionInspection);
                    }
                }
            }
        }
        Ok(())
    }
}

fn escape(text: &str) -> String {
    text.replace('~', "~0").replace('/', "~1")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn inspector_readiness_setup_failure_is_fatal_even_after_advisory_budget_exhaustion() {
        for remaining in [32, 0] {
            let mut budget = InspectionBudget {
                remaining,
                report: InspectionReport::default(),
            };
            let failure = budget
                .inspect_with(
                    Path::new("layer.json"),
                    InspectionPhase::Remaining,
                    &json!({"name":"app","questions":{"q":{"type":"string"}}}),
                    true,
                    || {
                        Err(Error::Setup {
                            message: "injected bundled validator readiness failure".into(),
                            detail: None,
                        })
                    },
                    |_| panic!("question inspection cannot run before readiness"),
                )
                .unwrap_err();
            assert!(matches!(failure, Error::Setup { .. }));
            assert!(budget.report.findings.is_empty());
            assert!(
                budget.report.limitations.is_empty(),
                "setup is not an advisory incompleteness marker"
            );
        }
    }

    #[test]
    fn inspector_question_compiler_setup_is_fatal_not_an_advisory_definition_finding() {
        let mut budget = InspectionBudget::default();
        let document =
            json!({"name":"app","hydragen":"=0.1.0","questions":{"q":{"type":"string"}}});
        let mut inspected = 0;
        let failure = budget
            .inspect_with(
                Path::new("layer.json"),
                InspectionPhase::Remaining,
                &document,
                true,
                || cached(&VALIDATORS, SCHEMA),
                |authored| {
                    inspected += 1;
                    assert_eq!(authored, &document["questions"]["q"]);
                    Err(DefinitionError {
                        path: "".into(),
                        keyword: "schema".into(),
                        message: "injected bundled presence-validator setup failure".into(),
                        kind: DefinitionErrorKind::Setup,
                    })
                },
            )
            .unwrap_err();
        assert_eq!(inspected, 1);
        assert!(matches!(failure, Error::Setup { .. }));
        assert!(budget.report.findings.is_empty());
        assert!(budget.report.limitations.is_empty());
    }
}
