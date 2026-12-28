## MODIFIED Requirements

### Requirement: Share bounded read-only direct-dependency verification

The required version declaration MUST be read from `hydragen`; a former
`compatibility` property MUST NOT satisfy it or override its value.
The library MUST expose reusable, read-only checks for the prerequisites used by
add, independently of terminal rendering and mutation. Add MUST load, validate,
and enforce compatibility for the current layer manifest, every existing direct
local dependency, and each supplied local target before questions, staging, or
editing. Each target MUST be a directory with a supported layer manifest in that
directory. Target verification MUST use shared discovery, loading, parsing, the
maintained schema, and the early running-version guard; filename presence alone
MUST NOT suffice, and target ancestors MUST NOT be searched.

Existing published declarations MUST be validated offline for name/version syntax
and included in name checks without claiming existence or compatibility of their
unavailable source. Checks MUST NOT traverse targets' dependency chains or
implement a validate CLI. Loading a target MUST still validate its own declaration
syntax. Structured results MUST preserve source/content paths, compatibility
facts, relationship failures, and discovery information for warnings, including
when loading fails.

#### Scenario: Target has no layer manifest

- **WHEN** a supplied directory has no supported layer manifest but its parent does
- **THEN** verification fails for the target without borrowing the parent's layer manifest

#### Scenario: Target layer manifest is malformed or schema-invalid

- **WHEN** the selected target cannot be read, parsed, or validated
- **THEN** add reports the target-specific failure without modifying the current layer manifest

#### Scenario: Existing local dependency is broken

- **WHEN** an existing direct local dependency is missing, invalid, or excludes the running CLI
- **THEN** add reports the failure and makes no update
- **AND** it does not infer a name or bypass checks to add other sources

#### Scenario: Existing published declaration does not require network access

- **WHEN** the current layer includes a syntactically valid exact published reference
- **THEN** verification uses its declared name without network access
- **AND** does not claim that its source exists or supports the running CLI

#### Scenario: Direct verification does not resolve a dependency chain

- **WHEN** a target supports the running CLI and its own local dependency is unavailable
- **THEN** add does not follow that dependency to verify existence or compatibility
- **AND** does not claim that the full graph is valid

#### Scenario: Other operations reuse verification

- **WHEN** a library caller requests direct-relationship checks without terminal or edit
- **THEN** it receives the same structured results, including compatibility, without writes or presentation effects

#### Scenario: Current layer is unsupported

- **WHEN** the selected current layer has missing, invalid, or unmet compatibility
- **THEN** add fails on that prerequisite before source questions or mutation
- **AND** it does not fall back to another layer manifest or ancestor

#### Scenario: Requested source is unsupported in a batch

- **WHEN** one requested source verifies and another has an unmet requirement
- **THEN** add rejects the entire batch and retains ordered independent failures
- **AND** it saves no dependencies or answers and creates no staging file

## ADDED Requirements

### Requirement: Repeats and formatting do not bypass or revise compatibility

All-repeat, answer-only, and formatting-only paths MUST enforce the same
compatibility checks before success or staging. Successful updates MUST preserve
the destination's accepted compatibility string unchanged. Add MUST NOT insert a
missing field, widen a requirement, raise its minimum, or rewrite source layers.
The existing canonical encoder, exact decoded-change proof, atomic replacement,
permission preservation, cancellation, and truthful result rules MUST remain.

#### Scenario: Semantic repeat with an unsupported layer

- **WHEN** a requested dependency is already present but the destination or checked direct source excludes the CLI
- **THEN** add fails rather than reporting a no-op or formatting the destination

#### Scenario: Later supported CLI performs formatting

- **WHEN** a compatible CLI produces a formatting-only update
- **THEN** the declaration retains its exact decoded text
- **AND** only the destination is rewritten through established safe replacement
