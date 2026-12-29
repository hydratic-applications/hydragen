## MODIFIED Requirements

### Requirement: Reference-first removal results

Successful single and batch removal MUST identify each effective selection by
its unchanged stored dependency reference. Local references SHOULD append the
schema-valid declared name in parentheses when safely available. Published and
unclassified exact references MUST NOT append a supplementary name. Selection
deduplication, first-request ordering, streams, styling and write states MUST
remain unchanged.

#### Scenario: Equivalent local selectors
- **WHEN** `../layer-a` declares name `layer-a` and is selected by either spelling
- **THEN** completion reports `Removed ../layer-a (layer-a) from layer-b.`

#### Scenario: Published reference
- **WHEN** `@team/rules@1.2.0` is selected by its name or exact reference
- **THEN** completion identifies `@team/rules@1.2.0` without parentheses

### Requirement: Optional display lookup cannot govern removal

Exact selection and cleanup MUST remain independent of source identity.
After successful plan preparation, the implementation MAY attempt existing
guarded name projection for selected valid local references lacking a known name.
It MUST NOT inspect unselected sources for display, infer names, compile source
questions, or perform network access. Display-only observations and failures MUST
NOT produce warnings, block removal, change cleanup or certify source validity.

#### Scenario: Unusable selected source
- **WHEN** an exact-selected local source is missing, unreadable, malformed or has an invalid name
- **THEN** removal succeeds if its existing prerequisites hold
- **AND** completion uses the unchanged reference alone with no display warning

#### Scenario: Display-only duplicate observation
- **WHEN** a selected local source has several supported layer manifest filenames
- **THEN** its optional name follows existing filename priority
- **AND** the display-only observation introduces no duplicate warning
