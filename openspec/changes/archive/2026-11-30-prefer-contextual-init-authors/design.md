## Context

Before this change, guided init collected directly declared project authors,
developer identities, and optional GitHub organisations. Its fixed order put all
membership names last and made membership alone ineligible for initial selection.
It did not use repository remotes. Author contacts were already associated with
specific source records and frozen with names before selection; this change
preserves those associations.

The user wants the first suggestion to reflect the current project rather than
whichever account happens to run init. They approved preserving explicit project
attribution first, using repository context next, and general identities after
that. They also require a recorded rationale and consistency in similar cases.
The [research record](research.md) distinguishes primary-source conventions from
the limited observations supporting this choice; it does not claim an industry-wide
majority for either individual or organisation attribution.

This change follows `extend-init-author-details` and `simplify-author-choice-labels`.
Its modified requirements retain their composed contact and presentation behaviour.
These predecessors must be synchronized before this delta; do not apply this older
snapshot over later changes without reconciling them. Implementation is complete;
the [verification record](verification.md) documents validation and its limits.
Specification synchronization and archiving remain separate actions.

## Goals / Non-Goals

**Goals:**

- Make useful defaults follow explicit attribution, corroborated repository
  context, and general identity, in that order.
- Prefer a known organisation connected to the current repository without hiding
  other authors or claiming ownership proves authorship.
- Reuse existing evidence and bounded preparation; preserve automation, privacy,
  contacts, stable presentation, and safe creation.
- Document the reusable principle and the limits of the evidence, so later changes
  can follow it deliberately rather than invent new heuristics.

**Non-Goals:**

- Redefining author as publisher, maintainer, copyright owner, or repository owner.
- Looking up repository ownership remotely, discovering additional organisations,
  selecting another account/host, adding providers or new user-facing controls.
- Ranking by commit history, popularity, number of matching sources, email domains,
  company text, spelling, or an unmeasured probability score.
- Removing existing choices, reordering contact alternatives, changing Name's
  directory default, or making flag-only execution discover metadata.
- Changing layer manifest validity, representation, or existing file contents.

## Decisions

### Prefer explicit attribution before inferred context

Use four Author tiers:

1. Direct author declarations in the init directory's supported project files.
   Preserve the existing file and declaration order, for individuals and teams alike.
2. The group containing a known GitHub organisation corroborated by the configured
   repository remote, if there is one.
3. Developer identities in their existing environment/Git/profile/account order.
4. Other GitHub organisation memberships in their existing name/login order.

Keep exact-name grouping. A group with evidence in several tiers appears once in
its strongest tier; within each tier retain the established stable order. Initially
select the first group in tiers 1–3. With membership-only evidence, continue to
start on `Enter another author`. A remote-corroborated organisation is no longer
membership-only, so it becomes eligible for that initial selection. This is an
explicit change to the old default, not an accidental effect of sorting.

The distinction is confidence in relevance, not a claim of verified authorship.
An existing author declaration is direct project attribution; an organisation's
remote association is a useful inference; the operator's global identity is a
general fallback. Explicit flags and accepted prompt answers remain authoritative.

For example, suppose `origin` points to `https://github.com/example-team/shared-tools.git`,
the existing GitHub lookup includes the organisation `Example Team`, and the
developer's Git identity is `Alex`. If `package.json` explicitly names `Sam` as
author, Sam remains the first suggestion. Without a declared author, Example Team
is initially selected ahead of Alex because its repository association is specific
to this project. Both remain available, alongside custom entry and Skip. Membership
in an unrelated organisation alone does not justify initially selecting it. None
of these choices transfers Alex's email to Example Team or uses the repository
URL as the author's website.

**Alternatives:** Always choose the organisation would override established
individual attribution in projects such as ESLint or Express. Always choose the
operator ignores organisational context. Filtering down to the organisation would
make valid individual, fork, and other-team attribution harder. A weighted score
would add unexplained trade-offs without evidence for its weights. Reject all four.

### Corroborate an existing organisation using a local origin remote

Only consider an init directory confirmed to be the root of a Git working tree,
including a supported linked worktree. Non-repository directories must not acquire
repository context from global configuration. Read effective `origin` fetch URLs
through Git's local read-only facilities, respecting its configuration/includes
without interpreting configuration as a shell program.

Recognize conventional GitHub HTTPS and SSH forms, including SCP-style
`git@host:owner/repository.git`, and compare their host and owner login against
already accepted GitHub organisation records. Match GitHub host/login identity
case-insensitively without changing accepted display names, contacts, or stored
metadata. Treat an optional terminal `.git` suffix as repository syntax. Require
one unambiguous repository identity after equivalent URL forms are grouped; do
not choose among different repositories, even if they have the same owner.

Require the host to match the already selected GitHub host: a non-empty `GH_HOST`,
otherwise `github.com`, using the account already selected by `gh` there. Do not
select a host or account from a remote. Explicit authorities must match without inventing SSH
alias, host, or port mappings. Reject unsafe/ambiguous components, credentials in
HTTPS URLs, query/fragment suffixes, path traversal and encoded separators. Local
paths, custom transports, unresolved SSH aliases, unsupported URL forms and
ambiguous results provide no ranking evidence. Never log or display raw remote
URLs, remote-embedded usernames or credentials, or configuration paths.

Use `origin` only in this increment; ignore push-only URLs and other remote names.
In a personal fork, an organisation's `upstream` does not outrank the personal
`origin`. If `origin` is absent or unusable, retain the baseline ordering instead
of guessing which remote describes the layer.

An owner path alone is not proof of an organisation. Only a host/login match to an
organisation record already obtained through the existing discovery confirms the
account type for ranking. It contributes no new candidate or alias. No membership
match means no promotion, including an organisation whose membership is invisible
or which the operator does not belong to. Keep custom entry available. This is a
deliberately bounded first increment, not a claim that such repositories lack an
organisation owner. Configured remote context also does not certify that the
remote repository exists or is currently owned by that account.

**Alternatives:** Arbitrarily choose the first remote, or prefer `upstream`, would
make forks and multi-remote setups surprising. Fetching repository/owner details
could cover non-members, but adds API dependencies, permission failure modes and
latency. Defer that extension until a concrete need warrants it; do not bundle an
optional ownership query into membership discovery.

### Keep ranking evidence separate from names and contacts

Represent the corroboration as typed repository-context evidence identifying the
matched host/login, rather than modifying names or parsing English source hints.
Derive the ranking after ordinary grouping, retaining all original source records
and the established ordering of detailed provenance and contact alternatives.
Do not manufacture another contact-bearing organisation record to change its tier.

The affected Author row adds the compact source family `GitHub remote` (with the
existing `on <host>` convention for Enterprise hosts) after its existing families.
Retain the actual organisation evidence too. The detailed internal hint identifies
the `origin` association without including its URL or repository path. The summary
describes the configured source, not verified authorship or ownership. Keep all
row text stable while navigating, native scrolling, plain/colour-disabled output,
custom/Skip actions and quiet completed answers.

The ranking marker supplies no email or URL. Contact selectors continue to use
only the selected group's actual field evidence, in their existing order, without
adding a `GitHub remote` contact source or repurposing the repository URL as an
author website. Selecting or omitting an email does not filter URL choices.
Custom author input never regains suggestions through name matching. Source and
ranking evidence never enter the layer manifest.

**Alternative:** Reorder raw discovery records or reuse a contact field for context
would change unrelated contact priorities or invent provenance. Reject it.

### Preserve preparation and automation boundaries

Start once after existing guided preflight, schema readiness and valid Name
default checks. Do not delay Name for optional remote preparation. Keep project
and developer-identity discovery useful even if remote interpretation fails.
Any additional local Git work uses the remaining shared 500 ms Git execution
budget, never a new allowance, and must not run ahead of the identity lookup at
its expense. Preserve bounded capture, disconnected stdin and owned-child cleanup.
No fetch, `ls-remote`, SSH connection, credential-helper lookup for transport,
Git mutation, or extra GitHub request is allowed for ranking.

Collect any context within the existing 15-second preparation lifetime and at most
1,500 ms extra Author wait. Freeze names, contacts and context together before the
selector; late evidence never moves a visible row or resets a default. Failed or
expired optional context is silent and preserves all baseline suggestions. Contact
steps start no work. Flag-only, help/version/parser failures and failed target
preflight do not inspect repository context for author discovery.

**Alternative:** Add a dedicated context wait would trade predictable startup for
an optional convenience, contrary to the foundations' responsiveness principle.

### Apply the principle consistently without spreading weak evidence

Add the agreed product principle and the user's repository-organisation example
to the foundations. Developer guidance must require future suggestion changes to
state the field's meaning, direct versus inferred evidence, ordering/defaults,
fallback and permission boundaries, and why a departure is justified. Preserve
the relative tiers without assuming every field has identical sources.

This does not promote an organisation's contacts into a selected person's contact
pool, override explicit answers, replace the directory-derived Name default, or
turn repository ownership into authorship. Document a specific exception in its
own design rather than silently changing the principle. Keep research and
implementation details in OpenSpec, not in the product foundations or README.

## Risks / Trade-offs

- Configured remote may be stale, transferred or copied → Label it as remote
  context, retain explicit attribution first, and require user selection.
- Public project examples are not representative of private companies → Record
  the sample and its limits; justify the hierarchy by relevance, not a majority claim.
- Membership lookup may omit the owner or finish late → Preserve the baseline,
  do not infer absence, and keep custom entry without new requests/waits.
- Git/remote metadata may be hostile, malformed or ambiguous → Use bounded Git
  reads and strict transport interpretation; never execute or display remote text.
- Extra optional Git work may consume scarce time → Share the existing budget,
  retain identity priority and account fallback, and test timing/cleanup.
- Later changes might accidentally reorder contacts alongside authors → Keep
  separate typed ranking evidence and test selected contact order and provenance.

## Migration Plan

Implement after the existing author/contact and stable-presentation changes.
Update README and current behaviour guidance with implementation, not beforehand.
Run source/model, route, captured-output and actual-terminal regressions, including
the existing email-permission fix. At a separately authorised synchronization,
compose `simplify-author-choice-labels`, then `extend-init-author-details`, then
this delta. Applying the name-only presentation snapshot after the contact
extension could otherwise lose the contact presentation requirements. The
maintained specification already contains the earlier presentation rename; reconcile
that existing rename instead of duplicating it. Leave historical artifacts unchanged.

No file migration is needed. Rolling back removes only the context boost and its
display marker; all metadata and explicit input remain compatible. The foundations
retain the general principle even if this particular implementation needs correction.

## Open Questions

No unresolved product choice blocks this increment. Discovery of non-member owner
organisations, alternative primary remotes, configurable author policies and other
hosting providers remain deferred rather than implied by this design.
