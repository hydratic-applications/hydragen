## ADDED Requirements

### Requirement: Make suggestions helpful without making them prerequisites

The existing DX value in `FOUNDATIONS.md` MUST explain that best-effort
suggestions assist a developer's choice and that an unavailable or unsuitable
suggestion MUST NOT prevent entering a required answer in an otherwise eligible
guided session. Real safety and system failures MUST remain distinct from
unavailable suggestions. The eight existing values and their commitments MUST
remain intact.

The everyday-development scenario MUST include the reported `HT001` example,
explaining that the directory's spelling can remain unchanged while init offers
`ht001` as a layer name. It MUST also explain the useful `café` → `cafe` suggestion
and distinguish that straightforward accent removal from guessing or discarding
unfamiliar text. An uncertain conversion MUST leave a required Name prompt without
a default. Exact conversion mechanics MUST remain in OpenSpec, not in the
foundations.

#### Scenario: A first-time reader understands suggestion fallback

- **WHEN** a developer reads the DX value and the init example
- **THEN** they understand why a missing suggestion need not block guided setup and why a suggested layer name is distinct from a directory rename
- **AND** they do not need prior conversation or implementation knowledge to understand the benefit

### Requirement: Make diagnostic relevance a product-wide quality requirement

The existing DX value MUST require CLI errors to explain the actual known
problem and useful correction with relevant context, not unrelated rule lists.
This requirement MUST apply to current and future commands, guided and compact
feedback, and plain as well as styled output.

AGENTS.md and `docs/cli-diagnostics.md` MUST carry this into implementation and
review guidance. The new-error checklist MUST ask whether each stated cause and
rule applies to the actual input, whether the correction addresses it, and whether
an uncertain cause is honestly preserved. Concision MUST NOT remove useful source
locations, independent failures, safety information or known write state.

#### Scenario: Review an uppercase-only name error

- **WHEN** the only name failure is uppercase ASCII letters
- **THEN** review requires lowercase-specific correction and excludes unrelated digit, punctuation, scope and length advice
- **AND** passing layout snapshots alone does not establish that the message is relevant

#### Scenario: Review another command's error

- **WHEN** a current or future command reports a known failure
- **THEN** the same actual-cause and relevant-correction expectations apply without requiring a command-specific layout
- **AND** unknown causes are not replaced with an invented precise explanation
