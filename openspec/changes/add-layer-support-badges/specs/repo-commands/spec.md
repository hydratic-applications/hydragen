## ADDED Requirements

### Requirement: Task commands and required-child namespaces

The CLI SHALL expose:

- `hydragen repo install badge [--require-check]` for installation/reconciliation.
- `hydragen repo refresh badge` for existing stored-text URL refresh.
- `hydragen repo check badge` for read-only consistency checking.

`repo`, `repo install`, `repo refresh`, and `repo check` SHALL require a child,
select no default action, and return a nonzero usage error when invoked bare.
They SHALL NOT discover directories/layers, prepare schemas, probe credentials,
prompt, or write. Automatic help commands SHALL be disabled.

`-h`/`--help` at every level SHALL succeed before operational work. Help paths,
usage, nesting, errors, styling, and terminal separation SHALL come from the
shared command graph and presentation policy, not argv/English parsing.

#### Scenario: Bare namespace

- **WHEN** a developer runs any required-child namespace without a child
- **THEN** clap returns a missing-child usage error with available commands
- **AND** no operational work occurs

#### Scenario: Help outside a valid layer

- **WHEN** any namespace/leaf help runs outside Git or beside invalid layer content
- **THEN** help succeeds without reading that content or contacting GitHub

### Requirement: Installation targets an existing root layer

Explicit installation SHALL target the invocation's confirmed ordinary/linked
Git working-tree root with its own valid existing layer manifest. It SHALL use
shared discovery, priority, duplicate warnings, schema validation, and operational
running-version compatibility. It SHALL NOT search ancestors, silently redirect
nested invocations, initialise a layer, or rewrite/canonicalise that layer manifest.

Missing/unsafe/unsupported root/origin, invalid/ineligible layer content, unknown
visibility, required-tool failure, and unresolved preflight conflicts SHALL be
actionable nonzero errors rather than optional skips. The shared installer SHALL
not duplicate init's logic.

#### Scenario: Install after initially declining or adding origin

- **WHEN** an existing valid root layer now has eligible GitHub context
- **THEN** the explicit command installs through the shared init installer
- **AND** its layer manifest stays byte-identical

#### Scenario: Nested invocation or unsupported origin

- **WHEN** installation runs below the Git root or uses an unsupported origin
- **THEN** it gives root/provider recovery without redirection or provider guessing
- **AND** no badge file or layer manifest is written

### Requirement: Refresh is a narrow offline task

`repo refresh badge` SHALL be prompt-free and local, using the root layer's
shared discovery/content-reporting path without origin/visibility lookup or
running-version eligibility matching. It SHALL update only the declaration
portion of one recognised stored-text README badge URL, preserving chosen style,
other parameters/content, and layer manifest bytes.

An identical result SHALL avoid writes and report informational success.
Missing/ambiguous targets, invalid content, and unsafe/stale writes SHALL fail
without creating a badge, workflow, or remote rule. It SHALL NOT collect answers,
traverse dependencies, install infrastructure, or upgrade recipe pins.

#### Scenario: Refresh a stale requirement

- **WHEN** a recognised existing stored-text badge contains an older declaration
- **THEN** refresh updates only its permitted README URL spans
- **AND** it performs no network request or workflow/enforcement change

#### Scenario: Nothing to refresh

- **WHEN** the badge declaration is already current
- **THEN** refresh reports no changes without rewriting bytes

#### Scenario: Missing refresh target

- **WHEN** no unique recognised stored-text badge exists
- **THEN** refresh fails with install/manual recovery
- **AND** it does not guess, insert another badge, or invoke an interactive fallback

### Requirement: Check is a read-only offline task

`repo check badge` SHALL use shared local declaration and README interpretation
to assess one recognised stored-text badge. It SHALL return success only for a
valid matching declaration, or nonzero diagnostics for stale/missing/ambiguous/
invalid targets with appropriate local refresh/install recovery.

The command SHALL never prompt, format, repair, stage, write, contact Shields/
GitHub, inspect enforcement, or require the reporter to satisfy the declaration.
It SHALL not substitute HTTP/image rendering for local source consistency.

#### Scenario: Check a changed declaration

- **WHEN** the layer manifest and stored-text badge differ
- **THEN** checking fails and identifies the mismatch and local repair action
- **AND** no bytes or GitHub state change

#### Scenario: Reporter is excluded by a valid declaration

- **WHEN** the document can be decoded/validated but excludes the reporter version
- **THEN** refresh/check still assess declaration content
- **AND** operational init/add/installation gates remain unchanged

### Requirement: Scope enforcement authority to installation

`--require-check` SHALL be accepted only on `repo install badge` and SHALL authorise
the separately specified narrow remote phase after local setup. It SHALL NOT
mean force, waive local conflicts, grant authentication/permission changes, or
disable unrelated necessary questions.

Refresh/check SHALL reject this flag at argument parsing before operational work.
`--refresh-only` SHALL not be supported or aliased. There SHALL be no implicit
enforcement removal flag, generation action, or upgrade command in this change.
Public dynamic mode SHALL reject an explicit enforcement request actionably,
without silently changing modes to create a checker.

#### Scenario: Contradictory task and authority

- **WHEN** `repo refresh badge --require-check` or `repo check badge --require-check` runs
- **THEN** clap rejects the option before directory access, prompts, or API calls

#### Scenario: Retired mode is supplied

- **WHEN** a developer supplies `repo install badge --refresh-only`
- **THEN** it is a usage error and help exposes the separate refresh task
- **AND** no compatibility alias silently changes the task

#### Scenario: Explicit enforcement with a dynamic badge

- **WHEN** installation would select a public dynamic badge and receives `--require-check`
- **THEN** it explains that this mode has no copied-text checker to require
- **AND** it does not silently add a checker or mutate remote settings

### Requirement: Separate authority from interaction policy

Explicit installation invocation SHALL supply installation intent without
repeating init's optional badge offer. The existing policy SHALL govern questions:
global `--non-interactive`, CI, or a redirected standard stream disables them.
The global option SHALL work before or after nested command names.

Unambiguous installation and explicit enforcement MAY execute unattended.
An unresolved required local decision SHALL fail before managed writes; no piped
answers, terminal reopening, speculative consent, or silent mode expansion is
allowed. Eligible manual README editing remains the specified post-write
interactive exception. Refresh/check SHALL never prompt.

#### Scenario: Straightforward unattended install and enforcement

- **WHEN** the plan is unambiguous, interaction is disabled, and enforcement is explicit
- **THEN** permitted local discovery/setup and scoped remote enforcement can execute
- **AND** the command does not reinterpret noninteractive as no operation

#### Scenario: Required local choice without interaction

- **WHEN** the plan cannot safely proceed without manual input
- **THEN** it fails before managed writes and remote mutation
- **AND** explicit enforcement intent does not override the local safety issue

### Requirement: Preserve unrequested state and quiet repeats

Installation SHALL distinguish local setup from remote enforcement. A complete
plain repeat SHALL report an informational local no-op without routine
enforcement re-offer, inspection, mutation, or health claim. Omission of
`--require-check` SHALL NOT remove/disable a rule, checker, or existing recipe pin.
Initial eligible interactive setup MAY offer separate default-No enforcement.

An explicit enforcement request SHALL still inspect/ensure remote satisfaction
when local files are current. Exact satisfied state SHALL avoid duplicate rules.
Recognised partial setup MAY be completed, and a stale recognised declaration URL
MAY be refreshed; materially different modes/sources or edited workflows SHALL
not be silently migrated, merged, or upgraded.

#### Scenario: Later installation omits enforcement

- **WHEN** an earlier installation configured a required check and a later plain install runs
- **THEN** the later invocation leaves enforcement untouched
- **AND** no missing flag is interpreted as a request to turn it off

#### Scenario: Complete local setup still needs explicit remote work

- **WHEN** local files match and `--require-check` requests an unsatisfied rule
- **THEN** installation performs only the required authorised remote work
- **AND** local no-op does not suppress the request

### Requirement: Truthful ordered local and remote outcomes

Local setup SHALL complete before remote mutation. A local failure SHALL NOT
start enforcement. A requested remote failure SHALL exit nonzero while preserving
completed layer manifest/README/workflow work and reporting actual pending or
uncertain state. No automatic rollback or blind create retry SHALL be promised.

Successful non-guided commands SHALL use one compact stdout result; guided
decisions SHALL use one stderr completion. Errors SHALL use stderr/nonzero.
No-op, changed, README-unverified, remote-configured, execution-unverified, and
partial outcomes SHALL remain distinct and follow shared diagnostics/styling.

#### Scenario: Enforcement fails after local setup

- **WHEN** installation writes its local plan and the authorised rule request fails
- **THEN** it exits nonzero and names completed local work and missing enforcement
- **AND** it does not delete the files or pretend no change occurred

#### Scenario: Remote creation outcome is uncertain

- **WHEN** transport fails after creation may have reached GitHub
- **THEN** the result identifies uncertainty
- **AND** a retry inspects state before another creation attempt
