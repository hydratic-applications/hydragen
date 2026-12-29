## 1. Schema and offline association

- [x] 1.1 Add the maintained answer-key definition referencing existing local-reference/name definitions, and expose typed declaration-to-key derivation through the shared schema-backed reference API.
- [x] 1.2 Add shared document-local association checks for derived-key uniqueness and saved-group ownership, separate from structural validity and source/question validation; integrate complete-document loading/validation and final candidates.
- [x] 1.3 Test exact local spelling, scoped published names, prerelease/build removal, duplicate references/versions, orphan/empty groups, missing sources, setup failures, and attributed escaped locations without source access.

## 2. Collection and persistence

- [x] 2.1 Carry answer keys separately from display names through question plans, saved/supplied lookup, conflicts, completeness, prompt results, insertions, diagnostics, and final validation.
- [x] 2.2 Derive keys from effective retained declarations for existing aliases and first retained new references; reject supplied groups outside requested effective keys.
- [x] 2.3 Reuse canonical serialization and atomic replacement while preserving arbitrary nested values, question IDs, native format limits, skip semantics, and no-writes-on-failure.
- [x] 2.4 Update all-five-format fixtures and add saved/file/inline/prompted route regressions, alias re-add, required/optional/false/null values, native TOML quoted path keys, YAML scoped strings, and JSON Pointer escaping.

## 3. Compatibility and experience

- [x] 3.1 Add legacy/orphan/old-plus-new-key failures with useful manual correction, no auto-migration or fallback, no prompts/writes, and shared typed diagnostics.
- [x] 3.2 Update add help/examples, README, question reference, agent guidance, glossary cross-references, and foundations' answer-storage explanation for local path and published versionless keys; document manual saved/supplied conversion and no automatic upgrade compatibility.
- [x] 3.3 Preserve inherited help layout and declared-name prompt headers; review captured and bounded real-terminal results/help/errors at normal/narrow widths, including plain/colour-disabled output.

## 4. Verification and handoff

- [x] 4.1 Run formatting, lint, focused tests, and existing add/init regressions under project resource-admission guidance; record results and limitations.
- [x] 4.2 Review documentation as a first-time reader, check maintained examples and links, and leave completed unarchived/historical artifacts and archived schemas unchanged.
- [x] 4.3 Validate this change and verify its acceptance criteria before implementing `remove-layer-dependencies`; deliver both in this branch and one PR, with separate implementation checkpoints.
- [x] 4.4 If archiving is later requested, reconcile the implemented `collect-direct-layer-answers` baseline first, then this delta, then removal; do not archive or alter completed baseline specs as part of this implementation.
