## MODIFIED Requirements

### Requirement: Shared reference-first label composition

Removal MUST share dependency label composition with add while preserving its
existing unchanged-reference-first output, optional local names, published
versions, silent fallback, selection order, styling and output channels.

#### Scenario: Equivalent add and remove labels
- **WHEN** add and remove report the same retained local declaration
- **THEN** both identify it as `../layer-a (layer-a)`
- **AND** removal's optional display lookup does not become an add prerequisite
