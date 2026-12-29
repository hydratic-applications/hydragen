## Why

PR #28 conflicts with accepted changes on `main`: required layer compatibility,
simplified add summaries and grammatical inline lists. Resolving markers alone
would leave operational eligibility and test fixtures inconsistent.

## What Changes

- Preserve required `hydragen` eligibility while retaining operation-specific
  removal selection, cleanup and exact decoded preservation.
- Combine reference-first dependency labels with `main`'s compact answer-only
  summary and shared `and`/`or` inline-list grammar.
- Keep typed diagnostic prose/literal boundaries for new compatibility failures
  and inline separators, rather than flattening completed diagnostic strings.
- Reconcile current documentation and regression fixtures without changing
  immutable compatibility evidence or installing a local executable.
- Incorporate the newer base's self-add and bounded new-edge cycle checks without
  extending them to removal or re-adds.

## Capabilities

### Modified Capabilities

- `layer-dependency-removal`: Compatibility is an operation prerequisite.
- `cli-interaction`: Shared labels, list grammar and latest completion semantics.
- `layer-compatibility`: Guarded observation remains distinct from eligibility.

## Impact

This is a development integration on the existing PR branch. It adds no new
command, migration, force/ignore flag, release-version bump or registry access.
