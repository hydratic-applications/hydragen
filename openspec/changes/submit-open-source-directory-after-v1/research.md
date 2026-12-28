# Post-v1 discovery and launch research

Checked **2026-12-28**. These are candidate assessments, not completed
submissions, guaranteed eligibility, or promises of traffic or GitHub stars.
Recheck all rules, prices, existing entries, and actual released capabilities
after the public final v1.0.0-or-later gate.

## Recommendation and scope

Read [problem-led audience research](audience-research.md) first when deciding
who to reach and what to demonstrate. It prioritises template authors/consumers,
multi-repository maintainers, and relevant developer-experience teams by their
maintenance needs, with Copier, Cookiecutter/cruft, projen, and platform-community
routes. This directory register supplies distribution options, not the primary
reason for someone to adopt Hydragen. Rust is an implementation detail, not a
substitute for problem fit.

Prioritise places where developers already look for tools that solve repeated
project setup and cross-repository maintenance. Hydragen is a Rust CLI with
optional AI goals, not inherently a hosted SaaS, AI coding agent, or replacement
for a specific proprietary product. Describe the release, not the roadmap.

After selecting problem-matched audiences and permitted routes, use the following
first-pass order for supplementary discovery:

1. Terminal Trove and Console: direct terminal/developer-tool audience.
2. General open-source catalogues: LibHunt, Free Software Directory, OSS Directory,
   and FOSS Atlas, subject to the checks below; also DevHunt's free developer listing.
3. Show HN: a separate interactive launch, supported by an actual example and a
   maintainer available to discuss design and trade-offs.
4. AlternativeTo and TrustOpenSourceAlternative, then other conditional
   alternatives directories, broad launch sites, and community contributions,
   only where prerequisites and likely audience value justify the effort.

This is a judgement of audience fit, not an empirical ranking of conversion.
“All appropriate” means assess every candidate and add credible new ones during
refresh, not submit to every directory or keep researching indefinitely.
Search each service for Hydragen before submitting. Record an execution owner
for each selected channel; none is assigned by this research.

## General open-source catalogues

These do not require inventing a proprietary product that Hydragen replaces.
Their eligibility and reach differ; a clear submission route does not establish
that a service has a substantial audience.

### LibHunt — strong general OSS/developer candidate

- **Type / fit:** Open-source project/library catalogue tracking developer-community
  mentions; fits public Rust CLI projects as well as libraries.
- **Evidence / route:** [Add a project](https://www.libhunt.com/repo/submit)
  exposes a repository-URL field. The
  [submission help](https://www.libhunt.com/site/project_submit) also describes
  suggesting a relevant missing project alongside an existing GitHub/GitLab
  project. That relationship can be with another open-source tool, not necessarily
  a proprietary product.
- **Cost / access:** No charge or account requirement appeared at the initial URL
  step; downstream conditions and review process were not exercised.
- **Prepare / decision:** Search for an existing entry, then assess submitting the
  public repository with accurate metadata. Do not seed artificial mentions to
  manipulate its popularity index. Priority candidate after v1.

### Free Software Directory — assess full freedom and platform requirements

- **Type / fit:** FSF's general free-software directory, not an alternatives or
  launch site. Hydragen's GPL licence is relevant, but alone does not prove entry
  eligibility.
- **Evidence / route:** [Custom entries guidance](https://directory.fsf.org/wiki/Free_Software_Directory:Custom_entries)
  and [requirements](https://directory.fsf.org/wiki/Free_Software_Directory:Requirements).
  The search-indexed official entry guide permits submitting one's own program:
  log in, use “Submit a new entry,” complete the form, and await administrator approval.
- **Research limits:** Direct page reads timed out. Full current licensing,
  dependency, and supported-platform requirements were **not verified**; review
  them before selecting this channel.
- **Cost:** No fee stated in the indexed entry guide; confirm current terms.
- **Prepare / decision:** Exact licence and dependency facts, source/install links,
  and actual free-platform support. Candidate for post-v1 eligibility review,
  not an assumed endorsement or a guarantee based solely on the root licence.

### OSS Directory — general OSS product entry, neutral description

- **Type / fit:** CH Open's international directory of open-source products,
  communities, providers, and users; no proprietary competitor requirement.
- **Evidence / route:** [Official entry guide](https://www.ossdirectory.com/en/knowhow/details/oss-directory-guideline),
  dated 2026-12-07. Official text was available through search indexing; direct
  fetch did not return usable content.
- **Prerequisites:** Register and verify email, create a **Product** entry through
  “My posts”; check duplicates and cite sources. The guide requests neutral,
  technical descriptions, not advertising or copied marketing text.
- **Cost:** Guide says new listings are free. Paid verified commercial services
  are separate; do not select service-provider verification for a product listing.
- **Authorship:** Guide allows checked AI assistance for entries, but requires
  human-authored originals for Know-how uploads. Use the appropriate category
  and review current rules.
- **Decision:** Worth assessing as a general OSS listing; do not assume its
  audience converts to Rust CLI users or stars.

### FOSS Atlas — general repository catalogue, lower-cost experiment

- **Type / fit:** General open-source tools/applications/developer-resource
  catalogue; explicitly links original repositories without hosting source.
- **Evidence / route:** [Submit a Project](https://fossatlas.com/en/submit).
  Requires sign-in; account creation is described as free. Repository data is
  fetched and an editor reviews the entry.
- **Prerequisites:** Public open-source repository, clear description and README,
  active maintenance or recognised stability, no spam/malware/copyright infringement.
- **Cost / uncertainty:** No submission price stated on the public page; confirm
  full authenticated conditions. Independent audience/reputation not established
  in this review.
- **Decision:** General OSS candidate if refreshed quality/terms checks pass;
  lower priority than well-matched developer editorial channels.

### Open Hub — general OSS index, current route needs confirmation

- **Type / fit:** Community open-source project index and repository analysis.
- **Evidence / route:** [Explore projects](https://www.openhub.net/explore/projects)
  and [project catalogue](https://openhub.net/p) show “Add a Project” /
  “Add a New Project” in official search-indexed text.
- **Research limits:** Direct exploration returned 403. Do not infer current
  account, fee, repository-analysis, or submission conditions from old forum posts.
- **Decision:** Defer until a human verifies the live route, terms, and listing
  usefulness. A possible general OSS presence, not a high-confidence launch channel.

### freshcode — general open-source release announcements, conditional

- **Type / fit:** Open-source release tracker, suitable in principle for an actual
  v1 announcement rather than an “alternative to” relationship.
- **Evidence / route:** [Release/project form](https://freshcode.club/submit).
  Asks for project details, licence, tags, version, changes, and download links.
  Says accounts are optional and project descriptions are shared under CC-BY-SA.
  Automatic future tracking is optional and outside this plan.
- **Cost:** No submission charge stated on the inspected form.
- **Caution:** The inspected front page also contained unrelated promotional
  entries. Audience quality and moderation deserve review; do not repeat
  self-reported visitor counts as verified reach.
- **Decision:** Lower-priority experiment only if listing quality and
  description-licensing terms remain acceptable. No automated release integration.

### FossHub — general software directory, fee/exemption decision required

- **Type / fit:** General free/open-source software discovery; its form includes
  Developer Tools. Not limited to proprietary replacements.
- **Evidence / route:** [Official submit page](https://www.fosshub.com/submit).
  Requests website/download page and contact details; accepted entries can link
  users to GitHub or the official download site rather than require a new mirror.
- **Cost:** Current page states **$149 one-time after approval**, with free
  listings for a **purely solo open-source project**. Submission itself is free.
  Do not assume Hydragen's exemption from its organisation name or ownership.
- **Decision:** Conditional on curator fit and verified exemption or a separately
  approved budget. Have an owner for release/listing updates. Older descriptions
  of FossHub's hosting service are not the current listing terms.

## Developer-tool discovery, launches, and additional listings

### Terminal Trove — prioritise after v1

- **Type / fit:** Curated terminal-tool directory; strong match for a usable CLI.
- **Route / evidence:** [Submit a Tool](https://terminaltrove.com/submit/).
  The form asks for a description, standout features, differentiation, intended
  users, language/licence, preview, and real installation commands.
- **Prerequisites:** Not already listed; image preview required. Cross-platform
  support is preferred, standalone binaries preferred but not mandatory. State
  only supported platforms and package managers where the tool actually exists.
- **Cost:** Ordinary submission is available; the form separately offers a
  **$199 Express Lane**. Use the ordinary path unless a budget is approved.
- **Prepare:** Real terminal PNG and preferably GIF, install instructions, and a
  small useful workflow. Do not invent packages to fill the platform section.
- **Uncertainty:** Editorial selection and queue time; no guaranteed feature or stars.

### Console — prioritise after v1

- **Type / fit:** Editorial developer-tool newsletter and review archive; strong
  fit for a tool used repeatedly in a developer workflow.
- **Route / evidence:** [Selection criteria](https://console.dev/selection-criteria)
  (also reached through `/submit`) invite details at `hello@console.dev`.
- **Prerequisites:** Self-service trial, good documentation, easy installation,
  usefulness, quality, speed, maintenance, and privacy are selection factors.
- **Cost:** Editorial selection is separate from advertising; the page says it
  does not do sponsored reviews. No review submission fee stated.
- **Prepare:** Short factual pitch, example, install route, and what differs from
  templates and update tools.
- **Important distinction:** The separate **Betas** section excludes stable/GA
  releases. Post-v1 Hydragen belongs in interesting-tool review consideration,
  not the beta queue.
- **Uncertainty:** Only a few tools are selected weekly; no placement guarantee.

### AlternativeTo — assess for a durable listing

- **Type / fit:** General software-alternatives catalogue, including developer
  tools; potentially useful for comparisons with existing reuse approaches.
- **Route / evidence:** [Official FAQ](https://alternativeto.net/faq/) describes
  verified email, sign-in, “Suggest new application,” metadata, and review.
- **Research access:** Direct fetch returned 403; the search index returned the
  official FAQ text. Confirm the live FAQ and form in a browser before action.
- **Prerequisites:** Released English-language software with a plausible
  alternative-seeking use case; check actual category and prior listings.
  Suggest comparisons only where released workflows overlap.
- **Cost:** Free backlog; optional one-time paid priority review, with price
  shown before payment. The FAQ says payment changes queue position, not approval.
- **Uncertainty:** The FAQ warns free submissions can wait a very long time and
  might not be reviewed. Do not promise an approval date or pay automatically.

### TrustOpenSourceAlternative — retain the original candidate

- **Type / fit:** Repository/licensing/maintenance directory; possible discovery
  and a readable assessment of open-source credentials.
- **Route / evidence:** [Submission](https://trustopensourcealternative.com/submit)
  and [methodology](https://trustopensourcealternative.com/how-we-check).
- **Prerequisites:** Public repository. Its rubric considers licence, paywalls,
  recent maintenance, at least one year of history, data export, and installation.
  A young repo need not be a reason to invent history or insist on a perfect score.
- **Cost:** Page states free audit, no paid fast-tracks, no badge or backlink
  required up front; “replaces paid app” is optional.
- **Prepare:** Exact `GPL-3.0-or-later` licence, real installation and open-format
  facts, limitations, and repository link.
- **Caution:** Repository checks are not a security audit or production-readiness
  certification. Review the actual listing and any optional seal independently.

### DevHunt — evaluate the free listing, not an implied paid launch

- **Type / fit:** Developer-tool directory and weekly launch service; CLIs and
  open-source tools are explicitly eligible categories.
- **Route / evidence:** [FAQ](https://devhunt.org/faq), [submit](https://devhunt.org/submit).
  Submission is behind sign-in; asks for name, website, description, logo, screenshots.
- **Cost:** FAQ says a permanent listing is **free**; the weekly launch is **$49**,
  with further paid boosts. These are different offers. Use free listing by default.
- **Prepare:** Accurate listing assets and public destination, then inspect
  actual sign-in/form conditions before approval.
- **Uncertainty:** Do not treat historical claims of free launches, paid boosts,
  backlinks, or platform votes as evidence of GitHub-star conversion.

### Show HN — plan a separate human-led launch

- **Type / fit:** Discussion-driven launch, not a marketplace or trust listing.
  Good potential fit for a nontrivial developer tool with a working example.
- **Route / evidence:** [Show HN rules](https://news.ycombinator.com/showhn.html)
  and [HN guidelines](https://news.ycombinator.com/newsguidelines.html).
- **Prerequisites:** Something the maker worked on personally that people can
  actually try; maker present for discussion. A landing page, waitlist, or bare
  release-number announcement is not enough.
- **Cost:** No submission charge stated in these rules.
- **Authorship / conduct:** Guidelines prohibit generated/AI-edited text and
  automated posting, soliciting upvotes/comments/submissions, and delete/repost
  promotion. The maintainer must write and post their own content; do not turn
  this research into generated HN copy.
- **Prepare:** Low-friction example, honest rationale and trade-offs, time for
  replies. No coordinated voting campaign or guaranteed homepage appearance.

## Conditional channels

### OpenAlternative — only with a genuine proprietary-replacement fit

- **Type / fit:** Open-source alternatives directory. The
  [about page](https://openalternative.co/about) explicitly centres alternatives
  to proprietary applications; being open source alone does not establish fit.
- **Route:** [Submit](https://openalternative.co/submit) leads to sign-in.
- **Requirements / cost uncertainty:** Public repository support and ranking
  factors are documented on the about page, but the submission form and full
  current fees/conditions were not accessible without authentication. Do not
  assume a free listing or use third-party prices as verified facts.
- **Decision:** Reassess after v1 only if a specific proprietary comparison is
  accurate; otherwise skip rather than rebrand Hydragen to fit the form.

### OpenSourceAlternative.to — likely skip absent a proprietary counterpart

- **Type / fit:** Alternatives directory, not a general catalogue of all FOSS.
- **Evidence / route:** [Submission](https://www.opensourcealternative.to/submit)
  requires proprietary tool name/website and lists open source, active
  maintenance, self-hosting, and proprietary-alternative fit as criteria.
- **Cost:** Page offers **+$29 for 48-hour review** or a free **6+ month waitlist**.
  Review is not guaranteed inclusion; recheck before making any decision.
- **Decision:** Conditional on honest replacement fit and acceptance of a local
  CLI under its “self-hosted” criterion. Otherwise skip. No invented SaaS story.

### SaaSHub — only if a qualifying product website exists

- **Type / fit:** Broad software marketplace with developer-tool categories;
  lower specificity than terminal/developer editorial channels.
- **Evidence / route:** [Submit Product](https://www.saashub.com/services/submit).
  Requires a product website or company product page; rejects unreleased
  products, waitlists, free-subdomain products, and non-English products.
  Competitor details affect queue priority; domain-email verification helps.
- **Cost uncertainty:** No submission price is stated on the inspected form;
  do not infer that optional promotion is free or approve advertising.
- **Decision:** Check actual website eligibility, comparisons, account conditions,
  and any fee after v1. A GitHub repository alone is not assumed sufficient.
  Human maintainer handles the submission.

### Product Hunt — optional, lower-priority broad launch

- **Type / fit:** Broad product launch community; potentially relevant but less
  targeted than terminal/developer channels and requires launch-day attention.
- **Evidence:** [How Product Hunt works](https://help.producthunt.com/en/articles/17734306-1-how-product-hunt-works),
  [promotion rules](https://help.producthunt.com/en/articles/17734384-5-how-to-promote-your-launch-and-what-to-avoid).
  Main launch-page fetch was blocked; official help pages were accessible.
- **Route / prerequisites:** Personal account with verified email; launch assets,
  product page, and a maker ready to respond. Review current posting access rules.
- **Cost:** Official guide says launching is free; no paid hunter is necessary.
- **Conduct:** No asking for upvotes, bought votes/comments, incentives, fake
  accounts, or spam. Ask for trials and feedback instead.
- **Decision:** Optional if presentation assets and support capacity justify it;
  not a required step or promise of featuring.

### awesome-cli-apps — defer until organic eligibility, human contribution

- **Type / fit:** Curated GitHub list; potential fit as an easy-to-install,
  documented open-source CLI with a clear responsibility.
- **Evidence / route:** [Contribution rules](https://github.com/aharris88/awesome-cli-apps/blob/master/contributing.md).
  A human opens a list PR using its category, format, and title rules.
- **Prerequisites:** More than three months old and **more than 20 GitHub stars**,
  free/open-source licence, useful focus, good documentation, easy installation.
- **Cost:** No submission fee stated in the contribution rules.
- **Authorship:** Rules explicitly reject AI-generated PRs; maintainer supplies
  the human rationale and actual contribution.
- **Decision:** A later amplifier, not a way to obtain the initial required stars.
  Recheck thresholds and whether Hydragen's scope fits.

### awesome-rust — defer until established enough for the list

- **Type / fit:** Curated Rust list with a community/adoption bar.
- **Evidence / route:** [Contribution rules](https://github.com/rust-unofficial/awesome-rust/blob/main/CONTRIBUTING.md).
- **Prerequisites:** Stable and useful; body text requires at least **50 stars**,
  **2,000 crates.io downloads**, or an explained equivalent popularity metric.
  The summary uses `>` while prose says “at least”; check boundary interpretation
  with maintainers rather than relying on exact threshold equality.
- **Cost:** No contribution fee stated.
- **Decision:** Later-stage candidate only where a category genuinely fits.
  Do not publish to crates.io or manufacture stars just to meet the threshold.

### This Week in Rust — not a straightforward release-announcement submission

- **Type / fit:** Rust community newsletter. Implementation language alone is
  not sufficient reason for a generic product announcement.
- **Evidence / route:** [Contributor guidance in README](https://github.com/rust-lang/this-week-in-rust/blob/master/README.md).
  Community contributions use PRs against the next issue's draft.
- **Restrictions:** Current guidance says **no Project/Tooling Updates PRs** and
  no CFP-Projects section; it rejects LLM-written articles. A generic launch PR
  to those sections is not an available route.
- **Cost:** No contribution fee stated.
- **Decision:** Consider only a substantive human-written Rust technical article
  fitting an accepted category. Otherwise skip; no filler article or generated
  launch text to obtain a newsletter link.

### DEV Community — a useful tutorial, not a link-drop listing

- **Type / fit:** Developer publishing community; a practical worked example can
  reach people with the problem Hydragen solves.
- **Evidence:** [Code of conduct](https://dev.to/code-of-conduct) requires source
  attribution and following/disclosing AI assistance under its linked AI rules.
- **Route / prerequisites:** Maintainer account and a useful original tutorial,
  current terms/content-policy review, affiliation disclosure, and accurate demos.
- **Cost uncertainty:** No publishing fee stated on the inspected conduct page;
  confirm account/publication conditions rather than infer them.
- **Decision:** Optional educational content, not generic copy-paste promotion.
  Review current AI policy before drafting or publishing.

### r/rust and r/opensource — manual rules check needed

- **Type / fit:** Community discussions, not durable marketplace submissions.
  r/rust could fit a Rust implementation discussion; r/opensource could fit a
  practical reuse problem and FOSS release.
- **Evidence / routes:** [r/rust rules](https://www.reddit.com/r/rust/about/rules/),
  [r/opensource rules](https://www.reddit.com/r/opensource/about/rules/).
  Automated fetches of both rules endpoints returned 403; permission to
  self-promote, allowed threads/frequency, AI rules, and account requirements
  are **not verified**.
- **Cost uncertainty:** No paid route researched; any spend needs separate approval.
- **Decision:** Defer pending a human read of current rules or moderator advice.
  Use designated threads where required, disclose authorship, offer useful context,
  and do not coordinate votes, cross-post indiscriminately, or ask for stars
  where local rules prohibit promotion.

## Adjacent discovery work and exclusions

### GitHub metadata — useful preparation, not a marketplace submission

[Official topics guidance](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/classifying-your-repository-with-topics)
explains how relevant topics help discovery and contribution. After the release
gate review the repository description, topics, social preview, and canonical
entry links. Suggested starting topics include `rust`, `cli`, `developer-tools`,
and `code-reuse`, only where accurate. No metadata changes are made now.
GitHub Trending is not a submission destination or a promised outcome.

### crates.io and package managers — separate distribution work

[Cargo publishing guidance](https://doc.rust-lang.org/cargo/reference/publishing.html)
explains package metadata, publishing, and permanence.
[Homebrew acceptance rules](https://docs.brew.sh/Acceptable-Formulae) require
stable, reproducible, supportable packages.

crates.io, Homebrew, Scoop, WinGet, and Linux packaging can reduce installation
friction, but require release/security and ongoing distribution decisions. They
are not free marketing form submissions. Record missing distribution prerequisites
as separate follow-ups; do not implement them in this planning increment or
bypass the pending protected publishing workflow. No acceptance research was
completed for Scoop, WinGet, or specific Linux distributions.

### SourceForge — defer hosting/mirroring decision, not default outreach

[Official project creation page](https://sourceforge.net/create/) offers
project creation or GitHub import, directory inclusion, and release distribution.
It can provide a listing, but creating another project or release mirror adds
ownership, identity, update, and download-support responsibilities.

Do not import, mirror, or publish merely to gain a directory link. Revisit only
with explicit approval and an owner for the additional distribution surface.

### Other directories and unsuitable categories

Alternative.me was considered, but attempted submission-route URLs returned 404;
no current authoritative submission route or terms were verified. Defer rather
than recommend an invented endpoint.

Generic startup/SEO directory bundles, pay-to-star services, review exchanges,
and mass-submission services are not recommended. No evidence gathered here
establishes relevant reach or useful conversions. VS Code Marketplace, GitHub
Marketplace, MCP registries, and AI-agent catalogues are inappropriate unless
Hydragen separately ships a qualifying extension, Action/app, MCP server, or agent.
Do not implement or imply those interfaces for promotion.

## Execution record and outcome review

At post-v1 refresh, assign an owner and record a disposition for every candidate.
For selected channels retain current source URLs, rules checked, cost/approval,
approved public payload, submission date/reference, status, next review, and
any correction request. For deferrals record the unmet prerequisite and follow-up
trigger. Keep credentials and private account/contact data out of committed logs.

Record available baseline stars and aggregate repository traffic, then observe at
roughly 7 and 30 days. Capture short-lived analytics promptly if available; note
gaps rather than request expanded permissions. Record useful questions, reported
trials, issues, and contributions as well as stars. Do not attribute star changes
to a channel solely because they followed a submission.

No researched channel guarantees inclusion, audience, a homepage feature, or
stars. A pending editorial review needs an owner and review date, not an
indefinitely open implementation task. Transfer later approvals/badge decisions
and unavailable observations to explicit follow-ups before archiving.
