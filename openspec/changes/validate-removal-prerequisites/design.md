## Context

This is the removal-specific implementation of the operation-specific
validation policy in [FOUNDATIONS.md](../../../FOUNDATIONS.md#repairing-configuration-without-unrelated-blockers).
The detailed matrix, artifacts, core API, CLI integration and final failure-path
test seams passed independent source review. Full stable and Rust 1.89.0 suites
passed for the implementation; see [verification evidence](verification.md) for
the tested scope and the separate publication/installation status.

The accepted read-only audit found four coupled full-validity gates: current
loading, canonical encoding before and after serialization, and candidate loading.
Current source identity loading also requires unrelated metadata and associations
to be valid. Relaxing just one gate would not deliver safe operation-aware removal.
The relevant implementation boundaries are `src/removal.rs`,
`src/layer_manifest.rs`, `src/layer_manifest/schema.rs`,
`src/layer_manifest/schema/associations.rs`, `src/questions/schema.rs`,
`src/layer_manifest/edit.rs`, `src/layer_manifest/encode.rs`, `src/main.rs`,
and `src/diagnostics/removal.rs`. These are audit pointers, not implementation
assets to load from OpenSpec.

The capability baseline is the implemented but unarchived
[`remove-layer-dependencies`](../remove-layer-dependencies/specs/layer-dependency-removal/spec.md),
following `associate-answers-with-dependency-references`. This delta modifies its
complete affected requirement blocks; it does not rewrite that predecessor.
Archive/sync must establish that baseline first. The separate
`guide-dependency-removal` proposal is future work whose assumptions will need
reconciliation; this change keeps explicit arguments required and adds no prompts.

## Goals / Non-Goals

**Goals:**

- Let a developer safely remove a declaration while preserving unrelated invalid
  values and seeing what remains unresolved.
- Keep maintained schema, reference classification, association and question
  engines authoritative without making every content finding a prerequisite.
- Prove selection, answer-deletion ownership, exact decoded preservation and
  representability before the existing atomic replacement lifecycle.
- Preserve strict generic loading, validation, encoding, add and init contracts.

**Non-Goals:**

- General repair, answer-key migration, guessed legacy ownership, orphan sweeping,
  new flags, checking commands, registry access or guided removal.
- Certifying remaining source relationships, applying answers, fetching, rendering,
  contribution capture, content deletion, Git changes or dependency-chain traversal.
- Changing the schema's definition of validity or introducing another parser,
  reference grammar, serializer or general tolerant-loader switch.

## Decisions

### 1. Observe decoded data separately from a fully loaded layer

Factor shared guarded read/decode and native canonical serialization primitives.
A removal observation carries actual selected path, format, original source and
complete decoded value. It is not `Loaded` with fabricated metadata, a default name,
or suppressed validation errors. Existing strict APIs compose their unchanged
checks above the same primitives; their acceptance and failure contracts remain.
The existing reader is not a bounded-byte loader: retain actual parser/resource
guards without claiming a new byte-size guarantee.

This is preferable to an `ignore_orphans` or unchecked-encode flag: operation
prerequisites and proof remain explicit and other callers cannot accidentally opt
out of full validation.

### 2. Proposed prerequisite matrix

The following choices deliberately broaden removal beyond the previous full-valid
document contract. “Finding” means a warning-worthy validity or inspection result,
not valid content. “Block” means the whole requested batch fails before replacement.

- **Decode and file safety:** selected-file errors, invalid UTF-8, parse failures,
  duplicate object keys, unsupported scalar representations, guarded decode/edit
  resource failures and schema machinery setup failures block. Preserve discovery
  priority, enclosing search and current-file symlink/non-regular refusal.
- **Root:** a safely decoded object is required; any other root blocks.
- **Dependencies absent or empty:** requests are unknown and fail without formatting.
  A present non-array container blocks interpretation.
- **Mixed dependency array:** exact matching uses string entries, preserving every
  other entry unchanged. Invalid strings can be explicitly selected. Non-string or
  unclassified entries are not silently filtered from the name universe.
- **Exact string selection:** select all occurrences of that identical stored
  string, including an invalid reference string; one effective result represents
  the reference group. Preserve original indices and first-request result order.
  Never normalize paths or accept filesystem aliases.
- **Name selection:** every direct declaration must have a known identity before
  uniqueness can be proved, even for a published-name request and even if other
  requests matched exactly. Unknown entries/identities block name resolution.
  Identical references form one group; different references with the same name
  remain ambiguous, even when they resolve to the same directory.
- **Destination name, metadata and own questions:** unrelated invalid content is
  preserved with findings. Completion uses a schema-valid name only; otherwise it
  identifies the actual selected layer manifest path.
- **Answers:** an absent member needs no cleanup. A non-object value is preserved
  as opaque data with an explicit no-cleanup warning. Object members are handled
  by the ownership proof below, not by a whole-validity gate.
- **Own-question inspection:** ordinary invalid definitions, unsupported
  schema-profile/reference cases and resource-inspection refusals
  are findings with an explicit not-fully-checked state. Failures preparing bundled
  schema machinery, or resources needed for decoding/edit proof, still block.
  Removal compiles destination-authored question definitions; it does not evaluate
  saved answer values against source question schemas.
- **Serialization/proof/replacement:** inability to represent any retained value,
  guarded reparse failure, unequal decoded candidate, failed operation prerequisites
  or writer failure blocks success. No lossy repair or whole-validity proxy.

This rejects both blanket refusal for every finding and blanket acceptance of
invalid documents. It also rejects first-occurrence-only removal of duplicate
strings: that would misleadingly leave the explicitly selected declaration behind.

### 3. Keep answer ownership multiplicity and preserve uncertainty

Use the shared schema-backed reference classifier and `AnswerKey` derivation.
Observe a relation from every original declaration index to a known key or an
unresolved classification, retaining all owners of a shared key. Do not collapse
collisions into a last-wins map. Source names never establish answer ownership.

An existing answers-object member is deletable only if at least one proven owner
is selected, every known owner is selected, and no unresolved surviving declaration
could own it. Delete the entire member, even if its value is malformed, empty, or
contains obsolete question IDs. No source question compilation is needed for this.
An unresolved selected declaration does not become an invented owner and does not
block deletion of another independently proven canonical member. Invalid selected
strings never obtain keys from text equality; only schema classification derives keys.

If a known owner survives, retain that shared member and explain partial ownership.
If any unresolved declaration survives, preserve all answers rather than guess
which member it could own, and explain why cleanup was withheld. Unmatched members,
including legacy name keys, retain their exact decoded values. A legacy-looking
key matching a surviving published declaration remains associated with that
declaration; history is not inferable.

For `dependencies: ["../layer-a"]` and `answers.layer-a`, exact removal of
`../layer-a` succeeds, preserves `answers.layer-a`, and warns that it is unmatched.
Name removal `layer-a` also succeeds when source identity and uniqueness can be
proved. Neither route guesses that the legacy key belongs to the local source.
For canonical `answers["../layer-a"]`, proven exclusive ownership permits whole
member deletion. This explicitly narrows the earlier unconditional cleanup
contract rather than treating retained data as accidental corruption.

Omit dependencies only when selected-index deletion empties its array. Omit answers
only when explicit member deletions empty its object. Preserve a pre-existing
empty answers object when no member was deleted; opaque answers are never cleaned up.

### 4. Name lookup projects only required source facts

Reuse read-only discovery and guarded decoding for direct local sources, with
paths based on the destination layer manifest directory. Require a source object
and a schema-valid declared name; unrelated structural/association findings on
already-read sources do not invalidate identity. Attribute those findings to the
source file, without additional reads solely to obtain warnings. Do not compile
or evaluate dynamic source questions solely for name lookup, traverse chains, or
claim complete source certification.

Not compiling dynamic source questions is an intentional scope boundary, not an
inspection refusal or known defect. A source-scope marker can remain in the report,
but must not by itself produce a warning during ordinary named removal. Broader
report completeness is not a warning predicate: only actual findings or genuinely
curtailed intended inspection, such as a budget/resource refusal, need reporting.

Published identity stays offline through shared reference classification. An
all-exact batch reads no dependency directories or source files, including for
feedback. Preserve source discovery warnings and source safety policy. This is a
dedicated removal projection, not a weakening of existing strict identity APIs.

### 5. Authoritative findings are separate from safety decisions

Collect structural findings through the maintained root schema and existing typed
conversion; use shared association observation and the existing own-question engine
where inspectable. Expose maintained-property validation if needed for dependencies,
not copied predicates or acceptance grammars. Strict association adapters must still
reject the same invalid documents accepted structurally by the old strict path.

Inspect original and expected/candidate documents with bounded reporting: retain
at most 32 findings in the operation report and an explicit incomplete/truncated or
not-fully-checked marker whenever inspection/reporting is curtailed. The cap is not
a cap on selection, ownership or preservation checks; perform every necessary
safety check or refuse the operation. Findings identify source, useful locations
and reason without printing saved answer payloads.

The 32-finding display/inspection budget is invocation-wide across destination and
already-read sources, not per document. Preserve existing compiler resource limits;
stop nonessential inspection when the shared budget is exhausted and explicitly
mark incomplete inspection separately from known content defects. Necessary checks
remain independent of both the budget and truncated findings. Saved-answer warnings
use safe typed reasons and locations only: never relay payload-bearing nested
validator messages, enum values or schema fragments.

Keep original defects, remaining findings, inspection limitations and intentional
retention consequences distinct. Removal can deliberately leave a retained member
unmatched, or resolve a collision while still withholding cleanup because of an
original surviving owner. Neither finding counts nor textual JSON-pointer equality
prove safety: indices move and intended deletions change validity findings.

### 6. Freeze a typed plan and prove the complete expected value

Before encoding, freeze original selected occurrence indices, original-reference
groups in first-request order, original ownership relation, deletable answer keys,
retention reasons and allowed empty-container cleanup. Construct one expected full
value by cloning the original and applying only those mutations. Validate that
the plan refers to the immutable original and that all requests were resolved.

Use shared native serializers for canonical formatting, guarded-decode the bytes,
and require exact equality to the full expected value. Reassess operation
prerequisites and authoritative findings without demanding a wholly valid final
document. Prove preservation against the typed mutation, not an unchanged finding
count or shifted location string. Fail before staging on lossy/unrepresentable
data or failed proof. Retain preferred field ordering, native TOML grouping, LF
and final newline; comments and layout are not configuration-value preservation.

Use the existing hidden sibling staging, pre-replacement permissions, sync/close,
atomic rename and handled cleanup. No locks, stale checks, merge, copy fallback,
in-place truncation or source rewrites are introduced.

### 7. Report actual removal and retained data only after replacement

Typed outcomes carry the actual destination identity, effective reference groups,
remaining/source findings, inspection status and retention reasons. Only after
successful replacement deliver remaining-configuration/retention warnings on
stderr, best effort, before normal stdout completion. Each warning independently
says removal completed and identifies what remains or was not checked; correctness
must not depend on cross-stream display order. Do not claim answer cleanup for
opaque/retained values, or certify valid remaining configuration.

Filter intentional source-scope exclusions out of warning-worthy incompleteness.
In particular, a valid named source with questions must not produce a warning
solely because name lookup did not compile those questions. Genuine budget
exhaustion or refusal of intended own-question inspection remains explicit.

Attribute each retention to its container/member and reason, independently of
candidate findings; never claim all associated answers were deleted when any
cleanup was withheld. Deduplicate source observations of the destination itself
(self-reference): after replacement use final destination findings, not a stale
source snapshot described as a separate unchanged file. Warning rendering/delivery
must retain the typed already-replaced state and cannot fall back to a generic
preparation failure or no-change diagnostic.

Preparation/writer failures instead lead with the requested removal and concrete
obstacle, actual write state and staging/cleanup paths. Do not deliver queued
completed-retention warnings for failed work. Previously emitted duplicate-discovery
warnings remain at their pre-dependent timing and deduplication boundary. A returned
completion write/flush error remains fatal and explicitly says already updated.

Reuse shared typed diagnostic roles, escaping once, compact success layouts,
terminal/colour gates and invocation-scoped opening separation. No saved answer
payloads, speculative checking command, banner, new flags or prompts.

## Risks / Trade-offs

- **Broader removal acceptance can leave invalid configuration** → Preserve values
  exactly and explain remaining defects; strict checking APIs remain unchanged.
- **Conservative ownership retains answers that a human would delete** → Report the
  reason; never infer history or sacrifice data for convenient cleanup.
- **Shared primitives could accidentally weaken add/init** → Keep strict wrappers,
  explicit operation types and negative regression coverage; no unchecked default.
- **Bounded inspection is not complete validation** → Explicit incomplete markers;
  necessary safety checks are uncapped by the report budget.
- **Native formats cannot represent every retained decoded value** → Fail without
  staging rather than normalize invalid content.
- **Atomic replacement is not concurrency control or unconditional durability** →
  Retain documented concurrent lost updates, abrupt-termination staging leftovers,
  and limits on metadata preservation and power-loss durability.

## Migration Plan

After final artifact review of the approved matrix, implement one coherent core
observation/findings/proof lane, review its stable typed outcome API, then integrate
CLI reporting and tests.
Revise current guidance only after runtime behaviour exists; reconcile the shared
question list, glossary cleanup wording and future guided-removal baseline without
rewriting historical artifacts. The foundations already establish the policy and
concrete scenario; review them for clarity rather than weakening their philosophy.

No automatic content migration is needed or allowed. Rollback means reverting this
implementation through normal reviewed changes, not rewriting users' configuration;
files already edited may remain unacceptable to strict old removal.

## Open Questions

- **Archive compatibility:** the capability does not yet exist in the main spec
  tree. Sync/archive the implemented answer-key and removal predecessors in their
  dependency order before this MODIFIED delta, or explicitly reconcile the baseline
  in a reviewed integration step. Strict change validation alone cannot establish
  that archive order.
- **Artifact review gate:** the matrix and phased direction are approved, including
  invalid exact strings, remove-all-identical occurrences and conservative
  retention. Final artifact review is still required; these files do not establish
  runtime completion.
- Concrete Rust identifiers and bounded-collector implementation remain
  implementation-owned; they must satisfy the contracts above. Broader checking,
  general repair and guided removal remain separate design work.
