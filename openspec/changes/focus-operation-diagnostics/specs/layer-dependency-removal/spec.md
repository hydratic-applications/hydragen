## MODIFIED Requirements

### Requirement: Provide a prompt-free batch removal command

The CLI MUST provide `hydragen remove <layer> [<layer> ...]` with at least one
required `LAYER` argument through clap. It MUST remove only selected direct
declaration occurrences and safely owned saved answer members according to the
ownership requirement below. It MUST preserve uncertain/unrelated data rather
than guess ownership, reporting only operation-relevant limitations/consequences.
It MUST NOT prompt, require confirmation, delete source directories or
project/workspace/contribution files, fetch, render, capture contributions, traverse
dependency chains, contact a registry, mutate Git, or generate a lockfile.

Global `--non-interactive` MUST work before or after remove. Help and parser
failures MUST precede current-directory resolution, schema preparation, layer
discovery/loading, and mutation. No new flags, checking command, automatic migration
or orphan sweep MUST be introduced.

#### Scenario: Remove several dependencies without interaction

- **WHEN** safely resolved selections are supplied in a terminal or automation
- **THEN** removal prepares one batch update without questions or an introduction
- **AND** leaves source directories, content, contributions, workspace state, and Git unchanged

#### Scenario: Missing arguments do not inspect project state

- **WHEN** `hydragen remove` is invoked without arguments
- **THEN** it reports clap usage failure on stderr with the usage-error status
- **AND** no current-directory resolution, schema preparation, discovery, or write occurs

### Requirement: Reuse enclosing-layer discovery with selection-specific verification

Remove MUST search the invocation directory and parents through filesystem root,
crossing Git boundaries, stopping at the nearest occupied supported layer manifest
filename directory. It MUST use established filename priority, refuse a symlinked
or non-regular selected current file, and fail without lower-priority or ancestor
fallback on a selected-file error.

Remove MUST obtain a separate guarded decoded observation containing actual
selected path, format, original source and full decoded value, not fabricate a
fully loaded layer or valid metadata. Shared parser, duplicate-key, scalar,
UTF-8, resource and filesystem safety checks MUST remain blocking. A decoded object
root is required. A present dependencies member MUST be an array; missing or empty
dependencies MUST make selections unknown. Mixed arrays MUST remain inspectable
for exact-string selection without filtering unknown entries from later proofs.
Schema machinery setup failures MUST block.

Other destination metadata, invalid/missing name, own-question, answer-shape and
association findings MUST NOT alone block a removal whose prerequisites and
preservation proof pass. Maintained schema/root, reference, association and
question engines MUST remain authoritative for their respective callers.
Removal MUST obtain required schema-backed projection, classification and
ownership facts, but MUST NOT compile destination own questions or run broad
original/remaining/source-content audits solely to populate advisory warnings.
An unrequested audit's absence, limit or refusal MUST NOT trigger a warning.
Required decode/edit-resource limits and schema setup MUST remain distinct and
blocking; required checks MUST NOT be silently skipped.

An all-exact-reference batch MUST NOT inspect dependency directories or source
layer manifests, including selected and unselected sources. Published identities
MUST use shared offline classification. Duplicate warnings MUST occur at most
once per actually observed directory, before dependent errors.

If any argument needs name resolution, remove MUST establish every direct identity.
Each local source requires shared guarded read-only decoding, an object root and
schema-valid declared name, with stored paths resolved from the destination layer
manifest directory. Unrelated source structural/association findings MUST NOT alone
invalidate that name projection or trigger warnings. Removal MUST NOT compile/evaluate
dynamic source questions just for identity, traverse chains, infer names from
basenames/answer keys, or claim full source certification. Unavailable identities
and unclassified entries MUST block name uniqueness, including for published-name
requests, with exact-reference recovery. Warning preparation MUST NOT cause extra
source reads. A destination read as a source MUST NOT be reported as a separate
unchanged stale snapshot. Generic strict load, identity, validate, encode, add and
init contracts MUST remain unchanged.

#### Scenario: Nested invocation crosses a Git boundary

- **WHEN** remove runs below a layer with no nearer occupied supported filename
- **THEN** it selects that enclosing layer even across a Git boundary
- **AND** resolves stored paths from the selected layer manifest directory

#### Scenario: Nearest selected file cannot be safely interpreted

- **WHEN** the nearest selected layer manifest fails guarded decoding, has a non-object root or non-array dependencies, or is symlinked or non-regular
- **THEN** removal fails there without lower-priority or ancestor fallback

#### Scenario: Missing source is removed by exact reference

- **WHEN** an exact stored reference is selected and its source is missing, unreadable, or invalid
- **THEN** its declaration occurrences and provably owned answer member are removed without source access
- **AND** unavailable unselected sources do not block this all-exact batch

#### Scenario: Name lookup cannot establish a local identity

- **WHEN** a name-based request needs resolution and any local identity is unavailable or any declaration entry is unclassified
- **THEN** the full batch fails with the actual obstacle and exact-stored-reference recovery
- **AND** exactly matched requests in the same batch are not partially applied

#### Scenario: Existing names conflict

- **WHEN** different stored-reference groups have the requested declared name
- **THEN** name selection fails as ambiguous with attributed matches
- **AND** exact-reference selection remains available without guessing names

#### Scenario: Published removal is offline

- **WHEN** a valid published declaration is selected
- **THEN** its identity is established without registry access or an existence claim
- **AND** a published-name request still requires a complete direct-name universe

#### Scenario: Source defects unrelated to identity

- **WHEN** a source has an object root and valid name but invalid unrelated metadata, associations, or dynamic questions
- **THEN** the valid name remains usable for removal without warnings about those unrelated defects
- **AND** removal neither compiles its dynamic questions nor traverses unavailable transitive sources

#### Scenario: Destination identity or own questions are invalid

- **WHEN** destination name/metadata or own questions are invalid but removal's safety prerequisites pass
- **THEN** removal preserves them without unrelated findings warnings and uses the actual selected layer manifest path if no valid destination name exists
- **AND** does not compile own questions merely to audit them or claim they are valid

#### Scenario: Strict callers retain their contracts

- **WHEN** the same unrelated invalid content is passed to generic strict loading, validation, encoding, add or init
- **THEN** its existing strict acceptance and safety rules remain unchanged

#### Scenario: Self-reference source is the destination

- **WHEN** required name lookup reads the destination itself as a source
- **THEN** that observation is not reported as a separate unchanged source snapshot
- **AND** reporting uses the actual completed operation state

### Requirement: Delete complete associated answers and preserve unrelated values

Remove MUST retain original declaration-index-to-answer-key multiplicity through
the shared schema-backed reference/AnswerKey API, including unknown declarations.
It MUST freeze selected occurrence indices and original-reference groups before
candidate preparation. An answers-object member MUST be deleted in full only when
at least one proven owner is selected, all known owners are selected, and no
unresolved surviving declaration could own it. Whole deletion MUST include empty
or malformed member values and obsolete question IDs without compiling source
questions or validating deleted answers.

Known surviving owners MUST cause retention of their shared member. Any unresolved
surviving declaration MUST cause preservation of all answers. A non-object answers
value MUST be preserved opaque. Unknown selected entries MUST NOT be assigned
invented answer keys and MUST NOT block independently proven canonical-member
deletion. An invalid selected string MUST NOT obtain an answer key from mere text
equality. Unmatched/legacy members MUST be preserved without inferred name/path
ownership, migration, merging or orphan sweeping. A key matching a surviving
published declaration MUST retain its actual association regardless of possible
legacy intent.

Retention alone MUST NOT imply a warning. A withheld-cleanup warning MUST identify
an existing object member at a selected schema-derived key, with at least one
proven selected owner and no known surviving owner, whose deletion is prevented
by unresolved surviving ownership. It MUST describe uncertainty without claiming
exclusive selected ownership. Unmatched legacy groups, known shared surviving
ownership and opacity alone MUST remain silent; non-object contents MUST NOT be
interpreted to invent selected-group evidence.

Remove MUST preserve survivor dependency order and every unrelated decoded value,
including invalid metadata, author representation, own questions, extra data,
literal schema data and unrelated answer members. Removing the last declaration
MUST omit dependencies. If explicit whole-member deletions make the answers object
empty, remove MUST omit answers. It MUST preserve a pre-existing empty answers
object when no member was deleted. No answer-retention options, skip markers or
backup fields MUST be introduced. Intentional retention that becomes unmatched
after removal MUST remain preserved rather than silently repaired or refused;
report it only under the selected-cleanup relevance criterion above.

#### Scenario: A selected dependency has several answers

- **WHEN** its exclusively owned canonical group includes required, optional, or no-longer-declared question IDs
- **THEN** the entire member is deleted with its declarations
- **AND** unrelated answers and the current layer's questions retain exact decoded values

#### Scenario: Last dependency and answer group are removed

- **WHEN** the only declaration and its only provably owned answer member are selected
- **THEN** the result omits both dependencies and answers

#### Scenario: A selected dependency has no answer group

- **WHEN** that dependency is removed
- **THEN** removal succeeds and preserves an unrelated pre-existing empty answers object without a retention warning

#### Scenario: Source is re-added later

- **WHEN** the removed source is explicitly added again
- **THEN** none of its deleted saved answers remain to be reused

#### Scenario: Actual legacy-key example

- **WHEN** dependencies contains `../layer-a`, answers contains unmatched `layer-a`, and `../layer-a` is requested
- **THEN** the declaration is removed without source reads and the complete layer-a answer member is preserved silently
- **AND** normal exact-reference success does not guess ownership or claim valid remaining configuration

#### Scenario: Legacy example selected by name

- **WHEN** the same legacy-key document in layer-b is selected using `layer-a` and every direct name can be established uniquely
- **THEN** the result is only `Removed layer-a from layer-b.` with no unmatched/retained/configuration warning
- **AND** the unmatched legacy member remains unchanged

#### Scenario: Partial shared ownership

- **WHEN** two distinct published references derive the same answer key and only one is selected
- **THEN** removal preserves the complete shared member silently because its surviving owner still uses it
- **AND** neither the pre-existing collision nor its resolution alone triggers a warning

#### Scenario: Every shared owner selected

- **WHEN** all declarations deriving a key are selected and no unresolved declaration survives
- **THEN** removal deletes that key's complete member, including malformed values

#### Scenario: Unknown survivor prevents selected cleanup

- **WHEN** an existing object member has a proven selected canonical owner, no known surviving owner, and unresolved surviving ownership prevents its otherwise permitted deletion
- **THEN** removal preserves every answer value and reports that member's withheld cleanup after primary success
- **AND** it identifies uncertainty without claiming exclusive ownership or exposing payloads

#### Scenario: Unknown survivor without selected cleanup evidence

- **WHEN** an unknown declaration survives but no existing answer member meets the selected-cleanup criterion
- **THEN** all answers remain preserved without a blanket unknown-ownership warning

#### Scenario: Opaque answers container

- **WHEN** answers is a non-object value and exact declaration selection and preservation are safe
- **THEN** removal preserves that value unchanged without an opacity-only warning or an invented selected-answer claim

#### Scenario: Unknown selected string is not an invented owner

- **WHEN** an invalid exact string and a valid canonical owner are selected, no unresolved declaration survives, and answers has members matching both raw strings
- **THEN** only the independently proven canonical member is deleted
- **AND** the invalid string's text is not used to derive ownership and its unmatched member is retained silently

#### Scenario: Legacy-looking key belongs to a published survivor

- **WHEN** a local declaration is selected and a legacy-looking answer key matches a surviving published declaration
- **THEN** removal retains its actual published association without asserting historical local ownership or warning about incomplete selected cleanup

### Requirement: Prepare canonical output and replace atomically

Remove MUST freeze a typed plan containing selected original indices/reference
groups, deletable answer keys, retentions and permitted empty-container cleanup,
construct the exact expected full decoded value, and prove that only those planned
mutations apply. It MUST use shared native canonical serializers, guarded-reparse
the complete candidate and require exact decoded equality to that expected value
before staging. It MUST recheck operation prerequisites and authoritative
classification/ownership facts without a wholly valid-document proxy or an
unrequested whole-document audit. Finding counts or pointer-string equality MUST
NOT substitute for preservation proof.

Unrelated values MUST be preserved or lossy/unrepresentable output refused before
writing. Canonical readable native formatting, preferred logical order with TOML
grouping, LF endings and a final newline MUST apply; comments, quoting, layout and
physical object-member order are not preserved. Strict generic encoder/loader
contracts MUST remain unchanged; no default unchecked encoder MUST be introduced.

Removal MUST reuse hidden sibling staging, original permissions before replacement,
synchronization and close, atomic rename, and handled-failure cleanup. It MUST NOT
truncate in place, use copy fallbacks, add locks/stale checks/merges, or rewrite
source layer manifests. Cleanup failures MUST retain the staging path.
Documentation MUST retain concurrent lost-update, abrupt-termination leftovers,
and metadata/durability limitations.

#### Scenario: All five formats preserve intended data

- **WHEN** removal is prepared in YAML, YML, TOML, JSON, or JSONC
- **THEN** output uses the selected format's canonical presentation
- **AND** decoded differences are only selected occurrences, proven answer-member deletions, and specified empty-container cleanup

#### Scenario: Unrelated data cannot round-trip

- **WHEN** encoding or reparsing would change an unrelated value, including invalid retained content
- **THEN** removal fails before staging or destination mutation

#### Scenario: Findings move after deletion

- **WHEN** selected array deletion shifts possible finding locations or intentional retention produces an unmatched member
- **THEN** exact expected-value equality and typed prerequisites decide preservation, not finding counts or pointer equality
- **AND** only demonstrated selected-cleanup limitations qualify for outcome warnings

#### Scenario: Replacement and cleanup fail

- **WHEN** staging cannot be installed and cleanup fails
- **THEN** the diagnostic retains primary and cleanup failures with the staging path
- **AND** does not claim completed removal or universally unchanged files
- **AND** queued post-write warnings are not emitted

### Requirement: Integrate help and feedback with the shared CLI experience

Root help MUST list remove beside init and add. `remove -h` and `remove --help`
MUST follow shared width-aware clap/help presentation, with next-line argument
descriptions, practical single/batch examples and concise selection, safe cleanup
and scope explanations. Help MUST explain exact stored-path matching, whole-batch
unknown failures, source-independent exact selection versus source-dependent local
name lookup, proven answer deletion versus uncertain-data retention, and no content
deletion. It MUST exit zero on stdout before project access. Eligible terminals
MUST use shared styled headings/syntax; CI, redirection and explicit colour
controls MUST preserve readable plain help. Automatic help commands MUST remain disabled.

One effective reference-group removal MUST report
`Removed <dependency> from <destination>.`. Multiple removals MUST report
`Removed layers from <destination>.` followed by a `Removed (N):` list in
first-request order. Items MUST use names established by required name resolution,
otherwise unchanged stored references; sources MUST NOT be read merely for
feedback. Destination MUST be its schema-valid name if available, otherwise its
actual selected layer manifest path displayed through shared layer-context rules,
without an invented replacement name. Completion MUST occur once on stdout with
shared success styling/name emphasis when eligible; plain output MUST retain
wording without icons or ANSI.

After successful replacement, removal MUST attempt primary completion write/flush
before best-effort stderr warnings for demonstrated selected-cleanup limitations.
Warnings MUST NOT enumerate unrelated remaining destination/read-source findings,
all retained containers/members, or unrequested audit incompleteness. A relevant
warning MUST independently identify completed removal, useful member/file location
and the actual uncertainty preventing cleanup. It MUST NOT expose saved answer
payloads, nested validator text or schema/enum fragments, claim all selected answers
were deleted, or advertise an unimplemented checking command. At most 32 relevant
notices MUST be displayed invocation-wide; an overflow summary MUST describe omitted
relevant consequences, not a whole-configuration inspection failure. Necessary
selection, ownership and preservation checks MUST still finish or block.
Successful removal MUST NOT certify remaining configuration or source relationships.

Warnings/errors MUST go to stderr. No banner, guided frame or introduction MUST
appear. All output MUST share the invocation's first-output delivery state:
exactly one initial blank line when all standard streams are terminals and CI is
disabled, independent of colour, on the first actual output's channel. CI or
redirected output MUST receive no added gap; warnings and reporting failures MUST
NOT repeat it. Duplicate-discovery warning timing/deduplication MUST remain unchanged.
Program delivery order MUST NOT promise cross-stream receipt order.

Errors MUST follow `docs/cli-diagnostics.md`: typed facts, shared composition,
trusted command usage/help, applicable causes/recovery, escaped display data and
truthful mutation state. Missing arguments MUST say
`Remove requires at least one layer.` Unknown selections MUST identify the
argument and accepted forms. Preparation/replacement failures MUST lead with the
requested removal and actual obstacle/state, including cleanup paths, and MUST NOT
deliver queued post-write warnings. Returned completion write/flush errors after
replacement MUST retain nonzero status and say the layer manifest was already
updated without rollback; queued routine post-write warnings MUST NOT follow.
Warning rendering/delivery MUST preserve already-updated state and best-effort
semantics, not fall back to preparation/no-change errors or introduce propagation.

#### Scenario: Help is reviewed at normal and narrow widths

- **WHEN** root and remove help are captured and viewed at established review widths
- **THEN** prose wraps without losing meaning and examples retain useful command structure
- **AND** help uses shared styling only when eligible, without branding, project access or a duplicated answer-input tutorial

#### Scenario: Terminal opening is shared across messages and streams

- **WHEN** remove emits a duplicate-discovery warning, primary success, relevant cleanup warning or reporting failure
- **THEN** only the first actual terminal output attempts the invocation-opening gap
- **AND** colour-disabled terminals retain it while CI/redirected streams do not add it

#### Scenario: Deduplicated named single result

- **WHEN** several arguments select only rules in destination app
- **THEN** the result is `Removed rules from app.` without batch groups or repeated names

#### Scenario: Exact path result needs no source name

- **WHEN** only stored `../rules-source` is selected in destination app
- **THEN** the result is `Removed ../rules-source from app.`
- **AND** no source is read to replace the reference with a display name

#### Scenario: Destination has no valid name

- **WHEN** removal succeeds in a destination with invalid or missing name
- **THEN** completion identifies the selected layer manifest using shared path context, without an unrelated name warning
- **AND** no invalid name is presented as validated identity

#### Scenario: Automation and styled terminal results agree

- **WHEN** the same batch succeeds in CI, redirected output, a colour-disabled terminal or an eligible styled terminal
- **THEN** wording, program order, streams and exit success remain consistent
- **AND** only the eligible styled terminal receives shared decoration

#### Scenario: Warning reporting is bounded but safety is not skipped

- **WHEN** more than 32 demonstrated selected-cleanup limitations exist
- **THEN** the warning includes a concise relevant-consequence overflow summary without answer payloads
- **AND** every necessary check still completes or the operation fails

#### Scenario: Failed preparation never claims retained-after-removal

- **WHEN** candidate preparation or replacement fails after retention facts were collected
- **THEN** the fatal diagnostic explains requested removal, actual obstacle and write state
- **AND** no queued warning claims completed removal, while already emitted discovery warnings remain truthful

#### Scenario: Completion delivery fails after replacement

- **WHEN** the fallible completion path returns a write/flush error after replacement
- **THEN** the CLI retains nonzero status and attempts an already-updated diagnostic without queued routine post-write warnings
- **AND** does not call it cancellation, claim no change or undo replacement

#### Scenario: Warning delivery itself fails

- **WHEN** primary completion succeeds and relevant cleanup warning delivery fails
- **THEN** warning delivery remains best effort without changing completed-write status
- **AND** any delivered warning is independently truthful regardless of cross-stream ordering

#### Scenario: Valid named source has dynamic questions

- **WHEN** a valid source with questions is selected by name
- **THEN** normal completion occurs without a source-question scope warning or full-source certification

#### Scenario: Unrequested audit cannot finish

- **WHEN** unrelated configuration would exceed an advisory audit budget or own-question inspection limit
- **THEN** remove does not run that audit merely for warnings or report its incompleteness
- **AND** required schema machinery, decode/edit-resource and preservation checks still finish or block

#### Scenario: Nested validation details contain saved answers

- **WHEN** underlying validator text could expose an answer value, enum or schema fragment
- **THEN** relevant cleanup warnings use only safe typed effects and locations
- **AND** unrelated findings are not printed through nested diagnostic details
