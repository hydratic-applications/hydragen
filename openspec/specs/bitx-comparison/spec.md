# bitx comparison

## Purpose

Define a balanced, source-backed comparison of bitx's reuse model with Hydragen's
intended layer model, helping developers evaluate their differences and potential
coexistence without implying unverified capabilities or integration.

## Requirements

### Requirement: Integrated bitx comparison

`FOUNDATIONS.md` SHALL include a concise bitx entry in Existing approaches,
alongside the related package and workspace comparisons. It SHALL use the
established Good for, Core tradeoff, Maintenance, and Hydragen's goal fields and
explain a practical use case without requiring prior conversation.

#### Scenario: Developer evaluates reuse options

- **WHEN** a developer reads Existing approaches
- **THEN** they can find bitx and understand when its software-unit model is useful
- **AND** the entry explains its tradeoff against Hydragen's intended model using
  the same structure as the surrounding comparisons

### Requirement: Balanced reuse-model distinction

The comparison SHALL distinguish bitx's software units, APIs, versions, and
dependencies from Hydragen's intended inherited content and explicit additions,
modifications, and deletions. It SHALL acknowledge relevant source-editing and
fork workflows rather than present Bit as immutable package consumption or a
one-shot template. It MUST NOT claim that components or packages cannot contain
configuration or arbitrary files.

#### Scenario: Developer considers sharing project configuration

- **WHEN** the comparison discusses configuration or coding-agent Markdown
- **THEN** it explains why placing and composing project content with explicit
  local contributions is different from merely packaging that content
- **AND** it does not infer that custom Bit integration is impossible or that
  recording a fork's origin establishes Hydragen's contribution contract

### Requirement: Source-backed capability boundaries

Material claims about bitx SHALL link to relevant primary sources checked during
implementation. The entry SHALL distinguish bitx, classic Bit, and Bit Cloud
where attribution affects the claim, and qualify maturity, language, or cloud
support when discussed. Hydragen rendering and contribution capture SHALL be
described as intended capabilities, not available prototype functionality.
The comparison MUST NOT settle unresolved Hydragen product mechanics or promise
an integration.

#### Scenario: Developer compares available functionality with product goals

- **WHEN** the entry describes API impact checking, cross-repository services, or
  Hydragen workspace editing
- **THEN** product attribution and relevant limitations are clear
- **AND** planned Hydragen behaviour is not presented as a demonstrated advantage
- **AND** factual claims have supporting primary-source links

### Requirement: Qualified coexistence

The comparison SHALL explain that bitx and Hydragen can be potentially
complementary with distinct responsibilities, while overlapping ownership of the
same implementation can create confusion. It SHALL identify workspace integration
as unverified, not claim out-of-the-box compatibility, and not imply their
dependency graphs or versions must match.

#### Scenario: Developer considers using both tools

- **WHEN** a developer reads the comparison to assess coexistence
- **THEN** they can understand an example split between shared libraries managed
  as packages or Bit units and shared project content supplied by Hydragen layers
- **AND** the entry identifies the need for clear ownership without restricting
  layers to non-code content or promising a supported integration

### Requirement: Dated maintenance evidence

The bitx entry SHALL record an actual observation date and primary-source evidence
for default-branch commit, GitHub release, and archival state, or explicitly state
which evidence could not be obtained. It SHALL keep these observations alongside
the comparison, distinguish release evidence from all publishing, and avoid
inferring abandonment from inactivity.

#### Scenario: Maintenance evidence is available

- **WHEN** the implementation checks the official bitx repository
- **THEN** the entry records the check date and source-backed observations
- **AND** it does not imply that pending maintenance-refresh automation is running

#### Scenario: A maintenance source is unavailable

- **WHEN** a required observation cannot be verified
- **THEN** the entry identifies the evidence gap instead of inventing a status

### Requirement: Focused and understandable documentation

The update SHALL preserve unrelated comparisons and Hydragen's guiding values.
It SHALL explain unfamiliar concepts locally, keep essential meaning in the entry,
and use links for supporting detail rather than an exhaustive feature catalogue.
Review SHALL check the revised text from a first-time reader's perspective.

#### Scenario: Documentation review

- **WHEN** the completed comparison is reviewed
- **THEN** a reader unfamiliar with either product can understand its practical
  distinction without reading prior discussion
- **AND** the change does not require a duplicate README comparison, new glossary
  terminology, runtime changes, or resolution of unrelated design questions
