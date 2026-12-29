## MODIFIED Requirements

### Requirement: Provide a prompt-free batch removal command

The CLI MUST provide `hydragen remove <layer> [<layer> ...]` with at least one
required `LAYER` argument through clap. It MUST remove only selected direct
declaration occurrences and safely owned saved answer members according to the
ownership requirement below. It MUST preserve uncertain/unrelated data with
explicit outcome reporting rather than guess ownership.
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
preservation proof pass. Maintained schema/root, reference, association and question
engines MUST remain authoritative. Structural/association findings and inspectable
own-question findings MUST be collected through those shared engines; validity
rules MUST NOT be replaced by ad hoc grammars. Ordinary own-question invalidity,
profile/reference failures and resource-inspection refusals MUST be
reported as findings or not-fully-checked status, distinct from blocking
decode/edit-resource or machinery setup failure.
Removal MUST inspect destination-authored question definitions within its
advisory budget, not evaluate saved answer values against source question schemas.

An all-exact-reference batch MUST NOT inspect dependency directories or source
layer manifests, including selected and unselected sources. Published identities
MUST use shared offline classification. Duplicate warnings MUST occur at most
once per actually observed directory, before dependent errors.

If any argument needs name resolution, remove MUST establish every direct identity.
Each local source requires shared guarded read-only decoding, an object root and
schema-valid declared name, with stored paths resolved from the destination layer
manifest directory. Unrelated source structural/association findings MUST NOT alone
invalidate that name projection and MUST retain source attribution. Removal MUST
NOT compile/evaluate dynamic source questions just for identity, traverse chains,
infer names from basenames/answer keys, or claim full source certification.
Unavailable identities and unclassified entries MUST block name uniqueness,
including for published-name requests, with exact-reference recovery.
Warning collection MUST NOT cause extra source reads. A source observation that
identifies the destination itself MUST be deduplicated; after replacement final
destination findings MUST supersede its stale source snapshot, without reporting
it as a separate unchanged source file.
Generic strict load, identity, validate, encode, add and init contracts MUST remain
unchanged.

Intentional exclusion of dynamic source questions from name-only identity
inspection MUST NOT itself produce a warning or be treated as a known defect.
It MUST remain distinct from genuinely curtailed intended inspection and MUST
NOT imply complete source certification.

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
- **THEN** the valid name remains usable for removal with attributed structural/association findings
- **AND** removal neither compiles its dynamic questions nor traverses unavailable transitive sources

#### Scenario: Destination identity or own questions are invalid

- **WHEN** destination name/metadata or own questions are invalid but removal's safety prerequisites pass
- **THEN** removal preserves them with findings and uses the actual selected layer manifest path if no valid destination name exists
- **AND** an own-question inspection refusal is reported as not fully checked, not as valid configuration

#### Scenario: Strict callers retain their contracts

- **WHEN** the same unrelated invalid content is passed to generic strict loading, validation, encoding, add or init
- **THEN** its existing strict acceptance and safety rules remain unchanged

#### Scenario: Self-reference source is the destination

- **WHEN** required name lookup reads the destination itself as a source
- **THEN** that observation is deduplicated and successful reporting uses final destination findings
- **AND** it does not describe the stale source snapshot as a separate unchanged file

### Requirement: Match names and exact stored references predictably

For each argument, remove MUST first match unchanged string entries in the original
dependencies array. An exact match MUST select ALL occurrences of that identical
stored string as one effective reference group, even if the string is not a valid
dependency reference. Otherwise remove MUST resolve the argument as a declared name
across the complete direct identity universe. Identical references MUST form one
group for names too; zero matches MUST fail as unknown and multiple distinct
reference-group matches MUST fail as ambiguous.
Remove MUST NOT trim, lowercase, expand home/environment syntax, normalize paths,
infer paths from names, or accept filesystem aliases merely because they resolve
to the same source.

Scoped names and complete stored published references MUST work. Duplicate
arguments and name/reference selections of the same group MUST be deduplicated,
retaining first-request order for results and every original occurrence index for
mutation. Every argument MUST be checked before mutation; independent selection
errors MUST retain request order. Any failure MUST prevent the entire batch update
and formatting.

#### Scenario: Name and path select the same entry

- **WHEN** `rules` and stored `../rules` select the same reference group
- **THEN** all its occurrences are removed and the group is reported once in first-request order

#### Scenario: Directory basename differs from declared name

- **WHEN** stored `../config-source` declares `@team/rules`
- **THEN** either `../config-source` or `@team/rules` selects it
- **AND** bare `config-source` does not select it

#### Scenario: Alternate path spelling is not stored

- **WHEN** an argument resolves to the source directory but matches neither stored reference nor declared name
- **THEN** it is unknown and no file is changed

#### Scenario: Published selection includes a version

- **WHEN** `rules@1.2.0` is stored
- **THEN** `rules` or exact `rules@1.2.0` selects it when the respective prerequisites pass
- **AND** `rules@2.0.0` does not select that declaration

#### Scenario: Known and unknown requests are mixed

- **WHEN** a batch contains a known dependency and an unknown selection
- **THEN** no declarations, answers, or formatting are changed

#### Scenario: A later invocation repeats a completed removal

- **WHEN** no direct declaration matches the requested removed name or reference
- **THEN** removal fails as unknown rather than formatting or purging orphan answers

#### Scenario: Invalid exact strings and mixed entries

- **WHEN** dependencies contains repeated identical invalid strings, other strings and non-string entries, and the repeated string is requested exactly
- **THEN** removal selects every occurrence of that string as one result and preserves all other entries unchanged
- **AND** those unknown surviving entries prevent name lookup and answer-cleanup ownership assumptions

#### Scenario: Empty declaration universe

- **WHEN** dependencies is absent or an empty array
- **THEN** every requested selection is unknown and removal performs no formatting or writes

### Requirement: Delete complete associated answers and preserve unrelated values

Remove MUST retain original declaration-index-to-answer-key multiplicity through
the shared schema-backed reference/AnswerKey API, including unknown declarations.
It MUST freeze selected occurrence indices and original-reference groups before
candidate preparation. An answers-object member MUST be deleted in full only when
at least one proven owner is selected, all known owners are selected, and no
unresolved surviving declaration could own it. Whole deletion MUST include empty
or malformed member values and obsolete question IDs without compiling source
questions or validating deleted answers.

Known surviving owners MUST cause retention of their shared member with a reason.
Any unresolved surviving declaration MUST cause preservation of all answers and
an explicit withheld-cleanup warning. A non-object answers value MUST be preserved
opaque with a warning that cleanup was not performed. Unknown selected entries
MUST NOT be assigned invented answer keys and MUST NOT block independently proven
canonical-member deletion. An invalid selected string MUST NOT obtain an answer
key from mere text equality. Unmatched/legacy members MUST be
preserved without inferred name/path ownership, migration, merging or orphan
sweeping. A key matching a surviving published declaration MUST retain its actual
association regardless of possible legacy intent.

Remove MUST preserve survivor dependency order and every unrelated decoded value,
including invalid metadata, author representation, own questions, extra data,
literal schema data and unrelated answer members. Removing the last declaration
MUST omit dependencies. If explicit whole-member deletions make the answers object
empty, remove MUST omit answers. It MUST preserve a pre-existing empty answers
object when no member was deleted. No answer-retention options, skip markers or
backup fields MUST be introduced. Intentional retention that becomes unmatched
after removal MUST be explicitly reported, not silently repaired or refused merely
because a new association finding results.

#### Scenario: A selected dependency has several answers

- **WHEN** its exclusively owned canonical group includes required, optional, or no-longer-declared question IDs
- **THEN** the entire member is deleted with its declarations
- **AND** unrelated answers and the current layer's questions retain exact decoded values

#### Scenario: Last dependency and answer group are removed

- **WHEN** the only declaration and its only provably owned answer member are selected
- **THEN** the result omits both dependencies and answers

#### Scenario: A selected dependency has no answer group

- **WHEN** that dependency is removed
- **THEN** removal succeeds and preserves an unrelated pre-existing empty answers object

#### Scenario: Source is re-added later

- **WHEN** the removed source is explicitly added again
- **THEN** none of its deleted saved answers remain to be reused

#### Scenario: Actual legacy-key example

- **WHEN** dependencies contains `../layer-a`, answers contains unmatched `layer-a`, and `../layer-a` is requested
- **THEN** the declaration is removed without source reads and the complete layer-a answer member is preserved
- **AND** successful replacement reports the unmatched retained member without guessing ownership or claiming valid remaining configuration

#### Scenario: Legacy example selected by name

- **WHEN** the same legacy-key document is selected using `layer-a` and every direct name can be established uniquely
- **THEN** removal preserves the unmatched legacy member and reports that retention after successful replacement

#### Scenario: Partial shared ownership

- **WHEN** two distinct published references derive the same answer key and only one is selected
- **THEN** removal preserves the complete shared member and reports the surviving ownership reason
- **AND** it does not suppress that retention reason merely because the final collision is resolved

#### Scenario: Every shared owner selected

- **WHEN** all declarations deriving a key are selected and no unresolved declaration survives
- **THEN** removal deletes that key's complete member, including malformed values

#### Scenario: Unknown survivor prevents cleanup

- **WHEN** an exact selection is known but a non-string or unclassified declaration survives
- **THEN** removal preserves every answer value and explains that ownership prevented cleanup
- **AND** any resulting unmatched retained data is an explicit consequence, not a guessed deletion

#### Scenario: Opaque answers container

- **WHEN** answers is a non-object value and exact declaration selection and preservation are safe
- **THEN** removal preserves that value unchanged and reports that answer cleanup was not performed

#### Scenario: Unknown selected string is not an invented owner

- **WHEN** an invalid exact string and a valid canonical owner are selected, no unresolved declaration survives, and answers has members matching both raw strings
- **THEN** only the independently proven canonical member is deleted
- **AND** the invalid string's text is not used to derive ownership and its unmatched member is retained with a reason

#### Scenario: Legacy-looking key belongs to a published survivor

- **WHEN** a local declaration is selected and a legacy-looking answer key matches a surviving published declaration
- **THEN** removal retains its actual published association without asserting historical local ownership

### Requirement: Prepare canonical output and replace atomically

Remove MUST freeze a typed plan containing selected original indices/reference
groups, deletable answer keys, retentions and permitted empty-container cleanup,
construct the exact expected full decoded value, and prove that only those planned
mutations apply. It MUST use shared native canonical serializers, guarded-reparse
the complete candidate and require exact decoded equality to that expected value
before staging. It MUST recheck operation prerequisites and inspect authoritative
findings without a wholly valid-document proxy. Finding counts or pointer-string
equality MUST NOT substitute for preservation proof.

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

- **WHEN** selected array deletion shifts finding locations or intentional retention produces an unmatched member
- **THEN** exact expected-value equality and typed prerequisites decide preservation, not finding counts or pointer equality
- **AND** retention consequences are kept for successful outcome reporting

#### Scenario: Replacement and cleanup fail

- **WHEN** staging cannot be installed and cleanup fails
- **THEN** the diagnostic retains primary and cleanup failures with the staging path
- **AND** does not claim completed removal or universally unchanged files
- **AND** queued completed-retention warnings are not emitted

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
actual selected layer manifest path, without an invented replacement name.
Completion MUST occur once on stdout with shared success styling/name emphasis
when eligible; plain output MUST retain wording without icons or ANSI.

After actual successful replacement, removal MUST attempt best-effort stderr
warnings for retained data, remaining destination/read-source findings and
inspection limitations before normal stdout completion. Every such warning MUST
independently state completed removal and the relevant unchanged/remaining or
not-fully-checked fact, without depending on stream order. Findings MUST identify
the layer manifest and useful locations/reasons, distinguish remaining problems
from intentional retention consequences, and MUST NOT print saved answer payloads
or advertise a nonexistent checking command. Reporting MUST retain at most 32
findings within one invocation-wide displayed/inspection budget across destination
and already-read source documents, not a separate budget per file. Nonessential
inspection MUST stop at that budget while preserving compiler resource limits,
with an explicit incomplete marker distinct from a known defect; all necessary
selection, ownership and preservation checks MUST still finish or block. Successful
removal MUST NOT certify the remaining configuration or source relationships.

Intentional source-scope markers MUST NOT be used alone to trigger a generic
incomplete-inspection warning. Genuine budget exhaustion or an intended
own-question inspection refusal MUST still be reported explicitly.

Saved-answer warnings MUST use safe typed reasons and locations, not nested
validator text, enum/schema fragments or other routes that could expose payloads.
Retention reasons MUST identify container/member and why cleanup was withheld
independently of final findings, without claiming all associated answers were
deleted. Post-replacement warning rendering/delivery MUST preserve typed
already-updated state and MUST NOT fall back to generic preparation/no-change errors.

Warnings/errors MUST go to stderr. No banner, guided frame or introduction MUST
appear. All output MUST share the invocation's first-output delivery state:
exactly one initial blank line when all standard streams are terminals and CI is
disabled, independent of colour, on the first actual output's channel. CI or
redirected output MUST receive no added gap; warnings and reporting failures MUST
NOT repeat it. Duplicate-discovery warning timing/deduplication MUST remain unchanged.

Errors MUST follow `docs/cli-diagnostics.md`: typed facts, shared composition,
trusted command usage/help, applicable causes/recovery, escaped display data and
truthful mutation state. Missing arguments MUST say
`Remove requires at least one layer.` Unknown selections MUST identify the
argument and accepted forms. Preparation/replacement failures MUST lead with the
requested removal and actual obstacle/state, including cleanup paths, and MUST NOT
deliver queued completed-retention warnings. Returned completion write/flush errors
after replacement MUST retain nonzero status and say the layer manifest was already
updated without rollback. Warning delivery failures MUST NOT undo successful
replacement or turn best-effort diagnostics into completion failure.

#### Scenario: Help is reviewed at normal and narrow widths

- **WHEN** root and remove help are captured and viewed at established review widths
- **THEN** prose wraps without losing meaning and examples retain useful command structure
- **AND** help uses shared styling only when eligible, without branding, project access or a duplicated answer-input tutorial

#### Scenario: Terminal opening is shared across messages and streams

- **WHEN** remove emits a duplicate-discovery warning, retained-data warning, success or reporting failure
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
- **THEN** completion identifies the actual selected layer manifest path and remaining-name findings are warned
- **AND** no invalid name is presented as validated identity

#### Scenario: Automation and styled terminal results agree

- **WHEN** the same batch succeeds in CI, redirected output, a colour-disabled terminal or an eligible styled terminal
- **THEN** wording, order, streams and exit success remain consistent
- **AND** only the eligible styled terminal receives shared decoration

#### Scenario: Warning reporting is bounded but safety is not skipped

- **WHEN** more than 32 findings exist or own-question inspection cannot finish
- **THEN** the report includes an explicit incomplete/not-fully-checked marker without answer payloads
- **AND** every necessary selection, ownership and preservation check still completes or the operation fails

#### Scenario: Failed preparation never claims retained-after-removal

- **WHEN** candidate preparation or replacement fails after retention reasons were collected
- **THEN** the fatal diagnostic explains requested removal, actual obstacle and write state
- **AND** no queued warning claims completed removal, while already emitted discovery warnings remain truthful

#### Scenario: Completion delivery fails after replacement

- **WHEN** the fallible completion path returns a write/flush error after replacement
- **THEN** the CLI retains nonzero status and attempts an already-updated diagnostic
- **AND** does not call it cancellation, claim no change or undo the replacement

#### Scenario: Warning delivery itself fails

- **WHEN** retained-data warning delivery fails after successful replacement
- **THEN** warning delivery remains best effort and normal completion is still attempted
- **AND** any delivered warning is independently truthful regardless of cross-stream ordering

#### Scenario: Valid named source has dynamic questions

- **WHEN** a valid source with questions is selected by name and no warning-worthy issue or curtailed intended inspection exists
- **THEN** normal completion occurs without a warning solely about intentionally uncompiled source questions
- **AND** no complete source validation is claimed

#### Scenario: Intended inspection cannot finish

- **WHEN** the advisory budget is exhausted or intended own-question inspection is refused during otherwise safe removal
- **THEN** successful replacement is followed by a truthful incomplete-inspection warning
- **AND** it is distinguished from a known content defect or an intentional source-scope exclusion

#### Scenario: Nested validation details contain saved answers

- **WHEN** a saved-answer finding's underlying validator message includes an answer value, enum or schema fragment
- **THEN** the warning emits only its safe typed reason and useful location
- **AND** no saved payload is printed through nested diagnostic details
