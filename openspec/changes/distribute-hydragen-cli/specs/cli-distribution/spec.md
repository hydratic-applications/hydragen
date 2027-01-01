## ADDED Requirements

### Requirement: The published CLI installs independently of its checkout

The released Cargo package SHALL contain all assets needed by the CLI, including
the packaged lockfile, maintained schemas, artwork, and licence notices. The
approved exact version MUST install from crates.io in a clean environment using
the reusable recipe's toolchain and locked-install policy, without depending on
repository files or loading `openspec/` assets.

#### Scenario: Clean installation of the published version

- **WHEN** the approved exact published package is installed outside its checkout
- **THEN** the installed CLI reports that version and performs the offline badge
  checks against fixture data without missing assets or checkout dependencies

#### Scenario: Only local package verification has succeeded

- **WHEN** the archive installs locally but no registry installation has passed
- **THEN** published-distribution verification remains incomplete

### Requirement: A released reusable workflow uses trusted published tooling

The public version-tagged `.github/workflows/hydragen-badge-check.yml` SHALL install
an exact published Hydragen version before reading the caller's same-event-commit
files as data. It MUST retain read-only permissions, stable check names, isolated
trusted tool/configuration/cache inputs, no inherited secrets, no persisted
checkout credentials, no project-controlled setup, and no image fetching or
checker writes. Callers SHALL pin the recipe's full verified commit SHA.

#### Scenario: A caller uses the tagged recipe

- **WHEN** an authorised caller invokes the reusable workflow at its full SHA
- **THEN** the recorded public version tag resolves to that SHA and its recipe
- **AND** the recipe installs the recorded published tool rather than building
  executable tooling from the caller's checkout

### Requirement: Distribution works in a real hosted caller

Verification SHALL execute the published recipe in an explicitly authorised
repository. It MUST record exact package/recipe/caller identities and hosted run
URLs for matching, stale, missing, ambiguous, and unrelated-file PR cases. Local
simulations alone MUST NOT satisfy this requirement.

#### Scenario: Matching and unrelated changes pass

- **WHEN** declaration and badge agree, including in an unrelated-file PR
- **THEN** the pinned hosted check runs and succeeds without writing repository
  data or changing protections

#### Scenario: Invalid badge state fails

- **WHEN** a badge is stale, missing, or ambiguous
- **THEN** the pinned hosted check fails with the corresponding checker outcome

### Requirement: Publication is explicit and repeatable

Maintained documentation SHALL give the working exact-version installation
command and a concise procedure for one manually triggered GitHub Actions release
workflow, used for the first and subsequent releases. The workflow MUST NOT bump
versions or publish in response to pushes, pull requests, or tags.
Package/tag publication and test-repository writes MUST require explicit approval
of their exact targets and reviewed source identities before execution. Missing
approval or failed verification MUST leave the relevant delivery tasks incomplete.

The workflow SHALL bind preparation, publication, registry verification, and
tagging to one reviewed full source SHA on the trusted default branch. Successful
maintained testing and coverage workflow runs, including their required jobs,
MUST correspond to that exact main-branch source and repository. The input
version MUST agree with package metadata and the reusable recipe. Preparation
SHALL run without publication credentials and record the version, source, tag
target, and archive identity for approval. A separately approved publishing job
SHALL use a fixed, preconfigured environment with required reviewers, and MUST
stop when that protection cannot be confirmed. It MUST NOT create environments,
configure credentials, or weaken repository protections.

Registry credentials MUST be available only to the upload step. Repository write
permission MUST be limited to tagging after registry installation and checker
verification succeed. Existing package versions or tags MUST NOT be overwritten.
Uncertain upload results MUST be reported as potentially published rather than
as rolled back. Retry MUST establish that any existing release matches the
approved source and archive before continuing; uncertainty or conflicts block.
The workflow MUST NOT claim to implement the stable compatibility safeguards
required before final 1.0.0.

#### Scenario: The first release uses the maintained publisher

- **WHEN** the approved first version is released
- **THEN** the same workflow used for later releases validates and packages the
  source, waits for approval, publishes, verifies the registry install, and tags
- **AND** no separate manual bootstrap upload is required

#### Scenario: Approval protection is missing or unreadable

- **WHEN** the fixed release environment is absent, lacks required reviewers, or
  cannot be inspected
- **THEN** publication stops without creating or changing an environment

#### Scenario: A release is partially complete

- **WHEN** upload may have succeeded but verification or tagging fails
- **THEN** the workflow identifies the completed or uncertain external work
- **AND** retry does not blindly republish or move a tag

#### Scenario: External execution is not approved

- **WHEN** local preparation finishes without publication or hosted-test approval
- **THEN** implementation stops before those external operations and does not
  claim a published distribution

#### Scenario: Distribution is verified but activation has not been implemented

- **WHEN** published package and hosted workflow verification pass
- **THEN** the real release identities are available for subsequent badge
  activation work, while `production_distribution()` remains `None` in this change
