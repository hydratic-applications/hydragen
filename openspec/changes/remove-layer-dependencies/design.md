## Context

`hydragen add` verifies direct relationships, finds an enclosing layer, prepares
canonical output, and replaces the selected layer manifest atomically. Saved
answers previously used dependency names, while local declarations stored only
paths. The now-verified prerequisite
[`associate-answers-with-dependency-references`](../associate-answers-with-dependency-references/design.md)
replaces that ambiguity with declaration-derived answer keys. Its stable and
minimum-supported Rust suites passed before removal implementation began; see
its [verification evidence](../associate-answers-with-dependency-references/verification.md).
Deliver both changes in this branch and one PR.

The user selected names and stored paths and required deleting associated answers,
rather than accumulating stale configuration. This follows the foundations'
granular reuse, quiet CLI experience, value preservation, and source visibility.

The initial implementation used the help conventions present at proposal time.
Merging remote main at `0247b19` brings the subsequent help-presentation decisions
into this branch: shared styled help, metadata-derived usage, and one invocation
opening line in eligible terminals. Remove adopts the same maintained help
machinery as init/add rather than retaining a separate raw-help path. See the
[help-presentation design](../improve-help-presentation/design.md).

## Goals / Non-Goals

**Goals:**

- Remove one or several direct relationships and their saved answers together.
- Validate the complete batch before one canonical, atomic update.
- Reuse verification, formatting, diagnostics, and replacement without changing add.
- Provide consistent help and prompt-free operation for developers and automation.

**Non-Goals:**

- Deleting directories, project files, contributions, or workspace content.
- Rendering, contribution capture, transitive pruning, retrieval, registry access,
  publishing, Git mutation, or lockfiles.
- Repairing malformed layer manifests or invalid answer associations.
- Guided selection, confirmation prompts, `--all`, `--force`, answer-retention
  flags, `rm` aliases, or an upgrade workflow.
- Redefining the prerequisite's answer-key model or compatibility policy.

## Decisions

### Select by name or exact stored reference

Use `hydragen remove <layer> [<layer> ...]`, with required clap metavariable `LAYER`.

```text
hydragen remove shared-config
hydragen remove @team/rules ../shared-tooling
hydragen remove shared-config@1.2.0
```

First match an argument against exact stored references. An exact match selects
that declaration without dependency-source access. Otherwise treat it as a
declared-name selection: published names come from classified declarations; local
names require reading direct local source identity. Exactly one name match selects
the entry; zero is unknown; multiple matches are ambiguous. Compare unchanged
strings, without trimming, case conversion, expansion, or path normalization.
Deduplicate by declaration identity, retaining first-request order. A name and path
selecting the same entry remove it once.

Local path arguments must match stored spelling exactly. Do not resolve alternate
path spellings or symlink aliases for selection, or search directories for a bare
name. Scoped names and complete stored published references work unchanged.
Published removal is offline even though published addition is deferred.

**Alternatives:** Names only hide reference spelling; paths only are cumbersome.
Filesystem alias matching adds I/O and unclear nested-invocation expectations.
Exact references plus names give predictable selection without that complexity.

### Verify only what selection and cleanup require

Reuse current-layer discovery/loading and declaration-derived association checks
from the prerequisite. Do not invoke add's blanket direct-source verification:
source availability is not necessary for exact-reference removal. Extract small
shared helpers, without fabricated add requests or a generic command framework.

Use the same nearest occupied supported filename search through filesystem root,
crossing Git boundaries, fixed priority, no selected-file fallback, duplicate
warnings once per observed directory, and current-layer symlink/non-regular
refusal. Load through existing decoders and the maintained schema.

For batches consisting solely of exact references, read no dependency directories
or source layer manifests. Validate current content and associations offline,
then derive selected answer keys and delete those groups.

If any argument needs name resolution, inspect direct local source identities
through shared read-only, schema-backed machinery, resolving stored paths from
the destination layer manifest directory. Do not compile source question schemas
or traverse chains for identity lookup; extract a focused metadata loading path
if the existing full loader couples those operations. If any local identity cannot
be established, fail name resolution rather than assume it cannot match. Report
the actual problem and suggest the exact stored reference as the source-independent
route. No partial update, even when other arguments matched exactly.

Published names/keys are classified offline, without existence checks. Name
collisions make name selection ambiguous but do not block an all-exact-reference
batch when current content and answer associations are valid. Never infer local
names from basenames or answer keys. This operation does not certify the validity
of every remaining source relationship.

**Alternatives:** Blanket add-style verification would unnecessarily block
removing missing sources. Best-effort name matching could select the wrong layer
when another identity is unavailable. Exact-reference priority gives a reliable
source-independent route without weakening name ambiguity checks.

### Delete declarations and complete answer groups in one plan

A typed read-only removal plan carries the loaded current layer, verified selected
indices, answer keys, optional known names, source attribution, and discovery
observations. Verify every selection before preparing bytes. Collect independent unknown/ambiguous selections
in argument order; prerequisite failures stop speculative selection.

Remove selected array entries while preserving survivor order, and delete each
selected declaration-derived key's entire `answers` group, including old question IDs and empty
groups. Do not validate deleted values against source questions or keep them for
re-add. Omit `dependencies` when the final dependency is removed. Omit `answers`
when deleting selected groups makes it empty; preserve a pre-existing empty
answers object if no selected group was removed.

Preserve all unrelated decoded data: own questions, author representation, extra
fields, nested literal schema data, and other associated answer groups. Invalid
orphan groups fail the prerequisite's shared association check, not an automatic
sweep. Absence of a selected answer group is harmless.

Unknown requests fail the whole batch. Duplicate selections within one invocation
are harmless; a later invocation requesting an already-removed name fails as
unknown, without formatting or orphan-answer deletion. Every successful removal
therefore removes at least one relationship.

**Alternatives:** Retaining answers was explicitly rejected by the user. Broad
orphan cleanup risks unrelated data; silently ignoring unknown names hides typos.
Neither an answer-retention option nor a tolerant unknown-selection mode is needed.

### Reuse canonical preparation and atomic replacement

Extend `src/layer_manifest/edit.rs` with removal-specific expected-data preparation,
reusing the canonical encoder/reparse/schema-validation path. Prove exact decoded
equality to the intended document, allowing only planned deletions and specified
empty-container cleanup. Keep content validity, relationship checks, formatting,
and filesystem mutation separate. Use no implementation assets from `openspec/`.

Use the selected format, preferred logical ordering with native TOML grouping,
LF endings, and final newline. Canonicalization owns comments, layout, and quoting,
not configuration values. Refuse lossy or unrepresentable candidates before staging.

Reuse `src/replacement.rs`: hidden sibling staging, original permissions applied
before replacement, sync and close, atomic rename, and handled-failure cleanup.
No truncation, copy fallback, locks, stale checks, merges, or source rewrites.

**Alternative:** A source-preserving removal engine duplicates complexity and
conflicts with the established canonical-formatting policy.

### Join the existing help and diagnostic family

Remove never prompts. Accept global `--non-interactive` before or after it without
changing eligible styling. No confirmation, spinner, banner, guided frame, or
operation introduction is needed for this one-shot command.

Handle help and parser errors before current-directory resolution, schema setup,
discovery, or writes. Extend trusted parser command context, root choices, and
examples to remove. Follow shared width-aware clap help for `-h` and `--help`,
with styled syntax under the same terminal/colour gates as other commands and
readable plain output otherwise. Automatic help commands remain disabled.
Use next-line argument descriptions, useful single/batch examples, and concise
selection/cleanup/scope sections. Explain exact stored-path
matching, whole-batch unknown failures, and source availability. Do not copy add's
answer-input tutorial. State that exact references need no source, while local
name lookup requires readable source identities.

One effective removal reports `Removed <dependency> from <destination>.`.
Multiple removals report `Removed layers from <destination>.` followed by one
`Removed (N):` list in first-request order. Use a known declared name when name
resolution established it; otherwise use the unchanged stored reference. Do not
read sources just to improve feedback. No duplicates, unrequested
dependencies, answer payloads, or path-based destination headline. Help states
that answers are deleted too. Use shared green success and established name
emphasis when eligible; plain output keeps wording without icons or ANSI.
Completion is emitted once to stdout, warnings/errors to stderr. All paths join
the same invocation-scoped first-output state: one initial blank line only when
all standard streams are terminals and CI is disabled, independent of colour.
The gap belongs to the first actual output's channel and is not repeated for
warnings, subsequent errors, or completion-reporting failures.

Use typed failures and shared composition under `docs/cli-diagnostics.md`, not
English matching or command-local body templates. Missing arguments say `Remove
requires at least one layer.` with trusted usage, one example, and remove help.
Unknown selections identify the argument and explain name/stored-reference
selection. Multiple failures retain ordered source groups; display data is escaped.
Preserve actual mutation state for preparation, staging/cleanup, replacement, and
completion-reporting failures. A returned write/flush error after replacement
remains fatal and says the layer manifest was already updated, without rollback.

**Alternatives:** Guided confirmation adds ceremony without deleting content.
Separate visual conventions would make related commands harder to learn.

## Risks / Trade-offs

- **Unavailable sources block local-name lookup** → Exact stored references still
  remove declarations and answers without source access; explain that recovery.
- **Answers cannot be reused after removal** → State deletion clearly in help.
  Re-adding can ask questions again.
- **Contributions may rely on removed content** → Leave contributions untouched;
  do not promise a renderable result or settle future reconciliation.
- **Canonicalization discards comments/layout** → Preserve unrelated values and
  use the established readable output.
- **Concurrent writers can lose updates; abrupt exits can leave staging files**
  → Retain documented replacement limitations and actionable cleanup paths,
  without promising full metadata or unconditional power-loss durability.
- **Refactoring could change add** → Keep extraction narrow and run add/init
  regressions alongside new removal tests.

## Migration Plan

No stored-data migration or new runtime dependency is needed. Implement planning
and candidate preparation, then CLI integration and experience review. Existing
binaries can read the resulting layer manifests. Undo through version control
or re-add with new answers; remove does not create backups or recover deleted
answers. Verify the prerequisite first; the first implementation task is a
dependency gate, not permission to merge either change separately.

## Open Questions

No decision blocks this bounded increment after the prerequisite passes. Removal
of rendered content, contribution reconciliation, and transitive handling remain
future work. Direct declaration and answer cleanup is source-independent for
exact-reference selection.
