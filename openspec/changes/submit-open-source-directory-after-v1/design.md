## Context

Hydragen is currently a prototype. Its foundations distinguish intended reuse
benefits from implemented capabilities; promotion must preserve that distinction.
The maintainer wants to wait until at least final v1, then consider all applicable
and appropriate places to raise awareness and earn genuine repository stars.

The original single-directory proposal is now a multi-channel plan. The change
ID and capability name remain unchanged to preserve links from draft PR #29.
[Research checked on 2026-12-28](research.md) separates durable directories,
editorially selected newsletters, curated lists, community posts, and time-bound
launches. These are not all marketplaces, and they need different approaches.

## Goals / Non-Goals

**Goals:**
- Reach relevant developers with an accurate, tryable released-product story.
- Assess the researched candidates and additional credible channels found during
  the post-release refresh; pursue those that remain applicable.
- Earn organic awareness, feedback, adoption, and stars, without treating stars
  as proof of quality or promising results.
- Preserve an actionable checklist, source evidence, and per-channel outcomes.

**Non-Goals:**
- Submit, post, change repository metadata or visibility, spend money, or add
  badges in this planning increment.
- Bulk-submit everywhere, automate posting, buy engagement, or exchange stars.
- Define v1's feature scope or block a release on marketing approval.
- Publish packages, create release mirrors, or bypass the protected publishing
  workflow pending elsewhere.
- Make every listing a permanent maintenance or README badge obligation.

## Decisions

### Use a published final release as the earliest trigger

Wait for a public final v1.0.0 or later release and record its URL and version.
A `1.0.0-rc.1` build, source version bump, or planned milestone does not qualify.
This gates all planned outreach, listings, launch posts, associated repository
metadata updates, and badges, even if a channel accepts earlier-stage projects.
Research and planning can happen now. The gate is not an automatic trigger or
submission deadline.

This respects the maintainer's timing decision without settling v1's feature
scope or the audience, registry, and agent-interface questions in
`openspec/design-questions.md`.

### Interpret “all appropriate” as a reviewed portfolio, not a submission quota

At execution time refresh the candidate register in `research.md`, search each
service for existing entries, and assign an owner and one decision per channel:
submit, defer, or skip, with a reason. Include newly identified credible channels
when they add a relevant audience; do not chase every generic directory.

Use audience relevance, released-product fit, ease of trying the tool, current
submission rules, cost, privacy, and ongoing maintenance burden. Unknown terms,
login walls, and blocked research are uncertainties, not assumed eligibility.
Recheck primary sources after release. Duplicate entries should be corrected or
claimed through the service's supported process rather than submitted again.

Start with Terminal Trove and Console for developer-tool fit. Review general
open-source catalogues explicitly: LibHunt, Free Software Directory, OSS Directory,
and FOSS Atlas, with Open Hub, freshcode, and FossHub subject to their recorded
constraints. Assess the free DevHunt listing and alternatives directories
independently. Plan Show HN separately when a maintainer can discuss a working demonstration.
These priorities are reasoned audience-fit judgements, not measured traffic or
star-conversion rankings.

General open-source catalogues do not require Hydragen to replace a proprietary
product. OpenAlternative and OpenSourceAlternative.to remain conditional: Hydragen's
comparison with open-source tools such as Copier is not evidence of replacing a
proprietary product. A broad Product Hunt launch is optional, not required merely
because it is available. Curated lists have their own evidence thresholds.

### Reuse factual assets but tailor the contribution

Prepare a submission pack tied to the qualifying release: canonical repository
and release URLs, exact licence, short and longer descriptions, intended users,
documented install commands, actual platform support, logo, terminal preview,
limitations, and a small reproducible example. Separate intended benefits from
demonstrated features; do not market optional AI support as an implemented agent
or MCP integration unless the release actually provides it.

Use fair comparisons drawn from the foundations and current evidence. Do not
claim to replace tools merely to complete a form. Reuse facts, not identical
promotional posts across communities. Check local self-promotion, AI assistance,
and attribution policies immediately before contributing.

For example, the researched HN guidelines prohibit generated and AI-edited posts
and automated posting. `awesome-cli-apps` rejects AI-generated PRs, and This Week
in Rust rejects LLM-written articles and no longer accepts tooling-update PRs.
Where human authorship is required, the maintainer writes and submits the actual
content; this plan is research, not publishable copy for those channels.

### Keep external actions manual and budget explicit

No account creation, new permissions, emails, posts, uploads, submissions,
payments, visibility changes, or mirrors occur as part of this proposal.
At execution time a maintainer approves destinations, public payloads, account
use, and timing before external action. Human-only routes remain human actions.

Use free submission paths by default. Record paid priority review, launch,
advertising, mandatory backlink/badge, or hosting conditions and obtain separate
explicit approval before accepting them. DevHunt's free listing is not its paid
weekly launch. A source-hosting import is not a harmless directory registration.
Do not approve new spending or distribution obligations by implication.

### Keep completion finite despite external queues

For each selected eligible channel, record the submission date, public destination
or available reference, owner, status, and a review date. For deferred or rejected
channels record why, and for actionable later work record a separately owned
follow-up and trigger. Do not repeatedly repost, evade rejection, or wait forever
for an editorial decision.

A recorded pending-review submission with an assigned follow-up counts as
resolved for this launch increment; approval and stars are not completion gates.
Badge review occurs for approved listings before close-out, or transfers
explicitly to a later follow-up if approval arrives later. This prevents the
expanded scope from making archival depend on indefinite external queues.
Keep PR #29 in draft until tasks are resolved and the change is archived.

### Treat badges as selective evidence, not the price of discovery

Approval does not mandate a badge. Verify the listing, actual issued public HTTPS
URLs, and claim accuracy before considering one. Ask whether it adds reader
value; do not put a badge in the README for each service. Do not invent a
“featured” award or imply security certification, correctness, comprehensive
testing, or production readiness from a listing or repository check.

If selected, reconcile the then-current `readme-badges` specification and local
checks in a reviewed follow-up before changing the README; current rules restrict
badge types, providers, count, and layout. Use descriptive alternative text, quiet
placement, and readable wrapping. Keep licence and capability explanations in
text and keep badge services outside ordinary builds, tests, and runtime.

### Measure useful attention without fabricating attribution

Record a pre-outreach star count and whatever aggregate traffic/referrer data
the maintainer can already access. Capture observations soon enough to retain
available traffic data, and compare at roughly 7 and 30 days after the first
launch or submission. Also record meaningful feedback, reported trials, issues,
and contributions where available.

Time comparisons and referrers are directional evidence, not proof that a
particular listing caused stars. Do not add invasive tracking, request private
visitor information, demand analytics permissions, or set star quotas for closure.
Avoid adding tracking parameters to canonical community links.

## Risks / Trade-offs

- Rules and pricing change → Refresh dated primary-source evidence after release.
- Generic directories consume time without reaching users → Prioritise relevance,
  record skips, and avoid guaranteed-traffic or SEO claims.
- A proprietary-alternative category distorts positioning → Skip unless a real
  released-product comparison supports it.
- Community spam or inauthentic engagement harms reputation → Tailor contributions,
  disclose affiliation, respect authorship restrictions, and do not buy or
  coordinate votes/stars or mass-message strangers.
- Launch attention exceeds support capacity → Stagger outreach and schedule
  interactive launches when a maintainer can answer questions.
- External queues prevent completion → Assign follow-ups and close this increment
  without requiring acceptance, specific reach, or a star count.

## Compatibility Impact

- **Affected public contracts:** None in this planning-only increment.
- **Old/new consumer experience:** CLI, persisted data, installation, licence,
  support policy, and current README remain unchanged. Future discovery can
  improve through reviewed external listings, posts, and optional badges.
- **Impact:** `none`; planning documents do not require an executable assessment
  when support policy is unchanged.
- **Evidence and uncertainty:** Scope is limited to this OpenSpec change. Future
  badge/check changes require their own compatibility review and, if applicable,
  a maintained assessment outside OpenSpec. Registry and distribution changes
  remain separate; this plan does not satisfy publishing safeguards.

## Open Questions

- Which conditional channels fit the actual v1 release and current rules?
- Is any paid placement worth a separately approved budget?
- Does any approved listing justify a badge, and where would it fit at that time?

These execution-time choices do not prevent recording the plan. No foundations
or glossary update is warranted: the change concerns discovery, not product
philosophy, terminology, or resolution of the open product-design questions.
