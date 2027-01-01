## ADDED Requirements

### Requirement: Share local reporting and URL comparison

Refresh/check SHALL decode all five layer manifest formats through maintained
shared APIs, validate content/declaration syntax and ordered bounds with the
maintained schema, and use one shared interpretation of recognised README badge
URLs. They SHALL NOT add a second SemVer/format acceptance grammar or require
running-version eligibility solely to report the declaration.

Check SHALL compare the full decoded message with the validated declaration,
preserving case, build spelling, and accepted spaces. Equivalent URL encoding,
query ordering, or HTML escaping SHALL not alone cause mismatch. Images/links
in code, comments, or non-badge examples SHALL not satisfy the check. Missing or
multiple plausible targets SHALL fail without guessing.

#### Scenario: Pinned reporter reads a raised minimum

- **WHEN** a valid `>=1.5.0 <2.0.0` declaration excludes the pinned reporter
- **THEN** reporting can still compare or refresh the copied declaration
- **AND** it does not claim the reporter can operationally process the layer

#### Scenario: Stale copied declaration

- **WHEN** the stored-text URL decodes to a different requirement
- **THEN** checking exits nonzero with useful mismatch and refresh recovery
- **AND** refreshing can change only the recognised declaration URL spans

#### Scenario: Badge text appears only in an example

- **WHEN** the expected URL occurs only inside code or a comment
- **THEN** it does not satisfy the real linked-badge requirement
- **AND** checking fails without edits

### Requirement: Source consistency is not remote rendering validation

The check SHALL use local source data only. It SHALL NOT fetch Shields, GitHub
visibility, source URLs, images, or schemas; render Markdown to obtain an image;
mutate content; execute project tools; collect answers; or traverse dependencies.
Schema/declaration setup failures SHALL remain distinct from invalid content.

This checker SHALL apply to stored-text badges, not dynamic-source configuration,
cache freshness, actual rendering, test coverage, or operational compatibility.
Installation SHALL add no checker for public dynamic badges.

#### Scenario: Shields is unavailable

- **WHEN** a valid matching stored-text badge is checked without network access
- **THEN** checking succeeds from local source consistency
- **AND** it does not claim the remote image currently renders

#### Scenario: Public dynamic setup

- **WHEN** public dynamic delivery is selected
- **THEN** no copied-text consistency workflow is installed
- **AND** no required badge-check rule is implicitly configured

### Requirement: Pinned shared read-only workflow

Stored-text installation SHALL add a thin caller of a public reusable Hydragen
workflow at a full SHA corresponding to a version-tagged recipe release. The
recipe SHALL choose an exact published Hydragen Cargo version with `--locked`
and invoke `hydragen repo check badge`. It SHALL not install a renderer, copy
independent extraction implementations, use a downstream Hydragen source checkout,
or commit a binary into the layer.

Runtime installation MAY compile the published Cargo package. Toolchain,
configuration, executable paths, and dependency/cache inputs SHALL be controlled
by trusted workflow logic rather than PR files. Packaged-lockfile behaviour SHALL
be verified rather than overclaiming reproducibility from a flag alone.
Unavailable published distribution SHALL remain a shipping prerequisite, not
permission to publish or document a nonexistent interface.

#### Scenario: One authoritative check implementation

- **WHEN** the installed workflow runs
- **THEN** it uses the pinned published tool and shared content/URL checks
- **AND** the layer does not maintain copied parsing/rendering scripts

### Requirement: Reliable required-check trigger coverage

The caller SHALL check pull requests without file-path filters, default-branch
pushes, manual invocation, and merge-group events. The relevant validation SHALL
not be skipped while returning success. Default-branch changes SHALL not silently
leave coverage attached to a stale literal branch. Triggering/check identity SHALL
be compatible with optional required-check enforcement.

Caller/reusable job names SHALL be explicit, stable, and distinctive; their
combined actual check context SHALL be maintained as a contract for enforcement.
Installing triggers SHALL not itself enable queues or change repository settings.

#### Scenario: Unrelated-file PR with a required check

- **WHEN** a PR changes no badge-related file
- **THEN** the required workflow still produces its check
- **AND** a workflow-level path filter does not leave it Pending

#### Scenario: Merge queue is already used

- **WHEN** GitHub requests merge-group checks
- **THEN** the badge checker can report its result on that proposed merged state
- **AND** workflow installation did not enable the queue itself

### Requirement: Least-privilege PR execution without correction

The checker SHALL use ordinary `pull_request`, explicit read-only contents
permission, no inherited secrets, no persisted checkout credentials, and no
untrusted repository actions/scripts. Source documents/configuration SHALL be
bounded data, not executable instructions. Existing fork approvals, allowlists,
and organisation restrictions SHALL be respected.

There SHALL be no bot writer, Git commit, push, permission escalation, or
automatic README repair. A declaration-changing PR SHALL include the locally
refreshed README before this check passes. Direct pushes are detected, not fixed;
blocking merges/updates additionally requires the separately configured rule.

#### Scenario: Declaration and README are changed together

- **WHEN** a PR's proposed merged state contains a matching declaration and badge
- **THEN** the check passes without corrective commits or temporary post-merge drift

#### Scenario: Fork contribution has stale badge text

- **WHEN** an allowed fork PR changes the declaration but not its stored-text badge
- **THEN** read-only checking fails with local refresh guidance
- **AND** no privileged write credentials or repository scripts are used

### Requirement: Deliberate workflow version maintenance

The installed caller pin SHALL remain unchanged on ordinary repeats.
Documentation SHALL explain a reviewed manual update of that reference; the
shared recipe controls its exact CLI version. This change SHALL NOT add
Dependabot configuration, latest-release checks, interactive upgrade offers,
moving-reference updates, or an upgrade command.

#### Scenario: New recipe release exists

- **WHEN** a repository still pins its earlier recognised recipe
- **THEN** reinstalling preserves that pin unless the author edits it deliberately
- **AND** the CLI does not claim automatic freshness or silently upgrade it
