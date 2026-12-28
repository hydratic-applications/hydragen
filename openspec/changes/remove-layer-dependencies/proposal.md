## Why

Hydragen can add several layer dependencies in one command but cannot remove them.
Developers currently have to edit the layer manifest themselves, including finding
and deleting the corresponding saved answers.

## What Changes

- Add `hydragen remove <layer> [<layer> ...]` for removing direct dependencies by
  declared layer name or exact stored reference, with repeated requests deduplicated.
- Remove each selected dependency's complete saved answer group in the same update.
  Use declaration-derived answer keys, preserving unrelated configuration and the
  order of remaining dependencies.
- Verify the whole batch before one canonical, atomic layer manifest update.
  Reject unknown or ambiguous selections without partial removal.
- Reuse enclosing-layer discovery, shared schema-backed loading, diagnostics,
  styling, canonical serialization, and safe replacement infrastructure.
- Keep the command prompt-free in terminals and automation. Do not delete source
  directories, contributions, or workspace files, traverse dependency chains,
  retrieve content, contact a registry, or change Git.
- Provide clear root and command help, practical single/batch examples, and
  width-aware output consistent with the help conventions in this branch.
- Allow exact stored-reference removal and associated answer cleanup without
  reading dependency sources. Name-based local selection requires source lookup;
  never guess names from directory basenames.

## Capabilities

### New Capabilities

- `layer-dependency-removal`: Batch selection, validation, answer cleanup, safe
  persistence, help, diagnostics, and results for removing direct dependencies.

### Modified Capabilities

None within this change. The prerequisite below changes answer association;
removal does not otherwise alter add or init behaviour.

## Impact

**Prerequisite:** Implement and verify
[`associate-answers-with-dependency-references`](../associate-answers-with-dependency-references/proposal.md)
first. Deliver both changes in `feat/remove-layer-dependencies` and one PR.

The CLI command definitions and dispatch in `src/main.rs`, parser-error command
context, shared dependency discovery/verification, layer manifest edit preparation,
library exports, diagnostics, and completion presentation need focused extensions.
Reuse `src/replacement.rs` and maintained schema definitions rather than introducing
another write lifecycle or validation grammar. No new runtime dependency or layer
manifest format is expected.

Tests will cover all five formats, single/batch outcomes, nested invocation,
answer cleanup, hostile display values, safety failures, and captured/real-terminal
help and results. Update the existing README usage and diagnostic reference
concisely. Record the bounded dependency-removal decisions in the design-question
list; removal of rendered content and contribution reconciliation remain separate
future work.
