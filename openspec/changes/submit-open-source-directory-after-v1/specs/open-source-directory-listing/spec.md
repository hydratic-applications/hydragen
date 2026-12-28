## ADDED Requirements

### Requirement: Visitor readiness and voluntary trials precede broad promotion

After the final-release gate, maintainers SHALL review the repository-to-example
journey for a clear problem, intended audience, suitable alternatives, safe
installation/trial, actual platform limits, file-change/adoption requirements,
licensing, and support routes. Licensing guidance SHALL explain that using
Hydragen does not, by itself, require independently authored projects or layers
to use the GPL.

Maintainers SHALL invite a few willing problem-matched developers through
permitted routes to try the documented workflow without coaching before broad
promotion. They SHALL record comprehension, completion, trade-offs, adoption
barriers, and fixes. Trials SHALL NOT require endorsements or permit disclosure
of identifiable feedback without permission. If volunteers are unavailable,
maintainers SHALL record the evidence gap and an explicit defer/proceed decision
instead of treating recruitment as an indefinite gate.

#### Scenario: Trial users encounter confusing onboarding

- **WHEN** voluntary trials identify material confusion or inability to complete
  the documented workflow
- **THEN** maintainers correct the example/onboarding or narrow unsupported claims
  before broad promotion
- **AND** no endorsement is required from participants

#### Scenario: Volunteers cannot be recruited through permitted invitations

- **WHEN** a bounded trial invitation effort does not produce willing participants
- **THEN** the outcome, evidence gap, and cautious proceed or defer decision are recorded
- **AND** no unsolicited recruitment or fabricated validation is substituted

### Requirement: Outreach proceeds in reviewable waves with maintainable records

Maintainers SHALL use a concise execution sheet linking to supporting research.
Selected action records SHALL identify audience/problem, exact route, permission
basis, content, owner, timing/status, cost/approval, and follow-up/stop condition.
A small first wave SHALL have support capacity and a review point; feedback and
material onboarding issues SHALL be reviewed before broader waves are approved.

Each retained listing/badge SHALL have an upkeep owner and review trigger.
Maintainers SHALL prefer canonical maintained documentation links where permitted
and correct inaccurate listings or stale badges. They SHALL allow a channel to
be retired when upkeep outweighs useful engagement, using supported withdrawal
routes or stopping active promotion rather than automatically deleting independent
third-party entries.

#### Scenario: First-wave attention exposes an onboarding problem

- **WHEN** the first-wave review finds material confusion or insufficient support capacity
- **THEN** expansion is paused for correction, narrowed, or explicitly deferred
- **AND** listing all researched candidates simultaneously is not required

#### Scenario: A retained listing becomes inaccurate or burdensome

- **WHEN** a release changes linked instructions or a channel's upkeep outweighs its value
- **THEN** its owner records a correction, retention, or retirement decision
- **AND** any README badge change follows normal review

### Requirement: Outreach prioritises the reuse problem over implementation language

Maintainers SHALL prioritise audiences with repeated project setup and ongoing
cross-repository maintenance needs over generic implementation-language affinity.
The audience plan SHALL cover template authors/consumers and multi-repository
maintainers, with platform/developer-experience audiences assessed where relevant.
Each selected audience SHALL have a documented problem, existing approach,
evidence or labelled hypothesis, demonstrated released capability, useful example
or comparison, and permitted outreach route. Rust-specific discovery SHALL remain
supplementary rather than the sole basis for audience selection.

#### Scenario: An audience shares Hydragen's implementation language but not its problem

- **WHEN** a candidate is relevant only because the project is written in Rust
- **THEN** that affinity alone does not prioritise it over a channel serving
  evidenced template-maintenance or cross-repository reuse needs
- **AND** relevant Rust engineering content can still be considered separately

#### Scenario: A template-maintainer audience has a relevant maintenance problem

- **WHEN** evidence identifies template composition, shared-file evolution, or
  preserving project-specific differences as a maintenance concern
- **THEN** the plan maps that concern to a verified released workflow and a
  permitted community or publication route
- **AND** unsupported benefits are deferred rather than promoted as implemented

### Requirement: Comparisons demonstrate the lifecycle and represent existing tools fairly

Problem-led material SHALL explain initial reuse and subsequent maintenance
through a reproducible example where supported by the qualifying release.
Comparisons SHALL identify tool versions, assumptions, actual capabilities,
manual work, limits, and when existing approaches remain appropriate. They SHALL
acknowledge Copier's update and multi-template support and cruft's
Cookiecutter-based update support. Historical discussions SHALL NOT establish
current defects, universal dissatisfaction, or unverified superiority.

Material SHALL NOT imply template compatibility, automatic migration,
conflict-free updates, fleet-wide rollout, or integrations without corresponding
implemented and verified support. New product work SHALL remain separate.

#### Scenario: A comparison targets Copier or Cookiecutter/cruft users

- **WHEN** a maintainer prepares a workflow comparison for those audiences
- **THEN** both approaches are assessed on the same task using documented
  versions and assumptions, including later updates and local differences
- **AND** unsupported claims of drop-in replacement, migration, or superiority
  are omitted

### Requirement: Adjacent-tool communities are not unsolicited promotion targets

Maintainers SHALL first publish useful problem-focused material independently
and use owned or explicitly open submission channels before pursuing adjacent-tool
community exposure. Where local rules do not explicitly permit the intended
contribution, maintainers SHALL obtain moderator or organiser permission before
posting. A request SHALL identify the topic and affiliation and ask about fit
and placement without delivering an unsolicited full promotional pitch.
Silence SHALL NOT count as approval, and refusals SHALL be respected.

Before posting in adjacent-tool communities, maintainers SHALL verify current
rules and an appropriate discussion, showcase, or organiser-approved route.
Contributions SHALL disclose affiliation and offer context useful without the
product link. Research threads SHALL NOT be treated as authorisation to revive
old issues, advertise in support queues, scrape participants or stargazers, send
unsolicited promotional messages, or mislabel Hydragen as another tool's template.
If no permitted route exists, maintainers SHALL record a skip or deferral and use
independent problem-focused material or another approved channel instead.
Responses to tool-specific support questions SHALL primarily address the tool's
supported solution rather than redirect the question into a Hydragen pitch.

#### Scenario: An old Copier discussion closely matches the problem

- **WHEN** research finds a historical template-composition support discussion
- **THEN** it is retained as evidence, not automatically selected for a promotional reply
- **AND** any community contribution uses a current permitted route and applicable
  authorship rules, with moderator agreement where needed

#### Scenario: Community permission is unclear or declined

- **WHEN** rules do not clearly permit the proposed contribution and a moderator
  has not approved it, has not replied, or has declined
- **THEN** no promotional contribution is posted in that community
- **AND** independent publication and other approved channels remain available

### Requirement: Directory work waits for a final release

Maintainers SHALL defer all planned directory submissions, curated-list
contributions, newsletter pitches, launch/community posts, related repository
metadata updates, and README badges until Hydragen has a publicly released final
v1.0.0 or later. They SHALL record the qualifying version and release URL before
proceeding. Research and planning SHALL remain permitted before that gate.
This gate SHALL NOT introduce automatic submission or a release blocker.

#### Scenario: Only a development or prerelease version exists

- **WHEN** no qualifying public final release exists, including when v1.0.0 is
  only planned, declared in source, or available as a prerelease
- **THEN** outreach, metadata, submission, and badge work remain deferred with
  their tasks unchecked
- **AND** no directory approval is required to release Hydragen

#### Scenario: A qualifying release has been published

- **WHEN** a maintainer records a public final v1.0.0 or later release and its URL
- **THEN** the maintainer can begin the suitability review
- **AND** submission is not performed automatically

### Requirement: Submission describes released capabilities

Before submitting to any channel, maintainers SHALL recheck its current terms,
assessment criteria, and suitability, confirm public repository access, and
record their decision. A submission SHALL describe released capabilities,
limitations, licensing, actual platform support, and installation accurately.
It SHALL NOT invent a paid replacement, require a perfect rubric score, change
repository visibility, or imply that intended AI/agent interfaces are implemented.

#### Scenario: Directory remains suitable

- **WHEN** the release gate is satisfied and the current directory review supports
  submission of the publicly accessible repository
- **THEN** a maintainer submits it with evidence-backed released-product details
- **AND** records the submission date and available reference

#### Scenario: Terms or public access are unsuitable

- **WHEN** current terms, editorial fit, or public repository access prevent a
  suitable submission
- **THEN** the maintainer records a dated reason for deferral
- **AND** does not change visibility or submit misleading information to proceed

### Requirement: An approved listing precedes any optional seal

Maintainers SHALL consider a README badge only after reviewing an approved,
published listing or evidenced award for the correct repository and accurate
claims. Listing approval SHALL NOT require adding a badge for every provider.
A selected seal SHALL use verified public HTTPS image and listing URLs, descriptive
alternative text, and readable wrapping. It SHALL NOT imply security
certification, correctness, comprehensive testing, or production readiness.
The README badge specification and relevant local checks SHALL be reconciled in
a reviewed follow-up before embedding the seal. Badge access SHALL NOT become a
requirement for ordinary builds, tests, or CLI use.

#### Scenario: Submission is pending or listing is inaccurate

- **WHEN** approval is pending or the published listing contains inaccurate claims
- **THEN** no seal is added
- **AND** inaccuracies are raised for correction before reconsidering it

#### Scenario: An accurate listing is published

- **WHEN** an accurate approved listing is available
- **THEN** the maintainer records whether the seal adds enough reader value
- **AND** either records a reason to omit it or prepares the reviewed README,
   specification, and check updates using verified URLs and bounded claims

### Requirement: Channel selection is evidence-backed and finite

Maintainers SHALL maintain a dated register covering the researched directories,
curated lists, newsletters, launch sites, and communities, plus credible new
candidates identified during the post-release refresh. The register SHALL
explicitly cover general open-source catalogues and new-launch opportunities,
not only proprietary-alternative directories. Each candidate SHALL have
an audience-fit assessment, source/route, prerequisites, cost or uncertainty,
owner, and submit/defer/skip decision with a reason. Existing entries SHALL be
checked before creating new ones. “All appropriate” SHALL mean reviewing this
portfolio and pursuing eligible selected channels, not submitting indiscriminately
or claiming exhaustive coverage of the internet.

#### Scenario: A researched channel meets current requirements

- **WHEN** a refreshed candidate has relevant users and satisfied prerequisites
- **THEN** its submission decision and current primary-source evidence are recorded
- **AND** any existing Hydragen entry is updated or claimed through the supported
  process rather than duplicated

#### Scenario: A channel requires an unsupported claim or unmet threshold

- **WHEN** a candidate requires a proprietary replacement, adoption threshold,
  website, or other prerequisite that Hydragen cannot honestly satisfy
- **THEN** the maintainer records deferral or exclusion and the reason
- **AND** does not fabricate claims, stars, history, or eligibility

### Requirement: Outreach respects permissions and community rules

External actions SHALL use maintainer-approved destinations, public payloads,
account use, and timing. Free routes SHALL be the default; spending, required
backlinks/badges, mirrors, and package-distribution obligations SHALL require
separate explicit approval. Maintainers SHALL honour local self-promotion and
human-authorship rules, disclose affiliation, and avoid prohibited AI-generated
content, automated posting, mass messaging, fake accounts, bought engagement,
coordinated voting, and star exchanges. Publishing/distribution changes SHALL
remain separately reviewed work rather than implicit listing tasks.

#### Scenario: Free listing and paid launch are different products

- **WHEN** a channel offers a free directory entry and a paid launch or fast-track
- **THEN** approving the free listing does not authorise the paid offering
- **AND** unapproved paid or backlink conditions lead to deferral or a separate decision

#### Scenario: A contribution requires human authorship

- **WHEN** a selected community or curated list prohibits generated submissions
- **THEN** the maintainer writes and submits the actual contribution in accordance
  with those rules
- **AND** generated planning material is not repurposed as prohibited public copy

### Requirement: Outcomes and genuine awareness are reviewed without guarantees

Maintainers SHALL record each submission's date, destination or available
reference, owner, status, and review date, and record available baseline and
roughly 7-day/30-day observations of stars, aggregate traffic, and useful
feedback/adoption signals. Missing data and causal-attribution limits SHALL be
explicit. Measurement SHALL NOT require invasive tracking, new analytics
permissions, guaranteed acceptance, or a star quota.

Pending editorial decisions, later eligibility, badge decisions, and observations
outside this increment SHALL receive an owner and follow-up date or trigger
before archival. A pending submission with that follow-up SHALL NOT indefinitely
block closure. PR #29 SHALL remain draft until tasks are resolved and this
OpenSpec change is archived.

#### Scenario: A listing remains in an external review queue

- **WHEN** an approved submission is still pending at close-out
- **THEN** its status, owner, and follow-up date are recorded
- **AND** that external queue alone does not prevent archival

#### Scenario: Stars change after several channels launch

- **WHEN** available metrics show a change after outreach across multiple channels
- **THEN** the maintainer records observed changes and available referrers without
  claiming that one listing caused the change
- **AND** unavailable analytics or lack of star growth does not fail the increment
