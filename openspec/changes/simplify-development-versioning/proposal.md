## Why

Hydragen is pre-1.0. The per-change versioning ledger and historical-release
evaluator add bookkeeping without a current backward-compatibility commitment.
The user explicitly accepts breaking changes before 1.0 and approved removing
this machinery, while keeping runtime checks and current correctness tests.
Parallel branches still create assessment files, so deletion alone would allow
the retired directory to return without a merge conflict.

## What Changes

- Remove the top-level `changes/` ledger, its schemas, historical-release
  evaluator, harness-only tests, and CI dependencies and inputs.
- Keep ordinary correctness/safety tests and runtime `hydragen` enforcement.
- Replace mandatory assessment guidance with a concise development/stable policy.
- Require older branches to drop obsolete ledger files during merge/rebase
  review, without adding a permanent CI guard. Keep `openspec/changes/`.
- Defer compatibility and release safeguards until before publishing final 1.0.0,
  without committing to restoring the retired implementation.

## Impact

Contributor workflow and CI become simpler. The CLI, layer manifest schema,
runtime support declarations, and operation safety contracts do not change.
Historical OpenSpec evidence remains intact as a record of earlier work.
