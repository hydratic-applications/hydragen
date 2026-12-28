## ADDED Requirements

### Requirement: Compatibility machinery is exercised before stable activation

The normal test workflow MUST run the compatibility harness, declaration/matching
tests, and versioning evaluator helper tests during development as well as stable
development. Missing test discovery, malformed corpus metadata, and broken
synthetic enforcement MUST fail rather than skip. Work MUST remain bounded and
independent of coverage-service credentials, publishing permissions, or an
implemented release workflow.

Real development candidates MUST NOT be required to preserve old development
contracts. Synthetic inputs MUST exercise the exact 1.0.0 activation boundary,
first-stable readiness, same-major accumulated contracts, prerelease matching,
major transitions, version impact, identity mismatch, and missing/tampered
baseline evidence.

#### Scenario: Current package is still 0.x

- **WHEN** normal CI runs before any stable release exists
- **THEN** synthetic stable/failure tests and current candidate cases run
- **AND** the absence of real development-history preservation does not skip those tests

#### Scenario: Synthetic stable enforcement regresses

- **WHEN** a simulated 1.0.1 candidate is allowed to skip a required baseline or hide a failing contract
- **THEN** the helper suite fails the normal test workflow

### Requirement: CI distinguishes assessment checks from final release readiness

PR checks MUST validate new assessment records for relevant changes against a
trusted PR base without requiring a version bump per PR. Stable preservation
checks MUST obtain applicable historical expectations from independently trusted
context rather than candidate edits. Missing required stable context MUST fail
with an explicit setup/evidence diagnostic. Required assets and executable
records MUST live outside OpenSpec.

CI documentation MUST distinguish these checks from future release-mode
aggregation and protected publication. Existing stable/MSRV tests, normal test
failure semantics, pinned checkout safeguards, and least-privilege execution MUST
remain. CI MUST NOT introduce a publishing path in this increment.

#### Scenario: Implementation changes without an assessment

- **WHEN** a PR changes implementation, maintained schemas, compatibility/check machinery, or support policy without a new valid assessment
- **THEN** the assessment check fails with the missing evidence identified
- **AND** a package-version bump alone does not satisfy it

#### Scenario: Stable expectations are changed in the candidate

- **WHEN** candidate code and its copied old expectations are edited together
- **THEN** independently supplied baseline cases remain authoritative for preservation checks
- **AND** the candidate cannot replace them merely by changing its checkout

#### Scenario: Publishing is still unimplemented

- **WHEN** all current CI checks pass
- **THEN** the result reports test/assessment success without claiming publication was gated
- **AND** the future release-workflow integration remains explicitly pending

### Requirement: Author-selection tests establish their discovery preconditions

Tests requiring specific author choices MUST establish the required discovery
records and repository evidence before asserting exact selection or presentation.
They MUST distinguish known-ready success cases from best-effort discovery and
deliberately timed-out or cancelled cases. Controlled source and clock interfaces
MUST remain test-only, with no production runtime switch or policy change.

Refactoring these tests MUST preserve an independently reviewed mapping of
existing assertions to coverage for ranking, source summaries, focus, navigation,
selected values, collector requests and interpretation, production dispatch,
persisted author values, timeout fallback, frozen choices and cleanup. Real
collector and CLI integration coverage MUST NOT be replaced solely by prepared
choice data. Missing required fixture evidence MUST fail rather than weaken
the expected result.

The repair MUST NOT introduce warm-ups, retry-until-green, ignored assertions,
larger production deadlines or broader accepted outcomes. Diagnostic
non-reproduction MUST NOT be reported as establishing the original failure cause.

#### Scenario: Terminal rendering requires a corroborated organisation

- **WHEN** a test checks contextual initial selection and long-list navigation
- **THEN** its controlled preparation establishes the required membership and matching repository evidence
- **AND** the test retains exact focus, source-label, navigation and selected-value expectations

#### Scenario: Optional discovery misses its deadline

- **WHEN** a controlled deadline test makes required corroboration arrive too late
- **THEN** it asserts the documented fallback and refusal of late changes
- **AND** it preserves the production deadline and cleanup policy
