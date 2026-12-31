## ADDED Requirements

### Requirement: Development changes need no historical compatibility bookkeeping

Before final 1.0.0, Hydragen SHALL allow intentional breaking changes without
historical preservation, migration, per-increment compatibility assessments, or
mandatory version bumps. Maintained guidance and normal CI SHALL NOT require the
retired JSON ledger, historical-release evaluator, or its baseline context.
Current correctness, filesystem safety, unrelated-data preservation, and runtime
`hydragen` declaration checks SHALL remain tested and enforced.

#### Scenario: A development implementation changes

- **WHEN** an implementation increment changes pre-1.0 formats or behaviour
- **THEN** no assessment record, historical baseline, or compatibility-only approval is required
- **AND** normal tests still establish intended current behaviour and safety

### Requirement: Older branches discard retired ledger work through review

The top-level `changes/` directory and historical-release evaluator SHALL remain
retired. Agent guidance SHALL direct authors to discard obsolete assessment files
and evaluator setup when merging or rebasing older branches. This transition
SHALL NOT introduce a permanent CI guard. `openspec/changes/` SHALL remain available
for proposals and design decisions.

#### Scenario: An older branch contains new assessment files

- **WHEN** the branch is brought up to date with the cleanup
- **THEN** authors remove the obsolete ledger additions and review the resulting diff
- **AND** no automatic prevention is claimed
- **AND** OpenSpec change records are not deleted as part of ledger cleanup

### Requirement: Stable safeguards are established before final 1.0.0

From final 1.0.0, stable patch/minor releases SHALL preserve supported public
contracts and deliberate incompatible changes SHALL require a reviewed major.
Appropriate compatibility tests and release safeguards SHALL be established before
publishing final 1.0.0. Their implementation SHALL remain deferred rather than
requiring the retired evaluator to exist during development.

#### Scenario: Preparing the first stable release

- **WHEN** final 1.0.0 is being prepared for publication
- **THEN** compatibility tests and release safeguards must be established and reviewed
- **AND** passing current development CI alone does not establish stable-release readiness
