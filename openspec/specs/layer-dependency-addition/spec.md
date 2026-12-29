# Layer dependency addition specification

## Purpose

Define how `hydragen add` verifies and declares local dependencies in batches,
preserves layer manifest content, safely replaces the selected file, and reports
results without retrieving content or requiring interactive input.

## Requirements

### Requirement: Use shared inline grammar for requested layer names

Add's guided operation introduction and answer-only completion MUST use the
shared inline-list grammar when naming several requested layers in a sentence.
Two names MUST use `and` without a comma; three or more MUST use an Oxford comma
before the final `and`. This requirement supersedes the comma-only joining
choice in the earlier answer-summary change without changing its other rules.

The introduction MUST use verified, deduplicated requested names in request
order and retain `Add <names> to <destination>`. Answer-only completion MUST use
`Saved answers for <names> to <destination>.` and include only layers receiving
new answers, once each in verified request order. A single receiving layer MUST
retain the existing single-name sentence even when more layers were requested.

The rule MUST apply equally to guided completion on stderr and unguided
completion on stdout, including inline/file `--answers`. It MUST preserve bold
layer-name emphasis in the status colour where eligible, plain wording without
ANSI where required, and the existing single completion and newline rules.
It MUST NOT change validation, answer persistence, outcome classification,
write-state reporting, or cancellation.

Counted `Added` and `Already present` outcome groups MUST remain vertical.
Actual reference additions MUST retain their dependency result without a
separate answer-saving sentence or inventory. Answer-only sentences MUST NOT
gain counts, reference groups, answer payloads, or an `Answers saved` heading.
Formatting-only updates and true canonical no-ops MUST retain their established
distinct messages and styling.

#### Scenario: Two layers receive new answers

- **WHEN** existing dependencies are requested as tooling, rules, tooling and both distinct layers receive new answers in app
- **THEN** completion reports `Saved answers for tooling and rules to app.`
- **AND** it preserves request order without duplicate names, counts, or answer values

#### Scenario: Three layers receive new answers

- **WHEN** tooling, rules, and ui receive new answers without new references in app
- **THEN** completion reports `Saved answers for tooling, rules, and ui to app.`

#### Scenario: Only one requested layer receives answers

- **WHEN** several existing layers are requested but only rules receives new answers
- **THEN** completion reports `Saved answers for rules to app.`
- **AND** fully answered layers and optional skips do not enter the sentence

#### Scenario: Guided introductions use the same grammar

- **WHEN** guided add requests tooling and rules for app after verification and deduplication
- **THEN** its introduction reads `Add tooling and rules to app`
- **AND** requesting ui as a third distinct layer produces `Add tooling, rules, and ui to app`

#### Scenario: Reference results stay vertical

- **WHEN** two requested layers are newly added and one was already present
- **THEN** completion retains its destination headline and counted vertical Added and Already present groups
- **AND** new answers do not produce a second inline summary

#### Scenario: Delivery and persistence remain unchanged

- **WHEN** equivalent answer-only updates complete through guided collection and prompt-free inline or file input
- **THEN** they use the same grammatical sentence on their established completion streams
- **AND** the validated saved answers, success status, and single-report behaviour remain unchanged

### Requirement: Add local dependencies through a batch-capable argument-only command

The CLI MUST provide `hydragen add <source> [<source> ...]`, requiring at least one
source argument and supporting batches. It MUST only declare verified local
dependencies in the current layer manifest. It MUST NOT prompt, fetch or copy
dependency content, render a workspace, capture contributions, mutate Git,
generate a lockfile, or implement publishing or registry lookup.

A supplied published reference MUST produce a clear unsupported-feature error
rather than be added without verification. Missing arguments and help/version
handling MUST use clap without discovering layer manifests or changing files.
The global non-interactive control MUST remain accepted.

#### Scenario: Add multiple local sources

- **WHEN** a developer supplies two valid local paths and all current-layer, existing-dependency, and batch checks succeed
- **THEN** add records the new references through one successful layer manifest update
- **AND** leaves dependency sources, project content, Git, and workspace state unchanged

#### Scenario: Published addition is deferred

- **WHEN** a batch includes `shared-config@1.2.0`
- **THEN** add explains that published-layer addition is not supported yet
- **AND** does not contact a registry or change the layer manifest

#### Scenario: Help and missing arguments do not inspect layers

- **WHEN** add help, version handling, or an argument-usage failure is processed
- **THEN** the CLI does not discover layer manifests, warn about duplicates, or prompt

### Requirement: Discover the nearest enclosing layer without a Git boundary

Add MUST inspect the invocation directory and then its parents through the
filesystem root using shared single-directory discovery. It MUST stop at the
nearest directory with any occupied supported layer manifest filename and use
the established priority. An invalid selection MUST fail there, not trigger a
lower-priority file or parent-directory fallback. An unexpected inspection error
MUST fail rather than be treated as absence. Absence throughout the search MUST
produce an actionable missing-layer-manifest error.

Git roots MUST NOT stop this search. Add MUST NOT change init's current-directory
repository guard or make shared single-directory discovery search ancestors.
Known symlinked current layer manifests MUST be refused before editing rather
than replaced or followed for writing.

#### Scenario: Nested invocation selects an enclosing layer

- **WHEN** add runs below a directory with a supported layer manifest and no nearer directory has an occupied supported name
- **THEN** it selects that enclosing layer, including across an intervening Git boundary

#### Scenario: Nearest layer is invalid

- **WHEN** the nearest matching directory has an invalid selected layer manifest and a parent has a valid one
- **THEN** add fails on the nearest selection without editing the parent

#### Scenario: An occupied selected name is not a readable regular file

- **WHEN** a directory, dangling symlink, or other non-regular entry takes priority over a valid lower-priority layer manifest
- **THEN** add fails on the selected entry without fallback or waiting on special-file input

#### Scenario: Current layer manifest is a symlink

- **WHEN** the selected current layer manifest is a symlink to a regular file
- **THEN** add refuses editing without replacing the link or changing its target

### Requirement: Resolve local sources from the declaring layer directory

Relative command arguments and stored local references MUST resolve from the
selected current layer manifest's directory, not the invocation directory. Add
MUST preserve accepted supplied path strings for storage, including relative or
absolute form, redundant components, spaces, and spelling. Internal resolution
MUST NOT imply rewriting the stored reference.

Source classification MUST be syntax-based. Add MUST support explicit native
relative and absolute forms, including standalone `.` and `..`, and diagnose
recognisable foreign or ambiguous path forms without treating them as published
references or translating them. Bare names MUST NOT be inferred as local paths.
The CLI MUST NOT expand literal home or environment syntax; input already
expanded by a shell is simply the received argument.

#### Scenario: Relative arguments have a stable base

- **WHEN** the current layer manifest is `/work/app/layer.yaml`, invocation is from `/work/app/src`, and the supplied path is `../shared-config`
- **THEN** add verifies `/work/shared-config`
- **AND** stores `../shared-config` unchanged

#### Scenario: Absolute references remain absolute

- **WHEN** an explicit absolute local path passes verification
- **THEN** add retains that reference rather than converting it to a relative path

#### Scenario: Missing local source does not become a registry source

- **WHEN** an explicit path does not resolve to a supported local target
- **THEN** add reports a path failure without registry fallback

#### Scenario: Bare source matches a directory by coincidence

- **WHEN** add receives bare `shared-config` and a directory with that name exists
- **THEN** it explains the explicit local-path requirement instead of inspecting that directory as the source

#### Scenario: Unsupported platform path

- **WHEN** a source uses a recognisable path form that the host cannot resolve or an ambiguous drive-relative form
- **THEN** add reports a path-specific unsupported-form error rather than a published-layer lookup

### Requirement: Share bounded read-only direct-dependency verification

The library MUST expose reusable, read-only checks for the prerequisites used by
add, independently of terminal rendering and mutation. Add MUST load and validate
the current layer manifest, every existing direct local dependency, and each
supplied local target before editing. Each target MUST be a directory with a
supported layer manifest in that directory. Target verification MUST use shared
discovery, loading, parsing, and the maintained schema; filename presence alone
MUST NOT be sufficient, and target ancestors MUST NOT be searched.

Existing published declarations MUST be validated offline for name/version syntax
and included in name checks without claiming existence. The checks MUST NOT
traverse targets' dependency chains or implement a validate CLI. Loading a target
MUST still validate its own declaration syntax. Structured results MUST preserve
source/content paths, relationship failures, and discovery information needed for
warnings, including when loading fails.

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

#### Scenario: Direct verification does not resolve a dependency chain

- **WHEN** a target's layer manifest has valid content but its own local dependency is unavailable
- **THEN** add does not follow that target's dependency to verify its existence
- **AND** does not claim that the full dependency graph is valid

#### Scenario: Other operations reuse verification

- **WHEN** a library caller requests the direct-relationship checks without a terminal or edit
- **THEN** it receives the same structured validity results without writes or presentation side effects

### Requirement: Enforce unique declared names without implicit replacement

The current layer's name MUST be reserved. All existing direct dependency names
MUST be unique across local and published references. Names MUST come from loaded
local layer manifests or validated published-reference syntax, not supplied aliases
or path basenames. Name validity MUST use the shared lowercase policy, not a second
normalisation scheme. Existing duplicate declarations MUST fail even when their
references identify the same source.

For supplied local sources, matching a declared name from the same resolved
directory MUST be a harmless repeat. A different path spelling or directory
symlink identifying that directory MUST NOT replace the stored reference.
Matching names from different directories, collisions with published references,
and names equal to the current layer's name MUST fail the entire batch without
source replacement. Repeats within a new batch MUST retain the first occurrence.

#### Scenario: Re-add an existing local source

- **WHEN** a supplied source has the same name and resolved directory as an existing local dependency
- **THEN** it is already present and its original stored reference remains unchanged

#### Scenario: Alternate paths identify the same local directory

- **WHEN** relative, absolute, or directory-symlink references resolve to the same named local directory
- **THEN** an existing declaration is not duplicated or rewritten

#### Scenario: Two directories declare the same name

- **WHEN** existing or supplied local sources have the same name but resolve to different directories
- **THEN** add rejects the batch with a conflict diagnostic and changes no declarations

#### Scenario: Current layer name is claimed by a dependency

- **WHEN** a dependency source declares the current layer's name, including a different directory
- **THEN** verification rejects the self-name conflict

#### Scenario: Existing declarations already conflict

- **WHEN** existing entries repeat a dependency name, including local/published collisions or different published versions
- **THEN** add identifies the conflicting declarations and refuses to edit
- **AND** does not silently remove or replace an entry

#### Scenario: New local source collides with an existing published name

- **WHEN** a new local target declares the name of an existing published dependency
- **THEN** add rejects the source switch rather than replacing the published reference

### Requirement: Verify the entire batch before appending in order

Add MUST establish existing-layer validity and verify the complete supplied batch
before a write. Independent source failures MUST be collected and reported in
argument order where meaningful. A prerequisite failure MUST NOT be followed by
speculative checks that require unavailable information. Any verification error
MUST prevent all additions.

The successful edit plan MUST append only genuinely new references in
first-appearance argument order and preserve all existing array entries and order.
An all-repeat batch MUST succeed without rewriting or staging a layer manifest.

#### Scenario: One member of a batch fails

- **WHEN** two supplied sources verify and a third is invalid
- **THEN** no reference from the batch is saved

#### Scenario: Independent failures are collected

- **WHEN** one supplied target is missing and another has malformed content
- **THEN** the CLI reports both failures in argument order rather than only the first
- **AND** does not update the current layer manifest

#### Scenario: New and repeated arguments preserve intended order

- **WHEN** a batch requests new source A, new source B, then A again
- **THEN** the edit appends A and B in that order, once each
- **AND** A is classified only as added, not already present

#### Scenario: All requested dependencies were present before invocation

- **WHEN** every requested source is a harmless repeat and all checks pass
- **THEN** add succeeds without rewriting the file, altering its formatting, or creating a staging file

### Requirement: Preserve comments and unrelated content when editing

Add MUST retain the selected layer manifest format and preserve comments in
YAML/YML, TOML, and JSONC, including existing dependency comments. It MUST preserve
metadata and unknown decoded data, and source text outside the edited dependency
declaration. It MUST NOT sort existing declarations, convert formats, broadly
reserialise the document, or discard comments as a fallback.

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
Existing all-repeat plans MUST still bypass editing and staging.

Edits MUST retain existing source bytes in order, leading comments, indentation,
line-ending style, and final-newline presence. YAML directives, BOM, mapping/key
tags and anchors, block-scalar content including meaningful trailing newlines,
and document markers MUST retain their existing meaning and attachment. New
separator or line-break text MUST be inserted only where needed for the edit;
existing unrelated bytes MUST NOT be rewritten.

Before writing, the prepared source MUST be parsed with the established format
rules, validated with the maintained schema, and checked to preserve decoded
content except for the intended dependency append. If an edit cannot safely
preserve comments or unrelated meanings, it MUST fail with a specific explanation
without changing the original. This refusal MUST NOT replace ordinary editing
support for standard arrays, comments, nested data, and YAML block strings in every
supported format. Add MUST NOT fall back to prepending a missing dependency field
when safe tail insertion cannot be established.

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

- **WHEN** the planned edited source fails parsing, schema validity, or intended-change verification
- **THEN** the update stops before opening a staging file or changing the layer manifest

#### Scenario: Add the first dependency after initialisation

- **WHEN** init creates a layer manifest with name and any supplied author or description in any supported format and add then declares its first dependency
- **THEN** the file retains name, author, description order with omitted fields skipped, followed by dependencies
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

### Requirement: Replace the layer manifest through hidden sibling-file staging

For actual additions, add MUST write a prepared candidate to a hidden temporary
file beside the selected layer manifest, preserve the original file permissions,
synchronise the staged file, and atomically replace the original. It MUST NOT
truncate the original in place or fall back to non-atomic copying. The original
MUST remain intact on handled failures before successful replacement.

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

- **WHEN** staging, permission preservation, synchronisation, and replacement succeed
- **THEN** the selected layer manifest contains the complete prepared update
- **AND** no staging file remains or is announced in normal output

#### Scenario: Staging or replacement fails

- **WHEN** a handled error occurs before replacement succeeds
- **THEN** the original layer manifest remains unchanged
- **AND** cleanup is attempted, with any cleanup failure reported accurately

#### Scenario: Process terminates before cleanup

- **WHEN** abrupt termination prevents normal cleanup
- **THEN** a hidden sibling staging file can remain as a documented limitation
- **AND** no requirement claims that it cannot persist in the repository

### Requirement: Report actual additions separately from pre-existing dependencies

Successful add MUST exit zero and use one compact stdout result naming the
destination layer. Feedback MUST select its layout from the combined number of
verified requested names in the `Added` and `Already present` outcomes, after
deduplication, not from the number of source arguments.

Exactly one added dependency and no already-present outcome MUST use
`Added <dependency> to <destination>.` on one line. Exactly one already-present
dependency and no added outcome MUST use `No changes needed: <dependency> is
already a dependency of <destination>.` on one line. These single-result forms
MUST omit separate group headings, counts, lists and blank lines, and end with
one newline.

For more than one effective requested dependency, feedback MUST retain the
existing destination headline and separate nonempty `Added` and `Already present`
groups with counts. Each dependency MUST appear once in its outcome group; each
group MUST preserve first-appearance argument order. `Already present` MUST mean
present before this invocation, not a later repeat of a newly added source.
Unrequested existing dependencies MUST NOT be included or affect layout selection.
All-repeat execution MUST explicitly report no changes needed and identify the
requested already-present dependencies in the appropriate single or grouped form.

The layer manifest path MUST NOT appear by default in success feedback. Add MUST
NOT show a full branded opening, prompt/session frame, or per-source success
messages. Eligible terminal statuses MUST use shared styling, and plain output
MUST retain meaningful text without ANSI or status icons. Warnings and errors
MUST use stderr. CI, redirected streams, colour disables, and `--non-interactive`
MUST follow the shared presentation policy independently of prompt eligibility.

All-repeat results MUST use the shared blue `ℹ` informational style, whether
single or grouped, with no automatic `Info:` label. Results with actual additions,
including mixed results, MUST retain green-check success styling. Single-result
names MUST retain consistent bold emphasis in the chosen status colour; grouped
supporting content MUST retain its existing normal foreground and label/count
emphasis. Plain output wording and layout MUST remain unchanged.

#### Scenario: One dependency is added

- **WHEN** add verifies and adds one effective requested dependency
- **THEN** stdout reports `Added <dependency> to <destination>.` with no one-item list or count
- **AND** eligible terminal output retains green-check success styling

#### Scenario: One dependency was already present

- **WHEN** all supplied references identify one dependency present before invocation
- **THEN** stdout reports one `No changes needed: <dependency> is already a dependency of <destination>.` sentence
- **AND** eligible output uses blue informational styling rather than a green success check
- **AND** existing no-op edit/staging bypass, bytes, file metadata and stored reference spelling remain unchanged

#### Scenario: Several arguments identify one newly added dependency

- **WHEN** repeated or alias arguments resolve to one new named dependency
- **THEN** the single added-result sentence and green success styling are used
- **AND** the dependency is not reported as already present because of later repeated arguments

#### Scenario: Mixed additions and harmless repeats

- **WHEN** two requested sources are new and one was already declared
- **THEN** success names the destination layer and lists two names under `Added (2)` and one under `Already present (1)`
- **AND** it retains green success styling without printing the layer manifest path or unrelated dependency names

#### Scenario: Only one multi-result outcome group is populated

- **WHEN** more than one effective requested dependency is new or all were already present
- **THEN** only the relevant nonempty counted group is shown
- **AND** an all-repeat result describes no changes with a blue informational headline
- **AND** a result with additions retains green success styling

#### Scenario: Plain automation output

- **WHEN** add runs with redirected streams or CI enabled
- **THEN** stdout retains the destination and dependency names in the appropriate single or grouped layout without ANSI or decorative status icons
- **AND** warnings/errors remain on stderr and no-op results still exit zero

#### Scenario: Unrequested existing dependencies do not make a batch result

- **WHEN** the current layer has other dependencies but only one effective dependency is requested
- **THEN** only the requested name and destination appear in the single-result sentence
- **AND** unrelated declarations do not produce counts or groups or change status classification

### Requirement: Present actionable grouped errors without misreporting writes

Usage, discovery, validation, edit-preparation, and write failures MUST exit
nonzero with accurate stderr diagnostics. A single failure MUST lead directly
with its concrete problem, without a generic count or source-group wrapper.
Multiple independent verification errors MUST use a concise failure-count
headline and source-labelled groups in established source order, explaining
causes and correction without redundant numbering. Diagnostic paths MUST remain available
where needed; source-resolution errors MUST make the declaring-directory base
clear when relevant.

Duplicate layer manifest warnings MUST use shared discovery results and appear
at most once per affected directory per invocation, before a dependent failure,
even when several references resolve to that directory. Warning alone MUST NOT
cause failure.

Feedback MUST distinguish failures before replacement from completion write/flush
errors returned by the established fallible reporting path after replacement.
It MUST NOT claim success before replacement or claim no files changed after a
completed update or a known cleanup failure. If that completion path returns an
error after replacement, add MUST exit nonzero and attempt a diagnostic explaining
that the layer manifest was already updated, retaining the delivery cause.
Warning/error diagnostic delivery MUST retain existing best-effort handling,
without new propagation or status changes. Successful output calls do not guarantee
receipt; this limitation MUST NOT suppress errors returned by the established
fallible completion path or introduce descriptor checks or rollback. Diagnostics
MUST NOT recommend unimplemented upgrade or registry commands as though they exist.

#### Scenario: Verification failure has no update

- **WHEN** source checks fail before staging
- **THEN** stderr reports a single problem directly or multiple failures in ordered source groups with guidance and accurately reports no changes
- **AND** stdout contains no success result

#### Scenario: Repeated target discovery has duplicates

- **WHEN** several references identify one directory with multiple layer manifests
- **THEN** stderr warns once for that directory, naming candidates and selection in priority order
- **AND** the warning precedes any failure depending on its selected layer manifest

#### Scenario: Completion output fails after replacement

- **WHEN** replacement completes but the established fallible completion write/flush path returns an error
- **THEN** the command exits nonzero and attempts a diagnostic explaining that the layer manifest was already updated and retaining the delivery cause
- **AND** it does not report cancellation or no files changed, even if stderr delivery is unavailable

### Requirement: Preserve YAML block-string meaning at insertion boundaries

Dependency editing MUST account for source-level trailing-newline behaviour of
literal and folded YAML/YML block strings when inserting separators or new text,
including missing-field edits and existing dependency-list tails. Equal values
from a decoder that normalises an EOF case MUST NOT alone establish safety. The
editor MUST specifically refuse an insertion that would change that string's
normal YAML meaning before staging, while retaining safe ordinary block strings,
the established decoder, shared schema and intended-change verification.

This protection MUST include terminal block-scalar keys with implicit null values,
not only terminal scalar values reached by following the final AST value. Optional
parser indentation hints MUST NOT substitute for checked header/body source facts.

#### Scenario: A separator newly terminates an unsafe EOF body

- **WHEN** an insertion would newly terminate a clip or keep block-string body and change its retained trailing newlines
- **THEN** preparation fails with a specific explanation before staging
- **AND** original bytes remain unchanged, whether dependencies are absent or already present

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

YAML/YML edits MUST retain existing multiline flow-collection entry, closing-line
and footer-comment layout, and keep compact flow collections compact. Necessary
comma and item text MUST use separate insertion boundaries when required to retain
existing bytes and comment attachment. Closing-boundary discovery for an unrelated
final flow value MUST remain distinct from entry-layout planning when placing a
missing root dependencies field. The editor MUST retain batch order and existing
line-ending style, including CRLF, without becoming a general formatter.

#### Scenario: Old entry has an inline comment before an own-line close

- **WHEN** extending a multiline flow dependencies list requires a comma before an existing inline comment and new items before a footer or closing delimiter
- **THEN** separate insertions retain the old entry/comment relationship and the own-line closing delimiter
- **AND** batch order and the existing line-ending style remain unchanged

#### Scenario: Existing commas and attached comments remain in place

- **WHEN** a multiline flow collection has a comma on a later line or more-indented comments attached to its last entry
- **THEN** additions preserve that existing text and its attachment without moving the closing delimiter onto an entry line
- **AND** the prepared result passes the established parsing, schema and intended-change checks

#### Scenario: Empty list or root mapping uses a multiline close

- **WHEN** dependencies are an empty multiline flow list or a flow root mapping requires a new dependencies member before an own-line closing delimiter
- **THEN** insertion preserves the multiline closing/footer layout
- **AND** a compact counterpart remains compact rather than being reformatted

#### Scenario: Missing field follows an unrelated final flow value

- **WHEN** dependencies are absent and the final existing root value is a multiline flow collection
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

#### Scenario: Corruption retains a weak subsequence proof

- **WHEN** a test candidate corrupts a comment, literal or unrelated field while retaining original bytes as a subsequence
- **THEN** the independent preservation oracle rejects it
- **AND** the expected sites/text are not derived from the corrupted candidate or production scanner

#### Scenario: A valid edit needs two insertion sites

- **WHEN** preserving an inline comment requires separate comma and item insertions in supported YAML, JSONC or TOML
- **THEN** the test verifies those specific permitted sites and reconstructs original bytes
- **AND** it does not require one global contiguous insertion

#### Scenario: Refusal or harmless repeat does not stage a candidate

- **WHEN** preparation refuses an unsafe boundary or all requested dependencies are harmless repeats
- **THEN** regression coverage verifies unchanged source bytes and no staging file
- **AND** intended-change verification remains required for actual edits

### Requirement: Document file identity effects of atomic replacement

Current safety documentation MUST distinguish replacement of the selected path
from in-place mutation of its original file. It MUST explain that other hard links
continue to identify the original file, and already-open handles can continue to
refer to that file when the platform permits replacement while they remain open.
This clarification MUST NOT introduce hard-link enumeration, a new refusal policy
or an in-place fallback, or promise replacement succeeds with every open handle.

#### Scenario: The original file has another name or an open reader

- **WHEN** atomic replacement succeeds for the selected layer manifest path
- **THEN** documentation does not imply that other hard links or already-open readers necessarily observe the new file
- **AND** permission preservation and existing replacement/cleanup guarantees remain unchanged
