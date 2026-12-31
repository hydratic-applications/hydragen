## MODIFIED Requirements

### Requirement: Badges do not imply unsupported project guarantees

The README's project-status header SHALL include only prototype-status,
Rust-language, verified MSRV, deps.rs dependencies, live Codecov main-branch
coverage, GitHub repo, dynamic stars, dynamic sponsors, and established
`GPL-3.0-or-later` license badges. MSRV SHALL express the source-build support
baseline declared in main's `Cargo.toml`, not an exact compiler pin, a required
runtime installation, a CI pass result, or proof that every compiler and platform
is tested. Coverage SHALL remain a measured service result, not a fixed percentage
or guarantee of correctness, security, complete testing, or platform support.
The README SHALL NOT add badges claiming a CI pass result, published version, or
platform support. License SHALL agree with the project notice and Cargo metadata.
Badge rendering SHALL NOT introduce a network requirement for ordinary local
building, testing, or running Hydragen.

Examples in a separate downstream layer-badge setup section SHALL NOT be treated
as additions to the project-status header. They SHALL describe a layer author's
declared Hydragen support, not a new Hydragen project-status guarantee.

#### Scenario: Review badge claims

- **WHEN** a maintainer reviews the updated README
- **THEN** the MSRV badge reads main's Cargo declaration and build guidance
  distinguishes that scope from the local checkout's verified minimum
- **AND** coverage retains only the service-backed main-branch measurement
- **AND** the other badges retain their established meanings without new guarantees

#### Scenario: Use Hydragen without badge service access

- **WHEN** Shields.io, Codecov, or deps.rs is unavailable
- **THEN** ordinary builds, tests, and CLI use remain unaffected because those
  processes do not fetch badge images

#### Scenario: Read a downstream support badge example

- **WHEN** a reader views the layer-badge setup section
- **THEN** its previews are clearly downstream examples rather than project-status
  claims, and the existing header remains unchanged

## ADDED Requirements

### Requirement: Public and private layer-badge instructions

Hydragen's README SHALL include a concise `Show supported Hydragen versions`
section before Development, explaining the badge's meaning and giving separate
public and private repository instructions. It SHALL provide a preview,
copyable dynamic/stored-text Markdown, and actionable installation, refresh, and
checking entry points. Public YAML/YML/TOML/JSON SHALL be distinguished from
private/public-JSONC stored-text URLs.

It SHALL also explain the optional guided-init installation offer for GitHub.com
origins and that no Git repository, no origin, GitLab, Azure DevOps, other hosts,
or flag-only init execution skip that offer. It SHALL present
`hydragen repo install badge` as the supported later installation route for
existing layers, including after a declined offer or newly added origin, and
explain that explicit ineligibility is an error rather than a silent skip.
Manual instructions SHALL remain available; init SHALL NOT be presented as a
way to modify an already initialised layer.

The section SHALL explain that source accessibility, not README visibility or the
viewer's GitHub login, determines public Shields access. It SHALL identify style
selection and the native `for-the-badge` casing limitation, and link to a focused
guide for format examples, native social contrast, privacy, CI, permissions,
timing, and recovery. Stored-text guidance SHALL disclose that requirement/icon/
style parameters reach Shields without giving access to private source or
credentials. It SHALL NOT imply offline private images, local SVG generation,
automatic corrective commits, or a redesigned project-status header.

#### Scenario: A public layer author follows the README

- **WHEN** an author wants a public-source badge
- **THEN** the README shows how to configure its source and style and links to
  format-specific details
- **AND** it explains that the badge reports declared support with cache delay

#### Scenario: A private layer author follows the README

- **WHEN** an author wants a badge in a private layer repository
- **THEN** the README shows the stored-text Shields approach and points to local refresh/read-only CI
- **AND** it explains the permitted declaration disclosure and absence of private-source access

#### Scenario: An author wants the easiest GitHub setup

- **WHEN** they consult the README before eligible guided init
- **THEN** it explains the opt-in installation and public/private selection
- **AND** it describes joining existing badge groups, placing after a title, or
  creating a missing README
- **AND** it explains quiet copy/edit/check recovery when insertion is uncertain

#### Scenario: An author previously skipped installation

- **WHEN** an author now wants a badge in an existing layer with a GitHub origin
- **THEN** the README directs them to `hydragen repo install badge`
- **AND** it does not tell them to rerun init or manually reconstruct its setup

### Requirement: Focused badge and brand references

A focused badge guide SHALL document all five native styles, verified public
format routes, all-format stored-text extraction, privacy, source selection,
cache/error states, and casing/contrast limitations. It SHALL describe GitHub's
README-location precedence, title/group preservation, manual handoff and
best-effort retry, and non-blocking unverified outcomes.

The guide SHALL explain the three distinct tasks and install-only authority:
`repo install badge [--require-check]`, `repo refresh badge`, and `repo check badge`.
It SHALL not teach the retired `--refresh-only` or a generation command.
It SHALL explain scoped flag validity, no automatic remote removal by omission,
quiet complete repeats, preserved workflow pins, safe partial completion,
and separation of authority from interaction/force.

Stored-text CI guidance SHALL explain including declaration and README changes
in one PR, read-only checks without path-filter gaps, default-push/manual/
merge-group coverage, and no automatic correction. Public dynamic instructions
SHALL add no checker or required-check rule.

Enforcement guidance SHALL distinguish installing a local workflow from
configuring a required server-side check, state plan/administration/Actions
prerequisites, disclose direct-push and first-run risks, explain immediate
single-PR setup and the branch-creation exception, and never claim configuration
proves execution. Missing authority SHALL not be solved by embedded tokens or
automatic permission changes.

Manual workflow-pin updates and removal of a required rule before removing its
checker SHALL be documented. Dependabot configuration, latest-version checks,
upgrade offers/commands, and automatic pin updates SHALL not be included.

The brand guide SHALL record the exact icon/palette and Leyton Blackler's approved
narrow badge-display/redistribution permission, without mandatory attribution,
endorsement, unrelated branding rights, or software relicensing.
Examples SHALL use real maintained assets and available setup instructions when
shipped, not nonexistent services or unpublished recipe/tool references. Planning
research SHALL not be represented as completed implementation verification.

#### Scenario: Choose a presentation style

- **WHEN** an author consults the detailed guide
- **THEN** they can preview and select each native style without choosing among
  unrelated Hydragen colour variations
- **AND** they can identify a case-preserving style for a prerelease declaration

#### Scenario: Review badge reuse in a differently licensed project

- **WHEN** an author checks the brand-use guidance
- **THEN** it states the approved narrow permission for displaying/redistributing the badge and avoids
  suggesting that badge adoption changes the layer's licence or implies endorsement

#### Scenario: Change support in a stored-text layer

- **WHEN** an author changes the layer manifest's declaration
- **THEN** guidance shows local refresh and read-only checking before the PR is merged
- **AND** it does not promise a post-merge bot will fix the README

#### Scenario: Required-check setup before first execution

- **WHEN** a maintainer requests enforcement during initial setup
- **THEN** documentation explains the immediate optional API phase and one-PR flow
- **AND** it distinguishes a configured rule from a successfully executed check
