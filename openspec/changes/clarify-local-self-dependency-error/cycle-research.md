# Circular dependency research

Primary-source documentation reviewed on 2026-12-29. These are documented
behaviours, not local experimental results or guarantees about every version.

## What other systems do

### npm: allow package cycles without installing forever

The npm v11 [folder documentation](https://docs.npmjs.com/cli/v11/configuring-npm/folders#cycles-conflicts-and-folder-parsimony)
explicitly describes circular dependencies. An available ancestor copy of the
same package version avoids endlessly installing another nested copy. Different
versions can still be separate installations, and npm also hoists dependencies.

npm can represent cycles because installed packages remain separate sources.
A package dependency cycle and a cycle between executable module imports are
different graphs.

### Node.js CommonJS: allow cycles with partially initialised exports

The Node.js [CommonJS cycles documentation](https://nodejs.org/api/modules.html#cycles)
explains that a circular `require()` receives an unfinished exports object for a
module still executing. Caching prevents infinite recursive evaluation. This can
expose incomplete state, so the documentation calls for careful planning.

This is specifically CommonJS behaviour, not a claim that every JavaScript cycle
succeeds or that ECMAScript modules have identical initialisation behaviour.

### Cargo: normally reject dependency cycles

Cargo's [resolver documentation](https://doc.rust-lang.org/cargo/reference/resolver.html#dev-dependency-cycles)
says cycles are normally disallowed, but some development-dependency cycles are
allowed because the actual build artifacts have no cycle: build a library, then
its test helper, then its tests. The meaningful distinction is what work the
relationship requires, not merely the package names.

## Recommendation for Hydragen

Hydragen intends dependencies to supply inherited content before a dependent
layer's own contributions are applied. Circular inheritance has no
dependency-first order. There is no agreed meaning for a partially constructed
layer result; arbitrarily choosing a starting layer or ignoring an edge would
change the declared relationship.

Reject a proposed new relationship when it would close a confirmed circular
layer dependency. Keep the concise self-dependency diagnostic for a one-edge loop
and use a distinct diagnostic for longer loops. Do not turn adding a layer into
an audit of pre-existing downstream cycles. This reflects the user's scope
clarification and is not a rule imposed by npm.

## Cases to distinguish

- Direct self-dependency: `layer-a -> layer-a`.
- Two-layer cycle: `layer-a -> layer-b -> layer-a`.
- Longer cycle: `layer-x -> layer-y -> layer-z -> layer-x`.
- Downstream cycle: `layer-a -> layer-b -> layer-c -> layer-b`.
- Shared dependency without a cycle: `layer-a -> layer-b -> layer-d` and
  `layer-a -> layer-c -> layer-d`. Visiting `layer-d` twice is not a loop.
- Equal names at different directories are not proof of a cycle.
- A published reference is not proof of a return to a local directory.

Example proposed diagnostic:

```text
Error: Adding layer-y to layer-x would create a circular dependency.

  Cycle: layer-x -> layer-y -> layer-z -> layer-x

  Tip: Choose a layer that does not already depend on layer-x.

  No files were changed.
```

Keep reference/file context where needed to locate an edge or distinguish equal
labels. Do not imply the requested edge created a cycle already present downstream.

## Agreed scope: check the proposed relationship

Current project guidance and specifications explicitly exclude transitive
traversal from add. This extension requires deliberately revising that boundary.

The user clarified that an add error should concern the relationship being added,
not report a pre-existing downstream issue better handled elsewhere.

For each genuinely new proposed local edge from destination A to source B,
perform read-only reachability checking from B for a path back to A. Reject that
proposed edge only when such a local path is proven. Resolve each relative edge
from its declaring layer manifest directory. Published references are opaque
offline boundaries, not proof that a named source is local A.

A cycle inside B's existing graph that never reaches A does not reject the new
edge. Traversal must terminate on those cycles while continuing other branches
which might reach A. A visited set keyed by directory identity supports this
reachability check; encountering a visited node is not itself an add failure.
Do not run a graph-wide cycle audit or scan unrelated existing branches of A.
Harmless re-adds, answer-only updates, and formatting-only updates introduce no
new edge and do not trigger this extension. Existing direct verification remains
unchanged, including its refusals for invalid direct sources.

The alternative of rejecting every reachable cycle was considered and not
selected: it would make add police problems already present in a source.

The user subsequently selected stopping with a distinct incomplete-check error
when transitive local inspection fails or reaches its finite work budget.
That error concerns the proposed relationship's check, not a proven cycle or a
general downstream audit. A proven return path takes precedence if another
branch supplies it despite an unavailable branch. Reviewed finite work budgets
and deterministic batch path selection are recorded in the design.

Reuse schema-backed classification/loading and identity-keyed caching. Retain
predecessor edges to explain a proven return path. Use stack-safe traversal and
do not enumerate every possible cycle.
Collect answers only for explicitly requested direct sources. Do not broaden
direct name uniqueness into an unagreed graph-wide rule.

Future published retrieval must define versioned source identity and check the
graph it actually resolves. This local increment cannot prove published graph
acyclicity.
