## ADDED Requirements

### Requirement: Testing includes native Windows compiler and runtime checks

The Testing workflow SHALL add a bounded, independently visible Windows job on
GitHub-hosted `windows-latest`, alongside the existing stable and minimum-Rust
Linux jobs. It SHALL use the existing Testing events without path filtering and
the same immutable event head checkout, with persisted credentials disabled.
It SHALL build and run ordinary Rust tests with `--locked` using stable Rust and
the exact minimum version obtained from the validated Cargo declaration.
Existing Windows process/job regressions SHALL run natively, not be replaced by
cross-compilation or Linux results. Native command failures SHALL propagate to
job failure even if subsequent commands would succeed.

Existing Linux job ids, names and independence SHALL be preserved. The Windows
job SHALL have read-only repository-content access, a finite job timeout, and no
coverage-service, OIDC, upload, publication or repository-write permission.
It SHALL NOT change the Linux-only coverage measurement scope or make coverage
jobs depend on Windows. Workflow regression tests and developer guidance SHALL
describe this additional result.

Documentation SHALL distinguish automated Windows runtime checks from manual
interactive-console mode-restoration checks. A passing hosted job SHALL NOT be
claimed as proof of real-console completion, timeout, Escape or Ctrl-C restoration.
Implementation of the workflow SHALL NOT itself imply an authorised push or CI run.

#### Scenario: A pull request changes process handling

- **WHEN** Testing runs for a PR, including a fork
- **THEN** the Windows job checks its immutable head with locked stable and declared-minimum builds/tests
- **AND** it uses no stored checkout credentials or upload privileges

#### Scenario: A Windows native command fails

- **WHEN** a build or test returns a nonzero exit status in the Windows job
- **THEN** that step and job fail rather than mask the error with later native commands
- **AND** independent Linux tests and coverage retain their own results

#### Scenario: The minimum supported compiler changes

- **WHEN** an authorised change updates the validated Cargo minimum
- **THEN** Windows checks use that same declared compiler without an independently maintained version

#### Scenario: Windows CI succeeds without an interactive console

- **WHEN** automated native process checks pass on the hosted runner
- **THEN** the result establishes those automated checks only
- **AND** documentation leaves real interactive-console restoration verification separate
