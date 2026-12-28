## Why

Hydragen needs to reach developers who can benefit from sharing project files
across repositories. Record a researched plan for suitable open-source and
developer-tool directories, curated lists, and launch communities, aiming to earn
awareness, useful feedback, adoption, and genuine GitHub stars without promoting
unfinished goals as released capabilities.

The primary audience is people repeatedly setting up and maintaining related
projects: template authors and consumers, maintainers of multiple repositories,
and developer-experience/platform teams. Implementation language and open-source
status are discovery attributes, not the main reason to adopt Hydragen.

## What Changes

- Gate this work on a publicly released final Hydragen v1.0.0 or later; a
  prerelease, planned milestone, or version bump alone does not qualify.
- Lead with the problems in the foundations: repeated setup, unwanted template
  content, separately maintained copies, hard-to-share improvements, and unclear
  boundaries between shared content and project-specific changes.
- Prioritise relevant Copier, Cookiecutter/cruft, shared-configuration, and
  multi-repository developer-experience audiences. Map each audience's problem to
  a demonstrated release capability, a useful example/comparison, and a permitted
  outreach route; [audience research](audience-research.md) supplies evidence and
  conditional community routes.
- Expand beyond TrustOpenSourceAlternative to all suitable channels identified by
  a bounded, evidence-backed review. Keep a dated candidate register with
  audience fit, submission route, prerequisites, cost, uncertainties, and a
  submit/defer/skip decision for each.
- Cover general open-source catalogues explicitly: LibHunt, Free Software
  Directory, OSS Directory, and FOSS Atlas, with Open Hub, freshcode, and FossHub
  assessed conditionally.
- Supplement problem-led outreach with developer-specific discovery through
  Terminal Trove and Console, with DevHunt's free directory as another listing
  candidate. Assess Show HN and
  Product Hunt as distinct launch activities, and alternatives directories as
  one category rather than the centre of the plan.
- Evaluate proprietary-alternative directories, broader launch sites, community
  posts, and curated lists only where their actual requirements and audience fit
  are satisfied. [Research findings](research.md) record recommendations and
  exclusions rather than promising acceptance or exhaustive internet coverage.
- Describe released capabilities and limitations accurately without inventing a
  paid product that Hydragen replaces.
- Prepare one reusable factual submission pack, adapt it to each channel, and
  respect community rules, human-authorship requirements, and maintainer accounts.
- Prepare fair, reproducible comparisons and problem-focused guides that explain
  when existing approaches remain appropriate. Do not promise Copier/Cookiecutter
  compatibility, automatic migration, conflict-free updates, or integrations
  unless actually implemented and verified.
- Before broad promotion, check visitor readiness and invite a few willing
  problem-matched developers to try the example without coaching. Use feedback to
  improve onboarding, not to manufacture endorsements or demand testimonials.
- Launch in small waves with review points, not everywhere at once. Use
  `tasks.md` as the concise execution sheet and keep research as supporting detail.
- Default to free routes. Paid review, launch, advertising, required backlinks,
  repository mirroring, and package publishing require separate explicit approval.
- Review any approved listing before considering an optional README badge;
  listing everywhere does not mean adding every provider's badge.
- Record submission outcomes and a lightweight post-launch review of available
  repository traffic, stars, feedback, and adoption signals without promising
  attribution, placement, or star growth.
- Assign listing upkeep and allow low-value channels or obsolete badges to be
  retired rather than become permanent obligations.
- Preserve a manual follow-up checklist; add no automatic submission, release
  blocker, scheduled task, or README badge now.

## Capabilities

### New Capabilities

- `open-source-directory-listing`: Release-gated selection, submission, and
  follow-up across suitable directories, curated lists, and launch communities,
  including problem-led audience targeting and review of optional README badges.

### Modified Capabilities

None at proposal time. If a seal is selected after approval, reconcile the
then-current `readme-badges` specification and local checks in a reviewed
follow-up before changing the README.

## Impact

This increment adds or updates planning and research documents only. Later work
involves maintainer-approved external listings and posts, submission assets, and
potentially `README.md` plus its badge specification and checks. No CLI behaviour,
layer manifest format, dependency, licence, support policy, or release workflow
changes are proposed. Publishing to crates.io, adding distribution packages,
mirroring releases, and implementing the protected publishing workflow are
separate work, not shortcuts to directory eligibility.

**Deferred:** Do not execute outreach, repository metadata, submission, or badge
tasks before the release gate. Keep PR #29 in draft until the follow-up tasks
are resolved and this change is archived.
