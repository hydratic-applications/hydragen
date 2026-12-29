## MODIFIED Requirements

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
`Remove requires at least one layer.` A single unknown selection MUST identify the
unchanged argument and its reason together in the logical headline; for `layer-z`,
`Could not remove 'layer-z': it is not a dependency of this layer.` Recovery MUST
tell the developer to check the name or copy its entry from `dependencies` in the
actual selected layer manifest filename, using existing shared path/base context.
It MUST NOT replace that next action with unexplained selection jargon or unrelated
batch rules. Independent batch failures MUST retain ordered attributed causes.
Exact selection, name lookup, ambiguity, whole-batch refusal and source-access
contracts MUST remain unchanged; this is a feedback refinement, not new matching.

Preparation/replacement failures MUST lead with the requested removal and actual
obstacle/state, including cleanup paths, and MUST NOT deliver queued post-write
warnings. A single known action/reason MUST share the headline; opaque supporting
details MUST remain neutral. Authored compact prose MUST follow shared width-aware
wrapping with literal preservation; help keeps native wrapping. Returned completion
write/flush errors after replacement MUST retain nonzero status and say the layer
manifest was already updated without rollback; queued routine post-write warnings
MUST NOT follow. Warning rendering/delivery MUST preserve already-updated state and
best-effort semantics, not fall back to preparation/no-change errors or introduce
propagation.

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

#### Scenario: One unknown selection has an actionable selected-file tip

- **WHEN** `layer-z` matches no direct dependency in the selected `layer.jsonc`
- **THEN** the logical headline is `Could not remove 'layer-z': it is not a dependency of this layer.`
- **AND** the tip says to check the name or copy its entry from `dependencies` in `layer.jsonc`
- **AND** stderr, nonzero status and one no-files-changed result remain, without a generic batch/path rule paragraph or formatting changes

#### Scenario: Unknown mixed batch still refuses every change

- **WHEN** requests include a known match and an unknown selection, or multiple independent selection failures
- **THEN** the complete batch remains unchanged, including answers and formatting
- **AND** independent causes keep ordered attribution and useful recovery rather than a merged single-cause headline
