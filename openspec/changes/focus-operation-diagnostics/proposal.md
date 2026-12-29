## Why

**Status:** Implementation is complete in the repository and passed the
[recorded verification gates](verification.md). The separately authorized
publication and local installation are recorded there as well.

Before this change, routine commands could turn safe work into a configuration
report: a removal could repeat absolute paths, warn about an unrelated legacy
answer group, and bury success below warnings. Developers need the requested result and relevant
consequences, with paths expressed in the layer context they are working in.

## What Changes

- Establish shared CLI rules for layer-root-relative path display, operation-relevant
  warnings, and primary success before relevant post-write warnings.
- Preserve exact supplied/stored references, path resolution, strict prerequisites,
  answer ownership and preservation proofs; display is not storage or identity.
- Stop removal's unsolicited audit of unrelated configuration and its associated
  finding/inspection warnings. Preserve required schema machinery and safety checks.
- Make the legacy unmatched-answer example a normal success with no warning.
- Keep streams, exits, best-effort diagnostics and truthful failure states.
- Keep implementation status and new verification evidence distinct from earlier
  prerequisite verification.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cli-interaction`: Shared path context, warning relevance and post-write output
  ordering across current and future commands.
- `layer-dependency-removal`: Narrow advisory inspection/reporting to actual
  selected-cleanup limitations without weakening selection or preservation.
  This capability originates in the unarchived `remove-layer-dependencies` change
  and is refined by implemented `validate-removal-prerequisites`; it has not yet
  been synchronized into `openspec/specs/`.

## Impact

Later implementation touches shared CLI diagnostic context and delivery
(`src/diagnostics.rs`, its adapters, `src/main.rs` and presentation), removal's
inspection/cleanup-effect facts, and focused fixtures/review coverage. No new
dependency, flag, command, schema acceptance rule or validation implementation is
planned. `FOUNDATIONS.md`, `AGENTS.md` and focused references record the approved
direction now; historical change artifacts and verification remain untouched.
