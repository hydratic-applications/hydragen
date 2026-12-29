## MODIFIED Requirements

### Requirement: Share bounded read-only direct-dependency verification

The library MUST expose reusable, read-only checks for the prerequisites used by
add, independently of terminal rendering and mutation. Add MUST load and validate
the current layer manifest, every existing direct local dependency, and each
supplied local target before editing. Each target MUST be a directory with a
supported layer manifest in that directory. Target verification MUST use shared
discovery, loading, parsing, and the maintained schema; filename presence alone
MUST NOT be sufficient, and target ancestors MUST NOT be searched.

Existing published declarations MUST be validated offline for name/version syntax
and included in direct name checks without claiming existence. Direct verification
MUST NOT audit dependency chains. For genuinely new local relationships only,
add MUST additionally perform the bounded read-only proposed-edge reachability
check specified below. This MUST NOT introduce transitive answer collection,
graph-wide name uniqueness, published fetching, or a validate CLI.
Structured results MUST preserve source/content paths, relationship failures,
and discovery information needed for warnings, including when loading fails.

#### Scenario: Target has no layer manifest

- **WHEN** a supplied directory has no supported layer manifest but its parent does
- **THEN** verification fails for that target without borrowing the parent's layer manifest

#### Scenario: Target layer manifest is malformed or schema-invalid

- **WHEN** the selected target layer manifest cannot be read, parsed, or validated
- **THEN** add reports the target-specific failure without modifying the current layer manifest

#### Scenario: Existing local dependency is broken

- **WHEN** an already-declared direct local dependency is missing or invalid
- **THEN** add reports the failure and makes no update
- **AND** does not infer a name or bypass uniqueness checking to add other sources

#### Scenario: Existing published declaration does not require network access

- **WHEN** the current layer manifest includes a syntactically valid exact published reference
- **THEN** verification uses its declared name without network access
- **AND** does not claim that the published layer exists

#### Scenario: A new relationship requires an unavailable transitive local source

- **WHEN** a new local source's proposed-edge reachability check encounters an unavailable local dependency and cannot otherwise prove a return path
- **THEN** add reports an attributed incomplete-check failure without staging or writes
- **AND** it does not claim that a cycle was proven or fetch a published source

#### Scenario: A re-add does not audit a dependency chain

- **WHEN** the requested local source is already a direct dependency and its own local dependency is unavailable
- **THEN** direct verification validates the requested source without traversing that chain
- **AND** it does not claim that the full dependency graph is valid

#### Scenario: Other operations reuse verification

- **WHEN** a library caller requests the direct-relationship checks without a terminal or edit
- **THEN** it receives the same structured validity results without writes or presentation side effects

## ADDED Requirements

### Requirement: Distinguish an incomplete local reachability check from a proven cycle

Add MUST stop before questions, formatting, staging, or writes when a new
relationship's local reachability check cannot complete because of an unavailable,
unreadable, invalid, or CLI-incompatible transitive local source, or exhausted
finite work budgets. It MUST attribute the failure to the proposed relationship,
retain useful cause and edge/file context, and MUST NOT call it a proven cycle.
If another explored branch proves a path back to the destination, that proven
cycle MUST take precedence over incomplete evidence for that relationship.
Published references MUST remain deliberate offline boundaries, not missing
local evidence to fetch or infer.

Graph-work counters MUST be shared across proposed sources in an invocation.
Allow up to 4,096 distinct canonical directories admitted to graph traversal,
including roots and direct-loader-cache hits, and 32,768 processed stored-reference
occurrences, including published/repeated references and replay for another
source. Charge before the bounded operation; exactly reaching a limit MUST
remain allowed, while attempting further charged work MUST produce an incomplete
check. Already admitted identities MUST NOT consume another directory admission.
Per-source visited/predecessor state MUST remain independent so shared graph
observations cannot suppress a return path for another source. These counters
MUST NOT be described as wall-clock or maximum-valid-depth guarantees.

#### Scenario: A local transitive source cannot be inspected

- **WHEN** no return path has been proven and local inspection cannot complete
- **THEN** the error identifies the proposed relationship whose check failed and the affected source or file with its actual cause
- **AND** no cycle claim, prompts, or writes occur

#### Scenario: A finite work budget prevents completion

- **WHEN** the local reachability check exhausts its documented finite work budget before completing
- **THEN** it reports an incomplete check and leaves files unchanged
- **AND** it does not claim a cycle or declare that deeper dependency chains are invalid

#### Scenario: Another branch proves a cycle despite incomplete evidence

- **WHEN** an unavailable local branch is encountered but a later branch proves a path back to the destination within the budget
- **THEN** the proposed relationship is refused with the proven-cycle diagnostic rather than a misleading incomplete-check-only diagnostic

#### Scenario: Several proposed sources share traversal work

- **WHEN** a batch contains new sources sharing transitive local directories
- **THEN** each source has an independent reachability check using shared observations and invocation-wide counters
- **AND** cached replay consumes reference work but not a second admission for a known directory

### Requirement: Attribute a newly introduced circular dependency to the proposed relationship

For a genuinely new local dependency from destination A to source B, add MUST
reject the proposed relationship when a path through B's existing local
dependencies back to A is proven. It MUST identify source identity through
resolved local directories, not matching names. Relative transitive references
MUST resolve from their own declaring layer manifest directories.

A pre-existing downstream cycle that does not return to A MUST NOT itself
produce this add refusal. Checking MUST terminate on revisited nodes and continue
other unexplored branches. Shared dependencies MUST NOT be mistaken for a cycle.
Unrelated existing branches of A MUST NOT be audited by this extension.
Re-adds, answer-only and formatting-only updates MUST NOT trigger this new-edge
check; established direct verification MUST remain in effect.

The error MUST explain that adding B to A would create a circular dependency and
show one proven chain including the proposed edge. It MUST use shared diagnostic
composition, ordered batch attribution, and one accurate no-change result.
Proven-cycle rejection MUST precede answer collection, formatting, staging, and
writes. Published references MUST remain opaque offline boundaries; names alone
MUST NOT be treated as proof of a return to a local layer.

#### Scenario: A proposed edge closes a two-layer cycle

- **WHEN** layer-b already depends locally on layer-a and layer-a requests layer-b as a new dependency
- **THEN** add refuses the proposed edge and explains `layer-a -> layer-b -> layer-a`
- **AND** it does not write or present this as a name conflict

#### Scenario: A proposed edge closes a longer cycle

- **WHEN** layer-y depends on layer-z, layer-z depends on layer-x, and layer-x requests layer-y
- **THEN** add refuses the proposed edge and explains `layer-x -> layer-y -> layer-z -> layer-x`

#### Scenario: A pre-existing downstream cycle is not the user's new error

- **WHEN** layer-b and layer-c already depend on one another, neither leads back to layer-a, and layer-a requests layer-b
- **THEN** the downstream cycle does not itself reject the proposed relationship
- **AND** traversal terminates without a graph-audit diagnostic

#### Scenario: A downstream cycle does not hide another return path

- **WHEN** layer-b has a pre-existing cycle through layer-c and another branch leads back to layer-a
- **THEN** adding layer-b to layer-a is refused based on the proven return path to layer-a, not merely the downstream cycle

#### Scenario: Two branches share a dependency

- **WHEN** distinct branches reach the same local layer without any path back to the destination
- **THEN** that repeated visit does not produce a circular-dependency refusal

#### Scenario: An operation adds no new relationship

- **WHEN** requested sources are already direct dependencies and only answers or canonical formatting may change
- **THEN** this extension does not audit their transitive graph
- **AND** established direct verification still runs

#### Scenario: Published syntax does not establish a local cycle

- **WHEN** traversal encounters a published reference sharing the destination layer's name
- **THEN** it does not infer a return path to the local destination or fetch the published source

#### Scenario: A batch member would create a cycle

- **WHEN** one proposed new edge closes a proven local cycle and another source is otherwise valid
- **THEN** add rejects the batch before prompts or writes and attributes the cycle to the relevant proposed edge
- **AND** it reports no changes once for the complete diagnostic

### Requirement: Distinguish confirmed local self-dependencies from name conflicts

Direct-dependency verification MUST return a dedicated structured self-dependency
failure when a successfully resolved and loaded local source has the same
directory identity as the current layer. This MUST apply to supplied paths and
existing direct local declarations, before ordinary name-conflict handling, and
MUST NOT additionally emit a name conflict for that same occurrence.

The check MUST reuse existing directory identity, source classification, loading,
and safety rules. It MUST NOT infer self-dependency from path spelling, name
equality, or layer manifest file identity alone. Different local directories with
the current layer's name and existing published name collisions MUST retain
ordinary name-conflict handling. Supplied published additions MUST retain their
unsupported-feature refusal.

Self-dependency MUST fail before answer collection, canonical formatting,
staging, or mutation, without bypassing current-layer validation, compatibility
enforcement, or current-layer-manifest symlink refusal. Independent failures MUST
still be collected in established order.

#### Scenario: Add the current directory

- **WHEN** a valid current layer is selected and `hydragen add .` resolves its source to that layer directory
- **THEN** verification returns a dedicated self-dependency failure
- **AND** no answer prompt, formatting, staging, or write occurs

#### Scenario: Alternate local paths identify the current layer

- **WHEN** an absolute path, redundant relative path, or supported directory-symlink alias resolves to the current layer directory
- **THEN** verification reports the same self-dependency cause rather than a generic name conflict

#### Scenario: Nested invocation keeps the declaring-directory base

- **WHEN** add is invoked below the current layer directory and receives `.`
- **THEN** the source resolves from the selected layer manifest directory and is rejected as a self-dependency
- **AND** it is not resolved from the invocation directory

#### Scenario: An existing declaration points to the current layer

- **WHEN** a direct stored local reference resolves to the current layer directory
- **THEN** verification identifies that existing declaration as a self-dependency
- **AND** refuses the entire operation without repairing or removing the declaration

#### Scenario: A distinct local layer has the current name

- **WHEN** a local dependency declares the current layer name but resolves to a different directory
- **THEN** verification retains the ordinary name-conflict failure
- **AND** it does not claim that the layer depends on itself

#### Scenario: A published name matches the current layer name

- **WHEN** an existing published declaration has the current layer name
- **THEN** verification retains name-conflict handling without inferring local identity
- **AND** a supplied published addition still receives the existing unsupported-feature refusal

#### Scenario: A prerequisite or path cannot be verified

- **WHEN** current-layer validation or compatibility fails, its selected layer manifest is a refused symlink, or a local path cannot be resolved
- **THEN** the established prerequisite or path failure is retained rather than replaced with a guessed self-dependency

#### Scenario: A batch includes self-dependency and another failure

- **WHEN** independent sources include a confirmed self-dependency and a missing local directory
- **THEN** both failures are retained in established source order
- **AND** no valid member of the batch is added

### Requirement: Present concise cause-specific local self-dependency errors

The self-dependency diagnostic MUST use `A layer cannot be added to itself.` as its
problem summary through shared diagnostic composition. A single supplied `.`
failure invoked from the current layer directory MUST include only that problem
and one `No files were changed.` state block, apart from existing prerequisite
warnings. Attempted self-adds MUST NOT include a tip, including aliases and nested
invocations; their useful source/base attribution MUST remain available.

Single non-`.` arguments MUST retain one escaped source detail. Existing
declarations MUST retain their existing-dependency attribution and use
`Remove this self-dependency from the current layer manifest.` as the correction.
Relative paths MUST retain useful declaring-directory base context for nested
invocations. Multiple failures MUST use existing counted, ordered source groups,
without repeating a group's source label inside its content, and one overall
no-change state.

Self-dependency diagnostics MUST omit generic name-uniqueness explanations,
rename advice, conflicting-source rows, and redundant current/requested identity
paths. Existing escaping, warning ordering and deduplication, stream, failure
status, opening separation, colour controls, and plain-output rules MUST remain
unchanged.

#### Scenario: Focused single-dot output

- **WHEN** `hydragen add .` fails solely because the source is the current layer and invocation is from that layer directory
- **THEN** stderr presents the self-dependency summary and no-change result without a tip, source row, or conflict-path rows
- **AND** stdout has no success result and the command exits nonzero

#### Scenario: An alias needs attribution

- **WHEN** a single absolute or non-`.` relative alias identifies the current layer
- **THEN** the diagnostic retains the original escaped source reference once without printing duplicate resolved identity paths

#### Scenario: Nested invocation needs base context

- **WHEN** a relative self-dependency is reported from a nested invocation whose directory differs from the selected current layer directory
- **THEN** the diagnostic retains the established declaring-directory base so the source interpretation is clear

#### Scenario: Stored self-dependency needs a different recovery

- **WHEN** the rejected self-dependency is already declared in the current layer manifest
- **THEN** its existing-dependency label identifies the declaration and the tip tells the developer to remove that self-dependency from the current layer manifest
- **AND** it does not suggest renaming the layer or merely choosing another argument

#### Scenario: Self-dependency appears in a multi-error report

- **WHEN** self-dependency is one of several independent failures
- **THEN** its ordered source group contains the focused problem and appropriate correction without redundant source detail
- **AND** the whole report contains one no-files-changed result

#### Scenario: Plain and styled output convey the same cause

- **WHEN** self-dependency is reported in eligible styled output, colour-disabled terminals, redirected output, or CI
- **THEN** the summary, attribution, recovery, and state retain equivalent meaning under existing presentation gates
- **AND** hostile path text remains escaped and cannot create terminal actions or diagnostic lines
