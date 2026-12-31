## Why

Saved answers currently use names discovered from source layer manifests, so the
consumer's layer manifest alone cannot associate a local path with its answers.
Make that association explicit before implementing removal, while keeping
published answer keys stable across version changes.

## What Changes

- **BREAKING:** Key local answer groups by the exact stored dependency path, and
  published groups by the declared name without its exact version.
- Derive keys offline from declarations using shared schema-backed classification;
  reject duplicate derived keys and saved groups with no matching declaration
  through shared document-local association checks.
- Apply the same keys to saved, file, inline, prompted, and final-plan answers.
  Keep human-facing declared layer names distinct from storage keys.
- Preserve add's original stored reference on alias re-add and use that reference
  for answer lookup/insertion, not the latest argument spelling.
- Document manual conversion of old local name-keyed answers; do not guess,
  auto-migrate during loading, merge groups, or silently discard answers.
- Keep published addition, retrieval, upgrades, and rendering out of scope.

## Capabilities

### New Capabilities

- `dependency-answer-association`: Offline key derivation, declaration association,
  collisions, consistent collection/persistence keys, and compatibility policy.

### Modified Capabilities

- `layer-manifest`: Extend answer-key content syntax to local paths or published
  names while preserving arbitrary answer values and keeping document-local
  association checks separate from structural JSON Schema validation.
- `layer-question-collection`: Replace name-based storage/input identity with
  effective declaration-derived keys while preserving collection and validation
  semantics.

## Impact

Update maintained schema definitions, shared reference APIs, document validation,
answer collection/completion, edit preparation, diagnostics, tests, and help/docs.
The existing question/answer implementation is in this checkout, but its
`collect-direct-layer-answers` change remains unarchived; the new layer-manifest
delta explicitly supersedes that change's answer-container requirement. Do not
rewrite its completed historical artifacts.

Implement this change first, then `remove-layer-dependencies`, in the existing
`feat/remove-layer-dependencies` branch and one PR. No schema/data implementation
or archive work is authorized by creating these artifacts. Existing users must
update local answer keys and supplied answer files/maps together; published
name-keyed groups remain compatible when correctly associated.
