## REMOVED Requirements

### Requirement: Preserve comments and unrelated content when editing

**Reason:** The user explicitly assigns whole-file presentation to Hydragen;
preserve configuration values rather than comments/source layout.
**Migration:** Use complete canonical serialization and exact decoded-value
verification from layer-manifest-formatting. No legacy-output switch.

### Requirement: Preserve YAML block-string meaning at insertion boundaries

**Reason:** Whole-file serialization removes insertion-boundary editing.
**Migration:** Preserve exact decoded string values through the canonical
encoder and established-decoder roundtrip rather than raw scalar source.

### Requirement: Retain multiline YAML flow layout during dependency insertion

**Reason:** Input collection layout is no longer an output preservation promise.
**Migration:** Accept valid flow input and produce canonical native output.

### Requirement: Verify source preservation independently of decoded equality

**Reason:** Insertion-only/source-byte reconstruction is superseded by canonical
whole-file output.
**Migration:** Use independent full expected canonical output, exact configuration
value checks and idempotence tests; retain independent atomic/no-write checks.

## MODIFIED Requirements

### Requirement: Verify the entire batch before appending in order

Add MUST establish existing-layer validity and verify the complete supplied batch
before writes. Independent failures MUST be collected in meaningful argument
order; unavailable prerequisites MUST NOT trigger speculative dependent checks.
Any failed verification MUST prevent both semantic and formatting writes.

The complete expected configuration MUST append only genuinely new references
in first-appearance request order, retain existing reference values/order and
insert only new validated answers. After successful verification/collection, add
MUST prepare canonical whole-file output even for semantic repeats.

#### Scenario: One member fails

- **WHEN** a supplied source or requested saved/supplied answer is invalid
- **THEN** no dependency, answer or formatting update is saved

#### Scenario: Semantic repeat requires formatting

- **WHEN** all requested dependencies/answers are already present but destination bytes are not canonical
- **THEN** add performs a formatting-only update through the same safe replacement path

#### Scenario: Canonical repeat requires no work

- **WHEN** values are unchanged and canonical candidate bytes equal the existing file
- **THEN** add succeeds without staging, replacement, inode/time changes or source writes

### Requirement: Replace the layer manifest through hidden sibling-file staging

Any changed canonical candidate, including formatting-only updates, MUST use
hidden sibling staging, original permissions, synchronization and atomic
replacement. The original MUST remain intact on handled pre-replacement failures.
No truncation, non-atomic copy fallback, post-replacement permission repair,
locks, stale-content checks or automatic concurrent merge MAY be added.

Cleanup MUST be attempted and failures reported with useful staging paths.
Abrupt termination leftovers, concurrent lost updates and limited metadata/
power-loss guarantees remain documented limitations. Only byte-identical
candidates MUST bypass staging.

#### Scenario: Formatting replacement completes

- **WHEN** a formatting-only canonical candidate replaces the destination
- **THEN** it uses the same permission and cleanup guarantees as a semantic update

#### Scenario: Replacement fails

- **WHEN** staging or replacement fails before commit
- **THEN** the original remains unchanged and cleanup/reporting retain actual known state

### Requirement: Report actual additions separately from pre-existing dependencies

Completion MUST keep typed actual destination-write state separate from semantic
reference/answer changes. A formatting-only update MUST report
`Formatted layer manifest for <destination>.` once, using green success where
eligible, with plain text otherwise. It MUST NOT claim a dependency/answer was
added or that no file changed.

Semantic updates MUST retain the established verified-name single/grouped added
and already-present results and new-answer summaries, without listing payloads.
Groups MUST retain first-appearance request order, omit empty/unrequested groups
and not count repeated new arguments as already present. A single answer-only
update MUST retain `Saved answers for <dependency> in <destination>.`

Only unchanged canonical repeats MAY use existing no-changes-needed single/
grouped wording and shared blue informational styling. Formatting-only and
semantic writes MUST retain truthful post-write completion errors. Completion
uses stdout for unguided execution and the single stderr guided completion
otherwise; warnings/errors retain stderr. No new banner/session is introduced.
Shared colour/CI/redirection and name-emphasis rules remain unchanged.

#### Scenario: Repeat formats the layer manifest

- **WHEN** no dependency or answer is new but canonical formatting changes bytes
- **THEN** one formatting-success sentence names the destination and no no-op/addition claim appears

#### Scenario: Report fails after formatting commit

- **WHEN** formatting replacement succeeds but completion delivery fails
- **THEN** the error states that the layer manifest was already updated, not unchanged or cancelled

#### Scenario: Skipped optionals without new data

- **WHEN** guided add only skips unanswered optional questions
- **THEN** the completion reflects a formatting-only update if bytes changed, or a true no-op if already canonical
- **AND** no skipped answer key or substitute value is saved
