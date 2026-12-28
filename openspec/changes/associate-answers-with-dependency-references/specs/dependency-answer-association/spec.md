## ADDED Requirements

### Requirement: Derive answer keys offline from stored declarations

Hydragen MUST derive local answer keys from exact stored reference strings and
published keys from classified versionless names, including scope. Derivation MUST
use the shared schema-backed reference API, with no source reads, registry access,
normalization, or independent reference grammar. Published prerelease/build data
MUST NOT appear in the key. Display names and answer keys MUST remain distinct.

#### Scenario: Local directory name differs from its declared name

- **WHEN** `../shared-ui` declares name `design-system`
- **THEN** its answer key is `../shared-ui`, derivable without reading that source

#### Scenario: Scoped versioned dependency

- **WHEN** the declaration is `@team/tooling@2.0.0-beta.1+build.7`
- **THEN** its key is `@team/tooling`
- **AND** future version changes do not themselves change the association key

### Requirement: Validate document-local answer associations without source access

A shared check separate from structural schema validation MUST reject duplicate
derived keys and require each saved answer group to match exactly one direct
declaration. It MUST run for complete-document validation, loading, and final
candidates, with attributed locations and no source lookup or writes. Declarations
without answers MUST remain valid. Structural field/standalone-map validation MUST
remain independent of unavailable declaration context.

#### Scenario: Orphan or legacy local name group

- **WHEN** only `../shared-ui` is declared but `answers` contains `design-system`
- **THEN** complete-document association fails without guessing the source's name
- **AND** reports the group and accepted declaration-derived keys without mutation

#### Scenario: Two published versions collide

- **WHEN** dependencies include `rules@1.0.0` and `rules@2.0.0`, even without answers
- **THEN** offline association rejects their duplicate derived key

#### Scenario: Reference spelling changes

- **WHEN** a declaration changes from `../ui` to `../layers/ui` but its answer group does not move
- **THEN** the old group is rejected as unassociated rather than automatically renamed

#### Scenario: A source is missing

- **WHEN** `../ui` is declared and its answer group is `../ui` but the source is unavailable
- **THEN** document-local association succeeds without claiming source existence or answer-value validity

### Requirement: Use effective keys consistently across answer routes

Saved, inline, file, prompted, and final-plan answers MUST use the same derived
keys. Add MUST derive keys from effective retained declarations after alias
deduplication. Supplied groups MUST belong to explicitly requested effective
sources; unrelated groups MUST fail. Source-question validation, saved/supplied
conflicts, required/optional presence, skipping, and prompt-free `--answers`
behaviour MUST remain unchanged. Prompt headers MUST retain declared name/question
context rather than substituting paths as layer names.

#### Scenario: Existing dependency is re-added by alias

- **WHEN** stored `../ui` and argument `/work/ui` identify the same verified layer
- **THEN** add reuses/inserts answers under `../ui` without rewriting that declaration
- **AND** supplied answers keyed only by `/work/ui` are not treated as `../ui`

#### Scenario: Repeated new sources use first retained spelling

- **WHEN** two aliases identify the same new local dependency
- **THEN** the first retained declaration supplies the answer key for all routes

#### Scenario: Answer values and diagnostics retain meaning

- **WHEN** path keys, slash/tilde question IDs, or arbitrary nested answer objects are used
- **THEN** persistence preserves values and diagnostics escape JSON Pointer components correctly
- **AND** no nested payload keys acquire association semantics

### Requirement: Reject legacy ambiguity without automatic migration

Hydragen MUST NOT silently migrate, merge, discard, or fall back to local
name-keyed groups. Failed association MUST prevent prompts or writes. Documentation
MUST mark the breaking change and explain manual outer-key conversion in saved
and supplied maps while preserving nested values. Future published upgrades MUST
NOT be represented as already implemented or automatically answer-compatible.

#### Scenario: Both old and new local keys exist

- **WHEN** a manifest has a correctly associated path group and an unassociated old name group
- **THEN** it fails rather than merging, choosing one, or deleting the other

#### Scenario: Published group is already versionless

- **WHEN** a group `rules` matches declaration `rules@1.2.0`
- **THEN** it needs no key migration
- **AND** association alone does not validate values against future versions
