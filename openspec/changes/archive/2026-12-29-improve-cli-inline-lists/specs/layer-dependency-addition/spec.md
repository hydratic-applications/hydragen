## ADDED Requirements

### Requirement: Use shared inline grammar for requested layer names

Add's guided operation introduction and answer-only completion MUST use the
shared inline-list grammar when naming several requested layers in a sentence.
Two names MUST use `and` without a comma; three or more MUST use an Oxford comma
before the final `and`. This requirement supersedes the comma-only joining
choice in the earlier answer-summary change without changing its other rules.

The introduction MUST use verified, deduplicated requested names in request
order and retain `Add <names> to <destination>`. Answer-only completion MUST use
`Saved answers for <names> to <destination>.` and include only layers receiving
new answers, once each in verified request order. A single receiving layer MUST
retain the existing single-name sentence even when more layers were requested.

The rule MUST apply equally to guided completion on stderr and unguided
completion on stdout, including inline/file `--answers`. It MUST preserve bold
layer-name emphasis in the status colour where eligible, plain wording without
ANSI where required, and the existing single completion and newline rules.
It MUST NOT change validation, answer persistence, outcome classification,
write-state reporting, or cancellation.

Counted `Added` and `Already present` outcome groups MUST remain vertical.
Actual reference additions MUST retain their dependency result without a
separate answer-saving sentence or inventory. Answer-only sentences MUST NOT
gain counts, reference groups, answer payloads, or an `Answers saved` heading.
Formatting-only updates and true canonical no-ops MUST retain their established
distinct messages and styling.

#### Scenario: Two layers receive new answers

- **WHEN** existing dependencies are requested as tooling, rules, tooling and both distinct layers receive new answers in app
- **THEN** completion reports `Saved answers for tooling and rules to app.`
- **AND** it preserves request order without duplicate names, counts, or answer values

#### Scenario: Three layers receive new answers

- **WHEN** tooling, rules, and ui receive new answers without new references in app
- **THEN** completion reports `Saved answers for tooling, rules, and ui to app.`

#### Scenario: Only one requested layer receives answers

- **WHEN** several existing layers are requested but only rules receives new answers
- **THEN** completion reports `Saved answers for rules to app.`
- **AND** fully answered layers and optional skips do not enter the sentence

#### Scenario: Guided introductions use the same grammar

- **WHEN** guided add requests tooling and rules for app after verification and deduplication
- **THEN** its introduction reads `Add tooling and rules to app`
- **AND** requesting ui as a third distinct layer produces `Add tooling, rules, and ui to app`

#### Scenario: Reference results stay vertical

- **WHEN** two requested layers are newly added and one was already present
- **THEN** completion retains its destination headline and counted vertical Added and Already present groups
- **AND** new answers do not produce a second inline summary

#### Scenario: Delivery and persistence remain unchanged

- **WHEN** equivalent answer-only updates complete through guided collection and prompt-free inline or file input
- **THEN** they use the same grammatical sentence on their established completion streams
- **AND** the validated saved answers, success status, and single-report behaviour remain unchanged
