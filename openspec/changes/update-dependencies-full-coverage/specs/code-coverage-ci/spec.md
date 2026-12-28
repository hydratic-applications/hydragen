## MODIFIED Requirements

### Requirement: Actions assess total and changed-line coverage

Within stable-test and coverage reporting scope, Actions SHALL own three quality
policies: `Run tests on stable Rust`, `Check total coverage` and
`Check changed-line coverage`. This enumeration SHALL NOT exclude the independent
`Run tests on minimum supported Rust` compiler-compatibility check with its own
visible result. The two coverage jobs SHALL be sibling consumers whose only job
dependency is successful `Generate coverage report` production, not normal tests,
MSRV, one another or Codecov. Each SHALL independently revalidate the report
against expected event/run/repository/revision context and its verified measured
checkout. For positive measured integer line count `N` and integer covered count
`C` with `0 <= C <= N`, each applicable gate SHALL pass exactly when
`10 * C >= 9 * N`, enforcing an ongoing 90% minimum rather than permanent 100%.
Display rounding SHALL NOT affect policy. A zero total denominator SHALL be an
error. Neither coverage result SHALL compensate for or suppress the other.

Root Codecov configuration SHALL retain `main` and disable project and patch
statuses with `coverage.status.project: false` and `coverage.status.patch: false`.
Codecov SHALL serve report browsing and the main-specific README shield, not
percentage enforcement. Local gates SHALL NOT depend on Codecov processing,
account entitlement or a processed main coverage baseline.
`Generate coverage report` and `Upload main coverage to Codecov` SHALL be
pipeline-health jobs, not extra quality policies. Configuration SHALL NOT change
branch protection or required-check settings.

#### Scenario: Exactly 90% is covered

- **WHEN** validated applicable counts are 9 covered of 10 measured lines
- **THEN** that coverage gate passes the inclusive 90% minimum

#### Scenario: A below-target fraction rounds to 90%

- **WHEN** validated counts are 899,999 covered of 1,000,000 measured lines
- **THEN** that gate fails even if a formatted percentage displays 90%

#### Scenario: Changed-line assessment encounters an independent evidence failure

- **WHEN** total coverage has valid full-coverage evidence but the changed-line consumer cannot validate its immutable comparison
- **THEN** `Check total coverage` passes and `Check changed-line coverage` fails independently
- **AND** full total coverage does not conceal the comparison failure

#### Scenario: Changed-line coverage passes but overall coverage fails

- **WHEN** valid total counts are 89 of 100 and changed-line counts are 10 of 10
- **THEN** `Check total coverage` fails and `Check changed-line coverage` still runs and passes
- **AND** the valid report remains retained and eligible main uploading is unaffected

#### Scenario: Codecov cannot process reports

- **WHEN** Codecov is unavailable or no processed main baseline exists
- **THEN** valid local total and PR changed-line evidence still determines the Actions gates
- **AND** service failure does not create a replacement percentage or alter those results

#### Scenario: Minimum-compiler compatibility fails independently

- **WHEN** the minimum-Rust check fails but valid coverage evidence is produced
- **THEN** both coverage gates still determine their own results from that evidence
- **AND** the stable-test/coverage policies do not prevent a separate MSRV result

### Requirement: Coverage setup is reproducible without affecting ordinary use

README Development SHALL include the local LCOV command and link to a focused
reference explaining measurement scope, the three stable-test/coverage policies,
supporting report/upload jobs, exact inclusive 90% policy, N/A, immutable comparisons,
main-only OIDC, fork behaviour, report access and shield troubleshooting.
CI documentation SHALL identify the minimum-Rust check as an additional independent
compiler-compatibility check rather than describe the former three as the complete
CI set. The README, coverage reference, and CI-related entries in the going-public
checklist SHALL agree about this separation without changing existing status
names, upload rules, or required-check settings.
The existing actual token-free main-specific coverage shield URL and appearance
SHALL remain unchanged; no static coverage number or token SHALL replace
unavailable data. Documentation SHALL NOT promise that Codecov's processed display
exactly matches LLVM's local policy scope or that public visibility guarantees
service features.

Ordinary Rust builds, tests and offline CLI use SHALL NOT require coverage tools,
Python helper tests, `diff-cover`, Codecov, Shields.io or upload authentication.
The explicit helper test command SHALL be documented separately. Python policy
assets and tests SHALL live outside `openspec/`; source, build scripts and tests
SHALL NOT load or embed OpenSpec files. `diff-cover` SHALL be pinned to 10.6.0 in an
isolated CI environment and remain optional for developer coverage work. Its
explicit TOML configuration SHALL have parser support, including on Python 3.10,
where that support is supplied by the optional `toml` dependency extra.

#### Scenario: A developer generates coverage locally

- **WHEN** the documented optional tool installation and LCOV command are followed
- **THEN** a developer can generate the report without uploading or authenticating
- **AND** the reference explains the unchanged Linux/default line scope and exact inclusive 90% Actions policy

#### Scenario: A developer uses the ordinary workflow

- **WHEN** coverage tools or report services are unavailable
- **THEN** normal Rust build/test commands and CLI use gain no service dependency
- **AND** helper tests remain a separate explicit development/CI command

#### Scenario: Main report or anonymous shield access is unavailable

- **WHEN** a processed main report or token-free shield is not accessible
- **THEN** documentation identifies report access, processing and cache checks separately
- **AND** no fabricated percentage, billing change or visibility change conceals the limitation

#### Scenario: A developer checks CI compatibility and coverage results

- **WHEN** a developer reads the README, coverage reference, or CI checklist entries
- **THEN** stable tests, minimum-Rust tests, and both coverage gates have distinct meanings
- **AND** supporting report/upload jobs are not presented as extra quality policies

#### Scenario: External account setup is incomplete

- **WHEN** private repository access, entitlement, or live service verification is missing
- **THEN** the remaining prerequisite is reported explicitly
- **AND** implementation does not change visibility, billing, or branch protection to conceal it

### Requirement: Report production does not enforce coverage percentages

`Generate coverage report` SHALL produce, validate and retain evidence without
either percentage decision or upload privilege. Low coverage alone SHALL NOT fail
the producer or discard valid data. Instrumentation, test, report generation,
validation and artifact-retention failures SHALL remain failures. A producer
success SHALL mean valid retained report data, not passage of coverage policies
or successful Codecov uploading.

#### Scenario: A valid report is below a target

- **WHEN** production and retention succeed but total or applicable changed-line coverage is below 90%
- **THEN** `Generate coverage report` succeeds and both consumers can independently assess it
- **AND** the report remains inspectable regardless of either gate's result

#### Scenario: Evidence cannot be produced or retained

- **WHEN** generation, validation or artifact retention fails
- **THEN** the producer is unsuccessful and dependent assessments do not claim a pass
- **AND** independent normal tests still run

## ADDED Requirements

### Requirement: Coverage improvements and residuals are verified without narrowing measurement

Completion of this maintenance increment SHALL include a fresh Linux report with
positive covered and measured counts, using the existing stable
workspace/all-targets measurement and tracked-source inventory. Tests SHALL assert meaningful behaviour for recovered
paths. Existing inline-unit-test scope and instrumented child-process handling
SHALL remain included.

The user's revised acceptance on 2026-12-28 replaces the original exact-100%
criterion with meaningful reachable-path testing and an independently reviewed
residual inventory. Every remaining measured line SHALL be attributed to a
concrete behaviour or guard with its testing status and reason. Unreachable
invariants, platform-specific paths and test-failure-only diagnostics SHALL be
distinguished from reachable failures with explicit testing limitations. Difficulty
reproducing a failure SHALL NOT establish that it is unreachable.
Actual counts SHALL be reported without claiming 100% or selecting a new fixed
one-time threshold. Applicable ongoing gates SHALL retain the 90% minimum.

Implementation SHALL NOT improve reported coverage by introducing coverage-only alternate
production behaviour, new source/line exclusions, ignored tests, fabricated hits,
stale profiles, or removal of necessary defensive checks. Narrow internal failure
injection SHALL preserve normal behaviour and existing real-environment tests.
Coverage SHALL remain a Linux line metric, not a claim of branch, doctest,
third-party, Python, or all-platform coverage.

#### Scenario: A remaining gap involves an uncommon I/O failure

- **WHEN** normal test execution does not reliably reach a measured error path
- **THEN** a deterministic test exercises the real handling through a narrow failure boundary and asserts its consequences
- **AND** the error path is not excluded or replaced only during coverage

#### Scenario: Final coverage is verified

- **WHEN** the upgraded implementation is measured from fresh instrumentation
- **THEN** the record identifies source state, toolchain, commands and actual positive covered/measured counts
- **AND** every tracked production source remains represented in validated evidence
- **AND** an independently reviewed residual inventory explains remaining measured gaps without excluding them

#### Scenario: A measured guard is unreachable under its established invariant

- **WHEN** review demonstrates that a remaining line is excluded by an earlier check or represents an intentionally uncalled test callback
- **THEN** its invariant and source location are recorded in the residual inventory
- **AND** the guard remains measured and intact rather than being removed or deliberately violated to manufacture hits

#### Scenario: Later work meets the ongoing policy without full coverage

- **WHEN** a later change has valid total and applicable changed-line coverage at or above 90% but below 100%
- **THEN** both applicable coverage gates pass
- **AND** the one-time maintenance target does not impose permanent 100% enforcement
