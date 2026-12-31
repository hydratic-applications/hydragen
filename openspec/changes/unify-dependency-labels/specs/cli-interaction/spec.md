## MODIFIED Requirements

### Requirement: Consistent dependency identity

The CLI MUST identify dependencies by their unchanged retained reference,
supplemented by the declared name in parentheses for local dependencies when
available. Published references MUST retain their full stored version without
parentheses. Add results, already-present/no-op results, answer-saving results,
guided introductions and known question contexts MUST use this convention.
Destination names, raw failure attribution, name-validation facts and answer-key
fields MUST retain their existing meaning.

#### Scenario: Single add
- **WHEN** the verified declaration stores `../layer-a` with name `layer-a`
- **THEN** completion reports `Added ../layer-a (layer-a) to layer-b.`

#### Scenario: Existing source requested through an alias
- **WHEN** an alias resolves to an existing dependency
- **THEN** all dependency-identity labels use its original stored reference
- **AND** no alias replaces the stored reference or answer key

#### Scenario: Repeated new aliases
- **WHEN** several new arguments identify the same accepted source
- **THEN** the first retained reference is displayed once in first-request order

#### Scenario: Saved answers
- **WHEN** an add records answers with or without adding declarations
- **THEN** single and grouped saved-answer results use retained dependency labels
- **AND** answer keys, counts, insertion order and stored values are unchanged

#### Scenario: Guided work
- **WHEN** guided add introduces requests or shows a question context
- **THEN** dependency identity uses the retained reference and local name
- **AND** titles, IDs, optional controls, context styling and cancellation remain unchanged

### Requirement: Typed presentation evidence

Dependency labels MUST use existing verified declaration facts rather than
inferring references from answer keys, directory names, aliases or rendered text.
Unknown supplied keys MUST remain key-attributed errors without invented
dependency labels. Escaping MUST occur once per raw leaf. Display consistency
MUST NOT introduce lookups, change validation, matching or persistence, or alter
operational output channels/status.

#### Scenario: Literal reference
- **WHEN** a retained reference includes spaces, controls or backslashes
- **THEN** presentation preserves its exact escaped spelling without double escaping
