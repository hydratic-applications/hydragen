## Why

`hydragen remove layer-a` currently reports a generic configuration error before
attempting a removal that may be safe, such as when saved answers retain an older
key. Removal should apply the agreed operation-specific validation rule and report
the requested task's outcome, rather than requiring unrelated repairs first.

## What Changes

- Separate the facts removal requires for safe interpretation, selection and
  preservation from other layer manifest validity findings.
- Warn and continue for existing configuration issues that do not prevent the
  requested removal; keep authoritative validators and strict validation APIs.
- Preserve unmatched saved answer groups, including legacy name-keyed groups,
  without guessing ownership, migrating keys or sweeping orphans.
- Continue deleting a selected declaration's answer group only where ownership
  can be established safely. Preserve every unrelated decoded value.
- Prove the complete candidate implements only the planned changes and remains
  representable, even when unrelated existing findings remain. Do not replace
  that proof with either an unchecked write or a blanket full-validity gate.
- Lead blocking errors with the requested removal and its actual obstacle.
  Warnings must explain relevant retained data and must not imply that removal
  certifies the remaining configuration.
- Keep parsing/resource/filesystem safety, batch atomicity, exact-reference
  source independence, conservative name lookup, existing presentation roles and
  truthful completion/reporting state.
- Do not introduce a checking command, speculative command name, guided removal,
  automatic answer migration, new flags or registry access.

## Capabilities

### New Capabilities

None. This refines the existing removal operation and its prerequisites.

### Modified Capabilities

- `layer-dependency-removal`: Replace complete-validity prerequisites with
  operation-specific checks, preserve nonblocking invalid data with warnings,
  retain safe cleanup and candidate proof, and report removal-specific outcomes.
  This capability is introduced by implemented but unarchived
  `remove-layer-dependencies`; reconcile that prerequisite before archiving this
  delta.

## Impact

- Removal preparation, guarded document access, authoritative validation/reporting
  APIs, candidate encoding and round-trip proof need a coherent removal-specific
  path. Generic validation, add and init remain strict.
- CLI removal error/warning composition must reuse the shared structured
  presentation and delivery framework.
- Extend all-format core, no-write/cleanup, parser-first, exact-source-independent,
  captured and real-terminal tests, including the reported legacy-key example.
- Revise current README/reference/agent guidance and the guided-removal proposal's
  baseline assumptions only where this increment implements the agreed policy;
  leave other operations' future validation design explicit.
