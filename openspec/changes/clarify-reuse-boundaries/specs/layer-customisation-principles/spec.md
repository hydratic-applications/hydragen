## ADDED Requirements

### Requirement: Preserve coherent shared responsibilities and supported variation

`FOUNDATIONS.md` MUST state that layers can offer deliberate choices and extension
interfaces without a blanket preference for packages or native mechanisms.
Extensive local modification MUST be described as a reason to review layer design
or suitability, not a ban on intentional contributions. The eight guiding values
and ordinary workspace-editing commitment MUST remain intact.

#### Scenario: Authentication supports consumer-specific behaviour

- **WHEN** a layer supplies authentication content
- **THEN** the foundations allow it to expose an interface for consumer-specific storage or post-login behaviour
- **AND** they do not prescribe package distribution to preserve that interface

#### Scenario: Editing a complete ESLint configuration

- **WHEN** a consumer needs to see inherited settings and edit one rule in place
- **THEN** the foundations retain that intended layer scenario
- **AND** native overrides remain a valid alternative rather than a reason to exclude layers

### Requirement: Define questions and answers without selecting their representation

The foundations and glossary MUST describe layer-defined questions for supported
variation and consumer-persisted answers used as application inputs. Answers MUST
be distinguished from contributions beyond the configured content.
`openspec/design-questions.md` MUST leave structure, storage layout, and question
aggregation for dependency-application design, with a link to this decision.

#### Scenario: An answer selects a button variant

- **WHEN** a consumer supplies a supported variant answer
- **THEN** the conceptual model treats the selected variant as configured dependency content
- **AND** it does not require a local modification merely to express that answer

### Requirement: Keep the illustration static and bounded

The manual example MUST use the existing `HT001/layer-a/button.json` and show one
question, an answer, and its effect without changing existing source files.
Illustrative notation MUST NOT be presented as supported schema, template syntax,
or CLI behaviour. Source code, tests, and build scripts MUST NOT depend on this
external example or OpenSpec files.

#### Scenario: Reading the manual layer-a illustration

- **WHEN** a developer reads the example beside layer-a
- **THEN** they can distinguish the source question, a future consumer's answer, and the expected configured field
- **AND** existing layer manifests, button content, and sibling layers remain unchanged
- **AND** no renderer, answer storage format, or cross-layer question aggregation is implemented

#### Scenario: Checking current dependency support

- **WHEN** a reader checks what is available today
- **THEN** the decision distinguishes existing local dependency declaration from unimplemented dependency application and rendering
