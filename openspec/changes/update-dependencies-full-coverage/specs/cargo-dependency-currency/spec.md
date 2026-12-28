## ADDED Requirements

### Requirement: Direct Cargo dependencies are current at refresh completion

Every direct normal, target-specific, and development Cargo dependency requirement SHALL accept the latest stable, non-yanked release available at this maintenance increment's dated final registry check. The committed
lockfile SHALL resolve those direct dependencies to those releases. Existing
intentional exact pins and feature/default-feature choices SHALL retain their
purpose rather than being removed simply to satisfy a currency report.
The verification record SHALL distinguish requirement bounds, resolved versions,
registry observations, and the default-branch deps.rs display.

Transitive dependencies SHALL be refreshed within the updated graph's constraints.
Upstream-constrained older versions and duplicates SHALL be identified with their
dependency paths rather than forced to incompatible releases. Registry or network
failure SHALL be reported as incomplete verification, not evidence of currency.

#### Scenario: An incompatible direct update is available

- **WHEN** the latest stable release lies outside a direct dependency requirement
- **THEN** the requirement and affected APIs are updated and the lockfile is refreshed
- **AND** a compatible-only lockfile update is not accepted as completion

#### Scenario: A transitive crate remains older

- **WHEN** an updated direct dependency still constrains an older transitive release
- **THEN** the verification record identifies that upstream constraint and dependency path
- **AND** no incompatible override or claim that every transitive crate is latest is made

#### Scenario: Default-branch reporting lags this change

- **WHEN** the branch passes registry and lockfile checks but deps.rs still reads an older main revision
- **THEN** completion evidence identifies the checked branch state and service limitation
- **AND** no badge URL or static badge value is substituted to conceal the difference

### Requirement: Dependency migration preserves supported behaviour

Dependency updates SHALL preserve established CLI, layer manifest, schema,
serialization, filesystem safety, cancellation, and process-cleanup contracts,
except for the explicitly approved rejection of former local/legacy YAML type
aliases in the layer-manifest delta. That exception SHALL NOT relax any other
format, scalar, validation, or safety contract.
Locked builds and tests SHALL pass on stable Rust and the declared minimum Rust
version. Windows-specific dependency changes SHALL receive compile and relevant
runtime verification on Windows, distinct from Linux line coverage. Changed
third-party license obligations SHALL be reviewed and notices updated as needed.

An incompatible compiler requirement SHALL block completion pending an explicit
maintainer decision; implementation SHALL NOT silently raise the compiler floor,
weaken safety or validation, or mislabel a retained older direct release as current.

#### Scenario: A new validator or serializer API is adopted

- **WHEN** dependency APIs require changes to schema compilation or format handling
- **THEN** acceptance, rejection, offline-reference, value-preservation, and diagnostic regressions pass under the agreed contracts, with only legacy YAML alias acceptance deliberately replaced by rejection/migration regressions
- **AND** no schema constraint is duplicated or relaxed to accommodate the migration

#### Scenario: Latest releases do not support the declared compiler

- **WHEN** a required latest release cannot build on the declared minimum Rust
- **THEN** implementation records the upstream requirement and requests a maintainer decision
- **AND** it does not claim all acceptance criteria have been met

#### Scenario: Windows process APIs change

- **WHEN** process-wrapper or Windows API dependency versions are upgraded
- **THEN** Windows compile and relevant terminal/process runtime checks verify the migrated paths
- **AND** a Linux coverage report alone is not treated as Windows verification
