## Context

The implemented removal command requires one or more positional selections.
Exact stored references can remove unavailable sources without reading them;
name lookup deliberately requires all direct local identities. Removal deletes
the dependency declaration and its complete associated answer group, not files.
See the [baseline design](../remove-layer-dependencies/design.md).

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
- No changed cleanup policy, retained answers, source/content deletion, new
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

The subsequent agreed product rule distinguishes checking configuration from
requiring full validity for an operation. Warn and proceed when the requested
operation is safe despite configuration issues; stop when its prerequisites
cannot be established. Once a checking command exists, warnings should point to
it, without choosing or advertising an unimplemented command now.

The preparation and specification below were written against the current
full-validity removal baseline. They do not yet implement this refinement.
Before using them to implement guided removal, reconcile its shared preparation
with a focused operation-specific validation design: define which findings block
selection or cleanup, how unrelated invalid values survive canonical replacement,
and how ambiguous legacy answer groups are handled without guessing. Do not
silently bypass existing gates or treat full validity as a permanent prerequisite
merely because the current loader requires it. This affects explicit removal too,
not just the picker; it must remain one shared policy.

### Prepare choices from the destination only

Refactor removal's existing current-layer preparation into a reusable read-only
snapshot, preserving discovery, current-file guards, complete schema/source-question
validation and offline answer associations. Expose typed direct declaration choices
from that snapshot. Each option's visible label is the escaped exact stored
reference; its value is a typed declaration identity, not the displayed text.

Keep declaration order, including scoped/versioned published references. Do not
open source directories, resolve local paths, derive directory basenames, or obtain
declared local names for the picker or completion. This makes a missing or invalid
source selectable just like an available one and keeps duplicate source names
irrelevant. Published choices also show the exact stored reference.

Alternative: show each source's declared name with a path hint. Rejected for this
increment: optional enrichment adds latency, failure cases and inconsistency,
while exact references already identify the relationship the developer is ending.

### Make selection deliberate and native

After preparation, if dependencies exist, introduce `Remove dependencies from
<destination>` once through the shared guided-session logger. Use the native
cliclack multi-select labelled `Dependencies to remove`. State locally:
`Removes selected dependencies and their saved answers, not source or project files.`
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
the existing typed plan, shared AnswerKey derivation, complete answer-group
deletion, canonical candidate proof and atomic replacement. No new source reads
or alternative write engine are introduced. The existing explicit prepare API
still rejects empty request batches; guided preparation is a separate bounded API.

The snapshot is not a lock. Existing concurrent lost-update limitations remain,
and no filesystem watch, stale-content check or automatic merge is promised.
Cancellation and failures before replacement do not format the destination.

### Empty lists and completion are quiet and truthful

If the validated destination has no direct dependencies, return success with
`No dependencies to remove from <destination>.` through the shared informational
presentation on stdout. Do not open a session/picker, format, stage or write;
leave even noncanonical bytes and pre-existing empty containers unchanged.
Invalid current content still fails normally; empty-list handling never bypasses
validation or sweeps orphan answers.

Successful guided removal completes once through the native session on stderr,
using the established single/batch wording and selected stored references. No
duplicate stdout result. Explicit execution retains compact stdout completion.
Warnings precede dependent feedback once per observed directory; all paths share
the invocation opening state. Returned delivery failures after replacement are
already-updated errors, not cancellation or no-change claims.

### Layer the specification on the removal baseline

`layer-dependency-removal` exists in the implemented but unarchived prerequisite,
not yet under maintained `openspec/specs/`. The delta in this change replaces the
full prompt-free-route and help/feedback requirement blocks from that prerequisite.
Apply/archive the prerequisite first; do not create an unrelated duplicate
baseline or rewrite its historical verification to claim guided behavior.

Keep AGENTS.md and README descriptions of the current prompt-free command until
implementation. At implementation, revise them to distinguish explicit and guided
routes, and update the design-question entry to link the new bounded decision.
The foundations already express the relevant beliefs; no new guiding value or
glossary term is needed.

## Risks / Trade-offs

- [Stored paths can be less friendly than declared names] → Consistent, accurate
  references work offline and distinguish declarations without source inspection.
- [Submitting deletes saved answers] → No preselection, explicit local consequence
  text, required selection and existing atomic whole-batch semantics.
- [Optional positional syntax obscures automation requirements] → Local help,
  typed missing-selection recovery, and tests proving zero project access.
- [Native multi-select key/layout behavior varies] → Verify current cliclack API
  during implementation and test bounded real terminals at normal/narrow widths,
  including colour-disabled/basic terminals and cancellation.
- [Concurrent edits can be overwritten] → Same frozen snapshot and documented
  existing limitations; no new concurrency guarantee.

## Migration Plan

Implement after the answer-key/removal baseline. There is no layer manifest format
change or answer migration. Explicit invocations and ineligible bare invocations
retain their behavior. Eligible bare invocations intentionally become guided;
scripts should supply explicit selections and/or `--non-interactive`.
Reverting this increment restores bare-invocation usage failure without changing
stored data, but cannot restore answers already explicitly removed.

## Open Questions

Operation-specific validation is now an agreed product direction. Its concrete
removal prerequisites and legacy-answer cleanup need a focused design before
reconciling the earlier full-validity requirements in this proposal. Source-name enrichment,
search/filter controls, remembered choices, and concurrent-edit safeguards remain
outside scope. Exact native multi-select configuration and suitable small shared
helpers must be checked against the installed cliclack version during implementation.
