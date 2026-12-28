## ADDED Requirements

### Requirement: Offer guided removal only for eligible argument-free invocations

Without positional selections, remove MUST use the shared interaction eligibility:
all standard streams are terminals, CI is disabled and `--non-interactive` is
absent. Colour controls and `TERM=dumb` MUST NOT independently disable questions.
Any explicit positional selection MUST keep execution prompt-free, even if
verification fails. Help and other parser failures MUST precede operational work.
Ineligible argument-free invocations MUST return the shared missing-selection
usage error with status 2 on stderr before current-directory resolution, schema
preparation, layer manifest discovery or writes. They MUST NOT read piped answers
or reopen a terminal.

#### Scenario: Bare remove in an eligible terminal

- **WHEN** remove has no selections and the shared interaction gate permits questions
- **THEN** it prepares current-layer dependency choices for a guided session

#### Scenario: Explicit selections never fall back to the picker

- **WHEN** one or more selections are supplied, including an unknown selection
- **THEN** the existing explicit route succeeds or fails without questions

#### Scenario: Automation supplies no selections

- **WHEN** no selections are supplied with CI, any redirected stream, or `--non-interactive` before or after remove
- **THEN** status 2 and actionable usage guidance are returned without project access or input reads

### Requirement: Build frozen choices without reading dependency sources

Guided preparation MUST reuse existing current-layer discovery, file-safety,
content validation and offline answer-association checks. It MUST offer each
direct declaration once in declaration order, displaying the escaped exact stored
reference, including full published version text. Choice values MUST retain typed
declaration identity independently of display text. Preparation and feedback MUST
NOT inspect dependency directories or source layer manifests, infer local names,
traverse chains, compile dependency questions, or access the network.

#### Scenario: Unavailable sources and identical declared names

- **WHEN** current content is valid but sources are missing, invalid, or share a declared name
- **THEN** each stored reference remains independently selectable without source access or name ambiguity checks

#### Scenario: Unsafe current layer

- **WHEN** the nearest selected current layer manifest is invalid, symlinked or non-regular
- **THEN** preparation fails before the picker without fallback or writes

#### Scenario: References contain terminal controls

- **WHEN** stored references contain display-control characters
- **THEN** labels are escaped before styling while selection retains the unchanged reference and declaration identity

### Requirement: Require deliberate native multi-selection

For a non-empty dependency list, guided removal MUST introduce
`Remove dependencies from <destination>` once through the shared cliclack session,
then show a native multi-select labelled `Dependencies to remove`.
The local guidance MUST state that selected dependencies and saved answers are
removed, not source or project files, and explain native selection/submission keys.
No item MUST be preselected. Empty submission MUST retain the picker with
required-selection correction and no writes. Valid submission MUST proceed
without a separate confirmation. Controls MUST reuse init/add theme, scrolling,
plain/basic presentation, and foreground terminal ownership.

#### Scenario: Enter without selecting anything

- **WHEN** a developer submits an empty selection
- **THEN** the picker stays active with useful correction and no staging or formatting

#### Scenario: Several items selected in a long list

- **WHEN** a developer navigates and toggles items before submitting
- **THEN** native scrolling preserves every choice and the selected removal batch follows declaration order

### Requirement: Cancel or finish through the shared session once

Escape/Ctrl-C MUST deliberately cancel with one shared red cancellation report,
nonzero exit and no file changes. Input loss, unexpected I/O or rendering failures
MUST remain errors, not reported cancellation. After valid submission, the typed
selection MUST belong to the same frozen current-layer snapshot used for display;
invalid selection identities MUST fail without writes. The plan MUST reuse
existing answer-group cleanup, canonical validation and atomic replacement.

Successful guided completion MUST occur once on stderr with established removal
wording and stored references, without a duplicate stdout result. Warnings,
introductions, errors and completion MUST share the invocation opening state.
Returned reporting failures after replacement MUST retain already-updated state
and nonzero status without rollback or a no-change claim.

#### Scenario: Cancel after toggling choices

- **WHEN** Escape or Ctrl-C is observed before accepted submission
- **THEN** cancellation is reported once and declarations, answers, layout and source/project files are unchanged

#### Scenario: Guiding uses one snapshot

- **WHEN** choices are accepted after display
- **THEN** the plan selects those declarations from the original validated snapshot without reloading into different array positions
- **AND** no new lock, stale-content check or concurrent-merge guarantee is implied

#### Scenario: Guided removal succeeds

- **WHEN** one or several selected declarations are atomically removed
- **THEN** their complete answer groups are removed together and all unrelated values are preserved
- **AND** completion is delivered once through the stderr session using declaration-order stored references

#### Scenario: Reporting fails after replacement

- **WHEN** prefix, completion write or flush delivery returns an error after replacement
- **THEN** the failure says the layer manifest was already updated and does not become cancellation or repeat the opening gap

### Requirement: Empty dependency lists are read-only informational outcomes

After complete current-layer validation, no direct dependencies MUST yield
`No dependencies to remove from <destination>.` with successful shared
informational presentation on stdout. It MUST NOT open a guided session, picker,
or confirmation, canonicalize the destination, create staging files, or delete
empty containers. Orphan answers and other invalid content MUST still fail
validation instead of being treated as an empty list.

#### Scenario: Noncanonical destination has no dependencies

- **WHEN** an eligible bare invocation loads a valid destination with no dependencies or an empty dependency array
- **THEN** it reports the informational no-op and retains identical bytes, inode and modification time

#### Scenario: Empty list cannot hide orphan answers

- **WHEN** the destination has answers that associate with no declaration
- **THEN** it reports the existing association failure without picker, formatting or orphan cleanup
