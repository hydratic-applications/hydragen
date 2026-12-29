## Why

Running `hydragen add .` currently reports a verbose layer-name collision even
though the known problem is simply that a layer cannot depend on itself. A
focused error can explain that mistake directly without suggesting that renaming
the same layer would fix it.

The requested extension also covers circular chains such as
`layer-a -> layer-b -> layer-a` and
`layer-x -> layer-y -> layer-z -> layer-x`. These require a distinct diagnostic
and a deliberate traversal policy, not only a direct-conflict error refinement.

## What Changes

- Distinguish local references that resolve to the current layer directory from
  ordinary name conflicts, for both supplied paths and existing direct declarations.
- Report the self-dependency with a concise problem and relevant recovery,
  retaining source attribution only where useful and one no-files-changed result.
- Recognise relative, absolute, and directory-symlink aliases through existing
  resolved directory identity, not path spelling or matching names.
- Preserve ordinary name-conflict handling for distinct local directories and
  published declarations. Do not infer that a published source is the local layer.
- Preserve complete-batch verification, early safety checks, warning handling,
  stderr, nonzero failure status, and refusal before prompts or writes.
- Extend the proposal to address circular local dependency chains. The
  [framework research and scope decision](cycle-research.md) distinguish a newly
  introduced cycle from a pre-existing downstream cycle: check each genuinely new
  local relationship for a path back to the destination, and reject only proven
  new cycles. Do not make add a graph-wide audit.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `layer-dependency-addition`: Distinguish confirmed local self-dependencies from
  name collisions and present a concise, cause-specific diagnostic; extend cycle
  checking to reject confirmed cycles introduced by a proposed local relationship.

## Impact

The implementation affects typed dependency failures and direct verification
in `src/dependencies.rs`, adaptation through
`src/diagnostics/add_verification.rs`, and relevant unit, CLI, and terminal tests.
The maintained diagnostic reference includes focused examples.
No layer manifest schema, stored data, source-resolution rules, dependency
retrieval, or additional package dependencies change. The development
compatibility assessment is recorded at
`changes/versioning/clarify-local-self-dependency-error.json`.

The cycle extension changes add's direct-only verification contract and
reads additional local layer manifests. Its design, delta requirements, tasks,
compatibility review, and project guidance reflect the incremental scope.
Incomplete local checks stop addition with a distinct attributed error, as
selected by the user; they are not reported as proven cycles. Reviewed finite
work budgets and deterministic traversal rules are recorded in the design.
