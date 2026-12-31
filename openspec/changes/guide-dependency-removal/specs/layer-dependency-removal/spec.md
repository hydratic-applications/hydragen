## MODIFIED Requirements

### Requirement: Provide a prompt-free batch removal command

The CLI MUST provide `hydragen remove [<layer> ...]`, removing only selected
direct declaration occurrences and safely owned saved answer members according
to the ownership requirement. It MUST preserve uncertain/unrelated data rather
than guess ownership, reporting only operation-relevant limitations/consequences.
Explicit selections MUST execute without prompts or confirmation. No selections MUST use
`guided-dependency-removal` when interaction is eligible; otherwise they MUST
return a missing-selection usage error before project access.

Remove MUST NOT delete source directories or project/workspace/contribution
files, fetch, render, capture contributions, traverse dependency chains, contact
a registry, mutate Git, or generate a lockfile.

Global `--non-interactive` MUST work before or after remove. Help and parser
failures MUST precede current-directory resolution, schema preparation, layer
discovery/loading, and mutation. Explicit argument verification failures MUST NOT
fall back to guided selection.
No new flags, checking command, automatic migration or orphan sweep MUST be introduced.

#### Scenario: Remove several dependencies without interaction

- **WHEN** safely resolved selections are supplied in a terminal or automation
- **THEN** removal prepares one batch update without questions or an introduction
- **AND** leaves source directories, content, contributions, workspace state, and Git unchanged

#### Scenario: Missing arguments do not inspect project state in automation

- **WHEN** remove has no selections and shared interaction eligibility is disabled
- **THEN** it reports the shared usage failure on stderr with status 2
- **AND** no current-directory resolution, schema preparation, discovery, or write occurs

#### Scenario: Missing arguments permit eligible guided selection

- **WHEN** remove has no selections and the shared interaction gate permits questions
- **THEN** it follows the guided dependency-removal requirements rather than returning the missing-selection error

### Requirement: Integrate help and feedback with the shared CLI experience

Root help MUST list remove beside init and add. `remove -h` and `remove --help`
MUST follow shared width-aware help presentation, next-line argument descriptions,
single/batch examples, and concise selection, cleanup and scope explanations.
Help MUST show optional positional selections and explain both guided bare use and
required explicit selections in automation. It MUST explain exact stored-path
matching, whole-batch unknown failure, source-independent exact/guided selection,
source-dependent name lookup, proven whole-member answer deletion versus uncertain
data retention, and no content deletion.
It MUST exit zero on stdout before project access. Eligible terminals MUST share
help styling, including trusted usage/example presentation; CI, redirection and
explicit colour controls MUST preserve readable plain help. Automatic help
commands MUST remain disabled.

One effective reference-group removal MUST report `Removed <dependency> from <destination>.`.
Multiple removals MUST report `Removed layers from <destination>.` followed by
a `Removed (N):` list. Explicit requests MUST retain first-request order and known
names when name lookup established them, otherwise stored references. Guided
results MUST retain declaration order and stored references without source reads.
Explicit completion MUST occur once on stdout without a guided frame or operation
introduction; guided completion MUST occur once in the stderr session without a
duplicate stdout result. All successful writes MUST use shared success
presentation and single-result name emphasis when eligible, and equivalent plain
wording without icons or ANSI otherwise. The empty-list
outcome MUST follow guided-dependency-removal's informational no-op policy.
Destination MUST be its schema-valid name if available, otherwise its actual
selected layer manifest path displayed through shared layer-context rules,
without an invented replacement name.

After successful replacement, removal MUST attempt primary completion write/flush
on its route's established channel before best-effort stderr warnings for
demonstrated selected-cleanup limitations. A withheld-cleanup warning MUST identify
an existing object member at a selected schema-derived key, with at least one
proven selected owner and no known surviving owner, whose deletion is prevented
by unresolved surviving ownership. It MUST describe uncertainty without claiming
exclusive selected ownership.

Warnings MUST NOT enumerate unrelated remaining destination/read-source findings,
all retained members/containers, or unrequested audit incompleteness. Unmatched
legacy groups, known shared surviving ownership and opacity alone MUST remain
silent; non-object contents MUST NOT be interpreted to invent selected-group
evidence. The inherited preservation/deletion plan MUST remain unchanged:
unknown survivors preserve all answers, and whole-member deletion requires at
least one proven selected owner, all known owners selected and no unresolved
surviving declaration. Invalid strings MUST NOT derive keys by text equality.

Removal MUST NOT compile destination own questions or run broad
original/remaining/source-content audits solely to populate warnings. Required
schema machinery/setup, guarded decoding/resources/filesystem safety,
classification, selection, ownership, representability and exact decoded
preservation proof MUST finish or block. Maintained schema authority and strict
generic/add/init contracts MUST remain unchanged.
Reporting MUST display at most 32 relevant notices invocation-wide; an overflow
summary MUST describe omitted relevant consequences, not whole-configuration
inspection failure. Required checks MUST NOT be budget-truncated.
Intentional name-only source-question scope or an unrequested audit's absence,
limit or refusal MUST NOT trigger warnings or full-source certification.
Broad report completeness alone MUST NOT be used as the relevance predicate.

Saved-answer warnings MUST use safe typed reasons and locations, not nested
validator text, enum/schema fragments or other routes that could expose payloads.
Each relevant warning MUST independently identify completed removal, useful
member/file location and the actual uncertainty preventing cleanup, without
repeating a success paragraph, depending on prior stdout receipt, claiming all
associated answers were deleted or advertising an unimplemented checking command.
Program delivery order MUST NOT promise cross-stream receipt order.
Post-replacement warning rendering/delivery MUST preserve typed
already-updated state and MUST NOT fall back to generic preparation/no-change
errors. A destination read as a source MUST NOT be reported as a separate
unchanged stale snapshot. Successful removal MUST NOT certify remaining
configuration or source relationships.

Filesystem path presentation MUST reuse shared typed layer-root/base and path-role
facts: default established layer-context paths to that layer's root, not a nested
invocation directory. Stored/supplied references, answer keys and metadata MUST
retain their spelling and MUST NOT be reinterpreted as display paths. Outside
paths MUST retain meaningful base/identity context and necessary absolute native
volume/ambiguity/real-path recovery fallbacks. Presentation MUST NOT add I/O or
canonicalization, subtract string prefixes, cancel symlink-sensitive components
blindly, or parse English/ANSI or opaque causes to shorten paths.

Warnings/errors MUST go to stderr. No banner MUST appear. All output paths MUST
share one invocation first-output state: one initial blank line when all standard
streams are terminals and CI is disabled, independent of colour; no added gap
for redirected/CI output. The first actual output's channel MUST own the gap and
subsequent warnings, sessions or reporting failures MUST NOT repeat it.
Duplicate-discovery warning timing and per-observed-directory deduplication MUST
remain unchanged.

Errors MUST follow `docs/cli-diagnostics.md`: typed facts, shared composition,
trusted command usage/help, relevant cause/recovery, escaped display data and
truthful mutation state. Ineligible missing-selection invocations MUST say
`Remove requires at least one layer.` and explain supplying selections or using
an eligible interactive terminal. Unknown explicit selections MUST identify the
argument and accepted forms. Preparation/replacement failures MUST lead with
requested removal and the actual obstacle/write state, including staging/cleanup
paths, and MUST NOT deliver queued post-write warnings. Returned
completion write/flush failures after replacement MUST retain nonzero status and
already-updated state without rollback; queued routine post-write warnings MUST
NOT follow. Warning delivery failures MUST NOT undo successful replacement or turn
best-effort diagnostics into completion failure; normal route-specific completion
has already been attempted. No descriptor probing or terminal reopening MUST be
introduced.
Existing terminal/CI/colour controls MUST apply.

#### Scenario: Help is reviewed at normal and narrow widths

- **WHEN** root and remove help are captured and viewed at established review widths
- **THEN** prose and examples remain useful, both removal routes and answer cleanup are explained, and no project access occurs

#### Scenario: Terminal opening is shared across messages and streams

- **WHEN** duplicate-discovery warnings precede dependent use or a session, or primary completion is followed by relevant warnings or reporting failure
- **THEN** only the first actual output attempts the opening gap under existing terminal gates

#### Scenario: Deduplicated named single result

- **WHEN** several explicit arguments select only `rules` in destination `app`
- **THEN** the result is `Removed rules from app.` without repeated names or batch groups

#### Scenario: Exact path result needs no source name

- **WHEN** only stored `../rules-source` is selected explicitly or through the picker in destination `app`
- **THEN** the result is `Removed ../rules-source from app.` on the route's completion stream
- **AND** no source is read merely for feedback

#### Scenario: Automation and styled explicit results agree

- **WHEN** the same explicit batch succeeds in CI, redirected output, colour-disabled or eligible styled terminals
- **THEN** wording, ordering, streams and success agree while decoration follows the shared gates

#### Scenario: Completion delivery fails after replacement

- **WHEN** explicit or guided completion returns a write/flush error after replacement
- **THEN** the CLI reports already-updated state with nonzero status, not cancellation or no change
- **AND** queued routine post-write warnings are suppressed without rollback

#### Scenario: Selected-cleanup limitation is reported after primary completion

- **WHEN** an existing canonical object member has a proven selected owner, no known surviving owner, and unresolved surviving ownership prevents otherwise permitted deletion
- **THEN** replacement and route-specific completion write/flush precede the best-effort warning identifying that member and uncertainty without saved payloads
- **AND** no warning claims full validity or unconditional answer deletion

#### Scenario: Unrelated retention remains silent

- **WHEN** either route preserves unmatched legacy groups, shared groups with known surviving owners, opaque answers alone or unrelated invalid content
- **THEN** normal completion occurs without warnings about those facts
- **AND** cleanup and exact decoded preservation remain unchanged

#### Scenario: Preparation or replacement fails with queued findings

- **WHEN** preparation or replacement fails after retention reasons were collected
- **THEN** the error explains the requested removal, concrete obstacle and actual no-change or staging-leftover state
- **AND** queued warnings do not claim completed removal

#### Scenario: Destination has no valid name

- **WHEN** either route safely removes declarations from a destination with invalid or missing name
- **THEN** completion identifies the actual selected layer manifest using shared layer-root-relative path context without an unrelated name warning
- **AND** no invalid name is presented as validated identity

#### Scenario: Unrequested inspection is not a reporting obligation

- **WHEN** explicit name lookup reads an otherwise valid source with dynamic questions
- **THEN** intentional name-only scope does not cause a warning or full-source certification
- **AND** an unrequested audit's absence or limits do not trigger broad warnings or warning-only question compilation
- **AND** required schema setup, guarded decoding, classification, selection and preservation checks still finish or block

#### Scenario: Warning delivery fails after replacement

- **WHEN** primary route-specific completion succeeds and relevant cleanup warning delivery fails
- **THEN** delivery stays best effort without changing completed-write status, and normal completion has already been attempted
- **AND** any delivered warning remains independently truthful regardless of cross-stream receipt order

#### Scenario: Relevant warnings are bounded without limiting safety

- **WHEN** more than 32 demonstrated selected-cleanup limitations exist
- **THEN** the report summarizes omitted relevant consequences without claiming configuration inspection failed
- **AND** every necessary selection, ownership and preservation check still finishes or blocks

#### Scenario: Nested invocation and unchanged references

- **WHEN** either route runs from `layer-b/src` and uses a selected layer manifest at the layer-b root
- **THEN** displayed `layer.yaml` denotes that root file with necessary base context, not `src/layer.yaml`
- **AND** exact stored picker/result references remain unchanged, including absolute references, without display-only filesystem work

#### Scenario: Nested validation text could contain answers

- **WHEN** underlying validator text contains an answer payload or schema/enum fragment
- **THEN** relevant cleanup warnings emit only typed effects and useful locations
- **AND** unrelated findings are not printed through nested diagnostic details
