## MODIFIED Requirements

### Requirement: Add local dependencies through a batch-capable argument-only command

The CLI MUST provide `hydragen add <source> [<source> ...]`, requiring at least one
source argument and supporting batches. It MUST declare verified local
dependencies and record schema-validated answers in the current layer manifest.
Source selection MUST remain argument-only; only missing answers for verified
explicitly requested direct layers MUST be eligible for the specified native
cliclack flow. A supplied `--answers <VALUE>` MUST select the entirely prompt-free
inline-or-file alternative, never follow-up questions. Add MUST NOT fetch or copy dependency
content, render a workspace, capture contributions, mutate Git, generate a
lockfile, or implement publishing or registry lookup.

A supplied published reference MUST produce a clear unsupported-feature error
rather than be added without verification. Missing arguments and help/version
handling MUST use clap without discovering layer manifests, reading an answer
file, or changing files. The global non-interactive control MUST remain accepted.

#### Scenario: Add multiple local sources

- **WHEN** a developer supplies two valid local paths and all current-layer, existing-dependency, batch, and required-answer checks succeed
- **THEN** add records the new references and any new answers through one successful layer manifest update
- **AND** leaves dependency sources, project content, Git, and workspace state unchanged

#### Scenario: Published addition is deferred

- **WHEN** a batch includes `shared-config@1.2.0`
- **THEN** add explains that published-layer addition is not supported yet
- **AND** does not contact a registry or change the layer manifest

#### Scenario: Help and missing arguments do not inspect layers

- **WHEN** add help, version handling, or an argument-usage failure is processed
- **THEN** the CLI does not discover layer manifests, read answer files, warn about duplicates, or prompt

#### Scenario: No-question additions remain compact

- **WHEN** verified requested layers have no questions or all answers are already validly recorded
- **THEN** add opens no guided session and preserves established compact feedback

### Requirement: Verify the entire batch before appending in order

Add MUST establish existing-layer validity and verify the complete supplied batch
before the first question or a write. Independent source failures MUST be
collected and reported in argument order where meaningful. A prerequisite failure
MUST NOT be followed by speculative checks that require unavailable information.
Any verification error MUST prevent all reference and answer additions.

The successful edit plan MUST append only genuinely new references in
first-appearance argument order and preserve all existing array entries and
order. Requested loaded source definitions and compiled question schemas MUST
remain frozen for answer collection. An all-repeat batch MUST bypass editing
and staging only when it also requires no answer insertions. Missing answers
on explicitly requested repeated sources MUST undergo the same collection and
validation rules as new sources.
Questions MUST be required by default, with omission permitted only by root
`optional: true`. Provided answers MUST pass source validation and the shared
required-answer empty-string policy where applicable. Missing optionals MUST NOT
block unattended or `--answers` completion; invalid provided or saved optionals
MUST NOT be ignored. Unanswered optionals MUST remain eligible for guided
collection on explicit re-add because skips are not remembered.

#### Scenario: One member of a batch fails

- **WHEN** two supplied sources verify and a third is invalid
- **THEN** no reference or answer from the batch is saved and no question session starts

#### Scenario: Independent failures are collected

- **WHEN** one supplied target is missing and another has malformed content
- **THEN** the CLI reports both failures in argument order rather than only the first
- **AND** does not update the current layer manifest

#### Scenario: New and repeated arguments preserve intended order

- **WHEN** a batch requests new source A, new source B, then A again
- **THEN** the edit appends A and B in that order, once each
- **AND** A is classified only as added, not already present, and its questions are prepared once

#### Scenario: All requested dependencies and answers were present before invocation

- **WHEN** every requested source is a harmless repeat, all current required answers are validly recorded, no new optional values are supplied or accepted, and all checks pass
- **THEN** add succeeds without rewriting the file, altering its formatting or metadata, or creating a staging file

#### Scenario: Repeated dependency needs missing answers

- **WHEN** every requested dependency is already declared but some required answers are absent
- **THEN** add completes the eligible guided or file route, or fails without writes when input is unavailable or incomplete
- **AND** valid new answers produce a real answer-only update rather than a dependency-only no-op

### Requirement: Preserve comments and unrelated content when editing

Add MUST retain the selected layer manifest format and preserve comments in
YAML/YML, TOML, and JSONC, including existing dependency and answer comments.
It MUST preserve metadata, authored question schemas including alias spelling,
unknown decoded data, and source text outside the intended reference/answer
insertions. It MUST NOT sort existing declarations, convert formats, broadly
reserialise the document, overwrite saved answers, normalize schemas in source,
or discard comments as a fallback.

When `dependencies` is missing, add MUST introduce it after all existing root
entries without moving any of them, including unknown fields and `$schema`.
For TOML it MUST insert a root assignment after existing root assignments and
before explicit table or array-of-tables sections, without changing their scope
or separating leading comments from those sections. For flow YAML and JSON/JSONC,
the new field MUST be the last member of the root mapping/object before its
closing delimiter. For block YAML/YML, it MUST follow the complete final root
value and its attached comments, before root-level own-line footer comments and
any document-end marker. Comments outside the YAML document MUST remain outside
it. Existing inline and more-indented own-line comments MUST remain attached to
their original field or subtree.

When `dependencies` already exists, including an empty array or a field before
`name`, add MUST extend it in its existing position. It MUST preserve existing
root-field and dependency-reference order rather than normalising the layout.
A missing `answers` root field MUST follow the same root-tail placement rules;
when both new root fields are needed they MUST be introduced as dependencies
then answers. Existing answer maps/groups MUST be extended in place by inserting
only absent groups or question keys, preserving existing entries, order, and
comments. New groups/keys MUST follow deduplicated requested-source and lexical
question order. Fully answered all-repeat plans MUST bypass editing and staging.
Skipped or absent optional answers MUST NOT create answer keys, substitute
values, remembered-skip markers, or otherwise unneeded empty groups/root fields.
Skip-only repetition with no new reference or value MUST bypass editing/staging
even if a guided session ran. Adding a reference with all optionals omitted MUST
remain a reference-only update.

Edits MUST retain existing source bytes in order, leading comments, indentation,
line-ending style, and final-newline presence. YAML directives, BOM, mapping/key
tags and anchors, block-scalar content including meaningful trailing newlines,
and document markers MUST retain their existing meaning and attachment. New
separator or line-break text MUST be inserted only where needed for the edit;
existing unrelated bytes MUST NOT be rewritten.

Before writing, the prepared source MUST be parsed with the established format
rules, validated with the maintained schema/shared question-definition path,
and checked to preserve decoded content except for intended dependency appends
and missing-answer insertions. New answers MUST pass the same frozen compiled
question validators and required-answer policy used during collection. If an edit
cannot safely preserve comments or unrelated meanings, it MUST fail with a
specific explanation without changing the original. This refusal MUST NOT
replace ordinary editing support
for standard arrays, objects, comments, nested data, and YAML block strings in
every supported format, including JSON/JSONC nested answer objects, YAML
block/flow answer maps, and TOML inline/table/dotted answer layouts. Add MUST NOT
fall back to prepending a missing dependency field when safe tail insertion
cannot be established.

Answer encoding MUST retain JSON types and exact decoded values. Representability
MUST be established by lossless encoding and established-parser roundtrip, not a
blanket mixed-array refusal in TOML. Unrepresentable values, including TOML null
at any depth or unsupported numeric representation, MUST fail specifically with
answer/format attribution before staging. They MUST NOT be stringified,
coerced, omitted, or cause automatic format conversion.

#### Scenario: Comments survive a dependency append

- **WHEN** a supported commented layer manifest contains metadata, dependency comments, and unrelated custom fields
- **THEN** adding a valid source preserves those comments, unrelated source text, and decoded data
- **AND** adds the reference without changing format

#### Scenario: Dependencies are absent or empty

- **WHEN** a valid supported layer manifest omits dependencies or has an empty dependency array
- **THEN** add inserts or extends the declaration without removing unrelated text or comments
- **AND** a missing field is placed after existing root entries while an empty declaration is extended in place

#### Scenario: Alias editing would change unrelated meaning

- **WHEN** a YAML anchor/alias arrangement cannot be edited without affecting unrelated decoded data or losing comments
- **THEN** add explains the unsupported edit and leaves the source unchanged
- **AND** does not use generic reserialisation as a fallback

#### Scenario: Prepared output fails validation

- **WHEN** the planned edited source fails parsing, schema validity, answer validity, representability, or intended-change verification
- **THEN** the update stops before opening a staging file or changing the layer manifest

#### Scenario: Add the first dependency after initialisation

- **WHEN** init creates a layer manifest with name and any supplied author or description in any supported format and add then declares its first dependency
- **THEN** the file retains name, author, description order with omitted fields skipped, followed by dependencies and any newly needed answers field
- **AND** accepted metadata values and existing source bytes remain unchanged

#### Scenario: Existing nonpreferred field order remains intact

- **WHEN** an otherwise valid layer manifest places dependencies before name and supplies description before author
- **THEN** add extends dependencies in place without moving any root field or warning about order
- **AND** existing references retain their order and genuinely new references append in argument order

#### Scenario: Unknown fields are not moved for ideal placement

- **WHEN** a layer manifest without dependencies has `$schema` and unknown fields interleaved with metadata
- **THEN** add places the new field after existing root entries without moving or interpreting those fields
- **AND** TOML explicit sections still follow the new root assignment with their existing leading comments

#### Scenario: YAML final value has nested data and attached comments

- **WHEN** a YAML or YML layer manifest without dependencies ends its root data with a nested collection and has inline or more-indented trailing comments followed by a root-level footer and a document-end marker
- **THEN** add inserts dependencies after the complete final value and its attached comments but before the footer and document-end marker
- **AND** leading comments and comments outside the document keep their original placement and attachment

#### Scenario: YAML final value is a block string

- **WHEN** a YAML or YML layer manifest without dependencies ends with an ordinary literal or folded block string, including strip, clip, or keep trailing-newline behaviour
- **THEN** add inserts dependencies after that value without changing its decoded string or meaningful blank lines
- **AND** a specific source arrangement that cannot safely support insertion fails before staging with an explanation rather than changing content or prepending the field

#### Scenario: Existing source conventions survive missing-field insertion

- **WHEN** a supported editable layer manifest without dependencies uses a supported line-ending style, Unicode text, and either includes or omits a final newline
- **THEN** add preserves those conventions while introducing the field after existing root entries
- **AND** YAML BOM, directives, indentation, explicit keys, tags, and anchors remain intact where supplied

#### Scenario: Existing nested answers are extended without source normalization

- **WHEN** a new answer must be inserted into a commented JSON/JSONC object, YAML block/flow mapping, or TOML inline/table/dotted answer layout
- **THEN** add preserves existing keys, values, comment attachment, source bytes, and authored question aliases
- **AND** it inserts only absent answer keys and any genuinely new references, with no answer replacement

#### Scenario: Arbitrary values roundtrip without a mixed-array ban

- **WHEN** a schema-valid answer includes nested data or a mixed array that the selected format can represent losslessly
- **THEN** the editor encodes it with exact JSON types and values and accepts it after established-parser roundtrip and verification
- **AND** TOML is not refused solely because the array's element types differ

#### Scenario: Optional omission changes no answer data

- **WHEN** all unanswered optionals are skipped or omitted and no new values are supplied
- **THEN** only genuinely new references are written, if any, without an otherwise unneeded answers field/group or skip record
- **AND** with existing references only, bytes, metadata, and no-staging guarantees remain those of a true no-op

#### Scenario: Invalid optional or required-empty answers prevent the whole batch

- **WHEN** a requested question has an invalid provided/saved optional value or a required empty-string value on any route
- **THEN** the complete batch fails without partial references or answers being written
- **AND** optionality cannot hide source/setup/reference/resource/evaluation failures

#### Scenario: A valid answer cannot be represented

- **WHEN** a collected or file-supplied answer contains TOML null, including nested null, or another value the selected format cannot roundtrip exactly
- **THEN** preparation names the affected answer and actual representation limitation before staging
- **AND** original bytes remain unchanged without omission, coercion, or format conversion

### Requirement: Replace the layer manifest through hidden sibling-file staging

For actual reference additions or answer insertions, add MUST write one complete
prepared candidate to a hidden temporary file beside the selected layer manifest,
preserve the original file permissions, synchronise and close the staged file,
and atomically replace the original. It MUST NOT truncate the original in place,
write dependencies and answers separately, or fall back to non-atomic copying.
The original MUST remain intact on handled failures before successful replacement.
No staging MUST occur while guided collection is active, required answers are
incomplete, provided values are invalid, or before candidate checks
succeed; true no-ops MUST create no staging file.

The command MUST NOT announce staging during normal operation. It MUST attempt
cleanup on success and every handled failure, and accurately report a cleanup
failure if cleanup is impossible. Abrupt termination can leave a hidden staging
file in the repository; unconditional cleanup or power-loss durability MUST NOT
be promised. The replacement MUST NOT be described as preserving every filesystem
metadata attribute beyond the specified permissions.

This increment MUST NOT introduce locking, stale-content checks, or automatic
concurrent-edit merges. Concurrent writers can lose updates despite atomic
replacement. Documentation MUST state that limitation rather than claim full
transactional safety against other processes.

#### Scenario: Prepared update completes

- **WHEN** staging, permission preservation, synchronisation, close, and replacement succeed
- **THEN** the selected layer manifest contains the complete prepared reference/answer update
- **AND** no intermediate partial update or staging file remains or is announced in normal output

#### Scenario: Staging or replacement fails

- **WHEN** a handled error occurs before replacement succeeds
- **THEN** the original layer manifest remains unchanged
- **AND** cleanup is attempted, with any cleanup failure reported accurately

#### Scenario: Process terminates before cleanup

- **WHEN** abrupt termination prevents normal cleanup
- **THEN** a hidden sibling staging file can remain as a documented limitation
- **AND** no requirement claims that it cannot persist in the repository

#### Scenario: Cancellation or incomplete answers never reach staging

- **WHEN** required answers remain unresolved, guided collection is active or cancelled, or provided-answer validation fails
- **THEN** no candidate is staged and no reference-only update is performed

### Requirement: Report actual additions separately from pre-existing dependencies

Successful add MUST exit zero. Unguided execution MUST use one compact stdout
result naming the destination layer; guided execution MUST report the same
outcome facts once on stderr within its session, without a duplicate stdout
result. Layout MUST use verified requested names after deduplication, not raw
argument count. True no-op classification MUST require neither reference
additions nor answer insertions.

With no new answers, exactly one added dependency and no already-present outcome
MUST use `Added <dependency> to <destination>.` on one line. Exactly one
already-present dependency and no added outcome MUST use `No changes needed:
<dependency> is already a dependency of <destination>.` on one line. These
single-result forms MUST omit separate group headings, counts, lists and blank
lines, and end with one newline.

For more than one effective requested dependency, feedback MUST retain the
existing destination headline and separate nonempty `Added` and `Already present`
groups with counts. Each dependency MUST appear once in its reference outcome
group; each group MUST preserve first-appearance argument order. `Already
present` MUST mean present before this invocation, not a later repeat of a newly
added source. Unrequested existing dependencies MUST NOT be included or affect
layout selection. All-repeat execution with no new values, including optional
omissions/skips, MUST explicitly report no
changes needed and identify the requested already-present dependencies in the
appropriate single or grouped form.

For one effective requested dependency with new answers but no new reference,
feedback MUST use `Saved answers for <dependency> in <destination>.` rather than
no changes. Multi-source answer-only and mixed reference/answer updates MUST
retain the destination and reference outcome groups and add one nonempty counted
`Answers saved` group of sources receiving new values, preserving request order.
Single-source reference-plus-answer updates MUST retain the added result and
include a concise answer-saved summary. Answer payloads MUST NOT be listed in
completion, and all groups MUST omit unrequested names and empty groups.

The layer manifest path MUST NOT appear by default in success feedback.
Questionless executions, executions with no unanswered questions to offer, and
all `--answers` executions MUST NOT show a full
branded opening, prompt/session frame, or per-source success messages. Only an
actual eligible missing-answer collection MUST establish a guided session.
Eligible terminal statuses MUST use shared styling, and plain output MUST
retain meaningful text without ANSI or status icons. Warnings and errors MUST
use stderr. CI, redirected streams, colour disables, and `--non-interactive`
MUST follow the shared presentation policy independently of prompt eligibility.

True no-op results MUST use shared blue `ℹ` informational style, whether single
or grouped, with no automatic `Info:` label. Any actual reference addition or
answer insertion, including answer-only and mixed updates, MUST use green-check
success styling. Single-result names MUST retain consistent bold emphasis in the
chosen status colour; grouped supporting content MUST retain its existing normal
foreground and label/count emphasis. Plain output MUST retain the same meaning.
Legacy questionless and fully answered no-new-answer wording/layout MUST remain
unchanged.
Optional omissions MUST NOT be counted as saved answers or turn a true no-op into
green success. A guided session that only skips optionals MUST report the same
no-change outcome facts once on stderr.

#### Scenario: One dependency is added

- **WHEN** add verifies and adds one effective requested dependency without new answers
- **THEN** stdout reports `Added <dependency> to <destination>.` with no one-item list or count
- **AND** eligible terminal output retains green-check success styling

#### Scenario: One dependency was already present

- **WHEN** all supplied references identify one dependency present before invocation and all its required answers were already validly recorded
- **THEN** stdout reports one `No changes needed: <dependency> is already a dependency of <destination>.` sentence
- **AND** eligible output uses blue informational styling rather than a green success check
- **AND** existing no-op edit/staging bypass, bytes, file metadata and stored reference spelling remain unchanged

#### Scenario: Several arguments identify one newly added dependency

- **WHEN** repeated or alias arguments resolve to one new named dependency without new answers
- **THEN** the single added-result sentence and green success styling are used
- **AND** the dependency is not reported as already present because of later repeated arguments

#### Scenario: Mixed additions and harmless repeats

- **WHEN** two requested sources are new and one was already declared
- **THEN** success names the destination layer and lists two names under `Added (2)` and one under `Already present (1)`
- **AND** any new answers receive their own answer-saved summary and the outcome retains green styling without the layer manifest path or unrelated names

#### Scenario: Only one multi-result outcome group is populated

- **WHEN** more than one effective requested dependency is new or all were already present and no new answers are needed
- **THEN** only the relevant nonempty counted group is shown
- **AND** a true all-repeat no-op describes no changes with a blue informational headline
- **AND** a result with additions retains green success styling

#### Scenario: Plain automation output

- **WHEN** add runs with redirected streams or CI enabled and sufficient saved/file answers
- **THEN** stdout retains destination and requested dependency names and any answer-saved facts without ANSI or decorative status icons
- **AND** warnings/errors remain on stderr and no-op results still exit zero

#### Scenario: Unrequested existing dependencies do not make a batch result

- **WHEN** the current layer has other dependencies but only one effective dependency is requested
- **THEN** only the requested name and destination affect its single-result layout
- **AND** unrelated declarations do not produce counts or groups or change status classification

#### Scenario: One answer-only update is a successful change

- **WHEN** a requested dependency is already present and its missing answers are newly persisted
- **THEN** completion reports `Saved answers for <dependency> in <destination>.` with green success styling where eligible
- **AND** it does not say no changes or expose answer payloads

#### Scenario: Guided completion is not duplicated

- **WHEN** missing answers were collected in a native guided session and replacement succeeds
- **THEN** that session reports reference and answer outcomes once on stderr
- **AND** stdout has no separate success result

#### Scenario: Mixed collection cancels without partial updates

- **WHEN** required/optional answers have been accepted and other optionals skipped, then Escape/Ctrl-C occurs at a later prompt
- **THEN** all pending reference and answer changes are discarded with one nonzero no-files-changed report
- **AND** no staging, skip record, success output, or empty answer group is created

### Requirement: Present actionable grouped errors without misreporting writes

Add MUST report usage, discovery, validation, question-definition, answer-input,
edit-preparation, and write failures with nonzero exit and accurate stderr
diagnostics. A single
failure MUST lead directly with its concrete problem, without a generic count or
source-group wrapper. Multiple independent verification errors MUST use a concise
failure-count headline and source-labelled groups in established source order,
explaining causes and correction without redundant numbering. Diagnostic paths
MUST remain available where needed; source-resolution errors MUST make the
declaring-directory base clear when relevant. Answer-file paths MUST retain
their distinct invocation-directory base when needed.

Question/answer diagnostics MUST retain verified layer and exact question
identity, useful authored/instance schema locations, support/resource refusal
causes, and both saved/file locations for conflicts. Content/profile failures in
source-authored schemas MUST NOT be mislabeled bundled-schema setup failures.
Shared display-only escaping MUST keep external text inert without changing
stored values. Answer-file failures MUST NOT enter guided fallback.

Duplicate layer manifest warnings MUST use shared discovery results and appear
at most once per affected directory per invocation, before a dependent failure,
even when several references resolve to that directory. Warning alone MUST NOT
cause failure.

Feedback MUST distinguish failures before replacement from completion write/flush
errors returned by the established fallible reporting path after replacement.
It MUST NOT claim success before replacement or claim no files changed after a
completed update or a known cleanup failure. If that completion path returns an
error after replacement, add MUST exit nonzero and attempt a diagnostic explaining
that the layer manifest was already updated, retaining the delivery cause,
including answer-only updates. Deliberate question cancellation MUST have one
nonzero cancellation/no-files-changed report without duplicate generic failure;
unexpected interrupted I/O MUST remain a distinct error.
Warning/error diagnostic delivery MUST retain existing best-effort handling,
without new propagation or status changes. Successful output calls do not
guarantee receipt; this limitation MUST NOT suppress errors returned by the
established fallible completion path or introduce descriptor checks or rollback.
Diagnostics MUST NOT recommend unimplemented upgrade or registry commands as
though they exist.

#### Scenario: Verification failure has no update

- **WHEN** source or answer checks fail before staging
- **THEN** stderr reports a single problem directly or multiple failures in ordered source groups with guidance and accurately reports no changes
- **AND** stdout contains no success result

#### Scenario: Repeated target discovery has duplicates

- **WHEN** several references identify one directory with multiple layer manifests
- **THEN** stderr warns once for that directory, naming candidates and selection in priority order
- **AND** the warning precedes any failure depending on its selected layer manifest

#### Scenario: Completion output fails after replacement

- **WHEN** reference and/or answer replacement completes but the established fallible completion write/flush path returns an error
- **THEN** the command exits nonzero and attempts a diagnostic explaining that the layer manifest was already updated and retaining the delivery cause
- **AND** it does not report cancellation or no files changed, even if stderr delivery is unavailable

#### Scenario: Source schemas and invalid answer files have useful attribution

- **WHEN** an invalid authored schema, unsupported profile/resource, bad answer value, or saved/file conflict is rejected
- **THEN** diagnostics identify the actual source/file/question and applicable cause with escaped locations
- **AND** no file-route prompt fallback, staging, or write occurs

### Requirement: Preserve YAML block-string meaning at insertion boundaries

Dependency and answer insertion MUST account for source-level trailing-newline
behaviour of literal and folded YAML/YML block strings when inserting separators
or new text, including missing-field edits and existing collection tails.
Equal values from a decoder that normalises an EOF case MUST NOT alone establish
safety. The editor MUST specifically refuse an insertion that would change that
string's normal YAML meaning before staging, while retaining safe ordinary block
strings, the established decoder, shared schema and intended-change verification.

This protection MUST include terminal block-scalar keys with implicit null values,
not only terminal scalar values reached by following the final AST value. Optional
parser indentation hints MUST NOT substitute for checked header/body source facts.

#### Scenario: A separator newly terminates an unsafe EOF body

- **WHEN** a dependency or answer insertion would newly terminate a clip or keep block-string body and change its retained trailing newlines
- **THEN** preparation fails with a specific explanation before staging
- **AND** original bytes remain unchanged, whether the edited root field is absent or already present

#### Scenario: The terminal scalar is a key with an implicit null value

- **WHEN** the terminal scanner scalar is a block-string mapping key with an implicit null value and an insertion would change its trailing-newline meaning
- **THEN** the source-sensitive guard refuses the unsafe insertion before staging even though the AST final value is null
- **AND** it does not rely only on following the last AST value

#### Scenario: Explicitly indented all-space content has no indentation hint

- **WHEN** a valid explicitly indented block scalar has all-space content and its optional parser indentation hint is absent
- **THEN** preparation checks actual header/body source facts and any content-column prefix rather than unwrapping or inventing an indentation hint
- **AND** a safe case remains editable while a meaning-changing insertion is refused before staging

#### Scenario: The block-string boundary is safe

- **WHEN** a supported strip, header-only, already-terminated or safe clip source arrangement permits insertion without changing string meaning
- **THEN** that arrangement is not refused merely for containing an EOF block string
- **AND** header comments, indentation and meaningful body whitespace remain intact
- **AND** the same protection and safe acceptance apply to both YAML extensions

### Requirement: Retain multiline YAML flow layout during dependency insertion

YAML/YML dependency and answer insertions MUST retain existing multiline
flow-collection entry, closing-line and footer-comment layout, and keep compact
flow collections compact. Necessary comma and item/member text MUST use separate
insertion boundaries when required to retain existing bytes and comment
attachment. Closing-boundary discovery for an unrelated final flow value MUST
remain distinct from entry-layout planning when placing a missing root
dependencies or answers field. The editor MUST retain batch order and existing
line-ending style, including CRLF, without becoming a general formatter.

#### Scenario: Old entry has an inline comment before an own-line close

- **WHEN** extending a multiline flow dependencies list or answer map requires a comma before an existing inline comment and new entries before a footer or closing delimiter
- **THEN** separate insertions retain the old entry/comment relationship and the own-line closing delimiter
- **AND** batch order and the existing line-ending style remain unchanged

#### Scenario: Existing commas and attached comments remain in place

- **WHEN** a multiline flow collection has a comma on a later line or more-indented comments attached to its last entry
- **THEN** additions preserve that existing text and its attachment without moving the closing delimiter onto an entry line
- **AND** the prepared result passes the established parsing, schema and intended-change checks

#### Scenario: Empty list or root mapping uses a multiline close

- **WHEN** dependencies are an empty multiline flow list, answers are an empty multiline flow map, or a flow root mapping requires a new field before an own-line closing delimiter
- **THEN** insertion preserves the multiline closing/footer layout
- **AND** a compact counterpart remains compact rather than being reformatted

#### Scenario: Missing field follows an unrelated final flow value

- **WHEN** dependencies or answers are absent and the final existing root value is a multiline flow collection
- **THEN** the new root field follows that complete value and its attached comments
- **AND** the unrelated collection is neither extended nor rearranged

### Requirement: Verify source preservation independently of decoded equality

Preservation regression tests MUST include independently specified exact output
and permitted insertion boundaries/text, with removal of only those insertions
reconstructing original bytes. They MUST reject comment, scalar and unrelated-field
corruption even if an existing-byte subsequence or decoded-data comparison passes.
The test contract MUST allow multiple bounded insertions where format syntax or
comment attachment requires them, without weakening production decoded-change or
pre-staging verification. One-insertion assertions MUST remain where that is the
actual edit contract, not be imposed globally across formats.

Coverage MUST include reference-only, answer-only, combined, and true no-op
plans across all five formats, ordinary nested answer layouts and JSON value
types, format-unrepresentable answers, and independent preservation of authored
question schemas/aliases. Production expected-document verification MUST permit
only intended reference appends and absent-answer insertions, never answer
replacement or unrelated data changes.

#### Scenario: Corruption retains a weak subsequence proof

- **WHEN** a test candidate corrupts a comment, literal or unrelated field while retaining original bytes as a subsequence
- **THEN** the independent preservation oracle rejects it
- **AND** the expected sites/text are not derived from the corrupted candidate or production scanner

#### Scenario: A valid edit needs two insertion sites

- **WHEN** preserving an inline comment requires separate comma and item insertions in supported YAML, JSONC or TOML
- **THEN** the test verifies those specific permitted sites and reconstructs original bytes
- **AND** it does not require one global contiguous insertion

#### Scenario: Refusal or fully answered harmless repeat does not stage a candidate

- **WHEN** preparation refuses an unsafe boundary or all requested dependencies are harmless repeats with no new answers, including skipped/omitted optionals and complete required answers
- **THEN** regression coverage verifies unchanged source bytes and no staging file
- **AND** intended-change verification remains required for actual edits

#### Scenario: Combined insertion cannot hide an unrelated change

- **WHEN** an edit appends references and inserts nested answer values
- **THEN** independent exact-output/insertion assertions preserve comments and authored schemas
- **AND** decoded verification permits exactly the planned additions, including answer-only updates, and rejects replaced saved values
