## MODIFIED Requirements

### Requirement: Combined dependency-result presentation

The CLI MUST preserve retained-reference-first dependency labels while adopting
shared grammatical inline lists and the latest compact answer-saving contract.
Two conjunctive items use `and`; three or more use an Oxford comma. Alternative
inventories use `or`. Counted result groups MUST remain vertical.

#### Scenario: Guided batch
- **WHEN** two verified local dependencies are introduced
- **THEN** intent uses `Add ../alpha (alpha) and ../beta (beta) to app`
- **AND** punctuation is outside label-only emphasis

#### Scenario: Answer-only completion
- **WHEN** only answers are recorded for requested dependencies
- **THEN** completion uses `Saved answers for <labels> to <destination>.`
- **AND** it omits reference-outcome lists and counted saved-answer blocks

#### Scenario: Dependencies and answers
- **WHEN** the operation adds references and records answers
- **THEN** completion retains the dependency result without another answer summary

### Requirement: Typed diagnostic list composition

Authored list separators MUST share the conjunction formatter while literal
values retain their existing escaping and indivisibility. Compatibility
diagnostics MUST retain structured headline/body roles and distinguish missing,
invalid, unmet and setup failures without opaque-string or English parsing.

#### Scenario: Narrow compatibility diagnostic
- **WHEN** a compatibility failure wraps at the available width
- **THEN** authored explanation and recovery wrap with existing hanging layout
- **AND** file, name, declaration and running-version values remain literal
