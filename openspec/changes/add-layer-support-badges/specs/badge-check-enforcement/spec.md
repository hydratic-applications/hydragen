## ADDED Requirements

### Requirement: Require separate explicit enforcement intent

Remote enforcement SHALL be optional and separate from local badge installation.
Eligible initial interactive stored-text setup SHALL offer a default-No
`Make this badge check required on GitHub?` decision explaining server-side
mutation, direct-push effects, and permission/plan requirements.
Install-only `--require-check` SHALL supply this intent explicitly, including
unattended use. No new init flag or implicit authority for refresh/check is allowed.

Badge consent alone or omission of the flag alone SHALL NOT authorise settings
mutation; separately accepted interactive enforcement remains explicit intent.
Enforcement SHALL NOT be offered for a public dynamic badge; an explicit request
in that mode SHALL error without silently adding another mode/checker.

#### Scenario: Badge is accepted but enforcement is not

- **WHEN** the author accepts local installation and declines enforcement
- **THEN** only local setup and permitted read-only discovery occur
- **AND** no GitHub rule or permission changes

#### Scenario: Request enforcement explicitly

- **WHEN** `repo install badge --require-check` has a valid unambiguous stored-text plan
- **THEN** it may ensure the narrow remote requirement after local setup
- **AND** the flag does not approve unrelated or destructive operations

### Requirement: Configure before the first run without a bootstrap PR

Successful previous execution SHALL NOT be an installer prerequisite.
The author SHALL be able to introduce caller workflow, layer manifest, and
matching README in one PR while opting into immediate required-check configuration.
The installer SHALL derive the expected context from maintained caller/reusable
job names and independently resolve GitHub Actions app identity, rather than
guessing a workflow display name, installation ID, or target-repository prior run.

It SHALL attempt the authorised API operation and handle actual rejection honestly.
It SHALL NOT claim universally guaranteed acceptance of an unobserved context,
require an unrequested two-PR workflow, weaken the check, or omit app binding as
a fallback. Repository/organisation approvals may still prevent first execution.

#### Scenario: First workflow is in the onboarding PR

- **WHEN** no previous badge run exists but a valid local setup and explicit intent do
- **THEN** the installer may configure the maintained expected context immediately
- **AND** it does not require a preliminary workflow merge or successful run

#### Scenario: GitHub refuses the expected new context

- **WHEN** the API does not accept required-check configuration
- **THEN** the command reports the actual refusal and retains completed local work
- **AND** it does not fabricate enforcement or substitute a weaker requirement

### Requirement: Use an additive default-branch ruleset

Enforcement SHALL create or reuse an exact satisfied applicable requirement for
the maintained badge-check context, bound to GitHub Actions' app ID, on the
default-branch role. It SHALL preserve existing branch protection and repository/
organisation rules rather than replacing or merging them.

The new rule SHALL add no bypass actors, extra reviews/PR requirements, merge
queues, force-push/deletion policy, or stricter up-to-date requirement. It SHALL
enable the narrow branch-creation exemption (`do_not_enforce_on_create`) so an
initial/default branch can be created before the check can run; later updates
remain subject to the requirement and all other existing rules.

Check names SHALL be distinctive and stable. App binding SHALL NOT be described
as uniquely identifying the intended workflow file or SHA: another GitHub Actions
workflow could produce that context. The platform limitation SHALL be documented.

#### Scenario: Existing protections are stricter

- **WHEN** another rule already imposes reviews or stricter conditions
- **THEN** the installer leaves those requirements unchanged
- **AND** it neither weakens them nor adds unrelated restrictions of its own

#### Scenario: Initial branch creation

- **WHEN** the new default branch is first created under the badge rule
- **THEN** this new check requirement permits creation without a prior result
- **AND** subsequent updates require the check without bypassing other policy

#### Scenario: Administrator directly pushes an unchecked update

- **WHEN** an update is subject to the required badge check
- **THEN** the installer has not added an admin bypass
- **AND** consent/recovery guidance explains potential direct-push constraints

### Requirement: Use existing authority without remote provisioning

The remote phase SHALL use existing host/repository-scoped authorised `gh`
access. Plan eligibility, Administration write authority, and necessary read
access SHALL be checked through actual evidence/errors; authentication alone
SHALL NOT imply these capabilities.

The installer SHALL NOT initiate login, request broader scopes, switch accounts,
create tokens/secrets, enable Actions, change visibility, or modify remote Git
configuration. It SHALL not use CI credentials to grant itself administration.
Unavailable authority or platform support SHALL fail actionably, not silently
skip an explicitly requested enforcement phase.

#### Scenario: Private repository plan or authority is insufficient

- **WHEN** GitHub refuses the rule for plan or permission reasons
- **THEN** explicit enforcement exits nonzero with accurate recovery
- **AND** the installed local files remain and no login/upgrade is initiated

### Requirement: Reconcile idempotently without assuming ownership

Before creation, enforcement SHALL inspect relevant applicable state and reuse
an exact satisfied requirement. A matching ruleset name alone SHALL NOT prove
ownership or justify overwriting its contents. Conflicting or ambiguous policy
SHALL not be blindly replaced. Repeated explicit requests SHALL not duplicate rules.

Plain installation without explicit enforcement intent SHALL not inspect, remove,
disable, reconfigure, or claim the health of remote enforcement. A complete plain
repeat SHALL not routinely re-offer enforcement. Existing local caller pins SHALL
remain independent from remote-rule state.

#### Scenario: Repeat an already-enforced installation

- **WHEN** explicit enforcement finds exact applicable satisfaction
- **THEN** it verifies/reuses it without a duplicate mutation
- **AND** local no-op and remote satisfied status are reported accurately

#### Scenario: Same ruleset name but different content

- **WHEN** a same-name rule does not match the requested safe requirement
- **THEN** the installer treats that as conflicting/ambiguous evidence
- **AND** it does not overwrite it based on the name

#### Scenario: Later installation omits the flag

- **WHEN** remote enforcement exists and a later invocation makes no enforcement request
- **THEN** it remains untouched and uninspected by that phase
- **AND** omission never means disable or proves enforcement healthy

### Requirement: Ordered execution and truthful remote outcomes

The installer SHALL complete local setup before remote mutation. A local failure
SHALL not start enforcement. A later remote failure SHALL return nonzero,
preserve completed/manual local work, and identify missing or uncertain
enforcement without claiming rollback.

After mutation, read back the rule and report configured/applicable state
separately from successful workflow execution. No prior-run claim SHALL be made
without evidence. If creation outcome is uncertain, reconcile by read-only
inspection before retrying; never repeat creation blindly or downgrade binding.
A reporting failure after confirmed mutation SHALL acknowledge the change.

#### Scenario: API response is lost

- **WHEN** creation may have succeeded before the connection fails
- **THEN** feedback reports uncertainty rather than assuming no mutation
- **AND** a retry inspects before another create operation

#### Scenario: Configured before first execution

- **WHEN** the rule is accepted/read back but no workflow has run
- **THEN** feedback says required-check configuration is established
- **AND** it explicitly leaves execution verification pending

#### Scenario: Remote failure after successful init

- **WHEN** the layer manifest and badge files exist and requested enforcement fails
- **THEN** the invocation exits nonzero with that partial state
- **AND** it does not delete files or advise rerunning init
