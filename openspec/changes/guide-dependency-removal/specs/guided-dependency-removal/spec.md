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

Guided preparation MUST reuse operation-aware current-layer discovery, guarded
decoding, file-safety, authoritative classification and ownership observation.
It MUST require a safely decoded object root and an array when dependencies is present,
not complete schema/question/association validity. It MUST offer each identical
raw-string group once in first-occurrence declaration order, including invalid
reference strings and full published version text, displaying escaped exact text.
Choice values MUST retain typed group identity and every original occurrence
index independently of display text. Mixed-array non-string survivors MUST remain
unchanged and present in ownership proof. Preparation and feedback MUST
NOT inspect dependency directories or source layer manifests, infer local names,
traverse chains, compile dependency questions, or access the network.
It MUST NOT compile destination own questions or run broad content audits purely
for warnings. Schema machinery/setup, guarded decode/resource safety, maintained
classification/association facts, selection and exact preservation proof MUST
remain strict. Unrelated invalid values MUST be preserved without an unsolicited
audit, unrelated warning or claim of validity.

#### Scenario: Unavailable sources and identical declared names

- **WHEN** current removal prerequisites pass but sources are missing, invalid, or share a declared name
- **THEN** each stored reference remains independently selectable without source access or name ambiguity checks

#### Scenario: Unsafe current layer

- **WHEN** the nearest selected current layer manifest cannot be safely decoded, has a non-object root or non-array dependencies, or is symlinked or non-regular
- **THEN** preparation fails before the picker without fallback or writes

#### Scenario: References contain terminal controls

- **WHEN** stored references contain display-control characters
- **THEN** labels are escaped before styling while selection retains the unchanged reference and declaration identity

#### Scenario: Identical invalid strings and mixed survivors

- **WHEN** a dependency array contains repeated identical invalid strings and non-string entries alongside selectable references
- **THEN** identical strings appear once and selection removes all their occurrences
- **AND** non-string survivors remain unchanged and prevent unsupported answer-ownership assumptions

#### Scenario: Unrelated invalid content is not a picker prerequisite

- **WHEN** destination metadata, own questions or answer associations are invalid but guarded interpretation and selection are safe
- **THEN** preparation preserves the values without requiring whole validity before displaying choices
- **AND** it does not audit own questions or report unrelated defects merely to populate warnings

### Requirement: Require deliberate native multi-selection

For a dependency list with selectable reference groups, guided removal MUST introduce
`Remove dependencies from <destination>` once through the shared cliclack session,
then show a native multi-select labelled `Dependencies to remove`.
The local guidance MUST state that selected dependencies and answers proven to
belong only to them are removed, not source or project files, and uncertain
answers remain. It MUST NOT promise warnings for all retained data; only
demonstrated selected-cleanup limitations warn. It MUST explain native
selection/submission keys.
Destination MUST use its schema-valid name or actual selected layer manifest path
through shared layer-root-relative presentation. The selected layer root, not
nested invocation cwd, MUST remain the base; unchanged stored references and keys
MUST NOT be rewritten. Meaningful outside/base/necessary absolute recovery context
MUST remain, without new display-only I/O or ad hoc path shortening.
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
shared operation-aware ownership proof and conservative retention, exact
expected-value canonical proof and atomic replacement. Whole-member deletion MUST
require at least one selected proven owner, all known owners selected and no
unresolved survivor. Legacy/unmatched/shared/opaque answers MUST retain the
baseline preservation rules, not blanket retention warnings. Unmatched groups,
known surviving shared ownership, opacity alone and unrelated content MUST remain
silent. A relevant withheld-cleanup warning MUST have evidence of an existing
object member at a selected schema-derived key, a proven selected owner, no known
surviving owner, and unresolved surviving ownership preventing otherwise permitted
deletion. It MUST identify uncertainty, not exclusive ownership. Non-object
contents MUST NOT be used to invent selected-member evidence. Generic strict APIs
MUST remain unchanged; no full-validity candidate gate or unconditional cleanup MUST
be reintroduced.

Successful guided completion MUST occur once on stderr with established removal
wording and stored references, without a duplicate stdout result. Warnings,
introductions, errors and completion MUST share the invocation opening state.
After successful replacement, primary native-session completion write/flush MUST
precede relevant best-effort stderr post-write warnings. Pre-use duplicate
selection warnings MUST retain established timing/deduplication. Each post-write
warning MUST remain independently truthful without repeated success paragraphs,
saved payloads, nested validator/schema fragments or validity certification.
Relevant notices MUST be bounded to 32 invocation-wide with a relevant-consequence
overflow summary, never a whole-audit incompleteness claim or truncated safety proof.
Returned completion write/flush failures after replacement MUST retain
already-updated state and nonzero status without rollback or a no-change claim.
Queued routine post-write warnings MUST be suppressed after such a failure.
Warning delivery MUST remain best effort without changing completed-write status;
normal completion has already been attempted before a warning delivery failure.
Program order MUST NOT promise cross-stream receipt; no descriptor probing or
terminal reopening MUST be introduced.

#### Scenario: Cancel after toggling choices

- **WHEN** Escape or Ctrl-C is observed before accepted submission
- **THEN** cancellation is reported once and declarations, answers, layout and source/project files are unchanged

#### Scenario: Guiding uses one snapshot

- **WHEN** choices are accepted after display
- **THEN** the plan selects every occurrence in those groups from the original guarded snapshot without reloading into different array positions
- **AND** no new lock, stale-content check or concurrent-merge guarantee is implied

#### Scenario: Guided removal succeeds

- **WHEN** one or several selected declarations are atomically removed
- **THEN** only provably owned whole answer members are removed and all other decoded values are preserved
- **AND** completion write/flush is attempted once through the stderr session using declaration-order stored references before any relevant selected-cleanup warning
- **AND** unrelated preserved data remains silent without a validity claim or saved payload exposure

#### Scenario: Reporting fails after replacement

- **WHEN** prefix, completion write or flush delivery returns an error after replacement
- **THEN** the failure says the layer manifest was already updated and does not become cancellation or repeat the opening gap
- **AND** it retains nonzero status and suppresses queued routine post-write warnings without rollback

### Requirement: Empty dependency lists are read-only informational outcomes

After safe current-layer observation, absent or empty dependencies MUST yield
`No dependencies to remove from <destination>.` with successful shared
informational presentation on stdout. It MUST NOT open a guided session, picker,
or confirmation, canonicalize the destination, create staging files, or delete
empty containers. Unrelated content findings, unmatched answers and unrequested
audit limits MUST NOT trigger warnings, completed-removal claims or validity
certification. Required schema setup, safe decoding/root/container interpretation
and file safety MUST still block when they fail.
Non-string entries MUST NOT be treated as an empty list merely because they
provide no selectable reference. The all-non-string guided outcome requires the
product decision recorded in design.md before implementation.

#### Scenario: Noncanonical destination has no dependencies

- **WHEN** an eligible bare invocation safely observes a destination with absent dependencies or an empty dependency array
- **THEN** it reports the informational no-op and retains identical bytes, inode and modification time

#### Scenario: Empty list preserves unmatched answers silently

- **WHEN** dependencies is absent or empty and the destination has unmatched answers or unrelated invalid metadata
- **THEN** it reports only the informational no-op without unrelated findings warnings, picker, formatting or orphan cleanup
- **AND** it does not claim removal completed or that remaining configuration is valid
