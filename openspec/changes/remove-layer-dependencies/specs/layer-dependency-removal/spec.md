## ADDED Requirements

### Requirement: Build removal on declaration-derived answer associations

Implementation MUST follow verification of
`associate-answers-with-dependency-references`. Removal MUST use its shared keys:
exact stored local paths and versionless published names. Both changes MUST be
delivered in the same branch/PR without duplicating key derivation or retaining
the previous local name-keyed storage policy.

#### Scenario: Remove implementation starts

- **WHEN** work begins on removal
- **THEN** the prerequisite's association and answer-route acceptance checks have passed

### Requirement: Provide a prompt-free batch removal command

The CLI MUST provide `hydragen remove <layer> [<layer> ...]` with at least one
required `LAYER` argument through clap. It MUST remove only selected direct
declarations and their associated saved answer groups. It MUST NOT prompt,
require confirmation, delete source directories or project/workspace/contribution
files, fetch, render, capture contributions, traverse dependency chains, contact
a registry, mutate Git, or generate a lockfile.

Global `--non-interactive` MUST work before or after remove. Help and parser
failures MUST precede current-directory resolution, schema preparation, layer
discovery/loading, and mutation.

#### Scenario: Remove several dependencies without interaction

- **WHEN** valid selections are supplied in a terminal or automation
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

Remove MUST use shared schema-backed current-layer loading and offline
document-local answer association checks. An all-exact-reference batch MUST NOT
inspect dependency directories or source layer manifests, including selected and
unselected sources. Published identities MUST use shared offline classification.
Duplicate warnings MUST occur at most once per actually observed directory,
before dependent errors.

If any argument needs name resolution, remove MUST establish direct local source
identities through shared read-only schema-backed metadata loading, resolving
stored paths from the destination layer manifest directory. An unavailable local
identity MUST fail the name-resolution batch with exact-reference recovery, rather
than be ignored as a possible match. Name collisions MUST fail name selection as
ambiguous but MUST NOT block an all-exact batch whose content/associations are
valid. Removal MUST NOT claim to verify all remaining source relationships.

Remove MUST NOT infer names from directory basenames, answer keys, or unavailable
source contents. It MUST NOT traverse chains or compile source question schemas
to validate answers being deleted.

#### Scenario: Nested invocation crosses a Git boundary

- **WHEN** remove runs below a layer with no nearer occupied supported filename
- **THEN** it selects that enclosing layer even across a Git boundary
- **AND** resolves stored paths from the selected layer manifest directory

#### Scenario: Nearest selected file is invalid or unsafe

- **WHEN** the nearest selected layer manifest is invalid, symlinked, or non-regular
- **THEN** removal fails there without lower-priority or ancestor fallback

#### Scenario: Missing source is removed by exact reference

- **WHEN** an exact stored reference is selected and its source is missing, unreadable, or invalid
- **THEN** its declaration and derived-key answer group are removed without source access
- **AND** unavailable unselected sources do not block this all-exact batch

#### Scenario: Name lookup cannot establish a local identity

- **WHEN** a name-based request needs resolution and any local source identity is unavailable
- **THEN** the full batch fails with the actual source problem and exact-stored-reference recovery
- **AND** exactly matched requests in the same batch are not partially applied

#### Scenario: Existing names conflict

- **WHEN** several verified sources have the requested name
- **THEN** name selection fails as ambiguous with attributed matches
- **AND** exact-reference selection remains available without guessing names

#### Scenario: Published removal is offline

- **WHEN** a valid published declaration is selected
- **THEN** its name is established without registry access or an existence claim

#### Scenario: Transitive availability and question compilation are irrelevant

- **WHEN** a direct source has valid layer manifest content but an unavailable transitive source or a question schema that would fail compilation during add
- **THEN** remove does not traverse that source or compile that question
- **AND** can remove the relationship if all removal prerequisites pass

### Requirement: Match names and exact stored references predictably

For each argument, remove MUST first select an exact stored-reference match.
Otherwise it MUST resolve the argument as a declared name across direct entries.
Exactly one name match selects the entry; zero MUST fail as unknown; multiple
matches MUST fail as ambiguous. It MUST NOT
trim, lowercase, expand home/environment syntax, normalize paths, infer paths from
names, or accept filesystem aliases merely because they resolve to the same source.

Scoped names and complete stored published references MUST work. Duplicate
arguments and name/reference selections of the same entry MUST be deduplicated,
retaining first-request order for results. Every argument MUST be checked before
mutation; independent selection errors MUST retain request order. Any failure
MUST prevent the complete batch update.

#### Scenario: Name and path select the same entry

- **WHEN** `rules` and stored `../rules` select the same direct dependency
- **THEN** it is removed and reported once in first-request order

#### Scenario: Directory basename differs from declared name

- **WHEN** stored `../config-source` declares `@team/rules`
- **THEN** either `../config-source` or `@team/rules` selects it
- **AND** bare `config-source` does not select it

#### Scenario: Alternate path spelling is not stored

- **WHEN** an argument resolves to the source directory but matches neither stored reference nor declared name
- **THEN** it is unknown and no file is changed

#### Scenario: Published selection includes a version

- **WHEN** `rules@1.2.0` is stored
- **THEN** `rules` or exact `rules@1.2.0` selects it
- **AND** `rules@2.0.0` does not select that declaration

#### Scenario: Known and unknown requests are mixed

- **WHEN** a batch contains a known dependency and an unknown selection
- **THEN** no declarations, answers, or formatting are changed

#### Scenario: A later invocation repeats a completed removal

- **WHEN** no direct declaration matches the requested removed name
- **THEN** removal fails as unknown rather than formatting or purging orphan answers

### Requirement: Delete complete associated answers and preserve unrelated values

Remove MUST delete selected array entries and each selected derived answer key's entire
saved answer group in one expected document, including all stored question IDs
without source-question validation. It MUST preserve survivor dependency order and
every unrelated value, including author representation, own questions, extra data,
literal schema data, and unrelated answer groups.

Removing the last dependency MUST omit `dependencies`. If deleting selected answer
groups makes `answers` empty, remove MUST omit `answers`. It MUST preserve a
pre-existing empty answers object if no selected group was removed. A selected
dependency without answers MUST be removable. Remove MUST NOT introduce orphan
sweeps, answer-retention options, skip markers, or backup fields.

#### Scenario: A selected dependency has several answers

- **WHEN** its group includes required, optional, or no-longer-declared question IDs
- **THEN** the entire group is deleted with its declaration
- **AND** unrelated answers and the current layer's questions retain exact values

#### Scenario: Last dependency and answer group are removed

- **WHEN** the only declaration and its only answer group are selected
- **THEN** the result omits both `dependencies` and `answers`

#### Scenario: A selected dependency has no answer group

- **WHEN** that dependency is removed
- **THEN** removal succeeds and preserves an unrelated pre-existing empty answers object

#### Scenario: Source is re-added later

- **WHEN** the removed source is explicitly added again
- **THEN** none of its deleted saved answers remain to be reused

### Requirement: Prepare canonical output and replace atomically

Remove MUST use the maintained encoder to prepare the complete selected-format
candidate, reparse through the existing decoder, validate with the maintained
layer manifest schema, and prove exact decoded equality to intended data before
staging. It MUST preserve unrelated values or refuse lossy/unrepresentable output
without writing. Canonical readable native formatting, preferred logical order
with TOML grouping, LF endings, and a final newline MUST apply; comments, quoting,
layout and physical object-member order are not preserved.

Removal MUST reuse hidden sibling staging, original permissions before replacement,
synchronization and close, atomic rename, and handled-failure cleanup. It MUST NOT
truncate in place, use copy fallbacks, add locks/stale checks/merges, or rewrite
source layer manifests. Cleanup failures MUST retain the staging path.
Documentation MUST retain concurrent lost-update, abrupt-termination leftovers,
and metadata/durability limitations.

#### Scenario: All five formats preserve intended data

- **WHEN** removal is prepared in YAML, YML, TOML, JSON, or JSONC
- **THEN** output uses the selected format's canonical presentation
- **AND** decoded differences are only selected declarations, associated groups, and specified empty-container cleanup

#### Scenario: Unrelated data cannot round-trip

- **WHEN** encoding or reparsing would change an unrelated value
- **THEN** removal fails before staging or destination mutation

#### Scenario: Replacement and cleanup fail

- **WHEN** staging cannot be installed and cleanup fails
- **THEN** the diagnostic retains primary and cleanup failures with the staging path
- **AND** does not claim completed removal or universally unchanged files

### Requirement: Integrate help and feedback with the shared CLI experience

Root help MUST list remove beside init and add. `remove -h` and `remove --help`
MUST follow the shared width-aware clap/help presentation, with
next-line argument descriptions, practical single/batch examples, and concise
selection, cleanup, and scope explanations. Help MUST explain exact stored-path
matching, whole-batch unknown failures, source-independent exact selection versus
source-dependent local-name lookup, automatic answer
deletion, and no content deletion. It MUST exit zero on stdout before project
access. Eligible terminals MUST use the same styled headings/syntax as other
commands; CI, redirection and explicit colour controls MUST preserve readable
plain help. Automatic help commands MUST remain disabled.

One effective removal MUST report `Removed <dependency> from <destination>.`.
Multiple removals MUST report `Removed layers from <destination>.` followed by
a `Removed (N):` list in first-request order. Items MUST use names established by
name resolution when available, otherwise unchanged stored references; removal
MUST NOT read sources merely for feedback. Completion MUST occur once on stdout,
using shared success styling/name emphasis when eligible; plain output MUST retain
wording without icons or ANSI. Warnings/errors MUST go to stderr. No banner,
guided frame, or operation introduction MUST appear. All remove output paths MUST
share the invocation's first-output delivery state: exactly one initial blank
line when all standard streams are terminals and CI is disabled, independent of
colour. Redirected/CI output MUST receive no added gap. The first actual output's
channel MUST own the gap; warnings and reporting failures MUST NOT repeat it.

Errors MUST follow `docs/cli-diagnostics.md`: typed facts, shared composition,
trusted command usage/help, applicable causes/recovery, escaped display data, and
truthful mutation state. Missing arguments MUST say `Remove requires at least one
layer.` Unknown selections MUST identify the argument and explain accepted forms.
Returned completion write/flush errors after replacement MUST retain nonzero
status and explain that the layer manifest was already updated, without rollback.
Existing terminal/CI/colour controls MUST apply.

#### Scenario: Help is reviewed at normal and narrow widths

- **WHEN** root and remove help are captured and viewed at established review widths
- **THEN** prose wraps without losing meaning and examples keep useful command structure
- **AND** help uses shared styling only when eligible, with no branding, duplicated answer-input tutorial, or project access

#### Scenario: Terminal opening is shared across messages and streams

- **WHEN** remove emits a warning before success or an error, or completion output fails after replacement
- **THEN** only the first actual terminal output attempts the invocation-opening gap
- **AND** plain colour-disabled terminals retain the gap while CI or redirected streams do not add it

#### Scenario: Deduplicated named single result

- **WHEN** several arguments select only `rules` in destination `app`
- **THEN** the result is `Removed rules from app.` without batch groups or repeated names

#### Scenario: Exact path result needs no source name

- **WHEN** only stored `../rules-source` is selected in destination `app`
- **THEN** the result is `Removed ../rules-source from app.`
- **AND** no source is read just to replace the reference with a display name

#### Scenario: Automation and styled terminal results agree

- **WHEN** the same batch succeeds in CI, redirected output, a colour-disabled terminal, or an eligible styled terminal
- **THEN** wording, order, streams, and exit success remain consistent
- **AND** only the eligible styled terminal receives shared decoration

#### Scenario: Completion delivery fails after replacement

- **WHEN** the fallible completion path returns a write/flush error after replacement
- **THEN** the CLI retains nonzero status and attempts an already-updated diagnostic
- **AND** does not call it cancellation, claim no change, or undo the removal
