## Context

`prepare_add` in `src/dependencies.rs` reserves the current layer name and
represents all claims against it as `DependencyError::NameConflict`. Local
sources already have canonical directory identities, but that stronger evidence
is not distinguished from a different directory declaring the same name.
`src/diagnostics/add_verification.rs` consequently prints generic conflict paths,
the uniqueness rule, and rename-oriented recovery even for `hydragen add .`.

This change follows the foundations' DX requirement to explain the actual known
cause without unrelated rules. It refines the direct-verification and diagnostic
decisions in shared design questions 2 and 10. The original direct-only design
below now has a circular-dependency extension scoped to newly proposed local
relationships, as described in [the research](cycle-research.md).

## Goals / Non-Goals

**Goals:**

- Explain a confirmed local self-dependency directly and concisely.
- Use the same classification for requested paths and existing direct references.
- Preserve useful attribution in aliases, nested invocation, and batch errors.
- Keep all existing rejection, interaction, and write-safety boundaries.

**Non-Goals:**

- Changing name uniqueness, path bases, symlink policy, or accepted references.
- Inferring identity from names, published versions, shared file contents, hard
  links to layer manifests, or registry data.
- Automatic removal, renaming, dependency repair, or published-source fetching.
- Redesigning other error families.

## Decisions

### Classify confirmed local identity with a dedicated typed failure

Add a `DependencyError::SelfDependency` variant, with sufficient typed facts for
library display and CLI attribution. After a local source has passed existing
resolution and loading checks, compare its directory identity with the selected
current layer directory before generic name-claim handling. Apply that check to
both existing and supplied local references. Continue collecting independent
failures in existing order, without also reporting a generic name conflict for the
same occurrence.

Reuse the existing canonicalization and cache; do not introduce extra filesystem
identity probes, lexical path simplification, or loading shortcuts. Current-layer
validation, compatibility enforcement, and selected-current-file symlink refusal
keep their precedence. Failed resolution remains a path error, not a guessed
self-dependency. No self-dependent source becomes an eligible requested source
for answer collection.

An adapter-only special case based on `NameConflict` paths was considered, but
would leave reusable verification callers with an inaccurate generic cause.
Checking raw `.` alone misses aliases; name equality alone confuses unrelated
local or published layers with the current directory.

### Keep the single-source error focused

For one supplied `.` failure from the layer directory, use this styled transcript
(plain output omits the icon and colour):

```text
✕ Error: A layer cannot be added to itself.

  No files were changed.
```

Use the same summary for other confirmed local self-dependencies. A single
non-`.` argument retains one escaped `Source '<reference>'` detail so developers
can identify the rejected path. A nested invocation also retains the established
declaring-directory base when useful: `.` is relative to the selected layer
manifest directory, not the shell's working directory. Do not print two identical
identity paths, a conflicting-source row, the generic name-uniqueness rule, or
advice to rename the layer.

Do not add a tip for attempted self-adds: selecting another source is already
implied by the problem. Keep correction only for a stored self-dependency, where
the declaration itself needs editing.

For an existing declaration, retain `Existing dependency '<reference>'` and use
`Remove this self-dependency from the current layer manifest.` as the tip;
choosing another argument cannot repair an existing declaration. Do not edit it
automatically. Use established occurrence labels where otherwise ambiguous.

Adapt typed facts into the existing shared diagnostic model, not a separate
renderer. For multiple failures, use the established count and ordered source
groups; source labels identify self-dependency occurrences without redundant
source details inside their groups. Report no changes once for the whole batch.
Keep escaping, warning deduplication/order, opening separation, stderr, nonzero
status, and styled/plain gates unchanged.

### Keep name conflicts distinct from source identity

A different directory declaring the current layer name remains `NameConflict`,
even if its layer manifest contents match. An existing published declaration with
that name also remains a name conflict; supplied published additions retain their
existing unsupported-feature error. Published identity cannot be established
from offline name/version syntax.

Harmless repeats of another dependency retain their existing behaviour. The direct
self-dependency failure does not weaken uniqueness checks or add network work.
The cycle extension adds narrowly scoped local traversal as described below.

### Reject cycles introduced by a new edge, not pre-existing downstream cycles

For each genuinely new proposed local dependency from destination A to source B,
check whether B's existing local dependency graph contains a path back to A.
If it does, the proposed A-to-B edge closes a cycle. Reject that edge before
questions, formatting, staging, or writes, with a typed failure carrying its
argument origin and the proven chain.

Use canonical directory identity, shared source classification/loading, each
edge's own declaring-directory base, a visited set, predecessor edges, and
stack-safe traversal. A visited node is not an error: it can represent a shared
dependency or a pre-existing downstream cycle. Continue unexplored branches to
avoid missing a return path to A. Do not introduce graph-wide name uniqueness.

Do not reject merely because B already contains `B -> C -> B`, and do not scan
unrelated existing branches of A for cycles. Re-adds, answer-only updates, and
formatting-only updates introduce no new relationship and do not run this
extension. Existing direct verification and its refusals remain in effect.
Future graph-wide validation/application can own broader diagnostics; this
decision does not specify that future command or its behaviour.

Use `Adding <source> to <destination> would create a circular dependency.` and
one compact `Cycle: A -> B -> ... -> A` chain. Suggest choosing a source that
does not already depend on the destination, rather than blaming its name or
claiming a pre-existing downstream cycle was created by the user. Retain useful
edge/file context only when needed to disambiguate or locate the relationship,
and use existing ordered batch composition and one no-change state.

Published references remain opaque offline boundaries. Names alone cannot prove
that a published source is local A. No transitive answer collection, fetching,
rendering, or mutation is added.

This deliberately revises the direct-only traversal boundary for new local edges,
not for general validation. The full-graph alternative was considered and rejected
because it would block adding a source for an existing problem elsewhere.

## Compatibility Impact

- **Affected contracts:** Read-only verification's structured failure and
  human-facing add diagnostics. `DependencyError` gains variants, requiring
  exhaustive Rust consumers to handle it.
- **Before / after:** Confirmed local self-dependencies already fail without
  mutation; they now have a specific cause and shorter output. Distinct-directory
  and published name conflicts remain unchanged. Exit status, streams, accepted
  input, saved data, and no-write behaviour are preserved.
- **Extension:** A new local relationship that formerly passed direct checks can
  now fail if it closes a proven local cycle. The additional reads and refusal
  are intentional development behaviour changes, not merely cosmetic output.
  Existing unrelated downstream cycles do not trigger this new refusal.
- **Incomplete checks:** New relationships also fail if transitive local evidence
  is unavailable or a work budget is exhausted, rather than silently succeeding
  under the former direct-only contract. This intentional development change
  preserves no-write failure, stderr, and nonzero status.
- **Impact:** Recorded `development` assessment for the current pre-1.0 project.
  No historical migration or version bump is required merely for this proposal.
  The implementation includes a schema-valid record at
  `changes/versioning/clarify-local-self-dependency-error.json`.
- **Evidence:** Unit classification tests, captured CLI/file-state assertions,
  bounded terminal review, full Rust tests, and current candidate compatibility
  checks are recorded in [verification.md](verification.md), including strict
  lint and platform/history limitations. No protected expectation was weakened.

## Risks / Trade-offs

- **Over-classifying a shared name** → Require equal known local directory
  identities; test different-directory and published counterexamples.
- **Brevity hiding which input failed** → Keep aliases, existing-declaration
  labels, relevant path bases, and ordered batch attribution.
- **A new variant missing a diagnostic branch** → Review exhaustive matches,
  library display, source-context decisions, and diagnostic family fixtures.
- **Platform alias limitations** → Use existing directory identity semantics;
  platform-gate symlink tests and do not promise broader filesystem equivalence.
- **Unnecessary product documentation growth** → Add a focused example to the
  diagnostic reference, not an internal-mechanics tutorial to README.

## Migration Plan

No stored-data migration is needed. Implement the typed failure and shared
adapter together, update current tests and the maintained diagnostic reference,
and record compatibility evidence before merging. Reverting that implementation
would restore the former error classification without changing saved data.

## Incomplete local checks

The user selected a distinct blocking error when a local proposed-edge check
cannot complete. Unavailable, unreadable, invalid, or CLI-incompatible transitive
local sources, and exhausted finite work budgets, stop the addition before
questions or writes. Attribute the incomplete check to the proposed relationship,
retain the affected edge/file and actual cause, and do not call it a cycle.
Published references remain deliberate offline boundaries, not incomplete local
reads; checking them requires future published retrieval.

This does not reject pre-existing downstream cycles: revisited directories
terminate normally. It refuses to claim a completed local check when some
necessary evidence is unavailable. If a proven return path is discovered despite
an unavailable branch, prefer the proven-cycle diagnostic over an incomplete
check for that proposed relationship.

## Traversal work and deterministic evidence

Use stack-safe traversal in stored-reference order. Retain one deterministic
return path, or the first unresolved local branch if no path is proven.
Continue unexplored branches after a local failure while work remains. Per-source
visited and predecessor state is fresh; invocation-wide caching shares loaded
layer manifests, not unfinished negative reachability results.

Bound graph work per invocation to 4,096 distinct canonical graph directories
and 32,768 processed stored-reference occurrences. Count roots and cache hits
when first admitted to graph traversal. Count published and repeated references
and cached replay when it performs traversal work. Charge before the operation:
exactly reaching either limit is allowed; attempting further charged work yields
an incomplete check. Later proposed sources share counters; already admitted
identities do not incur another node charge. Small injected test limits must
exercise exact boundaries and batch sharing without huge fixtures.

These are conservative operational safeguards, not benchmark-derived latency
promises or a maximum valid chain depth. Existing filesystem/decoder/schema work,
including question compilation during shared loading, still has its own costs.
Do not describe the graph counters as a wall-clock timeout.

Keep each transitive edge's declaring directory, original reference, declaration
index, target identity and selected file where known separate from the outer
argument origin. The existing outer-source path formatter cannot safely attribute
a transitive load failure. Add path context if repeated names would make the
cycle chain ambiguous. Merge failures in existing-then-argument order even if
reachability is checked in a later pass.

## Open Questions

Published retrieval and graph identity remain deferred; none block this increment.

The foundations already express the required cause-specific diagnostic principle;
no new guiding value or glossary term is needed. Preserve the concrete
`layer-b` / `hydragen add .` example in the existing everyday-development scenario.
