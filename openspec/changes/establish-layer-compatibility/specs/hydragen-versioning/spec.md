## ADDED Requirements

### Requirement: Development versions have no historical compatibility obligation

Hydragen versions with precedence below 1.0.0 MUST be treated as development,
including 1.0.0 prereleases. Policy MUST explicitly permit intentional breaking
changes without retaining previous development interpretations, migration
machinery, or historical preservation tests solely for those versions. Correctness,
safety, compatibility declaration enforcement, and tests of the enforcement
machinery MUST still apply during development.

#### Scenario: Intentional development break

- **WHEN** a 0.x increment changes the layer format or supported behaviour intentionally
- **THEN** developers record the impact without implementing old development semantics
- **AND** current tests and runtime declaration enforcement still apply

### Requirement: Stable versions communicate changes to supported contracts

From final 1.0.0, patch releases MUST preserve supported public contracts while
fixing behaviour, minor releases MUST preserve them while allowing additions,
and breaking supported changes MUST require a deliberate major release.
Supported contracts MUST include documented layer interpretation, persisted data,
implemented questions/contributions/rendering, and documented CLI automation as
they become available. The policy MUST distinguish these from private internals,
unimplemented goals, and incidental cosmetic output.

A major increment MUST NOT require gratuitous breakage or imply indefinite
support for old majors. Calling a change a bug fix MUST NOT excuse breaking a
documented contract.

#### Scenario: Additive stable capability

- **WHEN** a new optional capability preserves existing supported layer behaviour
- **THEN** a minor release can introduce it without requiring existing layers to change

#### Scenario: Existing interpretation changes

- **WHEN** a supported layer's existing data would be rejected or interpreted incompatibly
- **THEN** the assessment identifies a breaking change and a stable patch/minor release is refused
- **AND** choosing a major remains an explicit reviewed decision

### Requirement: Developers and agents assess compatibility before completion

Maintained policy and agent guidance MUST require each implementation increment
to identify affected contracts, prior/new consumer experience, impact, and evidence.
OpenSpec guidance MUST require that assessment in relevant designs. Agents MUST
surface uncertainty and MUST NOT silently weaken historical expectations, narrow
layer declarations, or choose a major to make a failing check pass.

Executable assessment records MUST live outside OpenSpec, be schema-validated,
and contain identifier, impact, rationale, affected contracts, and evidence
references. Supported impacts MUST distinguish none, patch, minor, major, and
development. Evidence references MUST NOT be executed as arbitrary commands.
Normal CI MUST require a new assessment for changed implementation, maintained
schemas, check machinery, or support policy relative to a trusted base. A reasoned
none classification MUST remain possible; a path scan MUST NOT be described as
proof of semantic compatibility.

#### Scenario: Behaviour-changing PR

- **WHEN** a change affects implementation or maintained contract machinery
- **THEN** CI requires a well-formed assessment record and developers review its rationale and evidence
- **AND** executable checks do not read OpenSpec designs or tasks

#### Scenario: An agent discovers an unexplained regression

- **WHEN** a protected behavioural expectation fails
- **THEN** guidance requires the agent to surface the conflict
- **AND** deleting the expectation or unilaterally raising the major is not an accepted resolution

### Requirement: Stable compatibility machinery exists and is tested during development

This increment MUST implement a bounded stable-contract harness and maintained
corpus/index outside `openspec/`. Candidate cases MUST be executable against the
candidate build and may evolve before stable commitment. Ordinary CI MUST test
synthetic stable histories and failure paths now, without waiting for a real
stable release and without freezing pre-1.0 behaviour.

Cases MUST protect representative semantic contracts, not require every historical
binary or identical terminal decoration. The corpus MUST grow when stable
capabilities are introduced.

#### Scenario: Development CI exercises future enforcement

- **WHEN** CI runs while the real package version is 0.x
- **THEN** it tests synthetic 1.0 readiness, same-major preservation, feature additions, major changes, and missing/malformed evidence
- **AND** it requires no actual old development compatibility baseline

#### Scenario: The harness itself is broken

- **WHEN** synthetic stable enforcement fails or silently skips a required case
- **THEN** normal CI fails even though the current package is a development version

### Requirement: Stable preservation activates by version and fails closed

There MUST be no manual activation flag to remember at 1.0.0. Final 1.0.0 MUST
require a reviewed, nonempty candidate corpus and establish the first stable
baseline without pretending a previous stable release exists. Later same-major
stable candidates MUST preserve applicable accumulated stable contracts, including
features introduced after the first stable release.

Historical expectations MUST come from separately supplied trusted baseline
context identified by immutable commit, not merely the candidate's editable
snapshot. Missing, malformed, empty, or contradictory required evidence MUST
fail. Evaluators MUST NOT silently substitute main/latest, fetch a baseline, or
change historical layer declarations to make tests pass. Historical test
corrections MUST require explicit reviewed evidence, not an ignore switch.

Trusted historical bytes MUST be read from committed objects at the independently
supplied immutable commit, not from dirty checkout files or candidate helpers.
The trusted PR comparison base and previous-stable baseline MUST be separate
contexts. A same-major proposed next baseline MUST retain established cases and
their semantic expectations; removal MUST fail even if current execution still
passes the separately loaded old cases.

Major transitions MUST require a reviewed impact assessment and nonempty candidate
baseline without automatically preserving old-major cases that exclude the
candidate. Applicable broader support claims MUST retain their relevant contracts.

#### Scenario: First stable readiness

- **WHEN** final 1.0.0 is evaluated with no previous stable release
- **THEN** a nonempty reviewed candidate corpus is required and becomes the proposed initial baseline
- **AND** absent or empty corpus data fails rather than reporting no tests needed

#### Scenario: Candidate changes old expectations

- **WHEN** a 1.x candidate edits a stable case's expected result to accommodate a regression
- **THEN** evaluation still runs the independently supplied established expectation
- **AND** the candidate edit alone cannot turn the result into a pass

#### Scenario: A later minor feature is lost

- **WHEN** 1.7.0 is evaluated after a supported capability introduced in 1.4.0
- **THEN** the relevant accumulated 1.4.0 cases are included, not only 1.0.0 cases

#### Scenario: Required historical evidence is unavailable

- **WHEN** a stable preservation check cannot establish its required trusted baseline
- **THEN** it fails with actionable evidence context instead of reverting to development mode

#### Scenario: Intermediate baseline deletion cannot remove future protection

- **WHEN** a first stable baseline establishes a case and a next same-major candidate deletes it without yet regressing behaviour
- **THEN** the candidate fails baseline retention checks
- **AND** a later candidate cannot inherit a reduced baseline that silently omits the case

#### Scenario: Historical working tree differs from its commit

- **WHEN** baseline checkout files are edited while its HEAD still identifies the supplied commit
- **THEN** the evaluator uses committed bytes rather than those edited files
- **AND** candidate-side code is not substituted for the historical evidence source

### Requirement: Release readiness aggregates impact and binds candidate identity

An offline repository check entry point MUST distinguish ordinary PR validation
from release readiness. It MUST use the candidate's package/executable identity,
structured assessments, and applicable contract evidence. PR checks MUST NOT
require a package version bump on every commit.

Stable release readiness MUST aggregate changes since the previous stable
release and reject an increment weaker than their strongest impact. It MUST
reject development-only classifications for stable-target behaviour changes and
must not use a prerelease label to skip assessment for an intended final stable
target. Initial stable readiness MUST be explicit rather than inventing a 0.x
preservation baseline.

Aggregation MUST retain stronger impacts in committed since-stable history even
when later unreleased records are removed or downgraded. Permitted PR edits MUST
NOT count as new assessments or silently erase this release requirement. An
explicit reviewed correction decision MUST NOT be replaced by an ignore switch.

Assessing a prerelease's intended final target MUST NOT override runtime matching
or count as full readiness. Full final-release readiness MUST run contract tests
against a binary built with the final target version, matching candidate package
identity, without rewriting frozen requirements or injecting a runtime override.

#### Scenario: Several changes accumulate

- **WHEN** minor and patch changes are prepared for a stable release
- **THEN** a patch-only release target fails even if the last change was a patch

#### Scenario: Breaking change is hidden behind a prerelease

- **WHEN** a candidate prerelease targets a final stable patch/minor that would break a supported contract
- **THEN** readiness evaluates the final target against the previous stable release and refuses it

#### Scenario: Earlier unreleased impact is removed or downgraded

- **WHEN** a committed minor assessment is later deleted or changed to patch and a new patch assessment is added
- **THEN** stable release readiness still requires at least a minor increment
- **AND** current remaining files alone do not erase committed impact history

#### Scenario: Candidate identities disagree

- **WHEN** the supplied executable version and candidate package version disagree
- **THEN** readiness fails instead of checking one candidate and reporting another as ready

#### Scenario: Prerelease assessment is not final readiness

- **WHEN** a 1.1.0-rc.1 binary is assessed for an intended final 1.1.0 release
- **THEN** impact planning can evaluate the target but cannot report full final readiness
- **AND** the final-version candidate artifact must pass actual contract execution without bypassing release-only requirements

### Requirement: Future publishing integration is explicit but remains separate work

Maintained versioning documentation and the shared design-question list MUST
record a pending release-workflow acceptance criterion: required checks, a
restricted publishing path, independently trusted baseline context, agreement
between checked source/tag/artifact, and refusal before publication on failure.
This increment MUST supply and test the evaluator interface but MUST NOT implement
tagging, baseline distribution, publishing, or a release workflow.

Documentation MUST distinguish an available local/CI check from an unavoidable
publication barrier, and MUST NOT claim that a script alone authenticates the
external context supplied by a release operator.

#### Scenario: Release workflow is planned later

- **WHEN** a developer or agent picks up release automation
- **THEN** the maintained policy and pending planning item explicitly require integration and bypass-prevention review
- **AND** completing this change does not mark that future integration implemented
