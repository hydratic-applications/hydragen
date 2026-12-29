## Context

The implemented removal command requires one or more positional selections.
Exact stored references can remove unavailable sources without reading them;
name lookup deliberately requires a complete direct identity universe. The
operation-aware baseline removes declarations and only provably owned whole
answer members, preserving uncertain data, not deleting files.
See the [initial design](../remove-layer-dependencies/design.md) and
[prerequisite refinement](../validate-removal-prerequisites/design.md), followed by
the approved [operation-focused diagnostic policy](../focus-operation-diagnostics/design.md).
This document inherits that policy without claiming its implementation or verification.
This guided follow-up remains unimplemented; baseline integration and verification
must be confirmed before its implementation.

The user wants bare `hydragen remove` to offer the currently added layers through
a cliclack multi-select, consistent with init. The foundations support quiet,
useful guided work and equally deliberate plain output. Existing agent guidance
and the baseline removal specification currently prohibit every remove prompt:
this proposal deliberately changes that bounded policy, rather than treating a
picker as already permitted. It is not implemented by creating these artifacts.

## Goals / Non-Goals

**Goals:**

- Make an argument-free terminal invocation useful without memorising references.
- Preserve source-independent exact selection and all existing removal safety.
- Keep explicit requests and automation prompt-free and predictable.
- Reuse native cliclack controls, cancellation, theme, output ownership and
  first-output spacing instead of designing another interaction framework.

**Non-Goals:**

- No guided name resolution, source-name enrichment, registry access, dependency
  traversal, filtering/search feature, new flags, `--all`, or confirmation prompt.
- No changed baseline cleanup/retention policy, source/content deletion, new
  concurrent-edit protection, automatic migration, or add/init redesign.

## Decisions

### Select the route before project access

Any positional selection keeps the current explicit, prompt-free route, including
unknown/invalid requests: never fall back to a picker after verification fails.
Without selections, use the shared interaction gate: all standard streams must be
terminals, CI disabled, and `--non-interactive` absent. Colour preferences and
`TERM=dumb` affect presentation, not this eligibility.

Clap must accept the syntactic possibility of zero selections so eligible bare
invocations can dispatch. Ineligible bare invocations still return a shared
missing-selection usage error with status 2 on stderr, before current-directory
resolution, schema setup or discovery. Build that diagnostic from typed command
metadata, not fabricated argv or parsed English. Help and every other parser
failure remain earlier than route dispatch. Help advertises optional selections
and explains that automation requires them; its syntax and recovery must agree.

Alternative: make missing arguments an operational error after loading. Rejected:
automation currently gets a usage failure without filesystem side effects, and
there is no reason for guided convenience to weaken that boundary.

### Respect the operation-specific validation policy

The agreed product rule distinguishes operation prerequisites from full validity.
Proceed when the requested operation is safe despite unrelated configuration
issues; stop when its prerequisites cannot be established. Warnings explain actual
limitations or consequences of the requested work, not unrelated pre-existing
defects or incompleteness of an unrequested audit. Once a checking command exists,
relevant warnings can point to it; do not choose or advertise an unimplemented
command now.

Use `validate-removal-prerequisites` as refined by `focus-operation-diagnostics`,
not the earlier full-validity gate or broad warning policy. Schema machinery
readiness, guarded decoding/resources/filesystem safety, authoritative reference
classification, selection, ownership and exact decoded preservation remain strict
prerequisites; unrelated metadata, questions and association validity are not.
Do not compile destination own questions or run broad original/remaining/source
content audits purely to populate warnings. Required checks finish or block;
removing an optional audit must not weaken the maintained schema or its setup.

Whole-member cleanup requires at least one selected proven owner, all known
owners selected and no unresolved survivor. Legacy/unmatched members, shared
members with surviving owners and opaque answers remain unchanged; unknown
survivors prevent all answer cleanup. Those preservation decisions do not change.
Warn about withheld cleanup only if an object member exists at a selected
schema-derived key, at least one proven owner is selected, no known owner survives,
and unresolved surviving ownership prevents otherwise permitted deletion.
Identify that member and the uncertainty, not exclusive selected ownership.
Legacy groups, known surviving shared ownership, opacity alone and unrelated
content remain silent. A non-object cannot establish a selected group or owner.
Invalid selected strings never acquire keys by text equality. Strict generic
load/validate/encode/add/init contracts remain unchanged.
Intentional name-only source scope is not a warning-worthy defect or inspection
refusal; neither it nor unrequested audit limits trigger warnings. Do not use
broad report completeness as the relevance predicate or claim full-source
certification.

### Prepare choices from the destination only

Refactor removal's existing current-layer preparation into a reusable read-only
snapshot, preserving discovery, guarded decode, current-file guards, authoritative
classification/ownership facts and declaration-to-key multiplicity. Require an
object root and an interpretable dependency array, not complete content validity. Expose one
typed choice per identical raw-string group, including invalid strings; retain
every occurrence index. Its label is the escaped exact stored reference and its
value is a typed group identity, not display text. Preserve non-string survivors
in mixed arrays; never silently filter them from ownership proof.

Keep first-occurrence declaration order, including scoped/versioned published references. Do not
open source directories, resolve local paths, derive directory basenames, or obtain
declared local names for the picker or completion. This makes a missing or invalid
source selectable just like an available one and keeps duplicate source names
irrelevant. Published choices also show the exact stored reference.

Alternative: show each source's declared name with a path hint. Rejected for this
increment: optional enrichment adds latency, failure cases and inconsistency,
while exact references already identify the relationship the developer is ending.

### Make selection deliberate and native

After preparation, if selectable reference groups exist, introduce `Remove dependencies from
<destination>` once through the shared guided-session logger. Use the native
cliclack multi-select labelled `Dependencies to remove`. State locally:
`Removes selected dependencies and answers proven to belong only to them, not source or project files.`
Explain locally that uncertain answers remain; do not promise a warning for every
preserved value. Only demonstrated selected-cleanup limitations warn.
Provide concise native Space/Enter control guidance beside the picker.

Initially select nothing. Require at least one item; empty Enter stays in the
picker with correction rather than removing anything or treating it as success.
Submission is the removal decision; do not ask for a second confirmation.
Escape/Ctrl-C uses existing red cancellation feedback once, returns nonzero, and
writes nothing. Input loss, rendering failure and unexpected interrupted I/O are
errors, not deliberate cancellation.

Use existing init/add theme hooks, readable plain/basic controls, native scrolling,
escaping before styling and unchanged payloads. Freeze choices before interaction.
Output is foreground-owned; no background lookups, progress spinner, branding,
extra generic instruction block or terminal-reopening workaround.

Alternative: preselect all items or the first item. Rejected: Enter must not
accidentally choose a destructive relationship/answer cleanup.

### Plan from the same snapshot and retain the shared writer

Convert accepted typed selections to exact declarations from the prepared
snapshot; validate that each identity belongs to that snapshot. Reject forged or
invalid API selections without writes. Order the selected batch by declaration
order, not toggle order; preserve unselected declarations' order.

Do not rediscover/reload between displaying choices and preparing the removal
plan, since array positions could then refer to different declarations. Reuse
the existing typed plan, shared AnswerKey derivation, proven whole-member deletion
or conservative retention, exact expected-value canonical proof and atomic replacement.
Do not reintroduce full-validity candidate gating or unconditional answer cleanup.
No new source reads or alternative write engine are introduced. The existing explicit prepare API
still rejects empty request batches; guided preparation is a separate bounded API.

The snapshot is not a lock. Existing concurrent lost-update limitations remain,
and no filesystem watch, stale-content check or automatic merge is promised.
Cancellation and failures before replacement do not format the destination.

### Empty lists and completion are quiet and truthful

If the safely observed destination has absent or empty dependencies, return success with
`No dependencies to remove from <destination>.` through the shared informational
presentation on stdout. Do not open a session/picker, format, stage or write;
leave even noncanonical bytes and pre-existing empty containers unchanged.
Unrelated findings, unmatched answers or an unrequested audit's limits do not turn
that known empty list into a failure or warning. Report the informational result
without claiming completed removal, certifying validity or cleaning up data.
Unsafe decoding, a non-object root or non-array dependencies still block;
non-string entries are not an empty list.

Successful guided removal completes once through the native session on stderr,
using the established single/batch wording and selected stored references. No
duplicate stdout result. Explicit execution retains compact stdout completion.
Preserve duplicate-discovery warning timing/deduplication. After replacement,
attempt the primary completion write/flush first, through the native stderr
session for guided work or compact stdout for explicit work. Only then attempt
best-effort stderr warnings for demonstrated selected-cleanup limitations. Each
warning independently identifies completed removal, useful location and actual
uncertainty without answer payloads, repeated success paragraphs or certification.
Bound relevant notices to 32 invocation-wide, summarizing omitted relevant
consequences rather than unrequested audit incompleteness; never bound required
safety proofs. Do not report stale destination/self-source observations.
All output shares the invocation opening state.

Destination identity is its valid name or actual selected layer manifest path,
using the shared layer-root-relative display policy. The selected layer manifest
directory, not a nested invocation directory, is the established base. Keep
stored choice/result references and answer keys unchanged, including absolute
references; they are not display paths or metadata to reinterpret. Use shared
typed path/base facts and existing observations, without new display-only I/O,
canonicalization, string-prefix shortening or English/ANSI parsing. Outside
locations retain meaningful base context or necessary absolute recovery paths;
do not force every path relative.

Returned completion prefix/write/flush failures after replacement remain fatal
already-updated errors, not cancellation or no-change claims; suppress queued
routine post-write warnings. Warning delivery stays best effort and cannot change
completed-write status; normal completion has already been attempted, not deferred
until after warnings. Delivery order does not guarantee cross-stream receipt.
No rollback, descriptor probing or terminal reopening is introduced.

### Layer the specification on the removal baseline

`layer-dependency-removal` exists in the implemented but unarchived prerequisite,
not yet under maintained `openspec/specs/`. The delta in this change replaces the
full prompt-free-route and help/feedback requirement blocks as refined first by
`validate-removal-prerequisites` and then `focus-operation-diagnostics`, retaining
their complete bounded cleanup, relevance, path, trust and write-state contract.
Synchronize/apply/archive predecessor specifications in dependency order: answer
association, initial removal, operation-aware removal prerequisites, then
operation-focused diagnostics, before this guide's MODIFIED blocks. Do not restore
the superseded broad warning/inspection policy through a stale replacement block,
create an unrelated duplicate baseline or rewrite historical verification to
claim guided behavior.

Keep AGENTS.md and README descriptions of the current prompt-free command until
implementation. At implementation, revise them to distinguish explicit and guided
routes, and update the design-question entry to link the new bounded decision.
The foundations already express the relevant beliefs; no new guiding value or
glossary term is needed.

## Risks / Trade-offs

- [Stored paths can be less friendly than declared names] → Consistent, accurate
  references work offline and distinguish declarations without source inspection.
- [Submitting can delete saved answers] → No preselection, explicit local consequence
  text, required selection and existing atomic whole-batch semantics.
- [Optional positional syntax obscures automation requirements] → Local help,
  typed missing-selection recovery, and tests proving zero project access.
- [Native multi-select key/layout behavior varies] → Verify current cliclack API
  during implementation and test bounded real terminals at normal/narrow widths,
  including colour-disabled/basic terminals and cancellation.
- [Concurrent edits can be overwritten] → Same frozen snapshot and documented
  existing limitations; no new concurrency guarantee.

## Migration Plan

Implement only after the answer-key/removal, operation-aware prerequisite and
`focus-operation-diagnostics` baseline is integrated and verified, with its
specifications synchronized in the order above. Guided removal remains
unimplemented by this reconciliation. There is no layer manifest format change or
answer migration. Explicit invocations and ineligible bare invocations
retain their behavior. Eligible bare invocations intentionally become guided;
scripts should supply explicit selections and/or `--non-interactive`.
Reverting this increment restores bare-invocation usage failure without changing
stored data, but cannot restore answers already explicitly removed.

## Open Questions

If a non-empty dependency array contains only non-string entries, there are no
exact-reference choices, but treating it as empty would hide declarations. Decide
the guided outcome and its actionable diagnostic before implementing that case;
do not silently discard entries, fabricate selectable references or call it a
successful empty list. This proposal does not settle that new interaction edge.

Source-name enrichment, search/filter controls, remembered choices, and concurrent-edit safeguards remain
outside scope. Exact native multi-select configuration and suitable small shared
helpers must be checked against the installed cliclack version during implementation.
