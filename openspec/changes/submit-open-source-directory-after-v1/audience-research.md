# Problem-led audience and exposure research

Checked **2026-12-28**. This complements the [channel register](research.md).
It changes outreach priority, not product scope. All external execution still
waits for a public final v1.0.0-or-later release.

## Lead with the maintenance problem

The [foundations](../../../FOUNDATIONS.md) describe developers repeatedly setting
up related projects, removing unwanted template content, carrying improvements
between repositories, and distinguishing shared content from local differences.
These are adoption reasons. “Open source” and “written in Rust” describe the
project but do not establish that someone needs it.

Prioritise these audiences:

1. **Template authors and consumers:** People using Copier, Cookiecutter/cruft,
   or repository templates who need continued reuse, supported variation, and
   manageable changes as their projects evolve.
2. **Maintainers of several repositories:** Solo developers, small teams, and
   organisations repeating configuration, workflows, project files, or shared
   Markdown rules while preserving project-specific choices.
3. **Developer-experience and platform teams:** People providing shared
   foundations and maintaining them after initial project creation. This is an
   additional use case, not a requirement to operate a large internal platform.
4. **Adjacent configuration-as-code users:** People considering packages,
   configuration inheritance, projen, or file-update tools. Establish whether
   ordinary shared packages already solve their need before proposing layers.

Audience relevance is supported by the examples below; conversion, willingness
to adopt, and prevalence are hypotheses to test. A historical support question
does not establish a currently unsolved problem or dissatisfaction with a tool.

## Closest audience: Copier template authors and consumers

**Evidence:** Copier's [own introduction](https://copier.readthedocs.io/en/stable/)
explicitly identifies template creators who repeat code and consumers who want
to start or evolve projects. Its
[configuration documentation](https://copier.readthedocs.io/en/stable/configuring/#applying-multiple-templates-to-the-same-subproject)
supports applying multiple templates with separate answer files and updates.
It also supports shared settings, tasks, migrations, and other reuse strategies.
Do not portray Copier as a one-shot or single-template-only generator.

The historical [shared-file composition discussion](https://github.com/orgs/copier-org/discussions/1485)
describes splitting a growing base template and handling overlapping
`pyproject.toml` and pre-commit content. Replies include native approaches,
task-based changes, and patch experiments, as well as a maintainer explanation
of multi-template updates. This is a concrete problem signal, not proof that all
current approaches fail.

**Where / permitted route:** Copier's
[contributing guide](https://copier.readthedocs.io/en/stable/contributing/)
explicitly links its [discussions](https://github.com/orgs/copier-org/discussions).
Review current categories and obtain moderator agreement for a comparison or
related-tool demonstration if unclear. No general permission to advertise a
competing tool was verified. Do not post Hydragen announcements as bugs/features.

**How to earn exposure:** Publish an independent, fair worked comparison about
maintaining a shared base plus optional pieces across different projects. Explain
when Copier remains simpler or more suitable. If an appropriate community route
is approved, share what was learned, not “please star my replacement.”

**Authorship:** The current
[AI policy](https://github.com/copier-org/copier/blob/master/AI_POLICY.md)
requires human understanding and human-written communication; AI-generated
comments and autonomous contributions are prohibited. The maintainer must follow
that policy and write the actual community communication. This research is not
ready-to-post Copier discussion copy.

**Eligibility / cost / decision:** No outreach or sponsorship cost was verified;
no paid action is authorised. Prioritise the audience and independent comparison,
but defer community posting until the release demonstrates the relevant benefit
and a permitted route is confirmed.

## Cookiecutter/cruft and repository-template maintainers

**Evidence:** [Cookiecutter's official README](https://github.com/cookiecutter/cookiecutter)
describes template creators/consumers and links its Discord community and
Stack Overflow tag. It is not Python-project-only.
[cruft's documentation](https://cruft.github.io/cruft/) explicitly addresses
ongoing boilerplate maintenance, updates, drift checks, linking existing
Cookiecutter projects, and automated update PRs.

Two contextual examples show practical audience needs:

- [Astronomer's practitioner guide](https://www.astronomer.io/blog/standardizing-astro-projects-with-cookiecutter-and-cruft/),
  published 2024-01-23, explains standards across multiple team repositories,
  Cookiecutter/cruft updates, automated PRs, and limits such as local conflicts.
  This demonstrates a useful content format and real maintenance concerns; the
  publisher is not a verified open submission destination.
- [Pangeo/Project Pythia discussion](https://discourse.pangeo.io/t/propagating-changes-in-cookbook-templates/3506),
  from June 2023, discusses propagating cookbook-template changes, comparing
  cruft and template-sync approaches, conflicts, and migration cost. Treat this
  as historical evidence, not a present request for promotion or a finding about
  the projects' current state.

**Where / permitted route:** Cookiecutter's documented Discord is a candidate
subject to live rules and moderator permission; template-maintainer communities
and current relevant Python/platform discussions can be assessed individually.
cruft's docs link a community chat, but current availability/rules were not
verified. Do not assume its old link is a usable launch channel.

**How to earn exposure:** A practical guide on keeping existing repositories
aligned while allowing deliberate differences; show both a shared-source change
and the work required to adopt it. Use the current cruft workflow as a real
baseline, not a straw-man manual-copy comparison. Invite voluntary trials through
an allowed showcase or technical discussion, not issue comments or scraped DMs.

**Eligibility / cost / decision:** No listing fee or permission to promote was
verified. Prioritise the audience; defer each community post until rules, public
release fit, and useful example are established. Do not promise direct reuse of
Cookiecutter/Copier templates or migration tooling without tested support.

## Shared configuration and projen users

**Evidence:** [projen's README](https://github.com/projen/projen) explains maintaining
configuration and workflows across many repositories through reusable project
types. It explicitly distinguishes ongoing synthesis from one-off scaffolding
and directs users to **`#projen` in the [cdk.dev](https://cdk.dev/) Slack**.

**Where / permitted route:** The documented community is an adjacent audience,
not automatically an announcement venue. Review its local rules or ask an
organiser before proposing a workflow comparison. General developer publications
can also carry an independent article.

**How to earn exposure:** Compare authoring shared definitions and changing project
configuration through synthesis with editing ordinary workspace files and
recording local contributions, only where Hydragen implements the latter.
Include native config inheritance/shared packages as alternatives when they
already solve the problem. Do not claim projen is JavaScript-only or incapable
of reuse after setup.

**Eligibility / cost / decision:** Conditional on a concrete demonstrated
editing/maintenance difference and permitted route; fees/promotion permission
not verified. No new integration is part of this outreach plan.

## Platform and developer-experience communities

### CNCF platform engineering — a case study, not an advert

The [official user-group page](https://endusers.cncf.io/community/user-groups/platform-engineering/)
explicitly covers reusable templates, golden paths, CLI developer experience,
and ongoing platform practices. It links **`#platform-engineering` on CNCF Slack**
and suggests sharing a platform architecture or case study.

An appropriate contribution could demonstrate maintaining common project
foundations across distinct repositories while allowing justified differences.
Explain scope and limits: Hydragen is not a service catalogue, deployment system,
policy engine, or complete internal developer platform.

Participation route is documented, but channel-specific promotion rules, any
presenter selection process, and any fees were not verified. Use current
participation rules and organiser approval before outreach.

### PlatformEngineering.org — community and meetup routes need confirmation

The [community page](https://platformengineering.org/contribute) links Slack,
meetups, and events. These are potential practitioner audiences for a useful
day-two template-maintenance case study. Its page did not establish permission
to publish a guest article, post a tool promotion, or speak at an event.

An attempted `/slack-rules` URL returned 404. Do not infer channel rules or submit
to a guessed route. Confirm local rules, actual talk/pitch process, costs, and
maintainer availability; sponsored vendor exposure is a separate budget decision.

### Backstage — conditional on relevance beyond a generic CLI

[Software Templates](https://backstage.io/docs/features/software-templates/)
can load skeletons, substitute variables, and publish projects.
[Community routes](https://backstage.io/community) include Discord and monthly
sessions. The [session guide](https://github.com/backstage/community/tree/main/backstage-community-sessions)
invites topic/demo proposals through the upcoming session's agenda issue.

That explicit invitation is different from advertising in a support issue.
Only propose a relevant, organiser-approved post-scaffolding case study or a
real implemented integration. Do not claim a Backstage plugin, scaffolder action,
or catalogue integration exists merely because the audiences overlap.
No talk acceptance, fee, or general tool-promotion permission is assumed.

## Turn problem fit into useful material

After the release gate, prepare one small lifecycle example tied to actual
released capabilities. The foundations already supply the scenario:
five projects share a foundation, but only two need a particular capability.

Show what the audience needs to judge:

- Initial adoption without unrelated content to remove.
- A deliberate project-specific edit and how it is distinguished from shared content.
- A change to the shared source and the steps needed to adopt it in a consumer.
- Source/version visibility, review work, conflicts/limitations, and what is or
  is not committed.
- What existing approaches do well and when staying with them is the better choice.

Do not assume final v1 implements every step. If any step is not supported, label
the limitation and defer that benefit's campaign rather than build a product
feature under this promotion change. Record versions and commands when the
example is executed; no migration, interoperability, performance, or effort-saving
claim is established by this research.

Use that material in:

1. A canonical maintainer-owned guide or comparison, not a “Copier killer” page.
2. A tailored practical DEV article and Show HN story, respecting their different
   authorship rules and human-only requirements.
3. An explicitly permitted discussion, demonstration, or meetup/case-study pitch
   for an audience above, with affiliation disclosure and a relevant example.
4. Accurate catalogue relationships on LibHunt/AlternativeTo after eligibility
   checks; these may compare open-source tools and need no invented paid rival.

Potential reader questions include “how do I keep templates up to date?”,
“how do I share configuration across repositories?”, and “how do I combine
templates without losing local changes?”. These guide useful headings and
examples, not search-volume claims or guarantees of SEO results.

## Selection and outcome record

For each selected audience/route record a problem, existing workflow, evidence
or hypothesis, released capability, content/example, owner, permission check,
cost/approval, and submit/defer/skip decision. Include current activity and
moderation checks rather than relying on the age of linked discussions.

Read topic/template lists to understand reusable needs; do not scrape participants,
stargazers, or template owners for unsolicited outreach. Do not tag Hydragen as
`copier-template` or `cookiecutter` merely to intercept an existing tool's audience
if that would misrepresent what it is. Do not revive old support threads or imply
maintainer endorsement.

Measure useful voluntary response alongside the existing aggregate metrics:
reported attempts at the lifecycle example, recurring maintenance objections,
feedback on differences from existing tools, and contributions or adoption where
users choose to share them. Do not infer usage or switching intent from stars,
community membership, or the existence of a support question.

No community has been contacted, account joined, article published, or launch
scheduled. Existing foundations already cover these problems and balanced
comparisons; this research adds outreach decisions without changing that philosophy.
